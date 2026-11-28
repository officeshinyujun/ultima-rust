//! Kbd · Spinner · Skeleton · Progress (Figma: Kbd · STATUS)
use egui::{epaint::Vertex, pos2, vec2, Color32, Context, CornerRadius, Id, Mesh, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::text::galley;
use crate::theme::{col, colors, radius};
use crate::util::paint_spinner;

/// Kbd 배경 (Figma: Kbd · Background = Surface | None). 앱 전체 기본값은 [`set_kbd_background`]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum KbdBackground {
    /// bg/surface-2 (기본)
    #[default]
    Surface,
    /// 배경 없이 테두리 · 글자만
    None,
    /// 직접 고른 색 — 테마 색이면 `col(colors(ctx).bg_surface_3)`처럼
    Color(Color32),
}

const KBD_BG: &str = "ultima.kbd.background";

/// 앱 전체 Kbd 배경 기본값 (웹의 CSS 변수 `--ult-kbd-bg`와 같음) — Kbd · SearchInput 단축키 · 명령 메뉴에 쓰인다
pub fn set_kbd_background(ctx: &Context, bg: KbdBackground) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(KBD_BG), bg));
}

/// Kbd 채움 색. `bg`가 없으면 앱 기본값 ([`set_kbd_background`], 기본 surface-2)
pub(crate) fn kbd_fill(ctx: &Context, bg: Option<KbdBackground>) -> Color32 {
    let bg = bg.unwrap_or_else(|| ctx.data(|d| d.get_temp::<KbdBackground>(Id::unique(KBD_BG))).unwrap_or_default());
    match bg {
        KbdBackground::Surface => col(colors(ctx).bg_surface_2),
        KbdBackground::None => Color32::TRANSPARENT,
        KbdBackground::Color(c) => c,
    }
}

/// 키보드 단축키 (Figma: Kbd) — 높이 20, radius/xs, C2
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Kbd {
    keys: String,
    background: Option<KbdBackground>,
}

impl Kbd {
    pub fn new(keys: impl Into<String>) -> Self { Self { keys: keys.into(), background: None } }
    /// 배경 (기본: 앱 기본값 = surface-2)
    pub fn background(mut self, bg: KbdBackground) -> Self { self.background = Some(bg); self }
}

impl Widget for Kbd {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let fg = col(c.text_secondary);
        // ⌘ ⇧ ⌥ ⌃ ↵ 화살표는 글꼴에 없어서 lucide 아이콘으로 (util::key_job)
        let job = crate::util::key_job(&self.keys, crate::theme::font(ty::C2), fg);
        let g = ui.painter().fonts_mut(|f| f.layout_job(job));
        let (rect, resp) = ui.allocate_exact_size(vec2((g.size().x + 12.0).max(20.0), 20.0), Sense::hover());
        ui.painter().rect(rect, radius(fd::RADIUS_XS), kbd_fill(ui.ctx(), self.background), Stroke::new(1.0, col(c.border_default)), StrokeKind::Inside);
        ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
        resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, &self.keys));
        resp
    }
}

/// 스피너 크기 — sm 16 · md 20 · lg 24
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SpinnerSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// 로딩 (Figma: Spinner) — 트랙 border/default + 호 icon/primary, 0.8초 회전
#[must_use = "ui.add(…)로 그려야 해요"]
#[derive(Default)]
pub struct Spinner {
    size: SpinnerSize,
}

impl Spinner {
    pub fn new() -> Self { Self::default() }
    pub fn size(mut self, s: SpinnerSize) -> Self { self.size = s; self }
}

impl Widget for Spinner {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let s = match self.size { SpinnerSize::Sm => 16.0, SpinnerSize::Md => 20.0, SpinnerSize::Lg => 24.0 };
        let (rect, resp) = ui.allocate_exact_size(vec2(s, s), Sense::hover());
        let name = crate::strings(&resp.ctx).loading.clone();
        resp.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, &name));
        let k = s / 24.0;
        let t = ui.input(|i| i.time);
        paint_spinner(ui.painter(), rect.center(), 10.0 * k, 2.5 * k, col(c.border_default), col(c.icon_primary), t);
        ui.ctx().request_repaint();
        resp
    }
}

/// 자리 표시 모양
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum SkeletonShape {
    /// 한 줄 (높이 12, radius/xs)
    #[default]
    Text,
    /// 원 (기본 32)
    Circle,
    /// 사각 (기본 높이 96, radius/md)
    Rect,
}

/// 내용이 오기 전 자리 (Figma: Skeleton) — surface-3 + 은은한 shimmer 1.4초
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Skeleton {
    shape: SkeletonShape,
    width: Option<f32>,
    height: Option<f32>,
}

impl Skeleton {
    pub fn text() -> Self { Self { shape: SkeletonShape::Text, width: None, height: None } }
    pub fn circle(d: f32) -> Self { Self { shape: SkeletonShape::Circle, width: Some(d), height: Some(d) } }
    pub fn rect() -> Self { Self { shape: SkeletonShape::Rect, width: None, height: None } }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn height(mut self, h: f32) -> Self { self.height = Some(h); self }
}

