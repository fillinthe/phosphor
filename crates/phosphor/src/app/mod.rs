//! Top-level app: owns the composition, engine, dockable layout, and output window.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Color32};
use eframe::egui_wgpu;
use egui_dock::{DockArea, DockState, NodeIndex};
use egui_phosphor::regular as icon;
use phosphor_engine::{Composition, Engine, Mapping, ModInputs, wgpu};

pub(crate) use files::file_drag_point;

/// `State::preview_tex` for code that has split `State` into fields.
pub(crate) fn preview_lookup(keys: &[String], textures: &[Option<(egui::TextureId, (u32, u32), bool)>], key: &str) -> Option<egui::TextureId> {
    let i = keys.iter().position(|k| k == key)?;
    textures.get(i).copied().flatten().filter(|(_, _, ready)| *ready).map(|(t, ..)| t)
}
pub use quick::{Quick, quick_row};
use crate::audio::AudioInput;
use crate::bench::BenchConfig;
use crate::clock::Clock;
use crate::control::ControlHub;
use crate::media;
use crate::net::NetSession;
use crate::panels::{self, Tab, Viewer};
use crate::presets::PresetStore;
use crate::stats::{Snapshot, Stats};
use crate::stream::Streamer;
use crate::thumbs::Thumbs;
use crate::theme;


mod auto_show;
#[cfg(not(target_arch = "wasm32"))]
mod backgrounds;
mod welcome;
pub(crate) mod projects;
mod autopilot;
mod step_fires;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod beat_match;
mod bench_run;
mod click_probe;
mod window_fit;
mod cues;
mod setlist;
pub(crate) use cues::format_tc;
mod controls;
pub(crate) mod render_core;
#[cfg(not(target_arch = "wasm32"))]
mod render_switch;
mod files;
mod frame;
mod guard;
#[cfg(not(target_arch = "wasm32"))]
mod import;
mod init;
mod layout;
pub(crate) mod lock;
mod menus;
mod outputs;
pub(crate) mod play;
mod quick;
pub(crate) use quick::{dice, layers_quick_menu};
mod recording;
pub(crate) mod recorders;
mod computed;
mod follows;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod timeline_sound;
pub(crate) mod offline;
mod timeline;
#[cfg(not(target_arch = "wasm32"))]
mod timecode_out;
mod recovery;
mod readbacks;
pub(crate) mod whole_picture;
pub(crate) use readbacks::ReadFor;
mod render;
#[cfg(target_os = "macos")]
pub(crate) use render::publish_syphon;
mod settings;
mod areas;
mod panel_browser;
mod shortcut_keys;
mod web_control;
pub(crate) use web_control::web_badge;
#[cfg(not(target_arch = "wasm32"))]
mod convert_window;
mod status;
pub(crate) mod stills;
mod show;

#[allow(unused_imports)]
pub(crate) use layout::*;
#[allow(unused_imports)]
pub(crate) use menus::*;

const KEY_COMPOSITION: &str = "composition";
/// Set while the project lives in the recovery snapshot instead of `KEY_COMPOSITION` (`save_settings`).
const KEY_PROJECT_IN_RECOVERY: &str = "project_in_recovery";
/// Where eframe keeps the interface's memory (its `STORAGE_EGUI_MEMORY_KEY`): saved by `save_settings` here.
const KEY_EGUI_MEMORY: &str = "egui";
/// How often eframe saves the settings (and on quit). The project is in the recovery snapshot every 2 s; the rest
/// (layout, preferences) can wait: every 30 s it was a hitch in a big show.
const SETTINGS_EVERY: std::time::Duration = std::time::Duration::from_secs(5 * 60);
const KEY_LAYOUTS: &str = "layouts";
const KEY_DOCK: &str = "dock";
/// Set once the Stack trial is over (Clips and Layers are the layout again).
const KEY_STACK_RETIRED: &str = "stack_retired";
const KEY_STREAM: &str = "stream";
const KEY_RECORDERS: &str = "recorders";
const KEY_KNOWN_TABS: &str = "known_tabs";
const KEY_DETACHED: &str = "detached";
const KEY_FAVORITES: &str = "favorites";
const KEY_HIDDEN_FX: &str = "hidden_effects";
const KEY_MONITORS: &str = "monitors";
const KEY_RECENT: &str = "recent_effects";
const KEY_REMOTE_PASSWORD: &str = "remote_password";
const KEY_UPDATE_SKIP: &str = "update_skip";
/// "Install updates by themselves" ("0" = off).
const KEY_UPDATE_AUTO: &str = "update_auto";
/// Send crash reports by themselves ("1").
/// "Send problem reports" ("0" = off; unset = on). (The old opt-in "send_crashes" key isn't read: on is the default now.)
const KEY_SEND_PROBLEMS: &str = "send_problems";
const KEY_SHORTCUT_KEYS: &str = "shortcut_keys";
/// The one-time notice about what Phosphor sends by itself has been answered ("1").
const KEY_PRIVACY_NOTICE: &str = "privacy_notice";
/// The output movie sound plays on (empty = the default).
const KEY_SOUND_OUT: &str = "sound_out_device";
/// A player: the leader to follow every time Phosphor starts ("" = none).
const KEY_FOLLOW_AT_LAUNCH: &str = "follow_at_launch";
const KEY_FOLLOW_PASSWORD: &str = "follow_password";
const KEY_LOCK: &str = "lock";
const KEY_PANELS_LOCKED: &str = "panels_locked";
const KEY_RENDER_RATE: &str = "render_rate";
const KEY_SCREENS_DONT_WAIT: &str = "screens_dont_wait";
const KEY_RENDER_THREAD: &str = "render_thread";
const KEY_RECENT_PROJECTS: &str = "recent_projects";
/// In-window menu clicks, queued for `menu_actions`.
pub const MENU_REQUEST: &str = "phosphor_menu_request";
const KEY_PROJECT_PATH: &str = "project_path";
/// How the last run ended: "1" = with changes not saved to its file (asked about at the next launch), "discard" =
/// the user quit without saving (the saved file opens next time), "" = saved.
const KEY_QUIT_UNSAVED: &str = "quit_unsaved";
const KEY_AUTOSAVE: &str = "autosave";
/// Cache settings: days unused before the clean-up removes a clip copy or thumbnail (0 = never), and the most the
/// clip copies may take, in GB.
const KEY_CACHE_DAYS: &str = "cache_days";
const KEY_CACHE_GB: &str = "cache_gb";
const KEY_PROJECTS_AT_START: &str = "projects_at_start";
// (A new name: builds before 621 saved "off" without being asked, so their setting is left behind.)
const KEY_HELP_ICONS: &str = "help_icons_chosen";
const KEY_SLIDERS_JUMP: &str = "sliders_jump";
/// Ask "are you sure?" before removing things ("0": the user ticked Don't ask again).
const KEY_CONFIRM_REMOVES: &str = "confirm_removes";
const KEY_MEDIA_CLICK_PLAYS: &str = "media_click_plays";
/// Clip launches are undo steps ("1": the user switched it on).
const KEY_UNDO_PLAYBACK: &str = "undo_playback";
/// The Donate button in the top bar ("0": the user hid it).
const KEY_DONATE_SHOWN: &str = "donate_button";
/// The interface language (`i18n::Lang::code`).
const KEY_LANGUAGE: &str = "language";
const KEY_TOOLTIPS: &str = "tooltips";
/// How often autosave saves a changed project.
pub(crate) const AUTOSAVE_MINUTES: u32 = 5;
const KEY_WATCHED: &str = "watched_folders";
/// Set once the Library has been opened by default for an existing arrangement (0.2.67).
const KEY_LIBRARY_DEFAULT: &str = "library_default_v1";
const KEY_CONTROL: &str = "control";
const KEY_ACCOUNT_HELLO: &str = "account_hello_never";
const KEY_ACCOUNT_TAB_MOVED: &str = "account_tab_moved";
/// Set once the app has opened with the three areas (2026-10-19): the first time, it starts in Show.
const KEY_AREAS: &str = "areas_v2";
/// Every area's own arrangement (RON: [(area, dock, floating panels)]), and the area you were in.
const KEY_AREA_DOCKS: &str = "area_docks";
const KEY_AREA: &str = "area";
const KEY_BRIGHTNESS: &str = "ui_brightness";
const KEY_ACCENT: &str = "ui_accent";

/// State one output window (a separate OS window) reads each frame.
#[derive(Default)]
pub struct OutputShared {
    pub open: bool,
    pub name: String,
    /// 1-based position in the outputs list, shown by Identify.
    pub number: usize,
    /// Show the big Identify overlay until this time.
    pub identify_until: f64,
    pub texture: Option<egui::TextureId>,
    pub aspect: f32,
    /// Copy of the composition's mapping; the output window edits it when `edit_mapping` is on.
    pub mapping: Mapping,
    pub edit_mapping: bool,
    pub mapping_changed: bool,
    pub selected_surface: Option<u64>,
    /// Display the window was sent to, and whether it's fullscreen (for crash recovery).
    pub display: Option<u32>,
    pub fullscreen: bool,
    /// Move the output window to this display and go fullscreen: (display, step, frames waited).
    pub place: Option<(crate::screens::Display, u8, u32)>,
    /// Undo / redo asked for from this window (its keys or its buttons): steps back (-1) or forward (+1), taken by
    /// the app each frame.
    pub undo_steps: Vec<i8>,
    /// What the buttons in this window may do (set by the app each frame).
    pub can_undo: bool,
    pub can_redo: bool,
    /// A mouse button is down in this window (a drag in flight: no undo step until it's let go).
    pub pointer_down: bool,
    /// This output fills the screen Phosphor's own window is on (set by the app each frame): the way back is shown
    /// and the pointer stays, so nobody is left with a picture and no controls.
    pub over_controls: bool,
    /// Show the way back to a window until this time.
    pub way_back_until: f64,
    /// Go back to a normal window (Esc typed in Phosphor's own window while this output covers it).
    pub uncover: bool,
    /// When a full-screen output last checked it still covers its screen (macOS moves it now and then).
    pub cover_checked: f64,
    /// When that was last written to the log (once a minute at most).
    pub cover_logged: f64,
    /// A bare key (F, E, Esc) pressed once in this window and when: it acts on the second press (`pressed_twice`).
    pub armed: Option<(egui::Key, f64)>,
    /// Words for the main window's notice ("Press F again…"), taken by the app each frame (never shown on the output).
    pub said: Option<String>,
    /// The render thread is drawing the outputs (set by the app each frame): this window hands its surface over
    /// while nothing of the interface needs to be drawn on it.
    pub thread_presents: bool,
}

