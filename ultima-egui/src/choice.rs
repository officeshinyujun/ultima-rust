//! Checkbox · Radio · Switch (Figma: Selection Controls)
use egui::{pos2, vec2, Color32, CornerRadius, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::button::{hover_fill, paint_focus_ring};
use crate::text::galley;
use crate::theme::{col, colors, radius};
use crate::util::fade;

/// 컨트롤 + 라벨 한 줄을 배치하고 클릭 응답을 돌려준다 (라벨 클릭도 토글)
fn row(ui: &mut Ui, control: egui::Vec2, label: Option<&str>, enabled: bool) -> (Response, Rect, Option<(Pos2, std::sync::Arc<egui::Galley>)>) {
    let g = label.map(|l| galley(ui, l, ty::B3));
    let line = ty::B3.line_height;
    let h = control.y.max(if g.is_some() { line } else { 0.0 });
    let w = control.x + g.as_ref().map_or(0.0, |g| 8.0 + g.size().x);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
    let crect = Rect::from_min_size(pos2(rect.left(), rect.center().y - control.y / 2.0), control);
    let text = g.map(|g| (pos2(crect.right() + 8.0, rect.center().y - g.size().y / 2.0), g));
    (resp, crect, text)
}

fn paint_label(ui: &Ui, text: Option<(Pos2, std::sync::Arc<egui::Galley>)>, alpha: f32) {
    if let Some((p, g)) = text {
        let c = colors(ui.ctx());
        ui.painter().galley(p, g, fade(col(c.text_primary), alpha));
    }
}

/// 체크박스 (Figma: Checkbox) — 16, radius/xs, 켜지면 action/primary + 체크
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    label: Option<String>,
    /// 화면에 안 보이는 접근성 이름 (라벨 없이 쓸 때)
    a11y: String,
    indeterminate: bool,
    enabled: bool,
}

impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool, label: impl Into<String>) -> Self {
        let label = label.into();
        Self { checked, a11y: label.clone(), label: Some(label), indeterminate: false, enabled: true }
    }
    /// 라벨을 그리지 않음 (표 · 목록 안). `name`은 스크린리더가 읽는 이름이라 꼭 필요
    pub fn without_label(checked: &'a mut bool, name: impl Into<String>) -> Self {
        Self { checked, label: None, a11y: name.into(), indeterminate: false, enabled: true }
    }
    /// 일부만 선택 (−)
    pub fn indeterminate(mut self, on: bool) -> Self { self.indeterminate = on; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let enabled = self.enabled && ui.is_enabled();
        let (mut resp, r, text) = row(ui, vec2(16.0, 16.0), self.label.as_deref(), enabled);
        if resp.clicked() {
            *self.checked = !*self.checked;
            resp.mark_changed();
        }
        let label = self.a11y.clone();
        let on = *self.checked || self.indeterminate;
        resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, *self.checked, &label));
        if ui.is_rect_visible(resp.rect) {
            let c = colors(ui.ctx());
            let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
            let hovered = enabled && resp.hovered();
            let rr = radius(fd::RADIUS_XS);
            let p = ui.painter();
            if on {
                let bg = if hovered { c.action_primary_hover } else { c.action_primary };
                p.rect_filled(r, rr, fade(col(bg), a));
                let fg = fade(col(c.text_on_action), a);
                let s = Stroke::new(1.5, fg);
                if self.indeterminate {
                    p.line_segment([pos2(r.center().x - 3.5, r.center().y), pos2(r.center().x + 3.5, r.center().y)], s);
                } else {
                    // lucide check (M20 6 9 17l-5-5) → 12px 안
                    let o = r.center() - vec2(6.0, 6.0);
                    let k = 12.0 / 24.0;
                    let pts = [pos2(20.0, 6.0), pos2(9.0, 17.0), pos2(4.0, 12.0)].map(|q| o + vec2(q.x * k, q.y * k));
                    p.add(egui::Shape::line(pts.to_vec(), s));
                }
            } else {
                let bg = if hovered { hover_fill(ui) } else { col(c.bg_field) };
                p.rect(r, rr, fade(bg, a), Stroke::new(1.0, fade(col(c.border_strong), a)), StrokeKind::Inside);
            }
            paint_label(ui, text, a);
            if resp.has_focus() { paint_focus_ring(ui, r, rr); }
        }
        if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }
}

/// 라디오 하나 (Figma: Radio). 눌리면 `clicked()` — 값 바꾸기는 호출하는 쪽에서. 묶음은 [`radio_group`]
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Radio {
    selected: bool,
    label: Option<String>,
    enabled: bool,
}

