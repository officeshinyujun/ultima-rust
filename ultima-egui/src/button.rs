//! Button · IconButton (Figma: Button · Icon Button)
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, Role,
};
use ultima_tokens::{foundation as fd, typography as ty, Semantic};

use crate::theme::{col, colors, font, icon_font, radius};
use crate::util::{fade, paint_spinner};

/// Figma: Variant
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Variant {
    #[default]
    Primary,
    Secondary,
    /// 테두리 없이 채우기만 (기본 bg/surface-3, `.background(c)`로 색)
    Soft,
    Ghost,
    Danger,
}

/// Figma: Size — sm 28 · md 32 · lg 40
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Size {
    Sm,
    #[default]
    Md,
    Lg,
}

impl Size {
    pub fn height(self) -> f32 {
        match self {
            Size::Sm => fd::SIZE_CONTROL_SM,
            Size::Md => fd::SIZE_CONTROL_MD,
            Size::Lg => fd::SIZE_CONTROL_LG,
        }
    }
}

/// hover 색: 떠 있는 면(팝업 · 메뉴 · 창 · 모달) 안에서는 hover-raised (다크에서 surface-2와 같은 색이 되지 않게)
pub fn hover_fill(ui: &Ui) -> Color32 {
    let c = colors(ui.ctx());
    if ui.layer_id().order == egui::Order::Background { col(c.state_hover) } else { col(c.state_hover_raised) }
}

/// 키보드 포커스 링 (2px border/focus, 바깥 2px)
pub fn paint_focus_ring(ui: &Ui, rect: egui::Rect, r: CornerRadius) {
    let c = colors(ui.ctx());
    let off = fd::STATE_FOCUS_OFFSET + fd::BORDER_WIDTH_STRONG / 2.0;
    let rr = CornerRadius::from(r.nw as f32 + off);
    ui.painter().rect_stroke(rect.expand(off), rr, Stroke::new(fd::BORDER_WIDTH_STRONG, col(c.border_focus)), StrokeKind::Middle);
}

const SOFT_HOVER_MIX: f32 = 0.06;
const SOFT_PRESSED_MIX: f32 = 0.12;

pub(crate) struct Paint {
    pub bg: Color32,
    pub border: Color32,
    pub fg: Color32,
}

pub(crate) fn button_paint(ui: &Ui, c: &Semantic, v: Variant, background: Option<Color32>, hovered: bool, pressed: bool) -> Paint {
    let (bg, hov, prs, fg, border) = match v {
        Variant::Primary => (c.action_primary, c.action_primary_hover, c.action_primary_pressed, c.text_on_action, None),
        // 기본 배경 없음(테두리만) — background(…)는 쉬는 상태에만, hover/pressed는 state 색
        Variant::Secondary => {
            let bg = if pressed { col(c.state_pressed) } else if hovered { hover_fill(ui) } else { background.unwrap_or(Color32::TRANSPARENT) };
            return Paint { bg, border: col(c.border_default), fg: col(c.text_primary) };
        }
        // 테두리 없음 — hover/pressed는 채우기 색에 text/primary 6% · 12% (웹 color-mix · Figma State 레이어)
        Variant::Soft => {
            let base = background.unwrap_or(col(c.bg_surface_3));
            let t = if pressed { SOFT_PRESSED_MIX } else if hovered { SOFT_HOVER_MIX } else { 0.0 };
            return Paint { bg: base.lerp_to_gamma(col(c.text_primary), t), border: Color32::TRANSPARENT, fg: col(c.text_primary) };
        }
        Variant::Danger => (c.action_danger, c.action_danger_hover, c.action_danger_pressed, c.text_on_danger, None),
        Variant::Ghost => {
            let bg = if pressed { col(c.state_pressed) } else if hovered { hover_fill(ui) } else { Color32::TRANSPARENT };
            return Paint { bg, border: Color32::TRANSPARENT, fg: col(c.text_primary) };
        }
    };
    let bg = if pressed { prs } else if hovered { hov } else { bg };
    Paint { bg: col(bg), border: border.map(col).unwrap_or(Color32::TRANSPARENT), fg: col(fg) }
}

