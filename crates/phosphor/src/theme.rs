//! Phosphor's look: near-black panels (or as light as you like: `set_brightness`), one green accent, soft corners.

use eframe::egui::{self, Color32, CornerRadius, Stroke};

pub const WARN: Color32 = Color32::from_rgb(255, 140, 90);

// Named colors (docs/DESIGN.md, section 3). Each owns one meaning; panels never write a color of their own.

/// Record, arm, a destructive fill (white words on it); the status line's LIVE dot.
pub const RECORD: Color32 = Color32::from_rgb(225, 70, 60);
/// Danger in words and lines: LASERS ON, a laser's floor, a dark area. Brighter than `RECORD` so it reads as text.
pub const DANGER: Color32 = Color32::from_rgb(255, 80, 60);
/// A danger zone's see-through fill over a picture (below a laser's floor, a dark area); `strength` 0..1.
pub fn danger_fill(strength: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(255, 40, 30, (strength.clamp(0.0, 1.0) * 255.0) as u8)
}
/// Mapped to a controller, listening for one (Learn), a beat: gold.
pub const MAPPED: Color32 = Color32::from_rgb(255, 196, 70);
/// A see-through `MAPPED` (a loop's span on a bar, a mapped area); `strength` 0..1.
pub fn mapped_fill(strength: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(255, 196, 70, (strength.clamp(0.0, 1.0) * 255.0) as u8)
}
/// A favorite's star.
pub const FAVOURITE: Color32 = Color32::from_rgb(255, 210, 90);
/// A mask's outline and words on the mapping canvas.
pub const MASK: Color32 = Color32::from_rgb(255, 130, 80);
/// Points you drag on a canvas (mesh corners, laser points, a dark area that's on).
pub const HANDLE: Color32 = Color32::from_rgb(100, 210, 255);
/// Behind every picture (previews, tiles, thumbnails, scopes, laser canvases): near-black at any brightness, so a
/// picture's own black reads as black.
pub const PICTURE_BG: Color32 = Color32::from_rgb(5, 7, 8);
/// Grid lines and guides drawn over `PICTURE_BG`.
pub const PICTURE_GRID: Color32 = Color32::from_rgb(40, 42, 44);
/// Words drawn on a picture or a colored fill (a fader's value, a tab with no kind).
pub const ON_PICTURE: Color32 = Color32::from_gray(220);
/// Quiet words on a picture or `PICTURE_BG` (a placeholder "…", "no source", "Off" on a dark frame): a step below
/// `ON_PICTURE`, the same at any brightness (5.9:1 on `PICTURE_BG`).
pub const ON_PICTURE_WEAK: Color32 = Color32::from_gray(150);
/// See-through white over the show's picture (a hint drawn on an output, guide lines on a stage photo, a dimmed
/// picture's tint): `alpha` 0..255.
pub fn over_picture(alpha: u8) -> Color32 {
    Color32::from_white_alpha(alpha)
}
/// Banners and notices that float over everything (dark at any brightness, light words): a problem, good news,
/// Map mode, Learn.
pub const PROBLEM_FILL: Color32 = Color32::from_rgb(52, 26, 20);
pub const GOOD_FILL: Color32 = Color32::from_rgb(22, 40, 31);
pub const CONTROL_FILL: Color32 = Color32::from_rgb(14, 34, 40);
pub const MAPPED_FILL: Color32 = Color32::from_rgb(40, 34, 14);
/// The patch editor's block groups, in `patch::Group` order: pictures, color, warp, blur, mix (Numbers use
/// `Hue::Control`, Output the accent), and a Note.
pub const BLOCK_TINTS: [Color32; 6] = [
    Color32::from_rgb(70, 110, 160),
    Color32::from_rgb(150, 90, 150),
    Color32::from_rgb(170, 120, 60),
    Color32::from_rgb(80, 140, 130),
    Color32::from_rgb(110, 110, 170),
    Color32::from_rgb(120, 110, 70),
];
/// Video tracking's three kinds on the preview: a face, a hand, a body.
pub const TRACK_FACE: Color32 = Color32::from_rgb(255, 210, 80);
pub const TRACK_HAND: Color32 = Color32::from_rgb(90, 220, 255);
pub const TRACK_BODY: Color32 = Color32::from_rgb(170, 255, 120);
/// The Donate button (the same orange as the owner's other apps).
pub const DONATE: Color32 = Color32::from_rgb(0xff, 0x9a, 0x2e);

