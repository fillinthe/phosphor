//! Projection mapping editor.

use super::*;

/// One draggable point on the mapping canvas. Returns its response; `delta` gets the drag in
/// output units (0..1).
/// An output's mapping switch, the same words and tip everywhere (Mapping, the Studio's tree and properties, the
/// output's menu): on = the output shows only its slices; off = the whole picture, unmapped.
pub(crate) fn mapping_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    crate::ui::toggle(ui, on, label(icon::PROJECTOR_SCREEN, "Mapping on")).on_hover_text("On: this output shows only its slices. Off: the whole picture, unmapped")
}

pub(crate) fn point_handle(ui: &mut egui::Ui, id: egui::Id, at: egui::Pos2, frame: egui::Rect, color: Color32, square: bool, delta: &mut [f32; 2]) -> egui::Response {
    let r = ui.interact(egui::Rect::from_center_size(at, egui::vec2(18.0, 18.0)), id, Sense::click_and_drag());
    if r.dragged() {
        let d = r.drag_delta();
        *delta = [d.x / frame.width(), d.y / frame.height()];
    }
    let active = r.hovered() || r.dragged();
    let fill = if active { Color32::WHITE } else { color };
    if square {
        ui.painter().rect_filled(egui::Rect::from_center_size(at, egui::vec2(10.0, 10.0)), 2.0, fill);
    } else {
        ui.painter().circle(at, if active { 7.0 } else { 5.0 }, fill, Stroke::new(1.5, Color32::BLACK));
    }
    r
}

/// A bezier handle's end: a small hollow dot (points are filled), dragged like a point.
fn bezier_handle(ui: &mut egui::Ui, id: egui::Id, at: egui::Pos2, frame: egui::Rect, color: Color32, delta: &mut [f32; 2]) -> egui::Response {
    let r = ui.interact(egui::Rect::from_center_size(at, egui::vec2(14.0, 14.0)), id, Sense::drag());
    if r.dragged() {
        let d = r.drag_delta();
        *delta = [d.x / frame.width(), d.y / frame.height()];
    }
    let c = if r.hovered() || r.dragged() { Color32::WHITE } else { color };
    ui.painter().circle(at, 4.0, Color32::BLACK, Stroke::new(1.5, c));
    r
}

/// The selected slice's (or mask's) transform box: the box round it, a handle outside each side (drag that side, the other stays),
/// one outside each corner (scale evenly from the opposite corner; Alt: from the center) and one above the top (turn
/// it round its center). Its own corner / mesh points still move one at a time. Returns true when it changed it.
fn transform_box(ui: &mut egui::Ui, id: egui::Id, frame: egui::Rect, s: &mut impl phosphor_engine::mapping::CanvasShape, color: Color32) -> bool {
    let (lo, hi) = s.bounds();
    let (w, h) = (hi[0] - lo[0], hi[1] - lo[1]);
    if !(w.is_finite() && h.is_finite()) {
        return false;
    }
    let to_screen = |p: [f32; 2]| egui::pos2(frame.left() + p[0] * frame.width(), frame.top() + p[1] * frame.height());
    let rect = egui::Rect::from_min_max(to_screen(lo), to_screen(hi));
    let faint = color.gamma_multiply(0.45);
    ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, faint), egui::StrokeKind::Middle);
    let alt = ui.input(|i| i.modifiers.alt);
    let centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    const OUT: f32 = 14.0;
    // A handle that would land off the canvas (a slice filling the output) goes just inside the slice instead.
    let visible = ui.clip_rect().shrink(6.0);
    let place = |outside: egui::Pos2, inside: egui::Pos2| if visible.contains(outside) { outside } else { inside };
    let mut changed = false;
    // Never smaller than a sliver (and never turned inside out).
    let factor = |from: f32, to: f32| if from.abs() < 1e-5 { 1.0 } else { (to / from).max(0.01 / from.abs()) };
    // Sides: (screen point, which side: 0 left, 1 right, 2 top, 3 bottom).
    let (dx, dy) = (egui::vec2(OUT, 0.0), egui::vec2(0.0, OUT));
    let sides = [
        (place(rect.left_center() - dx, rect.left_center() + dx), 0),
        (place(rect.right_center() + dx, rect.right_center() - dx), 1),
        (place(rect.center_top() - dy, rect.center_top() + dy), 2),
        (place(rect.center_bottom() + dy, rect.center_bottom() - dy), 3),
    ];
    for (at, side) in sides {
        let mut d = [0.0, 0.0];
        let r = side_handle(ui, id.with(("box_side", side)), at, side < 2, frame, faint, &mut d);
        if d != [0.0, 0.0] {
            match side {
                0 => s.scale_about(if alt { centre } else { [hi[0], 0.0] }, factor(if alt { w / 2.0 } else { w }, if alt { w / 2.0 - d[0] } else { w - d[0] }), 1.0),
                1 => s.scale_about(if alt { centre } else { [lo[0], 0.0] }, factor(if alt { w / 2.0 } else { w }, if alt { w / 2.0 + d[0] } else { w + d[0] }), 1.0),
                2 => s.scale_about(if alt { centre } else { [0.0, hi[1]] }, 1.0, factor(if alt { h / 2.0 } else { h }, if alt { h / 2.0 - d[1] } else { h - d[1] })),
                _ => s.scale_about(if alt { centre } else { [0.0, lo[1]] }, 1.0, factor(if alt { h / 2.0 } else { h }, if alt { h / 2.0 + d[1] } else { h + d[1] })),
            }
            changed = true;
        }
        r.on_hover_text("Drag this side (the opposite side stays) · Alt: both sides");
    }
    // Corners: scale evenly, from the opposite corner (or the center with Alt).
    let corners = [(rect.left_top(), [-1.0f32, -1.0f32]), (rect.right_top(), [1.0, -1.0]), (rect.right_bottom(), [1.0, 1.0]), (rect.left_bottom(), [-1.0, 1.0])];
    for (k, (at, dir)) in corners.into_iter().enumerate() {
        // (Inside, further in: clear of the slice's own corner handle.)
        let at = place(at + egui::vec2(dir[0], dir[1]) * (OUT * 0.75), at - egui::vec2(dir[0], dir[1]) * (OUT * 1.5));
        let mut d = [0.0, 0.0];
        let r = point_handle(ui, id.with(("box_corner", k)), at, frame, faint, true, &mut d);
        if d != [0.0, 0.0] {
            // How far the corner moved outwards, along the box's diagonal (in output widths, aspect left out).
            let diag = (w * w + h * h).sqrt().max(1e-5);
            let along = (d[0] * dir[0] * w + d[1] * dir[1] * h) / diag;
            let half = if alt { 0.5 } else { 1.0 };
            let k = factor(diag * half, diag * half + along);
            let anchor = if alt { centre } else { [if dir[0] < 0.0 { hi[0] } else { lo[0] }, if dir[1] < 0.0 { hi[1] } else { lo[1] }] };
            s.scale_about(anchor, k, k);
            changed = true;
        }
        r.on_hover_text("Drag to scale evenly (the opposite corner stays) · Alt: from the center");
    }
    // Turn: a round handle above the top, joined to it.
    let above = rect.center_top() - egui::vec2(0.0, OUT + 22.0);
    let knob = place(above, rect.center_top() + egui::vec2(0.0, OUT + 22.0));
    let stem = if knob == above { rect.center_top() - dy } else { rect.center_top() + dy };
    ui.painter().line_segment([stem, knob], Stroke::new(1.0, faint));
    let r = ui.interact(egui::Rect::from_center_size(knob, egui::vec2(18.0, 18.0)), id.with("box_turn"), Sense::drag());
    let lit = r.hovered() || r.dragged();
    ui.painter().circle(knob, if lit { 7.0 } else { 5.5 }, if lit { Color32::WHITE } else { Color32::BLACK }, Stroke::new(1.5, faint));
    if r.dragged()
        && let Some(now) = r.interact_pointer_pos()
    {
        let c = to_screen(centre);
        let before = now - r.drag_delta() - c;
        let after = now - c;
        let turn = after.y.atan2(after.x) - before.y.atan2(before.x);
        if turn.abs() > 1e-5 {
            s.rotate_about(centre, turn, frame.width() / frame.height().max(1.0));
            changed = true;
        }
    }
    r.on_hover_text("Drag to turn the slice round its center");
    changed
}

/// A slice or mask moved by its transform: where it is right now, dashed (its handles stay on the shape as drawn).
/// Repaints while it's animated.
fn now_outline<S: phosphor_engine::mapping::CanvasShape>(ui: &egui::Ui, frame: egui::Rect, t: &phosphor_engine::mapping::ShapeTransform, mut shape: S, outline: impl Fn(&S) -> Vec<[f32; 2]>, color: Color32) {
    if t.is_identity() {
        return;
    }
    t.apply(&mut shape, &crate::ui::mod_inputs(ui), frame.width() / frame.height().max(1.0));
    let to_screen = |p: [f32; 2]| egui::pos2(frame.left() + p[0] * frame.width(), frame.top() + p[1] * frame.height());
    let mut line: Vec<egui::Pos2> = outline(&shape).into_iter().map(to_screen).collect();
    if let Some(first) = line.first().copied() {
        line.push(first);
        ui.painter().extend(egui::Shape::dashed_line(&line, Stroke::new(1.5, color), 6.0, 4.0));
    }
    if t.is_animated() {
        ui.ctx().request_repaint();
    }
}

/// A side handle of the transform box: a short bar along that side.
fn side_handle(ui: &mut egui::Ui, id: egui::Id, at: egui::Pos2, upright: bool, frame: egui::Rect, color: Color32, delta: &mut [f32; 2]) -> egui::Response {
    let size = if upright { egui::vec2(8.0, 22.0) } else { egui::vec2(22.0, 8.0) };
    let r = ui.interact(egui::Rect::from_center_size(at, size + egui::vec2(6.0, 6.0)), id, Sense::drag());
    if r.dragged() {
        let d = r.drag_delta();
        *delta = [d.x / frame.width(), d.y / frame.height()];
    }
    let lit = r.hovered() || r.dragged();
    ui.painter().rect_filled(egui::Rect::from_center_size(at, size), 2.0, if lit { Color32::WHITE } else { color });
    r
}

pub(crate) const MASK_COLOR: Color32 = crate::theme::MASK;

