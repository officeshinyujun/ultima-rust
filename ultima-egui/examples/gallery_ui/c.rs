//! 갤러리 C: 떠 있는 부품 (메뉴 · 툴팁 · 팝오버 · 다이얼로그 · 드로어 · 토스트)
use super::section;
use egui::Id;
use ultima_egui::prelude::*;

#[derive(Clone, Default)]
pub struct DemoC {
    pub dialog: bool,
    pub danger: bool,
    pub drawer: bool,
    pub grid: bool,
    pub combo: Option<String>,
    pub multi: Vec<String>,
    pub day: Option<Date>,
    pub range: Option<(Date, Option<Date>)>,
    pub picked: Option<Date>,
    pub command: bool,
    pub last_command: Option<String>,
}

fn folders() -> Vec<PickerOption> {
    vec![
        PickerOption::new("general", "General Knowledge").icon(icons::FOLDER),
        PickerOption::new("onboarding", "Onboarding").icon(icons::FOLDER).keywords(&["입사", "온보딩"]),
        PickerOption::new("design", "Design System").icon(icons::FOLDER),
        PickerOption::new("archive", "Archive").icon(icons::ARCHIVE).disabled(true),
    ]
}
fn kinds() -> Vec<PickerOption> {
    vec![
        PickerOption::new("doc", "문서").icon(icons::FILE_TEXT),
        PickerOption::new("pdf", "PDF").icon(icons::FILE_TEXT),
        PickerOption::new("image", "이미지").icon(icons::IMAGE),
        PickerOption::new("shared", "공유됨").icon(icons::USERS),
    ]
}
fn commands() -> Vec<CommandItem> {
    vec![
        CommandItem::new("new", "새 폴더").group("제안").icon(icons::FOLDER_PLUS).shortcut("⌘N"),
        CommandItem::new("upload", "파일 올리기").group("제안").icon(icons::UPLOAD).shortcut("⌘U"),
        CommandItem::new("search", "전체에서 찾기").group("제안").icon(icons::SEARCH),
        CommandItem::new("theme", "테마 바꾸기").group("설정").icon(icons::SUN_MOON),
        CommandItem::new("settings", "설정 열기").group("설정").icon(icons::SETTINGS).shortcut("⌘,"),
    ]
}

pub fn state(ui: &egui::Ui) -> DemoC {
    ui.data(|d| d.get_temp::<DemoC>(Id::unique("gallery.c"))).unwrap_or(DemoC {
        grid: true,
        combo: Some("onboarding".into()),
        multi: vec!["doc".into(), "pdf".into()],
        day: Some(Date::new(2026, 11, 18)),
        range: Some((Date::new(2026, 11, 10), Some(Date::new(2026, 11, 13)))),
        ..Default::default()
    })
}
pub fn set_state(ui: &egui::Ui, s: DemoC) {
    ui.data_mut(|d| d.insert_temp(Id::unique("gallery.c"), s));
}

