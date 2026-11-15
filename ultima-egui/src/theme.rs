//! Ultima 테마: 폰트(Wanted Sans + lucide) · 글자 스타일 · 색 · 간격을 egui에 설치한다.
use std::sync::Arc;

use egui::{
    epaint::Shadow, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke, Style,
    TextStyle, Vec2,
};
use ultima_tokens::{foundation as fd, typography as ty, Rgba, Semantic, ShadowLayer, Theme, TypeStyle};

pub const FAMILY_MEDIUM: &str = "ultima-medium";
pub const FAMILY_SEMIBOLD: &str = "ultima-semibold";
pub const FAMILY_ICONS: &str = "lucide";

/// 토큰 색 → egui 색
pub fn col(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

/// 지금 테마의 semantic 색 (`ctx.theme()` 기준)
pub fn colors(ctx: &Context) -> &'static Semantic {
    theme(ctx).colors()
}

/// 지금 테마
pub fn theme(ctx: &Context) -> Theme {
    match ctx.theme() {
        egui::Theme::Dark => Theme::Dark,
        egui::Theme::Light => Theme::Light,
    }
}

/// 테마 바꾸기
pub fn set_theme(ctx: &Context, theme: Theme) {
    ctx.set_theme(match theme {
        Theme::Dark => egui::ThemePreference::Dark,
        Theme::Light => egui::ThemePreference::Light,
    });
}

/// 굵기 → 글꼴 묶음 (Regular = Proportional, Medium, SemiBold)
pub fn family(weight: u16) -> FontFamily {
    match weight {
        0..=450 => FontFamily::Proportional,
        451..=550 => FontFamily::Name(FAMILY_MEDIUM.into()),
        _ => FontFamily::Name(FAMILY_SEMIBOLD.into()),
    }
}

/// 텍스트 스타일 토큰 → FontId
pub fn font(t: TypeStyle) -> FontId {
    FontId::new(t.size, family(t.weight))
}

/// 아이콘 폰트 (lucide)
pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_ICONS.into()))
}

/// 반올림한 radius
pub fn radius(px: f32) -> CornerRadius {
    CornerRadius::same(px.round() as u8)
}

/// 여러 겹 그림자 중 가장 큰 층을 egui 그림자로 (창 · 팝업용)
pub fn shadow(layers: &[ShadowLayer]) -> Shadow {
    let l = layers.first().copied().unwrap_or(ShadowLayer { x: 0.0, y: 0.0, blur: 0.0, spread: 0.0, color: Rgba::new(0, 0, 0, 0) });
    Shadow {
        offset: [l.x as i8, l.y as i8],
        blur: l.blur as u8,
        spread: l.spread.max(0.0) as u8,
        color: col(l.color),
    }
}

/// 여러 겹 그림자를 그대로 그린다 (커스텀 위젯용). spread가 음수면 사각형을 줄여서 흉내 낸다.
pub fn paint_shadow(painter: &egui::Painter, rect: egui::Rect, r: CornerRadius, layers: &[ShadowLayer]) {
    for l in layers.iter().rev() {
        let rect = rect.translate(Vec2::new(l.x, l.y)).expand(l.spread.min(0.0));
        let s = Shadow { offset: [0, 0], blur: l.blur as u8, spread: l.spread.max(0.0) as u8, color: col(l.color) };
        painter.add(s.as_shape(rect, r));
    }
}

/// 폰트 정의: Wanted Sans 3굵기 + lucide 아이콘 (한글 포함)
pub fn font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(&mut fonts, "wanted-regular", include_bytes!("../assets/fonts/WantedSans-Regular.otf"));
    add(&mut fonts, "wanted-medium", include_bytes!("../assets/fonts/WantedSans-Medium.otf"));
    add(&mut fonts, "wanted-semibold", include_bytes!("../assets/fonts/WantedSans-SemiBold.otf"));
    add(&mut fonts, "lucide", include_bytes!("../assets/lucide.ttf"));

    let defaults = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let with = |first: &str| {
        let mut v = vec![first.to_owned(), "lucide".to_owned()];
        v.extend(defaults.iter().cloned());
        v
    };
    fonts.families.insert(FontFamily::Proportional, with("wanted-regular"));
    fonts.families.insert(FontFamily::Name(FAMILY_MEDIUM.into()), with("wanted-medium"));
    fonts.families.insert(FontFamily::Name(FAMILY_SEMIBOLD.into()), with("wanted-semibold"));
    fonts.families.insert(FontFamily::Name(FAMILY_ICONS.into()), vec!["lucide".to_owned()]);
    if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
        mono.push("wanted-regular".to_owned()); // 한글 대체
    }
    fonts
}

