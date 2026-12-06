//! Lining slices and masks up (owner, 2026-12-05: "align tools in the output so I can center an image or even a few
//! masks… and distribute them"). Works on each one's box (its points' extent, output space 0..1). One alone lines up
//! with the output; several line up with the box round all of them; distributing spaces three or more evenly. Locked
//! slices and masks that ride on a slice stay where they are.

use super::Mapping;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    CenterX,
    Right,
    Top,
    CenterY,
    Bottom,
    /// The whole selection to the middle of the output (both ways), keeping how they sit to each other.
    CenterOutput,
    /// Even gaps between them, left to right.
    DistributeX,
    /// Even gaps between them, top to bottom.
    DistributeY,
}

impl Align {
    pub const ALL: [Align; 9] = [Align::Left, Align::CenterX, Align::Right, Align::Top, Align::CenterY, Align::Bottom, Align::CenterOutput, Align::DistributeX, Align::DistributeY];

    pub fn name(self) -> &'static str {
        match self {
            Align::Left => "Align left edges",
            Align::CenterX => "Align centres (across)",
            Align::Right => "Align right edges",
            Align::Top => "Align top edges",
            Align::CenterY => "Align centres (up and down)",
            Align::Bottom => "Align bottom edges",
            Align::CenterOutput => "Centre in the output",
            Align::DistributeX => "Space evenly across",
            Align::DistributeY => "Space evenly up and down",
        }
    }
}

/// A box: left, top, right, bottom.
type Bx = [f32; 4];

fn bbox(points: &[[f32; 2]]) -> Option<Bx> {
    points.iter().fold(None, |b: Option<Bx>, p| Some(b.map_or([p[0], p[1], p[0], p[1]], |b| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])])))
}

impl Mapping {
    /// The box of slice or mask `id`, if it can be moved by the align tools.
    fn align_box(&self, id: u64) -> Option<Bx> {
        if let Some(s) = self.surfaces.iter().find(|s| s.id == id && !s.locked) {
            if s.model.is_some() {
                let c = s.center();
                return Some([c[0], c[1], c[0], c[1]]);
            }
            let pts: Vec<[f32; 2]> = match (&s.line, &s.mesh) {
                (Some(l), _) => l.points.clone(),
                (None, Some(m)) => m.points.clone(),
                _ => s.corners.to_vec(),
            };
            return bbox(&pts);
        }
        self.masks.iter().find(|m| m.id == id && m.attached.is_none() && !m.locked).and_then(|m| bbox(&m.points))
    }

    fn align_move(&mut self, id: u64, dx: f32, dy: f32) {
        if let Some(s) = self.surfaces.iter_mut().find(|s| s.id == id) {
            s.translate(dx, dy);
        } else if let Some(m) = self.masks.iter_mut().find(|m| m.id == id) {
            for p in &mut m.points {
                p[0] += dx;
                p[1] += dy;
            }
        }
    }

