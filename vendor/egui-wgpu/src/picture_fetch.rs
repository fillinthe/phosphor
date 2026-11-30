//! PHOSPHOR PATCH: a window's picture asked for on a thread of its own, so the thread that paints every window waits
//! for one window's screen at most a moment.
//!
//! On macOS the screen hands a window its next picture (`CAMetalLayer nextDrawable`) only once it has shown or let go
//! of an earlier one. When the compositor falls behind for a while (a file window opening, a sheet, Mission Control,
//! a screen waking) that wait lasts as long, up to Metal's limit of a second, and every window is painted one after
//! another on the main thread: one output's slow screen held the interface, the other outputs and the whole show up
//! with it (report 2026-11-29 on 0.5.27, Apple M4, two outputs: "a window waited 705 ms for its picture from the
//! screen", frames of 600 to 850 ms whose drawing took 1 to 3 ms, then ended from outside).
//!
//! A [`Fetcher`] asks on its own thread and the painter waits for the answer at most a budget. An answer that comes
//! later is given back unused on that thread (the next paint asks again, and gets the picture the screen has let go
//! of by then), and how long it took is reported, so the log still tells when the screen is slow and a window that
//! gets no picture at all is still left out for a while. While an ask is still out, the window is left out of each
//! frame at once, without waiting again.

use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

/// What one paint got from [`Fetcher::fetch`].
#[derive(Debug)]
pub(crate) enum Fetched<T> {
    /// The screen's answer within the budget, and how long the thread waited for it.
    Answer(T, Duration),
    /// The thread had nothing to ask for (the window isn't the painter's to draw now).
    Skipped,
    /// No answer within the budget, or an earlier ask is still out: leave this window out of this frame.
    Late,
    /// The thread is gone (it panicked): ask on the painter's own thread from now on.
    Dead,
}

/// An answer that came after the painter stopped waiting: how long the thread waited, and whether a picture came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LateAnswer {
    pub waited: Duration,
    pub came: bool,
}

struct Slot<T> {
    /// Asks the painter made, and the ones the thread is done with (a late answer is let go before it counts).
    asked: u64,
    served: u64,
    /// The ask the painter is waiting for right now (0 = none).
    waiting: u64,
    answer: Option<(u64, Option<T>, Duration)>,
    late: Option<LateAnswer>,
    stop: bool,
    dead: bool,
}

struct Inner<T> {
    slot: Mutex<Slot<T>>,
    changed: Condvar,
}

impl<T> Inner<T> {
    fn lock(&self) -> std::sync::MutexGuard<'_, Slot<T>> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One window's picture asker (see the module's words). Dropping it lets the thread go once its ask is answered.
pub(crate) struct Fetcher<T: Send + 'static> {
    inner: Arc<Inner<T>>,
}

impl<T: Send + 'static> Fetcher<T> {
    /// Starts the thread. `ask` asks the screen for a picture and says how long that took (None = nothing to ask for
    /// now); `came` tells a picture from a refusal; `finish` gets `ask` back on the thread as it ends, to hand what it
    /// holds to whoever must let it go (a window's surface goes back to the main thread). None if the system gives no
    /// thread.
    pub(crate) fn start<A>(name: &str, mut ask: A, came: fn(&T) -> bool, finish: impl FnOnce(A) + Send + 'static) -> Option<Self>
    where
        A: FnMut() -> Option<(T, Duration)> + Send + 'static,
    {
        let inner = Arc::new(Inner {
            slot: Mutex::new(Slot { asked: 0, served: 0, waiting: 0, answer: None, late: None, stop: false, dead: false }),
            changed: Condvar::new(),
        });
        let theirs = Arc::clone(&inner);
        let spawned = std::thread::Builder::new().name(name.to_owned()).spawn(move || {
            raise_priority();
            let inner = theirs;
            let ended_well = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| serve(&inner, &mut ask, came))).is_ok();
            if !ended_well {
                let mut slot = inner.lock();
                slot.dead = true;
                slot.answer = None;
                drop(slot);
                inner.changed.notify_all();
            }
            finish(ask);
        });
        match spawned {
            Ok(_) => Some(Self { inner }),
            Err(e) => {
                log::warn!("no thread for a window's pictures ({e}): asked for on the painting thread");
                None
            }
        }
    }

    /// Asks for a picture and waits at most `budget` for it. With an earlier ask still out nothing is asked and
    /// nothing is waited for.
    pub(crate) fn fetch(&self, budget: Duration) -> Fetched<T> {
        let mut slot = self.inner.lock();
        if slot.dead {
            return Fetched::Dead;
        }
        if slot.served != slot.asked {
            return Fetched::Late;
        }
        slot.asked += 1;
        let ask = slot.asked;
        slot.waiting = ask;
        self.inner.changed.notify_all();
        let deadline = web_time::Instant::now() + budget;
        loop {
            if let Some((n, answer, waited)) = slot.answer.take() {
                debug_assert_eq!(n, ask, "only the ask being waited for is answered");
                slot.waiting = 0;
                return answer.map_or(Fetched::Skipped, |a| Fetched::Answer(a, waited));
            }
            if slot.dead {
                return Fetched::Dead;
            }
            let left = deadline.saturating_duration_since(web_time::Instant::now());
            if left.is_zero() {
                slot.waiting = 0;
                return Fetched::Late;
            }
            slot = self.inner.changed.wait_timeout(slot, left).unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    /// The last answer that came after the painter stopped waiting, once.
    pub(crate) fn take_late(&self) -> Option<LateAnswer> {
        self.inner.lock().late.take()
    }

    /// An ask is still out (the thread may be using the window's surface: don't set it up meanwhile).
    pub(crate) fn busy(&self) -> bool {
        let slot = self.inner.lock();
        slot.served != slot.asked && !slot.dead
    }
}

impl<T: Send + 'static> Drop for Fetcher<T> {
    fn drop(&mut self) {
        self.inner.lock().stop = true;
        self.inner.changed.notify_all();
    }
}

