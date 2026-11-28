//! 8단계 스냅샷 · 동작 — Drag Value · id로 포커스 · 단축키 표시 · Fill 끄기 · Window · 하위 메뉴 · Color Picker · 영어 문구
#[path = "../examples/gallery_ui/mod.rs"]
mod gallery_ui;

use egui_kittest::{kittest::Queryable, Harness};
use ultima_egui::{Strings, Theme};

fn harness_with(theme: Theme, size: (f32, f32), english: bool, f: fn(&mut egui::Ui)) -> Harness<'static> {
    let mut first = true;
    Harness::builder().with_size(egui::vec2(size.0, size.1)).with_pixels_per_point(1.5).build_ui(move |ui| {
        if first {
            ultima_egui::install(ui.ctx());
            if english { ultima_egui::set_strings(ui.ctx(), Strings::english()); }
            first = false;
        }
        ultima_egui::set_theme(ui.ctx(), theme);
        egui::Frame::new().fill(ultima_egui::col(theme.colors().bg_canvas)).inner_margin(24).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            f(ui);
        });
    })
}

fn harness(theme: Theme) -> Harness<'static> { harness_with(theme, (1000.0, 1540.0), false, gallery_ui::e::gallery) }

fn save(h: &mut Harness, name: &str) {
    h.run_steps(6);
    let img = h.render().expect("render");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/ultima-snapshots");
    std::fs::create_dir_all(&dir).unwrap();
    img.save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
fn snapshots() {
    for theme in [Theme::Dark, Theme::Light] {
        let t = theme.as_str();
        let mut h = harness(theme);
        h.run_steps(3);
        save(&mut h, &format!("e-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("설정 창").click();
        h.run_steps(2);
        h.get_by_label("단축키 안내").click();
        save(&mut h, &format!("e-window-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("파일").click();
        h.run_steps(3);
        h.get_by_label("가져오기").hover();
        h.run_steps(4);
        h.get_by_label("glTF").hover();
        save(&mut h, &format!("e-submenu-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("강조 색").click();
        save(&mut h, &format!("e-color-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("채우기").click();
        save(&mut h, &format!("e-color-alpha-{t}"));

        let mut h = harness_with(theme, (1000.0, 560.0), true, gallery_ui::e::locale_sample);
        h.run_steps(3);
        save(&mut h, &format!("e-locale-en-{t}"));

        let mut h = harness_with(theme, (1000.0, 160.0), false, gallery_ui::e::search_hotkeys);
        h.run_steps(3);
        save(&mut h, &format!("e-search-hotkey-{t}"));

        let mut h = harness_with(theme, (1000.0, 300.0), false, gallery_ui::e::unfilled_fields);
        h.run_steps(3);
        save(&mut h, &format!("e-unfilled-{t}"));
    }
}

#[test]
fn english_strings_reach_widgets() {
    let mut h = harness_with(Theme::Dark, (1000.0, 560.0), true, gallery_ui::e::locale_sample);
    h.run_steps(3);
    assert!(h.query_by_label("Previous page").is_some());
    assert!(h.query_by_label("Quantity").is_some());
    assert!(h.query_by_label("Dismiss").is_some());
    assert!(h.query_all_by_label("November 2026").count() >= 1);
    assert!(h.query_by_label("Next month").is_some());
    assert!(h.query_by_label("이전 페이지").is_none(), "no Korean left");
}

#[test]
fn id_lets_outside_code_focus_inputs() {
    let mut h = harness_with(Theme::Dark, (1000.0, 200.0), false, gallery_ui::e::focus_by_id);
    h.run_steps(3);
    h.get_by_label("검색칸으로").click();
    h.run_steps(3);
    assert!(h.ctx.memory(|m| m.has_focus(gallery_ui::e::search_id())), "SearchInput focused by id");
    // 프레임 밖에서 직접
    h.ctx.memory_mut(|m| m.request_focus(gallery_ui::e::name_id()));
    h.run_steps(3);
    assert!(h.ctx.memory(|m| m.has_focus(gallery_ui::e::name_id())), "TextInput focused by id");
    h.get_by_label("이름").type_text("유준");
    h.run_steps(2);
}

#[test]
fn search_hotkey_focuses_with_or_without_kbd() {
    use egui::{Key, Modifiers};
    let mut h = harness_with(Theme::Dark, (1000.0, 160.0), false, gallery_ui::e::search_hotkeys);
    h.run_steps(3);
    assert!(!h.ctx.memory(|m| m.has_focus(gallery_ui::e::hotkey_search_id())));
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run_steps(3);
    assert!(h.ctx.memory(|m| m.has_focus(gallery_ui::e::hotkey_search_id())), "⌘K focuses SearchInput");
    // Kbd를 숨긴 칸도 단축키는 동작
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::G);
    h.run_steps(3);
    assert!(!h.ctx.memory(|m| m.has_focus(gallery_ui::e::hotkey_search_id())), "⇧⌘G moves focus to the hidden-Kbd input");
    assert!(h.ctx.memory(|m| m.focused().is_some()));
}

#[test]
fn drag_value_drags_and_edits() {
    let mut first = true;
    let mut h = Harness::builder().with_size(egui::vec2(300.0, 120.0)).build_ui_state(
        move |ui, v: &mut f64| {
            if first {
                ultima_egui::install(ui.ctx());
                first = false;
            }
            ui.add(ultima_egui::DragValue::new(v).prefix("X").range(-100.0..=100.0));
        },
        0.0,
    );
    h.run_steps(2);
    let c = h.get_by_label("X").rect().center();
    h.drag_at(c);
    h.run_steps(1);
    h.hover_at(c + egui::vec2(20.0, 0.0));
    h.run_steps(1);
    h.hover_at(c + egui::vec2(40.0, 0.0));
    h.run_steps(1);
    h.drop_at(c + egui::vec2(40.0, 0.0));
    h.run_steps(2);
    assert_eq!(*h.state(), 10.0, "40px / 4px per step");
    // 클릭 → 편집 → 입력 → Enter
    h.get_by_label("X").click();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.event(egui::Event::Text("250".into()));
    h.run_steps(1);
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    assert_eq!(*h.state(), 100.0, "typed value clamped to range");
}

#[test]
fn window_closes_with_button_and_submenu_opens() {
    let mut h = harness(Theme::Dark);
    h.run_steps(3);
    h.get_by_label("설정 창").click();
    h.run_steps(3);
    assert!(h.query_by_label("격자에 맞추기").is_some(), "window open");
    h.get_by_label("닫기").click();
    h.run_steps(3);
    assert!(h.query_by_label("격자에 맞추기").is_none(), "window closed");

    h.get_by_label("파일").click();
    h.run_steps(3);
    h.get_by_label("가져오기").hover();
    h.run_steps(4);
    assert!(h.query_by_label("FBX").is_some(), "submenu open on hover");
}

#[test]
fn color_picker_hex_and_swatch() {
    let mut first = true;
    let mut h = Harness::builder().with_size(egui::vec2(400.0, 480.0)).build_ui_state(
        move |ui, c: &mut egui::Color32| {
            if first {
                ultima_egui::install(ui.ctx());
                first = false;
            }
            ui.add(ultima_egui::ColorPicker::new(c).swatches(&gallery_ui::e::SWATCHES).label("색"));
        },
        egui::Color32::from_rgb(0xca, 0x5f, 0x28),
    );
    h.run_steps(2);
    h.get_by_label("색").click();
    h.run_steps(3);
    h.get_by_label("#3E63DD").click();
    h.run_steps(3);
    assert_eq!(*h.state(), egui::Color32::from_rgb(0x3e, 0x63, 0xdd));
}
