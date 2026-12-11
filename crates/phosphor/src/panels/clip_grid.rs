//! The clip grid's parts, shared by the Clips panel and the Stack: the transport bar (tempo, launch, bank), the
//! column headers, one layer's row of clip cells, and what the cells asked for (`RowOut`), applied in one place.

use super::*;
use phosphor_engine::TriggerMode;

/// Everything a row of cells needs to know this frame (built once per panel).
pub(crate) struct Grid {
    pub cols: usize,
    pub bank: usize,
    pub cell: egui::Vec2,
    pub aspect: f32,
    pub thumb_h: u32,
    /// Files being dragged in from the Finder (over the window).
    pub drag_at: Option<egui::Pos2>,
    /// Shift / Cmd held: clicks add to the clip selection instead of playing.
    pub adding: bool,
    pub selected_clip: Option<(u64, usize)>,
    pub held_id: egui::Id,
    pub pressed: bool,
    /// The open comp has layers (none: the column buttons have nothing to trigger and are grayed out).
    pub has_layers: bool,
    /// Which columns are playing (a clip of theirs is live on some layer): only their headers are lit.
    pub live: Vec<bool>,
    /// Keys 1–9 play the lit bank's columns (`LaunchSettings::number_keys`).
    pub number_keys: bool,
}

/// Which of the first `cols` columns have a clip playing on some layer of the open comp.
pub(crate) fn live_columns(comp: &phosphor_engine::Composition, cols: usize) -> Vec<bool> {
    let mut live = vec![false; cols];
    for l in comp.layers.iter().filter(|l| comp.in_open_comp(l)) {
        if let Some(c) = l.active_clip.and_then(|a| l.clips.iter().position(|k| k.id == a && !k.is_empty()))
            && let Some(x) = live.get_mut(c)
        {
            *x = true;
        }
    }
    live
}

/// Temp-data keys: whether the first playing column's header was in sight last frame, and a request to scroll to it.
const LIVE_IN_SIGHT: &str = "phosphor_clip_live_in_sight";
const SCROLL_TO_LIVE: &str = "phosphor_clip_scroll_live";

impl Grid {
    /// Also hands back a `RowOut` with any flash / piano release that happened this frame.
    pub(crate) fn new(ui: &egui::Ui, st: &State) -> (Grid, RowOut) {
        let aspect = st.aspect();
        let cols = st.comp.clip_columns.max(1);
        let bank = st.clip_page;
        let cell = egui::vec2(96.0, 96.0 / aspect + 16.0);
        let mut out = RowOut::default();
        // The flash/piano cell held down with the mouse (released when the button comes up anywhere).
        let held_id = egui::Id::new("clip_cell_held");
        let held: Option<(u64, usize)> = ui.ctx().data(|d| d.get_temp(held_id));
        let (pressed, released) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.primary_released()));
        if released && let Some(h) = held {
            out.releases.push(h);
            ui.ctx().data_mut(|d| d.remove::<(u64, usize)>(held_id));
        }
        let grid = Grid {
            cols,
            bank,
            cell,
            aspect,
            thumb_h: (crate::thumbs::THUMB_W as f32 / aspect).max(1.0) as u32,
            drag_at: crate::app::file_drag_point(ui.ctx()),
            adding: ui.input(|i| i.modifiers.shift || i.modifiers.command),
            selected_clip: st.selected_clip,
            held_id,
            pressed,
            has_layers: st.comp.layers.iter().any(|l| st.comp.in_open_comp(l)),
            live: live_columns(&st.comp, cols),
            number_keys: st.comp.launch.number_keys,
        };
        (grid, out)
    }
}

/// The parts of `State` the cells draw with (borrowed apart from `comp`, so a layer can be `&mut` meanwhile).
pub(crate) struct CellCtx<'a> {
    pub thumbs: &'a mut crate::thumbs::Thumbs,
    pub clip_cells: &'a mut Vec<(egui::Rect, u64, usize)>,
    pub preview_wants: &'a mut Vec<(String, phosphor_engine::PreviewItem, bool)>,
    pub preview_keys: &'a mut Vec<String>,
    pub preview_textures: &'a mut Vec<Option<(egui::TextureId, (u32, u32), bool)>>,
    pub also_clips: &'a mut Vec<(u64, usize)>,
    pub ctx: egui::Context,
}

