//! Pagination · Stepper (Figma: PAGINATION & STEPPER)
use egui::{pos2, vec2, Align2, Rect, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{galley, hline, paint_icon};
use crate::button::{hover_fill, paint_focus_ring, IconButton};
use crate::theme::{col, colors, font, radius};

/// 페이지 목록의 한 칸
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageItem {
    Page(usize),
    Ellipsis,
}

/// 보일 페이지 번호 (React `paginationRange`와 같음). `page`는 1부터.
pub fn pagination_range(page: usize, count: usize, sibling: usize, boundary: usize) -> Vec<PageItem> {
    let (page, count, sib, bnd) = (page as i64, count as i64, sibling as i64, boundary as i64);
    let range = |a: i64, b: i64| (a..=b).filter(|_| b >= a).map(|x| PageItem::Page(x as usize)).collect::<Vec<_>>();
    let start_pages = range(1, bnd.min(count));
    let end_start = (count - bnd + 1).max(bnd + 1);
    let end_pages = range(end_start, count);
    let siblings_start = (page - sib).min(count - bnd - sib * 2 - 1).max(bnd + 2);
    let siblings_end = (page + sib).max(bnd + sib * 2 + 2).min(if !end_pages.is_empty() { end_start - 2 } else { count - 1 });
    let mut out = start_pages;
    if siblings_start > bnd + 2 { out.push(PageItem::Ellipsis); } else if bnd + 1 < count - bnd { out.push(PageItem::Page((bnd + 1) as usize)); }
    out.extend(range(siblings_start, siblings_end));
    if siblings_end < count - bnd - 1 { out.push(PageItem::Ellipsis); } else if count - bnd > bnd { out.push(PageItem::Page((count - bnd) as usize)); }
    out.extend(end_pages);
    out
}

/// 페이지 넘기기 (Figma: Pagination). [‹] 1 … 4 5 6 … 20 [›], 사이 4. `page`는 1부터.
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Pagination<'a> {
    page: &'a mut usize,
    count: usize,
    sibling: usize,
    boundary: usize,
}

impl<'a> Pagination<'a> {
    pub fn new(page: &'a mut usize, count: usize) -> Self { Self { page, count, sibling: 1, boundary: 1 } }
    pub fn sibling_count(mut self, n: usize) -> Self { self.sibling = n; self }
    pub fn boundary_count(mut self, n: usize) -> Self { self.boundary = n; self }
}

impl Widget for Pagination<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let strs = crate::strings(ui.ctx());
        let count = self.count.max(1);
        *self.page = (*self.page).clamp(1, count);
        let cur = *self.page;
        let mut changed = false;
        let mut inner = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let prev = ui.add(IconButton::new(crate::icons::CHEVRON_LEFT, strs.previous_page.clone()).enabled(cur > 1));
            if prev.clicked() { *self.page = cur - 1; changed = true; }
            for it in pagination_range(cur, count, self.sibling, self.boundary) {
                match it {
                    PageItem::Ellipsis => {
                        let (r, _) = ui.allocate_exact_size(vec2(fd::SIZE_CONTROL_MD, fd::SIZE_CONTROL_MD), Sense::hover());
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, "…", font(ty::B3), col(c.text_tertiary));
                    }
                    PageItem::Page(n) => {
                        let current = n == cur;
                        let g = galley(ui, n.to_string(), font(if current { ty::B4 } else { ty::B3 }));
                        let w = (g.size().x + 16.0).max(fd::SIZE_CONTROL_MD);
                        let (rect, r) = ui.allocate_exact_size(vec2(w, fd::SIZE_CONTROL_MD), Sense::click());
                        r.widget_info(|| WidgetInfo::selected(Role::Button, true, current, (strs.page_n)(n)));
                        let rr = radius(fd::RADIUS_MD);
                        if current { ui.painter().rect_filled(rect, rr, col(c.state_selected)); } else if r.hovered() { ui.painter().rect_filled(rect, rr, hover_fill(ui)); }
                        let fg = if current { col(c.text_primary) } else { col(c.text_secondary) };
                        ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
                        if r.has_focus() { paint_focus_ring(ui, rect, rr); }
                        if r.clicked() && !current { *self.page = n; changed = true; }
                        r.on_hover_cursor(egui::CursorIcon::PointingHand);
                    }
                }
            }
            let next = ui.add(IconButton::new(crate::icons::CHEVRON_RIGHT, strs.next_page.clone()).enabled(cur < count));
            if next.clicked() { *self.page = cur + 1; changed = true; }
        });
        if changed { inner.response.mark_changed(); }
        inner.response
    }
}

