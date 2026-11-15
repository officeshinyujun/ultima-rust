//! SegmentedControl (Figma: Segment · Segmented Control) — 바깥 radius/lg 12 − 패딩 4 = 안쪽 radius/md 8
use egui::{pos2, vec2, Align2, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, shadow as sh, typography as ty};

use crate::button::{paint_focus_ring, Size};
use crate::text::galley;
use crate::theme::{col, colors, icon_font, paint_shadow, radius};
use crate::util::fade;

/// 2–4개 중 하나 고르기. 바깥 bg/canvas + border/subtle, 선택 = surface-3 + Shadow/100
#[must_use = "ui.add(…)로 그려야 해요"]
pub struct SegmentedControl<'a, T: PartialEq + Clone> {
    value: &'a mut T,
    options: Vec<(T, String, Option<char>)>,
    size: Size,
    full_width: bool,
}

impl<'a, T: PartialEq + Clone> SegmentedControl<'a, T> {
    pub fn new(value: &'a mut T, options: impl IntoIterator<Item = (T, impl Into<String>)>) -> Self {
        Self { value, options: options.into_iter().map(|(v, l)| (v, l.into(), None)).collect(), size: Size::Md, full_width: false }
    }
    /// 항목마다 아이콘 (옵션 순서대로)
    pub fn icons(mut self, icons: &[char]) -> Self {
        for (o, ic) in self.options.iter_mut().zip(icons) { o.2 = Some(*ic); }
        self
    }
    /// md 32 · sm 28
    pub fn size(mut self, s: Size) -> Self { self.size = s; self }
    /// 부모 폭 채우기 (항목 폭 같게)
    pub fn full_width(mut self, on: bool) -> Self { self.full_width = on; self }
}

impl<T: PartialEq + Clone> Widget for SegmentedControl<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let h = if self.size == Size::Sm { fd::SIZE_CONTROL_SM } else { fd::SIZE_CONTROL_MD };
        let galleys: Vec<_> = self.options.iter().map(|(_, l, _)| galley(ui, l, ty::B4)).collect();
        let widths: Vec<f32> = galleys.iter().zip(&self.options).map(|(g, o)| 32.0 + g.size().x + if o.2.is_some() { 22.0 } else { 0.0 }).collect();
        let n = self.options.len() as f32;
        let natural = widths.iter().sum::<f32>() + 4.0 * (n - 1.0).max(0.0) + 10.0;
        let total = if self.full_width { ui.available_width() } else { natural };
        let enabled = ui.is_enabled();
        let (rect, mut resp) = ui.allocate_exact_size(vec2(total, h + 10.0), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(Role::RadioGroup, enabled, ""));
        let p = ui.painter().clone();
        p.rect(rect, radius(fd::RADIUS_LG), col(c.bg_canvas), Stroke::new(1.0, col(c.border_subtle)), StrokeKind::Inside);
        let each = (total - 10.0 - 4.0 * (n - 1.0).max(0.0)) / n.max(1.0);
        let mut x = rect.left() + 5.0;
        let mut changed = false;
        for (i, ((v, label, icon), g)) in self.options.iter().zip(galleys).enumerate() {
            let w = if self.full_width { each } else { widths[i] };
            let r = Rect::from_min_size(pos2(x, rect.top() + 5.0), vec2(w, h));
            let id = resp.id.with(i);
            let ir = ui.interact(r, id, if enabled { Sense::click() } else { Sense::hover() });
            let selected = *v == *self.value;
            ir.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, selected, label));
            if ir.clicked() && !selected {
                *self.value = v.clone();
                changed = true;
            }
            let rr = radius(fd::RADIUS_MD);
            if selected {
                paint_shadow(&p, r, rr, sh::S100);
                p.rect_filled(r, rr, col(c.bg_surface_3));
            }
            let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
            let fg = fade(col(if selected || (enabled && ir.hovered()) { c.text_primary } else { c.text_secondary }), a);
            let content_w = g.size().x + if icon.is_some() { 22.0 } else { 0.0 };
            let mut cx = r.center().x - content_w / 2.0;
            if let Some(ic) = icon {
                p.text(pos2(cx + 8.0, r.center().y), Align2::CENTER_CENTER, *ic, icon_font(fd::SIZE_ICON_SM), fg);
                cx += 22.0;
            }
            p.galley(pos2(cx, r.center().y - g.size().y / 2.0), g, fg);
            if ir.has_focus() { paint_focus_ring(ui, r, rr); }
            if enabled { ir.on_hover_cursor(egui::CursorIcon::PointingHand); }
            x += w + 4.0;
        }
        if changed { resp.mark_changed(); }
        resp
    }
}
