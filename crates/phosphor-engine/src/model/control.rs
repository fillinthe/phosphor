//! Controllers: what a MIDI/OSC/key input is, what it drives, ranges, mappings, app-wide controls.

use serde::{Deserialize, Serialize};

/// Where an external controller (MIDI, OSC) message comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ControlSource {
    MidiCc { channel: u8, cc: u8 },
    MidiNote { channel: u8, note: u8 },
    Osc { address: String },
    Key { key: String },
    /// A game controller's button, stick or trigger (gilrs name: "South", "LeftStickX", "RightTrigger2"…).
    Gamepad { input: String },
    /// A DMX channel (1–512) of a universe coming in over Art-Net or sACN (a lighting desk).
    Dmx { universe: u16, channel: u16 },
    /// An Arduino board's pin (Firmata): an analog input (A0…, a knob or sensor, 0..1) or a digital pin (a button).
    Arduino { pin: u8, analog: bool },
    /// An Elgato Stream Deck key (from 0, left to right, top to bottom; the Stream Deck +'s dial presses from 100).
    StreamDeck { key: u8 },
    /// A Stream Deck + dial turned (its own value, 0..1).
    StreamDeckDial { dial: u8 },
}

impl ControlSource {
    pub fn label(&self) -> String {
        match self {
            ControlSource::MidiCc { channel, cc } => format!("MIDI ch{} CC{cc}", channel + 1),
            ControlSource::MidiNote { channel, note } => format!("MIDI ch{} note {note}", channel + 1),
            ControlSource::Osc { address } => format!("OSC {address}"),
            ControlSource::Key { key } => format!("Key {key}"),
            ControlSource::Gamepad { input } => format!("Gamepad {input}"),
            ControlSource::Dmx { universe, channel } => format!("DMX u{universe} ch{channel}"),
            ControlSource::Arduino { pin, analog: true } => format!("Arduino A{pin}"),
            ControlSource::Arduino { pin, analog: false } => format!("Arduino pin {pin}"),
            ControlSource::StreamDeck { key } if *key >= 100 => format!("Stream Deck dial {} press", key - 99),
            ControlSource::StreamDeck { key } => format!("Stream Deck key {}", key + 1),
            ControlSource::StreamDeckDial { dial } => format!("Stream Deck dial {}", dial + 1),
        }
    }

    /// Press / release (pads, keys, gamepad buttons) rather than a value that moves (knobs, sticks, triggers).
    pub fn is_momentary(&self) -> bool {
        match self {
            ControlSource::MidiNote { .. } | ControlSource::Key { .. } | ControlSource::Arduino { analog: false, .. } | ControlSource::StreamDeck { .. } => true,
            ControlSource::Gamepad { input } => !(input.contains("Stick") || input.ends_with('Z') || input.ends_with("Trigger2") || input.starts_with("DPadX") || input.starts_with("DPadY")),
            _ => false,
        }
    }
}