/// Draws every surface (corners or mesh grid) and mask over `frame` (the rect the output occupies
/// on screen) with draggable handles, and applies drags. Shared by the Mapping panel and the
/// output window's edit mode. Returns true if anything was touched.
pub fn mapping_handles(ui: &mut egui::Ui, frame: egui::Rect, mapping: &mut Mapping, selected: &mut Option<u64>, labels: bool) -> bool {
    let to_screen = |p: [f32; 2]| egui::pos2(frame.left() + p[0] * frame.width(), frame.top() + p[1] * frame.height());
    let mut touched = false;
    let many = super::mapping_points::selected_slices(ui.ctx(), *selected);
    let shift = ui.input(|i| i.modifiers.shift);
    let mut group_move: Option<[f32; 2]> = None;
    let mut clicked: Option<u64> = None;
    // Slices and masks in a group or layout that's off or faded out aren't drawn (unless selected): only what's
    // showing gets in the way.
    let hidden: Vec<u64> = mapping.surfaces.iter().filter(|s| s.group.is_some() && !mapping.group_mix(s.group).0).map(|s| s.id).chain(mapping.masks.iter().filter(|m| m.group.is_some() && !mapping.group_mix(m.group).0).map(|m| m.id)).filter(|id| *selected != Some(*id) && !many.contains(id)).collect();
    for s in mapping.surfaces.iter_mut().filter(|s| !hidden.contains(&s.id)) {
        let is_selected = *selected == Some(s.id) || many.contains(&s.id);
        let base = if s.enabled { accent() } else { crate::theme::faint() };
        let line = if is_selected { Stroke::new(2.0, base) } else { Stroke::new(1.0, base.gamma_multiply(0.55)) };
        let id = ui.id().with(("surface", s.id));
        now_outline(ui, frame, &s.transform, s.clone(), |s| s.outline(12), base);
        // Outline: the corner quad, the curved edges, or the mesh's curved grid lines.
        match &s.mesh {
            Some(m) => {
                let steps = 24;
                for j in 0..=m.rows {
                    let t = j as f32 / m.rows as f32;
                    let pts: Vec<egui::Pos2> = (0..=steps).map(|k| to_screen(s.warp_at(k as f32 / steps as f32, t))).collect();
                    ui.painter().add(egui::Shape::line(pts, if j == 0 || j == m.rows { line } else { Stroke::new(1.0, base.gamma_multiply(0.35)) }));
                }
                for i in 0..=m.cols {
                    let u = i as f32 / m.cols as f32;
                    let pts: Vec<egui::Pos2> = (0..=steps).map(|k| to_screen(s.warp_at(u, k as f32 / steps as f32))).collect();
                    ui.painter().add(egui::Shape::line(pts, if i == 0 || i == m.cols { line } else { Stroke::new(1.0, base.gamma_multiply(0.35)) }));
                }
            }
            // A line slice draws its own polyline below; its corners aren't used.
            None if s.line.is_some() => {}
            // A 3D model: a light wireframe of what it covers on the output.
            None if s.model.is_some() => {
                if let Some(m) = &s.model {
                    let aspect = frame.width() / frame.height().max(1.0);
                    let tris = m.wireframe(aspect);
                    let step = (tris.len() / 3 / 600).max(1);
                    for t in tris.chunks_exact(3).step_by(step) {
                        let pts: Vec<egui::Pos2> = t.iter().map(|v| to_screen([v[0], v[1]])).collect();
                        ui.painter().add(egui::Shape::closed_line(pts, Stroke::new(1.0, base.gamma_multiply(0.35))));
                    }
                }
            }
            None => {
                let pts: Vec<egui::Pos2> = if s.bend.is_some() { s.outline(24).into_iter().map(to_screen).collect() } else { s.corners.iter().map(|c| to_screen(*c)).collect() };
                ui.painter().add(egui::Shape::closed_line(pts, line));
            }
        }
        let mut d = [0.0, 0.0];
        let base = if s.locked { crate::theme::faint() } else { base };
        let r = point_handle(ui, id.with("move"), to_screen(s.center()), frame, base, true, &mut d);
        if r.clicked() || (r.drag_started() && !many.contains(&s.id)) {
            clicked = Some(s.id);
            super::mapping_points::select_point(ui.ctx(), None);
            touched = true;
        }
        if s.locked {
            d = [0.0, 0.0];
        }
        if d != [0.0, 0.0] {
            // Dragging one of several selected slices moves them all (after this loop).
            if many.len() > 1 && many.contains(&s.id) {
                group_move = Some(d);
            } else {
                s.translate(d[0], d[1]);
            }
            touched = true;
        }
        r.on_hover_text("Drag to move the whole slice · Shift-click to select several");
        // Line points, mesh points, or the four corners.
        if let Some(l) = &s.line {
            let pts: Vec<egui::Pos2> = l.points.iter().map(|p| to_screen(*p)).collect();
            ui.painter().add(egui::Shape::line(pts, line));
        }
        let locked = s.locked;
        let sid = s.id;
        let picked = super::mapping_points::selected_point(ui.ctx()).filter(|(p, _)| *p == sid).map(|(_, i)| i);
        // Mesh points bent by hand get a Straighten item.
        let bent: Vec<bool> = match (&s.line, &s.mesh) {
            (None, Some(m)) => (0..m.points.len()).map(|k| m.has_handles(k)).collect(),
            _ => Vec::new(),
        };
        let mut straighten = None;
        let points = if locked { Vec::new() } else { super::mapping_points::points_mut(s) };
        for (i, p) in points.into_iter().enumerate() {
            let mut d = [0.0, 0.0];
            let r = point_handle(ui, id.with(i), to_screen(*p), frame, base, false, &mut d);
            if bent.get(i).copied().unwrap_or(false) {
                r.clone().right_menu(|ui| {
                    if crate::ui::command(ui, "Straighten").on_hover_text("This point's handles back to the automatic smooth curve").clicked() {
                        straighten = Some(i);
                        ui.close();
                    }
                });
            }
            if r.clicked() || r.drag_started() {
                *selected = Some(sid);
                super::mapping_points::select_point(ui.ctx(), Some((sid, i)));
                touched = true;
            }
            // The selected point (Tab moves it on; arrows nudge it).
            if picked == Some(i) && is_selected {
                ui.painter().circle_stroke(to_screen(*p), 10.0, Stroke::new(2.0, Color32::WHITE));
            }
            p[0] += d[0];
            p[1] += d[1];
            touched |= d != [0.0, 0.0];
        }
        if let (Some(k), Some(m)) = (straighten, s.mesh.as_mut()) {
            m.reset_handles(k);
            touched = true;
        }
        // Mesh handles (the selected mesh point): across and down, a tip each side; dragging one bends the mesh's
        // curve through the point (the other side mirrors it).
        if is_selected
            && !locked
            && s.line.is_none()
            && let (Some(k), Some(m)) = (picked, s.mesh.as_mut())
            && k < m.points.len()
        {
            let p = m.points[k];
            let dirs = m.direction(k);
            for (dir, m_dir) in dirs.iter().enumerate() {
                for sign in [1.0f32, -1.0] {
                    let tip = [p[0] + m_dir[0] * sign / 3.0, p[1] + m_dir[1] * sign / 3.0];
                    ui.painter().line_segment([to_screen(p), to_screen(tip)], Stroke::new(1.0, base.gamma_multiply(0.6)));
                    let mut d = [0.0, 0.0];
                    let hr = bezier_handle(ui, id.with(("mesh_handle", k, dir, sign as i8)), to_screen(tip), frame, base, &mut d);
                    if d != [0.0, 0.0] {
                        m.set_direction(k, dir, [(tip[0] + d[0] - p[0]) * 3.0 * sign, (tip[1] + d[1] - p[1]) * 3.0 * sign]);
                        touched = true;
                    }
                    hr.on_hover_text("Drag to bend the mesh through this point (the other side mirrors it). Right-click the point › Straighten to undo.");
                }
            }
        }
        // Curved edges (selected slice): two handles per edge, each joined to its corner.
        if is_selected
            && !locked
            && s.line.is_none()
            && s.model.is_none()
            && let Some(mut b) = s.bend
        {
            let corners = s.corners;
            for k in 0..8 {
                let at = b.handle_at(&corners, k);
                let anchor = phosphor_engine::mapping::Bend::anchor(&corners, k);
                ui.painter().line_segment([to_screen(anchor), to_screen(at)], Stroke::new(1.0, base.gamma_multiply(0.6)));
                let mut d = [0.0, 0.0];
                let r = bezier_handle(ui, id.with(("bend", k)), to_screen(at), frame, base, &mut d);
                if d != [0.0, 0.0] {
                    b.set_handle(&corners, k, [at[0] + d[0], at[1] + d[1]]);
                    touched = true;
                }
                r.on_hover_text("Drag to bend this edge (the picture follows)");
            }
            s.bend = Some(b);
        }
        // The transform box (Photoshop-style): drag a side, scale from a corner, turn from the top.
        if is_selected && !locked && s.model.is_none() && many.len() <= 1 {
            touched |= transform_box(ui, id, frame, s, base);
        }
        // 3D model calibration: click a model point to pin it, drag pins to where those points really are.
        if is_selected
            && let Some(m) = &mut s.model
            && m.calibrating
        {
            let aspect = frame.width() / frame.height().max(1.0);
            let mesh = phosphor_engine::mapping::obj_mesh(&m.path);
            let mut changed = false;
            if let Ok(mesh) = mesh.as_ref() {
                for (k, v) in mesh.verts.iter().enumerate().take(2000) {
                    if m.pins.iter().any(|p| p.model == *v) {
                        continue;
                    }
                    let Some((xy, _)) = m.project_point(*v, aspect) else { continue };
                    let at = to_screen(xy);
                    let r = ui.interact(egui::Rect::from_center_size(at, egui::vec2(12.0, 12.0)), id.with(("vert", k)), Sense::click());
                    ui.painter().circle_filled(at, if r.hovered() { 5.0 } else { 3.0 }, if r.hovered() { Color32::WHITE } else { crate::theme::HANDLE });
                    if r.on_hover_text("Pin this point, then drag the pin to where it really is").clicked() {
                        m.pins.push(phosphor_engine::mapping::Pin { model: *v, at: xy });
                        touched = true;
                    }
                }
            }
            let mut remove = None;
            let now: Vec<Option<[f32; 2]>> = m.pins.iter().map(|p| m.project_point(p.model, aspect).map(|x| x.0)).collect();
            for (k, pin) in m.pins.iter_mut().enumerate() {
                let mut d = [0.0, 0.0];
                let r = point_handle(ui, id.with(("pin", k)), to_screen(pin.at), frame, MASK_COLOR, true, &mut d);
                if d != [0.0, 0.0] {
                    pin.at = [pin.at[0] + d[0], pin.at[1] + d[1]];
                    changed = true;
                }
                // Where the model point is now, joined to its pin.
                if let Some(Some(now)) = now.get(k) {
                    ui.painter().line_segment([to_screen(*now), to_screen(pin.at)], Stroke::new(1.0, MASK_COLOR.gamma_multiply(0.6)));
                }
                if r.secondary_clicked() {
                    remove = Some(k);
                }
                r.on_hover_text("Drag to where this point is on the real object · right-click to remove");
            }
            if let Some(k) = remove {
                m.pins.remove(k);
                changed = true;
            }
            if changed {
                m.solve(aspect);
                touched = true;
            }
        }
        s.sync_corners();
        if labels {
            let at = if s.model.is_some() || s.line.is_some() { to_screen(s.center()) + egui::vec2(10.0, -18.0) } else { to_screen(s.corners[0]) + egui::vec2(10.0, 8.0) };
            ui.painter().text(at, egui::Align2::LEFT_TOP, &s.name, egui::FontId::proportional(12.0), Color32::WHITE);
        }
    }
    if let Some(id) = clicked {
        super::mapping_points::click_slice(ui.ctx(), selected, id, shift);
    }
    slice_drop(ui, frame, mapping);
    if let Some(d) = group_move {
        super::mapping_points::move_slices(mapping, &many, d);
    }
    // Masks: drag points, + between points adds one, right-click a point to delete it, make it a sharp corner or give
    // it bezier handles.
    use phosphor_engine::mapping::{mask_to_output, output_to_mask};
    // Attached masks ride on their slice where it shows: moved by its Transform, as the output draws it (they were
    // drawn on the slice's untransformed frame, so the mask on the output sat off from its outline; owner,
    // 2026-12-05).
    let aspect = frame.width() / frame.height().max(1.0);
    let shown_surfaces: Vec<phosphor_engine::mapping::Surface> = mapping
        .surfaces
        .iter()
        .map(|s| {
            let mut c = s.clone();
            let t = std::mem::take(&mut c.transform);
            t.apply(&mut c, &phosphor_engine::ModInputs::default(), aspect);
            c
        })
        .collect();
    let surfaces = &shown_surfaces;
    for m in mapping.masks.iter_mut().filter(|m| !hidden.contains(&m.id)) {
        let id = ui.id().with(("mask", m.id));
        let color = if m.enabled { MASK_COLOR } else { crate::theme::faint() };
        let is_selected = *selected == Some(m.id);
        // Attached masks live in their slice's square: draw and drag them where they land on the output.
        let out: Vec<[f32; 2]> = m.points.iter().map(|p| mask_to_output(surfaces, m, *p)).collect();
        let pts: Vec<egui::Pos2> = out.iter().map(|p| to_screen(*p)).collect();
        let placed = m.placed(surfaces);
        let outline: Vec<egui::Pos2> = placed.outline().iter().map(|p| to_screen(*p)).collect();
        if outline.len() >= 2 {
            ui.painter().add(egui::Shape::closed_line(outline, Stroke::new(if is_selected { 2.0 } else { 1.0 }, color)));
        }
        now_outline(ui, frame, &m.transform, placed.clone(), phosphor_engine::mapping::Mask::outline, color);
        let n = out.len().max(1) as f32;
        let centre = out.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
        // A locked mask shows where it is and what it does, with nothing to grab.
        if m.locked {
            let g = ui.painter().layout_no_wrap(format!("{} MASK (locked)", icon::LOCK), egui::FontId::proportional(10.0), color);
            let at = to_screen(centre) + egui::vec2(-g.size().x / 2.0, 14.0);
            ui.painter().rect_filled(egui::Rect::from_min_size(at, g.size()).expand(2.0), 3.0, Color32::from_black_alpha(190));
            ui.painter().galley(at, g, color);
            continue;
        }
        let mut d = [0.0, 0.0];
        let r = point_handle(ui, id.with("move"), to_screen(centre), frame, color, true, &mut d);
        if r.clicked() || r.drag_started() {
            *selected = Some(m.id);
            touched = true;
        }
        if d != [0.0, 0.0] {
            let moved: Vec<[f32; 2]> = out.iter().map(|p| output_to_mask(surfaces, m, [p[0] + d[0], p[1] + d[1]])).collect();
            m.points = moved;
            touched = true;
        }
        // What it does, on the canvas: a mask moved over the picture makes it vanish, which looked like a bug.
        let what = if !m.enabled {
            "MASK (off)"
        } else if m.invert && !placed.reaches_output() {
            // (A window right off the output would black out everything: it's left out instead.)
            "MASK: off the output, not used"
        } else if m.invert {
            "MASK: only inside shows"
        } else {
            "MASK: hides inside"
        };
        // Only on the picked mask (several masks' words piled up in the middle; owner's test 2026-12-05).
        if is_selected {
            let g = ui.painter().layout_no_wrap(what.to_string(), egui::FontId::proportional(10.0), color);
            let at = to_screen(centre) + egui::vec2(-g.size().x / 2.0, 14.0);
            ui.painter().rect_filled(egui::Rect::from_min_size(at, g.size()).expand(2.0), 3.0, Color32::from_black_alpha(190));
            ui.painter().galley(at, g, color);
        }
        r.on_hover_text(format!("{}: drag to move the mask. {}", m.name, if m.invert { "Only the picture inside it shows: everything outside is black." } else { "The picture inside it is blacked out." }));
        // The same transform box as slices: drag a side to stretch, a corner to scale, the knob to turn. It works on
        // the mask as placed on the output, then goes back into an attached mask's slice square.
        if is_selected && m.points.len() >= 3 {
            let mut shape = placed.clone();
            if transform_box(ui, id, frame, &mut shape, color) {
                let points: Vec<[f32; 2]> = shape.points.iter().map(|p| output_to_mask(surfaces, m, *p)).collect();
                let handles: Vec<Option<[f32; 2]>> = (0..points.len())
                    .map(|i| {
                        shape.handle(i).map(|h| {
                            let tip = output_to_mask(surfaces, m, [shape.points[i][0] + h[0], shape.points[i][1] + h[1]]);
                            [tip[0] - points[i][0], tip[1] - points[i][1]]
                        })
                    })
                    .collect();
                m.points = points;
                for (i, h) in handles.into_iter().enumerate() {
                    if m.handle(i).is_some() {
                        m.set_handle(i, h);
                    }
                }
                touched = true;
            }
        }
        let mut delete = None;
        let mut insert = None;
        let count = m.points.len();
        for i in 0..count {
            let mut d = [0.0, 0.0];
            let r = point_handle(ui, id.with(i), pts[i], frame, color, false, &mut d);
            if r.clicked() || r.drag_started() {
                *selected = Some(m.id);
            }
            if d != [0.0, 0.0] {
                m.points[i] = output_to_mask(surfaces, m, [out[i][0] + d[0], out[i][1] + d[1]]);
                touched = true;
            }
            if m.smooth && m.is_corner(i) {
                ui.painter().rect_stroke(egui::Rect::from_center_size(pts[i], egui::vec2(11.0, 11.0)), 0.0, Stroke::new(1.0, color), egui::StrokeKind::Middle);
            }
            // Bezier handles (selected mask only): drag either end; the other mirrors it.
            if is_selected && let Some(h) = placed.handles.get(i).copied().flatten() {
                for sign in [1.0f32, -1.0] {
                    let tip = [out[i][0] + h[0] * sign, out[i][1] + h[1] * sign];
                    ui.painter().line_segment([pts[i], to_screen(tip)], Stroke::new(1.0, color.gamma_multiply(0.7)));
                    let mut d = [0.0, 0.0];
                    let hr = bezier_handle(ui, id.with(("handle", i, sign as i8)), to_screen(tip), frame, color, &mut d);
                    if d != [0.0, 0.0] {
                        let local = output_to_mask(surfaces, m, [tip[0] + d[0], tip[1] + d[1]]);
                        let p = m.points[i];
                        m.set_handle(i, Some([(local[0] - p[0]) * sign, (local[1] - p[1]) * sign]));
                        touched = true;
                    }
                    hr.on_hover_text("Drag to bend the outline here (the other side mirrors it)");
                }
            }
            let smooth = m.smooth;
            let mut corner = m.is_corner(i);
            let mut bezier = m.handle(i).is_some();
            r.right_menu(|ui| {
                if crate::ui::toggle(ui, &mut bezier, "Bezier handles").on_hover_text("Two handles on this point to bend the outline by hand").changed() {
                    ui.close();
                }
                if smooth && crate::ui::toggle(ui, &mut corner, "Sharp corner").on_hover_text("The smooth outline makes a point here instead of curving through it").changed() {
                    ui.close();
                }
                if !smooth {
                    help(ui, "Turn on Smooth to curve the whole outline; points can then be sharp corners.");
                }
                if count > 3 && crate::ui::danger_button(ui, label(icon::TRASH, "Delete point")).clicked() {
                    delete = Some(i);
                    ui.close();
                }
            });
            if corner != m.is_corner(i) {
                m.set_corner(i, corner);
                touched = true;
            }
            if bezier != m.handle(i).is_some() {
                let h = bezier.then(|| m.auto_handle(i));
                m.set_handle(i, h);
                *selected = Some(m.id);
                touched = true;
            }
            // A small + halfway to the next point adds a point there.
            let next = pts[(i + 1) % count];
            let mid = pts[i] + (next - pts[i]) * 0.5;
            let a = ui.interact(egui::Rect::from_center_size(mid, egui::vec2(14.0, 14.0)), id.with(("add", i)), Sense::click());
            let c = if a.hovered() { Color32::WHITE } else { color.gamma_multiply(0.6) };
            ui.painter().circle_stroke(mid, 4.0, Stroke::new(1.0, c));
            ui.painter().text(mid, egui::Align2::CENTER_CENTER, "+", egui::FontId::proportional(9.0), c);
            if a.on_hover_text("Add a point here").clicked() {
                insert = Some(i + 1);
            }
        }
        if let Some(i) = delete {
            m.remove_point(i);
            touched = true;
        }
        if let Some(i) = insert {
            let (a, b) = (m.points[i - 1], m.points[i % m.points.len()]);
            m.insert_point(i, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
            *selected = Some(m.id);
            touched = true;
        }
        if labels && let Some(p) = pts.first() {
            ui.painter().text(*p + egui::vec2(8.0, -14.0), egui::Align2::LEFT_TOP, &m.name, egui::FontId::proportional(11.0), color);
        }
    }
    touched
}

/// Actions for all outputs at once: Identify, and All to their screens (when outputs remember screens).
pub(crate) fn outputs_actions(ui: &mut egui::Ui, st: &mut State) {
    let now = ui.ctx().input(|i| i.time);
    if crate::ui::command(ui, label(icon::HASH, "Identify")).on_hover_text("Each output shows its number").clicked() {
        st.identify_outputs(now);
    }
    if st.comp.outputs.iter().any(|o| o.enabled && !o.screen.is_empty())
        && crate::ui::command(ui, label(icon::PROJECTOR_SCREEN, "All to their screens")).on_hover_text("Open every output fullscreen on the screen it was last sent to").clicked()
    {
        let missing = st.send_outputs_to_screens();
        st.notice = (!missing.is_empty()).then(|| format!("Not connected right now: {}", missing.join(", ")));
    }
}

/// Every output side by side, live (what each projector shows), with where it's going: the way to see your outputs
/// and pick the one to edit. Click = edit it; right-click = window, screen, Identify, mapping, rename, remove;
/// the last card adds an output. Used by the Mapping Studio and the Mapping panel.
pub(crate) fn output_strip(ui: &mut egui::Ui, st: &mut State, height: f32) {
    let now = ui.ctx().input(|i| i.time);
    let canvas = (st.comp.width, st.comp.height);
    let displays = st.displays.clone();
    enum Do {
        Select(u64),
        Window(u64),
        Send(u64, crate::screens::Display),
        Identify,
        Remove(u64),
        Add,
    }
    let mut todo = Vec::new();
    let count = st.comp.outputs.len();
    egui::ScrollArea::horizontal().id_salt(("output_strip", height as i32)).auto_shrink([false, true]).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            for i in 0..count {
                let (id, (ow, oh)) = (st.comp.outputs[i].id, st.comp.outputs[i].size(canvas));
                let tex = st.output_tex(id);
                let open = st.output_window_open(id);
                let selected = st.mapping_output == id;
                let o = &mut st.comp.outputs[i];
                // Wide enough for its name and status even when the output is portrait.
                let pic_w = (height * ow as f32 / oh.max(1) as f32).clamp(height * 0.6, height * 2.4).max(118.0);
                let (rect, r) = ui.allocate_exact_size(egui::vec2(pic_w, height + 34.0), Sense::click());
                let pic = egui::Rect::from_min_size(rect.min, egui::vec2(pic_w, height));
                let p = ui.painter();
                p.rect_filled(pic, 4.0, Color32::BLACK);
                match tex.filter(|_| o.enabled) {
                    Some(t) => paint_texture(p, t, fit_rect(pic.shrink(2.0), ow as f32 / oh.max(1) as f32)),
                    None => {
                        p.text(pic.center(), egui::Align2::CENTER_CENTER, "Off", egui::FontId::proportional(12.0), crate::theme::ON_PICTURE_WEAK);
                    }
                }
                let border = if selected { accent() } else if r.hovered() { crate::theme::faint() } else { crate::theme::line() };
                p.rect_stroke(pic, 4.0, Stroke::new(if selected { 2.0 } else { 1.0 }, border), egui::StrokeKind::Inside);
                // Number badge, like Identify shows on the projector.
                let badge = egui::Rect::from_min_size(pic.min + egui::vec2(4.0, 4.0), egui::vec2(18.0, 16.0));
                p.rect_filled(badge, 3.0, Color32::from_black_alpha(170));
                p.text(badge.center(), egui::Align2::CENTER_CENTER, format!("{}", i + 1), egui::FontId::proportional(11.0), accent());
                if o.mapping.active() {
                    p.text(pic.right_top() + egui::vec2(-5.0, 4.0), egui::Align2::RIGHT_TOP, icon::POLYGON, egui::FontId::proportional(12.0), accent());
                }
                // Name, then where it goes: on a screen, in a window, or nowhere yet.
                // Fit the card (about 6.5 px a character at these sizes).
                let fit = |text: &str, w: f32| {
                    let n = (w / 6.5).max(4.0) as usize;
                    if text.chars().count() > n { format!("{}…", text.chars().take(n - 1).collect::<String>()) } else { text.to_string() }
                };
                let name_at = egui::pos2(pic.left() + 2.0, pic.bottom() + 3.0);
                p.text(name_at, egui::Align2::LEFT_TOP, fit(&o.name, pic_w - 4.0), egui::FontId::proportional(12.0), if selected { accent() } else { Color32::WHITE });
                let on_screen = !o.screen.is_empty() && crate::screens::find_screen(&displays, &o.screen).is_some();
                let (dot, place) = match (open, on_screen) {
                    (true, true) => (accent(), format!("{} {}", icon::PROJECTOR_SCREEN, o.screen)),
                    (true, false) => (accent(), format!("{} window", icon::APP_WINDOW)),
                    (false, _) if !o.screen.is_empty() => (crate::theme::faint(), format!("closed · {}", o.screen)),
                    _ => (crate::theme::faint(), "not shown".to_string()),
                };
                let line = egui::pos2(pic.left() + 2.0, pic.bottom() + 19.0);
                p.circle_filled(line + egui::vec2(4.0, 6.0), 3.5, dot);
                let place = fit(&place, pic_w - 14.0);
                p.text(line + egui::vec2(12.0, 0.0), egui::Align2::LEFT_TOP, place, egui::FontId::proportional(11.0), crate::theme::faint());
                if r.clicked() {
                    todo.push(Do::Select(id));
                }
                if r.double_clicked() {
                    todo.push(Do::Window(id));
                }
                r.on_hover_text(format!("{} · {ow}×{oh}\nClick to edit its mapping · double-click to open / close its window · right-click for more", o.name)).right_field_menu(|ui| {
                    crate::ui::text_field(ui, &mut o.name, "", Some(160.0));
                    if crate::ui::command(ui, label(if open { icon::STOP } else { icon::PLAY }, if open { "Close window" } else { "Open window" })).clicked() {
                        todo.push(Do::Window(id));
                        ui.close();
                    }
                    ui.menu_button(label(icon::PROJECTOR_SCREEN, "Send to screen"), |ui| {
                        for d in &displays {
                            if crate::ui::command(ui, d.label()).clicked() {
                                todo.push(Do::Send(id, d.clone()));
                                ui.close();
                            }
                        }
                        if displays.is_empty() {
                            hint(ui, "No displays found");
                        }
                    });
                    if crate::ui::command(ui, label(icon::HASH, "Identify all")).on_hover_text("Each output shows its number").clicked() {
                        todo.push(Do::Identify);
                        ui.close();
                    }
                    crate::ui::toggle(ui, &mut o.enabled, "Output on");
                    mapping_switch(ui, &mut o.mapping.enabled);
                    if count > 1 && crate::ui::danger_button(ui, label(icon::TRASH, "Remove output")).clicked() {
                        todo.push(Do::Remove(id));
                        ui.close();
                    }
                });
                ui.add_space(6.0);
            }
            // Add an output (top-aligned with the pictures).
            let (rect, r) = ui.allocate_exact_size(egui::vec2(height.max(80.0), height + 34.0), Sense::click());
            let rect = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), height));
            let c = if r.hovered() { Color32::WHITE } else { crate::theme::faint() };
            ui.painter().rect_stroke(rect.shrink(2.0), 4.0, Stroke::new(1.0, c), egui::StrokeKind::Inside);
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label(icon::PLUS, "Output"), egui::FontId::proportional(12.0), c);
            if r.on_hover_text("Another projector, screen or feed").clicked() {
                todo.push(Do::Add);
            }
        });
    });
    for d in todo {
        match d {
            Do::Select(id) => {
                if st.mapping_output != id {
                    st.mapping_output = id;
                    st.selected_surface = None;
                }
            }
            Do::Window(id) => st.toggle_output_window(id),
            Do::Send(id, display) => st.send_output_id_to(id, display),
            Do::Identify => st.identify_outputs(now),
            Do::Remove(id) => {
                st.comp.outputs.retain(|o| o.id != id);
                st.close_stale_outputs();
                if st.mapping_output == id {
                    st.mapping_output = st.primary_output();
                }
            }
            Do::Add => {
                st.mapping_output = st.comp.add_output();
                st.selected_surface = None;
            }
        }
    }
}

