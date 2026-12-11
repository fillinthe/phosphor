//! Your own keys for the menu commands (Edit › Keyboard Shortcuts…): only what differs from the menu table's
//! defaults is kept, by command name, so a new default reaches everyone who never changed that command.
//! The menus, the tooltips, the macOS menu bar and the shortcuts themselves all read `current`.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, RwLock};

use eframe::egui::{self, Key};

use super::{Action, Entry, MENUS, Shortcut, action_key};

/// Command name → its key (None = cleared), for the commands that differ from the defaults.
static CUSTOM: RwLock<BTreeMap<String, Shortcut>> = RwLock::new(BTreeMap::new());
/// Goes up with every change (the macOS menu bar is built again when it moves).
static CHANGES: AtomicU64 = AtomicU64::new(0);
/// A row is waiting for its new keys: every key press belongs to it.
static RECORDING: AtomicBool = AtomicBool::new(false);
static CAPTURED: Mutex<Option<(egui::Modifiers, Key)>> = Mutex::new(None);

/// Every command of the menus: (menu, command, its name, its default key).
pub fn commands() -> impl Iterator<Item = (&'static str, Action, &'static str, Shortcut)> {
    MENUS.iter().flat_map(|(group, entries)| {
        entries.iter().filter_map(move |e| match e {
            Entry::Item(a, label, sc) => Some((*group, *a, *label, *sc)),
            _ => None,
        })
    })
}

pub fn default_of(a: Action) -> Shortcut {
    commands().find(|(_, x, ..)| *x == a).and_then(|(.., sc)| sc)
}

/// The key a command has now.
pub fn current(a: Action) -> Shortcut {
    let custom = CUSTOM.read().unwrap_or_else(|e| e.into_inner());
    if !custom.is_empty()
        && let Some(sc) = custom.get(&action_key(a))
    {
        return *sc;
    }
    drop(custom);
    default_of(a)
}

/// Gives a command a key (None = no key). The default again takes it off the list of changes.
pub fn set(a: Action, sc: Shortcut) {
    let mut custom = CUSTOM.write().unwrap_or_else(|e| e.into_inner());
    if sc == default_of(a) {
        custom.remove(&action_key(a));
    } else {
        custom.insert(action_key(a), sc);
    }
    CHANGES.fetch_add(1, Ordering::Relaxed);
}

pub fn reset(a: Action) {
    set(a, default_of(a));
}

pub fn reset_all() {
    CUSTOM.write().unwrap_or_else(|e| e.into_inner()).clear();
    CHANGES.fetch_add(1, Ordering::Relaxed);
}

pub fn is_changed(a: Action) -> bool {
    CUSTOM.read().unwrap_or_else(|e| e.into_inner()).contains_key(&action_key(a))
}

pub fn any_changed() -> bool {
    !CUSTOM.read().unwrap_or_else(|e| e.into_inner()).is_empty()
}

pub fn changes() -> u64 {
    CHANGES.load(Ordering::Relaxed)
}

/// Commands whose keys stay as they are: Quit is the system's, the zoom keys are read by the window itself.
pub fn fixed(a: Action) -> bool {
    matches!(a, Action::Quit | Action::ZoomIn | Action::ZoomOut | Action::ZoomReset)
}

/// Keys that belong to the system or to text editing (with ⌘ / Ctrl held), so no command may take them.
pub fn system(shift: bool, key: Key) -> bool {
    let text = !shift && matches!(key, Key::C | Key::V | Key::X | Key::A);
    let mac = cfg!(target_os = "macos") && (matches!(key, Key::Q | Key::Tab | Key::Space) || (!shift && matches!(key, Key::H | Key::M | Key::W)));
    let other = !cfg!(target_os = "macos") && matches!(key, Key::Escape | Key::Tab);
    text || mac || other || matches!(key, Key::Escape | Key::Plus)
}

/// The other command that has this key now.
pub fn holder(sc: (bool, Key), except: Action) -> Option<Action> {
    commands().map(|(_, a, ..)| a).find(|a| *a != except && current(*a) == Some(sc))
}

/// A command's name as the menus show it: ("File", "Save").
pub fn name_of(a: Action) -> Option<(&'static str, &'static str)> {
    commands().find(|(_, x, ..)| *x == a).map(|(group, _, label, _)| (group, label))
}

fn write(sc: Shortcut) -> String {
    match sc {
        None => String::new(),
        Some((shift, key)) => format!("{}{}", if shift { "shift+" } else { "" }, key.name()),
    }
}

fn read(text: &str) -> Option<Shortcut> {
    if text.is_empty() {
        return Some(None);
    }
    let (shift, key) = match text.strip_prefix("shift+") {
        Some(k) => (true, k),
        None => (false, text),
    };
    Key::from_name(key).map(|k| Some((shift, k)))
}

/// The changed keys as one line for the settings file ({"Save":"shift+K","Blackout":""}).
pub fn to_setting() -> String {
    let custom = CUSTOM.read().unwrap_or_else(|e| e.into_inner());
    let map: BTreeMap<&str, String> = custom.iter().map(|(k, sc)| (k.as_str(), write(*sc))).collect();
    serde_json::to_string(&map).unwrap_or_default()
}

