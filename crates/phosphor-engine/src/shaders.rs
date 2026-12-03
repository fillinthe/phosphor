//! Built-in effect and generator catalog. Each entry maps to a WGSL fragment entry point
//! in `shaders/effects.wgsl` or `shaders/generators.wgsl`; parameters land in `u.p[..]`.

/// Floats a shader can take: 11 of the 12 uniform vec4s (the last is reserved).
pub const MAX_PARAMS: usize = 60;

#[derive(Clone, Copy, Debug)]
pub struct Param {
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    /// A menu: the name of each whole number from `min` up (ISF "long" inputs, the LUT mixer's LUTs). Empty = a slider.
    pub labels: &'static [&'static str],
}

const fn p(name: &'static str, min: f32, max: f32, default: f32) -> Param {
    Param { name, min, max, default, labels: &[] }
}

impl Param {
    /// A plain slider parameter.
    pub const fn new(name: &'static str, min: f32, max: f32, default: f32) -> Param {
        p(name, min, max, default)
    }

    /// The menu entry a value picks (None for sliders).
    pub fn label_of(&self, v: f32) -> Option<&'static str> {
        let i = (v - self.min).round();
        (i >= 0.0).then(|| self.labels.get(i as usize).copied()).flatten()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ShaderDesc {
    pub id: &'static str,
    pub name: &'static str,
    pub entry: &'static str,
    pub params: &'static [Param],
}

impl ShaderDesc {
    pub fn defaults(&self) -> Vec<f32> {
        self.params.iter().map(|p| p.default).collect()
    }
}

/// A shader's point settings (ISF point2D: a "Name X" slider followed by its "Name Y"), as (x index, y index).
pub fn point_pairs(params: &[Param]) -> Vec<(usize, usize)> {
    params
        .windows(2)
        .enumerate()
        .filter_map(|(i, w)| {
            let (x, y) = (w[0].name.strip_suffix(" X")?, w[1].name.strip_suffix(" Y")?);
            (x == y && w[0].labels.is_empty()).then_some((i, i + 1))
        })
        .collect()
}

/// Puts every point setting of `params` at `uv` (0..1 across the picture, top-left origin; shaders count Y upward).
pub fn set_points(params: &[Param], values: &mut Vec<f32>, uv: [f32; 2]) -> bool {
    let pairs = point_pairs(params);
    while values.len() < params.len() {
        values.push(params[values.len()].default);
    }
    for &(x, y) in &pairs {
        let (px, py) = (&params[x], &params[y]);
        values[x] = px.min + uv[0].clamp(0.0, 1.0) * (px.max - px.min);
        values[y] = py.min + (1.0 - uv[1].clamp(0.0, 1.0)) * (py.max - py.min);
    }
    !pairs.is_empty()
}

/// Holds (or lets go of) every "Mouse down" setting of `params` (Shadertoy's iMouse button).
pub fn set_mouse_down(params: &[Param], values: &mut Vec<f32>, down: bool) {
    while values.len() < params.len() {
        values.push(params[values.len()].default);
    }
    for (i, p) in params.iter().enumerate().filter(|(_, p)| p.name == "Mouse down") {
        values[i] = if down { p.max } else { p.min };
    }
}

#[cfg(test)]
mod point_tests {
    use super::*;

