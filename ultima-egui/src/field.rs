//! Field · TextInput · TextArea · Select (Figma: Input / Textarea / Select)
use egui::{
    pos2, vec2, Align, Align2, AsIdSalt, Color32, Frame, Id, IdSalt, InnerResponse, KeyboardShortcut, Layout, Margin, Popup, PopupCloseBehavior, Rect, RectAlign, Response,
    RichText, Role, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Widget, WidgetInfo,
};
use ultima_tokens::{foundation as fd, shadow as sh, typography as ty, Semantic};

use crate::button::{hover_fill, Size};
use crate::status::{kbd_fill, KbdBackground};
use crate::text::galley;
use crate::theme::{col, colors, font, icon_font, radius, shadow};
use crate::util::fade;

const FIELD_INVALID: &str = "ultima.field.invalid";

pub(crate) fn field_invalid(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp::<bool>(Id::unique(FIELD_INVALID))).unwrap_or(false)
}

/// 라벨 + 입력 + 도움말 묶음 (Figma: Input의 Label · Helper). 사이 8.
///
/// ```ignore
/// Field::new("이메일").required().error(err.as_deref()).show(ui, |ui| ui.add(TextInput::new(&mut email)));
/// ```
/// `error`가 있으면 안쪽 [`TextInput`] · [`TextArea`] · [`Select`]가 자동으로 오류 테두리가 된다.
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct Field {
    label: Option<String>,
    required: bool,
    optional: bool,
    helper: Option<String>,
    error: Option<String>,
}

impl Field {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: Some(label.into()), required: false, optional: false, helper: None, error: None }
    }
    /// 라벨 없이 (도움말 · 오류만)
    pub fn unlabeled() -> Self {
        Self { label: None, required: false, optional: false, helper: None, error: None }
    }
    /// 라벨 뒤 * (feedback/danger)
    pub fn required(mut self) -> Self { self.required = true; self }
    /// 라벨 뒤 "(선택)" (C1 text/tertiary)
    pub fn optional(mut self) -> Self { self.optional = true; self }
    pub fn helper(mut self, text: impl Into<String>) -> Self { self.helper = Some(text.into()); self }
    /// 오류 메시지 — 있으면 Error 상태 (도움말 대신 아이콘 + feedback/danger)
    pub fn error(mut self, text: Option<impl Into<String>>) -> Self { self.error = text.map(Into::into); self }

    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let c = colors(ui.ctx());
            if let Some(label) = &self.label {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(RichText::new(label.to_uppercase()).font(font(ty::LABEL)).color(col(c.text_secondary)));
                    if self.required {
                        ui.label(RichText::new(" *").font(font(ty::LABEL)).color(col(c.feedback_danger)));
                    } else if self.optional {
                        ui.add_space(4.0);
                        ui.label(RichText::new(crate::strings(ui.ctx()).optional.clone()).font(font(ty::C1)).color(col(c.text_tertiary)));
                    }
                });
            }
            let invalid = self.error.is_some();
            ui.data_mut(|d| d.insert_temp(Id::unique(FIELD_INVALID), invalid));
            let inner = add(ui);
            ui.data_mut(|d| d.insert_temp(Id::unique(FIELD_INVALID), false));
            if let Some(err) = &self.error {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new(crate::icons::CIRCLE_ALERT.to_string()).font(icon_font(14.0)).color(col(c.feedback_danger)));
                    ui.label(RichText::new(err).font(font(ty::C1)).color(col(c.feedback_danger)));
                });
            } else if let Some(h) = &self.helper {
                ui.label(RichText::new(h).font(font(ty::C1)).color(col(c.text_tertiary)));
            }
            inner
        })
    }
}

/// 필드 바탕: bg/field (hover면 state/hover). `filled == false`면 어느 상태든 투명 — 테두리만 남는다 (Figma: Fill 끄기)
pub(crate) fn field_bg(ui: &Ui, hovered: bool, focused: bool, filled: bool) -> Color32 {
    if !filled {
        Color32::TRANSPARENT
    } else if hovered && !focused {
        hover_fill(ui)
    } else {
        col(colors(ui.ctx()).bg_field)
    }
}

/// 필드 틀 색 (Default → Hover → Focus, Error)
fn field_paint(ui: &Ui, c: &Semantic, hovered: bool, focused: bool, invalid: bool, filled: bool) -> (Color32, Color32) {
    let border = if invalid {
        c.feedback_danger
    } else if focused {
        c.border_focus
    } else if hovered {
        c.border_hover
    } else {
        c.border_default
    };
    (field_bg(ui, hovered, focused, filled), col(border))
}

