//! What's selected on the mapping canvas: several slices (Shift-click adds or removes one; they move, nudge and
//! change together) and one point. The selected point (MadMapper's fine-tuning):  (MadMapper's fine-tuning): click a corner, mesh or line point to select
//! it, Tab / Shift-Tab to the next / previous point, arrows nudge it (Shift = 10 px), type its X / Y in output pixels,
//! and with Snap on a dragged point lands on another slice's point when it comes close.

use phosphor_engine::mapping::{Mapping, Surface};

use super::*;

const KEY: &str = "phosphor_mapping_point";
const MULTI: &str = "phosphor_mapping_multi";

/// The slices selected on the mapping canvas (`ui::Selection` under one key).
fn slices() -> crate::ui::Selection {
    crate::ui::Selection::new(MULTI)
}

/// Every selected slice: the set, or just `primary` when nothing else is selected.
pub(crate) fn selected_slices(ctx: &egui::Context, primary: Option<u64>) -> Vec<u64> {
    slices().all(ctx, primary)
}

/// A click on slice `id`: with Shift it joins (or leaves) the selection, else it's the only one selected.
pub(crate) fn click_slice(ctx: &egui::Context, primary: &mut Option<u64>, id: u64, shift: bool) {
    slices().click(ctx, primary, id, shift);
}

/// Selects exactly `ids` (a slice group): the last one becomes the primary.
pub(crate) fn select_slices(ctx: &egui::Context, primary: &mut Option<u64>, ids: Vec<u64>) {
    slices().set(ctx, primary, ids);
}

/// Moves every selected slice (but locked ones) by `d`.
pub(crate) fn move_slices(mapping: &mut Mapping, ids: &[u64], d: [f32; 2]) {
    for s in mapping.surfaces.iter_mut().filter(|s| ids.contains(&s.id) && !s.locked) {
        s.translate(d[0], d[1]);
    }
}

/// (slice id, point index) of the selected point, if any.
pub(crate) fn selected_point(ctx: &egui::Context) -> Option<(u64, usize)> {
    ctx.data(|d| d.get_temp::<Option<(u64, usize)>>(egui::Id::new(KEY))).flatten()
}

pub(crate) fn select_point(ctx: &egui::Context, p: Option<(u64, usize)>) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(KEY), p));
}

/// The points a slice's handles move: its line, its mesh or its four corners (none for 3D models).
pub(crate) fn points_mut(s: &mut Surface) -> Vec<&mut [f32; 2]> {
    if s.model.is_some() {
        return Vec::new();
    }
    match (&mut s.line, &mut s.mesh) {
        (Some(l), _) => l.points.iter_mut().collect(),
        (None, Some(m)) => m.points.iter_mut().collect(),
        (None, None) => s.corners.iter_mut().collect(),
    }
}

fn point_count(s: &Surface) -> usize {
    match (&s.line, &s.mesh, &s.model) {
        (_, _, Some(_)) => 0,
        (Some(l), _, _) => l.points.len(),
        (None, Some(m), _) => m.points.len(),
        _ => 4,
    }
}

