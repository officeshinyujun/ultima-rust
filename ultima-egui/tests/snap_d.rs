//! 갤러리 D (7단계) 스냅샷 + 상호작용 테스트
//! `cargo test -p ultima-egui --test snap_d -- --nocapture` → target/ultima-snapshots/d-{dark,light}.png
#[path = "../examples/gallery_ui/mod.rs"]
mod gallery_ui;
mod common;

use egui_kittest::{kittest::Queryable, Harness};
use ultima_egui::prelude::*;

#[test]
fn snapshot_d() {
    common::shoot("d", (900.0, 2500.0), gallery_ui::d::gallery);
}

fn harness<'a, S>(size: (f32, f32), state: S, f: impl FnMut(&mut egui::Ui, &mut S) + 'a) -> Harness<'a, S> {
    let mut first = true;
    let mut f = f;
    Harness::builder().with_size(egui::vec2(size.0, size.1)).build_ui_state(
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

#[derive(Default)]
struct Dt {
    sel: Vec<usize>,
    batch: Option<usize>,
}

#[test]
fn data_table_select_all_and_batch_bar() {
    let mut h = harness((820.0, 520.0), Dt::default(), |ui, s| {
        let rows = gallery_ui::d::FILES;
        let r = DataTable::new("t", vec![Column::new("Name"), Column::new("Added By"), Column::new("Modified")], rows.len())
            .selection(&mut s.sel)
            .batch_action(BatchAction::new("이동"))
            .batch_action(BatchAction::new("삭제").danger())
            .show(ui, |ui, r, c| { ui.label(rows[r][c]); });
        if r.batch_action.is_some() { s.batch = r.batch_action; }
    });
    h.run();
    h.get_by_label("2번째 행 선택").click();
    h.run();
    assert_eq!(h.state().sel, vec![1]);
    assert!(h.query_by_label("1개 선택됨").is_some(), "batch bar shows count");
    // 일부 선택(indeterminate) 상태에서 전체 선택 → 모두
    h.get_by_label("전체 선택").click();
    h.run();
    assert_eq!(h.state().sel, vec![0, 1, 2, 3]);
    h.get_by_label("삭제").click();
    h.run();
    assert_eq!(h.state().batch, Some(1));
    // 다시 누르면 전부 해제 → 일괄 작업 바 사라짐
    h.get_by_label("전체 선택").click();
    h.run();
    assert!(h.state().sel.is_empty());
    assert!(h.query_by_label("4개 선택됨").is_none());
}

#[test]
fn toggle_group_arrow_keys() {
    let mut h = harness((400.0, 120.0), 0u8, |ui, v| {
        ToggleGroup::single("g", v).item(0, icons::ALIGN_LEFT, "왼쪽").item(1, icons::ALIGN_CENTER, "가운데").item(2, icons::ALIGN_RIGHT, "오른쪽").show(ui);
    });
    h.run();
    h.get_by_label("왼쪽").focus();
    h.run();
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert_eq!(*h.state(), 1);
    h.key_press(egui::Key::End);
    h.run();
    assert_eq!(*h.state(), 2);
    h.key_press(egui::Key::ArrowRight); // 끝에서 처음으로
    h.run();
    assert_eq!(*h.state(), 0);
}

#[test]
fn toggle_multiple_click() {
    let mut h = harness((400.0, 120.0), Vec::<u8>::new(), |ui, v| {
        ToggleGroup::multiple("m", v).item(0, icons::BOLD, "굵게").item(1, icons::ITALIC, "기울임").show(ui);
    });
    h.run();
    h.get_by_label("굵게").click();
    h.run();
    h.get_by_label("기울임").click();
    h.run();
    assert_eq!(*h.state(), vec![0, 1]);
    h.get_by_label("굵게").click();
    h.run();
    assert_eq!(*h.state(), vec![1]);
}

#[derive(Default)]
struct Otp {
    v: String,
    completed: bool,
}

#[test]
fn otp_paste_and_backspace() {
    let mut h = harness((420.0, 120.0), Otp::default(), |ui, s| {
        if OtpInput::new("otp", &mut s.v).show(ui).completed { s.completed = true; }
    });
    h.run();
    h.get_by_label("인증 코드 1번째 자리").focus();
    h.run();
    h.event(egui::Event::Paste("48-29a13".into())); // 숫자만 남김
    h.run();
    assert_eq!(h.state().v, "482913");
    assert!(h.state().completed);
    // 마지막 칸에 포커스가 있으므로 Backspace는 마지막 칸을 비운다
    h.key_press(egui::Key::Backspace);
    h.run();
    assert_eq!(h.state().v, "48291");
    // 빈 칸에서 Backspace → 앞 칸 비우기
    h.key_press(egui::Key::Backspace);
    h.run();
    h.key_press(egui::Key::Backspace);
    h.run();
    assert_eq!(h.state().v, "482");
    h.get_by_label("인증 코드 4번째 자리").focus();
    h.run();
    h.event(egui::Event::Text("7".into()));
    h.run();
    assert_eq!(h.state().v, "4827");
}

#[test]
fn resizable_keyboard() {
    let mut h = harness((600.0, 200.0), vec![30.0f32, 70.0], |ui, sizes| {
        Resizable::horizontal("r", sizes).limits([(20.0, 50.0), (50.0, 80.0)]).height(120.0).show(ui, |ui, i| { ui.label(format!("패널 {i}")); });
    });
    h.run();
    h.get_by_label("크기 조절").focus();
    h.run();
    h.key_press(egui::Key::ArrowRight);
    h.run();
    assert!((h.state()[0] - 32.0).abs() < 0.01, "→ +2%: {:?}", h.state());
    h.key_press(egui::Key::End);
    h.run();
    assert!((h.state()[0] - 50.0).abs() < 0.01, "End = max: {:?}", h.state());
    h.key_press(egui::Key::Home);
    h.run();
    assert!((h.state()[0] - 20.0).abs() < 0.01, "Home = min (오른쪽 max 80): {:?}", h.state());
    assert!((h.state()[0] + h.state()[1] - 100.0).abs() < 0.01);
}

#[test]
fn inline_edit_enter_and_escape() {
    let mut h = harness((500.0, 120.0), String::from("Onboarding"), |ui, v| {
        InlineEdit::new("name", v).show(ui);
    });
    h.run();
    h.get_by_label("Onboarding 이름 바꾸기").click();
    h.run();
    h.run();
    h.event(egui::Event::Text(" 2".into()));
    h.run();
    h.key_press(egui::Key::Enter);
    h.run();
    assert_eq!(h.state().as_str(), "Onboarding 2");
    // Esc는 취소
    h.get_by_label("Onboarding 2 이름 바꾸기").click();
    h.run();
    h.run();
    h.event(egui::Event::Text("x".into()));
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.state().as_str(), "Onboarding 2");
    assert!(h.query_by_label("Onboarding 2 이름 바꾸기").is_some(), "보기 모드로 돌아옴");
}

