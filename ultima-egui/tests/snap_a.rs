//! 갤러리 A 스냅샷 + 상호작용 테스트
//! `cargo test -p ultima-egui --test snap_a -- --nocapture` → target/ultima-snapshots/a-{dark,light}.png
#[path = "../examples/gallery_ui/mod.rs"]
mod gallery_ui;
mod common;

use egui_kittest::{kittest::Queryable, Harness};
use ultima_egui::prelude::*;

#[test]
fn snapshot_a() {
    common::shoot("a", (1100.0, 2100.0), gallery_ui::a::gallery);
}

fn harness<'a, S>(state: S, f: impl FnMut(&mut egui::Ui, &mut S) + 'a) -> Harness<'a, S> {
    let mut first = true;
    let mut f = f;
    Harness::builder().with_size(egui::vec2(400.0, 200.0)).build_ui_state(
        move |ui, s| {
            if first {
                ultima_egui::install(ui.ctx());
                first = false;
            }
            f(ui, s);
        },
        state,
    )
}

#[test]
fn checkbox_toggles() {
    let mut h = harness(false, |ui, on| { ui.add(Checkbox::new(on, "알림")); });
    h.run();
    h.get_by_label("알림").click();
    h.run();
    assert!(*h.state());
    h.get_by_label("알림").click();
    h.run();
    assert!(!*h.state());
}

#[test]
fn disabled_checkbox_does_not_toggle() {
    let mut h = harness(false, |ui, on| { ui.add(Checkbox::new(on, "잠김").enabled(false)); });
    h.run();
    h.get_by_label("잠김").click();
    h.run();
    assert!(!*h.state());
}

#[test]
fn switch_toggles() {
    let mut h = harness(false, |ui, on| { ui.add(Switch::new(on, "자동 저장")); });
    h.run();
    h.get_by_label("자동 저장").click();
    h.run();
    assert!(*h.state());
}

#[test]
fn radio_group_changes_value() {
    let mut h = harness(0u8, |ui, v| { radio_group(ui, v, &[(0, "공개"), (1, "비공개")]); });
    h.run();
    h.get_by_label("비공개").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn tag_remove_is_reported() {
    let mut h = harness(0u32, |ui, n| { if Tag::new("디자인").removable(true).show(ui).removed { *n += 1; } });
    h.run();
    h.get_by_label("디자인 지우기").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn segmented_selects() {
    let mut h = harness(0u8, |ui, v| { ui.add(SegmentedControl::new(v, [(0, "Folders"), (1, "Tags")])); });
    h.run();
    h.get_by_label("Tags").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn text_input_types() {
    let mut h = harness(String::new(), |ui, s| { ui.add(TextInput::new(s).hint("이름")); });
    h.run();
    h.get_by_role(egui::Role::TextInput).focus();
    h.run();
    h.get_by_role(egui::Role::TextInput).type_text("Ultima");
    h.run();
    assert_eq!(h.state(), "Ultima");
}

#[test]
fn select_picks_option() {
    let mut h = harness(0u8, |ui, v| { ui.add(Select::new("s", v, [(0, "General"), (1, "Onboarding")])); });
    h.run();
    h.get_by_role(egui::Role::ComboBox).click();
    h.run();
    h.get_by_label("Onboarding").click();
    h.run();
    assert_eq!(*h.state(), 1);
}
