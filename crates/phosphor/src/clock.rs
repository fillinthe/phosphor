//! The BPM clock: tap tempo, beat phase for modulation, and beat boundaries for quantised triggers.

// "Praise him with the timbrel and dance: praise him with stringed instruments and organs." Psalm 150:4 (KJV)
pub struct Clock {
    pub bpm: f32,
    /// Lock tempo and beat to the audio beat detector.
    pub follow_audio: bool,
    /// Lock tempo (and, after a Start, the beat) to incoming MIDI clock.
    pub follow_midi: bool,
    /// Time of beat zero.
    anchor: f64,
    taps: Vec<f64>,
    last_beat: i64,
    /// Which beat of the bar carries the accent (audio follow).
    pub downbeat: Downbeat,
    /// Beat one was set by hand (Resync): following audio keeps the tempo and the grid on the kicks, but no longer
    /// moves the bar to the loudest beat.
    pub bar_by_hand: bool,
}

/// `heard` folded onto `now`'s octave when it's a double, half, 1.5x or 2/3 of it (within 4%): the beat detector
/// hearing off-beats or a half-time section isn't a tempo change.
pub fn same_octave(heard: f32, now: f32) -> f32 {
    if now <= 0.0 {
        return heard;
    }
    for k in [2.0f32, 0.5, 1.5, 2.0 / 3.0] {
        if ((heard / k - now) / now).abs() < 0.04 {
            return heard / k;
        }
    }
    heard
}

impl Clock {
    pub fn new(bpm: f32) -> Self {
        Self { bpm, follow_audio: true, follow_midi: true, anchor: 0.0, taps: Vec::new(), last_beat: 0, downbeat: Downbeat::default(), bar_by_hand: false }
    }

    pub fn beats(&self, now: f64) -> f64 {
        (now - self.anchor) * self.bpm.max(1.0) as f64 / 60.0
    }

    /// 0..1 within the current beat.
    pub fn phase(&self, now: f64) -> f32 {
        self.beats(now).rem_euclid(1.0) as f32
    }

    /// Beat number within a 4-beat bar (0..3).
    pub fn beat_in_bar(&self, now: f64) -> usize {
        (self.beats(now).floor().rem_euclid(4.0)) as usize
    }

    /// True on the first frame of a new beat. Call once per frame.
    pub fn tick(&mut self, now: f64) -> bool {
        let beat = self.beats(now).floor() as i64;
        let crossed = beat != self.last_beat;
        self.last_beat = beat;
        crossed
    }

    /// Registers a tap; three or more taps within 2 s set the tempo and realign beat zero.
    pub fn tap(&mut self, now: f64) {
        self.taps.retain(|t| now - *t < 2.0);
        self.taps.push(now);
        if self.taps.len() >= 3 {
            let span = self.taps.last().unwrap() - self.taps[0];
            let interval = span / (self.taps.len() - 1) as f64;
            if interval > 0.1 {
                self.bpm = (60.0 / interval) as f32;
            }
        }
        self.anchor = now;
        self.last_beat = 0;
    }

    /// Called on each detected audio beat when following audio: eases the tempo toward the
    /// detected BPM and pulls the beat grid onto the kick.
    pub fn on_audio_beat(&mut self, now: f64, bpm: f32, confidence: f32) {
        if !self.follow_audio || confidence < 0.6 || bpm <= 0.0 {
            return;
        }
        // Heard at double or half the tempo it's on (or 1.5x / 2/3 for a moment): the same tempo, not a new one.
        let bpm = same_octave(bpm, self.bpm);
        self.bpm += (bpm - self.bpm) * 0.35;
        let beats = self.beats(now);
        let target = beats.round();
        // Shift beat zero so `now` lands on the nearest whole beat (halfway each time, no jumps).
        let error_secs = (beats - target) * 60.0 / self.bpm.max(1.0) as f64;
        self.anchor += error_secs * 0.5;
    }

    /// Called on each detected audio beat with the bass level at that beat: learns which beat of the bar carries
    /// the accent and, once it's clear, moves the bar so that beat is beat one (whole beats only, so the
    /// beat grid itself doesn't move). Quantised launches and Auto show then land on real downbeats.
    pub fn on_audio_downbeat(&mut self, now: f64, bass: f32) {
        if !self.follow_audio || self.bar_by_hand {
            return;
        }
        // Only kicks that sit on a beat count; syncopated hits between beats say nothing about the bar.
        let beats = self.beats(now);
        let index = beats.round() as i64;
        if (beats - beats.round()).abs() > 0.2 {
            return;
        }
        if let Some(shift) = self.downbeat.observe(index, bass) {
            self.anchor += shift as f64 * 60.0 / self.bpm.max(1.0) as f64;
        }
    }