/// The brightness the interface is at (`set_brightness`), as f32 bits.
static BRIGHTNESS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn brightness() -> f32 {
    f32::from_bits(BRIGHTNESS.load(std::sync::atomic::Ordering::Relaxed))
}

/// A line that sits back: a resting border, a separator, a dot that's off. Follows the brightness.
pub fn line() -> Color32 {
    tone(palette(brightness()).stroke)
}

/// Words and borders a step quieter than the text: "not shown", a placeholder's icon, a hovered border.
/// Follows the brightness (lighter than the panel on the dark side, darker on the light side).
pub fn faint() -> Color32 {
    let s = palette(brightness()).stroke;
    if LIGHT.load(std::sync::atomic::Ordering::Relaxed) { tone(s.saturating_sub(80)) } else { tone(s.saturating_add(85)) }
}

/// Words a step quieter than the text (`hint`, a count, a "not set"): egui's `weak_text_color`, set by
/// `set_brightness` to read at 4.5:1 or better on every panel tone (`ink_at`). For painters with no `Ui` at hand;
/// never a hand-picked gray for words.
pub fn weak() -> Color32 {
    let g = WEAK.load(std::sync::atomic::Ordering::Relaxed);
    Color32::from_rgb(g[0], g[1], g[2])
}

/// `weak` as set by `set_brightness` (r, g, b).
static WEAK: AtomicRgb = AtomicRgb::new([132, 134, 135]);

/// Three bytes behind one atomic (no lock for a color read every frame).
struct AtomicRgb(std::sync::atomic::AtomicU32);

impl AtomicRgb {
    const fn new([r, g, b]: [u8; 3]) -> Self {
        Self(std::sync::atomic::AtomicU32::new(u32::from_be_bytes([0, r, g, b])))
    }
    fn load(&self, o: std::sync::atomic::Ordering) -> [u8; 3] {
        let [_, r, g, b] = self.0.load(o).to_be_bytes();
        [r, g, b]
    }
    fn store(&self, c: Color32, o: std::sync::atomic::Ordering) {
        self.0.store(u32::from_be_bytes([0, c.r(), c.g(), c.b()]), o);
    }
}

/// WCAG contrast ratio of two opaque colors (1 = the same, 21 = black on white).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let lum = |c: Color32| {
        let ch = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The quietest ink (a `tone`) that reads at `ratio` or better on `bg`: lighter than it on the dark side, darker on
/// the light side.
fn ink_at(bg: Color32, light: bool, ratio: f32) -> Color32 {
    let steps: Box<dyn Iterator<Item = u8>> = if light { Box::new((0..=bg.g()).rev()) } else { Box::new(bg.g()..=255) };
    steps.map(tone).find(|c| contrast(*c, bg) >= ratio).unwrap_or(if light { Color32::BLACK } else { Color32::WHITE })
}

/// Contrast the words keep on every panel tone (`set_brightness`): text, and quiet text (`weak`).
const TEXT_CONTRAST: f32 = 7.0;
const WEAK_CONTRAST: f32 = 4.6;

/// True while the interface is on the light side (`set_brightness` above about half).
static LIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Which accent color (index into `ACCENTS`).
static ACCENT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The accent colors to choose from: (name, on dark backgrounds, on light ones). Gold means "mapped" and orange
/// "warning", so neither is offered.
pub const ACCENTS: [(&str, [u8; 3], [u8; 3]); 5] = [
    ("Green", [120, 255, 170], [16, 138, 74]),
    ("Cyan", [90, 225, 255], [0, 118, 150]),
    ("Violet", [190, 160, 255], [104, 70, 190]),
    ("Pink", [255, 140, 200], [176, 40, 110]),
    ("Ice", [200, 230, 255], [60, 100, 150]),
];

