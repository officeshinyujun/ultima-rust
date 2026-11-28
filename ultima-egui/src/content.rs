//! Separator · Hover Card · Code Block · Code · Timeline · Inline Edit
//! (Figma: Separator · Hover Card · Code Block · Timeline · Inline Edit)
use egui::{
    pos2, vec2, Align, Align2, Color32, FontFamily, FontId, Frame, Id, InnerResponse, Key, Layout, Margin, Popup, PopupAnchor, Rect, Response,
    RichText, Role, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Widget, WidgetInfo,
};
use ultima_tokens::{foundation as fd, typography as ty, TypeStyle};

use crate::button::{hover_fill, IconButton, Size};
use crate::overlay::popup_frame;
use crate::theme::{col, colors, font, icon_font, radius};

// ───────────────────────── Separator
/// 구분선 (Figma: Separator) — 1px border/subtle, 가로 · 세로. `label`이면 가운데 C1 text/tertiary + 양쪽 선 (사이 12)
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Separator {
    vertical: bool,
    label: Option<String>,
    length: Option<f32>,
}

impl Default for Separator {
    fn default() -> Self { Self::new() }
}

impl Separator {
    pub fn new() -> Self { Self { vertical: false, label: None, length: None } }
    /// 세로선 (높이 = 남은 높이, 또는 [`Separator::length`])
    pub fn vertical(mut self) -> Self { self.vertical = true; self }
    /// 가운데 글자 (가로선만)
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    /// 길이 (기본: 남은 폭 · 높이)
    pub fn length(mut self, l: f32) -> Self { self.length = Some(l); self }
}

impl Widget for Separator {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let line = col(c.border_subtle);
        if self.vertical {
            let h = self.length.unwrap_or_else(|| ui.available_height().max(fd::SIZE_CONTROL_MD));
            let (r, resp) = ui.allocate_exact_size(vec2(1.0, h), Sense::hover());
            ui.painter().vline(r.left() + 0.5, r.y_range(), Stroke::new(fd::BORDER_WIDTH_DEFAULT, line));
            return resp; // 꾸밈용 — 스크린리더에 따로 알리지 않음
        }
        let w = self.length.unwrap_or_else(|| ui.available_width());
        match &self.label {
            None => {
                let (r, resp) = ui.allocate_exact_size(vec2(w, 1.0), Sense::hover());
                ui.painter().hline(r.x_range(), r.top() + 0.5, Stroke::new(fd::BORDER_WIDTH_DEFAULT, line));
                resp
            }
            Some(l) => {
                let g = ui.painter().layout_no_wrap(l.clone(), font(ty::C1), col(c.text_tertiary));
                let (r, resp) = ui.allocate_exact_size(vec2(w, g.size().y), Sense::hover());
                let gx = r.center().x - g.size().x / 2.0;
                let y = r.center().y.round() + 0.5;
                ui.painter().hline(r.left()..=gx - 12.0, y, Stroke::new(1.0, line));
                ui.painter().hline(gx + g.size().x + 12.0..=r.right(), y, Stroke::new(1.0, line));
                ui.painter().galley(pos2(gx, r.top()), g, col(c.text_tertiary));
                resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, l));
                resp
            }
        }
    }
}

// ───────────────────────── Hover Card
#[derive(Clone, Copy, Default)]
struct HoverState {
    /// 트리거에 올라온 시각 (None = 밖)
    enter: Option<f64>,
    /// 트리거 · 카드에서 떠난 시각
    leave: Option<f64>,
    open: bool,
    card: Option<Rect>,
}

