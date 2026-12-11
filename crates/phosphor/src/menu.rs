//! The menu bar: one list of actions, shown as File / Edit / View / Output / Help inside the
//! window (every platform) and in the macOS system menu bar, with the same shortcuts.

use eframe::egui;
use egui::Key;

pub mod keys;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    NewProject,
    Open,
    Save,
    SaveAs,
    Account,
    SaveToAccount,
    OpenFromAccount,
    Import,
    ImportResolume,
    FindMissing,
    WatchFolder,
    Snapshot,
    /// One file with the project and everything it uses, to carry the show to another computer.
    SavePacked,
    ExportShow,
    Quit,
    Undo,
    Redo,
    AddLayer,
    DuplicateLayer,
    DeleteLayer,
    Group,
    Ungroup,
    Palette,
    MapMode,
    ResetLayout,
    AddMonitor,
    Gather,
    /// A panel of your own (buttons and sliders you wire up).
    NewPanel,
    /// Every panel in this area: show, close, bring back.
    PanelBrowser,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ToggleOutput,
    /// Every output fades to black (and back on the next press): the panic button, always reachable.
    Blackout,
    Identify,
    Syphon,
    WebControl,
    MuteAll,
    Ndi,
    /// Help › User Manual: the manual on the website, in the app's language.
    Manual,
    Notes,
    Roadmap,
    Website,
    /// View ▸ Panels (index into `Tab::ALL`).
    Panel(usize),
    /// View ▸ Layouts (index into the layout list).
    Layout(usize),
    /// View ▸ Layouts ▸ Delete (index into the saved layouts).
    DeleteLayout(usize),
    /// File ▸ Open Recent (index into the recent projects) and its Clear Menu.
    Recent(usize),
    ClearRecent,
    /// One of the three areas (Show, Outputs, Control).
    Area(usize),
    SaveLayout,
    /// Lock / unlock the controls (player mode).
    Lock,
    Donate,
    ReportBug,
    CheckUpdates,
    /// Quick menu: one-click visuals.
    Quick(crate::app::Quick),
    /// Reveals the folder Phosphor scans for your own ISF shaders.
    ShaderFolder,
    LutFolder,
    /// Save the project by itself every few minutes (when it has a file and changed).
    Autosave,
    /// Shows the project's backups folder.
    ShowBackups,
    /// Panels stay where they are (no dragging, closing or splitting off).
    LockPanels,
    /// Bring another project's layers, media, cues and mappings into this one.
    MergeProject,
    /// Pick a ready-made starting point.
    NewFromTemplate,
    /// Every saved project in one window.
    Projects,
    /// Change the keys of the menu commands.
    ShortcutKeys,
}

/// A menu action's name for mapping (`ControlTarget::Menu`): stable across runs ("AddLayer", "Quick(Surprise)").
pub fn action_key(a: Action) -> String {
    format!("{a:?}")
}

/// Every menu item that can be mapped: (action, "File › Save").
pub fn mappable() -> Vec<(Action, String)> {
    MENUS
        .iter()
        .flat_map(|(group, entries)| entries.iter().filter_map(move |e| match e {
            Entry::Item(a, label, _) if *a != Action::Quit => Some((*a, format!("{group} › {label}"))),
            _ => None,
        }))
        .collect()
}

/// The menu action a mapped name stands for.
pub fn action_for(key: &str) -> Option<Action> {
    mappable().into_iter().map(|(a, _)| a).find(|a| action_key(*a) == key)
}

/// (shift, key) with ⌘ (Ctrl on Windows/Linux).
pub type Shortcut = Option<(bool, Key)>;

