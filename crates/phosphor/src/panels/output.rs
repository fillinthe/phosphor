//! Outputs: sizes, windows, screens, Syphon and NDI.

use super::*;

pub(crate) const RESOLUTIONS: &[(u32, u32, &str)] = &[
    (1280, 720, "1280×720 (720p)"),
    (1920, 1080, "1920×1080 (1080p)"),
    (2560, 1440, "2560×1440"),
    (3840, 2160, "3840×2160 (4K)"),
];

pub(crate) fn output(ui: &mut egui::Ui, st: &mut State) {
    crate::ui::toolbar(ui, |ui| {
        crate::ui::heading(ui, "Screens");
        if crate::ui::small_command(ui, label(icon::ARROWS_CLOCKWISE, "Rescan")).clicked() {
            st.displays = crate::screens::displays();
        }
    });
    if st.displays.is_empty() {
        hint(ui, "No displays found.");
    }
    for d in st.displays.clone() {
        crate::ui::toolbar(ui, |ui| {
            let icon_name = if d.main { icon::LAPTOP } else { icon::PROJECTOR_SCREEN };
            ui.label(format!("{icon_name} {}", d.label()));
            if d.main {
                hint(ui, "(this screen)");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::ui::command(ui, "Send Output 1 here").on_hover_text("Opens the first output fullscreen on this display, no menu bar").clicked() {
                    st.send_output_to(d.clone());
                }
            });
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    gpu_row(ui, st);
    ui.separator();
    outputs_list(ui, st);
    ui.separator();
    crate::ui::field(ui, "Canvas", |ui| {
        let current = format!("{}×{}", st.comp.width, st.comp.height);
        crate::ui::dropdown(ui, "resolution", 140.0).selected_text(current).show_ui(ui, |ui| {
            for (w, h, label) in RESOLUTIONS {
                if crate::ui::pick_item(ui, st.comp.width == *w && st.comp.height == *h, *label).clicked() {
                    st.comp.width = *w;
                    st.comp.height = *h;
                }
            }
        });
    });
    crate::ui::field(ui, "Master", |ui| {
        // The same master fade as under the Preview: the same right-click menu (Learn, Modulate, Lock…).
        Level::percent(&mut st.comp.master_fade, "Fade").default(1.0).modulation(&mut st.comp.master_fade_mod).target(ControlTarget::MasterFade).show(ui);
        crate::ui::toggle_mapped(ui, &mut st.comp.blackout_on, "Blackout", ControlTarget::App(phosphor_engine::AppControl::Blackout)).on_hover_text("Every output fades to black (and back when it's off)");
        guarded!(ui, st.comp.blackout_secs, egui::DragValue::new(&mut st.comp.blackout_secs).range(0.0..=30.0).speed(0.05).suffix(" s").max_decimals(1)).on_hover_text("Blackout fade time (0 = at once)");
    });
    crate::ui::field(ui, "Render at", |ui| {
        crate::ui::choice_combo(ui, "render_rate", &mut st.render_rate, 110.0, false);
        crate::ui::help(ui, "Projectors are 60 Hz; on a 120 Hz display, 60 fps halves the work and heat.");
    });
    #[cfg(not(target_arch = "wasm32"))]
    crate::ui::field(ui, "Screens", |ui| {
        crate::ui::toggle(ui, &mut st.screens_dont_wait, "Don't wait for each other").on_hover_text(
            "Several outputs on screens that don't refresh together: only the first output open waits for its screen; the others show the newest picture at their own refresh (never torn). Try it when the show slows down with two or more outputs.",
        );
    });
    #[cfg(not(target_arch = "wasm32"))]
    crate::ui::field(ui, "Render thread", |ui| {
        crate::ui::toggle(ui, &mut st.render_thread, "Outputs on their own thread").on_hover_text(
            "Test feature. The outputs are drawn and shown on a thread of their own, so a busy panel, a menu or a save never makes the picture stutter. The output windows look the same; while their mapping handles, Identify or a menu are on them (or the pointer is over a window), the interface draws them as before.",
        );
        if let Some(on) = crate::render_thread::forced() {
            crate::ui::hint(ui, if on { "on for this run (PHOSPHOR_RENDER_THREAD)" } else { "off for this run (PHOSPHOR_RENDER_THREAD)" });
        } else if st.render_thread
            && let Some(note) = &st.render_thread_note
        {
            crate::ui::hint(ui, note);
        }
    });
    crate::ui::field(ui, "Color depth", |ui| {
        if st.comp.deep_color && !phosphor_engine::deep_colour() {
            crate::ui::hint(ui, "This graphics card can't: mixing stays 8-bit.");
        }
        crate::ui::toggle(ui, &mut st.comp.deep_color, "Deep color").on_hover_text("Layers mixed and effects worked out at 16 bits a channel instead of 8: no banding in dark gradients, feedback or long effect chains. Uses more GPU memory. Outputs stay 8-bit.");
    });
    crate::ui::field(ui, "All output windows", |ui| {
        let text = if st.output_open() { "Close" } else { "Open" };
        if steady_button(ui, text, &["Close", "Open"]).clicked() {
            st.request_output_toggle();
        }
        help(ui, "In the output window (keys pressed twice, so a stray key can't drop the show): F = fullscreen, E = mapping handles, Esc = back to a window. Drag it to a projector first.");
    });
    ui.separator();

    let s = st.stats.latest;
    egui::Grid::new("stats_grid").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
        let row = |ui: &mut egui::Ui, k: &str, v: String| {
            ui.label(k);
            ui.monospace(v);
            ui.end_row();
        };
        row(ui, "Frame rate", format!("{:.1} fps ({:.2} ms)", s.fps, s.frame_ms));
        row(ui, "Engine CPU / frame", format!("{:.3} ms", s.render_ms));
        if s.gpu_ms > 0.0 {
            row(ui, "Engine GPU / frame", format!("{:.2} ms", s.gpu_ms));
        }
        row(ui, "Process CPU", format!("{:.1}% of one core", s.cpu_percent));
        row(ui, "Memory", format!("{:.0} MB", s.memory_mb));
        row(ui, "GPU passes / frame", s.passes.to_string());
    });
}

