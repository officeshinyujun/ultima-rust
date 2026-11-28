//! Input Group · Password Input · OTP Input (Figma: Input Group · Password Input · OTP Input)
use egui::{
    pos2, vec2, Align, Align2, CornerRadius, Event, Frame, Id, Key, Layout, Margin, Rect, Response, RichText, Role, Sense, Stroke, StrokeKind,
    TextEdit, Ui, UiBuilder, WidgetInfo,
};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::galley;
use crate::button::{hover_fill, paint_focus_ring};
use crate::theme::{col, colors, font, icon_font, radius};
use crate::util::fade;

/// 글자 입력에 스크린리더 이름 붙이기
pub(crate) fn name_node(resp: &Response, name: &str) {
    let name = name.to_owned();
    resp.ctx.accesskit_node_builder(resp.id, |b| b.set_label(name));
}

/// 필드 안 24 버튼 (사방 4) — 결과: 응답
fn inner_button(ui: &mut Ui, rect: Rect, id: Id, icon: char, label: &str, enabled: bool) -> Response {
    let c = colors(ui.ctx());
    let r = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
    r.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let hot = enabled && r.hovered();
    if hot { ui.painter().rect_filled(rect, radius(fd::RADIUS_SM), hover_fill(ui)); }
    let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, icon_font(14.0), fade(col(if hot { c.icon_primary } else { c.icon_secondary }), a));
    if r.has_focus() && enabled { paint_focus_ring(ui, rect, radius(fd::RADIUS_SM)); }
    let r = if enabled { r.on_hover_cursor(egui::CursorIcon::PointingHand) } else { r };
    crate::overlay::tooltip(&r, label);
    r
}

struct AddonOpts<'s> {
    id: Id,
    /// 글자 입력칸 Id (바깥에서 포커스 주기). 없으면 `id.with("text")`
    text_id: Option<Id>,
    /// 스크린리더 이름
    name: String,
    prefix: Option<&'s str>,
    suffix: Option<&'s str>,
    leading_icon: Option<char>,
    button: Option<(char, String)>,
    hint: Option<&'s str>,
    width: Option<f32>,
    password: bool,
    invalid: bool,
    enabled: bool,
    filled: bool,
}