const CANVAS_HELP: &str = "Drag corners to pin a surface onto the real object (or turn on Mesh warp for curved ones). Drag the center to move it. Overlap soft edges to blend projectors. Orange shapes are masks.";

pub(crate) fn mapping(ui: &mut egui::Ui, st: &mut State) {
    st.comp.ensure_outputs();
    if !st.comp.outputs.iter().any(|o| o.id == st.mapping_output) {
        st.mapping_output = st.primary_output();
    }
    // Every output, live; the selected one is edited below.
    output_strip(ui, st, 54.0);
    crate::ui::toolbar(ui, |ui| {
        venue_menu(ui, st);
        svg_menu(ui, st, false);
        outputs_actions(ui, st);
        help(ui, CANVAS_HELP);
    });
    let oid = st.mapping_output;
    let tex = st.output_tex(oid);
    let mut edit_on_output = st.output.lock().unwrap().get(&oid).is_some_and(|o| o.edit_mapping);
    let canvas = (st.comp.width, st.comp.height);
    let mut add_surface = false;
    let mut add_mask: Option<(phosphor_engine::mapping::MaskShape, Option<u64>)> = None;
    let picked = st.selected_surface;
    let mut import_mask = false;
    {
        let State { comp, output, .. } = st;
        let Some(o) = comp.outputs.iter_mut().find(|o| o.id == oid) else { return };
        // A mask that limits the whole output, said in words (its outline on the canvas looks like the output's own).
        if o.mapping.enabled
            && let Some(m) = o.mapping.masks.iter().find(|m| m.enabled && m.invert && m.placed(&o.mapping.surfaces).reaches_output())
        {
            ui.colored_label(MASK_COLOR, format!("{} Only the inside of the mask \"{}\" shows on this output: outside it is black. Move or delete the mask (orange) to change that.", icon::WARNING, m.name));
        }
        crate::ui::toolbar(ui, |ui| {
            mapping_switch(ui, &mut o.mapping.enabled);
            super::output::grid_toggle(ui, &mut o.grid);
            toggle(ui, &mut o.mapping.test_pattern, label(icon::CHECKERBOARD, "Slice test pattern"));
            if crate::ui::command(ui, label(icon::PLUS, "Surface")).clicked() {
                add_surface = true;
            }
            ui.menu_button(label(icon::PLUS, "Mask"), |ui| {
                let slice = o.mapping.slice_of(picked).map(|s| (s.id, s.name.clone()));
                add_mask = mask_shape_items(ui, slice.as_ref().map(|(id, name)| (*id, name.as_str()))).or(add_mask);
                if !cfg!(target_arch = "wasm32") {
                    ui.separator();
                    if crate::ui::command(ui, label(icon::FILE_ARROW_DOWN, "From a drawing (SVG / EPS)…")).on_hover_text("Each closed shape in the drawing becomes a mask on this output").clicked() {
                        import_mask = true;
                        ui.close();
                    }
                }
            })
            .response
            .on_hover_text("A shape that blacks out part of this output (doors, faces, the booth…); drag its points to fit");
            if crate::ui::toggle(ui, &mut edit_on_output, "Edit on output (E)").on_hover_text("Show draggable handles in this output's window").changed() {
                output.lock().unwrap().entry(oid).or_default().edit_mapping = edit_on_output;
            }
        });
    }
    if add_surface {
        let id = st.comp.new_id();
        if let Some(o) = st.comp.output_mut(oid) {
            o.mapping.add_surface_in_place(id);
            o.mapping.enabled = true;
        }
        st.selected_surface = Some(id);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if import_mask {
        import_masks(st);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = import_mask;
    if let Some((shape, slice)) = add_mask {
        add_mask_from_menu(st, oid, shape, slice);
    }

    let State { comp, selected_surface, .. } = st;
    let others = picture_sources(comp, oid);
    let (layers, groups) = (&mut comp.layers, &mut comp.groups);
    let Some(o) = comp.outputs.iter_mut().find(|o| o.id == oid) else { return };
    let (ow, oh) = o.size(canvas);
    let aspect = ow as f32 / oh.max(1) as f32;
    let avail = ui.available_size();
    let h = (avail.y * 0.5).min(avail.x / aspect).max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(avail.x, h), Sense::hover());
    let frame = fit_rect(rect.shrink(4.0), aspect);
    ui.painter().rect_filled(frame, 0.0, Color32::BLACK);
    if let Some(t) = tex {
        paint_texture(ui.painter(), t, frame);
    }
    ui.painter().rect_stroke(frame, 0.0, Stroke::new(1.0, crate::theme::line()), StrokeKind::Outside);
    // Handles stay on the canvas (the transform box moves inside a slice at the edge instead of onto the panel).
    let mut canvas = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    canvas.set_clip_rect(rect.intersect(ui.clip_rect()));
    mapping_handles(&mut canvas, frame, &mut o.mapping, selected_surface, true);

    ui.add_space(4.0);
    let mut remove = None;
    let mut duplicate = None;
    crate::ui::column_scroll(ui).auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 180.0).max(80.0);
        if o.mapping.surfaces.is_empty() {
            crate::ui::empty_note(ui, "No surfaces yet. Add one, then drag its corners.");
        }
        for (i, s) in o.mapping.surfaces.iter_mut().enumerate() {
            let is_selected = *selected_surface == Some(s.id);
            let card_id = egui::Id::new(("surface_card", s.id));
            let bg = card_background(ui, card_id);
            let frame = card_frame(ui, is_selected).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    toggle_mapped(ui, &mut s.enabled, "ON", ControlTarget::SliceEnabled(s.id));
                    crate::ui::text_field(ui, &mut s.name, "", Some(140.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::ui::small_danger(ui, icon::TRASH).on_hover_text("Delete surface").clicked() {
                            remove = Some(i);
                        }
                        if crate::ui::small_command(ui, icon::CORNERS_OUT).on_hover_text("Reset corners to the full output").clicked() {
                            s.corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
                        }
                    });
                });
                surface_settings(ui, s, layers, groups, &others);
            });
            remember_card(ui, card_id, frame.response.rect);
            let resp = bg.unwrap_or_else(|| frame.response.clone());
            if resp.clicked() {
                *selected_surface = Some(s.id);
            }
            resp.right_menu(|ui| {
                if crate::ui::command(ui, label(icon::CORNERS_OUT, "Reset corners")).clicked() {
                    s.corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
                    ui.close();
                }
                if crate::ui::command(ui, label(icon::COPY, "Duplicate")).clicked() {
                    duplicate = Some(i);
                    ui.close();
                }
                if crate::ui::danger_button(ui, label(icon::TRASH, "Delete")).clicked() {
                    remove = Some(i);
                    ui.close();
                }
            });
            ui.add_space(4.0);
        }
        // Masks.
        let mut remove_mask = None;
        for (i, m) in o.mapping.masks.iter_mut().enumerate() {
            card_frame(ui, *selected_surface == Some(m.id)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(icon::SELECTION).color(MASK_COLOR));
                    toggle(ui, &mut m.enabled, "ON");
                    crate::ui::text_field(ui, &mut m.name, "", Some(120.0));
                    hint(ui, format!("{} points", m.points.len()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::ui::small_danger(ui, icon::TRASH).on_hover_text("Delete mask").clicked() {
                            remove_mask = Some(i);
                        }
                    });
                });
                mask_settings(ui, m);
            });
            ui.add_space(4.0);
        }
        if let Some(i) = remove_mask {
            o.mapping.masks.remove(i);
        }
    });
    if let Some(i) = remove {
        let removed = o.mapping.surfaces[i].id;
        o.mapping.remove_slices(|s| s.id == removed);
        if *selected_surface == Some(removed) {
            *selected_surface = None;
        }
    }
    if let Some(i) = duplicate {
        let sid = o.mapping.surfaces[i].id;
        comp.duplicate_slice(sid);
    }
}

