//! Accordion · AccordionItem · Collapsible (Figma: Accordion Item)
//! 헤더 44: 제목 B4 + chevron 16 (열리면 위로, 200ms). 내용 B3 text/secondary, 아래 16. 항목 사이 border/subtle.
//! ↑ ↓ Home End로 헤더 사이를 이동.
use egui::{pos2, vec2, Id, InnerResponse, Key, Rect, Response, Role, Sense, Ui, UiBuilder, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{galley, hline, paint_chevron, paint_galley_left};
use crate::button::paint_focus_ring;
use crate::theme::{col, colors, font, radius};
use crate::util::fade;

const ANIM: f32 = fd::MOTION_DURATION_BASE_MS as f32 / 1000.0;

/// 열고 닫히는 내용 영역 (높이 애니메이션). 여닫는 단추는 호출하는 쪽이 만든다.
///
/// ```ignore
/// if ui.add(Button::new("자세히").ghost()).clicked() { open = !open; }
/// Collapsible::new("details", open).show(ui, |ui| { ui.label("…"); });
/// ```
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct Collapsible {
    id: Id,
    open: bool,
}

impl Collapsible {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, open: bool) -> Self { Self { id: Id::unique(("ult-collapsible", id_salt)), open } }

    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<Option<R>> {
        collapsible_body(ui, self.id, self.open, content)
    }
}

/// 공용: t(0~1)만큼 펼친 내용. 높이는 지난 프레임에 잰 값을 쓴다.
fn collapsible_body<R>(ui: &mut Ui, id: Id, open: bool, content: impl FnOnce(&mut Ui) -> R) -> InnerResponse<Option<R>> {
    let t = ui.ctx().animate_bool_with_time(id.with("t"), open, ANIM);
    if t <= 0.0 {
        let (_, r) = ui.allocate_exact_size(vec2(ui.available_width(), 0.0), Sense::hover());
        return InnerResponse::new(None, r);
    }
    let full_h: f32 = ui.data(|d| d.get_temp(id.with("h"))).unwrap_or(0.0);
    let top = ui.cursor().min;
    let w = ui.available_width();
    let shown = if t >= 1.0 { f32::INFINITY } else { full_h * t };
    let clip = Rect::from_min_size(top, vec2(w, if shown.is_finite() { shown } else { 1.0e6 }));
    let mut child = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_size(top, vec2(w, 1.0e6))).id_salt(id.with("c")));
    child.set_clip_rect(clip.intersect(ui.clip_rect()));
    let out = content(&mut child);
    let h = child.min_rect().height();
    ui.data_mut(|d| d.insert_temp(id.with("h"), h));
    let alloc_h = if t >= 1.0 { h } else { (h * t).min(h) };
    let (_, r) = ui.allocate_exact_size(vec2(w, alloc_h), Sense::hover());
    if t < 1.0 { ui.ctx().request_repaint(); }
    InnerResponse::new(Some(out), r)
}

/// 접고 펴는 목록. `multiple(true)`면 여러 개 동시에 열림.
///
/// ```ignore
/// Accordion::new("faq").default_open(0).show(ui, |acc| {
///     acc.item("공유 링크는 언제 만료되나요?", |ui| { ui.label("기본은 7일이에요."); });
///     acc.item("삭제한 파일은?", |ui| { … });
/// });
/// ```
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct Accordion {
    id: Id,
    multiple: bool,
    collapsible: bool,
    default_open: Vec<usize>,
}

impl Accordion {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self { id: Id::unique(("ult-accordion", id_salt)), multiple: false, collapsible: true, default_open: Vec::new() }
    }
    /// 여러 항목 동시 열림 (기본: 하나만)
    pub fn multiple(mut self, on: bool) -> Self { self.multiple = on; self }
    /// 하나만 열림일 때 열린 항목을 다시 눌러 닫을 수 있는지 (기본 true)
    pub fn collapsible(mut self, on: bool) -> Self { self.collapsible = on; self }
    /// 처음 열어 둘 항목
    pub fn default_open(mut self, index: usize) -> Self { self.default_open.push(index); self }

    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut AccordionUi<'_>) -> R) -> InnerResponse<R> {
        let open: Vec<usize> = ui.data(|d| d.get_temp(self.id.with("open"))).unwrap_or_else(|| self.default_open.clone());
        let prev_ids: Vec<Id> = ui.data(|d| d.get_temp(self.id.with("ids"))).unwrap_or_default();
        let inner = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut acc = AccordionUi { ui, id: self.id, multiple: self.multiple, collapsible: self.collapsible, open, index: 0, ids: Vec::new(), prev_ids };
            let r = add(&mut acc);
            let AccordionUi { open, ids, .. } = acc;
            (r, open, ids)
        });
        let (r, open, ids) = inner.inner;
        ui.data_mut(|d| {
            d.insert_temp(self.id.with("open"), open);
            d.insert_temp(self.id.with("ids"), ids);
        });
        InnerResponse::new(r, inner.response)
    }
}