/// Keys on the canvas (while it's hovered and nothing is being typed): Tab / Shift-Tab pick the next / previous point
/// of the selected slice, Escape lets go of it, arrows nudge the selected point, or the whole slice when no point is
/// selected. `size` = the output in pixels (a nudge is one pixel).
pub(crate) fn point_keys(ui: &egui::Ui, mapping: &mut Mapping, selected: Option<u64>, size: (u32, u32)) {
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    let many = selected_slices(ui.ctx(), selected);
    let Some(s) = mapping.surfaces.iter_mut().find(|s| Some(s.id) == selected) else { return };
    let n = point_count(s);
    let mut point = selected_point(ui.ctx()).filter(|(sid, i)| *sid == s.id && *i < n).map(|(_, i)| i);
    let (tab, back, esc, dx, dy) = ui.ctx().input_mut(|i| {
        let step = if i.modifiers.shift { 10.0 } else { 1.0 };
        let k = |i: &egui::InputState, key| i.key_pressed(key) as i32 as f32;
        let back = i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab);
        let tab = i.consume_key(egui::Modifiers::NONE, egui::Key::Tab);
        let esc = i.key_pressed(egui::Key::Escape);
        let dx = (k(i, egui::Key::ArrowRight) - k(i, egui::Key::ArrowLeft)) * step;
        let dy = (k(i, egui::Key::ArrowDown) - k(i, egui::Key::ArrowUp)) * step;
        (tab, back, esc, dx, dy)
    });
    if n > 0 && (tab || back) {
        point = Some(match (point, back) {
            (None, false) => 0,
            (None, true) => n - 1,
            (Some(p), false) => (p + 1) % n,
            (Some(p), true) => (p + n - 1) % n,
        });
    }
    if esc {
        point = None;
    }
    select_point(ui.ctx(), point.map(|p| (s.id, p)));
    if (dx, dy) == (0.0, 0.0) {
        return;
    }
    let (ddx, ddy) = (dx / size.0.max(1) as f32, dy / size.1.max(1) as f32);
    // Several slices selected and no point: they all move.
    if point.is_none() && many.len() > 1 {
        move_slices(mapping, &many, [ddx, ddy]);
        return;
    }
    let Some(s) = mapping.surfaces.iter_mut().find(|s| Some(s.id) == selected && !s.locked) else { return };
    match point {
        Some(p) => {
            if let Some(q) = points_mut(s).into_iter().nth(p) {
                q[0] += ddx;
                q[1] += ddy;
            }
        }
        None => s.translate(ddx, ddy),
    }
}

/// The selected point's X / Y in output pixels (Studio properties). Nothing when no point of `s` is selected.
pub(crate) fn point_fields(ui: &mut egui::Ui, s: &mut Surface, size: (u32, u32)) {
    let Some((_, i)) = selected_point(ui.ctx()).filter(|(sid, _)| *sid == s.id) else {
        help(ui, "Click a point on the canvas (or press Tab) to place it by number.");
        return;
    };
    let locked = s.locked;
    let Some(p) = points_mut(s).into_iter().nth(i) else { return };
    crate::ui::toolbar(ui, |ui| {
        crate::ui::heading(ui, format!("Point {}", i + 1));
        for (axis, (name, len)) in [("X", size.0), ("Y", size.1)].into_iter().enumerate() {
            let mut v = p[axis] * len as f32;
            let r = ui.add_enabled(!locked, egui::DragValue::new(&mut v).speed(0.25).fixed_decimals(1).prefix(format!("{name} ")).suffix(" px"));
            if r.changed() {
                p[axis] = v / len.max(1) as f32;
            }
        }
    });
    help(ui, "Tab / Shift-Tab: next / previous point · arrows nudge it (Shift = 10 px) · Esc: the whole slice again");
}

/// A drag with Snap on, as it goes: where each point of the thing dragged would be without snapping (`raw`, which
/// follows the mouse exactly) and where it was put last frame (`shown`).
#[derive(Clone, Default)]
pub(crate) struct SnapDrag {
    id: u64,
    raw: Vec<[f32; 2]>,
    shown: Vec<[f32; 2]>,
}

