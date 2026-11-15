//! Text (Figma: Text Font/*) — 글자 스타일 토큰 + 톤 색
use std::sync::Arc;

use egui::{Color32, Galley, Response, RichText, Ui, Widget};
use ultima_tokens::{typography as ty, Semantic, TypeStyle};

use crate::theme::{col, colors, font};

/// 글자 색 (Figma: text/* · brand/fg · feedback/*)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Brand,
    Danger,
    Success,
    Warning,
    Info,
}

impl Tone {
    pub fn color(self, c: &Semantic) -> Color32 {
        col(match self {
            Tone::Primary => c.text_primary,
            Tone::Secondary => c.text_secondary,
            Tone::Tertiary => c.text_tertiary,
            Tone::Brand => c.brand_fg,
            Tone::Danger => c.feedback_danger,
            Tone::Success => c.feedback_success,
            Tone::Warning => c.feedback_warning,
            Tone::Info => c.feedback_info,
        })
    }
}

/// 글자 한 덩어리 (Figma: Text Font). `ui.add(Text::s2("제목"))`, `ui.add(Text::b3("본문").tone(Tone::Secondary))`
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct Text {
    text: String,
    style: TypeStyle,
    tone: Tone,
    truncate: bool,
    wrap: bool,
}

macro_rules! variants {
    ($($name:ident => $t:expr),* $(,)?) => {
        $(
            #[doc = concat!("Text Font/", stringify!($name))]
            pub fn $name(text: impl Into<String>) -> Self { Self::new(text, $t) }
        )*
    };
}

impl Text {
    pub fn new(text: impl Into<String>, style: TypeStyle) -> Self {
        Self { text: text.into(), style, tone: Tone::Primary, truncate: false, wrap: true }
    }
    variants! {
        h1 => ty::H1, h2 => ty::H2, h3 => ty::H3, h4 => ty::H4, h5 => ty::H5,
        s1 => ty::S1, s2 => ty::S2,
        b1 => ty::B1, b2 => ty::B2, b3 => ty::B3, b4 => ty::B4,
        c1 => ty::C1, c2 => ty::C2, c3 => ty::C3,
        label => ty::LABEL,
    }
    pub fn tone(mut self, tone: Tone) -> Self { self.tone = tone; self }
    pub fn secondary(self) -> Self { self.tone(Tone::Secondary) }
    pub fn tertiary(self) -> Self { self.tone(Tone::Tertiary) }
    /// 한 줄로 자르고 … 표시
    pub fn truncate(mut self) -> Self { self.truncate = true; self.wrap = false; self }
    /// 줄바꿈 하지 않기
    pub fn no_wrap(mut self) -> Self { self.wrap = false; self }

    /// 색까지 정해진 RichText (다른 egui 위젯에 넘길 때)
    pub fn rich(&self, c: &Semantic) -> RichText {
        let s = if self.style.uppercase { self.text.to_uppercase() } else { self.text.clone() };
        RichText::new(s).font(font(self.style)).color(self.tone.color(c)).line_height(line_height(self.style))
    }
}

/// 줄 높이 (토큰, 0이면 egui 기본)
pub fn line_height(t: TypeStyle) -> Option<f32> {
    (t.line_height > 0.0).then_some(t.line_height)
}

impl Widget for Text {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let mut l = egui::Label::new(self.rich(c));
        if self.truncate { l = l.truncate(); } else if !self.wrap { l = l.extend(); }
        ui.add(l)
    }
}

/// 한 줄 글자 모양 (폭 계산 · 직접 그리기용). 색은 painter.galley에서 정한다
pub(crate) fn galley(ui: &Ui, text: impl Into<String>, style: TypeStyle) -> Arc<Galley> {
    let s: String = text.into();
    let s = if style.uppercase { s.to_uppercase() } else { s };
    ui.painter().layout_no_wrap(s, font(style), Color32::PLACEHOLDER)
}

/// 너비 안에서 줄바꿈되는 글자 모양
pub(crate) fn galley_wrapped(ui: &Ui, text: impl Into<String>, style: TypeStyle, width: f32) -> Arc<Galley> {
    let mut job = egui::text::LayoutJob::simple(text.into(), font(style), Color32::PLACEHOLDER, width);
    if let Some(lh) = line_height(style) {
        for s in &mut job.sections { s.format.line_height = Some(lh); }
    }
    ui.painter().fonts_mut(|f| f.layout_job(job))
}
