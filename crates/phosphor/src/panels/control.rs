//! MIDI/OSC settings and the mapping list.

use super::*;

pub(crate) fn control(ui: &mut egui::Ui, st: &mut State) {
    // The mappings keep their own part of the panel, made taller or shorter by dragging the line above them, and
    // the settings scroll in what's left (report #308: under all the settings the list had a sliver of room).
    let h = ui.available_height();
    egui::Panel::bottom("control_mappings")
        .resizable(true)
        .default_size((h * 0.5).max(160.0))
        .size_range(90.0..=(h - 60.0).max(90.0))
        .frame(egui::Frame::NONE.inner_margin(egui::Margin { top: 6, ..Default::default() }))
        .show(ui, |ui| mappings_editor(ui, st));
    super::scrolled(ui, "control_settings", |ui| settings(ui, st));
}

/// Everything above the mappings: ports, the phone, takeover, feedback, timecode, links and the monitor.
fn settings(ui: &mut egui::Ui, st: &mut State) {
    let control = &mut st.control;
    crate::ui::heading(ui, "MIDI");
    if control.midi_ports.is_empty() {
        crate::ui::empty_note(ui, "No MIDI inputs found. Plug in a controller and press Reconnect.");
    } else {
        hint(ui, format!("Listening on: {}", control.midi_ports.join(", ")));
    }
    crate::ui::toolbar(ui, |ui| {
        crate::ui::heading(ui, "OSC");
        guarded!(ui, control.osc_port, egui::DragValue::new(&mut control.osc_port).range(1024..=65535).prefix("port "));
        // More ports, typed as a list ("8000, 9001"); applied by Reconnect.
        crate::ui::list_field(
            ui,
            "osc_extra",
            &mut control.osc_extra_ports,
            "also on ports…",
            Some(110.0),
            |ports| ports.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", "),
            |text| text.split([',', ' ']).filter_map(|p| p.trim().parse::<u16>().ok()).filter(|p| *p >= 1024).collect(),
        )
        .on_hover_text("More ports to listen on, for apps that only send to their own port (e.g. 8000, 9001); press Reconnect");
        if crate::ui::command(ui, label(icon::ARROWS_CLOCKWISE, "Reconnect")).clicked() {
            control.reconnect();
        }
    });
    hint(ui, &control.osc_status);
    ui.add_space(4.0);
    super::phone_section(ui, st);
    ui.add_space(4.0);
    #[cfg(not(target_arch = "wasm32"))]
    ai_assistants(ui);
    let control = &mut st.control;
    // What a fader does when it disagrees with the screen.
    crate::ui::toolbar(ui, |ui| {
        crate::ui::toggle(ui, &mut control.soft_takeover, "Soft takeover")
            .on_hover_text("A fader or knob only takes over once it reaches the value on screen (moves it past it), so the picture never jumps when the hardware was left somewhere else");
        if control.soft_takeover {
            crate::ui::toggle(ui, &mut control.takeover_glide, "Glide")
                .on_hover_text("Instead of waiting for the fader to reach the value, the value glides to the fader (a smooth catch-up, no jump)");
            let mut pct = control.pickup_near * 100.0;
            if guarded!(ui, pct, egui::DragValue::new(&mut pct).range(0.5..=50.0).speed(0.1).max_decimals(1).prefix(format!("{} ", crate::i18n::tr("Within"))).suffix("%"))
                .on_hover_text("How close a fader has to come to the value on screen to take over")
                .changed()
            {
                control.pickup_near = pct / 100.0;
            }
        }
    });
    // What goes back to the controller.
    crate::ui::toolbar(ui, |ui| {
        crate::ui::toggle(ui, &mut control.feedback, "Send feedback")
            .on_hover_text("Controllers follow Phosphor: values changed here (mouse, phone, other controllers) go back to TouchOSC faders and to MIDI controllers with motor faders or LED rings");
        ui.add_enabled_ui(control.feedback, |ui| {
            guarded!(ui, control.feedback_port, egui::DragValue::new(&mut control.feedback_port).range(1024..=65535).prefix("to port "))
                .on_hover_text("The port your OSC controller listens on (TouchOSC: the connection's receive port, 9000 by default)");
        });
        crate::ui::field_menu(ui, label(icon::SQUARES_FOUR, "Clip pad lights"), |ui| {
            ui.set_min_width(260.0);
            help(ui, "Pads mapped to clips light up: one color for an empty slot, one for a loaded clip, one for the clip playing. Grid controllers pick the color by note velocity.");
            for (name, lights) in crate::control::CLIP_LIGHTS {
                if crate::ui::pick_item(ui, control.clip_lights == lights, name).clicked() {
                    control.clip_lights = lights;
                }
            }
            crate::ui::toolbar(ui, |ui| {
                for (k, what) in ["Empty", "Loaded", "Playing"].iter().enumerate() {
                    guarded!(ui, control.clip_lights[k], egui::DragValue::new(&mut control.clip_lights[k]).range(0..=127).prefix(format!("{} ", crate::i18n::tr(what))));
                }
            });
        });
    });
    crate::ui::field(ui, "Send all to", |ui| {
        text_field(ui, &mut control.send_all, "host:port (off)", Some(170.0)).on_hover_text("Every control that changes goes out as OSC on its built-in address (/phosphor/layer/3/opacity 0–1) to this computer: lighting, another app, a second Phosphor. Empty = off. No port = 9000. For just a few controls, right-click one › Send out instead.");
    });
    // Tempo and time for other gear.
    #[cfg(not(target_arch = "wasm32"))]
    crate::ui::toolbar(ui, |ui| {
        let shown = if control.clock_out_port.is_empty() { "Off".to_string() } else { control.clock_out_port.clone() };
        crate::ui::dropdown(ui, "clock_out", 140.0).selected_text(format!("Clock out: {shown}")).show_ui(ui, |ui| {
            if crate::ui::pick_item(ui, control.clock_out_port.is_empty(), "Off").clicked() {
                control.clock_out_port.clear();
            }
            for p in crate::control::clock_out::outputs() {
                if crate::ui::pick_item(ui, control.clock_out_port == p, &p).clicked() {
                    control.clock_out_port = p;
                    control.clock_out_error = None;
                }
            }
        })
        .response
        .on_hover_text("Send MIDI clock (24 a beat, with Start) to a MIDI output: drum machines, sequencers and other apps follow Phosphor's tempo");
        if let Some(e) = &control.clock_out_error {
            ui.label(RichText::new(format!("{} {e}", icon::WARNING)).small().color(crate::theme::WARN));
        }
        let shown = if control.mtc_out_port.is_empty() { "Off".to_string() } else { control.mtc_out_port.clone() };
        // A field menu: it holds the Time of day switch (a plain dropdown closes on every click inside it).
        crate::ui::field_menu(ui, format!("Timecode out: {shown} {}", icon::CARET_DOWN), |ui| {
            if crate::ui::pick_item(ui, control.mtc_out_port.is_empty(), "Off").clicked() {
                control.mtc_out_port.clear();
                ui.close();
            }
            for p in crate::control::clock_out::outputs() {
                if crate::ui::pick_item(ui, control.mtc_out_port == p, &p).clicked() {
                    control.mtc_out_port = p;
                    control.mtc_out_error = None;
                    ui.close();
                }
            }
            ui.separator();
            crate::ui::toggle(ui, &mut control.mtc_time_of_day, "Time of day").on_hover_text("Send the clock time instead of the show clock (Cues panel)");
            ui.separator();
            ui.label(RichText::new("LTC (timecode as sound)").small());
            let pairs = (crate::media::video::sound::output_channels() / 2).max(1) as u8;
            if crate::ui::pick_item(ui, control.ltc_out_pair.is_none(), "LTC off").clicked() {
                control.ltc_out_pair = None;
                ui.close();
            }
            for p in 0..pairs.max(control.ltc_out_pair.map_or(0, |p| p + 1)) {
                let name = format!("LTC on outputs {}-{}", p as u32 * 2 + 1, p as u32 * 2 + 2);
                if crate::ui::pick_item(ui, control.ltc_out_pair == Some(p), name).clicked() {
                    control.ltc_out_pair = Some(p);
                    ui.close();
                }
            }
        })
        .response
        .on_hover_text("Send MIDI timecode (25 fps) to a MIDI output: the show clock, or the time of day. Lighting desks, DAWs and other apps follow it");
        if let Some(e) = &control.mtc_out_error {
            ui.label(RichText::new(format!("{} {e}", icon::WARNING)).small().color(crate::theme::WARN));
        }
    });
    #[cfg(not(target_arch = "wasm32"))]
    {
        let control = &mut st.control;
        crate::ui::toolbar(ui, |ui| {
            let mut on = control.dmx_in();
            if crate::ui::toggle(ui, &mut on, "DMX in")
                .on_hover_text("A lighting desk drives Phosphor: listen for Art-Net and sACN, then map any channel like a MIDI fader (right-click a control › Learn, move the desk's fader)")
                .changed()
            {
                control.set_dmx_in(on);
            }
            let mut last = control.dmx_in_universes;
            if guarded!(ui, last, egui::DragValue::new(&mut last).range(1..=crate::control::DMX_IN_MAX_UNIVERSES).prefix("sACN universes 1\u{2013}"))
                .on_hover_text("Which sACN universes to listen to, on every network adapter (Art-Net needs no choosing)")
                .changed()
            {
                control.set_dmx_in_universes(last);
            }
            if on {
                hint(ui, control.dmx_status());
            }
        });
        // Elgato Stream Deck: keys and dials map like MIDI pads and knobs; mapped keys show their control's name.
        crate::ui::toolbar(ui, |ui| {
            let mut on = control.stream_deck_on();
            if crate::ui::toggle(ui, &mut on, "Stream Deck")
                .on_hover_text("Use an Elgato Stream Deck: right-click any control › Learn, press a key (or turn a Stream Deck + dial). Each mapped key shows the control's name, lit while it's on. Quit Elgato's own Stream Deck app first.")
                .changed()
            {
                control.set_stream_deck(on);
            }
            if on {
                hint(ui, control.stream_deck_status());
            }
        });
        // An Arduino board (StandardFirmata): its pins map like MIDI; PWM pins can be sent to (Send out).
        crate::ui::field(ui, "Arduino", |ui| {
            let current = control.arduino_port();
            let mut pick = current.clone();
            crate::ui::dropdown(ui, "arduino_port", 200.0).selected_text(if current.is_empty() { "(none)".to_string() } else { current.clone() }).show_ui(ui, |ui| {
                crate::ui::pick_value(ui, &mut pick, String::new(), "(none)");
                for p in crate::serial::ports() {
                    crate::ui::pick_value(ui, &mut pick, p.clone(), p);
                }
            })
            .response
            .on_hover_text("A board running StandardFirmata (Arduino IDE › File › Examples › Firmata). Its analog inputs and pins then map like MIDI (right-click a control › Learn, turn the knob); Send out › Arduino drives its PWM pins.");
            if pick != current {
                control.set_arduino(&pick);
            }
            if !current.is_empty() {
                hint(ui, control.arduino_status());
            }
        });
    }
    super::links::links(ui, st);
    monitor(ui, st);
}

