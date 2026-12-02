//! Several "only inside shows" masks on one picture are several windows: the picture shows inside any of them and
//! is dark everywhere else. Windows that don't touch were always drawn right (the output with a hole per window).
//! Windows that overlap, or sit one inside the other, were not: the holes crossed, and the picture came out with a
//! black wedge through the inner window (a user's two hexagons, one inside the other, 2026-12-02). Here the windows
//! are joined into one outline first, and the soft edges of joined windows fade only where no other window is clear.

use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;

use super::{Mask, around, fill, fill_with, inside};

type Ring = Vec<[f32; 2]>;

/// How near a point must be to a window's clear edge to count as on it (output widths: a third of a 4K pixel).
const ON_EDGE: f32 = 1e-4;

/// Everything the inverted masks `windows` (two or more) black out, each vertex (x, y, darkness, 0).
pub(super) fn windows_triangles(windows: &[&Mask]) -> Vec<[f32; 4]> {
    // Per window: where it's fully clear, where it's fully dark from, and its own soft-edge band.
    let parts: Vec<(Ring, Ring, Vec<[f32; 4]>)> = windows
        .iter()
        .filter_map(|m| {
            let (clear, dark) = m.edge_rings()?;
            let band = m.edge_parts().map(|(_, band)| band).unwrap_or_default();
            Some((clear, dark, band))
        })
        .collect();
    let joined: Vec<bool> = (0..parts.len()).map(|i| (0..parts.len()).any(|j| j != i && overlap(&parts[i].1, &parts[j].1))).collect();
    let mut out = Vec::new();
    if !joined.contains(&true) {
        // No two touch: the output with a hole per window, and each window's own soft edge (as it always was).
        let holes: Vec<&[[f32; 2]]> = parts.iter().map(|p| p.1.as_slice()).collect();
        out.extend(fill(&around(&holes), &holes, 1.0));
        out.extend(parts.into_iter().flat_map(|p| p.2));
        return out;
    }
    // The dark part: the output less every window, the windows joined where they meet.
    let darks: Vec<Ring> = parts.iter().map(|p| turned_one_way(&p.1)).collect();
    let holes: Vec<&[[f32; 2]]> = darks.iter().map(|d| d.as_slice()).collect();
    let rect = vec![around(&holes).to_vec()];
    for shape in rect.overlay(&darks, OverlayRule::Difference, FillRule::NonZero) {
        out.extend(filled(&shape, |_| 1.0));
    }
    // Soft edges. A window on its own keeps its band. Joined windows: between where any of them is clear and where
    // all of them are dark, the picture fades from the clear edge (0) to the dark one (1).
    let (mut clear, mut dark) = (Vec::new(), Vec::new());
    for (i, (c, d, band)) in parts.into_iter().enumerate() {
        if joined[i] {
            clear.push(turned_one_way(&c));
            dark.push(turned_one_way(&d));
        } else {
            out.extend(band);
        }
    }
    let on_clear_edge = |p: [f32; 2]| clear.iter().any(|ring| near_edge(ring, p) || inside(ring, p));
    for shape in dark.overlay(&clear, OverlayRule::Difference, FillRule::NonZero) {
        out.extend(filled(&shape, |p| if on_clear_edge(p) { 0.0 } else { 1.0 }));
    }
    out
}

/// One joined shape (its outline, then the holes in it) as triangles, each vertex's darkness asked of `darkness`.
fn filled(shape: &[Ring], darkness: impl Fn([f32; 2]) -> f32) -> Vec<[f32; 4]> {
    let Some((outer, holes)) = shape.split_first() else { return Vec::new() };
    let holes: Vec<&[[f32; 2]]> = holes.iter().map(|h| h.as_slice()).collect();
    fill_with(outer, &holes, darkness)
}

/// The ring going round the same way whichever way it was drawn (two rings going opposite ways would cancel where
/// they overlap instead of joining).
fn turned_one_way(ring: &[[f32; 2]]) -> Ring {
    let n = ring.len();
    let area: f32 = (0..n).map(|i| ring[i][0] * ring[(i + 1) % n][1] - ring[(i + 1) % n][0] * ring[i][1]).sum();
    if area < 0.0 { ring.iter().rev().copied().collect() } else { ring.to_vec() }
}