/// 올려 두면 뜨는 미리보기 카드 (Figma: Hover Card). 400ms 뒤 열림, 떠나면 200ms 뒤 닫힘 (카드 위에 있으면 유지).
/// 키보드 포커스로도 바로 열림. 폭 280, 패딩 16, 떠 있는 패널 모양, 트리거 아래 8.
///
/// ```ignore
/// let r = ui.add(egui::Label::new("신유준").sense(egui::Sense::hover()));
/// hover_card(&r, 280.0, |ui| { ui.label("Onboarding 외 3개 폴더 편집"); });
/// ```
pub fn hover_card<R>(trigger: &Response, width: f32, content: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
    let ctx = trigger.ctx.clone();
    let id = trigger.id.with("ult-hover-card");
    let now = ctx.input(|i| i.time);
    let mut st: HoverState = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let pointer = ctx.pointer_hover_pos();
    let on_trigger = trigger.hovered() || trigger.has_focus();
    let on_card = st.open && st.card.zip(pointer).is_some_and(|(r, p)| r.contains(p));
    if on_trigger {
        if st.enter.is_none() { st.enter = Some(now); }
        st.leave = None;
        if trigger.has_focus() || now - st.enter.unwrap_or(now) >= 0.4 { st.open = true; }
    } else {
        st.enter = None;
    }
    if on_card { st.leave = None; }
    if st.open && !on_trigger && !on_card {
        let left = *st.leave.get_or_insert(now);
        if now - left >= 0.2 { st.open = false; st.leave = None; st.card = None; }
    }
    if ctx.input(|i| i.key_pressed(Key::Escape)) { st.open = false; }
    // 열리기 · 닫히기를 기다리는 동안 다시 그리기
    if (on_trigger && !st.open) || st.leave.is_some() { ctx.request_repaint_after(std::time::Duration::from_millis(50)); }
    let shown = if st.open {
        Popup::new(id.with("popup"), ctx.clone(), PopupAnchor::from(trigger.rect), trigger.layer_id)
            .open(true)
            .frame(popup_frame(&ctx).inner_margin(Margin::same(16)))
            .gap(8.0)
            .width(width - 32.0)
            .align(egui::RectAlign::BOTTOM_START)
            .style(|s: &mut egui::Style| s.spacing.item_spacing = vec2(8.0, 8.0))
            .show(content)
    } else {
        None
    };
    st.card = shown.as_ref().map(|s| s.response.rect.expand(2.0));
    ctx.data_mut(|d| d.insert_temp(id, st));
    shown
}

// ───────────────────────── Code
fn mono(size: f32) -> FontId { FontId::new(size, FontFamily::Monospace) }

/// 인라인 코드 (Figma: Code) — bg/surface-3, radius xs, 패딩 1 4, 고정폭 0.9em text/primary
pub fn code(ui: &mut Ui, text: impl Into<String>) -> Response {
    let c = colors(ui.ctx());
    let size = (ty::B3.size * 0.9).round();
    let g = ui.painter().layout_no_wrap(text.into(), mono(size), col(c.text_primary));
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 8.0, g.size().y + 2.0), Sense::hover());
    ui.painter().rect_filled(r, radius(fd::RADIUS_XS), col(c.bg_surface_3));
    ui.painter().galley(pos2(r.left() + 4.0, r.top() + 1.0), g, col(c.text_primary));
    resp.widget_info(|| WidgetInfo::labeled(Role::Code, true, ""));
    resp
}

/// 코드 블록 (Figma: Code Block) — surface-1 + border/subtle, radius lg. 헤더 36 (파일명 C1 tertiary · 복사 버튼),
/// 본문 패딩 12 16, 고정폭 13/20, 가로 스크롤, 줄 번호 옵션. 복사하면 2초 동안 체크 아이콘.
/// `.language("rust")`면 문법 색 (ts · tsx · js · json · rust · css · html · bash · python, 기본은 색 없음).
#[must_use = "show(ui)로 그려야 해요"]
pub struct CodeBlock {
    code: String,
    title: Option<String>,
    line_numbers: bool,
    id_salt: Option<Id>,
    language: Option<crate::highlight::Lang>,
}

/// [`CodeBlock::show`] 결과
pub struct CodeBlockResponse {
    pub response: Response,
    /// 이번 프레임에 복사됐는지
    pub copied: bool,
}

impl CodeBlock {
    pub fn new(code: impl Into<String>) -> Self { Self { code: code.into(), title: None, line_numbers: false, id_salt: None, language: None } }
    /// 문법 색 언어 (`"ts"` · `"tsx"` · `"js"` · `"json"` · `"rust"` · `"css"` · `"html"` · `"bash"` · `"python"` …). 모르는 이름이면 색 없음
    pub fn language(mut self, lang: &str) -> Self { self.language = crate::highlight::Lang::from_name(lang); self }
    /// 헤더 왼쪽 파일명 · 언어
    pub fn title(mut self, t: impl Into<String>) -> Self { self.title = Some(t.into()); self }
    pub fn line_numbers(mut self, on: bool) -> Self { self.line_numbers = on; self }
    pub fn id_salt(mut self, salt: impl std::hash::Hash + std::fmt::Debug) -> Self { self.id_salt = Some(Id::unique(("ult-code", salt))); self }

