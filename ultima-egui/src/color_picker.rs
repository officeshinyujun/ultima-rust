//! 색상 선택 (Figma: Color Picker).
//!
//! 트리거(기본): Select처럼 생긴 칸 (sm 28 / md 32, radius/md, border/default, bg/field) — 16×16 견본(radius/xs, 안쪽 1px border/subtle)
//! 과 HEX 대문자(mono). `swatch_only()`는 정사각 버튼에 견본만.
//! 패널 (popover 틀, 폭 240, 패딩 12, 사이 12): 채도/명도 영역 216×144 (radius/sm), 색조 막대 12 (radius full),
//! (alpha면) 투명도 막대, HEX 입력과 (alpha면) % 입력 56, (swatches면) 8칸 격자 20×20 사이 8.
//! 값은 sRGB HSV로 다룬다 (웹과 같은 HEX). 회색에서도 색조를 잃지 않게 HSV를 따로 기억한다.
use egui::{
    pos2, vec2, Align, Align2, Color32, ColorImage, CornerRadius, FontFamily, FontId, Frame, Id, Key, Layout, Margin, Modifiers, Popup,
    PopupCloseBehavior, Rect, RectAlign, Response, Role, Sense, Stroke, StrokeKind, TextEdit, TextureOptions, Ui, UiBuilder, Widget,
    WidgetInfo,
};
use ultima_tokens::{foundation as fd, shadow as sh, typography as ty};

use crate::button::{paint_focus_ring, Size};
use crate::overlay::popup_frame;
use crate::pickers::{paint_field, FieldLook};
use crate::theme::{col, colors, paint_shadow, radius};
use crate::util::fade;

const PANEL_W: f32 = 216.0;
const SV_H: f32 = 144.0;
const BAR_H: f32 = 12.0;
const THUMB: f32 = 14.0;

/// sRGB HSV (0..1, 색조는 0..360)
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hsv {
    h: f32,
    s: f32,
    v: f32,
    a: f32,
}

fn to_hsv(c: Color32) -> Hsv {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    Hsv { h, s: if max == 0.0 { 0.0 } else { d / max }, v: max, a: a as f32 / 255.0 }
}

fn hsv_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    let f = |u: f32| ((u + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    [f(r), f(g), f(b)]
}

fn from_hsv(h: Hsv) -> Color32 {
    let [r, g, b] = hsv_rgb(h.h, h.s, h.v);
    Color32::from_rgba_unmultiplied(r, g, b, (h.a * 255.0).round() as u8)
}

/// "#RRGGBB" (alpha면 "#RRGGBBAA")
pub fn color_hex(c: Color32, alpha: bool) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if alpha { format!("#{r:02X}{g:02X}{b:02X}{a:02X}") } else { format!("#{r:02X}{g:02X}{b:02X}") }
}

/// "#RGB" · "#RRGGBB" · "#RRGGBBAA" (#은 없어도 됨) → 색
pub fn parse_hex(s: &str) -> Option<Color32> {
    let t = s.trim().trim_start_matches('#');
    let hx = |i: usize, n: usize| u8::from_str_radix(&t[i..i + n], 16).ok();
    match t.len() {
        3 => {
            let d = |i| hx(i, 1).map(|v| v * 17);
            Some(Color32::from_rgb(d(0)?, d(1)?, d(2)?))
        }
        6 => Some(Color32::from_rgb(hx(0, 2)?, hx(2, 2)?, hx(4, 2)?)),
        8 => Some(Color32::from_rgba_unmultiplied(hx(0, 2)?, hx(2, 2)?, hx(4, 2)?, hx(6, 2)?)),
        _ => None,
    }
}

fn mono(size: f32) -> FontId { FontId::new(size, FontFamily::Monospace) }

/// 체커보드 (투명도 바탕): 4px 칸, surface-1 / surface-3
fn checker(c: &ultima_tokens::Semantic, x: usize, y: usize) -> Color32 {
    if (x / 4 + y / 4).is_multiple_of(2) { col(c.bg_surface_1) } else { col(c.bg_surface_3) }
}