/// The accent color: bright on dark backgrounds, deeper on light ones (readable as text).
pub fn accent() -> Color32 {
    let (_, dark, light) = ACCENTS[ACCENT.load(std::sync::atomic::Ordering::Relaxed).min(ACCENTS.len() - 1)];
    let [r, g, b] = if LIGHT.load(std::sync::atomic::Ordering::Relaxed) { light } else { dark };
    Color32::from_rgb(r, g, b)
}

/// Picks the accent color (call `set_brightness` after to repaint the widgets with it).
pub fn set_accent(i: usize) {
    ACCENT.store(i.min(ACCENTS.len() - 1), std::sync::atomic::Ordering::Relaxed);
}

pub fn accent_index() -> usize {
    ACCENT.load(std::sync::atomic::Ordering::Relaxed)
}

/// A color that comes from the show itself (a light's sent color, a picked swatch), not from the design: drawn as it is.
pub fn show_color([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// `base` nudged toward the accent (selected cards, the playing clip): works on any brightness.
pub fn tint(base: Color32, amount: f32) -> Color32 {
    base.lerp_to_gamma(accent(), amount)
}

/// What kind of thing something is, shown by one color everywhere (a panel's tab, a stripe on a clip or layer):
/// so a glance tells a movie from a generator from a camera, and an output panel from a controller panel. The
/// accent stays for "on / playing / selected"; gold means mapped, orange a warning, red record / delete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hue {
    /// Movies, pictures, the media bin, online media.
    Media,
    /// Generators, effects, shaders, visualizers.
    Effect,
    /// Cameras, screens, streams, NDI / Syphon in, sound in.
    Live,
    /// Text layers.
    Text,
    /// Outputs, mapping, screens, LEDs, streaming.
    Output,
    /// MIDI, OSC, controllers, modulators, the control surface.
    Control,
}

impl Hue {
    /// Its color: bright on dark backgrounds, deeper on light ones.
    pub fn color(self) -> Color32 {
        let (dark, light): ([u8; 3], [u8; 3]) = match self {
            Hue::Media => ([105, 150, 255], [40, 80, 190]),
            Hue::Effect => ([180, 140, 255], [105, 65, 190]),
            Hue::Live => ([70, 205, 190], [10, 120, 110]),
            Hue::Text => ([225, 210, 170], [120, 100, 50]),
            Hue::Output => ([245, 125, 170], [170, 40, 95]),
            Hue::Control => ([95, 205, 255], [0, 110, 160]),
        };
        let [r, g, b] = if LIGHT.load(std::sync::atomic::Ordering::Relaxed) { light } else { dark };
        Color32::from_rgb(r, g, b)
    }

    /// The kind of a layer or clip source (None: empty).
    pub fn of_source(s: &phosphor_engine::SourceSpec) -> Option<Hue> {
        use phosphor_engine::SourceSpec as S;
        Some(match s {
            S::None => return None,
            S::Image { .. } | S::Movie { .. } => Hue::Media,
            S::Generator(_) | S::Feed { .. } => Hue::Effect,
            // MilkDrop presets are drawn, like generators.
            S::Live { format, .. } if format == "milkdrop" => Hue::Effect,
            S::Live { .. } => Hue::Live,
            S::Text(_) => Hue::Text,
        })
    }
}

/// The interface brightness a fresh install starts at (Phosphor's usual near-black).
pub const DEFAULT_BRIGHTNESS: f32 = 0.35;

/// Named steps for the brightness menu.
pub const BRIGHTNESS_PRESETS: &[(&str, f32)] = &[("Darkest", 0.0), ("Dark", DEFAULT_BRIGHTNESS), ("Dim", 0.5), ("Soft light", 0.75), ("Light", 1.0)];

/// The background and widget tones at one brightness.
#[derive(Clone, Copy)]
struct Palette {
    panel: u8,
    window: u8,
    extreme: u8,
    faint: u8,
    noninteractive: u8,
    stroke: u8,
    inactive: u8,
    inactive_weak: u8,
    hovered: u8,
    hovered_weak: u8,
}

/// Anchors, blended in between. Two families: dark (light text) up to 0.5 = a lifted charcoal, light (dark text)
/// from just above 0.5 = soft gray, up to white at 1. No mid-gray in between, where neither text would read.
const ANCHORS: [(f32, Palette); 5] = [
    (0.0, Palette { panel: 6, window: 10, extreme: 0, faint: 14, noninteractive: 10, stroke: 28, inactive: 24, inactive_weak: 18, hovered: 38, hovered_weak: 32 }),
    (0.35, Palette { panel: 21, window: 27, extreme: 13, faint: 31, noninteractive: 27, stroke: 47, inactive: 45, inactive_weak: 39, hovered: 60, hovered_weak: 53 }),
    (0.5, Palette { panel: 44, window: 50, extreme: 32, faint: 54, noninteractive: 50, stroke: 72, inactive: 68, inactive_weak: 62, hovered: 84, hovered_weak: 77 }),
    (0.5001, Palette { panel: 206, window: 214, extreme: 226, faint: 198, noninteractive: 210, stroke: 170, inactive: 190, inactive_weak: 198, hovered: 176, hovered_weak: 184 }),
    (1.0, Palette { panel: 238, window: 246, extreme: 255, faint: 228, noninteractive: 242, stroke: 204, inactive: 222, inactive_weak: 230, hovered: 206, hovered_weak: 214 }),
];

fn palette(b: f32) -> Palette {
    let b = b.clamp(0.0, 1.0);
    let i = ANCHORS.iter().rposition(|(at, _)| *at <= b).unwrap_or(0).min(ANCHORS.len() - 2);
    let ((a0, p0), (a1, p1)) = (ANCHORS[i], ANCHORS[i + 1]);
    let t = ((b - a0) / (a1 - a0)).clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Palette {
        panel: m(p0.panel, p1.panel),
        window: m(p0.window, p1.window),
        extreme: m(p0.extreme, p1.extreme),
        faint: m(p0.faint, p1.faint),
        noninteractive: m(p0.noninteractive, p1.noninteractive),
        stroke: m(p0.stroke, p1.stroke),
        inactive: m(p0.inactive, p1.inactive),
        inactive_weak: m(p0.inactive_weak, p1.inactive_weak),
        hovered: m(p0.hovered, p1.hovered),
        hovered_weak: m(p0.hovered_weak, p1.hovered_weak),
    }
}

/// A gray with a hint of blue (Phosphor's panels aren't pure gray).
fn tone(g: u8) -> Color32 {
    Color32::from_rgb(g.saturating_sub(3), g.saturating_sub(1), g)
}

const LOGO_FAMILY: &str = "phosphor-logo";

/// The PHOSPHOR VJ wordmark at `size`, in the logo's font and the accent color (top bar, locked top bar).
pub fn logo(size: f32) -> egui::RichText {
    egui::RichText::new("PHOSPHOR VJ").font(egui::FontId::new(size, egui::FontFamily::Name(LOGO_FAMILY.into()))).color(accent())
}

/// The solid icons (a filled star for a favorite): draw an `icon::` glyph with `filled_icons(size)`.
const FILLED_ICONS: &str = "phosphor-fill";

pub fn filled_icons(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(FILLED_ICONS.into()))
}