/// What a row's menu asked for (beyond fill / match the beat).
pub(crate) enum RowAct {
    /// Another of the row's clips, at random (`ControlTarget::LayerRandomClip`).
    Random,
    Map(u8, u8),
    Shift(i32),
    ExportBank,
    ImportBank,
}

/// What the cells and row menus asked for this frame; `apply_row_out` does it all once the borrows are over.
#[derive(Default)]
pub(crate) struct RowOut {
    pub triggers: Vec<Trigger>,
    pub releases: Vec<(u64, usize)>,
    /// (layer idx, slot, media idx)
    pub set_cell: Option<(usize, usize, usize)>,
    /// (layer idx, slot, a live input…)
    pub set_source: Option<(usize, usize, super::SourceDrag)>,
    /// (layer id, slot): an explorer tile dropped on a cell (an effect for the clip, or a source as the clip).
    pub palette: Option<(u64, usize, crate::explorer::PaletteDrag)>,
    pub use_current: Option<(usize, usize)>,
    /// A clip clicked: it plays and is selected (its layer too), so the Inspector shows its settings.
    pub picked: Option<(u64, usize)>,
    pub clear: Option<(usize, usize)>,
    pub thumb_req: Option<(u64, usize)>,
    pub beat: Option<(u64, usize)>,
    pub beat_row: Option<u64>,
    pub fill_row: Option<u64>,
    pub row_midi: Option<(u64, RowAct)>,
    /// A clip's file starred / unstarred in Media.
    pub favorite: Option<(u64, usize)>,
    /// Stop this layer's clip (`MASTER_ID`: every layer's).
    pub stop: Option<u64>,
    /// Columns to delete (a header's right-click menu).
    pub delete_columns: Option<Vec<usize>>,
    /// Keys 1–9 play columns, switched on / off.
    pub number_keys: Option<bool>,
}

