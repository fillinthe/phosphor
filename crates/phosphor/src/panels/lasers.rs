//! Lasers panel: arm / stop, projectors (which controller box, which look, size, color balance, safety floor)
//! and the Laser Designer (looks made of shapes, drawn on a canvas the way the laser draws them: the traced path,
//! glowing). Output: `crate::lasers`; geometry: `phosphor_engine::laser`.

use phosphor_engine::laser::{LaserInputs, left_out, look_paths, project, projector_paths, shape_paths, test_pattern, trace};
use phosphor_engine::{LaserLook, LaserProjector, LaserShape, LaserShapeKind, MASTER_ID};

use super::*;

/// A controller box as the panel lists it (none in the browser: lasers need the Mac / PC app).
struct Dev {
    id: String,
    name: String,
    kind: String,
}

/// A look's color wherever looks are listed over time or in a grid (the Timeline's laser lanes, the clip grid).
pub(crate) fn look_colour(looks: &[(u64, String)], look: u64) -> Color32 {
    let i = looks.iter().position(|(id, _)| *id == look).unwrap_or(0);
    let [r, g, b] = phosphor_engine::laser::hue(i as f32 * 0.17 + 0.5).map(|c| (c * 255.0) as u8);
    Color32::from_rgb(r, g, b)
}

/// Which look and shape the Designer shows (kept for the session).
#[derive(Clone, Copy, Default)]
struct Picked {
    look: u64,
    shape: Option<u64>,
}

pub(crate) fn lasers(ui: &mut egui::Ui, st: &mut State) {
    let id = egui::Id::new("laser_picked");
    let mut picked: Picked = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    st.lasers.scan(st.mod_inputs.time as f64);
    safety_bar(ui, st);
    ui.separator();
    section(ui, "laser_projectors", label(icon::PROJECTOR_SCREEN, "Projectors"), true, |ui| projectors(ui, st));
    ui.separator();
    designer(ui, st, &mut picked);
    ui.ctx().data_mut(|d| d.insert_temp(id, picked));
}

/// Arm / stop and the master brightness: always at the top.
fn safety_bar(ui: &mut egui::Ui, st: &mut State) {
    let blackout = st.comp.blackout_on;
    let l = &mut st.comp.lasers;
    crate::ui::toolbar(ui, |ui| {
        let has_box = l.projectors.iter().any(|p| p.enabled && !p.device.is_empty());
        let ready = has_box && !blackout;
        if l.armed {
            if crate::ui::steady_action_button(ui, Act::Record, label(icon::STOP, "Stop lasers"), &["Stop lasers", "Arm lasers"]).on_hover_text("Every laser goes dark now").clicked() {
                l.armed = false;
            }
            ui.colored_label(crate::theme::DANGER, RichText::new(format!("{} LASERS ON", icon::WARNING)).strong());
        } else if ui
            .add_enabled_ui(ready, |ui| crate::ui::steady_action_button(ui, Act::Record, label(icon::LIGHTNING, "Arm lasers"), &["Stop lasers", "Arm lasers"]))
            .inner
            .on_hover_text("Lasers light up only while armed. Projects always open with them off; Blackout and closing Phosphor turn them off too")
            .on_disabled_hover_text(if has_box { "Blackout is on: bring the show back before arming the lasers" } else { "Add a projector and choose its controller box first" })
            .clicked()
        {
            l.armed = true;
        }
        Level::percent(&mut l.master, "Lasers").default(1.0).width(150.0).target(ControlTarget::LaserBrightness(MASTER_ID)).tip("Every laser's brightness").show(ui);
        help(ui, "Lasers can hurt eyes. Keep beams above the audience (each projector's Floor), start dim, and know where your emergency stop is.");
    });
}