/// A font taken from the system for a language the UI font can't draw (`i18n`).
pub struct SystemFont {
    pub bytes: std::sync::Arc<Vec<u8>>,
    /// Before the UI font (it draws everything: Vietnamese) or after it (only what the UI font lacks: Japanese,
    /// Chinese, Korean).
    pub first: bool,
}

/// The UI fonts, plus a system font for the language that needs one while it is on (`i18n`).
pub fn set_fonts(ctx: &egui::Context, system: Option<SystemFont>) {
    let mut fonts = egui::FontDefinitions::default();
    // The logo's font (Orbitron Bold, OFL, assets/fonts): only for the PHOSPHOR wordmark (`logo`).
    fonts.font_data.insert(LOGO_FAMILY.into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../../../assets/fonts/logo.ttf"))));
    fonts.families.insert(egui::FontFamily::Name(LOGO_FAMILY.into()), vec![LOGO_FAMILY.into()]);
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    egui_phosphor::add_font_bytes_as_family(&mut fonts, FILLED_ICONS, egui_phosphor::Variant::Fill.font_bytes());
    if let Some(SystemFont { bytes, first }) = system {
        // Hiragino sits higher than the UI font on a line: nudged down to share its baseline. (A font that draws
        // everything has no other face on its line to match.)
        let tweak = egui::FontTweak { y_offset_factor: if first { 0.0 } else { 0.07 }, ..Default::default() };
        fonts.font_data.insert("system".into(), std::sync::Arc::new(egui::FontData::from_owned((*bytes).clone()).tweak(tweak)));
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            let list = fonts.families.entry(family.clone()).or_default();
            // (Numbers and code keep their fixed-width face; only its missing letters come from the system font.)
            if first && family == egui::FontFamily::Proportional { list.insert(0, "system".into()) } else { list.push("system".into()) }
        }
    }
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context) {
    set_fonts(ctx, None);
    ctx.all_styles_mut(|s| {
        use egui::{FontId, TextStyle};
        // Compact: smaller labels so more controls fit on screen.
        s.text_styles = [
            // (10.5, was 9: status words, badges and counts are read at a glance in a dark room.)
            (TextStyle::Small, FontId::proportional(10.5)),
            (TextStyle::Body, FontId::proportional(11.5)),
            (TextStyle::Button, FontId::proportional(11.5)),
            (TextStyle::Heading, FontId::proportional(14.0)),
            (TextStyle::Monospace, FontId::monospace(10.5)),
        ]
        .into();
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(7.0, 3.0);
        s.spacing.slider_width = 150.0;
        s.spacing.slider_rail_height = 10.0;
        // One control height for every row (`ui::CONTROL_H`).
        s.spacing.interact_size.y = crate::ui::CONTROL_H;
        s.spacing.menu_margin = egui::Margin::same(6);
        // A scroll bar keeps room of its own: nothing sits under it (a slider's or loop mark's right end couldn't be
        // grabbed while a panel's bar was showing).
        let sc = &mut s.spacing.scroll;
        sc.floating_allocated_width = sc.bar_inner_margin + sc.bar_width + sc.bar_outer_margin;
        // Tooltips only when the pointer rests (a second), not as it passes over a list: they sit right under the
        // pointer and covered the next items ("Add a file" and the rows under it). Moving to a neighbor shows its
        // tooltip at once only inside the grace time, so a list doesn't flicker either.
        s.interaction.tooltip_delay = 1.0;
        s.interaction.tooltip_grace_time = 0.1;
    });
    // Tests run side by side and the brightness is shared: one setting it back here made another's reading wrong.
    #[cfg(test)]
    let _held = BRIGHTNESS_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    set_brightness(ctx, DEFAULT_BRIGHTNESS);
}

