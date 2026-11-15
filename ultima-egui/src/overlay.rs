//! 떠 있는 부품: Menu · DropdownMenu · ContextMenu · Tooltip · Popover · Dialog · Drawer
//! (Figma: Menu · Menu Item · Dropdown Menu · Context Menu · Tooltip · Popover · Dialog · Drawer)
use egui::{
    pos2, vec2, Align, Align2, Area, Color32, Context, Frame, Id, InnerResponse, Layout, Margin, Modal, Popup,
    PopupCloseBehavior, RectAlign, Response, Role, Sense, Shape, Stroke, StrokeKind, Ui, Widget, WidgetInfo,
};
use ultima_tokens::{foundation as fd, shadow as sh, typography as ty};

use crate::button::{hover_fill, paint_focus_ring, IconButton, Size};
use crate::theme::{col, colors, font, icon_font, radius, shadow};
use crate::util::fade;

/// 떠 있는 패널 틀: surface-2 + border/default + Shadow/400, radius/lg, 패딩 4 (메뉴 · 목록)
pub fn popup_frame(ctx: &Context) -> Frame {
    let c = colors(ctx);
    Frame::new()
        .fill(col(c.bg_surface_2))
        .stroke(Stroke::new(fd::BORDER_WIDTH_DEFAULT, col(c.border_default)))
        .corner_radius(radius(fd::RADIUS_LG))
        .inner_margin(Margin::same(4))
        .shadow(shadow(sh::S400))
}

fn menu_style(style: &mut egui::Style) {
    style.spacing.item_spacing = vec2(0.0, 2.0);
    style.spacing.menu_margin = Margin::same(4);
}

// ───────────────────────── Menu Item
/// 메뉴 항목 (Figma: Menu Item). 높이 32, radius/md, hover = hover-raised, 선택 = 오른쪽 체크만
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct MenuItem {
    label: String,
    icon: Option<char>,
    hint: Option<String>,
    selected: Option<bool>,
    danger: bool,
    enabled: bool,
}

impl MenuItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), icon: None, hint: None, selected: None, danger: false, enabled: true }
    }
    /// 앞 아이콘 (Figma: Leading icon)
    pub fn icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }
    /// 오른쪽 보조 글자 (단축키 등)
    pub fn hint(mut self, hint: impl Into<String>) -> Self { self.hint = Some(hint.into()); self }
    /// 체크형 항목 — 켜지면 오른쪽 체크
    pub fn selected(mut self, on: bool) -> Self { self.selected = Some(on); self }
    /// 지우기처럼 되돌리기 어려운 항목 — feedback/danger 색
    pub fn danger(mut self) -> Self { self.danger = true; self }
    pub fn enabled(mut self, on: bool) -> Self { self.enabled = on; self }
}

impl Widget for MenuItem {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let enabled = self.enabled && ui.is_enabled();
        let w = ui.available_width().max(160.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(w, fd::SIZE_CONTROL_MD), if enabled { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| match self.selected {
            Some(s) => WidgetInfo::selected(Role::MenuItemCheckBox, enabled, s, &self.label),
            None => WidgetInfo::labeled(Role::MenuItem, enabled, &self.label),
        });
        let hot = enabled && (resp.hovered() || resp.has_focus());
        let p = ui.painter();
        if hot { p.rect_filled(rect, radius(fd::RADIUS_MD), hover_fill(ui)); }
        let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
        let fg = if self.danger { col(c.feedback_danger) } else { col(c.text_primary) };
        let icon_c = if self.danger { col(c.feedback_danger) } else if hot || self.selected == Some(true) { col(c.icon_primary) } else { col(c.icon_secondary) };
        let mut x = rect.left() + 8.0;
        let cy = rect.center().y;
        if let Some(ic) = self.icon {
            p.text(pos2(x + 8.0, cy), Align2::CENTER_CENTER, ic, icon_font(fd::SIZE_ICON_SM), fade(icon_c, a));
            x += 16.0 + 8.0;
        }
        p.text(pos2(x, cy), Align2::LEFT_CENTER, &self.label, font(ty::B3), fade(fg, a));
        let mut rx = rect.right() - 8.0;
        if self.selected == Some(true) {
            p.text(pos2(rx - 8.0, cy), Align2::CENTER_CENTER, crate::icons::CHECK, icon_font(fd::SIZE_ICON_SM), fade(col(c.icon_primary), a));
            rx -= 16.0 + 8.0;
        }
        if let Some(h) = &self.hint {
            // 단축키 기호(⌘ ⇧ ⌥ ↵ …)는 lucide로 바꿔 그린다
            let g = ui.fonts_mut(|f| f.layout_job(crate::util::key_job(h, font(ty::C1), fade(col(c.text_tertiary), a))));
            p.galley(pos2(rx - g.size().x, cy - g.size().y / 2.0), g, fade(col(c.text_tertiary), a));
        }
        if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
    }
}

