//! FileIcon · FileChip (Figma: File Icon · File Chip)
use egui::{pos2, vec2, Align2, Color32, Frame, Margin, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty, Semantic};

use crate::button::{IconButton, Size};
use crate::text::galley;
use crate::theme::{col, colors, icon_font, radius};

/// 파일 종류
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileKind {
    Pdf,
    Doc,
    Sheet,
    Slide,
    Image,
    Video,
    Archive,
    Code,
    Other,
}

impl FileKind {
    pub fn icon(self) -> char {
        use crate::icons as i;
        match self {
            FileKind::Pdf | FileKind::Doc => i::FILE_TEXT,
            FileKind::Sheet => i::FILE_SPREADSHEET,
            FileKind::Slide => i::PRESENTATION,
            FileKind::Image => i::FILE_IMAGE,
            FileKind::Video => i::VIDEO,
            FileKind::Archive => i::FILE_ARCHIVE,
            FileKind::Code => i::FILE_CODE,
            FileKind::Other => i::FILE,
        }
    }
    /// (배경, 아이콘) — PDF 빨강 · 문서 파랑 · 시트 초록 · 슬라이드 호박 · 미디어 브랜드
    pub fn colors(self, c: &Semantic) -> (Color32, Color32) {
        let (b, f) = match self {
            FileKind::Pdf => (c.feedback_danger_bg, c.feedback_danger),
            FileKind::Doc => (c.feedback_info_bg, c.feedback_info),
            FileKind::Sheet => (c.feedback_success_bg, c.feedback_success),
            FileKind::Slide => (c.feedback_warning_bg, c.feedback_warning),
            FileKind::Image | FileKind::Video => (c.brand_bg, c.brand_fg),
            FileKind::Archive | FileKind::Code | FileKind::Other => (c.bg_surface_3, c.icon_secondary),
        };
        (col(b), col(f))
    }
}

/// 파일 이름(또는 MIME 타입)으로 종류를 고른다
pub fn file_kind(name_or_type: &str) -> FileKind {
    let s = name_or_type.to_lowercase();
    if s.contains('/') {
        if s == "application/pdf" { return FileKind::Pdf; }
        if s.starts_with("image/") { return FileKind::Image; }
        if s.starts_with("video/") || s.starts_with("audio/") { return FileKind::Video; }
        if s.contains("zip") || s.contains("compressed") { return FileKind::Archive; }
        if s.contains("sheet") || s.contains("csv") { return FileKind::Sheet; }
        if s.contains("presentation") { return FileKind::Slide; }
        if s.starts_with("text/") || s.contains("word") { return FileKind::Doc; }
    }
    let ext = s.rsplit('.').next().unwrap_or("");
    match ext {
        "pdf" => FileKind::Pdf,
        "doc" | "docx" | "txt" | "md" | "rtf" | "hwp" | "pages" => FileKind::Doc,
        "xls" | "xlsx" | "csv" | "numbers" | "tsv" => FileKind::Sheet,
        "ppt" | "pptx" | "key" => FileKind::Slide,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "heic" | "fig" => FileKind::Image,
        "mp4" | "mov" | "webm" | "mkv" | "mp3" | "wav" | "m4a" => FileKind::Video,
        "zip" | "rar" | "7z" | "tar" | "gz" => FileKind::Archive,
        "js" | "ts" | "tsx" | "jsx" | "json" | "html" | "css" | "py" | "java" | "go" | "rs" | "sh" => FileKind::Code,
        _ => FileKind::Other,
    }
}

/// 1536 → "1.5 KB"
pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 { return format!("{bytes} B"); }
    let units = ["KB", "MB", "GB", "TB"];
    let mut v = bytes as f64 / 1024.0;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 { v /= 1024.0; i += 1; }
    if v >= 10.0 { format!("{} {}", v.round(), units[i]) } else { format!("{:.1} {}", v, units[i]) }
}

/// 크기 — sm 24 · md 32 · lg 40
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FileIconSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// 파일 종류 타일 (Figma: File Icon)
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct FileIcon {
    kind: FileKind,
    size: FileIconSize,
}

