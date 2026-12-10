//! Controller mapping for any control: Learn, built-in OSC addresses, typed OSC/MIDI/key
//! mappings, the mapped badge and Map mode.

use super::*;

pub const LEARN_REQUEST: &str = "phosphor_learn_request";

pub const UNLEARN_REQUEST: &str = "phosphor_unlearn_request";

pub const MAP_REQUEST: &str = "phosphor_map_request";

pub const MAPPED_TARGETS: &str = "phosphor_mapped_targets";

/// Copy this control's mappings / paste the copied ones onto this control (the app keeps the copy).
pub const COPY_MAPS_REQUEST: &str = "phosphor_copy_maps_request";
pub const PASTE_MAPS_REQUEST: &str = "phosphor_paste_maps_request";
/// How many mappings are copied (set by the app each frame), so menus can offer Paste.
pub const MAPS_COPIED: &str = "phosphor_maps_copied";

/// The project's sends (`Composition::control_sends`), published each frame; and add / remove requests.
pub const SENDS: &str = "phosphor_sends";
pub const SEND_REQUEST: &str = "phosphor_send_request";
/// Controls that follow other controls (`Composition::follows`), published each frame; add / remove requests
/// (follower, source, add); and every control by name, published only while a menu asks for it (`WANT_TARGETS`).
pub const FOLLOWS: &str = "phosphor_follows";
pub const FOLLOW_REQUEST: &str = "phosphor_follow_request";
pub const ALL_TARGETS: &str = "phosphor_all_targets";
pub const WANT_TARGETS: &str = "phosphor_want_targets";
/// Mapped controls drawn this frame (`mapped_look`), for "only while on screen" mappings.
pub const SHOWN_TARGETS: &str = "phosphor_shown_targets";
/// Controls whose mappings work only while they're on screen (published by the app), and the request to change it.
pub const ONLY_SHOWN: &str = "phosphor_only_shown";
pub const ONLY_SHOWN_REQUEST: &str = "phosphor_only_shown_request";
/// Key a control's value now on the timeline (`State::key_now`).
pub const KEY_REQUEST: &str = "phosphor_key_request";

/// A copied motion (modulation), for pasting onto another value.
const MOTION_CLIPBOARD: &str = "phosphor_motion_clipboard";

pub(crate) fn request(ui: &egui::Ui, key: &str, target: ControlTarget) {
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(key), target));
}

/// Mappings for the UI: (target, source description).
pub type MappedList = std::sync::Arc<Vec<(ControlTarget, String)>>;

pub(crate) fn mapped_sources(ui: &egui::Ui, target: &ControlTarget) -> Vec<String> {
    ui.ctx()
        .data(|d| d.get_temp::<MappedList>(egui::Id::new(MAPPED_TARGETS)))
        .map(|v| v.iter().filter(|(t, _)| t == target).map(|(_, s)| s.clone()).collect())
        .unwrap_or_default()
}

pub(crate) fn is_mapped(ui: &egui::Ui, target: &ControlTarget) -> bool {
    ui.ctx().data(|d| d.get_temp::<MappedList>(egui::Id::new(MAPPED_TARGETS))).is_some_and(|v| v.iter().any(|(t, _)| t == target))
}

/// The color that says "mapped to a controller" (outline and tint on the control, Map mode, the menu).
pub(crate) const MAPPED: Color32 = crate::theme::MAPPED;