/// A slice's settings: what it shows, shape, opacity, soft edge, color, mesh warp, input region
/// (Mapping panel cards and the Mapping Studio).
/// Temp-data key: a surface asked for its 3D model file (the app opens the dialog).
pub(crate) const PICK_MODEL: &str = "phosphor_pick_model";

/// The shapes of an Add mask menu: the shape picked and the slice it goes on. With a slice picked they come twice,
/// on that slice first (the mask cuts that slice alone and moves with it), then on the whole output (it cuts every
/// slice): a user made a mask "for" each of two slices and both cut the whole output (2026-12-03).
pub(crate) fn mask_shape_items(ui: &mut egui::Ui, slice: Option<(u64, &str)>) -> Option<(phosphor_engine::mapping::MaskShape, Option<u64>)> {
    let mut picked = None;
    let mut shapes = |ui: &mut egui::Ui, on: Option<u64>, tip: &str| {
        for &shape in <phosphor_engine::mapping::MaskShape as phosphor_engine::Choice>::OPTIONS {
            if crate::ui::command(ui, shape.name()).on_hover_text(tip).clicked() {
                picked = Some((shape, on));
                ui.close();
            }
        }
    };
    match slice {
        Some((id, name)) => {
            crate::ui::hint(ui, format!("On {} only", crate::ui::short_name(name, 24)));
            shapes(ui, Some(id), "Cuts this slice alone, and moves and warps with it");
            ui.separator();
            crate::ui::hint(ui, "On the whole output");
            shapes(ui, None, "Cuts every slice on this output");
        }
        None => shapes(ui, None, "Cuts every slice on this output. To cut one slice alone, select the slice first"),
    }
    picked
}