/// What a controller drives. Values arrive normalized 0..1.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ControlTarget {
    MasterFade,
    LayerOpacity(u64),
    LayerEnabled(u64),
    GeneratorParam { layer: u64, index: usize },
    EffectParam { effect: u64, index: usize },
    EffectMix(u64),
    EffectEnabled(u64),
    TriggerClip { layer: u64, slot: usize },
    TriggerColumn(usize),
    LayerSpeed(u64),
    LayerFxBypass(u64),
    /// Movie loop in / out point (0..1 of the movie).
    LayerLoopIn(u64),
    LayerLoopOut(u64),
    /// Forward / reverse / ping-pong (0..1 picks one of three).
    LayerDirection(u64),
    /// Jump a movie to a point (0..1 of its length).
    LayerScrub(u64),
    /// Jump a movie back or forward by its jump step (a press).
    LayerJump { layer: u64, forward: bool },
    /// A widget on the Control Surface (its main value).
    Surface(u64),
    /// An XY pad's vertical value.
    SurfaceY(u64),
    /// One bar of a multi-slider (counted from 0).
    SurfaceBar { widget: u64, bar: u8 },
    /// A shared modulator's hand-set value (its "Hand / MIDI" source): one knob feeding a chain.
    Modulator(u64),
    /// App-wide controls (tempo, launch settings, audio…).
    App(AppControl),
    /// A movie layer's sound volume (0..1 = silent..2×).
    LayerVolume(u64),
    /// A text layer's words, from an OSC message that carries text (numbers do nothing here).
    LayerText(u64),
    /// Picks one of a layer's clips by value (0..1 across its clips; a knob or fader), and launches it.
    LayerClipPick(u64),
    /// A text layer in parts: the next / previous part (a press).
    LayerTextStep { layer: u64, forward: bool },
    /// Layer transform: position (0..1 = left/bottom..right/top), scale (0..1 = 0.05×..4×, log), rotation (0..1 = -180..180°).
    LayerX(u64),
    LayerY(u64),
    LayerScale(u64),
    LayerRotation(u64),
    /// One coordinate of a corner-pinned layer's corner: `point` 0–7 = (top-left x, y, top-right x, y, bottom-right
    /// x, y, bottom-left x, y), 0..1 across the canvas.
    LayerCorner { layer: u64, point: u8 },
    /// A layer's scale X / Y, depth, tilts or crop: `part` indexes `LayerTransform::PARTS`.
    LayerTransform { layer: u64, part: u8 },
    /// A text layer's size, outline or line spacing: `part` indexes `TextStyle::PARTS`.
    TextPart { layer: u64, part: u8 },
    /// A setting of a layer's shader fade (its transition shader's parameter `index`; not its progress).
    TransitionParam { layer: u64, index: usize },
    /// A setting of a layer's mixer plugin (FFGL mixer parameter `index`).
    MixerParam { layer: u64, index: usize },
    /// A mapping slice's opacity and on/off (MadMapper-style surface control; ids are unique across outputs).
    SliceOpacity(u64),
    SliceEnabled(u64),
    /// A layer's or group's blend mode (0..1 picks one; OSC can also send its name or its number).
    LayerBlend(u64),
    /// A light (LED / DMX fixture): `param` indexes `Fixture::PARAMS` (pan, tilt, dimmer, motion size, brightness).
    Fixture { fixture: u64, param: u8 },
    /// Plays one of a layer's clips at random (not the one playing): a button, a pad, or a timer (Autopilot).
    LayerRandomClip(u64),
    /// A menu action (File › Save, Edit › Add Layer, Quick › Surprise…), by its name: anything in the menus can be
    /// mapped to a pad, a key or OSC.
    Menu(String),
    /// Any button on screen, by its stable key (panel, label, which one) and the name shown for it.
    Button { key: u64, name: String },
    /// A mask's transform: `part` indexes `mapping::ShapeTransform::PARTS` (position X / Y, scale X / Y, rotation).
    MaskTransform { mask: u64, part: u8 },
    /// A slice's transform, the same five values (`mapping::ShapeTransform::PARTS`).
    SliceTransform { slice: u64, part: u8 },
    /// A mask's soft edge, on/off, inverted.
    MaskFeather(u64),
    MaskEnabled(u64),
    MaskInvert(u64),
    /// A slice's soft edge.
    SliceFeather(u64),
    /// A laser shape's setting: `field` indexes `LASER_FIELDS` (x, y, size, rotate, spin, draw…).
    LaserShape { shape: u64, field: u8 },
    /// A laser projector's brightness (`MASTER_ID`: every laser's).
    LaserBrightness(u64),
    /// Switch a laser projector to a look (a press; lit while it shows it).
    LaserLook { projector: u64, look: u64 },
    /// Switch an output to this layout (a press): it fades in, the output's other layouts fade out.
    Layout(u64),
    /// Stop what a layer is playing (a press; `MASTER_ID` = every layer).
    StopLayer(u64),
    /// Make a layer the selected one (a press): where clicked clips and files go, what the Inspector shows. For a
    /// button on a phone / TouchOSC (owner, 2026-11-14).
    SelectLayer(u64),
    /// An output's or a slice's color: `part` indexes `ColorGrade::PARTS` (brightness, contrast, gamma…).
    Color { owner: u64, part: u8 },
    /// Any slider on screen without a control of its own (a setting), by its stable key (panel, label, which one) and
    /// the name shown for it: limits, lock, snaps and mappings for every slider.
    Slider { key: u64, name: String },
    /// One of the named dials of a layer, group, clip or MASTER (`owner`; `MacroDial`): each drives its targets.
    Macro { owner: u64, index: u8 },
}

/// App-wide mappable controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AppControl {
    Tempo,
    TapTempo,
    Resync,
    FollowAudio,
    LaunchFade,
    FadeTime,
    LaunchTiming,
    LaunchStyle,
    MasterFxBypass,
    AudioGain,
    KickThreshold,
    Syphon,
    Ndi,
    Crossfader,
    /// Which Control Surface page shows (0..1 across the pages).
    SurfacePage,
    /// Movie sound, all layers (0..1 = silent..2×).
    MasterVolume,
    /// LED / DMX output on/off.
    Dmx,
    /// Cue list: next cue / previous cue.
    CueGo,
    CueBack,
    /// Ableton Link on/off.
    Link,
    /// A random look on every layer (`Composition::surprise`).
    Surprise,
    /// New values for the selected layer's generator and effects.
    Shuffle,
    /// Mute every sound Phosphor sends out.
    MuteSound,
    /// Even out the movies' loudness.
    AutoLevel,
    /// Phones / web may control the visuals (off = you take over).
    WebControl,
    /// Every output's projector (PJLink): switch on / switch off / shutter closed or open.
    ProjectorsOn,
    ProjectorsOff,
    ProjectorsShutter,
    /// The crossfader glides to the other side (A ↔ B) over the auto-fade time.
    AutoFade,
    /// The crossfader glides all the way to A / to B over the auto-fade time (the Mixer's A and B buttons).
    FadeToA,
    FadeToB,
    /// Every output holds its picture (on) / goes live again (off).
    FreezeOutputs,
    /// Cue list: a random cue (not the one on now).
    CueRandom,
    /// LED / DMX master level.
    DmxMaster,
    /// Every movie's speed (0..1 = a quarter to four times, the middle = as set).
    MasterSpeed,
    /// Every output fades to black (on) / back up (off).
    Blackout,
    /// Recall a Control Surface preset of the page showing (0..1 across its presets).
    SurfacePreset,
    /// Recall the next Control Surface preset of the page showing.
    SurfacePresetNext,
    /// Set list: the next song / the song before / a song by its place (0..1 across the songs).
    SongNext,
    SongBack,
    Song,
}