/// Held by the tests that change the brightness (and by `apply` in tests), so they don't change it under each other.
#[cfg(test)]
pub(crate) static BRIGHTNESS_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Tooltips on or off (off: for people who know the app; (i) help still opens on a click).
pub fn set_tooltips(ctx: &egui::Context, on: bool) {
    TOOLTIPS.store(on, std::sync::atomic::Ordering::Relaxed);
    ctx.all_styles_mut(|s| s.interaction.tooltip_delay = if on { 1.0 } else { f32::INFINITY });
}

static TOOLTIPS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn tooltips_on() -> bool {
    TOOLTIPS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Interface brightness, 0 = darkest, 1 = light (0.35 is Phosphor's usual look). Above the middle the text turns
/// dark and the accent deepens so everything stays readable.
pub fn set_brightness(ctx: &egui::Context, b: f32) {
    let light = b > 0.5;
    LIGHT.store(light, std::sync::atomic::Ordering::Relaxed);
    BRIGHTNESS.store(b.to_bits(), std::sync::atomic::Ordering::Relaxed);
    let p = palette(b);
    let accent = accent();
    let mut v = if light { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.panel_fill = tone(p.panel);
    v.window_fill = tone(p.window);
    v.extreme_bg_color = tone(p.extreme);
    v.faint_bg_color = tone(p.faint);
    v.widgets.noninteractive.bg_fill = tone(p.noninteractive);
    v.widgets.noninteractive.weak_bg_fill = tone(p.noninteractive);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, tone(p.stroke));
    v.widgets.inactive.bg_fill = tone(p.inactive);
    v.widgets.inactive.weak_bg_fill = tone(p.inactive_weak);
    v.widgets.hovered.bg_fill = tone(p.hovered);
    v.widgets.hovered.weak_bg_fill = tone(p.hovered_weak);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, accent.gamma_multiply(0.6));
    v.widgets.active.bg_fill = accent.gamma_multiply(if light { 0.55 } else { 0.35 });
    v.widgets.open.bg_fill = tone(p.hovered_weak);
    v.selection.bg_fill = accent.gamma_multiply(if light { 0.4 } else { 0.32 });
    v.selection.stroke = Stroke::new(1.0, accent);
    v.hyperlink_color = accent;
    // Words read on every panel tone: the hovered row (`faint_bg_color`) is the lightest one on the dark side and
    // the darkest on the light side, so ink that reads there reads everywhere. Text at 7:1 at least, quiet text
    // (`weak_text_color`, hints) at 4.6:1, never egui's text at 60% alpha (2.7:1 on the default charcoal).
    let worst = tone(p.faint);
    let text = ink_at(worst, light, TEXT_CONTRAST);
    // (Never quieter than egui's own text.)
    let further = |a: Color32, b: Color32| if (a.g() < b.g()) == light { a } else { b };
    let text = further(text, v.widgets.noninteractive.fg_stroke.color);
    let weak = ink_at(worst, light, WEAK_CONTRAST);
    v.widgets.noninteractive.fg_stroke.color = text;
    let button = v.widgets.inactive.fg_stroke.color;
    v.widgets.inactive.fg_stroke.color = further(button, text);
    v.weak_text_color = Some(weak);
    WEAK.store(weak, std::sync::atomic::Ordering::Relaxed);
    // Sliders: a thick filled bar with a thin line where the value sits (no round knob).
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.18 };
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(5);
        // Nothing grows when hovered or pressed (egui's default is a pixel each side): buttons stay put; hover and
        // press show in their color and outline.
        w.expansion = 0.0;
        // Every state has the same outline width (a resting button's is just invisible): egui sizes a button by its
        // outline, so a 0-wide resting outline and a 1-wide hovered one made every button 2 points smaller on hover
        // and moved its row.
        if w.bg_stroke.width < 1.0 {
            w.bg_stroke = Stroke::new(1.0, Color32::TRANSPARENT);
        }
    }
    let theme = if light { egui::Theme::Light } else { egui::Theme::Dark };
    ctx.set_visuals_of(theme, v);
    ctx.set_theme(theme);
}

