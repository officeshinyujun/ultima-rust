use egui::{Color32, Painter, Pos2, Stroke};

/// 불투명도 곱하기 (비활성 0.4 등)
pub fn fade(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a)
}

/// 원호 스피너 (Spinner · 로딩 버튼). `t`는 초 단위 시간
pub fn paint_spinner(painter: &Painter, center: Pos2, radius: f32, width: f32, track: Color32, color: Color32, t: f64) {
    painter.circle_stroke(center, radius, Stroke::new(width, track));
    let start = (t * std::f64::consts::TAU / 0.8) as f32;
    let n = 24;
    let sweep = std::f32::consts::PI * 0.6;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = start + sweep * i as f32 / n as f32;
            Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect();
    painter.add(egui::Shape::line(pts, Stroke::new(width, color)));
}

/// 단축키를 보이는 글자로 (웹 formatHotkey와 같음): 맥 "⌘K" · "⇧⌘F", 그 외 "Ctrl+K" · "Ctrl+Shift+F".
/// ⌘ 같은 기호는 [`key_job`]이 아이콘으로 그린다
pub fn format_hotkey(ctx: &egui::Context, sc: &egui::KeyboardShortcut) -> String {
    let mac = ctx.os().is_mac();
    sc.format(if mac { &egui::ModifierNames::SYMBOLS } else { &egui::ModifierNames::NAMES }, mac)
}

/// 단축키 글자를 LayoutJob으로. Wanted Sans에 없는 ⌘ ⇧ ⌥ ⌃ ↵ ↑ ↓ ← → 는 lucide 아이콘으로 바꿔 그린다
/// (Kbd · 메뉴 단축키 · 명령 메뉴 힌트 공용)
pub fn key_job(text: &str, font_id: egui::FontId, color: Color32) -> egui::text::LayoutJob {
    use crate::icons as ic;
    let mut job = egui::text::LayoutJob::default();
    let icon = |ch: char| -> Option<char> {
        Some(match ch {
            '⌘' => ic::COMMAND,
            '⇧' => ic::ARROW_BIG_UP,
            '⌥' => ic::OPTION,
            '⌃' => ic::CHEVRON_UP,
            '↵' | '⏎' => ic::CORNER_DOWN_LEFT,
            '↑' => ic::ARROW_UP,
            '↓' => ic::ARROW_DOWN,
            '←' => ic::ARROW_LEFT,
            '→' => ic::ARROW_RIGHT,
            _ => return None,
        })
    };
    let mut buf = String::new();
    let flush = |job: &mut egui::text::LayoutJob, buf: &mut String| {
        if !buf.is_empty() {
            job.append(buf, 0.0, egui::TextFormat::simple(font_id.clone(), color));
            buf.clear();
        }
    };
    for ch in text.chars() {
        if let Some(i) = icon(ch) {
            flush(&mut job, &mut buf);
            let mut f = egui::TextFormat::simple(crate::theme::icon_font(font_id.size), color);
            f.valign = egui::Align::Center;
            job.append(&i.to_string(), 0.0, f);
        } else {
            buf.push(ch);
        }
    }
    flush(&mut job, &mut buf);
    job
}

/// 정해진 사각형 안에 위젯을 그리되, 부모 레이아웃 커서는 건드리지 않는다
/// (`ui.put`은 가로 레이아웃에서 커서를 그 사각형 뒤로 옮겨 다음 위젯이 겹친다)
pub fn place<R>(ui: &mut egui::Ui, rect: egui::Rect, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    add(&mut child)
}