// Monitors: extra preview panels showing the output, the mix, or one layer.

pub(crate) const OUTPUT_SIZES: &[(u32, u32, &str)] = &[
    (0, 0, "Same as canvas"),
    (1280, 720, "1280×720"),
    (1920, 1080, "1920×1080"),
    (1920, 1200, "1920×1200"),
    (2560, 1440, "2560×1440"),
    (3840, 2160, "3840×2160"),
    (1080, 1920, "1080×1920 (portrait)"),
];

/// Which graphics card renders, on machines with more than one (applies at the next start).
#[cfg(not(target_arch = "wasm32"))]
fn gpu_row(ui: &mut egui::Ui, st: &mut State) {
    let Some(rs) = &st.render_state else { return };
    let info = rs.adapter.get_info();
    let current = crate::gpu_pick::label(&info.name, info.backend);
    // Each card once for each way in (DirectX 12, Vulkan, OpenGL on Windows).
    let mut names: Vec<String> = Vec::new();
    for a in rs.available_adapters.iter() {
        let i = a.get_info();
        let l = crate::gpu_pick::label(&i.name, i.backend);
        if !names.contains(&l) {
            names.push(l);
        }
    }
    let wanted = crate::gpu_pick::wanted();
    if names.len() < 2 && wanted.is_none() {
        return;
    }
    crate::ui::field(ui, "Graphics card", |ui| {
        let shown = wanted.clone().unwrap_or_else(|| "Automatic".into());
        let mut pick: Option<Option<String>> = None;
        crate::ui::dropdown(ui, "gpu_pick", 220.0).selected_text(&shown).show_ui(ui, |ui| {
            if crate::ui::pick_item(ui, wanted.is_none(), "Automatic").clicked() {
                pick = Some(None);
            }
            for n in &names {
                if crate::ui::pick_item(ui, wanted.as_deref() == Some(n.as_str()), n).clicked() {
                    pick = Some(Some(n.clone()));
                }
            }
        });
        if let Some(p) = pick {
            st.notice = Some(match crate::gpu_pick::set(p.as_deref()) {
                Ok(()) => "Graphics card saved: it's used from the next time Phosphor starts".into(),
                Err(e) => format!("Couldn't save the graphics card: {e}"),
            });
        }
        hint(ui, format!("using {current}"));
    });
}

