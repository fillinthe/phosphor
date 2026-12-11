//! Mapping Studio: a full workspace for projection mapping. Top: every output, live (the output strip). Left: the
//! selected output's slices and masks. Middle:
//! the output canvas (pinch / ⌘-scroll to zoom, two-finger scroll or middle-drag to pan, snap grid, arrow keys
//! nudge) and the input view (drag each slice's source rectangle on the picture). Right: the selected item.

use std::collections::HashMap;

use egui::UiBuilder;
use phosphor_engine::mapping::MaskShape;

use super::*;

/// How the middle of the studio shows the selected output.
#[derive(Clone, Copy, PartialEq, Default)]
enum View {
    #[default]
    Split,
    Output,
    Input,
}

#[derive(Clone, Copy, Default)]
struct ViewState {
    view: View,
    zoom: f32,
    pan: egui::Vec2,
    snap: bool,
    /// Drag on the canvas to draw a mask by hand.
    drawing: bool,
    /// Drag on the canvas to draw a line slice by hand.
    drawing_line: bool,
    /// Center the view on this output point next frame (Zoom to slice; the pan needs the canvas size).
    zoom_to: Option<[f32; 2]>,
    /// Rulers along the canvas, and the guides dragged out of them.
    rulers: bool,
}

impl ViewState {
    /// Output `key`'s view (its canvas settings), or a fresh one. (PHOSPHOR_STUDIO_RULERS=1: rulers on, for bench
    /// pictures.)
    fn of(ctx: &egui::Context, key: egui::Id) -> ViewState {
        ctx.data(|d| d.get_temp(key)).unwrap_or(ViewState { zoom: 1.0, snap: false, rulers: std::env::var_os("PHOSPHOR_STUDIO_RULERS").is_some(), ..Default::default() })
    }
}

/// Temp-data key: when the Studio was last drawn ("Only selected" ends when it's off screen).
pub(crate) const STUDIO_SHOWN: &str = "phosphor_studio_shown";
/// The Studio's output canvas on screen: (pass drawn, visible area, the output's rect, output id).
pub(crate) const STUDIO_DROP: &str = "phosphor_studio_drop";

enum TreeAction {
    AddSlice(u64),
    /// A slice centered where the canvas was right-clicked (output space 0..1).
    AddSliceAt(u64, [f32; 2]),
    /// (The output, the shape, the slice it goes on: None = the whole output.)
    AddMask(u64, MaskShape, Option<u64>),
    /// Masks from a drawing (SVG / EPS) onto this output.
    ImportMask(u64),
    /// A mask drawn by hand on output `.0` (output space points).
    DrawnMask(u64, Vec<[f32; 2]>),
    /// A mask traced point by point: exactly these corners.
    TracedMask(u64, Vec<[f32; 2]>),
    /// A slice in a shape (triangle, circle, star…): a slice cut by a mask of that shape riding on it.
    ShapedSlice(u64, MaskShape),
    /// A line slice drawn by hand on output `.0`.
    DrawnLine(u64, Vec<[f32; 2]>),
    Duplicate(u64),
    /// A new mask on slice `.1` of output `.0`.
    MaskOn(u64, u64),
    Delete(u64, u64),
    DeleteMany(u64, Vec<u64>),
    /// Put these slices of output `.0` into a new group.
    Group(u64, Vec<u64>),
    AddLayout(u64),
    SwitchLayout(u64),
    /// Copy group / layout `.1` of output `.0` with everything in it.
    DuplicateGroup(u64, u64),
}

pub(crate) fn studio(ui: &mut egui::Ui, st: &mut State) {
    #[cfg(not(target_arch = "wasm32"))]
    super::scan_window(&ui.ctx().clone(), st);
    st.comp.ensure_outputs();
    if !st.comp.outputs.iter().any(|o| o.id == st.mapping_output) {
        st.mapping_output = st.primary_output();
    }
    output_strip(ui, st, 44.0);
    ui.separator();
    let layout = egui::Layout::top_down(egui::Align::Min);
    // Each part in its own clipped area, so nothing spills into its neighbor.
    let part = |ui: &mut egui::Ui, rect: egui::Rect| {
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
        child.set_clip_rect(rect.intersect(ui.clip_rect()));
        child
    };
    // Too narrow for three columns (a side tab): one part at a time.
    if ui.available_width() < 760.0 {
        let key = egui::Id::new("studio_narrow_part");
        let mut pick: u8 = ui.ctx().data(|d| d.get_temp(key)).unwrap_or(1);
        segmented(ui, &mut pick, &[(0, "Slices".to_string()), (1, "Canvas".to_string()), (2, "Properties".to_string())], |_, _, _| {});
        ui.ctx().data_mut(|d| d.insert_temp(key, pick));
        let full = ui.available_rect_before_wrap();
        match pick {
            0 => tree(&mut part(ui, full), st),
            2 => properties(&mut part(ui, full), st),
            _ => canvases(&mut part(ui, full), st),
        }
        ui.allocate_rect(full, Sense::hover());
        return;
    }
    let full = ui.available_rect_before_wrap();
    // MadMapper's way (owner's pick, layout A, 2026-12-05): on the left the list of surfaces with what the picked one
    // is under it; the Input and Output views take the rest. Drag the dividers (double-click: back to the default).
    let left_id = egui::Id::new("studio_left_w");
    let ctx = ui.ctx().clone();
    let stored = |id: egui::Id, default: f32| ctx.data_mut(|d| *d.get_persisted_mut_or(id, default));
    let left_now = stored(left_id, 380.0);
    let left_max = (full.width() - 420.0).max(240.0);
    let left_w = crate::ui::dragged_width(ui, left_id, full.left() + left_now.min(left_max) + 4.0, full.y_range(), 380.0, egui::Rangef::new(260.0, left_max), false);
    let left = egui::Rect::from_min_size(full.min, egui::vec2(left_w, full.height()));
    let list_id = egui::Id::new("studio_list_h");
    let list_now = stored(list_id, full.height() * 0.6);
    let list_max = (full.height() - 160.0).max(140.0);
    let list_h = crate::ui::dragged_height(ui, list_id, full.top() + list_now.min(list_max) + 4.0, left.x_range(), full.height() * 0.6, egui::Rangef::new(120.0, list_max));
    let list = egui::Rect::from_min_size(left.min, egui::vec2(left_w, list_h));
    let props = egui::Rect::from_min_max(egui::pos2(left.left(), list.bottom() + 8.0), left.max);
    let center = egui::Rect::from_min_max(egui::pos2(left.right() + 8.0, full.top()), full.max);
    tree(&mut part(ui, list), st);
    properties(&mut part(ui, props), st);
    canvases(&mut part(ui, center), st);
    ui.allocate_rect(full, Sense::hover());
}

