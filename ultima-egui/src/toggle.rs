//! Toggle · Toggle Group · Button Group · Split Button (Figma: Toggle · Toggle Group · Button Group · Split Button)
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Key, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::galley;
use crate::button::{button_paint, hover_fill, paint_focus_ring, Size, Variant};
use crate::theme::{col, colors, font, icon_font, radius};
use crate::util::fade;

fn control_h(size: Size) -> f32 {
    match size {
        Size::Sm => fd::SIZE_CONTROL_SM,
        Size::Md => fd::SIZE_CONTROL_MD,
        Size::Lg => fd::SIZE_CONTROL_LG,
    }
}

/// 토글 하나의 폭 (아이콘만이면 정사각, 글자 있으면 좌우 10 · gap 6)
fn toggle_width(ui: &Ui, h: f32, icon: Option<char>, text: Option<&str>) -> f32 {
    match text {
        None => h,
        Some(t) => {
            let g = galley(ui, t, font(ty::B4));
            10.0 + icon.map_or(0.0, |_| fd::SIZE_ICON_SM + 6.0) + g.size().x + 10.0
        }
    }
}

/// 토글 그리기 (배경 · 아이콘 · 글자). on = state/selected + primary, hover = hover + primary, 기본 = secondary
fn paint_toggle(ui: &Ui, rect: Rect, r: CornerRadius, on: bool, hovered: bool, enabled: bool, icon: Option<char>, text: Option<&str>) {
    let c = colors(ui.ctx());
    let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
    let p = ui.painter();
    if on {
        p.rect_filled(rect, r, fade(col(c.state_selected), a));
    } else if hovered {
        p.rect_filled(rect, r, hover_fill(ui));
    }
    let hot = on || hovered;
    let icon_c = fade(col(if hot { c.icon_primary } else { c.icon_secondary }), a);
    let text_c = fade(col(if hot { c.text_primary } else { c.text_secondary }), a);
    match text {
        None => {
            if let Some(ic) = icon {
                p.text(rect.center(), Align2::CENTER_CENTER, ic, icon_font(fd::SIZE_ICON_SM), icon_c);
            }
        }
        Some(t) => {
            let mut x = rect.left() + 10.0;
            if let Some(ic) = icon {
                p.text(pos2(x + 8.0, rect.center().y), Align2::CENTER_CENTER, ic, icon_font(fd::SIZE_ICON_SM), icon_c);
                x += fd::SIZE_ICON_SM + 6.0;
            }
            p.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, t, font(ty::B4), text_c);
        }
    }
}

// ───────────────────────── Toggle
/// 눌린 상태가 있는 버튼 (Figma: Toggle). sm 28 · md 32 · lg 40, 아이콘만이면 정사각.
///
/// ```ignore
/// ui.add(Toggle::icon(&mut bold, icons::BOLD, "굵게"));
/// ui.add(Toggle::new(&mut pinned, "고정").leading_icon(icons::PIN));
/// ```
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Toggle<'a> {
    on: &'a mut bool,
    icon: Option<char>,
    text: Option<String>,
    label: String,
    size: Size,
    enabled: bool,
}

impl<'a> Toggle<'a> {
    /// 글자 토글
    pub fn new(on: &'a mut bool, text: impl Into<String>) -> Self {
        let text = text.into();
        Self { on, icon: None, label: text.clone(), text: Some(text), size: Size::Md, enabled: true }
    }
    /// 아이콘만 있는 토글 — `label`은 스크린리더 이름 + 툴팁
    pub fn icon(on: &'a mut bool, icon: char, label: impl Into<String>) -> Self {
        Self { on, icon: Some(icon), text: None, label: label.into(), size: Size::Md, enabled: true }
    }
    /// 글자 앞 아이콘
    pub fn leading_icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
}