/// A launch: a clip, a whole column, or any new source on a layer. Fired now, or on the next
/// beat/bar, per the launch settings.
#[derive(Clone, Debug, PartialEq)]
pub enum Trigger {
    Clip { layer: u64, slot: usize },
    Column(usize),
    Source { layer: u64, source: phosphor_engine::SourceSpec, values: Vec<f32>, name: String },
}

impl Trigger {
    /// Does this launch put something on layer `id` (`MASTER_ID`: any layer)? A stop cancels the ones that do.
    fn lands_on(&self, id: u64) -> bool {
        let all = id == phosphor_engine::MASTER_ID;
        match self {
            Trigger::Clip { layer, .. } | Trigger::Source { layer, .. } => all || *layer == id,
            Trigger::Column(_) => all,
        }
    }
}

/// Everything panels can read and edit. Kept separate from the dock layout so both can be
/// borrowed mutably at once.
pub struct State {
    pub comp: Composition,
    /// The engine, the media players, Syphon out and the modulators' phases, shared with the render thread.
    pub core: render_core::Core,
    /// LED / DMX sender (Art-Net, sACN).
    #[cfg(not(target_arch = "wasm32"))]
    pub dmx: crate::dmx::DmxOut,
    /// Laser projectors' output (sends only while the lasers are armed).
    #[cfg(not(target_arch = "wasm32"))]
    pub lasers: crate::lasers::LaserOut,
    /// Records what the lights were sent, and plays it back instead of the live picture.
    #[cfg(not(target_arch = "wasm32"))]
    pub dmx_rec: crate::dmx_record::DmxRecorder,
    /// Projector control (PJLink) per output.
    #[cfg(not(target_arch = "wasm32"))]
    pub projectors: crate::pjlink::Projectors,
    /// The Scopes panel's measuring (only while it's on screen).
    pub scopes: crate::scopes::Scopes,
    /// "From a link…" (posts on X, Instagram…): the window and its download.
    #[cfg(not(target_arch = "wasm32"))]
    pub link_import: crate::panels::LinkImport,
    /// Packed shows saved and opened, and shows sent to / from other Phosphors.
    #[cfg(not(target_arch = "wasm32"))]
    pub packs: crate::panels::Packs,
    /// Library › Online: searches and downloads from free media libraries.
    #[cfg(not(target_arch = "wasm32"))]
    pub online: crate::panels::Online,
    /// Modulators › Live data: weather, the ISS, earthquakes.
    #[cfg(not(target_arch = "wasm32"))]
    pub feeds: crate::live_data::Feeds,
    /// LED / DMX › A real light…: the Open Fixture Library.
    #[cfg(not(target_arch = "wasm32"))]
    pub ofl: crate::ofl::Library,
    /// Shader Editor › Describe it… (the AI writes a shader).
    #[cfg(not(target_arch = "wasm32"))]
    pub ai_shader: crate::panels::AiShader,
    /// Stage scanner (patterns on an output, a camera watching): makes stage photos.
    #[cfg(not(target_arch = "wasm32"))]
    pub scanner: crate::scanner::Scanner,
    /// LED scanner (the lights blink codes, a camera watches): places LED fixtures where their lights really are.
    #[cfg(not(target_arch = "wasm32"))]
    pub led_scan: crate::led_scan::LedScanner,
    /// LED / DMX panel: one fixture lit (Flash / Chase) to find which string is which.
    #[cfg(not(target_arch = "wasm32"))]
    pub led_identify: crate::led_identify::Identify,
    /// LED / DMX panel › Find PixLites.
    #[cfg(not(target_arch = "wasm32"))]
    pub pixlites: crate::advatek::Search,
    /// MilkDrop layers' engines.
    #[cfg(not(target_arch = "wasm32"))]
    pub milkdrop: crate::milkdrop::Visualizers,
    #[cfg(not(target_arch = "wasm32"))]
    pub gdrop: crate::gdrop::GDrops,
    /// The G-Drop tiles' stills and live preview (Inputs).
    #[cfg(not(target_arch = "wasm32"))]
    pub gdrop_previews: crate::gdrop::Previews,
    /// 3D models shown as points (Designer).
    pub models: crate::models::Models,
    /// Data boxes (readings, web, timers, tables) and events (the desktop app: they read files, threads and the web).
    #[cfg(not(target_arch = "wasm32"))]
    pub data: crate::data::DataRun,
    /// Video tracking (faces, hands, body → `Track …` modulators).
    #[cfg(not(target_arch = "wasm32"))]
    pub tracker: crate::tracking::Tracker,
    /// Following another Phosphor (`crate::follow`): the link to the leader, and what this one sends when it leads.
    #[cfg(not(target_arch = "wasm32"))]
    pub following: Option<crate::follow::Link>,
    /// The Session reachable from the internet: the router's port opening while it's on (`crate::internet`).
    #[cfg(not(target_arch = "wasm32"))]
    pub internet: Option<crate::internet::Opening>,
    /// A player: follow this leader every time Phosphor starts (empty = don't).
    pub follow_at_launch: String,
    /// The leader's session password (sent when following; kept for a player that follows at launch).
    pub follow_password: String,
    #[cfg(not(target_arch = "wasm32"))]
    pub leader: crate::follow::Leader,
    /// FFGL plugins: the list found, and the instances drawing for effects and sources.
    #[cfg(target_os = "macos")]
    pub ffgl: crate::ffgl::Ffgl,
    /// A Resolume composition waiting for the deck choice.
    #[cfg(not(target_arch = "wasm32"))]
    pub avc_import: Option<import::AvcImport>,
    /// A MadMapper project read and waiting for "new project" or "add to this one".
    #[cfg(not(target_arch = "wasm32"))]
    pub mad_import: Option<crate::import::madmapper::MadFile>,
    /// Its pictures' sizes and whether each is on this Mac (visual id → (aspect, missing)), found on a thread of
    /// their own (a movie on a slow drive takes a while to open); the window waits for them.
    #[cfg(not(target_arch = "wasm32"))]
    pub mad_probe: import::MadProbe,
    /// A missing-media search running in the background.
    #[cfg(not(target_arch = "wasm32"))]
    pub relink: Option<std::sync::mpsc::Receiver<import::Relinked>>,
    /// Ableton Link session (None = Link off).
    #[cfg(not(target_arch = "wasm32"))]
    pub link: Option<crate::link::LinkSync>,
    /// The cue list while the show runs.
    pub cue_run: cues::CueRun,
    /// Autopilot's per-layer state (which clip, since when).
    pub(crate) autopilot: HashMap<u64, autopilot::AutoRun>,
    /// The step each firing step track was on last frame (`run_step_fires`).
    pub(crate) step_fired: HashMap<u64, usize>,
    /// Color tracks: the color each last painted (only a change is sent).
    pub(crate) step_painted: HashMap<u64, [f32; 3]>,
    pub(crate) render_state: Option<egui_wgpu::RenderState>,
    pub texture: Option<egui::TextureId>,
    texture_generation: u64,
    /// Per-layer thumbnail textures, keyed by layer id, with the size they were registered at.
    pub layer_textures: HashMap<u64, (egui::TextureId, (u32, u32))>,
    /// The size of each layer's own picture (image or movie frame) for the layers a slice shows: what the Studio's
    /// "Whole picture" works from. Filled after each render.
    pub picture_sizes: HashMap<u64, (u32, u32)>,
    /// Slices just given a picture, waiting for its size to show it whole (`whole_picture`): slice id, since when.
    pub whole_pending: Vec<(u64, f64)>,
    pub stats: Stats,
    pub selected: Option<u64>,
    /// More layers selected with Shift / Cmd-click: edits to the selected layer go to these too (`run_multi_edit`).
    pub also_selected: Vec<u64>,
    /// The selected layer as of the last frame (what changed since is copied to `also_selected`).
    pub multi_before: Option<phosphor_engine::LayerState>,
    /// The clip last clicked in the grid (layer, slot): the Inspector shows its settings while that layer is selected.
    pub selected_clip: Option<(u64, usize)>,
    /// More clips selected with Shift / Cmd-click: changes to the selected clip's play settings go to these too.
    pub also_clips: Vec<(u64, usize)>,
    /// The selected clip as of the last frame (`run_multi_edit`).
    pub clip_before: Option<phosphor_engine::Clip>,
    pub selected_surface: Option<u64>,
    /// Output windows by output id.
    pub output: Arc<Mutex<std::collections::HashMap<u64, OutputShared>>>,
    output_textures: HashMap<u64, (egui::TextureId, (u32, u32))>,
    /// Output being edited in the Mapping panel.
    pub mapping_output: u64,
    pub presets: PresetStore,
    /// Saved output + mapping setups (Mapping panel › Venues) and the name being typed.
    pub venues: PresetStore,
    /// Saved layers and effect chains (Presets panel), with the names being typed.
    pub layer_presets: PresetStore,
    pub chain_presets: PresetStore,
    /// Designer boxes saved by name.
    pub box_presets: PresetStore,
    pub surface_presets: PresetStore,
    pub mapping_presets: PresetStore,
    /// Name typed for the next Control Surface / mappings save.
    pub surface_preset_name: String,
    pub mapping_preset_name: String,
    /// Saved modulators (Modulators panel › Saved).
    pub modulator_presets: PresetStore,
    pub modulator_preset_name: String,
    pub layer_preset_name: String,
    pub chain_preset_name: String,
    pub venue_name: String,
    pub preset_name: String,
    /// A message worth showing the user (save failed, bad preset, …).
    pub notice: Option<String>,
    /// When the notice last changed (the message bar lets news go after a while).
    pub notice_since: f64,
    /// Next time movies' settings are saved into the media bin (`Composition::remember_media_settings`).
    pub media_memory_at: f64,
    /// The Convert window (right-click a media file > Convert…).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) convert: convert_window::ConvertUi,
    /// The File info window's file (right-click a media file).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) file_info: Option<crate::panels::FileInfo>,
    /// Opening the default audio input failed once (don't retry on every Quick action).
    pub audio_declined: bool,
    /// Clip cells drawn last frame (screen rect, layer, slot): where files dropped from the Finder land.
    pub clip_cells: Vec<(egui::Rect, u64, usize)>,
    pub audio: AudioInput,
    pub control: ControlHub,
    /// Mappings editor: what the next heard input is for, the new mapping being made, and search.
    pub listen_for: Option<ListenFor>,
    /// Learning a row (MIDI / OSC › Learn a row): which row, how many, and the first input once heard.
    pub row_learn: Option<(phosphor_engine::Row, usize, Option<phosphor_engine::ControlSource>)>,
    pub map_draft: Option<(phosphor_engine::ControlSource, Option<phosphor_engine::ControlTarget>)>,
    pub map_search: String,
    pub stream: Streamer,
    /// Waiting to start (true) or stop the stream on the next bar: (start, the bar it was asked in).
    pub stream_bar: Option<(bool, i64)>,
    pub stream_audio_devices: Vec<(i32, String)>,
    pub net: NetSession,
    net_audio: Vec<f32>,
    /// Audience play: whose turn it is.
    pub jam: play::Jam,
    pub pad: play::Pad,
    /// Auto show runtime (bar counter, level average).
    pub auto_run: auto_show::AutoShowRun,
    pub bug: crate::support::BugReport,
    /// Visual beat scans (Match the beat).
    #[cfg(not(target_arch = "wasm32"))]
    pub rhythm: crate::media::rhythm::Analyzer,
    pub updater: crate::update::Updater,
    /// Password phones need to control (viewing never needs it). Empty = no password.
    pub remote_password: String,
    /// How often the engine draws (Output panel); the UI repaints at the same pace.
    pub render_rate: phosphor_engine::RenderRate,
    pub render_pacer: crate::pacing::FramePacer,
    /// Output windows don't wait for each other's screens (`present`; Output panel).
    pub screens_dont_wait: bool,
    /// Draw and show the outputs on a thread of their own (Output panel › Render thread; `crate::render_thread`).
    pub render_thread: bool,
    /// Why the render thread isn't running although asked for (this graphics setup, or it failed this run).
    pub render_thread_note: Option<String>,
    pub require_password: bool,
    /// When someone last changed something from the web, and who (the web control badge).
    pub web_activity: Option<(f64, String)>,
    /// Changes made from phones / browsers, newest last (Devices panel).
    pub(crate) web_log: Vec<web_control::WebChange>,
    /// Menu actions a pad, key or OSC asked for (run with the menus, next frame).
    pub(crate) menu_requests: Vec<crate::menu::Action>,
    /// Mapped presses for buttons on screen (handed to `ui::press` each frame).
    pub(crate) button_presses: Vec<u64>,
    /// Mapped values for on-screen sliders (`Deferred::Slider`), handed over at the start of a frame.
    pub(crate) slider_values: Vec<(u64, f32)>,
    /// GPU errors are logged instead of ending the show (`gpu_guard`).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) gpu_guard: Option<crate::gpu_guard::GpuGuard>,
    #[cfg(not(target_arch = "wasm32"))]
    pub dialogs: crate::dialogs::Dialogs,
    #[cfg(not(target_arch = "wasm32"))]
    pub folders: crate::folders::FolderWatcher,
    pub explorer: crate::explorer::ExplorerState,
    pub editor: crate::explorer::EditorState,
    pub palette: crate::explorer::PaletteState,
    /// Previews requested by panels this frame (key, item); rendered on the next frame.
    pub preview_wants: Vec<(String, phosphor_engine::PreviewItem, bool)>,
    pub(crate) preview_keys: Vec<String>,
    /// When preview stills are taken again.
    preview_stills: stills::Stills,
    /// Preview i's texture, its size, and whether it shows what was asked for now.
    pub(crate) preview_textures: Vec<Option<(egui::TextureId, (u32, u32), bool)>>,
    /// A panel to bring to the front (set by explorer actions and the palette).
    pub open_tab: Option<Tab>,
    /// The panel browser window is open (View › Panel Browser…).
    pub panel_browser: bool,
    /// Dragging in the Preview moves the selected layer's shader points (ISF point inputs).
    pub mouse_to_shaders: bool,
    /// File › New from Template is open.
    pub templates_open: bool,
    /// File › Projects… (every saved project, one click to open).
    pub(crate) projects: projects::ProjectsUi,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) backgrounds: backgrounds::Backgrounds,
    /// A snapshot of this output was asked for (Output panel); the app saves it.
    pub snapshot_output: Option<u64>,
    /// Make this clip's grid picture from its layer's picture now (layer, slot).
    pub clip_thumb_request: Option<(u64, usize)>,
    /// The timeline's playhead (seconds), playing since (app time, playhead then), and where its values were last set.
    pub timeline_pos: f64,
    pub timeline_play: Option<(f64, f64)>,
    pub timeline_applied: Option<f64>,
    /// Recording: moving a track's control while the timeline plays keys it. What each track was last set to
    /// (a different value now = moved by hand).
    pub timeline_record: bool,
    /// The timeline's sound track playing (and its waveform).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) timeline_sound: Option<timeline_sound::TimelineSound>,
    /// The timeline just started (or jumped) while playing: events right at the playhead fire too.
    pub timeline_fresh: bool,
    pub timeline_set: Vec<(phosphor_engine::ControlTarget, f32)>,
    /// More file recorders at once, each with its own source (`recorders`).
    pub recorders: Vec<crate::stream::Streamer>,
    /// Rendering the show to a movie offline (the show's clock steps frame by frame), and its settings.
    pub offline: Option<offline::Offline>,
    pub offline_setup: offline::OfflineSetup,
    /// LTC out (timecode audio), while it's switched on.
    #[cfg(not(target_arch = "wasm32"))]
    pub ltc_out: Option<timecode_out::LtcOut>,
    /// A reference picture's colors, worked out on a worker thread (layer, average and spread per channel).
    #[cfg(not(target_arch = "wasm32"))]
    pub color_ref: Option<std::sync::mpsc::Receiver<(u64, Result<[(f32, f32); 3], String>)>>,
    /// Mappings copied from a control's menu (their target is replaced on paste).
    pub maps_clipboard: Vec<phosphor_engine::ControlMap>,
    /// Each followed control's value last frame (`run_follows` hands on changes only).
    pub follow_seen: std::collections::HashMap<phosphor_engine::ControlTarget, f32>,
    /// Each dial's value last frame (`run_dials` hands on changes only).
    pub dial_seen: std::collections::HashMap<(u64, usize), f32>,
    /// Modulators open in a window of their own (`panels::modulator_windows`), by id.
    pub mod_windows: Vec<u64>,
    /// Every control by name, shared by the panels and menus that list them (`State::targets`).
    pub targets_cache: crate::control::TargetsCache,
    pub fx_browser: Option<crate::explorer::FxBrowser>,
    pub monitors: std::collections::HashMap<u8, panels::MonitorCfg>,
    /// Monitor pictures requested this frame: (monitor number, source, width, height).
    pub monitor_wants: Vec<(u8, u64, u32, u32)>,
    /// Preview windows keeping last frame's picture this frame (frame-rate cap), and when each last drew.
    pub monitor_held: Vec<u8>,
    pub monitor_drawn: HashMap<u8, f64>,
    /// Preview windows' pictures by window number, with the engine texture each was made from (re-linked when that
    /// texture is replaced).
    monitor_textures: HashMap<u8, (egui::TextureId, egui_wgpu::wgpu::Texture)>,
    pub displays: Vec<crate::screens::Display>,
    /// Screens unplugged / plugged back in: hides an output whose screen went away, restores it when it's back.
    #[cfg(not(target_arch = "wasm32"))]
    pub screen_watch: crate::screen_watch::ScreenWatch,
    /// Set by panels: open a new monitor with this source.
    pub new_monitor: Option<panels::MonitorSource>,
    pub snapshot_requested: bool,
    /// A layer / group / comp to save a picture of (read back next frame), and the picture once it's here.
    pub snapshot_source: Option<u64>,
    pub snapshot_ready: Option<(u32, u32, Vec<u8>)>,
    /// Pictures read back once for the app, not here yet (`read_back`).
    pub(crate) readbacks: readbacks::Readbacks,
    /// A project just saved whose picture (of the mix) is being read back for the Projects window.
    pub(crate) project_picture: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub isf: crate::isf_lib::IsfLibrary,
    /// Effect chain copied with the Copy button, for pasting onto another layer or MASTER.
    pub fx_clipboard: Vec<phosphor_engine::EffectState>,
    pub thumbs: Thumbs,
    pub media_view: panels::MediaView,
    /// Map mode: click any control, then move a knob / send OSC / press a key to link them.
    pub map_mode: bool,
    /// The controls are locked (player mode, `app::lock`): panels still shown leave out what edits the show.
    pub controls_locked: bool,
    /// Effects fading in after being added: (effect id, start time, seconds, final mix).
    pub fx_fades: Vec<(u64, f32, f32, f32)>,
    /// The project file being worked on (Save writes here).
    pub project_path: Option<String>,
    /// Save the project by itself every `AUTOSAVE_MINUTES` when it changed (File › Autosave).
    pub autosave: bool,
    /// When autosave last looked, and a hash of what was last written (only a changed project is saved).
    autosave_at: f64,
    saved_hash: u64,
    /// `history.generation()` as of the last save or open: the project is "edited" (window title, the question
    /// before New) while they differ.
    saved_generation: u64,
    /// The project as last handed to a thread (saves, the recovery snapshot), shared: handed over again without a copy
    /// while it hasn't changed (`shared_comp`).
    #[cfg(not(target_arch = "wasm32"))]
    shared: Option<std::sync::Arc<Composition>>,
    /// Saves are written on a thread of their own (a slow drive never stops the show).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) project_saver: crate::project_save::ProjectSaver,
    /// phosphorfx.com account and the project open from it (id, name).
    pub account: crate::account::Account,
    pub account_ui: crate::panels::AccountUi,
    pub cloud_project: Option<(String, String)>,
    /// Account window open (top bar), and the startup hello about accounts (until "Don't show again").
    pub account_window: bool,
    pub account_hello: bool,
    pub account_hello_never: bool,
    pub recent: Vec<String>,
    pub history: crate::history::History,
    pub export: ExportUi,
    #[cfg(any(target_os = "macos", windows))]
    pub ndi: crate::ndi::Ndi,
    /// Phosphor as a camera in other apps (macOS camera extension).
    #[cfg(target_os = "macos")]
    pub vcam: crate::virtual_camera::VirtualCamera,
    #[cfg(windows)]
    pub spout: crate::spout::Spout,
    pub clock: Clock,
    pub pending_triggers: Vec<Trigger>,
    /// A project was just loaded: the frame clears what the panels remember of the old one (canvas selections).
    pub project_opened: bool,
    /// Which bank of clip columns the grid and the number keys address.
    pub clip_page: usize,
    /// This frame's audio/LFO signals, also shown in the Audio panel.
    pub mod_inputs: ModInputs,
}

