//! Tabs (Figma: Tab · Tab List) — 밑줄 탭. ← → Home End로 이동하며 바로 선택
use egui::{pos2, vec2, CornerRadius, Id, Key, Rect, Response, Role, Sense, Ui, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{galley, hline};
use crate::button::{hover_fill, paint_focus_ring};
use crate::theme::{col, colors, font, radius};
use crate::util::fade;

/// 탭 하나
#[derive(Clone, Debug)]
pub struct Tab {
    pub label: String,
    /// 오른쪽 개수 배지
    pub count: Option<u32>,
    pub disabled: bool,
}

impl Tab {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), count: None, disabled: false }
    }
    pub fn count(mut self, n: u32) -> Self { self.count = Some(n); self }
    pub fn disabled(mut self, on: bool) -> Self { self.disabled = on; self }
}

/// 탭 목록 (높이 40, 패딩 0 12, 사이 4, 아래 border/subtle, 선택 = 2px text/primary 밑줄).
///
/// ```ignore
/// Tabs::new("files-tabs", &mut tab).tab("전체").tab(Tab::new("공유됨").count(3)).show(ui);
/// ```
#[must_use = "show(ui)로 그려야 해요"]
pub struct Tabs<'a> {
    id: Id,
    selected: &'a mut usize,
    tabs: Vec<Tab>,
}

impl<'a> Tabs<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, selected: &'a mut usize) -> Self {
        Self { id: Id::unique(("ult-tabs", id_salt)), selected, tabs: Vec::new() }
    }
    /// 탭 추가 (`"이름"` 또는 [`Tab`])
    pub fn tab(mut self, tab: impl Into<Tab>) -> Self { self.tabs.push(tab.into()); self }

    /// 그리기. 선택이 바뀌면 `changed()`
    pub fn show(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let h = fd::SIZE_CONTROL_LG;
        let (row, mut resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        hline(ui.painter(), row.left(), row.right(), row.bottom() - 1.0, col(c.border_subtle));
        let enabled_idx: Vec<usize> = (0..self.tabs.len()).filter(|&i| !self.tabs[i].disabled).collect();
        let mut x = row.left();
        let mut changed = false;
        let mut focus_to: Option<usize> = None;
        for (i, t) in self.tabs.iter().enumerate() {
            let g = galley(ui, &t.label, font(ty::B4));
            let badge = t.count.map(|n| galley(ui, n.to_string(), font(ty::C2)));
            let badge_w = badge.as_ref().map(|b| (b.size().x + 12.0).max(20.0)).unwrap_or(0.0);
            let w = 24.0 + g.size().x + if badge.is_some() { 6.0 + badge_w } else { 0.0 };
            let rect = Rect::from_min_size(pos2(x, row.top()), vec2(w, h));
            x += w + 4.0;
            let id = self.id.with(i);
            let enabled = !t.disabled && ui.is_enabled();
            let r = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
            let sel = *self.selected == i;
            r.widget_info(|| WidgetInfo::selected(Role::Tab, enabled, sel, &t.label));
            if r.clicked() && !sel { *self.selected = i; changed = true; }
            // 키보드: 포커스된 탭에서 ← → Home End
            if r.has_focus() && !enabled_idx.is_empty() {
                let pos = enabled_idx.iter().position(|&k| k == i).unwrap_or(0);
                let n = enabled_idx.len();
                let next = ui.input(|inp| {
                    if inp.key_pressed(Key::ArrowRight) { Some(enabled_idx[(pos + 1) % n]) }
                    else if inp.key_pressed(Key::ArrowLeft) { Some(enabled_idx[(pos + n - 1) % n]) }
                    else if inp.key_pressed(Key::Home) { Some(enabled_idx[0]) }
                    else if inp.key_pressed(Key::End) { Some(enabled_idx[n - 1]) }
                    else { None }
                });
                if let Some(nx) = next { focus_to = Some(nx); }
            }
            let hovered = enabled && r.hovered();
            let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
            let rr = radius(fd::RADIUS_MD);
            let top_r = CornerRadius { nw: rr.nw, ne: rr.ne, sw: 0, se: 0 };
            if hovered { ui.painter().rect_filled(rect, top_r, hover_fill(ui)); }
            let fg = if sel || hovered { col(c.text_primary) } else { col(c.text_secondary) };
            let cy = rect.center().y;
            ui.painter().galley(pos2(rect.left() + 12.0, cy - g.size().y / 2.0), g.clone(), fade(fg, a));
            if let Some(bg) = badge {
                let br = Rect::from_min_size(pos2(rect.left() + 12.0 + g.size().x + 6.0, cy - 10.0), vec2(badge_w, 20.0));
                ui.painter().rect_filled(br, radius(fd::RADIUS_SM), fade(col(c.bg_surface_3), a));
                ui.painter().galley(br.center() - bg.size() / 2.0, bg, fade(col(c.text_primary), a));
            }
            if sel {
                let u = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), pos2(rect.right(), rect.bottom()));
                ui.painter().rect_filled(u, 0.0, col(c.text_primary));
            }
            if r.has_focus() && enabled { paint_focus_ring(ui, rect.shrink(fd::STATE_FOCUS_OFFSET + 1.0), top_r); }
            if enabled { r.on_hover_cursor(egui::CursorIcon::PointingHand); }
        }
        if let Some(nx) = focus_to {
            if *self.selected != nx { *self.selected = nx; changed = true; }
            ui.memory_mut(|m| m.request_focus(self.id.with(nx)));
        }
        if changed { resp.mark_changed(); }
        resp
    }
}

impl From<&str> for Tab {
    fn from(s: &str) -> Self { Tab::new(s) }
}
impl From<String> for Tab {
    fn from(s: String) -> Self { Tab::new(s) }
}
