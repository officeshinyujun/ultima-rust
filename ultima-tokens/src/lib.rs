//! Ultima 디자인 토큰 — Figma(mypj_v2 · Ultima)에서 생성.
//!
//! - [`palette`] lefa-colors 원색, [`spacing`], [`foundation`] (radius · border · size · layout · state · motion),
//!   [`typography`], [`shadow`]
//! - [`DARK`] · [`LIGHT`] semantic 색 (컴포넌트는 이 이름만 쓴다) — [`Theme::colors`]
//! - [`TOKENS_CSS`] 웹에서 그대로 쓰는 CSS 변수 시트 (`--color-bg-canvas` 등)
//!
//! 값은 `generated.rs`에 있고 `npm run tokens`가 다시 만든다.

mod generated;
pub use generated::*;

/// 8비트 RGBA 색
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    /// `0xRRGGBB`
    pub const fn rgb_u32(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | self.b as u32
    }
    /// 0.0–1.0 실수 (egui · iced · wgpu 등)
    pub fn to_f32(self) -> [f32; 4] {
        [self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0, self.a as f32 / 255.0]
    }
    /// `#rrggbb` 또는 `#rrggbbaa`
    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
}

impl std::fmt::Display for Rgba {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_hex())
    }
}

/// 텍스트 스타일 (px · 굵기)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub size: f32,
    /// 0이면 normal
    pub line_height: f32,
    pub weight: u16,
    pub uppercase: bool,
}

/// 그림자 한 겹 (px)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLayer {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba,
}

/// 그림자 여러 겹을 CSS `box-shadow` 값으로
pub fn shadow_css(layers: &[ShadowLayer]) -> String {
    layers
        .iter()
        .map(|l| format!("{}px {}px {}px {}px {}", l.x, l.y, l.blur, l.spread, l.color))
        .collect::<Vec<_>>()
        .join(", ")
}

/// 테마
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    pub const fn colors(self) -> &'static Semantic {
        match self {
            Theme::Dark => &DARK,
            Theme::Light => &LIGHT,
        }
    }
    /// `data-theme` 속성 값
    pub const fn as_str(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semantic_matches_css() {
        assert_eq!(DARK.bg_canvas.to_hex(), "#0a0a0a");
        assert_eq!(LIGHT.bg_canvas.to_hex(), "#ffffff");
        assert!(TOKENS_CSS.contains("--color-bg-canvas"));
        assert_eq!(foundation::SIZE_CONTROL_MD, 32.0);
        assert!(shadow_css(shadow::S400).starts_with("0px 4px 10px -2px"));
    }
}
