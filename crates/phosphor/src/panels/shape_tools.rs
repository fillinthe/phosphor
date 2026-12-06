//! The "Shape" box in the Studio's properties, for the picked slice or mask (MadMapper's way): its exact place and
//! size in output pixels, mirror it, and turn a mask into a slice cut to its shape or a slice into a mask.

use phosphor_engine::mapping::Mapping;

use super::*;

/// What the Shape box asks for that needs new ids (done by the caller).
pub(crate) enum ShapeAct {
    SliceFromMask(u64),
    MaskFromSlice(u64),
}

/// The Shape box for slice or mask `id` (`size` = the output in pixels; `is_mask` says which).
pub(crate) fn shape_section(ui: &mut egui::Ui, mapping: &mut Mapping, id: u64, size: (u32, u32), is_mask: bool) -> Option<ShapeAct> {
    let mut act = None;
    crate::ui::heading(ui, format!("{} Shape", icon::BOUNDING_BOX));
    let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let aspect = w / h;
    let Some(b) = mapping.shape_box(id, aspect) else { return None };
    let mut v = [b[0] * w, b[1] * h, b[2] * w, b[3] * h];
    let mut changed = false;
    crate::ui::toolbar(ui, |ui| {
        for (k, name) in ["X", "Y", "W", "H"].into_iter().enumerate() {
            let r = ui.add(egui::DragValue::new(&mut v[k]).speed(0.5).fixed_decimals(0).prefix(format!("{name} ")).suffix(" px"));
            changed |= r.changed();
        }
    });
    if changed {
        mapping.set_shape_box(id, [v[0] / w, v[1] / h, v[2].max(1.0) / w, v[3].max(1.0) / h], aspect);
    }
    crate::ui::toolbar(ui, |ui| {
        if crate::ui::small_command(ui, label(icon::ARROWS_LEFT_RIGHT, "Mirror")).on_hover_text("Flip the shape left to right (a slice's picture stays the right way round)").clicked() {
            mapping.mirror_shape(id, true, aspect);
        }
        if crate::ui::small_command(ui, label(icon::ARROWS_DOWN_UP, "Mirror")).on_hover_text("Flip the shape top to bottom").clicked() {
            mapping.mirror_shape(id, false, aspect);
        }
        if is_mask {
            if crate::ui::small_command(ui, label(icon::POLYGON, "Make a slice")).on_hover_text("A new slice the size of this mask, cut to its shape (the mask rides on it: only its inside shows)").clicked() {
                act = Some(ShapeAct::SliceFromMask(id));
            }
        } else if crate::ui::small_command(ui, label(icon::SELECTION, "Make a mask")).on_hover_text("A new mask with this slice's outline").clicked() {
            act = Some(ShapeAct::MaskFromSlice(id));
        }
    });
    act
}
