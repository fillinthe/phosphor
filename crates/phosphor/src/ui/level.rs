//! The one slider for levels and parameters: a plain filled bar with its name and value written inside.
//! Click or drag anywhere on it to set the value, double-click to reset, `.switch()` = an on/off button at its left
//! (off hides the thing fully and grays the bar; the value stays put), hold Shift to land on snap points (the
//! ends, the default, 100% and your own); right-click to type a value, Lock, add snap points, Learn, Modulate,
//! Stop the motion and Reset. When a modulation moves it, a bright line shows where it
//! really is and a lit `~` opens the modulation. Used for opacity, volume, master fade, the Mixer faders and
//! every effect / generator parameter.

use super::*;

pub(crate) struct Level<'a> {
    value: &'a mut f32,
    min: f32,
    max: f32,
    default: f32,
    text: String,
    percent: bool,
    modulation: Option<&'a mut Option<Modulation>>,
    target: Option<ControlTarget>,
    width: Option<f32>,
    vertical: Option<f32>,
    tip: Option<&'a str>,
    log: bool,
    /// An on/off button at the start of the bar (and the control it maps to).
    switch: Option<(&'a mut bool, Option<ControlTarget>)>,
    /// Shown and typed in other units: (units per 1 of the value, suffix), e.g. canvas pixels.
    units: Option<(f32, &'static str)>,
}

/// How a level writes its value.
#[derive(Clone, Copy)]
enum Shown {
    Number,
    Percent,
    /// The value times this, with this after it (" px").
    Units(f32, &'static str),
}

impl<'a> Level<'a> {
    /// A 0..1 value shown as a percentage.
    pub fn percent(value: &'a mut f32, text: impl Into<String>) -> Self {
        Self { value, min: 0.0, max: 1.0, default: 1.0, text: text.into(), percent: true, modulation: None, target: None, width: None, vertical: None, tip: None, log: false, switch: None, units: None }
    }

    /// Any range, shown as a number.
    pub fn range(value: &'a mut f32, min: f32, max: f32, text: impl Into<String>) -> Self {
        // A range must run low to high.
        let (min, max) = (min.min(max), max.max(min));
        Self { value, min, max, default: min, text: text.into(), percent: false, modulation: None, target: None, width: None, vertical: None, tip: None, log: false, switch: None, units: None }
    }

    /// Up to this value as a percentage (volume goes to 200%).
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    pub fn default(mut self, d: f32) -> Self {
        self.default = d;
        self
    }

    pub fn modulation(mut self, m: &'a mut Option<Modulation>) -> Self {
        self.modulation = Some(m);
        self
    }

    pub fn target(mut self, t: ControlTarget) -> Self {
        self.target = Some(t);
        self
    }

    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }

    /// A vertical fader this tall (Mixer).
    pub fn vertical(mut self, height: f32) -> Self {
        self.vertical = Some(height);
        self
    }

    /// Logarithmic (speed, scale): the middle of the bar is the geometric middle of the range. Needs min > 0.
    pub fn log(mut self) -> Self {
        self.log = self.min > 0.0;
        self
    }

    /// An on/off button at the start of the bar: off = fully off without moving the value (opacity sliders).
    /// `target` makes it mappable (right-click it).
    pub fn switch(mut self, on: &'a mut bool, target: Option<ControlTarget>) -> Self {
        self.switch = Some((on, target));
        self
    }

    /// Shows (and takes typed) values in other units: `per` of them for each 1 of the value, written with `suffix`.
    /// Canvas pixels for a position, a percentage for a scale. The stored value doesn't change.
    pub fn units(mut self, per: f32, suffix: &'static str) -> Self {
        self.units = (per.is_finite() && per != 0.0).then_some((per, suffix));
        self
    }

    pub fn tip(mut self, tip: &'a str) -> Self {
        self.tip = Some(tip);
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let Level { value, min, max, default, text, percent, mut modulation, target, width, vertical, tip, log, switch, units } = self;
        let shown_as = match units {
            Some((per, suffix)) => Shown::Units(per, suffix),
            None if percent => Shown::Percent,
            None => Shown::Number,
        };
        // The on/off button first (it takes its room from the bar).
        let mut off = false;
        let mut switch_w = 0.0;
        if let Some((on, switch_target)) = switch {
            let r = crate::ui::icon_toggle(ui, on, icon::POWER).on_hover_text("On / off: off hides it fully without moving the slider · right-click to map");
            if let Some(t) = switch_target {
                map_menu(ui, &r, t);
            }
            switch_w = r.rect.width() + ui.spacing().item_spacing.x;
            off = !*on;
        }
        // A slider without a control of its own gets one from where it is (panel, label, which one): limits, lock,
        // snap points and Learn for every slider, saved with the project.
        let target = target.or_else(|| (!text.trim().is_empty() && ui.is_visible()).then(|| {
            let (key, name) = super::press::slot(ui, "slider", &text);
            ControlTarget::Slider { key, name }
        }));
        // Where a value sits along the bar (0..1) and back.
        let to_t = |v: f32| if log { ((v / min).ln() / (max / min).ln()).clamp(0.0, 1.0) } else { ((v - min) / (max - min).max(f32::EPSILON)).clamp(0.0, 1.0) };
        let from_t = |t: f32| if log { min * (max / min).powf(t) } else { min + t * (max - min) };
        let moving = modulation.as_ref().and_then(|m| **m);
        let lit_mod = moving.is_some();
        let size = match vertical {
            Some(h) => egui::vec2(22.0, h),
            None => egui::vec2((width.unwrap_or(ui.available_width()) - switch_w).max(40.0), ui.spacing().interact_size.y.max(18.0)),
        };
        let (rect, mut r) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let locked = target.as_ref().is_some_and(|t| is_locked(ui, t));
        // Snap points as bar positions (0..1): the ends, the default, 100% / 1× when in range, then your own.
        let own_snaps = target.as_ref().map(|t| snap_points(ui, t)).unwrap_or_default();
        let limits = target.as_ref().and_then(|t| super::locks::limits(ui, t));
        let mut snaps = vec![0.0, 1.0, to_t(default)];
        if min < 1.0 && max > 1.0 {
            snaps.push(to_t(1.0));
        }
        snaps.extend(own_snaps.iter().copied());
        let shift = ui.input(|i| i.modifiers.shift);
        // A mapped knob / OSC value for a slider that has no control of its own (it moves while it's on screen).
        if let Some(ControlTarget::Slider { key, .. }) = &target
            && !locked
            && let Some(u) = super::press::take_slide(ui.ctx(), *key)
        {
            let u = limits.map_or(u, |(lo, hi)| u.clamp(lo, hi));
            let v = from_t(u);
            if v != *value {
                *value = v;
                r.mark_changed();
            }
        }

        // Alt-drag carries this slider onto another one (or a dial) to link them; nothing moves while a link is carried.
        let carrying = super::link::carry_from_slider(ui, &r, target.as_ref(), &text);
        // Primary button only: right-click opens the menu without moving the value.
        let primary = !carrying && ui.input(|i| i.pointer.primary_down() || i.pointer.primary_released());
        // Jump (the default): the value goes to the spot pressed. Drag from value: it moves from where it was by how far
        // the pointer has gone since the press, and a plain click leaves it.
        let jump = super::locks::jumps(ui, target.as_ref());
        let start_key = r.id.with("drag_from");
        if !jump && r.drag_started() {
            let t0 = to_t(*value);
            ui.ctx().data_mut(|d| d.insert_temp(start_key, t0));
        }
        if primary
            && !locked
            && (r.dragged() || (jump && r.clicked()))
            && let Some(p) = r.interact_pointer_pos()
        {
            let t = if jump {
                match vertical {
                    Some(_) => (rect.bottom() - p.y) / rect.height(),
                    None => (p.x - rect.left()) / rect.width(),
                }
            } else {
                let t0 = ui.ctx().data(|d| d.get_temp::<f32>(start_key)).unwrap_or_else(|| to_t(*value));
                let from = ui.input(|i| i.pointer.press_origin()).unwrap_or(p);
                t0 + match vertical {
                    Some(_) => (from.y - p.y) / rect.height(),
                    None => (p.x - from.x) / rect.width(),
                }
            };
            let mut t = t.clamp(0.0, 1.0);
            if shift {
                t = phosphor_engine::nearest_snap(t, &snaps).unwrap_or(t);
            }
            if let Some((lo, hi)) = limits {
                t = t.clamp(lo, hi);
            }
            let v = from_t(t);
            if v != *value {
                *value = v;
                r.mark_changed();
            }
        }
        if r.double_clicked() && !locked && !carrying {
            *value = default;
            r.mark_changed();
        }
        // Limit handles (VDMX's slider envelope): a small bracket at each end, along the bar's lower edge; drag one in
        // and the slider can't go lower / higher than it. Back to the end = no limit.
        let mut limit_marks = Vec::new();
        if let Some(t) = target.as_ref().filter(|_| !locked && !off) {
            let (lo, hi) = limits.unwrap_or((0.0, 1.0));
            for (low, at) in [(true, lo), (false, hi)] {
                let hr = limit_handle(rect, vertical.is_some(), low, at);
                let h = ui.interact(hr, r.id.with(("limit", low)), Sense::drag());
                if h.dragged()
                    && let Some(pos) = h.interact_pointer_pos()
                {
                    let u = match vertical {
                        Some(_) => (rect.bottom() - pos.y) / rect.height(),
                        None => (pos.x - rect.left()) / rect.width(),
                    }
                    .clamp(0.0, 1.0);
                    let u = if low && u < 0.02 { 0.0 } else if !low && u > 0.98 { 1.0 } else { u };
                    super::locks::ask(ui, super::locks::PrefChange::Limit(t.clone(), low, Some(u)));
                    let shown = format_value(from_t(u), min, max, shown_as);
                    h.clone().on_hover_text_at_pointer(format!("{} {shown}", if low { "Lowest" } else { "Highest" }));
                    ui.ctx().request_repaint();
                }
                let set = if low { at > 0.0 } else { at < 1.0 };
                let active = h.hovered() || h.dragged();
                if active {
                    ui.ctx().set_cursor_icon(if vertical.is_some() { egui::CursorIcon::ResizeVertical } else { egui::CursorIcon::ResizeHorizontal });
                    if !h.dragged() {
                        h.on_hover_text(if low { "Drag in: the lowest it can go" } else { "Drag in: the highest it can go" });
                    }
                }
                limit_marks.push((hr, set, active));
            }
        }

        // Paint: track, fill, the real (modulated) position, then name and value.
        let ui_vis = ui.visuals();
        let p = ui.painter();
        let t = to_t(*value);
        let hovered = r.hovered() || r.dragged();
        // Square corners (the owner's choice: sharp sliders).
        p.rect_filled(rect, 0.0, ui_vis.extreme_bg_color);
        let mut fill = rect;
        match vertical {
            Some(_) => fill.min.y = rect.bottom() - t * rect.height(),
            None => fill.max.x = rect.left() + t * rect.width(),
        }
        // Mapped to a controller: the bar itself is gold, wherever this control shows (Mixer, Inspector, cards…).
        let mapped = target.as_ref().is_some_and(|t| super::is_mapped(ui, t));
        let base = if locked || off { Color32::from_gray(if off { 80 } else { 120 }) } else if mapped { super::MAPPED } else { accent() };
        p.rect_filled(fill, 0.0, base.gamma_multiply(if hovered { 0.75 } else { 0.55 }));
        // Outside its limits: shaded (it can't go there).
        if let Some((lo, hi)) = limits {
            let shade = Color32::from_black_alpha(140);
            for (a, b) in [(0.0, lo), (hi, 1.0)] {
                if b > a {
                    let part = match vertical {
                        Some(_) => egui::Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - b * rect.height()), egui::pos2(rect.right(), rect.bottom() - a * rect.height())),
                        None => egui::Rect::from_min_max(egui::pos2(rect.left() + a * rect.width(), rect.top()), egui::pos2(rect.left() + b * rect.width(), rect.bottom())),
                    };
                    p.rect_filled(part, 0.0, shade);
                }
            }
        }
        // Snap points: your own as small ticks; all of them while Shift is held over the bar.
        let tick = |t: f32, strong: bool| {
            let stroke = Stroke::new(if strong { 1.5 } else { 1.0 }, if strong { ui_vis.strong_text_color() } else { ui_vis.weak_text_color() });
            match vertical {
                Some(_) => {
                    let y = rect.bottom() - t * rect.height();
                    p.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.left() + 5.0, y)], stroke);
                }
                None => {
                    let x = rect.left() + t * rect.width();
                    p.line_segment([egui::pos2(x, rect.bottom() - 5.0), egui::pos2(x, rect.bottom())], stroke);
                }
            }
        };
        let show_all = shift && hovered;
        for &t in if show_all { &snaps[..] } else { &own_snaps[..] } {
            tick(t, show_all);
        }
        if vertical.is_some() {
            // A fader's scale (Mixer): ticks on both edges, numbers on the main ones (100 / 50 / 0 for levels; the
            // speeds for speed). Marks low down give way to the value written at the bottom.
            let values: Vec<f32> = if percent {
                let mut v = vec![0.0, 0.25, 0.5, 0.75, 1.0];
                if max > 1.0 {
                    v.push(max);
                }
                v
            } else {
                [min, 0.25, 0.5, 1.0, 2.0, max].into_iter().filter(|v| *v >= min && *v <= max).collect()
            };
            let weak = ui_vis.weak_text_color();
            for v in values {
                let y = rect.bottom() - to_t(v) * rect.height();
                let major = if percent { v == 0.0 || v == 0.5 || v >= 1.0 } else { true };
                let len = if major { 6.0 } else { 3.0 };
                let stroke = Stroke::new(1.0, weak);
                p.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.left() + len, y)], stroke);
                p.line_segment([egui::pos2(rect.right() - len, y), egui::pos2(rect.right(), y)], stroke);
                if major && rect.bottom() - y > 24.0 {
                    let label = if percent { format!("{:.0}", v * 100.0) } else if v == 1.0 { "1\u{d7}".into() } else { format!("{v}") };
                    p.text(egui::pos2(rect.center().x, y + 1.0), egui::Align2::CENTER_TOP, label, egui::FontId::proportional(8.5), weak);
                }
            }
        } else if (percent || log) && max > 1.0 && min < 1.0 {
            // A mark at 100% / 1× on bars that go past it (volume, speed, scale).
            let u = to_t(1.0);
            let x = rect.left() + u * rect.width();
            p.line_segment([egui::pos2(x, rect.top() + 2.0), egui::pos2(x, rect.bottom() - 2.0)], Stroke::new(1.0, ui_vis.weak_text_color()));
        }
        // Where the default is (double-click goes back to it): a small notch on the bar's edges, so a value moved away
        // can be found again by eye (owner, 2026-12-06: "I don't know how to get back to it").
        let dt = to_t(default);
        if vertical.is_none() && dt > 0.01 && dt < 0.99 {
            let x = rect.left() + dt * rect.width();
            let c = ui_vis.strong_text_color().gamma_multiply(0.7);
            p.add(egui::Shape::convex_polygon(vec![egui::pos2(x - 3.0, rect.top()), egui::pos2(x + 3.0, rect.top()), egui::pos2(x, rect.top() + 4.0)], c, Stroke::NONE));
            p.add(egui::Shape::convex_polygon(vec![egui::pos2(x - 3.0, rect.bottom()), egui::pos2(x, rect.bottom() - 4.0), egui::pos2(x + 3.0, rect.bottom())], c, Stroke::NONE));
        }
        if let Some(m) = moving {
            let live = phosphor_engine::control::modulate(*value, min, max, Some(&m), &mod_inputs(ui));
            let lt = to_t(live);
            let stroke = Stroke::new(2.0, ui_vis.strong_text_color());
            match vertical {
                Some(_) => {
                    let y = rect.bottom() - lt * rect.height();
                    p.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], stroke);
                }
                None => {
                    // Bright ticks at the edges and a faint line between: the name and value written across the
                    // bar stay readable when the live position passes under them.
                    let x = rect.left() + lt * rect.width();
                    let tick = (rect.height() * 0.25).max(4.0);
                    p.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], Stroke::new(1.0, stroke.color.gamma_multiply(0.35)));
                    p.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.top() + tick)], stroke);
                    p.line_segment([egui::pos2(x, rect.bottom() - tick), egui::pos2(x, rect.bottom())], stroke);
                }
            }
        }
        if hovered {
            p.rect_stroke(rect, 0.0, Stroke::new(1.0, base), StrokeKind::Inside);
        } else if lit_mod {
            // Something moves it: a thin accent outline, so it shows without a right-click (owner, 2026-11-14).
            p.rect_stroke(rect, 0.0, Stroke::new(1.0, crate::theme::accent()), StrokeKind::Inside);
        }
        // The limit brackets: always when set, both while the pointer is on the bar.
        let near = hovered || limit_marks.iter().any(|(_, _, a)| *a);
        for (hr, set, active) in limit_marks {
            if set || near {
                let c = if active { crate::theme::WARN } else if set { crate::theme::WARN.gamma_multiply(0.8) } else { ui_vis.weak_text_color() };
                p.rect_filled(hr, 0.0, c);
            }
        }
        let font = egui::FontId::proportional(11.0);
        let color = ui_vis.strong_text_color();
        let shown = format_value(*value, min, max, shown_as);
        match vertical {
            Some(_) => {
                p.text(rect.center_bottom() - egui::vec2(0.0, 3.0), egui::Align2::CENTER_BOTTOM, &shown, egui::FontId::proportional(9.5), color);
            }
            None => {
                let pad = 6.0;
                // Locked: a lock before the value.
                let shown = if locked { format!("{} {shown}", icon::LOCK) } else { shown };
                let value_g = p.layout_no_wrap(shown.clone(), font.clone(), color);
                let room = (rect.width() - value_g.size().x - pad * 3.0).max(0.0);
                // The name whole when it fits; cut short with "…" when there's real room for some of it (a long
                // shader setting name in the Inspector); a narrow bar (cards) shows its value alone and the name in
                // its tooltip, rather than "Spe…".
                // Modulated: a wave before its name (the ~ button after the bar can be out of sight on a fixed width).
                let text = if lit_mod { format!("{} {text}", icon::WAVE_SINE) } else { text.clone() };
                if !text.is_empty() && room > 16.0 {
                    let g = p.layout_no_wrap(text.clone(), font.clone(), color);
                    let g = if g.size().x <= room {
                        Some(g)
                    } else if room >= 60.0 {
                        let mut job = egui::text::LayoutJob::single_section(text.clone(), egui::TextFormat::simple(font.clone(), color));
                        job.wrap = egui::text::TextWrapping::truncate_at_width(room);
                        Some(p.layout_job(job))
                    } else {
                        None
                    };
                    if let Some(g) = g {
                        p.galley(egui::pos2(rect.left() + pad, rect.center().y - g.size().y / 2.0), g, color);
                    }
                }
                p.galley(egui::pos2(rect.right() - pad - value_g.size().x, rect.center().y - value_g.size().y / 2.0), value_g, color);
            }
        }
        if hovered {
            ui.ctx().set_cursor_icon(match (locked, vertical.is_some()) {
                (true, _) => egui::CursorIcon::NotAllowed,
                (false, true) => egui::CursorIcon::ResizeVertical,
                (false, false) => egui::CursorIcon::ResizeHorizontal,
            });
        }

        if let Some(t) = &target {
            mapped_dot(ui, &r, t);
        }
        // A modulator, widget, dial, controller input or another slider dropped here: linked.
        if super::link::link_drop(ui, &r, target.as_ref(), modulation.as_deref_mut()) {
            r.mark_changed();
        }
        let how = if locked {
            "Locked (right-click to unlock)".to_string()
        } else {
            format!("Double-click: back to the default ({}, the notch) · Shift = snap · Alt-drag onto another slider or a dial to link them · right-click to type a value, lock and more", format_value(default, min, max, shown_as))
        };
        let hover = format!("{}\n{how}", tip.unwrap_or(&text));
        let r = r.on_hover_text(hover.trim_start());

        // Right-click: Learn, Modulate, Stop the motion, Reset, and an exact value.
        let mut m = modulation;
        let before = *value;
        let typed_id = r.id.with("typed");
        let unit_now = to_t(*value);
        let shown_unit = |u: f32| format_value(from_t(u), min, max, shown_as);
        let mut exact = |ui: &mut egui::Ui| {
            if locked {
                hint(ui, "Locked: unlock it to change the value");
            } else {
                typed_value(ui, typed_id, value, min, max, shown_as);
            }
            // How this slider takes a click (its own way, or one button to set every slider).
            super::locks::click_items(ui, target.as_ref());
            if let Some(t) = &target {
                snap_items(ui, t, unit_now, &shown_unit);
                super::locks::limit_items(ui, t, unit_now, &shown_unit);
            }
        };
        if control_menu_with(&r, target.as_ref(), m.as_deref_mut(), Some(&mut exact)) && !locked {
            *value = default;
        }
        let mut r = r;
        if *value != before {
            r.mark_changed();
        }
        // (A modulated bar shows it inside: a wave by its name and an accent outline; its right-click menu says what
        // moves it. The lit ~ button that sat after the bar was pushed out of sight or onto a line of its own.)
        let _ = m;
        r
    }
}

