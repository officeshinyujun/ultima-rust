//! AppShell · Rail · RailItem · Sidebar · Breadcrumb (Figma: APP SHELL · TEMPLATE)
//! 레일 56 + 사이드바 264 + 헤더 48. 레일 · 사이드바 배경 bg/sidebar, 오른쪽 border/subtle.
use egui::{pos2, vec2, Align, Id, Layout, Rect, Response, Role, ScrollArea, Sense, Ui, UiBuilder, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{galley, hline, paint_icon, vline};
use crate::button::{hover_fill, paint_focus_ring, IconButton, Size};
use crate::theme::{col, colors, font, radius};

type Slot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// 주어진 사각형 안에 자식 Ui를 만든다
fn child(ui: &mut Ui, rect: Rect, layout: Layout, salt: &str) -> Ui {
    let mut u = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout).id_salt(salt));
    u.set_clip_rect(rect.intersect(ui.clip_rect()));
    u
}

/// 화면 틀: 레일 + 사이드바 + (헤더 + 내용). 남은 공간을 모두 쓴다.
///
/// ```ignore
/// AppShell::new()
///     .rail(|ui| { Rail::new().show(ui, |ui| { ui.add(RailItem::new(icons::HOUSE, "홈").selected(true)); }); })
///     .sidebar(|ui| { Sidebar::new("Knowledge Base").show(ui, |ui| { … }); })
///     .header(|ui| { ui.label("헤더"); })
///     .show(ui, |ui| { … 내용 … });
/// ```
#[derive(Default)]
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct AppShell<'a> {
    rail: Option<Slot<'a>>,
    sidebar: Option<Slot<'a>>,
    header: Option<Slot<'a>>,
}

impl<'a> AppShell<'a> {
    pub fn new() -> Self { Self { rail: None, sidebar: None, header: None } }
    pub fn rail(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.rail = Some(Box::new(f)); self }
    pub fn sidebar(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.sidebar = Some(Box::new(f)); self }
    pub fn header(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.header = Some(Box::new(f)); self }

    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        let c = colors(ui.ctx());
        let rect = ui.available_rect_before_wrap();
        ui.painter().rect_filled(rect, 0.0, col(c.bg_canvas));
        let mut x = rect.left();
        if let Some(f) = self.rail {
            let r = Rect::from_min_max(pos2(x, rect.top()), pos2(x + fd::LAYOUT_RAIL, rect.bottom()));
            f(&mut child(ui, r, Layout::top_down(Align::Center), "ult-shell-rail"));
            x = r.right();
        }
        if let Some(f) = self.sidebar {
            let r = Rect::from_min_max(pos2(x, rect.top()), pos2(x + fd::LAYOUT_SIDEBAR, rect.bottom()));
            f(&mut child(ui, r, Layout::top_down(Align::Min), "ult-shell-sidebar"));
            x = r.right();
        }
        let mut top = rect.top();
        if let Some(f) = self.header {
            let hr = Rect::from_min_max(pos2(x, top), pos2(rect.right(), top + fd::LAYOUT_HEADER));
            hline(ui.painter(), hr.left(), hr.right(), hr.bottom() - 1.0, col(c.border_subtle));
            let inner = Rect::from_min_max(pos2(hr.left() + 24.0, hr.top()), pos2(hr.right() - 24.0, hr.bottom() - 1.0));
            let mut hu = child(ui, inner, Layout::left_to_right(Align::Center), "ult-shell-header");
            hu.spacing_mut().item_spacing.x = 8.0;
            f(&mut hu);
            top = hr.bottom();
        }
        let cr = Rect::from_min_max(pos2(x, top), rect.max);
        let mut cu = child(ui, cr, Layout::top_down(Align::Min), "ult-shell-content");
        let out = ScrollArea::vertical()
            .id_salt("ult-shell-scroll")
            .auto_shrink([false, false])
            .show(&mut cu, |ui| {
                egui::Frame::new().inner_margin(24).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    content(ui)
                }).inner
            })
            .inner;
        ui.allocate_rect(rect, Sense::hover());
        out
    }
}

