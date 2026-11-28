//! 목록 고르기: Combobox · MultiSelect (Figma: Combobox · Multi Select)
//! 목록 패널 = Menu 모양 (surface-2 · border/default · Shadow/400 · radius/lg · 패딩 4), 항목 32 · radius/md,
//! 활성(키보드 · 마우스) 항목만 hover-raised, 선택은 체크(단일) · 체크박스(다중).
use egui::{
    pos2, vec2, Align2, Color32, Frame, Id, Key, Margin, Modifiers, Popup, PopupAnchor, Rect, Response, Role, Sense, Stroke,
    StrokeKind, TextEdit, Ui, Widget, WidgetInfo,
};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::button::hover_fill;
use crate::overlay::popup_frame;
use crate::theme::{col, colors, font, icon_font, radius};
use crate::util::fade;

/// 목록 항목
#[derive(Clone, Debug, PartialEq)]
pub struct PickerOption {
    pub value: String,
    pub label: String,
    pub icon: Option<char>,
    pub keywords: Vec<String>,
    pub disabled: bool,
}

impl PickerOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), icon: None, keywords: vec![], disabled: false }
    }
    pub fn icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }
    /// 검색에 함께 쓰일 말
    pub fn keywords(mut self, k: &[&str]) -> Self { self.keywords = k.iter().map(|s| s.to_string()).collect(); self }
    pub fn disabled(mut self, on: bool) -> Self { self.disabled = on; self }
    fn matches(&self, q: &str) -> bool {
        let q = q.trim().to_lowercase();
        q.is_empty() || self.label.to_lowercase().contains(&q) || self.keywords.iter().any(|k| k.to_lowercase().contains(&q))
    }
}

/// 필드 상태
#[derive(Clone, Copy)]
pub(crate) struct FieldLook {
    pub hovered: bool,
    pub focused: bool,
    pub invalid: bool,
    pub enabled: bool,
    /// false = 바탕 없이 테두리만 (`.filled(false)`)
    pub filled: bool,
}

/// 필드 틀: bg/field (hover면 state/hover, `filled == false`면 투명), 1px border default → hover → focus, danger(오류), radius/md
pub(crate) fn paint_field(ui: &Ui, rect: Rect, look: FieldLook) {
    let c = colors(ui.ctx());
    let border = if look.invalid { c.feedback_danger } else if look.focused { c.border_focus } else if look.hovered { c.border_hover } else { c.border_default };
    let bg = crate::field::field_bg(ui, look.hovered, look.focused, look.filled);
    let a = if look.enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
    ui.painter().rect(rect, radius(fd::RADIUS_MD), fade(bg, a), Stroke::new(fd::BORDER_WIDTH_DEFAULT, fade(col(border), a)), StrokeKind::Inside);
}

#[derive(Clone, Default)]
struct ListState {
    open: bool,
    active: usize,
    query: String,
    editing: bool,
}

/// 목록 패널 안 항목 하나. 반환: 클릭됨
fn option_row(ui: &mut Ui, o: &PickerOption, active: bool, checked: Option<bool>, single_selected: bool) -> (Response, bool) {
    let c = colors(ui.ctx());
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, fd::SIZE_CONTROL_MD), if o.disabled { Sense::hover() } else { Sense::click() });
    resp.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, !o.disabled, checked.unwrap_or(single_selected), &o.label));
    let p = ui.painter();
    if active && !o.disabled { p.rect_filled(rect, radius(fd::RADIUS_MD), hover_fill(ui)); }
    let a = if o.disabled { fd::STATE_OPACITY_DISABLED } else { 1.0 };
    let mut x = rect.left() + 8.0;
    let cy = rect.center().y;
    if let Some(on) = checked {
        let b = Rect::from_center_size(pos2(x + 8.0, cy), vec2(16.0, 16.0));
        if on {
            p.rect_filled(b, radius(fd::RADIUS_XS), fade(col(c.action_primary), a));
            p.text(b.center(), Align2::CENTER_CENTER, crate::icons::CHECK, icon_font(12.0), fade(col(c.text_on_action), a));
        } else {
            p.rect(b, radius(fd::RADIUS_XS), fade(col(c.bg_field), a), Stroke::new(1.0, fade(col(c.border_strong), a)), StrokeKind::Inside);
        }
        x += 16.0 + 8.0;
    }
    if let Some(ic) = o.icon {
        let ic_c = if active { c.icon_primary } else { c.icon_secondary };
        p.text(pos2(x + 8.0, cy), Align2::CENTER_CENTER, ic, icon_font(16.0), fade(col(ic_c), a));
        x += 16.0 + 8.0;
    }
    p.text(pos2(x, cy), Align2::LEFT_CENTER, &o.label, font(ty::B3), fade(col(c.text_primary), a));
    if single_selected {
        p.text(pos2(rect.right() - 16.0, cy), Align2::CENTER_CENTER, crate::icons::CHECK, icon_font(16.0), col(c.icon_primary));
    }
    let clicked = resp.clicked();
    (resp, clicked)
}