/// 하위 메뉴 (Figma: Menu Item `Submenu=true`). [`dropdown_menu`] · [`context_menu`] · 다른 `sub_menu` 안에서.
///
/// 트리거 = 메뉴 항목 + 오른쪽 chevron-right(icon-sm, text/tertiary), 열려 있는 동안 hover 배경 유지.
/// 패널 = 메뉴와 같은 틀, 부모 메뉴 바깥 가장자리 + 4, 첫 항목이 트리거와 같은 줄(위 −5). 오른쪽에 자리가 없으면 왼쪽으로.
/// 마우스를 올리면 · → · Enter/Space로 열리고 ← · Esc로 닫힌다 (egui 하위 메뉴 동작). 잎 항목을 고르면 전체가 닫힌다.
///
/// ```ignore
/// dropdown_menu(&r, 220.0, |ui| {
///     sub_menu(ui, "가져오기", Some(icons::IMPORT), |ui| {
///         if ui.add(MenuItem::new("OBJ")).clicked() { … }
///     });
/// });
/// ```
pub fn sub_menu<R>(ui: &mut Ui, label: impl Into<String>, icon: Option<char>, content: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
    sub_menu_width(ui, label, icon, 220.0, content)
}

/// [`sub_menu`]와 같고 패널 폭(기본 220)을 정한다
pub fn sub_menu_width<R>(ui: &mut Ui, label: impl Into<String>, icon: Option<char>, width: f32, content: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
    let label = label.into();
    let c = colors(ui.ctx());
    let enabled = ui.is_enabled();
    let w = ui.available_width().max(160.0);
    let bg_idx = ui.painter().add(Shape::Noop);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, fd::SIZE_CONTROL_MD), if enabled { Sense::click() } else { Sense::hover() });
    let inner = egui::containers::menu::SubMenu::new()
        .config(egui::containers::menu::MenuConfig::new().submenu_gap(4.0).style(menu_style))
        .show(ui, &resp, |ui| {
            ui.set_width(width - 8.0);
            content(ui)
        });
    let open = inner.is_some();
    resp.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, &label));
    ui.ctx().accesskit_node_builder(resp.id, |b| {
        b.set_has_popup(egui::accesskit::HasPopup::Menu);
        b.set_expanded(open);
    });
    let hot = enabled && (open || resp.hovered() || resp.has_focus());
    let p = ui.painter();
    if hot { p.set(bg_idx, egui::epaint::RectShape::filled(rect, radius(fd::RADIUS_MD), hover_fill(ui))); }
    let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
    let mut x = rect.left() + 8.0;
    let cy = rect.center().y;
    if let Some(ic) = icon {
        p.text(pos2(x + 8.0, cy), Align2::CENTER_CENTER, ic, icon_font(fd::SIZE_ICON_SM), fade(col(if hot { c.icon_primary } else { c.icon_secondary }), a));
        x += 16.0 + 8.0;
    }
    p.text(pos2(x, cy), Align2::LEFT_CENTER, &label, font(ty::B3), fade(col(c.text_primary), a));
    p.text(pos2(rect.right() - 8.0 - 8.0, cy), Align2::CENTER_CENTER, crate::icons::CHEVRON_RIGHT, icon_font(fd::SIZE_ICON_SM), fade(col(c.text_tertiary), a));
    if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand); }
    inner
}

/// 메뉴 항목 묶음 사이 구분선
pub fn menu_separator(ui: &mut Ui) {
    let c = colors(ui.ctx());
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 9.0), Sense::hover());
    let y = rect.center().y;
    ui.painter().hline((rect.left() - 4.0)..=(rect.right() + 4.0), y, Stroke::new(1.0, col(c.border_subtle)));
}

