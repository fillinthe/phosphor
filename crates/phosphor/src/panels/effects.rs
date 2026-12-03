//! Effect stacks: editor, reorder, add/remove.

use super::*;

pub enum FxAction {
    /// Copy the effect at this index right after itself (needs a fresh id from the composition).
    Duplicate(usize),
    Browse(Option<egui::Pos2>),
    CopyChain,
    PasteChain,
    /// An effect dragged in from the Effects panel.
    Add(&'static str),
}

/// Drag payload for reordering effects (distinct from the layer payload).
#[derive(Clone, Copy)]
pub(crate) struct FxDrag(u64);

/// An effect chain editor: collapsible cards, drag to reorder, copy/paste whole chains.
pub(crate) fn effects_editor(ui: &mut egui::Ui, effects: &mut Vec<EffectState>, clipboard_len: usize) -> Option<FxAction> {
    effects_list(ui, "Effects", "No effects yet. Effects run top to bottom; drag the handle to reorder.", effects, clipboard_len)
}

/// `effects_editor` with its own heading and words for when it's empty (a clip's or file's chain).
pub(crate) fn effects_list(ui: &mut egui::Ui, heading: &str, empty: &str, effects: &mut Vec<EffectState>, clipboard_len: usize) -> Option<FxAction> {
    let top = ui.cursor().min;
    let action = effects_list_body(ui, heading, empty, effects, clipboard_len);
    // An effect carried from the Effects panel drops anywhere on the list (it's added at the end).
    if !egui::DragAndDrop::has_payload_of_type::<crate::explorer::PaletteDrag>(ui.ctx()) {
        return action;
    }
    let area = egui::Rect::from_min_max(top, egui::pos2(ui.max_rect().right(), ui.cursor().min.y.max(top.y + 40.0)));
    let zone = ui.interact(area, ui.id().with(("fx_drop", heading)), Sense::hover());
    let carried = zone.dnd_hover_payload::<crate::explorer::PaletteDrag>().and_then(|p| p.effect);
    let p = ui.painter();
    if carried.is_some() {
        p.rect_filled(area, 6.0, accent().gamma_multiply(0.12));
        p.rect_stroke(area, 6.0, Stroke::new(2.0, accent()), StrokeKind::Outside);
    } else {
        p.rect_stroke(area, 6.0, Stroke::new(1.0, accent().gamma_multiply(0.5)), StrokeKind::Outside);
    }
    match crate::ui::drop_payload::<crate::explorer::PaletteDrag>(&zone).and_then(|p| p.effect) {
        Some(id) => Some(FxAction::Add(id)),
        None => action,
    }
}

fn effects_list_body(ui: &mut egui::Ui, heading: &str, empty: &str, effects: &mut Vec<EffectState>, clipboard_len: usize) -> Option<FxAction> {
    let mut action: Option<FxAction> = None;
    crate::ui::toolbar(ui, |ui| {
        crate::ui::heading(ui, heading);
        let add = crate::ui::command(ui, label(icon::PLUS, "Add effect")).on_hover_text("Browse effects with previews");
        if add.clicked() {
            action = Some(FxAction::Browse(Some(add.rect.left_bottom())));
        }
        // (Right after Add effect, not pinned to the right edge: in a narrow column or a longer language a
        // right-aligned pair landed on the button.)
        ui.add_space(6.0);
        {
            // Icons only: the row has to fit narrow columns (names on hover); each wraps on its own.
            if crate::ui::command_if(ui, !effects.is_empty(), icon::COPY).on_hover_text("Copy this whole chain").clicked() {
                action = Some(FxAction::CopyChain);
            }
            if crate::ui::command_if(ui, clipboard_len > 0, icon::CLIPBOARD_TEXT).on_hover_text("Paste: append the copied chain").clicked() {
                action = Some(FxAction::PasteChain);
            }
        }
        // The empty list's help in the heading row (as an icon it was a row of its own).
        if effects.is_empty() && crate::ui::help_icons() {
            help(ui, empty);
        }
    });
    if effects.is_empty() && !crate::ui::help_icons() {
        help(ui, empty);
    }
    let mut remove = None;
    let mut swap = None;
    let mut duplicate: Option<usize> = None;
    let mut drop: Option<(u64, u64)> = None;
    let count = effects.len();
    for (i, fx) in effects.iter_mut().enumerate() {
        let Some(desc) = shaders::effect(&fx.effect) else { continue };
        let fill = if fx.enabled { ui.visuals().faint_bg_color } else { ui.visuals().panel_fill };
        let frame = egui::Frame::group(ui.style()).fill(fill).corner_radius(6).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let id = ui.make_persistent_id(("fx", fx.id));
            let state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);
            let header = state.show_header(ui, |ui| {
                let handle = ui.add(egui::Label::new(RichText::new(icon::DOTS_SIX_VERTICAL).color(crate::theme::weak())).sense(Sense::drag()));
                handle.dnd_set_drag_payload(FxDrag(fx.id));
                handle.on_hover_text("Drag to reorder");
                let locked = is_locked(ui, &ControlTarget::EffectEnabled(fx.id));
                // (The name gets what's left after the five buttons on the right: a long name is cut short, whole
                // on hover, instead of running under them.)
                let reserve = 5.0 * (crate::ui::CONTROL_H + ui.spacing().item_spacing.x) + if fx.mix < 0.999 { 44.0 } else { 0.0 };
                let room = (ui.available_width() - reserve).max(60.0);
                let on = ui.allocate_ui_with_layout(egui::vec2(room, crate::ui::CONTROL_H), egui::Layout::left_to_right(egui::Align::Center), |ui| crate::ui::toggle_locked(ui, &mut fx.enabled, desc.name, locked)).inner;
                mapped_badge(ui, &on, &ControlTarget::EffectEnabled(fx.id));
                on.right_menu(|ui| {
                    learn_items(ui, &ControlTarget::EffectEnabled(fx.id));
                    ui.separator();
                    if crate::ui::command(ui, label(icon::ARROW_COUNTER_CLOCKWISE, "Reset all controls")).clicked() {
                        fx.values = desc.defaults();
                        fx.mods.clear();
                        fx.mix = 1.0;
                        ui.close();
                    }
                    if crate::ui::command(ui, label(icon::COPY, "Duplicate")).clicked() {
                        duplicate = Some(i);
                        ui.close();
                    }
                    if crate::ui::command(ui, label(icon::ARROW_UP, "Earlier in the chain")).clicked() && i > 0 {
                        swap = Some((i, i - 1));
                        ui.close();
                    }
                    if crate::ui::command(ui, label(icon::ARROW_DOWN, "Later in the chain")).clicked() && i + 1 < count {
                        swap = Some((i, i + 1));
                        ui.close();
                    }
                    if crate::ui::danger_button(ui, label(icon::TRASH, "Remove")).clicked() {
                        remove = Some(i);
                        ui.close();
                    }
                });
                if fx.mix < 0.999 {
                    hint(ui, format!("{:.0}%", fx.mix * 100.0));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::small_danger(ui, icon::TRASH).on_hover_text("Remove effect").clicked() {
                        remove = Some(i);
                    }
                    if crate::ui::small_command(ui, icon::ARROW_DOWN).on_hover_text("Later in the chain").clicked() && i + 1 < count {
                        swap = Some((i, i + 1));
                    }
                    if crate::ui::small_command(ui, icon::ARROW_UP).on_hover_text("Earlier in the chain").clicked() && i > 0 {
                        swap = Some((i, i - 1));
                    }
                    let fx_id = fx.id;
                    let locks: Vec<bool> = (0..desc.params.len()).map(|index| is_locked(ui, &ControlTarget::EffectParam { effect: fx_id, index })).collect();
                    let settings = crate::ui::Settings { values: &mut fx.values, mods: &mut fx.mods, mix: (!is_locked(ui, &ControlTarget::EffectMix(fx_id))).then_some(&mut fx.mix), blend: Some(&mut fx.blend) };
                    crate::ui::presets_menu(ui, desc, settings, |i| locks[i]);
                    // Before / after: the picture without this one effect while the button is held.
                    let key = egui::Id::new(("fx_compare", fx.id));
                    let was: Option<bool> = ui.ctx().data(|d| d.get_temp(key));
                    if fx.enabled || was.is_some() {
                        let held = crate::ui::small_command(ui, icon::EYE_SLASH).on_hover_text("Hold to see the picture without this effect").is_pointer_button_down_on();
                        match (held, was) {
                            (true, None) => {
                                ui.ctx().data_mut(|d| d.insert_temp(key, fx.enabled));
                                fx.enabled = false;
                            }
                            (false, Some(on)) => {
                                fx.enabled = on;
                                ui.ctx().data_mut(|d| d.remove_temp::<bool>(key));
                            }
                            _ => {}
                        }
                    }
                });
            });
            header.body(|ui| {
                for (pi, p) in desc.params.iter().enumerate() {
                    param_slider(ui, &mut fx.values, &mut fx.mods, pi, p, Some(ControlTarget::EffectParam { effect: fx.id, index: pi }));
                }
                ui.horizontal(|ui| {
                    Level::percent(&mut fx.mix, "Mix").target(ControlTarget::EffectMix(fx.id)).width((ui.available_width() - 110.0).max(80.0)).tip("How much of this effect: 0% = bypassed").show(ui);
                    choice_combo(ui, ("fx_blend", fx.id), &mut fx.blend, 96.0, true).on_hover_text("How the effect's result lands on the picture it was given (Normal = a plain mix)");
                    // The masks are for layers (they cut what's below), not effects.
                    if fx.blend.is_mask() || fx.blend.is_wipe() {
                        fx.blend = phosphor_engine::BlendMode::Normal;
                    }
                });
            });
        });
        if let Some(p) = crate::ui::drop_payload::<FxDrag>(&frame.response) {
            drop = Some((p.0, fx.id));
        }
        if frame.response.dnd_hover_payload::<FxDrag>().is_some_and(|p| p.0 != fx.id) {
            ui.painter().rect_stroke(frame.response.rect, 6.0, Stroke::new(2.0, accent()), StrokeKind::Outside);
        }
    }
    if let Some((from, onto)) = drop
        && from != onto
        && let Some(a) = effects.iter().position(|e| e.id == from)
        && let Some(b) = effects.iter().position(|e| e.id == onto)
    {
        let moved = effects.remove(a);
        effects.insert(b, moved);
    }
    if let Some((a, b)) = swap {
        effects.swap(a, b);
    }
    if let Some(i) = remove {
        let gone = effects.remove(i);
        log::info!(target: "phosphor::action", "effect removed: {} ({} left in that chain)", gone.effect, effects.len());
    }
    if let Some(i) = duplicate {
        action = Some(FxAction::Duplicate(i));
    }
    action
}