/// Adds the mask an Add mask menu asked for (`mask_shape_items`) to the output and selects it.
pub(crate) fn add_mask_from_menu(st: &mut State, oid: u64, shape: phosphor_engine::mapping::MaskShape, slice: Option<u64>) {
    let canvas = (st.comp.width, st.comp.height);
    let id = st.comp.new_id();
    let Some(o) = st.comp.output_mut(oid) else { return };
    let (w, h) = o.size(canvas);
    if slice.and_then(|s| o.mapping.add_mask_shape_on(id, shape, s)).is_none() {
        o.mapping.add_mask_shape(id, shape, w as f32 / h.max(1) as f32);
    }
    o.mapping.enabled = true;
    st.selected_surface = Some(id);
}

/// "Attached to": a mask follows a slice (moves and warps with it) or stays put on the output.
const WHOLE_OUTPUT: &str = "The whole output";

pub(crate) fn mask_attach_row(ui: &mut egui::Ui, mapping: &mut phosphor_engine::Mapping, mask: u64) {
    let Some(current) = mapping.masks.iter().find(|m| m.id == mask).map(|m| m.attached) else { return };
    let name = |id: Option<u64>| id.and_then(|id| mapping.surfaces.iter().find(|s| s.id == id)).map_or(WHOLE_OUTPUT.to_string(), |s| s.name.clone());
    let mut pick = current;
    crate::ui::field(ui, "Attached to", |ui| {
        crate::ui::dropdown(ui, ("mask_attach", mask), 160.0).selected_text(name(current)).show_ui(ui, |ui| {
            crate::ui::pick_value(ui, &mut pick, None, WHOLE_OUTPUT);
            for s in &mapping.surfaces {
                crate::ui::pick_value(ui, &mut pick, Some(s.id), &s.name);
            }
        })
        .response
        .on_hover_text("On a slice, the mask cuts that slice alone and moves and warps with it. On the whole output it cuts every slice");
    });
    // Said in words where it matters: a mask on the whole output beside several slices cuts them all.
    if current.is_none() && mapping.surfaces.len() > 1 {
        crate::ui::help(ui, "This mask cuts every slice. To cut one slice alone, pick that slice here.");
    }
    if pick != current {
        mapping.attach_mask(mask, pick);
    }
}

/// Temp-data key: an output asked for a stage photo (the app opens the dialog).
pub(crate) const PICK_STAGE_PHOTO: &str = "phosphor_pick_stage_photo";
/// Temp-data key: a slice asked for a file to show (the app opens the dialog).
pub(crate) const PICK_SLICE_FILE: &str = "phosphor_pick_slice_file";
/// A media item, live input or layer dropped onto a slice on the mapping canvas (`SliceDrop`, for the app).
pub(crate) const SLICE_DROP: &str = "phosphor_slice_drop";

/// What was dropped onto slice `.0`.
#[derive(Clone)]
pub(crate) enum SliceDrop {
    Media(usize),
    Source(super::SourceDrag),
    Layer(u64),
}

/// Carries out a drop on slice `sid`: a file or live input gets a layer of its own shown there (not in the mix), a
/// layer is shown there.
pub(crate) fn apply_slice_drop(comp: &mut phosphor_engine::Composition, sid: u64, what: SliceDrop) {
    match what {
        SliceDrop::Media(i) => {
            if let Some(item) = comp.media_bin.get(i).cloned() {
                comp.show_file_on_slice(sid, &item.name, crate::media::spec_for_path(&item.path));
            }
        }
        SliceDrop::Source(d) => {
            comp.show_file_on_slice(sid, &d.name, d.source);
        }
        SliceDrop::Layer(l) => {
            if comp.layers.iter().any(|x| x.id == l)
                && let Some(s) = comp.slice_mut(sid)
            {
                s.layer = Some(l);
            }
        }
    }
}

#[cfg(test)]
mod transform_box_tests {
    use super::*;

    /// A slice filling the whole canvas: every handle of its transform box still lands where it can be grabbed.
    #[test]
    fn handles_stay_on_the_canvas() {
        let ctx = egui::Context::default();
        let mut mapping = Mapping::default();
        let sid = 7;
        mapping.add_surface(sid).corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let mut selected = Some(sid);
        let (mut id, mut canvas) = (egui::Id::NULL, egui::Rect::NOTHING);
        for _ in 0..2 {
            let mut out = ctx.run_ui(Default::default(), |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    canvas = ui.clip_rect();
                    id = ui.id().with(("surface", sid));
                    mapping_handles(ui, canvas, &mut mapping, &mut selected, false);
                });
            });
            out.textures_delta.clear();
        }
        let handles: Vec<egui::Id> = (0..4).map(|k| id.with(("box_side", k))).chain((0..4).map(|k| id.with(("box_corner", k)))).chain([id.with("box_turn")]).collect();
        for h in handles {
            let r = ctx.read_response(h).expect("handle drawn");
            assert!(canvas.contains(r.rect.center()), "{:?} off the canvas {canvas:?}", r.rect);
        }
    }
}

