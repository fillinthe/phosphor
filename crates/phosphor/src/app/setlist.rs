//! Set list: stepping through the cue list song by song (bands). The songs are the cue groups
//! (`phosphor_engine::CueList::songs`); going to a song is going to its first cue, so fades, follow-ons and
//! everything else a cue does work the same.

use super::*;

impl State {
    /// Goes to song `song` (its place in the set list).
    pub fn go_song(&mut self, song: usize, now: f64) {
        if let Some(s) = self.comp.cues.songs().get(song) {
            self.go_cue(s.first, now);
        }
    }

    /// The next song (the first one when nothing has run yet). Nothing happens after the last.
    pub fn song_next(&mut self, now: f64) {
        if let Some(song) = self.comp.cues.song_after(self.cue_run.current) {
            self.go_song(song, now);
        }
    }

    /// Back: to the start of the song playing when it has moved on to a later part, else to the song before.
    pub fn song_back(&mut self, now: f64) {
        if let Some(song) = self.comp.cues.song_before(self.cue_run.current) {
            self.go_song(song, now);
        }
    }

    /// The song playing now (its place in the set list).
    pub fn current_song(&self) -> Option<usize> {
        self.cue_run.current.and_then(|c| self.comp.cues.song_at(c))
    }

    /// A change to the set list's order: the cue on now stays the cue on now, wherever it went.
    pub(crate) fn edit_set_list(&mut self, edit: impl FnOnce(&mut phosphor_engine::CueList)) {
        let on = self.cue_run.current.and_then(|c| self.comp.cues.cues.get(c)).map(|c| c.id);
        edit(&mut self.comp.cues);
        self.cue_run.current = on.and_then(|id| self.comp.cues.cues.iter().position(|c| c.id == id));
    }

    /// What shows now, saved as a new song at the end of the set list (it's the song on now from then).
    pub fn add_song(&mut self, name: &str) {
        let at = self.comp.add_song(name);
        self.cue_run.current = Some(at);
    }

    /// What shows now, saved as another part of song `song`: the part on now when that song is playing; otherwise
    /// the cue on stays on.
    pub fn add_song_part(&mut self, song: usize) {
        let playing = self.current_song() == Some(song);
        let on = self.cue_run.current.and_then(|c| self.comp.cues.cues.get(c)).map(|c| c.id);
        let Some(at) = self.comp.add_song_part(song) else { return };
        self.cue_run.current = if playing { Some(at) } else { on.and_then(|id| self.comp.cues.cues.iter().position(|c| c.id == id)) };
    }
}
