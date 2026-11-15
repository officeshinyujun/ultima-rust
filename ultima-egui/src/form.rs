//! Form · FormSection · ErrorSummary · SettingRow + 간단한 검사 규칙 (Figma: FORM · TEMPLATE · SETTINGS)
use egui::{pos2, vec2, Align, Id, InnerResponse, Layout, Response, RichText, Role, Sense, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{galley_wrap, hline, paint_icon};
use crate::button::paint_focus_ring;
use crate::theme::{col, colors, font, radius};

type Slot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// 폼 전체 (세로, 사이 24 · 섹션끼리는 32)
#[derive(Default)]
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct Form;

impl Form {
    pub fn new() -> Self { Self }
    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 24.0;
            add(ui)
        })
    }
}

/// 폼 묶음: 제목 S2 + 설명 B3 text/secondary (사이 4) + 오른쪽 동작, 본문 사이 16.
/// `settings(true)`면 본문이 SettingRow 목록이라 간격 0 (행끼리 선으로 나뉨).
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct FormSection<'a> {
    title: String,
    description: Option<String>,
    actions: Option<Slot<'a>>,
    settings: bool,
}

impl<'a> FormSection<'a> {
    pub fn new(title: impl Into<String>) -> Self { Self { title: title.into(), description: None, actions: None, settings: false } }
    pub fn description(mut self, d: impl Into<String>) -> Self { self.description = Some(d.into()); self }
    pub fn actions(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.actions = Some(Box::new(f)); self }
    pub fn settings(mut self, on: bool) -> Self { self.settings = on; self }

    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let c = colors(ui.ctx());
        // 바로 앞이 FormSection이면 8을 더해 섹션 사이 32
        let key = ui.scope_id().with("ult-last-section-bottom");
        if let Some(prev) = ui.data(|d| d.get_temp::<f32>(key)) {
            if (ui.cursor().top() - prev - ui.spacing().item_spacing.y).abs() < 0.5 { ui.add_space(8.0); }
        }
        let inner = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 16.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                let w = ui.available_width();
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if let Some(f) = self.actions { f(ui); }
                    let rest = ui.available_width().min(w);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.set_width(rest);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(RichText::new(&self.title).font(font(ty::S2)).color(col(c.text_primary)));
                        if let Some(d) = &self.description {
                            ui.label(RichText::new(d).font(font(ty::B3)).color(col(c.text_secondary)));
                        }
                    });
                });
            });
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = if self.settings { 0.0 } else { 16.0 };
                body(ui)
            }).inner
        });
        let bottom = inner.response.rect.bottom();
        ui.data_mut(|d| d.insert_temp(key, bottom));
        inner
    }
}

/// 제출 실패 요약 (Figma: Error Summary). feedback/danger-bg + circle-x, 항목을 누르면 그 필드로 포커스.
///
/// ```ignore
/// ui.add(ErrorSummary::new("입력한 내용을 확인해 주세요").item("이름을 입력해 주세요", name_id));
/// ```
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct ErrorSummary {
    title: String,
    items: Vec<(String, Option<Id>)>,
    focus: bool,
}

impl ErrorSummary {
    pub fn new(title: impl Into<String>) -> Self { Self { title: title.into(), items: Vec::new(), focus: false } }
    /// 항목 (누르면 `field` Id에 포커스 — 예: `TextEdit::id(…)`로 준 Id)
    pub fn item(mut self, message: impl Into<String>, field: Id) -> Self { self.items.push((message.into(), Some(field))); self }
    /// 이동할 필드가 없는 항목
    pub fn message(mut self, message: impl Into<String>) -> Self { self.items.push((message.into(), None)); self }
    /// 이번 프레임에 요약 자체로 포커스 (제출 실패 직후)
    pub fn request_focus(mut self, on: bool) -> Self { self.focus = on; self }
}