/// Typed-in mapping drafts, remembered per control while the menu is open.
/// The "Map" section of any control's right-click menu: Learn, the built-in OSC address, typed
/// OSC / MIDI CC / key mappings, and Forget.
pub(crate) fn learn_items(ui: &mut egui::Ui, target: &ControlTarget) {
    ui.set_min_width(300.0);
    lock_item(ui, target);
    if crate::ui::command(ui, label(icon::EAR, "Listen: move a knob, send OSC, or press a key")).clicked() {
        request(ui, LEARN_REQUEST, target.clone());
        ui.close();
    }
    if is_mapped(ui, target) {
        let on = ui.ctx().data(|d| d.get_temp::<std::sync::Arc<Vec<ControlTarget>>>(egui::Id::new(ONLY_SHOWN))).is_some_and(|v| v.contains(target));
        let mut want = on;
        if crate::ui::toggle(ui, &mut want, "Only while it's on screen").on_hover_text("Its controller only moves it while this control is showing: one knob for different things on different tabs or pages").changed() {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(ONLY_SHOWN_REQUEST), (target.clone(), want)));
        }
    }
    // (A slider without a control of its own has no value the timeline could set: it isn't offered there.)
    let keyable = !matches!(target, ControlTarget::Slider { .. } | ControlTarget::Button { .. } | ControlTarget::Menu(_));
    if keyable && crate::ui::command(ui, label(icon::DIAMOND, "Key on the timeline")).on_hover_text("Keeps this value at the timeline's playhead (a track for it appears in the Timeline panel)").clicked() {
        request(ui, KEY_REQUEST, target.clone());
        ui.close();
    }
    let address = crate::control::default_osc_address(target);
    ui.horizontal(|ui| {
        ui.label(RichText::new("OSC").small().color(crate::theme::weak()));
        ui.monospace(&address).on_hover_text("Always works, no mapping needed. Send 0–1 (1 = press for buttons and clips). A layer's, group's or slice's name works in place of its number (/phosphor/layer/intro_loop/opacity), and * reaches them all. By place, for a controller page that works on any project: /phosphor/layers/2/… = the second layer from the bottom, /phosphor/selected/layer/… = the selected layer, and after either fx/1/… = its first effect.");
        if crate::ui::small_command(ui, icon::COPY).on_hover_text("Copy address").clicked() {
            ui.ctx().copy_text(address.clone());
        }
    });
    let sources = mapped_sources(ui, target);
    let mapped = (!sources.is_empty()).then(|| sources.join(", "));
    // (A field menu: it stays open while the kind, channel and number are set; Map or a click outside closes it.)
    crate::ui::field_menu(ui, crate::ui::menu_label(icon::PLUG, if mapped.is_some() { "Mapped" } else { "Map to…" }, mapped), |ui| {
        ui.set_min_width(300.0);
        hint(ui, "Type an input by hand (or use Listen above):");
        let id = egui::Id::new(("map_draft", format!("{target:?}")));
        let mut draft: phosphor_engine::ControlSource = ui.ctx().data(|d| d.get_temp(id)).unwrap_or(phosphor_engine::ControlSource::MidiCc { channel: 0, cc: 1 });
        let mut set = false;
        ui.horizontal(|ui| {
            source_editor(ui, ("map_to", format!("{target:?}")), &mut draft);
            set = crate::ui::command(ui, "Map").clicked();
        });
        ui.ctx().data_mut(|d| d.insert_temp(id, draft.clone()));
        if set {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(MAP_REQUEST), (target.clone(), draft)));
            ui.close();
        }
    });
    let sources = mapped_sources(ui, target);
    let copied = ui.ctx().data(|d| d.get_temp::<usize>(egui::Id::new(MAPS_COPIED))).unwrap_or(0);
    if !sources.is_empty() {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Mapped: {}", sources.join(", "))).small().color(MAPPED));
            if crate::ui::small_danger(ui, label(icon::X, "Forget")).clicked() {
                request(ui, UNLEARN_REQUEST, target.clone());
                ui.close();
            }
            if crate::ui::small_command(ui, label(icon::COPY, "Copy")).on_hover_text("Copy these mappings (input, range, value effects) to paste onto another control").clicked() {
                request(ui, COPY_MAPS_REQUEST, target.clone());
                ui.close();
            }
        });
    }
    if copied > 0 && crate::ui::command(ui, label(icon::CLIPBOARD_TEXT, &format!("Paste mapping{} here", if copied == 1 { "" } else { "s" }))).on_hover_text("The copied inputs drive this control too").clicked() {
        request(ui, PASTE_MAPS_REQUEST, target.clone());
        ui.close();
    }
    follow_items(ui, target);
    send_items(ui, target);
}