/// 왼쪽 아이콘 레일 (폭 56, 위아래 12, 사이 8). `show`에 RailItem들을 넣는다.
#[derive(Default)]
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct Rail<'a> {
    logo: Option<Slot<'a>>,
    footer: Option<Slot<'a>>,
    label: Option<String>,
}

impl<'a> Rail<'a> {
    pub fn new() -> Self { Self { logo: None, footer: None, label: None } }
    /// 화면 낭독기 이름 (기본: [`Strings::main_nav`](crate::Strings::main_nav))
    pub fn label(mut self, l: impl Into<String>) -> Self { self.label = Some(l.into()); self }
    /// 맨 위 로고 (아래 여백 8)
    pub fn logo(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.logo = Some(Box::new(f)); self }
    /// 맨 아래 묶음
    pub fn footer(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.footer = Some(Box::new(f)); self }

    pub fn show(self, ui: &mut Ui, items: impl FnOnce(&mut Ui)) -> Response {
        let c = colors(ui.ctx());
        let avail = ui.available_rect_before_wrap();
        let rect = Rect::from_min_size(avail.min, vec2(fd::LAYOUT_RAIL, avail.height()));
        ui.painter().rect_filled(rect, 0.0, col(c.bg_sidebar));
        vline(ui.painter(), rect.right() - 1.0, rect.top(), rect.bottom(), col(c.border_subtle));
        let inner = Rect::from_min_max(pos2(rect.left(), rect.top() + 12.0), pos2(rect.right() - 1.0, rect.bottom() - 12.0));
        let mut u = child(ui, inner, Layout::top_down(Align::Center), "ult-rail");
        u.spacing_mut().item_spacing.y = 8.0;
        if let Some(f) = self.logo { f(&mut u); u.add_space(8.0); }
        items(&mut u);
        if let Some(f) = self.footer {
            let fr = Rect::from_min_max(pos2(inner.left(), u.cursor().top()), inner.max);
            let mut fu = child(&mut u, fr, Layout::bottom_up(Align::Center), "ult-rail-footer");
            fu.spacing_mut().item_spacing.y = 8.0;
            f(&mut fu);
        }
        let resp = ui.allocate_rect(rect, Sense::hover());
        let label = self.label.unwrap_or_else(|| crate::strings(ui.ctx()).main_nav.clone());
        resp.widget_info(|| WidgetInfo::labeled(Role::Navigation, true, &label));
        resp
    }
}

/// 레일 항목 = Icon Button lg (40, radius/lg, 아이콘 18) + 툴팁(라벨)
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct RailItem {
    icon: char,
    label: String,
    selected: bool,
}

impl RailItem {
    pub fn new(icon: char, label: impl Into<String>) -> Self { Self { icon, label: label.into(), selected: false } }
    pub fn selected(mut self, on: bool) -> Self { self.selected = on; self }
}

impl Widget for RailItem {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.add(IconButton::new(self.icon, self.label).size(Size::Lg).selected(self.selected))
    }
}

/// 보조 사이드바 (폭은 놓인 칸, 보통 264): 헤더 48(제목 S2 + 동작) · top(패딩 12) · body(패딩 12, 사이 8, 스크롤) · footer
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct Sidebar<'a> {
    title: Option<String>,
    actions: Option<Slot<'a>>,
    top: Option<Slot<'a>>,
    footer: Option<Slot<'a>>,
}