impl FileIcon {
    /// 파일 이름 — 확장자로 종류를 고른다
    pub fn new(name: &str) -> Self { Self { kind: file_kind(name), size: FileIconSize::Md } }
    pub fn kind(kind: FileKind) -> Self { Self { kind, size: FileIconSize::Md } }
    pub fn size(mut self, s: FileIconSize) -> Self { self.size = s; self }
}

impl Widget for FileIcon {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let (s, i, r) = match self.size {
            FileIconSize::Sm => (24.0, 14.0, fd::RADIUS_SM),
            FileIconSize::Md => (32.0, 16.0, fd::RADIUS_SM),
            FileIconSize::Lg => (40.0, 20.0, fd::RADIUS_MD),
        };
        let (rect, resp) = ui.allocate_exact_size(vec2(s, s), Sense::hover());
        let (bg, fg) = self.kind.colors(c);
        let p = ui.painter();
        p.rect_filled(rect, radius(r), col(c.bg_canvas)); // alpha 틴트 바탕
        p.rect_filled(rect, radius(r), bg);
        p.text(rect.center(), Align2::CENTER_CENTER, self.kind.icon(), icon_font(i), fg);
        resp
    }
}

/// [`FileChip::show`] 결과
pub struct FileChipResponse {
    pub response: Response,
    /// 본문을 눌렀는지 (`clickable`일 때)
    pub clicked: bool,
    /// × 를 눌렀는지 (`removable`일 때)
    pub removed: bool,
}

/// 첨부 파일 한 줄 (Figma: File Chip) — FileIcon sm + 이름 B4 + 크기 C1, × 버튼
#[must_use = "show(ui)로 그려야 해요"]
pub struct FileChip {
    name: String,
    size: Option<u64>,
    removable: bool,
    clickable: bool,
}

impl FileChip {
    pub fn new(name: impl Into<String>) -> Self { Self { name: name.into(), size: None, removable: false, clickable: false } }
    pub fn bytes(mut self, bytes: u64) -> Self { self.size = Some(bytes); self }
    pub fn removable(mut self, on: bool) -> Self { self.removable = on; self }
    pub fn clickable(mut self, on: bool) -> Self { self.clickable = on; self }

    pub fn show(self, ui: &mut Ui) -> FileChipResponse {
        let c = colors(ui.ctx());
        let id = ui.next_auto_id();
        let hovered = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        let mut prepared = Frame::new()
            .inner_margin(Margin { left: 6, right: 4, top: 6, bottom: 6 })
            .corner_radius(radius(fd::RADIUS_MD))
            .stroke(Stroke::new(1.0, col(c.border_subtle)))
            .fill(col(if hovered { c.bg_surface_3 } else { c.bg_surface_2 }))
            .begin(ui);
        let mut removed = false;
        let main = {
            let ui = &mut prepared.content_ui;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let main = ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add(FileIcon::new(&self.name).size(FileIconSize::Sm));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let g = galley(ui, &self.name, ty::B4);
                        let g2 = self.size.map(|b| galley(ui, format_bytes(b), ty::C1));
                        let w = g.size().x.max(g2.as_ref().map_or(0.0, |g| g.size().x));
                        let h = g.size().y + g2.as_ref().map_or(0.0, |g| g.size().y);
                        let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
                        let gh = g.size().y;
                        ui.painter().galley(r.min, g, col(c.text_primary));
                        if let Some(g2) = g2 { ui.painter().galley(pos2(r.left(), r.top() + gh), g2, col(c.text_tertiary)); }
                    });
                    ui.add_space(4.0);
                });
                if self.removable {
                    removed = ui.add(IconButton::new(crate::icons::X, (crate::strings(ui.ctx()).remove_item)(&self.name)).size(Size::Sm)).clicked();
                }
                main.response
            })
            .inner
        };
        let response = prepared.end(ui);
        let now_hover = ui.rect_contains_pointer(response.rect);
        ui.data_mut(|d| d.insert_temp(id, now_hover));
        let mut clicked = false;
        if self.clickable {
            let r = ui.interact(main.rect, id.with("main"), Sense::click());
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &self.name));
            clicked = r.clicked();
            r.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        FileChipResponse { response, clicked, removed }
    }
}