impl State {
    pub fn aspect(&self) -> f32 {
        self.comp.width as f32 / self.comp.height.max(1) as f32
    }

    pub fn add_layer(&mut self) -> u64 {
        let id = self.comp.add_layer().id;
        self.selected = Some(id);
        log::info!(target: "phosphor::action", "layer added: {}", self.comp.layer(id).map_or("?", |l| l.name.as_str()));
        id
    }

    /// A monitor's picture (from the previous frame).
    pub fn monitor_tex(&self, n: u8) -> Option<egui::TextureId> {
        self.monitor_textures.get(&n).map(|(t, _)| *t)
    }

    /// A rendered explorer/editor/clip preview by key (from the previous frame).
    pub fn preview_tex(&self, key: &str) -> Option<egui::TextureId> {
        preview_lookup(&self.preview_keys, &self.preview_textures, key)
    }

    /// Remembers the project file (title, Save, Open Recent).
    /// Closes output windows whose output no longer exists (removed, or replaced by a venue).
    pub fn close_stale_outputs(&mut self) {
        let live: std::collections::HashSet<u64> = self.comp.outputs.iter().map(|o| o.id).collect();
        self.output.lock().unwrap().retain(|id, _| live.contains(id));
    }

    pub fn set_project_path(&mut self, path: &str) {
        self.project_path = Some(path.to_string());
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_string());
        self.recent.truncate(12);
    }

    /// The project's copy in the account, by its file: known again after it's opened from the file.
    fn link_from_file(&mut self, path: &str) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let name = std::path::Path::new(path).file_stem().map_or(path.to_string(), |n| n.to_string_lossy().into_owned());
            self.cloud_project = crate::account_links::get(path).map(|id| (id, name));
        }
        #[cfg(target_arch = "wasm32")]
        let _ = path;
    }

    /// The name the project goes by in the account: its copy's there, the one typed in the Account window, its
    /// file's, or "My show".
    fn account_name(&self) -> String {
        let typed = self.account_ui.name.trim();
        match &self.cloud_project {
            Some((_, name)) => name.clone(),
            None if !typed.is_empty() => typed.to_string(),
            None => self.project_path.as_deref().and_then(|p| std::path::Path::new(p).file_stem()).map_or("My show".to_string(), |n| n.to_string_lossy().into_owned()),
        }
    }

    /// Saves the project into the account: over its copy there, or as a new one under its name. False = not signed
    /// in (nothing sent).
    pub fn save_to_account(&mut self, ctx: &egui::Context) -> bool {
        if !self.account.signed_in() {
            return false;
        }
        let name = self.account_name();
        let id = self.cloud_project.as_ref().map_or(String::new(), |(id, _)| id.clone());
        self.account.save(ctx, &id, &name, &self.comp.to_json());
        true
    }

    /// Every control by name (`control::all_targets`), worked out a few times a second at most.
    pub fn targets(&mut self) -> std::sync::Arc<Vec<(phosphor_engine::ControlTarget, String)>> {
        self.targets_cache.get(&self.comp)
    }

    /// Writes the project to its file, or asks where when it has none yet (browser: downloads it).
    pub fn save_project(&mut self) {
        self.save_project_kind(false);
    }

    /// `auto` = an autosave (its backup is kept with the other autosaves').
    fn save_project_kind(&mut self, #[allow(unused)] auto: bool) {
        #[cfg(target_arch = "wasm32")]
        {
            let name = format!("{}.phosphor", self.cloud_project.as_ref().map_or("My show", |(_, n)| n.as_str()));
            self.notice = Some(match crate::web_files::download(&name, &self.comp.to_json()) {
                Ok(()) => format!("Downloaded {name} to this computer (File › Open loads it again)"),
                Err(e) => crate::ui::notice::failure(format!("Download failed: {e}")),
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        match &self.project_path {
            Some(p) => {
                // The writer thread makes the text and its hash (a big show's JSON took milliseconds here). An
                // autosave of what's saved already writes nothing (`unless`).
                let request = crate::project_save::Request {
                    path: p.clone(),
                    project: self.shared_comp(),
                    auto,
                    secs: crate::backups::now_secs(),
                    generation: self.history.generation(),
                    unless: auto.then_some(self.saved_hash),
                };
                self.project_saver.save(request);
            }
            None => self.save_project_as(),
        }
    }

    /// The project as it is now, shared with a thread that turns it into text (saves, the recovery snapshot): one
    /// copy while it changes, none while it doesn't (a comparison, tens of microseconds on a big show, instead of a
    /// whole copy every two seconds).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn shared_comp(&mut self) -> std::sync::Arc<Composition> {
        match &self.shared {
            Some(shared) if **shared == self.comp => shared.clone(),
            _ => {
                let shared = std::sync::Arc::new(self.comp.clone());
                self.shared = Some(shared.clone());
                shared
            }
        }
    }

    /// Autosave: every few minutes, a project that has a file and changed since it was saved is saved (with a backup).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn autosave_tick(&mut self, now: f64) {
        if !self.autosave || self.project_path.is_none() || now - self.autosave_at < AUTOSAVE_MINUTES as f64 * 60.0 {
            return;
        }
        self.autosave_at = now;
        // (Whether it changed since the last save is found on the writer thread: its text is made there.)
        self.save_project_kind(true);
    }

    /// Saves the writer thread has finished: what's saved counts as saved, and the notice says how it went.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn poll_saves(&mut self) {
        let file_name = |p: &str| std::path::Path::new(p).file_name().map_or(p.to_string(), |n| n.to_string_lossy().into_owned());
        if let Some(p) = self.project_saver.newly_slow(std::time::Duration::from_millis(1500)) {
            self.notice = Some(format!("Saving {}… (its drive is slow to answer; the show goes on meanwhile)", file_name(&p)));
        }
        for done in self.project_saver.take_done() {
            use crate::project_save::Outcome;
            let name = file_name(&done.path);
            let current = self.project_path.as_deref() == Some(done.path.as_str());
            if current && !matches!(done.outcome, Outcome::Failed(_)) {
                // The file holds the project as it was when this save was asked for.
                self.saved_hash = done.hash;
                self.saved_generation = done.generation;
            }
            use crate::ui::notice::Kind;
            let (said, kind) = match done.outcome {
                // (An autosave with nothing new to write: nothing to say.)
                Outcome::Unchanged => continue,
                Outcome::Saved { backup: None } => (format!("Saved {name}"), Kind::News),
                Outcome::Saved { backup: Some(e) } => (format!("Saved {name} (its backup couldn't be made: {e})"), Kind::Problem),
                Outcome::KeptHere => (format!("Saved {name} on this computer: its drive isn't connected. Save again when it's back, or File › Save As… to put it somewhere else"), Kind::Problem),
                Outcome::Failed(e) => (format!("Save failed: {e}"), Kind::Failure),
            };
            let said = if done.auto && said.starts_with("Saved ") { format!("Autosaved ({})", said.trim_start_matches("Saved ")) } else { said };
            self.notice = Some(crate::ui::notice::of(kind, said));
        }
    }

    pub fn save_project_as(&mut self) {
        #[cfg(target_arch = "wasm32")]
        self.save_project();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let name = self
                .project_path
                .as_deref()
                .and_then(|p| std::path::Path::new(p).file_name())
                .map_or("Untitled.phosphor".to_string(), |n| n.to_string_lossy().into_owned());
            self.dialogs.save_file(crate::dialogs::Purpose::SaveProject, ("Phosphor project", &["phosphor"]), &name);
        }
    }

    /// Opens the project at `path`; false when it couldn't be (said in the notice).
    pub fn open_project_file(&mut self, path: &str) -> bool {
        // A drive that came back under another name ("_FOOTAGE 1"): the project is opened from where it is now.
        #[cfg(not(target_arch = "wasm32"))]
        let moved = crate::project_files::relocated(path);
        #[cfg(target_arch = "wasm32")]
        let moved: Option<String> = None;
        if moved.is_some() {
            self.recent.retain(|p| p != path);
        }
        let asked = path;
        let path = moved.as_deref().unwrap_or(path);
        let name = std::path::Path::new(asked).file_stem().map_or(asked.to_string(), |n| n.to_string_lossy().into_owned());
        #[cfg(not(target_arch = "wasm32"))]
        let kept = crate::project_files::kept_copy(path);
        #[cfg(target_arch = "wasm32")]
        let kept: Option<(String, bool)> = None;
        let there = cfg!(target_arch = "wasm32") || std::path::Path::new(path).exists();
        // Its file isn't there right now (the drive unplugged, a share not connected), or this computer's copy was
        // saved while it was away and is newer: the copy opens. Nobody is stopped by a missing drive.
        if let Some((json, ahead)) = kept.filter(|(_, ahead)| !there || *ahead)
            && let Ok(comp) = Composition::from_json(&json)
        {
            self.load_composition(comp);
            self.set_project_path(path);
            self.link_from_file(path);
            // Level with the copy; a copy that is ahead of a drive that's back counts as unsaved, so Save (and
            // autosave) writes it to the drive.
            self.saved_hash = if there && ahead { 0 } else { hash_text(&self.comp.to_json()) };
            if there && ahead {
                // Not on the drive yet: edited until it's saved there.
                self.saved_generation = u64::MAX;
            }
            self.notice = Some(if there {
                format!("\"{name}\": opened this computer's copy, saved while its drive was away. Save puts it on the drive")
            } else {
                format!("\"{name}\": its drive isn't connected, so this computer's copy is open. Clips on that drive are missing until it's back; Save keeps your work here meanwhile")
            });
            return true;
        }
        if !there {
            // No copy either (never opened on this computer): said plainly, and it stays in Recent for when the
            // drive is back. (It used to be dropped from Recent on the first failed click.)
            self.notice = Some(crate::ui::notice::problem(format!("Couldn't open \"{name}\": its drive isn't connected ({asked}), and this computer has no copy of it yet. Plug the drive in once: from then on Phosphor keeps a copy here, so it opens without the drive.")));
            return false;
        }
        match std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|j| Composition::from_json(&j).map(|c| (c, j)).map_err(|e| e.to_string())) {
            Ok((comp, json)) => {
                let newer = comp.made_by_newer();
                self.load_composition(comp);
                self.set_project_path(path);
                self.link_from_file(path);
                self.saved_hash = hash_text(&self.comp.to_json());
                #[cfg(not(target_arch = "wasm32"))]
                let _ = crate::project_files::keep_copy(path, &json, false);
                #[cfg(target_arch = "wasm32")]
                let _ = json;
                if newer {
                    self.notice = Some(crate::ui::notice::problem("This project was saved by a newer Phosphor: some of its settings may be missing here. Update Phosphor (Help > Check for Updates) before saving over it."));
                }                true
            }
            Err(e) => {
                // (It stays in Recent: right-click › Forget takes it out. A file that can't be read today may be fine
                // once its drive has finished mounting.)
                self.notice = Some(crate::ui::notice::failure(format!("Open failed: {e}")));
                false
            }
        }
    }

    pub fn load_composition(&mut self, comp: Composition) {
        #[cfg(not(target_arch = "wasm32"))]
        crate::media::cuts::project_changed();
        // The timeline starts over, stopped, and changes nothing until it plays.
        (self.timeline_pos, self.timeline_play, self.timeline_applied) = (0.0, None, Some(0.0));
        self.selected = comp.layers.last().map(|l| l.id);
        self.comp = comp;
        self.comp.ensure_outputs();
        self.notice = None;
        // Nothing of the old project lingers: ids start over per project, so a stale selection, undo step or
        // waiting trigger would land on the new project's layers.
        self.also_selected.clear();
        self.also_clips.clear();
        self.selected_clip = None;
        self.pending_triggers.clear();

        self.history.start_over(&self.comp);
        self.saved_generation = self.history.generation();
        self.cue_run.project_opened();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.data = Default::default();
        }
        self.project_opened = true;
        self.outputs_on_open();
    }

    /// The project has edits since it was opened or last saved (an edit still settling counts too).
    /// The project counts as edited until it's saved (changes kept from the last run).
    pub fn mark_unsaved(&mut self) {
        self.saved_generation = u64::MAX;
    }

    pub fn edited(&self) -> bool {
        self.history.generation() != self.saved_generation || self.history.edit_pending()
    }

    /// Projects set to "open outputs on their screens" do so when loaded (and at launch).
    pub fn outputs_on_open(&mut self) {
        if self.comp.outputs_on_open {
            let missing = self.send_outputs_to_screens();
            if !missing.is_empty() {
                self.notice = Some(crate::ui::notice::problem(format!("Outputs not opened, screen not connected: {}", missing.join(", "))));
            }
        }
    }

    // "Sing unto him a new song; play skilfully with a loud noise." Psalm 33:3 (KJV)
    /// Fires a trigger now, or queues it for the next beat when quantise is on.
    pub fn trigger(&mut self, t: Trigger, now: f64) {
        let locked = match &t {
            Trigger::Clip { layer, slot } => self.comp.control_locked(&phosphor_engine::ControlTarget::TriggerClip { layer: *layer, slot: *slot }),
            Trigger::Column(c) => self.comp.control_locked(&phosphor_engine::ControlTarget::TriggerColumn(*c)),
            Trigger::Source { .. } => false,
        };
        if locked {
            return;
        }
        if self.comp.launch.timing == phosphor_engine::LaunchTiming::Now {
            self.fire(t, now as f32);
            return;
        }
        // A newer source for the same layer replaces one still waiting for the beat.
        if let Trigger::Source { layer, .. } = &t {
            let l = *layer;
            self.pending_triggers.retain(|p| !matches!(p, Trigger::Source { layer, .. } if *layer == l));
        }
        if !self.pending_triggers.contains(&t) {
            self.pending_triggers.push(t);
        }
    }

    /// Sets any control (0..1) from the UI, a surface widget or the remote, and carries out what it
    /// triggers (clip launches, tempo…). The same path controllers take.
    pub fn set_control(&mut self, target: &phosphor_engine::ControlTarget, v: f32, now: f64) {
        let mut out = Vec::new();
        crate::control::set_target(&mut self.comp, target, v, &mut out);
        for d in out {
            self.run_deferred(d, now);
        }
    }

    pub fn run_deferred(&mut self, d: crate::control::Deferred, now: f64) {
        match d {
            crate::control::Deferred::Clip(layer, slot) => self.trigger(Trigger::Clip { layer, slot }, now),
            crate::control::Deferred::ClipRelease(layer, slot) => self.release_clip(layer, slot, now),
            crate::control::Deferred::Column(col) => self.trigger(Trigger::Column(col), now),
            crate::control::Deferred::App(a, v) => self.app_control(a, v, now),
            crate::control::Deferred::Button(key) => self.button_presses.push(key),
            crate::control::Deferred::Slider(key, v) => self.slider_values.push((key, v)),
            crate::control::Deferred::Layout(id) => self.switch_layout(id, now),
            crate::control::Deferred::Stop(id) => self.stop_clips(id, now),
            crate::control::Deferred::Select(id) => {
                if self.comp.layer(id).is_some() {
                    self.selected = Some(id);
                    self.also_selected.clear();
                }
            }
            crate::control::Deferred::Menu(key) => self.menu_requests.extend(crate::menu::action_for(&key)),
            crate::control::Deferred::Scrub(layer, v) => {
                let mut core = self.core.lock();
                if let Some((_, dur)) = core.media.position(layer) {
                    core.media.scrub(layer, v as f64 * dur);
                }
            }
            crate::control::Deferred::Jump(id, forward) => {
                let position = self.core.lock().media.position(id);
                if let (Some((pos, dur)), Some(l)) = (position, self.comp.layers.iter().find(|l| l.id == id)) {
                    let step = l.jump_secs(Some(dur), self.comp.bpm);
                    // (A plain jump, not a scrub: a scrub holds the movie still for a moment, and a jump button
                    // pressed on the beat must land on the beat.)
                    self.core.lock().media.seek(id, if forward { pos + step } else { pos - step });
                }
            }
        }
    }

    /// Carries out an app-wide control from a controller (value 0..1, or `control::FLIP`).
    pub fn app_control(&mut self, a: phosphor_engine::AppControl, v: f32, now: f64) {
        use crate::control::{FLIP, unit_to};
        use phosphor_engine::AppControl as A;
        let press = v > 0.5;
        match a {
            A::Tempo => self.clock.bpm = unit_to(v, 40.0, 300.0, false),
            A::TapTempo if press => self.clock.tap(now),
            A::Resync if press => {
                self.clock.resync(now);
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(l) = &mut self.link {
                    l.resync();
                }
            }
            A::FollowAudio => {
                self.clock.follow_audio = if v == FLIP { !self.clock.follow_audio } else { press };
                // AUTO on again: the music decides where beat one is again.
                if self.clock.follow_audio {
                    self.clock.bar_by_hand = false;
                }
            }
            A::AudioGain => self.audio.gain = unit_to(v, 0.1, 10.0, true),
            A::KickThreshold => self.audio.beats.sensitivity = unit_to(v, 1.1, 3.0, false),
            A::CueGo if press => self.cue_next(now),
            A::Surprise if press => self.quick(Quick::Surprise, now),
            A::Shuffle if press => self.quick(Quick::Shuffle, now),
            A::CueBack if press => self.cue_back(now),
            A::CueRandom if press => self.cue_random(now),
            A::SongNext if press => self.song_next(now),
            A::SongBack if press => self.song_back(now),
            A::Song => {
                // (A fader or a program number across the songs goes to each one it reaches, once.)
                let songs = self.comp.cues.songs().len();
                if songs > 0 {
                    let song = phosphor_engine::pick(v, songs);
                    if self.current_song() != Some(song) {
                        self.go_song(song, now);
                    }
                }
            }
            A::AutoFade if press => self.auto_fade(now),
            A::FadeToA if press => self.fade_to_side(false, now),
            A::FadeToB if press => self.fade_to_side(true, now),
            A::SurfacePresetNext if press => {
                if let Some(i) = self.comp.surface.next_preset() {
                    self.recall_surface_preset(i, now);
                }
            }
            A::SurfacePreset => {
                // (A fader sweeping across the presets recalls each one it reaches, once.)
                if let Some(i) = self.comp.surface.preset_at(v)
                    && self.comp.surface.last_preset != Some(i)
                {
                    self.recall_surface_preset(i, now);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            A::ProjectorsOn if press => self.projectors.ask_all(&self.comp.outputs, crate::pjlink::Ask::PowerOn),
            #[cfg(not(target_arch = "wasm32"))]
            A::ProjectorsOff if press => self.projectors.ask_all(&self.comp.outputs, crate::pjlink::Ask::PowerOff),
            #[cfg(not(target_arch = "wasm32"))]
            A::ProjectorsShutter => {
                let closed = if v == FLIP { !self.projectors.shutter_closed } else { press };
                self.projectors.ask_all(&self.comp.outputs, crate::pjlink::Ask::Shutter(closed));
            }
            #[cfg(not(target_arch = "wasm32"))]
            A::Link => {
                let on = if v == FLIP { self.link.is_none() } else { press };
                if on != self.link.is_some() {
                    self.link = on.then(|| crate::link::LinkSync::new(self.clock.bpm));
                }
            }
            _ => {}
        }
    }

    /// Recalls Control Surface preset `index`: faders glide over the surface's preset fade, switches and choices jump;
    /// each widget drives its targets as if moved by hand.
    pub fn recall_surface_preset(&mut self, index: usize, now: f64) {
        let secs = self.comp.surface.preset_fade;
        for step in self.comp.surface.recall_steps(index) {
            let from = crate::control::get_target(&self.comp, &step.target).unwrap_or(step.value);
            if step.glides && secs > 0.0 {
                self.control.glide_to(step.target, from, step.value, now as f32, secs);
            } else if (from - step.value).abs() > 1e-6 {
                self.set_control(&step.target, step.value, now);
            }
        }
        self.comp.surface.last_preset = Some(index);
    }

    /// The crossfader glides to the side it's further from (A ↔ B) over the auto-fade time.
    /// Go live with a layer that's only in its preview (fade it up over the auto-fade time, switching it on), or
    /// take a live one out (fade it down).
    pub fn go_live(&mut self, layer: u64, now: f64) {
        let live = self.comp.layer_live(layer);
        let secs = self.comp.auto_fade_secs;
        let target = phosphor_engine::ControlTarget::LayerOpacity(layer);
        let Some(l) = self.comp.layer_mut(layer) else { return };
        let from = if live { l.opacity } else { 0.0 };
        if !live {
            (l.enabled, l.in_mix, l.opacity) = (true, true, 0.0);
            if self.comp.layers.iter().any(|o| o.solo && o.id != layer) {
                self.comp.layers.iter_mut().for_each(|o| o.solo = false);
            }
        }
        self.control.glide_to(target, from, if live { 0.0 } else { 1.0 }, now as f32, secs);
    }

    pub fn auto_fade(&mut self, now: f64) {
        let target = phosphor_engine::ControlTarget::App(phosphor_engine::AppControl::Crossfader);
        let from = self.comp.crossfader;
        // Pressed on the way: turn back. Otherwise go to the far side.
        let to = match self.control.glide_target(&target) {
            Some(going) => 1.0 - going.round(),
            None if from < 0.5 => 1.0,
            None => 0.0,
        };
        self.control.glide_eased(target, from, to, now as f32, self.comp.auto_fade_secs, self.comp.fade_ease);
    }

    /// The crossfader to one side (A = 0, B = 1) over the Auto-fade time with its easing (instantly at 0 s): the A
    /// and B buttons, like VDMX's (owner, 2026-11-14).
    pub fn fade_to_side(&mut self, b: bool, now: f64) {
        let target = phosphor_engine::ControlTarget::App(phosphor_engine::AppControl::Crossfader);
        let from = self.comp.crossfader;
        self.control.glide_eased(target, from, if b { 1.0 } else { 0.0 }, now as f32, self.comp.auto_fade_secs, self.comp.fade_ease);
    }

    /// Stops what layer `id` plays (`MASTER_ID`: every layer in the open comp) with the launch fade; a collection
    /// or autopilot stepping through it stops too.
    pub fn stop_clips(&mut self, id: u64, now: f64) {
        let secs = self.comp.launch_secs();
        let all = id == phosphor_engine::MASTER_ID;
        // Launches still waiting for the beat or bar are cancelled too: they would put the clips straight back.
        self.pending_triggers.retain(|t| !t.lands_on(id));
        let in_comp: Vec<u64> = self.comp.layers.iter().filter(|l| self.comp.in_open_comp(l)).map(|l| l.id).collect();
        for l in self.comp.layers.iter_mut().filter(|l| if all { in_comp.contains(&l.id) } else { l.id == id }) {
            l.stop(now as f32, secs);
            l.flash_return = None;
            l.collection = None;
            l.autopilot = phosphor_engine::Autopilot::Off;
        }
    }

    /// Switches an output to layout `id`: it fades in over the auto-fade time while the output's other layouts fade
    /// out (a cut when the time is 0). Pressed again while it's showing: nothing changes.
    pub fn switch_layout(&mut self, id: u64, now: f64) {
        let secs = self.comp.auto_fade_secs;
        for l in self.comp.sibling_layouts(id) {
            let to = if l == id { 1.0 } else { 0.0 };
            let target = phosphor_engine::ControlTarget::SliceOpacity(l);
            let Some(g) = self.comp.slice_group_mut(l) else { continue };
            if l == id {
                g.enabled = true;
            }
            let from = g.opacity;
            if secs <= 0.0 {
                g.opacity = to;
            } else if (from - to).abs() > 1e-4 {
                self.control.glide_to(target, from, to, now as f32, secs);
            }
        }
    }

    /// A clip button was let go: flash clips go back, piano clips stop (right away, never quantized).
    pub fn release_clip(&mut self, layer: u64, slot: usize, now: f64) {
        self.comp.release_clip(layer, slot, now as f32);
    }

    /// Puts a source on a layer using the launch settings (cut/fade, now/beat/bar).
    pub fn launch_source(&mut self, layer: u64, source: phosphor_engine::SourceSpec, values: Vec<f32>, name: String, now: f64) {
        self.trigger(Trigger::Source { layer, source, values, name }, now);
    }

    /// One line in the session log for a trigger that fires: which layer and clip, and where the file is (so a
    /// report can say what was played and how long it took to load).
    fn log_trigger(&self, t: &Trigger) {
        match t {
            Trigger::Clip { layer, slot } => {
                if let Some(l) = self.comp.layer(*layer)
                    && let Some(c) = l.clips.get(*slot)
                {
                    log::info!(target: "phosphor::action", "clip played: layer \"{}\" slot {}: {}", l.name, slot + 1, c.source.describe());
                }
            }
            Trigger::Column(c) => log::info!(target: "phosphor::action", "column {} played", c + 1),
            Trigger::Source { layer, source, name, .. } => {
                log::info!(target: "phosphor::action", "source set: layer \"{}\": {} ({name})", self.comp.layer(*layer).map_or("?", |l| l.name.as_str()), source.describe());
            }
        }
    }

    fn fire(&mut self, t: Trigger, now: f32) {
        self.log_trigger(&t);
        match t {
            Trigger::Clip { layer, slot } => {
                // A Retrigger clip pressed while it plays goes back to its start (the model leaves a playing clip be).
                let again = self.comp.layer(layer).is_some_and(|l| {
                    l.clips.get(slot).is_some_and(|c| !c.is_empty() && c.trigger == phosphor_engine::TriggerMode::Retrigger && l.active_clip == Some(c.id))
                });
                self.comp.press_clip(layer, slot, now);
                if again {
                    self.restart_movie(layer);
                }
            }
            Trigger::Column(col) => self.comp.trigger_column(col, now),
            Trigger::Source { layer, source, values, name } => self.comp.set_layer_source(layer, source, values, name, now),
        }
    }

    /// Puts a layer's movie back at its start point (in point, or out point playing backwards).
    fn restart_movie(&mut self, layer: u64) {
        let position = self.core.lock().media.position(layer);
        if let (Some((_, dur)), Some(l)) = (position, self.comp.layer(layer)) {
            let t = l.start_point(dur, self.comp.bpm);
            self.core.lock().media.seek(layer, t);
        }
    }

    pub fn primary_output(&self) -> u64 {
        self.comp.outputs.first().map_or(0, |o| o.id)
    }

    /// Opens the first output on `display`, fullscreen.
    pub fn send_output_to(&mut self, display: crate::screens::Display) {
        self.comp.ensure_outputs();
        let id = self.primary_output();
        self.send_output_id_to(id, display);
    }

    pub fn send_output_id_to(&mut self, id: u64, display: crate::screens::Display) {
        self.displays = crate::screens::displays();
        if let Some(o) = self.comp.output_mut(id) {
            o.screen = crate::screens::screen_key(&self.displays, &display);
        }
        let mut map = self.output.lock().unwrap();
        let out = map.entry(id).or_default();
        out.open = true;
        out.display = Some(display.id);
        out.place = Some((display, 0, 0));
    }

    /// Sends every enabled output to the screen saved for it. Returns the names of saved screens that aren't connected.
    pub fn send_outputs_to_screens(&mut self) -> Vec<String> {
        self.displays = crate::screens::displays();
        let mut missing = Vec::new();
        let wanted: Vec<(u64, String)> = self.comp.outputs.iter().filter(|o| o.enabled && !o.screen.is_empty()).map(|o| (o.id, o.screen.clone())).collect();
        for (id, key) in wanted {
            match crate::screens::find_screen(&self.displays, &key) {
                Some(d) => self.send_output_id_to(id, d),
                None => missing.push(key),
            }
        }
        missing
    }

    /// Opens every enabled output's window, or closes them all if any is open.
    pub fn toggle_output(&mut self) {
        let opened = {
            let mut map = self.output.lock().unwrap();
            let any = map.values().any(|o| o.open);
            for o in self.comp.outputs.iter().filter(|o| o.enabled) {
                map.entry(o.id).or_default().open = !any;
            }
            if any {
                map.values_mut().for_each(|o| o.open = false);
            }
            !any
        };
        log::info!(target: "phosphor::action", "output windows {}", if opened { "opened" } else { "closed" });
        // Opened: each output goes back to the screen it filled last time (remembered in the project).
        if opened {
            self.send_outputs_to_screens();
        }
    }

    /// Output windows on / off from a button: opening happens at once; closing goes through Output › Show / Hide
    /// Output Windows (next frame), which asks first while they're showing (`app::guard`).
    pub fn request_output_toggle(&mut self) {
        if self.output_open() {
            self.menu_requests.push(crate::menu::Action::ToggleOutput);
        } else {
            self.toggle_output();
        }
    }

    pub fn output_open(&self) -> bool {
        self.output.lock().unwrap().values().any(|o| o.open)
    }

    pub fn output_window_open(&self, id: u64) -> bool {
        self.output.lock().unwrap().get(&id).is_some_and(|o| o.open)
    }

    pub fn toggle_output_window(&mut self, id: u64) {
        let mut map = self.output.lock().unwrap();
        let o = map.entry(id).or_default();
        o.open = !o.open;
    }

    /// Flashes each output's number on its window for a few seconds.
    pub fn identify_outputs(&mut self, now: f64) {
        for o in self.output.lock().unwrap().values_mut() {
            o.identify_until = now + 3.0;
        }
    }

    pub fn output_tex(&self, id: u64) -> Option<egui::TextureId> {
        self.output_textures.get(&id).map(|(t, _)| *t)
    }
}

struct BenchRun {
    cfg: BenchConfig,
    started: Option<f64>,
    samples: Vec<Snapshot>,
    /// Rebuilt the composition once imported (ISF) shaders were registered.
    rebuilt: bool,
    /// `--ui-shot`: the window picture was requested.
    shot_requested: bool,
    /// `--tab all`: how many panels have been shown so far.
    tabs_shown: usize,
    /// `--ui-stall`: when the interface thread last stopped (the frame clock), and output present times are being kept.
    stalled_at: f64,
    timing_outputs: bool,
    /// `--open-outputs`: the windows are placed side by side once they exist.
    tile_outputs: bool,
    /// `--flip-render-thread`: when the setting was last turned over.
    flipped_at: f64,
    /// `--hold-pictures`: when the screen last started keeping an output's pictures.
    held_at: f64,
}

/// What a Listen in the Mappings editor is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ListenFor {
    NewMapping,
    /// The first, then the last input of a row (`State::row_learn`).
    Row,
    /// Re-capture the input of mapping `i`.
    Replace(usize),
}