impl<'a> Sidebar<'a> {
    pub fn new(title: impl Into<String>) -> Self { Self { title: Some(title.into()), actions: None, top: None, footer: None } }
    /// 제목 없는 사이드바
    pub fn untitled() -> Self { Self { title: None, actions: None, top: None, footer: None } }
    /// 헤더 오른쪽 동작 (Icon Button sm 등, 사이 2)
    pub fn actions(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.actions = Some(Box::new(f)); self }
    /// 헤더 아래 고정 영역 (검색 등)
    pub fn top(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.top = Some(Box::new(f)); self }
    pub fn footer(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.footer = Some(Box::new(f)); self }

    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
        let c = colors(ui.ctx());
        let rect = ui.available_rect_before_wrap();
        let p = ui.painter().clone();
        p.rect_filled(rect, 0.0, col(c.bg_sidebar));
        vline(&p, rect.right() - 1.0, rect.top(), rect.bottom(), col(c.border_subtle));
        let inner_r = rect.right() - 1.0;
        let mut y = rect.top();
        if let Some(t) = &self.title {
            let hr = Rect::from_min_max(pos2(rect.left(), y), pos2(inner_r, y + fd::LAYOUT_HEADER));
            hline(&p, hr.left(), hr.right(), hr.bottom() - 1.0, col(c.border_subtle));
            let content = Rect::from_min_max(pos2(hr.left() + 16.0, hr.top()), pos2(hr.right() - 8.0, hr.bottom() - 1.0));
            // 동작: 넣은 순서대로 왼쪽→오른쪽, 오른쪽 끝 정렬 (폭은 지난 프레임에 잰 값)
            let wid = ui.scope_id().with("ult-sidebar-actions-w");
            let mut actions_w = 0.0;
            if let Some(f) = self.actions {
                let last: f32 = ui.data(|d| d.get_temp(wid)).unwrap_or(0.0);
                let ar = Rect::from_min_max(pos2(content.right() - last, content.top()), content.max);
                let mut au = child(ui, ar, Layout::left_to_right(Align::Center), "ult-sidebar-actions");
                au.set_clip_rect(content.intersect(ui.clip_rect()));
                au.spacing_mut().item_spacing.x = 2.0;
                f(&mut au);
                let w = au.min_rect().width();
                if (w - last).abs() > 0.5 { ui.data_mut(|d| d.insert_temp(wid, w)); ui.ctx().request_discard("sidebar actions width"); }
                actions_w = w;
            }
            let title_w = (content.width() - actions_w - 4.0).max(0.0);
            let g = galley(ui, t, font(ty::S2));
            let tr = Rect::from_min_max(pos2(content.left(), content.top()), pos2(content.left() + title_w, content.bottom()));
            p.with_clip_rect(tr).galley(pos2(tr.left(), tr.center().y - g.size().y / 2.0), g, col(c.text_primary));
            y = hr.bottom();
        }
        if let Some(f) = self.top {
            // 높이를 모르니 먼저 그려 보고 아래 선을 긋는다
            let tr = Rect::from_min_max(pos2(rect.left() + 12.0, y + 12.0), pos2(inner_r - 12.0, rect.bottom()));
            let mut tu = child(ui, tr, Layout::top_down(Align::Min), "ult-sidebar-top");
            f(&mut tu);
            let bottom = tu.min_rect().bottom() + 12.0;
            hline(&p, rect.left(), inner_r, bottom - 1.0, col(c.border_subtle));
            y = bottom;
        }
        let mut bottom = rect.bottom();
        if let Some(f) = self.footer {
            // 아래에서부터: 먼저 그려 높이를 잰다
            let fr = Rect::from_min_max(pos2(rect.left() + 12.0, y), pos2(inner_r - 12.0, rect.bottom() - 12.0));
            let mut fu = child(ui, fr, Layout::bottom_up(Align::Min), "ult-sidebar-footer");
            f(&mut fu);
            let top = fu.min_rect().top() - 12.0;
            hline(&p, rect.left(), inner_r, top, col(c.border_subtle));
            bottom = top;
        }
        let br = Rect::from_min_max(pos2(rect.left(), y), pos2(inner_r, bottom));
        let mut bu = child(ui, br, Layout::top_down(Align::Min), "ult-sidebar-body");
        let out = ScrollArea::vertical().id_salt("ult-sidebar-scroll").auto_shrink([false, false]).show(&mut bu, |ui| {
            egui::Frame::new().inner_margin(12).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 8.0;
                body(ui)
            }).inner
        }).inner;
        ui.allocate_rect(rect, Sense::hover());
        out
    }
}

/// 경로 한 칸
#[derive(Clone, Debug)]
pub struct BreadcrumbItem {
    pub label: String,
    pub icon: Option<char>,
}

