//! Mixer: one fader strip per layer, one per group (after its members) and MASTER.

use super::*;

pub(crate) fn fader(ui: &mut egui::Ui, value: &mut f32, m: &mut Option<Modulation>, target: ControlTarget, height: f32) {
    Level::percent(value, "Opacity").modulation(m).target(target).vertical(height).show(ui);
}

/// One Mixer strip: card, thumbnail (click selects) and name; `body` adds the controls. Returns true when clicked.
fn strip(ui: &mut egui::Ui, id: u64, is_sel: bool, thumb: Option<egui::TextureId>, aspect: f32, lit: bool, name: RichText, body: impl FnOnce(&mut egui::Ui)) -> bool {
    strip_with_menu(ui, id, is_sel, thumb, aspect, lit, name, None, body)
}

/// A strip whose right-click (on its picture, name or empty parts) opens a layer's Duplicate / Move / Delete menu,
/// the same entries as the layer card's; what was picked lands in `menu`.
#[allow(clippy::too_many_arguments)]
fn strip_with_menu(ui: &mut egui::Ui, id: u64, is_sel: bool, thumb: Option<egui::TextureId>, aspect: f32, lit: bool, name: RichText, menu: Option<&mut Option<super::LayerAction>>, body: impl FnOnce(&mut egui::Ui)) -> bool {
    let card_id = egui::Id::new(("mixer_strip", id));
    let bg = card_background(ui, card_id);
    if let (Some(bg), Some(menu)) = (&bg, menu) {
        bg.right_menu(|ui| {
            if let Some(a) = super::layers::arrange_items(ui) {
                *menu = Some(a);
            }
            ui.separator();
            if let Some(a) = super::layers::delete_item(ui) {
                *menu = Some(a);
            }
        });
    }
    let mut clicked = false;
    let frame = card_frame(ui, is_sel).inner_margin(egui::Margin::same(5)).show(ui, |ui| {
        ui.set_width(78.0);
        ui.vertical_centered(|ui| {
            clicked = thumbnail(ui, thumb, egui::vec2(72.0, 72.0 / aspect), lit).clicked();
            strip_name(ui, name);
            body(ui);
        });
    });
    remember_card(ui, card_id, frame.response.rect);
    clicked || bg.is_some_and(|b| b.clicked())
}

/// A strip's name: always ONE line, cut with an ellipsis to the strip's width, the whole name on hover. (It used to be cut
/// at 12 letters, which let wide letters or a wider Windows font wrap to a second row: the lane grew and pushed the faders
/// and the fx count down.)
fn strip_name(ui: &mut egui::Ui, name: RichText) {
    let full = name.text().to_string();
    ui.add(egui::Label::new(name).truncate()).on_hover_text(full);
}

/// "3 fx" under a strip's fader (lit when running, gray when bypassed; nothing with no effects).
fn fx_count(ui: &mut egui::Ui, effects: &[phosphor_engine::EffectState], bypass: &mut bool, target: ControlTarget) {
    if let Some(r) = super::groups::fx_badge(ui, effects, bypass) {
        map_menu(ui, &r, target);
    }
}

/// ON toggle with Learn on right-click (layers and groups).
fn on_toggle(ui: &mut egui::Ui, enabled: &mut bool, target: ControlTarget) {
    let on = toggle(ui, enabled, "ON");
    mapped_badge(ui, &on, &target);
    on.right_menu(|ui| learn_items(ui, &target));
}