pub(crate) fn apply_fx_action(st: &mut State, target: u64, action: FxAction) {
    match action {
        FxAction::Browse(pos) => st.fx_browser = Some(crate::explorer::FxBrowser::new(target, false, pos)),
        FxAction::Duplicate(i) => {
            let id = st.comp.new_id();
            if let Some(chain) = st.comp.effects_mut(target)
                && let Some(fx) = chain.get(i).cloned()
            {
                chain.insert(i + 1, phosphor_engine::EffectState { id, ..fx });
            }
        }
        FxAction::CopyChain => {
            st.fx_clipboard = st.comp.effects(target).cloned().unwrap_or_default();
        }
        FxAction::PasteChain => append_effects(st, target, st.fx_clipboard.clone()),
        FxAction::Add(id) => add_effect_to(st, target, id),
    }
}

/// Appends effects (copied or saved) to a layer's chain or MASTER, with fresh ids.
pub fn append_effects(st: &mut State, target: u64, effects: Vec<phosphor_engine::EffectState>) {
    let effects = st.comp.adopt_effects(effects);
    if let Some(chain) = st.comp.effects_mut(target) {
        chain.extend(effects);
    }
}

/// Adds an effect to a chain: with the settings made on the Effects panel's picked tile when it's this effect
/// (so the + list, a tile dropped on the Inspector's list and the browser all bring what was set up), else its defaults.
pub fn add_effect_to(st: &mut State, target: u64, effect: &str) {
    let (values, mods, mix) = match st.explorer.setup_for(effect) {
        Some(setup) => setup,
        None => {
            let Some(fx) = st.comp.new_effect(effect) else { return };
            (fx.values, Vec::new(), fx.mix)
        }
    };
    add_effect_as(st, target, effect, values, mods, mix);
}