/// Reads `to_setting`'s line back. Commands this version doesn't have and keys it can't read are left out.
pub fn load(text: &str) {
    let map: BTreeMap<String, String> = serde_json::from_str(text).unwrap_or_default();
    let known: Vec<(String, Action)> = commands().map(|(_, a, ..)| (action_key(a), a)).collect();
    let mut custom = CUSTOM.write().unwrap_or_else(|e| e.into_inner());
    custom.clear();
    for (name, keys) in map {
        let Some((_, a)) = known.iter().find(|(k, _)| *k == name) else { continue };
        if let Some(sc) = read(&keys)
            && !fixed(*a)
            && sc != default_of(*a)
        {
            custom.insert(name, sc);
        }
    }
    CHANGES.fetch_add(1, Ordering::Relaxed);
}

pub fn recording() -> bool {
    RECORDING.load(Ordering::Relaxed)
}

pub fn set_recording(on: bool) {
    if RECORDING.swap(on, Ordering::Relaxed) != on {
        *CAPTURED.lock().unwrap_or_else(|e| e.into_inner()) = None;
        CHANGES.fetch_add(1, Ordering::Relaxed);
    }
}

/// While a row waits for its keys, key presses are taken out of the window's input before anything reads them
/// (clip keys, mapped keys, text fields), and the first one is kept for the row.
pub fn capture(raw: &mut egui::RawInput) {
    if !recording() {
        return;
    }
    let mut got = None;
    let command = egui::Modifiers::COMMAND;
    raw.events.retain(|e| match e {
        egui::Event::Key { key, pressed, repeat, modifiers, .. } => {
            if *pressed && !*repeat && got.is_none() {
                got = Some((*modifiers, *key));
            }
            false
        }
        // (The system turns these three into events of their own.)
        egui::Event::Copy => {
            got.get_or_insert((command, Key::C));
            false
        }
        egui::Event::Cut => {
            got.get_or_insert((command, Key::X));
            false
        }
        egui::Event::Paste(_) => {
            got.get_or_insert((command, Key::V));
            false
        }
        egui::Event::Text(_) => false,
        _ => true,
    });
    if got.is_some() {
        *CAPTURED.lock().unwrap_or_else(|e| e.into_inner()) = got;
    }
}

/// The key press `capture` kept, once.
pub fn take_captured() -> Option<(egui::Modifiers, Key)> {
    CAPTURED.lock().unwrap_or_else(|e| e.into_inner()).take()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (One test: the keys are one list for the whole program.)
    #[test]
    fn your_keys_are_kept_apart_from_the_defaults() {
        reset_all();
        assert_eq!(current(Action::Save), Some((false, Key::S)));
        assert_eq!(to_setting(), "{}");
        // A new key: shown, found, and written down.
        set(Action::Save, Some((true, Key::K)));
        assert_eq!(current(Action::Save), Some((true, Key::K)));
        assert!(is_changed(Action::Save));
        assert_eq!(super::super::shortcut_of(Action::Save), super::super::shortcut_text(Some((true, Key::K))));
        assert_eq!(holder((true, Key::K), Action::Blackout), Some(Action::Save));
        assert_eq!(holder((true, Key::K), Action::Save), None);
        assert_eq!(holder((false, Key::S), Action::Blackout), None, "the old key is free");
        // Cleared: no key at all.
        set(Action::Blackout, None);
        assert_eq!(current(Action::Blackout), None);
        let line = to_setting();
        assert_eq!(line, r#"{"Blackout":"","Save":"shift+K"}"#);
        // Read back, with a command that's gone, a key nobody knows and a fixed command left out.
        reset_all();
        load(r#"{"Blackout":"","Save":"shift+K","Gone":"F5","Undo":"NoSuchKey","Quit":"F9"}"#);
        assert_eq!(to_setting(), line);
        assert_eq!(current(Action::Quit), Some((false, Key::Q)));
        // The default again is no change.
        set(Action::Save, Some((false, Key::S)));
        reset(Action::Blackout);
        assert!(!any_changed());
        assert_eq!(current(Action::Blackout), Some((false, Key::B)));
    }

    #[test]
    fn no_default_is_a_system_key() {
        for (_, a, label, sc) in commands() {
            if let Some((shift, key)) = sc
                && !fixed(a)
            {
                assert!(!system(shift, key), "{label}");
            }
        }
        assert!(system(false, Key::C) && system(false, Key::V) && system(false, Key::Escape));
        assert!(!system(true, Key::C));
    }

    /// Two commands with one default key would make "Use it here instead" lie about who has it.
    #[test]
    fn default_keys_are_each_one_command() {
        let keys: Vec<(bool, Key)> = commands().filter_map(|(.., sc)| sc).collect();
        for (i, k) in keys.iter().enumerate() {
            assert!(!keys[..i].contains(k), "{k:?} twice");
        }
    }
}