/// [`Accordion::show`] 안에서 항목을 더하는 손잡이
pub struct AccordionUi<'u> {
    ui: &'u mut Ui,
    id: Id,
    multiple: bool,
    collapsible: bool,
    open: Vec<usize>,
    index: usize,
    ids: Vec<Id>,
    prev_ids: Vec<Id>,
}

impl AccordionUi<'_> {
    /// 항목 하나. 헤더 Response를 돌려준다 (눌림 = 여닫힘)
    pub fn item(&mut self, title: &str, content: impl FnOnce(&mut Ui)) -> Response { self.item_ext(title, false, content) }
    /// 누를 수 없는 항목
    pub fn item_disabled(&mut self, title: &str, content: impl FnOnce(&mut Ui)) -> Response { self.item_ext(title, true, content) }
    /// 지금 열려 있는 항목들
    pub fn open_items(&self) -> &[usize] { &self.open }

    fn item_ext(&mut self, title: &str, disabled: bool, content: impl FnOnce(&mut Ui)) -> Response {
        let i = self.index;
        self.index += 1;
        let ui = &mut *self.ui;
        let c = colors(ui.ctx());
        let hid = self.id.with(("item", i));
        let is_open = self.open.contains(&i);
        let enabled = !disabled && ui.is_enabled();
        if enabled { self.ids.push(hid); }
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), if enabled { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| WidgetInfo::selected(Role::Button, enabled, is_open, title));
        if resp.clicked() {
            if is_open {
                if self.multiple || self.collapsible { self.open.retain(|&k| k != i); }
            } else if self.multiple {
                self.open.push(i);
            } else {
                self.open = vec![i];
            }
        }
        if resp.has_focus() {
            let list = &self.prev_ids;
            if let Some(pos) = list.iter().position(|&x| x == hid) {
                let n = list.len();
                let target = ui.input(|inp| {
                    if inp.key_pressed(Key::ArrowDown) { Some(list[(pos + 1) % n]) }
                    else if inp.key_pressed(Key::ArrowUp) { Some(list[(pos + n - 1) % n]) }
                    else if inp.key_pressed(Key::Home) { Some(list[0]) }
                    else if inp.key_pressed(Key::End) { Some(list[n - 1]) }
                    else { None }
                });
                if let Some(t) = target { ui.memory_mut(|m| m.request_focus(t)); }
            }
        }
        let now_open = self.open.contains(&i);
        let t = ui.ctx().animate_bool_with_time(hid.with("chev"), now_open, ANIM);
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        let p = ui.painter();
        let g = galley(ui, title, font(ty::B4));
        paint_galley_left(p, rect.left(), rect.center().y, g, fade(col(c.text_primary), a), rect.width() - 24.0);
        let chev = if enabled && resp.hovered() { c.icon_primary } else { c.icon_secondary };
        paint_chevron(p, pos2(rect.right() - 8.0, rect.center().y), fd::SIZE_ICON_SM, t, fade(col(chev), a));
        if resp.has_focus() { paint_focus_ring(ui, rect.shrink(fd::STATE_FOCUS_OFFSET * 2.0 + 1.0), radius(fd::RADIUS_SM)); }
        let resp = if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
        collapsible_body(ui, hid.with("body"), now_open, |ui| {
            ui.visuals_mut().override_text_color = Some(col(c.text_secondary));
            ui.style_mut().override_font_id = Some(font(ty::B3));
            ui.spacing_mut().item_spacing.y = 8.0;
            content(ui);
            ui.add_space(16.0);
        });
        let (line, _) = ui.allocate_exact_size(vec2(rect.width(), fd::BORDER_WIDTH_DEFAULT), Sense::hover());
        hline(ui.painter(), line.left(), line.right(), line.top(), col(c.border_subtle));
        resp
    }
}