    #[test]
    fn points_follow_the_mouse() {
        let params = [p("Amount", 0.0, 1.0, 0.5), p("Center X", 0.0, 1.0, 0.5), p("Center Y", 0.0, 1.0, 0.5), p("Size X", 0.0, 2.0, 1.0)];
        assert_eq!(point_pairs(&params), vec![(1, 2)]);
        let mut v = vec![0.3];
        assert!(set_points(&params, &mut v, [0.25, 0.25]));
        assert_eq!(v, vec![0.3, 0.25, 0.75, 1.0], "Y counts up; the rest keep their defaults");
    }
}

pub const EFFECTS: &[ShaderDesc] = &[
    ShaderDesc { id: "invert", name: "Invert", entry: "fx_invert", params: &[p("Amount", 0.0, 1.0, 1.0)] },
    ShaderDesc {
        id: "color_adjust",
        name: "Color Adjust",
        entry: "fx_color_adjust",
        params: &[
            p("Hue", -0.5, 0.5, 0.08),
            p("Saturation", 0.0, 2.0, 1.5),
            p("Brightness", -1.0, 1.0, 0.0),
            p("Contrast", 0.0, 2.0, 1.0),
        ],
    },
    ShaderDesc {
        id: "rgb_shift",
        name: "RGB Shift",
        entry: "fx_rgb_shift",
        params: &[p("Amount", 0.0, 0.1, 0.01), p("Angle", 0.0, 1.0, 0.0)],
    },
    ShaderDesc {
        id: "kaleidoscope",
        name: "Kaleidoscope",
        entry: "fx_kaleidoscope",
        params: &[p("Segments", 2.0, 16.0, 6.0), p("Rotation", 0.0, 1.0, 0.0), p("Zoom", 0.25, 4.0, 1.0)],
    },
    ShaderDesc {
        id: "view_360",
        name: "360 View",
        entry: "fx_view_360",
        params: &[p("Turn", 0.0, 1.0, 0.0), p("Tilt", -1.0, 1.0, 0.0), p("Field of view", 10.0, 170.0, 90.0), p("Spin", -2.0, 2.0, 0.0)],
    },
    ShaderDesc {
        id: "color_match",
        name: "Color Match",
        entry: "fx_color_match",
        params: &[p("Gain R", 0.0, 4.0, 1.0), p("Gain G", 0.0, 4.0, 1.0), p("Gain B", 0.0, 4.0, 1.0), p("Offset R", -1.0, 1.0, 0.0), p("Offset G", -1.0, 1.0, 0.0), p("Offset B", -1.0, 1.0, 0.0)],
    },
    ShaderDesc {
        id: "palette",
        name: "Palette",
        entry: "fx_palette",
        params: &[
            p("Color 1 R", 0.0, 1.0, 0.05), p("Color 1 G", 0.0, 1.0, 0.05), p("Color 1 B", 0.0, 1.0, 0.1),
            p("Color 2 R", 0.0, 1.0, 0.35), p("Color 2 G", 0.0, 1.0, 0.1), p("Color 2 B", 0.0, 1.0, 0.45),
            p("Color 3 R", 0.0, 1.0, 0.9), p("Color 3 G", 0.0, 1.0, 0.3), p("Color 3 B", 0.0, 1.0, 0.4),
            p("Color 4 R", 0.0, 1.0, 1.0), p("Color 4 G", 0.0, 1.0, 0.75), p("Color 4 B", 0.0, 1.0, 0.3),
            p("Color 5 R", 0.0, 1.0, 0.4), p("Color 5 G", 0.0, 1.0, 0.9), p("Color 5 B", 0.0, 1.0, 0.8),
            p("Color 6 R", 0.0, 1.0, 0.98), p("Color 6 G", 0.0, 1.0, 0.97), p("Color 6 B", 0.0, 1.0, 0.9),
            p("Colors", 2.0, 6.0, 6.0),
            p("Amount", 0.0, 1.0, 1.0),
        ],
    },
    ShaderDesc { id: "pixelate", name: "Pixelate", entry: "fx_pixelate", params: &[p("Cell Size", 1.0, 128.0, 16.0)] },
    ShaderDesc {
        id: "hide_face",
        name: "Hide Face",
        entry: "fx_hide_face",
        params: &[p("X", 0.0, 1.0, 0.5), p("Y", 0.0, 1.0, 0.5), p("Size", 0.0, 1.0, 0.3), p("Found", 0.0, 1.0, 1.0), Param { name: "Style", min: 0.0, max: 2.0, default: 0.0, labels: &["Pixelate", "Blur", "Black"] }, p("Cells", 4.0, 64.0, 24.0)],
    },
    ShaderDesc { id: "mirror", name: "Mirror", entry: "fx_mirror", params: &[Param { name: "Mode", min: 0.0, max: 2.0, default: 0.0, labels: &["Left / right", "Top / bottom", "Both (quarters)"] }] },
    ShaderDesc { id: "posterize", name: "Posterize", entry: "fx_posterize", params: &[p("Levels", 2.0, 16.0, 4.0)] },
    ShaderDesc {
        id: "edges",
        name: "Edge Detect",
        entry: "fx_edges",
        params: &[p("Strength", 0.0, 8.0, 2.0), p("Mix", 0.0, 1.0, 1.0)],
    },
    ShaderDesc {
        id: "zoom_rotate",
        name: "Zoom / Rotate",
        entry: "fx_zoom_rotate",
        params: &[p("Zoom", 0.25, 4.0, 1.4), p("Rotate", -1.0, 1.0, 0.0), p("Spin", -2.0, 2.0, 0.15)],
    },
    // Moves, scales, turns and flips the whole picture: on MASTER the whole output, on a group or layer that part
    // (owner, 2026-11-14: "transform as an effect I can add to master"). Outside the moved picture is see-through.
    ShaderDesc {
        id: "transform",
        name: "Transform",
        entry: "fx_transform",
        params: &[
            p("Move X", -1.0, 1.0, 0.0),
            p("Move Y", -1.0, 1.0, 0.0),
            p("Scale", 0.05, 4.0, 1.0),
            p("Scale X", 0.05, 4.0, 1.0),
            p("Scale Y", 0.05, 4.0, 1.0),
            p("Rotate", -180.0, 180.0, 0.0),
            Param { name: "Flip X", min: 0.0, max: 1.0, default: 0.0, labels: &["Off", "On"] },
            Param { name: "Flip Y", min: 0.0, max: 1.0, default: 0.0, labels: &["Off", "On"] },
        ],
    },
    ShaderDesc {
        id: "wave",
        name: "Wave Warp",
        entry: "fx_wave",
        params: &[p("Amplitude", 0.0, 0.1, 0.02), p("Frequency", 1.0, 50.0, 10.0), p("Speed", 0.0, 10.0, 2.0)],
    },
    ShaderDesc {
        id: "threshold",
        name: "Threshold",
        entry: "fx_threshold",
        params: &[p("Level", 0.0, 1.0, 0.5), p("Softness", 0.0, 0.5, 0.05)],
    },
    ShaderDesc {
        id: "rutt_etra",
        name: "Rutt-Etra",
        entry: "fs_rutt",
        params: &[
            p("Scanlines", 4.0, 400.0, 120.0),
            p("Points per line", 8.0, 512.0, 240.0),
            p("Extrude", 0.0, 2.0, 0.5),
            p("Rotate X", -1.0, 1.0, 0.0),
            p("Rotate Y", -1.0, 1.0, 0.0),
            p("Zoom", 0.25, 4.0, 1.0),
            p("Line width", 1.0, 8.0, 2.0),
            p("Brightness", 0.0, 3.0, 1.2),
            p("Source color", 0.0, 1.0, 0.6),
            p("Perspective", 0.0, 2.0, 0.6),
            Param { name: "Draw", min: 0.0, max: 3.0, default: 0.0, labels: &["Lines", "Mesh", "Triangles", "Dots"] },
            Param { name: "Displace by", min: 0.0, max: 1.0, default: 0.0, labels: &["Brightness", "Color (RGB)"] },
            p("Displace from layer #", 0.0, 16.0, 0.0),
            p("Lighting", 0.0, 1.0, 0.0),
        ],
    },
    ShaderDesc {
        id: "rutt_etra_points",
        name: "Rutt-Etra Points",
        entry: "fs_rutt_points",
        params: &[
            p("Rows", 4.0, 400.0, 120.0),
            p("Points per row", 8.0, 512.0, 240.0),
            p("Extrude", 0.0, 2.0, 0.5),
            p("Rotate X", -1.0, 1.0, 0.0),
            p("Rotate Y", -1.0, 1.0, 0.0),
            p("Zoom", 0.25, 4.0, 1.0),
            p("Point size", 1.0, 8.0, 2.0),
            p("Brightness", 0.0, 3.0, 1.5),
            p("Source color", 0.0, 1.0, 0.8),
            p("Perspective", 0.0, 2.0, 0.6),
            p("(unused)", 0.0, 0.0, 0.0),
            Param { name: "Displace by", min: 0.0, max: 1.0, default: 0.0, labels: &["Brightness", "Color (RGB)"] },
            p("Displace from layer #", 0.0, 16.0, 0.0),
            p("Lighting", 0.0, 1.0, 0.0),
        ],
    },
    ShaderDesc {
        id: "pts_relief",
        name: "Points: Relief",
        entry: "fx_pts_relief",
        params: &[p("Depth", -1.0, 1.0, 0.3), p("Threshold", 0.0, 1.0, 0.0), Param { name: "Place", min: 0.0, max: 1.0, default: 0.0, labels: &["By brightness", "By color (RGB as XYZ)"] }],
    },
    ShaderDesc {
        id: "pts_move",
        name: "Points: Move",
        entry: "fx_pts_move",
        params: &[
            p("Move X", -1.0, 1.0, 0.0),
            p("Move Y", -1.0, 1.0, 0.0),
            p("Move Z", -1.0, 1.0, 0.0),
            p("Turn X", -1.0, 1.0, 0.0),
            p("Turn Y", -1.0, 1.0, 0.0),
            p("Turn Z", -1.0, 1.0, 0.0),
            p("Size", 0.0, 4.0, 1.0),
            p("Wobble", 0.0, 1.0, 0.0),
            p("Wobble size", 0.5, 8.0, 2.0),
            p("Wobble speed", 0.0, 4.0, 1.0),
        ],
    },
    ShaderDesc {
        id: "pts_particles",
        name: "Points: Particles",
        entry: "fx_pts_particles",
        params: &[p("Speed", 0.0, 2.0, 0.5), p("Gravity", -2.0, 2.0, -0.3), p("Wind", -1.0, 1.0, 0.0), p("Swirl", 0.0, 2.0, 0.5), p("Life (seconds)", 0.2, 10.0, 3.0), p("Spread", 0.0, 1.0, 0.1)],
    },
    ShaderDesc {
        id: "pts_dots",
        name: "Points: Dots",
        entry: "fs_pts_dots",
        params: &[
            p("Points", 100.0, 250_000.0, 20_000.0),
            p("Size (px)", 0.5, 24.0, 3.0),
            p("Brightness", 0.0, 3.0, 1.0),
            p("Distance", 0.6, 6.0, 1.6),
            p("Lens (degrees)", 10.0, 120.0, 50.0),
            p("Turn X", -1.0, 1.0, 0.0),
            p("Turn Y", -1.0, 1.0, 0.0),
            p("Turn Z", -1.0, 1.0, 0.0),
            p("From the picture", 0.0, 1.0, 1.0),
            p("Tint", 0.0, 1.0, 0.0),
            p("Shade", 0.0, 1.0, 0.0),
            p("Fog", 0.0, 1.0, 0.0),
            p("Soft edge", 0.02, 1.0, 0.5),
            Param { name: "Read", min: 0.0, max: 1.0, default: 0.0, labels: &["As a grid", "In order (a model)"] },
        ],
    },
    ShaderDesc {
        id: "pts_lines",
        name: "Points: Lines",
        entry: "fs_pts_lines",
        params: &[
            p("Points", 100.0, 250_000.0, 20_000.0),
            p("Size (px)", 0.5, 24.0, 3.0),
            p("Brightness", 0.0, 3.0, 1.0),
            p("Distance", 0.6, 6.0, 1.6),
            p("Lens (degrees)", 10.0, 120.0, 50.0),
            p("Turn X", -1.0, 1.0, 0.0),
            p("Turn Y", -1.0, 1.0, 0.0),
            p("Turn Z", -1.0, 1.0, 0.0),
            p("From the picture", 0.0, 1.0, 1.0),
            p("Tint", 0.0, 1.0, 0.0),
            p("Shade", 0.0, 1.0, 0.0),
            p("Fog", 0.0, 1.0, 0.0),
            Param { name: "Join", min: 0.0, max: 2.0, default: 0.0, labels: &["Across", "Down", "Both"] },
            Param { name: "Read", min: 0.0, max: 1.0, default: 0.0, labels: &["As a grid", "In order (a model)"] },
        ],
    },
    ShaderDesc {
        id: "pts_mesh",
        name: "Points: Mesh",
        entry: "fs_pts_mesh",
        params: &[
            p("Points", 100.0, 250_000.0, 20_000.0),
            p("Size (px)", 0.5, 24.0, 3.0),
            p("Brightness", 0.0, 3.0, 1.0),
            p("Distance", 0.6, 6.0, 1.6),
            p("Lens (degrees)", 10.0, 120.0, 50.0),
            p("Turn X", -1.0, 1.0, 0.0),
            p("Turn Y", -1.0, 1.0, 0.0),
            p("Turn Z", -1.0, 1.0, 0.0),
            p("From the picture", 0.0, 1.0, 1.0),
            p("Tint", 0.0, 1.0, 0.0),
            p("Shade", 0.0, 1.0, 0.0),
            p("Fog", 0.0, 1.0, 0.0),
            Param { name: "Backs", min: 0.0, max: 1.0, default: 0.0, labels: &["Hidden", "Shown"] },
            Param { name: "Read", min: 0.0, max: 1.0, default: 0.0, labels: &["As a grid", "In order (a model)"] },
        ],
    },
    // A light for the renders (wired into their Light input in the Designer); on a layer of its own it changes nothing.
    ShaderDesc {
        id: "pts_light",
        name: "Points: Light",
        entry: "fx_pts_light",
        params: &[
            p("From the left / right", -1.0, 1.0, -0.5),
            p("From below / above", -1.0, 1.0, 0.6),
            p("Color", 0.0, 1.0, 0.1),
            p("Color amount", 0.0, 1.0, 0.0),
            p("Strength", 0.0, 3.0, 1.0),
            p("Ambient", 0.0, 1.0, 0.15),
        ],
    },
    ShaderDesc { id: "blur", name: "Gaussian Blur", entry: "fx_blur", params: &[p("Radius (px)", 0.0, 64.0, 8.0)] },
    ShaderDesc {
        id: "zoom_blur",
        name: "Zoom Blur",
        entry: "fx_zoom_blur",
        params: &[p("Amount", 0.0, 1.0, 0.2), p("Center X", 0.0, 1.0, 0.5), p("Center Y", 0.0, 1.0, 0.5)],
    },
    ShaderDesc {
        id: "motion_blur",
        name: "Directional Blur",
        entry: "fx_motion_blur",
        params: &[p("Length", 0.0, 0.3, 0.05), p("Angle", 0.0, 1.0, 0.0)],
    },
    ShaderDesc {
        id: "glow",
        name: "Glow",
        entry: "fx_glow",
        params: &[p("Radius (px)", 1.0, 64.0, 16.0), p("Threshold", 0.0, 1.0, 0.6), p("Intensity", 0.0, 3.0, 1.0)],
    },
    ShaderDesc {
        id: "flow",
        name: "Motion Flow",
        entry: "fx_flow",
        params: &[p("Amount", 0.0, 4.0, 1.0), p("Scale (px)", 1.0, 24.0, 4.0), Param { name: "Show", min: 0.0, max: 2.0, default: 0.0, labels: &["Push the picture", "Motion as color", "Only what moves"] }],
    },
    ShaderDesc {
        id: "trails",
        name: "Trails / Feedback",
        entry: "fx_trails",
        params: &[
            p("Decay", 0.0, 0.995, 0.9),
            p("Zoom", 0.8, 1.2, 1.0),
            p("Rotate", -0.05, 0.05, 0.0),
            Param { name: "Mode", min: 0.0, max: 2.0, default: 0.0, labels: &["Brightest", "Add", "Mix"] },
        ],
    },
    ShaderDesc { id: "technicolor", name: "Technicolor", entry: "fx_technicolor", params: &[p("Amount", 0.0, 1.0, 1.0)] },
    ShaderDesc { id: "bleach", name: "Bleach Bypass", entry: "fx_bleach", params: &[p("Amount", 0.0, 1.0, 1.0)] },
    ShaderDesc {
        id: "vignette",
        name: "Vignette",
        entry: "fx_vignette",
        params: &[p("Radius", 0.2, 1.2, 0.8), p("Softness", 0.01, 1.0, 0.45), p("Amount", 0.0, 1.0, 1.0)],
    },
    ShaderDesc { id: "grain", name: "Film Grain", entry: "fx_grain", params: &[p("Amount", 0.0, 1.0, 0.25), p("Flicker", 0.0, 0.5, 0.05)] },
    ShaderDesc {
        id: "crt",
        name: "CRT",
        entry: "fx_crt",
        params: &[p("Scanlines", 0.0, 1.0, 0.5), p("Aperture mask", 0.0, 1.0, 0.4), p("Curvature", 0.0, 1.0, 0.3), p("Line density", 0.25, 2.0, 0.5)],
    },
    ShaderDesc {
        id: "glitch",
        name: "Analog Glitch",
        entry: "fx_glitch",
        params: &[p("Amount", 0.0, 0.3, 0.05), p("Bands", 2.0, 60.0, 12.0), p("Rate (Hz)", 1.0, 30.0, 8.0), p("Density", 0.0, 1.0, 0.4)],
    },
    ShaderDesc { id: "halftone", name: "Halftone", entry: "fx_halftone", params: &[p("Dot size (px)", 2.0, 48.0, 10.0), p("Color", 0.0, 1.0, 0.0)] },
    ShaderDesc { id: "sharpen", name: "Sharpen", entry: "fx_sharpen", params: &[p("Amount", 0.0, 4.0, 1.0)] },
    ShaderDesc {
        id: "emboss",
        name: "Emboss",
        entry: "fx_emboss",
        params: &[p("Depth", 0.0, 10.0, 3.0), p("Angle", 0.0, 1.0, 0.125), p("Distance (px)", 0.5, 6.0, 1.5), p("Color", 0.0, 1.0, 0.0)],
    },
    ShaderDesc { id: "tile", name: "Tile", entry: "fx_tile", params: &[p("Tiles", 1.0, 12.0, 2.0), Param { name: "Mirror", min: 0.0, max: 1.0, default: 1.0, labels: &["Off", "On"] }] },
    ShaderDesc {
        id: "chroma_key",
        name: "Chroma Key",
        entry: "fx_chroma_key",
        params: &[p("Key hue", 0.0, 1.0, 0.33), p("Tolerance", 0.0, 0.3, 0.08), p("Softness", 0.0, 0.3, 0.05)],
    },
    ShaderDesc {
        id: "remove_bg",
        name: "Remove Background",
        entry: "fx_cutout",
        params: &[p("Edge", 0.0, 1.0, 0.5), p("Softness", 0.0, 0.5, 0.15), p("Invert", 0.0, 1.0, 0.0)],
    },
    ShaderDesc {
        id: "blur_bg",
        name: "Blur Background",
        entry: "fx_cutout_blur",
        params: &[p("Blur", 0.0, 1.0, 0.5), p("Edge", 0.0, 1.0, 0.5), p("Softness", 0.0, 0.5, 0.15), p("Invert", 0.0, 1.0, 0.0)],
    },
    ShaderDesc {
        id: "gamma",
        name: "Gamma / Lift / Gain",
        entry: "fx_gamma",
        params: &[p("Gamma", 0.2, 3.0, 1.0), p("Lift", -0.5, 0.5, 0.0), p("Gain", 0.0, 2.0, 1.0)],
    },
    ShaderDesc { id: "solarize", name: "Solarize", entry: "fx_solarize", params: &[p("Threshold", 0.0, 1.0, 0.5), p("Amount", 0.0, 1.0, 1.0)] },
    ShaderDesc {
        id: "slitscan",
        name: "Slit-scan",
        entry: "fx_slitscan",
        params: &[p("Slit position", 0.0, 1.0, 0.5), p("Shift (px)", 0.0, 8.0, 1.0), Param { name: "Slit", min: 0.0, max: 1.0, default: 0.0, labels: &["Across", "Down"] }],
    },
    ShaderDesc {
        id: "edge_glow",
        name: "Edge Glow",
        entry: "fx_edge_glow",
        params: &[p("Radius (px)", 1.0, 64.0, 8.0), p("Edge strength", 0.0, 8.0, 3.0), p("Intensity", 0.0, 3.0, 1.2)],
    },
    ShaderDesc {
        id: "strobe",
        name: "Strobe",
        entry: "fx_strobe",
        params: &[p("Rate (Hz)", 0.5, 30.0, 8.0), p("Duty", 0.05, 0.95, 0.5)],
    },
    ShaderDesc { id: "melt", name: "Melt", entry: "fx_melt", params: &[p("Amount", 0.0, 0.2, 0.04), p("Scale", 0.5, 8.0, 2.5), p("Speed", 0.0, 3.0, 0.5), p("Drip", 0.0, 0.4, 0.05)] },
    ShaderDesc { id: "prism", name: "Prism", entry: "fx_prism", params: &[p("Spread", 0.0, 0.6, 0.12), p("Twist", -1.0, 1.0, 0.08), p("Center X", 0.0, 1.0, 0.5), p("Center Y", 0.0, 1.0, 0.5)] },
    ShaderDesc { id: "contours", name: "Contours", entry: "fx_contours", params: &[p("Lines", 2.0, 40.0, 12.0), p("Width", 0.5, 6.0, 1.5), p("Drift", -2.0, 2.0, 0.2), p("Hue", 0.0, 1.0, 0.5), p("Picture", 0.0, 1.0, 0.15)] },
    ShaderDesc { id: "hologram", name: "Hologram", entry: "fx_hologram", params: &[p("Lines", 10.0, 300.0, 90.0), p("Hue", 0.0, 1.0, 0.52), p("Flicker", 0.0, 1.0, 0.4), p("Split", 0.0, 0.03, 0.004), p("Amount", 0.0, 1.0, 1.0)] },
    ShaderDesc { id: "glass_tiles", name: "Glass Tiles", entry: "fx_glass_tiles", params: &[p("Tiles", 2.0, 60.0, 12.0), p("Bend", -2.0, 2.0, 1.0), p("Edge", 0.0, 1.0, 0.35), p("Turn", 0.0, 1.0, 0.0)] },
    ShaderDesc { id: "heat_haze", name: "Heat Haze", entry: "fx_heat_haze", params: &[p("Amount", 0.0, 0.1, 0.015), p("Scale", 2.0, 40.0, 10.0), p("Speed", 0.0, 4.0, 1.0), p("Rise", 0.0, 1.0, 0.5)] },
    ShaderDesc { id: "oil_paint", name: "Oil Paint", entry: "fx_oil_paint", params: &[p("Brush (px)", 1.0, 30.0, 8.0), p("Color", 0.0, 2.0, 1.2)] },
    ShaderDesc { id: "woven", name: "Woven", entry: "fx_woven", params: &[p("Threads", 10.0, 200.0, 60.0), p("Depth", 0.0, 1.0, 0.8), p("Gap", 0.0, 0.5, 0.1)] },
];

pub const GENERATORS: &[ShaderDesc] = &[
    ShaderDesc {
        id: "plasma",
        name: "Plasma",
        entry: "gen_plasma",
        params: &[p("Speed", 0.0, 4.0, 1.0), p("Scale", 1.0, 20.0, 6.0), p("Hue", 0.0, 1.0, 0.0)],
    },
    ShaderDesc {
        id: "rings",
        name: "Rings",
        entry: "gen_rings",
        params: &[p("Count", 1.0, 40.0, 10.0), p("Speed", -4.0, 4.0, 1.0), p("Width", 0.02, 0.98, 0.5)],
    },
    ShaderDesc {
        id: "spectrum",
        name: "Spectrum Bars",
        entry: "gen_spectrum",
        params: &[p("Bars", 4.0, 256.0, 48.0), p("Height", 0.1, 3.0, 1.2), p("Hue", 0.0, 1.0, 0.6), Param { name: "Mirror", min: 0.0, max: 1.0, default: 0.0, labels: &["Off", "On"] }],
    },
    ShaderDesc {
        id: "waveform",
        name: "Waveform",
        entry: "gen_waveform",
        params: &[p("Thickness", 0.002, 0.1, 0.015), p("Gain", 0.1, 4.0, 1.0), p("Hue", 0.0, 1.0, 0.3), p("Glow", 0.0, 1.0, 0.6)],
    },
    ShaderDesc {
        id: "gradient",
        name: "Gradient Sweep",
        entry: "gen_gradient",
        params: &[p("Speed", -2.0, 2.0, 0.2), p("Angle", 0.0, 1.0, 0.0)],
    },
    ShaderDesc {
        id: "checker",
        name: "Checkerboard",
        entry: "gen_checker",
        params: &[p("Cells", 2.0, 64.0, 8.0), p("Speed", -2.0, 2.0, 0.0)],
    },
    ShaderDesc {
        id: "noise",
        name: "Noise Field",
        entry: "gen_noise",
        params: &[p("Scale", 1.0, 32.0, 6.0), p("Speed", 0.0, 4.0, 0.5)],
    },
    ShaderDesc { id: "color_bars", name: "Color Bars", entry: "gen_color_bars", params: &[] },
    ShaderDesc {
        id: "tunnel",
        name: "Tunnel",
        entry: "gen_tunnel",
        params: &[p("Depth scale", 0.05, 1.0, 0.3), p("Speed", -4.0, 4.0, 1.0), p("Segments", 2.0, 32.0, 8.0), p("Hue", 0.0, 1.0, 0.0)],
    },
    ShaderDesc {
        id: "starfield",
        name: "Starfield",
        entry: "gen_starfield",
        params: &[p("Density", 2.0, 30.0, 10.0), p("Speed", 0.0, 10.0, 2.0), p("Brightness", 0.0, 2.0, 1.0)],
    },
    ShaderDesc {
        id: "particles",
        name: "Particles",
        entry: "gen_particles",
        params: &[p("Count", 10.0, 300.0, 120.0), p("Speed", 0.1, 3.0, 1.0), p("Gravity", -2.0, 2.0, 0.6), p("Spread", 0.0, 1.0, 0.35), p("Size", 0.002, 0.05, 0.012), p("Emitter X", 0.0, 1.0, 0.5), p("Emitter Y", 0.0, 1.0, 0.15)],
    },
    ShaderDesc {
        id: "pts_shape",
        name: "Points: Shape",
        entry: "gen_pts_shape",
        params: &[
            Param { name: "Shape", min: 0.0, max: 5.0, default: 1.0, labels: &["Grid", "Sphere", "Cube", "Ring", "Helix", "Random"] },
            p("Size", 0.1, 2.0, 1.0),
            p("Scatter", 0.0, 1.0, 0.0),
            p("Seed", 0.0, 100.0, 0.0),
        ],
    },
    ShaderDesc {
        id: "spiral",
        name: "Spiral",
        entry: "gen_spiral",
        params: &[p("Arms", 1.0, 12.0, 3.0), p("Twist", 0.0, 20.0, 6.0), p("Speed", -6.0, 6.0, 2.0)],
    },
    ShaderDesc {
        id: "voronoi",
        name: "Voronoi Cells",
        entry: "gen_voronoi",
        params: &[p("Scale", 1.0, 20.0, 5.0), p("Speed", 0.0, 3.0, 0.5), p("Hue", 0.0, 1.0, 0.0)],
    },
    ShaderDesc {
        id: "lines",
        name: "Oscilloscope Lines",
        entry: "gen_lines",
        params: &[p("Lines", 1.0, 12.0, 6.0), p("Amplitude", 0.0, 0.5, 0.2), p("Frequency", 0.5, 8.0, 2.0), p("Speed", -6.0, 6.0, 2.0)],
    },
    ShaderDesc {
        id: "solid",
        name: "Solid Color",
        entry: "gen_solid",
        params: &[p("Red", 0.0, 1.0, 1.0), p("Green", 0.0, 1.0, 1.0), p("Blue", 0.0, 1.0, 1.0)],
    },
    ShaderDesc { id: "silk", name: "Silk", entry: "gen_silk", params: &[p("Scale", 0.5, 6.0, 2.0), p("Speed", 0.0, 2.0, 0.3), p("Folds", 0.5, 8.0, 2.0), p("Hue", 0.0, 1.0, 0.6), p("Color spread", 0.0, 1.0, 0.25)] },
    ShaderDesc { id: "northern", name: "Northern Lights", entry: "gen_northern", params: &[p("Curtains", 1.0, 6.0, 4.0), p("Speed", 0.0, 3.0, 0.6), p("Height", 0.05, 0.8, 0.28), p("Hue", 0.0, 1.0, 0.36), p("Brightness", 0.0, 2.0, 1.0)] },
    ShaderDesc { id: "caustics", name: "Caustics", entry: "gen_caustics", params: &[p("Scale", 1.0, 20.0, 6.0), p("Speed", 0.0, 3.0, 0.6), p("Sharpness", 1.0, 16.0, 8.0), p("Hue", 0.0, 1.0, 0.52), p("Saturation", 0.0, 1.0, 0.8)] },
    ShaderDesc { id: "beam_fan", name: "Beam Fan", entry: "gen_beam_fan", params: &[p("Beams", 1.0, 24.0, 9.0), p("Spread", 0.2, 3.0, 1.8), p("Speed", 0.0, 4.0, 0.8), p("Width", 0.002, 0.06, 0.01), p("Hue", 0.0, 1.0, 0.55), p("Haze", 0.0, 1.0, 0.6)] },
    ShaderDesc { id: "horizon", name: "Horizon Grid", entry: "gen_horizon", params: &[p("Speed", -4.0, 4.0, 1.0), p("Lines", 0.5, 6.0, 2.0), p("Horizon", 0.2, 0.8, 0.52), p("Hue", 0.0, 1.0, 0.87), p("Sun", 0.0, 1.5, 1.0), p("Glow", 0.0, 2.0, 1.0)] },
    ShaderDesc { id: "lava", name: "Lava", entry: "gen_lava", params: &[p("Blobs", 1.0, 16.0, 9.0), p("Size", 0.02, 0.25, 0.1), p("Speed", 0.0, 3.0, 0.8), p("Hue", 0.0, 1.0, 0.02), p("Edge", 0.01, 0.6, 0.08)] },
    ShaderDesc { id: "hex_pulse", name: "Hex Pulse", entry: "gen_hex_pulse", params: &[p("Size", 2.0, 40.0, 12.0), p("Speed", -3.0, 3.0, 0.5), p("Wave", 0.0, 6.0, 1.5), p("Hue", 0.0, 1.0, 0.5), p("Gap", 0.0, 0.4, 0.08), p("Random", 0.0, 1.0, 0.15)] },
    ShaderDesc { id: "kaleido_bloom", name: "Kaleido Bloom", entry: "gen_kaleido_bloom", params: &[p("Petals", 2.0, 16.0, 6.0), p("Speed", 0.0, 3.0, 0.6), p("Zoom", 0.3, 4.0, 1.8), p("Detail", 1.0, 6.0, 4.0), p("Hue", 0.0, 1.0, 0.7)] },
    ShaderDesc { id: "sound_halo", name: "Sound Halo", entry: "gen_sound_halo", params: &[p("Radius", 0.05, 0.45, 0.22), p("Height", 0.0, 1.0, 0.35), p("Thickness", 0.002, 0.05, 0.008), p("Hue", 0.0, 1.0, 0.5), p("Glow", 0.0, 2.0, 0.8), p("Spin", -0.5, 0.5, 0.03)] },
];

/// Effects whose entry point is really a sequence of passes. The last pass may read the chain's
/// dry input through `tex1`.
pub fn multipass(entry: &str) -> &'static [&'static str] {
    match entry {
        "fx_blur" => &["fx_blur_h", "fx_blur_v"],
        "fx_glow" => &["fx_bright", "fx_blur_h", "fx_blur_v", "fx_glow_add"],
        "fx_edge_glow" => &["fx_edges_only", "fx_blur_h", "fx_blur_v", "fx_glow_add"],
        // Keep this frame's picture for the next one, then displace by the motion between the two.
        "fx_flow" => &["fx_flow_keep", "fx_flow"],
        _ => &[],
    }
}

