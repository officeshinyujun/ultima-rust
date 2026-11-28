//! 끌어서 값 조절 (Figma: Drag Value) — 카메라 각도 · X/Y/Z 같은 숫자.
//!
//! 생김새는 Input 칸과 같다 (높이 sm 28 · md 32, radius/md, border/default, bg/field, 좌우 10, 포커스 1px border/focus).
//! 앞 글자 `prefix`(C1 text/tertiary, 사이 6) + 값(B3 text/primary) + 단위 `suffix`(text/tertiary, 값 바로 뒤).
use egui::{
    pos2, vec2, Align, Align2, CursorIcon, Frame, Id, Key, Layout, Margin, Modifiers, Rect, Response, Role, Sense, TextEdit, Ui,
    UiBuilder, Widget, WidgetInfo,
};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::button::Size;
use crate::pickers::{paint_field, FieldLook};
use crate::theme::{col, colors, font};
use crate::util::fade;

/// 끌어서 바꾸는 숫자 칸.
///
/// - 가로로 끌기: 기본 4px당 `step` 한 번 (`speed`로 조절). Shift ×10, Alt ×0.1.
/// - 클릭(3px 미만 이동): 글자 편집 (전체 선택). Enter · 바깥 클릭 = 확정, Esc = 되돌림, 숫자가 아니면 되돌림.
/// - ↑ ↓: ±step (Shift ×10). 편집 중이 아닐 때 Enter = 편집 시작.
///
/// ```ignore
/// ui.add(DragValue::new(&mut yaw).prefix("Y").suffix("°").range(-180.0..=180.0).step(1.0));
/// ```
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct DragValue<'a> {
    value: &'a mut f64,
    min: f64,
    max: f64,
    step: f64,
    speed: Option<f64>,
    decimals: Option<usize>,
    prefix: Option<String>,
    suffix: Option<String>,
    size: Size,
    width: f32,
    id: Option<Id>,
    label: Option<String>,
    enabled: bool,
    invalid: bool,
    filled: bool,
}