/// 한 줄 입력 (Figma: Input) — 높이 sm 28 · md 32 · lg 40, 패딩 10, 앞 아이콘은 사방 여백 = 위아래 여백
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct TextInput<'a> {
    text: &'a mut String,
    hint: Option<String>,
    leading: Option<char>,
    size: Size,
    invalid: bool,
    enabled: bool,
    password: bool,
    width: Option<f32>,
    id_salt: Option<IdSalt>,
    id: Option<Id>,
    label: Option<String>,
    kbd: Option<(String, Option<KbdBackground>)>,
    filled: bool,
}

impl<'a> TextInput<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self { text, hint: None, leading: None, size: Size::Md, invalid: false, enabled: true, password: false, width: None, id_salt: None, id: None, label: None, kbd: None, filled: true }
    }
    /// 비었을 때 글자 (text/tertiary)
    pub fn hint(mut self, hint: impl Into<String>) -> Self { self.hint = Some(hint.into()); self }
    /// 앞 아이콘 (검색 등)
    pub fn leading_icon(mut self, icon: char) -> Self { self.leading = Some(icon); self }
    /// sm 28 · md 32 · lg 40
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    /// 오류 테두리 ([`Field::error`] 안에서는 자동)
    pub fn invalid(mut self, on: bool) -> Self { self.invalid = on; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    pub fn password(mut self, on: bool) -> Self { self.password = on; self }
    /// 폭 (기본: 남은 폭)
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn id_salt(mut self, salt: impl AsIdSalt) -> Self { self.id_salt = Some(IdSalt::new(salt)); self }
    /// 입력칸 Id를 직접 정한다 — 바깥에서 `ui.memory_mut(|m| m.request_focus(id))`로 포커스를 줄 수 있다.
    /// (`id_salt`보다 우선. 같은 화면에서 겹치지 않게 `Id::unique("…")` · `ui.make_persistent_id(…)`로 만든다)
    ///
    /// ```ignore
    /// let search = egui::Id::unique("app.search");
    /// ui.add(TextInput::new(&mut q).id(search));
    /// if ui.input(|i| i.key_pressed(egui::Key::Slash)) { ui.memory_mut(|m| m.request_focus(search)); }
    /// ```
    pub fn id(mut self, id: Id) -> Self { self.id = Some(id); self }
    /// 화면 낭독기 이름 (보이는 라벨이 없을 때)
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    /// 바탕 채우기 (기본 true). false면 어느 상태든 바탕 없이 테두리만
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
    /// 오른쪽 단축키 박스 (SearchInput 단축키 표시)
    pub(crate) fn trailing_kbd(mut self, keys: String, bg: Option<KbdBackground>) -> Self { self.kbd = Some((keys, bg)); self }
}

impl Widget for TextInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let h = self.size.height();
        let w = self.width.unwrap_or_else(|| ui.available_width());
        let enabled = self.enabled && ui.is_enabled();
        let invalid = self.invalid || field_invalid(ui);
        let (rect, outer) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
        let bg_idx = ui.painter().add(Shape::Noop);
        let icon_inset = (h - fd::SIZE_ICON_SM) / 2.0;
        let left = if self.leading.is_some() { rect.left() + icon_inset + fd::SIZE_ICON_SM + 8.0 } else { rect.left() + 1.0 + 10.0 };
        // Kbd도 사방 여백 = 위아래 여백 (md 6 · lg 10), 글자와 사이 8
        let kbd_inset = (h - 20.0) / 2.0;
        let right = match &self.kbd {
            Some((k, _)) => rect.right() - kbd_inset - crate::command::kbd_width(ui.painter(), k, c) - 8.0,
            None => rect.right() - 11.0,
        };
        let inner = Rect::from_min_max(pos2(left, rect.top() + 1.0), pos2(right, rect.bottom() - 1.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
        if !enabled { child.disable(); }
        let mut te = TextEdit::singleline(self.text)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .font(font(ty::B3))
            .text_color(col(c.text_primary))
            .desired_width(inner.width())
            .align(Align2::LEFT_CENTER)
            .password(self.password);
        if let Some(hint) = &self.hint {
            te = te.hint_text(RichText::new(hint).font(font(ty::B3)).color(col(c.text_tertiary)));
        }
        if let Some(salt) = self.id_salt { te = te.id_salt(salt); }
        if let Some(id) = self.id { te = te.id(id); }
        let resp = child.add(te);
        if let Some(l) = &self.label { crate::input_group::name_node(&resp, l); }
        if outer.clicked() { resp.request_focus(); }
        let focused = resp.has_focus();
        let hovered = enabled && (outer.hovered() || resp.hovered());
        let (bg, border) = field_paint(ui, c, hovered, focused, invalid, self.filled);
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        ui.painter().set(
            bg_idx,
            egui::epaint::RectShape::new(rect, radius(fd::RADIUS_MD), fade(bg, a), Stroke::new(fd::BORDER_WIDTH_DEFAULT, fade(border, a)), StrokeKind::Inside),
        );
        if let Some(ic) = self.leading {
            ui.painter().text(pos2(rect.left() + icon_inset + 8.0, rect.center().y), Align2::CENTER_CENTER, ic, icon_font(fd::SIZE_ICON_SM), fade(col(c.icon_secondary), a));
        }
        if let Some((k, bg)) = &self.kbd {
            crate::command::paint_kbd(ui.painter(), pos2(rect.right() - kbd_inset, rect.center().y), k, c, kbd_fill(ui.ctx(), *bg), a);
        }
        if hovered { ui.ctx().set_cursor_icon(egui::CursorIcon::Text); }
        resp
    }
}