/// 버튼 (Figma: Button). `ui.add(Button::new("저장"))`
///
/// ```ignore
/// ui.add(Button::new("업로드").variant(Variant::Secondary).leading_icon(icons::UPLOAD));
/// ```
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Button {
    text: String,
    variant: Variant,
    size: Size,
    leading: Option<char>,
    trailing: Option<char>,
    loading: bool,
    full_width: bool,
    enabled: bool,
    background: Option<Color32>,
}

impl Button {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), variant: Variant::Primary, size: Size::Md, leading: None, trailing: None, loading: false, full_width: false, enabled: true, background: None }
    }
    pub fn variant(mut self, v: Variant) -> Self { self.variant = v; self }
    pub fn primary(self) -> Self { self.variant(Variant::Primary) }
    pub fn secondary(self) -> Self { self.variant(Variant::Secondary) }
    pub fn soft(self) -> Self { self.variant(Variant::Soft) }
    pub fn ghost(self) -> Self { self.variant(Variant::Ghost) }
    pub fn danger(self) -> Self { self.variant(Variant::Danger) }
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    /// 라벨 앞 아이콘 (lucide char, 예: `icons::PLUS`)
    pub fn leading_icon(mut self, icon: char) -> Self { self.leading = Some(icon); self }
    /// 라벨 뒤 아이콘
    pub fn trailing_icon(mut self, icon: char) -> Self { self.trailing = Some(icon); self }
    /// 처리 중 — 앞 아이콘 자리에 스피너, 클릭 막음
    pub fn loading(mut self, on: bool) -> Self { self.loading = on; self }
    /// 부모 폭 채우기
    pub fn full_width(mut self, on: bool) -> Self { self.full_width = on; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 배경색. Secondary: 쉬는 상태 배경 (기본 없음, Figma: Background) · Soft: 채우기 색 (기본 bg/surface-3).
    /// 테마 색이면 `col(colors(ctx).bg_surface_2)`처럼
    pub fn background(mut self, c: Color32) -> Self { self.background = Some(c); self }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let (h, px, gap, tstyle) = match self.size {
            Size::Sm => (fd::SIZE_CONTROL_SM, 10.0, 4.0, ty::BUTTON_MEDIUM_SMALL),
            Size::Md => (fd::SIZE_CONTROL_MD, 12.0, 6.0, ty::BUTTON_MEDIUM_MEDIUM),
            Size::Lg => (fd::SIZE_CONTROL_LG, 16.0, 8.0, ty::BUTTON_MEDIUM_MEDIUM),
        };
        let icon_size = fd::SIZE_ICON_SM;
        let galley = ui.painter().layout_no_wrap(self.text.clone(), font(tstyle), Color32::PLACEHOLDER);
        let lead = self.loading || self.leading.is_some();
        let mut w = px * 2.0 + galley.size().x;
        if lead { w += icon_size + gap; }
        if self.trailing.is_some() { w += icon_size + gap; }
        if self.full_width { w = w.max(ui.available_width()); }

        let enabled = self.enabled && !self.loading && ui.is_enabled();
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), sense);
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &self.text));
        if !ui.is_rect_visible(rect) { return resp; }

        let pressed = enabled && resp.is_pointer_button_down_on();
        let p = button_paint(ui, c, self.variant, self.background, enabled && resp.hovered(), pressed);
        // 웹과 같이 로딩 중(disabled)에도 흐리게
        let alpha = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        let r = radius(fd::RADIUS_MD);
        let painter = ui.painter();
        painter.rect(rect, r, fade(p.bg, alpha), Stroke::new(fd::BORDER_WIDTH_DEFAULT, fade(p.border, alpha)), StrokeKind::Inside);

        let content_w = w - px * 2.0 - if self.full_width { w - (px * 2.0 + galley.size().x + if lead { icon_size + gap } else { 0.0 } + if self.trailing.is_some() { icon_size + gap } else { 0.0 }) } else { 0.0 };
        let mut x = rect.center().x - content_w / 2.0;
        let cy = rect.center().y;
        let fg = fade(p.fg, alpha);
        if self.loading {
            let t = ui.input(|i| i.time);
            paint_spinner(painter, pos2(x + icon_size / 2.0, cy), icon_size / 2.0 - 1.5, 1.5, fade(fg, 0.25), fg, t);
            ui.ctx().request_repaint();
            x += icon_size + gap;
        } else if let Some(ic) = self.leading {
            painter.text(pos2(x + icon_size / 2.0, cy), Align2::CENTER_CENTER, ic, icon_font(icon_size), fg);
            x += icon_size + gap;
        }
        painter.galley(pos2(x, cy - galley.size().y / 2.0), galley.clone(), fg);
        x += galley.size().x + gap;
        if let Some(ic) = self.trailing {
            painter.text(pos2(x + icon_size / 2.0, cy), Align2::CENTER_CENTER, ic, icon_font(icon_size), fg);
        }
        if resp.has_focus() && enabled { paint_focus_ring(ui, rect, r); }
        if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }
}

