//! Resizable panels (Figma: Resizable · Resize Handle) — 패널 크기는 %, 손잡이를 끌거나 키보드로 조절
use egui::{pos2, vec2, Id, Key, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo};

use crate::theme::{col, colors};

/// 나란히 놓인 패널들. 손잡이: 보이는 선 1px border/subtle, 잡는 영역 8, hover · 드래그 · 포커스 = 2px border/focus.
/// 키보드: 손잡이 포커스 후 ← → (세로는 ↑ ↓) 2%씩, Home/End = 앞 패널 min/max. 더블클릭 = 기본 크기.
///
/// ```ignore
/// let mut sizes = vec![22.0, 38.0, 40.0];
/// Resizable::horizontal("kb", &mut sizes).limits([(15.0, 35.0), (25.0, 60.0), (20.0, 55.0)]).height(320.0).show(ui, |ui, i| { … });
/// ```
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct Resizable<'a> {
    id: Id,
    sizes: &'a mut Vec<f32>,
    limits: Vec<(f32, f32)>,
    defaults: Option<Vec<f32>>,
    vertical: bool,
    cross: Option<f32>,
}

/// [`Resizable::show`] 결과
pub struct ResizableResponse {
    pub response: Response,
    /// 이번 프레임에 크기가 바뀌었는지
    pub changed: bool,
}

impl<'a> Resizable<'a> {
    /// 가로로 나란히 (손잡이는 세로선)
    pub fn horizontal(id_salt: impl std::hash::Hash + std::fmt::Debug, sizes: &'a mut Vec<f32>) -> Self {
        Self { id: Id::unique(("ult-resizable", id_salt)), sizes, limits: vec![], defaults: None, vertical: false, cross: None }
    }
    /// 세로로 쌓기 (손잡이는 가로선)
    pub fn vertical(id_salt: impl std::hash::Hash + std::fmt::Debug, sizes: &'a mut Vec<f32>) -> Self {
        Self { vertical: true, ..Self::horizontal(id_salt, sizes) }
    }
    /// 패널별 (min, max) %
    pub fn limits(mut self, l: impl IntoIterator<Item = (f32, f32)>) -> Self { self.limits = l.into_iter().collect(); self }
    /// 더블클릭으로 돌아갈 기본 크기 (기본: 처음 받은 크기)
    pub fn defaults(mut self, d: impl IntoIterator<Item = f32>) -> Self { self.defaults = Some(d.into_iter().collect()); self }
    /// 가로면 높이, 세로면 폭 (기본: 남은 공간)
    pub fn height(mut self, h: f32) -> Self { self.cross = Some(h); self }
    pub fn width(self, w: f32) -> Self { self.height(w) }