#[cfg(test)]
mod slice_drop_tests {
    use super::*;

    #[test]
    fn an_input_region_keeps_its_shape_while_resized() {
        // The bottom-right corner pulled out and a little down: the top-left stays, the shape is kept.
        let r = resize_keeping([0.2, 0.2, 0.4, 0.2], 2, [0.2, 0.01]);
        assert!((r[0] - 0.2).abs() < 1e-6 && (r[1] - 0.2).abs() < 1e-6 && (r[2] - 0.6).abs() < 1e-5 && (r[3] - 0.3).abs() < 1e-5, "{r:?}");
        // The top-left corner pulled in: the bottom-right stays.
        let r = resize_keeping([0.2, 0.2, 0.4, 0.2], 0, [0.2, 0.0]);
        assert!((r[0] + r[2] - 0.6).abs() < 1e-5 && (r[1] + r[3] - 0.4).abs() < 1e-5 && (r[2] / r[3] - 2.0).abs() < 1e-4, "{r:?}");
        // It stops at the picture's edge with its shape whole.
        let r = resize_keeping([0.5, 0.5, 0.4, 0.2], 2, [0.9, 0.9]);
        assert!(r[0] + r[2] <= 1.0 + 1e-5 && r[1] + r[3] <= 1.0 + 1e-5 && (r[2] / r[3] - 2.0).abs() < 1e-4, "{r:?}");
        // The sliders: width set, height follows; neither passes the whole picture.
        assert_eq!(size_keeping((0.4, 0.2), (0.8, 0.2)), (0.8, 0.4));
        let (w, h) = size_keeping((0.4, 0.8), (0.9, 0.8));
        assert!(h <= 1.0 + 1e-6 && (w / h - 0.5).abs() < 1e-4, "{w} {h}");
        assert_eq!(size_keeping((0.4, 0.2), (0.4, 0.2)), (0.4, 0.2));
    }

    #[test]
    fn drops_put_things_on_the_slice() {
        let mut comp = phosphor_engine::Composition::default();
        let base = comp.add_layer().id;
        comp.add_output();
        let sid = comp.new_id();
        comp.outputs[0].mapping.add_surface(sid);
        comp.add_media("clip.mov", "/x/clip.mov");
        apply_slice_drop(&mut comp, sid, SliceDrop::Media(0));
        let shown = comp.slice(sid).and_then(|s| s.layer).expect("a layer on the slice");
        let l = comp.layers.iter().find(|l| l.id == shown).unwrap();
        assert!(!l.in_mix && l.name == "clip.mov");
        apply_slice_drop(&mut comp, sid, SliceDrop::Source(crate::panels::SourceDrag { name: "Cam".into(), source: phosphor_engine::SourceSpec::None }));
        assert_eq!(comp.layers.len(), 3);
        apply_slice_drop(&mut comp, sid, SliceDrop::Layer(base));
        assert_eq!(comp.slice(sid).unwrap().layer, Some(base));
        apply_slice_drop(&mut comp, sid, SliceDrop::Layer(999));
        assert_eq!(comp.slice(sid).unwrap().layer, Some(base), "no such layer: nothing changes");
    }
}

/// Media, live inputs and layers dragged over the mapping canvas: the slice under the pointer lights up, and a drop
/// asks the app to show it there (`SLICE_DROP`).
fn slice_drop(ui: &mut egui::Ui, frame: egui::Rect, mapping: &Mapping) {
    let ctx = ui.ctx().clone();
    let carrying = egui::DragAndDrop::has_payload_of_type::<super::MediaDrag>(&ctx)
        || egui::DragAndDrop::has_payload_of_type::<super::SourceDrag>(&ctx)
        || egui::DragAndDrop::has_payload_of_type::<u64>(&ctx);
    let Some(pos) = ctx.pointer_hover_pos().filter(|p| carrying && frame.contains(*p)) else { return };
    let at = [(pos.x - frame.left()) / frame.width().max(1.0), (pos.y - frame.top()) / frame.height().max(1.0)];
    // The topmost slice under the pointer (later slices draw on top).
    let Some(s) = mapping.surfaces.iter().rev().find(|s| s.line.is_none() && s.model.is_none() && s.contains(at)) else { return };
    let to_screen = |p: [f32; 2]| egui::pos2(frame.left() + p[0] * frame.width(), frame.top() + p[1] * frame.height());
    let outline: Vec<egui::Pos2> = s.outline(16).into_iter().map(to_screen).collect();
    ui.painter().add(egui::Shape::convex_polygon(outline, accent().gamma_multiply(0.25), Stroke::new(2.0, accent())));
    ui.painter().text(to_screen(s.center()), egui::Align2::CENTER_CENTER, format!("Show on {}", s.name), egui::FontId::proportional(13.0), Color32::WHITE);
    if !ctx.input(|i| i.pointer.any_released()) {
        return;
    }
    // `take_payload` drops whatever is carried even when it's another type: look before taking.
    use egui::DragAndDrop as Dnd;
    let what = if Dnd::has_payload_of_type::<super::MediaDrag>(&ctx) {
        Dnd::take_payload::<super::MediaDrag>(&ctx).map(|m| SliceDrop::Media(m.0))
    } else if Dnd::has_payload_of_type::<super::SourceDrag>(&ctx) {
        Dnd::take_payload::<super::SourceDrag>(&ctx).map(|d| SliceDrop::Source((*d).clone()))
    } else {
        Dnd::take_payload::<u64>(&ctx).map(|l| SliceDrop::Layer(*l))
    };
    let Some(what) = what else { return };
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(SLICE_DROP), (s.id, what)));
}

