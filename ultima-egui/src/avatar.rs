//! Avatar · Avatar Group (Figma: Avatar)
use egui::{vec2, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty, TypeStyle};

use crate::theme::{col, colors, family};

/// 크기 — xs 20 · sm 24 · md 32 · lg 40 · xl 48
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AvatarSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

impl AvatarSize {
    fn metrics(self) -> (f32, TypeStyle) {
        match self {
            AvatarSize::Xs => (20.0, ty::C3),
            AvatarSize::Sm => (24.0, ty::C2),
            AvatarSize::Md => (32.0, ty::B4),
            AvatarSize::Lg => (40.0, ty::S2),
            AvatarSize::Xl => (48.0, ty::S1),
        }
    }
}

/// 색 (Figma: Avatar · Tone)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AvatarTone {
    #[default]
    Neutral,
    Brand,
    Success,
    Info,
}

/// 사람 · 팀 (Figma: Avatar) — 원, 이니셜 굵기 500
#[derive(Clone)]
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Avatar {
    initials: String,
    size: AvatarSize,
    tone: AvatarTone,
    ring: bool,
}

impl Avatar {
    /// 이니셜(또는 이름 — 앞 두 글자를 쓴다)
    pub fn new(name: impl AsRef<str>) -> Self {
        Self { initials: initials(name.as_ref()), size: AvatarSize::Md, tone: AvatarTone::Neutral, ring: false }
    }
    pub fn size(mut self, s: AvatarSize) -> Self { self.size = s; self }
    pub fn tone(mut self, t: AvatarTone) -> Self { self.tone = t; self }
}

/// "신유준" → "신", "Kevin Lee" → "KL", "kevin@mail.com" → "K"
pub fn initials(name: &str) -> String {
    let name = name.trim();
    if name.chars().count() <= 2 && !name.contains(' ') {
        return name.to_uppercase(); // 이미 이니셜 (예: "신", "AB", "+3")
    }
    let words: Vec<&str> = name.split(|ch: char| ch.is_whitespace() || ch == '@' || ch == '.').filter(|w| !w.is_empty()).collect();
    let first = |w: &str| w.chars().next().map(|ch| ch.to_uppercase().collect::<String>()).unwrap_or_default();
    match words.as_slice() {
        [] => String::new(),
        [one, ..] if !one.is_ascii() => first(one),
        [a, b, ..] if name.contains(' ') => format!("{}{}", first(a), first(b)),
        [a, ..] => first(a),
    }
}

impl Widget for Avatar {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let (s, t) = self.size.metrics();
        let (rect, resp) = ui.allocate_exact_size(vec2(s, s), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, &self.initials));
        let (bg, fg) = match self.tone {
            AvatarTone::Neutral => (c.bg_surface_3, c.text_secondary),
            AvatarTone::Brand => (c.brand_bg, c.brand_fg),
            AvatarTone::Success => (c.feedback_success_bg, c.feedback_success),
            AvatarTone::Info => (c.feedback_info_bg, c.feedback_info),
        };
        let p = ui.painter();
        if self.ring {
            p.circle_stroke(rect.center(), s / 2.0 + fd::BORDER_WIDTH_STRONG / 2.0, Stroke::new(fd::BORDER_WIDTH_STRONG, col(c.bg_canvas)));
        }
        // 투명 배경(alpha 틴트)은 바탕이 비치므로 캔버스를 먼저 깐다
        p.circle_filled(rect.center(), s / 2.0, col(c.bg_canvas));
        p.circle_filled(rect.center(), s / 2.0, col(bg));
        let g = p.layout_no_wrap(self.initials.clone(), egui::FontId::new(t.size, family(500)), col(fg));
        p.galley(rect.center() - g.size() / 2.0, g, col(fg));
        resp
    }
}

/// 겹쳐 놓은 아바타 (Figma: Avatar Group) — 왼쪽으로 8씩 겹치고 바탕색 2px 테두리
pub fn avatar_group(ui: &mut Ui, avatars: impl IntoIterator<Item = Avatar>) -> Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = -8.0;
        for mut a in avatars {
            a.ring = true;
            ui.add(a);
        }
    })
    .response
}
