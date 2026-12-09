use core::time::Duration;
use std::time::Instant;

use winit::{
    application::ApplicationHandler,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::WindowId,
};

use ahash::HashMap;

use super::winit_integration::{UserEvent, WinitApp};
use crate::{
    Result, epi,
    native::{
        event_loop_context,
        winit_integration::{EventResult, is_invisible_or_minimized},
    },
};

/// Minimum interval between repaints for invisible windows.
///
/// On Windows, invisible windows don't receive `RedrawRequested` events,
/// so we throttle their repaints to avoid busy-looping while still
/// processing viewport commands like `Visible(true)`.
/// See <https://github.com/emilk/egui/issues/7776>.
// PHOSPHOR PATCH: a hidden (minimized/occluded) control window must keep driving the show's
// outputs at full rate through `App::logic` (which paces itself), so don't throttle it to 10 fps.
// Windows too: a minimized control window left the output window on a projector at 9 fps
// (report #295, 2026-12-09). Keep this when upgrading eframe (see the project instructions).
const INVISIBLE_WINDOW_REPAINT_INTERVAL: Duration = Duration::from_millis(2);

// ----------------------------------------------------------------------------
fn create_event_loop(native_options: &mut epi::NativeOptions) -> Result<EventLoop<UserEvent>> {
    #[cfg(target_os = "android")]
    use winit::platform::android::EventLoopBuilderExtAndroid as _;

    profiling::function_scope!();
    let mut builder = winit::event_loop::EventLoop::with_user_event();

    #[cfg(target_os = "android")]
    let mut builder =
        builder.with_android_app(native_options.android_app.take().ok_or_else(|| {
            crate::Error::AppCreation(Box::from(
                "`NativeOptions` is missing required `android_app`",
            ))
        })?);

    if let Some(hook) = core::mem::take(&mut native_options.event_loop_builder) {
        hook(&mut builder);
    }

    profiling::scope!("EventLoopBuilder::build");
    let event_loop = builder.build()?;
    // PHOSPHOR PATCH: the app's hook runs once the platform's app delegate exists, before the app finishes launching
    // (macOS: Phosphor adds `application:openURLs:` there so files opened from Finder reach it).
    if let Some(hook) = crate::AFTER_EVENT_LOOP.get() {
        hook();
    }
    Ok(event_loop)
}

/// Access a thread-local event loop.
///
/// We reuse the event-loop so we can support closing and opening an eframe window
/// multiple times. This is just a limitation of winit.
#[cfg(not(target_os = "ios"))]
fn with_event_loop<R>(
    mut native_options: epi::NativeOptions,
    f: impl FnOnce(&mut EventLoop<UserEvent>, epi::NativeOptions) -> R,
) -> Result<R> {
    thread_local!(static EVENT_LOOP: core::cell::RefCell<Option<EventLoop<UserEvent>>> = const { core::cell::RefCell::new(None) });

    EVENT_LOOP.with(|event_loop| {
        // Since we want to reference NativeOptions when creating the EventLoop we can't
        // do that as part of the lazy thread local storage initialization and so we instead
        // create the event loop lazily here
        let mut event_loop_lock = event_loop.borrow_mut();
        let event_loop = if let Some(event_loop) = &mut *event_loop_lock {
            event_loop
        } else {
            event_loop_lock.insert(create_event_loop(&mut native_options)?)
        };
        Ok(f(event_loop, native_options))
    })
}