pub(crate) fn surface_settings(ui: &mut egui::Ui, s: &mut phosphor_engine::mapping::Surface, layers: &mut [phosphor_engine::LayerState], groups: &mut [phosphor_engine::LayerGroup], others: &[(u64, String)]) {
    surface_source(ui, s, layers, groups, others);
    crate::ui::field(ui, "Shape", |ui| {
        choice_buttons(ui, &mut s.shape, |_, _| {});
    });
    crate::ui::field(ui, "Blend", |ui| {
        choice_buttons(ui, &mut s.blend, |_, r| {
            r.clone().on_hover_text("How this slice lands on the slices under it (Add: overlaps get brighter)");
        });
    });
    if s.line.is_none() && s.model.is_none() {
        crate::ui::section_help(ui, ("corner_numbers", s.id), "Corners, by number", Some("Each corner as a share of the output (0–100%); type or drag for a fine move. On the canvas: arrows nudge the selected slice, Shift = 10 px."), false, |ui| {
            for (k, name) in ["Top left", "Top right", "Bottom right", "Bottom left"].iter().enumerate() {
                crate::ui::toolbar(ui, |ui| {
                    ui.label(RichText::new(*name).small());
                    for axis in 0..2 {
                        let mut v = s.corners[k][axis] * 100.0;
                        let r = guarded!(ui, v, egui::DragValue::new(&mut v).range(-100.0..=200.0).speed(0.02).fixed_decimals(2).suffix("%"));
                        if r.changed() {
                            s.corners[k][axis] = v / 100.0;
                        }
                    }
                });
            }
        });
    }
    ui.horizontal(|ui| {
        Level::percent(&mut s.opacity, "Opacity").default(1.0).target(ControlTarget::SliceOpacity(s.id)).switch(&mut s.enabled, Some(ControlTarget::SliceEnabled(s.id))).show(ui);
    });
    let sid = s.id;
    shape_transform_editor(ui, &mut s.transform, |part| ControlTarget::SliceTransform { slice: sid, part });
    ui.horizontal(|ui| {
        if s.edges.is_none() {
            Level::range(&mut s.feather, 0.0, phosphor_engine::mapping::SLICE_FEATHER_MAX, "Soft edge").default(0.0).modulation(&mut s.feather_mod).target(ControlTarget::SliceFeather(sid)).show(ui);
        }
    });
    crate::ui::toolbar(ui, |ui| {
        let mut per_side = s.edges.is_some();
        if crate::ui::toggle(ui, &mut per_side, "Soft edge per side").on_hover_text("A different soft edge on each side: e.g. only the side that overlaps the next projector").changed() {
            s.edges = per_side.then_some([s.feather; 4]);
        }
        // (The light shows locked / not: one label keeps the row still.)
        toggle(ui, &mut s.locked, label(icon::LOCK, "Lock")).on_hover_text("Locked: its points can't be dragged or nudged");
    });
    if let Some(e) = s.edges.as_mut() {
        for (k, side) in ["Left", "Right", "Top", "Bottom"].iter().enumerate() {
            ui.horizontal(|ui| {
                Level::range(&mut e[k], 0.0, 0.5, *side).default(0.0).show(ui);
            });
        }
    }
    if s.feather > 0.0 {
        ui.horizontal(|ui| {
            Level::range(&mut s.blend_gamma, 0.5, 4.0, "Blend curve").default(1.0).tip("Shape of the soft edge. Where two projectors overlap, about 2.2 usually removes the bright band.").show(ui);
        });
    }
    color_grade_editor(ui, s.id, &mut s.color);
    crate::ui::toolbar(ui, |ui| {
        let mut on3d = s.model.is_some();
        if toggle(ui, &mut on3d, label(icon::CUBE, "3D model")).on_hover_text("Map onto a real object from its 3D model (OBJ with UVs): line the virtual camera up with the projector").changed() {
            if on3d {
                s.model = Some(phosphor_engine::mapping::Model3d::default());
                s.line = None;
                s.mesh = None;
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(PICK_MODEL), s.id));
            } else {
                s.model = None;
            }
        }
        if let Some(m) = &mut s.model {
            let name = std::path::Path::new(&m.path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "no model yet".into());
            ui.label(egui::RichText::new(name).small());
            if crate::ui::small_command(ui, "Choose…").clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(PICK_MODEL), s.id));
            }
        }
    });
    if let Some(m) = &mut s.model {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().slider_width = 110.0;
            ui.horizontal(|ui| {
                Level::range(&mut m.yaw, -0.5, 0.5, "Turn").default(0.08).width(150.0).show(ui);
            });
            ui.horizontal(|ui| {
                Level::range(&mut m.pitch, -0.25, 0.25, "Tilt").default(0.05).width(150.0).show(ui);
            });
            ui.horizontal(|ui| {
                Level::range(&mut m.roll, -0.25, 0.25, "Roll").default(0.0).width(150.0).show(ui);
            });
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().slider_width = 110.0;
            ui.horizontal(|ui| {
                Level::range(&mut m.distance, 0.8, 12.0, "Distance").default(3.0).log().width(150.0).show(ui);
            });
            ui.horizontal(|ui| {
                Level::range(&mut m.fov, 10.0, 90.0, "Lens °").default(30.0).width(150.0).tip("The projector's vertical throw angle; a long-throw lens is narrow").show(ui);
            });
            ui.horizontal(|ui| {
                Level::range(&mut m.scale, 0.1, 4.0, "Size").default(1.0).log().width(150.0).show(ui);
            });
            crate::ui::toggle(ui, &mut m.cull, "Hide back faces");
        });
        // How the picture wraps the model (MadMapper's UV), then moved / sized / turned on it.
        crate::ui::field(ui, "Picture", |ui| {
            choice_combo(ui, ("model_uv", s.id), &mut m.uv_mode, 130.0, false)
                .on_hover_text("How the picture wraps the model: the model's own texture coordinates, thrown from one side, or Box (each face from the side it faces)");
            ui.horizontal(|ui| {
                Level::range(&mut m.uv_offset[0], -1.0, 1.0, "Move across").default(0.0).width(150.0).show(ui);
            });
            ui.horizontal(|ui| {
                Level::range(&mut m.uv_offset[1], -1.0, 1.0, "Move up").default(0.0).width(150.0).show(ui);
            });
            ui.horizontal(|ui| {
                Level::range(&mut m.uv_scale, 0.1, 10.0, "Picture size").default(1.0).log().width(150.0).show(ui);
            });
            ui.horizontal(|ui| {
                Level::range(&mut m.uv_turn, -0.5, 0.5, "Picture turn").default(0.0).width(150.0).show(ui);
            });
        });
        // Light on the faces and glowing edges (a building's corners and outline drawn in light).
        ui.horizontal_wrapped(|ui| {
            ui.horizontal(|ui| {
                Level::percent(&mut m.shade, "Light").default(0.0).width(150.0).tip("Shades the faces by a light, so the object looks solid (0 = the picture as it is)").show(ui);
            });
            ui.horizontal(|ui| {
                Level::percent(&mut m.shadows, "Shadows").default(0.0).width(150.0).tip("Darkens the parts of the model its other parts hide from the light (0 = none)").show(ui);
            });
            if m.shade > 0.0 || m.shadows > 0.0 {
                ui.horizontal(|ui| {
                    Level::range(&mut m.light[0], -0.5, 0.5, "Light from side").default(0.12).width(150.0).show(ui);
                });
                ui.horizontal(|ui| {
                    Level::range(&mut m.light[1], -0.25, 0.25, "Light from above").default(0.15).width(150.0).show(ui);
                });
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.horizontal(|ui| {
                Level::range(&mut m.edges, 0.0, 20.0, "Edges px").default(0.0).width(150.0).tip("Glowing lines along the model's corners and outline, this many pixels wide (0 = none)").show(ui);
            });
            if m.edges > 0.0 {
                ui.horizontal(|ui| {
                    Level::percent(&mut m.edge_glow, "Edge glow").default(1.0).width(150.0).show(ui);
                });
            }
        });
        crate::ui::toolbar(ui, |ui| {
            toggle(ui, &mut m.calibrating, label(icon::CROSSHAIR, "Calibrate")).on_hover_text("Pin model points and drag them onto the real object: from 4 pins the projector is solved for you (6+ also solves the lens)");
            if m.calibrating {
                let n = m.pins.len();
                hint(ui, if n < 4 { format!("{n} pinned, {} more to solve", 4 - n) } else if n < 6 { format!("{n} pinned: solving position (6 also solve the lens)") } else { format!("{n} pinned: solving position and lens") });
                if n > 0 && crate::ui::small_danger(ui, "Clear pins").clicked() {
                    m.pins.clear();
                }
            }
        });
        help(ui, "Drag the dot on the canvas to move it, or Calibrate: click points on the model (blue), drag their pins (orange) to the real corners. The picture follows the model's UVs.");
    }
    ui.horizontal(|ui| {
        let mut on = s.line.is_some();
        if toggle(ui, &mut on, label(icon::LINE_SEGMENTS, "Line")).on_hover_text("The picture runs along a line with a width: outlines, edges, strips. Drag its points on the canvas").changed() {
            s.set_line(on);
        }
        if let Some(l) = &mut s.line {
            ui.horizontal(|ui| {
                Level::range(&mut l.width, 0.005, 0.5, "Width").default(0.06).log().show(ui);
            });
            if crate::ui::small_command(ui, label(icon::PLUS, "point")).on_hover_text("Adds a point after the last one").clicked() {
                let n = l.points.len();
                let last = l.points[n - 1];
                let prev = l.points[n.saturating_sub(2)];
                l.points.push([(last[0] * 2.0 - prev[0]).clamp(0.0, 1.0), (last[1] * 2.0 - prev[1]).clamp(0.0, 1.0)]);
            }
            if l.points.len() > 2 && crate::ui::small_command(ui, label(icon::MINUS, "point")).clicked() {
                l.points.pop();
            }
        }
    });
    ui.add_enabled_ui(s.line.is_none(), |ui| crate::ui::toolbar(ui, |ui| {
        let mut on = s.mesh.is_some();
        let (mut cols, mut rows) = s.mesh.as_ref().map_or((3, 3), |m| (m.cols, m.rows));
        let mut changed = toggle(ui, &mut on, label(icon::GRID_NINE, "Mesh warp")).on_hover_text("Bend the surface onto curved or uneven objects with a grid of points").changed();
        if on {
            changed |= guarded!(ui, cols, egui::DragValue::new(&mut cols).range(1..=8).prefix("cols ")).changed();
            changed |= guarded!(ui, rows, egui::DragValue::new(&mut rows).range(1..=8).prefix("rows ")).changed();
            if crate::ui::small_command(ui, "Flatten").on_hover_text("Straighten the grid between the four corners").clicked() {
                s.mesh = Some(phosphor_engine::mapping::Mesh::from_corners(&s.corners, cols, rows));
            }
        }
        if changed {
            s.set_mesh(on, cols, rows);
        }
    }));
    ui.add_enabled_ui(s.line.is_none() && s.model.is_none(), |ui| crate::ui::toolbar(ui, |ui| {
        let mut on = s.bend.is_some();
        if toggle(ui, &mut on, label(icon::BEZIER_CURVE, "Curved edges")).on_hover_text("Two handles on each edge bend it (round tables, arches, curved screens); the picture follows").changed() {
            s.set_bend(on);
        }
        if s.bend.is_some_and(|b| !b.is_straight()) && crate::ui::small_command(ui, "Straighten").on_hover_text("Edges back to straight lines").clicked() {
            s.set_bend(false);
            s.set_bend(true);
        }
    }));
    crate::ui::subsection(ui, ("input_region", s.id), "Input region (part of the picture shown)", false, |ui| {
        ui.horizontal(|ui| {
            Level::range(&mut s.input[0], 0.0, 1.0, "X").default(0.0).show(ui);
        });
        ui.horizontal(|ui| {
            Level::range(&mut s.input[1], 0.0, 1.0, "Y").default(0.0).show(ui);
        });
        let (w, h) = (s.input[2], s.input[3]);
        ui.horizontal(|ui| {
            Level::range(&mut s.input[2], 0.05, 1.0, "Width").default(1.0).show(ui);
        });
        ui.horizontal(|ui| {
            Level::range(&mut s.input[3], 0.05, 1.0, "Height").default(1.0).show(ui);
        });
        let mut keep = keeps_proportions(ui.ctx());
        if keep {
            (s.input[2], s.input[3]) = size_keeping((w, h), (s.input[2], s.input[3]));
        }
        crate::ui::toolbar(ui, |ui| {
            if toggle(ui, &mut keep, label(icon::LOCK, "Keep proportions")).on_hover_text("The region keeps its shape while you resize it, here and by its corners in the Input view. Holding Shift while you drag a corner does the same (or frees it while this is on)").changed() {
                ui.ctx().data_mut(|d| d.insert_persisted(egui::Id::new(KEEP_PROPORTIONS), keep));
            }
            toggle(ui, &mut s.flip[0], label(icon::ARROWS_LEFT_RIGHT, "Flip")).on_hover_text("Mirror the picture left to right (rear projection)");
            toggle(ui, &mut s.flip[1], label(icon::ARROWS_DOWN_UP, "Flip")).on_hover_text("Turn the picture upside down (both flips = a ceiling-hung projector)");
        });
    });
}

const KEEP_PROPORTIONS: &str = "phosphor_input_keep_proportions";

/// The Keep proportions lock of the input region (one switch for every slice, remembered).
pub(crate) fn keeps_proportions(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.get_persisted::<bool>(egui::Id::new(KEEP_PROPORTIONS))).unwrap_or(false)
}

/// A region's size after one of its sides was set (`now`), the other side following so the shape `was` is kept;
/// both stay within the picture.
pub(crate) fn size_keeping(was: (f32, f32), now: (f32, f32)) -> (f32, f32) {
    let k = if (now.0 - was.0).abs() > 1e-6 {
        now.0 / was.0.max(1e-6)
    } else if (now.1 - was.1).abs() > 1e-6 {
        now.1 / was.1.max(1e-6)
    } else {
        return now;
    };
    let k = k.min(1.0 / was.0.max(1e-6)).min(1.0 / was.1.max(1e-6));
    (was.0 * k, was.1 * k)
}

/// An input region (x, y, width, height in 0..1) after corner `corner` (top-left, top-right, bottom-right,
/// bottom-left) was dragged by `d`, its shape kept: the opposite corner stays, the bigger pull decides the size, and
/// it stops at the picture's edge.
pub(crate) fn resize_keeping(input: [f32; 4], corner: usize, d: [f32; 2]) -> [f32; 4] {
    let [x, y, w, h] = input;
    let (left, top) = (corner == 0 || corner == 3, corner < 2);
    // The corner that stays, and how far the picture reaches from it.
    let (ax, ay) = (if left { x + w } else { x }, if top { y + h } else { y });
    let (room_x, room_y) = (if left { ax } else { 1.0 - ax }, if top { ay } else { 1.0 - ay });
    let (nw, nh) = (if left { w - d[0] } else { w + d[0] }, if top { h - d[1] } else { h + d[1] });
    let k = (nw / w.max(1e-6)).max(nh / h.max(1e-6));
    let k = k.min(room_x / w.max(1e-6)).min(room_y / h.max(1e-6)).max(0.02 / w.min(h).max(1e-6));
    let (w2, h2) = (w * k, h * k);
    [if left { ax - w2 } else { ax }, if top { ay - h2 } else { ay }, w2, h2]
}

