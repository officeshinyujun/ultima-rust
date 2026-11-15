//! Slider · RangeSlider (Figma: Slider)
//! 높이 20 · 트랙 4(control/track-off) · 채움 action/primary · thumb 16(control/knob + border/default + Shadow/200).
//! hover · 드래그 = 바깥 4px 링(state/hover-raised), 키보드 포커스 = 2px border/focus 링.
//! ← ↓ −step · → ↑ +step · PageDown/PageUp ±step×10 · Home/End
use egui::{pos2, vec2, Key, Rect, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, shadow, typography as ty};

use crate::bkit::galley;
use crate::theme::{col, colors, font, paint_shadow, radius};
use crate::util::fade;

const THUMB: f32 = 16.0;
const CONTROL_H: f32 = 20.0;

fn snap(v: f32, min: f32, max: f32, step: f32) -> f32 {
    let s = if step > 0.0 { ((v - min) / step).round() * step + min } else { v };
    let s = s.clamp(min, max);
    // 소수 step의 오차 정리
    (s * 1.0e6).round() / 1.0e6
}

struct Common {
    min: f32,
    max: f32,
    step: f32,
    show_value: bool,
    format: Option<Box<dyn Fn(f32) -> String>>,
    marks: Vec<(f32, String)>,
    width: Option<f32>,
    enabled: bool,
    label: String,
}

impl Common {
    fn new(min: f32, max: f32) -> Self {
        Self { min, max, step: 1.0, show_value: false, format: None, marks: Vec::new(), width: None, enabled: true, label: String::new() }
    }
    fn fmt(&self, v: f32) -> String {
        match &self.format {
            Some(f) => f(v),
            None => if self.step.fract() == 0.0 { format!("{}", v.round() as i64) } else { format!("{v}") },
        }
    }
    fn pct(&self, v: f32) -> f32 { ((v - self.min) / (self.max - self.min).max(f32::EPSILON)).clamp(0.0, 1.0) }
}

macro_rules! common_builders {
    () => {
        /// 단위 (기본 1)
        pub fn step(mut self, s: f32) -> Self { self.c.step = s; self }
        /// 오른쪽에 값 보이기 (B3, 폭 40, 사이 12)
        pub fn show_value(mut self, on: bool) -> Self { self.c.show_value = on; self }
        /// 값 글자 (aria-valuetext · show_value)
        pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self { self.c.format = Some(Box::new(f)); self }
        /// 아래 눈금 (값, 라벨)
        pub fn marks(mut self, marks: impl IntoIterator<Item = (f32, impl Into<String>)>) -> Self {
            self.c.marks = marks.into_iter().map(|(v, l)| (v, l.into())).collect();
            self
        }
        /// 트랙 폭 (기본: 남은 폭)
        pub fn width(mut self, w: f32) -> Self { self.c.width = Some(w); self }
        pub fn enabled(mut self, on: bool) -> Self { self.c.enabled = on; self }
        /// 접근성 이름
        pub fn label(mut self, l: impl Into<String>) -> Self { self.c.label = l.into(); self }
    };
}

/// 값 하나
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Slider<'a> {
    value: &'a mut f32,
    c: Common,
}

impl<'a> Slider<'a> {
    pub fn new(value: &'a mut f32, range: std::ops::RangeInclusive<f32>) -> Self {
        Self { value, c: Common::new(*range.start(), *range.end()) }
    }
    common_builders!();
}

/// 두 값 (thumb 두 개, 서로 넘지 못함)
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct RangeSlider<'a> {
    values: &'a mut [f32; 2],
    min_distance: f32,
    c: Common,
}

impl<'a> RangeSlider<'a> {
    pub fn new(values: &'a mut [f32; 2], range: std::ops::RangeInclusive<f32>) -> Self {
        Self { values, min_distance: 0.0, c: Common::new(*range.start(), *range.end()) }
    }
    /// 두 값 사이 최소 간격
    pub fn min_distance(mut self, d: f32) -> Self { self.min_distance = d; self }
    common_builders!();
}

impl Widget for Slider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let mut vals = [*self.value];
        let r = draw(ui, &self.c, &mut vals, 0.0);
        *self.value = vals[0];
        r
    }
}

impl Widget for RangeSlider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let mut vals = *self.values;
        let r = draw(ui, &self.c, &mut vals[..], self.min_distance);
        self.values.copy_from_slice(&vals);
        r
    }
}

