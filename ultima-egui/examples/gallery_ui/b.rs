//! 갤러리 B: 내비게이션 · 데이터 · 접기 · 폼
use egui::{Id, RichText};
use ultima_egui::prelude::*;
use ultima_egui::{col, colors, font, tokens::typography as ty};

#[derive(Clone)]
struct Demo {
    tab: usize,
    tree_sel: Option<String>,
    tree_open: Vec<String>,
    list_sel: usize,
    sort: Option<(usize, SortDirection)>,
    row_sel: Option<usize>,
    page: usize,
    vol: f32,
    size: f32,
    price: [f32; 2],
    qty: f64,
    tags: Vec<String>,
    notify: bool,
    weekly: bool,
    rail: usize,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            tab: 0,
            tree_sel: Some("gk".into()),
            tree_open: vec!["gk".into(), "onb".into()],
            list_sel: 1,
            sort: Some((0, SortDirection::Asc)),
            row_sel: None,
            page: 5,
            vol: 40.0,
            size: 60.0,
            price: [20_000.0, 60_000.0],
            qty: 3.0,
            tags: vec!["react".into(), "figma".into()],
            notify: true,
            weekly: false,
            rail: 1,
        }
    }
}

fn nodes() -> Vec<TreeNode> {
    vec![
        TreeNode::new("gk", "General Knowledge").count(10).children([
            TreeNode::new("onb", "Onboarding").count(3).children([
                TreeNode::new("s1", "Subfolder 1").count(5),
                TreeNode::new("s2", "Subfolder 2").count(10),
            ]),
            TreeNode::new("int", "Integrations"),
            TreeNode::new("docs", "Documents"),
        ]),
        TreeNode::new("design", "Onboarding Design"),
        TreeNode::new("team", "Team Interviews").disabled(true),
    ]
}

const FILES: [[&str; 3]; 4] = [
    ["Onboarding-Guide.pdf", "kevin@mail.com", "2 days ago"],
    ["Product-Roadmap.docx", "antonwe@gmail.com", "Yesterday"],
    ["Q3-Metrics.xlsx", "kevin@mail.com", "Feb 28"],
    ["Team-Interviews.mp4", "mia@mail.com", "Mar 4"],
];

