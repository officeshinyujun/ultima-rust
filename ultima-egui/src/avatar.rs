//! Avatar · Avatar Group (Figma: Avatar)
use egui::{pos2, vec2, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty, TypeStyle};

use crate::theme::{col, colors, family};

/// Wanted Sans 대문자 높이 (OS/2 sCapHeight 1448 / unitsPerEm 2048)
const CAP_HEIGHT: f32 = 1448.0 / 2048.0;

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
    /// 화면 읽기 이름 (웹 aria-label = name)
    label: String,
    size: AvatarSize,
    tone: AvatarTone,
    ring: bool,
}

impl Avatar {
    /// 이름 또는 이메일 — 이니셜은 [`initials`] 규칙으로 만든다
    pub fn new(name: impl AsRef<str>) -> Self {
        let name = name.as_ref();
        Self { initials: initials(name), label: name.to_owned(), size: AvatarSize::Md, tone: AvatarTone::Neutral, ring: false }
    }
    pub fn size(mut self, s: AvatarSize) -> Self { self.size = s; self }
    pub fn tone(mut self, t: AvatarTone) -> Self { self.tone = t; self }
}

/// 웹 `initialsOf`와 같은 규칙 — "신유준" → "신", "정민" → "정", "Kevin Lee" → "KL", "kevin.lee@mail.com" → "KL", "Kevin" → "K"
pub fn initials(name: &str) -> String {
    let base = name.split('@').next().unwrap_or_default().trim();
    let parts: Vec<&str> = base.split(|ch: char| ch.is_whitespace() || matches!(ch, '.' | '_' | '-')).filter(|w| !w.is_empty()).collect();
    let first = |w: &str| w.chars().next().map(|ch| ch.to_uppercase().collect::<String>()).unwrap_or_default();
    match parts.as_slice() {
        [] => "?".into(),
        // 한글 이름은 한 글자, 영문 두 단어 이상은 두 글자
        [a, ..] if a.starts_with(|ch: char| ('가'..='힣').contains(&ch)) => first(a),
        [a] => first(a),
        [a, b, ..] => format!("{}{}", first(a), first(b)),
    }
}

impl Widget for Avatar {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let (s, t) = self.size.metrics();
        let (rect, resp) = ui.allocate_exact_size(vec2(s, s), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, &self.label));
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
        // 대문자 높이(cap~기준선)를 원 가운데에 — 웹 `text-box: trim-both cap alphabetic`, Figma Leading trim · Cap height
        let baseline = g.rows.first().and_then(|r| r.glyphs.first().map(|gl| r.pos.y + gl.pos.y)).unwrap_or(g.size().y);
        let y = rect.center().y + t.size * CAP_HEIGHT / 2.0 - baseline;
        p.galley(pos2(rect.center().x - g.size().x / 2.0, y), g, col(fg));
        resp
    }
}

/// 겹쳐 놓은 아바타 (Figma: Avatar Group) — 왼쪽으로 8씩 겹치고 바탕색 2px 테두리, 3개를 넘으면 +N (웹 AvatarGroup max 기본값)
pub fn avatar_group(ui: &mut Ui, avatars: impl IntoIterator<Item = Avatar>) -> Response {
    avatar_group_max(ui, 3, avatars)
}

/// [`avatar_group`]에서 보여줄 최대 수를 정한다. 넘는 만큼 +N
pub fn avatar_group_max(ui: &mut Ui, max: usize, avatars: impl IntoIterator<Item = Avatar>) -> Response {
    let avatars: Vec<Avatar> = avatars.into_iter().collect();
    let rest = avatars.len().saturating_sub(max);
    let size = avatars.first().map_or(AvatarSize::Md, |a| a.size);
    let more_label = (crate::strings(ui.ctx()).avatar_more)(rest);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = -8.0;
        for mut a in avatars.into_iter().take(max) {
            a.ring = true;
            ui.add(a);
        }
        if rest > 0 {
            ui.add(Avatar { initials: format!("+{rest}"), label: more_label, size, tone: AvatarTone::Neutral, ring: true });
        }
    })
    .response
}

#[cfg(test)]
mod tests {
    use super::initials;

    #[test]
    fn initials_match_web() {
        assert_eq!(initials("신유준"), "신");
        assert_eq!(initials("정민"), "정");
        assert_eq!(initials("Kevin Lee"), "KL");
        assert_eq!(initials("Kevin"), "K");
        assert_eq!(initials("AB"), "A");
        assert_eq!(initials("mia@mail.com"), "M");
        assert_eq!(initials("kevin.lee@mail.com"), "KL");
        assert_eq!(initials("anton_weber"), "AW");
        assert_eq!(initials("  "), "?");
    }
}