/// Every fragment entry point an effect can use (including sub-passes), for pipeline warm-up.
pub fn all_effect_entries() -> Vec<&'static str> {
    let mut out = Vec::new();
    for d in EFFECTS {
        let sub = multipass(d.entry);
        if sub.is_empty() {
            out.push(d.entry);
        } else {
            out.extend_from_slice(sub);
        }
    }
    out
}

static CUSTOM: std::sync::RwLock<Vec<&'static ShaderDesc>> = std::sync::RwLock::new(Vec::new());

/// How many buffer textures a multi-pass shader can use (bindings 6..).
pub const MAX_BUFFERS: usize = 12;

/// A shader that runs several times per frame (ISF `PASSES`): each pass renders into one of the
/// shader's buffers or, without a target, into its output; every pass can read every buffer
/// (`buf0`…). Persistent buffers keep their picture between frames (feedback).
#[derive(Clone, Debug, Default)]
pub struct PassPlan {
    pub passes: Vec<PlanPass>,
    /// Number of buffers (at most `MAX_BUFFERS`).
    pub buffers: usize,
    /// Parameter names usable in size expressions → their index in the parameter list.
    pub vars: Vec<(String, usize)>,
    /// Buffer slots that are pictures the app provides (`Engine::set_plan_image`), not render targets.
    pub images: Vec<usize>,
    /// Buffer slots that show another layer's picture: (buffer, the parameter that picks the layer by number,
    /// 1 = the first layer, 0 = none). See `is_layer_pick`.
    pub layer_images: Vec<(usize, usize)>,
}