/// 버튼 아래 메뉴 (Figma: Dropdown Menu). 트리거와 사이 6. 항목을 누르면 닫힌다.
///
/// ```ignore
/// let r = ui.add(Button::new("정렬").secondary().trailing_icon(icons::CHEVRON_DOWN));
/// dropdown_menu(&r, 220.0, |ui| { if ui.add(MenuItem::new("이름순")).clicked() { … } });
/// ```
pub fn dropdown_menu<R>(trigger: &Response, width: f32, content: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
    Popup::menu(trigger)
        .frame(popup_frame(&trigger.ctx))
        .style(menu_style)
        .gap(6.0)
        .width(width - 8.0)
        .align(RectAlign::BOTTOM_START)
        .show(content)
}

/// 우클릭 메뉴 (Figma: Context Menu)
pub fn context_menu<R>(target: &Response, width: f32, content: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
    Popup::context_menu(target).frame(popup_frame(&target.ctx)).style(menu_style).width(width - 8.0).show(content)
}

// ───────────────────────── Tooltip
/// 아이콘 버튼 라벨 (Figma: Tooltip). 반전 색(text/primary 배경 + bg/canvas 글자), radius/sm, 화살표 8
pub fn tooltip(resp: &Response, text: impl Into<String>) {
    let text = text.into();
    if !egui::Tooltip::should_show_tooltip(resp, false) || resp.is_pointer_button_down_on() {
        return;
    }
    let ctx = resp.ctx.clone();
    let c = colors(&ctx);
    let frame = Frame::new().fill(col(c.text_primary)).corner_radius(radius(fd::RADIUS_SM)).inner_margin(Margin::symmetric(8, 4));
    let shown = Popup::from_response(resp)
        .kind(egui::PopupKind::Tooltip)
        .open(true)
        .frame(frame)
        .gap(8.0)
        .align(RectAlign::TOP)
        .align_alternatives(&[RectAlign::BOTTOM, RectAlign::RIGHT, RectAlign::LEFT])
        .show(|ui| {
            ui.label(egui::RichText::new(&text).font(font(ty::C2)).color(col(c.bg_canvas)));
        });
    if let Some(r) = shown {
        // 화살표: 트리거 쪽 가장자리 가운데에 8px 마름모
        let pr = r.response.rect;
        let ar = resp.rect;
        let below = pr.center().y > ar.center().y;
        let x = ar.center().x.clamp(pr.left() + 8.0, pr.right() - 8.0);
        let y = if below { pr.top() } else { pr.bottom() };
        let d = if below { -4.0 } else { 4.0 };
        let pts = vec![pos2(x - 4.0, y), pos2(x + 4.0, y), pos2(x, y + d)];
        ctx.layer_painter(r.response.layer_id).add(Shape::convex_polygon(pts, col(c.text_primary), Stroke::NONE));
    }
}

/// `resp.ult_tooltip("새 폴더")`
pub trait TooltipExt {
    fn ult_tooltip(self, text: impl Into<String>) -> Self;
}
impl TooltipExt for Response {
    fn ult_tooltip(self, text: impl Into<String>) -> Self {
        tooltip(&self, text);
        self
    }
}

// ───────────────────────── Popover
/// 트리거에 붙는 패널 (Figma: Popover). surface-2 + border/default + Shadow/400, 패딩 16, 폭 280, 트리거와 사이 6. 바깥 클릭 · Esc로 닫힘
pub fn popover<R>(trigger: &Response, width: f32, content: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
    let frame = popup_frame(&trigger.ctx).inner_margin(Margin::same(16));
    Popup::from_toggle_button_response(trigger)
        .frame(frame)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .gap(6.0)
        .width(width - 32.0)
        .align(RectAlign::BOTTOM_START)
        .style(|s: &mut egui::Style| s.spacing.item_spacing = vec2(8.0, 12.0))
        .show(content)
}

// ───────────────────────── Dialog
/// Figma: Dialog · Size (sm 400 · md 520)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DialogSize {
    #[default]
    Sm,
    Md,
}