impl Widget for Toggle<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let h = control_h(self.size);
        let w = toggle_width(ui, h, self.icon, self.text.as_deref());
        let enabled = self.enabled && ui.is_enabled();
        let (rect, mut resp) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
        if resp.clicked() {
            *self.on = !*self.on;
            resp.mark_changed();
        }
        resp.widget_info(|| WidgetInfo::selected(Role::Button, enabled, *self.on, &self.label));
        if ui.is_rect_visible(rect) {
            let r = radius(fd::RADIUS_MD);
            paint_toggle(ui, rect, r, *self.on, enabled && resp.hovered(), enabled, self.icon, self.text.as_deref());
            if resp.has_focus() && enabled { paint_focus_ring(ui, rect, r); }
        }
        let resp = if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
        if self.text.is_none() { crate::overlay::tooltip(&resp, &self.label); }
        resp
    }
}

// ───────────────────────── Toggle Group
enum GroupValue<'a, T> {
    Single(&'a mut T),
    Multiple(&'a mut Vec<T>),
}

struct GroupItem<T> {
    value: T,
    icon: Option<char>,
    text: Option<String>,
    label: String,
    enabled: bool,
}

/// 토글 묶음 (Figma: Toggle Group). 컨테이너 1px border/default · radius md · 패딩 2 · 사이 2 · bg/field,
/// 항목 = Toggle (높이 = 그룹 높이 − 6, radius sm). ← → Home End로 이동, Space · Enter로 토글.
///
/// ```ignore
/// ToggleGroup::single("align", &mut align)
///     .item(Align::Left, icons::ALIGN_LEFT, "왼쪽 정렬")
///     .item(Align::Center, icons::ALIGN_CENTER, "가운데 정렬")
///     .show(ui);
/// ToggleGroup::multiple("format", &mut marks).item(Mark::Bold, icons::BOLD, "굵게").show(ui);
/// ```
#[must_use = "show(ui)로 그려야 해요"]
pub struct ToggleGroup<'a, T: PartialEq + Clone> {
    id: Id,
    value: GroupValue<'a, T>,
    items: Vec<GroupItem<T>>,
    size: Size,
    enabled: bool,
}