/// Tempo (tap, bpm, resync, beat dots, MIDI clock, Link, AUTO), the launch settings, the bank and columns.
pub(crate) fn transport_bar(ui: &mut egui::Ui, st: &mut State) {
    let now = ui.ctx().input(|i| i.time);
    ui.horizontal_wrapped(|ui| {
        let tap = crate::ui::command(ui, label(icon::METRONOME, "Tap")).on_hover_text("Tap 3+ times to set the tempo");
        map_menu(ui, &tap, ControlTarget::App(phosphor_engine::AppControl::TapTempo));
        if tap.clicked() {
            st.clock.tap(now);
        }
        let bpm = guarded!(ui, st.clock.bpm, egui::DragValue::new(&mut st.clock.bpm).range(40.0..=300.0).speed(0.5).suffix(" bpm"));
        map_menu(ui, &bpm, ControlTarget::App(phosphor_engine::AppControl::Tempo));
        let resync = crate::ui::command(ui, "Resync").on_hover_text("Beat 1 = now, and it stays there (AUTO keeps the tempo; turn AUTO off and on to let the music move beat 1 again)");
        map_menu(ui, &resync, ControlTarget::App(phosphor_engine::AppControl::Resync));
        if resync.clicked() {
            st.clock.resync(now);
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(l) = &mut st.link {
                l.resync();
            }
        }
        // Beat indicator: four dots, the current one lit.
        let beat = st.clock.beat_in_bar(now);
        let phase = st.clock.phase(now);
        for i in 0..4 {
            let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), Sense::hover());
            let lit = i == beat;
            let color = if lit { accent().gamma_multiply(1.0 - 0.6 * phase) } else { crate::theme::line() };
            ui.painter().circle_filled(r.center(), if lit { 5.0 } else { 4.0 }, color);
        }
        if st.control.midi_clock.active(now) {
            let bpm = st.control.midi_clock.bpm().map_or("…".to_string(), |b| format!("{b:.1}"));
            toggle(ui, &mut st.clock.follow_midi, format!("MIDI {bpm}"))
                .on_hover_text("MIDI clock is coming in: tempo follows it, and after a Start the beat does too. Click to ignore it.");
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut on = st.link.is_some();
            let text = match &st.link {
                Some(l) => format!("LINK {}", l.peers()),
                None => "LINK".into(),
            };
            let r = toggle(ui, &mut on, text).on_hover_text("Ableton Link: share tempo and beat with Live, Traktor, Resolume and other Link apps on the network (the number = apps connected)");
            map_menu(ui, &r, ControlTarget::App(phosphor_engine::AppControl::Link));
            if r.changed() {
                st.link = on.then(|| crate::link::LinkSync::new(st.clock.bpm));
            }
        }
        let auto = toggle(ui, &mut st.clock.follow_audio, label(icon::HEARTBEAT, "AUTO")).on_hover_text("Follow the beat detector: Phosphor hears the music's tempo and where its beat is, and keeps time with it by itself");
        if auto.changed() && st.clock.follow_audio {
            // AUTO on again: the music decides where beat one is again (after a Resync).
            st.clock.bar_by_hand = false;
        }
        map_menu(ui, &auto, ControlTarget::App(phosphor_engine::AppControl::FollowAudio));
        // What the detector hears, beside its switch: a light on every kick and the tempo.
        if st.audio.is_open_or_clips() && super::audio::beat_readout(ui, &st.audio.analysis(), st.mod_inputs.audio_beat, st.clock.follow_audio, 16.0).clicked() {
            st.open_tab = Some(super::Tab::Audio);
        }
        ui.separator();
        launch_controls(ui, &mut st.comp);
        if !st.pending_triggers.is_empty() {
            ui.colored_label(accent(), format!("{} queued", st.pending_triggers.len()));
        }
        ui.separator();
        ui.label(RichText::new("Bank").small());
        // At least A–D; more when the columns need them (imported projects can have hundreds).
        let banks = st.comp.clip_columns.div_ceil(CLIP_PAGE_SIZE).max(4);
        st.clip_page = st.clip_page.min(banks - 1);
        if banks <= 8 {
            for i in 0..banks {
                if crate::ui::pick_item(ui, st.clip_page == i, bank_name(i)).clicked() {
                    st.clip_page = i;
                }
            }
        } else {
            if crate::ui::small_command(ui, icon::CARET_LEFT).clicked() {
                st.clip_page = st.clip_page.saturating_sub(1);
            }
            crate::ui::dropdown(ui, "clip_bank", 60.0).selected_text(bank_name(st.clip_page)).height(400.0).show_ui(ui, |ui| {
                for i in 0..banks {
                    let first = i * CLIP_PAGE_SIZE + 1;
                    crate::ui::pick_value(ui, &mut st.clip_page, i, format!("{}  ({first}–{})", bank_name(i), first + CLIP_PAGE_SIZE - 1));
                }
            });
            if crate::ui::small_command(ui, icon::CARET_RIGHT).clicked() {
                st.clip_page = (st.clip_page + 1).min(banks - 1);
            }
            hint(ui, format!("of {banks}"));
        }
        ui.separator();
        if crate::ui::command(ui, label(icon::PLUS, "Column")).clicked() {
            st.comp.clip_columns += 1;
        }
        // The column that's playing is out of sight (scrolled away, another bank): one click brings it back.
        let in_sight = ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(LIVE_IN_SIGHT))).unwrap_or(true);
        if let Some(c) = live_columns(&st.comp, st.comp.clip_columns.max(1)).iter().position(|x| *x)
            && !in_sight
            && crate::ui::small_command(ui, label(icon::PLAY, &format!("Playing: column {}", c + 1))).on_hover_text("The column that's playing is out of sight: click to scroll to it").clicked()
        {
            st.clip_page = c / CLIP_PAGE_SIZE;
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(SCROLL_TO_LIVE), true));
        }
    });
}

/// Temp data: the columns picked with Shift / Cmd-click on their headers (to delete several).
fn picked_columns_key() -> egui::Id {
    egui::Id::new("clip_columns_picked")
}

/// Temp data: how far sideways a panel's clip grid is scrolled (`grid_scrolled` writes it, the headers read it).
fn grid_x_key(panel: egui::Id) -> egui::Id {
    panel.with("clip_grid_x")
}

/// A panel's clip grid tells its headers how far sideways it is scrolled now (call after showing the grid's scroll
/// area, with the offset it returned).
pub(crate) fn grid_scrolled(ui: &egui::Ui, x: f32) {
    let key = grid_x_key(ui.id());
    let was = ui.ctx().data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
    if was != x {
        ui.ctx().data_mut(|d| d.insert_temp(key, x));
        // The headers were drawn before the grid this frame: once more, so they never trail it.
        ui.ctx().request_repaint();
    }
}