/// 모달 (Figma: Dialog). surface-2 + Shadow/700, radius/xl, 패딩 24, 뒤에 bg/overlay 60%. Esc · 바깥 클릭으로 닫힘
pub struct Dialog {
    id: Id,
    title: String,
    description: Option<String>,
    size: DialogSize,
    dismissible: bool,
    close_label: Option<String>,
}

impl Dialog {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, title: impl Into<String>) -> Self {
        Self { id: Id::unique(id_salt), title: title.into(), description: None, size: DialogSize::Sm, dismissible: true, close_label: None }
    }
    /// 닫기 버튼 이름 · 툴팁 (기본: [`Strings::close`](crate::Strings::close))
    pub fn close_label(mut self, l: impl Into<String>) -> Self { self.close_label = Some(l.into()); self }
    /// 제목 아래 설명
    pub fn description(mut self, d: impl Into<String>) -> Self { self.description = Some(d.into()); self }
    pub fn size(mut self, s: DialogSize) -> Self { self.size = s; self }
    /// 바깥 클릭으로 닫기 (지우기 확인처럼 실수하면 안 되는 곳은 false)
    pub fn dismissible(mut self, on: bool) -> Self { self.dismissible = on; self }

    /// `open`이 true일 때 그린다. `body`에서 [`dialog_footer`]로 버튼 줄을 넣는다. 닫히면 `open = false`.
    pub fn show<R>(self, ctx: &Context, open: &mut bool, body: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if !*open { return None; }
        let c = colors(ctx);
        let w = match self.size { DialogSize::Sm => 400.0, DialogSize::Md => 520.0 };
        let frame = Frame::new()
            .fill(col(c.bg_surface_2))
            .stroke(Stroke::new(1.0, col(c.border_subtle)))
            .corner_radius(radius(fd::RADIUS_XL))
            .inner_margin(Margin::same(24))
            .shadow(shadow(sh::S700));
        let close_label = self.close_label.clone().unwrap_or_else(|| crate::strings(ctx).close.clone());
        let mut close = false;
        let resp = Modal::new(self.id).frame(frame).backdrop_color(fade(col(c.bg_overlay), 0.6)).show(ctx, |ui| {
            ui.set_width(w - 48.0);
            ui.spacing_mut().item_spacing = vec2(8.0, 16.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&self.title).font(font(ty::S1)).color(col(c.text_primary)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(IconButton::new(crate::icons::X, close_label).size(Size::Sm)).clicked() { close = true; }
                });
            });
            if let Some(d) = &self.description {
                ui.label(egui::RichText::new(d).font(font(ty::B3)).color(col(c.text_secondary)));
            }
            body(ui)
        });
        if close || (resp.should_close() && (self.dismissible || ctx.input(|i| i.key_pressed(egui::Key::Escape)))) {
            *open = false;
        }
        Some(resp.inner)
    }
}

/// 다이얼로그 · 드로어 아래 버튼 줄 (오른쪽 정렬, 사이 8)
pub fn dialog_footer(ui: &mut Ui, buttons: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        buttons(ui);
    });
}

// ───────────────────────── Drawer
/// Figma: Drawer · Size (sm 320 · md 400 · lg 560)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DrawerSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// 옆에서 나오는 패널 (Figma: Drawer). 높이 100%, surface-2 + 붙은 반대쪽 border/subtle + Shadow/700,
/// 헤더 56(S1 + 닫기), 본문 패딩 24, 푸터 border-top. 뒤 bg/overlay 60%, 200ms 슬라이드
pub struct Drawer {
    id: Id,
    title: String,
    size: DrawerSize,
    left: bool,
    dismissible: bool,
    close_label: Option<String>,
}

