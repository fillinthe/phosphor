//! Outputs: projectors/screens, color correction, NDI.

use serde::{Deserialize, Serialize};

use crate::mapping::Mapping;

/// NDI network video output.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NdiSettings {
    pub enabled: bool,
    /// Shown to receivers as "COMPUTER (name)".
    pub name: String,
    pub fps: u32,
    /// The movie sound goes out with the picture.
    pub sound: bool,
}

impl Default for NdiSettings {
    fn default() -> Self {
        Self { enabled: false, name: "Phosphor".into(), fps: 60, sound: true }
    }
}

/// Color correction for an output or a mapping surface, so projectors, screens and materials can be matched.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorGrade {
    /// -1..1, 0 = unchanged.
    pub brightness: f32,
    /// 0..3, 1 = unchanged.
    pub contrast: f32,
    /// 0.2..3, 1 = unchanged (higher = brighter mid-tones).
    pub gamma: f32,
    /// 0..2, 1 = unchanged, 0 = black and white.
    pub saturation: f32,
    /// Red, green, blue gain 0..2 (white balance), 1 = unchanged.
    pub gains: [f32; 3],
}

impl Default for ColorGrade {
    fn default() -> Self {
        Self { brightness: 0.0, contrast: 1.0, gamma: 1.0, saturation: 1.0, gains: [1.0; 3] }
    }
}

impl ColorGrade {
    /// Shader uniform form: two vec4s where all zeros means "no change" (`grade_with()` in common.wgsl).
    pub fn uniforms(&self) -> [[f32; 4]; 2] {
        [
            [self.brightness, self.contrast - 1.0, self.gamma - 1.0, self.saturation - 1.0],
            [self.gains[0] - 1.0, self.gains[1] - 1.0, self.gains[2] - 1.0, 0.0],
        ]
    }

    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }

    /// Brightness, contrast, gamma, saturation, red, green, blue (`part` in `ControlTarget::Color`).
    pub const PARTS: [crate::mapping::TransformPart; 7] = {
        use crate::mapping::TransformPart as P;
        [
            P { name: "Brightness", min: -1.0, max: 1.0, log: false, default: 0.0 },
            P { name: "Contrast", min: 0.0, max: 3.0, log: false, default: 1.0 },
            P { name: "Gamma", min: 0.2, max: 3.0, log: true, default: 1.0 },
            P { name: "Saturation", min: 0.0, max: 2.0, log: false, default: 1.0 },
            P { name: "Red", min: 0.0, max: 2.0, log: false, default: 1.0 },
            P { name: "Green", min: 0.0, max: 2.0, log: false, default: 1.0 },
            P { name: "Blue", min: 0.0, max: 2.0, log: false, default: 1.0 },
        ]
    };

    pub fn part_mut(&mut self, part: usize) -> &mut f32 {
        match part {
            0 => &mut self.brightness,
            1 => &mut self.contrast,
            2 => &mut self.gamma,
            3 => &mut self.saturation,
            n => &mut self.gains[(n - 4).min(2)],
        }
    }

    /// Value `part` as 0..1 across its range.
    pub fn unit(&self, part: usize) -> f32 {
        let v = match part {
            0 => self.brightness,
            1 => self.contrast,
            2 => self.gamma,
            3 => self.saturation,
            n => self.gains[(n - 4).min(2)],
        };
        Self::PARTS[part.min(6)].to_unit(v)
    }

    pub fn set_unit(&mut self, part: usize, u: f32) {
        let part = part.min(6);
        *self.part_mut(part) = Self::PARTS[part].from_unit(u);
    }
}