/// The thread: each ask answered; an answer the painter stopped waiting for is let go here.
fn serve<T>(inner: &Inner<T>, ask: &mut impl FnMut() -> Option<(T, Duration)>, came: fn(&T) -> bool) {
    loop {
        let n = {
            let mut slot = inner.lock();
            while !slot.stop && slot.served == slot.asked {
                slot = inner.changed.wait(slot).unwrap_or_else(PoisonError::into_inner);
            }
            if slot.stop {
                return;
            }
            slot.asked
        };
        let answer = ask();
        let mut slot = inner.lock();
        if slot.waiting == n {
            let waited = answer.as_ref().map_or(Duration::ZERO, |(_, w)| *w);
            slot.answer = Some((n, answer.map(|(a, _)| a), waited));
            slot.served = n;
            drop(slot);
            inner.changed.notify_all();
            continue;
        }
        if let Some((a, waited)) = &answer {
            slot.late = Some(LateAnswer { waited: *waited, came: came(a) });
        }
        drop(slot);
        // Given back unused (outside the slot's lock: letting a picture go may take a moment), and only then is the
        // ask done: until then the painter leaves the surface alone.
        drop(answer);
        inner.lock().served = n;
    }
}

/// The painter waits on this thread: it runs at the painter's priority (macOS), not behind decoders and the rest.
#[cfg_attr(target_os = "macos", expect(unsafe_code))]
fn raise_priority() {
    #[cfg(target_os = "macos")]
    {
        // <pthread/qos.h>: QOS_CLASS_USER_INTERACTIVE.
        const USER_INTERACTIVE: u32 = 0x21;
        unsafe extern "C" {
            fn pthread_set_qos_class_self_np(class: u32, relative_priority: i32) -> i32;
        }
        // SAFETY: sets this thread's own scheduling class; no memory is touched.
        unsafe {
            pthread_set_qos_class_self_np(USER_INTERACTIVE, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A screen that takes `delays[i]` for the i-th ask (then answers at once), answering with the ask's number.
    fn screen(delays: Vec<u64>, given_back: Arc<AtomicUsize>) -> impl FnMut() -> Option<(Answered, Duration)> + Send + 'static {
        let mut i = 0;
        move || {
            let ms = delays.get(i).copied().unwrap_or(0);
            i += 1;
            std::thread::sleep(Duration::from_millis(ms));
            Some((Answered { n: i, given_back: Arc::clone(&given_back) }, Duration::from_millis(ms)))
        }
    }

    /// A picture; counts itself when let go.
    #[derive(Debug)]
    struct Answered {
        n: usize,
        given_back: Arc<AtomicUsize>,
    }

    impl Drop for Answered {
        fn drop(&mut self) {
            self.given_back.fetch_add(1, Ordering::SeqCst);
        }
    }

    fn wait_until(what: impl Fn() -> bool) {
        let start = web_time::Instant::now();
        while !what() {
            assert!(start.elapsed() < Duration::from_secs(5), "never happened");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn a_quick_screen_answers_within_the_budget() {
        let back = Arc::new(AtomicUsize::new(0));
        let f = Fetcher::start("test", screen(vec![0, 0], Arc::clone(&back)), |_| true, |_| {}).unwrap();
        for want in 1..=2 {
            match f.fetch(Duration::from_millis(500)) {
                Fetched::Answer(a, _) => assert_eq!(a.n, want),
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(f.take_late(), None);
        assert!(!f.busy());
    }

    #[test]
    fn a_slow_screen_costs_the_painter_one_budget_and_then_nothing_until_it_answers() {
        let back = Arc::new(AtomicUsize::new(0));
        let f = Fetcher::start("test", screen(vec![300, 0], Arc::clone(&back)), |_| true, |_| {}).unwrap();
        let start = web_time::Instant::now();
        assert!(matches!(f.fetch(Duration::from_millis(30)), Fetched::Late));
        let first = start.elapsed();
        assert!(first < Duration::from_millis(200), "waited the budget, not the screen: {first:?}");
        // The ask is still out: the next paints are left out without waiting at all.
        assert!(f.busy());
        let start = web_time::Instant::now();
        assert!(matches!(f.fetch(Duration::from_millis(30)), Fetched::Late));
        assert!(start.elapsed() < Duration::from_millis(20), "{:?}", start.elapsed());
        // The late picture is given back on the thread, and its wait reported once.
        wait_until(|| !f.busy());
        assert_eq!(back.load(Ordering::SeqCst), 1, "the late picture was let go unused");
        assert_eq!(f.take_late(), Some(LateAnswer { waited: Duration::from_millis(300), came: true }));
        assert_eq!(f.take_late(), None);
        // The next ask gets a fresh picture.
        match f.fetch(Duration::from_millis(500)) {
            Fetched::Answer(a, _) => assert_eq!(a.n, 2),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn nothing_to_ask_for_is_said_at_once() {
        let f = Fetcher::<u8>::start("test", || None, |_| true, |_| {}).unwrap();
        let start = web_time::Instant::now();
        assert!(matches!(f.fetch(Duration::from_millis(500)), Fetched::Skipped));
        assert!(start.elapsed() < Duration::from_millis(200));
    }

    #[test]
    fn a_thread_that_panics_says_so_and_still_finishes() {
        let finished = Arc::new(AtomicUsize::new(0));
        let fin = Arc::clone(&finished);
        let f = Fetcher::<u8>::start("test", || -> Option<(u8, Duration)> { panic!("driver") }, |_| true, move |_| {
            fin.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();
        assert!(matches!(f.fetch(Duration::from_millis(2000)), Fetched::Dead));
        assert!(matches!(f.fetch(Duration::from_millis(10)), Fetched::Dead));
        assert!(!f.busy());
        wait_until(|| finished.load(Ordering::SeqCst) == 1);
    }

    #[test]
    fn dropping_it_ends_the_thread_after_its_ask_and_hands_back_what_it_holds() {
        let back = Arc::new(AtomicUsize::new(0));
        let finished = Arc::new(AtomicUsize::new(0));
        let fin = Arc::clone(&finished);
        let f = Fetcher::start("test", screen(vec![100], Arc::clone(&back)), |_| true, move |_| {
            fin.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();
        assert!(matches!(f.fetch(Duration::from_millis(10)), Fetched::Late));
        drop(f);
        wait_until(|| finished.load(Ordering::SeqCst) == 1);
        assert_eq!(back.load(Ordering::SeqCst), 1, "the answer no one waited for was let go");
    }

    #[test]
    fn a_refusal_that_came_late_is_reported_as_no_picture() {
        let f = Fetcher::start(
            "test",
            {
                let mut first = true;
                move || {
                    let ms = if std::mem::take(&mut first) { 120 } else { 0 };
                    std::thread::sleep(Duration::from_millis(ms));
                    Some((false, Duration::from_millis(ms)))
                }
            },
            |picture: &bool| *picture,
            |_| {},
        )
        .unwrap();
        assert!(matches!(f.fetch(Duration::from_millis(10)), Fetched::Late));
        wait_until(|| !f.busy());
        assert_eq!(f.take_late(), Some(LateAnswer { waited: Duration::from_millis(120), came: false }));
    }
}
