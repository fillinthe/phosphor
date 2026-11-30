//! Set list: the cue list seen as songs, for bands. A song is a cue group (cues one after another with the same
//! group name): its first cue starts it, the others are its parts. Nothing new is saved: a project's songs are its
//! cue groups, so the Cues panel and the Set list show the same thing.

use super::*;

/// One song of the set list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Song {
    pub name: String,
    /// Its first cue's place in the cue list, and how many cues (parts) it has.
    pub first: usize,
    pub cues: usize,
}

impl CueList {
    /// The songs in playing order (cues without a group belong to no song).
    pub fn songs(&self) -> Vec<Song> {
        self.groups()
            .into_iter()
            .map(|(name, first)| {
                let cues = self.cues[first..].iter().take_while(|c| c.group == name).count();
                Song { name, first, cues }
            })
            .collect()
    }

    /// Which song (its place in `songs`) the cue at `cue` belongs to.
    pub fn song_at(&self, cue: usize) -> Option<usize> {
        self.songs().iter().position(|s| (s.first..s.first + s.cues).contains(&cue))
    }

    /// The song after the cue on now (the first song when nothing has run), as its place in `songs`.
    pub fn song_after(&self, current: Option<usize>) -> Option<usize> {
        let songs = self.songs();
        match current {
            None => (!songs.is_empty()).then_some(0),
            Some(c) => songs.iter().position(|s| s.first > c),
        }
    }

    /// The song before the one on now: the start of the song playing counts as "before" once it has moved on to a
    /// later part, the way a player's back button goes to the start of the track first.
    pub fn song_before(&self, current: Option<usize>) -> Option<usize> {
        let c = current?;
        self.songs().iter().rposition(|s| s.first < c)
    }

    /// A song name nothing else in the list has ("Song", "Song 2", …): two songs in a row with one name would read
    /// as one.
    pub fn free_song_name(&self, wanted: &str) -> String {
        let wanted = if wanted.trim().is_empty() { "Song" } else { wanted.trim() };
        let taken = |name: &str| self.cues.iter().any(|c| c.group == name);
        if !taken(wanted) {
            return wanted.to_string();
        }
        (2..).map(|n| format!("{wanted} {n}")).find(|name| !taken(name)).unwrap_or_else(|| wanted.to_string())
    }

    /// Moves song `from` so it plays as song number `to` (places in `songs`). False when there's nothing to move.
    pub fn move_song(&mut self, from: usize, to: usize) -> bool {
        let songs = self.songs();
        let (Some(song), true) = (songs.get(from), to < songs.len() && to != from) else { return false };
        let block: Vec<Cue> = self.cues.drain(song.first..song.first + song.cues).collect();
        // Where the song that's now at `to` starts, once this one is out (after the last song when moving to the end).
        let left = self.songs();
        let at = left.get(to).map_or_else(|| left.last().map_or(self.cues.len(), |s| s.first + s.cues), |s| s.first);
        self.cues.splice(at..at, block);
        true
    }

    /// Gives song `song` another name (one nothing else has).
    pub fn rename_song(&mut self, song: usize, name: &str) {
        let Some(s) = self.songs().get(song).cloned() else { return };
        if name.trim() == s.name {
            return;
        }
        let name = self.free_song_name(name);
        for cue in &mut self.cues[s.first..s.first + s.cues] {
            cue.group.clone_from(&name);
        }
    }

    /// Takes song `song` out of the list with all its cues.
    pub fn remove_song(&mut self, song: usize) {
        if let Some(s) = self.songs().get(song) {
            self.cues.drain(s.first..s.first + s.cues);
        }
    }
}

impl Composition {
    /// What shows now, saved as a new song at the end of the set list. Returns its first cue's place.
    pub fn add_song(&mut self, name: &str) -> usize {
        let name = self.cues.free_song_name(name);
        let mut cue = self.record_cue("Start".into());
        cue.group = name;
        self.cues.cues.push(cue);
        self.cues.cues.len() - 1
    }

