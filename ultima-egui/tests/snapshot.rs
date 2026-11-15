//! `cargo test -p ultima-egui --test snapshot -- --nocapture` → target/ultima-snapshots/*.png
#[path = "../examples/gallery_ui/mod.rs"]
mod gallery_ui;
mod common;

#[test]
fn base() {
    common::shoot("base", (960.0, 400.0), gallery_ui::gallery_base);
}