impl AppControl {
    pub const ALL: [AppControl; 41] = [
        AppControl::Tempo,
        AppControl::TapTempo,
        AppControl::Resync,
        AppControl::FollowAudio,
        AppControl::LaunchFade,
        AppControl::FadeTime,
        AppControl::LaunchTiming,
        AppControl::LaunchStyle,
        AppControl::MasterFxBypass,
        AppControl::AudioGain,
        AppControl::KickThreshold,
        AppControl::Syphon,
        AppControl::Ndi,
        AppControl::Crossfader,
        AppControl::SurfacePage,
        AppControl::MasterVolume,
        AppControl::Dmx,
        AppControl::CueGo,
        AppControl::CueBack,
        AppControl::Link,
        AppControl::Surprise,
        AppControl::Shuffle,
        AppControl::MuteSound,
        AppControl::AutoLevel,
        AppControl::WebControl,
        AppControl::ProjectorsOn,
        AppControl::ProjectorsOff,
        AppControl::ProjectorsShutter,
        AppControl::AutoFade,
        AppControl::FadeToA,
        AppControl::FadeToB,
        AppControl::FreezeOutputs,
        AppControl::CueRandom,
        AppControl::DmxMaster,
        AppControl::MasterSpeed,
        AppControl::Blackout,
        AppControl::SurfacePreset,
        AppControl::SurfacePresetNext,
        AppControl::SongNext,
        AppControl::SongBack,
        AppControl::Song,
    ];

    pub fn name(self) -> &'static str {
        match self {
            AppControl::Tempo => "Tempo (BPM)",
            AppControl::TapTempo => "Tap tempo",
            AppControl::Resync => "Resync beat",
            AppControl::FollowAudio => "Follow audio on/off",
            AppControl::LaunchFade => "Launch: fade on/off",
            AppControl::FadeTime => "Launch: fade time",
            AppControl::LaunchTiming => "Launch: now / beat / bar",
            AppControl::LaunchStyle => "Launch: fade style (all layers)",
            AppControl::MasterFxBypass => "Master FX bypass",
            AppControl::AudioGain => "Audio gain",
            AppControl::KickThreshold => "Kick threshold",
            AppControl::Syphon => "Syphon on/off",
            AppControl::Ndi => "NDI on/off",
            AppControl::Crossfader => "Crossfader (A to B)",
            AppControl::SurfacePage => "Control Surface page",
            AppControl::MasterVolume => "Master volume (movie sound)",
            AppControl::Dmx => "LED / DMX on/off",
            AppControl::CueGo => "Cue list: GO (next cue)",
            AppControl::CueBack => "Cue list: back",
            AppControl::Link => "Ableton Link on/off",
            AppControl::Surprise => "Surprise me (random look, all layers)",
            AppControl::Shuffle => "Shuffle the selected layer",
            AppControl::MuteSound => "Mute all sound",
            AppControl::AutoLevel => "Even out volume levels on/off",
            AppControl::WebControl => "Web control on/off (take over)",
            AppControl::ProjectorsOn => "Projectors: switch on (PJLink)",
            AppControl::ProjectorsOff => "Projectors: switch off (PJLink)",
            AppControl::ProjectorsShutter => "Projectors: shutter closed/open (PJLink)",
            AppControl::AutoFade => "Crossfader: auto-fade to the other side",
            AppControl::FadeToA => "Crossfader: glide to A",
            AppControl::FadeToB => "Crossfader: glide to B",
            AppControl::FreezeOutputs => "Freeze outputs (hold the picture)",
            AppControl::CueRandom => "Cue list: a random cue",
            AppControl::DmxMaster => "LED / DMX master",
            AppControl::MasterSpeed => "Master speed (every movie)",
            AppControl::Blackout => "Blackout (every output to black / back)",
            AppControl::SurfacePreset => "Control Surface preset",
            AppControl::SurfacePresetNext => "Control Surface: next preset",
            AppControl::SongNext => "Set list: next song",
            AppControl::SongBack => "Set list: song before",
            AppControl::Song => "Set list: song",
        }
    }

    /// The built-in OSC path segment, e.g. /phosphor/tempo.
    pub fn osc(self) -> &'static str {
        match self {
            AppControl::Tempo => "tempo",
            AppControl::TapTempo => "tap",
            AppControl::Resync => "resync",
            AppControl::FollowAudio => "follow",
            AppControl::LaunchFade => "launch/fade",
            AppControl::FadeTime => "launch/time",
            AppControl::LaunchTiming => "launch/timing",
            AppControl::LaunchStyle => "launch/style",
            AppControl::MasterFxBypass => "fxbypass",
            AppControl::AudioGain => "audio/gain",
            AppControl::KickThreshold => "audio/kick",
            AppControl::Syphon => "syphon",
            AppControl::Ndi => "ndi",
            AppControl::Crossfader => "crossfader",
            AppControl::SurfacePage => "surface/page",
            AppControl::MasterVolume => "volume",
            AppControl::Dmx => "dmx",
            AppControl::CueGo => "cue/go",
            AppControl::CueBack => "cue/back",
            AppControl::Link => "link",
            AppControl::Surprise => "surprise",
            AppControl::Shuffle => "shuffle",
            AppControl::MuteSound => "mute",
            AppControl::AutoLevel => "autolevel",
            AppControl::WebControl => "webcontrol",
            AppControl::ProjectorsOn => "projectors/on",
            AppControl::ProjectorsOff => "projectors/off",
            AppControl::ProjectorsShutter => "projectors/shutter",
            AppControl::AutoFade => "crossfader/auto",
            AppControl::FadeToA => "crossfader/a",
            AppControl::FadeToB => "crossfader/b",
            AppControl::FreezeOutputs => "outputs/freeze",
            AppControl::CueRandom => "cue/random",
            AppControl::DmxMaster => "dmx/master",
            AppControl::MasterSpeed => "speed",
            AppControl::Blackout => "blackout",
            AppControl::SurfacePreset => "surface/preset",
            AppControl::SurfacePresetNext => "surface/preset/next",
            AppControl::SongNext => "song/next",
            AppControl::SongBack => "song/back",
            AppControl::Song => "song",
        }
    }

    /// On/off controls: pads and keys flip them on each press.
    pub fn is_toggle(self) -> bool {
        matches!(self, AppControl::FollowAudio | AppControl::LaunchFade | AppControl::MasterFxBypass | AppControl::Syphon | AppControl::Ndi | AppControl::Dmx | AppControl::Link | AppControl::MuteSound | AppControl::AutoLevel | AppControl::WebControl | AppControl::ProjectorsShutter | AppControl::FreezeOutputs | AppControl::Blackout)
    }
}

