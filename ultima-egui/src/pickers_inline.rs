//! NumberStepper · TagInput (Figma: Number Stepper · Tag Input)
use egui::{pos2, vec2, Align, Frame, Id, Key, Margin, Modifiers, Rect, Response, Role, Sense, TextEdit, Ui, UiBuilder, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{paint_icon, paint_tag, tag_size};
use crate::button::hover_fill;
use crate::theme::{col, colors, font, radius};
use crate::util::fade;

/// 필드 틀 색 (border · 배경): 기본 / hover / 포커스 — [`paint_field`](crate::pickers::paint_field)와 같은 규칙
fn field_paint(ui: &Ui, rect: Rect, hovered: bool, focused: bool, enabled: bool, filled: bool) {
    crate::pickers::paint_field(ui, rect, crate::pickers::FieldLook { hovered, focused, invalid: false, enabled, filled });
}

/// 수량 입력 (폭 120, 양쪽 24 버튼 사방 4, 값 가운데). ↑ ↓ · PageUp/Down · Home/End
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct NumberStepper<'a> {
    value: &'a mut f64,
    min: f64,
    max: f64,
    step: f64,
    width: f32,
    enabled: bool,
    label: Option<String>,
    filled: bool,
}

impl<'a> NumberStepper<'a> {
    pub fn new(value: &'a mut f64) -> Self {
        Self { value, min: f64::MIN, max: f64::MAX, step: 1.0, width: 120.0, enabled: true, label: None, filled: true }
    }
    pub fn range(mut self, r: std::ops::RangeInclusive<f64>) -> Self { self.min = *r.start(); self.max = *r.end(); self }
    pub fn step(mut self, s: f64) -> Self { self.step = s; self }
    pub fn width(mut self, w: f32) -> Self { self.width = w; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 접근성 이름 (기본: [`Strings::quantity`](crate::Strings::quantity))
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    /// 바탕 채우기 (기본 true). false면 어느 상태든 바탕 없이 테두리만
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

fn fmt_num(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 { format!("{}", v as i64) } else { format!("{v}") }
}

impl Widget for NumberStepper<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let s = crate::strings(ui.ctx());
        let label = self.label.clone().unwrap_or_else(|| s.quantity.clone());
        let h = fd::SIZE_CONTROL_MD;
        let enabled = self.enabled && ui.is_enabled();
        let (rect, mut resp) = ui.allocate_exact_size(vec2(self.width, h), Sense::hover());
        let edit_id = resp.id.with("edit");
        let buf_id = resp.id.with("buf");
        let focused = ui.memory(|m| m.has_focus(edit_id));
        let clamp = |v: f64| v.clamp(self.min, self.max);
        let mut v = clamp(*self.value);
        let mut changed = false;
        // 키보드 (편집칸에 포커스가 있을 때, TextEdit보다 먼저 가로챈다)
        if focused && enabled {
            let big = self.step * 10.0;
            let next = ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowUp) { Some(v + self.step) }
                else if i.consume_key(Modifiers::NONE, Key::ArrowDown) { Some(v - self.step) }
                else if i.consume_key(Modifiers::NONE, Key::PageUp) { Some(v + big) }
                else if i.consume_key(Modifiers::NONE, Key::PageDown) { Some(v - big) }
                else if self.min > f64::MIN && i.consume_key(Modifiers::NONE, Key::Home) { Some(self.min) }
                else if self.max < f64::MAX && i.consume_key(Modifiers::NONE, Key::End) { Some(self.max) }
                else { None }
            });
            if let Some(n) = next { v = clamp(n); changed = true; ui.data_mut(|d| d.insert_temp(buf_id, fmt_num(v))); }
        }
        field_paint(ui, rect, enabled && ui.rect_contains_pointer(rect), focused, enabled, self.filled);
        let inset = (h - fd::SIZE_CONTROL_XS) / 2.0;
        let bs = fd::SIZE_CONTROL_XS;
        let button = |ui: &mut Ui, r: Rect, icon: char, salt: &str, on: bool| -> bool {
            let br = ui.interact(r, resp.id.with(salt), if on { Sense::click() } else { Sense::hover() });
            br.widget_info(|| WidgetInfo::labeled(Role::Button, on, if salt == "dec" { &s.decrement } else { &s.increment }));
            let hovered = on && br.hovered();
            if hovered { ui.painter().rect_filled(r, radius(fd::RADIUS_SM), hover_fill(ui)); }
            let fg = if hovered { col(c.icon_primary) } else { col(c.icon_secondary) };
            paint_icon(ui.painter(), r.center(), icon, 14.0, fade(fg, if on { 1.0 } else { fd::STATE_OPACITY_DISABLED }));
            if on { br.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() } else { false }
        };
        let dec = Rect::from_min_size(pos2(rect.left() + inset, rect.top() + inset), vec2(bs, bs));
        let inc = Rect::from_min_size(pos2(rect.right() - inset - bs, rect.top() + inset), vec2(bs, bs));
        if button(ui, dec, crate::icons::MINUS, "dec", enabled && v > self.min) { v = clamp(v - self.step); changed = true; ui.data_mut(|d| d.remove::<String>(buf_id)); }
        if button(ui, inc, crate::icons::PLUS, "inc", enabled && v < self.max) { v = clamp(v + self.step); changed = true; ui.data_mut(|d| d.remove::<String>(buf_id)); }
        // 가운데 값 (직접 입력 가능)
        let mid = Rect::from_min_max(pos2(dec.right(), rect.top()), pos2(inc.left(), rect.bottom()));
        let mut text = if focused { ui.data(|d| d.get_temp::<String>(buf_id)).unwrap_or_else(|| fmt_num(v)) } else { fmt_num(v) };
        let mut child = ui.new_child(UiBuilder::new().max_rect(mid).layout(egui::Layout::left_to_right(Align::Center)));
        let out = TextEdit::singleline(&mut text)
            .id(edit_id)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .font(font(ty::B3))
            .text_color(fade(col(c.text_primary), if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED }))
            .align(egui::Align2::CENTER_CENTER)
            .desired_width(mid.width())
            .interactive(enabled)
            .show(&mut child);
        out.response.widget_info(|| { let mut w = WidgetInfo::labeled(Role::SpinButton, enabled, &label); w.value = Some(v); w });
        if out.response.has_focus() { ui.data_mut(|d| d.insert_temp(buf_id, text.clone())); }
        if out.response.lost_focus() {
            if let Ok(n) = text.trim().replace(',', "").parse::<f64>() { let n = clamp(n); if (n - v).abs() > f64::EPSILON { v = n; changed = true; } }
            ui.data_mut(|d| d.remove::<String>(buf_id));
        }
        if changed && (*self.value - v).abs() > f64::EPSILON { *self.value = v; resp.mark_changed(); } else { *self.value = v; }
        resp
    }
}