/// 검색 칸 (Figma: Search Input) — 앞 `search` 아이콘, 빈 칸 글자 [`Strings::search_placeholder`](crate::Strings::search_placeholder).
/// 글자가 있을 때 Esc = 지우기 (한 번 더 Esc면 포커스 해제).
///
/// ```ignore
/// use egui::{Key, KeyboardShortcut, Modifiers};
/// ui.add(SearchInput::new(&mut q).hotkey(KeyboardShortcut::new(Modifiers::COMMAND, Key::K)));       // ⌘K로 포커스 + 오른쪽 Kbd
/// ui.add(SearchInput::new(&mut q).hotkey(KeyboardShortcut::new(Modifiers::COMMAND, Key::K)).show_hotkey(false)); // 키만, 표시 없이
/// ```
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct SearchInput<'a> {
    text: &'a mut String,
    hint: Option<String>,
    size: Size,
    width: Option<f32>,
    id: Option<Id>,
    label: Option<String>,
    enabled: bool,
    hotkey: Option<KeyboardShortcut>,
    show_hotkey: bool,
    hotkey_bg: Option<KbdBackground>,
    filled: bool,
}

impl<'a> SearchInput<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self { text, hint: None, size: Size::Md, width: None, id: None, label: None, enabled: true, hotkey: None, show_hotkey: true, hotkey_bg: None, filled: true }
    }
    pub fn hint(mut self, h: impl Into<String>) -> Self { self.hint = Some(h.into()); self }
    /// sm 28 · md 32 · lg 40
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    /// 입력칸 Id (바깥에서 포커스 주기 — ⌘F · / 같은 단축키) — [`TextInput::id`]와 같음
    pub fn id(mut self, id: Id) -> Self { self.id = Some(id); self }
    /// 화면 낭독기 이름 (기본: 빈 칸 글자)
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 이 단축키를 누르면 포커스 + 오른쪽에 Kbd로 표시 (맥 ⌘K, 그 외 Ctrl+K)
    pub fn hotkey(mut self, sc: KeyboardShortcut) -> Self { self.hotkey = Some(sc); self }
    /// 단축키 박스(Kbd)를 보일지 (기본 true). false여도 단축키는 동작
    pub fn show_hotkey(mut self, on: bool) -> Self { self.show_hotkey = on; self }
    /// 단축키 박스 배경 (기본: 앱 기본값 = surface-2, [`set_kbd_background`](crate::set_kbd_background))
    pub fn hotkey_background(mut self, bg: KbdBackground) -> Self { self.hotkey_bg = Some(bg); self }
    /// 바탕 채우기 (기본 true) — [`TextInput::filled`]와 같음
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

