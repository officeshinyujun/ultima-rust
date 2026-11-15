//! 파일 올리기 (Figma: Dropzone · Upload Item)
use egui::{pos2, vec2, Align2, Frame, Margin, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::button::{hover_fill, IconButton, Size};
use crate::theme::{col, colors, font, icon_font, radius};
use crate::util::fade;

/// 끌어다 놓기 영역 (Figma: Dropzone). 점선 border/strong, 파일을 끌고 들어오면 실선 border/focus 2px + state/hover.
/// 놓인 파일은 [`Dropzone::show`]가 돌려준다 (네이티브: 경로, 웹: 바이트)
pub struct Dropzone {
    title: Option<String>,
    hint: Option<String>,
    enabled: bool,
}

/// 결과: 눌림(→ 파일 고르기 창을 띄우세요) · 놓인 파일
pub struct DropzoneResponse {
    pub response: Response,
    pub dropped: Vec<egui::DroppedFileHandle>,
}

impl Default for Dropzone {
    fn default() -> Self { Self::new() }
}

impl Dropzone {
    pub fn new() -> Self {
        Self { title: None, hint: None, enabled: true }
    }
    /// 기본: [`Strings::dropzone_title`](crate::Strings::dropzone_title)
    pub fn title(mut self, t: impl Into<String>) -> Self { self.title = Some(t.into()); self }
    /// 기본: [`Strings::dropzone_hint`](crate::Strings::dropzone_hint)
    pub fn hint(mut self, t: impl Into<String>) -> Self { self.hint = Some(t.into()); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }

    pub fn show(self, ui: &mut Ui) -> DropzoneResponse {
        let c = colors(ui.ctx());
        let strs = crate::strings(ui.ctx());
        let title_text = self.title.clone().unwrap_or_else(|| strs.dropzone_title.clone());
        let hint_text = self.hint.clone().unwrap_or_else(|| strs.dropzone_hint.clone());
        let enabled = self.enabled && ui.is_enabled();
        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 24.0 + 40.0 + 8.0 + 20.0 + 8.0 + 16.0 + 24.0), if enabled { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &title_text));
        let dragging = enabled && ui.input(|i| !i.raw.hovered_files.is_empty());
        let active = dragging && ui.rect_contains_pointer(rect);
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        let p = ui.painter();
        let r = radius(fd::RADIUS_LG);
        if active || (resp.hovered() && enabled) { p.rect_filled(rect, r, hover_fill(ui)); }
        if active {
            p.rect_stroke(rect, r, Stroke::new(fd::BORDER_WIDTH_STRONG, col(c.border_focus)), StrokeKind::Inside);
        } else {
            // 점선 (모서리는 직선으로 근사)
            let stroke = Stroke::new(1.0, fade(col(if enabled { c.border_strong } else { c.border_default }), a));
            let rr = rect.shrink(0.5);
            let pts = vec![rr.left_top(), rr.right_top(), rr.right_bottom(), rr.left_bottom(), rr.left_top()];
            p.extend(Shape::dashed_line(&pts, stroke, 6.0, 4.0));
        }
        let cx = rect.center().x;
        let tile = Rect::from_center_size(pos2(cx, rect.top() + 24.0 + 20.0), vec2(40.0, 40.0));
        p.rect(tile, radius(fd::RADIUS_MD), fade(col(c.bg_surface_2), a), Stroke::new(1.0, fade(col(c.border_subtle), a)), StrokeKind::Inside);
        let ic = if active { crate::icons::UPLOAD } else { crate::icons::CLOUD_UPLOAD };
        p.text(tile.center(), Align2::CENTER_CENTER, ic, icon_font(20.0), fade(col(if active { c.icon_primary } else { c.icon_secondary }), a));
        let title = if active { &strs.dropzone_active } else { &title_text };
        p.text(pos2(cx, tile.bottom() + 8.0 + 10.0), Align2::CENTER_CENTER, title, font(ty::B4), fade(col(c.text_primary), a));
        p.text(pos2(cx, tile.bottom() + 8.0 + 20.0 + 8.0 + 8.0), Align2::CENTER_CENTER, &hint_text, font(ty::C1), fade(col(c.text_tertiary), a));
        let dropped = if enabled && ui.rect_contains_pointer(rect) { ui.input(|i| i.raw.dropped_files.clone()) } else { vec![] };
        let response = if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
        DropzoneResponse { response, dropped }
    }
}

