// 자동 생성 — `npm run tokens` (scripts/build-tokens.mjs). 직접 고치지 마세요.
// source: Figma mypj_v2 · Ultima, exported 2026-11-28T14:01:20.107Z
#![allow(clippy::excessive_precision)]
use crate::Rgba;

/// lefa-colors 팔레트 (black · white · brand · red · green · amber · blue · alpha · shadow)
pub mod palette {
    use crate::Rgba;
    pub const BLACK_100: Rgba = Rgba::new(10, 10, 10, 255);
    pub const BLACK_90: Rgba = Rgba::new(15, 15, 15, 255);
    pub const BLACK_80: Rgba = Rgba::new(21, 21, 21, 255);
    pub const BLACK_70: Rgba = Rgba::new(31, 31, 31, 255);
    pub const BLACK_60: Rgba = Rgba::new(42, 42, 42, 255);
    pub const BLACK_50: Rgba = Rgba::new(56, 56, 56, 255);
    pub const BLACK_40: Rgba = Rgba::new(71, 71, 71, 255);
    pub const BLACK_30: Rgba = Rgba::new(89, 89, 89, 255);
    pub const BLACK_20: Rgba = Rgba::new(110, 110, 110, 255);
    pub const BLACK_10: Rgba = Rgba::new(132, 132, 132, 255);
    pub const WHITE_100: Rgba = Rgba::new(237, 237, 237, 255);
    pub const WHITE_90: Rgba = Rgba::new(232, 232, 232, 255);
    pub const WHITE_80: Rgba = Rgba::new(225, 225, 225, 255);
    pub const WHITE_70: Rgba = Rgba::new(216, 216, 216, 255);
    pub const WHITE_60: Rgba = Rgba::new(204, 204, 204, 255);
    pub const WHITE_50: Rgba = Rgba::new(190, 190, 190, 255);
    pub const WHITE_40: Rgba = Rgba::new(173, 173, 173, 255);
    pub const WHITE_30: Rgba = Rgba::new(154, 154, 154, 255);
    pub const WHITE_20: Rgba = Rgba::new(133, 133, 133, 255);
    pub const WHITE_10: Rgba = Rgba::new(109, 109, 109, 255);
    pub const BRAND_900: Rgba = Rgba::new(88, 27, 0, 255);
    pub const BRAND_800: Rgba = Rgba::new(127, 45, 0, 255);
    pub const BRAND_700: Rgba = Rgba::new(164, 61, 0, 255);
    pub const BRAND_600: Rgba = Rgba::new(182, 72, 5, 255);
    pub const BRAND_500: Rgba = Rgba::new(202, 95, 40, 255);
    pub const BRAND_400: Rgba = Rgba::new(217, 129, 91, 255);
    pub const BRAND_300: Rgba = Rgba::new(229, 171, 147, 255);
    pub const BRAND_200: Rgba = Rgba::new(239, 206, 192, 255);
    pub const BRAND_100: Rgba = Rgba::new(246, 232, 226, 255);
    pub const BRAND_50: Rgba = Rgba::new(250, 243, 240, 255);
    pub const GREEN_900: Rgba = Rgba::new(25, 59, 41, 255);
    pub const GREEN_800: Rgba = Rgba::new(38, 81, 55, 255);
    pub const GREEN_700: Rgba = Rgba::new(50, 107, 69, 255);
    pub const GREEN_600: Rgba = Rgba::new(64, 132, 86, 255);
    pub const GREEN_500: Rgba = Rgba::new(82, 157, 107, 255);
    pub const GREEN_400: Rgba = Rgba::new(119, 184, 139, 255);
    pub const GREEN_300: Rgba = Rgba::new(160, 207, 173, 255);
    pub const GREEN_200: Rgba = Rgba::new(196, 224, 203, 255);
    pub const GREEN_100: Rgba = Rgba::new(224, 239, 227, 255);
    pub const GREEN_50: Rgba = Rgba::new(240, 247, 241, 255);
    pub const AMBER_900: Rgba = Rgba::new(71, 49, 20, 255);
    pub const AMBER_800: Rgba = Rgba::new(104, 70, 24, 255);
    pub const AMBER_700: Rgba = Rgba::new(144, 96, 30, 255);
    pub const AMBER_600: Rgba = Rgba::new(185, 125, 34, 255);
    pub const AMBER_500: Rgba = Rgba::new(217, 154, 49, 255);
    pub const AMBER_400: Rgba = Rgba::new(233, 180, 86, 255);
    pub const AMBER_300: Rgba = Rgba::new(242, 202, 127, 255);
    pub const AMBER_200: Rgba = Rgba::new(248, 222, 170, 255);
    pub const AMBER_100: Rgba = Rgba::new(252, 239, 212, 255);
    pub const AMBER_50: Rgba = Rgba::new(255, 248, 235, 255);
    pub const RED_900: Rgba = Rgba::new(76, 28, 27, 255);
    pub const RED_800: Rgba = Rgba::new(113, 39, 35, 255);
    pub const RED_700: Rgba = Rgba::new(151, 49, 45, 255);
    pub const RED_600: Rgba = Rgba::new(188, 64, 57, 255);
    pub const RED_500: Rgba = Rgba::new(217, 87, 77, 255);
    pub const RED_400: Rgba = Rgba::new(231, 125, 112, 255);
    pub const RED_300: Rgba = Rgba::new(242, 163, 151, 255);
    pub const RED_200: Rgba = Rgba::new(249, 199, 190, 255);
    pub const RED_100: Rgba = Rgba::new(253, 227, 222, 255);
    pub const RED_50: Rgba = Rgba::new(255, 242, 240, 255);
    pub const BLUE_900: Rgba = Rgba::new(26, 44, 72, 255);
    pub const BLUE_800: Rgba = Rgba::new(36, 63, 103, 255);
    pub const BLUE_700: Rgba = Rgba::new(46, 86, 143, 255);
    pub const BLUE_600: Rgba = Rgba::new(56, 109, 182, 255);
    pub const BLUE_500: Rgba = Rgba::new(81, 137, 220, 255);
    pub const BLUE_400: Rgba = Rgba::new(121, 169, 237, 255);
    pub const BLUE_300: Rgba = Rgba::new(163, 198, 245, 255);
    pub const BLUE_200: Rgba = Rgba::new(200, 223, 250, 255);
    pub const BLUE_100: Rgba = Rgba::new(228, 239, 252, 255);
    pub const BLUE_50: Rgba = Rgba::new(241, 246, 253, 255);
    pub const SHADOW_DEFAULT: Rgba = Rgba::new(10, 10, 10, 26);
    pub const ALPHA_BRAND_10: Rgba = Rgba::new(202, 95, 40, 26);
    pub const ALPHA_BRAND_20: Rgba = Rgba::new(202, 95, 40, 51);
    pub const SHADOW_AMBIENT: Rgba = Rgba::new(10, 10, 10, 13);
    pub const BLACK_75: Rgba = Rgba::new(26, 26, 26, 255);
    pub const BLACK_65: Rgba = Rgba::new(36, 36, 36, 255);
    pub const BLACK_55: Rgba = Rgba::new(48, 48, 48, 255);
    pub const WHITE_95: Rgba = Rgba::new(244, 244, 244, 255);
    pub const STONE_50: Rgba = Rgba::new(246, 245, 243, 255);
    pub const STONE_100: Rgba = Rgba::new(239, 237, 233, 255);
    pub const STONE_150: Rgba = Rgba::new(234, 231, 227, 255);
    pub const STONE_200: Rgba = Rgba::new(227, 224, 219, 255);
    pub const STONE_300: Rgba = Rgba::new(218, 214, 208, 255);
    pub const STONE_400: Rgba = Rgba::new(206, 201, 194, 255);
    pub const STONE_500: Rgba = Rgba::new(192, 187, 179, 255);
    pub const STONE_600: Rgba = Rgba::new(135, 129, 122, 255);
    pub const STONE_700: Rgba = Rgba::new(111, 106, 99, 255);
    pub const STONE_800: Rgba = Rgba::new(91, 86, 80, 255);
    pub const STONE_900: Rgba = Rgba::new(53, 50, 46, 255);
    pub const STONE_925: Rgba = Rgba::new(42, 39, 36, 255);
    pub const STONE_950: Rgba = Rgba::new(26, 24, 22, 255);
}

