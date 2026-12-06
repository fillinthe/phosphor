//! The stage photo in the Mapping Studio: a photo of the real stage behind the slices, to line them up with or trace
//! over. Never on the outputs. It's a row of its own in the tree (eye, how strongly it shows, right-click for more);
//! picked there, it gets a frame on the canvas: drag inside to move it, a corner to size it (its shape kept, Shift =
//! free). Owner, 2026-12-05: "it just stretches it now… it should be an element of the layer panel to the left".

use super::*;

/// Temp data: the output whose stage photo is picked (its frame shows on the canvas).
fn picked_key() -> egui::Id {
    egui::Id::new("studio_stage_photo_picked")
}

/// Is `output`'s stage photo the thing picked in the Studio?
pub(crate) fn is_picked(ctx: &egui::Context, output: u64) -> bool {
    ctx.data(|d| d.get_temp::<u64>(picked_key())) == Some(output)
}

fn set_picked(ctx: &egui::Context, output: Option<u64>) {
    ctx.data_mut(|d| match output {
        Some(o) => {
            d.insert_temp(picked_key(), o);
        }
        None => {
            d.remove_temp::<u64>(picked_key());
        }
    });
}

/// The photo's row in the tree (only when there is one), or a "+ Photo" button beside "+ Slice".
pub(crate) fn tree_row(ui: &mut egui::Ui, o: &mut phosphor_engine::OutputConfig, selected_surface: &mut Option<u64>) {
    if o.stage_photo.is_empty() {
        return;
    }
    // A slice picked since: the photo isn't any more.
    if selected_surface.is_some() && is_picked(ui.ctx(), o.id) {
        set_picked(ui.ctx(), None);
    }
    let picked = is_picked(ui.ctx(), o.id);
    let mut shown = !o.stage_photo_hidden;
    let (opacity, locked) = (&mut o.stage_photo_opacity, &mut o.stage_photo_locked);
    let r = super::slice_tree::layer_row(ui, 14.0, picked, icon::IMAGE, "Stage photo", Some(crate::theme::weak()), &mut shown, |ui| {
        Level::percent(opacity, "").default(0.5).width(super::slice_tree::FADE_W).tip("How strongly the stage photo shows (only here, never on the output)").show(ui);
        let glyph = if *locked { icon::LOCK } else { icon::LOCK_OPEN };
        crate::ui::icon_toggle(ui, locked, glyph).on_hover_text("Locked: no frame to drag on the canvas");
    });
    o.stage_photo_hidden = !shown;
    if r.clicked() {
        set_picked(ui.ctx(), if picked { None } else { Some(o.id) });
        *selected_surface = None;
    }
    let r = r.on_hover_text("A photo of the real stage, behind the slices: click to move and size it on the canvas. Never on the output.");
    let rect = &mut o.stage_photo_rect;
    let (id, path_empty) = (o.id, &mut o.stage_photo);
    r.context_menu(|ui| {
        if crate::ui::command(ui, label(icon::ARROWS_OUT, "Fill the output")).clicked() {
            *rect = [0.0, 0.0, 1.0, 1.0];
            ui.close();
        }
        if crate::ui::command(ui, label(icon::FOLDER_OPEN, "Another photo…")).clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(super::mapping::PICK_STAGE_PHOTO), id));
            ui.close();
        }
        if danger_button(ui, label(icon::X, "Remove the photo")).clicked() {
            path_empty.clear();
            set_picked(ui.ctx(), None);
            ui.close();
        }
    });
}

/// "+ Photo" (for the row of + buttons under the tree): choose a stage photo when there's none.
pub(crate) fn add_button(ui: &mut egui::Ui, o: &phosphor_engine::OutputConfig) {
    if o.stage_photo.is_empty() && crate::ui::small_command(ui, icon::IMAGE).on_hover_text("Add a stage photo: a photo of the real stage to line slices up with or trace (only here, never on the output)").clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(super::mapping::PICK_STAGE_PHOTO), o.id));
    }
}

/// Where the photo is on screen, given the output's frame.
fn on_screen(frame: egui::Rect, r: [f32; 4]) -> egui::Rect {
    egui::Rect::from_min_size(frame.min + egui::vec2(r[0] * frame.width(), r[1] * frame.height()), egui::vec2(r[2] * frame.width(), r[3] * frame.height()))
}

/// Paints the photo over the output (unless hidden).
pub(crate) fn paint(p: &egui::Painter, frame: egui::Rect, o: &phosphor_engine::OutputConfig, tex: Option<egui::TextureId>) {
    let Some(t) = tex.filter(|_| !o.stage_photo.is_empty() && !o.stage_photo_hidden) else { return };
    p.image(t, on_screen(frame, o.stage_photo_rect), FULL_UV, crate::theme::over_picture((o.stage_photo_opacity.clamp(0.0, 1.0) * 255.0) as u8));
}

