//! 화면 오른쪽 아래 알림 (Figma: Toast). surface-2 + border/default + Shadow/600, 폭 380.
//! 마우스를 올려 두는 동안은 사라지지 않는다.
//!
//! ```ignore
//! ultima_egui::toast(ctx, Toast::success("파일 3개를 올렸어요").description("General Knowledge › Onboarding").action("실행 취소", || undo()));
//! // 매 프레임 마지막에 한 번
//! ultima_egui::show_toasts(ctx);
//! ```
use std::sync::{Arc, Mutex};

use egui::{pos2, vec2, Align, Align2, Area, Context, Frame, Id, Layout, Margin, Order, Stroke};
use ultima_tokens::{foundation as fd, shadow as sh, typography as ty};

use crate::button::{Button, IconButton, Size};
use crate::theme::{col, colors, font, icon_font, radius, shadow};

/// Figma: Toast · Tone
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToastTone {
    #[default]
    Neutral,
    Success,
    Danger,
    Info,
}

type Action = (String, Arc<dyn Fn() + Send + Sync>);

/// 토스트 하나
#[derive(Clone)]
pub struct Toast {
    title: String,
    description: Option<String>,
    tone: ToastTone,
    action: Option<Action>,
    /// 자동으로 닫히기까지 (초). 0이면 직접 닫을 때까지
    duration: f64,
}

impl Toast {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), description: None, tone: ToastTone::Neutral, action: None, duration: 5.0 }
    }
    pub fn success(title: impl Into<String>) -> Self { Self::new(title).tone(ToastTone::Success) }
    pub fn danger(title: impl Into<String>) -> Self { Self::new(title).tone(ToastTone::Danger).duration(0.0) }
    pub fn info(title: impl Into<String>) -> Self { Self::new(title).tone(ToastTone::Info) }
    pub fn tone(mut self, t: ToastTone) -> Self { self.tone = t; self }
    pub fn description(mut self, d: impl Into<String>) -> Self { self.description = Some(d.into()); self }
    /// 오른쪽 행동 (예: 실행 취소). 누르면 토스트도 닫힌다
    pub fn action(mut self, label: impl Into<String>, f: impl Fn() + Send + Sync + 'static) -> Self {
        self.action = Some((label.into(), Arc::new(f)));
        self
    }
    /// 초. 0이면 자동으로 닫히지 않음
    pub fn duration(mut self, secs: f64) -> Self { self.duration = secs; self }
}

#[derive(Default)]
struct State {
    seq: u64,
    items: Vec<(u64, Toast, f64)>,
}

fn state(ctx: &Context) -> Arc<Mutex<State>> {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<State>>>(Id::unique("ultima.toasts")).clone())
}

/// 토스트 띄우기 (최대 4개, 넘치면 오래된 것부터)
pub fn toast(ctx: &Context, t: Toast) -> u64 {
    let s = state(ctx);
    let mut s = s.lock().unwrap();
    s.seq += 1;
    let id = s.seq;
    s.items.push((id, t, 0.0));
    let n = s.items.len();
    if n > 4 { s.items.drain(0..n - 4); }
    ctx.request_repaint();
    id
}

/// 토스트 닫기
pub fn dismiss_toast(ctx: &Context, id: u64) {
    state(ctx).lock().unwrap().items.retain(|x| x.0 != id);
}

/// 매 프레임 한 번 (보통 마지막에) 불러서 토스트를 그린다
pub fn show_toasts(ctx: &Context) {
    let st = state(ctx);
    let items: Vec<(u64, Toast, f64)> = st.lock().unwrap().items.clone();
    if items.is_empty() { return; }
    let c = colors(ctx);
    let dt = ctx.input(|i| i.stable_dt as f64).min(0.1);
    let mut remove = vec![];
    let mut hovered = vec![];
    let w = 380.0_f32.min(ctx.content_rect().width() - 32.0);
    Area::new(Id::unique("ultima.toast.region")).order(Order::Foreground).anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -16.0)).show(ctx, |ui| {
        ui.set_width(w);
        ui.spacing_mut().item_spacing = vec2(0.0, 8.0);
        for (id, t, _) in &items {
            let r = Frame::new()
                .fill(col(c.bg_surface_2))
                .stroke(Stroke::new(1.0, col(c.border_default)))
                .corner_radius(radius(fd::RADIUS_LG))
                .inner_margin(Margin::same(12))
                .shadow(shadow(sh::S600))
                .show(ui, |ui| {
                    ui.set_width(w - 24.0);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing = vec2(12.0, 0.0);
                        let (ic, tone) = match t.tone {
                            ToastTone::Neutral => (crate::icons::BELL, c.icon_secondary),
                            ToastTone::Success => (crate::icons::CIRCLE_CHECK, c.feedback_success),
                            ToastTone::Danger => (crate::icons::CIRCLE_X, c.feedback_danger),
                            ToastTone::Info => (crate::icons::INFO, c.feedback_info),
                        };
                        // 아이콘 (제목 줄 가운데)
                        let (ir, _) = ui.allocate_exact_size(vec2(16.0, 28.0), egui::Sense::hover());
                        ui.painter().text(pos2(ir.center().x, ir.top() + 4.0 + 10.0), Align2::CENTER_CENTER, ic, icon_font(16.0), col(tone));
                        // 글자: 오른쪽 행동 · 닫기 폭을 뺀 나머지
                        let actions_w = if t.action.is_some() { 112.0 } else { 28.0 };
                        let text_w = (ui.available_width() - actions_w - 12.0).max(80.0);
                        let text = ui.allocate_ui_with_layout(vec2(text_w, 28.0), Layout::top_down(Align::Min), |ui| {
                            ui.set_width(text_w);
                            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new(&t.title).font(font(ty::B4)).color(col(c.text_primary)));
                            if let Some(d) = &t.description {
                                ui.label(egui::RichText::new(d).font(font(ty::C1)).color(col(c.text_secondary)));
                            }
                        });
                        // 행동 · 닫기: 글자 높이 기준 세로 가운데, 오른쪽 정렬
                        let h = text.response.rect.height().max(28.0);
                        ui.allocate_ui_with_layout(vec2(ui.available_width(), h), Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
                            if ui.add(IconButton::new(crate::icons::X, crate::strings(ui.ctx()).dismiss_notification.clone()).size(Size::Sm)).clicked() { remove.push(*id); }
                            if let Some((label, f)) = &t.action {
                                if ui.add(Button::new(label).secondary().size(Size::Sm)).clicked() {
                                    f();
                                    remove.push(*id);
                                }
                            }
                        });
                    });
                });
            if r.response.contains_pointer() { hovered.push(*id); }
        }
    });
    let mut s = st.lock().unwrap();
    for (id, t, el) in s.items.iter_mut() {
        if t.duration > 0.0 && !hovered.contains(id) {
            *el += dt;
            if *el >= t.duration { remove.push(*id); }
        }
    }
    s.items.retain(|x| !remove.contains(&x.0));
    if !s.items.is_empty() { ctx.request_repaint_after(std::time::Duration::from_millis(100)); }
}