fn move_active(list: &[&PickerOption], active: usize, dir: i32) -> usize {
    if list.is_empty() { return 0; }
    let mut i = active as i32;
    for _ in 0..list.len() {
        i = (i + dir).clamp(0, list.len() as i32 - 1);
        if !list[i as usize].disabled { return i as usize; }
        if i == 0 || i == list.len() as i32 - 1 { break; }
    }
    active.min(list.len() - 1)
}

// ───────────────────────── Combobox
/// 입력해서 거르는 단일 선택 (Figma: Combobox). ↑ ↓ Enter · Esc, 결과 없으면 "결과 없음"
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Combobox<'a> {
    id: Id,
    options: &'a [PickerOption],
    value: &'a mut Option<String>,
    placeholder: Option<String>,
    width: f32,
    invalid: bool,
    enabled: bool,
    filled: bool,
}

impl<'a> Combobox<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, options: &'a [PickerOption], value: &'a mut Option<String>) -> Self {
        Self { id: Id::unique(id_salt), options, value, placeholder: None, width: 240.0, invalid: false, enabled: true, filled: true }
    }
    pub fn placeholder(mut self, p: impl Into<String>) -> Self { self.placeholder = Some(p.into()); self }
    pub fn width(mut self, w: f32) -> Self { self.width = w; self }
    pub fn invalid(mut self, on: bool) -> Self { self.invalid = on; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 바탕 채우기 (기본 true). false면 어느 상태든 바탕 없이 테두리만
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

impl Widget for Combobox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let strs = crate::strings(ui.ctx());
        let placeholder = self.placeholder.clone().unwrap_or_else(|| strs.search_to_select.clone());
        let ctx = ui.ctx().clone();
        let c = colors(&ctx);
        let enabled = self.enabled && ui.is_enabled();
        let mut st: ListState = ctx.data(|d| d.get_temp(self.id)).unwrap_or_default();
        let label_of = |v: &Option<String>| v.as_ref().and_then(|v| self.options.iter().find(|o| &o.value == v)).map(|o| o.label.clone()).unwrap_or_default();
        if !st.editing { st.query = label_of(self.value); }

        let (rect, field) = ui.allocate_exact_size(vec2(self.width, fd::SIZE_CONTROL_MD), Sense::click());
        let text_rect = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top() + 1.0), pos2(rect.right() - 8.0 - 16.0 - 4.0, rect.bottom() - 1.0));
        let mut q = st.query.clone();
        let edit_id = self.id.with("edit");
        let has_focus = ctx.memory(|m| m.has_focus(edit_id));
        paint_field(ui, rect, FieldLook { hovered: field.hovered(), focused: has_focus, invalid: self.invalid, enabled, filled: self.filled });

        // 키보드 (그리기 전에 소비해야 TextEdit가 먹지 않는다)
        let filtered: Vec<&PickerOption> = self.options.iter().filter(|o| o.matches(if st.editing { &q } else { "" })).collect();
        let mut pick: Option<String> = None;
        if has_focus {
            ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowDown) { if st.open { st.active = move_active(&filtered, st.active, 1); } else { st.open = true; } }
                if i.consume_key(Modifiers::NONE, Key::ArrowUp) { st.active = move_active(&filtered, st.active, -1); }
                if st.open && i.consume_key(Modifiers::NONE, Key::Enter) {
                    if let Some(o) = filtered.get(st.active) { if !o.disabled { pick = Some(o.value.clone()); } }
                }
                if i.consume_key(Modifiers::NONE, Key::Escape) {
                    st.open = false;
                    st.editing = false;
                }
            });
        }
        let out = crate::util::place(ui, text_rect, |ui| ui.add(TextEdit::singleline(&mut q)
                .id(edit_id)
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .font(font(ty::B3))
                .text_color(col(c.text_primary))
                .hint_text(egui::RichText::new(&placeholder).color(col(c.text_tertiary)))
                .align(Align2::LEFT_CENTER)
                .interactive(enabled)));
        if out.changed() { st.editing = true; st.open = true; st.active = 0; st.query = q.clone(); }
        if out.gained_focus() { st.open = true; }
        if field.clicked() && enabled { out.request_focus(); st.open = !st.open; }
        let chev = if st.open { crate::icons::CHEVRON_UP } else { crate::icons::CHEVRON_DOWN };
        ui.painter().text(pos2(rect.right() - 8.0 - 8.0, rect.center().y), Align2::CENTER_CENTER, chev, icon_font(16.0), fade(col(c.icon_secondary), if enabled { 1.0 } else { 0.4 }));

        // 목록
        let filtered: Vec<&PickerOption> = self.options.iter().filter(|o| o.matches(if st.editing { &st.query } else { "" })).collect();
        if st.active >= filtered.len() { st.active = 0; }
        let mut popup_rect = None;
        if st.open && enabled {
            let shown = Popup::new(self.id.with("list"), ctx.clone(), PopupAnchor::from(rect), ui.layer_id())
                .open(true)
                .frame(popup_frame(&ctx))
                .gap(4.0)
                .width(self.width - 8.0)
                .align(egui::RectAlign::BOTTOM_START)
                .style(|s: &mut egui::Style| s.spacing.item_spacing = vec2(0.0, 2.0))
                .show(|ui| {
                    egui::ScrollArea::vertical().max_height(272.0).show(ui, |ui| {
                        if filtered.is_empty() {
                            Frame::new().inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                                ui.label(egui::RichText::new(&strs.no_results).font(font(ty::C1)).color(col(c.text_tertiary)));
                            });
                        }
                        for (i, o) in filtered.iter().enumerate() {
                            let sel = self.value.as_deref() == Some(o.value.as_str());
                            let (r, clicked) = option_row(ui, o, i == st.active, None, sel);
                            if r.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) { st.active = i; }
                            if clicked { pick = Some(o.value.clone()); }
                        }
                    });
                });
            popup_rect = shown.map(|s| s.response.rect);
        }
        if let Some(v) = pick {
            *self.value = Some(v);
            st.open = false;
            st.editing = false;
        }
        // 바깥을 누르면 닫기
        if st.open && ui.input(|i| i.pointer.any_pressed()) {
            let p = ui.input(|i| i.pointer.interact_pos());
            if let Some(p) = p { if !rect.contains(p) && !popup_rect.is_some_and(|r| r.contains(p)) { st.open = false; st.editing = false; } }
        }
        if out.lost_focus() && !st.open { st.editing = false; }
        ctx.data_mut(|d| d.insert_temp(self.id, st));
        field.widget_info(|| WidgetInfo::labeled(Role::ComboBox, enabled, label_of(self.value)));
        field
    }
}

