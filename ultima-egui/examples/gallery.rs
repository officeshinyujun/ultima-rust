//! `cargo run -p ultima-egui --example gallery`
mod gallery_ui;

use ultima_egui::Theme;

fn main() -> eframe::Result {
    eframe::run_native(
        "Ultima · egui",
        eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 800.0]), ..Default::default() },
        Box::new(|cc| {
            ultima_egui::install(&cc.egui_ctx);
            ultima_egui::set_theme(&cc.egui_ctx, Theme::Dark);
            Ok(Box::new(App))
        }),
    )
}

struct App;
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::Frame::new().fill(ultima_egui::col(ultima_egui::colors(&ctx).bg_canvas)).inner_margin(24).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            let dark = ultima_egui::theme(&ctx) == Theme::Dark;
            if ui.add(ultima_egui::Button::new(if dark { "라이트로" } else { "다크로" }).secondary().size(ultima_egui::Size::Sm)).clicked() {
                ultima_egui::set_theme(&ctx, if dark { Theme::Light } else { Theme::Dark });
            }
            ui.add_space(16.0);
            egui::ScrollArea::vertical().show(ui, gallery_ui::gallery);
        });
    }
}