/// The selected output's slices and masks (outputs themselves are in the strip above).
fn tree(ui: &mut egui::Ui, st: &mut State) {
    let mut action = None;
    // The header (MadMapper's way): "Surfaces", then what can be added, then the rest in a ⋯ menu.
    let oid = st.mapping_output;
    crate::ui::toolbar(ui, |ui| {
        ui.label(RichText::new("Surfaces").strong());
        ui.add_space(4.0);
        let State { comp, selected_surface, .. } = &mut *st;
        if let Some(o) = comp.outputs.iter_mut().find(|o| o.id == oid) {
            // What can be added, one row of icons (their words on hover); drawing by hand is on the Output view.
            if crate::ui::small_command(ui, icon::POLYGON).on_hover_text("Add a slice: a picture surface you can corner-pin and warp").clicked() {
                action = Some(TreeAction::AddSlice(o.id));
            }
            ui.menu_button(icon::SHAPES, |ui| {
                crate::ui::hint(ui, "A slice in a shape (cut by a mask riding on it)");
                for &shape in <MaskShape as phosphor_engine::Choice>::OPTIONS.iter().filter(|s| **s != MaskShape::Rectangle) {
                    if crate::ui::command(ui, format!("{} slice", shape.name())).clicked() {
                        action = Some(TreeAction::ShapedSlice(o.id, shape));
                        ui.close();
                    }
                }
            })
            .response
            .on_hover_text("Add a slice in a shape: circle, triangle, star…");
            ui.separator();
            ui.menu_button(RichText::new(icon::SELECTION_PLUS).color(MASK_COLOR), |ui| {
                let vkey = egui::Id::new(("studio_view", o.id));
                if crate::ui::command(ui, label(icon::PEN_NIB, "Draw one by hand")).on_hover_text("Click point by point on the Output view (or drag freehand)").clicked() {
                    let mut vs = ViewState::of(ui.ctx(), vkey);
                    (vs.drawing, vs.drawing_line) = (true, false);
                    ui.ctx().data_mut(|d| d.insert_temp(vkey, vs));
                    ui.close();
                }
                ui.separator();
                let slice = o.mapping.slice_of(*selected_surface).map(|s| (s.id, s.name.clone()));
                if let Some((shape, on)) = super::mapping::mask_shape_items(ui, slice.as_ref().map(|(id, name)| (*id, name.as_str()))) {
                    action = Some(TreeAction::AddMask(o.id, shape, on));
                }
                if import_mask_item(ui) {
                    action = Some(TreeAction::ImportMask(o.id));
                }
            })
            .response
            .on_hover_text("Add a mask: a shape, one drawn by hand, or masks from a drawing or picture");
            super::stage_photo::add_button(ui, o);
        }
        ui.menu_button(icon::DOTS_THREE, |ui| {
            venue_menu(ui, st);
            super::mapping::svg_menu(ui, st, true);
            #[cfg(not(target_arch = "wasm32"))]
            super::mapping::import_mask_button(ui, st);
            outputs_actions(ui, st);
        })
        .response
        .on_hover_text("More: venues (save / load the whole mapping), SVG / EPS, import masks, identify the screens, every output to its screen");
    });
    ui.separator();
    let State { comp, selected_surface, mapping_output, .. } = st;
    crate::ui::column_scroll(ui).id_salt("studio_tree").auto_shrink(false).show(ui, |ui| {
        for o in comp.outputs.iter_mut() {
            if *mapping_output != o.id {
                continue;
            }
            crate::ui::toolbar(ui, |ui| {
                crate::ui::heading(ui, format!("{} {}", icon::PROJECTOR_SCREEN, o.name));
                super::mapping::mapping_switch(ui, &mut o.mapping.enabled);
            });
            let mut acts = Vec::new();
            super::slice_tree::slice_rows(ui, &mut o.mapping, selected_surface, &mut acts);
            super::stage_photo::tree_row(ui, o, selected_surface);
            for a in acts {
                use super::slice_tree::SliceAct;
                match a {
                    SliceAct::Group(ids) => action = Some(TreeAction::Group(o.id, ids)),
                    SliceAct::Duplicate(id) => action = Some(TreeAction::Duplicate(id)),
                    SliceAct::MaskOn(id) => action = Some(TreeAction::MaskOn(o.id, id)),
                    SliceAct::Delete(ids) => action = Some(TreeAction::DeleteMany(o.id, ids)),
                    SliceAct::AddLayout => action = Some(TreeAction::AddLayout(o.id)),
                    SliceAct::SwitchLayout(id) => action = Some(TreeAction::SwitchLayout(id)),
                    SliceAct::DuplicateGroup(id) => action = Some(TreeAction::DuplicateGroup(o.id, id)),
                }
            }
            ui.add_space(6.0);
        }
    });
    if let Some(TreeAction::SwitchLayout(id)) = action {
        st.switch_layout(id, ui.input(|i| i.time));
        return;
    }
    apply_action(ui.ctx(), st, action);
}

/// Adds, duplicates and deletes slices and masks (tree and canvas menus).
fn apply_action(ctx: &egui::Context, st: &mut State, action: Option<TreeAction>) {
    let canvas = (st.comp.width, st.comp.height);
    // Anything new goes into the layout showing now.
    let added = match &action {
        Some(TreeAction::AddSlice(o) | TreeAction::AddSliceAt(o, _) | TreeAction::AddMask(o, _, _) | TreeAction::DrawnMask(o, _) | TreeAction::TracedMask(o, _) | TreeAction::ShapedSlice(o, _) | TreeAction::DrawnLine(o, _)) => Some(*o),
        _ => None,
    };
    // Where it goes: the group or layout clicked last; else the group of the slice or mask picked now; else the
    // layout showing.
    let before = st.selected_surface;
    let into = added.and_then(|oid| st.comp.outputs.iter().find(|o| o.id == oid)).and_then(|o| {
        let exists = |g: u64| o.mapping.groups.iter().any(|x| x.id == g);
        super::slice_tree::into(ctx)
            .filter(|g| exists(*g))
            .or_else(|| before.and_then(|id| o.mapping.surfaces.iter().find(|s| s.id == id).map(|s| s.group).or_else(|| o.mapping.masks.iter().find(|m| m.id == id).map(|m| m.group))).flatten())
            .or_else(|| o.mapping.current_layout())
    });
    apply(st, action, canvas);
    if let (Some(oid), Some(id)) = (added, st.selected_surface)
        && let Some(o) = st.comp.output_mut(oid)
    {
        let layout = into;
        if let Some(s) = o.mapping.surfaces.iter_mut().find(|s| s.id == id && s.group.is_none()) {
            s.group = layout;
        } else if let Some(m) = o.mapping.masks.iter_mut().find(|m| m.id == id && m.group.is_none()) {
            m.group = layout;
        }
    }
}

/// "From a drawing…" at the foot of an Add mask menu: true when picked.
fn import_mask_item(ui: &mut egui::Ui) -> bool {
    if cfg!(target_arch = "wasm32") {
        return false;
    }
    ui.separator();
    let picked = crate::ui::command(ui, label(icon::FILE_ARROW_DOWN, "From a drawing (SVG / EPS)…")).on_hover_text("Each closed shape in the drawing becomes a mask on this output").clicked();
    if picked {
        ui.close();
    }
    picked
}

fn apply(st: &mut State, action: Option<TreeAction>, canvas: (u32, u32)) {
    match action {
        Some(TreeAction::ImportMask(oid)) => {
            st.mapping_output = oid;
            #[cfg(not(target_arch = "wasm32"))]
            super::mapping::import_masks(st);
        }
        Some(TreeAction::AddSlice(oid)) => {
            let id = st.comp.new_id();
            if let Some(o) = st.comp.output_mut(oid) {
                o.mapping.add_surface_in_place(id);
                o.mapping.enabled = true;
            }
            st.selected_surface = Some(id);
        }
        Some(TreeAction::AddSliceAt(oid, at)) => {
            let id = st.comp.new_id();
            if let Some(o) = st.comp.output_mut(oid) {
                let first = o.mapping.surfaces.is_empty();
                let s = o.mapping.add_surface_in_place(id);
                // (The first slice is the whole output wherever you clicked; later ones go where you clicked.)
                if !first {
                    let c = s.center();
                    s.translate(at[0] - c[0], at[1] - c[1]);
                    s.input_from_place();
                }
                o.mapping.enabled = true;
            }
            st.selected_surface = Some(id);
        }
        Some(TreeAction::MaskOn(oid, slice)) => {
            let id = st.comp.new_id();
            if let Some(o) = st.comp.output_mut(oid)
                && o.mapping.add_mask_on(id, slice).is_some()
            {
                st.selected_surface = Some(id);
            }
        }
        Some(TreeAction::AddMask(oid, shape, slice)) => super::mapping::add_mask_from_menu(st, oid, shape, slice),
        Some(TreeAction::ShapedSlice(oid, shape)) => {
            let (mask, slice) = (st.comp.new_id(), st.comp.new_id());
            let canvas = (st.comp.width, st.comp.height);
            if let Some(o) = st.comp.output_mut(oid) {
                let (w, h) = o.size(canvas);
                let aspect = w as f32 / h.max(1) as f32;
                o.mapping.add_mask_shape(mask, shape, aspect);
                if o.mapping.slice_from_mask(mask, slice, aspect).is_some() {
                    if let Some(s) = o.mapping.surfaces.iter_mut().find(|s| s.id == slice) {
                        s.name = format!("{} slice", shape.name());
                    }
                    if let Some(m) = o.mapping.masks.iter_mut().find(|m| m.id == mask) {
                        m.name = format!("{} shape", shape.name());
                    }
                    o.mapping.enabled = true;
                    st.selected_surface = Some(slice);
                }
            }
        }
        Some(TreeAction::DrawnMask(oid, stroke)) => {
            let id = st.comp.new_id();
            if let Some(o) = st.comp.output_mut(oid)
                && o.mapping.add_mask_stroke(id, &stroke).is_some()
            {
                o.mapping.enabled = true;
                st.selected_surface = Some(id);
            }
        }
        Some(TreeAction::TracedMask(oid, points)) => {
            let id = st.comp.new_id();
            if let Some(o) = st.comp.output_mut(oid)
                && o.mapping.add_mask_points(id, points).is_some()
            {
                o.mapping.enabled = true;
                st.selected_surface = Some(id);
            }
        }
        Some(TreeAction::DrawnLine(oid, stroke)) => {
            let id = st.comp.new_id();
            if let Some(o) = st.comp.output_mut(oid)
                && o.mapping.add_line_stroke(id, &stroke).is_some()
            {
                o.mapping.enabled = true;
                st.selected_surface = Some(id);
            }
        }
        Some(TreeAction::Duplicate(sid)) => {
            // (A slice or a mask: the tree and the canvas menu offer it for both.)
            if let Some(id) = st.comp.duplicate_slice(sid).or_else(|| st.comp.duplicate_mask(sid)) {
                st.selected_surface = Some(id);
            }
        }
        Some(TreeAction::Delete(oid, id)) => apply(st, Some(TreeAction::DeleteMany(oid, vec![id])), canvas),
        Some(TreeAction::DeleteMany(oid, ids)) => {
            if let Some(o) = st.comp.output_mut(oid) {
                o.mapping.remove_slices(|s| ids.contains(&s.id));
                o.mapping.masks.retain(|m| !ids.contains(&m.id));
                o.mapping.prune_groups();
            }
            if st.selected_surface.is_some_and(|s| ids.contains(&s)) {
                st.selected_surface = None;
            }
        }
        Some(TreeAction::Group(oid, ids)) => {
            let id = st.comp.new_id();
            if let Some(o) = st.comp.output_mut(oid) {
                o.mapping.group_slices(id, &ids);
            }
        }
        Some(TreeAction::AddLayout(oid)) => {
            let id = st.comp.new_id();
            if let Some(o) = st.comp.output_mut(oid) {
                // The first one takes in what's there; then one more to build the next arrangement in.
                let first = o.mapping.layouts().next().is_none();
                o.mapping.add_layout(id);
                o.mapping.enabled = true;
                if first {
                    let next = st.comp.new_id();
                    if let Some(o) = st.comp.output_mut(oid) {
                        o.mapping.add_layout(next);
                    }
                }
            }
        }
        // (Needs the clock: the tree does it.)
        Some(TreeAction::SwitchLayout(_)) => {}
        Some(TreeAction::DuplicateGroup(oid, gid)) => {
            let mut next = st.comp.next_id;
            if let Some(o) = st.comp.output_mut(oid) {
                o.mapping.duplicate_group(gid, &mut || {
                    next += 1;
                    next - 1
                });
            }
            st.comp.next_id = next;
        }
        None => {}
    }
}