pub enum Entry {
    Item(Action, &'static str, Shortcut),
    Sep,
    /// Filled in at runtime (recent files, panels, layouts, screens).
    Dynamic(&'static str),
}

use Action as A;
use crate::app::Quick as Q;
use Entry::{Dynamic as D, Item as I, Sep as S};

pub const MENUS: &[(&str, &[Entry])] = &[
    (
        "File",
        &[
            I(A::NewProject, "New Project", Some((false, Key::N))),
            I(A::NewFromTemplate, "New from Template…", None),
            I(A::Open, "Open Project…", Some((false, Key::O))),
            I(A::Projects, "Projects…", Some((true, Key::O))),
            D("Open Recent"),
            I(A::MergeProject, "Merge Project…", None),
            S,
            I(A::Save, "Save", Some((false, Key::S))),
            #[cfg(not(target_arch = "wasm32"))]
            I(A::SaveAs, "Save As…", Some((true, Key::S))),
            // (The browser's Save goes to the account; this puts a file on the computer.)
            #[cfg(target_arch = "wasm32")]
            I(A::SaveAs, "Download a Copy", Some((true, Key::S))),
            I(A::Autosave, "Autosave On / Off", None),
            I(A::ShowBackups, "Show Backups", None),
            I(A::Account, "Account & Sign In…", None),
            #[cfg(not(target_arch = "wasm32"))]
            I(A::SaveToAccount, "Save to Account", None),
            I(A::OpenFromAccount, "Open from Account…", None),
            S,
            I(A::Import, "Import Media…", Some((false, Key::I))),
            I(A::ImportResolume, "Import Resolume / VDMX / MadMapper / Trace…", None),
            I(A::FindMissing, "Find Missing Media…", None),
            I(A::WatchFolder, "Watch Folder…", None),
            S,
            I(A::Snapshot, "Save Snapshot (PNG)…", None),
            I(A::SavePacked, "Save Packed Show…", None),
            I(A::ExportShow, "Export Show…", Some((true, Key::E))),
            S,
            I(A::Quit, "Quit Phosphor VJ", Some((false, Key::Q))),
        ],
    ),
    (
        "Edit",
        &[
            I(A::Undo, "Undo", Some((false, Key::Z))),
            I(A::Redo, "Redo", Some((true, Key::Z))),
            S,
            I(A::AddLayer, "Add Layer", Some((true, Key::N))),
            I(A::DuplicateLayer, "Duplicate Layer", Some((false, Key::D))),
            I(A::DeleteLayer, "Delete Layer", Some((false, Key::Backspace))),
            I(A::Group, "Group with the Layer Below", Some((false, Key::G))),
            I(A::Ungroup, "Ungroup", Some((true, Key::G))),
            S,
            I(A::Palette, "Command Palette…", Some((false, Key::K))),
            I(A::MapMode, "Map Mode (MIDI / OSC / Keys)", Some((true, Key::M))),
            I(A::ShortcutKeys, "Keyboard Shortcuts…", None),
        ],
    ),
    (
        "Quick",
        &[
            I(A::Quick(Q::Surprise), Q::Surprise.label(), Some((false, Key::R))),
            I(A::Quick(Q::SurpriseLayer), Q::SurpriseLayer.label(), Some((true, Key::R))),
            I(A::Quick(Q::Shuffle), Q::Shuffle.label(), Some((false, Key::J))),
            I(A::Quick(Q::React), Q::React.label(), Some((true, Key::J))),
            S,
            I(A::Quick(Q::Fill), Q::Fill.label(), None),
            I(A::Quick(Q::InstantSet), Q::InstantSet.label(), None),
        ],
    ),
    (
        "View",
        &[
            I(A::Area(0), "Show", Some((false, Key::Num1))),
            I(A::Area(1), "Outputs & Inputs", Some((false, Key::Num2))),
            I(A::Area(2), "Control", Some((false, Key::Num3))),
            I(A::Area(3), "Designer", Some((false, Key::Num4))),
            S,
            D("Panels"),
            I(A::PanelBrowser, "Panel Browser…", Some((true, Key::P))),
            I(A::NewPanel, "New Panel (your own controls)", None),
            D("Layouts"),
            I(A::SaveLayout, "Save Current Layout…", None),
            I(A::ResetLayout, "Reset Layout", None),
            I(A::LockPanels, "Lock Panels On / Off", None),
            I(A::AddMonitor, "New Preview Window", None),
            I(A::Gather, "Gather Floating Windows", None),
            S,
            I(A::Lock, "Lock Controls… / Unlock", Some((true, Key::L))),
            S,
            I(A::ZoomIn, "Zoom In", Some((false, Key::Equals))),
            I(A::ZoomOut, "Zoom Out", Some((false, Key::Minus))),
            I(A::ZoomReset, "Actual Size", Some((false, Key::Num0))),
        ],
    ),
    (
        "Output",
        &[
            I(A::Blackout, "Blackout On / Off", Some((false, Key::B))),
            I(A::ToggleOutput, "Show / Hide Output Windows", Some((false, Key::Enter))),
            D("Send Output To"),
            I(A::Identify, "Identify Outputs", None),
            S,
            I(A::Syphon, if cfg!(windows) { "Spout On / Off" } else { "Syphon On / Off" }, None),
            I(A::Ndi, "NDI On / Off", None),
            S,
            I(A::MuteAll, "Mute All Sound On / Off", None),
            I(A::WebControl, "Web Control On / Off (Take Over)", None),
        ],
    ),
    (
        "Help",
        &[
            I(A::Manual, "User Manual", None),
            S,
            I(A::Notes, "What's New", None),
            I(A::Roadmap, "Roadmap", None),
            I(A::Website, "phosphorfx.com", None),
            I(A::ShaderFolder, "Open ISF Shader Folder", None),
            I(A::LutFolder, "Open LUT Folder (color grades)", None),
            I(A::Donate, "Donate to Phosphor…", None),
            S,
            I(A::ReportBug, "Report a Bug…", None),
            I(A::CheckUpdates, "Check for Updates…", None),
        ],
    ),
];

/// "⌘S" / "Shift ⌘S" (⇧ has no glyph in the UI font; or "Ctrl+S" off the Mac).
pub fn shortcut_text(s: Shortcut) -> String {
    let Some((shift, key)) = s else { return String::new() };
    let key = match key {
        Key::Equals => "+".to_string(),
        Key::Enter => "Return".to_string(),
        Key::Backspace => "Backspace".to_string(),
        k => k.symbol_or_name().to_string(),
    };
    if cfg!(target_os = "macos") {
        format!("{}⌘{key}", if shift { "Shift " } else { "" })
    } else {
        format!("Ctrl+{}{key}", if shift { "Shift+" } else { "" })
    }
}

/// The shortcut of a menu action as words ("⌘B", "Ctrl+B"), or "" when it has none: the key it has now
/// (`keys::current`: yours if you changed it).
pub fn shortcut_of(a: Action) -> String {
    shortcut_text(keys::current(a))
}

/// The key held for shortcuts, as words: "⌘" on the Mac, "Ctrl" elsewhere ("Pinch or ⌘-scroll to zoom").
pub fn command_key() -> &'static str {
    if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" }
}

/// A key with the command key, as words: "⌘L" on the Mac, "Ctrl+L" elsewhere (for keys a canvas reads itself).
pub fn with_command(key: &str) -> String {
    if cfg!(target_os = "macos") { format!("⌘{key}") } else { format!("Ctrl+{key}") }
}

/// Shortcuts typed into the window (the macOS menu bar handles its own and swallows the keys).
pub fn pressed(ctx: &egui::Context) -> Vec<Action> {
    let typing = ctx.memory(|m| m.focused().is_some());
    // The Control Surface designer has its own Cmd+D (duplicate the selected widget).
    let designer = crate::panels::designer_owns_keys(ctx);
    let mut out = Vec::new();
    // (A row of the Keyboard Shortcuts window is waiting for its keys.)
    if keys::recording() {
        return out;
    }
    // Shift variants first, so ⇧⌘S isn't also read as ⌘S.
    for shift in [true, false] {
        for (_, entries) in MENUS {
            for e in entries.iter() {
                let I(action, _, _) = e else { continue };
                let Some((s, key)) = keys::current(*action) else { continue };
                let (s, key) = (&s, &key);
                // Zoom keys are egui's own; text fields keep their own undo, Cmd+Backspace (delete to the line's start)
                // and Cmd+arrows, whichever command has those keys now; the designer keeps its Cmd+D.
                let text_key = matches!(key, Key::Z | Key::Backspace | Key::Delete | Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown | Key::Home | Key::End);
                if *s != shift || matches!(action, A::ZoomIn | A::ZoomOut | A::ZoomReset) || (typing && text_key) || (designer && !shift && *key == Key::D) {
                    continue;
                }
                let mods = if shift { egui::Modifiers::COMMAND | egui::Modifiers::SHIFT } else { egui::Modifiers::COMMAND };
                if ctx.input_mut(|i| i.consume_shortcut(&egui::KeyboardShortcut::new(mods, *key))) {
                    out.push(*action);
                }
            }
        }
    }
    out
}

#[cfg(target_os = "macos")]
pub mod native {
    //! The same menus in the macOS menu bar.
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