impl Widget for SearchInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let strs = crate::strings(ui.ctx());
        let hint = self.hint.unwrap_or_else(|| strs.search_placeholder.clone());
        let id = self.id.unwrap_or_else(|| ui.next_auto_id().with("ult-search"));
        if !self.text.is_empty() && ui.memory(|m| m.has_focus(id)) && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.text.clear();
        }
        if let Some(sc) = &self.hotkey {
            if self.enabled && ui.is_enabled() && ui.input_mut(|i| i.consume_shortcut(sc)) { ui.memory_mut(|m| m.request_focus(id)); }
        }
        let mut t = TextInput::new(self.text).leading_icon(crate::icons::SEARCH).hint(hint.clone()).size(self.size).enabled(self.enabled).id(id).filled(self.filled)
            .label(self.label.unwrap_or(hint));
        if let Some(w) = self.width { t = t.width(w); }
        if let (Some(sc), true) = (&self.hotkey, self.show_hotkey) { t = t.trailing_kbd(crate::util::format_hotkey(ui.ctx(), sc), self.hotkey_bg); }
        ui.add(t)
    }
}

/// 여러 줄 입력 (Figma: Textarea) — 최소 높이 96, 패딩 10
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct TextArea<'a> {
    text: &'a mut String,
    hint: Option<String>,
    rows: usize,
    invalid: bool,
    enabled: bool,
    width: Option<f32>,
    id: Option<Id>,
    filled: bool,
}

impl<'a> TextArea<'a> {
    pub fn new(text: &'a mut String) -> Self { Self { text, hint: None, rows: 4, invalid: false, enabled: true, width: None, id: None, filled: true } }
    /// 입력칸 Id (바깥에서 포커스 주기) — [`TextInput::id`]와 같음
    pub fn id(mut self, id: Id) -> Self { self.id = Some(id); self }
    pub fn hint(mut self, hint: impl Into<String>) -> Self { self.hint = Some(hint.into()); self }
    /// 기본 줄 수 (최소 높이 96은 항상 지킨다)
    pub fn rows(mut self, rows: usize) -> Self { self.rows = rows; self }
    pub fn invalid(mut self, on: bool) -> Self { self.invalid = on; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    /// 바탕 채우기 (기본 true) — [`TextInput::filled`]와 같음
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

impl Widget for TextArea<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let enabled = self.enabled && ui.is_enabled();
        let invalid = self.invalid || field_invalid(ui);
        let w = self.width.unwrap_or_else(|| ui.available_width());
        let line = ty::B3.line_height;
        let min_h = (96.0 - 22.0_f32).max(line * self.rows as f32);
        let mut prepared = Frame::new().inner_margin(Margin::same(10)).corner_radius(radius(fd::RADIUS_MD)).begin(ui);
        let resp = {
            let cu = &mut prepared.content_ui;
            if !enabled { cu.disable(); }
            let mut te = TextEdit::multiline(self.text)
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .font(font(ty::B3))
                .text_color(col(c.text_primary))
                .desired_width(w - 22.0)
                .desired_rows(self.rows)
                .min_size(vec2(w - 22.0, min_h));
            if let Some(id) = self.id { te = te.id(id); }
            if let Some(hint) = &self.hint {
                te = te.hint_text(RichText::new(hint).font(font(ty::B3)).color(col(c.text_tertiary)));
            }
            cu.add(te)
        };
        let frame_rect = prepared.content_ui.min_rect().expand(10.0);
        let hovered = enabled && ui.rect_contains_pointer(frame_rect);
        let (bg, border) = field_paint(ui, c, hovered, resp.has_focus(), invalid, self.filled);
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        prepared.frame = prepared.frame.fill(fade(bg, a)).stroke(Stroke::new(fd::BORDER_WIDTH_DEFAULT, fade(border, a)));
        prepared.end(ui);
        resp
    }
}

/// 떠 있는 목록 틀 (Menu와 같음): surface-2 + border/default + Shadow/400, radius/lg, 패딩 4
fn menu_frame(c: &Semantic) -> Frame {
    Frame::new()
        .fill(col(c.bg_surface_2))
        .stroke(Stroke::new(fd::BORDER_WIDTH_DEFAULT, col(c.border_default)))
        .corner_radius(radius(fd::RADIUS_LG))
        .inner_margin(Margin::same(4))
        .shadow(shadow(sh::S400))
}

/// 목록 한 줄 (높이 32, radius/md, hover = 떠 있는 면 hover, 선택 = 오른쪽 체크만)
fn list_item(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let c = colors(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), fd::SIZE_CONTROL_MD), Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, selected, label));
    let p = ui.painter();
    if resp.hovered() || resp.has_focus() {
        p.rect_filled(rect, radius(fd::RADIUS_MD), hover_fill(ui));
    }
    let g = galley(ui, label, ty::B3);
    p.galley(pos2(rect.left() + 8.0, rect.center().y - g.size().y / 2.0), g, col(c.text_primary));
    if selected {
        p.text(pos2(rect.right() - 8.0 - 8.0, rect.center().y), Align2::CENTER_CENTER, crate::icons::CHECK, icon_font(fd::SIZE_ICON_SM), col(c.icon_primary));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// 고르기 (Figma: Select) — 필드 모양 + chevron, 목록은 Menu 모양 (폭 = 필드 폭, 아래 4, 최대 높이 280)
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Select<'a, T: PartialEq + Clone> {
    id_salt: IdSalt,
    value: &'a mut T,
    options: Vec<(T, String)>,
    size: Size,
    width: Option<f32>,
    enabled: bool,
    invalid: bool,
    filled: bool,
}