impl Drawer {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, title: impl Into<String>) -> Self {
        Self { id: Id::unique(id_salt), title: title.into(), size: DrawerSize::Md, left: false, dismissible: true, close_label: None }
    }
    /// 닫기 버튼 이름 · 툴팁 (기본: [`Strings::close`](crate::Strings::close))
    pub fn close_label(mut self, l: impl Into<String>) -> Self { self.close_label = Some(l.into()); self }
    pub fn size(mut self, s: DrawerSize) -> Self { self.size = s; self }
    /// 왼쪽에서 (기본 오른쪽)
    pub fn left(mut self) -> Self { self.left = true; self }
    pub fn dismissible(mut self, on: bool) -> Self { self.dismissible = on; self }

    /// `body`는 본문, `footer`가 Some이면 아래 버튼 줄 (border-top, 오른쪽 정렬)
    pub fn show<R>(self, ctx: &Context, open: &mut bool, body: impl FnOnce(&mut Ui) -> R, footer: Option<&mut dyn FnMut(&mut Ui)>) -> Option<R> {
        let t = ctx.animate_bool_with_time(self.id.with("anim"), *open, 0.2);
        if t <= 0.0 { return None; }
        let c = colors(ctx);
        let close_label = self.close_label.clone().unwrap_or_else(|| crate::strings(ctx).close.clone());
        let w = match self.size { DrawerSize::Sm => 320.0, DrawerSize::Md => 400.0, DrawerSize::Lg => 560.0 };
        let screen = ctx.content_rect();
        // 배경
        let bg = Area::new(self.id.with("backdrop")).order(egui::Order::Foreground).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(r, 0.0, fade(col(c.bg_overlay), 0.6 * t));
            resp
        });
        let ease = 1.0 - (1.0 - t).powi(3);
        let x = if self.left { screen.left() - w * (1.0 - ease) } else { screen.right() - w * ease };
        let mut close = false;
        let mut out = None;
        Area::new(self.id).order(egui::Order::Foreground).fixed_pos(pos2(x, screen.top())).interactable(true).show(ctx, |ui| {
            let rect = egui::Rect::from_min_size(pos2(x, screen.top()), vec2(w, screen.height()));
            ui.painter().rect_filled(rect, 0.0, col(c.bg_surface_2));
            crate::theme::paint_shadow(ui.painter(), rect, egui::CornerRadius::ZERO, sh::S700);
            ui.painter().rect_filled(rect, 0.0, col(c.bg_surface_2));
            let edge = if self.left { rect.right() } else { rect.left() };
            ui.painter().vline(edge, rect.y_range(), Stroke::new(1.0, col(c.border_subtle)));
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                // 헤더 56
                let (hr, _) = ui.allocate_exact_size(vec2(w, 56.0), Sense::hover());
                ui.painter().text(pos2(hr.left() + 24.0, hr.center().y), Align2::LEFT_CENTER, &self.title, font(ty::S1), col(c.text_primary));
                let br = egui::Rect::from_center_size(pos2(hr.right() - 16.0 - 14.0, hr.center().y), vec2(28.0, 28.0));
                if crate::util::place(ui, br, |ui| ui.add(IconButton::new(crate::icons::X, close_label).size(Size::Sm))).clicked() { close = true; }
                // 본문
                let foot_h = if footer.is_some() { 64.0 } else { 0.0 };
                let body_h = (screen.height() - 56.0 - foot_h).max(0.0);
                ui.allocate_ui_with_layout(vec2(w, body_h), Layout::top_down(Align::Min), |ui| {
                    egui::ScrollArea::vertical().max_height(body_h).show(ui, |ui| {
                        Frame::new().inner_margin(Margin::same(24)).show(ui, |ui| {
                            ui.set_width(w - 48.0);
                            ui.spacing_mut().item_spacing = vec2(8.0, 16.0);
                            out = Some(body(ui));
                        });
                    });
                });
                if let Some(f) = footer {
                    let (fr, _) = ui.allocate_exact_size(vec2(w, foot_h), Sense::hover());
                    ui.painter().hline(fr.x_range(), fr.top(), Stroke::new(1.0, col(c.border_subtle)));
                    let inner = fr.shrink2(vec2(24.0, 16.0));
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(Layout::right_to_left(Align::Center)));
                    child.spacing_mut().item_spacing.x = 8.0;
                    f(&mut child);
                }
            });
        });
        if close || (self.dismissible && bg.inner.clicked()) || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            *open = false;
        }
        out
    }
}

/// 사용하지 않는 import 경고 방지용 (포커스 링 재사용)
#[allow(dead_code)]
fn _keep(ui: &Ui, r: egui::Rect) { paint_focus_ring(ui, r, radius(fd::RADIUS_MD)); let _ = (Color32::TRANSPARENT, StrokeKind::Inside); }