pub fn gallery(ui: &mut egui::Ui) {
    let id = Id::unique("gallery-b-demo");
    let mut s: Demo = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let w = ui.available_width().min(720.0);
    let block = |ui: &mut egui::Ui, title: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
        let c = colors(ui.ctx());
        ui.label(RichText::new(title).font(font(ty::B4)).color(col(c.text_secondary)));
        ui.add_space(4.0);
        ui.allocate_ui(egui::vec2(w, 0.0), |ui| { ui.set_width(w); add(ui); });
        ui.add_space(20.0);
    };

    block(ui, "Tabs", &mut |ui| {
        Tabs::new("g-tabs", &mut s.tab).tab("전체").tab(Tab::new("공유됨").count(3)).tab("최근").tab(Tab::new("보관").disabled(true)).show(ui);
    });
    let tree = nodes();
    block(ui, "TreeView", &mut |ui| {
        ui.allocate_ui(egui::vec2(264.0, 0.0), |ui| {
            ui.set_width(264.0);
            TreeView::new("g-tree", &tree, &mut s.tree_sel, &mut s.tree_open).show(ui);
        });
    });
    block(ui, "List", &mut |ui| {
        let r = List::new().show(ui, [
            ListItem::new("Onboarding").leading_icon(icons::FOLDER).meta("15").interactive(true).selected(s.list_sel == 0),
            ListItem::new("Integrations").leading_icon(icons::FOLDER).meta("5").interactive(true).selected(s.list_sel == 1),
            ListItem::new("Documents").leading_icon(icons::FOLDER).trailing_icon(icons::CHEVRON_RIGHT).interactive(true).selected(s.list_sel == 2),
        ]);
        if let Some(i) = r.clicked { s.list_sel = i; }
        ui.add_space(12.0);
        List::new().divided(true).show(ui, [
            ListItem::new("Kevin Park").description("kevin@mail.com · 편집 가능").meta("오늘").leading_icon(icons::USER),
            ListItem::new("Mia Han").description("mia@mail.com · 보기만").meta("어제").leading_icon(icons::USER),
        ]);
    });
    block(ui, "Table", &mut |ui| {
        let mut rows: Vec<[&str; 3]> = FILES.to_vec();
        if let Some((col_i, dir)) = s.sort {
            rows.sort_by(|a, b| a[col_i].cmp(b[col_i]));
            if dir == SortDirection::Desc { rows.reverse(); }
        }
        let c = colors(ui.ctx());
        Table::new("g-table", vec![Column::new("Name").sortable(true), Column::new("Added By").sortable(true).width(220.0), Column::new("Modified").width(140.0)], rows.len())
            .sort(&mut s.sort)
            .selected(&mut s.row_sel)
            .show(ui, |ui, r, k| {
                if k == 2 { ui.label(RichText::new(rows[r][k]).color(col(c.text_secondary))); } else { ui.label(rows[r][k]); }
            });
    });
    block(ui, "Breadcrumb", &mut |ui| {
        Breadcrumb::new("g-bc", ["General Knowledge", "Onboarding", "Subfolder 1"]).show(ui);
        ui.add_space(8.0);
        Breadcrumb::new("g-bc2", [BreadcrumbItem::new("Home").icon(icons::HOUSE), "Workspace".into(), "General Knowledge".into(), "Onboarding".into(), "Subfolder 1".into()]).show(ui);
    });
    block(ui, "AppShell · Rail · Sidebar", &mut |ui| {
        let c = colors(ui.ctx());
        let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 300.0), egui::Sense::hover());
        let mut shell = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        shell.set_clip_rect(rect);
        let tree = nodes();
        let mut sel = s.tree_sel.clone();
        let mut open = s.tree_open.clone();
        let mut rail = s.rail;
        AppShell::new()
            .rail(|ui| {
                Rail::new().show(ui, |ui| {
                    for (i, (ic, l)) in [(icons::HOUSE, "홈"), (icons::DATABASE, "지식 베이스"), (icons::CHART_COLUMN, "통계")].into_iter().enumerate() {
                        if ui.add(RailItem::new(ic, l).selected(rail == i)).clicked() { rail = i; }
                    }
                });
            })
            .sidebar(|ui| {
                Sidebar::new("Knowledge Base")
                    .actions(|ui| { ui.add(IconButton::new(icons::PLUS, "새 폴더").size(Size::Sm)); ui.add(IconButton::new(icons::PANEL_LEFT, "사이드바 접기").size(Size::Sm)); })
                    .show(ui, |ui| { TreeView::new("g-shell-tree", &tree, &mut sel, &mut open).show(ui); });
            })
            .header(|ui| { Breadcrumb::new("g-shell-bc", ["General Knowledge", "Onboarding"]).show(ui); })
            .show(&mut shell, |ui| {
                ui.label(RichText::new("Folders").font(font(ty::S2)).color(col(c.text_primary)));
                ui.label("내용 영역 (패딩 24, 스크롤)");
            });
        s.rail = rail;
    });
    block(ui, "Accordion", &mut |ui| {
        Accordion::new("g-acc").default_open(0).show(ui, |acc| {
            acc.item("공유 링크는 언제 만료되나요?", |ui| { ui.label("기본은 7일이에요. 폴더 설정 › 공유에서 1일 · 30일 · 만료 없음으로 바꿀 수 있어요."); });
            acc.item("삭제한 파일은 어디서 복구하나요?", |ui| { ui.label("휴지통에서 30일 동안 되살릴 수 있어요."); });
            acc.item_disabled("업로드 용량 제한이 있나요?", |ui| { ui.label("파일 하나당 2 GB까지예요."); });
        });
    });
    block(ui, "Pagination · Stepper", &mut |ui| {
        ui.add(Pagination::new(&mut s.page, 20));
        ui.add_space(16.0);
        ui.add(Stepper::new([Step::new("계정 만들기").description("이메일 인증"), Step::new("워크스페이스").description("이름 · 주소"), Step::new("팀 초대").description("나중에 해도 돼요"), Step::new("완료")], 1));
    });
    block(ui, "Slider · RangeSlider", &mut |ui| {
        ui.add(Slider::new(&mut s.vol, 0.0..=100.0).label("볼륨").width(320.0));
        ui.add_space(12.0);
        ui.add(Slider::new(&mut s.size, 0.0..=100.0).label("최대 업로드 크기").width(320.0).show_value(true).format(|v| format!("{v:.0} MB")).marks([(0.0, "0"), (25.0, "25"), (50.0, "50"), (75.0, "75"), (100.0, "100")]));
        ui.add_space(12.0);
        ui.add(RangeSlider::new(&mut s.price, 0.0..=100_000.0).step(1000.0).label("가격").width(320.0).show_value(true).format(|v| format!("{}원", v as i64)));
        ui.add_space(12.0);
        let mut d = 30.0;
        ui.add(Slider::new(&mut d, 0.0..=100.0).label("비활성").width(320.0).enabled(false));
    });
    block(ui, "NumberStepper · TagInput", &mut |ui| {
        ui.horizontal(|ui| {
            ui.add(NumberStepper::new(&mut s.qty).range(1.0..=10.0).label("수량"));
            let mut z = 0.0;
            ui.add(NumberStepper::new(&mut z).range(0.0..=10.0).enabled(false));
        });
        ui.add_space(12.0);
        ui.allocate_ui(egui::vec2(320.0, 0.0), |ui| { ui.set_width(320.0); ui.add(TagInput::new("g-tags", &mut s.tags).placeholder("태그 추가…")); });
    });
    block(ui, "Form · ErrorSummary · SettingRow", &mut |ui| {
        Form::new().show(ui, |ui| {
            ui.add(ErrorSummary::new("입력한 내용을 확인해 주세요").item("이름을 입력해 주세요", Id::unique("g-name")).item("이메일 형식이 아니에요", Id::unique("g-email")));
            FormSection::new("알림").description("받을 알림을 고르세요.").settings(true).show(ui, |ui| {
                SettingRow::new("새 파일 알림").description("내 폴더에 파일이 올라오면 알려 드려요").show(ui, |ui| ui.add(Switch::without_label(&mut s.notify, "새 파일 알림")));
                SettingRow::new("주간 요약 메일").description("매주 월요일 오전 9시").show(ui, |ui| ui.add(Switch::without_label(&mut s.weekly, "주간 요약 메일")));
                SettingRow::new("최대 업로드 크기").description("파일 하나당 올릴 수 있는 크기").last(true).show(ui, |ui| {
                    ui.add(Slider::new(&mut s.size, 0.0..=100.0).width(200.0).show_value(true).format(|v| format!("{v:.0} MB")))
                });
            });
            FormSection::new("위험 구역").show(ui, |ui| {
                SettingRow::new("워크스페이스 삭제").description("모든 폴더와 파일이 영구적으로 삭제돼요").last(true).show(ui, |ui| ui.add(Button::new("삭제").danger().size(Size::Sm)));
            });
        });
    });
    ui.data_mut(|d| d.insert_temp(id, s));
}
