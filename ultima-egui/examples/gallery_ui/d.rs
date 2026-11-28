//! 갤러리 D: 7단계 (Data Table · Toggle · Button Group · Input Group · OTP · Resizable · Separator · Scroll · Hover Card · Code · Timeline · Inline Edit)
use super::section;
use ultima_egui::prelude::*;
use ultima_egui::{col, colors, font, tokens::typography as ty};

fn with_state<T: Clone + Default + Send + Sync + 'static>(ui: &mut egui::Ui, key: &str, f: impl FnOnce(&mut egui::Ui, &mut T)) {
    let id = egui::Id::unique(("gallery-d", key));
    let mut v: T = ui.data_mut(|d| d.get_temp_mut_or_default::<T>(id).clone());
    f(ui, &mut v);
    ui.data_mut(|d| d.insert_temp(id, v));
}

pub const FILES: [[&str; 3]; 4] = [
    ["Onboarding-Guide.pdf", "kevin@mail.com", "2 days ago"],
    ["Product-Roadmap.docx", "antonwe@gmail.com", "Yesterday"],
    ["Q3-Metrics.xlsx", "kevin@mail.com", "Feb 28"],
    ["Team-Interviews.mp4", "mia@mail.com", "Mar 4"],
];

#[derive(Clone)]
pub struct TableDemo {
    pub sel: Vec<usize>,
    pub sort: Option<(usize, SortDirection)>,
    pub query: String,
    pub visible: Vec<bool>,
    pub page: usize,
    pub last: Option<String>,
}
impl Default for TableDemo {
    fn default() -> Self { Self { sel: vec![], sort: Some((0, SortDirection::Asc)), query: String::new(), visible: vec![true; 3], page: 1, last: None } }
}

fn columns() -> Vec<Column> {
    vec![Column::new("Name").sortable(true), Column::new("Added By").sortable(true).width(220.0), Column::new("Modified").width(140.0)]
}

/// 데이터 표 하나 (상태는 `key`별로)
pub fn data_table(ui: &mut egui::Ui, key: &str, preset: Vec<usize>, empty: bool) {
    with_state(ui, key, |ui, s: &mut Option<TableDemo>| {
        let t = s.get_or_insert_with(|| TableDemo { sel: preset.clone(), ..Default::default() });
        let rows: Vec<[&str; 3]> = if empty { vec![] } else { FILES.iter().filter(|r| r[0].to_lowercase().contains(&t.query.to_lowercase())).copied().collect() };
        let n = rows.len();
        let r = DataTable::new(key, columns(), n)
            .selection(&mut t.sel)
            .sort(&mut t.sort)
            .search(&mut t.query, "파일 검색")
            .visible_columns(&mut t.visible)
            .batch_action(BatchAction::new("이동").icon(icons::FOLDER_INPUT))
            .batch_action(BatchAction::new("다운로드").icon(icons::DOWNLOAD))
            .batch_action(BatchAction::new("삭제").icon(icons::TRASH_2).danger())
            .row_menu(|ui, _row| {
                ui.add(MenuItem::new("열기").icon(icons::FOLDER_OPEN));
                ui.add(MenuItem::new("이름 바꾸기").icon(icons::PENCIL));
                menu_separator(ui);
                ui.add(MenuItem::new("삭제").icon(icons::TRASH_2).danger());
            })
            .pagination(&mut t.page, if empty { 1 } else { 5 }, if empty { 0 } else { 42 }, 10)
            .show(ui, |ui, r, c| {
                ui.label(rows[r][c]);
            });
        if let Some(i) = r.batch_action { t.last = Some(["이동", "다운로드", "삭제"][i].to_owned()); }
    });
}

#[derive(Clone, Default)]
struct Toggles {
    bold: bool,
    pinned: bool,
    align: u8,
    marks: Vec<u8>,
    view: u8,
}

#[derive(Clone)]
struct Inputs {
    slug: String,
    key: String,
    size: String,
    pw: String,
    otp1: String,
    otp2: String,
    otp3: String,
}
impl Default for Inputs {
    fn default() -> Self {
        Self { slug: "onboarding".into(), key: "ult_live_4f9a…c21".into(), size: "50".into(), pw: "hunter22".into(), otp1: String::new(), otp2: "123".into(), otp3: "482913".into() }
    }
}

#[derive(Clone)]
struct Layouts {
    sizes: Vec<f32>,
    name: String,
    title: String,
}
impl Default for Layouts {
    fn default() -> Self { Self { sizes: vec![24.0, 36.0, 40.0], name: "Onboarding".into(), title: "Q4 로드맵".into() } }
}