    pub fn show(self, ui: &mut Ui, mut panel: impl FnMut(&mut Ui, usize)) -> ResizableResponse {
        let Resizable { id, sizes, limits, defaults: given_defaults, vertical, cross } = self;
        let limit = |i: usize| limits.get(i).copied().unwrap_or((5.0, 95.0));
        let c = colors(ui.ctx());
        let n = sizes.len();
        let avail = ui.available_size();
        let size = if vertical { vec2(cross.unwrap_or(avail.x), avail.y.max(1.0)) } else { vec2(avail.x, cross.unwrap_or(avail.y)) };
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let total = if vertical { rect.height() } else { rect.width() };
        let defaults: Vec<f32> = match &given_defaults {
            Some(d) => d.clone(),
            None => ui.data_mut(|d| d.get_temp_mut_or_insert_with(id.with("defaults"), || sizes.clone()).clone()),
        };
        let mut changed = false;

        // 경계 위치
        let along = |r: &Rect| if vertical { r.top() } else { r.left() };
        let mut edges = Vec::with_capacity(n + 1);
        let mut acc = along(&rect);
        edges.push(acc);
        for s in sizes.iter() {
            acc += s / 100.0 * total;
            edges.push(acc);
        }

        // 패널
        for i in 0..n {
            let pr = if vertical {
                Rect::from_min_max(pos2(rect.left(), edges[i]), pos2(rect.right(), edges[i + 1]))
            } else {
                Rect::from_min_max(pos2(edges[i], rect.top()), pos2(edges[i + 1], rect.bottom()))
            };
            let mut child = ui.new_child(UiBuilder::new().max_rect(pr).id_salt(("panel", i)));
            child.set_clip_rect(pr.intersect(ui.clip_rect()));
            panel(&mut child, i);
        }

        // 손잡이
        for i in 0..n.saturating_sub(1) {
            let e = edges[i + 1];
            let hit = if vertical {
                Rect::from_center_size(pos2(rect.center().x, e), vec2(rect.width(), 8.0))
            } else {
                Rect::from_center_size(pos2(e, rect.center().y), vec2(8.0, rect.height()))
            };
            let hid = id.with(("handle", i));
            let r = ui.interact(hit, hid, Sense::click_and_drag());
            let (a, b) = (sizes[i], sizes[i + 1]);
            let (amin, amax) = limit(i);
            let (bmin, bmax) = limit(i + 1);
            let lo = (amin - a).max(b - bmax);
            let hi = (amax - a).min(b - bmin);
            let apply = |dp: f32, sizes: &mut Vec<f32>| -> bool {
                let dp = dp.clamp(lo, hi);
                if dp.abs() > f32::EPSILON {
                    sizes[i] = a + dp;
                    sizes[i + 1] = b - dp;
                    return true;
                }
                false
            };
            let name = crate::strings(ui.ctx()).resize.clone();
            r.widget_info(|| {
                let mut wi = WidgetInfo::labeled(Role::Splitter, true, &name);
                wi.value = Some(a as f64);
                wi
            });
            if r.dragged() {
                let d = r.drag_delta();
                let px = if vertical { d.y } else { d.x };
                changed |= apply(px / total * 100.0, sizes);
            }
            if r.double_clicked() {
                if let (Some(da), Some(db)) = (defaults.get(i), defaults.get(i + 1)) {
                    let sum = a + b;
                    let k = sum / (da + db);
                    sizes[i] = da * k;
                    sizes[i + 1] = db * k;
                    changed = true;
                }
            }
            if r.clicked() || r.drag_started() { r.request_focus(); }
            if r.has_focus() {
                let (dec, inc) = if vertical { (Key::ArrowUp, Key::ArrowDown) } else { (Key::ArrowLeft, Key::ArrowRight) };
                ui.memory_mut(|m| m.set_focus_lock_filter(hid, egui::EventFilter { horizontal_arrows: !vertical, vertical_arrows: vertical, tab: false, escape: false }));
                let (mut dp, mut home, mut end) = (0.0, false, false);
                ui.input_mut(|inp| {
                    if inp.consume_key(egui::Modifiers::NONE, dec) { dp -= 2.0; }
                    if inp.consume_key(egui::Modifiers::NONE, inc) { dp += 2.0; }
                    if inp.consume_key(egui::Modifiers::NONE, Key::Home) { home = true; }
                    if inp.consume_key(egui::Modifiers::NONE, Key::End) { end = true; }
                });
                if home { changed |= apply(amin - a, sizes); } else if end { changed |= apply(amax - a, sizes); } else if dp != 0.0 { changed |= apply(dp, sizes); }
            }
            let hot = r.hovered() || r.dragged() || r.has_focus();
            let e = if vertical { rect.top() } else { rect.left() } + sizes[..=i].iter().sum::<f32>() / 100.0 * total;
            let p = ui.painter();
            if vertical {
                let (w, color) = if hot { (2.0, c.border_focus) } else { (1.0, c.border_subtle) };
                p.hline(rect.x_range(), e, Stroke::new(w, col(color)));
            } else {
                let (w, color) = if hot { (2.0, c.border_focus) } else { (1.0, c.border_subtle) };
                p.vline(e, rect.y_range(), Stroke::new(w, col(color)));
            }
            if r.hovered() || r.dragged() {
                ui.ctx().set_cursor_icon(if vertical { egui::CursorIcon::ResizeVertical } else { egui::CursorIcon::ResizeHorizontal });
            }
        }
        ResizableResponse { response, changed }
    }
}