    pub fn show(self, ui: &mut Ui) -> CodeBlockResponse {
        let c = colors(ui.ctx());
        let id = self.id_salt.unwrap_or_else(|| ui.make_persistent_id(("ult-code", &self.code)));
        let now = ui.input(|i| i.time);
        let copied_at: Option<f64> = ui.data(|d| d.get_temp(id));
        let showing_check = copied_at.is_some_and(|t| now - t < 2.0);
        let mut copied = false;
        let w = ui.available_width();
        let r = Frame::new()
            .fill(col(c.bg_surface_1))
            .stroke(Stroke::new(fd::BORDER_WIDTH_DEFAULT, col(c.border_subtle)))
            .corner_radius(radius(fd::RADIUS_LG))
            .show(ui, |ui| {
                ui.set_width(w - 2.0);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.vertical(|ui| {
                    // 헤더 36
                    let (hr, _) = ui.allocate_exact_size(vec2(w - 2.0, 36.0), Sense::hover());
                    if let Some(t) = &self.title {
                        ui.painter().text(pos2(hr.left() + 12.0, hr.center().y), Align2::LEFT_CENTER, t, font(ty::C1), col(c.text_tertiary));
                    }
                    ui.painter().hline(hr.x_range(), hr.bottom() - 0.5, Stroke::new(1.0, col(c.border_subtle)));
                    let br = Rect::from_center_size(pos2(hr.right() - 4.0 - 14.0, hr.center().y), vec2(28.0, 28.0));
                    let (ic, label) = if showing_check { (crate::icons::CHECK, crate::strings(ui.ctx()).copied.clone()) } else { (crate::icons::COPY, crate::strings(ui.ctx()).copy_code.clone()) };
                    if crate::util::place(ui, br, |ui| ui.add(IconButton::new(ic, label).size(Size::Sm))).clicked() {
                        ui.ctx().copy_text(self.code.clone());
                        ui.data_mut(|d| d.insert_temp(id, now));
                        copied = true;
                    }
                    if showing_check { ui.ctx().request_repaint_after(std::time::Duration::from_millis(250)); }
                    // 본문
                    let line_h = 20.0;
                    let lines: Vec<&str> = self.code.split('\n').collect();
                    Frame::new().inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing = vec2(16.0, 0.0);
                            if self.line_numbers {
                                let mut job = egui::text::LayoutJob::default();
                                for (i, _) in lines.iter().enumerate() {
                                    let mut f = egui::TextFormat::simple(font(ty::C1), col(c.text_tertiary));
                                    f.line_height = Some(line_h);
                                    job.append(&format!("{}{}", i + 1, if i + 1 < lines.len() { "\n" } else { "" }), 0.0, f);
                                }
                                job.halign = Align::RIGHT;
                                let g = ui.painter().layout_job(job);
                                let (nr, _) = ui.allocate_exact_size(vec2(24.0, g.size().y), Sense::hover());
                                ui.painter().galley(pos2(nr.right(), nr.top()), g, col(c.text_tertiary));
                            }
                            egui::ScrollArea::horizontal().id_salt(id.with("scroll")).show(ui, |ui| {
                                let mut job = egui::text::LayoutJob::default();
                                let fmt = |color: egui::Color32| {
                                    let mut f = egui::TextFormat::simple(mono(13.0), color);
                                    f.line_height = Some(line_h);
                                    f
                                };
                                match self.language {
                                    Some(lang) => {
                                        use crate::highlight::Tok;
                                        for (range, t) in crate::highlight::tokenize(&self.code, lang) {
                                            let color = match t {
                                                Tok::Comment => c.text_tertiary,
                                                Tok::Str => c.feedback_success,
                                                Tok::Number => c.feedback_warning,
                                                Tok::Keyword => c.brand_fg,
                                                Tok::Function => c.feedback_info,
                                                Tok::Punct => c.text_secondary,
                                                Tok::Type | Tok::Plain => c.text_primary,
                                            };
                                            job.append(&self.code[range], 0.0, fmt(col(color)));
                                        }
                                    }
                                    None => job.append(&self.code, 0.0, fmt(col(c.text_primary))),
                                }
                                job.wrap.max_width = f32::INFINITY;
                                let g = ui.painter().layout_job(job);
                                let (cr, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                                ui.painter().galley(cr.min, g, col(c.text_primary));
                            });
                        });
                    });
                });
            });
        r.response.widget_info(|| WidgetInfo::labeled(Role::Code, true, self.title.clone().unwrap_or_default()));
        CodeBlockResponse { response: r.response, copied }
    }
}