/// Do two outlines share any of the picture (they cross, or one holds the other)?
fn overlap(a: &[[f32; 2]], b: &[[f32; 2]]) -> bool {
    if a.len() < 3 || b.len() < 3 {
        return false;
    }
    let bounds = |r: &[[f32; 2]]| r.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
    let ((alo, ahi), (blo, bhi)) = (bounds(a), bounds(b));
    if alo[0] > bhi[0] || blo[0] > ahi[0] || alo[1] > bhi[1] || blo[1] > ahi[1] {
        return false;
    }
    if inside(b, a[0]) || inside(a, b[0]) {
        return true;
    }
    let side = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let cross = |p: [f32; 2], q: [f32; 2], r: [f32; 2], s: [f32; 2]| side(p, q, r) * side(p, q, s) <= 0.0 && side(r, s, p) * side(r, s, q) <= 0.0;
    (0..a.len()).any(|i| (0..b.len()).any(|j| cross(a[i], a[(i + 1) % a.len()], b[j], b[(j + 1) % b.len()])))
}

/// Is `p` on the ring's line (within `ON_EDGE`)?
fn near_edge(ring: &[[f32; 2]], p: [f32; 2]) -> bool {
    (0..ring.len()).any(|i| {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        let t = (((p[0] - a[0]) * ex + (p[1] - a[1]) * ey) / (ex * ex + ey * ey).max(1e-12)).clamp(0.0, 1.0);
        (p[0] - a[0] - ex * t).hypot(p[1] - a[1] - ey * t) < ON_EDGE
    })
}

#[cfg(test)]
mod tests {
    use super::super::masks_triangles;
    use super::*;

    fn hexagon(r: f32) -> Vec<[f32; 2]> {
        (0..6).map(|i| { let a = i as f32 * std::f32::consts::PI / 3.0; [0.5 + r * a.cos(), 0.5 + r * a.sin()] }).collect()
    }

    /// How dark the triangles leave `p` (0 = the picture shows, 1 = black), drawn one over the other as the pass does.
    fn darkness(tris: &[[f32; 4]], p: [f32; 2]) -> f32 {
        let mut light = 1.0;
        for t in tris.chunks_exact(3) {
            let s = |a: [f32; 4], b: [f32; 4]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            let (w2, w0, w1) = (s(t[0], t[1]), s(t[1], t[2]), s(t[2], t[0]));
            let area = w0 + w1 + w2;
            if area.abs() < 1e-12 || [w0, w1, w2].iter().any(|w| w * area < 0.0) {
                continue;
            }
            light *= 1.0 - (w0 * t[0][2] + w1 * t[1][2] + w2 * t[2][2]) / area;
        }
        1.0 - light
    }

    /// The user's two hexagons, one inside the other: both windows are whole (the inner one had a black wedge), and
    /// the outside is dark. Drawn in either order and either way round.
    #[test]
    fn a_window_inside_a_window_is_whole() {
        let outer = Mask { invert: true, points: hexagon(0.45), ..Default::default() };
        let inner = Mask { invert: true, points: hexagon(0.2), ..Default::default() };
        let backwards = Mask { points: inner.points.iter().rev().copied().collect(), ..inner.clone() };
        for masks in [[outer.clone(), inner.clone()], [inner.clone(), outer.clone()], [outer.clone(), backwards]] {
            let tris = masks_triangles(&masks);
            for k in 0..40 {
                for l in 0..40 {
                    let p = [0.0125 + k as f32 / 40.0, 0.0125 + l as f32 / 40.0];
                    let (in_outer, near) = (inside(&outer.points, p), near_any(&[&outer.points, &inner.points], p));
                    if near {
                        continue;
                    }
                    let d = darkness(&tris, p);
                    assert!((d - if in_outer { 0.0 } else { 1.0 }).abs() < 1e-3, "{p:?}: darkness {d}, inside the outer window: {in_outer}");
                }
            }
        }
    }