/// Every output with its size, screen, window and Identify controls.
pub(crate) fn outputs_list(ui: &mut egui::Ui, st: &mut State) {
    crate::ui::toolbar(ui, |ui| {
        crate::ui::heading(ui, "Outputs");
        if crate::ui::small_command(ui, label(icon::PLUS, "Add output")).clicked() {
            st.mapping_output = st.comp.add_output();
        }
        super::mapping::outputs_actions(ui, st);
        ui.menu_button(label(icon::GRID_FOUR, "Split across"), |ui| {
            help(ui, "New outputs that each show one part of the picture (a wall of screens or projectors side by side)");
            for (c, r) in [(2, 1), (3, 1), (4, 1), (2, 2), (3, 3)] {
                if crate::ui::command(ui, format!("{c} × {r}")).clicked() {
                    let n = st.comp.split_across(c, r).len();
                    st.notice = Some(format!("{n} new outputs, one tile each: send each to its screen"));
                    ui.close();
                }
            }
        });
        if crate::ui::small_command(ui, label(icon::GRADIENT, "Soft edges")).on_hover_text("Work out the soft-edge blends from where the slices' parts of the picture overlap (projectors side by side or stacked); replaces the edges set by hand").clicked() {
            let n = st.comp.auto_soft_edges();
            st.notice = Some(if n == 0 { "No overlaps found: give neighboring slices overlapping parts of the picture (Input) first".into() } else { format!("Soft edges set on {n} slices from their overlaps") });
        }
    });
    #[cfg(not(target_arch = "wasm32"))]
    super::projector::all_projectors_row(ui, &st.comp.outputs, &mut st.projectors);
    if st.comp.outputs.iter().any(|o| !o.screen.is_empty()) {
        #[cfg(any(target_os = "macos", windows))]
        {
            let mut at_login = crate::login_item::is_enabled();
            if crate::ui::toggle(ui, &mut at_login, "Start Phosphor at login (installations)").on_hover_text("Phosphor opens by itself when you log in to this computer; with the option below, the show comes up on its screens by itself").changed() {
                st.notice = Some(crate::login_item::set(at_login).unwrap_or_else(|e| crate::ui::notice::failure(format!("Couldn't change the login item: {e}"))));
            }
        }
        crate::ui::toggle(ui, &mut st.comp.outputs_on_open, "Open outputs on their screens when this project opens")
            .on_hover_text("For a venue: outputs go fullscreen on the screens they were last sent to, at launch and when you open this project");
    }
    #[cfg(target_os = "macos")]
    syphon_row(ui, st);
    #[cfg(windows)]
    spout_row(ui, st);
    #[cfg(any(target_os = "macos", windows))]
    ndi_row(ui, st);
    // Only in a copy that carries the camera extension (until it's signed, release copies don't).
    #[cfg(target_os = "macos")]
    if crate::virtual_camera::bundled() {
        vcam_row(ui, st);
    }
    let canvas = (st.comp.width, st.comp.height);
    let mut remove = None;
    let mut snapshot = None;
    let mut background: Option<u64> = None;
    let mut mirror: Option<u64> = None;
    let count = st.comp.outputs.len();
    for i in 0..count {
        let id = st.comp.outputs[i].id;
        let open = st.output_window_open(id);
        let tex = st.output_tex(id);
        let mut toggle = false;
        let mut send: Option<crate::screens::Display> = None;
        let displays = st.displays.clone();
        let others = super::mapping::picture_sources(&st.comp, id);
        let comps: Vec<(u64, String, bool)> = st.comp.comps.iter().map(|c| (c.id, c.name.clone(), c.in_mix)).collect();
        let (layers, groups) = (&mut st.comp.layers, &mut st.comp.groups);
        let o = &mut st.comp.outputs[i];
        card_frame(ui, false).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(64.0, 36.0), Sense::hover());
                ui.painter().rect_filled(r, 3.0, Color32::BLACK);
                if let Some(t) = tex {
                    let (ow, oh) = o.size(canvas);
                    paint_texture(ui.painter(), t, fit_rect(r, ow as f32 / oh.max(1) as f32));
                }
                ui.vertical(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("{}", i + 1)).strong().color(accent()));
                        crate::ui::text_field(ui, &mut o.name, "", Some(110.0));
                        crate::ui::toggle(ui, &mut o.enabled, "ON").on_hover_text("Render this output");
                        grid_toggle(ui, &mut o.grid);
                        program_picker(ui, o, &comps);
                        if crate::ui::small_command(ui, icon::MONITOR).on_hover_text("Preview this output (after mapping) in a window").clicked() {
                            request_preview(ui, MonitorSource::OneOutput(id));
                        }
                        if crate::ui::small_command(ui, icon::CAMERA).on_hover_text("Save a picture of this output as it is now (after mapping)").clicked() {
                            snapshot = Some(id);
                        }
                        if crate::ui::small_command(ui, icon::COPY).on_hover_text("Another output showing exactly this one (the same picture on one more screen)").clicked() {
                            mirror = Some(id);
                        }
                        crate::ui::toggle(ui, &mut o.frozen, "FREEZE").on_hover_text("Hold this output's picture while you change things behind it (not saved: a show opens live)");
                        #[cfg(target_os = "macos")]
                        crate::ui::toggle(ui, &mut o.syphon, "SYPHON")
                            .on_hover_text("Also publish this output (after mapping) as a Syphon source for MadMapper, Resolume, OBS…");
                        if o.mapping.active() {
                            ui.label(RichText::new(format!("{} mapped", icon::PROJECTOR_SCREEN)).small().color(accent()));
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        let current = OUTPUT_SIZES.iter().find(|(w, h, _)| *w == o.width && *h == o.height).map_or(format!("{}×{}", o.width, o.height), |(_, _, n)| n.to_string());
                        crate::ui::dropdown(ui, ("out_size", id), 130.0).selected_text(current).show_ui(ui, |ui| {
                            for (w, h, name) in OUTPUT_SIZES {
                                if crate::ui::pick_item(ui, o.width == *w && o.height == *h, *name).clicked() {
                                    o.width = *w;
                                    o.height = *h;
                                }
                            }
                        });
                        let (stop, play) = (label(icon::STOP, "Window"), label(icon::PLAY, "Window"));
                        if steady_button(ui, if open { stop.clone() } else { play.clone() }, &[&stop, &play]).clicked() {
                            toggle = true;
                        }
                        ui.menu_button(label(icon::PROJECTOR_SCREEN, "Send to"), |ui| {
                            for d in &displays {
                                if crate::ui::command(ui, d.label()).clicked() {
                                    send = Some(d.clone());
                                    ui.close();
                                }
                            }
                            if displays.is_empty() {
                                hint(ui, "No displays found");
                            }
                        });
                        if count > 1 && crate::ui::small_danger(ui, icon::TRASH).on_hover_text("Remove output").clicked() {
                            remove = Some(i);
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        crate::ui::toggle(ui, &mut o.flip_x, label(icon::ARROWS_LEFT_RIGHT, "Flip")).on_hover_text("Mirror left-right (rear projection)");
                        crate::ui::toggle(ui, &mut o.flip_y, label(icon::ARROWS_DOWN_UP, "Flip")).on_hover_text("Mirror top-bottom (projector hung upside down)");
                        crate::ui::toggle(ui, &mut o.smooth, "Smooth edges").on_hover_text("Anti-aliasing: slice edges without stair steps (draws this output at twice the size; turn off while lining up with the grid)");
                        guarded!(ui, o.delay_frames, egui::DragValue::new(&mut o.delay_frames).range(0..=phosphor_engine::MAX_OUTPUT_DELAY).prefix("delay ").suffix(" frames"))
                            .on_hover_text("Show this output a few frames late, to line it up with a slower projector or LED processor");
                        #[cfg(not(target_arch = "wasm32"))]
                        if o.background.is_empty() {
                            if crate::ui::small_command(ui, label(icon::IMAGE, "Background…")).on_hover_text("A picture behind this output's slices (a backdrop; only with mapping)").clicked() {
                                background = Some(id);
                            }
                        } else {
                            Level::percent(&mut o.background_opacity, "Background").default(1.0).width(110.0).show(ui);
                            if crate::ui::small_command(ui, icon::X).on_hover_text("No background picture").clicked() {
                                o.background.clear();
                            }
                        }
                    });
                });
            });
            if !o.screen.is_empty() {
                crate::ui::toolbar(ui, |ui| {
                    let connected = crate::screens::find_screen(&displays, &o.screen).is_some();
                    let (glyph, color) = if connected { (icon::CHECK_CIRCLE, accent()) } else { (icon::WARNING, crate::theme::WARN) };
                    ui.label(RichText::new(format!("{glyph} Screen: {}", o.screen)).small().color(color))
                        .on_hover_text(if connected { "Saved with the project; \"All to their screens\" sends it here" } else { "That screen isn't connected right now" });
                    if crate::ui::small_danger(ui, icon::X).on_hover_text("Forget this screen").clicked() {
                        o.screen.clear();
                    }
                });
            }
            if !o.mapping.surfaces.is_empty() {
                let title = format!("{} surfaces{}", o.mapping.surfaces.len(), if o.mapping.enabled { "" } else { " (mapping off)" });
                crate::ui::section(ui, ("out_surfaces", id), title, false, |ui| {
                    for s in o.mapping.surfaces.iter_mut() {
                        crate::ui::toolbar(ui, |ui| {
                            crate::ui::toggle_mapped(ui, &mut s.enabled, "ON", ControlTarget::SliceEnabled(s.id));
                            ui.label(&s.name);
                        });
                        super::mapping::surface_source(ui, s, layers, groups, &others);
                    }
                });
            }
            color_grade_editor(ui, id, &mut o.color);
        });
        if toggle {
            st.toggle_output_window(id);
        }
        if let Some(d) = send {
            st.send_output_id_to(id, d);
        }
    }
    if let Some(i) = remove {
        st.comp.outputs.remove(i);
        st.close_stale_outputs();
    }
    if snapshot.is_some() {
        st.snapshot_output = snapshot;
    }
    if let Some(id) = mirror
        && st.comp.mirror_output(id).is_some()
    {
        st.notice = Some("New output showing the same picture: send it to its screen".into());
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(id) = background {
        st.dialogs.pick_file(crate::dialogs::Purpose::OutputBackground(id), Some(("Picture", &["png", "jpg", "jpeg", "webp", "tif", "tiff", "psd", "heic", "exr", "bmp"])));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = background;
}

/// Composition → Syphon toggle with status.
#[cfg(target_os = "macos")]
pub fn syphon_row(ui: &mut egui::Ui, st: &mut State) {
    crate::ui::toolbar(ui, |ui| {
        if !st.core.lock().syphon.available {
            hint(ui, "Syphon unavailable (framework missing)");
            return;
        }
        let hover = "Publish the composition as \"Phosphor\" — pick it in MadMapper, Resolume, OBS (Syphon Client), VDMX…";
        output_toggle(ui, &mut st.comp.syphon, icon::SHARE_NETWORK, "Syphon", hover, phosphor_engine::AppControl::Syphon);
        // One lock for both: two `lock()`s in one statement keep the first held while the second waits for it (the
        // Output panel froze the app for good in the 0.5.27 release build's panel check).
        let (servers, clients) = {
            let core = st.core.lock();
            (core.syphon.server_count(), core.syphon.clients())
        };
        let waiting = crate::ui::plural(servers as usize, "{0} source published, no app receiving yet", "{0} sources published, no app receiving yet");
        output_status(ui, match (servers, clients) {
            (0, _) => OutputStatus::Off,
            (_, 0) => OutputStatus::Waiting(&waiting),
            (_, n) => OutputStatus::Receiving(n),
        });
    });
}

/// Composition → Spout toggle with status (Windows; the same setting as Syphon on the Mac).
#[cfg(windows)]
pub fn spout_row(ui: &mut egui::Ui, st: &mut State) {
    crate::ui::toolbar(ui, |ui| {
        let hover = "Publish the composition as the Spout sender \"Phosphor\": pick it in Resolume, TouchDesigner, OBS (Spout2 plugin), MadMapper…";
        if output_toggle(ui, &mut st.comp.spout, icon::SHARE_NETWORK, "Spout", hover, phosphor_engine::AppControl::Syphon).changed() {
            st.spout.clear_error();
        }
        match (&st.spout.error, st.spout.name()) {
            (Some(e), _) if st.comp.spout => {
                ui.colored_label(WARN, e.as_str());
            }
            (_, Some(name)) => {
                hint(ui, format!("sending as \"{name}\" (Spout can't tell how many apps receive)"));
            }
            _ => output_status(ui, OutputStatus::Off),
        };
    });
}

/// Composition → NDI toggle, name, frame rate and status.
#[cfg(any(target_os = "macos", windows))]
pub fn ndi_row(ui: &mut egui::Ui, st: &mut State) {
    ui.horizontal(|ui| {
        let Some(lib) = crate::ndi::Ndi::library() else {
            ui.label(RichText::new(format!("{} NDI", icon::BROADCAST)).color(crate::theme::weak()));
            hint(ui, if cfg!(windows) { "needs NDI Tools or the NDI Runtime (then restart Phosphor)" } else { "needs NDI Tools for Mac (then restart Phosphor, not the Mac)" });
            if crate::ui::small_command(ui, "Get NDI Tools…").on_hover_text("ndi.video/tools — installs the NDI runtime; then restart Phosphor").clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab("https://ndi.video/tools/"));
            }
            return;
        };
        let hover = format!("Send the composition over the network as NDI (MadMapper, Resolume, OBS, vMix, other computers)\nNDI library: {}", lib.display());
        output_toggle(ui, &mut st.comp.ndi.enabled, icon::BROADCAST, "NDI", &hover, phosphor_engine::AppControl::Ndi);
        crate::ui::text_field(ui, &mut st.comp.ndi.name, "", Some(90.0)).on_hover_text("Name receivers see");
        crate::ui::dropdown(ui, "ndi_fps", 60.0).selected_text(format!("{} fps", st.comp.ndi.fps)).show_ui(ui, |ui| {
            for f in [25, 30, 50, 60] {
                crate::ui::pick_value(ui, &mut st.comp.ndi.fps, f, format!("{f} fps"));
            }
        });
        crate::ui::toggle(ui, &mut st.comp.ndi.sound, "Sound").on_hover_text("The movies' sound goes out with the picture");
        let status = match (&st.ndi.error, st.ndi.running(), st.ndi.connections()) {
            (Some(e), false, _) if st.comp.ndi.enabled => OutputStatus::Error(e),
            (_, true, 0) => OutputStatus::Waiting("on the network, nobody receiving yet"),
            (_, true, n) => OutputStatus::Receiving(n as usize),
            _ => OutputStatus::Off,
        };
        output_status(ui, status);
    });
}