/// 앞 · 뒤 addon이 붙은 필드 (높이 32). 결과: (글자 입력 응답, 안쪽 버튼 응답)
fn addon_field(ui: &mut Ui, text: &mut String, o: AddonOpts<'_>) -> (Response, Option<Response>) {
    let c = colors(ui.ctx());
    let h = fd::SIZE_CONTROL_MD;
    let w = o.width.unwrap_or_else(|| ui.available_width());
    let enabled = o.enabled && ui.is_enabled();
    let (rect, outer) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
    let bg_idx = ui.painter().add(egui::Shape::Noop);
    let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
    let rmd = (fd::RADIUS_MD - 1.0).max(0.0) as u8;

    // 앞 addon (글자): 좌우 10, bg/surface-1, 필드 쪽 1px 세로선
    let mut left = rect.left() + 1.0;
    let mut addon_paints: Vec<(Rect, CornerRadius, f32, String)> = vec![];
    if let Some(p) = o.prefix {
        let g = galley(ui, p, font(ty::B3));
        let ar = Rect::from_min_max(pos2(rect.left() + 1.0, rect.top() + 1.0), pos2(rect.left() + 1.0 + 10.0 + g.size().x + 10.0, rect.bottom() - 1.0));
        addon_paints.push((ar, CornerRadius { nw: rmd, sw: rmd, ne: 0, se: 0 }, ar.right(), p.to_owned()));
        left = ar.right() + 1.0;
    }
    let mut right = rect.right() - 1.0;
    let mut btn_rect = None;
    if let Some((_, _)) = &o.button {
        let inset = (h - 24.0) / 2.0; // 사방 4
        let br = Rect::from_min_size(pos2(rect.right() - inset - 24.0, rect.top() + inset), vec2(24.0, 24.0));
        btn_rect = Some(br);
        right = br.left() - 4.0;
    }
    if let Some(s) = o.suffix {
        let g = galley(ui, s, font(ty::B3));
        let ar = Rect::from_min_max(pos2(right - 10.0 - g.size().x - 10.0, rect.top() + 1.0), pos2(right, rect.bottom() - 1.0));
        let cr = if btn_rect.is_none() { CornerRadius { nw: 0, sw: 0, ne: rmd, se: rmd } } else { CornerRadius::ZERO };
        addon_paints.push((ar, cr, ar.left(), s.to_owned()));
        right = ar.left() - 1.0;
    }
    let text_left = if o.leading_icon.is_some() {
        let inset = (h - fd::SIZE_ICON_SM) / 2.0;
        rect.left() + inset + fd::SIZE_ICON_SM + 8.0
    } else {
        left + 10.0
    };
    let text_right = if o.suffix.is_some() || o.button.is_some() { right - 8.0 } else { right - 10.0 };
    let inner = Rect::from_min_max(pos2(text_left, rect.top() + 1.0), pos2(text_right.max(text_left + 10.0), rect.bottom() - 1.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
    if !enabled { child.disable(); }
    let mut te = TextEdit::singleline(text)
        .id(o.text_id.unwrap_or_else(|| o.id.with("text")))
        .frame(Frame::NONE)
        .margin(Margin::ZERO)
        .font(font(ty::B3))
        .text_color(col(c.text_primary))
        .desired_width(inner.width())
        .align(Align2::LEFT_CENTER)
        .password(o.password);
    if let Some(hint) = o.hint {
        te = te.hint_text(RichText::new(hint).font(font(ty::B3)).color(col(c.text_tertiary)));
    }
    let resp = child.add(te);
    name_node(&resp, &o.name);
    if outer.clicked() { resp.request_focus(); }
    let focused = resp.has_focus();
    let hovered = enabled && (outer.hovered() || resp.hovered());
    // 틀 (pickers::paint_field와 같은 규칙: default → hover → focus, 오류 danger)
    {
        let border = if o.invalid { c.feedback_danger } else if focused { c.border_focus } else if hovered { c.border_hover } else { c.border_default };
        let bg = crate::field::field_bg(ui, hovered, focused, o.filled);
        ui.painter().set(
            bg_idx,
            egui::epaint::RectShape::new(rect, radius(fd::RADIUS_MD), fade(bg, a), Stroke::new(fd::BORDER_WIDTH_DEFAULT, fade(col(border), a)), StrokeKind::Inside),
        );
    }
    for (ar, cr, sep_x, t) in &addon_paints {
        ui.painter().rect_filled(*ar, *cr, fade(col(c.bg_surface_1), a));
        ui.painter().vline(*sep_x + if *sep_x == ar.right() { 0.5 } else { -0.5 }, ar.y_range(), Stroke::new(1.0, fade(col(c.border_default), a)));
        ui.painter().text(pos2(ar.left() + 10.0, ar.center().y), Align2::LEFT_CENTER, t, font(ty::B3), fade(col(c.text_tertiary), a));
    }
    if let Some(ic) = o.leading_icon {
        let inset = (h - fd::SIZE_ICON_SM) / 2.0;
        ui.painter().text(pos2(rect.left() + inset + 8.0, rect.center().y), Align2::CENTER_CENTER, ic, icon_font(fd::SIZE_ICON_SM), fade(col(c.icon_secondary), a));
    }
    let btn = match (&o.button, btn_rect) {
        (Some((ic, label)), Some(br)) => Some(inner_button(ui, br, o.id.with("btn"), *ic, label, enabled)),
        _ => None,
    };
    if hovered && !btn.as_ref().is_some_and(|b| b.hovered()) { ui.ctx().set_cursor_icon(egui::CursorIcon::Text); }
    (resp, btn)
}

// ───────────────────────── Input Group
/// [`InputGroup::show`] 결과
pub struct InputGroupResponse {
    /// 글자 입력 응답 (changed · lost_focus 등)
    pub response: Response,
    /// 안쪽 버튼이 눌렸는지
    pub button_clicked: bool,
}

/// 앞 · 뒤 addon이 붙은 입력 (Figma: Input Group).
/// 글자 addon: 좌우 10, bg/surface-1, B3 text/tertiary, 필드 쪽 1px border/default. 버튼 addon: 오른쪽 Ghost 24 (사방 4).
///
/// ```ignore
/// InputGroup::new("site", &mut slug).prefix("https://").suffix(".ultima.app").show(ui);
/// if InputGroup::new("key", &mut key).button(icons::COPY, "복사").show(ui).button_clicked { ui.ctx().copy_text(key.clone()); }
/// ```
#[must_use = "show(ui)로 그려야 해요"]
pub struct InputGroup<'a> {
    id: Id,
    text: &'a mut String,
    prefix: Option<String>,
    suffix: Option<String>,
    leading_icon: Option<char>,
    button: Option<(char, String)>,
    hint: Option<String>,
    width: Option<f32>,
    label: Option<String>,
    invalid: bool,
    enabled: bool,
    text_id: Option<Id>,
    filled: bool,
}

impl<'a> InputGroup<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, text: &'a mut String) -> Self {
        Self { id: Id::unique(("ult-input-group", id_salt)), text, prefix: None, suffix: None, leading_icon: None, button: None, hint: None, width: None, label: None, invalid: false, enabled: true, text_id: None, filled: true }
    }
    /// 글자 입력칸 Id — `ui.memory_mut(|m| m.request_focus(id))`로 바깥에서 포커스를 줄 수 있다
    pub fn id(mut self, id: Id) -> Self { self.text_id = Some(id); self }
    /// 스크린리더 이름 (기본: hint 또는 addon 글자)
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    /// 앞 글자 addon (예: `https://`)
    pub fn prefix(mut self, t: impl Into<String>) -> Self { self.prefix = Some(t.into()); self }
    /// 뒤 글자 addon (예: `.ultima.app`, `MB`)
    pub fn suffix(mut self, t: impl Into<String>) -> Self { self.suffix = Some(t.into()); self }
    /// 앞 아이콘 (addon 없이)
    pub fn leading_icon(mut self, icon: char) -> Self { self.leading_icon = Some(icon); self }
    /// 오른쪽 안쪽 버튼 (`label`은 스크린리더 이름 + 툴팁)
    pub fn button(mut self, icon: char, label: impl Into<String>) -> Self { self.button = Some((icon, label.into())); self }
    pub fn hint(mut self, h: impl Into<String>) -> Self { self.hint = Some(h.into()); self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn invalid(mut self, on: bool) -> Self { self.invalid = on; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 바탕 채우기 (기본 true, addon 바탕은 그대로). false면 어느 상태든 바탕 없이 테두리만
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }

    pub fn show(self, ui: &mut Ui) -> InputGroupResponse {
        let (response, btn) = addon_field(
            ui,
            self.text,
            AddonOpts {
                id: self.id,
                text_id: self.text_id,
                name: self.label.clone().or_else(|| self.hint.clone()).unwrap_or_else(|| {
                    let s = format!("{}{}", self.prefix.clone().unwrap_or_default(), self.suffix.clone().unwrap_or_default());
                    if s.is_empty() { crate::strings(ui.ctx()).input.clone() } else { s }
                }),
                prefix: self.prefix.as_deref(),
                suffix: self.suffix.as_deref(),
                leading_icon: self.leading_icon,
                button: self.button.clone(),
                hint: self.hint.as_deref(),
                width: self.width,
                password: false,
                invalid: self.invalid,
                enabled: self.enabled,
                filled: self.filled,
            },
        );
        InputGroupResponse { response, button_clicked: btn.is_some_and(|b| b.clicked()) }
    }
}