    /// Follows MIDI clock (call once per frame): tempo from the tick rate; after a Start, beat zero sits on the
    /// Start and the beat count follows the ticks, so quantised launches land with the drum machine / DJ gear.
    pub fn follow_midi_clock(&mut self, now: f64, midi: &MidiClock) {
        if !self.follow_midi || !midi.active(now) {
            return;
        }
        if let Some(bpm) = midi.bpm() {
            self.bpm += (bpm - self.bpm) * 0.5;
        }
        if let Some((at, beats)) = midi.position() {
            self.anchor = at - beats * 60.0 / self.bpm.max(1.0) as f64;
        }
    }

    /// Puts the beat count at `beats` now (Ableton Link: our grid on the session's).
    pub fn set_beats(&mut self, now: f64, beats: f64) {
        self.anchor = now - beats * 60.0 / self.bpm.max(1.0) as f64;
    }

    /// Realigns beat zero to now without changing the tempo. You've said where beat one is, so following audio stops
    /// moving the bar (it used to move it back to the loudest beat a few bars later, undoing Resync).
    pub fn resync(&mut self, now: f64) {
        self.anchor = now;
        self.downbeat = Downbeat::default();
        self.bar_by_hand = true;
        self.last_beat = 0;
    }
}

/// MIDI clock (24 ticks per beat) as it arrives: tempo from recent tick spacing, beat position since Start.
/// MIDI timecode (MTC) from quarter-frame messages: eight pieces make one full time; between them the time
/// runs on from the last full one while messages keep coming (it stops when they stop).
#[derive(Default)]
pub struct Mtc {
    pieces: [u8; 8],
    seen: u8,
    /// (timecode seconds, app time it was true).
    base: Option<(f64, f64)>,
    last: f64,
    pub fps: f64,
}

impl Mtc {
    pub fn quarter(&mut self, data: u8, t: f64) {
        let piece = (data >> 4) as usize & 7;
        self.pieces[piece] = data & 0x0f;
        self.seen |= 1 << piece;
        self.last = t;
        if piece == 7 && self.seen == 0xff {
            let p = &self.pieces;
            let fps = match (p[7] >> 1) & 3 {
                0 => 24.0,
                1 => 25.0,
                2 => 29.97,
                _ => 30.0,
            };
            let frames = (p[0] | (p[1] & 1) << 4) as f64;
            let secs = (p[2] | (p[3] & 3) << 4) as f64;
            let mins = (p[4] | (p[5] & 3) << 4) as f64;
            let hours = (p[6] | (p[7] & 1) << 4) as f64;
            // A full time takes two frames to send; it described the frame when the first piece left.
            let tc = hours * 3600.0 + mins * 60.0 + secs + (frames + 2.0) / fps;
            self.base = Some((tc, t));
            self.fps = fps;
            self.seen = 0;
        }
    }

    /// The timecode now (seconds), or None when no MTC has arrived in the last two seconds.
    pub fn time(&self, now: f64) -> Option<f64> {
        let (tc, at) = self.base?;
        if now - self.last > 2.0 {
            return None;
        }
        // Running while quarter frames keep arriving; frozen when they pause.
        let running = now - self.last < 0.25;
        Some(if running { tc + (now - at) } else { tc + (self.last - at) })
    }
}

#[cfg(test)]
mod mtc_tests {
    use super::Mtc;

    #[test]
    fn reads_quarter_frames() {
        let mut m = Mtc::default();
        // 01:02:03:04 at 25 fps.
        let (h, mi, s, f) = (1u8, 2u8, 3u8, 4u8);
        let pieces = [f & 15, f >> 4, s & 15, s >> 4, mi & 15, mi >> 4, h & 15, (h >> 4) | (1 << 1)];
        for (i, v) in pieces.iter().enumerate() {
            m.quarter(((i as u8) << 4) | v, 10.0 + i as f64 * 0.01);
        }
        let t = m.time(10.07).unwrap();
        assert!((t - (3723.0 + 6.0 / 25.0)).abs() < 1e-6, "{t}");
        assert!(m.time(13.0).is_none());
    }
}

#[derive(Default)]
pub struct MidiClock {
    times: std::collections::VecDeque<f64>,
    /// Ticks since the last Start (None until a Start: tempo only).
    ticks: Option<u64>,
    running: bool,
    last_tick: f64,
}