/// 단계 하나
#[derive(Clone, Debug)]
pub struct Step {
    pub label: String,
    pub description: Option<String>,
}

impl Step {
    pub fn new(label: impl Into<String>) -> Self { Self { label: label.into(), description: None } }
    pub fn description(mut self, d: impl Into<String>) -> Self { self.description = Some(d.into()); self }
}
impl From<&str> for Step {
    fn from(s: &str) -> Self { Step::new(s) }
}

/// 가로 단계 표시 (Figma: Stepper · Step). `current`는 0부터 — 앞은 완료, 뒤는 예정.
/// 원 24: 완료 = action/primary + check, 현재 = bg/canvas + text/primary 테두리, 예정 = border/default.
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Stepper {
    steps: Vec<Step>,
    current: usize,
}

impl Stepper {
    pub fn new(steps: impl IntoIterator<Item = impl Into<Step>>, current: usize) -> Self {
        Self { steps: steps.into_iter().map(Into::into).collect(), current }
    }
}

impl Widget for Stepper {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let dot = fd::SIZE_CONTROL_XS;
        // 각 단계 폭 (원 + 8 + 글자)
        let metas: Vec<_> = self.steps.iter().enumerate().map(|(i, s)| {
            let lg = galley(ui, &s.label, font(if i == self.current { ty::B4 } else { ty::B3 }));
            let dg = s.description.as_ref().map(|d| galley(ui, d, font(ty::C1)));
            let tw = lg.size().x.max(dg.as_ref().map(|g| g.size().x).unwrap_or(0.0));
            (lg, dg, dot + 8.0 + tw)
        }).collect();
        let steps_w: f32 = metas.iter().map(|m| m.2).sum();
        let lines = self.steps.len().saturating_sub(1) as f32;
        let w = ui.available_width().max(steps_w + lines * 32.0);
        let line_w = if lines > 0.0 { ((w - steps_w) / lines - 16.0).max(16.0) } else { 0.0 };
        let h = metas.iter().map(|m| m.0.size().y + m.1.as_ref().map(|g| g.size().y).unwrap_or(0.0)).fold(dot, f32::max);
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let name = crate::strings(ui.ctx()).stepper.clone();
        resp.widget_info(|| WidgetInfo::labeled(Role::List, true, &name));
        let p = ui.painter();
        let cy = rect.center().y;
        let mut x = rect.left();
        for (i, (lg, dg, sw)) in metas.into_iter().enumerate() {
            let state = if i < self.current { 0 } else if i == self.current { 1 } else { 2 };
            let center = pos2(x + dot / 2.0, cy);
            match state {
                0 => {
                    p.circle_filled(center, dot / 2.0, col(c.action_primary));
                    paint_icon(p, center, crate::icons::CHECK, 14.0, col(c.text_on_action));
                }
                1 => {
                    p.circle(center, dot / 2.0 - 0.5, col(c.bg_canvas), Stroke::new(1.0, col(c.text_primary)));
                    p.text(center, Align2::CENTER_CENTER, (i + 1).to_string(), font(ty::C2), col(c.text_primary));
                }
                _ => {
                    p.circle_stroke(center, dot / 2.0 - 0.5, Stroke::new(1.0, col(c.border_default)));
                    p.text(center, Align2::CENTER_CENTER, (i + 1).to_string(), font(ty::C2), col(c.text_tertiary));
                }
            }
            let tx = x + dot + 8.0;
            let th = lg.size().y + dg.as_ref().map(|g| g.size().y).unwrap_or(0.0);
            let ty0 = cy - th / 2.0;
            let lc = if state == 2 { c.text_tertiary } else { c.text_primary };
            p.galley(pos2(tx, ty0), lg.clone(), col(lc));
            if let Some(g) = dg { p.galley(pos2(tx, ty0 + lg.size().y), g, col(c.text_tertiary)); }
            x += sw;
            if (i as f32) < lines {
                let done = i < self.current;
                let lr = Rect::from_min_size(pos2(x + 8.0, cy), vec2(line_w, 1.0));
                hline(p, lr.left(), lr.right(), cy - 0.5, col(if done { c.border_strong } else { c.border_default }));
                x += line_w + 16.0;
            }
        }
        resp
    }
}