impl BreadcrumbItem {
    pub fn new(label: impl Into<String>) -> Self { Self { label: label.into(), icon: None } }
    pub fn icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }
}
impl From<&str> for BreadcrumbItem {
    fn from(s: &str) -> Self { Self::new(s) }
}

/// [`Breadcrumb::show`] 결과
pub struct BreadcrumbResponse {
    pub response: Response,
    /// 눌린 칸 (마지막 = 현재 위치는 누를 수 없음)
    pub clicked: Option<usize>,
}

/// 현재 위치 (Figma: Breadcrumb). 마지막은 현재(B4 text/primary), 구분 chevron 14 text/tertiary.
/// `max_items`(기본 4)를 넘으면 가운데를 … 로 접고, 누르면 펼친다.
#[must_use = "show(ui)로 그려야 해요"]
pub struct Breadcrumb {
    id: Id,
    items: Vec<BreadcrumbItem>,
    max_items: usize,
}

enum Crumb { Item(usize), Ellipsis }

impl Breadcrumb {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, items: impl IntoIterator<Item = impl Into<BreadcrumbItem>>) -> Self {
        Self { id: Id::unique(("ult-breadcrumb", id_salt)), items: items.into_iter().map(Into::into).collect(), max_items: 4 }
    }
    pub fn max_items(mut self, n: usize) -> Self { self.max_items = n.max(3); self }

    pub fn show(self, ui: &mut Ui) -> BreadcrumbResponse {
        let c = colors(ui.ctx());
        let expand_label = crate::strings(ui.ctx()).expand_breadcrumb.clone();
        let expanded = ui.data(|d| d.get_temp::<bool>(self.id).unwrap_or(false));
        let n = self.items.len();
        let shown: Vec<Crumb> = if !expanded && n > self.max_items {
            let mut v = vec![Crumb::Item(0), Crumb::Ellipsis];
            v.extend((n - (self.max_items - 2)..n).map(Crumb::Item));
            v
        } else {
            (0..n).map(Crumb::Item).collect()
        };
        let mut clicked = None;
        let mut expand = false;
        let inner = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (k, cr) in shown.iter().enumerate() {
                if k > 0 {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 20.0), Sense::hover());
                    paint_icon(ui.painter(), r.center(), crate::icons::CHEVRON_RIGHT, 14.0, col(c.text_tertiary));
                }
                let (label, icon, current, idx) = match cr {
                    Crumb::Item(i) => (self.items[*i].label.clone(), self.items[*i].icon, *i + 1 == n, Some(*i)),
                    Crumb::Ellipsis => ("…".to_string(), None, false, None),
                };
                let g = galley(ui, &label, font(if current { ty::B4 } else { ty::B3 }));
                let w = 8.0 + g.size().x + if icon.is_some() { 16.0 + 6.0 } else { 0.0 };
                let (rect, r) = ui.allocate_exact_size(vec2(w, 24.0), if current { Sense::hover() } else { Sense::click() });
                r.widget_info(|| WidgetInfo::labeled(if current { Role::Label } else { Role::Link }, true, if idx.is_none() { &expand_label } else { &label }));
                let hovered = !current && r.hovered();
                if hovered { ui.painter().rect_filled(rect, radius(fd::RADIUS_SM), hover_fill(ui)); }
                let fg = if current || hovered { col(c.text_primary) } else { col(c.text_secondary) };
                let mut x = rect.left() + 4.0;
                if let Some(ic) = icon { paint_icon(ui.painter(), pos2(x + 8.0, rect.center().y), ic, 16.0, fg); x += 22.0; }
                ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g, fg);
                if r.has_focus() && !current { paint_focus_ring(ui, rect.shrink(fd::STATE_FOCUS_OFFSET + 1.0), radius(fd::RADIUS_SM)); }
                if r.clicked() {
                    match idx { Some(i) => clicked = Some(i), None => expand = true }
                }
                if !current { r.on_hover_cursor(egui::CursorIcon::PointingHand); }
            }
        });
        if expand { ui.data_mut(|d| d.insert_temp(self.id, true)); }
        BreadcrumbResponse { response: inner.response, clicked }
    }
}