// ───────────────────────── Timeline
/// Figma: Timeline · Tone
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TimelineTone {
    #[default]
    Neutral,
    Brand,
    Success,
    Danger,
}

/// 활동 하나
#[derive(Clone, Debug)]
pub struct TimelineItem {
    actor: Option<String>,
    title: String,
    time: Option<String>,
    icon: Option<char>,
    tone: TimelineTone,
    comment: Option<String>,
}

impl TimelineItem {
    /// 제목 (예: "Onboarding-Guide.pdf를 올렸어요")
    pub fn new(title: impl Into<String>) -> Self {
        Self { actor: None, title: title.into(), time: None, icon: None, tone: TimelineTone::Neutral, comment: None }
    }
    /// 제목 앞 행동자 (B4)
    pub fn actor(mut self, a: impl Into<String>) -> Self { self.actor = Some(a.into()); self }
    /// 같은 줄 오른쪽 시간 (C1 tertiary)
    pub fn time(mut self, t: impl Into<String>) -> Self { self.time = Some(t.into()); self }
    /// 점 대신 아이콘 원 (24, surface-3 + 아이콘 14)
    pub fn icon(mut self, i: char) -> Self { self.icon = Some(i); self }
    pub fn tone(mut self, t: TimelineTone) -> Self { self.tone = t; self }
    /// 아래 댓글 상자 (surface-1 + border/subtle, radius lg, 패딩 12, B3)
    pub fn comment(mut self, c: impl Into<String>) -> Self { self.comment = Some(c.into()); self }
}

/// 세로 활동 기록 (Figma: Timeline). 레일 폭 24 (점 8 · 아이콘 원 24), 연결선 1px border/subtle, 레일과 내용 사이 12, 항목 사이 16.
#[must_use = "show(ui)로 그려야 해요"]
#[derive(Default)]
pub struct Timeline {
    items: Vec<TimelineItem>,
}

impl Timeline {
    pub fn new() -> Self { Self { items: vec![] } }
    pub fn item(mut self, it: TimelineItem) -> Self { self.items.push(it); self }

