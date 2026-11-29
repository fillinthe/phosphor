//! Movie sound volume, audio input, analysis and beat detector.

use super::*;

pub(crate) fn audio(ui: &mut egui::Ui, st: &mut State) {
    crate::ui::heading(ui, format!("{} Sound out", icon::SPEAKER_SIMPLE_HIGH));
    sound_out(ui, &mut st.comp);
    ui.separator();
    let State { audio, notice, mod_inputs, clock, .. } = st;
    let follow_audio = &mut clock.follow_audio;
    crate::ui::toolbar(ui, |ui| {
        let current = audio.current().unwrap_or("Default input").to_string();
        crate::ui::dropdown(ui, "audio_device", 220.0).selected_text(current).show_ui(ui, |ui| {
            let devices: Vec<String> = audio.devices().to_vec();
            if crate::ui::pick_item(ui, audio.current().is_none(), "Default input").clicked()
                && let Err(e) = audio.open(None)
            {
                *notice = Some(crate::ui::notice::problem(e));
            }
            if crate::ui::pick_item(ui, audio.is_network(), "Session viewers (network)").on_hover_text("Audio sent back by people watching your session link").clicked() {
                audio.use_network();
            }
            if crate::ui::pick_item(ui, audio.is_clips(), "Clip sound (what Phosphor plays)").on_hover_text("The sound of the movies playing in Phosphor: visuals react to the music you play from the grid, no cable or mic").clicked() {
                audio.use_clips();
            }
            // NDI sources on the network: their sound (the finder runs once NDI is looked at).
            #[cfg(any(target_os = "macos", windows))]
            for source in crate::ndi::sources() {
                let name = format!("{}{source}", crate::audio::NDI_PREFIX);
                if crate::ui::pick_item(ui, audio.current() == Some(name.as_str()), &name).on_hover_text("The sound sent with this NDI source").clicked()
                    && let Err(e) = audio.open(Some(&name))
                {
                    *notice = Some(crate::ui::notice::problem(e));
                }
            }
            for d in devices {
                if crate::ui::pick_item(ui, audio.current() == Some(d.as_str()), &d).clicked()
                    && let Err(e) = audio.open(Some(&d))
                {
                    *notice = Some(crate::ui::notice::problem(e));
                }
            }
        });
        if crate::ui::command(ui, icon::ARROWS_CLOCKWISE).on_hover_text("Rescan audio devices").clicked() {
            audio.refresh_devices();
        }
        let mut on = audio.is_open();
        if toggle(ui, &mut on, label(icon::MICROPHONE, "Listen")).clicked() {
            if on {
                if let Err(e) = audio.open(audio.current().map(str::to_string).as_deref()) {
                    *notice = Some(crate::ui::notice::problem(e));
                }
            } else {
                audio.close();
            }
        }
    });
    if let Some(msg) = notice {
        ui.colored_label(WARN, msg.as_str());
    }
    if let Some(p) = audio.problem() {
        ui.colored_label(WARN, p);
    }
    ui.horizontal(|ui| {
        Level::range(&mut audio.gain, 0.1, 10.0, "Input gain").log().default(1.0).target(ControlTarget::App(phosphor_engine::AppControl::AudioGain)).tip("How much the input is boosted before the visuals hear it").show(ui);
    });
    // Play-through: hear the input on the sound output (off each time Phosphor opens: no surprise feedback).
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut on = audio.play_through();
        if crate::ui::toggle(ui, &mut on, "Hear it").on_hover_text("Play this input through the sound output (monitoring). Careful with a microphone near the speakers: it can feed back.").changed() {
            audio.set_play_through(on, 1.0);
        }
    }
    ui.horizontal(|ui| {
        Level::range(&mut audio.envelope.attack, 0.0, 0.5, "Attack (s)").default(0.0).tip("How fast the levels rise: 0 = instantly (punchy), higher = smoother swells").show(ui);
    });
    ui.horizontal(|ui| {
        Level::range(&mut audio.envelope.release, 0.02, 2.0, "Release (s)").default(0.15).tip("How fast the levels fall after a hit: short = flickery, long = slow fades").show(ui);
    });
    ui.separator();
    for (name, v) in [
        ("Level", mod_inputs.audio_level),
        ("Low", mod_inputs.audio_low),
        ("Mid", mod_inputs.audio_mid),
        ("High", mod_inputs.audio_high),
    ] {
        ui.add(crate::ui::meter(v).text(name).fill(accent().gamma_multiply(0.6)));
    }
    ui.add_space(4.0);
    let spectrum = audio.spectrum();
    if !spectrum.is_empty() {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 64.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 4.0, crate::theme::PICTURE_BG);
        let bw = rect.width() / spectrum.len() as f32;
        for (i, v) in spectrum.iter().enumerate() {
            let h = rect.height() * v.clamp(0.0, 1.0);
            let r = egui::Rect::from_min_max(
                egui::pos2(rect.left() + i as f32 * bw + 1.0, rect.bottom() - h),
                egui::pos2(rect.left() + (i + 1) as f32 * bw - 1.0, rect.bottom()),
            );
            p.rect_filled(r, 1.0, accent().gamma_multiply(0.4 + 0.6 * v));
        }
    }
    ui.add_space(6.0);
    ui.separator();
    ui.horizontal(|ui| {
        crate::ui::heading(ui, format!("{} Beat detector", icon::HEARTBEAT));
        let an = audio.analysis();
        beat_readout(ui, &an, mod_inputs.audio_beat, *follow_audio, 18.0);
        if an.bpm > 0.0 {
            hint(ui, format!("{:.0}% steady", an.confidence * 100.0));
        } else {
            hint(ui, "listening for a beat…");
        }
    });
    ui.horizontal(|ui| {
        Level::range(&mut audio.beats.sensitivity, 1.1, 3.0, "Kick threshold").default(1.5).target(ControlTarget::App(phosphor_engine::AppControl::KickThreshold)).tip("Lower catches softer kicks; higher ignores everything but strong hits").show(ui);
    });
    crate::ui::toolbar(ui, |ui| {
        let r = toggle(ui, follow_audio, label(icon::METRONOME, "Follow audio"))
            .on_hover_text("Lock Phosphor's tempo and beat to the music, so On beat / On bar launches land on the kick");
        map_menu(ui, &r, ControlTarget::App(phosphor_engine::AppControl::FollowAudio));
        help(ui, &format!("Press {} next to any slider to drive it with these signals or an LFO (Audio beat = the kick).", icon::WAVE_SINE));
    });
}