/// A new effect set up in advance (the explorer's picked tile): its control values, modulation and mix. Also
/// Launch › Fade (it blends in) and the Recent list.
fn prepare_effect(st: &mut State, effect: &str, values: Vec<f32>, mods: Vec<phosphor_engine::ParamMod>, mix: f32, live: bool) -> Option<EffectState> {
    let mut fx = st.comp.new_effect(effect)?;
    if values.len() == fx.values.len() {
        fx.values = values;
        fx.mods = mods;
    }
    fx.mix = mix;
    // With Launch → Fade, a new effect blends in instead of popping on (only on a chain that's showing: one saved
    // in a clip that isn't playing would be left at 0%, the fade never finding it).
    if st.comp.launch.fade && live {
        st.fx_fades.push((fx.id, st.mod_inputs.time, st.comp.launch.fade_secs.max(0.05), fx.mix));
        fx.mix = 0.0;
    }
    st.explorer.recent.retain(|r| r != effect);
    st.explorer.recent.insert(0, effect.to_string());
    st.explorer.recent.truncate(12);
    Some(fx)
}

/// Adds an effect set up in advance (the explorer's picked tile) to a chain (MASTER, a layer, group, comp or a
/// layer's clip chain).
pub fn add_effect_as(st: &mut State, target: u64, effect: &str, values: Vec<f32>, mods: Vec<phosphor_engine::ParamMod>, mix: f32) {
    let live = phosphor_engine::chain_clip(target).is_none_or(|k| st.comp.layers.iter().any(|l| l.clip_effects_from == phosphor_engine::EffectsOwner::Clip(k)));
    let Some(fx) = prepare_effect(st, effect, values, mods, mix, live) else { return };
    let on = if target == phosphor_engine::MASTER_ID { "MASTER".to_string() } else if let Some(l) = phosphor_engine::chain_layer(target).and_then(|l| st.comp.layer(l)) { format!("the clip on layer \"{}\"", l.name) } else if let Some(k) = phosphor_engine::chain_clip(target) { format!("clip {k}") } else { st.comp.layer(target).map(|l| format!("layer \"{}\"", l.name)).or_else(|| st.comp.group(target).map(|g| format!("group \"{}\"", g.name))).or_else(|| st.comp.comp(target).map(|c| format!("comp \"{}\"", c.name))).unwrap_or_else(|| "?".into()) };
    log::info!(target: "phosphor::action", "effect added: {effect} on {on}");
    if let Some(chain) = st.comp.effects_mut(target) {
        chain.push(fx);
    }
}

