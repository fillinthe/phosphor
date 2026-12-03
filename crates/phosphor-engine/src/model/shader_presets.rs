//! One effect's or generator's settings kept under a name: its values, the motion on them, the mix and the blend.
//! Settings are kept by their names, so a preset still fits after a shader gains or moves a setting. The ready-made
//! ones are here too (`BUILTIN`).

use serde::{Deserialize, Serialize};

use super::*;
use crate::shaders::ShaderDesc;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShaderPreset {
    /// The effect or generator it's for.
    pub shader: String,
    pub name: String,
    pub values: Vec<(String, f32)>,
    /// Motion on settings: (setting, what moves it).
    pub mods: Vec<(String, Modulation)>,
    /// Effects: how much of it, and how it lands on the picture.
    pub mix: f32,
    pub blend: BlendMode,
}

impl Default for ShaderPreset {
    fn default() -> Self {
        Self { shader: String::new(), name: String::new(), values: Vec::new(), mods: Vec::new(), mix: 1.0, blend: BlendMode::Normal }
    }
}

impl ShaderPreset {
    /// A shader as it's set up now. Motion that follows a shared modulator isn't kept (it belongs to the project); the
    /// setting keeps its slider's value.
    pub fn of(desc: &ShaderDesc, name: &str, values: &[f32], mods: &[ParamMod], mix: f32, blend: BlendMode) -> Self {
        Self {
            shader: desc.id.to_string(),
            name: name.to_string(),
            values: desc.params.iter().enumerate().map(|(i, p)| (p.name.to_string(), values.get(i).copied().unwrap_or(p.default))).collect(),
            mods: mods.iter().filter(|m| m.m.link == 0).filter_map(|m| Some((desc.params.get(m.index)?.name.to_string(), m.m))).collect(),
            mix,
            blend,
        }
    }

    /// Puts the preset on a shader: every setting it names, the rest at their defaults, and its motion in place of
    /// what was there. Settings `keep` says (locked ones) stay as they are, motion and all.
    pub fn apply(&self, desc: &ShaderDesc, values: &mut Vec<f32>, mods: &mut Vec<ParamMod>, keep: impl Fn(usize) -> bool) {
        values.resize(desc.params.len(), 0.0);
        for (i, p) in desc.params.iter().enumerate().filter(|(i, _)| !keep(*i)) {
            let v = self.values.iter().find(|(n, _)| n == p.name).map_or(p.default, |(_, v)| *v);
            values[i] = if v.is_finite() { v.clamp(p.min, p.max) } else { p.default };
        }
        mods.retain(|m| keep(m.index));
        for (name, m) in &self.mods {
            if let Some(index) = desc.params.iter().position(|p| p.name == name).filter(|i| !keep(*i)) {
                mods.push(ParamMod { index, m: *m });
            }
        }
    }
}

/// What moves a setting in a ready-made preset.
#[derive(Clone, Copy)]
enum Move {
    /// Sweeps from a to b (fractions of its travel), cycles a second.
    Sine(f32, f32, f32),
    /// Runs from 0 to its end and round again (hues, turns), cycles a second.
    Round(f32),
    /// A sweep locked to the tempo: from, to, beats a cycle.
    Beats(f32, f32, f32),
    /// Follows the bass / the whole level / a kick: from, to.
    Bass(f32, f32),
    Level(f32, f32),
    Kick(f32, f32),
}

impl Move {
    fn modulation(self) -> Modulation {
        let (source, rate, sync, min, max) = match self {
            Move::Sine(a, b, r) => (ModSource::LfoSine, r, false, a, b),
            Move::Round(r) => (ModSource::LfoSaw, r, false, 0.0, 1.0),
            Move::Beats(a, b, n) => (ModSource::LfoSine, n, true, a, b),
            Move::Bass(a, b) => (ModSource::AudioLow, 1.0, false, a, b),
            Move::Level(a, b) => (ModSource::AudioLevel, 1.0, false, a, b),
            Move::Kick(a, b) => (ModSource::AudioBeat, 1.0, false, a, b),
        };
        Modulation { source, rate, sync, range: true, min, max, amount: 1.0, ..Default::default() }
    }
}