pub(crate) fn mixer(ui: &mut egui::Ui, st: &mut State) {
    // Every layer has its strip (comps have theirs before MASTER), as in Layers and Clips: no comp tabs.
    let aspect = st.aspect();
    let height = (ui.available_height() - 210.0).clamp(80.0, 600.0);
    crossfader(ui, st);
    let State { comp, selected, layer_textures, texture, .. } = st;
    let any_solo = comp.layers.iter().any(|l| l.enabled && l.solo);
    let tex = |id: u64| layer_textures.get(&id).map(|(t, _)| *t);
    // The open comp's layers (and, with several comps, a strip per comp before MASTER).
    let shown: Vec<bool> = vec![true; comp.layers.len()];
    let mut menu_act: Option<(u64, super::LayerAction)> = None;
    let phosphor_engine::Composition { layers, groups, comps, master_fade, master_fade_mod, master_effects, master_fx_bypass, .. } = comp;
    egui::ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            let count = layers.len();
            // Left to right in the order the Layers and Clips lists read top to bottom (the top layer first):
            // it ran the other way (owner, 2026-12-06).
            for i in (0..count).rev() {
                if !shown[i] {
                    continue;
                }
                let layer = &mut layers[i];
                let muted = any_solo && !layer.solo;
                // (Full size, not small: the names were hard to see; owner, 2026-11-14.)
                let name = RichText::new(&layer.name).strong();
                let lit = layer.enabled && !muted;
                let mut picked = None;
                let id = layer.id;
                if strip_with_menu(ui, layer.id, *selected == Some(layer.id), tex(layer.id), aspect, lit, name, Some(&mut picked), |ui| {
                    // Opacity and (movies) Speed side by side, both upright: what's played with most live.
                    ui.horizontal_top(|ui| {
                        fader(ui, &mut layer.opacity, &mut layer.opacity_mod, ControlTarget::LayerOpacity(layer.id), height);
                        if matches!(layer.source, SourceSpec::Movie { .. }) {
                            crate::ui::Level::range(&mut layer.rate, 0.1, 4.0, "Speed").log().default(1.0).vertical(height).target(ControlTarget::LayerSpeed(layer.id)).show(ui);
                        }
                    });
                    crate::ui::toolbar(ui, |ui| {
                        super::layers::show_button(ui, layer);
                        toggle(ui, &mut layer.solo, "S");
                    });
                    crate::ui::toolbar(ui, |ui| {
                        for g in [phosphor_engine::CrossGroup::A, phosphor_engine::CrossGroup::B] {
                            let on = layer.group == g;
                            if crate::ui::pick_item(ui, on, RichText::new(g.name()).small().strong()).on_hover_text("Crossfader side (click again for none)").clicked() {
                                layer.group = if on { phosphor_engine::CrossGroup::None } else { g };
                            }
                        }
                    });
                    choice_combo(ui, ("mix_blend", layer.id), &mut layer.blend, 70.0, true);
                    fx_count(ui, &layer.effects, &mut layer.fx_bypass, ControlTarget::LayerFxBypass(layer.id));
                }) {
                    *selected = Some(layer.id);
                }
                if let Some(a) = picked {
                    menu_act = Some((id, a));
                }
                // A group's strip follows its last member (as read), like a bus.
                let parent = layers[i].parent;
                if let Some(gid) = parent
                    && i.checked_sub(1).and_then(|k| layers.get(k)).and_then(|l| l.parent) != Some(gid)
                    && let Some(g) = groups.iter_mut().find(|g| g.id == gid)
                {
                    let name = RichText::new(format!("{} {}", icon::STACK, g.name)).small().strong().color(accent());
                    if strip(ui, g.id, *selected == Some(g.id), tex(g.id), aspect, g.enabled, name, |ui| {
                        fader(ui, &mut g.opacity, &mut g.opacity_mod, ControlTarget::LayerOpacity(g.id), height);
                        on_toggle(ui, &mut g.enabled, ControlTarget::LayerEnabled(g.id));
                        choice_combo(ui, ("mix_group_blend", g.id), &mut g.blend, 70.0, true);
                        fx_count(ui, &g.effects, &mut g.fx_bypass, ControlTarget::LayerFxBypass(g.id));
                    }) {
                        *selected = Some(g.id);
                    }
                }
            }
            if comps.len() > 1 {
                for c in comps.iter_mut() {
                    let name = RichText::new(format!("{} {}", icon::FRAME_CORNERS, c.name)).small().strong().color(accent());
                    if strip(ui, c.id, *selected == Some(c.id), tex(c.id), aspect, c.enabled, name, |ui| {
                        fader(ui, &mut c.opacity, &mut c.opacity_mod, ControlTarget::LayerOpacity(c.id), height);
                        on_toggle(ui, &mut c.enabled, ControlTarget::LayerEnabled(c.id));
                        choice_combo(ui, ("mix_comp_blend", c.id), &mut c.blend, 70.0, true);
                        fx_count(ui, &c.effects, &mut c.fx_bypass, ControlTarget::LayerFxBypass(c.id));
                    }) {
                        *selected = Some(c.id);
                    }
                }
            }
            // Master strip.
            let name = RichText::new("MASTER").small().strong().color(accent());
            if strip(ui, MASTER_ID, *selected == Some(MASTER_ID), *texture, aspect, true, name, |ui| {
                fader(ui, master_fade, master_fade_mod, ControlTarget::MasterFade, height);
                fx_count(ui, master_effects, master_fx_bypass, ControlTarget::App(phosphor_engine::AppControl::MasterFxBypass));
            }) {
                *selected = Some(MASTER_ID);
            }
        });
    });
    // What a strip's right-click menu asked (after the strips are drawn: it may remove or move a layer).
    if let Some((id, a)) = menu_act {
        let now = ui.input(|i| i.time);
        super::layers::apply_layer_action(st, id, a, now);
    }
}

