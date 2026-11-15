//! 떠 있는 부품 스냅샷 — 실제로 눌러서 연 상태를 찍는다.
#[path = "../examples/gallery_ui/mod.rs"]
mod gallery_ui;

use egui_kittest::{kittest::Queryable, Harness};
use ultima_egui::Theme;

fn harness(theme: Theme) -> Harness<'static> {
    let mut first = true;
    Harness::builder().with_size(egui::vec2(1000.0, 1560.0)).with_pixels_per_point(1.5).build_ui(move |ui| {
        if first {
            ultima_egui::install(ui.ctx());
            first = false;
        }
        ultima_egui::set_theme(ui.ctx(), theme);
        egui::Frame::new().fill(ultima_egui::col(theme.colors().bg_canvas)).inner_margin(24).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            gallery_ui::c::gallery(ui);
        });
    })
}

fn save(h: &mut Harness, name: &str) {
    h.run_steps(6);
    let img = h.render().expect("render");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/ultima-snapshots");
    std::fs::create_dir_all(&dir).unwrap();
    img.save(dir.join(format!("{name}.png"))).unwrap();
}

#[test]
fn overlays() {
    for theme in [Theme::Dark, Theme::Light] {
        let t = theme.as_str();
        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("정렬").click();
        save(&mut h, &format!("c-menu-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("폴더 공유하기").click();
        save(&mut h, &format!("c-popover-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("새 폴더").hover();
        h.run_steps(30);
        save(&mut h, &format!("c-tooltip-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("폴더 삭제").click();
        save(&mut h, &format!("c-dialog-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("파일 정보").click();
        h.run_steps(20);
        save(&mut h, &format!("c-drawer-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("토스트").click();
        save(&mut h, &format!("c-toast-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("2개 선택됨").click();
        save(&mut h, &format!("c-multi-{t}"));

        let mut h = harness(theme);
        h.run_steps(3);
        h.get_by_label("명령 메뉴").click();
        save(&mut h, &format!("c-command-{t}"));
    }
}

#[test]
fn multiselect_toggles_by_mouse() {
    let mut h = harness(Theme::Dark);
    h.run_steps(3);
    h.get_by_label("2개 선택됨").click();
    h.run_steps(3);
    h.get_by_label("이미지").click();
    h.run_steps(3);
    assert!(h.query_by_label("3개 선택됨").is_some(), "added by click, list stays open");
    h.get_by_label("공유됨").click();
    h.run_steps(3);
    assert!(h.query_by_label("4개 선택됨").is_some());
}

#[test]
fn dialog_closes_with_cancel() {
    let mut h = harness(Theme::Dark);
    h.run_steps(3);
    h.get_by_label("폴더 만들기").click();
    h.run_steps(3);
    assert!(h.query_by_label("만들기").is_some(), "dialog open");
    h.get_by_label("취소").click();
    h.run_steps(3);
    assert!(h.query_by_label("만들기").is_none(), "dialog closed");
}