/// Figma: Icon Button · Variant
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IconVariant {
    #[default]
    Ghost,
    Secondary,
}

/// 아이콘만 있는 버튼 (Figma: Icon Button). `label`은 접근성 이름 + 툴팁
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct IconButton {
    icon: char,
    label: String,
    variant: IconVariant,
    size: Size,
    selected: bool,
    enabled: bool,
    background: Option<Color32>,
}

impl IconButton {
    pub fn new(icon: char, label: impl Into<String>) -> Self {
        Self { icon, label: label.into(), variant: IconVariant::Ghost, size: Size::Md, selected: false, enabled: true, background: None }
    }
    pub fn secondary(mut self) -> Self { self.variant = IconVariant::Secondary; self }
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    /// 선택 상태 (Figma: State=Selected)
    pub fn selected(mut self, on: bool) -> Self { self.selected = on; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// Secondary 배경색 (Figma: Background) — 기본은 배경 없이 테두리만
    pub fn background(mut self, c: Color32) -> Self { self.background = Some(c); self }
}

impl Widget for IconButton {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let s = self.size.height();
        let enabled = self.enabled && ui.is_enabled();
        let (rect, resp) = ui.allocate_exact_size(vec2(s, s), if enabled { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| WidgetInfo::selected(Role::Button, enabled, self.selected, &self.label));
        if !ui.is_rect_visible(rect) { return resp; }
        let hovered = enabled && resp.hovered();
        let pressed = enabled && resp.is_pointer_button_down_on();
        let r = radius(if self.size == Size::Lg { fd::RADIUS_LG } else { fd::RADIUS_MD });
        let (mut bg, border) = match self.variant {
            IconVariant::Ghost => (Color32::TRANSPARENT, Color32::TRANSPARENT),
            IconVariant::Secondary => (self.background.unwrap_or(Color32::TRANSPARENT), col(c.border_default)),
        };
        if hovered { bg = hover_fill(ui); }
        if pressed { bg = col(c.state_pressed); }
        if self.selected { bg = col(c.state_selected); }
        let fg = if hovered || self.selected { col(c.icon_primary) } else { col(c.icon_secondary) };
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        ui.painter().rect(rect, r, fade(bg, a), Stroke::new(1.0, fade(border, a)), StrokeKind::Inside);
        let isz = if self.size == Size::Lg { 18.0 } else { fd::SIZE_ICON_SM };
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, self.icon, icon_font(isz), fade(fg, a));
        if resp.has_focus() && enabled { paint_focus_ring(ui, rect, r); }
        let resp = if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
        crate::overlay::tooltip(&resp, self.label);
        resp
    }
}