/// A setting that picks a layer by number (0 = none / this one): its name ends in "layer #". The app shows a list
/// of layer names for it.
pub fn is_layer_pick(p: &Param) -> bool {
    p.labels.is_empty() && p.name.ends_with("layer #")
}

#[derive(Clone, Debug, Default)]
pub struct PlanPass {
    /// Buffer index this pass writes, or `None` for the output.
    pub target: Option<usize>,
    /// The buffer it writes is 16-bit float (ISF `FLOAT: true`): feedback and accumulation keep their precision.
    pub float: bool,
    /// Size expressions (`$WIDTH`, `$HEIGHT`, parameter names); `None` = full size.
    pub width: Option<String>,
    pub height: Option<String>,
}

static PLANS: std::sync::RwLock<Vec<(&'static str, std::sync::Arc<PassPlan>)>> = std::sync::RwLock::new(Vec::new());

/// Registers the pass plan for a (custom/ISF) entry point.
pub fn set_pass_plan(entry: &'static str, plan: PassPlan) {
    if let Ok(mut p) = PLANS.write() {
        p.retain(|(e, _)| *e != entry);
        p.push((entry, std::sync::Arc::new(plan)));
    }
}

/// What an audio picture slot carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioTexture {
    /// One row of samples, 0.5 = silence (ISF `audio`).
    Wave,
    /// One row of magnitudes 0..1, low to high (ISF `audioFFT`).
    Fft,
}

