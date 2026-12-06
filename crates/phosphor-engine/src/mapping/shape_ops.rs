//! Whole-shape edits for slices and masks, MadMapper's way (owner, 2026-12-05: "I want what madmapper has"): its
//! box typed in exactly (X, Y, width, height), mirrored, and a mask made into a slice (the mask cut to that shape)
//! or a slice into a mask. Output space 0..1 throughout; masks riding on a slice are left to their slice.

use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;

use super::{Mapping, Mask, Surface, mask_to_output, output_to_mask};

/// How masks are combined into one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combine {
    /// Everything any of them covers.
    Join,
    /// The first picked, less the others.
    Subtract,
    /// Only where they all overlap.
    Intersect,
}

impl Combine {
    pub const ALL: [Combine; 3] = [Combine::Join, Combine::Subtract, Combine::Intersect];

    pub fn name(self) -> &'static str {
        match self {
            Combine::Join => "Join",
            Combine::Subtract => "Subtract",
            Combine::Intersect => "Intersect",
        }
    }
}

/// One outline with its holes as a single outline: each hole joined to the outline by a hairline cut (a keyhole),
/// so a mask (one outline) can hold it.
fn keyhole(shape: &[Vec<[f32; 2]>]) -> Vec<[f32; 2]> {
    let Some((outer, holes)) = shape.split_first() else { return Vec::new() };
    let mut ring = outer.clone();
    for hole in holes {
        if hole.is_empty() || ring.is_empty() {
            continue;
        }
        // The closest pair of points between the outline so far and the hole.
        let (mut best, mut bi, mut bj) = (f32::MAX, 0, 0);
        for (i, a) in ring.iter().enumerate() {
            for (j, b) in hole.iter().enumerate() {
                let d = (a[0] - b[0]).hypot(a[1] - b[1]);
                if d < best {
                    (best, bi, bj) = (d, i, j);
                }
            }
        }
        // Out along the cut, round the hole, back along the cut.
        let mut round: Vec<[f32; 2]> = (0..=hole.len()).map(|k| hole[(bj + k) % hole.len()]).collect();
        round.push(ring[bi]);
        ring.splice(bi + 1..bi + 1, round);
    }
    ring
}

/// A box: x, y, width, height (output space 0..1).
pub type ShapeBox = [f32; 4];

fn bounds(points: impl Iterator<Item = [f32; 2]>) -> Option<ShapeBox> {
    let mut b: Option<[f32; 4]> = None;
    for p in points {
        b = Some(b.map_or([p[0], p[1], p[0], p[1]], |b| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]));
    }
    b.map(|b| [b[0], b[1], b[2] - b[0], b[3] - b[1]])
}

/// Every point a slice's shape is made of (corners, mesh, line), for moving them all together.
fn surface_points(s: &mut Surface) -> Vec<&mut [f32; 2]> {
    s.corners.iter_mut().chain(s.mesh.iter_mut().flat_map(|m| m.points.iter_mut())).chain(s.line.iter_mut().flat_map(|l| l.points.iter_mut())).collect()
}

/// The points that make the slice's shape as you see it (mesh / line / corners).
fn shown_points(s: &Surface) -> Vec<[f32; 2]> {
    match (&s.line, &s.mesh) {
        (Some(l), _) => l.points.clone(),
        (None, Some(m)) => m.points.clone(),
        _ => s.corners.to_vec(),
    }
}

impl Mapping {
    /// The slices as they show (moved by their Transforms; `aspect` = the output's width per height): where a mask
    /// riding on one is seen.
    fn shown_surfaces(&self, aspect: f32) -> Vec<Surface> {
        self.surfaces
            .iter()
            .map(|s| {
                let mut c = s.clone();
                let t = std::mem::take(&mut c.transform);
                t.apply(&mut c, &crate::ModInputs::default(), aspect);
                c
            })
            .collect()
    }

    /// Mask `id`'s points where they show on the output.
    fn mask_shown(&self, id: u64, aspect: f32) -> Option<Vec<[f32; 2]>> {
        let m = self.masks.iter().find(|m| m.id == id)?;
        if m.attached.is_none() {
            return Some(m.points.clone());
        }
        let shown = self.shown_surfaces(aspect);
        Some(m.points.iter().map(|p| mask_to_output(&shown, m, *p)).collect())
    }

    /// Puts mask `id`'s points back from where they show (`out`), into its own space (a slice's square when it rides
    /// on one).
    fn set_mask_shown(&mut self, id: u64, out: Vec<[f32; 2]>, aspect: f32) {
        let shown = self.shown_surfaces(aspect);
        if let Some(m) = self.masks.iter_mut().find(|m| m.id == id) {
            let pts: Vec<[f32; 2]> = out.iter().map(|p| output_to_mask(&shown, m, *p)).collect();
            m.points = pts;
        }
    }