/// A mask's settings: invert, smooth curve, soft edge.
pub(crate) fn mask_settings(ui: &mut egui::Ui, m: &mut phosphor_engine::mapping::Mask) {
    crate::ui::toolbar(ui, |ui| {
        crate::ui::toggle_mapped(ui, &mut m.invert, "Invert", ControlTarget::MaskInvert(m.id)).on_hover_text("Black out everything outside the shape instead");
        toggle(ui, &mut m.smooth, "Smooth").on_hover_text("A smooth curve through the points instead of straight lines (+ between points adds one; right-click a point for a sharp corner or bezier handles)");
    });
    ui.horizontal(|ui| {
        let mid = m.id;
        Level::percent(&mut m.opacity, "Opacity").default(1.0).tip("How dark it makes what it covers (100% = black)").switch(&mut m.enabled, Some(ControlTarget::MaskEnabled(mid))).show(ui);
    });
    ui.horizontal(|ui| {
        Level::range(&mut m.feather, 0.0, phosphor_engine::mapping::MASK_FEATHER_MAX, "Soft edge").default(0.0).modulation(&mut m.feather_mod).target(ControlTarget::MaskFeather(m.id)).tip("Fade the mask's edge (0 = hard)").show(ui);
    });
    if m.feather > 0.0 {
        crate::ui::field(ui, "Fade", |ui| {
            choice_buttons(ui, &mut m.edge, |_, r| {
                r.clone().on_hover_text("Where the fade sits: centered on the outline, all inside the shape, or all outside it");
            });
        });
    }
    let mid = m.id;
    shape_transform_editor(ui, &mut m.transform, |part| ControlTarget::MaskTransform { mask: mid, part });
}

/// A shape's animatable transform (position, scale, rotation) as sliders: each one can be mapped, modulated (LFO,
/// sound, beat…), put on the timeline or in a cue. `target` names the control for value `part`.
pub(crate) fn shape_transform_editor(ui: &mut egui::Ui, t: &mut phosphor_engine::mapping::ShapeTransform, target: impl Fn(u8) -> ControlTarget) {
    use phosphor_engine::mapping::ShapeTransform;
    crate::ui::toolbar(ui, |ui| {
        ui.label(RichText::new("Transform").strong());
        if !t.is_identity() && crate::ui::small_command(ui, "Reset").on_hover_text("Back where it was drawn, no animation").clicked() {
            *t = ShapeTransform::default();
        }
    });
    for (i, p) in ShapeTransform::PARTS.iter().enumerate() {
        // Linked: one Scale slider (on X) with the link switch beside it; Y follows, keeping the proportions.
        if t.scale_linked && i == 3 {
            continue;
        }
        if i == 2 {
            ui.horizontal(|ui| {
                let linked = t.scale_linked;
                let before = t.scale_x;
                let room = ui.available_width() - crate::ui::CONTROL_H - ui.spacing().item_spacing.x;
                let (value, modulation) = t.part_mut(2);
                Level::range(value, p.min, p.max, if linked { "Scale" } else { p.name }).default(p.default).modulation(modulation).target(target(2)).width(room).log().show(ui);
                if linked && t.scale_x != before {
                    let now = t.scale_x;
                    t.scale_x = before;
                    t.set_scale_linked(2, now);
                }
                let glyph = if linked { icon::LINK } else { icon::LINK_BREAK };
                crate::ui::icon_toggle(ui, &mut t.scale_linked, glyph).on_hover_text(if linked { "X and Y scale together (keeping the proportions): click to set them apart" } else { "Link X and Y: one Scale slider that keeps the proportions" });
            });
            continue;
        }
        let (value, modulation) = t.part_mut(i);
        let level = Level::range(value, p.min, p.max, p.name).default(p.default).modulation(modulation).target(target(i as u8));
        if p.log { level.log() } else { level }.show(ui);
    }
}

/// Venues: save every output's setup (surfaces, mesh, masks, size, color) under a name and recall it at the next gig.
/// What a surface shows: the mix or one layer; for a layer, whether it also stays in the mix.
/// `outputs`: the other outputs (id, name), whose finished picture a slice can show.
/// Whole pictures a slice can show besides layers and groups: comps (with two or more) and the other outputs,
/// labeled ("Comp: Side wall", "Output: Left").
pub(crate) fn picture_sources(comp: &phosphor_engine::Composition, except_output: u64) -> Vec<(u64, String)> {
    let comps = comp.comps.iter().filter(|_| comp.comps.len() > 1).map(|c| (c.id, format!("Comp: {}", c.name)));
    comps.chain(comp.outputs.iter().filter(|o| o.id != except_output).map(|o| (o.id, format!("Output: {}", o.name)))).collect()
}

pub(crate) fn surface_source(ui: &mut egui::Ui, s: &mut phosphor_engine::mapping::Surface, layers: &mut [phosphor_engine::LayerState], groups: &mut [phosphor_engine::LayerGroup], outputs: &[(u64, String)]) {
    let before = s.layer;
    crate::ui::field(ui, "Shows", |ui| {
        let current = s.layer.map_or("Whole composition".into(), |id| match outputs.iter().find(|(o, _)| *o == id) {
            Some((_, name)) => name.clone(),
            None => groups.iter().find(|g| g.id == id).map_or_else(|| crate::ui::layer_name(layers, id), |g| g.name.clone()),
        });
        crate::ui::dropdown(ui, ("surface_source", s.id), 170.0).selected_text(current).show_ui(ui, |ui| {
            crate::ui::pick_value(ui, &mut s.layer, None, "Whole composition");
            if crate::ui::command(ui, label(icon::FILE_VIDEO, "A file…")).on_hover_text("A picture or movie of its own on this slice (a layer that stays out of the mix)").clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(PICK_SLICE_FILE), s.id));
                ui.close();
            }
            ui.separator();
            for g in groups.iter() {
                crate::ui::pick_value(ui, &mut s.layer, Some(g.id), format!("Group: {}", g.name));
            }
            crate::ui::layer_items(ui, layers, &mut s.layer, Some);
            if !outputs.is_empty() {
                ui.separator();
                for (id, name) in outputs {
                    crate::ui::pick_value(ui, &mut s.layer, Some(*id), name).on_hover_text("A comp's picture, or another output's finished picture (its slices, warps and masks)");
                }
            }
        })
        .response
        .on_hover_text("Send one layer to just this surface (its own picture, with its effects), or show the whole composition (everything in the mix, with MASTER effects)");
        // A camera, Syphon, NDI, screen or window straight onto this slice (a layer that stays out of the mix).
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(source) = super::layers::live_menu(ui, s.id) {
            let what = SliceDrop::Source(super::SourceDrag { name: source.label(), source });
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(SLICE_DROP), (s.id, what)));
        }
        let tip = "Off: only surfaces that pick it show it, not the mix or other surfaces";
        if let Some(l) = s.layer.and_then(|id| layers.iter_mut().find(|l| l.id == id)) {
            crate::ui::toggle(ui, &mut l.in_mix, "Also in the mix").on_hover_text(tip);
        } else if let Some(g) = s.layer.and_then(|id| groups.iter_mut().find(|g| g.id == id)) {
            crate::ui::toggle(ui, &mut g.in_mix, "Also in the mix").on_hover_text(tip);
        }
    });
    // A layer just picked: all of its picture, unstretched (once its size is known).
    if s.layer != before && s.layer.is_some() {
        crate::app::whole_picture::ask(ui.ctx(), s.id);
    }
}

/// The edited output's mapping as an SVG drawing, or shapes from one as masks.
#[cfg(not(target_arch = "wasm32"))]
const IMPORT_MASK_TIP: &str = "Each closed shape in an SVG or EPS drawing becomes a mask on this output, each open line a line slice (from Illustrator, Affinity, Inkscape…: outlines only, text turned into outlines first). A picture (PNG, JPG) is traced: the outlines of its solid parts (a PNG's see-through background, or else its bright parts) become masks";

/// Asks for a drawing (SVG or EPS) whose shapes become masks on the output being mapped.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn import_masks(st: &mut State) {
    st.dialogs.pick_file(crate::dialogs::Purpose::ImportMasksSvg(st.mapping_output), Some(("Drawing or picture", &["svg", "eps", "ai", "png", "jpg", "jpeg", "webp", "tif", "tiff"])));
}

/// "Import mask…" as a button of its own (the Studio's toolbar: it was only inside the SVG menu).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn import_mask_button(ui: &mut egui::Ui, st: &mut State) {
    if crate::ui::command(ui, label(icon::FILE_ARROW_DOWN, "Import masks…")).on_hover_text(IMPORT_MASK_TIP).clicked() {
        import_masks(st);
    }
}

/// `words`: the name beside the icon (inside a menu, where an icon alone says nothing).
pub(crate) fn svg_menu(ui: &mut egui::Ui, st: &mut State, words: bool) {
    #[cfg(not(target_arch = "wasm32"))]
    ui.menu_button(if words { label(icon::FILE_SVG, "SVG / EPS drawings") } else { icon::FILE_SVG.to_string() }, |ui| {
        let oid = st.mapping_output;
        if crate::ui::command(ui, "Export the mapping…").on_hover_text("Every slice and mask of this output as a drawing (SVG for the venue, a cutter or another app; PDF to print; PNG for a picture). Pick the kind by the file name's ending.").clicked() {
            st.dialogs.save_file(crate::dialogs::Purpose::ExportMappingSvg(oid), ("Drawing", &["svg", "png", "pdf"]), "Mapping.svg");
            ui.close();
        }
        if crate::ui::command(ui, "Masks and lines from a drawing…").on_hover_text(IMPORT_MASK_TIP).clicked() {
            import_masks(st);
            ui.close();
        }
    })
    .response
    .on_hover_text("SVG / EPS: export the mapping as a drawing, or bring masks and lines in from one");
}

pub(crate) fn venue_menu(ui: &mut egui::Ui, st: &mut State) {
    let State { venues, venue_name, comp, .. } = &mut *st;
    let action = saves_menu(ui, &label(icon::MAP_PIN, "Venues"), "Your whole projection setup: every output, its surfaces, warps, masks and color.", venues, venue_name, "venue", || comp.venue_json());
    match action {
        Some(SaveAction::Load(json)) => match st.comp.apply_venue(&json) {
            Ok(()) => {
                st.close_stale_outputs();
                st.mapping_output = st.primary_output();
                st.notice = Some("Venue loaded: outputs and mapping replaced (Undo brings the previous ones back)".into());
            }
            Err(e) => st.notice = Some(crate::ui::notice::failure(format!("Couldn't load the venue: {e}"))),
        },
        Some(SaveAction::Error(e)) => st.notice = Some(crate::ui::notice::failure(e)),
        None => {}
    }
}