/// The Export Show window.
#[derive(Default)]
pub struct ExportUi {
    pub open: bool,
    pub name: String,
    pub zip: bool,
    pub autostart: bool,
    /// Open the exported show locked; the password to unlock it (empty = no password).
    pub lock: bool,
    pub lock_password: String,
    /// (media files, bytes, missing), worked out when the window opens.
    pub summary: Option<(usize, u64, usize)>,
    #[cfg(not(target_arch = "wasm32"))]
    pub progress: Option<crate::export::Shared>,
}

pub struct PhosphorApp {
    /// Web app: each open output in a browser window of its own.
    #[cfg(target_arch = "wasm32")]
    pub(crate) web_outputs: crate::web_output::WebOutputs,
    /// The workspace (built-in layout) showing, and how each one was left this session.
    pub(crate) workspace: Option<usize>,

    /// Interface brightness, 0 = darkest … 1 = light (`theme::set_brightness`).
    pub(crate) ui_brightness: f32,
    /// The last notice written to the session log (each new one is logged once).
    pub(crate) logged_notice: Option<String>,
    pub(crate) workspace_docks: HashMap<usize, (DockState<Tab>, Vec<Tab>)>,
    state: State,
    #[cfg(target_os = "macos")]
    native_menu: Option<(muda::Menu, Vec<crate::menu::Action>)>,
    /// The recent projects the macOS menu bar's Open Recent lists now (installed again when the list changes).
    #[cfg(target_os = "macos")]
    native_recent: Vec<String>,
    /// Whether the macOS menu bar was built for a paying account (no Donate item).
    #[cfg(target_os = "macos")]
    native_supporter: bool,
    /// `menu::keys::changes` when the macOS menu bar was last built.
    native_keys: u64,
    keys_window: shortcut_keys::KeysWindow,
    title: String,
    /// Exported show: open its outputs on the first frames.
    show_start: Option<u32>,
    dock: DockState<Tab>,
    bench: Option<BenchRun>,
    /// This run is a bench/test (stays true after the bench finishes and `bench` is cleared): nothing it does may be
    /// saved over the user's project, settings or crash-recovery snapshot.
    bench_session: bool,
    /// A show-ending action waiting for its "are you sure?" (`guard`), and a quit that has had its yes.
    guarded: Option<guard::Guarded>,
    quit_confirmed: bool,
    /// Quit without saving was picked: the saved file opens next time (`KEY_QUIT_UNSAVED`).
    discard_on_quit: bool,
    /// The last run ended with unsaved changes to this file: keep them, or open the saved file (asked at launch).
    unsaved_at_start: Option<String>,
    gather_windows: bool,
    remote_published: f64,
    #[cfg(not(target_arch = "wasm32"))]
    pending_snapshot: Option<(u32, u32, Vec<u8>)>,
    /// The snapshot's file, picked before its picture came back (`run_readbacks` writes it then).
    #[cfg(not(target_arch = "wasm32"))]
    snapshot_path: Option<std::path::PathBuf>,
    #[cfg(not(target_arch = "wasm32"))]
    saver: crate::recovery::Saver,
    /// The interface's context: `save_settings` saves its memory (without the areas it forgets: `forget_areas`).
    egui_ctx: egui::Context,
    /// When hidden tooltips, menus and pop-ups are next forgotten (`forget_areas`).
    areas_forget_at: f64,
    /// Shown after restoring from an unexpected quit; `true` if a stream was live.
    recovered: Option<bool>,
    /// Panics caught in the last few seconds (UI keeps running instead of closing).
    panics: Vec<f64>,
    /// Panels living in their own OS windows.
    detached: Vec<Tab>,
    /// Built-in and saved layouts, and which opens at startup.
    layouts: Layouts,
    /// Locked player mode (see `lock.rs`).
    pub(crate) lock: lock::Lock,
    /// View › Lock Panels: tabs can't be dragged, closed or split off (everything else works as usual).
    pub(crate) panels_locked: bool,
    /// Layouts from the account were applied this session; next upload check (seconds).
    cloud_layouts_applied: bool,
    cloud_layouts_check: f64,
    /// Named saves read from disk on a thread of their own for the account (`sync_layouts`).
    #[cfg(not(target_arch = "wasm32"))]
    saves_export: Option<std::sync::mpsc::Receiver<String>>,
    /// Save Layout window: (name, open at startup).
    layout_draft: Option<(String, bool)>,
    /// When the last UI frame ran (wall clock) and its egui time: `logic` keeps the show going
    /// on our own clock while the window is hidden.
    last_ui: (web_time::Instant, f64),
    /// Paces rendering while the window is hidden (60 fps).
    hidden_pacer: crate::pacing::FramePacer,
    /// The render thread, while it's on (`render_switch`), and how many frames it had drawn when `render` last
    /// took them.
    #[cfg(not(target_arch = "wasm32"))]
    render_thread: Option<crate::render_thread::RenderThread>,
    seen_frames: u64,
    /// UI passes so far (the bench reports UI fps next to engine fps).
    ui_frames: u64,
    /// The first-launch card is showing.
    welcome_open: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) heartbeat: crate::recovery::Heartbeat,
}