impl Radio {
    pub fn new(selected: bool, label: impl Into<String>) -> Self {
        Self { selected, label: Some(label.into()), enabled: true }
    }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
}

impl Widget for Radio {
    fn ui(self, ui: &mut Ui) -> Response {
        let enabled = self.enabled && ui.is_enabled();
        let (resp, r, text) = row(ui, vec2(16.0, 16.0), self.label.as_deref(), enabled);
        let label = self.label.clone().unwrap_or_default();
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, self.selected, &label));
        if ui.is_rect_visible(resp.rect) {
            let c = colors(ui.ctx());
            let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
            let hovered = enabled && resp.hovered();
            let p = ui.painter();
            if self.selected {
                let bg = if hovered { c.action_primary_hover } else { c.action_primary };
                p.circle_filled(r.center(), 8.0, fade(col(bg), a));
                p.circle_filled(r.center(), 3.0, fade(col(c.text_on_action), a));
            } else {
                let bg = if hovered { hover_fill(ui) } else { col(c.bg_field) };
                p.circle(r.center(), 7.5, fade(bg, a), Stroke::new(1.0, fade(col(c.border_strong), a)));
            }
            paint_label(ui, text, a);
            if resp.has_focus() { paint_focus_ring(ui, r, CornerRadius::same(8)); }
        }
        if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }
}

/// 라디오 묶음 (세로, 사이 8). 값이 바뀌면 changed()
pub fn radio_group<T: PartialEq + Clone>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> Response {
    let mut changed = false;
    let mut inner = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        for (v, l) in options {
            if ui.add(Radio::new(*value == *v, *l)).clicked() && *value != *v {
                *value = v.clone();
                changed = true;
            }
        }
    }).response;
    if changed { inner.mark_changed(); }
    inner
}

/// 스위치 (Figma: Switch) — 32×18, 패딩 2, knob 14, 켜지면 action/primary
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Switch<'a> {
    on: &'a mut bool,
    label: Option<String>,
    /// 화면에 안 보이는 접근성 이름 (라벨 없이 쓸 때)
    a11y: String,
    enabled: bool,
}

impl<'a> Switch<'a> {
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        let label = label.into();
        Self { on, a11y: label.clone(), label: Some(label), enabled: true }
    }
    /// 라벨을 그리지 않음 (설정 줄 등). `name`은 스크린리더가 읽는 이름이라 꼭 필요
    pub fn without_label(on: &'a mut bool, name: impl Into<String>) -> Self {
        Self { on, label: None, a11y: name.into(), enabled: true }
    }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let enabled = self.enabled && ui.is_enabled();
        let (mut resp, r, text) = row(ui, vec2(32.0, 18.0), self.label.as_deref(), enabled);
        if resp.clicked() {
            *self.on = !*self.on;
            resp.mark_changed();
        }
        let label = self.a11y.clone();
        resp.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, *self.on, &label));
        if ui.is_rect_visible(resp.rect) {
            let c = colors(ui.ctx());
            let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
            let hovered = enabled && resp.hovered();
            let t = ui.ctx().animate_bool_with_time(resp.id, *self.on, fd::MOTION_DURATION_BASE_MS as f32 / 1000.0);
            let off_bg = col(c.control_track_off);
            let on_bg = col(if hovered { c.action_primary_hover } else { c.action_primary });
            let bg = lerp_color(off_bg, on_bg, t);
            let rr = CornerRadius::same(9);
            let p = ui.painter();
            p.rect_filled(r, rr, fade(bg, a));
            if hovered && !*self.on {
                p.rect_stroke(r, rr, Stroke::new(1.0, col(c.border_strong)), StrokeKind::Inside);
            }
            let knob_c = lerp_color(col(c.control_knob), col(c.text_on_action), t);
            let x = r.left() + 2.0 + 7.0 + 14.0 * t;
            p.circle_filled(pos2(x, r.center().y), 7.0, fade(knob_c, a));
            paint_label(ui, text, a);
            if resp.has_focus() { paint_focus_ring(ui, r, rr); }
        }
        if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        egui::lerp(a.r() as f32..=b.r() as f32, t) as u8,
        egui::lerp(a.g() as f32..=b.g() as f32, t) as u8,
        egui::lerp(a.b() as f32..=b.b() as f32, t) as u8,
        egui::lerp(a.a() as f32..=b.a() as f32, t) as u8,
    )
}