/// One physical output (projector, screen, LED wall): its own size and mapping surfaces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputConfig {
    pub id: u64,
    pub name: String,
    pub enabled: bool,
    /// 0 × 0 follows the canvas size.
    pub width: u32,
    pub height: u32,
    pub mapping: Mapping,
    /// Also publish this output (after mapping) as its own Syphon source.
    pub syphon: bool,
    /// Color correction for this output.
    pub color: ColorGrade,
    /// The screen/projector this output goes to (`screens::screen_key`), "" = not chosen. Saved with the project.
    pub screen: String,
    /// Alignment grid drawn over this output (lining up projectors); off for the show.
    pub grid: GridOverlay,
    /// A photo of the stage from the projector's point of view, shown behind the editor only ("" = none).
    pub stage_photo: String,
    /// How strongly the stage photo shows over the output in the editor (0..1).
    pub stage_photo_opacity: f32,
    /// Where the stage photo sits over the output: x, y, width, height in output space (0..1; the whole output by
    /// default). Moved and sized in the Studio (its row in the tree, then the handles on the canvas).
    pub stage_photo_rect: [f32; 4],
    /// The stage photo hidden in the editor (its eye in the tree) without forgetting it.
    pub stage_photo_hidden: bool,
    /// The stage photo locked: no frame to drag on the canvas.
    pub stage_photo_locked: bool,
    /// Guides on the Studio canvas (editor only): (vertical, where in output space 0..1). Snap lands on them.
    pub guides: Vec<(bool, f32)>,
    /// The projector on this output, switched on/off and shuttered over PJLink.
    #[serde(default)]
    pub projector: Option<Projector>,
    /// What this output shows when it isn't mapped: `None` = the main mix, `Some(comp)` = that comp as its own program
    /// (a "master": several outputs, each its own mix).
    #[serde(default)]
    pub program: Option<u64>,
    /// Smooth slice edges: drawn at twice the size and scaled down (anti-aliasing; costs 4× the output's pixels).
    pub smooth: bool,
    /// Mirror the finished picture (rear projection, ceiling-mounted projectors).
    pub flip_x: bool,
    pub flip_y: bool,
    /// Show the picture this many frames late, to line up with slower projectors / LED processors (0 = none).
    pub delay_frames: u32,
    /// Hold the last picture while everything behind it keeps changing (not saved: a show opens live).
    #[serde(skip)]
    pub frozen: bool,
    /// A picture behind this output's slices (a backdrop, a building's texture) and how strongly it shows. "" = none.
    pub background: String,
    pub background_opacity: f32,
    /// Where it sits on the Stage layout (None = not placed yet: lined up after the placed ones).
    pub stage: Option<crate::StagePlace>,
}

impl crate::Composition {
    /// Every enabled output frozen (and at least one).
    pub fn outputs_frozen(&self) -> bool {
        let mut on = self.outputs.iter().filter(|o| o.enabled).peekable();
        on.peek().is_some() && on.all(|o| o.frozen)
    }

    pub fn freeze_outputs(&mut self, frozen: bool) {
        for o in &mut self.outputs {
            o.frozen = frozen;
        }
    }
}

/// Most frames an output can be held back (each one is a full picture in GPU memory).
pub const MAX_OUTPUT_DELAY: u32 = 10;

/// A network projector (PJLink): its address (IP or name, `:port` optional) and PJLink password (often empty).
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Projector {
    pub host: String,
    pub password: String,
}

/// A test grid over an output: cells across, a center crosshair and circle, in one color.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GridOverlay {
    pub on: bool,
    /// Cells across the width (the height follows the aspect so cells stay square).
    pub cells: u32,
    pub crosshair: bool,
    pub color: [u8; 3],
    /// Line width in pixels.
    pub width: f32,
    /// Which picture: the see-through grid, or a full-frame test pattern.
    pub pattern: TestPattern,
}

/// Test pictures for lining up projectors (MadMapper's TestCard / Test Pattern / Grid Generator).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestPattern {
    /// Grid lines, crosshair and border over the show (see-through).
    #[default]
    Grid,
    /// Grid, color bars, a gray ramp and colored corners (red top left, green top right, blue bottom right,
    /// yellow bottom left) so a flipped or rotated projector is obvious.
    Card,
    /// Seven color bars.
    Bars,
    /// All white: brightness and overlap checks.
    White,
    /// Black and white squares (the grid's cells).
    Checker,
    /// Black to white in ten steps: soft-edge and gamma checks.
    Ramp,
}

