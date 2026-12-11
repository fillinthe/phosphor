//! The Keyboard Shortcuts window (Edit › Keyboard Shortcuts…): every menu command with its key. Click a key and
//! press the new one; a key another command has is refused with that command's name and an offer to move it here;
//! Clear, Reset and Reset all. The keys themselves live in `menu::keys` (only what differs from the defaults is kept).
//! Keys mapped to controls in Map mode are another list (MIDI / OSC panel).

use eframe::egui::{self, Key};
use egui_phosphor::regular as icon;

use super::PhosphorApp;
use crate::menu::{Action, keys, shortcut_text};

#[derive(Default)]
pub(crate) struct KeysWindow {
    pub open: bool,
    /// The row waiting for its keys.
    recording: Option<Action>,
    /// A key that was refused because another command has it: (the row, the key, the other command).
    taken: Option<(Action, (bool, Key), Action)>,
    /// Why the last press wasn't taken.
    note: String,
}

/// "File › Save", in the app's language.
fn full_name(a: Action) -> String {
    keys::name_of(a).map(|(group, label)| format!("{} › {}", crate::i18n::tr(group), crate::i18n::tr(label))).unwrap_or_default()
}

impl KeysWindow {
    fn stop(&mut self) {
        self.recording = None;
        keys::set_recording(false);
    }

    /// What a key press means for the row that's waiting.
    fn pressed(&mut self, row: Action, mods: egui::Modifiers, key: Key) {
        if key == Key::Escape {
            self.stop();
            return;
        }
        let sc = (mods.shift, key);
        let text = shortcut_text(Some(sc));
        log::info!("keys: {row:?} was given {mods:?} {key:?}");
        if !mods.command || mods.alt {
            self.note = format!("Hold {} (and Shift if you like) with the key.", crate::menu::command_key());
        } else if keys::system(mods.shift, key) {
            self.note = format!("{text} belongs to the system or to text fields. Pick another.");
        } else if let Some(other) = keys::holder(sc, row) {
            if keys::fixed(other) {
                self.note = format!("{text} stays with {}. Pick another.", full_name(other));
            } else {
                self.taken = Some((row, sc, other));
                self.stop();
            }
        } else {
            keys::set(row, Some(sc));
            self.stop();
        }
    }
}

impl PhosphorApp {
    pub(crate) fn shortcut_keys_window(&mut self, ctx: &egui::Context) {
        let w = &mut self.keys_window;
        if !w.open {
            return;
        }
        if let (Some(row), Some((mods, key))) = (w.recording, keys::take_captured()) {
            w.note.clear();
            w.pressed(row, mods, key);
        }
        let mut open = true;
        crate::ui::dialog(ctx, format!("{} Keyboard Shortcuts", icon::KEYBOARD)).open(&mut open).default_width(460.0).default_height(560.0).resizable(true).collapsible(false).show(ctx, |ui| {
            let query = crate::ui::toolbar(ui, |ui| {
                let (query, _) = crate::ui::search_field(ui, "shortcut_keys", "Search commands", 220.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::command_if(ui, keys::any_changed(), "Reset all").on_hover_text("Every command gets its own key back").clicked() {
                        keys::reset_all();
                        w.taken = None;
                        w.stop();
                    }
                });
                query.to_lowercase()
            });
            crate::ui::help(ui, &format!("Click a command's key, then press the new one with {} held (Shift too if you like). Escape cancels. Keys for sliders and buttons are mapped in Map mode instead.", crate::menu::command_key()));
            if let Some((row, sc, other)) = w.taken {
                crate::ui::toolbar(ui, |ui| {
                    ui.label(format!("{} is used by {}.", shortcut_text(Some(sc)), full_name(other)));
                    if crate::ui::command(ui, "Use it here instead").on_hover_text(format!("{} gets it; {} is left without a key", full_name(row), full_name(other))).clicked() {
                        log::info!("keys: {row:?} takes {sc:?} from {other:?}");
                        keys::set(other, None);
                        keys::set(row, Some(sc));
                        w.taken = None;
                    }
                    if crate::ui::command(ui, "Cancel").clicked() {
                        w.taken = None;
                    }
                });
            }
            if !w.note.is_empty() {
                crate::ui::hint(ui, w.note.as_str());
            }
            ui.separator();
            crate::ui::column_scroll(ui).max_height(460.0).show(ui, |ui| {
                let mut group_shown = "";
                for (group, a, label, _) in keys::commands() {
                    let name = crate::i18n::tr(label);
                    if !query.is_empty() && !name.to_lowercase().contains(&query) && !crate::i18n::tr(group).to_lowercase().contains(&query) {
                        continue;
                    }
                    if group != group_shown {
                        crate::ui::heading(ui, group);
                        group_shown = group;
                    }
                    let now = keys::current(a);
                    crate::ui::toolbar(ui, |ui| {
                        ui.label(name);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if keys::fixed(a) {
                                crate::ui::hint(ui, shortcut_text(now)).on_hover_text("This key can't be changed");
                                return;
                            }
                            if crate::ui::small_command_if(ui, keys::is_changed(a), icon::ARROW_COUNTER_CLOCKWISE).on_hover_text(format!("Reset: {}", match keys::default_of(a) {
                                Some(sc) => shortcut_text(Some(sc)),
                                None => crate::i18n::tr("no key"),
                            })).clicked() {
                                // (Its own key may have gone to another command meanwhile: that one gives it back.)
                                if let Some(sc) = keys::default_of(a)
                                    && let Some(other) = keys::holder(sc, a)
                                {
                                    keys::set(other, None);
                                }
                                keys::reset(a);
                            }
                            if crate::ui::small_command_if(ui, now.is_some(), icon::X).on_hover_text("Clear: no key for this command").clicked() {
                                keys::set(a, None);
                            }
                            let waiting = w.recording == Some(a);
                            let text = if waiting { crate::i18n::tr("Press the keys…") } else if now.is_some() { shortcut_text(now) } else { crate::i18n::tr("None") };
                            if crate::ui::pick_item(ui, waiting, text).on_hover_text("Click, then press the new key").clicked() {
                                w.taken = None;
                                w.note.clear();
                                if waiting {
                                    w.stop();
                                } else {
                                    log::info!("keys: waiting for {a:?}");
                                    w.recording = Some(a);
                                    keys::set_recording(true);
                                }
                            }
                        });
                    });
                }
            });
        });
        if !open {
            w.open = false;
            w.taken = None;
            w.note.clear();
            w.stop();
        }
    }
}