/// How a 0..1 control value lands on its target: rescaled into `min..max`, optionally flipped.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ValueRange {
    pub min: f32,
    pub max: f32,
    pub invert: bool,
}

impl Default for ValueRange {
    fn default() -> Self {
        Self { min: 0.0, max: 1.0, invert: false }
    }
}

impl ValueRange {
    pub fn apply(&self, v: f32) -> f32 {
        let v = v.clamp(0.0, 1.0);
        let v = if self.invert { 1.0 - v } else { v };
        self.min + v * (self.max - self.min)
    }

    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The controller value (0..1) that `apply` would turn into `target` (controller feedback).
    pub fn unapply(&self, target: f32) -> f32 {
        let span = self.max - self.min;
        let v = if span.abs() < 1e-6 { 0.0 } else { ((target - self.min) / span).clamp(0.0, 1.0) };
        if self.invert { 1.0 - v } else { v }
    }
}

/// One thing a control drives, with its range. Used by controller mappings and surface widgets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub target: ControlTarget,
    #[serde(default)]
    pub range: ValueRange,
    /// The part of the fader this target listens to (Resolume's dial range): 0.0–0.33 = it runs its whole range
    /// over the first third and stays there; one knob can play several things one after another.
    #[serde(default, skip_serializing_if = "FaderPart::is_whole")]
    pub part: FaderPart,
    /// This target's own curve, steps or formula (the instant value effects), after the fader part.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fx: Vec<ValueFx>,
}

impl Binding {
    pub fn new(target: ControlTarget) -> Self {
        Self { target, range: ValueRange::default(), part: FaderPart::default(), fx: Vec::new() }
    }

    /// What the target gets for the control's value `v` (0..1): its part of the fader, its value effects, its range.
    pub fn value(&self, v: f32) -> f32 {
        self.range.apply(self.fx.iter().fold(self.part.apply(v), |v, fx| fx.apply(v)))
    }
}

/// A part of a fader's travel, spread back out to 0..1 (below it = 0, above it = 1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FaderPart {
    pub from: f32,
    pub to: f32,
}

impl Default for FaderPart {
    fn default() -> Self {
        Self { from: 0.0, to: 1.0 }
    }
}

impl FaderPart {
    pub fn is_whole(&self) -> bool {
        *self == Self::default()
    }

    pub fn apply(&self, v: f32) -> f32 {
        let (lo, hi) = (self.from.min(self.to), self.from.max(self.to));
        if hi - lo < 1e-6 { if v >= hi { 1.0 } else { 0.0 } } else { ((v - lo) / (hi - lo)).clamp(0.0, 1.0) }
    }
}

/// One control following another (VDMX: every control is a data source): whenever `source` changes, the target
/// gets its value through the binding's fader part, value effects and range.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Follow {
    pub source: ControlTarget,
    pub to: Binding,
}

fn yes() -> bool {
    true
}

/// A controller input (MIDI, OSC, key) driving a target.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ControlMap {
    pub source: ControlSource,
    pub target: ControlTarget,
    #[serde(default)]
    pub range: ValueRange,
    #[serde(default = "yes")]
    pub enabled: bool,
    /// What happens to the controller's value on the way (VDMX's data-source effects): curve, steps, formula,
    /// smoothing. Applied in order, before the range.
    #[serde(default)]
    pub fx: Vec<ValueFx>,
    /// Only while its control is on screen: one knob can drive different things on different pages / tabs.
    #[serde(default)]
    pub only_shown: bool,
}

impl ControlMap {
    pub fn new(source: ControlSource, target: ControlTarget) -> Self {
        Self { source, target, range: ValueRange::default(), enabled: true, fx: Vec::new(), only_shown: false }
    }

