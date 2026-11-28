//! ⌘K 빠른 실행 (Figma: Command Menu · Command Item). 입력하면 걸러지고 ↑ ↓ · Enter로 실행, Esc로 닫힘
use egui::{pos2, vec2, Align2, Area, Context, Frame, Id, Key, KeyboardShortcut, Margin, Modifiers, Order, Rect, Sense, Stroke, TextEdit};
use ultima_tokens::{foundation as fd, shadow as sh, typography as ty};

use crate::theme::{col, colors, font, icon_font, radius, shadow};
use crate::util::fade;

/// 명령 하나
#[derive(Clone, Debug, PartialEq)]
pub struct CommandItem {
    pub id: String,
    pub label: String,
    pub group: Option<String>,
    pub icon: Option<char>,
    /// 표시용 단축키 ("⌘N")
    pub shortcut: Option<String>,
    pub keywords: Vec<String>,
    pub disabled: bool,
}

impl CommandItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), group: None, icon: None, shortcut: None, keywords: vec![], disabled: false }
    }
    pub fn group(mut self, g: impl Into<String>) -> Self { self.group = Some(g.into()); self }
    pub fn icon(mut self, i: char) -> Self { self.icon = Some(i); self }
    pub fn shortcut(mut self, s: impl Into<String>) -> Self { self.shortcut = Some(s.into()); self }
    pub fn keywords(mut self, k: &[&str]) -> Self { self.keywords = k.iter().map(|s| s.to_string()).collect(); self }
}

/// ⌘K(맥) · Ctrl+K가 눌렸는지 (눌렸으면 소비)
pub fn command_hotkey(ctx: &Context) -> bool {
    ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::K)))
}

#[derive(Clone, Default)]
struct St {
    query: String,
    active: usize,
}

/// 빠른 실행 창. 실행한 항목의 id를 돌려주고 닫는다
pub struct CommandMenu<'a> {
    id: Id,
    items: &'a [CommandItem],
    placeholder: Option<String>,
    empty_text: Option<String>,
    footer: bool,
}

