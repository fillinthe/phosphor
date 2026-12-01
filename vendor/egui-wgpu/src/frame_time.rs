//! PHOSPHOR PATCH: where the time between two frames went. A frame that takes seconds with next to nothing spent
//! drawing the show (reports 2026-12-01, Intel Macs with two graphics cards: "a frame took 3128 ms (render 0.5 ms)")
//! was waiting on something this crate or eframe does for a window: asking the screen for the window's picture,
//! handing the drawing to the graphics card, showing it, setting the window's surface up again, or the interface
//! itself. Each of those adds its time here as it happens; the app takes the totals once a frame and names the
//! biggest ones in its log when the frame was a long one.
//!
//! Counters only (a few atomic adds per window per frame), no locks, nothing kept per window.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

/// What a stretch of time was spent on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Everything done for the windows: the interface, its drawing and the parts below (eframe times it whole).
    Windows = 0,
    /// Waiting for the screen to give a window its picture to draw on.
    Picture = 1,
    /// Handing the frame's drawing to the graphics card.
    Send = 2,
    /// Showing a window's finished picture.
    Show = 3,
    /// Setting a window's surface up (again).
    Setup = 4,
    /// The app's own work each frame (drawing the show), which eframe runs inside the windows' work.
    Logic = 5,
}

const PARTS: usize = 6;
static NANOS: [AtomicU64; PARTS] = [const { AtomicU64::new(0) }; PARTS];
static PAINTS: AtomicU32 = AtomicU32::new(0);

/// `took` was spent on `part`.
pub fn add(part: Part, took: Duration) {
    NANOS[part as usize].fetch_add(took.as_nanos().min(u64::MAX as u128) as u64, Ordering::Relaxed);
}

/// A window was painted (with or without a picture).
pub fn painted() {
    PAINTS.fetch_add(1, Ordering::Relaxed);
}

/// Times `part` from now until it's dropped.
pub fn span(part: Part) -> Span {
    Span { part, from: web_time::Instant::now() }
}

pub struct Span {
    part: Part,
    from: web_time::Instant,
}

impl Drop for Span {
    fn drop(&mut self) {
        add(self.part, self.from.elapsed());
    }
}

/// The time spent on each part since the last `take`, in ms, and the windows painted.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Times {
    pub windows: f64,
    pub picture: f64,
    pub send: f64,
    pub show: f64,
    pub setup: f64,
    pub logic: f64,
    pub paints: u32,
}

/// What was added since the last time, and starts over.
pub fn take() -> Times {
    let ms = |p: Part| NANOS[p as usize].swap(0, Ordering::Relaxed) as f64 / 1e6;
    Times { windows: ms(Part::Windows), picture: ms(Part::Picture), send: ms(Part::Send), show: ms(Part::Show), setup: ms(Part::Setup), logic: ms(Part::Logic), paints: PAINTS.swap(0, Ordering::Relaxed) }
}

impl Times {
    /// For the log, after a frame that took `gap_ms`: the parts that took real time, biggest first, and how much of
    /// the frame was spent outside the windows' work (the show's own drawing, or waiting to be asked for a frame).
    /// "windows 2950 ms (showing 2900, interface 48), elsewhere 178 ms, 3 paints". "the show" = the app's own work.
    pub fn words(&self, gap_ms: f64) -> String {
        let named = self.picture + self.send + self.show + self.setup + self.logic;
        let mut parts = [("waiting for the screen", self.picture), ("sending", self.send), ("showing", self.show), ("setup", self.setup), ("the show", self.logic), ("interface", (self.windows - named).max(0.0))];
        parts.sort_by(|a, b| b.1.total_cmp(&a.1));
        let listed: Vec<String> = parts.iter().filter(|(_, ms)| *ms >= 1.0).map(|(name, ms)| format!("{name} {ms:.0}")).collect();
        let inside = if listed.is_empty() { String::new() } else { format!(" ({})", listed.join(", ")) };
        // Whatever the windows' work covered counts once: a picture thread's wait isn't the main thread's.
        let elsewhere = (gap_ms - self.windows.max(named)).max(0.0);
        format!("windows {:.0} ms{inside}, elsewhere {elsewhere:.0} ms, {} paints", self.windows, self.paints)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_name_the_biggest_part_first_and_what_is_left() {
        let t = Times { windows: 2950.0, picture: 2.0, send: 0.4, show: 2900.0, setup: 0.0, logic: 8.0, paints: 3 };
        assert_eq!(t.words(3128.0), "windows 2950 ms (showing 2900, interface 40, the show 8, waiting for the screen 2), elsewhere 178 ms, 3 paints");
        // Nothing done for the windows: the whole frame was spent elsewhere.
        assert_eq!(Times::default().words(500.0), "windows 0 ms, elsewhere 500 ms, 0 paints");
        // Never a negative remainder, whatever the clocks say.
        let odd = Times { windows: 700.0, ..Times::default() };
        assert_eq!(odd.words(650.0), "windows 700 ms (interface 700), elsewhere 0 ms, 0 paints");
    }

    #[test]
    fn spans_add_up_and_take_starts_over() {
        // (The counters are shared by the process: this is the only test that adds to them.)
        take();
        add(Part::Show, Duration::from_millis(30));
        add(Part::Show, Duration::from_millis(12));
        {
            let _s = span(Part::Setup);
            std::thread::sleep(Duration::from_millis(5));
        }
        painted();
        let t = take();
        assert!((t.show - 42.0).abs() < 0.001, "{t:?}");
        assert!(t.setup >= 5.0 && t.paints == 1, "{t:?}");
        assert_eq!(take(), Times::default());
    }
}