    /// The controller value (0..1) after the instant effects (curve, steps, formula); smoothing is the hub's.
    pub fn shape(&self, v: f32) -> f32 {
        self.fx.iter().fold(v.clamp(0.0, 1.0), |v, fx| fx.apply(v))
    }

    /// Seconds this mapping glides over (0 = it jumps).
    pub fn smoothing(&self) -> f32 {
        self.fx.iter().map(|f| if let ValueFx::Smooth(s) = f { *s } else { 0.0 }).fold(0.0, f32::max)
    }

    /// Seconds a drop takes (rises land at once): peak hold / fall (0 = drops land at once too).
    pub fn fall(&self) -> f32 {
        self.fx.iter().map(|f| if let ValueFx::Fall(s) = f { *s } else { 0.0 }).fold(0.0, f32::max)
    }

    /// Endless knob: the value per click (None = the controller sends positions).
    pub fn endless(&self) -> Option<f32> {
        self.fx.iter().find_map(|f| if let ValueFx::Endless(s) = f { Some(*s) } else { None })
    }

    /// Changes smaller than this are ignored (0 = none).
    pub fn dead_band(&self) -> f32 {
        self.fx.iter().map(|f| if let ValueFx::DeadBand(d) = f { *d } else { 0.0 }).fold(0.0, f32::max)
    }

    /// This mapping's own soft takeover (None = the app-wide setting).
    pub fn pickup(&self) -> Option<Pickup> {
        self.fx.iter().find_map(|f| if let ValueFx::Pickup(p) = f { Some(*p) } else { None })
    }

    /// Seconds each move waits before it lands (0 = straight away).
    pub fn delay(&self) -> f32 {
        self.fx.iter().map(|f| if let ValueFx::Delay(s) = f { *s } else { 0.0 }).sum()
    }
}

/// Where a control's value goes when it changes (besides back to the controller that moves it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SendTo {
    /// An OSC float (0..1) to the Control Surface's OSC-out host and port.
    Osc { address: String },
    /// A MIDI CC (0–127) on every MIDI output.
    MidiCc { channel: u8, cc: u8 },
    /// A MIDI note: on (127) above half, off below.
    MidiNote { channel: u8, note: u8 },
    /// An OSC float to another app (found with OSC Query): 0..1 scaled to its `min`..`max`.
    OscTo { host: String, port: u16, address: String, min: f32, max: f32 },
    /// An Arduino board's PWM pin (an LED's brightness, a servo…): 0..1 → 0..255.
    Arduino { pin: u8 },
}

impl SendTo {
    pub fn label(&self) -> String {
        match self {
            SendTo::OscTo { host, port, address, .. } => format!("OSC {host}:{port}{address}"),
            SendTo::Osc { address } => format!("OSC {address}"),
            SendTo::MidiCc { channel, cc } => format!("MIDI ch {} CC {cc}", channel + 1),
            SendTo::MidiNote { channel, note } => format!("MIDI ch {} note {note}", channel + 1),
            SendTo::Arduino { pin } => format!("Arduino pin {pin}"),
        }
    }
}

/// A control that sends its value out (VDMX's senders).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ControlSend {
    pub target: ControlTarget,
    pub to: SendTo,
}

impl crate::Composition {
    /// A layer's clip row on MIDI notes: slot 1 = `first`, slot 2 = `first + 1`… on `channel` (VDMX's detect range),
    /// replacing the row's note mappings.
    pub fn map_clip_row(&mut self, layer: u64, channel: u8, first: u8) {
        let row = |t: &ControlTarget| matches!(t, ControlTarget::TriggerClip { layer: l, .. } if *l == layer);
        self.control_maps.retain(|m| !(row(&m.target) && matches!(m.source, ControlSource::MidiNote { .. })));
        for slot in 0..self.clip_columns.max(1) {
            let Some(note) = (first as usize).checked_add(slot).filter(|n| *n <= 127) else { break };
            self.control_maps.push(ControlMap::new(ControlSource::MidiNote { channel: channel & 15, note: note as u8 }, ControlTarget::TriggerClip { layer, slot }));
        }
    }

    /// Moves a clip row's note mappings by `by` notes (a bank up / down on a grid controller).
    pub fn shift_clip_row(&mut self, layer: u64, by: i32) {
        for m in &mut self.control_maps {
            if let (ControlTarget::TriggerClip { layer: l, .. }, ControlSource::MidiNote { note, .. }) = (&m.target, &mut m.source)
                && *l == layer
            {
                *note = (*note as i32 + by).clamp(0, 127) as u8;
            }
        }
    }

    /// Where mappings get in each other's way, for each mapping (by index): the others moved by the same input
    /// (one knob, several things) and the others setting the same control (two inputs fight over it). Switched-off
    /// mappings don't count, nor two "only while shown" mappings sharing an input (that's paging, on purpose).
    pub fn mapping_clashes(&self) -> Vec<(Vec<usize>, Vec<usize>)> {
        let maps = &self.control_maps;
        (0..maps.len())
            .map(|i| {
                let m = &maps[i];
                let others = || (0..maps.len()).filter(move |&j| j != i && m.enabled && maps[j].enabled);
                let same_input = others().filter(|&j| maps[j].source == m.source && !(m.only_shown && maps[j].only_shown)).collect();
                let same_control = others().filter(|&j| maps[j].target == m.target && maps[j].source != m.source).collect();
                (same_input, same_control)
            })
            .collect()
    }