impl TestPattern {
    pub const ALL: [TestPattern; 6] = [TestPattern::Grid, TestPattern::Card, TestPattern::Bars, TestPattern::White, TestPattern::Checker, TestPattern::Ramp];

    pub fn name(self) -> &'static str {
        match self {
            TestPattern::Grid => "Grid",
            TestPattern::Card => "Test card",
            TestPattern::Bars => "Color bars",
            TestPattern::White => "White",
            TestPattern::Checker => "Checkerboard",
            TestPattern::Ramp => "Gray ramp",
        }
    }
}

impl Default for GridOverlay {
    fn default() -> Self {
        Self { on: false, cells: 8, crosshair: true, color: [255, 255, 255], width: 2.0, pattern: TestPattern::Grid }
    }
}

impl GridOverlay {
    /// What the `fs_grid` pass needs: p[0] = cells, line width, crosshair, pattern; p[1] = color.
    pub fn uniforms(&self) -> [[f32; 4]; 2] {
        [[self.cells.max(1) as f32, self.width.max(0.5), if self.crosshair { 1.0 } else { 0.0 }, self.pattern as u32 as f32], [self.color[0] as f32 / 255.0, self.color[1] as f32 / 255.0, self.color[2] as f32 / 255.0, 1.0]]
    }
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self { id: 0, name: "Output".into(), enabled: true, width: 0, height: 0, mapping: Mapping::default(), syphon: false, color: ColorGrade::default(), screen: String::new(), grid: GridOverlay::default(), stage_photo: String::new(), stage_photo_opacity: 0.5, stage_photo_rect: [0.0, 0.0, 1.0, 1.0], stage_photo_hidden: false, stage_photo_locked: false, guides: Vec::new(), projector: None, program: None, smooth: false, flip_x: false, flip_y: false, delay_frames: 0, frozen: false, background: String::new(), background_opacity: 1.0, stage: None }
    }
}

impl OutputConfig {
    /// What the output draws: its mapping, or, showing a comp as its program with mapping off, one full-size slice
    /// of that comp (its masks and test pattern kept). The engine reads this, never `mapping` directly.
    pub fn effective_mapping(&self) -> std::borrow::Cow<'_, crate::mapping::Mapping> {
        match self.program {
            Some(comp) if !self.mapping.active() => {
                let program = crate::mapping::Surface { id: u64::MAX - self.id, name: "Program".into(), layer: Some(comp), ..Default::default() };
                std::borrow::Cow::Owned(crate::mapping::Mapping {
                    enabled: true,
                    surfaces: vec![program],
                    masks: self.mapping.masks.clone(),
                    test_pattern: self.mapping.test_pattern,
                    ..Default::default()
                })
            }
            _ => std::borrow::Cow::Borrowed(&self.mapping),
        }
    }

    pub fn size(&self, canvas: (u32, u32)) -> (u32, u32) {
        if self.width == 0 || self.height == 0 { canvas } else { (self.width, self.height) }
    }
}

#[cfg(test)]
mod program_tests {
    use super::*;

    /// An output showing a comp draws it as one full-size slice; with its own mapping on, the mapping wins.
    #[test]
    fn a_program_is_one_full_slice_until_mapping_is_on() {
        let mut o = OutputConfig { id: 7, program: Some(31), ..Default::default() };
        let m = o.effective_mapping();
        assert!(m.active());
        assert_eq!(m.layer_feeds().collect::<Vec<_>>(), vec![31]);
        assert_eq!(m.surfaces[0].corners, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        o.mapping.enabled = true;
        o.mapping.add_surface(40);
        assert_eq!(o.effective_mapping().surfaces[0].id, 40, "its own mapping");
        o.program = None;
        o.mapping = Default::default();
        assert!(!o.effective_mapping().active(), "the main mix");
    }
}