struct Builtin {
    shader: &'static str,
    name: &'static str,
    set: &'static [(&'static str, f32)],
    moves: &'static [(&'static str, Move)],
}

const fn b(shader: &'static str, name: &'static str, set: &'static [(&'static str, f32)], moves: &'static [(&'static str, Move)]) -> Builtin {
    Builtin { shader, name, set, moves }
}

use Move::{Bass, Beats, Kick, Level, Round, Sine};

/// The ready-made presets.
#[rustfmt::skip]
const BUILTIN: &[Builtin] = &[
    // Generators
    b("plasma", "Slow ocean", &[("Speed", 0.3), ("Scale", 4.0), ("Hue", 0.55)], &[]),
    b("plasma", "Candy rush", &[("Speed", 2.5), ("Scale", 14.0)], &[("Hue", Round(0.08))]),
    b("plasma", "Bass breather", &[("Speed", 0.6), ("Hue", 0.8)], &[("Scale", Bass(0.1, 0.5))]),
    b("rings", "Sonar", &[("Count", 3.0), ("Speed", 0.4), ("Width", 0.06)], &[]),
    b("rings", "Hypnosis", &[("Count", 18.0), ("Speed", 0.6), ("Width", 0.5)], &[]),
    b("rings", "Kick rings", &[("Count", 8.0), ("Speed", 0.8)], &[("Width", Kick(0.02, 0.8))]),
    b("spectrum", "Skyline", &[("Bars", 96.0), ("Height", 1.4), ("Hue", 0.55)], &[]),
    b("spectrum", "Chunky mirror", &[("Bars", 16.0), ("Height", 1.6), ("Mirror", 1.0)], &[("Hue", Round(0.05))]),
    b("waveform", "Neon thread", &[("Thickness", 0.006), ("Gain", 1.8), ("Glow", 1.0)], &[("Hue", Round(0.04))]),
    b("waveform", "Thick ribbon", &[("Thickness", 0.06), ("Gain", 1.2), ("Hue", 0.85), ("Glow", 0.3)], &[]),
    b("gradient", "Sunset drift", &[("Speed", 0.05), ("Angle", 0.25)], &[]),
    b("gradient", "Turning rainbow", &[("Speed", 0.3)], &[("Angle", Round(0.05))]),
    b("noise", "Fog", &[("Scale", 3.0), ("Speed", 0.2)], &[]),
    b("noise", "Boiling", &[("Scale", 14.0), ("Speed", 2.5)], &[]),
    b("tunnel", "Wormhole", &[("Depth scale", 0.6), ("Speed", 2.5), ("Segments", 12.0)], &[("Hue", Round(0.05))]),
    b("tunnel", "Slow cathedral", &[("Depth scale", 0.2), ("Speed", 0.3), ("Segments", 6.0), ("Hue", 0.6)], &[]),
    b("starfield", "Warp speed", &[("Density", 20.0), ("Speed", 8.0), ("Brightness", 1.6)], &[]),
    b("starfield", "Quiet night", &[("Density", 12.0), ("Speed", 0.3), ("Brightness", 0.8)], &[]),
    b("particles", "Fountain", &[("Count", 240.0), ("Speed", 1.4), ("Gravity", 0.9), ("Spread", 0.25)], &[]),
    b("particles", "Embers", &[("Count", 160.0), ("Speed", 0.5), ("Gravity", -0.3), ("Spread", 0.9), ("Size", 0.006)], &[]),
    b("spiral", "Galaxy", &[("Arms", 2.0), ("Twist", 12.0), ("Speed", 0.6)], &[]),
    b("spiral", "Beat swirl", &[("Arms", 6.0), ("Speed", 1.5)], &[("Twist", Beats(0.1, 0.8, 8.0))]),
    b("voronoi", "Stained window", &[("Scale", 4.0), ("Speed", 0.15), ("Hue", 0.1)], &[]),
    b("voronoi", "Busy cells", &[("Scale", 14.0), ("Speed", 1.6)], &[("Hue", Round(0.06))]),
    b("lines", "Calm waves", &[("Lines", 4.0), ("Amplitude", 0.15), ("Frequency", 1.0), ("Speed", 0.6)], &[]),
    b("lines", "Bass strings", &[("Lines", 10.0), ("Frequency", 3.0), ("Speed", 2.0)], &[("Amplitude", Bass(0.05, 0.9))]),
    b("silk", "Royal purple", &[("Scale", 1.6), ("Speed", 0.2), ("Folds", 1.6), ("Hue", 0.75), ("Color spread", 0.12)], &[]),
    b("silk", "Liquid gold", &[("Scale", 2.4), ("Speed", 0.35), ("Folds", 3.0), ("Hue", 0.09), ("Color spread", 0.06)], &[]),
    b("silk", "Oil on water", &[("Scale", 3.5), ("Speed", 0.5), ("Folds", 2.5), ("Color spread", 1.0)], &[("Hue", Round(0.03))]),
    b("northern", "Arctic green", &[("Curtains", 4.0), ("Hue", 0.36)], &[]),
    b("northern", "Magenta storm", &[("Curtains", 6.0), ("Speed", 1.8), ("Height", 0.45), ("Hue", 0.82), ("Brightness", 1.3)], &[]),
    b("northern", "Sound curtains", &[("Curtains", 5.0), ("Hue", 0.5)], &[("Brightness", Level(0.2, 0.9)), ("Height", Bass(0.1, 0.7))]),
    b("caustics", "Swimming pool", &[("Scale", 6.0), ("Speed", 0.6), ("Sharpness", 8.0), ("Hue", 0.52)], &[]),
    b("caustics", "Deep sea", &[("Scale", 3.0), ("Speed", 0.25), ("Sharpness", 12.0), ("Hue", 0.62), ("Saturation", 1.0)], &[]),
    b("caustics", "Molten", &[("Scale", 8.0), ("Speed", 0.8), ("Sharpness", 6.0), ("Hue", 0.04), ("Saturation", 1.0)], &[]),
    b("beam_fan", "Club opener", &[("Beams", 12.0), ("Spread", 2.2), ("Speed", 1.2), ("Hue", 0.55), ("Haze", 0.8)], &[]),
    b("beam_fan", "Tight blades", &[("Beams", 5.0), ("Speed", 0.4), ("Width", 0.004), ("Hue", 0.33), ("Haze", 0.4)], &[("Spread", Beats(0.0, 0.6, 8.0))]),
    b("beam_fan", "Kick flare", &[("Beams", 9.0), ("Spread", 1.6)], &[("Width", Kick(0.05, 0.6)), ("Hue", Round(0.05))]),
    b("horizon", "Night drive", &[("Speed", 1.2), ("Hue", 0.87)], &[]),
    b("horizon", "Ice plain", &[("Speed", 0.5), ("Lines", 3.5), ("Hue", 0.5), ("Sun", 0.4), ("Glow", 0.6)], &[]),
    b("horizon", "Bass glow", &[("Speed", 2.0), ("Hue", 0.05)], &[("Glow", Bass(0.1, 1.0)), ("Sun", Level(0.3, 1.0))]),
    b("lava", "Lava lamp", &[("Blobs", 8.0), ("Speed", 0.5), ("Hue", 0.02)], &[]),
    b("lava", "Ink drops", &[("Blobs", 14.0), ("Size", 0.06), ("Speed", 1.4), ("Hue", 0.6), ("Edge", 0.02)], &[]),
    b("lava", "Soft bokeh", &[("Blobs", 16.0), ("Size", 0.05), ("Speed", 0.3), ("Edge", 0.6)], &[("Hue", Round(0.03))]),
    b("hex_pulse", "Reactor", &[("Size", 10.0), ("Speed", 0.8), ("Hue", 0.5)], &[]),
    b("hex_pulse", "Sparkle wall", &[("Size", 24.0), ("Speed", 0.6), ("Wave", 0.4), ("Random", 1.0), ("Hue", 0.8)], &[]),
    b("hex_pulse", "Shockwaves", &[("Size", 16.0), ("Speed", 1.5), ("Wave", 4.0), ("Gap", 0.02), ("Hue", 0.08), ("Random", 0.0)], &[]),
    b("kaleido_bloom", "Lotus", &[("Petals", 6.0), ("Speed", 0.4), ("Hue", 0.85)], &[]),
    b("kaleido_bloom", "Snow crystal", &[("Petals", 12.0), ("Speed", 0.3), ("Zoom", 1.2), ("Detail", 5.0), ("Hue", 0.5)], &[]),
    b("kaleido_bloom", "Breathing flower", &[("Petals", 8.0), ("Speed", 0.8)], &[("Zoom", Beats(0.2, 0.6, 8.0)), ("Hue", Round(0.04))]),
    b("sound_halo", "Eclipse", &[("Radius", 0.28), ("Height", 0.25), ("Hue", 0.08), ("Glow", 1.4)], &[]),
    b("sound_halo", "Spiky star", &[("Radius", 0.08), ("Height", 0.8), ("Thickness", 0.004), ("Glow", 0.3), ("Spin", 0.1)], &[("Hue", Round(0.05))]),
    // Effects
    b("color_adjust", "Warm and punchy", &[("Hue", 0.02), ("Saturation", 1.4), ("Contrast", 1.25)], &[]),
    b("color_adjust", "Black and white", &[("Hue", 0.0), ("Saturation", 0.0), ("Contrast", 1.2)], &[]),
    b("color_adjust", "Color carousel", &[("Saturation", 1.6)], &[("Hue", Round(0.08))]),
    b("rgb_shift", "Subtle fringe", &[("Amount", 0.003)], &[]),
    b("rgb_shift", "Kick split", &[("Angle", 0.1)], &[("Amount", Kick(0.0, 0.5))]),
    b("kaleidoscope", "Slow mandala", &[("Segments", 8.0), ("Zoom", 0.8)], &[("Rotation", Round(0.02))]),
    b("kaleidoscope", "Diamond", &[("Segments", 4.0), ("Rotation", 0.125), ("Zoom", 1.5)], &[]),
    b("kaleidoscope", "Beat zoom", &[("Segments", 12.0)], &[("Zoom", Beats(0.05, 0.4, 4.0)), ("Rotation", Round(0.03))]),
    b("pixelate", "Kick pixels", &[], &[("Cell Size", Kick(0.02, 0.5))]),
    b("posterize", "Pop art", &[("Levels", 3.0)], &[]),
    b("wave", "Underwater", &[("Amplitude", 0.015), ("Frequency", 4.0), ("Speed", 0.8)], &[]),
    b("glow", "Dreamy", &[("Radius (px)", 40.0), ("Intensity", 0.8), ("Threshold", 0.4)], &[]),
    b("trails", "Ghosts", &[("Decay", 0.93)], &[]),
    b("zoom_blur", "Kick rush", &[], &[("Amount", Kick(0.0, 0.8))]),
    b("crt", "Worn television", &[("Curvature", 0.2), ("Scanlines", 0.7)], &[]),
    b("glitch", "Nervous", &[("Amount", 0.03), ("Bands", 30.0), ("Rate (Hz)", 14.0), ("Density", 0.2)], &[]),
    b("glitch", "Meltdown", &[("Amount", 0.25), ("Bands", 8.0), ("Rate (Hz)", 10.0), ("Density", 0.9)], &[]),
    b("glitch", "Hits on the kick", &[("Bands", 16.0), ("Density", 0.7)], &[("Amount", Kick(0.0, 0.7))]),
    b("halftone", "Newspaper", &[("Dot size (px)", 6.0), ("Color", 0.0)], &[]),
    b("halftone", "Comic", &[("Dot size (px)", 14.0), ("Color", 1.0)], &[]),
    b("edge_glow", "Neon outline", &[("Radius (px)", 14.0), ("Edge strength", 5.0), ("Intensity", 2.0)], &[]),
    b("edge_glow", "Level outline", &[("Radius (px)", 10.0), ("Edge strength", 4.0)], &[("Intensity", Level(0.0, 1.0))]),
    b("emboss", "Stone", &[("Depth", 6.0), ("Distance (px)", 2.5), ("Color", 0.0)], &[]),
    b("tile", "Wall of nine", &[("Tiles", 3.0), ("Mirror", 0.0)], &[]),
    b("tile", "Mirror crowd", &[("Tiles", 6.0), ("Mirror", 1.0)], &[]),
    b("solarize", "Sweeping negative", &[], &[("Threshold", Sine(0.1, 0.9, 0.1))]),
    b("slitscan", "Time smear", &[("Slit position", 0.9), ("Shift (px)", 2.0)], &[]),
    b("strobe", "Slow pulse", &[("Rate (Hz)", 1.0), ("Duty", 0.7)], &[]),
    b("melt", "Wet paint", &[("Amount", 0.03), ("Scale", 2.0), ("Speed", 0.2), ("Drip", 0.2)], &[]),
    b("melt", "Mercury", &[("Amount", 0.1), ("Scale", 4.0), ("Speed", 0.9), ("Drip", 0.0)], &[]),
    b("melt", "Bass wobble", &[("Scale", 2.5), ("Speed", 0.8), ("Drip", 0.0)], &[("Amount", Bass(0.08, 0.6))]),
    b("prism", "Lens edge", &[("Spread", 0.05), ("Twist", 0.0)], &[]),
    b("prism", "Crystal", &[("Spread", 0.3), ("Twist", 0.3)], &[]),
    b("prism", "Kick burst", &[("Twist", 0.05)], &[("Spread", Kick(0.02, 0.9))]),
    b("contours", "Map lines", &[("Lines", 10.0), ("Width", 1.0), ("Drift", 0.0), ("Hue", 0.1), ("Picture", 0.5)], &[]),
    b("contours", "Neon topography", &[("Lines", 18.0), ("Width", 1.8), ("Drift", 0.4), ("Picture", 0.05)], &[("Hue", Round(0.04))]),
    b("hologram", "Blue projection", &[("Hue", 0.55), ("Lines", 90.0)], &[]),
    b("hologram", "Bad signal", &[("Hue", 0.35), ("Lines", 40.0), ("Flicker", 1.0), ("Split", 0.015)], &[]),
    b("glass_tiles", "Bathroom window", &[("Tiles", 24.0), ("Bend", 1.5), ("Edge", 0.3)], &[]),
    b("glass_tiles", "Turning lenses", &[("Tiles", 6.0), ("Bend", -1.5), ("Edge", 0.15)], &[("Turn", Round(0.01))]),
    b("heat_haze", "Desert road", &[("Amount", 0.012), ("Scale", 14.0), ("Speed", 1.2), ("Rise", 1.0)], &[]),
    b("heat_haze", "Behind the fire", &[("Amount", 0.05), ("Scale", 7.0), ("Speed", 2.2), ("Rise", 0.4)], &[]),
    b("oil_paint", "Impressionist", &[("Brush (px)", 10.0), ("Color", 1.4)], &[]),
    b("oil_paint", "Charcoal", &[("Brush (px)", 6.0), ("Color", 0.0)], &[]),
    b("woven", "Canvas cloth", &[("Threads", 120.0), ("Depth", 0.5), ("Gap", 0.0)], &[]),
    b("woven", "Basket", &[("Threads", 24.0), ("Depth", 1.0), ("Gap", 0.15)], &[]),
];