/// A bench point in window points: "x,y", "studio" (the middle of the Mapping Studio canvas) or "studio-menu" (just
/// right of it, where its right-click menu opens). None until the Studio has been drawn.
fn bench_point(ctx: &egui::Context, s: &str) -> Option<egui::Pos2> {
    let studio = || ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("studio_canvas_rect")));
    match s {
        "studio" => studio().map(|r| r.center()),
        "studio-menu" => studio().map(|r| r.center() + egui::vec2(r.width() * 0.08, 0.0)),
        _ => {
            let (x, y) = s.split_once(',')?;
            Some(egui::pos2(x.trim().parse().ok()?, y.trim().parse().ok()?))
        }
    }
}

/// Bench `--drag`: one step of a scripted mouse drag per UI frame, starting a second in (the panels are drawn).
fn bench_drag(run: &mut BenchRun, ctx: &egui::Context, raw: &mut egui::RawInput) {
    let Some((from, to)) = run.cfg.drag.clone() else { return };
    let point = |s: &str| bench_point(ctx, s);
    let step = ctx.data(|d| d.get_temp::<u32>(egui::Id::new("bench_drag_step"))).unwrap_or(0);
    // "x,y:x,y@3": start at 3 seconds instead of 1 (a workspace that takes longer to draw).
    let (to, when) = to.split_once('@').map_or((to.as_str(), 1.0), |(p, t)| (p, t.parse().unwrap_or(1.0)));
    if ctx.input(|i| i.time) < when {
        return;
    }
    let (Some(a), Some(b)) = (point(&from), point(to)) else { return };
    const STEPS: u32 = 12;
    let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    match step {
        0 => raw.events.extend([egui::Event::PointerMoved(a), button(a, true)]),
        s if s <= STEPS => raw.events.push(egui::Event::PointerMoved(a + (b - a) * (s as f32 / STEPS as f32))),
        s if s == STEPS + 1 => raw.events.push(button(b, false)),
        _ => {
            run.cfg.drag = None;
            println!("DRAG done {from} -> {to}");
            // PHOSPHOR_HOVER_AFTER=x,y: then the pointer moves there (a menu opened by the click, then hovering the
            // next title).
            if let Some(p) = std::env::var("PHOSPHOR_HOVER_AFTER").ok().and_then(|s| point(&s)) {
                raw.events.push(egui::Event::PointerMoved(p));
                println!("HOVER {p:?}");
            }
        }
    }
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("bench_drag_step"), step + 1));
}