/// Ticks per beat in MIDI clock.
const PPQN: f64 = 24.0;

impl MidiClock {
    pub fn tick(&mut self, t: f64) {
        self.last_tick = t;
        self.times.push_back(t);
        while self.times.len() > 2 * PPQN as usize + 1 {
            self.times.pop_front();
        }
        if self.running
            && let Some(n) = &mut self.ticks
        {
            *n += 1;
        }
    }

    /// Start: beat one is now (the next tick is tick 0).
    pub fn start(&mut self, t: f64) {
        self.running = true;
        self.ticks = Some(0);
        self.last_tick = t;
    }

    pub fn resume(&mut self) {
        self.running = true;
    }

    pub fn stop(&mut self) {
        self.running = false;
    }

    /// Clock heard in the last half second.
    pub fn active(&self, now: f64) -> bool {
        !self.times.is_empty() && now - self.last_tick < 0.5
    }

    /// Tempo from the last two beats of ticks (needs half a beat of them).
    pub fn bpm(&self) -> Option<f32> {
        if self.times.len() < PPQN as usize / 2 {
            return None;
        }
        let span = self.times.back()? - self.times.front()?;
        let per_tick = span / (self.times.len() - 1) as f64;
        (per_tick > 0.0).then(|| (60.0 / (per_tick * PPQN)) as f32).filter(|b| (20.0..=400.0).contains(b))
    }

    /// (time of the last tick, beats since Start at that tick) while running after a Start.
    pub fn position(&self) -> Option<(f64, f64)> {
        let n = self.ticks.filter(|_| self.running)?;
        Some((self.last_tick, n.saturating_sub(1) as f64 / PPQN))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 120 BPM clock: tempo locks to 120 and, after a Start, beat 2 lands one beat (0.5 s) later.
    #[test]
    fn follows_midi_clock_tempo_and_start() {
        let mut midi = MidiClock::default();
        let mut clock = Clock::new(90.0);
        let tick = 60.0 / 120.0 / 24.0;
        midi.start(10.0);
        let mut t = 10.0;
        for _ in 0..49 {
            midi.tick(t);
            t += tick;
        }
        let now = t - tick;
        for _ in 0..8 {
            clock.follow_midi_clock(now, &midi);
        }
        assert!((midi.bpm().unwrap() - 120.0).abs() < 0.01);
        assert!((clock.bpm - 120.0).abs() < 0.5, "{}", clock.bpm);
        assert!((clock.beats(10.5) - 1.0).abs() < 0.02, "beat 2 at 10.5 s: {}", clock.beats(10.5));
        assert!(!midi.active(now + 1.0), "clock gone after half a second");
        clock.follow_midi = false;
        clock.bpm = 100.0;
        clock.follow_midi_clock(now, &midi);
        assert_eq!(clock.bpm, 100.0, "switched off");
    }
}


/// Learns the downbeat from the bass level on each beat: energies accumulate per beat-of-bar with a slow decay;
/// when one position clearly leads it becomes beat one.
#[derive(Clone, Debug, Default)]
pub struct Downbeat {
    accent: [f32; 4],
    seen: u32,
    /// Beats since the last shift (holds off re-deciding every beat).
    since_shift: u32,
    /// How many times the bar was moved (diagnostics).
    pub shifts: u32,
}

impl Downbeat {
    /// Feeds one beat (`index` = the clock's beat count at that beat). Returns how many beats to move the bar
    /// forward (1–3) when the accent clearly sits elsewhere than beat one.
    pub fn observe(&mut self, index: i64, bass: f32) -> Option<i64> {
        let pos = index.rem_euclid(4) as usize;
        for a in &mut self.accent {
            *a *= 0.93;
        }
        // Energy, not level: the meters are square-rooted, which would hide a clear accent.
        self.accent[pos] += bass.max(0.0) * bass.max(0.0);
        self.seen += 1;
        self.since_shift += 1;
        if self.seen < 16 || self.since_shift < 16 {
            return None;
        }
        let (best, strongest) = self.accent.iter().copied().enumerate().fold((0, 0.0f32), |m, (i, v)| if v > m.1 { (i, v) } else { m });
        let runner_up = self.accent.iter().copied().enumerate().filter(|(i, _)| *i != best).map(|(_, v)| v).fold(0.0f32, f32::max);
        if best == 0 || strongest < runner_up * 1.4 + 1e-6 {
            return None;
        }
        // Beat `best` should become beat 0: moving the anchor forward by `best` beats renumbers it so.
        let shift = best as i64;
        self.accent.rotate_left(best);
        self.since_shift = 0;
        self.shifts += 1;
        Some(shift)
    }
}

#[cfg(test)]
mod downbeat_tests {
    use super::Downbeat;