impl Widget for ErrorSummary {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let fr = egui::Frame::new().fill(col(c.feedback_danger_bg)).corner_radius(radius(fd::RADIUS_LG)).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let (ir, _) = ui.allocate_exact_size(vec2(16.0, 20.0), Sense::hover());
                paint_icon(ui.painter(), pos2(ir.center().x, ir.top() + 10.0), crate::icons::CIRCLE_X, 16.0, col(c.feedback_danger));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(RichText::new(&self.title).font(font(ty::B4)).color(col(c.text_primary)));
                    for (msg, field) in &self.items {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let (br, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                            ui.painter().circle_filled(pos2(br.left() + 8.0, br.center().y), 2.0, col(c.feedback_danger));
                            let link = ui.add(egui::Label::new(RichText::new(msg).font(font(ty::B3)).color(col(c.feedback_danger)).underline()).sense(if field.is_some() { Sense::click() } else { Sense::hover() }));
                            if let Some(id) = field {
                                if link.clicked() { ui.memory_mut(|m| m.request_focus(*id)); }
                                if link.has_focus() { paint_focus_ring(ui, link.rect, radius(fd::RADIUS_XS)); }
                                link.on_hover_cursor(egui::CursorIcon::PointingHand);
                            }
                        });
                    }
                });
            });
        });
        let id = Id::unique(("ult-error-summary", &self.title));
        let resp = ui.interact(fr.response.rect, id, Sense::focusable_noninteractive());
        resp.widget_info(|| WidgetInfo::labeled(Role::Alert, true, &self.title));
        if self.focus { resp.request_focus(); }
        if resp.has_focus() { paint_focus_ring(ui, fr.response.rect, radius(fd::RADIUS_LG)); }
        resp
    }
}

/// 설정 한 줄 (Figma: Setting Row): 왼쪽 제목 B4 + 설명 C1 text/tertiary(사이 2), 오른쪽 컨트롤(사이 24).
/// 위아래 16, 아래 border/subtle (`last(true)`면 생략).
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct SettingRow {
    title: String,
    description: Option<String>,
    last: bool,
}

impl SettingRow {
    pub fn new(title: impl Into<String>) -> Self { Self { title: title.into(), description: None, last: false } }
    pub fn description(mut self, d: impl Into<String>) -> Self { self.description = Some(d.into()); self }
    /// 마지막 줄 (아래 선 없음)
    pub fn last(mut self, on: bool) -> Self { self.last = on; self }

    pub fn show<R>(self, ui: &mut Ui, control: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let c = colors(ui.ctx());
        let w = ui.available_width();
        let inner = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(16.0);
            let r = ui.horizontal(|ui| {
                ui.set_width(w);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 24.0;
                    let out = control(ui);
                    let tw = ui.available_width();
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.set_width(tw);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let tg = galley_wrap(ui, &self.title, font(ty::B4), tw);
                        let (tr, _) = ui.allocate_exact_size(tg.size(), Sense::hover());
                        ui.painter().galley(tr.min, tg, col(c.text_primary));
                        if let Some(d) = &self.description {
                            let dg = galley_wrap(ui, d, font(ty::C1), tw);
                            let (dr, _) = ui.allocate_exact_size(dg.size(), Sense::hover());
                            ui.painter().galley(dr.min, dg, col(c.text_tertiary));
                        }
                    });
                    out
                }).inner
            }).inner;
            ui.add_space(16.0);
            r
        });
        if !self.last {
            let rect = inner.response.rect;
            hline(ui.painter(), rect.left(), rect.left() + w, rect.bottom() - 1.0, col(c.border_subtle));
        }
        inner
    }
}

/// 검사 규칙 (간단한 폼 검사용)
pub enum Rule {
    /// 비어 있으면 오류
    Required(String),
    /// 글자 수 최소
    MinLen(usize, String),
    /// 글자 수 최대
    MaxLen(usize, String),
    /// 맞지 않으면 오류 (예: 이메일 모양)
    Pattern(fn(&str) -> bool, String),
    /// 직접 검사 — 오류 메시지를 돌려준다
    Custom(Box<dyn Fn(&str) -> Option<String>>),
}

/// 규칙을 차례로 검사해 첫 오류 메시지를 돌려준다. `Required`가 없으면 빈 값은 통과.
pub fn validate(value: &str, rules: &[Rule]) -> Option<String> {
    let v = value.trim();
    for r in rules {
        let err = match r {
            Rule::Required(m) => v.is_empty().then(|| m.clone()),
            _ if v.is_empty() => None,
            Rule::MinLen(n, m) => (v.chars().count() < *n).then(|| m.clone()),
            Rule::MaxLen(n, m) => (v.chars().count() > *n).then(|| m.clone()),
            Rule::Pattern(f, m) => (!f(v)).then(|| m.clone()),
            Rule::Custom(f) => f(v),
        };
        if err.is_some() { return err; }
    }
    None
}

/// 이메일 모양인지 (간단 검사: 이름@도메인.끝)
pub fn looks_like_email(s: &str) -> bool {
    let mut parts = s.split('@');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(a), Some(b), None) => !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.'),
        _ => false,
    }
}