/// 둥근 사각형에 만든 그림을 채운다 (그라데이션 · 체커보드)
fn paint_image(ui: &Ui, rect: Rect, r: CornerRadius, id: Id, size: [usize; 2], f: impl Fn(usize, usize) -> Color32) {
    let mut px = Vec::with_capacity(size[0] * size[1]);
    for y in 0..size[1] {
        for x in 0..size[0] {
            px.push(f(x, y));
        }
    }
    let tex = ui.ctx().load_texture_cached("ult-color", id, ColorImage::new(size, px), TextureOptions::LINEAR);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    ui.painter().add(egui::epaint::RectShape::filled(rect, r, Color32::WHITE).with_texture(tex.id(), uv));
}

/// 손잡이: 14px 원, 2px 흰 테두리 + Shadow/200, 안은 지금 색
fn paint_thumb(ui: &Ui, center: egui::Pos2, fill: Color32, focused: bool) {
    let r = Rect::from_center_size(center, vec2(THUMB, THUMB));
    paint_shadow(ui.painter(), r, CornerRadius::same(7), sh::S200);
    ui.painter().circle(center, THUMB / 2.0 - 1.0, fill, Stroke::new(2.0, Color32::WHITE));
    if focused {
        let c = colors(ui.ctx());
        ui.painter().circle_stroke(center, THUMB / 2.0 + 2.0, Stroke::new(fd::BORDER_WIDTH_STRONG, col(c.border_focus)));
    }
}

/// 색상 고르기.
///
/// ```ignore
/// ui.add(ColorPicker::new(&mut accent).swatches(&[Color32::RED, Color32::GREEN]));
/// ui.add(ColorPicker::new(&mut fill).alpha(true).swatch_only().label("채우기 색"));
/// ```
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct ColorPicker<'a> {
    color: &'a mut Color32,
    alpha: bool,
    swatches: Vec<Color32>,
    size: Size,
    swatch_only: bool,
    label: Option<String>,
    width: f32,
    enabled: bool,
    filled: bool,
}