/// The MIDI / OSC monitor: every message as it comes in (newest at the bottom), what it's mapped to, pause / clear.
fn monitor(ui: &mut egui::Ui, st: &mut State) {
    crate::ui::section(ui, "control_monitor", format!("{} Monitor: what your controllers send", icon::PULSE), true, |ui| {
        let comp = &st.comp;
        let control = &mut st.control;
        crate::ui::toolbar(ui, |ui| {
            let (resume, hold) = (label(icon::PLAY, "Resume"), label(icon::PAUSE, "Pause"));
            let pause = if control.monitor_paused { resume.clone() } else { hold.clone() };
            if steady_small_button(ui, pause, &[&resume, &hold]).clicked() {
                control.monitor_paused = !control.monitor_paused;
            }
            if crate::ui::small_danger(ui, label(icon::TRASH, "Clear")).clicked() {
                control.recent.clear();
            }
            hint(ui, format!("{} messages", control.recent.len()));
        });
        if control.recent.is_empty() {
            crate::ui::empty_note(ui, "Nothing yet: move a knob, press a pad, or send OSC to this computer.");
            return;
        }
        let now = web_time::Instant::now();
        crate::ui::column_scroll(ui).id_salt("monitor_list").max_height(180.0).stick_to_bottom(true).show(ui, |ui| {
            egui::Grid::new("monitor_grid").num_columns(4).spacing([12.0, 2.0]).striped(true).show(ui, |ui| {
                for (at, source, value) in &control.recent {
                    let ago = now.saturating_duration_since(*at).as_secs_f32();
                    ui.monospace(RichText::new(if ago < 60.0 { format!("{ago:4.1}s") } else { format!("{:3.0}m", ago / 60.0) }).small());
                    let text = RichText::new(source.label()).small().monospace();
                    crate::ui::link_drag_text(ui, ("monitor", format!("{source:?}")), crate::ui::LinkSource::Input(source.clone()), text, "Drag onto any slider to map this input to it");
                    ui.monospace(RichText::new(format!("{value:.3}")).small());
                    let mapped: Vec<String> = comp.control_maps.iter().filter(|m| m.source == *source).map(|m| crate::control::target_label(comp, &m.target)).collect();
                    if mapped.is_empty() {
                        ui.label(RichText::new("not mapped").small().color(crate::theme::weak()));
                    } else {
                        ui.label(RichText::new(format!("{} {}", icon::ARROW_RIGHT, mapped.join(", "))).small().color(accent()));
                    }
                    ui.end_row();
                }
            });
        });
    });
}