impl<'a, T: PartialEq + Clone> ToggleGroup<'a, T> {
    /// 하나만 고르는 묶음 (radiogroup 의미 — 늘 하나가 켜져 있음)
    pub fn single(id_salt: impl std::hash::Hash + std::fmt::Debug, value: &'a mut T) -> Self {
        Self { id: Id::unique(("ult-toggle-group", id_salt)), value: GroupValue::Single(value), items: vec![], size: Size::Md, enabled: true }
    }
    /// 여러 개 켜는 묶음
    pub fn multiple(id_salt: impl std::hash::Hash + std::fmt::Debug, values: &'a mut Vec<T>) -> Self {
        Self { id: Id::unique(("ult-toggle-group", id_salt)), value: GroupValue::Multiple(values), items: vec![], size: Size::Md, enabled: true }
    }
    /// 아이콘 항목 (`label`은 스크린리더 이름 + 툴팁)
    pub fn item(mut self, value: T, icon: char, label: impl Into<String>) -> Self {
        self.items.push(GroupItem { value, icon: Some(icon), text: None, label: label.into(), enabled: true });
        self
    }
    /// 글자 항목
    pub fn text_item(mut self, value: T, text: impl Into<String>) -> Self {
        let t = text.into();
        self.items.push(GroupItem { value, icon: None, label: t.clone(), text: Some(t), enabled: true });
        self
    }
    /// 바로 앞에 넣은 항목을 끄기
    pub fn disabled(mut self) -> Self {
        if let Some(i) = self.items.last_mut() { i.enabled = false; }
        self
    }
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }

    pub fn show(mut self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let h = control_h(self.size);
        let ih = h - 6.0;
        let enabled = self.enabled && ui.is_enabled();
        let widths: Vec<f32> = self.items.iter().map(|it| toggle_width(ui, ih, it.icon, it.text.as_deref())).collect();
        let w = 6.0 + widths.iter().sum::<f32>() + 2.0 * (self.items.len().saturating_sub(1)) as f32;
        let (rect, mut resp) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let multiple = matches!(self.value, GroupValue::Multiple(_));
        resp.widget_info(|| WidgetInfo::labeled(if multiple { Role::Toolbar } else { Role::RadioGroup }, enabled, ""));
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        ui.painter().rect(rect, radius(fd::RADIUS_MD), fade(col(c.bg_field), a), Stroke::new(fd::BORDER_WIDTH_DEFAULT, fade(col(c.border_default), a)), StrokeKind::Inside);

        let ids: Vec<Id> = (0..self.items.len()).map(|i| self.id.with(i)).collect();
        let mut focus_to: Option<usize> = None;
        let mut x = rect.left() + 3.0;
        let mut changed = false;
        for (i, it) in self.items.iter().enumerate() {
            let ir = Rect::from_min_size(pos2(x, rect.top() + 3.0), vec2(widths[i], ih));
            x += widths[i] + 2.0;
            let item_enabled = enabled && it.enabled;
            let r = ui.interact(ir, ids[i], if item_enabled { Sense::click() } else { Sense::hover() });
            let on = match &self.value {
                GroupValue::Single(v) => **v == it.value,
                GroupValue::Multiple(v) => v.contains(&it.value),
            };
            r.widget_info(|| WidgetInfo::selected(if multiple { Role::Button } else { Role::RadioButton }, item_enabled, on, &it.label));
            if r.clicked() {
                match &mut self.value {
                    GroupValue::Single(v) => {
                        if **v != it.value { **v = it.value.clone(); changed = true; }
                    }
                    GroupValue::Multiple(v) => {
                        if let Some(k) = v.iter().position(|x| *x == it.value) { v.remove(k); } else { v.push(it.value.clone()); }
                        changed = true;
                    }
                }
            }
            if r.has_focus() {
                // 화살표 키를 egui 포커스 이동 대신 이 묶음이 쓰도록
                ui.memory_mut(|m| m.set_focus_lock_filter(ids[i], egui::EventFilter { horizontal_arrows: true, vertical_arrows: false, tab: false, escape: false }));
                let n = self.items.len();
                let next = |from: usize, dir: i32| -> usize {
                    let mut k = from as i32;
                    for _ in 0..n {
                        k = (k + dir).rem_euclid(n as i32);
                        if self.items[k as usize].enabled { return k as usize; }
                    }
                    from
                };
                ui.input_mut(|inp| {
                    if inp.consume_key(egui::Modifiers::NONE, Key::ArrowRight) { focus_to = Some(next(i, 1)); }
                    if inp.consume_key(egui::Modifiers::NONE, Key::ArrowLeft) { focus_to = Some(next(i, -1)); }
                    if inp.consume_key(egui::Modifiers::NONE, Key::Home) { focus_to = self.items.iter().position(|x| x.enabled); }
                    if inp.consume_key(egui::Modifiers::NONE, Key::End) { focus_to = self.items.iter().rposition(|x| x.enabled); }
                });
            }
            let now_on = match &self.value {
                GroupValue::Single(v) => **v == it.value,
                GroupValue::Multiple(v) => v.contains(&it.value),
            };
            let rr = radius(fd::RADIUS_SM);
            paint_toggle(ui, ir, rr, now_on, item_enabled && r.hovered(), item_enabled, it.icon, it.text.as_deref());
            if r.has_focus() && item_enabled { paint_focus_ring(ui, ir, rr); }
            if item_enabled {
                let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
                if it.text.is_none() { crate::overlay::tooltip(&r, &it.label); }
            }
        }
        if let Some(k) = focus_to {
            ui.memory_mut(|m| m.request_focus(ids[k]));
            // 하나만 고르는 묶음은 화살표로 옮기면 바로 고른다 (radio 동작)
            if let GroupValue::Single(v) = &mut self.value {
                if **v != self.items[k].value { **v = self.items[k].value.clone(); changed = true; }
            }
        }
        if changed { resp.mark_changed(); }
        resp
    }
}