/// Adds an effect to a media file's own chain (with the picked tile's settings when it's this effect): it comes
/// with the file wherever it plays. Returns whether the file is playing somewhere now (None: not in the media bin).
pub fn add_effect_to_file(st: &mut State, path: &str, effect: &str) -> Option<bool> {
    st.comp.media_bin.iter().find(|m| m.path == path)?;
    let (values, mods, mix) = match st.explorer.setup_for(effect) {
        Some(setup) => setup,
        None => {
            let fx = st.comp.new_effect(effect)?;
            (fx.values, Vec::new(), fx.mix)
        }
    };
    let owner = phosphor_engine::EffectsOwner::File(path.to_string());
    let playing = st.comp.layers.iter().any(|l| l.clip_effects_from == owner);
    let fx = prepare_effect(st, effect, values, mods, mix, playing)?;
    log::info!(target: "phosphor::action", "effect added: {effect} on the file {path}");
    st.comp.add_file_effect(path, fx).then_some(playing)
}

/// Adds an effect to one clip (slot `slot` on `layer`): it belongs to the clip and comes back whenever it plays.
/// A clip playing now gets it on its layer's clip chain right away; otherwise it waits in the clip
/// (`clip_own_chain` is both). Returns whether it went on live.
pub fn add_effect_to_clip(st: &mut State, layer: u64, slot: usize, effect: &str, values: Vec<f32>, mods: Vec<phosphor_engine::ParamMod>, mix: f32) -> Option<bool> {
    let l = st.comp.layer(layer)?;
    let clip_id = l.clips.get(slot).filter(|k| !k.is_empty())?.id;
    let playing = l.clip_effects_from == phosphor_engine::EffectsOwner::Clip(clip_id);
    add_effect_as(st, phosphor_engine::clip_own_chain(clip_id), effect, values, mods, mix);
    Some(playing)
}
