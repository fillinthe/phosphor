//! Rulers and guides on the Studio canvas (MadMapper's way): rulers along the top and left in output pixels; drag
//! out of one to drop a guide, drag a guide to move it, drag it off the output (or right-click) to remove it. Snap
//! lands on guides before the grid. Editor only: never on the outputs.

use super::*;

/// Ruler thickness, points.
const RULER: f32 = 16.0;

/// A tick spacing (output pixels) that leaves at least 60 points between labels.
fn step_for(pixels_per_point: f32) -> f32 {
    [10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2500.0].into_iter().find(|s| s / pixels_per_point >= 60.0).unwrap_or(5000.0)
}

/// The rulers over `area` and the guides over `frame` (the output on screen; `size` = the output in pixels).
pub(crate) fn rulers_and_guides(ui: &mut egui::Ui, key: egui::Id, area: egui::Rect, frame: egui::Rect, o: &mut phosphor_engine::OutputConfig, size: (u32, u32)) {
    let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let p = ui.painter().clone();
    let line = crate::theme::line();
    let words = crate::theme::weak();
    let top = egui::Rect::from_min_max(egui::pos2(area.left() + RULER, area.top()), egui::pos2(area.right(), area.top() + RULER));
    let left = egui::Rect::from_min_max(egui::pos2(area.left(), area.top() + RULER), egui::pos2(area.left() + RULER, area.bottom()));
    for r in [top, left] {
        p.rect_filled(r, 0.0, ui.visuals().extreme_bg_color);
    }
    let font = egui::FontId::proportional(9.0);
    // Top ruler: x in output pixels.
    let step = step_for(w / frame.width());
    let mut x = 0.0;
    while x <= w {
        let sx = frame.left() + x / w * frame.width();
        if sx >= top.left() && sx <= top.right() {
            p.vline(sx, egui::Rangef::new(top.bottom() - 6.0, top.bottom()), egui::Stroke::new(1.0, line));
            p.text(egui::pos2(sx + 2.0, top.top() + 1.0), egui::Align2::LEFT_TOP, format!("{x:.0}"), font.clone(), words);
        }
        x += step;
    }
    let step = step_for(h / frame.height());
    let mut y = 0.0;
    while y <= h {
        let sy = frame.top() + y / h * frame.height();
        if sy >= left.top() && sy <= left.bottom() {
            p.hline(egui::Rangef::new(left.right() - 6.0, left.right()), sy, egui::Stroke::new(1.0, line));
            p.text(egui::pos2(left.left() + 1.0, sy + 1.0), egui::Align2::LEFT_TOP, format!("{y:.0}"), font.clone(), words);
        }
        y += step;
    }
    let to_out = |pos: egui::Pos2| [(pos.x - frame.left()) / frame.width(), (pos.y - frame.top()) / frame.height()];
    let guide_colour = crate::theme::accent();
    // Out of a ruler: a new guide (top ruler → a horizontal one, left ruler → a vertical one).
    for (r, vertical) in [(top, false), (left, true)] {
        let resp = ui.interact(r, key.with(("ruler", vertical)), Sense::drag()).on_hover_text("Drag into the canvas to place a guide");
        if let Some(pos) = resp.interact_pointer_pos().filter(|_| resp.dragged()) {
            if vertical {
                p.vline(pos.x, frame.y_range(), egui::Stroke::new(1.0, guide_colour));
            } else {
                p.hline(frame.x_range(), pos.y, egui::Stroke::new(1.0, guide_colour));
            }
        }
        if resp.drag_stopped()
            && let Some(pos) = resp.interact_pointer_pos().filter(|pos| frame.contains(*pos))
        {
            let q = to_out(pos);
            o.guides.push((vertical, if vertical { q[0] } else { q[1] }));
        }
    }
    // The guides: drag to move, off the output to remove; right-click to remove.
    let mut remove = None;
    let mut clear = false;
    for (k, g) in o.guides.iter_mut().enumerate() {
        let (vertical, at) = *g;
        let r = if vertical {
            let sx = frame.left() + at * frame.width();
            egui::Rect::from_min_max(egui::pos2(sx - 3.0, frame.top()), egui::pos2(sx + 3.0, frame.bottom()))
        } else {
            let sy = frame.top() + at * frame.height();
            egui::Rect::from_min_max(egui::pos2(frame.left(), sy - 3.0), egui::pos2(frame.right(), sy + 3.0))
        };
        let resp = ui.interact(r, key.with(("guide", k)), Sense::click_and_drag()).on_hover_cursor(if vertical { egui::CursorIcon::ResizeHorizontal } else { egui::CursorIcon::ResizeVertical });
        if let Some(pos) = resp.interact_pointer_pos().filter(|_| resp.dragged()) {
            let q = to_out(pos);
            g.1 = if vertical { q[0] } else { q[1] };
        }
        if resp.drag_stopped() && !(0.0..=1.0).contains(&g.1) {
            remove = Some(k);
        }
        let lit = resp.hovered() || resp.dragged();
        let stroke = egui::Stroke::new(if lit { 2.0 } else { 1.0 }, guide_colour);
        if vertical {
            p.vline(frame.left() + g.1 * frame.width(), frame.y_range(), stroke);
        } else {
            p.hline(frame.x_range(), frame.top() + g.1 * frame.height(), stroke);
        }
        let px = g.1 * if vertical { w } else { h };
        let resp = resp.on_hover_text(format!("Guide at {px:.0} px · drag to move, off the output to remove · right-click for more"));
        resp.context_menu(|ui| {
            if crate::ui::command(ui, label(icon::X, "Remove this guide")).clicked() {
                remove = Some(k);
                ui.close();
            }
            if crate::ui::command(ui, label(icon::TRASH, "Remove all guides")).clicked() {
                clear = true;
                ui.close();
            }
        });
    }
    if clear {
        o.guides.clear();
    } else if let Some(k) = remove {
        o.guides.remove(k);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ticks_stay_readable() {
        assert_eq!(super::step_for(1.0), 100.0);
        assert_eq!(super::step_for(10.0), 1000.0);
        assert_eq!(super::step_for(0.25), 25.0);
    }
}
