//! 모달이 아닌 도구 창 (Figma: Window) — 설정 · 진단 · 찾아 바꾸기 · 단축키 안내처럼 화면과 같이 쓰는 창.
//!
//! 배경 막 없음, 포커스를 가두지 않음, 여러 개 동시에. 누른 창이 맨 앞으로.
//! 패널: bg/surface-2, 1px border/default, radius/lg, Shadow/500, 기본 폭 360.
//! 제목 줄 40 (패딩 0 4 0 12, B4, 아래 1px border/subtle) — 끌어서 옮긴다. 맨 앞이 아닌 창은 제목 text/secondary.
//! 본문 패딩 16 (넘치면 스크롤), `footer`가 있으면 위 1px border/subtle, 패딩 12 16, 오른쪽 정렬 사이 8.
use egui::{
    pos2, vec2, Align, Area, Context, CursorIcon, Frame, Id, InnerResponse, Key, LayerId, Layout, Margin, Order, Pos2, Rect,
    Role, Sense, Stroke, Ui, UiBuilder, Vec2, WidgetInfo,
};
use ultima_tokens::{foundation as fd, shadow as sh, typography as ty};

use crate::button::{IconButton, Size};
use crate::theme::{col, colors, font, radius, shadow};

type Slot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// 도구 창.
///
/// ```ignore
/// Window::new("settings", "설정").open(&mut show_settings).default_pos(pos2(80.0, 80.0)).resizable(true)
///     .footer(|ui| { if ui.add(Button::new("적용")).clicked() { … } })
///     .show(ctx, |ui| { … });
/// ```
#[must_use = "show(ctx, …)로 그려야 해요"]
pub struct Window<'a> {
    id: Id,
    title: String,
    open: Option<&'a mut bool>,
    default_pos: Option<Pos2>,
    width: f32,
    height: Option<f32>,
    resizable: bool,
    min_size: Vec2,
    close_label: Option<String>,
    close_on_escape: bool,
    actions: Option<Slot<'a>>,
    footer: Option<Slot<'a>>,
}

#[derive(Clone, Copy, Debug)]
struct WinState {
    pos: Pos2,
    /// 폭, 높이(0 = 내용 높이)
    size: Vec2,
    /// 지난 프레임에 그려진 패널 크기
    last: Vec2,
}

/// 창 쌓임 순서 (맨 뒤 = 맨 앞 창). (창 id, 마지막으로 그린 pass)
#[derive(Clone, Default)]
struct Stack(Vec<(Id, u64)>);

fn stack_id() -> Id { Id::unique("ultima.window.stack") }

const TITLE_H: f32 = 40.0;
const FOOTER_H: f32 = 12.0 + 32.0 + 12.0 + 1.0;

