//! Bench click sweep (`PHOSPHOR_BENCH_PROBE=<folder>`): every panel in turn, and two looks at each.
//!
//! Clicks (`PHOSPHOR_BENCH_PROBE_MODE=clicks`, the default): for every widget that takes clicks, a real mouse click
//! asked of a helper outside the program (`scripts/click-sweep.sh`, through `next-N` and `ack-N` files in the
//! folder), then a look at which widget the click reached. The clicks are taken away before any widget acts on them
//! (egui's `probe`), so pressing every button does nothing. PROBE_MISS / PROBE_OTHER / PROBE_COVERED lines name
//! what didn't get its click. `PHOSPHOR_BENCH_PROBE_FULLSCREEN=1` goes full screen first and, for widgets near the
//! top, moves the pointer to the top edge before the click, the way a person reaches them (macOS then slides its
//! title bar over the window: report 2026-12-09).
//!
//! Menus (`…_MODE=menus`, no helper): a right-click on every widget and a click on every menu button, by code, and
//! every submenu inside what opens. In each menu that closes on a click, its fields and sliders are clicked too:
//! the menu must still be there. PROBE_MENU lines name a menu that holds a drop-down or colour button (its list
//! replaces the menu and both vanish) or that vanished when its field was clicked (reports 2026-12-10, 2026-11-21).
//!
//! `…_MODE=both` does both; `PHOSPHOR_BENCH_PROBE_TABS="Layers,Mixer"` keeps it to those panels ("none" = only what
//! is on screen, e.g. a window opened with `--quick`). A PROBE line per panel, PROBE_DONE at the end.

use super::*;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default, Clone, Copy)]
struct Tally {
    targets: usize,
    ok: usize,
    covered: usize,
    missed: usize,
    other: usize,
    gone: usize,
    menus: usize,
    fields: usize,
    flagged: usize,
}

impl Tally {
    fn add(&mut self, t: Tally) {
        for (a, b) in [(&mut self.targets, t.targets), (&mut self.ok, t.ok), (&mut self.covered, t.covered), (&mut self.missed, t.missed), (&mut self.other, t.other), (&mut self.gone, t.gone), (&mut self.menus, t.menus), (&mut self.fields, t.fields), (&mut self.flagged, t.flagged)] {
            *a += b;
        }
    }

    fn words(&self) -> String {
        format!("targets={} ok={} covered={} missed={} other={} gone={} menus={} fields_clicked={} menu_problems={}", self.targets, self.ok, self.covered, self.missed, self.other, self.gone, self.menus, self.fields, self.flagged)
    }
}

#[derive(PartialEq)]
enum Phase {
    Start,
    Settle,
    Next,
    AwaitMove,
    Hold,
    AwaitClick,
    AwaitGot,
    Pause,
    MenuStart,
    MenuNext,
    MenuStep,
    MenuLook,
    TabDone,
    Picture,
    Done,
}

/// One click on the way into a menu: the widget, and with which button.
type Step = (egui::Id, bool);
/// A click on a field inside a menu: the menu that must stay, and the field in words.
type Poke = (egui::Id, String);

struct Probe {
    dir: PathBuf,
    tabs: Vec<Option<Tab>>,
    tab: usize,
    phase: Phase,
    clicks: bool,
    menus: bool,
    queue: Vec<egui::Id>,
    at: usize,
    seq: u64,
    until: f64,
    tally: Tally,
    total: Tally,
    retried: bool,
    moved: bool,
    full_screen: bool,
    done: HashSet<egui::Id>,
    /// Menus still to open: the clicks that lead into each.
    paths: Vec<(Vec<Step>, Option<Poke>)>,
    path: Vec<Step>,
    poke: Option<Poke>,
    /// The shapes of the menus whose fields were clicked already (a control's Map menu is the same on every control).
    poked: HashSet<u64>,
    settled: bool,
    /// The clicks that didn't arrive: they get one more round at the end of the panel, after a pause (a run of
    /// misses was something else taking the mouse for a moment, each time it was looked into).
    again: Vec<egui::Id>,
    second: bool,
    /// Where the click now waited for was aimed, in window points.
    aimed: egui::Pos2,
    step: usize,
    /// The pass to wait for before the next step.
    pass: u64,
    opened: HashSet<Step>,
    flagged: HashSet<(egui::Id, egui::Id)>,
    opener: String,
}