#[cfg(test)]
mod brightness_tests {
    /// `line` and `faint` follow the brightness: faint reads against the panel on both sides of the middle.
    #[test]
    fn quiet_colours_follow_the_brightness() {
        let _held = super::BRIGHTNESS_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let ctx = eframe::egui::Context::default();
        for b in [0.0, 0.35, 0.5, 0.75, 1.0] {
            super::set_brightness(&ctx, b);
            let panel = super::palette(b).panel as i32;
            let faint = super::faint().g() as i32;
            assert!((faint - panel).abs() >= 70, "faint {faint} too close to the panel {panel} at {b}");
            assert_ne!(super::line(), super::faint());
        }
        super::set_brightness(&ctx, super::DEFAULT_BRIGHTNESS);
    }

    /// Words read at every brightness, on every panel tone: text at 7:1, quiet text (hints) at 4.5:1 or better, and
    /// quiet text stays quieter than text.
    #[test]
    fn words_keep_their_contrast() {
        let _held = super::BRIGHTNESS_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let ctx = eframe::egui::Context::default();
        for b in [0.0, 0.2, 0.35, 0.5, 0.51, 0.75, 1.0] {
            super::set_brightness(&ctx, b);
            let v = ctx.global_style().visuals.clone();
            let (text, weak) = (v.text_color(), v.weak_text_color());
            // (`theme::weak` is the same color, but a global: other tests set the brightness at the same time.)
            for bg in [v.panel_fill, v.window_fill, v.faint_bg_color, v.extreme_bg_color] {
                assert!(super::contrast(weak, bg) >= 4.5, "weak {weak:?} on {bg:?} at {b}: {:.2}", super::contrast(weak, bg));
                assert!(super::contrast(text, bg) >= 7.0, "text {text:?} on {bg:?} at {b}: {:.2}", super::contrast(text, bg));
            }
            assert!(super::contrast(text, v.panel_fill) > super::contrast(weak, v.panel_fill), "weak quieter than text at {b}");
        }
        super::set_brightness(&ctx, super::DEFAULT_BRIGHTNESS);
    }