/// Mute all, master volume and levelling for everything Phosphor plays (Audio panel).
/// Which output movie sound plays on (the list is asked for when the menu opens, then kept).
#[cfg(not(target_arch = "wasm32"))]
fn sound_device(ui: &mut egui::Ui) {
    use crate::media::video::sound;
    let key = egui::Id::new("sound_out_devices");
    crate::ui::field(ui, "Plays on", |ui| {
        let current = sound::output_device();
        let r = crate::ui::dropdown(ui, "sound_out_device", 220.0).selected_text(current.clone().unwrap_or_else(|| "This computer's default output".into())).show_ui(ui, |ui| {
            let devices: Vec<String> = ui.ctx().data_mut(|d| d.get_temp(key)).unwrap_or_else(|| {
                let list = sound::output_devices();
                ui.ctx().data_mut(|d| d.insert_temp(key, list.clone()));
                list
            });
            if crate::ui::pick_item(ui, current.is_none(), "This computer's default output").clicked() {
                sound::set_output_device(None);
            }
            for name in devices {
                if crate::ui::pick_item(ui, current.as_deref() == Some(name.as_str()), &name).clicked() {
                    sound::set_output_device(Some(name));
                }
            }
        });
        // Asked again next time it opens (headphones plugged in…).
        if r.response.clicked() {
            ui.ctx().data_mut(|d| d.remove_temp::<Vec<String>>(key));
        }
        r.response.on_hover_text("Where movie sound plays: headphones, an audio interface, a loopback for the DJ mixer… Streams get it from Stream & Record › Movie sound.");
    });
}

fn sound_out(ui: &mut egui::Ui, comp: &mut phosphor_engine::Composition) {
    use phosphor_engine::AppControl;
    ui.horizontal(|ui| {
        let r = super::inspector::mute_button(ui, &mut comp.sound_muted, "all sound");
        map_menu(ui, &r, ControlTarget::App(AppControl::MuteSound));
        Level::percent(&mut comp.volume, "Master volume").max(2.0).target(ControlTarget::App(AppControl::MasterVolume)).tip("Every movie's sound (each layer has its own volume too)").show(ui);
    });
    if comp.sound_muted {
        help(ui, "All sound is off. Streams and recordings started now have no audio; one already running keeps its audio device until it restarts.");
    }
    #[cfg(not(target_arch = "wasm32"))]
    sound_device(ui);
    ui.horizontal(|ui| {
        // Three across whatever width the panel has.
        let w = ((ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0).max(50.0);
        for (k, name) in ["Low", "Mid", "High"].into_iter().enumerate() {
            Level::range(&mut comp.sound_eq[k], -24.0, 12.0, name).default(0.0).width(w).tip("Movie sound EQ (dB): 0 = as it is").show(ui);
        }
    });
    let r = crate::ui::toggle(ui, &mut comp.sound_auto_level, "Even out volume levels").on_hover_text("Each movie is brought towards the same loudness as it plays (up to 4× up or down; silence isn't boosted)");
    map_menu(ui, &r, ControlTarget::App(AppControl::AutoLevel));
    if comp.sound_auto_level {
        help(ui, "Loud and quiet clips now play about equally loud; each layer's volume still works on top.");
    }
}

/// The beat detector at a glance, wherever it's shown (Audio panel, the tempo row, the status line): a light that
/// jumps on every kick and the tempo it hears. `size` = the light's box. Clicked = the caller opens the Audio panel.
pub(crate) fn beat_readout(ui: &mut egui::Ui, an: &crate::audio::AudioAnalysis, pulse: f32, following: bool, size: f32) -> egui::Response {
    let (r, light) = ui.allocate_exact_size(egui::vec2(size, size), Sense::click());
    let lit = pulse > 0.05;
    ui.painter().circle_filled(r.center(), size * (0.22 + 0.28 * pulse.clamp(0.0, 1.0)), if lit { crate::theme::MAPPED } else { crate::theme::line() });
    if an.bpm <= 0.0 {
        return light.on_hover_text("Beat detector: listening for a beat in the sound (choose what it hears in the Audio panel)");
    }
    let words = egui::RichText::new(format!("{:.1} BPM", an.bpm)).monospace();
    let words = if size < 16.0 { words.small() } else { words };
    let r = ui.add(egui::Label::new(words).sense(Sense::click())) | light;
    let steady = format!("{:.0}% steady", an.confidence * 100.0);
    r.on_hover_text(if following {
        format!("Beat detector: the music is at {:.1} BPM ({steady}). Phosphor's tempo and beat follow it, so On beat / On bar launches land on the kick.", an.bpm)
    } else {
        format!("Beat detector: the music is at {:.1} BPM ({steady}). AUTO is off, so Phosphor keeps its own tempo.", an.bpm)
    })
}