    /// Lines up slices and masks `ids` (see `Align`). Returns how many moved.
    pub fn align(&mut self, ids: &[u64], how: Align) -> usize {
        let items: Vec<(u64, Bx)> = ids.iter().filter_map(|id| self.align_box(*id).map(|b| (*id, b))).collect();
        if items.is_empty() {
            return 0;
        }
        let all = items.iter().fold(items[0].1, |a, (_, b)| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
        // One alone lines up with the output.
        let to = if items.len() == 1 { [0.0, 0.0, 1.0, 1.0] } else { all };
        let mut moves: Vec<(u64, f32, f32)> = Vec::new();
        match how {
            Align::Left | Align::CenterX | Align::Right | Align::Top | Align::CenterY | Align::Bottom => {
                for (id, b) in &items {
                    let (dx, dy) = match how {
                        Align::Left => (to[0] - b[0], 0.0),
                        Align::Right => (to[2] - b[2], 0.0),
                        Align::CenterX => ((to[0] + to[2] - b[0] - b[2]) / 2.0, 0.0),
                        Align::Top => (0.0, to[1] - b[1]),
                        Align::Bottom => (0.0, to[3] - b[3]),
                        _ => (0.0, (to[1] + to[3] - b[1] - b[3]) / 2.0),
                    };
                    moves.push((*id, dx, dy));
                }
            }
            Align::CenterOutput => {
                let (dx, dy) = (0.5 - (all[0] + all[2]) / 2.0, 0.5 - (all[1] + all[3]) / 2.0);
                moves.extend(items.iter().map(|(id, _)| (*id, dx, dy)));
            }
            Align::DistributeX | Align::DistributeY => {
                if items.len() < 3 {
                    return 0;
                }
                let (lo, hi) = if how == Align::DistributeX { (0, 2) } else { (1, 3) };
                let mut sorted = items.clone();
                sorted.sort_by(|a, b| (a.1[lo] + a.1[hi]).total_cmp(&(b.1[lo] + b.1[hi])));
                let first = sorted[0].1;
                let last = sorted[sorted.len() - 1].1;
                let sizes: f32 = sorted.iter().map(|(_, b)| b[hi] - b[lo]).sum();
                let gap = ((last[hi] - first[lo]) - sizes) / (sorted.len() - 1) as f32;
                let mut at = first[lo];
                for (id, b) in &sorted {
                    let d = at - b[lo];
                    moves.push(if how == Align::DistributeX { (*id, d, 0.0) } else { (*id, 0.0, d) });
                    at += (b[hi] - b[lo]) + gap;
                }
            }
        }
        let mut n = 0;
        for (id, dx, dy) in moves {
            if dx.abs() > 1e-7 || dy.abs() > 1e-7 {
                self.align_move(id, dx, dy);
                n += 1;
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::Align;
    use crate::mapping::{Mapping, Surface};

    fn quad(id: u64, x: f32, y: f32, w: f32, h: f32) -> Surface {
        Surface { id, corners: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]], ..Default::default() }
    }

    fn left_top(m: &Mapping, id: u64) -> [f32; 2] {
        m.surfaces.iter().find(|s| s.id == id).unwrap().corners[0]
    }

    #[test]
    fn one_slice_lines_up_with_the_output() {
        let mut m = Mapping::default();
        m.surfaces.push(quad(1, 0.1, 0.2, 0.2, 0.2));
        m.align(&[1], Align::CenterOutput);
        let p = left_top(&m, 1);
        assert!((p[0] - 0.4).abs() < 1e-6 && (p[1] - 0.4).abs() < 1e-6, "{p:?}");
        m.align(&[1], Align::Right);
        assert!((left_top(&m, 1)[0] - 0.8).abs() < 1e-6);
    }

    #[test]
    fn several_line_up_with_each_other_and_space_evenly() {
        let mut m = Mapping::default();
        m.surfaces.push(quad(1, 0.0, 0.1, 0.1, 0.1));
        m.surfaces.push(quad(2, 0.2, 0.3, 0.2, 0.1));
        m.surfaces.push(quad(3, 0.9, 0.5, 0.1, 0.1));
        m.align(&[1, 2, 3], Align::Top);
        assert!([1, 2, 3].iter().all(|id| (left_top(&m, *id)[1] - 0.1).abs() < 1e-6));
        m.align(&[1, 2, 3], Align::DistributeX);
        // Sizes 0.1 + 0.2 + 0.1 inside 0..1: gaps of 0.3.
        assert!((left_top(&m, 2)[0] - 0.4).abs() < 1e-6, "{:?}", left_top(&m, 2));
        assert!((left_top(&m, 3)[0] - 0.9).abs() < 1e-6 && left_top(&m, 1)[0].abs() < 1e-6, "the ends stay");
    }

    #[test]
    fn locked_slices_stay() {
        let mut m = Mapping::default();
        let mut s = quad(1, 0.1, 0.1, 0.1, 0.1);
        s.locked = true;
        m.surfaces.push(s);
        assert_eq!(m.align(&[1], Align::CenterOutput), 0);
    }
}