impl<'a> Window<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, title: impl Into<String>) -> Self {
        Self {
            id: Id::unique(("ult-window", id_salt)),
            title: title.into(),
            open: None,
            default_pos: None,
            width: 360.0,
            height: None,
            resizable: false,
            min_size: vec2(240.0, 160.0),
            close_label: None,
            close_on_escape: true,
            actions: None,
            footer: None,
        }
    }
    /// 열림 상태. 넣으면 닫기 버튼이 생기고 닫히면 false가 된다
    pub fn open(mut self, open: &'a mut bool) -> Self { self.open = Some(open); self }
    /// 처음 위치 (기본: 화면 가운데, 위에서 20%)
    pub fn default_pos(mut self, p: Pos2) -> Self { self.default_pos = Some(p); self }
    /// 처음 폭 (기본 360)
    pub fn default_width(mut self, w: f32) -> Self { self.width = w; self }
    /// 처음 높이 (기본: 내용 높이)
    pub fn default_height(mut self, h: f32) -> Self { self.height = Some(h); self }
    /// 오른쪽 아래 12px 손잡이로 크기 조절 (최소 240×160)
    pub fn resizable(mut self, on: bool) -> Self { self.resizable = on; self }
    /// 크기 조절 최소값 (기본 240×160)
    pub fn min_size(mut self, s: Vec2) -> Self { self.min_size = s; self }
    /// 닫기 버튼 이름 · 툴팁 (기본: [`Strings::close`](crate::Strings::close))
    pub fn close_label(mut self, l: impl Into<String>) -> Self { self.close_label = Some(l.into()); self }
    /// 창 안에 포커스가 있을 때(또는 맨 앞 창일 때) Esc로 닫기 (기본 켬)
    pub fn close_on_escape(mut self, on: bool) -> Self { self.close_on_escape = on; self }
    /// 제목 줄 오른쪽(닫기 왼쪽) 버튼들 — 오른쪽부터 놓인다. Icon Button sm을 쓴다
    pub fn actions(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.actions = Some(Box::new(f)); self }
    /// 아래 버튼 줄 (오른쪽 정렬, 오른쪽부터 놓인다)
    pub fn footer(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self { self.footer = Some(Box::new(f)); self }

    /// 그린다. 닫혀 있으면 `None`
    pub fn show<R>(self, ctx: &Context, add_contents: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
        let Self { id, title, open, default_pos, width, height, resizable, min_size, close_label, close_on_escape, actions, footer } = self;
        let pass = ctx.cumulative_pass_nr();
        if open.as_deref() == Some(&false) {
            ctx.data_mut(|d| {
                let st = d.get_temp_mut_or_default::<Stack>(stack_id());
                st.0.retain(|(w, _)| *w != id);
            });
            return None;
        }
        let c = colors(ctx);
        let strs = crate::strings(ctx);
        let close_label = close_label.unwrap_or_else(|| strs.close.clone());
        let screen = ctx.content_rect();
        let layer = LayerId::new(Order::Middle, id);
        let mut st: WinState = ctx.data(|d| d.get_temp(id)).unwrap_or_else(|| {
            let pos = default_pos.unwrap_or(pos2(screen.center().x - width / 2.0, screen.top() + screen.height() * 0.2));
            WinState { pos, size: vec2(width, height.unwrap_or(0.0)), last: vec2(width, height.unwrap_or(200.0)) }
        });

        // ── 쌓임 순서: 처음 보이면 맨 앞, 창 위를 누르면 맨 앞
        let pressed_on_me = ctx.input(|i| i.pointer.any_pressed().then(|| i.pointer.interact_pos()).flatten())
            .is_some_and(|p| ctx.layer_id_at(p) == Some(layer));
        let active = ctx.data_mut(|d| {
            let stack = d.get_temp_mut_or_default::<Stack>(stack_id());
            let known = stack.0.iter().position(|(w, _)| *w == id);
            match known {
                Some(i) if pressed_on_me => { stack.0.remove(i); stack.0.push((id, pass)); }
                Some(i) => stack.0[i].1 = pass,
                None => stack.0.push((id, pass)),
            }
            stack.0.iter().rev().find(|(_, p)| *p + 1 >= pass).map(|(w, _)| *w) == Some(id)
        });
        if pressed_on_me { ctx.move_to_top(layer); }

        let w = st.size.x.max(min_size.x);
        let fixed_h = if st.size.y > 0.0 { Some(st.size.y.max(min_size.y)) } else { None };
        // 화면 안으로
        st.pos.x = st.pos.x.clamp(screen.left(), (screen.right() - w).max(screen.left()));
        st.pos.y = st.pos.y.clamp(screen.top(), (screen.bottom() - st.last.y).max(screen.top()));

        let mut close = false;
        let mut drag_delta = Vec2::ZERO;
        let mut resize_delta: Option<Vec2> = None;
        let has_close = open.is_some();
        let area = Area::new(id).order(Order::Middle).fixed_pos(st.pos).constrain(false).interactable(true).show(ctx, |ui| {
            let frame = Frame::new()
                .fill(col(c.bg_surface_2))
                .stroke(Stroke::new(fd::BORDER_WIDTH_DEFAULT, col(c.border_default)))
                .corner_radius(radius(fd::RADIUS_LG))
                .shadow(shadow(sh::S500));
            let inner_w = w - 2.0;
            let fr = frame.show(ui, |ui| {
                ui.set_width(inner_w);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                // 제목 줄 40
                let (tr, tresp) = ui.allocate_exact_size(vec2(inner_w, TITLE_H), Sense::drag());
                ui.painter().hline(tr.x_range(), tr.bottom() - 0.5, Stroke::new(1.0, col(c.border_subtle)));
                let mut right = tr.right() - 4.0;
                if has_close {
                    let br = Rect::from_min_size(pos2(right - fd::SIZE_CONTROL_SM, tr.center().y - fd::SIZE_CONTROL_SM / 2.0), Vec2::splat(fd::SIZE_CONTROL_SM));
                    if crate::util::place(ui, br, |ui| ui.add(IconButton::new(crate::icons::X, close_label.clone()).size(Size::Sm))).clicked() { close = true; }
                    right = br.left() - 4.0;
                }
                if let Some(a) = actions {
                    let ar = Rect::from_min_max(pos2(tr.left() + 12.0, tr.top()), pos2(right, tr.bottom()));
                    let mut child = ui.new_child(UiBuilder::new().max_rect(ar).layout(Layout::right_to_left(Align::Center)));
                    child.spacing_mut().item_spacing.x = 4.0;
                    a(&mut child);
                    let used = child.min_rect();
                    if used.width() > 0.0 { right = used.left() - 4.0; }
                }
                let title_rect = Rect::from_min_max(pos2(tr.left() + 12.0, tr.top()), pos2((right - 4.0).max(tr.left() + 12.0), tr.bottom()));
                let mut tchild = ui.new_child(UiBuilder::new().max_rect(title_rect).layout(Layout::left_to_right(Align::Center)));
                tchild.add(
                    egui::Label::new(egui::RichText::new(&title).font(font(ty::B4)).color(col(if active { c.text_primary } else { c.text_secondary })))
                        .truncate()
                        .selectable(false),
                );
                if tresp.dragged() { drag_delta = tresp.drag_delta(); }
                if tresp.dragged() { ui.ctx().set_cursor_icon(CursorIcon::Grabbing); } else if tresp.hovered() { ui.ctx().set_cursor_icon(CursorIcon::Grab); }

                // 본문 (패딩 16)
                let foot_h = if footer.is_some() { FOOTER_H } else { 0.0 };
                let max_body = match fixed_h {
                    Some(h) => (h - 2.0 - TITLE_H - foot_h).max(0.0),
                    None => (screen.height() * 0.85 - TITLE_H - foot_h).max(80.0),
                };
                let inner = ui.allocate_ui_with_layout(vec2(inner_w, max_body), Layout::top_down(Align::Min), |ui| {
                    if let Some(h) = fixed_h { ui.set_min_height((h - 2.0 - TITLE_H - foot_h).max(0.0)); }
                    egui::ScrollArea::vertical().id_salt(id.with("body")).max_height(max_body).auto_shrink([false, true]).show(ui, |ui| {
                        Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                            ui.set_width(inner_w - 32.0);
                            ui.spacing_mut().item_spacing = vec2(8.0, 12.0);
                            add_contents(ui)
                        }).inner
                    }).inner
                }).inner;
                // 푸터
                if let Some(f) = footer {
                    let (fr, _) = ui.allocate_exact_size(vec2(inner_w, FOOTER_H), Sense::hover());
                    ui.painter().hline(fr.x_range(), fr.top() + 0.5, Stroke::new(1.0, col(c.border_subtle)));
                    let fi = Rect::from_min_max(pos2(fr.left() + 16.0, fr.top() + 1.0 + 12.0), pos2(fr.right() - 16.0, fr.bottom() - 12.0));
                    let mut child = ui.new_child(UiBuilder::new().max_rect(fi).layout(Layout::right_to_left(Align::Center)));
                    child.spacing_mut().item_spacing.x = 8.0;
                    f(&mut child);
                }
                inner
            });
            // 크기 조절 손잡이 (오른쪽 아래 12) — 창 안 맨 위에 둔다
            if resizable {
                let panel = fr.response.rect;
                let hr = Rect::from_min_size(panel.max - Vec2::splat(12.0), Vec2::splat(12.0));
                let hresp = ui.interact(hr, id.with("resize"), Sense::drag());
                if hresp.hovered() || hresp.dragged() { ui.ctx().set_cursor_icon(CursorIcon::ResizeNwSe); }
                if hresp.dragged() { resize_delta = Some(hresp.drag_delta()); }
                let g = col(if hresp.hovered() || hresp.dragged() { c.icon_secondary } else { c.border_strong });
                for k in [4.0, 8.0] {
                    ui.painter().line_segment([pos2(hr.right() - 3.0, hr.bottom() - 3.0 - k), pos2(hr.right() - 3.0 - k, hr.bottom() - 3.0)], Stroke::new(1.0, g));
                }
            }
            fr.inner
        });
        let panel = area.response.rect;

        // ── 상태 갱신
        st.pos += drag_delta;
        st.last = panel.size();
        if let Some(d) = resize_delta {
            let base = if st.size.y > 0.0 { st.size } else { vec2(w, panel.height()) };
            st.size = vec2((base.x + d.x).max(min_size.x), (base.y + d.y).max(min_size.y));
        }
        // Esc: 맨 앞 창이고, 포커스가 없거나 이 창 안에 있을 때 (창 안 팝업이 열려 있으면 팝업이 먼저 닫힌다)
        if close_on_escape && has_close && active && ctx.input(|i| i.key_pressed(Key::Escape)) && !egui::Popup::is_any_open(ctx) {
            let focus_here = ctx.memory(|m| m.focused()).and_then(|f| ctx.read_response(f)).is_none_or(|r| r.layer_id == layer);
            if focus_here { close = true; }
        }
        if close {
            if let Some(o) = open { *o = false; }
            ctx.data_mut(|d| {
                let stack = d.get_temp_mut_or_default::<Stack>(stack_id());
                stack.0.retain(|(w, _)| *w != id);
            });
        }
        ctx.data_mut(|d| d.insert_temp(id, st));
        area.response.widget_info(|| WidgetInfo::labeled(Role::Dialog, true, &title));
        Some(InnerResponse::new(area.inner, area.response))
    }
}