/// spacing 토큰 (px)
pub mod spacing {
    pub const S_4: f32 = 4.0;
    pub const S_6: f32 = 6.0;
    pub const S_8: f32 = 8.0;
    pub const S_10: f32 = 10.0;
    pub const S_12: f32 = 12.0;
    pub const S_14: f32 = 14.0;
    pub const S_16: f32 = 16.0;
    pub const S_20: f32 = 20.0;
    pub const S_24: f32 = 24.0;
    pub const S_32: f32 = 32.0;
}

/// ultima-foundation: radius · border · size · layout (px), state/opacity (0–1), motion (ms)
pub mod foundation {
    pub const RADIUS_NONE: f32 = 0.0;
    pub const RADIUS_XS: f32 = 4.0;
    pub const RADIUS_SM: f32 = 6.0;
    pub const RADIUS_MD: f32 = 8.0;
    pub const RADIUS_LG: f32 = 12.0;
    pub const RADIUS_XL: f32 = 16.0;
    pub const RADIUS_2XL: f32 = 24.0;
    pub const RADIUS_FULL: f32 = 9999.0;
    pub const BORDER_WIDTH_DEFAULT: f32 = 1.0;
    pub const BORDER_WIDTH_STRONG: f32 = 2.0;
    pub const SIZE_CONTROL_XS: f32 = 24.0;
    pub const SIZE_CONTROL_SM: f32 = 28.0;
    pub const SIZE_CONTROL_MD: f32 = 32.0;
    pub const SIZE_CONTROL_LG: f32 = 40.0;
    pub const SIZE_CONTROL_XL: f32 = 48.0;
    pub const SIZE_ICON_SM: f32 = 16.0;
    pub const SIZE_ICON_MD: f32 = 20.0;
    pub const SIZE_ICON_LG: f32 = 24.0;
    pub const LAYOUT_RAIL: f32 = 56.0;
    pub const LAYOUT_SIDEBAR: f32 = 264.0;
    pub const LAYOUT_HEADER: f32 = 48.0;
    pub const LAYOUT_CONTENT_MAX: f32 = 1200.0;
    pub const LAYOUT_GUTTER: f32 = 24.0;
    pub const LAYOUT_MARGIN_MOBILE: f32 = 16.0;
    pub const LAYOUT_MARGIN_TABLET: f32 = 24.0;
    pub const LAYOUT_MARGIN_DESKTOP: f32 = 32.0;
    pub const LAYOUT_BREAKPOINT_SM: f32 = 640.0;
    pub const LAYOUT_BREAKPOINT_MD: f32 = 768.0;
    pub const LAYOUT_BREAKPOINT_LG: f32 = 1024.0;
    pub const LAYOUT_BREAKPOINT_XL: f32 = 1280.0;
    pub const STATE_OPACITY_DISABLED: f32 = 0.4;
    pub const STATE_OPACITY_OVERLAY: f32 = 0.6;
    pub const STATE_FOCUS_OFFSET: f32 = 2.0;
    pub const MOTION_DURATION_FAST_MS: u32 = 120;
    pub const MOTION_DURATION_BASE_MS: u32 = 200;
    pub const MOTION_DURATION_SLOW_MS: u32 = 320;
}