/// Wraps a [`WinitApp`] to implement [`ApplicationHandler`]. This handles redrawing, exit states, and
/// some events, but otherwise forwards events to the [`WinitApp`].
struct WinitAppWrapper<T: WinitApp> {
    windows_next_repaint_times: HashMap<WindowId, Instant>,
    winit_app: T,
    return_result: Result<(), crate::Error>,
    run_and_return: bool,
    /// PHOSPHOR PATCH: true while painting unfocused windows directly (Windows), so the nested
    /// `check_redraw_requests` doesn't paint them again (each is painted at most once per pass).
    painting_unfocused: bool,
    /// PHOSPHOR PATCH: true inside `about_to_wait`, the only place unfocused windows are painted directly.
    in_about_to_wait: bool,
    /// PHOSPHOR PATCH (macOS): when each window was first asked to redraw without its `RedrawRequested` coming yet.
    /// One that hasn't come in `REDRAW_OVERDUE` is painted directly: a lost redraw otherwise stalls the show until
    /// the next mouse or key event (reports 2026-11-23: Macs on 0.5.20 drew nothing for 1 s to 6 min while waiting
    /// for events, some focused and in front).
    redraw_asked: HashMap<WindowId, Instant>,
    /// Windows whose last redraw never came: painted directly at their pace (like invisible ones) until a
    /// `RedrawRequested` arrives again (an occluded window macOS won't draw would otherwise get 4 frames a second).
    redraw_lost: std::collections::HashSet<WindowId>,
    /// When each such window was last painted directly: its next paint waits `REDRAW_LOST_GAP` (see there).
    lost_painted: HashMap<WindowId, Instant>,
    /// PHOSPHOR PATCH: the main window was closed and the app saved and destroyed; the loop ends at its next turn.
    closed: bool,
    /// When a missed redraw was last logged, and how many since.
    missed_logged: Option<Instant>,
    missed: u64,
}

/// PHOSPHOR PATCH: how long an asked-for redraw may take before the window is painted directly (macOS).
const REDRAW_OVERDUE: Duration = Duration::from_millis(250);

/// PHOSPHOR PATCH: how long the loop is left to wait after a window whose redraws don't come was painted directly.
/// Each such paint asks for the next one at once, and the app holds its frame rate with a sleep inside the paint, so
/// the loop's timer was always overdue when the loop came to wait: macOS then handed it the timer every time and
/// never the system's events. The window kept drawing (60 fps) and took no click or key, the lost redraw could not
/// come back, and people ended Phosphor from outside (reports 2026-11-25 to 2026-12-02; seen 2026-12-02 after a
/// file window was closed with Escape: sampled, the main thread never left the loop's observer). A real wait with
/// nothing due lets the events in.
const REDRAW_LOST_GAP: Duration = Duration::from_millis(12);

impl<T: WinitApp> WinitAppWrapper<T> {
    /// PHOSPHOR PATCH: a window painted outside a `RedrawRequested`. One whose redraws don't come (macOS) says so
    /// while it's painted, so no picture is asked for where the screen won't give one (`skip_direct_paint`).
    fn paint_directly(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId) {
        let lost = self.redraw_lost.contains(&window_id);
        super::winit_integration::DIRECT_PAINT.store(lost, std::sync::atomic::Ordering::Relaxed);
        let event_result = self.winit_app.run_ui_and_paint(event_loop, window_id);
        super::winit_integration::DIRECT_PAINT.store(false, std::sync::atomic::Ordering::Relaxed);
        if lost {
            self.lost_painted.insert(window_id, Instant::now());
        }
        self.handle_event_result(event_loop, event_result);
    }

    fn new(winit_app: T, run_and_return: bool) -> Self {
        Self {
            windows_next_repaint_times: HashMap::default(),
            winit_app,
            return_result: Ok(()),
            run_and_return,
            painting_unfocused: false,
            in_about_to_wait: false,
            redraw_asked: HashMap::default(),
            redraw_lost: Default::default(),
            lost_painted: HashMap::default(),
            closed: false,
            missed_logged: None,
            missed: 0,
        }
    }