/// "Follow…": this control takes another control's value whenever that one changes (VDMX: any control is a source).
fn follow_items(ui: &mut egui::Ui, target: &ControlTarget) {
    // (Presses and words have no value of their own to hand on or take.)
    if matches!(target, ControlTarget::Button { .. } | ControlTarget::Menu(_) | ControlTarget::LayerText(_)) {
        return;
    }
    let all: std::sync::Arc<Vec<phosphor_engine::Follow>> = ui.ctx().data(|d| d.get_temp(egui::Id::new(FOLLOWS))).unwrap_or_default();
    let mine: Vec<&phosphor_engine::Follow> = all.iter().filter(|f| f.to.target == *target).collect();
    let title = if mine.is_empty() { "Follow another control…".to_string() } else { format!("Follows ({})", mine.len()) };
    ui.menu_button(label(icon::LINK, &title), |ui| {
        ui.set_min_width(300.0);
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(WANT_TARGETS), true));
        let targets: std::sync::Arc<Vec<(ControlTarget, String)>> = ui.ctx().data(|d| d.get_temp(egui::Id::new(ALL_TARGETS))).unwrap_or_default();
        let name = |t: &ControlTarget| targets.iter().find(|(x, _)| x == t).map_or_else(|| "(removed)".to_string(), |(_, n)| n.clone());
        help(ui, "Whenever the control you pick changes, this one goes with it. Set its part of the fader, curve and range in MIDI / OSC › Links.");
        for f in &mine {
            ui.horizontal(|ui| {
                ui.label(name(&f.source));
                if crate::ui::small_danger(ui, icon::X).on_hover_text("Stop following").clicked() {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(FOLLOW_REQUEST), (target.clone(), f.source.clone(), false)));
                }
            });
        }
        let search_id = egui::Id::new("follow_search");
        let mut search: String = ui.ctx().data(|d| d.get_temp(search_id)).unwrap_or_default();
        text_field(ui, &mut search, &format!("search {} controls", targets.len()), Some(280.0));
        let q = search.to_lowercase();
        crate::ui::column_scroll(ui).max_height(240.0).show(ui, |ui| {
            for (t, n) in targets.iter().filter(|(t, n)| t != target && (q.is_empty() || n.to_lowercase().contains(&q))).take(60) {
                if crate::ui::command(ui, n).clicked() {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(FOLLOW_REQUEST), (target.clone(), t.clone(), true)));
                    ui.close();
                }
            }
        });
        ui.ctx().data_mut(|d| d.insert_temp(search_id, search));
    });
}

/// "Send out…": this control's value goes out as OSC or MIDI whenever it changes (lights, another app, a synth).
fn send_items(ui: &mut egui::Ui, target: &ControlTarget) {
    use phosphor_engine::SendTo;
    let all: std::sync::Arc<Vec<phosphor_engine::ControlSend>> = ui.ctx().data(|d| d.get_temp(egui::Id::new(SENDS))).unwrap_or_default();
    let mine: Vec<SendTo> = all.iter().filter(|s| s.target == *target).map(|s| s.to.clone()).collect();
    let title = if mine.is_empty() { "Send out…".to_string() } else { format!("Send out ({})", mine.len()) };
    ui.menu_button(label(icon::BROADCAST, &title), |ui| {
        ui.set_min_width(280.0);
        help(ui, "Whenever this changes, its value goes out too. OSC goes to the host and port set in the Control Surface (OSC out).");
        for to in &mine {
            ui.horizontal(|ui| {
                ui.label(to.label());
                if crate::ui::small_danger(ui, icon::X).on_hover_text("Stop sending").clicked() {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(SEND_REQUEST), (target.clone(), to.clone(), false)));
                }
            });
        }
        let id = egui::Id::new(("send_draft", format!("{target:?}")));
        let mut draft: SendTo = ui.ctx().data(|d| d.get_temp(id)).unwrap_or(SendTo::Osc { address: "/phosphor/out".into() });
        ui.horizontal(|ui| {
            send_to_editor(ui, &mut draft);
            if crate::ui::command(ui, "Add").clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(SEND_REQUEST), (target.clone(), draft.clone(), true)));
                ui.close();
            }
        });
        ui.ctx().data_mut(|d| d.insert_temp(id, draft));
        #[cfg(not(target_arch = "wasm32"))]
        oscquery_browser(ui, target);
    });
}