/// 텍스트 스타일 (Text Font · Button Font)
pub mod typography {
    use crate::TypeStyle;
    pub const FONT_FAMILY: &str = "Wanted Sans Variable, Wanted Sans, Pretendard, system-ui, sans-serif";
    /// Text Font/H1
    pub const H1: TypeStyle = TypeStyle { size: 48.0, line_height: 58.0, weight: 600, uppercase: false };
    /// Text Font/H2
    pub const H2: TypeStyle = TypeStyle { size: 40.0, line_height: 48.0, weight: 600, uppercase: false };
    /// Text Font/H3
    pub const H3: TypeStyle = TypeStyle { size: 32.0, line_height: 38.0, weight: 600, uppercase: false };
    /// Text Font/H4
    pub const H4: TypeStyle = TypeStyle { size: 28.0, line_height: 34.0, weight: 600, uppercase: false };
    /// Text Font/H5
    pub const H5: TypeStyle = TypeStyle { size: 24.0, line_height: 28.0, weight: 600, uppercase: false };
    /// Text Font/S1. Subtitle
    pub const S1: TypeStyle = TypeStyle { size: 18.0, line_height: 28.0, weight: 600, uppercase: false };
    /// Text Font/S2. Subtitle
    pub const S2: TypeStyle = TypeStyle { size: 16.0, line_height: 24.0, weight: 600, uppercase: false };
    /// Text Font/B1. Body
    pub const B1: TypeStyle = TypeStyle { size: 16.0, line_height: 24.0, weight: 400, uppercase: false };
    /// Text Font/B2. Body
    pub const B2: TypeStyle = TypeStyle { size: 16.0, line_height: 24.0, weight: 500, uppercase: false };
    /// Text Font/B3. Body
    pub const B3: TypeStyle = TypeStyle { size: 14.0, line_height: 20.0, weight: 400, uppercase: false };
    /// Text Font/B4. Body
    pub const B4: TypeStyle = TypeStyle { size: 14.0, line_height: 20.0, weight: 500, uppercase: false };
    /// Text Font/C1. Caption
    pub const C1: TypeStyle = TypeStyle { size: 12.0, line_height: 16.0, weight: 400, uppercase: false };
    /// Text Font/C2. Caption
    pub const C2: TypeStyle = TypeStyle { size: 12.0, line_height: 16.0, weight: 500, uppercase: false };
    /// Text Font/C3. Caption
    pub const C3: TypeStyle = TypeStyle { size: 10.0, line_height: 14.0, weight: 500, uppercase: false };
    /// Text Font/LABEL
    pub const LABEL: TypeStyle = TypeStyle { size: 12.0, line_height: 16.0, weight: 500, uppercase: true };
    /// Button Font/SemiBold/Giant
    pub const BUTTON_SEMIBOLD_GIANT: TypeStyle = TypeStyle { size: 20.0, line_height: 28.0, weight: 600, uppercase: false };
    /// Button Font/SemiBold/Large
    pub const BUTTON_SEMIBOLD_LARGE: TypeStyle = TypeStyle { size: 18.0, line_height: 24.0, weight: 600, uppercase: false };
    /// Button Font/SemiBold/Medium
    pub const BUTTON_SEMIBOLD_MEDIUM: TypeStyle = TypeStyle { size: 14.0, line_height: 20.0, weight: 600, uppercase: false };
    /// Button Font/SemiBold/Small
    pub const BUTTON_SEMIBOLD_SMALL: TypeStyle = TypeStyle { size: 12.0, line_height: 16.0, weight: 600, uppercase: false };
    /// Button Font/SemiBold/Tiny
    pub const BUTTON_SEMIBOLD_TINY: TypeStyle = TypeStyle { size: 10.0, line_height: 14.0, weight: 600, uppercase: false };
    /// Button Font/Medium/Giant
    pub const BUTTON_MEDIUM_GIANT: TypeStyle = TypeStyle { size: 20.0, line_height: 28.0, weight: 500, uppercase: false };
    /// Button Font/Medium/Large
    pub const BUTTON_MEDIUM_LARGE: TypeStyle = TypeStyle { size: 18.0, line_height: 24.0, weight: 500, uppercase: false };
    /// Button Font/Medium/Medium
    pub const BUTTON_MEDIUM_MEDIUM: TypeStyle = TypeStyle { size: 14.0, line_height: 20.0, weight: 500, uppercase: false };
    /// Button Font/Medium/Small
    pub const BUTTON_MEDIUM_SMALL: TypeStyle = TypeStyle { size: 12.0, line_height: 16.0, weight: 500, uppercase: false };
    /// Button Font/Medium/Tiny
    pub const BUTTON_MEDIUM_TINY: TypeStyle = TypeStyle { size: 10.0, line_height: 14.0, weight: 500, uppercase: false };
    /// Button Font/Regular/Giant
    pub const BUTTON_REGULAR_GIANT: TypeStyle = TypeStyle { size: 20.0, line_height: 28.0, weight: 400, uppercase: false };
    /// Button Font/Regular/Large
    pub const BUTTON_REGULAR_LARGE: TypeStyle = TypeStyle { size: 18.0, line_height: 24.0, weight: 400, uppercase: false };
    /// Button Font/Regular/Medium
    pub const BUTTON_REGULAR_MEDIUM: TypeStyle = TypeStyle { size: 14.0, line_height: 20.0, weight: 400, uppercase: false };
    /// Button Font/Regular/Small
    pub const BUTTON_REGULAR_SMALL: TypeStyle = TypeStyle { size: 12.0, line_height: 16.0, weight: 400, uppercase: false };
    /// Button Font/Regular/Tiny
    pub const BUTTON_REGULAR_TINY: TypeStyle = TypeStyle { size: 10.0, line_height: 14.0, weight: 400, uppercase: false };
}