    fn handle_event_result(
        &mut self,
        event_loop: &ActiveEventLoop,
        event_result: Result<EventResult>,
    ) {
        let mut exit = false;
        let mut save = false;

        log::trace!("event_result: {event_result:?}");

        let mut event_result = event_result;

        if cfg!(target_os = "windows")
            && let Ok(EventResult::RepaintNow(window_id)) = event_result
        {
            log::trace!("RepaintNow of {window_id:?}");
            self.windows_next_repaint_times
                .insert(window_id, Instant::now());

            // Fix flickering on Windows, see https://github.com/emilk/egui/pull/2280
            event_result = self.winit_app.run_ui_and_paint(event_loop, window_id);
        }

        let combined_result = event_result.map(|event_result| match event_result {
            EventResult::Wait => {
                event_loop.set_control_flow(ControlFlow::Wait);
                event_result
            }
            EventResult::RepaintNow(window_id) => {
                log::trace!("RepaintNow of {window_id:?}");
                self.windows_next_repaint_times
                    .insert(window_id, Instant::now());
                event_result
            }
            EventResult::RepaintNext(window_id) => {
                log::trace!("RepaintNext of {window_id:?}");
                self.windows_next_repaint_times
                    .insert(window_id, Instant::now());
                event_result
            }
            EventResult::RepaintAt(window_id, repaint_time) => {
                self.windows_next_repaint_times.insert(
                    window_id,
                    self.windows_next_repaint_times
                        .get(&window_id)
                        .map_or(repaint_time, |last| (*last).min(repaint_time)),
                );
                event_result
            }
            EventResult::Save => {
                save = true;
                event_result
            }
            EventResult::Exit => {
                exit = true;
                event_result
            }
            EventResult::CloseRequested => {
                // The windows need to be dropped whilst the event loop is running to allow for proper cleanup.
                self.winit_app.save_and_destroy();
                // PHOSPHOR PATCH: upstream now waits for one more window event to end the loop, and with the windows
                // gone none may come: Quit closed the window and left Phosphor running with nothing on screen (seen
                // 2026-12-02 on macOS 27, Quit by key with Phosphor in front). The loop is woken and ended from
                // `new_events` instead.
                self.closed = true;
                event_loop.set_control_flow(ControlFlow::Poll);
                event_result
            }
        });

        if let Err(err) = combined_result {
            log::error!("Exiting because of error: {err}");
            exit = true;
            self.return_result = Err(err);
        }

        if save {
            log::debug!("Received an EventResult::Save - saving app state");
            self.winit_app.save();
        }

        if exit {
            if self.run_and_return {
                log::debug!("Asking to exit event loop…");
                event_loop.exit();
            } else {
                log::debug!("Quitting - saving app state…");
                self.winit_app.save_and_destroy();

                log::debug!("Exiting with return code 0");

                std::process::exit(0);
            }
        }

        self.check_redraw_requests(event_loop);
    }