/// One frame of a drag with Snap on. `cur` = the points of the slice or mask after this frame's drag was applied
/// (to where they were shown last frame); returns where they should be shown now.
///
/// The mouse's whole travel is kept in `raw`, and only what's shown is snapped. (Snapping the stored point every
/// frame threw away each small move: the point stuck until the mouse had gone half a grid cell in one frame, then
/// jumped, which felt like lag and like it snapped where it wanted. Owner, 2026-11-16.)
/// - One point dragged: it lands on another slice's point within `radius`, else on the grid.
/// - The whole thing dragged: it moves as one, its first point on the grid (its shape is never bent).
/// - A resize (some points moved, or all by different amounts): the edge of its box that moved lands on the grid
///   and the points inside keep their proportions.
/// - `free` (Cmd held; Alt already means "resize from the middle"): no snapping.
pub(crate) fn snap_step(state: &mut Option<SnapDrag>, id: u64, cur: &[[f32; 2]], others: &[[f32; 2]], radius: [f32; 2], grid: f32, free: bool, guides: &[(bool, f32)]) -> Vec<[f32; 2]> {
    // A guide within reach wins over the grid (`guides`: (vertical, where), output space).
    let guide = |v: f32, axis: usize| guides.iter().filter(|(vertical, _)| *vertical == (axis == 0)).map(|(_, g)| *g).filter(|g| (g - v).abs() <= radius[axis]).min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()));
    let on_axis = |v: f32, axis: usize| guide(v, axis).unwrap_or((v * grid).round() / grid);
    let on_grid = |p: [f32; 2]| [on_axis(p[0], 0), on_axis(p[1], 1)];
    let st = match state {
        Some(st) if st.id == id && st.shown.len() == cur.len() => st,
        _ => {
            *state = Some(SnapDrag { id, raw: cur.to_vec(), shown: cur.to_vec() });
            return cur.to_vec();
        }
    };
    // Which coordinates the drag moved this frame (a resize moves some corners along one axis only).
    let delta: Vec<[f32; 2]> = (0..cur.len()).map(|k| [cur[k][0] - st.shown[k][0], cur[k][1] - st.shown[k][1]]).collect();
    let went = |d: f32| d.abs() > 1e-7;
    let moved: Vec<usize> = (0..cur.len()).filter(|&k| went(delta[k][0]) || went(delta[k][1])).collect();
    // (The box around the raw points before this frame's move: a resize is told by which of its edges moved.)
    let bounds = |pts: &[[f32; 2]], axis: usize| pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[axis]), hi.max(p[axis])));
    let before = [bounds(&st.raw, 0), bounds(&st.raw, 1)];
    for &k in &moved {
        st.raw[k][0] += delta[k][0];
        st.raw[k][1] += delta[k][1];
    }
    let mut out = st.raw.clone();
    // A resize moves every point along an axis in step with where it sits on that axis (the far edge the most,
    // the anchored edge not at all). A turn doesn't: how far a point goes sideways depends on its height. Only a
    // resize or a plain move is snapped; a turn is left exactly as the mouse made it (snapped as a resize, the
    // slice was squashed a little every frame and no longer turned).
    let in_step = |axis: usize| {
        let (lo, hi) = (0..cur.len()).fold((0usize, 0usize), |(lo, hi), k| (if st.shown[k][axis] < st.shown[lo][axis] { k } else { lo }, if st.shown[k][axis] > st.shown[hi][axis] { k } else { hi }));
        let span = st.shown[hi][axis] - st.shown[lo][axis];
        (0..cur.len()).all(|k| {
            let want = if span.abs() < 1e-6 { delta[lo][axis] } else { delta[lo][axis] + (st.shown[k][axis] - st.shown[lo][axis]) / span * (delta[hi][axis] - delta[lo][axis]) };
            (delta[k][axis] - want).abs() < 2e-5
        })
    };
    let free = free || (moved.len() > 1 && !(in_step(0) && in_step(1)));
    // The whole thing carried along: every point moved, all by the same amount.
    let carried = moved.len() == cur.len() && cur.len() > 1 && delta.iter().all(|d| (d[0] - delta[0][0]).abs() < 1e-6 && (d[1] - delta[0][1]).abs() < 1e-6);
    if moved.is_empty() {
        // Nothing moved this frame: what's shown stays as it is.
        out.clone_from(&st.shown);
    } else if !free {
        if let [k] = moved[..] {
            let p = st.raw[k];
            let near = others.iter().filter(|q| (q[0] - p[0]).abs() <= radius[0] && (q[1] - p[1]).abs() <= radius[1]).min_by(|a, b| (a[0] - p[0]).hypot(a[1] - p[1]).total_cmp(&(b[0] - p[0]).hypot(b[1] - p[1])));
            out[k] = near.copied().unwrap_or_else(|| on_grid(p));
        } else if carried {
            // A guide near any of its points (an edge or a corner) pulls the whole thing onto it; else the grid.
            let to = on_grid(st.raw[0]);
            let mut shift = [to[0] - st.raw[0][0], to[1] - st.raw[0][1]];
            for axis in 0..2 {
                if let Some(d) = st.raw.iter().filter_map(|p| guide(p[axis], axis).map(|g| g - p[axis])).min_by(|a, b| a.abs().total_cmp(&b.abs())) {
                    shift[axis] = d;
                }
            }
            for p in &mut out {
                *p = [p[0] + shift[0], p[1] + shift[1]];
            }
        } else {
            // A resize (an edge or a corner of the box pulled, from the far side or with Alt from the middle): the
            // edge of the box that moved lands on the grid and everything inside keeps its proportions, so a warped
            // slice or a mesh is scaled, never bent. (Resizing didn't snap at all: only a single point or the whole
            // slice did. Owner, 2026-11-16.)
            for axis in 0..2 {
                let (lo0, hi0) = before[axis];
                let (lo, hi) = bounds(&st.raw, axis);
                if hi - lo < 1e-6 {
                    continue;
                }
                let snap = |v: f32, was: f32| if (v - was).abs() > 1e-7 { on_axis(v, axis) } else { v };
                let (to_lo, to_hi) = (snap(lo, lo0), snap(hi, hi0));
                // (Never squeezed flat by two edges landing on one grid line.)
                if to_hi - to_lo < 0.5 / grid {
                    continue;
                }
                for (k, p) in out.iter_mut().enumerate() {
                    p[axis] = to_lo + (st.raw[k][axis] - lo) * (to_hi - to_lo) / (hi - lo);
                }
            }
        }
    }
    st.shown.clone_from(&out);
    out
}

