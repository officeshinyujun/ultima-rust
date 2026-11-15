//! Card · FolderCard (Figma: Card · Folder Card)
use egui::{pos2, vec2, Align2, Frame, InnerResponse, Margin, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::button::paint_focus_ring;
use crate::text::galley;
use crate::theme::{col, colors, icon_font, radius};

/// Elevation 0 표면 (Figma: Card) — surface-1 + border/subtle, radius/lg, 패딩 16(기본)
///
/// ```ignore
/// Card::new().show(ui, |ui| { ui.add(Text::s2("제목")); });
/// if Card::new().interactive().show(ui, |ui| …).response.clicked() {}
/// ```
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct Card {
    interactive: bool,
    selected: bool,
    padding: f32,
}

impl Default for Card {
    fn default() -> Self { Self::new() }
}

impl Card {
    pub fn new() -> Self { Self { interactive: false, selected: false, padding: 16.0 } }
    /// hover 시 surface-2 + border/default, 클릭 가능
    pub fn interactive(mut self) -> Self { self.interactive = true; self }
    pub fn selected(mut self, on: bool) -> Self { self.selected = on; self }
    /// 0 · 12 · 16 · 20 · 24
    pub fn padding(mut self, px: f32) -> Self { self.padding = px; self }

    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let c = colors(ui.ctx());
        let id = ui.next_auto_id();
        let hovered = self.interactive && ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        let (bg, border) = if self.selected {
            (c.bg_surface_2, c.border_strong)
        } else if hovered {
            (c.bg_surface_2, c.border_default)
        } else {
            (c.bg_surface_1, c.border_subtle)
        };
        let mut prepared = Frame::new()
            .inner_margin(Margin::same(self.padding as i8))
            .corner_radius(radius(fd::RADIUS_LG))
            .fill(col(bg))
            .stroke(Stroke::new(fd::BORDER_WIDTH_DEFAULT, col(border)))
            .begin(ui);
        let inner = prepared
            .content_ui
            .with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 12.0;
                add(ui)
            })
            .inner;
        let mut response = prepared.end(ui);
        if self.interactive {
            response = ui.interact(response.rect, id.with("card"), Sense::click());
            ui.data_mut(|d| d.insert_temp(id, response.hovered()));
            if response.has_focus() { paint_focus_ring(ui, response.rect, radius(fd::RADIUS_LG)); }
            response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        InnerResponse::new(inner, response)
    }
}

/// 카드 안 제목 B4 + 보조 줄 C1 text/secondary (사이 2)
pub fn card_text(ui: &mut Ui, title: &str, meta: Option<&str>) {
    let c = colors(ui.ctx());
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(egui::RichText::new(title).font(crate::font(ty::B4)).color(col(c.text_primary)));
        if let Some(m) = meta {
            ui.label(egui::RichText::new(m).font(crate::font(ty::C1)).color(col(c.text_secondary)));
        }
    });
}

/// 가로형 폴더 카드 (Figma: Folder Card) — 타일 36 + 이름 B4 + 보조 줄 C1, 패딩 12, radius/lg
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct FolderCard {
    title: String,
    meta: Option<String>,
    selected: bool,
    icon: Option<char>,
    width: Option<f32>,
}

impl FolderCard {
    pub fn new(title: impl Into<String>) -> Self { Self { title: title.into(), meta: None, selected: false, icon: None, width: None } }
    /// 보조 줄 (예: "15 Files")
    pub fn meta(mut self, m: impl Into<String>) -> Self { self.meta = Some(m.into()); self }
    pub fn selected(mut self, on: bool) -> Self { self.selected = on; self }
    /// 기본: 폴더 (선택되면 열린 폴더)
    pub fn icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }
    /// 폭 (기본: 남은 폭)
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
}

impl Widget for FolderCard {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let w = self.width.unwrap_or_else(|| ui.available_width());
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 60.0), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::Button, true, self.selected, &self.title));
        let hovered = resp.hovered();
        let (bg, border) = if self.selected {
            (c.bg_surface_2, c.border_strong)
        } else if hovered {
            (c.bg_surface_2, c.border_default)
        } else {
            (c.bg_surface_1, c.border_subtle)
        };
        let p = ui.painter();
        let rr = radius(fd::RADIUS_LG);
        p.rect(rect, rr, col(bg), Stroke::new(1.0, col(border)), StrokeKind::Inside);
        let tile = egui::Rect::from_min_size(pos2(rect.left() + 12.0, rect.center().y - 18.0), vec2(36.0, 36.0));
        p.rect_filled(tile, radius(fd::RADIUS_MD), col(c.bg_surface_3));
        let ic = self.icon.unwrap_or(if self.selected { crate::icons::FOLDER_OPEN } else { crate::icons::FOLDER });
        p.text(tile.center(), Align2::CENTER_CENTER, ic, icon_font(18.0), col(if self.selected { c.icon_primary } else { c.icon_secondary }));
        let tx = tile.right() + 12.0;
        let max_w = rect.right() - 12.0 - tx;
        let g = galley(ui, &self.title, ty::B4);
        let g2 = self.meta.as_ref().map(|m| galley(ui, m, ty::C1));
        let th = g.size().y + g2.as_ref().map_or(0.0, |g| g.size().y + 2.0);
        let mut y = rect.center().y - th / 2.0;
        let clip = p.with_clip_rect(egui::Rect::from_min_max(pos2(tx, rect.top()), pos2(tx + max_w, rect.bottom())));
        let gh = g.size().y;
        clip.galley(pos2(tx, y), g, col(c.text_primary));
        y += gh + 2.0;
        if let Some(g2) = g2 { clip.galley(pos2(tx, y), g2, col(c.text_secondary)); }
        if resp.has_focus() { paint_focus_ring(ui, rect, rr); }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}