    /// The box of slice or mask `id` where it shows (`aspect` = the output's width per height).
    pub fn shape_box(&self, id: u64, aspect: f32) -> Option<ShapeBox> {
        if let Some(s) = self.surfaces.iter().find(|s| s.id == id && s.model.is_none()) {
            return bounds(shown_points(s).into_iter());
        }
        self.mask_shown(id, aspect).and_then(|p| bounds(p.into_iter()))
    }

    /// Moves and sizes slice or (free) mask `id` so its box is `to` (a side of 0 keeps that side's size). Locked
    /// ones stay. True when it changed.
    pub fn set_shape_box(&mut self, id: u64, to: ShapeBox, aspect: f32) -> bool {
        let Some(b) = self.shape_box(id, aspect) else { return false };
        let sx = if b[2] > 1e-6 && to[2] > 1e-6 { to[2] / b[2] } else { 1.0 };
        let sy = if b[3] > 1e-6 && to[3] > 1e-6 { to[3] / b[3] } else { 1.0 };
        let map = |p: &mut [f32; 2]| {
            p[0] = to[0] + (p[0] - b[0]) * sx;
            p[1] = to[1] + (p[1] - b[1]) * sy;
        };
        if let Some(s) = self.surfaces.iter_mut().find(|s| s.id == id) {
            if s.locked {
                return false;
            }
            surface_points(s).into_iter().for_each(map);
            return true;
        }
        if self.masks.iter().any(|m| m.id == id && !m.locked) {
            let Some(mut out) = self.mask_shown(id, aspect) else { return false };
            out.iter_mut().for_each(map);
            self.set_mask_shown(id, out, aspect);
            if let Some(m) = self.masks.iter_mut().find(|m| m.id == id && m.attached.is_none()) {
                for h in m.handles.iter_mut().flatten() {
                    h[0] *= sx;
                    h[1] *= sy;
                }
            }
            return true;
        }
        false
    }

    /// Mirrors slice or (free) mask `id` in its own box: left-right (`across`) or top-bottom. A slice's picture stays
    /// the right way round (only its shape flips). True when it changed.
    pub fn mirror_shape(&mut self, id: u64, across: bool, aspect: f32) -> bool {
        let Some(b) = self.shape_box(id, aspect) else { return false };
        let flip = |p: &mut [f32; 2]| {
            if across {
                p[0] = 2.0 * b[0] + b[2] - p[0];
            } else {
                p[1] = 2.0 * b[1] + b[3] - p[1];
            }
        };
        if let Some(s) = self.surfaces.iter_mut().find(|s| s.id == id) {
            if s.locked {
                return false;
            }
            surface_points(s).into_iter().for_each(flip);
            // Corners back in their places (top-left first, clockwise), so the picture isn't mirrored with it.
            s.corners = if across { [s.corners[1], s.corners[0], s.corners[3], s.corners[2]] } else { [s.corners[3], s.corners[2], s.corners[1], s.corners[0]] };
            if let Some(m) = &mut s.mesh {
                let (c, r) = (m.cols as usize, m.rows as usize);
                if c * r == m.points.len() {
                    let old = m.points.clone();
                    for y in 0..r {
                        for x in 0..c {
                            let (sx, sy) = if across { (c - 1 - x, y) } else { (x, r - 1 - y) };
                            m.points[y * c + x] = old[sy * c + sx];
                        }
                    }
                }
            }
            return true;
        }
        if self.masks.iter().any(|m| m.id == id && !m.locked) {
            let Some(mut out) = self.mask_shown(id, aspect) else { return false };
            out.iter_mut().for_each(flip);
            self.set_mask_shown(id, out, aspect);
            let Some(m) = self.masks.iter_mut().find(|m| m.id == id) else { return false };
            for h in m.handles.iter_mut().flatten() {
                if across {
                    h[0] = -h[0];
                } else {
                    h[1] = -h[1];
                }
            }
            return true;
        }
        false
    }

    /// A slice the size of mask `mask`'s box, with the mask riding on it cutting it to that shape (only the inside
    /// shows): a shaped slice. `new_id` = the slice's id. Returns it.
    pub fn slice_from_mask(&mut self, mask: u64, new_id: u64, aspect: f32) -> Option<u64> {
        let shown = self.shown_surfaces(aspect);
        let m = self.masks.iter().find(|m| m.id == mask)?.placed(&shown);
        let b = bounds(m.points.iter().copied()).filter(|b| b[2] > 1e-4 && b[3] > 1e-4)?;
        let name = format!("{} (slice)", m.name);
        let group = self.masks.iter().find(|x| x.id == mask).and_then(|x| x.group);
        let s = self.add_surface(new_id);
        s.name = name;
        s.corners = [[b[0], b[1]], [b[0] + b[2], b[1]], [b[0] + b[2], b[1] + b[3]], [b[0], b[1] + b[3]]];
        s.input_from_place();
        s.group = group;
        let into = |p: [f32; 2]| [(p[0] - b[0]) / b[2], (p[1] - b[1]) / b[3]];
        let mm = self.masks.iter_mut().find(|x| x.id == mask)?;
        mm.points = m.points.iter().map(|p| into(*p)).collect();
        mm.handles = m.handles.iter().map(|h| h.map(|h| [h[0] / b[2], h[1] / b[3]])).collect();
        mm.attached = Some(new_id);
        mm.invert = true;
        Some(new_id)
    }