/// The A ↔ B crossfader across the top of the Mixer (double-click centers it), and Auto-fade: one press glides it to
/// the other side over the time beside it.
fn crossfader(ui: &mut egui::Ui, st: &mut State) {
    let now = ui.input(|i| i.time);
    let auto_target = ControlTarget::App(phosphor_engine::AppControl::AutoFade);
    let gliding = st.control.glide_target(&ControlTarget::App(phosphor_engine::AppControl::Crossfader)).is_some();
    let mut fade = false;
    let mut side: Option<bool> = None;
    let comp = &mut st.comp;
    let target = ControlTarget::App(phosphor_engine::AppControl::Crossfader);
    let used = comp.layers.iter().any(|l| l.group != phosphor_engine::CrossGroup::None);
    // (A toolbar: in a narrow Mixer, Auto, its time, the curve and Speed wrap under the crossfader instead of being cut off.)
    crate::ui::toolbar(ui, |ui| {
        // A and B are buttons: glide all the way to that side over the Auto-fade time, with its easing.
        let a = crate::ui::command(ui, RichText::new("A").strong()).on_hover_text("Glide to A (the A layers) over the fade time; right-click to map it");
        if a.clicked() {
            side = Some(false);
        }
        map_menu(ui, &a, ControlTarget::App(phosphor_engine::AppControl::FadeToA));
        // (Double-click centers it: its default.)
        let width = (ui.available_width() - 360.0).clamp(120.0, 520.0);
        let r = Level::percent(&mut comp.crossfader, "Crossfader").default(0.5).target(target.clone()).width(width).show(ui);
        let r = r.on_hover_text(if used { "Crossfader: left = A layers, right = B layers, center = both · double-click to center" } else { "Crossfader: set layers to A or B below" });
        value_bubble(ui, &r, match comp.crossfader {
            x if x < 0.01 => "A".to_string(),
            x if x > 0.99 => "B".to_string(),
            x => format!("A {:.0}% · B {:.0}%", phosphor_engine::CrossGroup::A.gain(x, comp.fader_curve) * 100.0, phosphor_engine::CrossGroup::B.gain(x, comp.fader_curve) * 100.0),
        });
        let b = crate::ui::command(ui, RichText::new("B").strong()).on_hover_text("Glide to B (the B layers) over the fade time; right-click to map it");
        if b.clicked() {
            side = Some(true);
        }
        map_menu(ui, &b, ControlTarget::App(phosphor_engine::AppControl::FadeToB));
        let towards = if comp.crossfader < 0.5 { "B" } else { "A" };
        let auto = action_button(ui, Act::Go, label(if gliding { icon::HOURGLASS } else { icon::ARROWS_LEFT_RIGHT }, "Auto"))
            .on_hover_text(format!("Glide to {towards} over the time beside it (press again on the way to turn back)"));
        fade = auto.clicked();
        map_menu(ui, &auto, auto_target);
        guarded!(ui, comp.auto_fade_secs, egui::DragValue::new(&mut comp.auto_fade_secs).range(0.0..=60.0).speed(0.05).suffix(" s").max_decimals(1)).on_hover_text("Fade time for A, B and Auto (0 = cut)");
        choice_combo(ui, "fade_ease", &mut comp.fade_ease, 120.0, false).on_hover_text("How A, B and Auto move: Ease out = fast then settling, Linear = steady, Ease in = slow then fast, Ease in and out = slow at both ends");
        choice_combo(ui, "fader_curve", &mut comp.fader_curve, 150.0, false).on_hover_text("How the crossfader shares out A and B. Full in middle: both full at the center, each fades over its far half. Smooth: no dip in the middle. Straight: each fades the whole way (a dip in the middle). Hard cut: switches at the center.");
        crate::ui::Level::range(&mut comp.master_speed, 0.25, 4.0, "Speed").log().default(1.0).width(130.0).target(ControlTarget::App(phosphor_engine::AppControl::MasterSpeed)).tip("Every movie plays this much faster or slower").show(ui);
    });
    if fade {
        st.auto_fade(now);
    }
    if let Some(b) = side {
        st.fade_to_side(b, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Height and width of a strip name laid out in a strip's 78-point column.
    fn laid_out(name: &str) -> egui::Vec2 {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        let mut size = egui::Vec2::ZERO;
        ctx.run_ui(Default::default(), |ui| {
            ui.vertical_centered(|ui| {
                ui.set_width(78.0);
                let before = ui.cursor().min;
                strip_name(ui, RichText::new(name).strong());
                size = egui::vec2(ui.min_rect().width(), ui.cursor().min.y - before.y);
            });
        })
        .textures_delta
        .clear();
        size
    }

    #[test]
    fn a_long_layer_name_stays_on_one_line() {
        let one = laid_out("Kick").y;
        for name in ["A very long layer name that goes on and on", "WWWWWWWWWWWWWWWWWWWW", "Mapa de proyección del escenario principal", "Überlängenvorschlag für Fußgängerzonenbeleuchtung"] {
            let s = laid_out(name);
            assert!((s.y - one).abs() < 0.5, "{name:?} took {} high, one line is {one}", s.y);
            assert!(s.x <= 78.5, "{name:?} is {} wide", s.x);
        }
    }
}