/// Phosphor as a camera ("Phosphor") in Zoom, OBS, Teams…: on/off and what macOS said about installing it.
#[cfg(target_os = "macos")]
pub fn vcam_row(ui: &mut egui::Ui, st: &mut State) {
    crate::ui::toolbar(ui, |ui| {
        let was = st.vcam.on;
        crate::ui::toggle(ui, &mut st.vcam.on, label(icon::WEBCAM, "Virtual camera"))
            .on_hover_text("The composition as a camera called \"Phosphor\" in video calls, OBS and other apps (1920×1080, 30 fps)");
        if st.vcam.on && !was {
            crate::virtual_camera::activate();
        }
        let said = crate::virtual_camera::status();
        let status = if st.vcam.connected() {
            OutputStatus::Receiving(1)
        } else if !st.vcam.on {
            OutputStatus::Off
        } else if said.starts_with("macOS didn't") || said.starts_with("This copy") {
            OutputStatus::Error(&said)
        } else {
            OutputStatus::Waiting("waiting for the camera")
        };
        output_status(ui, status);
    });
    let said = crate::virtual_camera::status();
    if st.vcam.on && !st.vcam.connected() && !said.is_empty() {
        hint(ui, said);
    }
}

/// Color correction for an output or a mapping surface: match projectors, screens and materials.
/// What an output shows when it isn't mapped: the main mix, or one comp as its own program (masters). Only offered
/// when the project has comps (`comps` = id, name, in the main mix).
pub(crate) fn program_picker(ui: &mut egui::Ui, o: &mut phosphor_engine::OutputConfig, comps: &[(u64, String, bool)]) {
    if comps.len() < 2 {
        return;
    }
    crate::ui::field(ui, "Shows", |ui| {
        let current = o.program.and_then(|id| comps.iter().find(|(c, _, _)| *c == id)).map_or("Main mix".to_string(), |(_, n, _)| format!("Comp: {n}"));
        crate::ui::dropdown(ui, ("output_program", o.id), 180.0).selected_text(current).show_ui(ui, |ui| {
            crate::ui::pick_value(ui, &mut o.program, None, "Main mix");
            for (id, name, _) in comps {
                crate::ui::pick_value(ui, &mut o.program, Some(*id), format!("Comp: {name}"));
            }
        })
        .response
        .on_hover_text("A comp as this output's whole picture: each output its own mix (masters). With mapping on, its slices decide instead");
    });
    if o.program.is_some_and(|id| comps.iter().any(|(c, _, mixed)| *c == id && *mixed)) {
        help(ui, "That comp is also in the main mix: switch its \"In the master mix\" off (Comp settings) to show it only here.");
    }
}