/// A field to type an exact value, selected and ready when the menu opens; Enter sets it (a % sign is optional).
fn typed_value(ui: &mut egui::Ui, id: egui::Id, value: &mut f32, min: f32, max: f32, shown: Shown) {
    let frame = ui.ctx().cumulative_frame_nr();
    let (mut text, seen): (String, u64) = ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default();
    // Not drawn last frame = the menu just opened: start from the current value.
    let fresh = seen + 1 < frame;
    if fresh {
        text = format_value(*value, min, max, shown).trim_end_matches(suffix_of(shown)).to_string();
    }
    ui.horizontal(|ui| {
        ui.label("Value");
        let out = egui::TextEdit::singleline(&mut text).desired_width(80.0).show(ui);
        if fresh {
            out.response.request_focus();
            let mut state = out.state;
            let n = text.chars().count();
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(n))));
            state.store(ui.ctx(), out.response.id);
        }
        let suffix = suffix_of(shown).trim();
        if !suffix.is_empty() {
            ui.label(suffix);
        }
        if out.response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some(v) = parse_typed(&text, min, max, shown) {
                *value = v;
            }
            ui.close();
        }
        hint(ui, "Enter to set");
    });
    ui.ctx().data_mut(|d| d.insert_temp(id, (text, frame)));
}