/// What a mapping's clashes are, in words (None when it has none).
fn clash_text(comp: &phosphor_engine::Composition, targets: &[(ControlTarget, String)], input: &[usize], control: &[usize]) -> Option<String> {
    let name = |t: &ControlTarget| targets.iter().find(|(x, _)| x == t).map_or_else(|| crate::control::target_label(comp, t), |(_, n)| n.clone());
    let mut lines = Vec::new();
    if !input.is_empty() {
        let moved: Vec<String> = input.iter().filter_map(|&j| comp.control_maps.get(j)).map(|m| name(&m.target)).collect();
        lines.push(format!("This input also moves: {}", moved.join(", ")));
    }
    if !control.is_empty() {
        let by: Vec<String> = control.iter().filter_map(|&j| comp.control_maps.get(j)).map(|m| m.source.label()).collect();
        lines.push(format!("This control is also set by: {}", by.join(", ")));
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// Where a mapped control lives: the panel to open, the layer / group / comp to select (MASTER_ID = master), the
/// slice to select. None when it's gone.
pub(super) fn where_is(comp: &phosphor_engine::Composition, target: &ControlTarget) -> Option<(Tab, Option<u64>, Option<u64>)> {
    use ControlTarget as T;
    let item = |id: u64| Some((Tab::Inspector, Some(id), None));
    match target {
        T::MasterFade => item(phosphor_engine::MASTER_ID),
        T::LayerOpacity(id) | T::LayerEnabled(id) | T::LayerSpeed(id) | T::LayerFxBypass(id) | T::LayerLoopIn(id) | T::LayerLoopOut(id) | T::LayerDirection(id) | T::LayerBlend(id) | T::LayerScrub(id) | T::LayerVolume(id) | T::LayerX(id) | T::LayerY(id) | T::LayerScale(id) | T::LayerRotation(id) => item(*id),
        T::GeneratorParam { layer, .. } | T::LayerJump { layer, .. } | T::LayerCorner { layer, .. } | T::LayerTransform { layer, .. } | T::TextPart { layer, .. } | T::TransitionParam { layer, .. } | T::MixerParam { layer, .. } => item(*layer),
        T::LayerText(id) | T::LayerTextStep { layer: id, .. } => item(*id),
        T::TriggerClip { layer, .. } | T::LayerClipPick(layer) | T::LayerRandomClip(layer) => Some((Tab::Clips, Some(*layer), None)),
        T::TriggerColumn(_) | T::StopLayer(_) => Some((Tab::Clips, None, None)),
        T::SelectLayer(_) => Some((Tab::Layers, None, None)),
        T::Menu(_) | T::Button { .. } | T::Slider { .. } => None,
        T::EffectParam { effect, .. } | T::EffectMix(effect) | T::EffectEnabled(effect) => {
            let has = |chain: &[phosphor_engine::EffectState]| chain.iter().any(|e| e.id == *effect);
            if has(&comp.master_effects) {
                return item(phosphor_engine::MASTER_ID);
            }
            let owner = comp.layers.iter().find(|l| has(&l.effects)).map(|l| l.id).or_else(|| comp.groups.iter().find(|g| has(&g.effects)).map(|g| g.id)).or_else(|| comp.comps.iter().find(|c| has(&c.effects)).map(|c| c.id));
            if let Some(id) = owner {
                return item(id);
            }
            let slice = comp.outputs.iter().flat_map(|o| o.mapping.surfaces.iter()).find(|s| has(&s.effects))?;
            Some((Tab::Mapping, None, Some(slice.id)))
        }
        T::SliceOpacity(id) | T::SliceEnabled(id) | T::MaskTransform { mask: id, .. } | T::SliceTransform { slice: id, .. } | T::MaskFeather(id) | T::MaskEnabled(id) | T::MaskInvert(id) | T::SliceFeather(id) | T::Layout(id) => Some((Tab::Mapping, None, Some(*id))),
        T::Color { owner, .. } if comp.outputs.iter().any(|o| o.id == *owner) => Some((Tab::Output, None, None)),
        T::Color { owner, .. } => Some((Tab::Mapping, None, Some(*owner))),
        T::Surface(_) | T::SurfaceY(_) | T::SurfaceBar { .. } => Some((Tab::Surface, None, None)),
        T::Modulator(_) => Some((Tab::Modulators, None, None)),
        // A clip's dial: the layer holding the clip.
        T::Macro { owner, .. } => item(comp.layers.iter().find(|l| l.clips.iter().any(|c| c.id == *owner)).map_or(*owner, |l| l.id)),
        T::Fixture { .. } => Some((Tab::Leds, None, None)),
        T::LaserShape { .. } | T::LaserBrightness(_) | T::LaserLook { .. } => Some((Tab::Lasers, None, None)),
        T::App(_) => None,
    }
}

/// Every controller mapping, editable: Listen for a new input, retype or re-listen an input, pick
/// the target, set the range, switch on/off, delete. A live meter shows each input as it moves.
/// How wide a mapping's row is laid out at the least: switch, input, meter, control, range and Delete on one line.
const MAPPING_ROW_W: f32 = 820.0;

fn mappings_editor(ui: &mut egui::Ui, st: &mut State) {
    use crate::app::ListenFor;
    let mut show: Option<(Tab, Option<u64>, Option<u64>)> = None;
    let State { control, comp, listen_for, row_learn, map_draft, map_search, mapping_presets, mapping_preset_name, notice, selected, selected_surface, open_tab, targets_cache, .. } = st;
    // A heard input lands where the Listen was for.
    if let Some(src) = control.heard.take() {
        match listen_for.take() {
            Some(ListenFor::Replace(i)) => {
                if let Some(m) = comp.control_maps.get_mut(i) {
                    m.source = src;
                }
            }
            Some(ListenFor::Row) => {
                if let Some((row, n, first)) = row_learn.as_mut() {
                    match first.clone() {
                        // The first of the row, or the same knob still moving: listen on for the last.
                        None => *first = Some(src),
                        Some(f) if f == src => {}
                        Some(f) => {
                            *notice = Some(match comp.learn_row(*row, *n, &f, &src) {
                                Ok(k) => format!("Mapped a row of {k}: {} to {}", f.label(), src.label()),
                                Err(e) => e,
                            });
                            *row_learn = None;
                        }
                    }
                    if row_learn.is_some() {
                        control.listen_source = true;
                        *listen_for = Some(ListenFor::Row);
                    }
                }
            }
            _ => *map_draft = Some((src, None)),
        }
    }
    let listening = control.listen_source;
    ui.horizontal_wrapped(|ui| {
        crate::ui::heading(ui, "Mappings");
        hint(ui, format!("{}", comp.control_maps.len()));
        let clashing = comp.mapping_clashes().iter().filter(|(a, b)| !a.is_empty() || !b.is_empty()).count();
        if clashing > 0 {
            ui.label(RichText::new(format!("{} {clashing} clashing", icon::WARNING)).color(crate::theme::WARN))
                .on_hover_text("Mappings that share an input (one knob moves several things) or set the same control (two inputs fight). Hover the warning on a row to see which.");
        }
        let picked = crate::ui::saves_menu(ui, &label(icon::FLOPPY_DISK, "Saved"), "Sets of mappings by name, e.g. one per controller (Load replaces this project's mappings; Undo brings them back).", mapping_presets, mapping_preset_name, "mapping set", || if comp.control_maps.is_empty() { String::new() } else { serde_json::to_string(&comp.control_maps).unwrap_or_default() });
        match picked {
            Some(crate::ui::SaveAction::Load(json)) => match serde_json::from_str::<Vec<phosphor_engine::ControlMap>>(&json) {
                Ok(maps) => comp.control_maps = maps,
                Err(e) => *notice = Some(crate::ui::notice::failure(format!("Couldn't load those mappings: {e}"))),
            },
            Some(crate::ui::SaveAction::Error(e)) => *notice = Some(crate::ui::notice::failure(e)),
            None => {}
        }
        if listening {
            let what = match (*listen_for, row_learn.as_ref()) {
                (Some(ListenFor::Row), Some((_, _, None))) => "Learning a row: move the first knob (or press the first pad, send the first OSC address)",
                (Some(ListenFor::Row), Some((_, _, Some(_)))) => "Now the last of the row",
                _ => "Listening… touch a knob, pad or key, or send OSC",
            };
            ui.label(RichText::new(format!("{} {what}", icon::EAR)).color(crate::theme::MAPPED));
            ui.ctx().request_repaint();
            if crate::ui::command(ui, "Cancel").clicked() {
                control.listen_source = false;
                *listen_for = None;
                *row_learn = None;
            }
        } else if crate::ui::command(ui, label(icon::EAR, "Listen")).on_hover_text("Waits for the next input (MIDI knob/pad, OSC message or key), then lets you pick what it controls").clicked() {
            control.listen_source = true;
            *listen_for = Some(ListenFor::NewMapping);
        }
        if crate::ui::command(ui, label(icon::PLUS, "Add by hand")).clicked() {
            *map_draft = Some((phosphor_engine::ControlSource::MidiCc { channel: 0, cc: 1 }, None));
        }
        if !listening && let Some(row) = learn_row_menu(ui, comp, *selected) {
            *row_learn = Some((row.0, row.1, None));
            control.listen_source = true;
            *listen_for = Some(ListenFor::Row);
        }
    });
    // Worth a search box only once the list is longer than a glance; on its own row so it's never cut short.
    if comp.control_maps.len() > 6 || !map_search.is_empty() {
        crate::ui::text_field(ui, map_search, "Search mappings", None);
    }
    let targets = targets_cache.get(comp);
    // The mapping being made: input heard (or typed) → pick a target → Add.
    let mut finish: Option<bool> = None;
    if let Some((src, target)) = map_draft.as_mut() {
        card_frame(ui, true).show(ui, |ui| {
            crate::ui::toolbar(ui, |ui| {
                ui.label(RichText::new("New").strong().color(accent()));
                source_editor(ui, "new_map_source", src);
                ui.label(icon::ARROW_RIGHT);
                if let Some(t) = target_picker(ui, "new_map_target", &targets, target.as_ref(), 220.0) {
                    *target = Some(t);
                }
                if crate::ui::command_if(ui, target.is_some(), "Add").clicked() {
                    finish = Some(true);
                }
                if crate::ui::small_command(ui, icon::X).clicked() {
                    finish = Some(false);
                }
            });
        });
    }
    if let Some(add) = finish {
        if add && let Some((src, Some(t))) = map_draft.take() {
            comp.control_maps.push(phosphor_engine::ControlMap::new(src, t));
        }
        *map_draft = None;
    }

    let last = control.last.as_ref().map(|m| (m.source.clone(), m.value));
    let q = map_search.to_lowercase();
    let mut remove = None;
    // Sideways too: a row wider than the panel is scrolled to, never cut off (report #308).
    egui::ScrollArea::both().id_salt("mappings_list").auto_shrink(false).show(ui, |ui| {
        // Room for a whole row on one line (in a narrow panel its parts wrapped under each other and got cut).
        ui.set_min_width(MAPPING_ROW_W.max(ui.available_width()));
        if comp.control_maps.is_empty() && map_draft.is_none() {
            crate::ui::empty_note(ui, &format!("None yet. Press Listen and move a control, or right-click any slider or button {} Listen, or use MAP in the top bar.", icon::ARROW_RIGHT));
        }
        let places: Vec<_> = comp.control_maps.iter().map(|m| where_is(comp, &m.target)).collect();
        let clashes = comp.mapping_clashes();
        let says: Vec<Option<String>> = clashes.iter().map(|(input, control)| clash_text(comp, &targets, input, control)).collect();
        egui::Grid::new("mappings").num_columns(6).striped(true).spacing([6.0, 3.0]).show(ui, |ui| {
            // (Plain rows, not wrapping ones: in a grid cell a wrapping row breaks after every part.)
            for (i, m) in comp.control_maps.iter_mut().enumerate() {
                let name = targets.iter().find(|(t, _)| *t == m.target).map_or("(removed)", |(_, n)| n.as_str());
                if !q.is_empty() && !name.to_lowercase().contains(&q) && !m.source.label().to_lowercase().contains(&q) {
                    continue;
                }
                ui.horizontal(|ui| {
                    crate::ui::toggle(ui, &mut m.enabled, "").on_hover_text("On / off");
                    if let Some(said) = says.get(i).cloned().flatten() {
                        ui.label(RichText::new(icon::WARNING).color(crate::theme::WARN)).on_hover_text(said);
                    }
                });
                ui.horizontal(|ui| {
                    source_editor(ui, ("map_source", i), &mut m.source);
                    let relisten = *listen_for == Some(ListenFor::Replace(i)) && control.listen_source;
                    if crate::ui::pick_item(ui, relisten, icon::EAR).on_hover_text("Listen again for this mapping's input").clicked() {
                        control.listen_source = true;
                        *listen_for = Some(ListenFor::Replace(i));
                    }
                });
                // Live meter: lights up and shows the value while this input moves.
                let live = last.as_ref().filter(|(s, _)| *s == m.source).map(|(_, v)| *v);
                let (r, _) = ui.allocate_exact_size(egui::vec2(36.0, 8.0), Sense::hover());
                ui.painter().rect_filled(r, 2.0, crate::theme::line());
                if let Some(v) = live {
                    let mut fill = r;
                    fill.set_width(r.width() * v.clamp(0.0, 1.0));
                    ui.painter().rect_filled(fill, 2.0, accent());
                }
                ui.horizontal(|ui| {
                    if let Some(t) = target_picker(ui, ("map_target", i), &targets, Some(&m.target), 220.0) {
                        m.target = t;
                    }
                    let place = places.get(i).copied().flatten();
                    if crate::ui::small_command_if(ui, place.is_some(), icon::CROSSHAIR).on_hover_text("Show this control (selects its layer and opens its panel)").clicked() {
                        show = place;
                    }
                });
                ui.horizontal(|ui| {
                    range_editor(ui, &mut m.range);
                    value_fx_menu(ui, &mut m.fx, true);
                });
                if crate::ui::small_danger(ui, icon::TRASH).on_hover_text("Delete").clicked() {
                    remove = Some(i);
                }
                ui.end_row();
            }
        });
    });
    if let Some(i) = remove {
        comp.control_maps.remove(i);
        *listen_for = None;
    }
    if let Some((tab, item, slice)) = show {
        if item.is_some() {
            *selected = item;
        }
        if slice.is_some() {
            *selected_surface = slice;
        }
        *open_tab = Some(tab);
    }
}

/// "Learn a row" (VDMX's Detect range): pick a row of controls and how many, then Listen. Returns the row and count
/// when Listen is pressed.
fn learn_row_menu(ui: &mut egui::Ui, comp: &phosphor_engine::Composition, selected: Option<u64>) -> Option<(phosphor_engine::Row, usize)> {
    use phosphor_engine::Row;
    let mut go = None;
    crate::ui::field_menu(ui, label(icon::ROWS, "Learn a row"), |ui| {
        ui.set_min_width(300.0);
        crate::ui::heading_help(ui, "Learn a row", "Move the first knob of a row on your controller, then the last: the ones between are worked out (CC 20 to 27, notes 36 to 43, /fader1 to /fader8) and each control in the row gets one.");
        let id = egui::Id::new("learn_row_pick");
        let (mut pick, mut n): (usize, usize) = ui.ctx().data(|d| d.get_temp(id)).unwrap_or((0, 8));
        let layer = selected.filter(|s| comp.layer(*s).is_some());
        let rows: [(Option<Row>, &str); 4] = [
            (Some(Row::Columns), "Clip columns"),
            (layer.map(Row::Clips), "The selected layer's clips"),
            (Some(Row::Opacity), "Every layer's opacity"),
            (selected.filter(|s| comp.dials(*s).is_some_and(|d| !d.is_empty())).map(Row::Dials), "The selected layer's dials"),
        ];
        for (k, (row, name)) in rows.iter().enumerate() {
            if crate::ui::pick_item(ui, pick == k, *name).clicked() && row.is_some() {
                pick = k;
            }
        }
        crate::ui::field(ui, "How many", |ui| {
            guarded!(ui, n, egui::DragValue::new(&mut n).range(2..=64));
        });
        ui.ctx().data_mut(|d| d.insert_temp(id, (pick, n)));
        match rows[pick].0 {
            Some(row) => {
                let count = comp.row_targets(row, n).len();
                hint(ui, format!("Maps {count} controls"));
                if crate::ui::command_if(ui, count >= 2, label(icon::EAR, "Listen")).on_hover_text("Then move the first knob of the row, then the last").clicked() {
                    go = Some((row, n));
                    ui.close();
                }
            }
            None => {
                hint(ui, "Select a layer first");
            }
        }
    });
    go
}

/// AI assistants (any app that speaks MCP) drive Phosphor through `Phosphor --mcp` (mcp.rs): copy its setup.
#[cfg(not(target_arch = "wasm32"))]
fn ai_assistants(ui: &mut egui::Ui) {
    let exe = std::env::current_exe().map_or_else(|_| "/Applications/Phosphor.app/Contents/MacOS/Phosphor".into(), |p| p.display().to_string());
    crate::ui::toolbar(ui, |ui| {
        ui.label(label(icon::SPARKLE, "AI assistants"));
        if crate::ui::command(ui, "Copy MCP settings").on_hover_text("Phosphor's MCP server settings (JSON): add them to your AI app's MCP servers").clicked() {
            let config = serde_json::json!({ "mcpServers": { "phosphor": { "command": exe, "args": ["--mcp"] } } });
            ui.ctx().copy_text(serde_json::to_string_pretty(&config).unwrap_or_default());
        }
    help(ui, "An AI assistant can list Phosphor's controls, set them and look at the output (while the Session is on). It talks to Phosphor over OSC on this computer, like TouchOSC.");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapped_controls_are_found() {
        let mut comp = phosphor_engine::Composition::starter();
        let layer = comp.add_layer().id;
        let fx = comp.new_effect("invert").unwrap();
        let fid = fx.id;
        comp.layers.iter_mut().find(|l| l.id == layer).unwrap().effects.push(fx);
        assert_eq!(where_is(&comp, &ControlTarget::EffectMix(fid)), Some((Tab::Inspector, Some(layer), None)));
        assert_eq!(where_is(&comp, &ControlTarget::LayerJump { layer, forward: true }), Some((Tab::Inspector, Some(layer), None)));
        assert_eq!(where_is(&comp, &ControlTarget::MasterFade).map(|p| p.1), Some(Some(phosphor_engine::MASTER_ID)));
        assert_eq!(where_is(&comp, &ControlTarget::EffectMix(999_999)), None, "gone");
    }
}