    pub fn show(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let w = ui.available_width();
        let mut markers: Vec<Rect> = vec![];
        let resp = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 16.0);
                for it in &self.items {
                    let top = ui.cursor().top();
                    let left = ui.cursor().left();
                    let mut first_center = top + ty::B3.line_height / 2.0;
                    let content_rect = Rect::from_min_size(pos2(left + 24.0 + 12.0, top), vec2(w - 36.0, 0.0));
                    let inner = ui.scope_builder(UiBuilder::new().max_rect(Rect::from_min_size(content_rect.min, vec2(content_rect.width(), f32::INFINITY))), |ui| {
                        ui.set_width(content_rect.width());
                        ui.spacing_mut().item_spacing = vec2(0.0, 8.0);
                        // 제목 줄 (행동자 B4 + 제목 B3) + 오른쪽 시간 — 직접 그려 첫 줄 가운데에 맞춘다
                        let row_w = ui.available_width();
                        let tg = it.time.as_ref().map(|t| ui.painter().layout_no_wrap(t.clone(), font(ty::C1), col(c.text_tertiary)));
                        let tw = tg.as_ref().map_or(0.0, |g| g.size().x + 12.0);
                        let mut job = egui::text::LayoutJob::default();
                        if let Some(a) = &it.actor {
                            job.append(a, 0.0, egui::TextFormat::simple(font(ty::B4), col(c.text_primary)));
                            job.append(" ", 0.0, egui::TextFormat::simple(font(ty::B3), col(c.text_primary)));
                        }
                        job.append(&it.title, 0.0, egui::TextFormat::simple(font(ty::B3), col(c.text_primary)));
                        job.wrap.max_width = (row_w - tw).max(40.0);
                        let g = ui.painter().layout_job(job);
                        let first_h = g.rows.first().map_or(ty::B3.line_height, |r| r.height());
                        let (rr, _) = ui.allocate_exact_size(vec2(row_w, g.size().y.max(first_h)), Sense::hover());
                        first_center = rr.top() + first_h / 2.0;
                        ui.painter().galley(rr.min, g, col(c.text_primary));
                        if let Some(tg) = tg {
                            let ty_ = first_center - tg.size().y / 2.0;
                            ui.painter().galley(pos2(rr.right() - tg.size().x, ty_), tg, col(c.text_tertiary));
                        }
                        if let Some(cm) = &it.comment {
                            Frame::new()
                                .fill(col(c.bg_surface_1))
                                .stroke(Stroke::new(1.0, col(c.border_subtle)))
                                .corner_radius(radius(fd::RADIUS_LG))
                                .inner_margin(Margin::same(12))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(RichText::new(cm).font(font(ty::B3)).color(col(c.text_primary)));
                                });
                        }
                    });
                    // 레일 표식: 제목 첫 줄 가운데
                    let cy = first_center;
                    let cx = left + 12.0;
                    let tone = match it.tone {
                        TimelineTone::Neutral => c.icon_secondary,
                        TimelineTone::Brand => c.brand_fg,
                        TimelineTone::Success => c.feedback_success,
                        TimelineTone::Danger => c.feedback_danger,
                    };
                    let p = ui.painter();
                    let m = if let Some(ic) = it.icon {
                        let r = Rect::from_center_size(pos2(cx, cy), vec2(24.0, 24.0));
                        p.circle_filled(r.center(), 12.0, col(c.bg_surface_3));
                        p.text(r.center(), Align2::CENTER_CENTER, ic, icon_font(14.0), col(tone));
                        r
                    } else {
                        let r = Rect::from_center_size(pos2(cx, cy), vec2(8.0, 8.0));
                        p.circle_filled(r.center(), 4.0, col(tone));
                        r
                    };
                    markers.push(m);
                    let _ = inner;
                }
            })
            .response;
        // 연결선: 표식 사이 (위 표식 아래 4 ~ 아래 표식 위 4)
        for pair in markers.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let y0 = a.bottom() + 4.0;
            let y1 = b.top() - 4.0;
            if y1 > y0 { ui.painter().vline(a.center().x.round() + 0.5, y0..=y1, Stroke::new(1.0, col(c.border_subtle))); }
        }
        let name = crate::strings(&resp.ctx).activity.clone();
        resp.widget_info(|| WidgetInfo::labeled(Role::Feed, true, &name));
        resp
    }
}

// ───────────────────────── Inline Edit
#[derive(Clone, Default)]
struct EditState {
    editing: bool,
    draft: String,
    focus_once: bool,
}

/// [`InlineEdit::show`] 결과
pub struct InlineEditResponse {
    pub response: Response,
    /// 이번 프레임에 저장됐는지 (값이 바뀐 경우만)
    pub committed: bool,
    /// 편집 중인지
    pub editing: bool,
}

/// 그 자리에서 이름 바꾸기 (Figma: Inline Edit).
/// 보기: 글자 + hover 시 state/hover 배경 · radius sm · 패딩 2 6 + 오른쪽 `pencil` 14. 클릭 · Enter로 편집.
/// 편집: 같은 자리 Input sm(28) + Ghost sm `check` · `x` (사이 4). Enter 저장, Esc 취소, 바깥 클릭 = 저장. 빈 값이면 원래 값.
#[must_use = "show(ui)로 그려야 해요"]
pub struct InlineEdit<'a> {
    id: Id,
    value: &'a mut String,
    text_style: TypeStyle,
    min_width: f32,
    enabled: bool,
    filled: bool,
}