/// The output canvas and/or the input view, with the view toolbar.
fn canvases(ui: &mut egui::Ui, st: &mut State) {
    let oid = st.mapping_output;
    let key = egui::Id::new(("studio_view", oid));
    let mut vs = ViewState::of(ui.ctx(), key);
    let tex = st.output_tex(oid);
    let program = st.texture;
    let canvas = (st.comp.width, st.comp.height);
    let mut edit_on_output = st.output.lock().unwrap().get(&oid).is_some_and(|o| o.edit_mapping);
    let mut action: Option<TreeAction> = None;
    let State { comp, selected_surface, layer_textures, output, thumbs, .. } = st;
    let Some(o) = comp.outputs.iter_mut().find(|o| o.id == oid) else { return };
    ui.horizontal_wrapped(|ui| {
        segmented(ui, &mut vs.view, &[(View::Split, "Input + Output".to_string()), (View::Output, "Output".to_string()), (View::Input, "Input".to_string())], |_, _, _| {});
        ui.separator();
        if crate::ui::command(ui, label(icon::CORNERS_OUT, "Fit")).on_hover_text("Show the whole output").clicked() {
            vs.zoom = 1.0;
            vs.pan = egui::Vec2::ZERO;
        }
        // Zoom so the selected slices fill the view (their outline with a margin).
        let many = super::mapping_points::selected_slices(ui.ctx(), *selected_surface);
        let pts: Vec<[f32; 2]> = o.mapping.surfaces.iter_mut().filter(|s| many.contains(&s.id)).flat_map(|s| {
            let mut v: Vec<[f32; 2]> = super::mapping_points::points_mut(s).into_iter().map(|p| *p).collect();
            v.extend(s.corners);
            v
        }).collect();
        if crate::ui::command_if(ui, !pts.is_empty(), label(icon::MAGNIFYING_GLASS_PLUS, "Zoom to slice")).on_hover_text("Fill the view with the selected slice(s)").clicked() {
            let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
            for p in &pts {
                for k in 0..2 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
            let (w, h) = ((hi[0] - lo[0]).max(0.02), (hi[1] - lo[1]).max(0.02));
            vs.zoom = (0.8 / w.max(h)).clamp(0.25, 12.0);
            vs.zoom_to = Some([(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5]);
        }
        hint(ui, format!("{:.0}%", vs.zoom * 100.0));
        // Show only the selected slices on the output (and projector) while this is on.
        let mut solo = !o.mapping.solo.is_empty();
        crate::ui::icon_toggle(ui, &mut solo, icon::CROSSHAIR).on_hover_text("Only selected: the output shows only the selected slice(s), so you can see which is which on the real object");
        let slices: Vec<u64> = many.iter().copied().filter(|id| o.mapping.surfaces.iter().any(|s| s.id == *id)).collect();
        o.mapping.solo = if solo { if slices.is_empty() { o.mapping.solo.clone() } else { slices.clone() } } else { Vec::new() };
        // Saved sets: pick one to select those slices and show only them.
        ui.menu_button(icon::STACK, |ui| {
            if o.mapping.solo_sets.is_empty() {
                crate::ui::empty_note(ui, "Select some slices, then save them as a set to show on their own in one click.");
            }
            let mut remove = None;
            for (k, (name, ids)) in o.mapping.solo_sets.iter().enumerate() {
                crate::ui::toolbar(ui, |ui| {
                    if crate::ui::command(ui, format!("{name} ({})", ids.len())).on_hover_text("Select these slices and show only them").clicked() {
                        let ids: Vec<u64> = ids.iter().copied().filter(|id| o.mapping.surfaces.iter().any(|s| s.id == *id)).collect();
                        o.mapping.solo = ids.clone();
                        super::mapping_points::select_slices(ui.ctx(), selected_surface, ids);
                        ui.close();
                    }
                    if crate::ui::small_danger(ui, icon::TRASH).on_hover_text("Delete this set (the slices stay)").clicked() {
                        remove = Some(k);
                    }
                });
            }
            if let Some(k) = remove {
                o.mapping.solo_sets.remove(k);
            }
            ui.separator();
            ui.add_enabled_ui(!slices.is_empty(), |ui| {
                if let Some(name) = new_name_menu(ui, "solo_set_name", "Save the selection as a set", "Save") {
                    let name = if name.trim().is_empty() { format!("Set {}", o.mapping.solo_sets.len() + 1) } else { name };
                    o.mapping.solo_sets.push((name, slices.clone()));
                }
            });
        });
        let now = ui.input(|i| i.time);
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(STUDIO_SHOWN), now));
        crate::ui::icon_toggle(ui, &mut vs.rulers, icon::RULER).on_hover_text("Rulers and guides: drag a guide out of a ruler; Snap lands on guides; drag one off the output to remove it");
        crate::ui::icon_toggle(ui, &mut vs.snap, icon::MAGNET).on_hover_text(format!("Snap: a dragged point lands on another slice's point nearby, otherwise on the grid; a dragged or resized slice lands on the grid without bending. Hold {} while dragging to place it freely", crate::menu::command_key()));
        super::output::grid_toggle(ui, &mut o.grid);
        crate::ui::icon_toggle(ui, &mut o.mapping.test_pattern, icon::CHECKERBOARD).on_hover_text("Slice test pattern: a test pattern inside every slice instead of its picture (checks each slice's own alignment)");
        stage_photo_menu(ui, o);
        align_menu(ui, o, *selected_surface);
        if crate::ui::icon_toggle(ui, &mut edit_on_output, icon::MONITOR_PLAY).on_hover_text("Edit on the output (E): the handles show on the output window itself").changed() {
            output.lock().unwrap().entry(oid).or_default().edit_mapping = edit_on_output;
        }
        ui.label(RichText::new(icon::INFO).color(crate::theme::weak())).on_hover_text(format!("Pinch or {}-scroll to zoom, two-finger scroll or middle-drag to pan · click a point or press Tab, then arrows nudge it (Shift = 10 px) · Snap: points land on the grid or on other slices' points", crate::menu::command_key()));
    });
    let area = ui.available_rect_before_wrap();
    // Input on the left, Output on the right, side by side (MadMapper's way); each with a header bar of its own.
    let (out_area, in_area) = match vs.view {
        View::Split => {
            let split = area.left() + area.width() * 0.38;
            (Some(egui::Rect::from_min_max(egui::pos2(split + 4.0, area.top()), area.max)), Some(egui::Rect::from_min_max(area.min, egui::pos2(split - 4.0, area.bottom()))))
        }
        View::Output => (Some(area), None),
        View::Input => (None, Some(area)),
    };
    const HEAD: f32 = 30.0;
    let head = |r: egui::Rect| (egui::Rect::from_min_size(r.min, egui::vec2(r.width(), HEAD)), egui::Rect::from_min_max(egui::pos2(r.left(), r.top() + HEAD + 2.0), r.max));
    let (out_head, out_area) = (out_area.map(|r| head(r).0), out_area.map(|r| head(r).1));
    let (in_head, in_area) = (in_area.map(|r| head(r).0), in_area.map(|r| head(r).1));
    if let Some(h) = out_head {
        let mut hu = ui.new_child(UiBuilder::new().max_rect(h).layout(egui::Layout::left_to_right(egui::Align::Center)));
        hu.painter().rect_filled(h, 4.0, hu.visuals().faint_bg_color);
        hu.add_space(8.0);
        hu.label(RichText::new("Output").strong());
        hu.add_space(6.0);
        // The canvas tools: select (and move), draw a mask, draw a line slice.
        let mut select = !(vs.drawing || vs.drawing_line);
        if crate::ui::icon_toggle(&mut hu, &mut select, icon::CURSOR).on_hover_text("Select and move (click a slice, mask or point; drag to move)").clicked() {
            vs.drawing = false;
            vs.drawing_line = false;
        }
        if crate::ui::icon_toggle(&mut hu, &mut vs.drawing, icon::PEN_NIB).on_hover_text("Draw a mask: click point by point (click the first point, double-click or Enter closes it; Escape cancels), or drag to draw freehand").changed() && vs.drawing {
            vs.drawing_line = false;
        }
        if crate::ui::icon_toggle(&mut hu, &mut vs.drawing_line, icon::LINE_SEGMENTS).on_hover_text("Draw a line slice: drag on the canvas (edges, outlines, LED-like strips)").changed() && vs.drawing_line {
            vs.drawing = false;
        }
        if vs.drawing || vs.drawing_line {
            hu.label(RichText::new(if vs.drawing { "Drawing a mask: click points · Shift = straight · Delete = undo a point · Enter or the first point closes · Esc cancels" } else { "Drawing a line: drag" }).color(MASK_COLOR).small());
        }
    }
    if let Some(h) = in_head {
        let mut hu = ui.new_child(UiBuilder::new().max_rect(h).layout(egui::Layout::left_to_right(egui::Align::Center)));
        hu.painter().rect_filled(h, 4.0, hu.visuals().faint_bg_color);
        hu.add_space(8.0);
        hu.label(RichText::new("Input").strong());
        hu.add_space(6.0);
        crate::ui::hint(&mut hu, "the part of the picture the picked slice takes");
    }
    if let Some(area) = out_area {
        let (ow, oh) = o.size(canvas);
        let aspect = ow as f32 / oh.max(1) as f32;
        let bg = ui.interact(area, key.with("bg"), Sense::click_and_drag());
        if bg.hovered() {
            let (zoom, scroll, pointer) = ui.ctx().input(|i| (i.zoom_delta(), i.smooth_scroll_delta, i.pointer.hover_pos()));
            if zoom != 1.0 {
                // Zoom about the pointer.
                let base = fit_rect(area.shrink(12.0), aspect);
                let new_zoom = (vs.zoom * zoom).clamp(0.25, 12.0);
                if let Some(p) = pointer {
                    let c = base.center() + vs.pan;
                    vs.pan += (p - c) * (1.0 - new_zoom / vs.zoom);
                }
                vs.zoom = new_zoom;
            } else {
                vs.pan += scroll;
            }
        }
        if bg.dragged_by(egui::PointerButton::Middle) {
            vs.pan += bg.drag_delta();
        }
        // Drawing a mask: the pointer's path while the primary button is down, a mask when it's let go.
        let stroke_id = key.with("stroke");
        if bg.clicked() {
            *selected_surface = None;
        }
        let base = fit_rect(area.shrink(12.0), aspect);
        if let Some(c) = vs.zoom_to.take() {
            vs.pan = egui::vec2((0.5 - c[0]) * base.width(), (0.5 - c[1]) * base.height()) * vs.zoom;
        }
        let frame = egui::Rect::from_center_size(base.center() + vs.pan, base.size() * vs.zoom);
        // Where files dropped from the Finder land as new slices (this frame's canvas, for `handle_dropped_files`).
        let pass = ui.ctx().cumulative_pass_nr();
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(STUDIO_DROP), (pass, area, frame, oid)));
        let mut child = ui.new_child(UiBuilder::new().max_rect(area));
        child.set_clip_rect(area.intersect(ui.clip_rect()));
        let p = child.painter().clone();
        p.rect_filled(area, 4.0, crate::theme::PICTURE_BG);
        p.rect_filled(frame, 0.0, Color32::BLACK);
        if let Some(t) = tex {
            paint_texture(&p, t, frame);
        }
        // The stage photo over the output, to line slices up with the real stage (editor only).
        let photo = if o.stage_photo.is_empty() { None } else { thumbs.get_sized(&o.stage_photo, 2048) };
        super::stage_photo::paint(&p, frame, o, photo);
        if vs.snap {
            for k in 1..16 {
                let f = k as f32 / 16.0;
                let stroke = Stroke::new(1.0, crate::theme::over_picture(if k % 4 == 0 { 40 } else { 18 }));
                p.vline(frame.left() + f * frame.width(), frame.y_range(), stroke);
                p.hline(frame.x_range(), frame.top() + f * frame.height(), stroke);
            }
        }
        p.rect_stroke(frame, 0.0, Stroke::new(1.0, crate::theme::line()), StrokeKind::Outside);
        // Tracing a mask point by point (owner, 2026-12-05: "draw a mask myself and not have to manipulate a square
        // 1000 times"): each click a corner, the first point (or a double-click, or Enter) closes it.
        if vs.drawing {
            let pen_id = key.with("pen");
            let mut pen: Vec<[f32; 2]> = ui.ctx().data(|d| d.get_temp(pen_id)).unwrap_or_default();
            let to_out = |p: egui::Pos2| [(p.x - frame.left()) / frame.width(), (p.y - frame.top()) / frame.height()];
            let to_scr = |q: [f32; 2]| egui::pos2(frame.left() + q[0] * frame.width(), frame.top() + q[1] * frame.height());
            let mut close = false;
            // Shift: the next point straight across, up or at 45° from the last one (Illustrator's way).
            let shift = ui.input(|i| i.modifiers.shift);
            let aim = |pen: &[[f32; 2]], p: egui::Pos2| match (shift, pen.last()) {
                (true, Some(last)) => straight_from(to_scr(*last), p),
                _ => p,
            };
            if bg.clicked_by(egui::PointerButton::Primary)
                && let Some(p) = bg.interact_pointer_pos()
            {
                if pen.len() >= 3 && to_scr(pen[0]).distance(p) < 10.0 {
                    close = true;
                } else {
                    let q = to_out(aim(&pen, p));
                    pen.push(q);
                }
            }
            // Delete / Backspace / Cmd+Z: take back the last point (owner, 2026-12-05).
            let undo_point = !pen.is_empty()
                && ui.input_mut(|i| {
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Delete) | i.consume_key(egui::Modifiers::NONE, egui::Key::Backspace) | i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z)
                });
            if undo_point {
                pen.pop();
            }
            let (enter, escape) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
            if (bg.double_clicked() || enter) && pen.len() >= 3 {
                close = true;
            }
            if escape {
                pen.clear();
            }
            if !pen.is_empty() {
                let mut pts: Vec<egui::Pos2> = pen.iter().map(|q| to_scr(*q)).collect();
                if let Some(h) = bg.hover_pos() {
                    pts.push(aim(&pen, h));
                }
                p.add(egui::Shape::line(pts, Stroke::new(2.0, MASK_COLOR)));
                for (i, q) in pen.iter().enumerate() {
                    p.circle_filled(to_scr(*q), if i == 0 && pen.len() >= 3 { 6.0 } else { 4.0 }, MASK_COLOR);
                }
            }
            if close {
                action = Some(TreeAction::TracedMask(o.id, std::mem::take(&mut pen)));
                vs.drawing = false;
            }
            ui.ctx().data_mut(|d| d.insert_temp(pen_id, pen));
        }
        if vs.drawing || vs.drawing_line {
            let to_out = |p: egui::Pos2| [(p.x - frame.left()) / frame.width(), (p.y - frame.top()) / frame.height()];
            let mut stroke: Vec<[f32; 2]> = ui.ctx().data(|d| d.get_temp(stroke_id)).unwrap_or_default();
            if bg.drag_started_by(egui::PointerButton::Primary) {
                stroke.clear();
            }
            if bg.dragged_by(egui::PointerButton::Primary)
                && let Some(p) = bg.interact_pointer_pos()
            {
                stroke.push(to_out(p));
            }
            if stroke.len() > 1 {
                let pts: Vec<egui::Pos2> = stroke.iter().map(|q| egui::pos2(frame.left() + q[0] * frame.width(), frame.top() + q[1] * frame.height())).collect();
                p.add(egui::Shape::line(pts, Stroke::new(2.0, if vs.drawing_line { accent() } else { MASK_COLOR })));
            }
            // (A drag while a traced mask is under way doesn't end it as a freehand one.)
            let tracing = ui.ctx().data(|d| d.get_temp::<Vec<[f32; 2]>>(key.with("pen"))).is_some_and(|p| !p.is_empty());
            if bg.drag_stopped_by(egui::PointerButton::Primary) && !(vs.drawing && tracing) {
                let stroke = std::mem::take(&mut stroke);
                action = Some(if vs.drawing_line { TreeAction::DrawnLine(o.id, stroke) } else { TreeAction::DrawnMask(o.id, stroke) });
                vs.drawing = false;
                vs.drawing_line = false;
            }
            ui.ctx().data_mut(|d| d.insert_temp(stroke_id, stroke));
            if bg.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            }
        }
        // Rulers and guides first: the slices' handles (drawn after) win where they overlap.
        if vs.rulers {
            let size = o.size(canvas);
            super::guides::rulers_and_guides(&mut child, key, area, frame, o, size);
        }
        let touched = mapping_handles(&mut child, frame, &mut o.mapping, selected_surface, true);
        // Snap: what's dragged follows the mouse exactly and only where it is shown is snapped
        // (`mapping_points::snap_step`). Cmd held = free, for a placement between the grid lines (Alt is taken:
        // it resizes from the middle).
        let snap_id = key.with("snap_drag");
        let (dragging, free) = ui.input(|i| (i.pointer.primary_down(), i.modifiers.command));
        // (Several slices dragged together aren't snapped: only the first would land on the grid and the set
        // would come apart by a hair.)
        let alone = super::mapping_points::selected_slices(ui.ctx(), *selected_surface).len() <= 1;
        super::mapping_points::snap_drag(ui.ctx(), snap_id, &mut o.mapping, (*selected_surface).filter(|_| vs.snap && dragging && alone), [8.0 / frame.width(), 8.0 / frame.height()], 64.0, free, &o.guides.clone());
        let _ = touched;
        // The stage photo's frame, when it's picked in the tree (after the slices: its handles win then).
        super::stage_photo::handles(&mut child, key, frame, o, photo);
        // Right-click: what can be done here. The slice under the pointer becomes the selected one.
        let menu_key = key.with("menu_at");
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("studio_canvas_rect"), frame));
        if bg.secondary_clicked()
            && let Some(p) = bg.interact_pointer_pos()
        {
            let at = [(p.x - frame.left()) / frame.width(), (p.y - frame.top()) / frame.height()];
            let near = |s: &phosphor_engine::mapping::Surface| {
                let c = s.center();
                ((c[0] - at[0]) * aspect).hypot(c[1] - at[1]) < 0.12
            };
            if let Some(id) = o.mapping.surfaces.iter().rev().find(|s| if s.model.is_some() || s.line.is_some() { near(s) } else { s.contains(at) }).map(|s| s.id) {
                *selected_surface = Some(id);
            }
            ui.ctx().data_mut(|d| d.insert_temp(menu_key, at));
        }
        bg.context_menu(|ui| {
            let at: [f32; 2] = ui.ctx().data(|d| d.get_temp(menu_key)).unwrap_or([0.5, 0.5]);
            canvas_menu(ui, o, *selected_surface, at, &mut action, &mut vs);
        });
        // Keys: Tab through points, arrows nudge the selected point (or the whole slice), one output pixel a press.
        if bg.hovered() || child.ui_contains_pointer() {
            super::mapping_points::point_keys(ui, &mut o.mapping, *selected_surface, (ow, oh));
        }
    }
    if let Some(area) = in_area {
        input_view(ui, area, o, *selected_surface, program, layer_textures, canvas);
    }
    ui.ctx().data_mut(|d| d.insert_temp(key, vs));
    apply_action(ui.ctx(), st, action);
}