    /// A mask with slice `slice`'s outline (`new_id`). Returns it.
    pub fn mask_from_slice(&mut self, slice: u64, new_id: u64) -> Option<u64> {
        let s = self.surfaces.iter().find(|s| s.id == slice && s.model.is_none() && s.line.is_none())?;
        let points = s.outline(8);
        let (name, group) = (format!("{} (mask)", s.name), s.group);
        if points.len() < 3 {
            return None;
        }
        self.masks.push(Mask { id: new_id, name, points, group, ..Default::default() });
        Some(new_id)
    }
}

impl Mapping {
    /// Combines masks `ids` (`first` = the one the others are taken from for Subtract) into new masks (one per
    /// separate piece; holes kept as keyholes), which take the first one's settings; the originals go. `new_id` gives
    /// ids. Returns the new masks' ids (empty: nothing to combine).
    pub fn combine_masks(&mut self, ids: &[u64], first: u64, how: Combine, aspect: f32, mut new_id: impl FnMut() -> u64) -> Vec<u64> {
        let shown = self.shown_surfaces(aspect);
        let mut order: Vec<u64> = ids.iter().copied().filter(|id| self.masks.iter().any(|m| m.id == *id)).collect();
        if let Some(k) = order.iter().position(|id| *id == first) {
            order.remove(k);
            order.insert(0, first);
        }
        if order.len() < 2 {
            return Vec::new();
        }
        let rings: Vec<Vec<[f32; 2]>> = order.iter().filter_map(|id| self.masks.iter().find(|m| m.id == *id)).map(|m| m.placed(&shown).outline()).filter(|r| r.len() >= 3).collect();
        if rings.len() < 2 {
            return Vec::new();
        }
        let shapes: Vec<Vec<Vec<[f32; 2]>>> = match how {
            Combine::Join => rings[..1].to_vec().overlay(&rings[1..].to_vec(), OverlayRule::Union, FillRule::NonZero),
            Combine::Subtract => rings[..1].to_vec().overlay(&rings[1..].to_vec(), OverlayRule::Difference, FillRule::NonZero),
            Combine::Intersect => {
                let mut acc = vec![vec![rings[0].clone()]];
                for r in &rings[1..] {
                    let subj: Vec<Vec<[f32; 2]>> = acc.iter().flatten().cloned().collect();
                    acc = subj.overlay(&vec![r.clone()], OverlayRule::Intersect, FillRule::NonZero);
                }
                acc
            }
        };
        let pieces: Vec<Vec<[f32; 2]>> = shapes.iter().map(|sh| keyhole(sh)).filter(|r| r.len() >= 3).collect();
        if pieces.is_empty() {
            return Vec::new();
        }
        let Some(template) = self.masks.iter().find(|m| m.id == first).cloned() else { return Vec::new() };
        let at = self.masks.iter().position(|m| m.id == first).unwrap_or(self.masks.len());
        self.masks.retain(|m| !order.contains(&m.id));
        let mut made = Vec::new();
        for (k, points) in pieces.into_iter().enumerate() {
            let id = new_id();
            let name = if k == 0 { format!("{} ({})", template.name, how.name().to_lowercase()) } else { format!("{} ({} {})", template.name, how.name().to_lowercase(), k + 1) };
            let m = Mask { id, name, points, smooth: false, corners: Vec::new(), handles: Vec::new(), attached: None, transform: Default::default(), ..template.clone() };
            self.masks.insert((at + k).min(self.masks.len()), m);
            made.push(id);
        }
        made
    }
}

#[cfg(test)]
mod tests {
    use crate::mapping::{Mapping, Mask, Surface};

    fn square(id: u64, x: f32, y: f32, w: f32) -> Mask {
        Mask { id, points: vec![[x, y], [x + w, y], [x + w, y + w], [x, y + w]], ..Default::default() }
    }