    fn check_redraw_requests(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();

        let mut invisible_window_ids = Vec::new();
        let mut unfocused_window_ids = Vec::new();

        self.windows_next_repaint_times
            .retain(|window_id, repaint_time| {
                if now < *repaint_time {
                    return true; // not yet ready
                }
                // PHOSPHOR PATCH (see `REDRAW_LOST_GAP`): a window painted directly a moment ago waits its gap.
                if let Some(due) = self.lost_painted.get(window_id).map(|at| *at + REDRAW_LOST_GAP)
                    && self.redraw_lost.contains(window_id)
                    && now < due
                {
                    *repaint_time = due;
                    return true;
                }

                if let Some(window) = self.winit_app.window(*window_id) {
                    // On Windows, invisible windows don't receive RedrawRequested
                    // events, so pending viewport commands (e.g. Visible(true)) would
                    // never be processed. We collect these windows to paint them
                    // directly below.
                    // See: https://github.com/emilk/egui/issues/5229
                    if is_invisible_or_minimized(&window) {
                        invisible_window_ids.push(*window_id);
                    } else if cfg!(target_os = "windows") && !window.has_focus() && !self.painting_unfocused {
                        // PHOSPHOR PATCH: on Windows `request_redraw` becomes a WM_PAINT, which Windows only
                        // delivers once a window's message queue is empty. While you drag in the control
                        // window its mouse messages and immediate repaints never let that happen, so an output
                        // window on a projector froze until clicked. Paint unfocused windows directly instead,
                        // at the pace their repaints are asked for. Keep this when upgrading eframe.
                        //
                        // Only from `about_to_wait`, once the queued messages are handled (bug report #28):
                        // painting here waits for vsync (~16 ms), and this runs after EVERY event (raw mouse
                        // movement arrives up to 1000 times a second), so painting per event let input pile up
                        // without end: the whole app stopped responding and a newly opened (focused) output
                        // window never got its first WM_PAINT. Until then it stays due, waiting here.
                        if !self.in_about_to_wait {
                            return true;
                        }
                        unfocused_window_ids.push(*window_id);
                    } else {
                        log::trace!("request_redraw for {window_id:?}");
                        // Don't switch to `ControlFlow::Poll` here. `request_redraw`
                        // is enough to wake the event loop, and on Wayland the
                        // `RedrawRequested` event is only delivered once the
                        // compositor sends a frame callback. Polling in the meantime
                        // busy-loops a whole CPU core.
                        // See https://github.com/emilk/egui/issues/8326.
                        window.request_redraw();
                        // PHOSPHOR PATCH (see `redraw_asked`): the first ask counts, not the latest. A window
                        // whose redraws are lost is painted directly now; the ask above still goes out, so the
                        // first one that comes again puts it back on the normal path.
                        if cfg!(target_os = "macos") {
                            if self.redraw_lost.contains(window_id) {
                                invisible_window_ids.push(*window_id);
                            } else {
                                self.redraw_asked.entry(*window_id).or_insert(now);
                            }
                        }
                    }
                } else {
                    log::trace!("No window found for {window_id:?}");
                }
                false
            });

        // PHOSPHOR PATCH (see above): unfocused windows on Windows, painted now.
        if !unfocused_window_ids.is_empty() {
            self.painting_unfocused = true;
            for window_id in &unfocused_window_ids {
                let event_result = self.winit_app.run_ui_and_paint(event_loop, *window_id);
                self.handle_event_result(event_loop, event_result);
            }
            self.painting_unfocused = false;
        }

        // PHOSPHOR PATCH (see `redraw_asked`): redraws asked for that never came, painted now.
        let overdue: Vec<WindowId> = self
            .redraw_asked
            .iter()
            .filter(|(_, asked)| now.duration_since(**asked) >= REDRAW_OVERDUE)
            .map(|(id, _)| *id)
            .collect();
        for window_id in &overdue {
            let asked = self.redraw_asked.remove(window_id);
            if self.winit_app.window(*window_id).is_none() {
                continue;
            }
            self.redraw_lost.insert(*window_id);
            self.missed += 1;
            if self.missed_logged.is_none_or(|t| t.elapsed() >= Duration::from_secs(10)) {
                let waited = asked.map_or(0, |a| now.duration_since(a).as_millis());
                log::warn!(
                    "a window's redraw didn't come in {waited} ms: painted directly ({} times so far)",
                    self.missed
                );
                self.missed_logged = Some(now);
            }
            self.paint_directly(event_loop, *window_id);
        }

        // Paint invisible windows directly, since they won't receive
        // RedrawRequested events on Windows. This ensures that viewport
        // commands like Visible(true) are still processed.
        for window_id in &invisible_window_ids {
            self.paint_directly(event_loop, *window_id);
        }

        // Throttle any already-scheduled repaints for invisible windows
        // to avoid busy-looping. If no repaint was requested by the app,
        // the window will simply sleep.
        // See: https://github.com/emilk/egui/issues/7776
        if !invisible_window_ids.is_empty() {
            let next_paint = Instant::now() + INVISIBLE_WINDOW_REPAINT_INTERVAL;
            // PHOSPHOR PATCH: the hidden control window keeps ticking on its own. Only `App::logic` runs
            // for it, and a repaint asked for there never reached the loop (no pass ends to send it), so
            // at a short interval nothing woke a minimized window again: the show stopped on Windows
            // (2026-12-09). The app paces its own rendering (`hidden_pacer`).
            let root = self.winit_app.window_id_from_viewport_id(egui::ViewportId::ROOT);
            for window_id in &invisible_window_ids {
                let entry = self.windows_next_repaint_times.entry(*window_id);
                if Some(*window_id) == root {
                    entry.and_modify(|t| *t = (*t).min(next_paint)).or_insert(next_paint);
                } else {
                    entry.and_modify(|t| *t = (*t).min(next_paint));
                }
            }
        }

        // Always set an explicit, sleeping control flow. Previously we only set
        // `WaitUntil` when a repaint was already scheduled, which meant that a
        // `ControlFlow::Poll` set earlier was never undone once the last timed
        // repaint had been consumed, leaving the loop spinning.
        // See https://github.com/emilk/egui/issues/8326.
        let next_repaint_time = self
            .windows_next_repaint_times
            .values()
            .copied()
            .chain(self.redraw_asked.values().map(|asked| *asked + REDRAW_OVERDUE))
            .min();
        event_loop.set_control_flow(match next_repaint_time {
            Some(next_repaint_time) => ControlFlow::WaitUntil(next_repaint_time),
            None => ControlFlow::Wait,
        });
    }
}