/// Align: line the selected slices and masks up (one alone: with the output), or space three or more evenly.
fn align_menu(ui: &mut egui::Ui, o: &mut phosphor_engine::OutputConfig, selected: Option<u64>) {
    use phosphor_engine::mapping::Align;
    let ids = super::mapping_points::selected_slices(ui.ctx(), selected);
    ui.add_enabled_ui(!ids.is_empty(), |ui| {
        ui.menu_button(icon::ALIGN_CENTER_HORIZONTAL, |ui| {
            hint(ui, if ids.len() == 1 { "One selected: lines up with the output" } else { "Lines them up with each other (Shift-click to select several)" });
            for (k, a) in Align::ALL.into_iter().enumerate() {
                if k == 3 || k == 6 {
                    ui.separator();
                }
                let few = matches!(a, Align::DistributeX | Align::DistributeY) && ids.len() < 3;
                if ui.add_enabled_ui(!few, |ui| crate::ui::command(ui, a.name())).inner.on_disabled_hover_text("Select three or more").clicked() {
                    o.mapping.align(&ids, a);
                    ui.close();
                }
            }
        })
        .response
        .on_hover_text("Line up or space out the selected slices and masks (locked ones stay)");
    });
}

/// "Stage photo": pick a photo of the stage taken from the projector, how strongly it shows, or remove it.
fn stage_photo_menu(ui: &mut egui::Ui, o: &mut phosphor_engine::OutputConfig) {
    let text = icon::IMAGE.to_string();
    crate::ui::field_menu(ui, text, |ui| {
        ui.set_min_width(260.0);
        help(ui, "A photo of the stage taken from where the projector stands: line the slices up with it. Only shows here, never on the output.");
        if crate::ui::command(ui, label(icon::FOLDER_OPEN, if o.stage_photo.is_empty() { "Choose a photo…" } else { "Another photo…" })).clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(super::mapping::PICK_STAGE_PHOTO), o.id));
            ui.close();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if crate::ui::command(ui, label(icon::SCAN, "Scan the stage with a camera…")).on_hover_text("The projector shows patterns, a camera watches: Phosphor makes the photo for you (MadMapper's spatial scanner)").clicked() {
            super::open_scan_window(ui.ctx(), o.id);
            ui.close();
        }
        if !o.stage_photo.is_empty() {
            ui.horizontal(|ui| {
                Level::percent(&mut o.stage_photo_opacity, "Shows").default(0.5).show(ui);
            });
            if danger_button(ui, label(icon::X, "Remove the photo")).clicked() {
                o.stage_photo.clear();
                ui.close();
            }
        }
    })
    .response
    .on_hover_text("A photo of the real stage behind the slices, for lining them up");
}