impl<'a> ColorPicker<'a> {
    pub fn new(color: &'a mut Color32) -> Self {
        Self { color, alpha: false, swatches: vec![], size: Size::Md, swatch_only: false, label: None, width: 160.0, enabled: true, filled: true }
    }
    /// 투명도 막대 + % 입력, HEX는 #RRGGBBAA
    pub fn alpha(mut self, on: bool) -> Self { self.alpha = on; self }
    /// 미리 정한 색 (8칸 격자)
    pub fn swatches(mut self, s: &[Color32]) -> Self { self.swatches = s.to_vec(); self }
    /// sm 28 · md 32
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    /// 정사각 버튼에 견본만 (화면 낭독기 이름은 [`Self::label`])
    pub fn swatch_only(mut self) -> Self { self.swatch_only = true; self }
    /// 화면 낭독기 이름 (기본: [`Strings::pick_color`](crate::Strings::pick_color))
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    /// 칸 폭 (기본 160, swatch_only면 무시)
    pub fn width(mut self, w: f32) -> Self { self.width = w; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 트리거 바탕 채우기 (기본 true, 칸 · 견본 버튼 둘 다). false면 어느 상태든 바탕 없이 테두리만
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

/// 견본 (radius/xs, 안쪽 1px border/subtle, 투명하면 체커보드)
fn paint_swatch(ui: &Ui, r: Rect, color: Color32, id: Id, a: f32) {
    let c = colors(ui.ctx());
    let rr = radius(fd::RADIUS_XS);
    if color.a() < 255 {
        paint_image(ui, r, rr, id.with("chk"), [r.width() as usize, r.height() as usize], |x, y| checker(c, x, y));
    }
    ui.painter().rect(r, rr, fade(color, a), Stroke::new(1.0, fade(col(c.border_subtle), a)), StrokeKind::Inside);
}

#[derive(Clone, Copy)]
struct PickState {
    hsv: Hsv,
    last: Color32,
}

impl Widget for ColorPicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let ctx = ui.ctx().clone();
        let c = colors(&ctx);
        let strs = crate::strings(&ctx);
        let enabled = self.enabled && ui.is_enabled();
        let h = if self.size == Size::Sm { fd::SIZE_CONTROL_SM } else { fd::SIZE_CONTROL_MD };
        let size = if self.swatch_only { vec2(h, h) } else { vec2(self.width, h) };
        let (rect, mut resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
        let id = resp.id;
        let popup_id = Popup::default_response_id(&resp);
        let open = Popup::is_id_open(&ctx, popup_id);
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        let hovered = enabled && resp.hovered();
        let label = self.label.clone().unwrap_or_else(|| strs.pick_color.clone());

        // ── 트리거
        let sw = Rect::from_center_size(pos2(if self.swatch_only { rect.center().x } else { rect.left() + h / 2.0 }, rect.center().y), vec2(16.0, 16.0));
        if self.swatch_only {
            let bg = if !self.filled { Color32::TRANSPARENT } else if open || hovered { col(c.bg_surface_3) } else { col(c.bg_surface_2) };
            ui.painter().rect(rect, radius(fd::RADIUS_MD), fade(bg, a), Stroke::new(1.0, fade(col(c.border_default), a)), StrokeKind::Inside);
            if resp.has_focus() { paint_focus_ring(ui, rect, radius(fd::RADIUS_MD)); }
        } else {
            paint_field(ui, rect, FieldLook { hovered: hovered && !open, focused: open || resp.has_focus(), invalid: false, enabled, filled: self.filled });
        }
        paint_swatch(ui, sw, *self.color, id, a);
        if !self.swatch_only {
            let hex = color_hex(*self.color, self.alpha);
            let tr = Rect::from_min_max(pos2(sw.right() + 8.0, rect.top()), pos2(rect.right() - 10.0, rect.bottom()));
            ui.painter().with_clip_rect(tr).text(pos2(tr.left(), rect.center().y), Align2::LEFT_CENTER, hex, mono(ty::B3.size - 1.0), fade(col(c.text_primary), a));
        }

        // ── 패널
        let mut st: PickState = ctx.data(|d| d.get_temp(id.with("hsv"))).unwrap_or(PickState { hsv: to_hsv(*self.color), last: *self.color });
        if st.last != *self.color {
            let mut n = to_hsv(*self.color);
            if n.s == 0.0 || n.v == 0.0 { n.h = st.hsv.h; }
            if n.v == 0.0 { n.s = st.hsv.s; }
            st.hsv = n;
        }
        let mut hsv = st.hsv;
        let start = hsv;
        let shown = *self.color;
        let current_of = move |h: Hsv| if h == start { shown } else { from_hsv(h) };
        let mut picked: Option<Color32> = None;
        let alpha = self.alpha;
        if enabled {
            let frame = popup_frame(&ctx).inner_margin(Margin::same(12));
            Popup::from_toggle_button_response(&resp)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .frame(frame)
                .gap(4.0)
                .align(RectAlign::BOTTOM_START)
                .width(PANEL_W)
                .show(|ui| {
                    ui.set_width(PANEL_W);
                    ui.spacing_mut().item_spacing = vec2(8.0, 12.0);
                    // 채도 · 명도
                    let (sv, sresp) = ui.allocate_exact_size(vec2(PANEL_W, SV_H), Sense::click_and_drag());
                    let hue = hsv.h;
                    let (iw, ih) = (PANEL_W as usize, SV_H as usize);
                    paint_image(ui, sv, radius(fd::RADIUS_SM), id.with("sv"), [iw, ih], |x, y| {
                        let [r, g, b] = hsv_rgb(hue, x as f32 / (iw - 1) as f32, 1.0 - y as f32 / (ih - 1) as f32);
                        Color32::from_rgb(r, g, b)
                    });
                    if let Some(p) = sresp.interact_pointer_pos().filter(|_| sresp.is_pointer_button_down_on() || sresp.dragged()) {
                        hsv.s = ((p.x - sv.left()) / sv.width()).clamp(0.0, 1.0);
                        hsv.v = 1.0 - ((p.y - sv.top()) / sv.height()).clamp(0.0, 1.0);
                        sresp.request_focus();
                    }
                    if sresp.has_focus() {
                        let (dx, dy) = arrows(ui);
                        hsv.s = (hsv.s + dx / 100.0).clamp(0.0, 1.0);
                        hsv.v = (hsv.v - dy / 100.0).clamp(0.0, 1.0);
                    }
                    let opaque = from_hsv(Hsv { a: 1.0, ..hsv });
                    paint_thumb(ui, pos2(sv.left() + hsv.s * sv.width(), sv.top() + (1.0 - hsv.v) * sv.height()), opaque, sresp.has_focus());
                    let svt = (strs.saturation_brightness_value)((hsv.s * 100.0).round() as u32, (hsv.v * 100.0).round() as u32);
                    sresp.widget_info(|| { let mut w = WidgetInfo::labeled(Role::Slider, true, &strs.saturation_brightness); w.current_text_value = Some(svt.clone()); w });

                    // 색조 막대
                    let (hb, hresp) = bar(ui, id.with("hue-bar"));
                    paint_image(ui, hb, CornerRadius::same(6), id.with("hue"), [360, 1], |x, _| {
                        let [r, g, b] = hsv_rgb(x as f32, 1.0, 1.0);
                        Color32::from_rgb(r, g, b)
                    });
                    if let Some(p) = hresp.interact_pointer_pos().filter(|_| hresp.is_pointer_button_down_on() || hresp.dragged()) {
                        hsv.h = ((p.x - hb.left()) / hb.width()).clamp(0.0, 1.0) * 360.0;
                        hresp.request_focus();
                    }
                    if hresp.has_focus() {
                        let (dx, dy) = arrows(ui);
                        hsv.h = (hsv.h + dx - dy).clamp(0.0, 360.0);
                    }
                    let [r, g, b] = hsv_rgb(hsv.h, 1.0, 1.0);
                    paint_thumb(ui, pos2(hb.left() + hsv.h / 360.0 * hb.width(), hb.center().y), Color32::from_rgb(r, g, b), hresp.has_focus());
                    let hv = hsv.h.round() as f64;
                    hresp.widget_info(|| { let mut w = WidgetInfo::labeled(Role::Slider, true, &strs.hue); w.value = Some(hv); w });

                    // 투명도 막대
                    if alpha {
                        let (ab, aresp) = bar(ui, id.with("alpha-bar"));
                        let base = from_hsv(Hsv { a: 1.0, ..hsv });
                        let n = ab.width() as usize;
                        paint_image(ui, ab, CornerRadius::same(6), id.with("alpha"), [n, BAR_H as usize], |x, y| {
                            let t = x as f32 / (n - 1) as f32;
                            let bg = checker(c, x, y);
                            let lerp = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
                            Color32::from_rgb(lerp(bg.r(), base.r()), lerp(bg.g(), base.g()), lerp(bg.b(), base.b()))
                        });
                        if let Some(p) = aresp.interact_pointer_pos().filter(|_| aresp.is_pointer_button_down_on() || aresp.dragged()) {
                            hsv.a = ((p.x - ab.left()) / ab.width()).clamp(0.0, 1.0);
                            aresp.request_focus();
                        }
                        if aresp.has_focus() {
                            let (dx, dy) = arrows(ui);
                            hsv.a = (hsv.a + (dx - dy) / 100.0).clamp(0.0, 1.0);
                        }
                        paint_thumb(ui, pos2(ab.left() + hsv.a * ab.width(), ab.center().y), from_hsv(hsv), aresp.has_focus());
                        let av = (hsv.a * 100.0).round() as f64;
                        aresp.widget_info(|| { let mut w = WidgetInfo::labeled(Role::Slider, true, &strs.alpha); w.value = Some(av); w });
                    }

                    // HEX (+ %)
                    ui.allocate_ui_with_layout(vec2(PANEL_W, fd::SIZE_CONTROL_SM), Layout::left_to_right(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let hex_w = if alpha { PANEL_W - 56.0 - 8.0 } else { PANEL_W };
                        if let Some(c2) = hex_field(ui, id.with("hex"), current_of(hsv), alpha, hex_w, &strs.hex) {
                            picked = Some(c2);
                        }
                        if alpha {
                            let mut pct = (hsv.a * 100.0).round() as f64;
                            if ui.add(crate::DragValue::new(&mut pct).range(0.0..=100.0).suffix("%").size(Size::Sm).width(56.0).label(strs.alpha.clone())).changed() {
                                hsv.a = (pct / 100.0) as f32;
                            }
                        }
                    });

                    // 견본 격자 (8칸, 20×20, 사이 8)
                    if !self.swatches.is_empty() {
                        let rows = self.swatches.len().div_ceil(8);
                        let (gr, _) = ui.allocate_exact_size(vec2(PANEL_W, rows as f32 * 28.0 - 8.0), Sense::hover());
                        let current = current_of(hsv);
                        for (i, s) in self.swatches.iter().enumerate() {
                            let r = Rect::from_min_size(pos2(gr.left() + (i % 8) as f32 * 28.0, gr.top() + (i / 8) as f32 * 28.0), vec2(20.0, 20.0));
                            let sr = ui.interact(r, id.with(("sw", i)), Sense::click());
                            paint_swatch(ui, r, *s, id.with(("swc", i)), 1.0);
                            if *s == current {
                                ui.painter().rect_stroke(r.expand(2.5), radius(fd::RADIUS_XS + 2.5), Stroke::new(1.0, col(c.text_primary)), StrokeKind::Middle);
                            } else if sr.hovered() {
                                ui.painter().rect_stroke(r.expand(2.5), radius(fd::RADIUS_XS + 2.5), Stroke::new(1.0, col(c.border_strong)), StrokeKind::Middle);
                            }
                            if sr.has_focus() { paint_focus_ring(ui, r, radius(fd::RADIUS_XS)); }
                            let hx = color_hex(*s, alpha);
                            sr.widget_info(|| WidgetInfo::selected(Role::Button, true, *s == current, &hx));
                            if sr.clicked() { picked = Some(*s); }
                            sr.on_hover_cursor(egui::CursorIcon::PointingHand);
                        }
                    }
                });
        }
        if let Some(p) = picked {
            let mut n = to_hsv(p);
            if n.s == 0.0 || n.v == 0.0 { n.h = hsv.h; }
            if !alpha { n.a = 1.0; }
            hsv = n;
        }
        // 사용자가 바꾼 때만 색을 다시 만든다 (HSV 왕복으로 HEX가 1씩 흔들리지 않게)
        let mut new_color = if let Some(p) = picked { p } else if hsv != start { from_hsv(hsv) } else { *self.color };
        if !alpha { new_color = Color32::from_rgb(new_color.r(), new_color.g(), new_color.b()); }
        if new_color != *self.color {
            *self.color = new_color;
            resp.mark_changed();
        }
        ctx.data_mut(|d| d.insert_temp(id.with("hsv"), PickState { hsv, last: *self.color }));
        let hex = color_hex(*self.color, alpha);
        resp.widget_info(|| { let mut w = WidgetInfo::labeled(Role::ColorWell, enabled, &label); w.current_text_value = Some(hex.clone()); w });
        if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }
}

/// 막대 하나 (216×12, 손잡이 잡기 좋게 위아래 4 더 받는다)
fn bar(ui: &mut Ui, id: Id) -> (Rect, Response) {
    let (r, _) = ui.allocate_exact_size(vec2(PANEL_W, BAR_H), Sense::hover());
    let resp = ui.interact(r.expand2(vec2(0.0, 4.0)), id, Sense::click_and_drag());
    (r, resp)
}

/// ← → ↑ ↓ (Shift ×10) → (dx, dy)
fn arrows(ui: &Ui) -> (f32, f32) {
    ui.input_mut(|i| {
        let m = if i.modifiers.shift { 10.0 } else { 1.0 };
        let mut d = (0.0, 0.0);
        for (k, v) in [(Key::ArrowLeft, (-m, 0.0)), (Key::ArrowRight, (m, 0.0)), (Key::ArrowUp, (0.0, -m)), (Key::ArrowDown, (0.0, m))] {
            if i.consume_key(Modifiers::NONE, k) || i.consume_key(Modifiers::SHIFT, k) { d = (d.0 + v.0, d.1 + v.1); }
        }
        d
    })
}

/// HEX 입력 (sm 28, mono). Enter · 바깥 클릭 = 확정, 잘못되면 되돌림. 확정한 색을 돌려준다
fn hex_field(ui: &mut Ui, id: Id, current: Color32, alpha: bool, w: f32, name: &str) -> Option<Color32> {
    let c = colors(ui.ctx());
    let h = fd::SIZE_CONTROL_SM;
    let (rect, outer) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let te_id = id.with("te");
    let buf_id = id.with("buf");
    let focused = ui.memory(|m| m.has_focus(te_id));
    let mut buf: String = if focused { ui.data(|d| d.get_temp(buf_id)).unwrap_or_else(|| color_hex(current, alpha)) } else { color_hex(current, alpha) };
    let bg_idx = ui.painter().add(egui::Shape::Noop);
    let inner = Rect::from_min_max(pos2(rect.left() + 11.0, rect.top() + 1.0), pos2(rect.right() - 11.0, rect.bottom() - 1.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
    let te = child.add(
        TextEdit::singleline(&mut buf)
            .id(te_id)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .font(mono(ty::B3.size - 1.0))
            .text_color(col(c.text_primary))
            .desired_width(inner.width())
            .char_limit(9)
            .align(Align2::LEFT_CENTER),
    );
    crate::input_group::name_node(&te, name);
    if outer.clicked() { te.request_focus(); }
    let hovered = outer.hovered() || te.hovered();
    let mut look = FieldLook { hovered: hovered && !te.has_focus(), focused: te.has_focus(), invalid: false, enabled: true, filled: true };
    let mut out = None;
    if te.lost_focus() {
        let esc = ui.input(|i| i.key_pressed(Key::Escape));
        if !esc { out = parse_hex(&buf); }
        ui.data_mut(|d| d.remove::<String>(buf_id));
    } else if te.has_focus() {
        look.invalid = parse_hex(&buf).is_none();
        ui.data_mut(|d| d.insert_temp(buf_id, buf));
    }
    // 바탕 · 테두리는 글자 아래에
    let (bg, border) = {
        let border = if look.invalid { c.feedback_danger } else if look.focused { c.border_focus } else if look.hovered { c.border_hover } else { c.border_default };
        let bg = if look.hovered { crate::button::hover_fill(ui) } else { col(c.bg_field) };
        (bg, col(border))
    };
    ui.painter().set(bg_idx, egui::epaint::RectShape::new(rect, radius(fd::RADIUS_MD), bg, Stroke::new(1.0, border), StrokeKind::Inside));
    if hovered { ui.ctx().set_cursor_icon(egui::CursorIcon::Text); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hex_and_hsv() {
        assert_eq!(parse_hex("#ca5f28"), Some(Color32::from_rgb(0xca, 0x5f, 0x28)));
        assert_eq!(parse_hex("fff"), Some(Color32::WHITE));
        assert_eq!(parse_hex("#12"), None);
        let c = Color32::from_rgb(0xca, 0x5f, 0x28);
        assert_eq!(color_hex(c, false), "#CA5F28");
        assert_eq!(from_hsv(to_hsv(c)), c);
        let g = to_hsv(Color32::from_rgb(128, 128, 128));
        assert_eq!(g.s, 0.0);
    }
}