pub(crate) fn color_grade_editor(ui: &mut egui::Ui, id: u64, g: &mut phosphor_engine::ColorGrade) {
    let title = if g.is_neutral() { label(icon::PALETTE, "Color") } else { label(icon::PALETTE, "Color (adjusted)") };
    crate::ui::section(ui, ("color_grade", id), title, false, |ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 150.0).max(80.0);
        // Each one mappable and on the timeline (`ControlTarget::Color`).
        for (i, p) in phosphor_engine::ColorGrade::PARTS.iter().enumerate() {
            ui.horizontal(|ui| {
                let level = Level::range(g.part_mut(i), p.min, p.max, p.name).default(p.default).target(ControlTarget::Color { owner: id, part: i as u8 });
                if p.log { level.log() } else { level }.show(ui);
            });
        }
        if crate::ui::command_if(ui, !g.is_neutral(), label(icon::ARROW_COUNTER_CLOCKWISE, "Reset color")).clicked() {
            *g = Default::default();
        }
    });
}

/// The alignment grid toggle for an output (GRID), with its settings on right-click: cells across, crosshair,
/// line width, color. Used in the Outputs panel and the Mapping Studio.
pub(crate) fn grid_toggle(ui: &mut egui::Ui, g: &mut phosphor_engine::GridOverlay) {
    use phosphor_engine::Choice;
    let name = if g.pattern == phosphor_engine::TestPattern::Grid { "GRID".to_string() } else { g.pattern.label().to_uppercase() };
    let r = toggle(ui, &mut g.on, label(icon::GRID_FOUR, &name)).on_hover_text("Alignment grid or test pattern on this output to line up the projector · right-click to pick the pattern and its settings · off for the show");
    r.right_field_menu(|ui| {
        crate::ui::heading_help(ui, "Test pattern", "Grid shows over the show; the others cover it. Test card: red top left, green top right, blue bottom right, yellow bottom left.");
        let (pattern, on) = (&mut g.pattern, &mut g.on);
        crate::ui::toolbar(ui, |ui| {
            crate::ui::choice_buttons(ui, pattern, |_, r| {
                if r.clicked() {
                    *on = true;
                }
            });
        });
        ui.separator();
        crate::ui::heading(ui, "Grid");
        crate::ui::field(ui, "Cells across", |ui| {
            guarded!(ui, g.cells, egui::DragValue::new(&mut g.cells).range(2..=64));
        });
        crate::ui::toggle(ui, &mut g.crosshair, "Crosshair, circle and diagonals");
        crate::ui::field(ui, "Line", |ui| {
            guarded!(ui, g.width, egui::DragValue::new(&mut g.width).range(0.5..=12.0).speed(0.1).suffix(" px"));
        });
        crate::ui::field(ui, "Color", |ui| {
            for c in [[255u8, 255, 255], [0, 255, 120], [255, 60, 60], [80, 160, 255], [255, 220, 0]] {
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), Sense::click());
                ui.painter().circle_filled(rect.center(), 7.0, Color32::from_rgb(c[0], c[1], c[2]));
                if g.color == c {
                    ui.painter().circle_stroke(rect.center(), 8.5, Stroke::new(1.5, Color32::WHITE));
                }
                if resp.clicked() {
                    g.color = c;
                }
            }
        });
    });
}