/// The column headers kept in sight while the rows scroll under them: drawn above the grid's scroll area, following
/// its sideways scroll (what `grid_scrolled` said: asking egui for the scroll area's state by id found nothing, and
/// the headers stood still, report #308). Returns the sideways offset the grid should take this frame (to bring the
/// playing column into sight), if any.
pub(crate) fn sticky_headers(ui: &mut egui::Ui, grid: &Grid, head_w: f32, out: &mut RowOut) -> Option<f32> {
    let x = ui.ctx().data(|d| d.get_temp::<f32>(grid_x_key(ui.id()))).unwrap_or(0.0);
    // "Playing: column N" asked to bring it into sight: the grid scrolls there (the headers follow it).
    let want = ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new(SCROLL_TO_LIVE))).unwrap_or(false);
    let step = grid.cell.x + ui.spacing().item_spacing.x;
    let target = want.then(|| grid.live.iter().position(|l| *l)).flatten().map(|c| (head_w + ui.spacing().item_spacing.x + c as f32 * step - ui.available_width() / 2.0 + grid.cell.x / 2.0).max(0.0));
    // The grid loses its up-and-down scroll bar's width, so it scrolls that much further than the headers could:
    // room after the last header keeps them over their columns at the far end.
    let bar = &ui.spacing().scroll;
    let tail = bar.bar_inner_margin + bar.bar_width + bar.bar_outer_margin;
    egui::ScrollArea::horizontal()
        .id_salt("clip_headers")
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .scroll_source(egui::scroll_area::ScrollSource::NONE)
        .horizontal_scroll_offset(target.unwrap_or(x))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                column_headers(ui, grid, head_w, out);
                ui.add_space(tail);
            });
        });
    target
}

/// The column headers: each triggers its whole column (`head_w` = the width of the layer strips before them).
pub(crate) fn column_headers(ui: &mut egui::Ui, grid: &Grid, head_w: f32, out: &mut RowOut) {
    // Column headers trigger whole columns. Without layers there's nothing to trigger: grayed out (owner, 2026-11-15).
    ui.horizontal(|ui| {
        if !grid.has_layers {
            ui.disable();
        }
        // Stop every layer (Resolume's clear-all): the space over the layer strips.
        let all = ControlTarget::StopLayer(phosphor_engine::MASTER_ID);
        let stop = command_sized(ui, label(icon::STOP, "Stop all"), egui::vec2((head_w - ui.spacing().item_spacing.x).max(40.0), CONTROL_H))
            .on_hover_text("Stop every layer's clip (launch fade) · right-click to map it");
        if stop.clicked() {
            out.stop = Some(phosphor_engine::MASTER_ID);
        }
        mapped_badge(ui, &stop, &all);
        stop.right_menu(|ui| learn_items(ui, &all));
        let scroll = ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new(SCROLL_TO_LIVE))).unwrap_or(false);
        let mut in_sight = true;
        let first_live = grid.live.iter().position(|x| *x);
        for c in 0..grid.cols {
            let keyed = grid.number_keys && c / CLIP_PAGE_SIZE == grid.bank;
            let live = grid.live.get(c).copied().unwrap_or(false);
            let mut tip = if keyed { format!("Trigger this column on every layer (key {}) · Shift-click to pick several · right-click to Learn or delete", c % CLIP_PAGE_SIZE + 1) } else { "Trigger this column on every layer · Shift-click to pick several · right-click to Learn or delete".to_string() };
            if live {
                tip = format!("Playing now. {tip}");
            }
            // Only the column that's playing is lit (Go): the rest are plain, so the live one reads at a glance. The
            // columns on the number keys say their key.
            let text = if keyed { format!("{} {}", icon::PLAY, c + 1) } else { format!("{}", c + 1) };
            let head = if live {
                action_button_sized(ui, Act::Go, text, egui::vec2(grid.cell.x, CONTROL_H))
            } else {
                command_sized(ui, text, egui::vec2(grid.cell.x, CONTROL_H))
            }
            .on_hover_text(tip);
            if Some(c) == first_live {
                in_sight = ui.clip_rect().contains_rect(head.rect);
                if scroll {
                    head.scroll_to_me(Some(egui::Align::Center));
                }
            }
            // Shift / Cmd-click picks columns (several, to delete them together); a plain click plays the column.
            let mut picked: Vec<usize> = ui.ctx().data(|d| d.get_temp(picked_columns_key())).unwrap_or_default();
            if head.clicked() {
                if ui.input(|i| i.modifiers.shift || i.modifiers.command) {
                    match picked.iter().position(|x| *x == c) {
                        Some(k) => {
                            picked.remove(k);
                        }
                        None => picked.push(c),
                    }
                } else {
                    picked.clear();
                    out.triggers.push(Trigger::Column(c));
                }
                ui.ctx().data_mut(|d| d.insert_temp(picked_columns_key(), picked.clone()));
            }
            if picked.contains(&c) {
                ui.painter().rect_stroke(head.rect, 4.0, egui::Stroke::new(2.0, crate::theme::accent()), egui::StrokeKind::Inside);
            }
            mapped_badge(ui, &head, &ControlTarget::TriggerColumn(c));
            head.right_menu(|ui| {
                learn_items(ui, &ControlTarget::TriggerColumn(c));
                ui.separator();
                let mut keys = grid.number_keys;
                if toggle(ui, &mut keys, format!("Keys 1–{CLIP_PAGE_SIZE} play columns")).on_hover_text("Off: the number keys are free; map any key to a column with Learn above").changed() {
                    out.number_keys = Some(keys);
                }
                let these = if picked.contains(&c) && picked.len() > 1 { picked.clone() } else { vec![c] };
                let words = if these.len() > 1 { format!("Delete {} columns", these.len()) } else { format!("Delete column {}", c + 1) };
                if grid.cols > 1 && danger_button(ui, label(icon::TRASH, &words)).on_hover_text("Their clips on every layer go; the columns after move left (Undo brings them back)").clicked() {
                    out.delete_columns = Some(these);
                    ui.ctx().data_mut(|d| d.remove_temp::<Vec<usize>>(picked_columns_key()));
                    ui.close();
                }
            });
        }
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(LIVE_IN_SIGHT), in_sight));
    });
}