/// 그림자 Shadow/100~800 (여러 겹)
pub mod shadow {
    use crate::{Rgba, ShadowLayer};
    pub const S100: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 1.0, blur: 2.0, spread: 0.0, color: Rgba::new(10, 10, 10, 13) }];
    pub const S200: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 1.0, blur: 3.0, spread: 0.0, color: Rgba::new(10, 10, 10, 26) }, ShadowLayer { x: 0.0, y: 1.0, blur: 2.0, spread: -1.0, color: Rgba::new(10, 10, 10, 13) }];
    pub const S300: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 2.0, blur: 6.0, spread: -1.0, color: Rgba::new(10, 10, 10, 26) }, ShadowLayer { x: 0.0, y: 1.0, blur: 2.0, spread: -1.0, color: Rgba::new(10, 10, 10, 13) }];
    pub const S400: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 4.0, blur: 10.0, spread: -2.0, color: Rgba::new(10, 10, 10, 26) }, ShadowLayer { x: 0.0, y: 2.0, blur: 4.0, spread: -2.0, color: Rgba::new(10, 10, 10, 13) }];
    pub const S500: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 6.0, blur: 14.0, spread: -3.0, color: Rgba::new(10, 10, 10, 26) }, ShadowLayer { x: 0.0, y: 2.0, blur: 4.0, spread: -2.0, color: Rgba::new(10, 10, 10, 13) }];
    pub const S600: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 8.0, blur: 20.0, spread: -4.0, color: Rgba::new(10, 10, 10, 26) }, ShadowLayer { x: 0.0, y: 3.0, blur: 6.0, spread: -3.0, color: Rgba::new(10, 10, 10, 13) }];
    pub const S700: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 12.0, blur: 28.0, spread: -6.0, color: Rgba::new(10, 10, 10, 26) }, ShadowLayer { x: 0.0, y: 4.0, blur: 8.0, spread: -4.0, color: Rgba::new(10, 10, 10, 13) }];
    pub const S800: &[ShadowLayer] = &[ShadowLayer { x: 0.0, y: 16.0, blur: 36.0, spread: -8.0, color: Rgba::new(10, 10, 10, 26) }, ShadowLayer { x: 0.0, y: 6.0, blur: 12.0, spread: -6.0, color: Rgba::new(10, 10, 10, 13) }];
}