// ───────────────────────── Password Input
/// 비밀번호 입력 (Figma: Password Input) — 오른쪽 24 버튼 `eye` / `eye-off` (사방 4), 앞 `lock` 아이콘 옵션.
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct PasswordInput<'a> {
    id: Id,
    text: &'a mut String,
    hint: Option<String>,
    lock_icon: bool,
    width: Option<f32>,
    invalid: bool,
    enabled: bool,
    text_id: Option<Id>,
    label: Option<String>,
    filled: bool,
}

impl<'a> PasswordInput<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, text: &'a mut String) -> Self {
        Self { id: Id::unique(("ult-password", id_salt)), text, hint: None, lock_icon: false, width: None, invalid: false, enabled: true, text_id: None, label: None, filled: true }
    }
    /// 글자 입력칸 Id — `ui.memory_mut(|m| m.request_focus(id))`로 바깥에서 포커스를 줄 수 있다
    pub fn id(mut self, id: Id) -> Self { self.text_id = Some(id); self }
    /// 화면 낭독기 이름 (기본: [`Strings::password`](crate::Strings::password))
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    pub fn hint(mut self, h: impl Into<String>) -> Self { self.hint = Some(h.into()); self }
    /// 앞 `lock` 아이콘
    pub fn lock_icon(mut self, on: bool) -> Self { self.lock_icon = on; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn invalid(mut self, on: bool) -> Self { self.invalid = on; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 바탕 채우기 (기본 true) — [`InputGroup::filled`]와 같음
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

impl egui::Widget for PasswordInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let shown: bool = ui.data(|d| d.get_temp(self.id)).unwrap_or(false);
        let strs = crate::strings(ui.ctx());
        let (icon, label) = if shown { (crate::icons::EYE_OFF, strs.hide_password.clone()) } else { (crate::icons::EYE, strs.show_password.clone()) };
        let (resp, btn) = addon_field(
            ui,
            self.text,
            AddonOpts {
                id: self.id,
                text_id: self.text_id,
                name: self.label.clone().unwrap_or_else(|| strs.password.clone()),
                prefix: None,
                suffix: None,
                leading_icon: self.lock_icon.then_some(crate::icons::LOCK),
                button: Some((icon, label)),
                hint: self.hint.as_deref(),
                width: self.width,
                password: !shown,
                invalid: self.invalid,
                enabled: self.enabled,
                filled: self.filled,
            },
        );
        if btn.is_some_and(|b| b.clicked()) {
            ui.data_mut(|d| d.insert_temp(self.id, !shown));
        }
        resp
    }
}

