//! 갤러리 B 스냅샷 + 동작 테스트
#[path = "../examples/gallery_ui/mod.rs"]
mod gallery_ui;
mod common;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use ultima_egui::prelude::*;

#[test]
fn snapshot_b() {
    common::shoot("b", (960.0, 3000.0), gallery_ui::b::gallery);
}

fn harness<'a, S>(state: S, f: impl FnMut(&mut egui::Ui, &mut S) + 'a) -> Harness<'a, S> {
    let mut first = true;
    let mut f = f;
    Harness::builder().with_size(egui::vec2(800.0, 400.0)).build_ui_state(move |ui, s| {
        if first { ultima_egui::install(ui.ctx()); first = false; }
        f(ui, s);
    }, state)
}

#[test]
fn tab_click_changes_selection() {
    let mut h = harness(0usize, |ui, sel| { Tabs::new("t", sel).tab("전체").tab("공유됨").tab("최근").show(ui); });
    h.run();
    h.get_by_label("최근").click();
    h.run();
    assert_eq!(*h.state(), 2);
    // ← 로 이전 탭
    h.get_by_label("최근").focus();
    h.run();
    h.key_press(egui::Key::ArrowLeft);
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn slider_keyboard_steps() {
    let mut h = harness(40.0f32, |ui, v| { ui.add(Slider::new(v, 0.0..=100.0).label("볼륨")); });
    h.run();
    h.get_by_label("볼륨").focus();
    h.run();
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(*h.state(), 41.0);
    h.key_press(egui::Key::PageUp);
    h.run();
    assert_eq!(*h.state(), 51.0);
    h.key_press(egui::Key::End);
    h.run();
    assert_eq!(*h.state(), 100.0);
    h.key_press(egui::Key::Home);
    h.run();
    assert_eq!(*h.state(), 0.0);
}

#[test]
fn range_slider_thumbs_do_not_cross() {
    let mut h = harness([20.0f32, 60.0], |ui, v| { ui.add(RangeSlider::new(v, 0.0..=100.0).label("범위")); });
    h.run();
    let thumbs = h.get_all_by_label("범위").collect::<Vec<_>>();
    thumbs[0].focus();
    h.run();
    h.key_press(egui::Key::End);
    h.run();
    assert_eq!(h.state()[0], 60.0);
}

#[test]
fn pagination_next() {
    let mut h = harness(5usize, |ui, p| { ui.add(Pagination::new(p, 20)); });
    h.run();
    h.get_by_label("다음 페이지").click();
    h.run();
    assert_eq!(*h.state(), 6);
    h.get_by_label("20페이지").click(); // 웹과 같은 이름 (Strings::page_n)
    h.run();
    assert_eq!(*h.state(), 20);
}

#[test]
fn accordion_toggle() {
    let mut h = harness(Vec::<usize>::new(), |ui, open| {
        Accordion::new("a").show(ui, |acc| {
            acc.item("첫째", |ui| { ui.label("내용 1"); });
            acc.item("둘째", |ui| { ui.label("내용 2"); });
            *open = acc.open_items().to_vec();
        });
    });
    h.run();
    h.get_by_label("둘째").click();
    h.run();
    assert_eq!(h.state(), &vec![1]);
    h.get_by_label("첫째").click();
    h.run();
    assert_eq!(h.state(), &vec![0]);
}

#[test]
fn pagination_range_matches_react() {
    use ultima_egui::PageItem::{Ellipsis as E, Page as P};
    assert_eq!(pagination_range(5, 20, 1, 1), vec![P(1), E, P(4), P(5), P(6), E, P(20)]);
    assert_eq!(pagination_range(1, 5, 1, 1), vec![P(1), P(2), P(3), P(4), P(5)]);
    assert_eq!(pagination_range(2, 10, 1, 1), vec![P(1), P(2), P(3), P(4), P(5), E, P(10)]);
}

#[test]
fn validate_rules() {
    let rules = [Rule::Required("필수".into()), Rule::MinLen(2, "짧음".into()), Rule::Pattern(ultima_egui::looks_like_email, "이메일".into())];
    assert_eq!(validate("", &rules).as_deref(), Some("필수"));
    assert_eq!(validate("a", &rules).as_deref(), Some("짧음"));
    assert_eq!(validate("ab", &rules).as_deref(), Some("이메일"));
    assert_eq!(validate("a@b.co", &rules), None);
}