#[test]
fn code_copy_switches_icon() {
    let mut h = harness((500.0, 200.0), (), |ui, _| {
        CodeBlock::new("cargo add ultima-egui").title("bash").id_salt("c").show(ui);
    });
    h.run();
    h.get_by_label("코드 복사").click();
    h.run();
    assert!(h.query_by_label("복사했어요").is_some());
}

#[test]
fn hover_card_opens_after_delay() {
    for theme in [Theme::Dark, Theme::Light] {
        let mut h = harness((420.0, 260.0), (), move |ui, _| {
            ultima_egui::set_theme(ui.ctx(), theme);
            egui::Frame::new().fill(ultima_egui::col(theme.colors().bg_canvas)).inner_margin(24).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                let who = ui.add(egui::Label::new("신유준").sense(egui::Sense::hover()));
                hover_card(&who, 280.0, |ui| {
                    ui.add(Avatar::new("신유준").size(AvatarSize::Lg).tone(AvatarTone::Brand));
                    ui.label("Onboarding 외 3개 폴더 편집");
                });
            });
        });
        h.run();
        h.get_by_label("신유준").hover();
        h.step();
        h.step();
        assert!(h.query_by_label("Onboarding 외 3개 폴더 편집").is_none(), "바로 열리지 않음");
        h.run_steps(40);
        assert!(h.query_by_label("Onboarding 외 3개 폴더 편집").is_some(), "400ms 뒤 열림");
        let img = h.render().expect("render");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/ultima-snapshots");
        std::fs::create_dir_all(&dir).unwrap();
        img.save(dir.join(format!("d-hovercard-{}.png", theme.as_str()))).unwrap();
    }
}