/// Pick where a value goes out: OSC (an address), a MIDI CC or a MIDI note, with its numbers. (Another app's OSC
/// Query settings are picked from `oscquery_browser`; they show as their label here.)
pub(crate) fn send_to_editor(ui: &mut egui::Ui, to: &mut phosphor_engine::SendTo) {
    use phosphor_engine::SendTo;
    for (name, make) in [("OSC", SendTo::Osc { address: "/phosphor/out".into() }), ("MIDI CC", SendTo::MidiCc { channel: 0, cc: 20 }), ("Note", SendTo::MidiNote { channel: 0, note: 60 }), ("Arduino", SendTo::Arduino { pin: 9 })] {
        if crate::ui::pick_item(ui, std::mem::discriminant(to) == std::mem::discriminant(&make), name).clicked() && std::mem::discriminant(to) != std::mem::discriminant(&make) {
            *to = make;
        }
    }
    match to {
        SendTo::Osc { address } => {
            text_field(ui, address, "/address", Some(180.0));
        }
        SendTo::MidiCc { channel, cc } => {
            let mut ch = *channel + 1;
            guarded!(ui, ch, egui::DragValue::new(&mut ch).range(1..=16).prefix("ch "));
            *channel = ch - 1;
            guarded!(ui, *cc, egui::DragValue::new(cc).range(0..=127).prefix("CC "));
        }
        SendTo::MidiNote { channel, note } => {
            let mut ch = *channel + 1;
            guarded!(ui, ch, egui::DragValue::new(&mut ch).range(1..=16).prefix("ch "));
            *channel = ch - 1;
            guarded!(ui, *note, egui::DragValue::new(note).range(0..=127).prefix("note "));
        }
        SendTo::Arduino { pin } => {
            guarded!(ui, *pin, egui::DragValue::new(pin).range(0..=63).prefix("PWM pin ")).on_hover_text("A PWM pin of the Arduino chosen in the MIDI / OSC panel (Uno: 3, 5, 6, 9, 10, 11)");
        }
        SendTo::OscTo { .. } => {
            ui.label(to.label());
        }
    }
}

/// "Another app": read an app's OSC Query list (host:port of its OSC Query server) and send to one of its settings.
#[cfg(not(target_arch = "wasm32"))]
fn oscquery_browser(ui: &mut egui::Ui, target: &ControlTarget) {
    use crate::control::oscquery_client::{Fetched, fetch};
    type Shared = std::sync::Arc<std::sync::Mutex<Option<Fetched>>>;
    let (addr_id, result_id, search_id) = (egui::Id::new("oscq_addr"), egui::Id::new("oscq_result"), egui::Id::new("oscq_search"));
    ui.separator();
    crate::ui::heading(ui, "Another app (OSC Query)");
    let mut addr: String = ui.ctx().data_mut(|d| d.get_persisted(addr_id)).unwrap_or_else(|| "127.0.0.1:".into());
    let shared: Shared = ui.ctx().data_mut(|d| d.get_temp_mut_or_default::<Shared>(result_id).clone());
    ui.horizontal(|ui| {
        text_field(ui, &mut addr, "host:port", Some(150.0));
        if crate::ui::command(ui, "Read").on_hover_text("Ask the app at this address (its OSC Query port) what it can be sent").clicked() {
            *shared.lock().unwrap() = None;
            fetch(&addr, shared.clone(), ui.ctx().clone());
        }
    });
    ui.ctx().data_mut(|d| d.insert_persisted(addr_id, addr));
    let found = shared.lock().unwrap().clone();
    match found {
        None => {
            help(ui, "TouchOSC, Chataigne, Resolume, MadMapper, another Phosphor… show their OSC Query port in their settings.");
        }
        Some(Err(e)) => {
            ui.colored_label(crate::theme::WARN, e);
        }
        Some(Ok((host, port, params))) => {
            let mut search: String = ui.ctx().data(|d| d.get_temp(search_id)).unwrap_or_default();
            text_field(ui, &mut search, &format!("search {} settings", params.len()), Some(240.0));
            let q = search.to_lowercase();
            crate::ui::column_scroll(ui).max_height(220.0).show(ui, |ui| {
                for p in params.iter().filter(|p| q.is_empty() || p.address.to_lowercase().contains(&q) || p.description.to_lowercase().contains(&q)).take(80) {
                    let text = if p.description.is_empty() { p.address.clone() } else { format!("{}  ·  {}", p.address, p.description) };
                    if crate::ui::command(ui, text).on_hover_text(format!("Send to {host}:{port}{} ({} to {})", p.address, p.min, p.max)).clicked() {
                        let to = phosphor_engine::SendTo::OscTo { host: host.clone(), port, address: p.address.clone(), min: p.min, max: p.max };
                        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(SEND_REQUEST), (target.clone(), to, true)));
                        ui.close();
                    }
                }
            });
            ui.ctx().data_mut(|d| d.insert_temp(search_id, search));
        }
    }
}