    fn near_any(rings: &[&Vec<[f32; 2]>], p: [f32; 2]) -> bool {
        rings.iter().any(|r| (0..r.len()).any(|i| {
            let (a, b) = (r[i], r[(i + 1) % r.len()]);
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let t = (((p[0] - a[0]) * ex + (p[1] - a[1]) * ey) / (ex * ex + ey * ey).max(1e-12)).clamp(0.0, 1.0);
            (p[0] - a[0] - ex * t).hypot(p[1] - a[1] - ey * t) < 0.01
        }))
    }

    /// Two windows that cross: the picture shows inside either, and nowhere else.
    #[test]
    fn windows_that_cross_are_joined() {
        let left = Mask { invert: true, points: vec![[0.1, 0.2], [0.6, 0.2], [0.6, 0.7], [0.1, 0.7]], ..Default::default() };
        let right = Mask { invert: true, points: vec![[0.4, 0.4], [0.9, 0.4], [0.9, 0.9], [0.4, 0.9]], ..Default::default() };
        // A third, on its own in a corner, with a soft edge.
        let alone = Mask { invert: true, feather: 0.02, points: vec![[0.75, 0.05], [0.95, 0.05], [0.95, 0.25], [0.75, 0.25]], ..Default::default() };
        let tris = masks_triangles(&[left.clone(), right.clone(), alone.clone()]);
        for (p, want) in [([0.2, 0.3], 0.0), ([0.8, 0.8], 0.0), ([0.5, 0.5], 0.0), ([0.2, 0.85], 1.0), ([0.8, 0.32], 1.0), ([0.03, 0.03], 1.0), ([0.85, 0.15], 0.0), ([0.7, 0.15], 1.0)] {
            let d = darkness(&tris, p);
            assert!((d - want).abs() < 1e-3, "{p:?}: darkness {d}, wanted {want}");
        }
    }

    /// Soft edges: a soft window inside a bigger one leaves no dark line round itself, and the bigger one still fades
    /// at its own edge.
    #[test]
    fn a_soft_window_inside_another_leaves_no_line() {
        let outer = Mask { invert: true, feather: 0.04, points: hexagon(0.4), ..Default::default() };
        let inner = Mask { invert: true, feather: 0.04, points: hexagon(0.2), ..Default::default() };
        let tris = masks_triangles(&[outer.clone(), inner.clone()]);
        // Along a line from the centre out to the right-hand corner (the hexagons' corner at angle 0).
        for k in 0..=36 {
            let x = 0.5 + k as f32 * 0.01;
            let d = darkness(&tris, [x, 0.5003]);
            assert!(d < 1e-3, "x {x}: clear all the way to the outer window's soft edge, darkness {d}");
        }
        let (fading, gone) = (darkness(&tris, [0.5 + 0.4, 0.5003]), darkness(&tris, [0.5 + 0.45, 0.5003]));
        assert!(fading > 0.2 && fading < 0.8, "half way through the outer soft edge: {fading}");
        assert!((gone - 1.0).abs() < 1e-3, "past it: {gone}");
    }

    /// Windows apart from each other are drawn exactly as before.
    #[test]
    fn windows_apart_are_as_they_were() {
        let left = Mask { invert: true, feather: 0.02, points: vec![[0.1, 0.1], [0.3, 0.1], [0.3, 0.3], [0.1, 0.3]], ..Default::default() };
        let right = Mask { invert: true, points: vec![[0.6, 0.1], [0.8, 0.1], [0.8, 0.3], [0.6, 0.3]], ..Default::default() };
        let parts: Vec<(Vec<[f32; 2]>, Vec<[f32; 4]>)> = [&left, &right].iter().filter_map(|m| m.edge_parts()).collect();
        let holes: Vec<&[[f32; 2]]> = parts.iter().map(|(h, _)| h.as_slice()).collect();
        let mut old = fill(&around(&holes), &holes, 1.0);
        old.extend(parts.iter().flat_map(|(_, band)| band.clone()));
        assert_eq!(masks_triangles(&[left, right]), old);
    }
}
