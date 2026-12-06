//! Clip columns as a whole: deleting some (owner, 2026-12-05: "I don't want this many columns"). Every layer's clips
//! after a deleted column move left, and mappings that name a column or a clip slot follow them (those of a deleted
//! column go).

use crate::{Composition, ControlTarget};

impl Composition {
    /// Deletes clip columns `cols` (0-based) from every layer. At least one column stays. Returns how many went.
    pub fn delete_columns(&mut self, cols: &[usize]) -> usize {
        let mut cols: Vec<usize> = cols.iter().copied().filter(|c| *c < self.clip_columns).collect();
        cols.sort_unstable();
        cols.dedup();
        if cols.len() >= self.clip_columns {
            cols.truncate(self.clip_columns.saturating_sub(1));
        }
        if cols.is_empty() {
            return 0;
        }
        for l in &mut self.layers {
            for c in cols.iter().rev() {
                if *c < l.clips.len() {
                    l.clips.remove(*c);
                }
            }
        }
        // Where a column after the deleted ones lands now (None = it was deleted).
        let moved = |c: usize| (!cols.contains(&c)).then(|| c - cols.iter().filter(|d| **d < c).count());
        self.control_maps.retain_mut(|m| match &mut m.target {
            ControlTarget::TriggerColumn(c) | ControlTarget::TriggerClip { slot: c, .. } => match moved(*c) {
                Some(n) => {
                    *c = n;
                    true
                }
                None => false,
            },
            _ => true,
        });
        self.clip_columns -= cols.len();
        cols.len()
    }
}

#[cfg(test)]
mod tests {
    use crate::{Clip, Composition, ControlMap, ControlSource, ControlTarget, LayerState};

    #[test]
    fn deleting_columns_moves_the_rest_left_with_their_mappings() {
        let mut comp = Composition { clip_columns: 5, ..Default::default() };
        let mut l = LayerState { id: 3, ..Default::default() };
        l.clips = (0..5).map(|i| Clip { id: 100 + i, ..Default::default() }).collect();
        comp.layers.push(l);
        let key = |k: &str| ControlSource::Key { key: k.into() };
        comp.control_maps.push(ControlMap::new(key("a"), ControlTarget::TriggerColumn(1)));
        comp.control_maps.push(ControlMap::new(key("b"), ControlTarget::TriggerColumn(4)));
        comp.control_maps.push(ControlMap::new(key("c"), ControlTarget::TriggerClip { layer: 3, slot: 3 }));
        assert_eq!(comp.delete_columns(&[1, 2]), 2);
        assert_eq!(comp.clip_columns, 3);
        assert_eq!(comp.layers[0].clips.iter().map(|c| c.id).collect::<Vec<_>>(), [100, 103, 104]);
        let targets: Vec<_> = comp.control_maps.iter().map(|m| m.target.clone()).collect();
        assert_eq!(targets, [ControlTarget::TriggerColumn(2), ControlTarget::TriggerClip { layer: 3, slot: 1 }], "column 1's mapping went; the others moved left");
        assert_eq!(comp.delete_columns(&[0, 1, 2]), 2, "one column always stays");
        assert_eq!(comp.clip_columns, 1);
    }
}