/// The picked photo's frame and handles (after the slices' handles, so they win while it's picked). The first time
/// it's picked a photo still filling the output takes its own shape (fitted inside the output).
pub(crate) fn handles(ui: &mut egui::Ui, key: egui::Id, frame: egui::Rect, o: &mut phosphor_engine::OutputConfig, tex: Option<egui::TextureId>) {
    if o.stage_photo.is_empty() || o.stage_photo_hidden || o.stage_photo_locked || !is_picked(ui.ctx(), o.id) {
        return;
    }
    let photo_aspect = tex.and_then(|t| ui.ctx().tex_manager().read().meta(t).map(|m| m.size[0] as f32 / m.size[1].max(1) as f32));
    if let Some(a) = photo_aspect
        && o.stage_photo_rect == [0.0, 0.0, 1.0, 1.0]
    {
        o.stage_photo_rect = fitted(a, frame.width() / frame.height().max(1.0));
    }
    let r = &mut o.stage_photo_rect;
    let shown = on_screen(frame, *r);
    let body = ui.interact(shown, key.with("photo_body"), Sense::drag()).on_hover_cursor(egui::CursorIcon::Grab);
    if body.dragged() {
        let d = body.drag_delta();
        r[0] += d.x / frame.width();
        r[1] += d.y / frame.height();
    }
    let free = ui.input(|i| i.modifiers.shift);
    let corners = [shown.left_top(), shown.right_top(), shown.right_bottom(), shown.left_bottom()];
    for (i, at) in corners.into_iter().enumerate() {
        let mut d = [0.0f32; 2];
        super::mapping::point_handle(ui, key.with(("photo_corner", i)), at, frame, accent(), true, &mut d);
        if d != [0.0, 0.0] {
            *r = resized(*r, i, d, free);
        }
    }
    ui.painter().rect_stroke(on_screen(frame, *r), 0.0, Stroke::new(1.5, accent()), StrokeKind::Outside);
}

/// The photo fitted inside the output with its own shape (`photo` and `output` = width / height), centred.
fn fitted(photo: f32, output: f32) -> [f32; 4] {
    if photo > output {
        let h = output / photo;
        [0.0, (1.0 - h) / 2.0, 1.0, h]
    } else {
        let w = photo / output;
        [(1.0 - w) / 2.0, 0.0, w, 1.0]
    }
}

/// `r` with corner `corner` (0 top-left, clockwise) moved by `d`, the opposite corner staying put; its shape kept
/// unless `free`. Never smaller than 2% a side.
fn resized(r: [f32; 4], corner: usize, d: [f32; 2], free: bool) -> [f32; 4] {
    let (left, top, right, bottom) = (r[0], r[1], r[0] + r[2], r[1] + r[3]);
    let (mut l, mut t, mut rt, mut b) = (left, top, right, bottom);
    match corner {
        0 => (l, t) = (l + d[0], t + d[1]),
        1 => (rt, t) = (rt + d[0], t + d[1]),
        2 => (rt, b) = (rt + d[0], b + d[1]),
        _ => (l, b) = (l + d[0], b + d[1]),
    }
    let mut w = (rt - l).max(0.02);
    let mut h = (b - t).max(0.02);
    if !free {
        // The shape kept: the side that moved most decides.
        let k = r[2] / r[3].max(1e-6);
        if (w / r[2] - 1.0).abs() >= (h / r[3] - 1.0).abs() {
            h = w / k;
        } else {
            w = h * k;
        }
    }
    // Grow away from the fixed corner.
    match corner {
        0 => [right - w, bottom - h, w, h],
        1 => [left, bottom - h, w, h],
        2 => [left, top, w, h],
        _ => [right - w, top, w, h],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_photo_is_fitted_with_its_own_shape() {
        assert_eq!(super::fitted(2.0, 2.0), [0.0, 0.0, 1.0, 1.0]);
        let r = super::fitted(1.0, 2.0);
        assert!((r[2] - 0.5).abs() < 1e-6 && (r[0] - 0.25).abs() < 1e-6, "a square photo on a wide output: half as wide, centred");
    }

    #[test]
    fn a_corner_sizes_it_and_keeps_its_shape() {
        let r = [0.25, 0.25, 0.5, 0.25];
        let out = super::resized(r, 2, [0.1, 0.0], false);
        assert!((out[2] - 0.6).abs() < 1e-6 && (out[3] - 0.3).abs() < 1e-6, "{out:?}");
        assert_eq!([out[0], out[1]], [0.25, 0.25], "the opposite corner stays put");
        let free = super::resized(r, 2, [0.1, 0.0], true);
        assert!((free[3] - 0.25).abs() < 1e-6, "Shift: free");
        let tl = super::resized(r, 0, [-0.1, 0.0], false);
        assert!((tl[0] + tl[2] - 0.75).abs() < 1e-6 && (tl[1] + tl[3] - 0.5).abs() < 1e-6, "from the top-left the bottom-right stays");
    }
}