fn projectors(ui: &mut egui::Ui, st: &mut State) {
    #[cfg(not(target_arch = "wasm32"))]
    let devices: Vec<Dev> = st.lasers.devices().into_iter().map(|d| Dev { id: d.id, name: d.name, kind: d.kind }).collect();
    #[cfg(target_arch = "wasm32")]
    let devices: Vec<Dev> = Vec::new();
    let looks: Vec<(u64, String)> = st.comp.lasers.looks.iter().map(|l| (l.id, l.name.clone())).collect();
    // Projectors whose area editor is open: what each draws now (placed, at full brightness so dim lasers show).
    let open_id = |id: u64| egui::Id::new(("laser_area_open", id));
    #[cfg(not(target_arch = "wasm32"))]
    let inputs = st.lasers.inputs(&st.comp.lasers);
    #[cfg(target_arch = "wasm32")]
    let inputs = LaserInputs::default();
    let t = st.mod_inputs.time as f64;
    let lasers = &st.comp.lasers;
    let frames: std::collections::HashMap<u64, Vec<phosphor_engine::laser::LaserPoint>> = lasers
        .projectors
        .iter()
        .filter(|p| ui.ctx().data(|d| d.get_temp::<bool>(open_id(p.id))).unwrap_or(!p.zones.is_empty() || !p.dark.is_empty()))
        .map(|p| {
            let paths = projector_paths(lasers, p, t, &st.mod_inputs, &inputs);
            let bright = LaserProjector { brightness: 1.0, ..p.clone() };
            (p.id, project(&trace(&paths, (p.pps / phosphor_engine::laser::FPS) as usize), &bright, 1.0))
        })
        .collect();
    let mut remove = None;
    let next_id = &mut st.comp.next_id;
    for p in &mut st.comp.lasers.projectors {
        ui.push_id(p.id, |ui| {
            crate::ui::toolbar(ui, |ui| {
                crate::ui::toggle(ui, &mut p.enabled, "On").on_hover_text("Off: this laser stays dark even while armed");
                crate::ui::text_field(ui, &mut p.name, "Name", Some(110.0));
                let shown = devices.iter().find(|d| d.id == p.device).map_or_else(|| if p.device.is_empty() { "(choose its box)".to_string() } else { format!("{} (not found)", p.device) }, |d| format!("{} · {}", d.name, d.kind));
                crate::ui::dropdown(ui, ("laser_device", p.id), 220.0).selected_text(shown).show_ui(ui, |ui| {
                    if devices.is_empty() {
                        hint(ui, "Looking… (Ether Dream, IDN, LaserCube, Helios)");
                    }
                    for d in &devices {
                        crate::ui::pick_value(ui, &mut p.device, d.id.clone(), format!("{} · {}", d.name, d.kind));
                    }
                    crate::ui::pick_value(ui, &mut p.device, String::new(), "(none)");
                });
                let look_name = looks.iter().find(|(id, _)| *id == p.look).or(looks.first()).map_or("(no look yet)".to_string(), |l| l.1.clone());
                crate::ui::dropdown(ui, ("laser_look", p.id), 140.0).selected_text(look_name).show_ui(ui, |ui| {
                    for (id, name) in &looks {
                        crate::ui::pick_value(ui, &mut p.look, *id, name);
                    }
                });
                guarded!(ui, p.pps, egui::DragValue::new(&mut p.pps).range(1_000..=100_000).speed(100.0).suffix(" pts/s"))
                    .on_hover_text("Points a second the laser's scanners take: see its manual (30 000 suits most; too fast strains the scanners)");
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(s) = st.lasers.status.get(&p.id) {
                    hint(ui, s);
                }
                if crate::ui::danger_button(ui, label(icon::TRASH, "")).on_hover_text("Remove this projector").clicked() {
                    remove = Some(p.id);
                }
            });
            crate::ui::toolbar(ui, |ui| {
                Level::percent(&mut p.brightness, "Brightness").default(0.5).width(150.0).target(ControlTarget::LaserBrightness(p.id)).show(ui);
                Level::percent(&mut p.size, "Size").default(1.0).width(120.0).show(ui);
                Level::range(&mut p.x, -1.0, 1.0, "X").default(0.0).width(100.0).show(ui);
                Level::range(&mut p.y, -1.0, 1.0, "Y").default(0.0).width(100.0).show(ui);
                Level::range(&mut p.rotate, -180.0, 180.0, "Turn").default(0.0).width(110.0).show(ui);
                crate::ui::toggle(ui, &mut p.flip_x, "Flip across");
                crate::ui::toggle(ui, &mut p.flip_y, "Flip up/down");
                crate::ui::toggle(ui, &mut p.test_pattern, "Test pattern")
                    .on_hover_text("Draws a pattern instead of the look, to line the laser up: the edge of its area, a circle, a cross, an arrow pointing up, and a corner in each color (red top left, green top right, blue bottom right, white bottom left)");
            });
            crate::ui::toolbar(ui, |ui| {
                Level::range(&mut p.floor, -1.0, 1.0, "Floor").default(-1.0).width(150.0).tip("Audience safety: nothing is drawn below this height (-1 = no limit)").show(ui);
                for (i, name) in ["Red", "Green", "Blue"].iter().enumerate() {
                    Level::percent(&mut p.color[i], *name).default(1.0).width(100.0).show(ui);
                }
                let mut open = ui.ctx().data(|d| d.get_temp::<bool>(open_id(p.id))).unwrap_or(!p.zones.is_empty() || !p.dark.is_empty());
                let what = if p.zones.is_empty() && p.dark.is_empty() { "Zones".to_string() } else { format!("Zones ({})", p.zones.len() + p.dark.len()) };
                if crate::ui::toggle(ui, &mut open, what).on_hover_text("Split this laser's area into zones with their own looks, and mark areas it never lights").changed() {
                    ui.ctx().data_mut(|d| d.insert_temp(open_id(p.id), open));
                }
            });
            if let Some(frame) = frames.get(&p.id) {
                super::laser_zones::zones_editor(ui, p, frame, &looks, next_id);
            }
            ui.separator();
        });
    }
    if let Some(id) = remove {
        st.comp.lasers.projectors.retain(|p| p.id != id);
    }
    crate::ui::toolbar(ui, |ui| {
        if crate::ui::command(ui, label(icon::PLUS, "Projector")).on_hover_text("A laser projector: then choose its controller box").clicked() {
            let id = st.comp.new_id();
            let n = st.comp.lasers.projectors.len() + 1;
            let look = st.comp.lasers.looks.first().map_or(0, |l| l.id);
            st.comp.lasers.projectors.push(LaserProjector { id, name: format!("Laser {n}"), look, ..Default::default() });
        }
        if devices.is_empty() {
            help(ui, "Phosphor looks for laser controllers on the network (Ether Dream, IDN, LaserCube) and USB (Helios, LaserCube) while this panel is open.");
        }
    });
}