pub fn gallery(ui: &mut egui::Ui) {
    let c = colors(ui.ctx());
    ui.label(egui::RichText::new("DataTable").font(font(ty::B4)).color(col(c.text_secondary)));
    ui.add_space(4.0);
    ui.allocate_ui(egui::vec2(820.0, 0.0), |ui| {
        ui.vertical(|ui| {
            data_table(ui, "dt-default", vec![], false);
            ui.add_space(16.0);
            data_table(ui, "dt-selected", vec![0, 2], false);
            ui.add_space(16.0);
            data_table(ui, "dt-empty", vec![], true);
        });
    });
    ui.add_space(20.0);

    with_state(ui, "toggles", |ui, s: &mut Toggles| {
        section(ui, "Toggle · ToggleGroup · ButtonGroup · SplitButton", |ui| {
            ui.add(Toggle::icon(&mut s.bold, icons::BOLD, "굵게"));
            ui.add(Toggle::icon(&mut true.clone(), icons::ITALIC, "기울임 (켜짐)"));
            ui.add(Toggle::new(&mut s.pinned, "고정").leading_icon(icons::PIN).size(Size::Sm));
            ui.add(Toggle::icon(&mut false.clone(), icons::UNDERLINE, "밑줄 (비활성)").enabled(false));
            ToggleGroup::single("align", &mut s.align)
                .item(0, icons::ALIGN_LEFT, "왼쪽 정렬")
                .item(1, icons::ALIGN_CENTER, "가운데 정렬")
                .item(2, icons::ALIGN_RIGHT, "오른쪽 정렬")
                .show(ui);
            ToggleGroup::multiple("marks", &mut s.marks)
                .item(0, icons::BOLD, "굵게")
                .item(1, icons::ITALIC, "기울임")
                .item(2, icons::UNDERLINE, "밑줄")
                .show(ui);
            ToggleGroup::single("view", &mut s.view).text_item(0, "그리드").text_item(1, "목록").text_item(2, "보관").disabled().size(Size::Sm).show(ui);
            button_group(ui, "nav", Size::Md, [GroupButton::new("이전").icon(icons::CHEVRON_LEFT), GroupButton::new("오늘"), GroupButton::new("다음")]);
            button_group(ui, "zoom", Size::Md, [GroupButton::icon_only(icons::MINUS, "축소"), GroupButton::new("100%"), GroupButton::icon_only(icons::PLUS, "확대")]);
            button_group_with(ui, "view", Size::Md, Variant::Soft, None, ["일", "주", "월"]);
            button_group_with(ui, "view-brand", Size::Md, Variant::Soft, Some(col(colors(ui.ctx()).brand_bg)), ["일", "주", "월"]);
            button_group_with(ui, "view-ghost", Size::Md, Variant::Ghost, None, ["일", "주", "월"]);
            split_button(ui, "upload", "업로드", Some(icons::UPLOAD), 200.0, |ui| {
                ui.add(MenuItem::new("파일 올리기").icon(icons::FILE));
                ui.add(MenuItem::new("폴더 올리기").icon(icons::FOLDER));
            });
        });
    });

    with_state(ui, "inputs", |ui, s: &mut Inputs| {
        section(ui, "InputGroup · PasswordInput · OtpInput", |ui| {
            ui.allocate_ui(egui::vec2(360.0, 0.0), |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 12.0;
                    Field::new("주소").show(ui, |ui| InputGroup::new("slug", &mut s.slug).prefix("https://").suffix(".ultima.app").show(ui));
                    Field::new("API 키").show(ui, |ui| {
                        if InputGroup::new("key", &mut s.key).button(icons::COPY, "키 복사").show(ui).button_clicked { ui.ctx().copy_text(s.key.clone()); }
                    });
                    Field::new("최대 크기").show(ui, |ui| InputGroup::new("size", &mut s.size).suffix("MB").width(160.0).show(ui));
                    Field::new("비밀번호").required().show(ui, |ui| ui.add(PasswordInput::new("pw", &mut s.pw).lock_icon(true)));
                });
            });
            ui.allocate_ui(egui::vec2(380.0, 0.0), |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 12.0;
                    OtpInput::new("otp1", &mut s.otp1).show(ui);
                    OtpInput::new("otp2", &mut s.otp2).show(ui);
                    OtpInput::new("otp3", &mut s.otp3).invalid(true).show(ui);
                    ui.label(egui::RichText::new("코드가 맞지 않아요").font(font(ty::C1)).color(col(c.feedback_danger)));
                });
            });
        });
    });

    with_state(ui, "layouts", |ui, s: &mut Layouts| {
        ui.label(egui::RichText::new("Resizable · Separator · ScrollArea · HoverCard").font(font(ty::B4)).color(col(c.text_secondary)));
        ui.add_space(4.0);
        Card::new().padding(0.0).show(ui, |ui| {
            ui.set_width(820.0);
            Resizable::horizontal("kb-panels", &mut s.sizes).limits([(15.0, 35.0), (25.0, 60.0), (20.0, 55.0)]).height(180.0).show(ui, |ui, i| {
                egui::Frame::new().inner_margin(16).show(ui, |ui| {
                    let title = ["사이드바", "목록", "미리보기"][i];
                    ui.label(egui::RichText::new(title).font(font(ty::B4)).color(col(c.text_primary)));
                    ui.label(egui::RichText::new("손잡이를 끌거나 포커스 후 ← →").font(font(ty::C1)).color(col(c.text_tertiary)));
                    if i == 1 {
                        ui.add_space(8.0);
                        egui::ScrollArea::vertical().max_height(90.0).show(ui, |ui| {
                            for k in 1..=12 { ui.label(format!("파일 {k}.pdf")); }
                        });
                    }
                });
            });
        });
        ui.add_space(16.0);
        ui.allocate_ui(egui::vec2(820.0, 0.0), |ui| {
            ui.vertical(|ui| {
                ui.add(Separator::new());
                ui.add_space(12.0);
                ui.add(Separator::new().label("또는"));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label("Folders");
                    ui.add(Separator::new().vertical().length(16.0));
                    ui.label("Tags");
                    ui.add(Separator::new().vertical().length(16.0));
                    let who = ui.add(egui::Label::new(egui::RichText::new("신유준").font(font(ty::B4)).underline()).sense(egui::Sense::hover()));
                    hover_card(&who, 280.0, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(Avatar::new("신유준").size(AvatarSize::Lg).tone(AvatarTone::Brand));
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.label(egui::RichText::new("신유준").font(font(ty::S2)).color(col(c.text_primary)));
                                ui.label(egui::RichText::new("yujun@ultima.app").font(font(ty::C1)).color(col(c.text_tertiary)));
                            });
                        });
                        ui.label(egui::RichText::new("Onboarding 외 3개 폴더 편집").font(font(ty::B3)).color(col(c.text_secondary)));
                        ui.label(egui::RichText::new("2일 전 활동").font(font(ty::C1)).color(col(c.text_tertiary)));
                    });
                });
            });
        });
        ui.add_space(20.0);

        ui.label(egui::RichText::new("CodeBlock · Code · Timeline · InlineEdit").font(font(ty::B4)).color(col(c.text_secondary)));
        ui.add_space(4.0);
        ui.allocate_ui(egui::vec2(820.0, 0.0), |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 12.0;
                CodeBlock::new("use ultima_egui::prelude::*;\n\n// 앱 시작 때 한 번\nfn setup(ctx: &egui::Context) {\n    ultima_egui::install(ctx);\n    let size: f32 = 32.0;\n}\nui.add(Button::new(\"업로드\").secondary().leading_icon(icons::UPLOAD));")
                    .title("main.rs")
                    .language("rust")
                    .line_numbers(true)
                    .id_salt("demo-code")
                    .show(ui);
                CodeBlock::new("import { Button } from 'ultima-ds';\n\nexport function Upload({ count = 3 }: { count?: number }) {\n  return <Button variant=\"secondary\">업로드 {count}</Button>; // 보조\n}")
                    .title("Upload.tsx")
                    .language("tsx")
                    .id_salt("demo-code-ts")
                    .show(ui);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label("설치:");
                    code(ui, "cargo add ultima-egui");
                    ui.label("후 앱 시작 때");
                    code(ui, "install(ctx)");
                });
                Timeline::new()
                    .item(TimelineItem::new("Onboarding-Guide.pdf를 올렸어요").actor("신유준").time("2분 전").icon(icons::UPLOAD))
                    .item(TimelineItem::new("이 폴더에 댓글을 남겼어요").actor("Kevin").time("1시간 전").icon(icons::MESSAGE_SQUARE).comment("가이드 2장에 스크린샷 업데이트 부탁해요."))
                    .item(TimelineItem::new("Mia를 초대했어요").actor("신유준").time("어제").tone(TimelineTone::Brand))
                    .item(TimelineItem::new("업로드에 실패했어요").time("3일 전").tone(TimelineTone::Danger))
                    .show(ui);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    InlineEdit::new("folder-name", &mut s.name).show(ui);
                    InlineEdit::new("title", &mut s.title).text_style(ty::S2).show(ui);
                });
            });
        });
    });
}