/// A typed value ("75", "75 %", "0.5", "-480 px"), in range; None if it isn't a number.
fn parse_typed(text: &str, min: f32, max: f32, shown: Shown) -> Option<f32> {
    let v: f32 = text.trim().trim_end_matches(suffix_of(shown).trim()).trim().parse().ok()?;
    let v = match shown {
        Shown::Number => v,
        Shown::Percent => v / 100.0,
        Shown::Units(per, _) => v / per,
    };
    Some(v.clamp(min, max))
}

/// What's written after a value ("%", " px"; nothing for a plain number).
fn suffix_of(shown: Shown) -> &'static str {
    match shown {
        Shown::Number => "",
        Shown::Percent => "%",
        Shown::Units(_, suffix) => suffix,
    }
}

/// How a level shows its value: a percentage, a whole number for wide ranges, else two decimals.
fn format_value(v: f32, min: f32, max: f32, shown: Shown) -> String {
    let s = match shown {
        Shown::Percent => format!("{:.0}%", v * 100.0),
        Shown::Units(per, suffix) => {
            let span = (max - min) * per.abs();
            if span >= 20.0 { format!("{:.0}{suffix}", v * per) } else { format!("{:.2}{suffix}", v * per) }
        }
        Shown::Number if max - min >= 20.0 => format!("{v:.0}"),
        Shown::Number => format!("{v:.2}"),
    };
    super::no_minus_zero(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_never_has_a_minus() {
        assert_eq!(format_value(-0.001, -1.0, 1.0, Shown::Number), "0.00");
        assert_eq!(format_value(-0.0, -1.0, 1.0, Shown::Number), "0.00");
        assert_eq!(format_value(-0.3, -180.0, 180.0, Shown::Number), "0");
        assert_eq!(format_value(-0.001, 0.0, 1.0, Shown::Percent), "0%");
        assert_eq!(format_value(-0.5, -1.0, 1.0, Shown::Number), "-0.50", "real negatives keep their sign");
        assert_eq!(format_value(-0.0001, -1.0, 1.0, Shown::Units(1920.0, " px")), "0 px");
    }

    #[test]
    fn typed_values() {
        assert_eq!(parse_typed("75", 0.0, 1.0, Shown::Percent), Some(0.75));
        assert_eq!(parse_typed(" 120 % ", 0.0, 2.0, Shown::Percent), Some(1.2));
        assert_eq!(parse_typed("300", 0.0, 2.0, Shown::Percent), Some(2.0));
        assert_eq!(parse_typed("0.5", 0.0, 4.0, Shown::Number), Some(0.5));
        assert_eq!(parse_typed("abc", 0.0, 1.0, Shown::Percent), None);
    }

    #[test]
    fn pixels_on_a_1920_canvas() {
        let px = Shown::Units(1920.0, " px");
        assert_eq!(format_value(0.25, -1.0, 1.0, px), "480 px");
        assert_eq!(format_value(-0.5, -1.0, 1.0, px), "-960 px");
        assert_eq!(parse_typed("480", -1.0, 1.0, px), Some(0.25));
        assert_eq!(parse_typed("-960 px", -1.0, 1.0, px), Some(-0.5));
        assert_eq!(parse_typed("5000", -1.0, 1.0, px), Some(1.0), "kept in range");
        let pct = Shown::Units(100.0, "%");
        assert_eq!(format_value(1.5, 0.05, 4.0, pct), "150%");
        assert_eq!(parse_typed("150%", 0.05, 4.0, pct), Some(1.5));
    }
}

/// Where a limit handle sits on a bar: a small block along its lower (or, on a fader, right) edge, inside the limit.
fn limit_handle(rect: egui::Rect, vertical: bool, low: bool, at: f32) -> egui::Rect {
    const LONG: f32 = 6.0;
    if vertical {
        let y = rect.bottom() - at * rect.height();
        let (a, b) = if low { (y - LONG, y) } else { (y, y + LONG) };
        egui::Rect::from_min_max(egui::pos2(rect.right() - rect.width() * 0.4, a), egui::pos2(rect.right(), b))
    } else {
        let x = rect.left() + at * rect.width();
        let (a, b) = if low { (x, x + LONG) } else { (x - LONG, x) };
        egui::Rect::from_min_max(egui::pos2(a, rect.bottom() - rect.height() * 0.3), egui::pos2(b, rect.bottom()))
    }
}