// ───────────────────────── MultiSelect
/// 여러 개 고르기 (Figma: Multi Select). 필드 안 Tag(24) — 사방 4, 목록은 체크박스 + 라벨, 열린 채로 여러 번 고른다
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct MultiSelect<'a> {
    id: Id,
    options: &'a [PickerOption],
    values: &'a mut Vec<String>,
    placeholder: Option<String>,
    width: f32,
    enabled: bool,
    filled: bool,
}

impl<'a> MultiSelect<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, options: &'a [PickerOption], values: &'a mut Vec<String>) -> Self {
        Self { id: Id::unique(id_salt), options, values, placeholder: None, width: 280.0, enabled: true, filled: true }
    }
    pub fn placeholder(mut self, p: impl Into<String>) -> Self { self.placeholder = Some(p.into()); self }
    pub fn width(mut self, w: f32) -> Self { self.width = w; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 바탕 채우기 (기본 true) — [`Combobox::filled`]와 같음
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

fn tag_size(ui: &Ui, label: &str) -> egui::Vec2 {
    let g = ui.painter().layout_no_wrap(label.to_owned(), font(ty::C2), Color32::PLACEHOLDER);
    vec2(8.0 + g.size().x + 4.0 + 12.0 + 6.0, fd::SIZE_CONTROL_XS)
}

impl Widget for MultiSelect<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let strs = crate::strings(ui.ctx());
        let placeholder = self.placeholder.clone().unwrap_or_else(|| strs.select.clone());
        let ctx = ui.ctx().clone();
        let c = colors(&ctx);
        let enabled = self.enabled && ui.is_enabled();
        let mut st: ListState = ctx.data(|d| d.get_temp(self.id)).unwrap_or_default();
        let chosen: Vec<&PickerOption> = self.values.iter().filter_map(|v| self.options.iter().find(|o| &o.value == v)).collect();

        // 태그 줄바꿈 배치: 사방 4, 오른쪽 chevron 영역 8 + 16 + 4
        let inner_w = self.width - 4.0 - (8.0 + 16.0 + 4.0);
        let mut rows = 1;
        let mut xs = vec![];
        let (mut x, mut y) = (0.0_f32, 0.0_f32);
        for o in &chosen {
            let s = tag_size(ui, &o.label);
            if x > 0.0 && x + s.x > inner_w { rows += 1; x = 0.0; y += s.y + 4.0; }
            xs.push((x, y, s));
            x += s.x + 4.0;
        }
        let h = (fd::SIZE_CONTROL_MD).max(8.0 + rows as f32 * fd::SIZE_CONTROL_XS + (rows - 1) as f32 * 4.0);
        let (rect, field) = ui.allocate_exact_size(vec2(self.width, h), if enabled { Sense::click() } else { Sense::hover() });
        paint_field(ui, rect, FieldLook { hovered: field.hovered(), focused: st.open || field.has_focus(), invalid: false, enabled, filled: self.filled });
        let p = ui.painter().clone();
        let mut remove: Option<String> = None;
        if chosen.is_empty() {
            p.text(pos2(rect.left() + 10.0, rect.center().y), Align2::LEFT_CENTER, &placeholder, font(ty::B3), col(c.text_tertiary));
        }
        for (o, (tx, ty_, s)) in chosen.iter().zip(xs) {
            let tr = Rect::from_min_size(pos2(rect.left() + 4.0 + tx, rect.top() + 4.0 + ty_), s);
            p.rect_filled(tr, radius(fd::RADIUS_SM), col(c.bg_surface_3));
            p.text(pos2(tr.left() + 8.0, tr.center().y), Align2::LEFT_CENTER, &o.label, font(ty::C2), col(c.text_secondary));
            let xr = Rect::from_center_size(pos2(tr.right() - 6.0 - 6.0, tr.center().y), vec2(14.0, 14.0));
            let xresp = ui.interact(xr, self.id.with(("remove", &o.value)), Sense::click());
            let xa = if xresp.hovered() { 1.0 } else { 0.8 };
            p.text(xr.center(), Align2::CENTER_CENTER, crate::icons::X, icon_font(12.0), fade(col(c.text_secondary), xa));
            if xresp.clicked() && enabled { remove = Some(o.value.clone()); }
        }
        let chev = if st.open { crate::icons::CHEVRON_UP } else { crate::icons::CHEVRON_DOWN };
        p.text(pos2(rect.right() - 8.0 - 8.0, rect.top() + fd::SIZE_CONTROL_MD / 2.0), Align2::CENTER_CENTER, chev, icon_font(16.0), col(c.icon_secondary));
        if let Some(v) = remove { self.values.retain(|x| x != &v); }
        else if field.clicked() { st.open = !st.open; field.request_focus(); }

        // 키보드
        if field.has_focus() {
            ui.input_mut(|i| {
                let list: Vec<&PickerOption> = self.options.iter().collect();
                if i.consume_key(Modifiers::NONE, Key::ArrowDown) { if st.open { st.active = move_active(&list, st.active, 1); } else { st.open = true; } }
                if i.consume_key(Modifiers::NONE, Key::ArrowUp) { st.active = move_active(&list, st.active, -1); }
                if st.open && (i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::Space)) {
                    if let Some(o) = self.options.get(st.active) {
                        if !o.disabled { if self.values.contains(&o.value) { self.values.retain(|x| x != &o.value); } else { self.values.push(o.value.clone()); } }
                    }
                }
                if i.consume_key(Modifiers::NONE, Key::Escape) { st.open = false; }
                if !st.open && i.consume_key(Modifiers::NONE, Key::Backspace) { self.values.pop(); }
            });
        }
        let mut popup_rect = None;
        if st.open && enabled {
            let shown = Popup::new(self.id.with("list"), ctx.clone(), PopupAnchor::from(rect), ui.layer_id())
                .open(true)
                .frame(popup_frame(&ctx))
                .gap(4.0)
                .width(self.width - 8.0)
                .align(egui::RectAlign::BOTTOM_START)
                .style(|s: &mut egui::Style| s.spacing.item_spacing = vec2(0.0, 2.0))
                .show(|ui| {
                    egui::ScrollArea::vertical().max_height(272.0).show(ui, |ui| {
                        for (i, o) in self.options.iter().enumerate() {
                            let on = self.values.contains(&o.value);
                            let (r, clicked) = option_row(ui, o, i == st.active, Some(on), false);
                            if r.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) { st.active = i; }
                            if clicked {
                                if on { self.values.retain(|x| x != &o.value); } else { self.values.push(o.value.clone()); }
                            }
                        }
                    });
                });
            popup_rect = shown.map(|s| s.response.rect);
        }
        if st.open && ui.input(|i| i.pointer.any_pressed()) {
            if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                if !rect.contains(p) && !popup_rect.is_some_and(|r| r.contains(p)) { st.open = false; }
            }
        }
        ctx.data_mut(|d| d.insert_temp(self.id, st));
        field.widget_info(|| WidgetInfo::labeled(Role::ComboBox, enabled, (strs.selected_count)(self.values.len())));
        field
    }
}
