//! List (Figma: List Item) — 한 줄 40 · 두 줄 56, 패딩 0 12, 사이 12, radius/md
use egui::{pos2, vec2, Response, Role, Sense, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{galley, hline, paint_galley_left, paint_icon};
use crate::button::{hover_fill, paint_focus_ring};
use crate::theme::{col, colors, font, radius};
use crate::util::fade;

/// 목록 한 줄. `interactive(true)`면 누를 수 있다 (hover · 포커스).
#[derive(Clone, Debug, Default)]
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct ListItem {
    title: String,
    description: Option<String>,
    meta: Option<String>,
    leading: Option<char>,
    trailing: Option<char>,
    selected: bool,
    disabled: bool,
    interactive: bool,
}

impl ListItem {
    pub fn new(title: impl Into<String>) -> Self { Self { title: title.into(), ..Default::default() } }
    /// 두 번째 줄 (있으면 두 줄 56 · 제목 B4)
    pub fn description(mut self, d: impl Into<String>) -> Self { self.description = Some(d.into()); self }
    /// 오른쪽 보조 글자 (C1 text/tertiary)
    pub fn meta(mut self, m: impl Into<String>) -> Self { self.meta = Some(m.into()); self }
    pub fn leading_icon(mut self, icon: char) -> Self { self.leading = Some(icon); self }
    pub fn trailing_icon(mut self, icon: char) -> Self { self.trailing = Some(icon); self }
    pub fn selected(mut self, on: bool) -> Self { self.selected = on; self }
    pub fn disabled(mut self, on: bool) -> Self { self.disabled = on; self }
    pub fn interactive(mut self, on: bool) -> Self { self.interactive = on; self }
}

impl Widget for ListItem {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let two = self.description.is_some();
        let h = if two { 56.0 } else { 40.0 };
        let enabled = !self.disabled && ui.is_enabled();
        let sense = if self.interactive && enabled { Sense::click() } else { Sense::hover() };
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), sense);
        resp.widget_info(|| WidgetInfo::selected(if self.interactive { Role::Button } else { Role::ListItem }, enabled, self.selected, &self.title));
        if !ui.is_rect_visible(rect) { return resp; }
        let p = ui.painter();
        let rr = radius(fd::RADIUS_MD);
        let a = if enabled || !self.interactive { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        if self.selected { p.rect_filled(rect, rr, col(c.state_selected)); } else if self.interactive && enabled && resp.hovered() { p.rect_filled(rect, rr, hover_fill(ui)); }
        let cy = rect.center().y;
        let mut x = rect.left() + 12.0;
        if let Some(ic) = self.leading {
            paint_icon(p, pos2(x + 8.0, cy), ic, fd::SIZE_ICON_SM, fade(col(c.icon_secondary), a));
            x += 16.0 + 12.0;
        }
        let mut right = rect.right() - 12.0;
        if let Some(ic) = self.trailing {
            paint_icon(p, pos2(right - 8.0, cy), ic, fd::SIZE_ICON_SM, fade(col(c.icon_secondary), a));
            right -= 16.0 + 12.0;
        }
        if let Some(m) = &self.meta {
            let g = galley(ui, m, font(ty::C1));
            right -= g.size().x;
            p.galley(pos2(right, cy - g.size().y / 2.0), g, fade(col(c.text_tertiary), a));
            right -= 12.0;
        }
        let max_w = (right - x).max(0.0);
        if let Some(d) = &self.description {
            let tg = galley(ui, &self.title, font(ty::B4));
            let dg = galley(ui, d, font(ty::C1));
            let total = tg.size().y + dg.size().y;
            let top = cy - total / 2.0;
            paint_galley_left(p, x, top + tg.size().y / 2.0, tg.clone(), fade(col(c.text_primary), a), max_w);
            paint_galley_left(p, x, top + tg.size().y + dg.size().y / 2.0, dg, fade(col(c.text_secondary), a), max_w);
        } else {
            let tg = galley(ui, &self.title, font(ty::B3));
            paint_galley_left(p, x, cy, tg, fade(col(c.text_primary), a), max_w);
        }
        if resp.has_focus() { paint_focus_ring(ui, rect, rr); }
        if self.interactive && enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }
}

/// 목록 묶음. `divided(true)`면 항목 사이에 border/subtle 선 (간격 0), 아니면 간격 2.
#[derive(Default)]
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct List {
    divided: bool,
}

/// [`List::show`] 결과
pub struct ListResponse {
    pub response: Response,
    /// 이번 프레임에 눌린 항목
    pub clicked: Option<usize>,
}

impl List {
    pub fn new() -> Self { Self::default() }
    pub fn divided(mut self, on: bool) -> Self { self.divided = on; self }

    pub fn show(self, ui: &mut Ui, items: impl IntoIterator<Item = ListItem>) -> ListResponse {
        let c = colors(ui.ctx());
        let mut clicked = None;
        let inner = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = if self.divided { 0.0 } else { 2.0 };
            let mut prev_bottom: Option<f32> = None;
            for (i, it) in items.into_iter().enumerate() {
                let r = ui.add(it);
                if r.clicked() { clicked = Some(i); }
                if self.divided {
                    if prev_bottom.is_some() { hline(ui.painter(), r.rect.left(), r.rect.right(), r.rect.top() - 0.5, col(c.border_subtle)); }
                    prev_bottom = Some(r.rect.bottom());
                }
            }
        });
        ListResponse { response: inner.response, clicked }
    }
}