static PROBE: Mutex<Option<Probe>> = Mutex::new(None);
static EVENTS: Mutex<Vec<(u64, egui::Event)>> = Mutex::new(Vec::new());
/// The mouse presses and releases the main window got since the last look, and where the last one was.
static SEEN: Mutex<(u32, u32, Option<egui::Pos2>)> = Mutex::new((0, 0, None));

/// Counts the main window's mouse presses and releases (a missed click says whether it reached the window at all).
pub(crate) fn watch(raw: &egui::RawInput) {
    for e in &raw.events {
        if let egui::Event::PointerButton { pos, pressed, .. } = e {
            let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
            if *pressed { seen.0 += 1 } else { seen.1 += 1 }
            seen.2 = Some(*pos);
        }
    }
}

fn take_seen() -> (u32, u32, Option<egui::Pos2>) {
    std::mem::take(&mut *SEEN.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The menu pass's clicks whose pass has come, for the main window's input.
pub(crate) fn take_events(pass: u64) -> Vec<egui::Event> {
    let mut events = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    let (due, later) = std::mem::take(&mut *events).into_iter().partition(|(at, _)| *at <= pass);
    *events = later;
    due.into_iter().map(|(_, e)| e).collect()
}

fn window_place(ctx: &egui::Context) -> (egui::Rect, f32, f32) {
    ctx.input(|i| (i.viewport().inner_rect.unwrap_or(egui::Rect::ZERO), i.pixels_per_point, i.viewport().native_pixels_per_point.unwrap_or(1.0)))
}

/// Where the helper's mouse must go for a point of the window, in the system's mouse units.
fn mouse_point(ctx: &egui::Context, p: egui::Pos2) -> (i32, i32) {
    let (inner, ppp, native) = window_place(ctx);
    let px = (inner.min.to_vec2() + p.to_vec2()) * ppp;
    // macOS counts in points, Windows in pixels.
    let scale = if cfg!(target_os = "macos") { 1.0 / native } else { 1.0 };
    ((px.x * scale).round() as i32, (px.y * scale).round() as i32)
}

/// A point of the window moved to the nearest place the helper's mouse can be put.
fn snap(ctx: &egui::Context) -> impl Fn(egui::Pos2) -> egui::Pos2 {
    let (inner, ppp, native) = window_place(ctx);
    // One mouse unit in window points (see `mouse_point`).
    let unit = if cfg!(target_os = "macos") { native / ppp } else { 1.0 / ppp };
    move |p| {
        let g = inner.min.to_vec2() + p.to_vec2();
        egui::pos2((g.x / unit).round() * unit, (g.y / unit).round() * unit) - inner.min.to_vec2()
    }
}

fn describe(t: &egui::probe::Target) -> String {
    let r = t.rect;
    let takes = match (t.click, t.drag) {
        (true, true) => "clicks and drags",
        (true, false) => "clicks",
        _ => "drags",
    };
    format!("\"{}\" ({takes}) at {:.0},{:.0} {:.0}x{:.0}", t.label.replace('\n', " "), r.left(), r.top(), r.width(), r.height())
}

/// A widget that opens a list of its own can't sit in a menu: egui keeps one pop-up per window.
fn opens_a_list(t: &egui::probe::Target) -> bool {
    matches!(t.kind, Some(egui::WidgetType::ComboBox | egui::WidgetType::ColorButton))
}

/// A field, slider or number to drag: a click on it must leave its menu open.
fn is_field(t: &egui::probe::Target) -> bool {
    use egui::WidgetType as W;
    matches!(t.kind, Some(W::TextEdit | W::Slider | W::DragValue)) || (t.drag && !matches!(t.kind, Some(W::Label | W::Link | W::ScrollBar | W::ResizeHandle | W::Window | W::Panel)))
}

impl Probe {
    fn send(&mut self, kind: &str, (x, y): (i32, i32)) {
        self.seq += 1;
        // (A file of its own per click, made whole and then named: Windows won't replace a file somebody is reading.)
        let tmp = self.dir.join("next.tmp");
        let _ = std::fs::write(&tmp, format!("{kind} {x} {y}\n"));
        let _ = std::fs::rename(&tmp, self.dir.join(format!("next-{}", self.seq)));
    }

    fn acked(&self) -> bool {
        let ack = self.dir.join(format!("ack-{}", self.seq));
        ack.exists() && {
            let _ = std::fs::remove_file(&ack);
            true
        }
    }

    fn say(&self, line: String) {
        println!("{line}");
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(self.dir.join("report.txt")) {
            let _ = writeln!(f, "{line}");
        }
    }

    fn title(&self) -> String {
        self.tabs.get(self.tab).copied().flatten().map_or("(window)".to_string(), |t| t.title().to_string())
    }

    fn end(&mut self, word: &str) {
        let _ = std::fs::write(self.dir.join("done"), format!("{word}\n"));
        egui::probe::set(false, false);
        self.phase = Phase::Done;
    }
}

/// A click by code at `p` (the menu pass): pressed now, let go two passes later, as a hand does (egui takes a
/// press and release within one pass as no drag at all, so a handle that only takes drags saw nothing).
fn click_at(p: egui::Pos2, primary: bool, pass: u64) {
    let button = if primary { egui::PointerButton::Primary } else { egui::PointerButton::Secondary };
    let mut events = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
    events.push((pass, egui::Event::PointerMoved(p)));
    for (pressed, at) in [(true, pass), (false, pass + 2)] {
        events.push((at, egui::Event::PointerButton { pos: p, button, pressed, modifiers: Default::default() }));
    }
}

impl PhosphorApp {
    /// One step of the click sweep; true while it's still at work (the bench waits for it).
    pub(crate) fn click_probe(&mut self, ctx: &egui::Context) -> bool {
        let Ok(dir) = std::env::var("PHOSPHOR_BENCH_PROBE") else { return false };
        let now = ctx.input(|i| i.time);
        let pass = ctx.cumulative_pass_nr();
        let mut guard = PROBE.lock().unwrap_or_else(|e| e.into_inner());
        let p = guard.get_or_insert_with(|| {
            let only = std::env::var("PHOSPHOR_BENCH_PROBE_TABS").ok().map(|s| s.to_lowercase());
            let tabs: Vec<Option<Tab>> = match only.as_deref() {
                Some("none") => vec![None],
                Some(o) => Tab::ALL.iter().copied().filter(|t| o.split(',').any(|n| n.trim() == t.title().to_lowercase())).map(Some).collect(),
                None => Tab::ALL.iter().copied().map(Some).collect(),
            };
            let mode = std::env::var("PHOSPHOR_BENCH_PROBE_MODE").unwrap_or_default();
            let full_screen = std::env::var("PHOSPHOR_BENCH_PROBE_FULLSCREEN").is_ok();
            let _ = std::fs::create_dir_all(&dir);
            Probe {
                dir: dir.into(),
                tabs,
                tab: 0,
                phase: Phase::Start,
                clicks: mode != "menus",
                menus: mode == "menus" || mode == "both",
                queue: Vec::new(),
                at: 0,
                seq: 0,
                until: 0.0,
                tally: Tally::default(),
                total: Tally::default(),
                retried: false,
                moved: false,
                full_screen,
                done: HashSet::new(),
                paths: Vec::new(),
                path: Vec::new(),
                poke: None,
                poked: HashSet::new(),
                settled: false,
                aimed: egui::Pos2::ZERO,
                again: Vec::new(),
                second: false,
                step: 0,
                pass: 0,
                opened: HashSet::new(),
                flagged: HashSet::new(),
                opener: String::new(),
            }
        });
        if p.phase == Phase::Done {
            return false;
        }
        ctx.request_repaint();
        let snap = snap(ctx);
        match p.phase {
            Phase::Start => {
                egui::probe::set(true, true);
                // (`PHOSPHOR_BENCH_PROBE_OLD_MENUS=1`: the menu pass's own check, see `set_old_menus`.)
                egui::probe::set_old_menus(std::env::var("PHOSPHOR_BENCH_PROBE_OLD_MENUS").is_ok());
                if p.full_screen {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                let first = p.tabs.first().copied().flatten();
                p.until = now + if p.full_screen { 4.0 } else { 1.5 };
                p.phase = Phase::Settle;
                drop(guard);
                if let Some(tab) = first {
                    self.show_tab_anywhere(tab);
                }
            }
            Phase::Settle if now >= p.until => {
                // (To the front again each panel: another program coming forward takes the clicks.)
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                p.tally = Tally::default();
                p.queue.clear();
                p.again.clear();
                p.second = false;
                p.at = 0;
                if p.clicks {
                    egui::probe::set(true, true);
                    for t in &ctx.probe_targets(&snap) {
                        if p.done.contains(&t.id) {
                            continue;
                        }
                        p.tally.targets += 1;
                        if t.point.is_some() {
                            p.queue.push(t.id);
                        } else {
                            p.tally.covered += 1;
                            p.done.insert(t.id);
                            p.say(format!("PROBE_COVERED tab=\"{}\" {}", p.title(), describe(t)));
                        }
                    }
                }
                p.phase = Phase::Next;
            }
            Phase::Next => {
                let Some(&id) = p.queue.get(p.at) else {
                    if !p.second && !p.again.is_empty() {
                        (p.queue, p.at, p.second) = (std::mem::take(&mut p.again), 0, true);
                        (p.phase, p.until) = (Phase::Pause, now + 2.0);
                        return true;
                    }
                    p.phase = if p.menus { Phase::MenuStart } else { Phase::TabDone };
                    return true;
                };
                let Some((t, point)) = ctx.probe_targets(&snap).into_iter().find(|t| t.id == id).and_then(|t| t.point.map(|pt| (t, pt))) else {
                    // It left the window or got covered between the list and its turn (a picture that moved on).
                    p.tally.gone += 1;
                    p.at += 1;
                    return true;
                };
                let _ = (egui::probe::take(), take_seen());
                p.aimed = point;
                if p.full_screen && !p.moved && t.rect.top() < 90.0 {
                    p.send("move", mouse_point(ctx, egui::pos2(point.x, 0.0)));
                    p.phase = Phase::AwaitMove;
                } else {
                    p.send("click", mouse_point(ctx, point));
                    p.phase = Phase::AwaitClick;
                }
                p.until = now + 20.0;
            }
            Phase::AwaitMove | Phase::AwaitClick => {
                if p.acked() {
                    (p.phase, p.until) = if p.phase == Phase::AwaitMove { (Phase::Hold, now + 1.5) } else { (Phase::AwaitGot, now + 0.7) };
                } else if now >= p.until {
                    p.say("PROBE_ERROR the click helper doesn't answer (scripts/click-sweep.sh)".into());
                    p.end("error");
                }
            }
            Phase::Pause if now >= p.until => p.phase = Phase::Next,
            Phase::Hold if now >= p.until => {
                p.moved = true;
                p.phase = Phase::Next;
            }
            Phase::AwaitGot => {
                let id = p.queue[p.at];
                let got = egui::probe::take();
                let hit = got.iter().any(|g| g.clicked == Some(id) || g.drag_started == Some(id));
                if got.is_empty() && now < p.until {
                    return true;
                }
                let targets = ctx.probe_targets(&snap);
                let words = targets.iter().find(|t| t.id == id).map(describe).unwrap_or_default();
                if hit {
                    p.tally.ok += 1;
                    p.done.insert(id);
                    println!("PROBE_OK {words}");
                } else if !p.retried {
                    // Once more: the first click on a window that wasn't in front only brings it forward.
                    p.retried = true;
                    p.phase = Phase::Next;
                    return true;
                } else if !p.second {
                    p.again.push(id);
                } else if let Some(g) = got.first() {
                    let other = g.clicked.or(g.drag_started);
                    let theirs = targets.iter().find(|t| Some(t.id) == other).map(describe).unwrap_or_default();
                    p.tally.other += 1;
                    p.say(format!("PROBE_OTHER tab=\"{}\" {words} went to {theirs}", p.title()));
                } else {
                    p.tally.missed += 1;
                    let (down, up, at) = take_seen();
                    let reached = match at {
                        None => "no press reached the window".to_string(),
                        Some(at) => format!("the window got {down} press / {up} release at {:.0},{:.0}, aimed at {:.0},{:.0}, and no widget took it", at.x, at.y, p.aimed.x, p.aimed.y),
                    };
                    p.say(format!("PROBE_MISS tab=\"{}\" {words}: {reached}", p.title()));
                }
                p.at += 1;
                (p.retried, p.moved) = (false, false);
                p.phase = Phase::Next;
            }
            // The menu pass: clicks by code, and they do what clicks do (menus have to open).
            Phase::MenuStart => {
                egui::probe::set(true, false);
                let buttons = egui::probe::take_menu_buttons();
                p.paths.clear();
                for t in ctx.probe_targets(&snap).iter().filter(|t| t.point.is_some()) {
                    for primary in [false, true] {
                        if (!primary || buttons.contains(&t.id)) && p.opened.insert((t.id, primary)) {
                            p.paths.push((vec![(t.id, primary)], None));
                        }
                    }
                }
                p.paths.reverse();
                p.phase = Phase::MenuNext;
            }
            Phase::MenuNext => {
                egui::Popup::close_all(ctx);
                let Some((path, poke)) = p.paths.pop() else {
                    egui::probe::set(true, true);
                    p.phase = Phase::TabDone;
                    return true;
                };
                (p.path, p.poke, p.settled, p.step, p.pass) = (path, poke, false, 0, pass + 3);
                // (Stdout only: where a run that hangs had got to.)
                println!("PROBE_AT tab=\"{}\" menus_left={} steps={:?} field={:?}", p.title(), p.paths.len(), p.path.len(), p.poke.as_ref().map(|f| &f.1));
                p.phase = Phase::MenuStep;
            }
            Phase::MenuStep if pass >= p.pass => {
                let (id, primary) = p.path[p.step];
                let Some((t, point)) = ctx.probe_targets(&snap).into_iter().find(|t| t.id == id).and_then(|t| t.point.map(|pt| (t, pt))) else {
                    p.phase = Phase::MenuNext;
                    return true;
                };
                if p.step == 0 {
                    p.opener = describe(&t);
                }
                let _ = (egui::probe::take_popups(), egui::probe::take_menu_buttons());
                click_at(point, primary, pass);
                p.step += 1;
                p.pass = pass + 7;
                if p.step == p.path.len() {
                    p.phase = Phase::MenuLook;
                }
            }
            Phase::MenuLook if pass >= p.pass => {
                let popups = egui::probe::take_popups();
                let buttons = egui::probe::take_menu_buttons();
                if let Some((menu, field)) = p.poke.clone() {
                    // (The pass of the click itself still drew the menu: look at the passes after it.)
                    if !p.settled {
                        (p.settled, p.pass) = (true, pass + 3);
                        return true;
                    }
                    p.tally.fields += 1;
                    if !popups.iter().any(|m| m.id == menu) {
                        p.tally.flagged += 1;
                        p.say(format!("PROBE_MENU tab=\"{}\" the menu of {} ({} deep) vanished when this in it was clicked: {field}", p.title(), p.opener, p.path.len() - 1));
                    }
                    p.phase = Phase::MenuNext;
                    return true;
                }
                let targets = ctx.probe_targets(&snap);
                if !popups.is_empty() {
                    p.tally.menus += 1;
                }
                for popup in &popups {
                    let items: Vec<&egui::probe::Target> = targets.iter().filter(|t| t.layer == popup.layer).collect();
                    for t in &items {
                        if opens_a_list(t) && p.flagged.insert((popup.id, t.id)) {
                            p.tally.flagged += 1;
                            p.say(format!("PROBE_MENU tab=\"{}\" the menu of {} ({} deep) holds a list of its own (it replaces the menu): {}", p.title(), p.opener, p.path.len(), describe(t)));
                        }
                        // A submenu inside it: its own turn, by the same clicks and then one on its button.
                        if buttons.contains(&t.id) && p.path.len() < 5 && p.opened.insert((t.id, true)) {
                            let mut deeper = p.path.clone();
                            deeper.push((t.id, true));
                            p.paths.push((deeper, None));
                        }
                    }
                    // Its fields get a click each (up to three), once per shape of menu.
                    let shape = {
                        use std::hash::{Hash, Hasher};
                        let mut h = std::collections::hash_map::DefaultHasher::new();
                        for t in &items {
                            (t.kind.map(|k| format!("{k:?}")), t.click, t.drag).hash(&mut h);
                        }
                        h.finish()
                    };
                    let fields: Vec<&&egui::probe::Target> = items.iter().filter(|t| is_field(t) && t.point.is_some() && !buttons.contains(&t.id)).collect();
                    if popup.closes_on_click && !fields.is_empty() && p.poked.insert(shape) {
                        for t in fields.iter().take(3) {
                            let mut deeper = p.path.clone();
                            deeper.push((t.id, true));
                            p.paths.push((deeper, Some((popup.id, describe(t)))));
                        }
                    }
                }
                p.phase = Phase::MenuNext;
            }
            // A picture of a panel with something to look at, beside the report.
            Phase::Picture => {
                let shot = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
                if let Some(image) = shot {
                    let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                    let name = p.title().replace(['/', ' '], "_");
                    let _ = image::save_buffer(p.dir.join(format!("{name}.png")), &rgba, image.size[0] as u32, image.size[1] as u32, image::ColorType::Rgba8);
                    p.tally = Tally::default();
                    p.phase = Phase::TabDone;
                } else if now >= p.until {
                    p.tally = Tally::default();
                    p.phase = Phase::TabDone;
                }
            }
            Phase::TabDone => {
                let t = p.tally;
                if t.covered + t.missed + t.other + t.flagged > 0 {
                    p.say(format!("PROBE tab=\"{}\" {}", p.title(), t.words()));
                    p.total.add(t);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                    (p.phase, p.until) = (Phase::Picture, now + 3.0);
                    return true;
                }
                if t.targets + t.menus + t.gone > 0 || p.total.targets + p.total.menus == 0 {
                    p.say(format!("PROBE tab=\"{}\" {}", p.title(), t.words()));
                }
                p.total.add(t);
                p.tab += 1;
                match p.tabs.get(p.tab).copied() {
                    Some(tab) => {
                        p.until = now + 0.8;
                        p.phase = Phase::Settle;
                        drop(guard);
                        if let Some(tab) = tab {
                            self.show_tab_anywhere(tab);
                        }
                    }
                    None => {
                        p.say(format!("PROBE_DONE tabs={} {}", p.tabs.len(), p.total.words()));
                        p.end("done");
                    }
                }
            }
            _ => {}
        }
        true
    }
}