/// Snap for the thing being dragged, kept from frame to frame under `key`: call every frame after the handles have
/// moved it, with `dragged` = the slice or mask being dragged with Snap on (None otherwise: the drag is over and
/// what was kept is let go). It lands on another slice's point within `radius` (output units), else on a 1/`grid` grid.
pub(crate) fn snap_drag(ctx: &egui::Context, key: egui::Id, mapping: &mut Mapping, dragged: Option<u64>, radius: [f32; 2], grid: f32, free: bool, guides: &[(bool, f32)]) {
    // Not snapped: a mask that rides on a slice (its points are in that slice's own square, not the output's, so
    // the output's grid and other slices' corners mean nothing there), and a mask with curve handles (its handles
    // would be left behind by a resize snap).
    let own_space = |id: u64| mapping.masks.iter().any(|m| m.id == id && (m.attached.is_some() || m.handles.iter().any(|h| h.is_some())));
    let Some(id) = dragged.filter(|id| !own_space(*id)) else {
        ctx.data_mut(|d| d.remove::<SnapDrag>(key));
        return;
    };
    // (Kept as the drag itself, not wrapped in an Option: read back as a different type it was never found, and
    // every frame began a new drag, so nothing snapped at all. Owner, 2026-11-16.)
    let mut state: Option<SnapDrag> = ctx.data(|d| d.get_temp::<SnapDrag>(key));
    let others: Vec<[f32; 2]> = mapping.surfaces.iter_mut().filter(|s| s.id != id).flat_map(|s| points_mut(s).into_iter().map(|p| *p).collect::<Vec<_>>()).collect();
    let cur: Vec<[f32; 2]> = shape_points(mapping, id).into_iter().map(|p| *p).collect();
    let placed = snap_step(&mut state, id, &cur, &others, radius, grid, free, guides);
    for (p, q) in shape_points(mapping, id).into_iter().zip(placed) {
        *p = q;
    }
    // (What a slice works out from its points follows them in the same frame.)
    if let Some(s) = mapping.surfaces.iter_mut().find(|s| s.id == id) {
        s.sync_corners();
    }
    if let Some(state) = state {
        ctx.data_mut(|d| d.insert_temp(key, state));
    }
}

/// The points of slice or mask `id` (a slice's corners / mesh / line points; a mask's outline).
pub(crate) fn shape_points(mapping: &mut Mapping, id: u64) -> Vec<&mut [f32; 2]> {
    if let Some(i) = mapping.surfaces.iter().position(|s| s.id == id) {
        return points_mut(&mut mapping.surfaces[i]);
    }
    mapping.masks.iter_mut().find(|m| m.id == id).map_or_else(Vec::new, |m| m.points.iter_mut().collect())
}


#[cfg(test)]
mod tests {
    use super::*;

    /// A point dragged near a guide lands on it, before the grid.
    #[test]
    fn a_guide_pulls_a_dragged_point_onto_it() {
        let mut state = None;
        let start = vec![[0.1, 0.1], [0.3, 0.1], [0.3, 0.3], [0.1, 0.3]];
        snap_step(&mut state, 1, &start, &[], [0.01, 0.01], 64.0, false, &[(true, 0.333)]);
        let mut cur = start.clone();
        cur[2] = [0.328, 0.3];
        let out = snap_step(&mut state, 1, &cur, &[], [0.01, 0.01], 64.0, false, &[(true, 0.333)]);
        assert!((out[2][0] - 0.333).abs() < 1e-6, "{:?}", out[2]);
    }