fn designer(ui: &mut egui::Ui, st: &mut State, picked: &mut Picked) {
    #[cfg(not(target_arch = "wasm32"))]
    let inputs = st.lasers.inputs(&st.comp.lasers);
    #[cfg(target_arch = "wasm32")]
    let inputs = LaserInputs::default();
    let comp = &mut st.comp;
    if comp.lasers.looks.is_empty() {
        crate::ui::heading_help(ui, format!("{} Laser Designer", icon::PEN_NIB), "A look is shapes the laser draws together: circles, stars, waves, Lissajous figures, beams. Make one, then pick it for a projector.");
    } else {
        crate::ui::heading(ui, format!("{} Laser Designer", icon::PEN_NIB));
    }
    if comp.lasers.looks.is_empty() {
        if crate::ui::command(ui, label(icon::SPARKLE, "Starter look")).on_hover_text("A spinning rainbow circle, a star and a Lissajous figure to start from").clicked() {
            let look = LaserLook::starter(|| comp.new_id());
            for p in comp.lasers.projectors.iter_mut().filter(|p| p.look == 0) {
                p.look = look.id;
            }
            picked.look = look.id;
            comp.lasers.looks.push(look);
        }
    }
    crate::ui::toolbar(ui, |ui| {
        let current = comp.lasers.look(picked.look).map(|l| (l.id, l.name.clone()));
        let names: Vec<(u64, String)> = comp.lasers.looks.iter().map(|l| (l.id, l.name.clone())).collect();
        if let Some((cur, name)) = &current {
            picked.look = *cur;
            crate::ui::dropdown(ui, "laser_design_look", 150.0).selected_text(name).show_ui(ui, |ui| {
                for (id, n) in &names {
                    if crate::ui::pick_item(ui, *id == *cur, n).clicked() {
                        picked.look = *id;
                        picked.shape = None;
                    }
                }
            });
        }
        if crate::ui::command(ui, label(icon::PLUS, "Look")).clicked() {
            let (look, shape) = (comp.new_id(), comp.new_id());
            let n = comp.lasers.looks.len() + 1;
            comp.lasers.looks.push(LaserLook { id: look, name: format!("Look {n}"), shapes: vec![LaserShape { id: shape, ..Default::default() }], ..Default::default() });
            for p in comp.lasers.projectors.iter_mut().filter(|p| p.look == 0) {
                p.look = look;
            }
            *picked = Picked { look, shape: Some(shape) };
        }
        if let Some(look) = comp.lasers.look_mut(picked.look) {
            crate::ui::text_field(ui, &mut look.name, "Name", Some(120.0));
            ui.menu_button(label(icon::PLUS, "Shape"), |ui| {
                for kind in LaserShapeKind::ALL {
                    if crate::ui::pick_item(ui, false, kind.name()).clicked() {
                        let id = comp.next_id;
                        comp.next_id += 1;
                        let look = comp.lasers.look_mut(picked.look).expect("the look is there");
                        let color = phosphor_engine::laser::hue(look.shapes.len() as f32 * 0.17);
                        let shape = LaserShape { id, kind, color, ..Default::default() };
                        // Words and files fill the scan area; files play at the speed laser software uses.
                        let shape = match kind {
                            LaserShapeKind::Text => LaserShape { size: 0.8, ..shape },
                            LaserShapeKind::File => LaserShape { size: 1.0, count: 30.0, motion: 0.0, ..shape },
                            LaserShapeKind::Trace => LaserShape { size: 1.0, count: 12.0, shape: 0.5, motion: 0.0, color: [1.0; 3], ..shape },
                            LaserShapeKind::Drawing => LaserShape { size: 1.0, motion: 0.0, ..shape },
                            _ => shape,
                        };
                        look.shapes.push(shape);
                        picked.shape = Some(id);
                        ui.close();
                    }
                }
            });
        }
        if current.is_some() && crate::ui::danger_button(ui, label(icon::TRASH, "Look")).on_hover_text("Delete this look").clicked() {
            comp.lasers.looks.retain(|l| l.id != picked.look);
            *picked = Picked::default();
        }
    });
    let t = st.mod_inputs.time as f64;
    let Some(look) = comp.lasers.look(picked.look).cloned() else { return };
    if !picked.shape.is_some_and(|id| look.shapes.iter().any(|s| s.id == id)) {
        picked.shape = look.shapes.first().map(|s| s.id);
    }
    // The onion skin's picture (loaded off the UI thread) and its width / height.
    let onion = (!look.onion.is_empty()).then(|| st.thumbs.get_sized(&look.onion, ONION_SIZE).map(|id| (id, st.thumbs.aspect_sized(&look.onion, ONION_SIZE).unwrap_or(1.0)))).flatten();
    let mut choose_onion = false;
    ui.columns(2, |cols| {
        let mods = st.mod_inputs;
        canvas(&mut cols[0], &look, t, &mods, picked, &mut st.comp.lasers, &inputs, onion);
        if let Some(look) = st.comp.lasers.look_mut(picked.look) {
            choose_onion = onion_row(&mut cols[0], look);
        }
        shape_list(&mut cols[1], st, picked);
    });
    #[cfg(not(target_arch = "wasm32"))]
    if choose_onion {
        st.dialogs.pick_file(crate::dialogs::Purpose::LaserOnion(look.id), Some(("Picture", IMAGE_FILES)));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = choose_onion;
}

/// Onion skins are loaded this big (long side, pixels).
const ONION_SIZE: u32 = 1024;
const IMAGE_FILES: &[&str] = &["png", "jpg", "jpeg", "webp", "tif", "tiff", "bmp", "heic", "psd", "svg", "gif"];

/// The look's onion skin: choose a picture, how strongly it shows, remove it. True: open the picture chooser.
fn onion_row(ui: &mut egui::Ui, look: &mut LaserLook) -> bool {
    let mut choose = false;
    crate::ui::toolbar(ui, |ui| {
        if crate::ui::command(ui, label(icon::IMAGE, "Onion skin…")).on_hover_text("A picture shown faintly behind the canvas to draw over (the laser never shows it)").clicked() {
            choose = true;
        }
        if !look.onion.is_empty() {
            Level::percent(&mut look.onion_opacity, "Shows").default(0.35).width(110.0).show(ui);
            let name = std::path::Path::new(&look.onion).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
            hint(ui, &name).on_hover_text(&look.onion);
            if crate::ui::danger_button(ui, label(icon::X, "")).on_hover_text("No onion skin").clicked() {
                look.onion.clear();
            }
        }
    });
    choose
}

/// The look drawn as the laser draws it (the traced path, lit parts glowing); click a shape to pick it, drag it to move it.
/// A Drawing shape picked: clicks add corners and its corners can be dragged. `onion`: the onion skin's picture and
/// width / height, drawn faintly behind (fitted as a traced picture is: its longer side across).
#[allow(clippy::too_many_arguments)]
fn canvas(ui: &mut egui::Ui, look: &LaserLook, t: f64, mods: &phosphor_engine::ModInputs, picked: &mut Picked, lasers: &mut phosphor_engine::Lasers, inputs: &LaserInputs, onion: Option<(egui::TextureId, f32)>) {
    let side = ui.available_width().min(560.0).max(160.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::click_and_drag());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 0.0, crate::theme::PICTURE_BG);
    let to_screen = |x: f32, y: f32| rect.center() + egui::vec2(x, -y) * (side * 0.5);
    let from_screen = |q: egui::Pos2| ((q.x - rect.center().x) / (side * 0.5), -(q.y - rect.center().y) / (side * 0.5));
    if let Some((tex, aspect)) = onion {
        let half = if aspect >= 1.0 { egui::vec2(1.0, 1.0 / aspect) } else { egui::vec2(aspect, 1.0) } * (side * 0.5);
        let tint = egui::Color32::WHITE.gamma_multiply(look.onion_opacity.clamp(0.0, 1.0));
        p.image(tex, egui::Rect::from_center_size(rect.center(), half * 2.0), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), tint);
    }
    // Grid: center lines and the scan area's edge.
    let grid = egui::Stroke::new(1.0, crate::theme::PICTURE_GRID);
    p.line_segment([to_screen(-1.0, 0.0), to_screen(1.0, 0.0)], grid);
    p.line_segment([to_screen(0.0, -1.0), to_screen(0.0, 1.0)], grid);
    // As the first projector showing this look draws it: its points a frame, and its safety floor (red).
    let projector = lasers.projectors.iter().find(|p| lasers.look(p.look).is_some_and(|l| l.id == look.id));
    let budget = projector.map_or(30_000, |p| p.pps) / phosphor_engine::laser::FPS;
    let floor = projector.map_or(-1.0, |p| p.floor);
    if floor > -1.0 {
        let r = egui::Rect::from_two_pos(to_screen(-1.0, floor), to_screen(1.0, -1.0));
        p.rect_filled(r, 0.0, crate::theme::danger_fill(0.1));
        p.line_segment([to_screen(-1.0, floor), to_screen(1.0, floor)], egui::Stroke::new(1.0, crate::theme::DANGER));
    }
    // (A projector showing the test pattern: the pattern.)
    let paths = if projector.is_some_and(|p| p.test_pattern) { test_pattern() } else { look_paths(look, t, mods, inputs) };
    let frame = trace(&paths, budget as usize);
    for w in frame.windows(2) {
        if !(w[0].lit() && w[1].lit()) {
            continue;
        }
        let c = w[1].rgb.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
        let (a, b) = (to_screen(w[0].x, w[0].y), to_screen(w[1].x, w[1].y));
        // Below the projector's floor the laser stays dark: shown gray.
        let cut = w[0].y.min(w[1].y) < floor;
        let colour = if cut { crate::theme::PICTURE_GRID } else { egui::Color32::from_rgb(c[0], c[1], c[2]) };
        if (a - b).length() < 0.5 {
            // A beam (the laser stays on one spot): a bright dot.
            p.circle_filled(a, 3.0, colour.gamma_multiply(0.35));
            p.circle_filled(a, 1.5, colour);
        } else {
            p.line_segment([a, b], egui::Stroke::new(4.0, colour.gamma_multiply(0.25)));
            p.line_segment([a, b], egui::Stroke::new(1.5, colour));
        }
    }
    // The picked shape: a ring where it is.
    let picked_shape = picked.shape.and_then(|id| look.shapes.iter().find(|s| s.id == id));
    if let Some(s) = picked_shape {
        p.circle_stroke(to_screen(s.x, s.y), 6.0, egui::Stroke::new(1.0, egui::Color32::WHITE));
    }
    // The transform box: size from the corners, turn from the knob, move from inside.
    let turn_now = |s: &LaserShape| s.rotate.to_radians() + (s.spin as f64 * t * std::f64::consts::TAU) as f32;
    let mut fill = None;
    if let Some(s) = picked_shape.filter(|s| s.enabled) {
        let lines = shape_paths(s, t, mods, inputs);
        if let Some(change) = super::laser_box::shape_box(ui, rect, s, &lines, turn_now(s), to_screen, from_screen)
            && let Some(m) = lasers.shape_mut(s.id)
        {
            match change {
                super::laser_box::BoxChange::Size(v) => m.size = v,
                super::laser_box::BoxChange::Turn(v) => m.rotate = v,
                super::laser_box::BoxChange::Move(x, y) => (m.x, m.y) = (x, y),
            }
        }
        // Fill area: centered, sized so its farthest part reaches the area's edge.
        fill = super::laser_box::local_bounds(s, &lines, turn_now(s)).map(|(lo, hi)| (s.id, s.size / lo.into_iter().chain(hi).map(f32::abs).fold(0.01, f32::max)));
    }
    // A drawing: its corners as handles; a click adds one. (Corners are kept before the shape's place, size and
    // turn: a click is turned back into them.)
    if let Some(s) = picked_shape.filter(|s| s.kind == LaserShapeKind::Drawing) {
        let turn = s.rotate.to_radians() + (s.spin as f64 * t * std::f64::consts::TAU) as f32;
        let (sin, cos) = turn.sin_cos();
        let size = s.size.max(0.01);
        let place = |u: [f32; 2]| [s.x + (u[0] * cos - u[1] * sin) * size, s.y + (u[0] * sin + u[1] * cos) * size];
        let unplace = |q: [f32; 2]| {
            let (dx, dy) = ((q[0] - s.x) / size, (q[1] - s.y) / size);
            [dx * cos + dy * sin, -dx * sin + dy * cos]
        };
        let mut corners = s.points.clone();
        let mut changed = false;
        for (i, u) in corners.iter_mut().enumerate() {
            let q = place(*u);
            let mut d = [0.0; 2];
            crate::panels::mapping::point_handle(ui, egui::Id::new(("laser_drawing", s.id, i)), to_screen(q[0], q[1]), rect, crate::theme::HANDLE, false, &mut d);
            if d != [0.0; 2] {
                *u = unplace([(q[0] + d[0] * 2.0).clamp(-1.0, 1.0), (q[1] - d[1] * 2.0).clamp(-1.0, 1.0)]);
                changed = true;
            }
        }
        if resp.clicked()
            && let Some(pos) = resp.interact_pointer_pos()
        {
            let (x, y) = from_screen(pos);
            corners.push(unplace([x, y]));
            changed = true;
        }
        if changed && let Some(s) = lasers.shape_mut(s.id) {
            s.points = corners;
        }
    } else if let Some(pos) = resp.interact_pointer_pos() {
        let (x, y) = from_screen(pos);
        if resp.drag_started() || resp.clicked() {
            // The nearest shape center within reach.
            picked.shape = look.shapes.iter().map(|s| (s.id, (s.x - x).powi(2) + (s.y - y).powi(2))).filter(|(_, d)| *d < 0.04).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id).or(picked.shape);
        }
        if resp.dragged()
            && let Some(s) = picked.shape.and_then(|id| lasers.shape_mut(id))
        {
            s.x = x.clamp(-1.0, 1.0);
            s.y = y.clamp(-1.0, 1.0);
        }
    }
    crate::ui::toolbar(ui, |ui| {
        if crate::ui::command_if(ui, fill.is_some(), "Fill area").on_hover_text("The picked shape, centered and sized to fill the laser's area (then drag its corners to size it)").clicked()
            && let Some((id, size)) = fill
            && let Some(s) = lasers.shape_mut(id)
        {
            (s.x, s.y, s.size) = (0.0, 0.0, size.clamp(0.01, 1.0));
        }
        hint(ui, &format!("{} of {budget} points a frame", frame.len()));
    });
    let out = left_out(&paths, budget as usize);
    if out > 0 {
        ui.colored_label(crate::theme::WARN, format!("Too much for one frame: {out} short lines left out"))
            .on_hover_text("Fewer shapes or outlines, shorter words, or more points a second (if the laser takes them) draw everything");
    }
    ui.ctx().request_repaint();
}