static AUDIO_SLOTS: std::sync::RwLock<Vec<(&'static str, std::sync::Arc<Vec<(usize, AudioTexture)>>)>> = std::sync::RwLock::new(Vec::new());

/// Which of a shader's texture slots (1 or 2) take the live audio pictures.
pub fn set_audio_slots(entry: &'static str, slots: Vec<(usize, AudioTexture)>) {
    if let Ok(mut a) = AUDIO_SLOTS.write() {
        a.retain(|(e, _)| *e != entry);
        if !slots.is_empty() {
            a.push((entry, std::sync::Arc::new(slots)));
        }
    }
}

pub fn audio_slots(entry: &str) -> Option<std::sync::Arc<Vec<(usize, AudioTexture)>>> {
    AUDIO_SLOTS.read().ok()?.iter().find(|(e, _)| *e == entry).map(|(_, s)| s.clone())
}

static VERTEX_ENTRIES: std::sync::RwLock<Vec<(&'static str, &'static str)>> = std::sync::RwLock::new(Vec::new());

/// A shader with its own vertex stage (an ISF vertex shader that moves the quad): drawn as six vertices through
/// `vs_entry` instead of the fullscreen triangle.
pub fn set_vertex_entry(entry: &'static str, vs_entry: &'static str) {
    if let Ok(mut v) = VERTEX_ENTRIES.write() {
        v.retain(|(e, _)| *e != entry);
        v.push((entry, vs_entry));
    }
}

pub fn vertex_entry(entry: &str) -> Option<&'static str> {
    VERTEX_ENTRIES.read().ok()?.iter().find(|(e, _)| *e == entry).map(|(_, v)| *v)
}