fn draw(ui: &mut Ui, cm: &Common, values: &mut [f32], min_dist: f32) -> Response {
    let c = colors(ui.ctx());
    let enabled = cm.enabled && ui.is_enabled();
    let two = values.len() == 2;
    let value_text = if two { format!("{} – {}", cm.fmt(values[0]), cm.fmt(values[1])) } else { cm.fmt(values[0]) };
    let vg = cm.show_value.then(|| galley(ui, &value_text, font(ty::B3)));
    let value_w = vg.as_ref().map(|g| g.size().x.max(40.0) + 12.0).unwrap_or(0.0);
    let avail = cm.width.map(|w| w + value_w).unwrap_or(ui.available_width());
    let marks_h = if cm.marks.is_empty() { 0.0 } else { ty::C1.line_height - 2.0 };
    let (outer, mut resp) = ui.allocate_exact_size(vec2(avail, CONTROL_H + marks_h), Sense::hover());
    let control = Rect::from_min_size(outer.min, vec2(avail - value_w, CONTROL_H));
    let base_id = resp.id;
    let travel = (control.width() - THUMB).max(1.0);
    let at = |cm: &Common, v: f32| control.left() + THUMB / 2.0 + travel * cm.pct(v);
    let value_at = |cm: &Common, x: f32| cm.min + ((x - control.left() - THUMB / 2.0) / travel).clamp(0.0, 1.0) * (cm.max - cm.min);
    let set_at = |vals: &mut [f32], i: usize, raw: f32| -> bool {
        let mut v = snap(raw, cm.min, cm.max, cm.step);
        if vals.len() == 2 { v = if i == 0 { v.min(vals[1] - min_dist) } else { v.max(vals[0] + min_dist) }; }
        if (v - vals[i]).abs() > f32::EPSILON { vals[i] = v; true } else { false }
    };

    // 트랙 전체: 누르면 가까운 thumb을 그 자리로, 그대로 드래그
    let track_resp = ui.interact(control, base_id.with("track"), if enabled { Sense::click_and_drag() } else { Sense::hover() });
    let drag_id = base_id.with("drag");
    let mut dragging: Option<usize> = ui.data(|d| d.get_temp(drag_id));
    let mut changed = false;
    if let Some(pos) = track_resp.interact_pointer_pos() {
        if track_resp.drag_started() || track_resp.clicked() || dragging.is_none() {
            let v = value_at(cm, pos.x);
            let i = if two { if (v - values[0]).abs() <= (v - values[1]).abs() && !(values[0] == values[1] && v > values[1]) { 0 } else { 1 } } else { 0 };
            dragging = Some(i);
            ui.memory_mut(|m| m.request_focus(base_id.with(("thumb", i))));
        }
        if let Some(i) = dragging { changed |= set_at(values, i, value_at(cm, pos.x)); }
    }
    if track_resp.drag_stopped() || (!track_resp.dragged() && !track_resp.is_pointer_button_down_on()) { dragging = None; }
    ui.data_mut(|d| match dragging { Some(i) => { d.insert_temp(drag_id, i); } None => d.remove::<usize>(drag_id) });

    let p = ui.painter().clone();
    let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
    let track = Rect::from_min_size(pos2(control.left(), control.top() + 8.0), vec2(control.width(), 4.0));
    p.rect_filled(track, radius(fd::RADIUS_FULL.min(2.0)), fade(col(c.control_track_off), a));
    let (lo, hi) = if two { (at(cm, values[0]), at(cm, values[1])) } else { (track.left(), at(cm, values[0])) };
    p.rect_filled(Rect::from_min_max(pos2(lo, track.top()), pos2(hi, track.bottom())), 2.0, fade(col(c.action_primary), a));

    for i in 0..values.len() {
        let tid = base_id.with(("thumb", i));
        let cx = at(cm, values[i]);
        let trect = Rect::from_center_size(pos2(cx, control.center().y), vec2(THUMB, THUMB));
        let tr = ui.interact(trect, tid, if enabled { Sense::click_and_drag() } else { Sense::hover() });
        let label = if cm.label.is_empty() { crate::strings(ui.ctx()).slider.clone() } else { cm.label.clone() };
        let vt = cm.fmt(values[i]);
        tr.widget_info(|| { let mut w = WidgetInfo::labeled(Role::Slider, enabled, &label); w.value = Some(values[i] as f64); w.current_text_value = Some(vt.clone()); w });
        if tr.dragged() {
            if let Some(pos) = tr.interact_pointer_pos() { changed |= set_at(values, i, value_at(cm, pos.x)); }
        }
        if tr.has_focus() && enabled {
            let big = cm.step * 10.0;
            let v = values[i];
            let target = ui.input(|inp| {
                if inp.key_pressed(Key::ArrowLeft) || inp.key_pressed(Key::ArrowDown) { Some(v - cm.step) }
                else if inp.key_pressed(Key::ArrowRight) || inp.key_pressed(Key::ArrowUp) { Some(v + cm.step) }
                else if inp.key_pressed(Key::PageDown) { Some(v - big) }
                else if inp.key_pressed(Key::PageUp) { Some(v + big) }
                else if inp.key_pressed(Key::Home) { Some(cm.min) }
                else if inp.key_pressed(Key::End) { Some(cm.max) }
                else { None }
            });
            if let Some(t) = target { changed |= set_at(values, i, t); }
        }
        let active = enabled && (tr.hovered() || tr.dragged() || dragging == Some(i) || (track_resp.hovered() && !two));
        let center = pos2(at(cm, values[i]), control.center().y);
        if active { p.circle_filled(center, THUMB / 2.0 + 4.0, col(c.state_hover_raised)); }
        let tb = Rect::from_center_size(center, vec2(THUMB, THUMB));
        paint_shadow(&p, tb, radius(8.0), shadow::S200);
        p.circle(center, THUMB / 2.0 - 0.5, fade(col(c.control_knob), a), Stroke::new(1.0, fade(col(c.border_default), a)));
        if tr.has_focus() && enabled {
            p.circle_stroke(center, THUMB / 2.0 + fd::STATE_FOCUS_OFFSET + 1.0, Stroke::new(fd::BORDER_WIDTH_STRONG, col(c.border_focus)));
        }
        if enabled { tr.on_hover_cursor(egui::CursorIcon::PointingHand); }
    }
    if let Some(g) = vg {
        let x = outer.right() - g.size().x;
        p.galley(pos2(x, control.center().y - g.size().y / 2.0), g, fade(col(c.text_primary), a));
    }
    if !cm.marks.is_empty() {
        let y = control.bottom() - 2.0;
        for (v, l) in &cm.marks {
            let g = galley(ui, l, font(ty::C1));
            let cx = at(cm, *v);
            let x = if *v <= cm.min { control.left() } else if *v >= cm.max { control.right() - g.size().x } else { cx - g.size().x / 2.0 };
            p.galley(pos2(x, y), g, fade(col(c.text_tertiary), a));
        }
    }
    if enabled { track_resp.on_hover_cursor(egui::CursorIcon::PointingHand); }
    if changed { resp.mark_changed(); }
    resp
}