impl PhosphorApp {
    /// Bench `--right-click x,y`: a real right-click (press + release) a second in (the panels are drawn), so a UI
    /// shot can show the menu it opens.
    fn bench_input(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let Some(run) = self.bench.as_mut() else { return };
        // (Scripted input is for the main window, apart from keys meant for an output window: each window has its own.)
        let main = raw.viewport_id == egui::ViewportId::ROOT;
        if let Some(k) = run.cfg.keys.first().cloned()
            && k.to_output != main
            && ctx.input(|i| i.time) >= k.at
        {
            if let Some((x, y)) = k.pointer {
                raw.events.push(egui::Event::PointerMoved(egui::pos2(x, y)));
            }
            for pressed in [true, false] {
                raw.events.push(egui::Event::Key { key: k.key, physical_key: None, pressed, repeat: false, modifiers: k.modifiers });
            }
            run.cfg.keys.remove(0);
            println!("KEY {}", k.text);
        }
        if !main {
            return;
        }
        // PHOSPHOR_BENCH_CANCEL_FILE_WINDOW=secs: Cancel pressed in an open file window then, and what the windows
        // look like 1, 3 and 8 s later (FILE_WINDOW lines).
        if let Some(at) = std::env::var("PHOSPHOR_BENCH_CANCEL_FILE_WINDOW").ok().and_then(|s| s.parse::<f64>().ok()) {
            let now = ctx.input(|i| i.time);
            let step = ctx.data_mut(|d| *d.get_temp_mut_or_default::<u32>(egui::Id::new("bench_file_window")));
            // (Two looks before: with PHOSPHOR_BENCH_ACTIVATE the first brings Phosphor to the front.)
            let due = [2.0, 4.0, at, at + 1.0, at + 3.0, at + 8.0];
            if (step as usize) < due.len() && now >= due[step as usize] {
                println!("FILE_WINDOW at {now:.1} s: {}", crate::screens::file_windows(step == 2));
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("bench_file_window"), step + 1));
            }
        }
        // PHOSPHOR_BENCH_MINIMIZE=secs: the control window minimized then (the show must keep its rate).
        if let Some(at) = std::env::var("PHOSPHOR_BENCH_MINIMIZE").ok().and_then(|s| s.parse::<f64>().ok())
            && ctx.input(|i| i.time) >= at
            && !ctx.data(|d| d.get_temp::<bool>(egui::Id::new("bench_minimized")).unwrap_or(false))
        {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("bench_minimized"), true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            println!("MINIMIZED at {at:.1} s");
        }
        // The click sweep (`click_probe.rs`): what the window got, and the menu pass's own clicks.
        click_probe::watch(raw);
        raw.events.extend(click_probe::take_events(ctx.cumulative_pass_nr()));
        bench_drag(run, ctx, raw);
        // `--clicks`: the next one whose time has come (one a frame).
        if let Some((at, when)) = run.cfg.clicks.first().cloned()
            && ctx.input(|i| i.time) >= when
            && let Some(p) = bench_point(ctx, &at)
        {
            raw.events.push(egui::Event::PointerMoved(p));
            for pressed in [true, false] {
                raw.events.push(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
            }
            run.cfg.clicks.remove(0);
            println!("CLICK {at}@{when}");
        }
        let Some(at) = run.cfg.right_click.clone() else { return };
        // "x,y@3": at 3 seconds instead of 1 (tiles and thumbnails settle first).
        let (where_, when) = at.split_once('@').map_or((at.as_str(), 1.0), |(w, t)| (w, t.parse().unwrap_or(1.0)));
        if ctx.input(|i| i.time) < when {
            return;
        }
        let Some(p) = bench_point(ctx, where_) else { return };
        raw.events.push(egui::Event::PointerMoved(p));
        for pressed in [true, false] {
            raw.events.push(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Secondary, pressed, modifiers: Default::default() });
        }
        run.cfg.right_click = None;
        println!("RIGHT_CLICK {at}");
    }
}