/// How many copies an instanced shader draws: a fixed number, or the value of one of its parameters (float offset).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instances {
    Fixed(u32),
    Param(usize),
}

impl Instances {
    /// The count for a pass with these parameter values (at least 1, at most 4096).
    pub fn count(self, p: &[[f32; 4]; 16]) -> u32 {
        let n = match self {
            Instances::Fixed(n) => n as f32,
            Instances::Param(i) => p.get(i / 4).map_or(1.0, |v| v[i % 4]),
        };
        (n.round() as u32).clamp(1, 4096)
    }
}

static INSTANCES: std::sync::RwLock<Vec<(&'static str, Instances)>> = std::sync::RwLock::new(Vec::new());

/// Shader `entry` draws its quad several times (a vertex stage that places each copy by its instance number).
pub fn set_instances(entry: &'static str, instances: Instances) {
    if let Ok(mut v) = INSTANCES.write() {
        v.retain(|(e, _)| *e != entry);
        v.push((entry, instances));
    }
}

pub fn instances(entry: &str) -> Option<Instances> {
    INSTANCES.read().ok()?.iter().find(|(e, _)| *e == entry).map(|(_, i)| *i)
}

/// The live-source format of a layer that shows a 3D model's vertices as points (the app uploads them).
pub const MODEL_POINTS: &str = "model";

/// A points shader (`pts_…`): its layer's pictures hold points, not colors, and run 16-bit float (see points.wgsl).
pub fn is_points(id: &str) -> bool {
    id.starts_with("pts_")
}

/// Its picture is points (a shape, a relief, moved or particle points) rather than something to look at.
pub fn points_out(id: &str) -> bool {
    matches!(id, "pts_shape" | "pts_relief" | "pts_move" | "pts_particles")
}

/// It takes points in (the renders, Move, Particles); Relief takes a picture.
pub fn points_in(id: &str) -> bool {
    matches!(id, "pts_move" | "pts_particles" | "pts_dots" | "pts_lines" | "pts_mesh")
}

/// A render (points in, a picture out): takes a second picture (`EffectState::other`) for the points' colors.
pub fn points_render(entry: &str) -> bool {
    entry.starts_with("fs_pts_")
}

/// A light for the renders (`EffectState::light` = the layer holding one).
pub const POINTS_LIGHT: &str = "pts_light";

/// Where a render's light settings go: params `LIGHT_SLOT..LIGHT_SLOT + 6` (after its own 14), P(14..19) in points.wgsl.
pub const LIGHT_SLOT: usize = 14;

/// The most points one render draws (dots are six vertices each).
pub const POINTS_BUDGET: u32 = 250_000;

/// Columns and rows of points for a count, in the picture's aspect (so a grid shape keeps its proportions).
pub fn points_grid(count: f32, aspect: f32) -> (u32, u32) {
    let n = count.clamp(4.0, POINTS_BUDGET as f32);
    let cols = (n * aspect.max(0.1)).sqrt().round().max(2.0) as u32;
    let rows = (n / cols as f32).round().max(2.0) as u32;
    (cols, rows)
}

/// Any shader at all wants audio pictures (the app refreshes them each frame only then).
pub fn any_audio_slots() -> bool {
    AUDIO_SLOTS.read().is_ok_and(|a| !a.is_empty())
}

pub fn pass_plan(entry: &str) -> Option<std::sync::Arc<PassPlan>> {
    PLANS.read().ok()?.iter().find(|(e, _)| *e == entry).map(|(_, p)| p.clone())
}

/// Prefix for user effects/generators made in the Shader Editor.
pub const CUSTOM_EFFECT: &str = "custom:";
pub const CUSTOM_GENERATOR: &str = "customgen:";
/// Prefix for imported ISF shaders.
pub const ISF_EFFECT: &str = "isf:";
pub const ISF_GENERATOR: &str = "isfgen:";
/// Imported ISF transitions (old picture → new picture as `progress` goes 0 → 1): clip transition styles.
pub const ISF_TRANSITION: &str = "isftr:";
/// FFGL plugins (Mac): effects and sources drawn by the app (`ext:` entries, see `is_external`).
pub const FFGL_EFFECT: &str = "ffgl:";
pub const FFGL_GENERATOR: &str = "ffglgen:";
/// FFGL mixer plugins: blend a layer onto what's below (`LayerState::mixer`).
pub const FFGL_MIXER: &str = "ffglmix:";
/// User blend modes (`// @kind blend`): drawn natively, `src(uv)` = the layer, `below(uv)` = the stack under it.
pub const CUSTOM_BLEND: &str = "customblend:";

/// An effect / generator drawn outside the engine (its entry starts with `ext:`; the engine's `external` module).
pub fn is_external(entry: &str) -> bool {
    entry.starts_with("ext:")
}

static CUSTOM_INFO: std::sync::RwLock<Vec<(&'static str, &'static str, &'static str)>> = std::sync::RwLock::new(Vec::new());

/// Category and description for a registered (user or imported) shader.
pub fn set_custom_info(id: &'static str, category: &'static str, about: &'static str) {
    let mut list = CUSTOM_INFO.write().unwrap();
    list.retain(|(i, _, _)| *i != id);
    list.push((id, category, about));
}

fn is_custom_effect(id: &str) -> bool {
    id.starts_with(CUSTOM_EFFECT) || id.starts_with(ISF_EFFECT) || id.starts_with(FFGL_EFFECT)
}

fn is_custom_generator(id: &str) -> bool {
    id.starts_with(CUSTOM_GENERATOR) || id.starts_with(ISF_GENERATOR) || id.starts_with(FFGL_GENERATOR)
}

static INTERNED: std::sync::Mutex<Option<std::collections::HashSet<&'static str>>> = std::sync::Mutex::new(None);
static INTERNED_DESCS: std::sync::Mutex<Option<std::collections::HashMap<&'static str, Vec<&'static ShaderDesc>>>> = std::sync::Mutex::new(None);

/// The one copy of `s` for the rest of the run (names in a `ShaderDesc` or `Param` live as long as the app): a name
/// met again (a shader compiled again, a file reloaded, a header read twice) is the copy made the first time.
pub fn intern(s: &str) -> &'static str {
    let mut set = INTERNED.lock().unwrap_or_else(|e| e.into_inner());
    let set = set.get_or_insert_with(Default::default);
    if let Some(&kept) = set.get(s) {
        return kept;
    }
    let kept: &'static str = Box::leak(s.to_string().into_boxed_str());
    set.insert(kept);
    kept
}

fn same_params(a: &[Param], b: &[Param]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.name == y.name && x.min.to_bits() == y.min.to_bits() && x.max.to_bits() == y.max.to_bits() && x.default.to_bits() == y.default.to_bits() && x.labels == y.labels)
}

