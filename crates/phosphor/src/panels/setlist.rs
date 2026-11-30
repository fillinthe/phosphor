//! Set list panel: the show as songs, for bands. Each song is a look saved from what's showing (a cue group); Next
//! song steps through tonight's order from a button, a footswitch, a pad or a key. The same songs show in the Cues
//! panel as groups: this panel is the simple way in, and changes nothing about how cues work.

use phosphor_engine::AppControl;

use super::*;

/// What a row or its menu asked for (applied after the list is drawn).
enum SongAct {
    Go(usize),
    Part(usize),
    Rename(usize, String),
    Move(usize, usize),
    Remove(usize),
}

pub(crate) fn set_list(ui: &mut egui::Ui, st: &mut State) {
    let now = ui.ctx().input(|i| i.time);
    let songs = st.comp.cues.songs();
    let playing = st.current_song();
    let next = st.comp.cues.song_after(st.cue_run.current);
    ui.horizontal_wrapped(|ui| {
        let title = match next.and_then(|n| songs.get(n)) {
            Some(song) => format!("{} NEXT: {}", icon::SKIP_FORWARD, crate::ui::short_name(&song.name, 24)),
            None => format!("{} NEXT SONG", icon::SKIP_FORWARD),
        };
        let go = big_action_button(ui, Act::Go, title).on_hover_text("The next song in the list · right-click to map a footswitch, pad, key or OSC");
        map_menu(ui, &go, ControlTarget::App(AppControl::SongNext));
        if go.clicked() {
            st.song_next(now);
        }
        let back = crate::ui::command(ui, label(icon::SKIP_BACK, "Back")).on_hover_text("The start of this song, then the song before · right-click to map");
        map_menu(ui, &back, ControlTarget::App(AppControl::SongBack));
        if back.clicked() {
            st.song_back(now);
        }
        let part = crate::ui::command(ui, label(icon::PLAY, "Next part")).on_hover_text("The next look inside the song (the cue list's GO) · right-click to map");
        map_menu(ui, &part, ControlTarget::App(AppControl::CueGo));
        if part.clicked() {
            st.cue_next(now);
        }
        ui.separator();
        crate::ui::field_menu(ui, label(icon::PLUS, "Song"), |ui| {
            help(ui, "Saves what's showing now (every layer's clip, effects and levels) as a new song at the end of the list.");
            if let Some(name) = crate::ui::new_name_menu(ui, "new_song", "Song name", "Add") {
                st.add_song(&name);
                ui.close();
            }
        });
    });
    if songs.is_empty() {
        help(ui, "A set list plays your show song by song. Set up the look for a song (clips, effects, levels), then + Song. Next song goes through them in order; map it to a footswitch or a pad by right-clicking it.");
        return;
    }
    ui.separator();
    let picked_id = ui.id().with("set_list_picked");
    let mut picked: Option<usize> = ui.data(|d| d.get_temp(picked_id)).filter(|p| *p < songs.len());
    let mut acts: Vec<SongAct> = Vec::new();
    scrolled(ui, "set_list_scroll", |ui| {
        for (i, song) in songs.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.monospace(format!("{:>2}", i + 1));
                let row = crate::ui::pick_item(ui, picked == Some(i), RichText::new(&song.name).strong().size(16.0))
                    .on_hover_text("Click to pick it; double-click (or Go) to play it; right-click for more");
                if row.clicked() {
                    picked = Some(i);
                }
                if row.double_clicked() {
                    acts.push(SongAct::Go(i));
                }
                row.right_field_menu(|ui| song_menu(ui, i, songs.len(), &mut acts));
                if playing == Some(i) {
                    crate::ui::state_badge(ui, "NOW", accent());
                } else if next == Some(i) {
                    crate::ui::hint(ui, "next");
                }
                if song.cues > 1 {
                    crate::ui::hint(ui, format!("{} parts", song.cues));
                }
                if picked == Some(i) {
                    if action_button(ui, Act::Go, format!("{} Go", icon::PLAY)).on_hover_text("Play this song now").clicked() {
                        acts.push(SongAct::Go(i));
                    }
                    if i > 0 && crate::ui::small_command(ui, icon::ARROW_UP).on_hover_text("Earlier in the list").clicked() {
                        acts.push(SongAct::Move(i, i - 1));
                    }
                    if i + 1 < songs.len() && crate::ui::small_command(ui, icon::ARROW_DOWN).on_hover_text("Later in the list").clicked() {
                        acts.push(SongAct::Move(i, i + 1));
                    }
                }
            });
            // The song playing shows its parts: which one is on, and a click goes to another.
            if playing == Some(i) && song.cues > 1 {
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(28.0);
                    for at in song.first..song.first + song.cues {
                        let Some(cue) = st.comp.cues.cues.get(at) else { continue };
                        let on = st.cue_run.current == Some(at);
                        let text = if on { format!("{} {}", icon::PLAY, cue.name) } else { cue.name.clone() };
                        if crate::ui::small_command(ui, text).on_hover_text("Go to this part").clicked() && !on {
                            st.go_cue(at, now);
                        }
                    }
                });
            }
        }
    });
    for act in acts {
        match act {
            SongAct::Go(i) => st.go_song(i, now),
            SongAct::Part(i) => st.add_song_part(i),
            SongAct::Rename(i, name) => st.comp.cues.rename_song(i, &name),
            SongAct::Move(from, to) => {
                st.edit_set_list(|l| {
                    l.move_song(from, to);
                });
                picked = Some(to);
            }
            SongAct::Remove(i) => {
                st.edit_set_list(|l| l.remove_song(i));
                picked = None;
            }
        }
    }
    ui.data_mut(|d| match picked {
        Some(p) => {
            d.insert_temp(picked_id, p);
        }
        None => d.remove::<usize>(picked_id),
    });
}

/// A song's right-click menu.
fn song_menu(ui: &mut egui::Ui, i: usize, songs: usize, acts: &mut Vec<SongAct>) {
    if crate::ui::menu_item(ui, true, label(icon::PLAY, "Go"), "").clicked() {
        acts.push(SongAct::Go(i));
        ui.close();
    }
    if crate::ui::menu_item(ui, true, label(icon::PLUS, "Add a part from what's showing"), "").on_hover_text("Another look inside this song (a verse, a chorus): Next part steps through them").clicked() {
        acts.push(SongAct::Part(i));
        ui.close();
    }
    ui.separator();
    if let Some(name) = crate::ui::new_name_menu(ui, ("rename_song", i), "Another name", "Rename") {
        acts.push(SongAct::Rename(i, name));
        ui.close();
    }
    ui.separator();
    if crate::ui::menu_item(ui, i > 0, label(icon::ARROW_UP, "Earlier in the list"), "").clicked() {
        acts.push(SongAct::Move(i, i - 1));
        ui.close();
    }
    if crate::ui::menu_item(ui, i + 1 < songs, label(icon::ARROW_DOWN, "Later in the list"), "").clicked() {
        acts.push(SongAct::Move(i, i + 1));
        ui.close();
    }
    ui.separator();
    if crate::ui::danger_button(ui, label(icon::TRASH, "Remove the song")).on_hover_text("Takes the song and its parts out of the list (Undo brings it back)").clicked() {
        acts.push(SongAct::Remove(i));
        ui.close();
    }
}