impl<'a> CommandMenu<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, items: &'a [CommandItem]) -> Self {
        Self { id: Id::unique(id_salt), items, placeholder: None, empty_text: None, footer: true }
    }
    /// 기본: [`Strings::command_placeholder`](crate::Strings::command_placeholder)
    pub fn placeholder(mut self, p: impl Into<String>) -> Self { self.placeholder = Some(p.into()); self }
    /// 기본: [`Strings::command_empty`](crate::Strings::command_empty)
    pub fn empty_text(mut self, p: impl Into<String>) -> Self { self.empty_text = Some(p.into()); self }
    /// 아래 키 안내 줄 (↑↓ 이동 · ↵ 실행 · esc 닫기). 기본 켬, 문구는 locale
    pub fn footer(mut self, on: bool) -> Self { self.footer = on; self }

    pub fn show(self, ctx: &Context, open: &mut bool) -> Option<String> {
        if !*open { return None; }
        let c = colors(ctx);
        let strs = crate::strings(ctx);
        let kbd_bg = crate::status::kbd_fill(ctx, None);
        let placeholder = self.placeholder.clone().unwrap_or_else(|| strs.command_placeholder.clone());
        let empty_text = self.empty_text.clone().unwrap_or_else(|| strs.command_empty.clone());
        let mut st: St = ctx.data(|d| d.get_temp(self.id)).unwrap_or_default();
        let q = st.query.trim().to_lowercase();
        let list: Vec<&CommandItem> = self.items.iter().filter(|it| q.is_empty() || it.label.to_lowercase().contains(&q) || it.keywords.iter().any(|k| k.to_lowercase().contains(&q))).collect();
        if st.active >= list.len() { st.active = 0; }
        let mut run: Option<String> = None;
        let mut close = false;
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) && !list.is_empty() { st.active = (st.active + 1) % list.len(); }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) && !list.is_empty() { st.active = (st.active + list.len() - 1) % list.len(); }
            if i.consume_key(Modifiers::NONE, Key::Enter) { if let Some(it) = list.get(st.active) { if !it.disabled { run = Some(it.id.clone()); } } }
            if i.consume_key(Modifiers::NONE, Key::Escape) { close = true; }
        });
        let screen = ctx.content_rect();
        // 배경
        let bg = Area::new(self.id.with("backdrop")).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(r, 0.0, fade(col(c.bg_overlay), 0.6));
            resp
        });
        if bg.inner.clicked() { close = true; }
        let w = 560.0_f32.min(screen.width() - 32.0);
        Area::new(self.id).order(Order::Foreground).fixed_pos(pos2(screen.center().x - w / 2.0, screen.top() + screen.height() * 0.15)).show(ctx, |ui| {
            Frame::new()
                .fill(col(c.bg_surface_2))
                .stroke(Stroke::new(1.0, col(c.border_default)))
                .corner_radius(radius(fd::RADIUS_XL))
                .shadow(shadow(sh::S700))
                .show(ui, |ui| {
                    ui.set_width(w);
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    // 검색 52
                    let (sr, _) = ui.allocate_exact_size(vec2(w, 52.0), Sense::hover());
                    ui.painter().text(pos2(sr.left() + 16.0 + 8.0, sr.center().y), Align2::CENTER_CENTER, crate::icons::SEARCH, icon_font(16.0), col(c.icon_secondary));
                    ui.painter().hline(sr.x_range(), sr.bottom() - 0.5, Stroke::new(1.0, col(c.border_subtle)));
                    let tr = Rect::from_min_max(pos2(sr.left() + 16.0 + 16.0 + 10.0, sr.top()), pos2(sr.right() - 16.0, sr.bottom()));
                    let te = crate::util::place(ui, tr, |ui| ui.add(TextEdit::singleline(&mut st.query).id(self.id.with("q")).frame(Frame::NONE).margin(Margin::ZERO)
                        .font(font(ty::B2)).text_color(col(c.text_primary)).align(Align2::LEFT_CENTER)
                        .hint_text(egui::RichText::new(&placeholder).color(col(c.text_tertiary)))));
                    if !te.has_focus() { te.request_focus(); }
                    if te.changed() { st.active = 0; }
                    // 목록
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        Frame::new().inner_margin(Margin::same(8)).show(ui, |ui| {
                            ui.set_width(w - 16.0);
                            if list.is_empty() {
                                Frame::new().inner_margin(Margin::symmetric(8, 24)).show(ui, |ui| {
                                    ui.vertical_centered(|ui| ui.label(egui::RichText::new(&empty_text).font(font(ty::B3)).color(col(c.text_tertiary))));
                                });
                            }
                            let mut last_group: Option<&str> = None;
                            for (i, it) in list.iter().enumerate() {
                                if it.group.as_deref() != last_group {
                                    if let Some(g) = &it.group {
                                        Frame::new().inner_margin(Margin { left: 8, right: 8, top: 8, bottom: 4 }).show(ui, |ui| {
                                            ui.label(egui::RichText::new(g).font(font(ty::C2)).color(col(c.text_tertiary)));
                                        });
                                    }
                                    last_group = it.group.as_deref();
                                }
                                let (r, resp) = ui.allocate_exact_size(vec2(w - 16.0, 36.0), if it.disabled { Sense::hover() } else { Sense::click() });
                                let active = i == st.active;
                                if resp.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) { st.active = i; }
                                let p = ui.painter();
                                if active { p.rect_filled(r, radius(fd::RADIUS_MD), col(c.state_selected)); }
                                let a = if it.disabled { fd::STATE_OPACITY_DISABLED } else { 1.0 };
                                let mut x = r.left() + 8.0;
                                if let Some(ic) = it.icon {
                                    p.text(pos2(x + 8.0, r.center().y), Align2::CENTER_CENTER, ic, icon_font(16.0), fade(col(if active { c.icon_primary } else { c.icon_secondary }), a));
                                    x += 16.0 + 10.0;
                                }
                                p.text(pos2(x, r.center().y), Align2::LEFT_CENTER, &it.label, font(ty::B3), fade(col(c.text_primary), a));
                                if let Some(s) = &it.shortcut {
                                    crate::command::paint_kbd(p, pos2(r.right() - 8.0, r.center().y), s, &c, kbd_bg, a);
                                }
                                if resp.clicked() && !it.disabled { run = Some(it.id.clone()); }
                            }
                        });
                    });
                    // 힌트 36
                    if self.footer {
                        let (fr, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
                        ui.painter().hline(fr.x_range(), fr.top() + 0.5, Stroke::new(1.0, col(c.border_subtle)));
                        let mut x = fr.left() + 16.0;
                        for (k, t) in [("↑↓", &strs.command_hint_move), ("↵", &strs.command_hint_run), ("esc", &strs.command_hint_close)] {
                            let kr = paint_kbd_left(ui.painter(), pos2(x, fr.center().y), k, &c, kbd_bg);
                            let g = ui.painter().text(pos2(kr.right() + 4.0, fr.center().y), Align2::LEFT_CENTER, t, font(ty::C1), col(c.text_tertiary));
                            x = g.right() + 16.0;
                        }
                    }
                });
        });
        if run.is_some() || close {
            *open = false;
            st = St::default();
        }
        ctx.data_mut(|d| d.insert_temp(self.id, st));
        run
    }
}

/// Kbd 모양 (오른쪽 끝 기준): 높이 20, 패딩 6, `fill` + border/default, radius/xs, C2 text/secondary. `a` = 불투명도 (비활성 0.4)
pub(crate) fn paint_kbd(p: &egui::Painter, right_center: egui::Pos2, text: &str, c: &ultima_tokens::Semantic, fill: egui::Color32, a: f32) -> Rect {
    let fg = fade(col(c.text_secondary), a);
    let g = p.fonts_mut(|f| f.layout_job(crate::util::key_job(text, font(ty::C2), fg)));
    let w = (g.size().x + 12.0).max(20.0);
    let r = Rect::from_min_size(pos2(right_center.x - w, right_center.y - 10.0), vec2(w, 20.0));
    p.rect(r, radius(fd::RADIUS_XS), fade(fill, a), Stroke::new(1.0, fade(col(c.border_default), a)), egui::StrokeKind::Inside);
    p.galley(pos2(r.center().x - g.size().x / 2.0, r.center().y - g.size().y / 2.0), g, fg);
    r
}
/// Kbd 폭 (글자 + 패딩 6 · 6, 최소 20)
pub(crate) fn kbd_width(p: &egui::Painter, text: &str, c: &ultima_tokens::Semantic) -> f32 {
    let g = p.fonts_mut(|f| f.layout_job(crate::util::key_job(text, font(ty::C2), col(c.text_secondary))));
    (g.size().x + 12.0).max(20.0)
}
fn paint_kbd_left(p: &egui::Painter, left_center: egui::Pos2, text: &str, c: &ultima_tokens::Semantic, fill: egui::Color32) -> Rect {
    let w = kbd_width(p, text, c);
    paint_kbd(p, pos2(left_center.x + w, left_center.y), text, c, fill, 1.0)
}