/// semantic 색 (Dark = ultima-semantic, Light = ultima-semantic-light). 컴포넌트는 이 이름만 쓴다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Semantic {
    /// color/bg/canvas
    pub bg_canvas: Rgba,
    /// color/bg/surface-1
    pub bg_surface_1: Rgba,
    /// color/bg/surface-2
    pub bg_surface_2: Rgba,
    /// color/bg/surface-3
    pub bg_surface_3: Rgba,
    /// color/bg/overlay
    pub bg_overlay: Rgba,
    /// color/border/subtle
    pub border_subtle: Rgba,
    /// color/border/default
    pub border_default: Rgba,
    /// color/border/strong
    pub border_strong: Rgba,
    /// color/border/focus
    pub border_focus: Rgba,
    /// color/text/primary
    pub text_primary: Rgba,
    /// color/text/secondary
    pub text_secondary: Rgba,
    /// color/text/tertiary
    pub text_tertiary: Rgba,
    /// color/icon/primary
    pub icon_primary: Rgba,
    /// color/icon/secondary
    pub icon_secondary: Rgba,
    /// color/state/hover
    pub state_hover: Rgba,
    /// color/state/selected
    pub state_selected: Rgba,
    /// color/state/pressed
    pub state_pressed: Rgba,
    /// color/bg/field
    pub bg_field: Rgba,
    /// color/text/on-action
    pub text_on_action: Rgba,
    /// color/action/primary
    pub action_primary: Rgba,
    /// color/action/primary-hover
    pub action_primary_hover: Rgba,
    /// color/action/primary-pressed
    pub action_primary_pressed: Rgba,
    /// color/action/danger
    pub action_danger: Rgba,
    /// color/action/danger-hover
    pub action_danger_hover: Rgba,
    /// color/action/danger-pressed
    pub action_danger_pressed: Rgba,
    /// color/control/knob
    pub control_knob: Rgba,
    /// color/control/track-off
    pub control_track_off: Rgba,
    /// color/brand/fg
    pub brand_fg: Rgba,
    /// color/brand/bg
    pub brand_bg: Rgba,
    /// color/feedback/danger
    pub feedback_danger: Rgba,
    /// color/feedback/danger-bg
    pub feedback_danger_bg: Rgba,
    /// color/feedback/success
    pub feedback_success: Rgba,
    /// color/feedback/success-bg
    pub feedback_success_bg: Rgba,
    /// color/feedback/warning
    pub feedback_warning: Rgba,
    /// color/feedback/warning-bg
    pub feedback_warning_bg: Rgba,
    /// color/feedback/info
    pub feedback_info: Rgba,
    /// color/feedback/info-bg
    pub feedback_info_bg: Rgba,
    /// color/text/on-danger
    pub text_on_danger: Rgba,
    /// color/brand/tint
    pub brand_tint: Rgba,
    /// color/bg/sidebar
    pub bg_sidebar: Rgba,
    /// color/state/hover-raised
    pub state_hover_raised: Rgba,
    /// color/border/hover
    pub border_hover: Rgba,
}
pub const DARK: Semantic = Semantic {
    bg_canvas: Rgba::new(10, 10, 10, 255),
    bg_surface_1: Rgba::new(21, 21, 21, 255),
    bg_surface_2: Rgba::new(26, 26, 26, 255),
    bg_surface_3: Rgba::new(31, 31, 31, 255),
    bg_overlay: Rgba::new(10, 10, 10, 255),
    border_subtle: Rgba::new(36, 36, 36, 255),
    border_default: Rgba::new(42, 42, 42, 255),
    border_strong: Rgba::new(110, 110, 110, 255),
    border_focus: Rgba::new(132, 132, 132, 255),
    text_primary: Rgba::new(237, 237, 237, 255),
    text_secondary: Rgba::new(173, 173, 173, 255),
    text_tertiary: Rgba::new(133, 133, 133, 255),
    icon_primary: Rgba::new(237, 237, 237, 255),
    icon_secondary: Rgba::new(173, 173, 173, 255),
    state_hover: Rgba::new(31, 31, 31, 255),
    state_selected: Rgba::new(36, 36, 36, 255),
    state_pressed: Rgba::new(42, 42, 42, 255),
    bg_field: Rgba::new(10, 10, 10, 255),
    text_on_action: Rgba::new(10, 10, 10, 255),
    action_primary: Rgba::new(237, 237, 237, 255),
    action_primary_hover: Rgba::new(225, 225, 225, 255),
    action_primary_pressed: Rgba::new(216, 216, 216, 255),
    action_danger: Rgba::new(188, 64, 57, 255),
    action_danger_hover: Rgba::new(151, 49, 45, 255),
    action_danger_pressed: Rgba::new(113, 39, 35, 255),
    control_knob: Rgba::new(237, 237, 237, 255),
    control_track_off: Rgba::new(110, 110, 110, 255),
    brand_fg: Rgba::new(217, 129, 91, 255),
    brand_bg: Rgba::new(202, 95, 40, 51),
    feedback_danger: Rgba::new(231, 125, 112, 255),
    feedback_danger_bg: Rgba::new(76, 28, 27, 255),
    feedback_success: Rgba::new(119, 184, 139, 255),
    feedback_success_bg: Rgba::new(25, 59, 41, 255),
    feedback_warning: Rgba::new(233, 180, 86, 255),
    feedback_warning_bg: Rgba::new(71, 49, 20, 255),
    feedback_info: Rgba::new(121, 169, 237, 255),
    feedback_info_bg: Rgba::new(26, 44, 72, 255),
    text_on_danger: Rgba::new(237, 237, 237, 255),
    brand_tint: Rgba::new(202, 95, 40, 26),
    bg_sidebar: Rgba::new(21, 21, 21, 255),
    state_hover_raised: Rgba::new(36, 36, 36, 255),
    border_hover: Rgba::new(71, 71, 71, 255),
};
pub const LIGHT: Semantic = Semantic {
    bg_canvas: Rgba::new(246, 245, 243, 255),
    bg_surface_1: Rgba::new(255, 255, 255, 255),
    bg_surface_2: Rgba::new(255, 255, 255, 255),
    bg_surface_3: Rgba::new(234, 231, 227, 255),
    bg_overlay: Rgba::new(10, 10, 10, 255),
    border_subtle: Rgba::new(227, 224, 219, 255),
    border_default: Rgba::new(218, 214, 208, 255),
    border_strong: Rgba::new(135, 129, 122, 255),
    border_focus: Rgba::new(111, 106, 99, 255),
    text_primary: Rgba::new(26, 24, 22, 255),
    text_secondary: Rgba::new(91, 86, 80, 255),
    text_tertiary: Rgba::new(111, 106, 99, 255),
    icon_primary: Rgba::new(26, 24, 22, 255),
    icon_secondary: Rgba::new(91, 86, 80, 255),
    state_hover: Rgba::new(227, 224, 219, 255),
    state_selected: Rgba::new(218, 214, 208, 255),
    state_pressed: Rgba::new(206, 201, 194, 255),
    bg_field: Rgba::new(255, 255, 255, 255),
    text_on_action: Rgba::new(255, 255, 255, 255),
    action_primary: Rgba::new(26, 24, 22, 255),
    action_primary_hover: Rgba::new(42, 39, 36, 255),
    action_primary_pressed: Rgba::new(53, 50, 46, 255),
    action_danger: Rgba::new(188, 64, 57, 255),
    action_danger_hover: Rgba::new(151, 49, 45, 255),
    action_danger_pressed: Rgba::new(113, 39, 35, 255),
    control_knob: Rgba::new(255, 255, 255, 255),
    control_track_off: Rgba::new(135, 129, 122, 255),
    brand_fg: Rgba::new(164, 61, 0, 255),
    brand_bg: Rgba::new(202, 95, 40, 51),
    feedback_danger: Rgba::new(151, 49, 45, 255),
    feedback_danger_bg: Rgba::new(253, 227, 222, 255),
    feedback_success: Rgba::new(50, 107, 69, 255),
    feedback_success_bg: Rgba::new(224, 239, 227, 255),
    feedback_warning: Rgba::new(104, 70, 24, 255),
    feedback_warning_bg: Rgba::new(252, 239, 212, 255),
    feedback_info: Rgba::new(46, 86, 143, 255),
    feedback_info_bg: Rgba::new(228, 239, 252, 255),
    text_on_danger: Rgba::new(255, 255, 255, 255),
    brand_tint: Rgba::new(202, 95, 40, 26),
    bg_sidebar: Rgba::new(239, 237, 233, 255),
    state_hover_raised: Rgba::new(227, 224, 219, 255),
    border_hover: Rgba::new(192, 187, 179, 255),
};

/// 웹(Dioxus 등)에서 그대로 쓰는 CSS 변수 시트
pub const TOKENS_CSS: &str = include_str!("tokens.css");