// ───────────────────────── Button Group
/// 묶음 버튼 하나
#[derive(Clone, Debug)]
pub struct GroupButton {
    text: Option<String>,
    icon: Option<char>,
    label: String,
    enabled: bool,
}

impl GroupButton {
    /// 글자 버튼
    pub fn new(text: impl Into<String>) -> Self {
        let t = text.into();
        Self { label: t.clone(), text: Some(t), icon: None, enabled: true }
    }
    /// 아이콘만 (정사각) — `label`은 스크린리더 이름 + 툴팁
    pub fn icon_only(icon: char, label: impl Into<String>) -> Self { Self { text: None, icon: Some(icon), label: label.into(), enabled: true } }
    /// 글자 앞 아이콘
    pub fn icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
}

impl From<&str> for GroupButton {
    fn from(s: &str) -> Self { GroupButton::new(s) }
}

/// [`button_group`] 결과
pub struct ButtonGroupResponse {
    /// 눌린 버튼 번호
    pub clicked: Option<usize>,
    /// 버튼마다의 응답 (드롭다운을 붙일 때)
    pub responses: Vec<Response>,
}

/// Secondary 버튼을 붙여서 (Figma: Button Group). 바깥 모서리만 radius md, 안쪽 0, 맞닿은 테두리는 1px로 겹침.
///
/// ```ignore
/// let g = button_group(ui, "nav", Size::Md, [GroupButton::new("이전"), GroupButton::new("오늘"), GroupButton::new("다음")]);
/// if g.clicked == Some(1) { … }
/// ```
pub fn button_group(ui: &mut Ui, id_salt: impl std::hash::Hash + std::fmt::Debug, size: Size, buttons: impl IntoIterator<Item = impl Into<GroupButton>>) -> ButtonGroupResponse {
    button_group_with(ui, id_salt, size, Variant::Secondary, None, buttons)
}

