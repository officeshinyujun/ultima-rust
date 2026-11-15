//! EmptyState (Figma: Empty State)
use egui::{pos2, vec2, Align2, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::text::galley;
use crate::theme::{col, colors, icon_font, radius};

/// 비어 있을 때 (Figma: Empty State) — 타일 48 + 제목 S2 + 설명 B3(최대 320) + 버튼, 가운데, 패딩 32 · 사이 12
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct EmptyState {
    title: String,
    description: Option<String>,
    icon: char,
}

impl EmptyState {
    pub fn new(title: impl Into<String>) -> Self { Self { title: title.into(), description: None, icon: crate::icons::FOLDER_OPEN } }
    pub fn description(mut self, d: impl Into<String>) -> Self { self.description = Some(d.into()); self }
    pub fn icon(mut self, icon: char) -> Self { self.icon = icon; self }

    /// 버튼 없이
    pub fn show(self, ui: &mut Ui) -> Response {
        self.show_inner(ui, None::<fn(&mut Ui)>)
    }

    /// 아래 버튼 줄 (사이 8, 가운데)
    pub fn show_actions(self, ui: &mut Ui, actions: impl FnOnce(&mut Ui)) -> Response {
        self.show_inner(ui, Some(actions))
    }

    fn show_inner(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui)>) -> Response {
        let c = colors(ui.ctx());
        let id = ui.auto_id_with("ultima-empty");
        let resp = ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            ui.add_space(32.0);
            let (tile, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
            ui.painter().rect(tile, radius(fd::RADIUS_LG), col(c.bg_surface_2), Stroke::new(1.0, col(c.border_subtle)), StrokeKind::Inside);
            ui.painter().text(tile.center(), Align2::CENTER_CENTER, self.icon, icon_font(20.0), col(c.icon_secondary));
            let g = galley(ui, &self.title, ty::S2);
            let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
            ui.painter().galley(r.min, g, col(c.text_primary));
            if let Some(d) = &self.description {
                let w = ui.available_width().min(320.0);
                let mut job = egui::text::LayoutJob::simple(d.clone(), crate::font(ty::B3), egui::Color32::PLACEHOLDER, w);
                job.halign = egui::Align::Center;
                for s in &mut job.sections { s.format.line_height = Some(ty::B3.line_height); }
                let g = ui.painter().fonts_mut(|f| f.layout_job(job));
                let (r, _) = ui.allocate_exact_size(vec2(w, g.size().y), Sense::hover());
                ui.painter().galley(pos2(r.center().x, r.top()), g, col(c.text_secondary));
            }
            // 버튼 줄 가운데: 지난 프레임 폭을 기억해 왼쪽 여백을 준다
            if let Some(actions) = actions {
            let row_id = id.with("row");
            let last_w: f32 = ui.data(|d| d.get_temp(row_id)).unwrap_or(0.0);
            ui.add_space(-8.0);
            let row = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let pad = ((ui.available_width() - last_w) / 2.0).max(0.0);
                ui.add_space(pad);
                let start = ui.cursor().left();
                actions(ui);
                ui.cursor().left() - start - 8.0
            });
            let w = row.inner.max(0.0);
            if (w - last_w).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(row_id, w));
                ui.ctx().request_discard("EmptyState actions centering");
            }
            }
            ui.add_space(32.0 - 12.0);
        })
        .response;
        resp.widget_info(|| WidgetInfo::labeled(Role::Group, true, &self.title));
        resp
    }
}
