//! Work in hand that must not be cut short: a project being saved, a show being exported, recordings and saves being
//! finished on Quit. While any of it runs, a note beside the heartbeat changes once a second (written by a thread of
//! its own, so it goes on while the main thread waits), and the watchdog doesn't end a Phosphor that draws nothing
//! (owner, 2026-12-03: only the person quitting ends Phosphor, however busy it is).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// What's in hand now: (its id, what it is).
static GOING: Mutex<Vec<(u64, &'static str)>> = Mutex::new(Vec::new());
static NEXT: AtomicU64 = AtomicU64::new(1);
static TICKING: AtomicBool = AtomicBool::new(false);

/// Held for as long as the work lasts.
pub struct Busy(u64);

/// Says Phosphor has `what` in hand ("saving the project") until the returned guard is dropped.
#[must_use = "the work counts as in hand only while this is kept"]
pub fn busy(what: &'static str) -> Busy {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    {
        let mut going = GOING.lock().unwrap_or_else(|e| e.into_inner());
        going.push((id, what));
        note(&going, 0);
    }
    if !cfg!(test) && !TICKING.swap(true, Ordering::Relaxed) {
        let started = std::thread::Builder::new().name("busy-note".into()).spawn(|| {
            let mut count = 0u64;
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                count += 1;
                note(&GOING.lock().unwrap_or_else(|e| e.into_inner()), count);
            }
        });
        if started.is_err() {
            TICKING.store(false, Ordering::Relaxed);
        }
    }
    Busy(id)
}

impl Drop for Busy {
    fn drop(&mut self) {
        let mut going = GOING.lock().unwrap_or_else(|e| e.into_inner());
        going.retain(|(id, _)| *id != self.0);
        note(&going, 0);
    }
}

/// Is anything in hand?
#[cfg(test)]
fn any() -> bool {
    !GOING.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

/// "7 saving the project, finishing a recording": the count makes each note differ from the last.
fn words(going: &[(u64, &'static str)], count: u64) -> String {
    let mut what: Vec<&str> = Vec::new();
    for (_, w) in going {
        if !what.contains(w) {
            what.push(w);
        }
    }
    format!("{count} {}", what.join(", "))
}

/// Writes the note (or takes it away when nothing is in hand). Called with `GOING` held, so notes land in order.
fn note(going: &[(u64, &'static str)], count: u64) {
    if cfg!(test) {
        return;
    }
    let Some(path) = super::busy_path(std::process::id()) else { return };
    if going.is_empty() {
        let _ = std::fs::remove_file(path);
    } else {
        let _ = std::fs::write(path, words(going, count));
    }
}

/// Longest that work in hand keeps a Phosphor that draws nothing from being ended (a drive that hangs forever must
/// not leave a stuck Phosphor for good).
pub(super) const LIMIT: f64 = 600.0;

/// The watchdog's side: does the note spare a Phosphor that isn't drawing? `moved` = the note changed since the last
/// look; `busy_for` = seconds it has been sparing it without a frame.
pub(super) fn spares(moved: bool, busy_for: f64) -> bool {
    moved && busy_for < LIMIT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_in_hand_is_known_until_it_is_done() {
        let a = busy("saving the project");
        let b = busy("saving the project");
        assert!(any());
        drop(a);
        assert!(any(), "the second save is still going");
        drop(b);
        // (Other tests may hold their own: only ours are checked.)
        assert!(!GOING.lock().unwrap().iter().any(|(_, w)| *w == "saving the project"));
    }

    #[test]
    fn the_note_changes_each_second_and_names_each_job_once() {
        let going = [(1, "saving the project"), (2, "saving the project"), (3, "finishing a recording")];
        assert_eq!(words(&going, 7), "7 saving the project, finishing a recording");
        assert_ne!(words(&going, 7), words(&going, 8));
    }

    #[test]
    fn busy_work_spares_it_but_not_for_ever() {
        assert!(spares(true, 0.0));
        assert!(spares(true, 599.0));
        assert!(!spares(true, 600.0), "ten minutes of nothing drawn: no longer spared");
        assert!(!spares(false, 5.0), "a note that stopped changing is a frozen Phosphor");
    }
}