/// The Studio canvas's right-click menu: the slice under the pointer (warp, shape, line, 3D model, fill, duplicate,
/// delete), then adding slices and masks and the view options.
fn canvas_menu(ui: &mut egui::Ui, o: &mut phosphor_engine::OutputConfig, selected: Option<u64>, at: [f32; 2], action: &mut Option<TreeAction>, vs: &mut ViewState) {
    use phosphor_engine::mapping::{Mesh, SliceShape};
    let oid = o.id;
    // Other slices on this output, for "Copy its look to" (applied at the end, outside the borrow of this slice).
    let others: Vec<(u64, String)> = o.mapping.surfaces.iter().filter(|s| Some(s.id) != selected).map(|s| (s.id, s.name.clone())).collect();
    let mut copy_to: Vec<u64> = Vec::new();
    // (Masks sit over the slices: the topmost one whose shape holds the pointer.)
    let mask_here = {
        let surfaces = &o.mapping.surfaces;
        let masks = &o.mapping.masks;
        let under = masks.iter().rev().find(|m| phosphor_engine::mapping::inside(&m.placed(surfaces).outline(), at));
        under.or_else(|| selected.and_then(|id| masks.iter().find(|m| m.id == id))).map(|m| (m.id, m.name.clone()))
    };
    if let Some(s) = selected.and_then(|id| o.mapping.surfaces.iter_mut().find(|s| s.id == id)) {
        crate::ui::heading(ui, &s.name);
        if !others.is_empty() {
            ui.menu_button(label(icon::COPY, "Copy its look to"), |ui| {
                help(ui, "Opacity, soft edges, color, blend and shape; not where it sits or what it shows");
                if crate::ui::command(ui, "Every other slice here").clicked() {
                    copy_to = others.iter().map(|(id, _)| *id).collect();
                    ui.close();
                }
                ui.separator();
                for (id, name) in &others {
                    if crate::ui::command(ui, name).clicked() {
                        copy_to = vec![*id];
                        ui.close();
                    }
                }
            });
        }
        // A selected mesh point: add or remove the grid line through it (MadMapper's mesh point editing).
        let point = super::mapping_points::selected_point(ui.ctx()).filter(|(sid, _)| *sid == s.id).map(|(_, k)| k);
        if let (Some(k), Some(m)) = (point, s.mesh.clone()) {
            let (i, j) = m.grid_pos(k);
            let mut changed = None;
            crate::ui::toolbar(ui, |ui| {
                ui.label(RichText::new(format!("Point {} (column {}, row {})", k + 1, i + 1, j + 1)).small());
            });
            let col_right = if i < m.cols { i } else { i.saturating_sub(1) };
            let row_below = if j < m.rows { j } else { j.saturating_sub(1) };
            for (text, next) in [
                ("Add a column beside it", m.with_column_after(col_right)),
                ("Add a row beside it", m.with_row_after(row_below)),
                ("Remove its column", m.without_column(i)),
                ("Remove its row", m.without_row(j)),
            ] {
                let can = next.is_some();
                if crate::ui::command_if(ui, can, text).on_disabled_hover_text("Not here: the outer edges stay, and a grid has at most 16 cells a side").clicked() {
                    changed = next;
                    ui.close();
                }
            }
            if let Some(next) = changed {
                s.mesh = Some(next);
                super::mapping_points::select_point(ui.ctx(), None);
            }
            ui.separator();
        }
        let flat = s.model.is_none() && s.line.is_none();
        ui.add_enabled_ui(flat, |ui| {
            ui.menu_button(label(icon::GRID_NINE, "Mesh warp"), |ui| {
                if crate::ui::pick_item(ui, s.mesh.is_none(), "Off: four corners").clicked() {
                    s.set_mesh(false, 3, 3);
                    ui.close();
                }
                for n in [2u32, 3, 4, 6, 8] {
                    let on = s.mesh.as_ref().is_some_and(|m| m.cols == n && m.rows == n);
                    if crate::ui::pick_item(ui, on, format!("{n} × {n} grid")).clicked() {
                        s.set_mesh(true, n, n);
                        ui.close();
                    }
                }
                if let Some(m) = &s.mesh {
                    let (c, r) = (m.cols, m.rows);
                    ui.separator();
                    if crate::ui::command(ui, "Flatten: straighten the grid").clicked() {
                        s.mesh = Some(Mesh::from_corners(&s.corners, c, r));
                        ui.close();
                    }
                }
            });
            ui.menu_button(label(icon::SHAPES, "Shape"), |ui| {
                for shape in SliceShape::ALL {
                    if crate::ui::pick_item(ui, s.shape == shape, shape.name()).clicked() {
                        s.shape = shape;
                        ui.close();
                    }
                }
            });
            if crate::ui::command(ui, label(icon::CORNERS_OUT, "Fill the output")).on_hover_text("Corners back to the edges of the output").clicked() {
                s.mesh = None;
                s.corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
                ui.close();
            }
        });
        let mut bend = s.bend.is_some();
        if flat && crate::ui::toggle(ui, &mut bend, "Curved edges").on_hover_text("Two handles on each edge bend it; the picture follows").changed() {
            s.set_bend(bend);
            ui.close();
        }
        let mut line = s.line.is_some();
        if crate::ui::toggle(ui, &mut line, "Line slice").on_hover_text("The picture runs along a line with a width").changed() {
            s.set_line(line);
            if line {
                s.model = None;
            }
            ui.close();
        }
        if let Some(m) = &mut s.model {
            if crate::ui::toggle(ui, &mut m.calibrating, "Calibrate (pin points)").on_hover_text("Click model points, drag their pins onto the real object; 4+ pins solve the projector").changed() {
                ui.close();
            }
            if !m.pins.is_empty() && crate::ui::danger_button(ui, "Clear calibration pins").clicked() {
                m.pins.clear();
                ui.close();
            }
            if crate::ui::command(ui, "Choose another model…").clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(crate::panels::PICK_MODEL), s.id));
                ui.close();
            }
        }
        let mut model = s.model.is_some();
        if crate::ui::toggle(ui, &mut model, "3D model…").on_hover_text("Map onto a real object from its OBJ model").changed() {
            if model {
                s.model = Some(phosphor_engine::mapping::Model3d::default());
                s.line = None;
                s.mesh = None;
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(crate::panels::PICK_MODEL), s.id));
            } else {
                s.model = None;
            }
            ui.close();
        }
        let id = s.id;
        ui.separator();
        let picked = super::mapping_points::selected_slices(ui.ctx(), selected);
        if picked.len() > 1 && crate::ui::command(ui, label(icon::FOLDER_PLUS, &format!("Group the {} selected slices", picked.len()))).clicked() {
            *action = Some(TreeAction::Group(oid, picked));
            ui.close();
        }
        if crate::ui::command(ui, label(icon::COPY, "Duplicate")).clicked() {
            *action = Some(TreeAction::Duplicate(id));
            ui.close();
        }
        if crate::ui::danger_button(ui, label(icon::TRASH, "Delete")).clicked() {
            *action = Some(TreeAction::Delete(oid, id));
            ui.close();
        }
        ui.separator();
    }
    // The mask under the pointer (or the selected one): a copy of it (to size down inside the first one, say), or
    // gone. The slice under the pointer keeps its own part of the menu above.
    if let Some((id, name)) = mask_here {
        ui.menu_button(label(icon::SELECTION, &format!("Mask: {}", crate::ui::short_name(&name, 24))), |ui| {
            if crate::ui::command(ui, label(icon::COPY, "Duplicate")).on_hover_text("A copy beside it, selected: drag it, or size it by the box around it").clicked() {
                *action = Some(TreeAction::Duplicate(id));
                ui.close();
            }
            if crate::ui::danger_button(ui, label(icon::TRASH, "Delete")).clicked() {
                *action = Some(TreeAction::Delete(oid, id));
                ui.close();
            }
        });
        ui.separator();
    }
    if crate::ui::command(ui, label(icon::PLUS, "Add a slice here")).clicked() {
        *action = Some(TreeAction::AddSliceAt(oid, at));
        ui.close();
    }
    ui.menu_button(label(icon::PLUS, "Add a mask"), |ui| {
        let slice = o.mapping.slice_of(selected).map(|s| (s.id, s.name.clone()));
        if let Some((shape, on)) = super::mapping::mask_shape_items(ui, slice.as_ref().map(|(id, name)| (*id, name.as_str()))) {
            *action = Some(TreeAction::AddMask(oid, shape, on));
        }
        if import_mask_item(ui) {
            *action = Some(TreeAction::ImportMask(oid));
        }
    });
    ui.separator();
    super::mapping::mapping_switch(ui, &mut o.mapping.enabled);
    crate::ui::toggle(ui, &mut o.grid.on, "Alignment grid").on_hover_text("Over the whole output: cells, crosshair, circle, border (settings: right-click GRID in the strip)");
    crate::ui::toggle(ui, &mut o.mapping.test_pattern, "Slice test pattern");
    crate::ui::toggle(ui, &mut vs.snap, "Snap to grid");
    if crate::ui::command(ui, label(icon::CORNERS_OUT, "Fit the view")).clicked() {
        vs.zoom = 1.0;
        vs.pan = egui::Vec2::ZERO;
        ui.close();
    }
    if let Some(src) = selected.and_then(|id| o.mapping.surfaces.iter().find(|s| s.id == id)).cloned() {
        for s in o.mapping.surfaces.iter_mut().filter(|s| copy_to.contains(&s.id)) {
            s.copy_look_from(&src);
        }
    }
}