/// 버튼 종류를 골라 붙인 묶음 (Figma: Button Group · Style). Secondary는 맞닿은 테두리 1px 겹침,
/// 그 밖(Soft · Ghost …)은 테두리가 없어 1px 띄워 바탕이 구분선. `background`는 Secondary · Soft의 배경색 ([`Button::background`]와 같음)
///
/// ```ignore
/// button_group_with(ui, "view", Size::Md, Variant::Soft, None, ["일", "주", "월"]);
/// ```
///
/// [`Button::background`]: crate::Button::background
pub fn button_group_with(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    size: Size,
    variant: Variant,
    background: Option<Color32>,
    buttons: impl IntoIterator<Item = impl Into<GroupButton>>,
) -> ButtonGroupResponse {
    let c = colors(ui.ctx());
    let id = Id::unique(("ult-button-group", id_salt));
    let buttons: Vec<GroupButton> = buttons.into_iter().map(Into::into).collect();
    let (h, px, gap, tstyle) = match size {
        Size::Sm => (fd::SIZE_CONTROL_SM, 10.0, 4.0, ty::BUTTON_MEDIUM_SMALL),
        Size::Md => (fd::SIZE_CONTROL_MD, 12.0, 6.0, ty::BUTTON_MEDIUM_MEDIUM),
        Size::Lg => (fd::SIZE_CONTROL_LG, 16.0, 8.0, ty::BUTTON_MEDIUM_MEDIUM),
    };
    let widths: Vec<f32> = buttons
        .iter()
        .map(|b| match &b.text {
            None => h,
            Some(t) => {
                let g = ui.painter().layout_no_wrap(t.clone(), font(tstyle), Color32::PLACEHOLDER);
                px * 2.0 + g.size().x + b.icon.map_or(0.0, |_| fd::SIZE_ICON_SM + gap)
            }
        })
        .collect();
    let n = buttons.len();
    // Secondary: 맞닿은 테두리 1px 겹침 · 테두리 없는 종류: 1px 띄움 (웹 .ult-button-group과 같음)
    let step = if variant == Variant::Secondary { -fd::BORDER_WIDTH_DEFAULT } else { fd::BORDER_WIDTH_DEFAULT };
    let total = widths.iter().sum::<f32>() + step * n.saturating_sub(1) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(total, h), Sense::hover());
    let rmd = fd::RADIUS_MD as u8;
    let mut x = rect.left();
    let mut clicked = None;
    let mut responses = Vec::with_capacity(n);
    let mut hot_rect: Option<(Rect, CornerRadius)> = None;
    for (i, b) in buttons.iter().enumerate() {
        let br = Rect::from_min_size(pos2(x, rect.top()), vec2(widths[i], h));
        x += widths[i] + step;
        let first = i == 0;
        let last = i + 1 == n;
        let cr = CornerRadius { nw: if first { rmd } else { 0 }, sw: if first { rmd } else { 0 }, ne: if last { rmd } else { 0 }, se: if last { rmd } else { 0 } };
        let enabled = b.enabled && ui.is_enabled();
        let r = ui.interact(br, id.with(i), if enabled { Sense::click() } else { Sense::hover() });
        r.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &b.label));
        let pressed = enabled && r.is_pointer_button_down_on();
        let paint = button_paint(ui, c, variant, background, enabled && r.hovered(), pressed);
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        let p = ui.painter();
        p.rect(br, cr, fade(paint.bg, a), Stroke::new(fd::BORDER_WIDTH_DEFAULT, fade(paint.border, a)), StrokeKind::Inside);
        let fg = fade(paint.fg, a);
        match &b.text {
            None => {
                if let Some(ic) = b.icon { p.text(br.center(), Align2::CENTER_CENTER, ic, icon_font(fd::SIZE_ICON_SM), fg); }
            }
            Some(t) => {
                let g = ui.painter().layout_no_wrap(t.clone(), font(tstyle), Color32::PLACEHOLDER);
                let cw = g.size().x + b.icon.map_or(0.0, |_| fd::SIZE_ICON_SM + gap);
                let mut tx = br.center().x - cw / 2.0;
                if let Some(ic) = b.icon {
                    p.text(pos2(tx + 8.0, br.center().y), Align2::CENTER_CENTER, ic, icon_font(fd::SIZE_ICON_SM), fg);
                    tx += fd::SIZE_ICON_SM + gap;
                }
                p.galley(pos2(tx, br.center().y - g.size().y / 2.0), g, fg);
            }
        }
        if r.has_focus() && enabled { hot_rect = Some((br, cr)); }
        if r.clicked() { clicked = Some(i); }
        let r = if enabled { r.on_hover_cursor(egui::CursorIcon::PointingHand) } else { r };
        if b.text.is_none() { crate::overlay::tooltip(&r, &b.label); }
        responses.push(r);
    }
    // 포커스 링은 이웃 버튼에 덮이지 않게 마지막에
    if let Some((r, cr)) = hot_rect { paint_focus_ring(ui, r, cr); }
    ButtonGroupResponse { clicked, responses }
}

/// 분할 버튼 (Figma: Split Button) — [글자][⌄]. 왼쪽을 누르면 `true`, 오른쪽 chevron은 메뉴를 연다.
///
/// ```ignore
/// if split_button(ui, "upload", "업로드", Some(icons::UPLOAD), 200.0, |ui| { ui.add(MenuItem::new("폴더 올리기")); }) { upload(); }
/// ```
pub fn split_button(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    text: impl Into<String>,
    icon: Option<char>,
    menu_width: f32,
    menu: impl FnOnce(&mut Ui),
) -> bool {
    let mut main = GroupButton::new(text);
    if let Some(ic) = icon { main = main.icon(ic); }
    let g = button_group(ui, id_salt, Size::Md, [main, GroupButton::icon_only(crate::icons::CHEVRON_DOWN, crate::strings(ui.ctx()).more_options.clone())]);
    if let Some(r) = g.responses.get(1) {
        crate::overlay::dropdown_menu(r, menu_width, menu);
    }
    g.clicked == Some(0)
}