    #[test]
    fn shift_click_selects_several_and_they_move_together() {
        let ctx = egui::Context::default();
        let mut primary = None;
        click_slice(&ctx, &mut primary, 1, false);
        click_slice(&ctx, &mut primary, 2, true);
        click_slice(&ctx, &mut primary, 3, true);
        assert_eq!(selected_slices(&ctx, primary), vec![1, 2, 3]);
        click_slice(&ctx, &mut primary, 2, true);
        assert_eq!(selected_slices(&ctx, primary), vec![1, 3], "Shift-click again takes one out");
        let mut m = Mapping::default();
        for id in 1..=3 {
            m.add_surface(id);
        }
        m.surfaces[2].locked = true;
        let before: Vec<[f32; 2]> = m.surfaces.iter().map(|s| s.corners[0]).collect();
        move_slices(&mut m, &selected_slices(&ctx, primary), [0.1, 0.0]);
        assert!((m.surfaces[0].corners[0][0] - before[0][0] - 0.1).abs() < 1e-6);
        assert_eq!(m.surfaces[1].corners[0], before[1], "not selected");
        assert_eq!(m.surfaces[2].corners[0], before[2], "locked");
        click_slice(&ctx, &mut primary, 2, false);
        assert_eq!(selected_slices(&ctx, primary), vec![2], "a plain click selects only that one");
    }

    /// The whole path the Studio takes, frame after frame: a corner dragged a little at a time ends up on the grid
    /// (the drag is remembered between frames), and letting go forgets it.
    #[test]
    fn a_drag_in_the_studio_snaps() {
        let ctx = egui::Context::default();
        let key = egui::Id::new("snap_test");
        let mut m = Mapping::default();
        m.add_surface(1);
        let start = m.surfaces[0].corners[0];
        for _ in 0..40 {
            m.surfaces[0].corners[0][0] += 0.0011;
            snap_drag(&ctx, key, &mut m, Some(1), [0.004, 0.004], 64.0, false, &[]);
        }
        let x = m.surfaces[0].corners[0][0];
        assert!(((x * 64.0).round() / 64.0 - x).abs() < 1e-6, "on the grid: {x}");
        assert!((x - (start[0] + 0.044)).abs() <= 0.5 / 64.0 + 1e-4, "where the mouse took it: {x}");
        assert!(ctx.data(|d| d.get_temp::<SnapDrag>(key)).is_some(), "remembered while dragging");
        snap_drag(&ctx, key, &mut m, None, [0.004, 0.004], 64.0, false, &[]);
        assert!(ctx.data(|d| d.get_temp::<SnapDrag>(key)).is_none(), "forgotten when the drag ends");
    }