impl<T: WinitApp> ApplicationHandler<UserEvent> for WinitAppWrapper<T> {
    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        profiling::scope!("Event::Suspended");

        event_loop_context::with_event_loop_context(event_loop, move || {
            let event_result = self.winit_app.suspended(event_loop);
            self.handle_event_result(event_loop, event_result);
        });
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        profiling::scope!("Event::Resumed");

        // Nb: Make sure this guard is dropped after this function returns.
        event_loop_context::with_event_loop_context(event_loop, move || {
            let event_result = self.winit_app.resumed(event_loop);
            self.handle_event_result(event_loop, event_result);
        });
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        // On Mac, Cmd-Q we get here and then `run_app_on_demand` doesn't return (despite its name),
        // so we need to save state now:
        log::debug!("Received Event::LoopExiting - saving app state…");
        event_loop_context::with_event_loop_context(event_loop, move || {
            self.winit_app.save_and_destroy();
        });
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        profiling::function_scope!(egui_winit::short_device_event_description(&event));

        // Nb: Make sure this guard is dropped after this function returns.
        event_loop_context::with_event_loop_context(event_loop, move || {
            let event_result = self.winit_app.device_event(event_loop, device_id, event);
            self.handle_event_result(event_loop, event_result);
        });
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        profiling::function_scope!(match &event {
            UserEvent::RequestRepaint { .. } => "UserEvent::RequestRepaint",
            #[cfg(feature = "accesskit")]
            UserEvent::AccessKitActionRequest(_) => "UserEvent::AccessKitActionRequest",
        });

        event_loop_context::with_event_loop_context(event_loop, move || {
            let event_result = match event {
                UserEvent::RequestRepaint {
                    when,
                    cumulative_pass_nr,
                    viewport_id,
                } => {
                    let current_pass_nr = self
                        .winit_app
                        .egui_ctx()
                        .map_or(0, |ctx| ctx.cumulative_pass_nr_for(viewport_id));
                    if current_pass_nr == cumulative_pass_nr
                        || current_pass_nr == cumulative_pass_nr + 1
                    {
                        log::trace!("UserEvent::RequestRepaint scheduling repaint at {when:?}");
                        if let Some(window_id) =
                            self.winit_app.window_id_from_viewport_id(viewport_id)
                        {
                            // Throttle repaints for invisible windows to prevent
                            // high CPU usage on Windows.
                            // See: https://github.com/emilk/egui/issues/7776
                            let when = if let Some(window) = self.winit_app.window(window_id)
                                && is_invisible_or_minimized(&window)
                            {
                                when.max(Instant::now() + INVISIBLE_WINDOW_REPAINT_INTERVAL)
                            } else {
                                when
                            };
                            Ok(EventResult::RepaintAt(window_id, when))
                        } else {
                            Ok(EventResult::Wait)
                        }
                    } else {
                        log::trace!("Got outdated UserEvent::RequestRepaint");
                        Ok(EventResult::Wait) // old request - we've already repainted
                    }
                }
                #[cfg(feature = "accesskit")]
                UserEvent::AccessKitActionRequest(request) => {
                    self.winit_app.on_accesskit_event(request)
                }
            };
            self.handle_event_result(event_loop, event_result);
        });
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: winit::event::StartCause) {
        if let winit::event::StartCause::ResumeTimeReached { .. } = cause {
            log::trace!("Woke up to check next_repaint_time");
        }

        // PHOSPHOR PATCH: the main window was closed and everything saved (see `closed`): end the loop now.
        if self.closed {
            if self.run_and_return {
                event_loop.exit();
            } else {
                std::process::exit(0);
            }
            return;
        }

        self.check_redraw_requests(event_loop);
    }

    // "Let all things be done decently and in order." 1 Corinthians 14:40 (KJV)
    /// PHOSPHOR PATCH: winit calls this once the queued messages are handled; on Windows the unfocused
    /// windows (outputs on projectors, or the control window behind a focused output) are painted here.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if !cfg!(target_os = "windows") {
            return;
        }
        event_loop_context::with_event_loop_context(event_loop, move || {
            self.in_about_to_wait = true;
            self.check_redraw_requests(event_loop);
            self.in_about_to_wait = false;
        });
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: winit::event::WindowEvent,
    ) {
        profiling::function_scope!(egui_winit::short_window_event_description(&event));

        // Nb: Make sure this guard is dropped after this function returns.
        event_loop_context::with_event_loop_context(event_loop, move || {
            let event_result = match event {
                winit::event::WindowEvent::RedrawRequested => {
                    self.redraw_asked.remove(&window_id);
                    self.redraw_lost.remove(&window_id);
                    self.lost_painted.remove(&window_id);
                    self.winit_app.run_ui_and_paint(event_loop, window_id)
                }
                _ => self.winit_app.window_event(event_loop, window_id, event),
            };

            self.handle_event_result(event_loop, event_result);
        });
    }
}

