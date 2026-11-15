//! B 묶음(내비게이션 · 데이터 · 폼) 공용 그리기 도우미 — 크레이트 내부용
use std::sync::Arc;

use egui::{pos2, vec2, Align2, Color32, FontId, Galley, Painter, Pos2, Rect, Shape, Stroke, Ui};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::theme::{col, colors, font, icon_font, radius};

/// 한 줄 텍스트 galley (색은 그릴 때 정한다)
pub(crate) fn galley(ui: &Ui, text: impl Into<String>, f: FontId) -> Arc<Galley> {
    ui.painter().layout_no_wrap(text.into(), f, Color32::PLACEHOLDER)
}

/// 폭에 맞춰 줄바꿈하는 galley
pub(crate) fn galley_wrap(ui: &Ui, text: impl Into<String>, f: FontId, width: f32) -> Arc<Galley> {
    ui.painter().layout(text.into(), f, Color32::PLACEHOLDER, width)
}

/// galley를 왼쪽 · 세로 가운데에 그린다. 폭이 넘치면 말줄임(…) 대신 잘라 그린다.
pub(crate) fn paint_galley_left(painter: &Painter, x: f32, cy: f32, g: Arc<Galley>, color: Color32, max_w: f32) {
    let pos = pos2(x, cy - g.size().y / 2.0);
    if g.size().x > max_w + 0.5 {
        let clip = Rect::from_min_size(pos2(x, cy - 100.0), vec2(max_w.max(0.0), 200.0));
        painter.with_clip_rect(clip.intersect(painter.clip_rect())).galley(pos, g, color);
    } else {
        painter.galley(pos, g, color);
    }
}

/// 아이콘(lucide) 하나를 가운데에
pub(crate) fn paint_icon(painter: &Painter, center: Pos2, icon: char, size: f32, color: Color32) {
    painter.text(center, Align2::CENTER_CENTER, icon, icon_font(size), color);
}

/// 아이콘 선 두께: 16px = 1.25 (크기 비례, 최소 1) — web/Figma와 같은 규칙
pub(crate) fn icon_stroke(size: f32) -> f32 {
    (1.25 * size / 16.0).max(1.0)
}

/// chevron(아래 방향)을 선으로 — `turn` 0 = 아래, 1 = 위(180°). 회전 애니메이션용
pub(crate) fn paint_chevron(painter: &Painter, center: Pos2, size: f32, turn: f32, color: Color32) {
    let s = size / 24.0;
    let a = std::f32::consts::PI * turn;
    let (sin, cos) = a.sin_cos();
    let rot = |x: f32, y: f32| pos2(center.x + (x * cos - y * sin) * s, center.y + (x * sin + y * cos) * s);
    let pts = vec![rot(-6.0, -3.0), rot(0.0, 3.0), rot(6.0, -3.0)];
    painter.add(Shape::line(pts, Stroke::new(icon_stroke(size), color)));
}

/// Tag (neutral, 24 · 패딩 8 · radius sm · C2) — 지우기 단추 포함. 돌려주는 값: (전체 rect, 지우기 rect)
pub(crate) fn tag_size(ui: &Ui, label: &str, removable: bool) -> egui::Vec2 {
    let g = galley(ui, label, font(ty::C2));
    let mut w = 16.0 + g.size().x;
    if removable { w += 4.0 + 12.0 - 2.0; }
    vec2(w, fd::SIZE_CONTROL_XS)
}

pub(crate) fn paint_tag(ui: &Ui, rect: Rect, label: &str, removable: bool, remove_hovered: bool) -> Option<Rect> {
    let c = colors(ui.ctx());
    let p = ui.painter();
    p.rect_filled(rect, radius(fd::RADIUS_SM), col(c.bg_surface_3));
    let g = galley(ui, label, font(ty::C2));
    let fg = col(c.text_secondary);
    p.galley(pos2(rect.left() + 8.0, rect.center().y - g.size().y / 2.0), g.clone(), fg);
    if removable {
        let x = rect.left() + 8.0 + g.size().x + 4.0;
        let r = Rect::from_min_size(pos2(x, rect.center().y - 6.0), vec2(12.0, 12.0));
        let a = if remove_hovered { 1.0 } else { 0.8 };
        paint_icon(p, r.center(), crate::icons::X, 12.0, fg.gamma_multiply(a));
        return Some(r);
    }
    None
}

/// 한쪽 테두리 1px
pub(crate) fn hline(painter: &Painter, x0: f32, x1: f32, y: f32, color: Color32) {
    painter.line_segment([pos2(x0, y + 0.5), pos2(x1, y + 0.5)], Stroke::new(fd::BORDER_WIDTH_DEFAULT, color));
}
pub(crate) fn vline(painter: &Painter, x: f32, y0: f32, y1: f32, color: Color32) {
    painter.line_segment([pos2(x + 0.5, y0), pos2(x + 0.5, y1)], Stroke::new(fd::BORDER_WIDTH_DEFAULT, color));
}
