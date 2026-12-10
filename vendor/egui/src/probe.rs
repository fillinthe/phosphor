//! PHOSPHOR PATCH: the click probe. A test run lists every widget that takes clicks, with a point where egui itself
//! would give that widget the click, sends a real mouse click there from outside the program, and reads here which
//! widget got it. While `swallow` is on the click is taken away again before any widget sees it, so pressing every
//! button of the program does nothing. (A window covered by something the program doesn't draw, like macOS's
//! full-screen title bar, looked fine to every test that put its clicks in by code: report 2026-12-09.)

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::{Id, LayerId, Pos2, Rect};

static ON: AtomicBool = AtomicBool::new(false);
static SWALLOW: AtomicBool = AtomicBool::new(false);
static OLD_MENUS: AtomicBool = AtomicBool::new(false);
static GOT: Mutex<Vec<Got>> = Mutex::new(Vec::new());
static POPUPS: Mutex<Vec<OpenPopup>> = Mutex::new(Vec::new());
static MENU_BUTTONS: Mutex<Vec<Id>> = Mutex::new(Vec::new());

/// A menu or pop-up that was shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenPopup {
    pub id: Id,
    pub layer: LayerId,
    /// A click anywhere inside closes it.
    pub closes_on_click: bool,
}

/// What one click or press reached.
#[derive(Clone, Copy, Debug)]
pub struct Got {
    pub clicked: Option<Id>,
    pub drag_started: Option<Id>,
}

/// One widget that takes clicks or drags.
#[derive(Clone, Debug)]
pub struct Target {
    pub id: Id,
    pub layer: LayerId,
    /// In window points.
    pub rect: Rect,
    /// Where a click reaches this widget (None: something of the program's own covers all of it).
    pub point: Option<Pos2>,
    pub click: bool,
    pub drag: bool,
    /// Its kind and words, when it gave them.
    pub label: String,
    pub kind: Option<crate::WidgetType>,
}

pub fn set(on: bool, swallow: bool) {
    ON.store(on, Ordering::Relaxed);
    SWALLOW.store(swallow, Ordering::Relaxed);
}

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// The clicks and presses since the last call.
pub fn take() -> Vec<Got> {
    std::mem::take(&mut *GOT.lock().unwrap_or_else(|e| e.into_inner()))
}

pub(crate) fn record(snapshot: &mut crate::interaction::InteractionSnapshot) {
    if snapshot.clicked.is_some() || snapshot.drag_started.is_some() {
        GOT.lock().unwrap_or_else(|e| e.into_inner()).push(Got { clicked: snapshot.clicked, drag_started: snapshot.drag_started });
    }
    if SWALLOW.load(Ordering::Relaxed) {
        snapshot.clicked = None;
        snapshot.long_touched = None;
        snapshot.drag_started = None;
        snapshot.dragged = None;
        snapshot.drag_stopped = None;
    }
}

pub(crate) fn popup(id: Id, layer: LayerId, closes_on_click: bool) {
    if on() {
        let mut list = POPUPS.lock().unwrap_or_else(|e| e.into_inner());
        // (A submenu says it twice: as a pop-up that ignores clicks, then with its menu's own way.)
        match list.iter_mut().find(|p| p.id == id) {
            Some(p) => p.closes_on_click |= closes_on_click,
            None => list.push(OpenPopup { id, layer, closes_on_click }),
        }
    }
}

pub(crate) fn menu_button(id: Id) {
    if on() {
        let mut list = MENU_BUTTONS.lock().unwrap_or_else(|e| e.into_inner());
        if !list.contains(&id) {
            list.push(id);
        }
    }
}

/// The menus and pop-ups shown since the last call.
pub fn take_popups() -> Vec<OpenPopup> {
    std::mem::take(&mut *POPUPS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The buttons that open a menu when clicked, drawn since the last call.
pub fn take_menu_buttons() -> Vec<Id> {
    std::mem::take(&mut *MENU_BUTTONS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// For the probe's own check only: menus close on a click on a field again, as they did, so a run can show that
/// the menu pass catches it.
pub fn set_old_menus(on: bool) {
    OLD_MENUS.store(on, Ordering::Relaxed);
}

pub(crate) fn old_menus() -> bool {
    OLD_MENUS.load(Ordering::Relaxed)
}