    #[test]
    fn brightness_blends_between_anchors() {
        assert_eq!(super::palette(0.35).panel, 21, "the default is Phosphor's usual panel");
        assert!(super::palette(0.0).panel < super::palette(0.2).panel);
        assert!(super::palette(0.9).panel > super::palette(0.6).panel);
        assert!(super::palette(0.5).panel < 60 && super::palette(0.51).panel > 190, "no mid-gray");
        assert_eq!(super::palette(1.0).extreme, 255);
        assert_eq!(super::palette(-3.0).panel, super::palette(0.0).panel);
    }
}

/// Every non-ASCII character in the app's string literals must be in the UI fonts (missing ones draw as boxes).
#[cfg(test)]
#[test]
fn ui_text_has_glyphs() {
    let ctx = egui::Context::default();
    apply(&ctx);
    // Texture deltas must be taken or cleared (epaint checks on drop): nothing draws here.
    ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
    let mut missing = Vec::new();
    // The app, and the engine (its names and labels show in the UI too). Shaders and tests aren't UI.
    let mut stack = vec![
        std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src")),
        std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../phosphor-engine/src")),
    ];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            if p.extension().is_none_or(|e| e != "rs") || p.ends_with("tests.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&p).unwrap();
            for (n, line) in text.lines().enumerate() {
                let code = line.trim_start();
                if code.starts_with("//") {
                    continue;
                }
                // Characters between quotes, before any trailing comment.
                let code = code.split(" // ").next().unwrap_or(code);
                let mut in_str = false;
                for c in code.chars() {
                    if c == '"' {
                        in_str = !in_str;
                    } else if in_str && !c.is_ascii() && !('\u{E000}'..='\u{F8FF}').contains(&c) {
                        let ok = ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::proportional(14.0), c));
                        if !ok {
                            missing.push(format!("{c} (U+{:04X}) {}:{}", c as u32, p.display(), n + 1));
                        }
                    }
                }
            }
        }
    }
    // The language packs that use the UI font (Japanese, Chinese and Korean bring their own).
    for code in ["es", "de", "fr", "it", "pt-BR", "nl", "pl", "tr"] {
        let path = format!("{}/lang/{code}.json", env!("CARGO_MANIFEST_DIR"));
        let pack: std::collections::HashMap<String, String> = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        for c in pack.values().flat_map(|t| t.chars()).filter(|c| !c.is_ascii() && !('\u{E000}'..='\u{F8FF}').contains(c)).collect::<std::collections::BTreeSet<char>>() {
            if !ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::proportional(14.0), c)) {
                missing.push(format!("{c} (U+{:04X}) {path}", c as u32));
            }
        }
    }
    // Glyphs rasterised by `has_glyph` above leave a pending delta: take it so dropping the context is clean.
    ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
    assert!(missing.is_empty(), "glyphs the UI font can't draw:\n{}", missing.join("\n"));
}