    /// What shows now, saved as another part at the end of song `song`. Returns the new cue's place.
    pub fn add_song_part(&mut self, song: usize) -> Option<usize> {
        let s = self.cues.songs().get(song).cloned()?;
        let mut cue = self.record_cue(format!("Part {}", s.cues + 1));
        cue.group = s.name;
        let at = s.first + s.cues;
        self.cues.cues.insert(at, cue);
        Some(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(groups: &[&str]) -> CueList {
        CueList { cues: groups.iter().enumerate().map(|(i, g)| Cue { id: i as u64 + 1, group: g.to_string(), ..Default::default() }).collect(), ..Default::default() }
    }

    fn ids(l: &CueList) -> Vec<u64> {
        l.cues.iter().map(|c| c.id).collect()
    }

    #[test]
    fn songs_are_the_cue_groups_in_order() {
        let l = list(&["", "Intro", "Intro", "Blue", "", "Red", "Red", "Red"]);
        let songs = l.songs();
        assert_eq!(songs.iter().map(|s| (s.name.as_str(), s.first, s.cues)).collect::<Vec<_>>(), vec![("Intro", 1, 2), ("Blue", 3, 1), ("Red", 5, 3)]);
        assert_eq!(l.song_at(2), Some(0));
        assert_eq!(l.song_at(4), None);
        assert_eq!(l.song_at(7), Some(2));
    }

    #[test]
    fn next_and_back_step_by_song() {
        let l = list(&["Intro", "Intro", "Blue", "", "Red", "Red"]);
        // Nothing has run: the first song. In a song: the one after it. In the last: none.
        assert_eq!(l.song_after(None), Some(0));
        assert_eq!(l.song_after(Some(0)), Some(1));
        assert_eq!(l.song_after(Some(1)), Some(1));
        assert_eq!(l.song_after(Some(3)), Some(2));
        assert_eq!(l.song_after(Some(5)), None);
        // Back: from a later part to this song's start, from its start to the song before.
        assert_eq!(l.song_before(Some(5)), Some(2));
        assert_eq!(l.song_before(Some(4)), Some(1));
        assert_eq!(l.song_before(Some(0)), None);
        assert_eq!(l.song_before(None), None);
        assert_eq!(list(&[]).song_after(None), None);
    }

    #[test]
    fn a_song_moves_with_all_its_parts() {
        let mut l = list(&["Intro", "Intro", "Blue", "Red", "Red"]);
        // The last song to the top.
        assert!(l.move_song(2, 0));
        assert_eq!(ids(&l), vec![4, 5, 1, 2, 3]);
        // The first song to the end.
        assert!(l.move_song(0, 2));
        assert_eq!(ids(&l), vec![1, 2, 3, 4, 5]);
        // One place down.
        assert!(l.move_song(0, 1));
        assert_eq!(ids(&l), vec![3, 1, 2, 4, 5]);
        // Nowhere to go.
        assert!(!l.move_song(1, 1));
        assert!(!l.move_song(0, 3));
        assert!(!l.move_song(7, 0));
        assert_eq!(l.songs().len(), 3);
    }

    #[test]
    fn cues_outside_songs_stay_where_they_are_when_a_song_leaves() {
        let mut l = list(&["", "Intro", "", "Blue"]);
        assert!(l.move_song(1, 0));
        assert_eq!(ids(&l), vec![1, 4, 2, 3]);
        l.remove_song(0);
        assert_eq!(ids(&l), vec![1, 2, 3]);
    }

    #[test]
    fn song_names_never_collide() {
        let mut l = list(&["Intro", "Blue", "Blue"]);
        assert_eq!(l.free_song_name("Red"), "Red");
        assert_eq!(l.free_song_name("Blue"), "Blue 2");
        assert_eq!(l.free_song_name("  "), "Song");
        l.rename_song(1, "Intro");
        assert_eq!(l.songs().iter().map(|s| s.name.clone()).collect::<Vec<_>>(), vec!["Intro", "Intro 2"]);
        // Its own name again changes nothing.
        l.rename_song(1, "Intro 2");
        assert_eq!(l.songs()[1].name, "Intro 2");
    }

    #[test]
    fn a_song_and_its_parts_are_recorded_from_what_shows() {
        let mut comp = Composition::default();
        assert_eq!(comp.add_song("Intro"), 0);
        assert_eq!(comp.add_song("Intro"), 1);
        assert_eq!(comp.add_song_part(0), Some(1));
        let songs = comp.cues.songs();
        assert_eq!(songs.iter().map(|s| (s.name.as_str(), s.cues)).collect::<Vec<_>>(), vec![("Intro", 2), ("Intro 2", 1)]);
        assert_eq!(comp.cues.cues[1].name, "Part 2");
        assert_eq!(comp.add_song_part(9), None);
    }
}