/// The picture a slice takes its part from, with every slice's input rectangle; the selected one is draggable.
fn input_view(
    ui: &mut egui::Ui,
    area: egui::Rect,
    o: &mut phosphor_engine::OutputConfig,
    selected: Option<u64>,
    program: Option<egui::TextureId>,
    layer_textures: &HashMap<u64, (egui::TextureId, (u32, u32))>,
    canvas: (u32, u32),
) {
    let aspect = canvas.0 as f32 / canvas.1.max(1) as f32;
    let sel_source = o.mapping.surfaces.iter().find(|s| Some(s.id) == selected).and_then(|s| s.layer);
    let tex = sel_source.and_then(|id| layer_textures.get(&id).map(|(t, _)| *t)).or(program);
    // (The caption has the top strip to itself.)
    let frame = fit_rect(egui::Rect::from_min_max(area.min + egui::vec2(12.0, 24.0), area.max - egui::vec2(12.0, 12.0)), aspect);
    let p = ui.painter_at(area);
    p.rect_filled(area, 4.0, crate::theme::PICTURE_BG);
    p.rect_filled(frame, 0.0, Color32::BLACK);
    if let Some(t) = tex {
        paint_texture(&p, t, frame);
    }
    let to_screen = |x: f32, y: f32| egui::pos2(frame.left() + x * frame.width(), frame.top() + y * frame.height());
    for s in o.mapping.surfaces.iter_mut().filter(|s| s.layer == sel_source) {
        let is_sel = Some(s.id) == selected;
        let r = egui::Rect::from_min_max(to_screen(s.input[0], s.input[1]), to_screen(s.input[0] + s.input[2], s.input[1] + s.input[3]));
        let color = if is_sel { accent() } else { crate::theme::ON_PICTURE.gamma_multiply(0.65) };
        p.rect_stroke(r, 0.0, Stroke::new(if is_sel { 2.0 } else { 1.0 }, color), StrokeKind::Middle);
        p.text(r.left_top() + egui::vec2(4.0, 2.0), egui::Align2::LEFT_TOP, &s.name, egui::FontId::proportional(11.0), color);
        if !is_sel {
            continue;
        }
        // Corners resize (keeping the opposite corner), the center moves. Shift (or the Keep proportions lock; Shift
        // then frees it, as in Photoshop) keeps the region's proportions.
        let keep = super::mapping::keeps_proportions(ui.ctx()) != ui.input(|i| i.modifiers.shift);
        let [x0, y0, w, h] = s.input;
        let corners = [(x0, y0), (x0 + w, y0), (x0 + w, y0 + h), (x0, y0 + h)];
        for (i, (cx, cy)) in corners.iter().enumerate() {
            let mut d = [0.0, 0.0];
            point_handle(ui, ui.id().with(("in_corner", s.id, i)), to_screen(*cx, *cy), frame, color, false, &mut d);
            if d != [0.0, 0.0] && keep {
                s.input = super::mapping::resize_keeping(s.input, i, d);
            } else if d != [0.0, 0.0] {
                let (mut l, mut t, mut rr, mut b) = (x0, y0, x0 + w, y0 + h);
                match i {
                    0 => (l, t) = (l + d[0], t + d[1]),
                    1 => (rr, t) = (rr + d[0], t + d[1]),
                    2 => (rr, b) = (rr + d[0], b + d[1]),
                    _ => (l, b) = (l + d[0], b + d[1]),
                }
                let (l, rr) = (l.clamp(0.0, 1.0), rr.clamp(0.0, 1.0));
                let (t, b) = (t.clamp(0.0, 1.0), b.clamp(0.0, 1.0));
                s.input = [l.min(rr), t.min(b), (rr - l).abs().max(0.02), (b - t).abs().max(0.02)];
            }
        }
        let mut d = [0.0, 0.0];
        point_handle(ui, ui.id().with(("in_move", s.id)), r.center(), frame, color, true, &mut d);
        if d != [0.0, 0.0] {
            s.input[0] = (s.input[0] + d[0]).clamp(0.0, 1.0 - s.input[2]);
            s.input[1] = (s.input[1] + d[1]).clamp(0.0, 1.0 - s.input[3]);
        }
        // A mesh slice: its input mesh (which part of the picture lands at each mesh point), point by point.
        let [ix, iy, iw, ih] = s.input;
        if let Some(mesh) = &mut s.mesh {
            let pts = mesh.input_points();
            let at = |p: [f32; 2]| to_screen(ix + p[0] * iw, iy + p[1] * ih);
            let line = Stroke::new(1.0, color.gamma_multiply(0.5));
            for (k, q) in pts.iter().enumerate() {
                let (i, j) = mesh.grid_pos(k);
                if i < mesh.cols {
                    p.line_segment([at(*q), at(pts[k + 1])], line);
                }
                if j < mesh.rows {
                    p.line_segment([at(*q), at(pts[k + mesh.cols as usize + 1])], line);
                }
            }
            let mut moved = None;
            for (k, pt) in pts.iter().enumerate() {
                let mut d = [0.0, 0.0];
                point_handle(ui, ui.id().with(("in_mesh", s.id, k)), at(*pt), frame, color.gamma_multiply(0.8), false, &mut d);
                if d != [0.0, 0.0] {
                    moved = Some((k, [(pt[0] + d[0] / iw.max(0.01)).clamp(0.0, 1.0), (pt[1] + d[1] / ih.max(0.01)).clamp(0.0, 1.0)]));
                }
            }
            if let Some((k, to)) = moved {
                let mut input = pts.clone();
                input[k] = to;
                mesh.input = input;
            }
        }
    }
}

