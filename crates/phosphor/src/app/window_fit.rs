//! The main window kept on its screen at start (Windows and Linux; the Mac places windows itself). Windows opens
//! each new window a step further down and right, and Phosphor's 1440 × 900 then reached below a 1080p screen: the
//! status bar and the bottom rows sat off the screen until the window was moved or maximized (found by the click
//! sweep, 2026-12-10). A window bigger than its screen is made to fit as well.

use eframe::egui;
use std::sync::atomic::{AtomicU32, Ordering};

/// Passes looked at so far; the look happens once, a few passes in (the window has its place by then).
static PASSES: AtomicU32 = AtomicU32::new(0);
const LOOK_AT: u32 = 4;
/// Room left for a taskbar along the screen's bottom, in points.
const TASKBAR: f32 = 48.0;

/// Where a window (x, y, width, height, in pixels) should be to sit whole on a screen with `usable` pixels of
/// height: None when it's fine where it is. The size only shrinks, and only when the screen is smaller.
pub(crate) fn fitted(window: (f32, f32, f32, f32), screen: (f32, f32, f32, f32), usable: f32) -> Option<(f32, f32, f32, f32)> {
    let (x, y, w, h) = window;
    let (sx, sy, sw, _) = screen;
    let (w2, h2) = (w.min(sw), h.min(usable));
    let x2 = x.min(sx + sw - w2).max(sx);
    let y2 = y.min(sy + usable - h2).max(sy);
    let moved = (x2 - x).abs() > 1.0 || (y2 - y).abs() > 1.0 || (w2 - w).abs() > 1.0 || (h2 - h).abs() > 1.0;
    moved.then_some((x2, y2, w2, h2))
}

/// Once, shortly after start: the main window moved (and shrunk if it must be) onto its screen.
pub(crate) fn keep_on_screen(ctx: &egui::Context) {
    if cfg!(any(target_os = "macos", target_arch = "wasm32")) || PASSES.load(Ordering::Relaxed) > LOOK_AT {
        return;
    }
    if PASSES.fetch_add(1, Ordering::Relaxed) + 1 != LOOK_AT {
        return;
    }
    let (outer, inner, big, native) = ctx.input(|i| {
        let v = i.viewport();
        (v.outer_rect, v.inner_rect, v.maximized == Some(true) || v.fullscreen == Some(true) || v.minimized == Some(true), v.native_pixels_per_point.unwrap_or(1.0))
    });
    let (Some(outer), Some(inner)) = (outer, inner) else {
        // Not known yet: look again next pass.
        PASSES.store(LOOK_AT - 1, Ordering::Relaxed);
        return;
    };
    if big {
        return;
    }
    let ppp = ctx.pixels_per_point();
    let all = crate::screens::displays();
    let corner = ((outer.left() * ppp).round() as i32 + 16, (outer.top() * ppp).round() as i32 + 16);
    let on = crate::screens::display_of_px(&all, corner.0, corner.1).or_else(|| crate::screens::display_of_window(&all, ctx));
    let Some(d) = all.iter().find(|d| Some(d.id) == on).or_else(|| all.iter().find(|d| d.main)) else { return };
    let screen = (d.at_px.0 as f32, d.at_px.1 as f32, d.pixels.0 as f32, d.pixels.1 as f32);
    let window = (outer.left() * ppp, outer.top() * ppp, outer.width() * ppp, outer.height() * ppp);
    let Some((x, y, w, h)) = fitted(window, screen, screen.3 - TASKBAR * native) else { return };
    log::info!("the window reached off its screen: moved to {x:.0},{y:.0}, {w:.0}×{h:.0} px");
    // (The size asked for is the inside's: the frame around it stays as it is.)
    let frame = outer.size() - inner.size();
    let size = egui::vec2(w / ppp, h / ppp) - frame;
    if (size - inner.size()).length() > 1.0 {
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
    }
    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x / ppp, y / ppp)));
}

#[cfg(test)]
mod tests {
    use super::fitted;

    #[test]
    fn a_window_below_the_screen_moves_up() {
        // The PC it was found on: a 3840 × 2160 screen, the window at 441,441 and 2906 × 1871.
        let got = fitted((441.0, 441.0, 2906.0, 1871.0), (0.0, 0.0, 3840.0, 2160.0), 2064.0).unwrap();
        assert_eq!(got, (441.0, 193.0, 2906.0, 1871.0));
    }

    #[test]
    fn a_window_that_fits_stays() {
        assert_eq!(fitted((100.0, 50.0, 1440.0, 900.0), (0.0, 0.0, 1920.0, 1080.0), 1032.0), None);
    }

    #[test]
    fn a_window_bigger_than_the_screen_shrinks_onto_it() {
        let got = fitted((200.0, 100.0, 1460.0, 940.0), (0.0, 0.0, 1366.0, 768.0), 720.0).unwrap();
        assert_eq!(got, (0.0, 0.0, 1366.0, 720.0));
    }

    #[test]
    fn a_second_screen_keeps_its_window() {
        // To the left of the main one: the window stays on it.
        let got = fitted((-1000.0, 600.0, 1440.0, 900.0), (-1920.0, 0.0, 1920.0, 1080.0), 1032.0).unwrap();
        assert_eq!(got, (-1440.0, 132.0, 1440.0, 900.0));
    }
}