/// Small badge on a control that has a MIDI/OSC/key mapping.
pub(crate) fn mapped_badge(ui: &egui::Ui, resp: &egui::Response, target: &ControlTarget) {
    lock_badge(ui, resp, target);
    mapped_look(ui, resp, target, ui.visuals().widgets.inactive.corner_radius);
}

/// The mapped look and Map mode overlay, without the lock badge (sliders draw their own lock). A mapped control
/// is tinted gold with a gold outline and a dot in its corner, so it reads as mapped at a glance.
pub(crate) fn mapped_dot(ui: &egui::Ui, resp: &egui::Response, target: &ControlTarget) {
    mapped_look(ui, resp, target, egui::CornerRadius::ZERO);
}

/// `mapped_dot` with the control's own corners (square sliders, rounded buttons).
fn mapped_look(ui: &egui::Ui, resp: &egui::Response, target: &ControlTarget, corners: egui::CornerRadius) {
    let mapped = is_mapped(ui, target);
    if mapped {
        ui.ctx().data_mut(|d| d.get_temp_mut_or_default::<Vec<ControlTarget>>(egui::Id::new(SHOWN_TARGETS)).push(target.clone()));
        let painter = ui.painter();
        let rect = resp.rect.shrink(0.5);
        painter.rect_filled(rect, corners, MAPPED.gamma_multiply(0.16));
        painter.rect_stroke(rect, corners, Stroke::new(1.5, MAPPED), egui::StrokeKind::Inside);
        painter.circle_filled(resp.rect.left_top() + egui::vec2(2.5, 2.5), 3.0, MAPPED);
    }
    if ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(MAP_MODE))).unwrap_or(false) {
        map_overlay(ui, resp, target, mapped);
    }
}

pub const MAP_MODE: &str = "phosphor_map_mode";

pub const LEARNING: &str = "phosphor_learning";