/// The ready-made presets for one shader.
pub fn builtin_presets(desc: &ShaderDesc) -> Vec<ShaderPreset> {
    let at = |name: &str| desc.params.iter().any(|p| p.name == name);
    BUILTIN
        .iter()
        .filter(|b| b.shader == desc.id)
        .map(|b| ShaderPreset {
            shader: b.shader.into(),
            name: b.name.into(),
            values: b.set.iter().filter(|(n, _)| at(n)).map(|(n, v)| (n.to_string(), *v)).collect(),
            mods: b.moves.iter().filter(|(n, _)| at(n)).map(|(n, m)| (n.to_string(), m.modulation())).collect(),
            ..Default::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaders;

    /// Every ready-made preset names a real shader and real settings, inside their ranges; names aren't used twice.
    #[test]
    fn ready_made_presets_fit_their_shaders() {
        let mut bad = Vec::new();
        for (i, b) in BUILTIN.iter().enumerate() {
            let Some(d) = shaders::effect(b.shader).or_else(|| shaders::generator(b.shader)) else {
                bad.push(format!("{}: no such shader", b.shader));
                continue;
            };
            for (n, v) in b.set {
                match d.params.iter().find(|p| p.name == *n) {
                    None => bad.push(format!("{} · {}: no setting {n} in {:?}", b.shader, b.name, d.params.iter().map(|p| p.name).collect::<Vec<_>>())),
                    Some(p) if *v < p.min || *v > p.max => bad.push(format!("{} · {}: {n} {v} is outside {}..{}", b.shader, b.name, p.min, p.max)),
                    _ => {}
                }
            }
            bad.extend(b.moves.iter().filter(|(n, _)| !d.params.iter().any(|p| p.name == *n)).map(|(n, _)| format!("{} · {}: moves {n}, not a setting", b.shader, b.name)));
            if BUILTIN[..i].iter().any(|o| o.shader == b.shader && o.name == b.name) {
                bad.push(format!("{} · {} twice", b.shader, b.name));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Saved and put back it's the same; other settings go to their defaults, locked ones stay, and a preset from a
    /// shader that had a setting this one hasn't still fits.
    #[test]
    fn a_preset_comes_back_as_it_was_saved() {
        let d = shaders::effect("glitch").unwrap();
        let m = Modulation { source: ModSource::AudioLow, amount: 0.3, ..Default::default() };
        let linked = Modulation { link: 9, ..m };
        let p = ShaderPreset::of(d, "Mine", &[0.2, 30.0, 5.0, 0.9], &[ParamMod { index: 1, m }, ParamMod { index: 2, m: linked }], 0.6, BlendMode::Add);
        let mut p: ShaderPreset = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!((p.mix, p.blend), (0.6, BlendMode::Add));
        let (mut v, mut mods) = (d.defaults(), vec![ParamMod { index: 0, m }]);
        p.apply(d, &mut v, &mut mods, |_| false);
        assert_eq!(v, vec![0.2, 30.0, 5.0, 0.9]);
        assert_eq!(mods, vec![ParamMod { index: 1, m }], "its own motion only; the project's modulator isn't in it");
        p.values.retain(|(n, _)| n != "Density");
        p.values.push(("Gone".into(), 4.0));
        p.values[0].1 = 99.0;
        let (mut v, mut mods) = (vec![0.0, 44.0], vec![ParamMod { index: 1, m: linked }]);
        p.apply(d, &mut v, &mut mods, |i| i == 1);
        assert_eq!(v, vec![0.3, 44.0, 5.0, 0.4], "clamped, locked, set, default");
        assert_eq!(mods, vec![ParamMod { index: 1, m: linked }], "a locked setting keeps its motion");
    }
}