impl eframe::App for PhosphorApp {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.bench_input(ctx, raw);
        // A row of the Keyboard Shortcuts window waiting for its keys takes every key press.
        if raw.viewport_id == egui::ViewportId::ROOT {
            crate::menu::keys::capture(raw);
        }
    }

    /// Runs every frame, and on its own while the control window is minimized or covered
    /// (eframe then skips `ui`). The outputs, Syphon, NDI and streams must keep going then, so
    /// render here when the UI hasn't drawn recently.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // For the watchdog's note if drawing ever stops: what the control window was doing (a few flags, no work).
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.heartbeat.window = ctx.input(|i| {
                let v = i.viewport();
                [v.minimized, v.focused, v.occluded, v.fullscreen]
            });
            self.heartbeat.outputs = self.state.output.lock().map_or(0, |m| m.values().filter(|o| o.open).count());
        }
        let (at, time) = self.last_ui;
        let idle = at.elapsed().as_secs_f64();
        if idle > 0.05 {
            let now = time + idle;
            // Rendering offline: the render's own clock, never ahead of real time.
            if let Some(t) = self.state.offline.as_ref().map(|o| o.now()) {
                if t <= now {
                    self.render(t);
                }
                self.state.run_offline();
            } else if self.hidden_pacer.due(now, self.state.render_rate.fps().unwrap_or(60).min(60)) {
                self.render(now);
                // A bench whose window is covered gets no UI frames: it still has to finish.
                if self.bench.is_some() {
                    self.finish_bench(ctx, now);
                }
            }
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        // When the window is covered, macOS stops pacing redraws to the display, and the loop
        // would spin at thousands of fps: hold the render rate (120 at most) with a sleep.
        // With a render-rate cap, a pass that comes early (a 120 Hz display) waits for its slot instead:
        // UI and engine then both run at the cap, and the core idles in between.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let since = self.last_ui.0.elapsed().as_secs_f64();
            let slot = self.state.render_rate.fps().map_or(1.0 / 120.0, |f| 1.0 / f as f64);
            if since < slot - 0.0015 {
                std::thread::sleep(std::time::Duration::from_secs_f64(slot - since - 0.001));
            }
        }
        self.last_ui = (web_time::Instant::now(), ui.ctx().input(|i| i.time));
        self.ui_frames += 1;
        self.forget_areas_now_and_then(ui.ctx(), self.last_ui.1);
        // A bug in one frame should not take the show down: skip that frame and carry on.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.ui_frame(ui, frame)));
        crate::explorer::end_stale_looks(&mut self.state);
        if result.is_err() {
            let now = ui.ctx().input(|i| i.time);
            self.panics.retain(|t| now - t < 5.0);
            self.panics.push(now);
            self.state.notice = Some(crate::ui::notice::failure("Phosphor hit an internal error and skipped a frame (details in crash.log)."));
            ui.ctx().request_repaint();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let now = ui.ctx().input(|i| i.time);
            if !self.bench_session && self.saver.due(now) {
                let snap = self.snapshot();
                self.saver.save(now, snap);
            }
            if !self.bench_session {
                self.state.autosave_tick(now);
            }
            self.state.poll_saves();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.save_settings(storage);
    }

    fn auto_save_interval(&self) -> std::time::Duration {
        SETTINGS_EVERY
    }

    /// Native: `save_settings` saves the interface's memory itself, after forgetting what it no longer shows. (The
    /// browser keeps eframe's own place for it.)
    fn persist_egui_memory(&self) -> bool {
        cfg!(target_arch = "wasm32")
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn on_exit(&mut self) {
        // Finishing files can take longer than the watchdog waits for a frame: it's told, so it never ends Phosphor
        // under a save or a recording being closed.
        let _busy = std::env::var("PHOSPHOR_TEST_NOT_BUSY").is_err().then(|| crate::recovery::busy("quitting: finishing saves and recordings"));
        // Tests: a Quit that takes this many seconds (`scripts/slow-quit-check.sh`: the watchdog must leave it alone).
        if let Some(secs) = std::env::var("PHOSPHOR_TEST_SLOW_QUIT").ok().and_then(|s| s.parse::<u64>().ok()) {
            std::thread::sleep(std::time::Duration::from_secs(secs.min(120)));
        }
        // The render thread first: it lets go of the output windows before they close.
        self.render_thread = None;
        // Recordings still going: let FFmpeg finish their files (an unfinished .mp4 doesn't play).
        #[cfg(not(target_arch = "wasm32"))]
        for r in std::iter::once(&mut self.state.stream).chain(self.state.recorders.iter_mut()).filter(|r| r.busy()) {
            r.stop_and_wait();
        }
        // Saves still being written are let finish (a hung drive gets 30 s; the recovery snapshot below keeps the
        // work either way).
        self.state.project_saver.finish(std::time::Duration::from_secs(30));
        if !self.bench_session {
            let snap = self.snapshot();
            self.saver.finish();
            if let (Ok(json), Some(dir)) = (serde_json::to_string(&snap), crate::show::storage_dir()) {
                let _ = crate::project_files::write_whole(&dir.join("recovery.json"), json);
            }
            crate::recovery::end_session();
        }
    }
}