    /// Layers whose play direction a controller can switch at any moment: a mapping (MIDI / OSC / keys / DMX…) or a
    /// Control Surface widget aims at it. Their movies keep the frames just shown so a turn to reverse is instant.
    pub fn direction_switchable(&self) -> Vec<u64> {
        let widgets = self.surface.widgets.iter().flat_map(|w| w.bindings.iter().chain(&w.bindings_y).chain(&w.bindings_z).map(|b| &b.target));
        let mut out: Vec<u64> = self
            .control_maps
            .iter()
            .filter(|m| m.enabled)
            .map(|m| &m.target)
            .chain(widgets)
            .filter_map(|t| if let ControlTarget::LayerDirection(id) = t { Some(*id) } else { None })
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Copies of `maps` (input, range, value effects) aimed at `target` too; one already the same isn't added twice.
    pub fn paste_mappings(&mut self, maps: &[ControlMap], target: &ControlTarget) {
        for m in maps {
            let copy = ControlMap { target: target.clone(), ..m.clone() };
            if !self.control_maps.contains(&copy) {
                self.control_maps.push(copy);
            }
        }
    }
}

/// One step a controller's value goes through (0..1 in, 0..1 out).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ValueFx {
    /// Glide to each new value over this many seconds.
    Smooth(f32),
    /// Snap to this many steps (2 = off/on).
    Steps(u32),
    /// Ease: above 1 slow then fast, below 1 fast then slow (value ^ this).
    Curve(f32),
    /// A formula of `$VAL` (0..1), e.g. `1 - $VAL`, `$VAL * $VAL`, `sin($VAL * 3.14)`; the result is kept in 0..1.
    Formula(String),
    /// Each move lands this many seconds later (an echo of the hand).
    Delay(f32),
    /// On (1) at or above this, off (0) below: a fader as a switch.
    Threshold(f32),
    /// Kept between these two (the rest of the fader does nothing).
    Clamp(f32, f32),
    /// The range repeats this many times along the fader (0→1, 0→1…).
    Repeat(u32),
    /// Up to this much random jitter on each value.
    Randomize(f32),
    /// Rises land at once; drops take this many seconds (peak hold, like a VU meter).
    Fall(f32),
    /// A drawn curve: the output at evenly spaced points from 0 to 1, straight lines between.
    Lookup(Vec<f32>),
    /// Endless knob (relative MIDI): each message turns the value up or down by its count × this (0..1 per click);
    /// 1–63 = up, 65–127 = down (two's complement, the common encoder setting).
    Endless(f32),
    /// Ignore changes smaller than this (a jittery fader or sensor).
    DeadBand(f32),
    /// This mapping's own soft takeover, instead of the app-wide setting (MIDI / OSC panel).
    Pickup(Pickup),
}

/// What a fader does when it's somewhere else than the value it drives (soft takeover).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pickup {
    /// Nothing happens until the fader passes the value, then it takes over.
    #[default]
    Wait,
    /// The value glides to the fader.
    Glide,
    /// The value jumps to the fader straight away.
    Jump,
}

impl Pickup {
    pub const ALL: [Pickup; 3] = [Pickup::Wait, Pickup::Glide, Pickup::Jump];

    pub fn name(self) -> &'static str {
        match self {
            Pickup::Wait => "Wait for the fader",
            Pickup::Glide => "Glide to the fader",
            Pickup::Jump => "Jump",
        }
    }
}

impl ValueFx {
    pub fn name(&self) -> &'static str {
        match self {
            ValueFx::Smooth(_) => "Smooth",
            ValueFx::Steps(_) => "Steps",
            ValueFx::Curve(_) => "Curve",
            ValueFx::Formula(_) => "Formula",
            ValueFx::Delay(_) => "Delay",
            ValueFx::Threshold(_) => "Threshold",
            ValueFx::Clamp(..) => "Limit",
            ValueFx::Repeat(_) => "Repeat",
            ValueFx::Randomize(_) => "Jitter",
            ValueFx::Fall(_) => "Fall",
            ValueFx::Lookup(_) => "Drawn curve",
            ValueFx::Endless(_) => "Endless knob",
            ValueFx::DeadBand(_) => "Dead band",
            ValueFx::Pickup(_) => "Pickup",
        }
    }

    /// The instant ones; Smooth, Delay and Fall pass through here (they work over time).
    pub fn apply(&self, v: f32) -> f32 {
        match self {
            ValueFx::Smooth(_) | ValueFx::Delay(_) | ValueFx::Fall(_) | ValueFx::Endless(_) | ValueFx::DeadBand(_) | ValueFx::Pickup(_) => v,
            ValueFx::Threshold(t) => if v >= *t { 1.0 } else { 0.0 },
            ValueFx::Clamp(lo, hi) => v.clamp(lo.min(*hi), hi.max(*lo)),
            ValueFx::Repeat(n) => {
                let x = v * (*n).max(1) as f32;
                // The top of each repeat stays 1 (not back to 0), so a full fader still reads full.
                if v >= 1.0 { 1.0 } else { x.fract() }
            }
            ValueFx::Randomize(amount) => (v + (jitter() * 2.0 - 1.0) * amount.clamp(0.0, 1.0)).clamp(0.0, 1.0),
            ValueFx::Lookup(points) => lookup(points, v),
            ValueFx::Steps(n) => {
                let n = (*n).max(2) as f32 - 1.0;
                (v * n).round() / n
            }
            ValueFx::Curve(k) => v.clamp(0.0, 1.0).powf(k.max(0.05)),
            ValueFx::Formula(f) => crate::expr::eval(f, &|name| matches!(name, "$VAL" | "VAL").then_some(v as f64)).map_or(v, |r| (r as f32).clamp(0.0, 1.0)),
        }
    }
}