pub fn gallery(ui: &mut egui::Ui) {
    let mut s = state(ui);
    section(ui, "DropdownMenu · ContextMenu · Tooltip", |ui| {
        let r = ui.add(Button::new("정렬").secondary().leading_icon(icons::ARROW_UP_DOWN).trailing_icon(icons::CHEVRON_DOWN));
        dropdown_menu(&r, 220.0, |ui| {
            ui.add(MenuItem::new("이름순"));
            ui.add(MenuItem::new("최근 수정순"));
            ui.add(MenuItem::new("크기순"));
            menu_separator(ui);
            if ui.add(MenuItem::new("그리드로 보기").icon(icons::LAYOUT_GRID).selected(s.grid)).clicked() { s.grid = true; }
            if ui.add(MenuItem::new("목록으로 보기").icon(icons::LIST).selected(!s.grid)).clicked() { s.grid = false; }
        });
        let file = ui.add(Button::new("파일 우클릭").ghost().leading_icon(icons::FILE_TEXT));
        context_menu(&file, 220.0, |ui| {
            ui.add(MenuItem::new("열기").icon(icons::FOLDER_OPEN));
            ui.add(MenuItem::new("이름 바꾸기").icon(icons::PENCIL).hint("F2"));
            ui.add(MenuItem::new("복제").icon(icons::COPY).hint("⌘D"));
            menu_separator(ui);
            ui.add(MenuItem::new("삭제").icon(icons::TRASH_2).danger());
        });
        ui.add(IconButton::new(icons::PLUS, "새 폴더").secondary());
    });
    section(ui, "Popover", |ui| {
        let r = ui.add(Button::new("폴더 공유하기").leading_icon(icons::SHARE_2));
        popover(&r, 280.0, |ui| {
            ui.label(egui::RichText::new("폴더 공유").font(ultima_egui::font(ultima_egui::tokens::typography::S2)));
            ui.label("링크가 있는 팀원은 누구나 이 폴더를 볼 수 있어요.");
            dialog_footer(ui, |ui| {
                ui.add(Button::new("링크 복사").size(Size::Sm).leading_icon(icons::COPY));
                ui.add(Button::new("취소").secondary().size(Size::Sm));
            });
        });
    });
    section(ui, "Dialog · Drawer · Toast", |ui| {
        if ui.add(Button::new("폴더 만들기").secondary()).clicked() { s.dialog = true; }
        if ui.add(Button::new("폴더 삭제").danger()).clicked() { s.danger = true; }
        if ui.add(Button::new("파일 정보").secondary().leading_icon(icons::PANEL_RIGHT)).clicked() { s.drawer = true; }
        if ui.add(Button::new("토스트").secondary()).clicked() {
            toast(ui.ctx(), Toast::success("파일 3개를 올렸어요").description("General Knowledge › Onboarding").action("실행 취소", || {}));
            toast(ui.ctx(), Toast::danger("업로드에 실패했어요").description("네트워크를 확인하고 다시 시도하세요."));
            toast(ui.ctx(), Toast::info("새 버전을 쓸 수 있어요"));
        }
    });
    let (f, k, cmds) = (folders(), kinds(), commands());
    section(ui, "Combobox · MultiSelect", |ui| {
        ui.add(Combobox::new("gallery.combo", &f, &mut s.combo).placeholder("폴더 검색…"));
        ui.add(MultiSelect::new("gallery.multi", &k, &mut s.multi).placeholder("종류"));
    });
    section(ui, "Calendar · DatePicker", |ui| {
        let today = Date::new(2026, 11, 15);
        ui.add(Calendar::new("gallery.cal1", CalendarValue::Single(&mut s.day)).today(today));
        ui.add(Calendar::new("gallery.cal2", CalendarValue::Range(&mut s.range)).today(today));
        ui.vertical(|ui| {
            ui.add(DatePicker::new("gallery.dp", CalendarValue::Single(&mut s.picked)).today(today));
        });
    });
    ui.label(egui::RichText::new("Dropzone · UploadItem").font(ultima_egui::font(ultima_egui::tokens::typography::B4)).color(ultima_egui::col(ultima_egui::colors(ui.ctx()).text_secondary)));
    ui.add_space(4.0);
    ui.allocate_ui(egui::vec2(480.0, 0.0), |ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            Dropzone::new().show(ui);
            UploadItem::new("Onboarding-Guide.pdf", UploadStatus::Uploading(62.0)).size(2_516_582).show(ui);
            UploadItem::new("Q3-Metrics.xlsx", UploadStatus::Done).size(845_000).show(ui);
            UploadItem::new("Team-Interviews.mp4", UploadStatus::Error).show(ui);
        });
    });
    ui.add_space(20.0);
    section(ui, "CommandMenu", |ui| {
        if ui.add(Button::new("명령 메뉴").secondary().leading_icon(icons::COMMAND).trailing_icon(icons::SEARCH)).clicked() { s.command = true; }
        if let Some(l) = &s.last_command { ui.label(format!("마지막 실행: {l}")); }
    });
    ui.add_space(4.0);
    ui.label(egui::RichText::new("BarChart · LineChart").font(ultima_egui::font(ultima_egui::tokens::typography::B4)).color(ultima_egui::col(ultima_egui::colors(ui.ctx()).text_secondary)));
    let labels = ["6월", "7월", "8월", "9월", "10월", "11월"];
    let series = [Series::new("업로드", vec![120.0, 180.0, 150.0, 220.0, 260.0, 240.0]), Series::new("공유", vec![60.0, 90.0, 80.0, 120.0, 140.0, 170.0])];
    ui.columns(2, |cols| {
        cols[0].add(BarChart::new(labels, &series));
        chart_legend(&mut cols[0], &series);
        cols[1].add(LineChart::new(labels, &series).area(true));
        chart_legend(&mut cols[1], &series);
    });
    let ctx = ui.ctx().clone();
    if command_hotkey(&ctx) { s.command = true; }
    if let Some(id) = CommandMenu::new("gallery.cmd", &cmds).show(&ctx, &mut s.command) { s.last_command = Some(id); }
    Dialog::new("gallery.dialog", "새 폴더").description("폴더 이름을 정하면 사이드바 트리에 바로 추가돼요.").show(&ctx, &mut s.dialog, |ui| {
        let mut close = false;
        dialog_footer(ui, |ui| {
            if ui.add(Button::new("만들기")).clicked() { close = true; }
            if ui.add(Button::new("취소").secondary()).clicked() { close = true; }
        });
        close
    }).filter(|c| *c).map(|_| s.dialog = false);
    Dialog::new("gallery.danger", "폴더를 삭제할까요?").description("“Onboarding” 폴더와 안의 파일 15개가 영구적으로 삭제돼요. 되돌릴 수 없어요.").dismissible(false).show(&ctx, &mut s.danger, |ui| {
        let mut close = false;
        dialog_footer(ui, |ui| {
            if ui.add(Button::new("삭제").danger()).clicked() { close = true; }
            if ui.add(Button::new("취소").secondary()).clicked() { close = true; }
        });
        close
    }).filter(|c| *c).map(|_| s.danger = false);
    let mut close_drawer = false;
    Drawer::new("gallery.drawer", "파일 정보").show(&ctx, &mut s.drawer, |ui| {
        for (k, v) in [("이름", "Q4 로드맵.pdf"), ("종류", "PDF 문서"), ("크기", "2.4 MB"), ("수정한 날짜", "2026. 11. 14 오후 3:20")] {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(egui::RichText::new(k).font(ultima_egui::font(ultima_egui::tokens::typography::C1)).color(ultima_egui::col(ultima_egui::colors(ui.ctx()).text_tertiary)));
                ui.label(v);
            });
        }
    }, Some(&mut |ui: &mut egui::Ui| {
        ui.add(Button::new("열기"));
        if ui.add(Button::new("닫기").secondary()).clicked() { close_drawer = true; }
    }));
    if close_drawer { s.drawer = false; }
    set_state(ui, s);
    show_toasts(&ctx);
}