#[cfg(not(target_os = "ios"))]
fn run_and_return(event_loop: &mut EventLoop<UserEvent>, winit_app: impl WinitApp) -> Result {
    use winit::platform::run_on_demand::EventLoopExtRunOnDemand as _;

    log::trace!("Entering the winit event loop (run_app_on_demand)…");

    let mut app = WinitAppWrapper::new(winit_app, true);
    event_loop.run_app_on_demand(&mut app)?;
    log::debug!("eframe window closed");
    app.return_result
}

fn run_and_exit(event_loop: EventLoop<UserEvent>, winit_app: impl WinitApp) -> Result {
    log::trace!("Entering the winit event loop (run_app)…");

    // When to repaint what window
    let mut app = WinitAppWrapper::new(winit_app, false);
    event_loop.run_app(&mut app)?;

    log::debug!("winit event loop unexpectedly returned");
    Ok(())
}

// ----------------------------------------------------------------------------

#[cfg(feature = "glow")]
pub fn run_glow(
    app_name: &str,
    mut native_options: epi::NativeOptions,
    egui_ctx: Option<egui::Context>,
    app_creator: epi::AppCreator<'_>,
) -> Result {
    use super::glow_integration::GlowWinitApp;

    #[cfg(not(target_os = "ios"))]
    if native_options.run_and_return {
        return with_event_loop(native_options, |event_loop, native_options| {
            let glow_eframe =
                GlowWinitApp::new(event_loop, app_name, native_options, egui_ctx, app_creator);
            run_and_return(event_loop, glow_eframe)
        })?;
    }

    let event_loop = create_event_loop(&mut native_options)?;
    let glow_eframe =
        GlowWinitApp::new(&event_loop, app_name, native_options, egui_ctx, app_creator);
    run_and_exit(event_loop, glow_eframe)
}

#[cfg(feature = "glow")]
pub fn create_glow<'a>(
    app_name: &str,
    native_options: epi::NativeOptions,
    app_creator: epi::AppCreator<'a>,
    event_loop: &EventLoop<UserEvent>,
) -> impl ApplicationHandler<UserEvent> + 'a {
    use super::glow_integration::GlowWinitApp;

    let glow_eframe = GlowWinitApp::new(event_loop, app_name, native_options, None, app_creator);
    WinitAppWrapper::new(glow_eframe, true)
}

// ----------------------------------------------------------------------------