/// An endless knob's message (0..1 = MIDI 0..127) as clicks: 1–63 up, 65–127 down (two's complement), 0 / 64 none.
pub fn encoder_clicks(v: f32) -> i32 {
    let raw = (v.clamp(0.0, 1.0) * 127.0).round() as i32;
    if raw < 64 { raw } else { raw - 128 }
}

/// A drawn curve's value at `x` (0..1): straight lines between evenly spaced points (none = unchanged).
fn lookup(points: &[f32], x: f32) -> f32 {
    match points.len() {
        0 => x,
        1 => points[0].clamp(0.0, 1.0),
        n => {
            let at = x.clamp(0.0, 1.0) * (n - 1) as f32;
            let i = (at as usize).min(n - 2);
            let t = at - i as f32;
            (points[i] + (points[i + 1] - points[i]) * t).clamp(0.0, 1.0)
        }
    }
}

/// 0..1, different every call (Jitter): a shared xorshift, so values need no random crate.
fn jitter() -> f32 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static STATE: AtomicU64 = AtomicU64::new(0x2545_F491_4F6C_DD1D);
    let mut x = STATE.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    STATE.store(x, Ordering::Relaxed);
    (x >> 40) as f32 / (1u64 << 24) as f32
}

#[cfg(test)]
mod value_fx_tests {
    use super::*;