// ───────────────────────── OTP Input
/// [`OtpInput::show`] 결과
pub struct OtpResponse {
    pub response: Response,
    /// 이번 프레임에 값이 바뀌었는지
    pub changed: bool,
    /// 이번 프레임에 마지막 칸까지 채워졌는지 (onComplete)
    pub completed: bool,
}

/// 인증 번호 입력 (Figma: OTP Input). 칸 40×40, 사이 8, 3칸마다 "–" (사이 12). 칸 글자 S1 가운데.
/// 숫자만(기본), 붙여넣기로 전체 채움, 입력하면 다음 칸, Backspace는 비우고 앞 칸, ← → 이동.
#[must_use = "show(ui)로 그려야 해요"]
pub struct OtpInput<'a> {
    id: Id,
    value: &'a mut String,
    length: usize,
    group: usize,
    digits_only: bool,
    invalid: bool,
    enabled: bool,
    label: Option<String>,
    filled: bool,
}

impl<'a> OtpInput<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, value: &'a mut String) -> Self {
        Self { id: Id::unique(("ult-otp", id_salt)), value, length: 6, group: 3, digits_only: true, invalid: false, enabled: true, label: None, filled: true }
    }
    /// 화면 낭독기 이름 (기본: [`Strings::otp_code`](crate::Strings::otp_code))
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    /// 칸 수 (기본 6)
    pub fn length(mut self, n: usize) -> Self { self.length = n.max(1); self }
    /// 몇 칸마다 "–" (0이면 없음, 기본 3)
    pub fn group(mut self, n: usize) -> Self { self.group = n; self }
    /// 영문 · 숫자 허용 (기본: 숫자만)
    pub fn alphanumeric(mut self) -> Self { self.digits_only = false; self }
    pub fn invalid(mut self, on: bool) -> Self { self.invalid = on; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
    /// 칸 바탕 채우기 (기본 true). false면 바탕 없이 테두리만
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }

    pub fn show(self, ui: &mut Ui) -> OtpResponse {
        let c = colors(ui.ctx());
        let n = self.length;
        let enabled = self.enabled && ui.is_enabled();
        let accept = |ch: char| if self.digits_only { ch.is_ascii_digit() } else { ch.is_ascii_alphanumeric() };
        let mut chars: Vec<Option<char>> = (0..n).map(|i| self.value.chars().nth(i).filter(|c| accept(*c))).collect();
        let before: String = chars.iter().flatten().collect();
        let seps = if self.group > 0 { (n - 1) / self.group } else { 0 };
        let dash_w = galley(ui, "–", font(ty::S1)).size().x;
        let w = n as f32 * 40.0 + (n - 1 - seps) as f32 * 8.0 + seps as f32 * (12.0 + dash_w + 12.0);
        let (rect, response) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
        let strs = crate::strings(ui.ctx());
        let group_label = self.label.clone().unwrap_or_else(|| strs.otp_code.clone());
        response.widget_info(|| WidgetInfo::labeled(Role::Group, enabled, &group_label));
        let ids: Vec<Id> = (0..n).map(|i| self.id.with(i)).collect();
        let mut x = rect.left();
        let mut rects = Vec::with_capacity(n);
        for i in 0..n {
            rects.push(Rect::from_min_size(pos2(x, rect.top()), vec2(40.0, 40.0)));
            x += 40.0;
            if self.group > 0 && (i + 1) % self.group == 0 && i + 1 < n {
                ui.painter().text(pos2(x + 12.0 + dash_w / 2.0, rect.center().y), Align2::CENTER_CENTER, "–", font(ty::S1), col(c.text_tertiary));
                x += 12.0 + dash_w + 12.0;
            } else {
                x += 8.0;
            }
        }
        let mut focus_to: Option<usize> = None;
        for i in 0..n {
            let r = ui.interact(rects[i], ids[i], if enabled { Sense::click() } else { Sense::hover() });
            r.widget_info(|| {
                let mut wi = WidgetInfo::labeled(Role::TextInput, enabled, (strs.otp_digit)(&group_label, i + 1));
                wi.current_text_value = Some(chars[i].map(|c| c.to_string()).unwrap_or_default());
                wi
            });
            if r.clicked() { r.request_focus(); }
            if r.has_focus() {
                ui.memory_mut(|m| m.set_focus_lock_filter(ids[i], egui::EventFilter { horizontal_arrows: true, vertical_arrows: false, tab: false, escape: false }));
                let events = ui.input(|inp| inp.events.clone());
                for ev in events {
                    match ev {
                        Event::Text(t) | Event::Paste(t) => {
                            let got: Vec<char> = t.chars().filter(|c| accept(*c)).collect();
                            if got.is_empty() { continue; }
                            let mut k = i;
                            for ch in got {
                                if k >= n { break; }
                                chars[k] = Some(ch);
                                k += 1;
                            }
                            focus_to = Some(k.min(n - 1));
                        }
                        Event::Key { key: Key::Backspace, pressed: true, .. } => {
                            if chars[i].is_some() {
                                chars[i] = None;
                                if i > 0 { focus_to = Some(i - 1); }
                            } else if i > 0 {
                                chars[i - 1] = None;
                                focus_to = Some(i - 1);
                            }
                        }
                        Event::Key { key: Key::Delete, pressed: true, .. } => { chars[i] = None; }
                        Event::Key { key: Key::ArrowLeft, pressed: true, .. } if i > 0 => focus_to = Some(i - 1),
                        Event::Key { key: Key::ArrowRight, pressed: true, .. } if i + 1 < n => focus_to = Some(i + 1),
                        Event::Key { key: Key::Home, pressed: true, .. } => focus_to = Some(0),
                        Event::Key { key: Key::End, pressed: true, .. } => focus_to = Some(n - 1),
                        _ => {}
                    }
                }
            }
            let focused = r.has_focus();
            let border = if self.invalid { c.feedback_danger } else if focused { c.border_focus } else if enabled && r.hovered() { c.border_hover } else { c.border_default };
            let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
            let p = ui.painter();
            let bg = if self.filled { col(c.bg_field) } else { egui::Color32::TRANSPARENT };
            p.rect(rects[i], radius(fd::RADIUS_MD), fade(bg, a), Stroke::new(fd::BORDER_WIDTH_DEFAULT, fade(col(border), a)), StrokeKind::Inside);
            if let Some(ch) = chars[i] {
                p.text(rects[i].center(), Align2::CENTER_CENTER, ch, font(ty::S1), fade(col(c.text_primary), a));
            } else if focused {
                // 커서
                p.vline(rects[i].center().x, (rects[i].center().y - 9.0)..=(rects[i].center().y + 9.0), Stroke::new(1.5, col(c.text_primary)));
            }
            if enabled { let _ = r.on_hover_cursor(egui::CursorIcon::Text); }
        }
        if let Some(k) = focus_to { ui.memory_mut(|m| m.request_focus(ids[k])); }
        let after: String = chars.iter().flatten().collect();
        // 빈 칸 사이는 공백 없이 앞에서부터 이어 붙인 값
        let changed = after != before;
        if changed { *self.value = chars.iter().map(|c| c.unwrap_or(' ')).collect::<String>().trim_end().to_owned(); }
        let completed = changed && chars.iter().all(|c| c.is_some());
        OtpResponse { response, changed, completed }
    }
}