    /// Following audio with the accent learned on beat 3: Resync makes now beat one, and the learner doesn't put the
    /// bar back where it was on the next kicks.
    #[test]
    fn resync_sticks_while_following_audio() {
        let mut c = super::Clock::new(120.0);
        c.follow_audio = true;
        // 32 beats (0.5 s each) with the strong kick on beat 3 of each bar: the bar moves so that beat is beat one.
        for i in 0..32 {
            let t = i as f64 * 0.5;
            c.on_audio_downbeat(t, if i % 4 == 2 { 1.0 } else { 0.2 });
        }
        // Resync on a beat that's a weak one in that pattern.
        let now = 32.0 * 0.5 + 0.5;
        c.resync(now);
        assert_eq!(c.beat_in_bar(now + 0.01), 0);
        // 16 bars more of the same music (the learner would have moved the bar back within a few): still where you put it.
        for i in 1..=64 {
            let t = now + i as f64 * 0.5;
            c.on_audio_downbeat(t, if (i + 33) % 4 == 2 { 1.0 } else { 0.2 });
        }
        assert_eq!(c.beat_in_bar(now + 32.0 + 0.01), 0, "the bar stayed where Resync put it");
    }

    #[test]
    fn accent_on_beat_three_moves_the_bar() {
        let mut d = Downbeat::default();
        let mut shift = None;
        for i in 0..32 {
            let bass = if i % 4 == 2 { 1.0 } else { 0.3 };
            if let Some(s) = d.observe(i, bass) {
                shift = Some(s);
                break;
            }
        }
        assert_eq!(shift, Some(2));
        // With the bar moved, the clock now counts that accent as beat one: no further shifts.
        let mut again = None;
        for i in 0..40 {
            let bass = if i % 4 == 0 { 1.0 } else { 0.3 };
            again = again.or(d.observe(i, bass));
        }
        assert_eq!(again, None);
    }

    #[test]
    fn even_beats_leave_the_bar_alone() {
        let mut d = Downbeat::default();
        assert!((0..32).all(|i| d.observe(i, 0.5).is_none()));
    }
}

/// This computer's wall clock: (seconds since local midnight, weekday 0 = Sunday … 6 = Saturday). The browser build
/// (and anything unknown) uses UTC.
pub fn local_time() -> (u32, u8) {
    #[cfg(windows)]
    {
        // SAFETY: GetLocalTime only fills the struct we pass.
        let t = unsafe {
            let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = std::mem::zeroed();
            windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t);
            t
        };
        (t.wHour as u32 * 3600 + t.wMinute as u32 * 60 + t.wSecond as u32, t.wDayOfWeek as u8)
    }
    #[cfg(all(unix, not(target_arch = "wasm32")))]
    {
        // SAFETY: localtime_r fills the struct we own.
        unsafe {
            let t = libc::time(std::ptr::null_mut());
            let mut tm: libc::tm = std::mem::zeroed();
            if !libc::localtime_r(&t, &mut tm).is_null() {
                return ((tm.tm_hour * 3600 + tm.tm_min * 60 + tm.tm_sec) as u32, tm.tm_wday as u8);
            }
        }
        utc_time()
    }
    #[cfg(target_arch = "wasm32")]
    utc_time()
}

/// Seconds since midnight UTC, and the weekday there (0 = Sunday).
pub fn utc_time() -> (u32, u8) {
    let secs = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // 1 January 1970 was a Thursday.
    ((secs % 86_400) as u32, ((secs / 86_400 + 4) % 7) as u8)
}

#[cfg(test)]
mod octave_tests {
    #[test]
    fn double_and_half_tempos_are_the_same_tempo() {
        assert!((super::same_octave(202.0, 101.0) - 101.0).abs() < 0.01);
        assert!((super::same_octave(50.4, 101.0) - 100.8).abs() < 0.01);
        assert_eq!(super::same_octave(128.0, 101.0), 128.0, "a real change stays");
        assert_eq!(crate::audio::dance_range(201.0), 100.5);
        assert_eq!(crate::audio::dance_range(64.0), 128.0);
        assert_eq!(crate::audio::dance_range(128.0), 128.0);
    }
}