/// A shader's description for the rest of the run: one exactly like it made before is that one, so compiling or
/// reloading a shader again with the same settings keeps nothing more (each compile used to keep a new copy).
pub fn intern_desc(id: &str, name: &str, entry: &'static str, params: &[Param]) -> &'static ShaderDesc {
    let mut map = INTERNED_DESCS.lock().unwrap_or_else(|e| e.into_inner());
    let map = map.get_or_insert_with(Default::default);
    let id = intern(id);
    let kept = map.entry(id).or_default();
    if let Some(d) = kept.iter().find(|d| d.name == name && d.entry == entry && same_params(d.params, params)) {
        return d;
    }
    let desc: &'static ShaderDesc = Box::leak(Box::new(ShaderDesc { id, name: intern(name), entry, params: Box::leak(params.to_vec().into_boxed_slice()) }));
    kept.push(desc);
    desc
}

/// Adds or replaces a user shader (by id).
pub fn register_custom(desc: &'static ShaderDesc) {
    let mut list = CUSTOM.write().unwrap();
    list.retain(|d| d.id != desc.id);
    list.push(desc);
}

pub fn unregister_custom(id: &str) {
    CUSTOM.write().unwrap().retain(|d| d.id != id);
}

fn custom(id: &str) -> Option<&'static ShaderDesc> {
    CUSTOM.read().unwrap().iter().find(|d| d.id == id).copied()
}

/// The user / imported shader registered under `id`, whatever its kind.
pub fn custom_desc(id: &str) -> Option<&'static ShaderDesc> {
    custom(id)
}

/// Forgets what's kept per entry point (pass plan, audio slots, vertex stage, instances): the entry is gone.
pub fn forget_entry(entry: &str) {
    if let Ok(mut p) = PLANS.write() {
        p.retain(|(e, _)| *e != entry);
    }
    if let Ok(mut a) = AUDIO_SLOTS.write() {
        a.retain(|(e, _)| *e != entry);
    }
    if let Ok(mut v) = VERTEX_ENTRIES.write() {
        v.retain(|(e, _)| *e != entry);
    }
    if let Ok(mut v) = INSTANCES.write() {
        v.retain(|(e, _)| *e != entry);
    }
}

/// Built-in effects followed by the user's.
pub fn all_effects() -> Vec<&'static ShaderDesc> {
    let user = CUSTOM.read().unwrap();
    EFFECTS.iter().chain(user.iter().copied().filter(|d| is_custom_effect(d.id))).collect()
}

/// Shader transitions (Fade style › Shader transition), by name.
pub fn all_transitions() -> Vec<&'static ShaderDesc> {
    let mut list: Vec<_> = CUSTOM.read().unwrap().iter().copied().filter(|d| d.id.starts_with(ISF_TRANSITION)).collect();
    list.sort_by_key(|d| d.name.to_lowercase());
    list
}

pub fn transition(id: &str) -> Option<&'static ShaderDesc> {
    if id.starts_with(ISF_TRANSITION) { custom(id) } else { None }
}

/// The parameter a transition's progress goes to.
pub fn progress_index(desc: &ShaderDesc) -> Option<usize> {
    desc.params.iter().position(|p| p.name.eq_ignore_ascii_case("progress"))
}

pub fn all_generators() -> Vec<&'static ShaderDesc> {
    let user = CUSTOM.read().unwrap();
    GENERATORS.iter().chain(user.iter().copied().filter(|d| is_custom_generator(d.id))).collect()
}