/// Map mode: a clickable layer over each mappable control. Click it, then move a knob, send OSC
/// or press a key, and the two are linked. The control itself doesn't change while mapping.
pub(crate) fn map_overlay(ui: &egui::Ui, resp: &egui::Response, target: &ControlTarget, mapped: bool) {
    let learning = ui.ctx().data(|d| d.get_temp::<Option<ControlTarget>>(egui::Id::new(LEARNING))).flatten();
    let active = learning.as_ref() == Some(target);
    let rect = resp.rect.expand(1.5);
    // Click *and* drag, so sliders underneath get neither while mapping.
    let r = ui.interact(rect, resp.id.with("map_overlay"), Sense::click_and_drag());
    let gold = MAPPED;
    let (fill, stroke) = if active {
        let t = ui.ctx().input(|i| i.time) as f32;
        let a = 0.5 + 0.5 * (t * 6.0).sin();
        ui.ctx().request_repaint();
        (gold.gamma_multiply(0.25 + 0.2 * a), Stroke::new(2.0, gold))
    } else if mapped {
        (gold.gamma_multiply(0.12), Stroke::new(1.5, gold))
    } else if r.hovered() {
        (accent().gamma_multiply(0.25), Stroke::new(1.5, accent()))
    } else {
        (accent().gamma_multiply(0.08), Stroke::new(1.0, accent().gamma_multiply(0.7)))
    };
    let p = ui.painter();
    p.rect_filled(rect, 3.0, fill);
    p.rect_stroke(rect, 3.0, stroke, StrokeKind::Outside);
    if r.clicked() || r.drag_started() {
        request(ui, LEARN_REQUEST, target.clone());
    }
    let sources = mapped_sources(ui, target);
    let hint = if active {
        "Now move a knob, send OSC, or press a key".to_string()
    } else if sources.is_empty() {
        "Click to listen, then move a knob / send OSC / press a key".to_string()
    } else {
        format!("Mapped to {} — click to map again, right-click to forget", sources.join(", "))
    };
    r.on_hover_text(hint).right_menu(|ui| learn_items(ui, target));
}

/// The standard right-click menu for a slider: Learn, Modulate, Reset. Returns true on Reset (which also takes
/// off any modulation, so the value really stays at its default).
/// `extra` items come first (`ui::Level` puts a field to type the exact value there).
pub(crate) fn control_menu_with(resp: &egui::Response, target: Option<&ControlTarget>, m: Option<&mut Option<Modulation>>, extra: Option<&mut dyn FnMut(&mut egui::Ui)>) -> bool {
    let mut reset = false;
    resp.right_menu(|ui| {
        if let Some(extra) = extra {
            extra(ui);
            ui.separator();
        }
        if let Some(t) = target {
            learn_items(ui, t);
        }
        let moving = m.as_ref().is_some_and(|m| m.is_some());
        if let Some(m) = m {
            let what = m.as_ref().map(|m| m.source.name().to_string());
            let text = if what.is_some() { "Modulated" } else { "Modulate…" };
            ui.menu_button(crate::ui::menu_label(icon::WAVE_SINE, text, what), |ui| modulation_editor(ui, &mut *m));
            if moving && crate::ui::command(ui, label(icon::PAUSE, "Stop the motion")).on_hover_text("Keeps the value where it is set, without the modulation").clicked() {
                *m = None;
                ui.close();
            }
            let clip = egui::Id::new(MOTION_CLIPBOARD);
            if let Some(motion) = m.as_ref().filter(|_| moving)
                && crate::ui::command(ui, label(icon::COPY, "Copy the motion")).on_hover_text("To paste onto another value").clicked()
            {
                ui.ctx().data_mut(|d| d.insert_temp(clip, Some(motion.clone())));
                ui.close();
            }
            if let Some(motion) = ui.ctx().data(|d| d.get_temp::<Option<Modulation>>(clip)).flatten()
                && crate::ui::command(ui, label(icon::CLIPBOARD_TEXT, "Paste the motion")).on_hover_text("The copied modulation, on this value").clicked()
            {
                *m = Some(motion);
                ui.close();
            }
            if crate::ui::command(ui, label(icon::ARROW_COUNTER_CLOCKWISE, "Reset to default")).on_hover_text("The default value, with no modulation").clicked() {
                *m = None;
                reset = true;
                ui.close();
            }
        } else if crate::ui::command(ui, label(icon::ARROW_COUNTER_CLOCKWISE, "Reset to default")).clicked() {
            reset = true;
            ui.close();
        }
    });
    reset
}

/// Right-click → Map (Learn / OSC / MIDI / key) for a button or value, with the mapped badge.
pub(crate) fn map_menu(ui: &egui::Ui, resp: &egui::Response, target: ControlTarget) {
    mapped_badge(ui, resp, &target);
    resp.right_menu(|ui| learn_items(ui, &target));
}