/// 올리는 중 · 끝 · 실패
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UploadStatus {
    /// 0–100
    Uploading(f32),
    Done,
    Error,
}

use crate::file_icon::format_bytes;

/// 올리기 한 줄 (Figma: Upload Item). surface-1 + border/subtle(실패면 danger), radius/lg, 패딩 12.
/// 오른쪽 버튼(취소 · 다시 · 더 보기)이 눌리면 `action_clicked`
pub struct UploadItem {
    name: String,
    size: Option<u64>,
    status: UploadStatus,
    error: Option<String>,
}

/// 결과
pub struct UploadItemResponse {
    pub response: Response,
    /// 업로드 중이면 취소, 실패면 다시 시도, 끝났으면 더 보기
    pub action_clicked: bool,
}

impl UploadItem {
    pub fn new(name: impl Into<String>, status: UploadStatus) -> Self { Self { name: name.into(), size: None, status, error: None } }
    pub fn size(mut self, bytes: u64) -> Self { self.size = Some(bytes); self }
    pub fn error(mut self, e: impl Into<String>) -> Self { self.error = Some(e.into()); self }

    pub fn show(self, ui: &mut Ui) -> UploadItemResponse {
        let c = colors(ui.ctx());
        let strs = crate::strings(ui.ctx());
        let mut action = false;
        let border = if self.status == UploadStatus::Error { c.feedback_danger } else { c.border_subtle };
        let r = Frame::new()
            .fill(col(c.bg_surface_1))
            .stroke(Stroke::new(1.0, col(border)))
            .corner_radius(radius(fd::RADIUS_LG))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                    // 파일 타일 32
                    let (tr, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                    ui.painter().rect_filled(tr, radius(fd::RADIUS_SM), col(c.bg_surface_3));
                    ui.painter().text(tr.center(), Align2::CENTER_CENTER, crate::icons::FILE_TEXT, icon_font(16.0), col(c.icon_secondary));
                    let text_w = ui.available_width() - 28.0 - 12.0;
                    ui.allocate_ui_with_layout(vec2(text_w, 32.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(text_w);
                        ui.spacing_mut().item_spacing = vec2(0.0, 6.0);
                        ui.add(egui::Label::new(egui::RichText::new(&self.name).font(font(ty::B4)).color(col(c.text_primary))).truncate());
                        if let UploadStatus::Uploading(pct) = self.status {
                            let (pr, _) = ui.allocate_exact_size(vec2(text_w, 4.0), Sense::hover());
                            ui.painter().rect_filled(pr, 2.0, col(c.bg_surface_3));
                            let fw = pr.width() * (pct / 100.0).clamp(0.0, 1.0);
                            ui.painter().rect_filled(Rect::from_min_size(pr.min, vec2(fw, 4.0)), 2.0, col(c.text_primary));
                        }
                        let (meta, color) = match self.status {
                            UploadStatus::Uploading(pct) => (
                                match self.size {
                                    Some(s) => format!("{}% · {} / {}", pct.round(), format_bytes((s as f64 * pct as f64 / 100.0) as u64), format_bytes(s)),
                                    None => format!("{}%", pct.round()),
                                },
                                c.text_tertiary,
                            ),
                            UploadStatus::Done => (format!("{}{}", self.size.map(|s| format!("{} · ", format_bytes(s))).unwrap_or_default(), strs.uploaded), c.feedback_success),
                            UploadStatus::Error => (self.error.clone().unwrap_or_else(|| strs.upload_failed.clone()), c.feedback_danger),
                        };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if self.status == UploadStatus::Done {
                                ui.label(egui::RichText::new(crate::icons::CIRCLE_CHECK.to_string()).font(icon_font(12.0)).color(col(color)));
                            }
                            ui.label(egui::RichText::new(meta).font(font(ty::C1)).color(col(color)));
                        });
                    });
                    let (ic, label) = match self.status {
                        UploadStatus::Uploading(_) => (crate::icons::X, (strs.cancel_upload)(&self.name)),
                        UploadStatus::Error => (crate::icons::ROTATE_CW, (strs.retry_upload)(&self.name)),
                        UploadStatus::Done => (crate::icons::ELLIPSIS, (strs.more)(&self.name)),
                    };
                    if ui.add(IconButton::new(ic, label).size(Size::Sm)).clicked() { action = true; }
                });
            });
        UploadItemResponse { response: r.response, action_clicked: action }
    }
}

