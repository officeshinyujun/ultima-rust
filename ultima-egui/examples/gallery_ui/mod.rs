//! 갤러리 화면 (예제 앱 · 스냅샷 테스트 공용). 부분: base(버튼) · a(기본 부품) · b(내비게이션 · 데이터 · 폼) · c(떠 있는 부품) · d(7단계) · e(8단계)
#![allow(dead_code)]
use ultima_egui::prelude::*;
use ultima_egui::{col, colors, font, tokens::typography as ty};

pub mod a;
pub mod b;
pub mod c;
pub mod d;
pub mod e;

pub fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    let c = colors(ui.ctx());
    ui.label(egui::RichText::new(title).font(font(ty::B4)).color(col(c.text_secondary)));
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
        add(ui);
    });
    ui.add_space(20.0);
}

pub fn gallery_base(ui: &mut egui::Ui) {
    section(ui, "Button", |ui| {
        ui.add(Button::new("새로 만들기"));
        ui.add(Button::new("업로드").secondary().leading_icon(icons::UPLOAD));
        ui.add(Button::new("배경 있음").secondary().background(col(colors(ui.ctx()).bg_surface_2)));
        ui.add(Button::new("보관").soft().leading_icon(icons::PLUS));
        ui.add(Button::new("brand-bg").soft().background(col(colors(ui.ctx()).brand_bg)));
        ui.add(Button::new("정렬").ghost().trailing_icon(icons::CHEVRON_DOWN));
        ui.add(Button::new("삭제").danger());
        ui.add(Button::new("작게").size(Size::Sm));
        ui.add(Button::new("크게").size(Size::Lg));
        ui.add(Button::new("저장 중").loading(true));
        ui.add(Button::new("비활성").enabled(false));
    });
    section(ui, "IconButton", |ui| {
        ui.add(IconButton::new(icons::PLUS, "새 폴더"));
        ui.add(IconButton::new(icons::SEARCH, "검색").secondary());
        ui.add(IconButton::new(icons::SEARCH, "검색").secondary().background(col(colors(ui.ctx()).bg_surface_2)));
        ui.add(IconButton::new(icons::FOLDER, "폴더").selected(true).size(Size::Lg));
    });
}

/// 전체 갤러리 (예제 앱)
pub fn gallery(ui: &mut egui::Ui) {
    gallery_base(ui);
    a::gallery(ui);
    b::gallery(ui);
    c::gallery(ui);
    d::gallery(ui);
    e::gallery(ui);
}