impl PhosphorApp {
    /// Projects opened from / saved to the phosphorfx.com account (see `account.rs`).
    pub(crate) fn account_events(&mut self, ctx: &egui::Context) {
        self.sync_layouts(ctx);
        let st = &mut self.state;
        #[cfg(target_arch = "wasm32")]
        if let Some((name, json)) = crate::web_files::take_opened() {
            match Composition::from_json(&json) {
                Ok(comp) => {
                    st.load_composition(comp);
                    st.cloud_project = None;
                    st.notice = Some(format!("Opened {name}"));
                }
                Err(e) => st.notice = Some(crate::ui::notice::failure(format!("Couldn't open {name}: {e}"))),
            }
        }
        let mut cloud_layouts = None;
        let mut from_account = None;
        let events = st.account.tick(ctx);
        // (A save from the File menu has no Account window open: what went wrong is said in the status note.)
        if let Some(e) = st.account.fresh_error() {
            st.notice = Some(crate::ui::notice::failure(e));
        }
        for e in events {
            match e {
                // (Opened once any unsaved edits or a showing output have had their question: `guard`.)
                crate::account::Event::Opened(id, name, json) => match Composition::from_json(&json) {
                    Ok(comp) => from_account = Some(guard::Guarded::FromAccount(id, name, Box::new(comp))),
                    Err(err) => st.notice = Some(crate::ui::notice::failure(format!("Couldn't open {name}: {err}"))),
                },
                crate::account::Event::Saved(id, name) => {
                    st.notice = Some(format!("Saved {name} to your account"));
                    st.saved_generation = st.history.generation();
                    // Its file on this computer knows its account copy from now on.
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Some(p) = &st.project_path {
                        crate::account_links::set(p, &id);
                    }
                    st.cloud_project = Some((id, name));
                }
                crate::account::Event::Layouts(text) => cloud_layouts = Some(text),
                crate::account::Event::Saves(text) => {
                    let added = crate::presets::merge_from_account(&text);
                    if added > 0 {
                        for store in [&mut st.presets, &mut st.layer_presets, &mut st.chain_presets, &mut st.box_presets, &mut st.venues, &mut st.surface_presets, &mut st.mapping_presets, &mut st.modulator_presets] {
                            store.refresh();
                        }
                        st.notice = Some(crate::ui::plural(added, "1 saved look, venue, surface or mapping set came from your account", "{0} saved looks, venues, surfaces or mapping sets came from your account"));
                    }
                }
            }
        }
        if let Some(text) = cloud_layouts {
            self.apply_account_layouts(&text);
        }
        if let Some(g) = from_account {
            self.guard(ctx, g);
        }
    }

    /// Layouts from your account: saved ones are added (same name: the account's wins), and the arrangement you
    /// last used anywhere opens, once per session (signing in on a new computer brings your workspace along).
    fn apply_account_layouts(&mut self, text: &str) {
        let Some(cloud) = layout::from_text::<layout::AccountLayouts>(text) else { return };
        for l in &cloud.layouts.saved {
            self.layouts.save(&l.name, &l.dock, &l.detached);
        }
        if self.layouts.startup.is_none() {
            self.layouts.startup = cloud.layouts.startup.clone();
        }
        if !self.cloud_layouts_applied
            && let Some(cur) = cloud.current
        {
            self.dock = cur.dock;
            self.detached = cur.detached;
            self.state.notice = Some("Your layout from your account is open".into());
        }
        self.cloud_layouts_applied = true;
        self.install_native_menu();
    }

    /// Uploads your layouts and named saves when signed in and they changed (checked every 30 s; the account skips
    /// unchanged text).
    fn sync_layouts(&mut self, ctx: &egui::Context) {
        // Named saves ride along (the account skips unchanged text); they're read off the UI thread (every preset
        // file), and sent when ready.
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(answer) = self.saves_export.as_ref().map(|rx| rx.try_recv()) {
            match answer {
                Ok(text) => {
                    self.saves_export = None;
                    self.state.account.push_doc(ctx, crate::account::DocKind::Saves, &text);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.saves_export = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        let now = ctx.input(|i| i.time);
        if now < self.cloud_layouts_check || !self.state.account.signed_in() {
            return;
        }
        self.cloud_layouts_check = now + 30.0;
        let current = layout::SavedLayout { name: "Current".into(), dock: self.dock.clone(), detached: self.detached.clone() };
        if let Some(text) = layout::to_text(&layout::AccountLayouts { layouts: self.layouts.clone(), current: Some(current) }) {
            self.state.account.push_layouts(ctx, &text);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.saves_export.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            if std::thread::Builder::new().name("saves-export".into()).spawn(move || drop(tx.send(crate::presets::export_all()))).is_ok() {
                self.saves_export = Some(rx);
            }
        }
    }
}

/// A quick fingerprint of a project's text (autosave: has it changed since the last save?).
pub(crate) fn hash_text(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

#[cfg(test)]
mod stop_tests {
    use super::*;

    /// "Stop all" (and a layer's stop) cancels launches queued for the next beat, instead of letting them start the
    /// clips again a moment after.
    #[test]
    fn a_stop_cancels_launches_waiting_for_the_beat() {
        let source = || phosphor_engine::SourceSpec::Generator("plasma".into());
        let queue = || vec![Trigger::Clip { layer: 1, slot: 0 }, Trigger::Clip { layer: 2, slot: 3 }, Trigger::Column(4), Trigger::Source { layer: 2, source: source(), values: vec![], name: String::new() }];
        let mut all = queue();
        all.retain(|t| !t.lands_on(phosphor_engine::MASTER_ID));
        assert!(all.is_empty(), "Stop all leaves nothing queued");
        let mut one = queue();
        one.retain(|t| !t.lands_on(2));
        assert_eq!(one, vec![Trigger::Clip { layer: 1, slot: 0 }, Trigger::Column(4)], "one layer's stop keeps the other layers' launches (and the column)");
    }
}