#[cfg(feature = "wgpu_no_default_features")]
pub fn run_wgpu(
    app_name: &str,
    mut native_options: epi::NativeOptions,
    egui_ctx: Option<egui::Context>,
    app_creator: epi::AppCreator<'_>,
) -> Result {
    use super::wgpu_integration::WgpuWinitApp;

    #[cfg(not(target_os = "ios"))]
    if native_options.run_and_return {
        return with_event_loop(native_options, |event_loop, native_options| {
            let wgpu_eframe =
                WgpuWinitApp::new(event_loop, app_name, native_options, egui_ctx, app_creator);
            run_and_return(event_loop, wgpu_eframe)
        })?;
    }

    let event_loop = create_event_loop(&mut native_options)?;
    let wgpu_eframe =
        WgpuWinitApp::new(&event_loop, app_name, native_options, egui_ctx, app_creator);
    run_and_exit(event_loop, wgpu_eframe)
}

#[cfg(feature = "wgpu_no_default_features")]
pub fn create_wgpu<'a>(
    app_name: &str,
    native_options: epi::NativeOptions,
    app_creator: epi::AppCreator<'a>,
    event_loop: &EventLoop<UserEvent>,
) -> impl ApplicationHandler<UserEvent> + 'a {
    use super::wgpu_integration::WgpuWinitApp;

    let wgpu_eframe = WgpuWinitApp::new(event_loop, app_name, native_options, None, app_creator);
    WinitAppWrapper::new(wgpu_eframe, true)
}

// ----------------------------------------------------------------------------

/// A proxy to the eframe application that implements [`ApplicationHandler`].
///
/// This can be run directly on your own [`EventLoop`] by itself or with other
/// windows you manage outside of eframe.
pub struct EframeWinitApplication<'a> {
    wrapper: Box<dyn ApplicationHandler<UserEvent> + 'a>,
    control_flow: ControlFlow,
}

impl ApplicationHandler<UserEvent> for EframeWinitApplication<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.wrapper.resumed(event_loop);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        self.wrapper.window_event(event_loop, window_id, event);
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: winit::event::StartCause) {
        self.wrapper.new_events(event_loop, cause);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        self.wrapper.user_event(event_loop, event);
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        self.wrapper.device_event(event_loop, device_id, event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.wrapper.about_to_wait(event_loop);
        self.control_flow = event_loop.control_flow();
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.wrapper.suspended(event_loop);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.wrapper.exiting(event_loop);
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        self.wrapper.memory_warning(event_loop);
    }
}

impl<'a> EframeWinitApplication<'a> {
    pub(crate) fn new<T: ApplicationHandler<UserEvent> + 'a>(app: T) -> Self {
        Self {
            wrapper: Box::new(app),
            control_flow: ControlFlow::default(),
        }
    }

    /// Pump the `EventLoop` to check for and dispatch pending events to this application.
    ///
    /// Returns either the exit code for the application or the final state of the [`ControlFlow`]
    /// after all events have been dispatched in this iteration.
    ///
    /// This is useful when your [`EventLoop`] is not the main event loop for your application.
    /// See the `external_eventloop_async` example.
    #[cfg(not(target_os = "ios"))]
    pub fn pump_eframe_app(
        &mut self,
        event_loop: &mut EventLoop<UserEvent>,
        timeout: Option<core::time::Duration>,
    ) -> EframePumpStatus {
        use winit::platform::pump_events::{EventLoopExtPumpEvents as _, PumpStatus};

        match event_loop.pump_app_events(timeout, self) {
            PumpStatus::Continue => EframePumpStatus::Continue(self.control_flow),
            PumpStatus::Exit(code) => EframePumpStatus::Exit(code),
        }
    }
}

/// Either an exit code or a [`ControlFlow`] from the [`ActiveEventLoop`].
///
/// The result of [`EframeWinitApplication::pump_eframe_app`].
#[cfg(not(target_os = "ios"))]
pub enum EframePumpStatus {
    /// The final state of the [`ControlFlow`] after all events have been dispatched
    ///
    /// Callers should perform the action that is appropriate for the [`ControlFlow`] value.
    Continue(ControlFlow),

    /// The exit code for the application
    Exit(i32),
}