/// The selected slice or mask, or the output's own settings.
/// The selected slice, mask or output of the Studio's output (Studio properties pane and the Inspector).
pub(crate) fn properties(ui: &mut egui::Ui, st: &mut State) {
    let oid = st.mapping_output;
    let clipboard_len = st.fx_clipboard.len();
    let mut fx_action = None;
    let mut shape_act = None;
    let mut combine: Option<(Vec<u64>, u64, phosphor_engine::mapping::Combine)> = None;
    let State {
        comp,
        selected_surface,
        picture_sizes,
        #[cfg(not(target_arch = "wasm32"))]
        projectors,
        ..
    } = st;
    let others = super::mapping::picture_sources(comp, oid);
    let comps: Vec<(u64, String, bool)> = comp.comps.iter().map(|c| (c.id, c.name.clone(), c.in_mix)).collect();
    let (layers, groups) = (&mut comp.layers, &mut comp.groups);
    let canvas = (comp.width, comp.height);
    let Some(o) = comp.outputs.iter_mut().find(|o| o.id == oid) else { return };
    let size = o.size(canvas);
    crate::ui::column_scroll(ui).id_salt("studio_props").auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 150.0).max(80.0);
        let many = super::mapping_points::selected_slices(ui.ctx(), *selected_surface);
        if many.len() > 1 {
            // Two or more masks picked: combine them into one shape (MadMapper's join / subtract / intersect).
            let masks: Vec<u64> = many.iter().copied().filter(|id| o.mapping.masks.iter().any(|m| m.id == *id)).collect();
            if masks.len() >= 2 {
                crate::ui::heading(ui, format!("{} Combine {} masks", icon::UNITE, masks.len()));
                crate::ui::toolbar(ui, |ui| {
                    use phosphor_engine::mapping::Combine;
                    for (glyph, how, tip) in [
                        (icon::UNITE, Combine::Join, "Join: one mask covering everything they cover"),
                        (icon::SUBTRACT, Combine::Subtract, "Subtract: the last-picked mask, less the others"),
                        (icon::INTERSECT, Combine::Intersect, "Intersect: only where they all overlap"),
                    ] {
                        if crate::ui::small_command(ui, label(glyph, how.name())).on_hover_text(tip).clicked() {
                            combine = Some((masks.clone(), selected_surface.unwrap_or(masks[0]), how));
                        }
                    }
                });
                ui.separator();
            }
            super::mapping_points::group_settings(ui, &mut o.mapping, &many);
        } else if let Some(s) = o.mapping.surfaces.iter_mut().find(|s| Some(s.id) == *selected_surface) {
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon::POLYGON).color(accent()));
                toggle_mapped(ui, &mut s.enabled, "ON", ControlTarget::SliceEnabled(s.id));
                crate::ui::text_field(ui, &mut s.name, "", Some(f32::INFINITY));
            });
            // What the picked slice is, in folding sections (MadMapper's way): its shape, its picture and look, effects.
            let sid = s.id;
            crate::ui::section(ui, "studio_sec_shape", format!("{} Shape", icon::BOUNDING_BOX), true, |ui| {
                let Some(s) = o.mapping.surfaces.iter_mut().find(|s| s.id == sid) else { return };
                crate::ui::toolbar(ui, |ui| {
                    if crate::ui::small_command(ui, label(icon::CORNERS_OUT, "Fill the output")).on_hover_text("Its corners to the output's corners").clicked() {
                        s.corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
                        if s.mesh.is_some() {
                            let (c, r) = s.mesh.as_ref().map_or((3, 3), |m| (m.cols, m.rows));
                            s.mesh = Some(phosphor_engine::mapping::Mesh::from_corners(&s.corners, c, r));
                        }
                    }
                    if s.line.is_none() && s.model.is_none() && crate::ui::small_command(ui, label(icon::FRAME_CORNERS, "Picture's shape")).on_hover_text("A straight rectangle with the picture's own proportions (no stretching), as tall as the slice is now").clicked() {
                        s.match_picture_shape(canvas, size);
                    }
                    // The whole of the layer's picture, nothing cut off or stretched (report #310: a tall picture on a
                    // 16:9 canvas took three settings in three places).
                    if let Some(picture) = s.layer.and_then(|id| picture_sizes.get(&id).copied())
                        && s.line.is_none()
                        && s.model.is_none()
                        && crate::ui::small_command(ui, label(icon::IMAGE, "Whole picture")).on_hover_text("Show all of this slice's picture with its own proportions: nothing cut off, nothing stretched. Sets its layer to Fit, the input region to the picture, and the slice to the picture's shape (as tall as it is now)").clicked()
                    {
                        if let Some(l) = layers.iter_mut().find(|l| Some(l.id) == s.layer) {
                            l.fit = phosphor_engine::FitMode::Fit;
                        }
                        s.show_whole_picture(picture, canvas, size);
                    }
                    help(ui, "Click a point on the canvas (or press Tab) to place it by number.");
                });
                shape_act = super::shape_tools::shape_section(ui, &mut o.mapping, sid, size, false);
                if let Some(s) = o.mapping.surfaces.iter_mut().find(|s| s.id == sid) {
                    super::mapping_points::point_fields(ui, s, size);
                }
            });
            crate::ui::section(ui, "studio_sec_look", format!("{} Picture and look", icon::IMAGE), true, |ui| {
                if let Some(s) = o.mapping.surfaces.iter_mut().find(|s| s.id == sid) {
                    surface_settings(ui, s, layers, groups, &others);
                }
            });
            let fx_n = o.mapping.surfaces.iter().find(|s| s.id == sid).map_or(0, |s| s.effects.len());
            crate::ui::section(ui, "studio_sec_fx", format!("{} Effects on this slice ({fx_n})", icon::MAGIC_WAND), fx_n > 0, |ui| {
                // Surface FX: effects on this slice alone (same editor as a layer's).
                if let Some(s) = o.mapping.surfaces.iter_mut().find(|s| s.id == sid)
                    && let Some(a) = super::effects::effects_editor(ui, &mut s.effects, clipboard_len)
                {
                    fx_action = Some((sid, a));
                }
            });
        } else if let Some(m) = o.mapping.masks.iter_mut().find(|m| Some(m.id) == *selected_surface) {
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon::SELECTION).color(MASK_COLOR));
                crate::ui::toggle_mapped(ui, &mut m.enabled, "ON", ControlTarget::MaskEnabled(m.id));
                // (Its help rides in its name row, never a row of its own.)
                help(ui, &format!("{} points · drag them on the canvas; the + between two points adds one; right-click a point to remove it, make it a sharp corner or give it bezier handles", m.points.len()));
                crate::ui::text_field(ui, &mut m.name, "", Some(f32::INFINITY));
            });
            let mid = m.id;
            crate::ui::section(ui, "studio_sec_mask", format!("{} Mask", icon::SELECTION), true, |ui| {
                if let Some(m) = o.mapping.masks.iter_mut().find(|m| m.id == mid) {
                    mask_settings(ui, m);
                }
                super::mapping::mask_attach_row(ui, &mut o.mapping, mid);
            });
            crate::ui::section(ui, "studio_sec_mshape", format!("{} Shape", icon::BOUNDING_BOX), true, |ui| {
                shape_act = super::shape_tools::shape_section(ui, &mut o.mapping, mid, size, true);
            });
        } else {
            // Nothing picked: a line saying so, and the output's own settings folded away (they took the room the
            // list needs; owner, 2026-12-05).
            hint(ui, &format!("Pick a slice or mask in the list or on the canvas · {} slices, {} masks", o.mapping.surfaces.len(), o.mapping.masks.len()));
            crate::ui::section(ui, "studio_sec_output", format!("{} Output settings", icon::PROJECTOR_SCREEN), false, |ui| {
                crate::ui::text_field(ui, &mut o.name, "", Some(f32::INFINITY));
                super::program_picker(ui, o, &comps);
                crate::ui::field(ui, "Size", |ui| {
                    guarded!(ui, o.width, egui::DragValue::new(&mut o.width).range(0..=8192).suffix(" w"));
                    guarded!(ui, o.height, egui::DragValue::new(&mut o.height).range(0..=8192).suffix(" h"));
                    hint(ui, "0 = canvas size");
                });
                color_grade_editor(ui, o.id, &mut o.color);
                #[cfg(not(target_arch = "wasm32"))]
                super::projector::projector_settings(ui, o, projectors);
            });
        }
    });
    if let Some((ids, first, how)) = combine {
        let canvas = (st.comp.width, st.comp.height);
        let mut fresh: Vec<u64> = (0..16).map(|_| st.comp.new_id()).collect();
        if let Some(o) = st.comp.outputs.iter_mut().find(|o| o.id == oid) {
            let (w, h) = o.size(canvas);
            let made = o.mapping.combine_masks(&ids, first, how, w as f32 / h.max(1) as f32, || fresh.pop().unwrap_or(u64::MAX - 1));
            if let Some(id) = made.first() {
                super::mapping_points::select_slices(ui.ctx(), &mut st.selected_surface, made.clone());
                st.selected_surface = Some(*id);
            } else {
                st.notice = Some(crate::ui::notice::problem("Those masks don't make a shape together (Intersect: do they overlap?)"));
            }
        }
    }
    if let Some(a) = shape_act {
        use super::shape_tools::ShapeAct;
        let new = st.comp.new_id();
        if let Some(o) = st.comp.outputs.iter_mut().find(|o| o.id == oid) {
            let made = match a {
                ShapeAct::SliceFromMask(m) => {
                    let (w, h) = o.size((st.comp.width, st.comp.height));
                    o.mapping.slice_from_mask(m, new, w as f32 / h.max(1) as f32)
                }
                ShapeAct::MaskFromSlice(s) => o.mapping.mask_from_slice(s, new),
            };
            if made.is_some() {
                st.selected_surface = made;
            }
        }
    }
    if let Some((sid, a)) = fx_action {
        super::effects::apply_fx_action(st, sid, a);
    }
}

/// `p` moved onto the nearest straight line from `from`: across, up and down, or at 45°.
fn straight_from(from: egui::Pos2, p: egui::Pos2) -> egui::Pos2 {
    let d = p - from;
    let angle = d.y.atan2(d.x);
    let step = std::f32::consts::FRAC_PI_4;
    let snapped = (angle / step).round() * step;
    let dir = egui::vec2(snapped.cos(), snapped.sin());
    from + dir * d.dot(dir).max(0.0)
}

#[cfg(test)]
mod drawing_tests {
    use eframe::egui;
    #[test]
    fn shift_keeps_the_next_point_straight() {
        let from = egui::pos2(0.0, 0.0);
        let p = super::straight_from(from, egui::pos2(100.0, 7.0));
        assert!(p.y.abs() < 1e-3 && (p.x - 100.0).abs() < 1.0, "across: {p:?}");
        let p = super::straight_from(from, egui::pos2(48.0, 52.0));
        assert!((p.x - p.y).abs() < 1e-3, "45°: {p:?}");
        let p = super::straight_from(from, egui::pos2(-3.0, -80.0));
        assert!(p.x.abs() < 1e-3 && p.y < -79.0, "up: {p:?}");
    }
}