impl Widget for Skeleton {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let (dw, dh, r) = match self.shape {
            SkeletonShape::Text => (ui.available_width(), 12.0, radius(fd::RADIUS_XS)),
            SkeletonShape::Circle => (32.0, 32.0, CornerRadius::same(255)),
            SkeletonShape::Rect => (ui.available_width(), 96.0, radius(fd::RADIUS_MD)),
        };
        let size = vec2(self.width.unwrap_or(dw), self.height.unwrap_or(dh));
        let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
        let name = crate::strings(&resp.ctx).loading.clone();
        resp.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, &name));
        let r = if self.shape == SkeletonShape::Circle { CornerRadius::same((size.x / 2.0) as u8) } else { r };
        let base = col(c.bg_surface_3);
        let p = ui.painter();
        let reduce = ui.style().animation_time == 0.0;
        if reduce {
            p.rect_filled(rect, r, base);
        } else {
            // 밝은 띠가 오른쪽 → 왼쪽으로 지나간다 (CSS: 200% 그라디언트, 1.4s).
            // 둥근 모양을 따라가도록 x마다 위 · 아래 경계를 계산한 세로 띠 메시로 칠한다.
            let t = (ui.input(|i| i.time) % 1.4) / 1.4;
            let band = rect.width().max(80.0) * 0.2;
            let cx = rect.right() + band - (rect.width() + band * 2.0) * t as f32;
            let hi = col(c.state_pressed);
            let rad = (r.nw as f32).min(rect.height() / 2.0).min(rect.width() / 2.0);
            let color_at = |x: f32| {
                let k = (1.0 - ((x - cx).abs() / band)).clamp(0.0, 1.0);
                lerp(base, hi, k)
            };
            let inset = |x: f32| {
                let d = if x < rect.left() + rad { rect.left() + rad - x } else if x > rect.right() - rad { x - (rect.right() - rad) } else { 0.0 };
                if d <= 0.0 { 0.0 } else { rad - (rad * rad - d * d).max(0.0).sqrt() }
            };
            let n = ((rect.width() / 2.0).ceil() as usize).max(2);
            let mut mesh = Mesh::default();
            for i in 0..=n {
                let x = rect.left() + rect.width() * i as f32 / n as f32;
                let dy = inset(x);
                let colr = color_at(x);
                mesh.vertices.push(Vertex { pos: pos2(x, rect.top() + dy), uv: egui::epaint::WHITE_UV, color: colr });
                mesh.vertices.push(Vertex { pos: pos2(x, rect.bottom() - dy), uv: egui::epaint::WHITE_UV, color: colr });
                if i > 0 {
                    let b = (i as u32 - 1) * 2;
                    mesh.add_triangle(b, b + 1, b + 2);
                    mesh.add_triangle(b + 1, b + 2, b + 3);
                }
            }
            p.add(egui::Shape::mesh(mesh));
            ui.ctx().request_repaint();
        }
        resp
    }
}

fn lerp(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    egui::Color32::from_rgba_premultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}

/// 여러 줄 자리 (사이 8, 마지막 줄 60%)
pub fn skeleton_lines(ui: &mut Ui, lines: usize) -> Response {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        let w = ui.available_width();
        for i in 0..lines {
            let width = if i + 1 == lines && lines > 1 { w * 0.6 } else { w };
            ui.add(Skeleton::text().width(width));
        }
    })
    .response
}

/// 진행 막대 색
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ProgressTone {
    #[default]
    Neutral,
    Success,
    Danger,
}

/// 진행률 (Figma: Progress) — 높이 4, radius/full. 값 없으면(None) 흐르는 막대
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Progress {
    value: Option<f32>,
    tone: ProgressTone,
    show_value: bool,
    width: Option<f32>,
}

impl Progress {
    /// 0.0–1.0
    pub fn new(value: f32) -> Self { Self { value: Some(value.clamp(0.0, 1.0)), tone: ProgressTone::Neutral, show_value: false, width: None } }
    /// 끝을 모를 때
    pub fn indeterminate() -> Self { Self { value: None, tone: ProgressTone::Neutral, show_value: false, width: None } }
    pub fn tone(mut self, t: ProgressTone) -> Self { self.tone = t; self }
    /// 오른쪽에 % (C1 text/secondary)
    pub fn show_value(mut self, on: bool) -> Self { self.show_value = on; self }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
}

impl Widget for Progress {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let w = self.width.unwrap_or_else(|| ui.available_width());
        let label = self.value.filter(|_| self.show_value).map(|v| galley(ui, format!("{}%", (v * 100.0).round() as i32), ty::C1));
        let h = if label.is_some() { ty::C1.line_height } else { 4.0 };
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, self.value.map(|v| format!("{}%", (v * 100.0).round())).unwrap_or_default()));
        let track_w = w - label.as_ref().map_or(0.0, |g| g.size().x + 8.0);
        let track = Rect::from_min_size(pos2(rect.left(), rect.center().y - 2.0), vec2(track_w, 4.0));
        let rr = CornerRadius::same(2);
        let p = ui.painter();
        p.rect_filled(track, rr, col(c.bg_surface_3));
        let bar_c = col(match self.tone {
            ProgressTone::Neutral => c.text_primary,
            ProgressTone::Success => c.feedback_success,
            ProgressTone::Danger => c.feedback_danger,
        });
        match self.value {
            Some(v) => {
                let bar = Rect::from_min_size(track.min, vec2(track.width() * v, 4.0));
                p.rect_filled(bar, rr, bar_c);
            }
            None => {
                let t = (ui.input(|i| i.time) % 1.2 / 1.2) as f32;
                let bw = track.width() * 0.4;
                let x = track.left() - bw + (track.width() + bw) * t;
                let bar = Rect::from_min_size(pos2(x, track.top()), vec2(bw, 4.0)).intersect(track);
                p.with_clip_rect(track).rect_filled(bar, rr, bar_c);
                ui.ctx().request_repaint();
            }
        }
        if let Some(g) = label {
            p.galley(pos2(track.right() + 8.0, rect.center().y - g.size().y / 2.0), g, col(c.text_secondary));
        }
        resp
    }
}