impl<'a> DragValue<'a> {
    pub fn new(value: &'a mut f64) -> Self {
        Self {
            value,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            step: 1.0,
            speed: None,
            decimals: None,
            prefix: None,
            suffix: None,
            size: Size::Md,
            width: 96.0,
            id: None,
            label: None,
            enabled: true,
            invalid: false,
            filled: true,
        }
    }
    /// 최솟값 ~ 최댓값 (끌기 · 입력 · 키보드 모두 이 안으로 자른다)
    pub fn range(mut self, r: std::ops::RangeInclusive<f64>) -> Self { self.min = *r.start(); self.max = *r.end(); self }
    /// 한 칸 (기본 1) — 값은 이 단위로 반올림
    pub fn step(mut self, s: f64) -> Self { if s > 0.0 { self.step = s; } self }
    /// 1px 끌 때 바뀌는 양 (기본 step / 4 = 4px당 한 칸)
    pub fn speed(mut self, units_per_px: f64) -> Self { self.speed = Some(units_per_px); self }
    /// 소수 자리 (기본: step에서 추론)
    pub fn decimals(mut self, n: usize) -> Self { self.decimals = Some(n); self }
    /// 값 앞 글자 (예: "X")
    pub fn prefix(mut self, p: impl Into<String>) -> Self { self.prefix = Some(p.into()); self }
    /// 값 뒤 단위 (예: "°", "px")
    pub fn suffix(mut self, s: impl Into<String>) -> Self { self.suffix = Some(s.into()); self }
    /// sm 28 · md 32 (lg는 md로)
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    /// 폭 (기본 96)
    pub fn width(mut self, w: f32) -> Self { self.width = w; self }
    /// 편집칸 Id — `ui.memory_mut(|m| m.request_focus(id))`로 바깥에서 바로 편집 모드로 들어갈 수 있다
    pub fn id(mut self, id: Id) -> Self { self.id = Some(id); self }
    /// 화면 낭독기 이름 (기본: prefix)
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 오류 테두리 ([`crate::Field::error`] 안에서는 자동)
    pub fn invalid(mut self, on: bool) -> Self { self.invalid = on; self }
    /// 바탕 채우기 (기본 true). false면 어느 상태든(끌기 · 편집 포함) 바탕 없이 테두리만
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

/// step에서 소수 자리 추론 (0.25 → 2, 0.1 → 1, 5 → 0)
fn step_decimals(step: f64) -> usize {
    let mut d = 0;
    let mut s = step.abs();
    while d < 6 && (s - s.round()).abs() > 1e-9 {
        s *= 10.0;
        d += 1;
    }
    d
}

fn fmt_value(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') { s[1..].to_string() } else { s }
}

fn snap(v: f64, step: f64) -> f64 {
    if step > 0.0 { (v / step).round() * step } else { v }
}

#[derive(Clone, Copy, Default)]
struct DragState {
    /// 끄는 중 누적 값 (반올림 전)
    acc: f64,
}

impl Widget for DragValue<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let h = if self.size == Size::Sm { fd::SIZE_CONTROL_SM } else { fd::SIZE_CONTROL_MD };
        let enabled = self.enabled && ui.is_enabled();
        let invalid = self.invalid || crate::field::field_invalid(ui);
        let (rect, mut resp) = ui.allocate_exact_size(vec2(self.width, h), if enabled { Sense::click_and_drag() } else { Sense::hover() });
        let edit_id = self.id.unwrap_or_else(|| resp.id.with("edit"));
        let buf_id = edit_id.with("ult-drag-buf");
        let drag_id = resp.id.with("ult-drag");
        let decimals = self.decimals.unwrap_or_else(|| step_decimals(self.step));
        let clamp = |v: f64| v.clamp(self.min, self.max);
        let before = *self.value;
        let mut v = clamp(*self.value);
        let editing = enabled && ui.memory(|m| m.has_focus(edit_id));
        let big = |i: &egui::InputState| if i.modifiers.shift { 10.0 } else if i.modifiers.alt { 0.1 } else { 1.0 };

