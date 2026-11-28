//! AGENTS.md의 사용 예시가 그대로 컴파일 · 실행되는지 지킨다
use ultima_egui::prelude::*;
#[test]
fn agents_md_example_compiles() {
    let ctx = egui::Context::default();
    ultima_egui::install(&ctx);
    ultima_egui::set_theme(&ctx, Theme::Dark);
    let (mut name, mut email, mut folder, mut size, mut tab, mut open) = (String::new(), String::new(), 0usize, 50.0f32, 0usize, false);
    let (mut x, mut q, mut show_diag, mut accent) = (0.0f64, String::new(), true, egui::Color32::RED);
    let mut out = ctx.run_ui(Default::default(), |ui| {
        let ctx = ui.ctx().clone();
        if ui.add(Button::new("업로드").secondary().leading_icon(icons::UPLOAD)).clicked() {}
        Field::new("이름").required().show(ui, |ui| ui.add(TextInput::new(&mut name).hint("홍길동")));
        Field::new("이메일").required().error(Some("이메일 형식이 아니에요")).show(ui, |ui| ui.add(TextInput::new(&mut email)));
        ui.add(Select::new("folder", &mut folder, [(0, "General Knowledge"), (1, "Onboarding")]));
        ui.add(Slider::new(&mut size, 0.0..=100.0).show_value(true).format(|v| format!("{v:.0} MB")));
        Tabs::new("tabs", &mut tab).tab("전체").tab(Tab::new("공유됨").count(3)).show(ui);
        let r = ui.add(Button::new("정렬").secondary().trailing_icon(icons::CHEVRON_DOWN));
        dropdown_menu(&r, 220.0, |ui| { ui.add(MenuItem::new("이름순")); menu_separator(ui); ui.add(MenuItem::new("삭제").danger()); });
        ultima_egui::set_strings(&ctx, Strings::english());
        ui.add(DragValue::new(&mut x).prefix("X").step(0.25));
        let search = egui::Id::unique("app.search");
        ui.add(SearchInput::new(&mut q).id(search));
        ui.add(TextInput::new(&mut name).filled(false));
        ui.add(Button::new("취소").secondary().background(ultima_egui::col(ultima_egui::colors(&ctx).bg_surface_2)));
        ui.add(Button::new("보관").soft());
        Window::new("diag", "진단").open(&mut show_diag).resizable(true).footer(|ui| { ui.add(Button::new("닫기")); }).show(&ctx, |ui| { ui.label("…"); });
        dropdown_menu(&r, 220.0, |ui| { sub_menu(ui, "가져오기", Some(icons::IMPORT), |ui| { ui.add(MenuItem::new("OBJ")); }); });
        ui.add(ColorPicker::new(&mut accent).swatches(&[egui::Color32::RED]));
        Dialog::new("confirm", "폴더를 삭제할까요?").description("되돌릴 수 없어요.").show(&ctx, &mut open, |ui| {
            dialog_footer(ui, |ui| { ui.add(Button::new("삭제").danger()); ui.add(Button::new("취소").secondary()); });
        });
        toast(&ctx, Toast::success("파일 3개를 올렸어요").action("실행 취소", || {}));
        ultima_egui::show_toasts(&ctx);
    });
    out.textures_delta.clear();
}