/// Explorer category and a one-line description.
pub fn info(id: &str) -> (&'static str, &'static str) {
    if let Some((_, cat, about)) = CUSTOM_INFO.read().unwrap().iter().find(|(i, _, _)| *i == id) {
        return (cat, about);
    }
    if id.starts_with(CUSTOM_EFFECT) || id.starts_with(CUSTOM_GENERATOR) {
        return ("Yours", "Made in the Shader Editor");
    }
    if id.starts_with(ISF_EFFECT) || id.starts_with(ISF_GENERATOR) {
        return ("ISF", "Imported ISF shader");
    }
    if id.starts_with(FFGL_EFFECT) || id.starts_with(FFGL_GENERATOR) {
        return ("FFGL", "FFGL plugin");
    }
    match id {
        "invert" => ("Color", "Negative image"),
        "color_adjust" => ("Color", "Hue, saturation, brightness, contrast"),
        "gamma" => ("Color", "Gamma, lift and gain"),
        "posterize" => ("Color", "Fewer color levels"),
        "threshold" => ("Color", "Hard black and white"),
        "solarize" => ("Color", "Flip tones above a threshold"),
        "technicolor" => ("Film", "Two-strip film color"),
        "bleach" => ("Film", "Desaturated, punchy contrast"),
        "vignette" => ("Film", "Darkened corners"),
        "grain" => ("Film", "Film grain and flicker"),
        "blur" => ("Blur", "Soft Gaussian blur"),
        "zoom_blur" => ("Blur", "Radial streaks from a point"),
        "motion_blur" => ("Blur", "Streaks in one direction"),
        "glow" => ("Light", "Bloom on bright areas"),
        "edge_glow" => ("Light", "Glowing outlines"),
        "rgb_shift" => ("Distort", "Split color channels"),
        "kaleidoscope" => ("Distort", "Mirrored segments"),
        "view_360" => ("Distort", "Look around inside a 360 panorama (sky, room, 360 video)"),
        "mirror" => ("Distort", "Mirror halves or quarters"),
        "zoom_rotate" => ("Distort", "Zoom and spin"),
        "transform" => ("Distort", "Move, scale, turn or flip the picture (on MASTER: the whole output)"),
        "wave" => ("Distort", "Wavy warp"),
        "tile" => ("Distort", "Repeat the image"),
        "pixelate" => ("Stylize", "Big pixels"),
        "edges" => ("Stylize", "Edge detection"),
        "halftone" => ("Stylize", "Printed dots"),
        "emboss" => ("Stylize", "Raised relief"),
        "sharpen" => ("Stylize", "Crisper detail"),
        "crt" => ("Retro", "Scanlines and tube curve"),
        "glitch" => ("Retro", "Analog tracking glitches"),
        "strobe" => ("Time", "Flash on and off"),
        "trails" => ("Time", "Feedback trails and tunnels"),
        "slitscan" => ("Time", "Time smeared across the frame"),
        "rutt_etra" => ("3D", "Scan-processor lines (v002)"),
        "rutt_etra_points" => ("3D", "Scan-processor points (v002)"),
        "pts_shape" => ("Points", "Points on a grid, sphere, cube, ring or helix, or at random (draw them with Points: Dots, Lines or Mesh)"),
        "pts_relief" => ("Points", "The picture as points, raised by brightness (then Points: Dots / Lines / Mesh draw them)"),
        "pts_move" => ("Points", "Moves, turns, sizes and wobbles points"),
        "pts_particles" => ("Points", "Every point becomes a particle: born where the point is, it drifts, fades and is born again"),
        "pts_dots" => ("Points", "Draws points as soft dots through a camera"),
        "pts_lines" => ("Points", "Draws points as lines between neighbors through a camera"),
        "pts_mesh" => ("Points", "Draws points as a lit surface through a camera"),
        "pts_light" => ("Points", "A light for Points: Dots / Lines / Mesh: where it comes from, its color and strength (wire it into a render's Light input)"),
        "chroma_key" => ("Key", "Make a color transparent"),
        "remove_bg" => ("Key", "Keep the people, lose the background (Mac)"),
        "blur_bg" => ("Key", "People sharp, the background blurred (or the other way round) (Mac)"),
        "plasma" | "gradient" | "noise" | "voronoi" => ("Patterns", "Animated pattern"),
        "rings" | "spiral" | "tunnel" => ("Patterns", "Hypnotic motion"),
        "checker" | "color_bars" | "solid" => ("Utility", "Test and fill"),
        "palette" => ("Color", "Every pixel becomes the nearest of a few colors (Palette from this picture: the layer menu picks them)"),
        "color_match" => ("Color", "Per-color gain and offset: Match color (layer menu) sets it so the layer looks like a reference picture"),
        "hide_face" => ("Tracking", "Pixelates, blurs or blacks out a face: with face tracking on, it follows the face (Modulators › Video tracking › Hide faces)"),
        "starfield" | "lines" => ("Motion", "Moving lines and points"),
        "particles" => ("Motion", "A fountain of glowing particles from one point (map the emitter to a hand or the mouse)"),
        "melt" => ("Distort", "The picture flows like thick liquid"),
        "prism" => ("Distort", "Colors fan out, like light through glass"),
        "glass_tiles" => ("Distort", "Seen through a wall of glass blocks"),
        "heat_haze" => ("Distort", "Hot air shimmering"),
        "contours" => ("Stylize", "Glowing height lines drawn through the brightness"),
        "oil_paint" => ("Stylize", "Brush strokes"),
        "woven" => ("Stylize", "The picture as cloth, threads over and under"),
        "hologram" => ("Retro", "A projected, tinted, flickering picture"),
        "silk" => ("Patterns", "Slow folds of colored cloth"),
        "lava" => ("Patterns", "Soft blobs that meet and part"),
        "caustics" => ("Patterns", "Sunlight on the floor of a pool"),
        "northern" => ("Patterns", "Hanging curtains of light"),
        "hex_pulse" => ("Patterns", "A wall of hexagons lighting up in waves"),
        "kaleido_bloom" => ("Patterns", "A folding flower of light"),
        "beam_fan" => ("Motion", "A fan of moving light beams in haze"),
        "horizon" => ("Motion", "A glowing floor grid running to the horizon under a sun"),
        "sound_halo" => ("Motion", "A ring pushed outward by the sound"),
        _ => ("Other", ""),
    }
}

pub fn effect(id: &str) -> Option<&'static ShaderDesc> {
    EFFECTS.iter().find(|d| d.id == id).or_else(|| if is_custom_effect(id) { custom(id) } else { None })
}

/// A mixer plugin (blends a layer onto the stack below).
pub fn mixer(id: &str) -> Option<&'static ShaderDesc> {
    if id.starts_with(FFGL_MIXER) || id.starts_with(CUSTOM_BLEND) { custom(id) } else { None }
}

/// Every mixer plugin, by name.
pub fn all_mixers() -> Vec<&'static ShaderDesc> {
    let mut list: Vec<_> = CUSTOM.read().unwrap().iter().copied().filter(|d| d.id.starts_with(FFGL_MIXER) || d.id.starts_with(CUSTOM_BLEND)).collect();
    list.sort_by_key(|d| d.name.to_lowercase());
    list
}

pub fn generator(id: &str) -> Option<&'static ShaderDesc> {
    GENERATORS.iter().find(|d| d.id == id).or_else(|| if is_custom_generator(id) { custom(id) } else { None })
}

/// Shared declarations and helpers (bindings, `VOut`, `src`, `palette`, `hash21`, …): the prelude
/// for user and imported shaders, which are compiled as separate small modules.
pub fn common_source() -> &'static str {
    include_str!("shaders/common.wgsl")
}

/// All WGSL concatenated into one module: compiled once, one pipeline per entry point.
pub(crate) fn wgsl_source() -> String {
    [
        include_str!("shaders/common.wgsl"),
        include_str!("shaders/composite.wgsl"),
        include_str!("shaders/effects.wgsl"),
        include_str!("shaders/generators.wgsl"),
        include_str!("shaders/extras.wgsl"),
        include_str!("shaders/mapping.wgsl"),
        include_str!("shaders/ruttetra.wgsl"),
        include_str!("shaders/points.wgsl"),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses and validates all WGSL without a GPU, and checks every catalog entry point exists.
    #[test]
    fn wgsl_validates_and_entry_points_exist() {
        let module = naga::front::wgsl::parse_str(&wgsl_source()).unwrap_or_else(|e| {
            panic!("{}", e.emit_to_string(&wgsl_source()));
        });
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::default())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&wgsl_source())));
        let entries: Vec<_> = module.entry_points.iter().map(|e| e.name.as_str()).collect();
        for d in GENERATORS {
            assert!(entries.contains(&d.entry), "missing entry point {}", d.entry);
        }
        for e in all_effect_entries() {
            assert!(entries.contains(&e), "missing entry point {e}");
        }
        for d in EFFECTS {
            assert!(d.params.len() <= MAX_PARAMS);
        }
    }
}