        // ── 키보드: ↑ ↓ (편집 중이든 아니든), 편집 중이 아닐 때 Enter = 편집 시작
        if enabled && (editing || resp.has_focus()) {
            let delta = ui.input_mut(|i| {
                let m = big(i);
                let up = i.consume_key(Modifiers::NONE, Key::ArrowUp) || i.consume_key(Modifiers::SHIFT, Key::ArrowUp);
                let down = i.consume_key(Modifiers::NONE, Key::ArrowDown) || i.consume_key(Modifiers::SHIFT, Key::ArrowDown);
                if up { self.step * m } else if down { -self.step * m } else { 0.0 }
            });
            if delta != 0.0 {
                v = clamp(snap(v + delta, self.step * if delta.abs() < self.step { 0.1 } else { 1.0 }));
                if editing { ui.data_mut(|d| d.insert_temp(buf_id, fmt_value(v, decimals))); }
            }
            if !editing && resp.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                ui.memory_mut(|m| m.request_focus(edit_id));
            }
        }

        // ── 끌기
        let dragging = enabled && !editing && resp.dragged();
        if enabled && !editing {
            if resp.drag_started() {
                ui.data_mut(|d| d.insert_temp(drag_id, DragState { acc: v }));
            }
            if resp.dragged() {
                let dx = resp.drag_delta().x as f64;
                if dx != 0.0 {
                    let (mult, fine) = ui.input(|i| (big(i), i.modifiers.alt));
                    let speed = self.speed.unwrap_or(self.step / 4.0);
                    let mut st: DragState = ui.data(|d| d.get_temp(drag_id)).unwrap_or(DragState { acc: v });
                    st.acc = (st.acc + dx * speed * mult).clamp(self.min, self.max);
                    v = clamp(snap(st.acc, if fine { self.step / 10.0 } else { self.step }));
                    ui.data_mut(|d| d.insert_temp(drag_id, st));
                }
            }
            if resp.drag_stopped() {
                ui.data_mut(|d| d.remove::<DragState>(drag_id));
            }
            // 클릭 = 편집 시작 (egui는 조금이라도 끌었으면 click이 아니다)
            if resp.clicked() {
                ui.memory_mut(|m| m.request_focus(edit_id));
            }
        }

        // ── 칠하기
        let hovered = enabled && resp.hovered();
        let focused = editing || dragging || (resp.has_focus() && enabled);
        paint_field(ui, rect, FieldLook { hovered: hovered && !focused, focused, invalid, enabled, filled: self.filled });
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        let mut x = rect.left() + 1.0 + 10.0;
        let cy = rect.center().y;
        if let Some(p) = &self.prefix {
            let g = ui.painter().text(pos2(x, cy), Align2::LEFT_CENTER, p, font(ty::C1), fade(col(c.text_tertiary), a));
            x = g.right() + 6.0;
        }
        let inner = Rect::from_min_max(pos2(x, rect.top() + 1.0), pos2(rect.right() - 11.0, rect.bottom() - 1.0));

        // 편집칸은 포커스를 받은 다음 프레임부터 그린다 (누른 프레임에 만들면 그 누름을 '바깥 클릭'으로 보고 포커스를 놓는다)
        if editing {
            // 편집: TextEdit (처음 들어오면 값으로 채우고 전체 선택)
            let fresh = ui.data(|d| d.get_temp::<String>(buf_id)).is_none();
            let mut buf: String = ui.data(|d| d.get_temp(buf_id)).unwrap_or_else(|| fmt_value(v, decimals));
            let esc = ui.input(|i| i.key_pressed(Key::Escape));
            let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
            let mut out = TextEdit::singleline(&mut buf)
                .id(edit_id)
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .font(font(ty::B3))
                .text_color(col(c.text_primary))
                .desired_width(inner.width())
                .align(Align2::LEFT_CENTER)
                .show(&mut child);
            if fresh {
                let n = buf.chars().count();
                out.state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(n))));
                out.state.store(ui.ctx(), edit_id);
            }
            let te = out.response;
            if te.lost_focus() || !te.has_focus() {
                if !esc {
                    if let Ok(n) = buf.trim().replace(',', ".").parse::<f64>() {
                        if n.is_finite() { v = clamp(n); }
                    }
                }
                ui.data_mut(|d| d.remove::<String>(buf_id));
            } else {
                ui.data_mut(|d| d.insert_temp(buf_id, buf));
            }
            if te.hovered() { ui.ctx().set_cursor_icon(CursorIcon::Text); }
        } else {
            let text = fmt_value(v, decimals);
            let g = ui.painter().text(pos2(x, cy), Align2::LEFT_CENTER, &text, font(ty::B3), fade(col(c.text_primary), a));
            if let Some(s) = &self.suffix {
                ui.painter().text(pos2(g.right() + 1.0, cy), Align2::LEFT_CENTER, s, font(ty::B3), fade(col(c.text_tertiary), a));
            }
            if enabled && (hovered || dragging) { ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal); }
        }

        if v != before {
            *self.value = v;
            resp.mark_changed();
        }
        let label = self.label.clone().or_else(|| self.prefix.clone()).unwrap_or_default();
        let text_value = format!("{}{}", fmt_value(v, decimals), self.suffix.clone().unwrap_or_default());
        resp.widget_info(|| {
            let mut w = WidgetInfo::labeled(Role::SpinButton, enabled, &label);
            w.value = Some(v);
            w.current_text_value = Some(text_value.clone());
            w
        });
        resp
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helpers() {
        assert_eq!(step_decimals(1.0), 0);
        assert_eq!(step_decimals(0.1), 1);
        assert_eq!(step_decimals(0.25), 2);
        assert_eq!(fmt_value(-0.0, 1), "0.0");
        assert_eq!(snap(7.3, 0.5), 7.5);
    }
}