/// 테마 하나의 egui Style
pub fn style(theme: Theme) -> Style {
    let c = theme.colors();
    let mut s = Style::default();
    s.text_styles = [
        (TextStyle::Small, font(ty::C1)),
        (TextStyle::Body, font(ty::B3)),
        (TextStyle::Button, font(ty::BUTTON_MEDIUM_MEDIUM)),
        (TextStyle::Heading, font(ty::S1)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]
    .into();
    for (name, t) in [
        ("h3", ty::H3), ("h4", ty::H4), ("h5", ty::H5), ("s1", ty::S1), ("s2", ty::S2), ("b2", ty::B2), ("b3", ty::B3),
        ("b4", ty::B4), ("c1", ty::C1), ("c2", ty::C2), ("label", ty::LABEL),
    ] {
        s.text_styles.insert(TextStyle::Name(name.into()), font(t));
    }

    let sp = &mut s.spacing;
    sp.item_spacing = Vec2::new(8.0, 8.0);
    sp.button_padding = Vec2::new(12.0, 6.0);
    sp.interact_size = Vec2::new(32.0, fd::SIZE_CONTROL_SM);
    sp.window_margin = Margin::same(24);
    sp.menu_margin = Margin::same(4);
    sp.icon_width = 16.0;
    sp.icon_width_inner = 10.0;
    sp.icon_spacing = 8.0;
    sp.combo_height = 280.0;
    sp.slider_rail_height = 4.0;
    // 얇은 스크롤바 (Figma: Scroll Area): thumb 6 (hover 8), radius full, 트랙 투명, 스크롤 · hover 중에만 보임.
    // 색: 글자색(text/primary)을 투명도로 깔아 border/default(평소 0.25) · border/strong(hover 0.45)과 같은 밝기가 되게
    //     (egui 기본 위젯 배경색을 바꾸지 않으려고 foreground_color를 쓴다)
    sp.scroll = egui::style::ScrollStyle {
        floating: true,
        bar_width: 8.0,
        floating_width: 6.0,
        floating_allocated_width: 0.0,
        handle_min_length: 24.0,
        bar_inner_margin: 2.0,
        bar_outer_margin: 2.0,
        foreground_color: true,
        dormant_background_opacity: 0.0,
        active_background_opacity: 0.0,
        interact_background_opacity: 0.0,
        dormant_handle_opacity: 0.0,
        active_handle_opacity: 0.25,
        interact_handle_opacity: 0.45,
        ..egui::style::ScrollStyle::floating()
    };

    let v = &mut s.visuals;
    *v = if theme == Theme::Dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let r_md = radius(fd::RADIUS_MD);
    v.override_text_color = None;
    v.panel_fill = col(c.bg_canvas);
    v.window_fill = col(c.bg_surface_2);
    v.window_stroke = Stroke::new(fd::BORDER_WIDTH_DEFAULT, col(c.border_default));
    v.window_corner_radius = radius(fd::RADIUS_XL);
    v.menu_corner_radius = radius(fd::RADIUS_LG);
    v.window_shadow = shadow(ultima_tokens::shadow::S700);
    v.popup_shadow = shadow(ultima_tokens::shadow::S400);
    v.extreme_bg_color = col(c.bg_field);
    v.text_edit_bg_color = Some(col(c.bg_field));
    v.faint_bg_color = col(c.bg_surface_1);
    v.code_bg_color = col(c.bg_surface_2);
    v.hyperlink_color = col(c.brand_fg);
    v.warn_fg_color = col(c.feedback_warning);
    v.error_fg_color = col(c.feedback_danger);
    v.disabled_alpha = fd::STATE_OPACITY_DISABLED;
    v.selection.bg_fill = col(c.brand_bg);
    v.selection.stroke = Stroke::new(1.0, col(c.text_primary));
    v.text_cursor.stroke = Stroke::new(1.5, col(c.text_primary));
    v.slider_trailing_fill = true;

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = col(c.bg_surface_1);
    w.noninteractive.weak_bg_fill = col(c.bg_surface_1);
    w.noninteractive.bg_stroke = Stroke::new(1.0, col(c.border_subtle));
    w.noninteractive.fg_stroke = Stroke::new(1.0, col(c.text_secondary));
    w.noninteractive.corner_radius = r_md;
    for (st, bg, weak, stroke) in [
        (&mut w.inactive, c.bg_field, c.bg_surface_2, c.border_default),
        (&mut w.hovered, c.state_hover, c.bg_surface_3, c.border_strong),
        (&mut w.active, c.state_pressed, c.state_pressed, c.border_focus),
        (&mut w.open, c.bg_surface_2, c.bg_surface_3, c.border_focus),
    ] {
        st.bg_fill = col(bg);
        st.weak_bg_fill = col(weak);
        st.bg_stroke = Stroke::new(1.0, col(stroke));
        st.fg_stroke = Stroke::new(1.5, col(c.text_primary));
        st.corner_radius = r_md;
        st.expansion = 0.0;
    }
    w.inactive.fg_stroke = Stroke::new(1.5, col(c.text_primary));
    s
}

/// Ultima를 egui에 설치: 폰트 + 다크 · 라이트 스타일. 앱 시작 때 한 번.
pub fn install(ctx: &Context) {
    ctx.set_fonts(font_definitions());
    ctx.set_style_of(egui::Theme::Dark, style(Theme::Dark));
    ctx.set_style_of(egui::Theme::Light, style(Theme::Light));
}