impl<'a> InlineEdit<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, value: &'a mut String) -> Self {
        Self { id: Id::unique(("ult-inline-edit", id_salt)), value, text_style: ty::B3, min_width: 160.0, enabled: true, filled: true }
    }
    /// 글자 크기 (기본 B3; 제목이면 S2 등)
    pub fn text_style(mut self, t: TypeStyle) -> Self { self.text_style = t; self }
    /// 편집 입력 최소 폭 (기본 160)
    pub fn min_width(mut self, w: f32) -> Self { self.min_width = w; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 편집 입력 바탕 채우기 (기본 true). false면 바탕 없이 테두리만
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }

    pub fn show(self, ui: &mut Ui) -> InlineEditResponse {
        let c = colors(ui.ctx());
        let strs = crate::strings(ui.ctx());
        let enabled = self.enabled && ui.is_enabled();
        let mut st: EditState = ui.data(|d| d.get_temp(self.id)).unwrap_or_default();
        let mut committed = false;
        let response;
        if !st.editing {
            let g = ui.painter().layout_no_wrap(self.value.clone(), font(self.text_style), Color32::PLACEHOLDER);
            let h = (g.size().y + 4.0).max(self.text_style.line_height + 4.0);
            let w = 6.0 + g.size().x + 6.0 + 14.0 + 6.0;
            let (rect, r) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
            r.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, (strs.rename)(self.value)));
            let hot = enabled && (r.hovered() || r.has_focus());
            let p = ui.painter();
            if hot { p.rect_filled(rect, radius(fd::RADIUS_SM), hover_fill(ui)); }
            p.galley(pos2(rect.left() + 6.0, rect.center().y - g.size().y / 2.0), g, col(c.text_primary));
            if hot {
                p.text(pos2(rect.right() - 6.0 - 7.0, rect.center().y), Align2::CENTER_CENTER, crate::icons::PENCIL, icon_font(14.0), col(c.icon_secondary));
            }
            if r.has_focus() { crate::button::paint_focus_ring(ui, rect, radius(fd::RADIUS_SM)); }
            if r.clicked() || (r.has_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
                st = EditState { editing: true, draft: self.value.clone(), focus_once: true };
            }
            response = if enabled { r.on_hover_cursor(egui::CursorIcon::Text) } else { r };
        } else {
            // 편집: 입력 28 + 버튼 28 × 2 (사이 4)
            let g = ui.painter().layout_no_wrap(st.draft.clone(), font(ty::B3), Color32::PLACEHOLDER);
            let iw = (g.size().x + 20.0 + 24.0).max(self.min_width);
            let h = fd::SIZE_CONTROL_SM;
            let (rect, outer) = ui.allocate_exact_size(vec2(iw + 4.0 + 28.0 + 4.0 + 28.0, h), Sense::hover());
            let field = Rect::from_min_size(rect.min, vec2(iw, h));
            let ok_r = Rect::from_min_size(pos2(field.right() + 4.0, rect.top()), vec2(28.0, 28.0));
            let x_r = Rect::from_min_size(pos2(ok_r.right() + 4.0, rect.top()), vec2(28.0, 28.0));
            let te_id = self.id.with("te");
            let bg_idx = ui.painter().add(egui::Shape::Noop);
            let inner = Rect::from_min_max(pos2(field.left() + 11.0, field.top() + 1.0), pos2(field.right() - 11.0, field.bottom() - 1.0));
            let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
            let te = child.add(
                TextEdit::singleline(&mut st.draft)
                    .id(te_id)
                    .frame(Frame::NONE)
                    .margin(Margin::ZERO)
                    .font(font(ty::B3))
                    .text_color(col(c.text_primary))
                    .desired_width(inner.width())
                    .align(Align2::LEFT_CENTER),
            );
            crate::input_group::name_node(&te, &strs.new_name);
            if st.focus_once {
                te.request_focus();
                st.focus_once = false;
            }
            let focused = te.has_focus() || ui.memory(|m| m.has_focus(te_id));
            ui.painter().set(
                bg_idx,
                egui::epaint::RectShape::new(field, radius(fd::RADIUS_MD), crate::field::field_bg(ui, false, focused, self.filled), Stroke::new(1.0, col(if focused { c.border_focus } else { c.border_default })), StrokeKind::Inside),
            );
            let ok = crate::util::place(ui, ok_r, |ui| ui.add(IconButton::new(crate::icons::CHECK, strs.save.clone()).size(Size::Sm)));
            let cancel = crate::util::place(ui, x_r, |ui| ui.add(IconButton::new(crate::icons::X, strs.cancel.clone()).size(Size::Sm)));
            let (enter, esc) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
            let over_buttons = ui.rect_contains_pointer(ok_r) || ui.rect_contains_pointer(x_r);
            let mut commit = ok.clicked() || (te.lost_focus() && enter);
            let mut cancel_now = cancel.clicked() || esc;
            if te.lost_focus() && !enter && !esc && !over_buttons { commit = true; }
            if cancel_now { commit = false; }
            if commit {
                let v = st.draft.trim().to_owned();
                if !v.is_empty() && v != *self.value {
                    *self.value = v;
                    committed = true;
                }
                st = EditState::default();
                cancel_now = false;
            }
            if cancel_now { st = EditState::default(); }
            response = outer;
        }
        let editing = st.editing;
        ui.data_mut(|d| d.insert_temp(self.id, st));
        InlineEditResponse { response, committed, editing }
    }
}