    #[test]
    fn a_target_can_listen_to_part_of_the_fader() {
        let mut b = Binding::new(ControlTarget::MasterFade);
        b.part = FaderPart { from: 0.5, to: 1.0 };
        b.range = ValueRange { min: 0.2, max: 1.0, invert: false };
        assert!((b.value(0.25) - 0.2).abs() < 1e-6, "below its part: the bottom of its range");
        assert!((b.value(0.75) - 0.6).abs() < 1e-6, "halfway through its part");
        assert!((b.value(1.0) - 1.0).abs() < 1e-6);
        b.fx.push(ValueFx::Steps(2));
        assert!((b.value(0.7) - 0.2).abs() < 1e-6, "its own steps: under half is off");
        // Saved the short way when nothing is set, and old saves (no part, no fx) still open.
        let plain = Binding::new(ControlTarget::MasterFade);
        let text = serde_json::to_string(&plain).unwrap();
        assert!(!text.contains("part") && !text.contains("fx"), "{text}");
        let old: Binding = serde_json::from_str(r#"{"target":"MasterFade","range":{"min":0.0,"max":1.0,"invert":false}}"#).unwrap();
        assert_eq!(old, plain);
    }

    #[test]
    fn clip_rows_map_to_runs_of_notes() {
        let mut c = crate::Composition { clip_columns: 4, ..Default::default() };
        c.map_clip_row(7, 0, 36);
        c.map_clip_row(7, 0, 40);
        let notes: Vec<u8> = c.control_maps.iter().filter_map(|m| if let ControlSource::MidiNote { note, .. } = m.source { Some(note) } else { None }).collect();
        assert_eq!(notes, vec![40, 41, 42, 43], "replaced, not added");
        assert_eq!(c.control_maps[3].target, ControlTarget::TriggerClip { layer: 7, slot: 3 });
        c.shift_clip_row(7, -8);
        assert!(matches!(c.control_maps[0].source, ControlSource::MidiNote { note: 32, .. }));
    }

    #[test]
    fn mappings_paste_onto_another_control() {
        let mut c = crate::Composition::default();
        let mut m = ControlMap::new(ControlSource::MidiCc { channel: 0, cc: 7 }, ControlTarget::MasterFade);
        m.fx.push(ValueFx::Smooth(0.2));
        c.control_maps.push(m.clone());
        c.paste_mappings(&[m.clone()], &ControlTarget::LayerOpacity(3));
        c.paste_mappings(&[m], &ControlTarget::LayerOpacity(3));
        assert_eq!(c.control_maps.len(), 2, "pasted once");
        assert_eq!(c.control_maps[1].target, ControlTarget::LayerOpacity(3));
        assert_eq!(c.control_maps[1].fx, vec![ValueFx::Smooth(0.2)]);
    }

    #[test]
    fn clashing_mappings_are_found() {
        let mut c = crate::Composition::default();
        let knob = ControlSource::MidiCc { channel: 0, cc: 7 };
        c.control_maps.push(ControlMap::new(knob.clone(), ControlTarget::MasterFade));
        c.control_maps.push(ControlMap::new(knob.clone(), ControlTarget::LayerOpacity(3)));
        c.control_maps.push(ControlMap::new(ControlSource::MidiCc { channel: 0, cc: 8 }, ControlTarget::MasterFade));
        c.control_maps.push(ControlMap::new(ControlSource::MidiCc { channel: 0, cc: 9 }, ControlTarget::LayerOpacity(4)));
        let found = c.mapping_clashes();
        assert_eq!(found[0], (vec![1], vec![2]), "same knob as 1, same control as 2");
        assert_eq!(found[1], (vec![0], vec![]));
        assert_eq!(found[3], (vec![], vec![]), "on its own");
        c.control_maps[1].enabled = false;
        assert_eq!(c.mapping_clashes()[0].0, Vec::<usize>::new(), "switched off doesn't count");
        c.control_maps[1].enabled = true;
        c.control_maps[0].only_shown = true;
        c.control_maps[1].only_shown = true;
        assert_eq!(c.mapping_clashes()[0].0, Vec::<usize>::new(), "paging on purpose");
    }

    #[test]
    fn value_effects_shape_a_controller() {
        let mut m = ControlMap::new(ControlSource::MidiCc { channel: 0, cc: 1 }, ControlTarget::MasterFade);
        assert_eq!(m.shape(0.3), 0.3);
        m.fx.push(ValueFx::Steps(5));
        assert!((m.shape(0.3) - 0.25).abs() < 1e-6, "5 steps: 0, .25, .5, .75, 1");
        m.fx = vec![ValueFx::Curve(2.0)];
        assert!((m.shape(0.5) - 0.25).abs() < 1e-6);
        m.fx = vec![ValueFx::Formula("1 - $VAL".into())];
        assert!((m.shape(0.2) - 0.8).abs() < 1e-6);
        m.fx = vec![ValueFx::Formula("$VAL * 3".into())];
        assert_eq!(m.shape(0.5), 1.0, "kept in 0..1");
        m.fx = vec![ValueFx::Formula("nonsense(".into())];
        assert_eq!(m.shape(0.4), 0.4, "a broken formula passes the value through");
        m.fx = vec![ValueFx::Smooth(0.5), ValueFx::Curve(1.0)];
        assert_eq!(m.smoothing(), 0.5);
    }

    #[test]
    fn switches_limits_repeats_jitter_and_drawn_curves() {
        let mut m = ControlMap::new(ControlSource::MidiCc { channel: 0, cc: 1 }, ControlTarget::MasterFade);
        m.fx = vec![ValueFx::Threshold(0.6)];
        assert_eq!((m.shape(0.59), m.shape(0.6)), (0.0, 1.0));
        m.fx = vec![ValueFx::Clamp(0.2, 0.7)];
        assert_eq!((m.shape(0.0), m.shape(0.5), m.shape(1.0)), (0.2, 0.5, 0.7));
        m.fx = vec![ValueFx::Repeat(4)];
        assert!((m.shape(0.3) - 0.2).abs() < 1e-6 && m.shape(1.0) == 1.0);
        m.fx = vec![ValueFx::Randomize(0.1)];
        let vals: Vec<f32> = (0..50).map(|_| m.shape(0.5)).collect();
        assert!(vals.iter().all(|v| (0.4..=0.6).contains(v)), "within the amount");
        assert!(vals.iter().any(|v| (v - 0.5).abs() > 0.01), "and it does move");
        // A V shape: 1 at the ends, 0 in the middle.
        m.fx = vec![ValueFx::Lookup(vec![1.0, 0.0, 1.0])];
        assert_eq!((m.shape(0.0), m.shape(0.25), m.shape(0.5), m.shape(1.0)), (1.0, 0.5, 0.0, 1.0));
        m.fx = vec![ValueFx::Fall(0.8)];
        assert_eq!((m.shape(0.3), m.fall()), (0.3, 0.8));
    }
}

#[cfg(test)]
mod direction_tests {
    use super::*;

    #[test]
    fn layers_with_a_mapped_direction_are_found() {
        let mut c = crate::Composition::default();
        assert!(c.direction_switchable().is_empty());
        c.control_maps.push(ControlMap::new(ControlSource::MidiCc { channel: 0, cc: 1 }, ControlTarget::LayerDirection(7)));
        c.control_maps.push(ControlMap::new(ControlSource::MidiCc { channel: 0, cc: 2 }, ControlTarget::LayerOpacity(8)));
        let mut off = ControlMap::new(ControlSource::MidiCc { channel: 0, cc: 3 }, ControlTarget::LayerDirection(9));
        off.enabled = false;
        c.control_maps.push(off);
        let mut w = crate::SurfaceWidget::default();
        w.bindings_y.push(Binding::new(ControlTarget::LayerDirection(3)));
        w.bindings.push(Binding::new(ControlTarget::LayerDirection(7)));
        c.surface.widgets.push(w);
        assert_eq!(c.direction_switchable(), vec![3, 7], "mapped or on a widget, each once; a switched-off mapping doesn't count");
    }
}

#[cfg(test)]
mod gamepad_tests {
    use super::ControlSource;

    #[test]
    fn gamepad_buttons_press_sticks_move() {
        let g = |s: &str| ControlSource::Gamepad { input: s.into() };
        assert!(g("South").is_momentary() && g("LeftTrigger").is_momentary());
        assert!(!g("LeftStickX").is_momentary() && !g("RightTrigger2").is_momentary() && !g("LeftZ").is_momentary());
        assert_eq!(g("South").label(), "Gamepad South");
    }
}