/// One layer's row of clip cells (`idx` = its index in `comp.layers`).
pub(crate) fn clip_cells(ui: &mut egui::Ui, grid: &Grid, cx: &mut CellCtx, layer: &mut LayerState, idx: usize, out: &mut RowOut) {
    for c in 0..grid.cols {
        let clip = layer.clips.get(c);
        let (rect, resp) = ui.allocate_exact_size(grid.cell, Sense::click());
        if ui.is_rect_visible(rect) {
            cx.clip_cells.push((rect, layer.id, c));
        }
        let active = clip.is_some_and(|k| !k.is_empty() && layer.active_clip == Some(k.id));
        // An effect tile needs a clip to go on; a source tile can fill an empty cell.
        let takes = |d: &crate::explorer::PaletteDrag| d.generator.is_some() || clip.is_some_and(|k| !k.is_empty());
        let chosen = cx.also_clips.contains(&(layer.id, c)) || (!cx.also_clips.is_empty() && grid.selected_clip == Some((layer.id, c)));
        let thumb_rect = egui::Rect::from_min_size(rect.min, egui::vec2(grid.cell.x, grid.cell.x / grid.aspect));
        let p = ui.painter();
        let empty = ui.visuals().extreme_bg_color;
        p.rect_filled(rect, 4.0, if active { crate::theme::tint(empty, 0.14) } else { empty });
        if chosen {
            p.rect_stroke(rect, 4.0, Stroke::new(2.0, accent()), StrokeKind::Inside);
        }
        match clip {
            Some(k) if !k.is_empty() => {
                let chosen = (!k.thumb.is_empty()).then(|| cx.thumbs.get(&k.thumb)).flatten();
                let tex = if chosen.is_some() { chosen } else { match &k.source {
                    SourceSpec::Image { path: Some(pth), .. } | SourceSpec::Movie { path: Some(pth), .. } => cx.thumbs.get(pth),
                    // Generators render through the engine's preview slots: a still each, animated while hovered.
                    SourceSpec::Generator(id) => {
                        let key = format!("clip:{}:{:x}", k.id, hash_values(&k.generator_values));
                        cx.preview_wants.push((key.clone(), phosphor_engine::PreviewItem::Clip(id.clone(), k.generator_values.clone()), resp.hovered()));
                        crate::app::preview_lookup(cx.preview_keys, cx.preview_textures, &key)
                    }
                    SourceSpec::Text(style) => {
                        let key = format!("text:{:x}", hash_text(style));
                        cx.thumbs.get_or_build(&cx.ctx, &key, || {
                            let img = crate::text::render(style, crate::thumbs::THUMB_W, grid.thumb_h).ok()?;
                            Some(egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img.into_raw()))
                        })
                    }
                    _ => None,
                } };
                match tex {
                    Some(t) => paint_texture(p, t, thumb_rect),
                    None => {
                        p.rect_filled(thumb_rect, 4.0, crate::theme::PICTURE_BG);
                        // Long names (imported clips) stay inside their own grid.cell; sound files get a note.
                        let label: String = if crate::media::is_sound_file(&k.source.label()) {
                            format!("{} {}", icon::MUSIC_NOTES, k.source.label().chars().take(13).collect::<String>())
                        } else {
                            k.source.label().chars().take(16).collect()
                        };
                        p.with_clip_rect(thumb_rect).text(thumb_rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(11.0), crate::theme::ON_PICTURE);
                    }
                }
                // Its file isn't there right now (the drive unplugged): said on the picture.
                if let SourceSpec::Image { path: Some(pth), .. } | SourceSpec::Movie { path: Some(pth), .. } = &k.source
                    && crate::ui::file_away(pth)
                {
                    crate::ui::away_mark(p, thumb_rect, crate::ui::plays_away(pth));
                }
                let mut name = if k.name.is_empty() { k.source.label() } else { k.name.clone() };
                if name.chars().count() > 14 {
                    name = format!("{}…", name.chars().take(13).collect::<String>());
                }
                // The name on a dark band (readable at any brightness, over any picture).
                let band = egui::Rect::from_min_max(egui::pos2(rect.left(), thumb_rect.bottom().min(rect.bottom() - 15.0)), rect.right_bottom());
                p.rect_filled(band, egui::CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 }, crate::theme::PICTURE_BG);
                p.text(egui::pos2(rect.left() + 6.0, rect.bottom() - 2.0), egui::Align2::LEFT_BOTTOM, name, egui::FontId::proportional(10.5), crate::theme::ON_PICTURE);
                let badge = match k.trigger {
                    TriggerMode::Normal => None,
                    TriggerMode::Toggle => Some("T"),
                    TriggerMode::Flash => Some("F"),
                    TriggerMode::Piano => Some("P"),
                    TriggerMode::Retrigger => Some("R"),
                };
                // S = keeps its own speed, loop and direction; wand = has its own effects.
                let own = if k.own.is_some() { "S" } else { "" };
                let fx = if !k.effects.is_empty() || k.own.as_ref().is_some_and(|o| o.with_effects) { format!(" {}", icon::MAGIC_WAND) } else { String::new() };
                let badge = format!("{}{own}{fx}", badge.unwrap_or("")).trim_start().to_string();
                if !badge.is_empty() {
                    p.text(egui::pos2(rect.right() - 4.0, rect.top() + 3.0), egui::Align2::RIGHT_TOP, badge, egui::FontId::monospace(11.0), accent());
                }
            }
            _ => {
                p.text(rect.center(), egui::Align2::CENTER_CENTER, "+", egui::FontId::proportional(18.0), ui.visuals().weak_text_color());
            }
        }
        let stroke = if grid.drag_at.is_some_and(|p| rect.contains(p)) {
            // Files from the Finder land here (and fill the row to the right).
            Stroke::new(2.5, crate::theme::MAPPED)
        } else if active {
            Stroke::new(2.5, accent())
        } else if resp.dnd_hover_payload::<MediaDrag>().is_some() || resp.dnd_hover_payload::<super::SourceDrag>().is_some() || resp.dnd_hover_payload::<crate::explorer::PaletteDrag>().is_some_and(|d| takes(&d)) {
            // Something carried over it lands here.
            Stroke::new(1.5, accent().gamma_multiply(0.7))
        } else if resp.hovered() {
            // Under the pointer: a quiet frame, never the accent (that's the playing clip's).
            Stroke::new(1.0, crate::theme::faint())
        } else {
            ui.visuals().widgets.noninteractive.bg_stroke
        };
        p.rect_stroke(rect, 4.0, stroke, StrokeKind::Inside);
        // Playing: a filled tag with the play mark in its top-left corner, so the live clip reads at a glance.
        if active {
            let tag = egui::Rect::from_min_size(rect.left_top() + egui::vec2(5.0, 3.0), egui::vec2(16.0, 14.0));
            p.rect_filled(tag, 3.0, accent());
            p.text(tag.center(), egui::Align2::CENTER_CENTER, icon::PLAY, egui::FontId::proportional(10.0), crate::theme::PICTURE_BG);
        }
        // What kind of clip it is: a stripe down its left edge in that kind's color.
        if let Some(h) = clip.and_then(|k| crate::theme::Hue::of_source(&k.source)) {
            let stripe = egui::Rect::from_min_max(rect.left_top() + egui::vec2(1.0, 4.0), egui::pos2(rect.left() + 4.0, rect.bottom() - 4.0));
            p.rect_filled(stripe, 1.5, h.color());
        }
        // A muted clip says so on its grid.cell.
        if clip.is_some_and(|k| k.muted) {
            let at = rect.right_top() + egui::vec2(-4.0, 4.0);
            p.text(at, egui::Align2::RIGHT_TOP, icon::SPEAKER_SIMPLE_X, egui::FontId::proportional(12.0), crate::theme::WARN);
        }
        if let Some(m) = crate::ui::drop_payload::<MediaDrag>(&resp) {
            out.set_cell = Some((idx, c, m.0));
        }
        if let Some(d) = crate::ui::drop_payload::<super::SourceDrag>(&resp) {
            out.set_source = Some((idx, c, (*d).clone()));
        }
        if let Some(d) = crate::ui::drop_payload::<crate::explorer::PaletteDrag>(&resp).filter(|d| takes(d)) {
            out.palette = Some((layer.id, c, *d));
        }
        // Flash / piano clips play from the moment the button goes down until it comes up.
        let momentary = clip.is_some_and(|k| !k.is_empty() && matches!(k.trigger, TriggerMode::Flash | TriggerMode::Piano));
        if momentary {
            if grid.pressed && resp.hovered() {
                out.triggers.push(Trigger::Clip { layer: layer.id, slot: c });
                out.picked = Some((layer.id, c));
                ui.ctx().data_mut(|d| d.insert_temp(grid.held_id, (layer.id, c)));
            }
        } else if resp.clicked() && grid.adding && clip.is_some_and(|k| !k.is_empty()) && grid.selected_clip.is_some_and(|s| s != (layer.id, c)) {
            // Shift / Cmd-click: one more clip to edit together (it doesn't play).
            match cx.also_clips.iter().position(|x| *x == (layer.id, c)) {
                Some(k) => {
                    cx.also_clips.remove(k);
                }
                None => cx.also_clips.push((layer.id, c)),
            }
        } else if resp.clicked() {
            cx.also_clips.clear();
            match clip {
                Some(k) if !k.is_empty() => {
                    out.triggers.push(Trigger::Clip { layer: layer.id, slot: c });
                    out.picked = Some((layer.id, c));
                }
                _ => out.use_current = Some((idx, c)),
            }
        }
        mapped_badge(ui, &resp, &ControlTarget::TriggerClip { layer: layer.id, slot: c });
        let filled = clip.is_some_and(|k| !k.is_empty());
        let is_movie = clip.is_some_and(|k| matches!(k.source, SourceSpec::Movie { path: Some(_), .. }));
        resp.right_menu(|ui| {
            if let Some(act) = clip_editor(ui, layer, c, filled, is_movie) {
                match act {
                    ClipAct::Trigger => out.triggers.push(Trigger::Clip { layer: layer.id, slot: c }),
                    ClipAct::MatchBeat => out.beat = Some((layer.id, c)),
                    ClipAct::StoreCurrent => out.use_current = Some((idx, c)),
                    ClipAct::Clear => out.clear = Some((idx, c)),
                    ClipAct::Thumbnail => out.thumb_req = Some((layer.id, c)),
                    ClipAct::Favorite => out.favorite = Some((layer.id, c)),
                }
                ui.close();
            }
        });
    }
}