    use eframe::egui;

    use super::{Action, Entry, MENUS};

    /// (No Backspace and no arrows: the menu bar would take Cmd+Backspace and Cmd+arrows from every text field.
    /// Those shortcuts are read from the window instead, `pressed`.)
    fn code(key: egui::Key) -> Option<Code> {
        use eframe::egui::Key as K;
        Some(match key {
            K::A => Code::KeyA,
            K::B => Code::KeyB,
            K::C => Code::KeyC,
            K::D => Code::KeyD,
            K::E => Code::KeyE,
            K::F => Code::KeyF,
            K::G => Code::KeyG,
            K::H => Code::KeyH,
            K::I => Code::KeyI,
            K::J => Code::KeyJ,
            K::K => Code::KeyK,
            K::L => Code::KeyL,
            K::M => Code::KeyM,
            K::N => Code::KeyN,
            K::O => Code::KeyO,
            K::P => Code::KeyP,
            K::Q => Code::KeyQ,
            K::R => Code::KeyR,
            K::S => Code::KeyS,
            K::T => Code::KeyT,
            K::U => Code::KeyU,
            K::V => Code::KeyV,
            K::W => Code::KeyW,
            K::X => Code::KeyX,
            K::Y => Code::KeyY,
            K::Z => Code::KeyZ,
            K::Num0 => Code::Digit0,
            K::Num1 => Code::Digit1,
            K::Num2 => Code::Digit2,
            K::Num3 => Code::Digit3,
            K::Num4 => Code::Digit4,
            K::Num5 => Code::Digit5,
            K::Num6 => Code::Digit6,
            K::Num7 => Code::Digit7,
            K::Num8 => Code::Digit8,
            K::Num9 => Code::Digit9,
            K::F1 => Code::F1,
            K::F2 => Code::F2,
            K::F3 => Code::F3,
            K::F4 => Code::F4,
            K::F5 => Code::F5,
            K::F6 => Code::F6,
            K::F7 => Code::F7,
            K::F8 => Code::F8,
            K::F9 => Code::F9,
            K::F10 => Code::F10,
            K::F11 => Code::F11,
            K::F12 => Code::F12,
            K::Equals => Code::Equal,
            K::Minus => Code::Minus,
            K::Comma => Code::Comma,
            K::Period => Code::Period,
            K::Slash => Code::Slash,
            K::Enter => Code::Enter,
            _ => return None,
        })
    }

