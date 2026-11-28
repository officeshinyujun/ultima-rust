//! Badge · Tag · Chip (Figma: Badge & Tag)
use egui::{pos2, vec2, Align2, Color32, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty, Semantic};

use crate::button::{hover_fill, paint_focus_ring};
use crate::text::galley;
use crate::theme::{col, colors, icon_font, radius};
use crate::util::fade;

/// 배지 색 (Figma: Badge · Variant)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    #[default]
    Neutral,
    Brand,
    Danger,
}

/// 숫자 · 짧은 상태 (Figma: Badge) — 높이 24, 최소 폭 24, radius/sm, C2
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Badge {
    text: String,
    variant: BadgeVariant,
}

impl Badge {
    pub fn new(text: impl ToString) -> Self { Self { text: text.to_string(), variant: BadgeVariant::Neutral } }
    pub fn variant(mut self, v: BadgeVariant) -> Self { self.variant = v; self }
    pub fn brand(self) -> Self { self.variant(BadgeVariant::Brand) }
    pub fn danger(self) -> Self { self.variant(BadgeVariant::Danger) }
}

impl Widget for Badge {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let g = galley(ui, &self.text, ty::C2);
        let h = fd::SIZE_CONTROL_XS;
        let w = (g.size().x + 12.0).max(h);
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let (bg, fg) = match self.variant {
            BadgeVariant::Neutral => (c.bg_surface_3, c.text_primary),
            BadgeVariant::Brand => (c.brand_bg, c.brand_fg),
            BadgeVariant::Danger => (c.feedback_danger_bg, c.feedback_danger),
        };
        ui.painter().rect_filled(rect, radius(fd::RADIUS_SM), col(bg));
        ui.painter().galley(rect.center() - g.size() / 2.0, g, col(fg));
        resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &self.text));
        resp
    }
}

/// 태그 색 (Figma: Tag · Color)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TagColor {
    #[default]
    Neutral,
    Brand,
    Success,
    Warning,
    Danger,
    Info,
}

impl TagColor {
    /// (배경, 글자)
    pub fn colors(self, c: &Semantic) -> (Color32, Color32) {
        let (b, f) = match self {
            TagColor::Neutral => (c.bg_surface_3, c.text_secondary),
            TagColor::Brand => (c.brand_bg, c.brand_fg),
            TagColor::Success => (c.feedback_success_bg, c.feedback_success),
            TagColor::Warning => (c.feedback_warning_bg, c.feedback_warning),
            TagColor::Danger => (c.feedback_danger_bg, c.feedback_danger),
            TagColor::Info => (c.feedback_info_bg, c.feedback_info),
        };
        (col(b), col(f))
    }
}

/// [`Tag::show`] 결과
pub struct TagResponse {
    pub response: Response,
    /// × 를 눌렀는지
    pub removed: bool,
}

/// 분류 라벨 (Figma: Tag) — 높이 24, 패딩 0 8, 점 6, 지우기 × 12
#[must_use = "show(ui)로 그려야 해요"]
pub struct Tag {
    text: String,
    color: TagColor,
    dot: bool,
    removable: bool,
    remove_label: Option<String>,
}

impl Tag {
    pub fn new(text: impl Into<String>) -> Self { Self { text: text.into(), color: TagColor::Neutral, dot: true, removable: false, remove_label: None } }
    /// × 버튼 화면 낭독기 이름 (기본: [`Strings::remove_item`](crate::Strings::remove_item))
    pub fn remove_label(mut self, l: impl Into<String>) -> Self { self.remove_label = Some(l.into()); self }
    pub fn color(mut self, c: TagColor) -> Self { self.color = c; self }
    /// 앞 점 (기본 켬)
    pub fn dot(mut self, on: bool) -> Self { self.dot = on; self }
    /// 뒤 × 버튼
    pub fn removable(mut self, on: bool) -> Self { self.removable = on; self }

    pub fn show(self, ui: &mut Ui) -> TagResponse {
        let c = colors(ui.ctx());
        let (bg, fg) = self.color.colors(c);
        let g = galley(ui, &self.text, ty::C2);
        let mut w = 16.0 + g.size().x;
        if self.dot { w += 6.0 + 4.0; }
        if self.removable { w += 12.0 + 4.0 - 2.0; }
        let (rect, response) = ui.allocate_exact_size(vec2(w, fd::SIZE_CONTROL_XS), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &self.text));
        let p = ui.painter().clone();
        p.rect_filled(rect, radius(fd::RADIUS_SM), bg);
        let mut x = rect.left() + 8.0;
        let cy = rect.center().y;
        if self.dot {
            p.circle_filled(pos2(x + 3.0, cy), 3.0, fg);
            x += 10.0;
        }
        p.galley(pos2(x, cy - g.size().y / 2.0), g.clone(), fg);
        x += g.size().x + 4.0;
        let mut removed = false;
        if self.removable {
            let xr = Rect::from_center_size(pos2(x + 6.0, cy), vec2(12.0, 12.0));
            let id = response.id.with("remove");
            let r = ui.interact(xr.expand(2.0), id, Sense::click());
            let label = self.remove_label.clone().unwrap_or_else(|| (crate::strings(ui.ctx()).remove_item)(&self.text));
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
            let a = if r.hovered() { 1.0 } else { 0.8 };
            p.text(xr.center(), Align2::CENTER_CENTER, crate::icons::X, icon_font(12.0), fade(fg, a));
            if r.has_focus() { paint_focus_ring(ui, xr, radius(fd::RADIUS_XS)); }
            removed = r.clicked();
            r.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        TagResponse { response, removed }
    }
}

/// 필터 칩 (Figma: Chip) — 높이 28, 패딩 0 12, 모서리 radius/sm(6), 선택 시 중립 채움(state/selected)
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Chip {
    text: String,
    selected: bool,
    icon: Option<char>,
    enabled: bool,
}

impl Chip {
    pub fn new(text: impl Into<String>, selected: bool) -> Self { Self { text: text.into(), selected, icon: None, enabled: true } }
    /// 앞 아이콘 (12)
    pub fn icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
}

impl Widget for Chip {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let g = galley(ui, &self.text, ty::B4);
        let mut w = 24.0 + g.size().x;
        if self.icon.is_some() { w += 12.0 + 6.0; }
        let enabled = self.enabled && ui.is_enabled();
        let h = fd::SIZE_CONTROL_SM;
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| WidgetInfo::selected(Role::Button, enabled, self.selected, &self.text));
        let hovered = enabled && resp.hovered();
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        let rr = radius(fd::RADIUS_SM);
        let (bg, border, fg) = if self.selected {
            // 중립 채움 — brand 주황은 강조에만 (경고 · 위험 색과 헷갈리지 않게)
            (col(if hovered { c.state_pressed } else { c.state_selected }), Color32::TRANSPARENT, col(c.text_primary))
        } else {
            (if hovered { hover_fill(ui) } else { Color32::TRANSPARENT }, col(c.border_default), col(c.text_secondary))
        };
        let p = ui.painter();
        p.rect(rect, rr, fade(bg, a), Stroke::new(1.0, fade(border, a)), StrokeKind::Inside);
        let mut x = rect.left() + 12.0;
        if let Some(ic) = self.icon {
            p.text(pos2(x + 6.0, rect.center().y), Align2::CENTER_CENTER, ic, icon_font(12.0), fade(fg, a));
            x += 18.0;
        }
        p.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, fade(fg, a));
        if resp.has_focus() { paint_focus_ring(ui, rect, rr); }
        if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }
}