/// Does what the cells asked: drops, plays, selection, row menus, releases.
pub(crate) fn apply_row_out(ui: &egui::Ui, st: &mut State, out: RowOut, now: f64) {
    if let Some(cols) = &out.delete_columns {
        st.comp.delete_columns(cols);
    }
    if let Some(on) = out.number_keys {
        st.comp.launch.number_keys = on;
    }
    if let Some(id) = out.stop {
        st.stop_clips(id, now);
    }
    if let Some((layer, c)) = out.favorite {
        apply_clip_act(st, layer, c, ClipAct::Favorite, now);
    }
    // A media bin item or a live input dropped on a cell: that cell's clip (the way any clips are placed).
    let dropped = out.set_cell
        .and_then(|(idx, c, m)| st.comp.media_bin.get(m).map(|item| (idx, c, item.name.clone(), crate::media::spec_for_path(&item.path))))
        .or(out.set_source.map(|(idx, c, d)| (idx, c, d.name, d.source)));
    if let Some((idx, c, name, source)) = dropped
        && let Some(id) = st.comp.layers.get(idx).map(|l| l.id)
    {
        st.comp.place_clips(id, c, vec![(name, source)]);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some((layer, c)) = out.beat {
            st.match_beat(crate::media::rhythm::MatchTarget::Clip(layer, c));
        }
        if let Some(layer) = out.beat_row {
            st.match_beat_all(layer);
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (out.beat, out.beat_row);
    if let Some((layer, c)) = out.picked {
        st.selected = Some(layer);
        st.selected_clip = Some((layer, c));
    }
    if let Some((layer, c, drag)) = out.palette {
        crate::explorer::drop_on_clip(ui.ctx(), st, drag, layer, c);
    }
    if let Some((idx, c)) = out.use_current
        && let Some(id) = st.comp.layers.get(idx).map(|l| l.id)
    {
        apply_clip_act(st, id, c, ClipAct::StoreCurrent, now);
    }
    match out.row_midi {
        Some((id, RowAct::Map(ch, note))) => {
            st.comp.map_clip_row(id, ch, note);
            st.notice = Some(format!("Clip row on MIDI channel {} from note {note}", ch + 1));
        }
        Some((id, RowAct::Random)) => st.set_control(&phosphor_engine::ControlTarget::LayerRandomClip(id), 1.0, now),
        Some((id, RowAct::Shift(by))) => st.comp.shift_clip_row(id, by),
        #[cfg(not(target_arch = "wasm32"))]
        Some((id, RowAct::ExportBank)) => {
            let name = st.comp.layer(id).map_or_else(|| "Clips".to_string(), |l| format!("{} clips", l.name));
            st.dialogs.save_file(crate::dialogs::Purpose::ExportBank(id), ("Clip bank", &["json"]), &format!("{name}.json"));
        }
        #[cfg(not(target_arch = "wasm32"))]
        Some((id, RowAct::ImportBank)) => st.dialogs.pick_file(crate::dialogs::Purpose::ImportBank(id), Some(("Clip bank", &["json"]))),
        // (The web build has no file dialogs.)
        #[allow(unreachable_patterns)]
        _ => {}
    }
    if let Some(id) = out.fill_row {
        st.quick_on(crate::app::Quick::Fill, Some(id), now);
    }
    if out.thumb_req.is_some() {
        st.clip_thumb_request = out.thumb_req;
    }
    if let Some((idx, c)) = out.clear
        && let Some(id) = st.comp.layers.get(idx).map(|l| l.id)
    {
        apply_clip_act(st, id, c, ClipAct::Clear, now);
    }
    for t in out.triggers {
        st.trigger(t, now);
    }
    for (layer, slot) in out.releases {
        st.release_clip(layer, slot, now);
    }
}

/// Bank letters: A–Z, then AA, AB…
fn bank_name(i: usize) -> String {
    let letter = |n: usize| char::from(b'A' + (n % 26) as u8);
    if i < 26 { letter(i).to_string() } else { format!("{}{}", letter(i / 26 - 1), letter(i % 26)) }
}

fn hash_values(values: &[f32]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for v in values {
        v.to_bits().hash(&mut h);
    }
    h.finish()
}

fn hash_text(style: &phosphor_engine::TextStyle) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    crate::app::stills::hash_debug(style, &mut h);
    h.finish()
}

#[cfg(test)]
mod tests {
    use phosphor_engine::{Composition, SourceSpec};

    /// Only the column whose clip is live on some layer is lit; nothing playing, nothing lit.
    #[test]
    fn only_the_playing_column_is_live() {
        let mut comp = Composition::default();
        let id = comp.add_layer().id;
        let gens = (0..4).map(|i| (format!("g{i}"), SourceSpec::Generator("plasma".into()))).collect();
        comp.place_clips(id, 0, gens);
        assert_eq!(super::live_columns(&comp, 4), vec![false; 4]);
        let l = comp.layer_mut(id).unwrap();
        l.active_clip = Some(l.clips[2].id);
        assert_eq!(super::live_columns(&comp, 4), vec![false, false, true, false]);
        assert_eq!(super::live_columns(&comp, 2), vec![false, false], "past the grid's columns: nothing to light");
    }
}