    fn id(a: Action) -> String {
        format!("{a:?}")
    }

    /// Builds and installs the menu bar. Keep the returned menu alive.
    /// `saved` = the layouts that can be deleted; `recent` = the recent projects' file names, newest first.
    pub fn install(panels: &[String], layouts: &[&str], saved: &[&str], recent: &[String]) -> Option<(Menu, Vec<Action>)> {
        let menu = Menu::new();
        let mut actions: Vec<Action> = Vec::new();
        let item = |a: Action, label: &str, sc: super::Shortcut, actions: &mut Vec<Action>| {
            actions.push(a);
            // Your keys (none while a row of the Keyboard Shortcuts window waits for its own: the menu bar would
            // take the press before the window saw it).
            let sc = if a == Action::Quit { sc } else if super::keys::recording() { None } else { super::keys::current(a).or(sc.filter(|_| super::keys::name_of(a).is_none())) };
            let accel = sc.and_then(|(shift, k)| {
                let mods = if shift { Modifiers::META | Modifiers::SHIFT } else { Modifiers::META };
                code(k).map(|c| Accelerator::new(mods, c))
            });
            MenuItem::with_id(id(a), crate::i18n::tr(label), true, accel)
        };

        let app = Submenu::new("Phosphor", true);
        let about = muda::AboutMetadata { name: Some("Phosphor VJ".into()), version: Some(env!("CARGO_PKG_VERSION").into()), website: Some("https://phosphorfx.com".into()), ..Default::default() };
        app.append_items(&[
            &PredefinedMenuItem::about(Some(&crate::i18n::tr("About Phosphor VJ")), Some(about)),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::services(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            // Our own Quit (not the stock one) so the project is saved and the crash watchdog
            // knows it was on purpose.
            &item(Action::Quit, "Quit Phosphor VJ", Some((false, egui::Key::Q)), &mut actions),
        ])
        .ok()?;
        menu.append(&app).ok()?;

        for (title, entries) in MENUS {
            let sub = Submenu::new(crate::i18n::tr(title), true);
            for e in entries.iter() {
                match e {
                    Entry::Item(Action::Quit, ..) => {}
                    Entry::Item(Action::Donate, ..) if crate::support::supporter() => {}
                    Entry::Item(a, label, sc) => {
                        sub.append(&item(*a, label, *sc, &mut actions)).ok()?;
                    }
                    Entry::Sep => {
                        sub.append(&PredefinedMenuItem::separator()).ok()?;
                    }
                    Entry::Dynamic("Panels") => {
                        let s = Submenu::new(crate::i18n::tr("Panels"), true);
                        for (i, name) in panels.iter().enumerate() {
                            s.append(&item(Action::Panel(i), name, None, &mut actions)).ok()?;
                        }
                        sub.append(&s).ok()?;
                    }
                    Entry::Dynamic("Layouts") => {
                        let s = Submenu::new(crate::i18n::tr("Layouts"), true);
                        for (i, name) in layouts.iter().enumerate() {
                            s.append(&item(Action::Layout(i), name, None, &mut actions)).ok()?;
                        }
                        if !saved.is_empty() {
                            let delete = Submenu::new(crate::i18n::tr("Delete"), true);
                            for (i, name) in saved.iter().enumerate() {
                                // (A name someone typed: shown as it is, never translated.)
                                actions.push(Action::DeleteLayout(i));
                                delete.append(&MenuItem::with_id(id(Action::DeleteLayout(i)), name, true, None)).ok()?;
                            }
                            s.append(&PredefinedMenuItem::separator()).ok()?;
                            s.append(&delete).ok()?;
                        }
                        sub.append(&s).ok()?;
                    }
                    // (The app installs the menu again when the list of recent projects changes.)
                    Entry::Dynamic("Open Recent") => {
                        let s = Submenu::new(crate::i18n::tr("Open Recent"), !recent.is_empty());
                        for (i, name) in recent.iter().enumerate() {
                            actions.push(Action::Recent(i));
                            s.append(&MenuItem::with_id(id(Action::Recent(i)), name, true, None)).ok()?;
                        }
                        s.append(&PredefinedMenuItem::separator()).ok()?;
                        s.append(&item(Action::ClearRecent, "Clear Menu", None, &mut actions)).ok()?;
                        sub.append(&s).ok()?;
                    }
                    // Screens change while running; they live in the in-window menu.
                    Entry::Dynamic(_) => {}
                }
            }
            if *title == "Help" {
                let window = Submenu::new(crate::i18n::tr("Window"), true);
                window
                    .append_items(&[&PredefinedMenuItem::minimize(None), &PredefinedMenuItem::fullscreen(None)])
                    .ok()?;
                menu.append(&window).ok()?;
                window.set_as_windows_menu_for_nsapp();
                sub.set_as_help_menu_for_nsapp();
            }
            menu.append(&sub).ok()?;
        }
        menu.init_for_nsapp();
        Some((menu, actions))
    }

    /// Menu bar clicks since last frame.
    pub fn poll(actions: &[Action]) -> Vec<Action> {
        let mut out = Vec::new();
        while let Ok(e) = MenuEvent::receiver().try_recv() {
            if let Some(a) = actions.iter().find(|a| id(**a) == e.id().0) {
                out.push(*a);
            }
        }
        out
    }
}