    /// A slow drag with Snap on follows the mouse: after 60 small moves the point is within half a grid cell of
    /// where the mouse took it (it used to stay where it began), a whole slice keeps its shape, and Alt is free.
    #[test]
    fn snapping_follows_a_slow_drag() {
        let grid = 64.0;
        let mut state = None;
        let mut shown = vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
        let first = snap_step(&mut state, 1, &shown, &[], [0.004, 0.004], grid, false, &[]);
        assert_eq!(first, shown, "nothing moves when the drag starts");
        // One corner, 0.001 a frame (a fifteenth of a grid cell).
        for _ in 0..60 {
            let mut cur = shown.clone();
            cur[0][0] += 0.001;
            shown = snap_step(&mut state, 1, &cur, &[], [0.004, 0.004], grid, false, &[]);
        }
        assert!((shown[0][0] - 0.31).abs() <= 0.5 / grid + 1e-5, "followed the mouse: {}", shown[0][0]);
        assert!(((shown[0][0] * grid).round() / grid - shown[0][0]).abs() < 1e-6, "on the grid");
        assert_eq!(shown[1], [0.75, 0.25], "the other corners stay");
        // Close to another slice's point, it lands on it.
        let mut cur = shown.clone();
        cur[0][0] += 0.02;
        // (The mouse has taken it to 0.33; a neighbor's point sits 0.002 from there, inside the snap distance.)
        let other = [[0.332, 0.2502]];
        shown = snap_step(&mut state, 1, &cur, &other, [0.004, 0.004], grid, false, &[]);
        assert_eq!(shown[0], other[0]);
        // The whole slice dragged slowly: it moves as one, its shape kept.
        let mut state = None;
        let mut shown = vec![[0.2, 0.2], [0.53, 0.21], [0.5, 0.6], [0.22, 0.58]];
        let shape: Vec<[f32; 2]> = shown.iter().map(|p| [p[0] - shown[0][0], p[1] - shown[0][1]]).collect();
        snap_step(&mut state, 2, &shown, &[], [0.004, 0.004], grid, false, &[]);
        for _ in 0..50 {
            let cur: Vec<[f32; 2]> = shown.iter().map(|p| [p[0] + 0.0013, p[1]]).collect();
            shown = snap_step(&mut state, 2, &cur, &[], [0.004, 0.004], grid, false, &[]);
        }
        assert!((shown[0][0] - 0.265).abs() <= 0.5 / grid + 1e-5, "{}", shown[0][0]);
        for (p, d) in shown.iter().zip(&shape) {
            assert!((p[0] - shown[0][0] - d[0]).abs() < 1e-5 && (p[1] - shown[0][1] - d[1]).abs() < 1e-5, "shape kept");
        }
        // A resize: the right edge of a box pulled out slowly (its two right corners move, in x only). The edge
        // lands on the grid and stays straight; the left edge and every y stay exactly where they were.
        let mut state = None;
        let mut shown = vec![[0.25, 0.25], [0.5, 0.25], [0.5, 0.5], [0.25, 0.5]];
        snap_step(&mut state, 3, &shown, &[], [0.004, 0.004], grid, false, &[]);
        for _ in 0..45 {
            let mut cur = shown.clone();
            cur[1][0] += 0.0012;
            cur[2][0] += 0.0012;
            shown = snap_step(&mut state, 3, &cur, &[], [0.004, 0.004], grid, false, &[]);
        }
        assert!((shown[1][0] - shown[2][0]).abs() < 1e-6, "the edge stays straight");
        assert!(((shown[1][0] * grid).round() / grid - shown[1][0]).abs() < 1e-6, "on the grid: {}", shown[1][0]);
        assert!((shown[1][0] - 0.554).abs() <= 0.5 / grid + 1e-4, "followed the mouse: {}", shown[1][0]);
        assert!((shown[0][0] - 0.25).abs() < 1e-6 && (shown[3][0] - 0.25).abs() < 1e-6, "the other edge didn't move");
        assert!((shown[1][1] - 0.25).abs() < 1e-6 && (shown[2][1] - 0.5).abs() < 1e-6, "nor did any height");
        // A warped slice resized: its far edge lands on the grid and the corners in between keep their proportions.
        let mut state = None;
        let mut shown = vec![[0.2, 0.2], [0.6, 0.25], [0.5, 0.6], [0.26, 0.55]];
        snap_step(&mut state, 5, &shown, &[], [0.004, 0.004], grid, false, &[]);
        for _ in 0..40 {
            // (As the side handle does it: every point moves away from the left edge in proportion.)
            let (lo, hi) = (0.2f32, shown.iter().map(|p| p[0]).fold(f32::MIN, f32::max));
            let cur: Vec<[f32; 2]> = shown.iter().map(|p| [lo + (p[0] - lo) * (hi - lo + 0.0013) / (hi - lo), p[1]]).collect();
            shown = snap_step(&mut state, 5, &cur, &[], [0.004, 0.004], grid, false, &[]);
        }
        let right = shown.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        assert!(((right * grid).round() / grid - right).abs() < 1e-5, "the pulled edge is on the grid: {right}");
        assert!((right - 0.652).abs() <= 0.5 / grid + 1e-3, "followed the mouse: {right}");
        let part = |p: [f32; 2]| (p[0] - 0.2) / (right - 0.2);
        assert!((part(shown[2]) - 0.75).abs() < 0.01 && (part(shown[3]) - 0.15).abs() < 0.01, "proportions kept: {shown:?}");
        assert!((shown[0][0] - 0.2).abs() < 1e-5, "the anchored edge stays");
        // A corner of the box pulled (three corners move, the opposite one is the anchor): still a box, on the grid.
        let mut state = None;
        let mut shown = vec![[0.25, 0.25], [0.5, 0.25], [0.5, 0.5], [0.25, 0.5]];
        snap_step(&mut state, 4, &shown, &[], [0.004, 0.004], grid, false, &[]);
        for _ in 0..30 {
            let mut cur = shown.clone();
            cur[1][0] += 0.001;
            cur[2][0] += 0.001;
            cur[2][1] += 0.0007;
            cur[3][1] += 0.0007;
            shown = snap_step(&mut state, 4, &cur, &[], [0.004, 0.004], grid, false, &[]);
        }
        assert_eq!(shown[0], [0.25, 0.25], "the anchor");
        let same = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert!(same(shown[1][0], shown[2][0]) && same(shown[2][1], shown[3][1]) && same(shown[1][1], 0.25) && same(shown[3][0], 0.25), "still a box: {shown:?}");
        assert!((shown[2][0] - 0.53).abs() <= 0.5 / grid + 1e-4 && (shown[2][1] - 0.521).abs() <= 0.5 / grid + 1e-4, "{shown:?}");
        // A turn (every point moved, sideways by how high it sits): left exactly as the mouse made it, never
        // squashed onto the grid.
        let mut state = None;
        let mut shown = vec![[0.3, 0.3], [0.6, 0.3], [0.6, 0.5], [0.3, 0.5]];
        snap_step(&mut state, 6, &shown, &[], [0.004, 0.004], grid, false, &[]);
        let (c, a) = ([0.45f32, 0.4f32], 0.01f32);
        for _ in 0..30 {
            let cur: Vec<[f32; 2]> = shown.iter().map(|p| [c[0] + (p[0] - c[0]) * a.cos() - (p[1] - c[1]) * a.sin(), c[1] + (p[0] - c[0]) * a.sin() + (p[1] - c[1]) * a.cos()]).collect();
            let got = snap_step(&mut state, 6, &cur, &[], [0.004, 0.004], grid, false, &[]);
            assert!(got.iter().zip(&cur).all(|(g, w)| (g[0] - w[0]).abs() < 1e-5 && (g[1] - w[1]).abs() < 1e-5), "a turn isn't snapped");
            shown = got;
        }
        let side = |p: [f32; 2], q: [f32; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
        assert!((side(shown[0], shown[1]) - 0.3).abs() < 1e-3 && (side(shown[1], shown[2]) - 0.2).abs() < 1e-3, "still the same size: {shown:?}");
        // Alt: exactly where the mouse is.
        let mut cur = shown.clone();
        cur[1][0] += 0.0007;
        let want = cur[1][0];
        // (The free point is the raw one: the mouse's travel so far, not the snapped place plus the move.)
        let free = snap_step(&mut state, 2, &cur, &[], [0.004, 0.004], grid, true, &[]);
        assert!((free[1][0] - want).abs() < 0.02);
    }
}

/// Properties for several selected slices at once: opacity, blend, on/off and lock for all of them (the first
/// one's values are shown).
pub(crate) fn group_settings(ui: &mut egui::Ui, mapping: &mut Mapping, ids: &[u64]) {
    let Some(first) = mapping.surfaces.iter().find(|s| ids.contains(&s.id)).cloned() else { return };
    crate::ui::heading_help(ui, format!("{} {} slices selected", icon::SELECTION_ALL, ids.len()), "Changes here apply to all of them · drag one to move them all · arrows nudge them · Shift-click to add or remove one");
    let all = |mapping: &mut Mapping, f: &dyn Fn(&mut Surface)| mapping.surfaces.iter_mut().filter(|s| ids.contains(&s.id)).for_each(f);
    let mut on = first.enabled;
    if toggle(ui, &mut on, "ON").changed() {
        all(mapping, &|s| s.enabled = on);
    }
    let mut locked = first.locked;
    if toggle(ui, &mut locked, label(icon::LOCK, "Lock")).changed() {
        all(mapping, &|s| s.locked = locked);
    }
    let mut opacity = first.opacity;
    if ui.horizontal(|ui| Level::percent(&mut opacity, "Opacity").default(1.0).show(ui)).inner.changed() {
        all(mapping, &|s| s.opacity = opacity);
    }
    let mut blend = first.blend;
    crate::ui::field(ui, "Blend", |ui| {
        choice_buttons(ui, &mut blend, |_, _| {});
    });
    if blend != first.blend {
        all(mapping, &|s| s.blend = blend);
    }
}