/// The look's shapes (on/off, pick, delete) and the picked one's settings.
fn shape_list(ui: &mut egui::Ui, st: &mut State, picked: &mut Picked) {
    #[cfg(not(target_arch = "wasm32"))]
    let file_error = |path: &str| st.lasers.file_error(path);
    #[cfg(target_arch = "wasm32")]
    let file_error = |_: &str| None::<String>;
    let mut choose_file = None;
    let mut choose_image = None;
    let (layers, lasers) = (&st.comp.layers, &mut st.comp.lasers);
    let Some(look) = lasers.look_mut(picked.look) else { return };
    let mut remove = None;
    for (n, s) in look.shapes.iter_mut().enumerate() {
        crate::ui::toolbar(ui, |ui| {
            ui.push_id(s.id, |ui| {
                crate::ui::toggle(ui, &mut s.enabled, "");
                if crate::ui::pick_item(ui, picked.shape == Some(s.id), format!("{} {}", s.kind.name(), n + 1)).clicked() {
                    picked.shape = Some(s.id);
                }
                if crate::ui::danger_button(ui, label(icon::TRASH, "")).on_hover_text("Remove this shape").clicked() {
                    remove = Some(s.id);
                }
            });
        });
    }
    if let Some(id) = remove {
        look.shapes.retain(|s| s.id != id);
    }
    let Some(s) = picked.shape.and_then(|id| look.shapes.iter_mut().find(|s| s.id == id)) else {
        help(ui, "Pick a shape to change it, or drag it on the picture.");
        return;
    };
    ui.separator();
    crate::ui::toolbar(ui, |ui| {
        choice_combo(ui, ("laser_kind", s.id), &mut s.kind, 120.0, false);
        let mut c = s.color;
        if crate::ui::colour_button(ui, &mut c) {
            s.color = c;
        }
    });
    let id = s.id;
    let field = |i: u8| ControlTarget::LaserShape { shape: id, field: i };
    let w = ui.available_width().min(260.0);
    // Color as sliders too: each can be mapped, cued or keyed on the timeline (right-click).
    for (i, name) in ["Red", "Green", "Blue"].iter().enumerate() {
        Level::percent(&mut s.color[i], *name).default(1.0).width(w).target(field(9 + i as u8)).show(ui);
    }
    let mut h = phosphor_engine::hue_of(s.color);
    if Level::range(&mut h, 0.0, 1.0, "Hue").default(0.0).width(w).target(field(12)).tip("Round the color wheel, as bright as it is: key it on the timeline to sweep colors").show(ui).changed() {
        s.set_field(12, h);
    }
    match s.kind {
        LaserShapeKind::Text => {
            ui.add(egui::TextEdit::multiline(&mut s.text).desired_rows(2).desired_width(w).hint_text("Words (a new line for each line)"));
            choice_combo(ui, ("laser_font", s.id), &mut s.font, 120.0, false);
            // (The fonts' license asks for this to go with them.)
            help(ui, "Letters: the Hershey fonts, made by Dr. A. V. Hershey at the U.S. National Bureau of Standards; their data format by James Hurt, Cognition, Inc.");
        }
        LaserShapeKind::File => {
            crate::ui::toolbar(ui, |ui| {
                if crate::ui::command(ui, label(icon::FOLDER_OPEN, "Choose…")).on_hover_text("A laser show file (.ild, ILDA)").clicked() {
                    choose_file = Some(s.id);
                }
                let name = std::path::Path::new(&s.file).file_name().map_or("(no file yet)".to_string(), |n| n.to_string_lossy().into_owned());
                hint(ui, &name).on_hover_text(&s.file);
            });
            if let Some(e) = file_error(&s.file) {
                ui.colored_label(crate::theme::WARN, format!("Can't play it: {e}"));
            }
        }
        LaserShapeKind::Trace => {
            crate::ui::toolbar(ui, |ui| {
                let shown = if !s.image.is_empty() {
                    std::path::Path::new(&s.image).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())
                } else if s.source == 0 {
                    "The mix".to_string()
                } else {
                    crate::ui::layer_name(layers, s.source)
                };
                crate::ui::dropdown(ui, ("laser_trace", s.id), 160.0).selected_text(shown).show_ui(ui, |ui| {
                    // (Picking the mix or a layer stops tracing an image.)
                    let mut source = if s.image.is_empty() { Some(s.source) } else { None };
                    crate::ui::pick_value(ui, &mut source, Some(0), "The mix");
                    crate::ui::layer_items(ui, layers, &mut source, Some);
                    if let Some(src) = source.filter(|_| !s.image.is_empty() || source != Some(s.source)) {
                        s.source = src;
                        s.image.clear();
                    }
                    if crate::ui::pick_item(ui, !s.image.is_empty(), "An image…").clicked() {
                        choose_image = Some(s.id);
                        ui.close();
                    }
                });
                crate::ui::toggle(ui, &mut s.picture_colors, "Its colors").on_hover_text("Lines take the picture's colors (off: this shape's color)");
            });
            if let Some(e) = file_error(&s.image) {
                ui.colored_label(crate::theme::WARN, format!("Can't read it: {e}"));
            }
            help(ui, "Outlines where the picture's brightness crosses the Level: bright shapes on dark work best (a silhouette, a logo, a camera with Remove background). An image traced here lines up with the same image as an onion skin.");
        }
        LaserShapeKind::Drawing => {
            crate::ui::toolbar(ui, |ui| {
                crate::ui::toggle(ui, &mut s.closed, "Closed").on_hover_text("The line comes back to where it started");
                if crate::ui::command_if(ui, !s.points.is_empty(), "Undo corner").clicked() {
                    s.points.pop();
                }
                if crate::ui::command_if(ui, !s.points.is_empty(), "Clear").clicked() {
                    s.points.clear();
                }
            });
            help(ui, "Click on the picture to add corners, drag them to move them. Pick an onion skin under the picture to trace over it by hand.");
        }
        _ => {}
    }
    Level::range(&mut s.x, -1.0, 1.0, "X").default(0.0).width(w).modulation(&mut s.mods.x).target(field(0)).show(ui);
    Level::range(&mut s.y, -1.0, 1.0, "Y").default(0.0).width(w).modulation(&mut s.mods.y).target(field(1)).show(ui);
    Level::range(&mut s.size, 0.0, 1.0, "Size").default(0.5).width(w).modulation(&mut s.mods.size).target(field(2)).show(ui);
    Level::range(&mut s.rotate, -180.0, 180.0, "Turn").default(0.0).width(w).modulation(&mut s.mods.rotate).target(field(3)).show(ui);
    Level::range(&mut s.spin, -2.0, 2.0, "Spin").default(0.0).width(w).target(field(4)).tip("Turns a second").show(ui);
    Level::range(&mut s.draw, 0.0, 1.0, "Drawn").default(1.0).width(w).modulation(&mut s.mods.draw).target(field(5)).tip("How much of it shows: move it to draw the shape on").show(ui);
    Level::range(&mut s.rainbow, 0.0, 1.0, "Rainbow").default(0.0).width(w).target(field(6)).show(ui);
    Level::range(&mut s.motion, -2.0, 2.0, "Motion").default(0.25).width(w).target(field(7)).tip("Movement inside the shape: a wave scrolling, a figure turning").show(ui);
    if let Some((name, min, max)) = s.kind.count_name() {
        Level::range(&mut s.count, min, max, name).default(5.0).width(w).show(ui);
    }
    if let Some(name) = s.kind.shape_name() {
        Level::range(&mut s.shape, 0.0, 1.0, name).default(0.45).width(w).target(field(8)).show(ui);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(shape) = choose_file {
        st.dialogs.pick_file(crate::dialogs::Purpose::LaserFile(shape), Some(("Laser file", &["ild", "ILD"])));
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(shape) = choose_image {
        st.dialogs.pick_file(crate::dialogs::Purpose::LaserImage(shape), Some(("Picture", IMAGE_FILES)));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (choose_file, choose_image);
}
