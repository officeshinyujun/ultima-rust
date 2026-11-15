//! 스냅샷 공용: 갤러리 일부를 오프스크린(wgpu)으로 그려 target/ultima-snapshots/<name>-{dark,light}.png 로 저장
#![allow(dead_code)]
use egui_kittest::Harness;
use ultima_egui::Theme;

pub fn shoot(name: &str, size: (f32, f32), mut ui_fn: impl FnMut(&mut egui::Ui) + Clone + 'static) {
    for theme in [Theme::Dark, Theme::Light] {
        let mut first = true;
        let mut f = ui_fn.clone();
        let mut harness = Harness::builder().with_size(egui::vec2(size.0, size.1)).with_pixels_per_point(1.5).build_ui(move |ui| {
            if first {
                ultima_egui::install(ui.ctx());
                first = false;
            }
            ultima_egui::set_theme(ui.ctx(), theme);
            egui::Frame::new().fill(ultima_egui::col(theme.colors().bg_canvas)).inner_margin(24).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                f(ui);
            });
        });
        harness.run_steps(4);
        let img = harness.render().expect("render");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/ultima-snapshots");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{name}-{}.png", theme.as_str()));
        img.save(&path).unwrap();
        println!("snapshot: {}", path.display());
    }
    let _ = &mut ui_fn;
}