/// 글자를 태그로 (Figma: Tag Input). Enter · 쉼표로 추가, 빈 입력에서 Backspace는 마지막 태그 삭제, 같은 태그는 무시.
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct TagInput<'a> {
    id: Id,
    tags: &'a mut Vec<String>,
    placeholder: Option<String>,
    enabled: bool,
    label: Option<String>,
    filled: bool,
}

impl<'a> TagInput<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, tags: &'a mut Vec<String>) -> Self {
        Self { id: Id::unique(("ult-taginput", id_salt)), tags, placeholder: None, enabled: true, label: None, filled: true }
    }
    /// 기본: [`Strings::type_and_enter`](crate::Strings::type_and_enter)
    pub fn placeholder(mut self, p: impl Into<String>) -> Self { self.placeholder = Some(p.into()); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 접근성 이름 (기본: [`Strings::tag_input`](crate::Strings::tag_input))
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    /// 바탕 채우기 (기본 true) — [`NumberStepper::filled`]와 같음
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
    /// 입력칸 Id (ErrorSummary · 라벨 연결용)
    pub fn edit_id(&self) -> Id { self.id.with("edit") }
}

impl Widget for TagInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let enabled = self.enabled && ui.is_enabled();
        let s = crate::strings(ui.ctx());
        let placeholder = self.placeholder.clone().unwrap_or_else(|| s.type_and_enter.clone());
        let label = self.label.clone().unwrap_or_else(|| s.tag_input.clone());
        let edit_id = self.id.with("edit");
        let text_id = self.id.with("text");
        let mut text: String = ui.data(|d| d.get_temp(text_id)).unwrap_or_default();
        let focused = ui.memory(|m| m.has_focus(edit_id));
        let mut changed = false;
        // 빈 입력에서 Backspace → 마지막 태그 삭제 (TextEdit보다 먼저)
        if focused && enabled && text.is_empty() && !self.tags.is_empty() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Backspace)) {
            self.tags.pop();
            changed = true;
        }
        // 흐름 배치: 태그들, 마지막 줄 남은 자리에 입력칸 (최소 64)
        let w = ui.available_width();
        let pad = (fd::SIZE_CONTROL_MD - fd::SIZE_CONTROL_XS) / 2.0; // 테두리 포함 4
        let inner_w = w - pad * 2.0;
        let tag_h = fd::SIZE_CONTROL_XS;
        let mut pos = vec2(0.0, 0.0);
        let mut rects = Vec::new();
        for t in self.tags.iter() {
            let s = tag_size(ui, t, enabled);
            if pos.x > 0.0 && pos.x + s.x > inner_w { pos = vec2(0.0, pos.y + tag_h + 4.0); }
            rects.push(Rect::from_min_size(pos2(pos.x, pos.y), s));
            pos.x += s.x + 4.0;
        }
        if pos.x > 0.0 && inner_w - pos.x < 64.0 { pos = vec2(0.0, pos.y + tag_h + 4.0); }
        let input_rel = Rect::from_min_size(pos2(pos.x, pos.y), vec2((inner_w - pos.x).max(64.0), tag_h));
        let h = input_rel.bottom() + pad * 2.0;
        let (rect, mut resp) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
        let origin = rect.min + vec2(pad, pad);
        field_paint(ui, rect, enabled && ui.rect_contains_pointer(rect), focused, enabled, self.filled);
        let mut remove: Option<usize> = None;
        for (i, (t, r)) in self.tags.iter().zip(rects.iter()).enumerate() {
            let r = r.translate(origin.to_vec2());
            let xr = Rect::from_min_size(pos2(r.right() - 8.0 - 12.0 + 2.0, r.center().y - 6.0), vec2(12.0, 12.0));
            let xresp = enabled.then(|| ui.interact(xr.expand(2.0), self.id.with(("x", i)), Sense::click()));
            let hov = xresp.as_ref().is_some_and(|x| x.hovered());
            paint_tag(ui, r, t, enabled, hov);
            if let Some(x) = xresp {
                x.widget_info(|| WidgetInfo::labeled(Role::Button, true, (s.remove_item)(t)));
                if x.clicked() { remove = Some(i); }
                x.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        }
        if let Some(i) = remove { self.tags.remove(i); changed = true; ui.memory_mut(|m| m.request_focus(edit_id)); }
        let ir = input_rel.translate(origin.to_vec2());
        let ir = Rect::from_min_max(pos2(ir.left() + 7.0, ir.top()), ir.max);
        let mut child = ui.new_child(UiBuilder::new().max_rect(ir).layout(egui::Layout::left_to_right(Align::Center)));
        let c = colors(ui.ctx());
        let out = TextEdit::singleline(&mut text)
            .id(edit_id)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .font(font(ty::B3))
            .text_color(col(c.text_primary))
            .hint_text(if self.tags.is_empty() { placeholder.clone() } else { String::new() })
            .desired_width(ir.width())
            .interactive(enabled)
            .show(&mut child);
        out.response.widget_info(|| { let mut w = WidgetInfo::labeled(Role::TextInput, enabled, &label); w.current_text_value = Some(text.clone()); w });
        // 쉼표로 나누기
        if text.contains(',') {
            let parts: Vec<String> = text.split(',').map(str::to_string).collect();
            let (done, rest) = parts.split_at(parts.len() - 1);
            for p in done { let p = p.trim(); if !p.is_empty() && !self.tags.iter().any(|t| t == p) { self.tags.push(p.to_string()); changed = true; } }
            text = rest[0].clone();
        }
        let enter = out.response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if enter || (out.response.lost_focus() && !text.trim().is_empty()) {
            let t = text.trim().to_string();
            if !t.is_empty() && !self.tags.contains(&t) { self.tags.push(t); changed = true; }
            text.clear();
            if enter { ui.memory_mut(|m| m.request_focus(edit_id)); }
        }
        if resp.clicked() { ui.memory_mut(|m| m.request_focus(edit_id)); }
        ui.data_mut(|d| d.insert_temp(text_id, text));
        resp.widget_info(|| WidgetInfo::labeled(Role::Group, enabled, &s.tags));
        if changed { resp.mark_changed(); }
        resp
    }
}