impl<'a, T: PartialEq + Clone> Select<'a, T> {
    pub fn new(id_salt: impl AsIdSalt, value: &'a mut T, options: impl IntoIterator<Item = (T, impl Into<String>)>) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            value,
            options: options.into_iter().map(|(v, l)| (v, l.into())).collect(),
            size: Size::Md,
            width: None,
            enabled: true,
            invalid: false,
            filled: true,
        }
    }
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    pub fn invalid(mut self, on: bool) -> Self { self.invalid = on; self }
    /// 바탕 채우기 (기본 true) — [`TextInput::filled`]와 같음
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

impl<T: PartialEq + Clone> Widget for Select<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let h = if self.size == Size::Lg { fd::SIZE_CONTROL_LG } else { fd::SIZE_CONTROL_MD };
        let w = self.width.unwrap_or_else(|| ui.available_width());
        let enabled = self.enabled && ui.is_enabled();
        let invalid = self.invalid || field_invalid(ui);
        let id = ui.make_persistent_id(self.id_salt);
        let (_, space) = ui.allocate_space(vec2(w, h));
        let mut resp = ui.interact(space, id, if enabled { Sense::click() } else { Sense::hover() });
        let rect = resp.rect;
        let current = self.options.iter().find(|(v, _)| *v == *self.value).map(|(_, l)| l.clone()).unwrap_or_default();
        resp.widget_info(|| WidgetInfo::labeled(Role::ComboBox, enabled, &current));
        let popup_id = Popup::default_response_id(&resp);
        let open = Popup::is_id_open(ui.ctx(), popup_id);
        let hovered = enabled && resp.hovered();
        let (bg, border) = field_paint(ui, c, hovered, open || resp.has_focus(), invalid, self.filled);
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        let p = ui.painter();
        p.rect(rect, radius(fd::RADIUS_MD), fade(bg, a), Stroke::new(1.0, fade(border, a)), StrokeKind::Inside);
        let g = galley(ui, current, ty::B3);
        let max_w = rect.width() - 11.0 - (h - fd::SIZE_ICON_SM) / 2.0 - fd::SIZE_ICON_SM - 8.0;
        let text_rect = Rect::from_min_size(pos2(rect.left() + 11.0, rect.top()), vec2(max_w, h));
        p.with_clip_rect(text_rect).galley(pos2(text_rect.left(), rect.center().y - g.size().y / 2.0), g, fade(col(c.text_primary), a));
        let chev = if open { crate::icons::CHEVRON_UP } else { crate::icons::CHEVRON_DOWN };
        let inset = (h - fd::SIZE_ICON_SM) / 2.0;
        p.text(pos2(rect.right() - inset - 8.0, rect.center().y), Align2::CENTER_CENTER, chev, icon_font(fd::SIZE_ICON_SM), fade(col(c.icon_secondary), a));

        let mut changed = false;
        if enabled {
            let options = &self.options;
            let value = &mut *self.value;
            Popup::from_toggle_button_response(&resp)
                .close_behavior(PopupCloseBehavior::CloseOnClick)
                .align(RectAlign::BOTTOM_START)
                .gap(4.0)
                .width(rect.width())
                .frame(menu_frame(c))
                .layout(Layout::top_down_justified(Align::Min))
                .show(|ui| {
                    ui.set_min_width(rect.width() - 10.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        for (v, l) in options {
                            if list_item(ui, l, *v == *value).clicked() && *v != *value {
                                *value = v.clone();
                                changed = true;
                            }
                        }
                    });
                });
            resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        if changed { resp.mark_changed(); }
        resp
    }
}
