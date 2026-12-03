//! The Presets menu of one effect or generator: ready-made settings, yours, and saving the settings as they are now.

use std::cell::RefCell;

use eframe::egui;
use egui_phosphor::regular as icon;
use phosphor_engine::shaders::ShaderDesc;
use phosphor_engine::{BlendMode, ParamMod, ShaderPreset, builtin_presets};

use crate::presets::PresetStore;

thread_local! {
    /// Your saved settings (the menus are drawn on the UI thread only; the folder is read the first time one opens).
    static STORE: RefCell<PresetStore> = RefCell::new(PresetStore::settings());
}

/// The settings a menu works on. Generators have no mix and blend.
pub(crate) struct Settings<'a> {
    pub values: &'a mut Vec<f32>,
    pub mods: &'a mut Vec<ParamMod>,
    pub mix: Option<&'a mut f32>,
    pub blend: Option<&'a mut BlendMode>,
}

/// The file a preset is kept in (the same name for another shader is another file).
fn file_name(shader: &str, name: &str) -> String {
    format!("{shader} - {name}")
}

/// Your presets for one shader: (file name, preset), by name.
fn yours(store: &PresetStore, shader: &str) -> Vec<(String, ShaderPreset)> {
    let mut list: Vec<_> = store.user.iter().filter_map(|p| Some((p.name.clone(), serde_json::from_str::<ShaderPreset>(&p.json).ok()?))).filter(|(_, p)| p.shader == shader).collect();
    list.sort_by_key(|(_, p)| p.name.to_lowercase());
    list
}

/// A small menu button. `keep` says which settings are locked (a preset leaves them as they are). Returns true when a
/// preset was put on.
pub(crate) fn presets_menu(ui: &mut egui::Ui, desc: &ShaderDesc, s: Settings, keep: impl Fn(usize) -> bool) -> bool {
    if desc.params.is_empty() {
        return false;
    }
    let mut picked: Option<ShaderPreset> = None;
    let Settings { values, mods, mix, blend } = s;
    let now = |name: &str| ShaderPreset::of(desc, name, values, mods, mix.as_deref().copied().unwrap_or(1.0), blend.as_deref().copied().unwrap_or_default());
    let menu = crate::ui::field_menu(ui, icon::BOOKMARK_SIMPLE, |ui| {
        ui.set_min_width(230.0);
        STORE.with_borrow_mut(|store| {
            store.ensure_loaded();
            let mine = yours(store, desc.id);
            if let Some(name) = crate::ui::new_name_menu(ui, ("shader_preset", desc.id), "Name these settings", "Save") {
                let saved = serde_json::to_string_pretty(&now(&name)).map_err(|e| e.to_string()).and_then(|json| store.save(&file_name(desc.id, &name), &json));
                if let Err(e) = saved {
                    log::warn!("couldn't save the preset: {e}");
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(FAILED), e));
                }
            }
            if let Some(e) = ui.ctx().data(|d| d.get_temp::<String>(egui::Id::new(FAILED))) {
                ui.colored_label(crate::theme::WARN, format!("Couldn't save it: {e}"));
            }
            crate::ui::column_scroll(ui).max_height(360.0).show(ui, |ui| {
                if !mine.is_empty() {
                    crate::ui::heading(ui, "Yours");
                }
                for (file, p) in &mine {
                    ui.horizontal(|ui| {
                        if crate::ui::command(ui, crate::ui::short_name(&p.name, 28)).on_hover_text("Use these settings").clicked() {
                            picked = Some(p.clone());
                            ui.close();
                        }
                        // (Right after the name: a right-aligned row stretches a menu to the window's width.)
                        if crate::ui::small_danger(ui, icon::TRASH).on_hover_text("Delete this preset").clicked() {
                            store.delete(file);
                        }
                    });
                }
                let ready = builtin_presets(desc);
                if !ready.is_empty() {
                    crate::ui::heading(ui, "Built in");
                }
                for p in ready {
                    if crate::ui::command(ui, p.name.as_str()).clicked() {
                        picked = Some(p);
                        ui.close();
                    }
                }
                if crate::ui::command(ui, crate::ui::label(icon::ARROW_COUNTER_CLOCKWISE, "Defaults")).clicked() {
                    picked = Some(ShaderPreset::default());
                    ui.close();
                }
            });
        });
    });
    menu.response.on_hover_text("Presets: ready-made settings, yours, and saving these settings to use again");
    let Some(p) = picked else { return false };
    ui.ctx().data_mut(|d| d.remove_temp::<String>(egui::Id::new(FAILED)));
    p.apply(desc, values, mods, keep);
    if let Some(m) = mix {
        *m = p.mix.clamp(0.0, 1.0);
    }
    if let Some(b) = blend {
        *b = p.blend;
    }
    true
}

const FAILED: &str = "shader_preset_failed";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::Preset;

    /// Only this shader's presets are listed, by name; a file that can't be read is passed by.
    #[test]
    fn a_shader_lists_its_own_presets() {
        let mut store = PresetStore::settings();
        for (shader, name) in [("glitch", "zed"), ("melt", "wet"), ("glitch", "Able")] {
            let p = ShaderPreset { shader: shader.into(), name: name.into(), ..Default::default() };
            store.user.push(Preset { name: file_name(shader, name), json: serde_json::to_string(&p).unwrap() });
        }
        store.user.push(Preset { name: "broken".into(), json: "{".into() });
        let got: Vec<_> = yours(&store, "glitch").into_iter().map(|(f, p)| (f, p.name)).collect();
        assert_eq!(got, vec![("glitch - Able".to_string(), "Able".to_string()), ("glitch - zed".into(), "zed".into())]);
    }
}