    fn area(p: &[[f32; 2]]) -> f32 {
        let n = p.len();
        (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1]).sum::<f32>().abs() / 2.0
    }

    #[test]
    fn masks_join_subtract_and_intersect() {
        use super::Combine;
        let two = || {
            let mut m = Mapping::default();
            m.masks.push(square(1, 0.0, 0.0, 0.4));
            m.masks.push(square(2, 0.2, 0.2, 0.4));
            m
        };
        let mut next = 100;
        let mut m = two();
        let made = m.combine_masks(&[1, 2], 1, Combine::Join, 1.0, || { next += 1; next });
        assert_eq!(made.len(), 1);
        assert_eq!(m.masks.len(), 1, "the originals went");
        assert!((area(&m.masks[0].points) - (0.16 + 0.16 - 0.04)).abs() < 1e-3, "{}", area(&m.masks[0].points));
        let mut m = two();
        m.combine_masks(&[1, 2], 1, Combine::Subtract, 1.0, || { next += 1; next });
        assert!((area(&m.masks[0].points) - 0.12).abs() < 1e-3);
        let mut m = two();
        m.combine_masks(&[1, 2], 1, Combine::Intersect, 1.0, || { next += 1; next });
        assert!((area(&m.masks[0].points) - 0.04).abs() < 1e-3);
        // A hole: a small square taken out of the middle of a big one stays one mask (a keyhole) with the hole's area gone.
        let mut m = Mapping::default();
        m.masks.push(square(1, 0.0, 0.0, 1.0));
        m.masks.push(square(2, 0.4, 0.4, 0.2));
        let made = m.combine_masks(&[1, 2], 1, Combine::Subtract, 1.0, || { next += 1; next });
        assert_eq!(made.len(), 1);
        let tri = m.mask_triangles();
        // What it blacks out: the big square less the hole (0.96), not the whole square.
        let covered: f32 = tri.chunks(3).filter(|t| t.len() == 3).map(|t| ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])).abs() / 2.0).sum();
        assert!((covered - 0.96).abs() < 0.01, "covered {covered}");
    }

    fn quad(id: u64, x: f32, y: f32, w: f32, h: f32) -> Surface {
        Surface { id, corners: [[x, y], [x + w, y], [x + w, y + h], [x, y + h]], ..Default::default() }
    }

    #[test]
    fn a_box_is_typed_in_exactly() {
        let mut m = Mapping::default();
        m.surfaces.push(quad(1, 0.1, 0.1, 0.2, 0.2));
        assert!(m.set_shape_box(1, [0.5, 0.25, 0.4, 0.5], 1.0));
        let b = m.shape_box(1, 1.0).unwrap();
        for (a, e) in b.iter().zip([0.5, 0.25, 0.4, 0.5]) {
            assert!((a - e).abs() < 1e-6, "{b:?}");
        }
    }

    #[test]
    fn mirroring_flips_the_shape_and_keeps_the_picture_upright() {
        let mut m = Mapping::default();
        let mut s = quad(1, 0.1, 0.1, 0.4, 0.2);
        s.corners[1] = [0.6, 0.0]; // top-right pulled out
        m.surfaces.push(s);
        assert!(m.mirror_shape(1, true, 1.0));
        let c = m.surfaces[0].corners;
        assert!((c[0][0] - 0.1).abs() < 1e-5 && c[0][1].abs() < 1e-6, "the pulled corner is now top-left: {c:?}");
        assert!(c[0][0] < c[1][0], "corner 0 is still the left one");
    }

    #[test]
    fn a_mask_becomes_a_shaped_slice() {
        let mut m = Mapping::default();
        m.masks.push(Mask { id: 5, points: vec![[0.2, 0.2], [0.6, 0.2], [0.4, 0.6]], ..Default::default() });
        assert_eq!(m.slice_from_mask(5, 9, 1.0), Some(9));
        let s = m.surfaces.iter().find(|s| s.id == 9).unwrap();
        assert_eq!(s.corners[0], [0.2, 0.2]);
        let mk = &m.masks[0];
        assert_eq!(mk.attached, Some(9));
        assert!(mk.invert, "only the inside shows");
        let placed = mk.placed(&m.surfaces);
        assert!((placed.points[2][0] - 0.4).abs() < 1e-5 && (placed.points[2][1] - 0.6).abs() < 1e-5, "{:?}", placed.points);
        assert_eq!(m.mask_from_slice(9, 11), Some(11));
        assert!(m.masks.iter().any(|x| x.id == 11 && x.points.len() >= 4));
        // The mask riding on its new slice: sized and mirrored where it shows.
        assert!(m.set_shape_box(5, [0.1, 0.1, 0.2, 0.2], 1.0));
        let b = m.shape_box(5, 1.0).unwrap();
        assert!((b[0] - 0.1).abs() < 1e-4 && (b[2] - 0.2).abs() < 1e-4, "{b:?}");
        assert!(m.mirror_shape(5, true, 1.0));
    }
}
