//! Table (Figma: Table · Header Cell · Row) — 바깥 radius/lg + border/subtle, 머리 40 · 행 48, 패딩 0 16
use egui::{pos2, vec2, Align, Id, Layout, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{galley, hline, paint_icon};
use crate::button::{hover_fill, paint_focus_ring};
use crate::theme::{col, colors, font, radius};

/// 정렬 방향
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

/// 칸 정렬
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CellAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// 열 정의
#[derive(Clone, Debug)]
pub struct Column {
    pub title: String,
    /// 고정 폭 (None = 남은 폭을 나눠 가짐)
    pub width: Option<f32>,
    pub align: CellAlign,
    pub sortable: bool,
}

impl Column {
    pub fn new(title: impl Into<String>) -> Self { Self { title: title.into(), width: None, align: CellAlign::Left, sortable: false } }
    pub fn width(mut self, w: f32) -> Self { self.width = Some(w); self }
    pub fn align(mut self, a: CellAlign) -> Self { self.align = a; self }
    pub fn sortable(mut self, on: bool) -> Self { self.sortable = on; self }
}

/// [`Table::show`] 결과
pub struct TableResponse {
    pub response: Response,
    /// 이번 프레임에 눌린 행
    pub clicked_row: Option<usize>,
    /// 정렬이 바뀌었는지 (데이터를 다시 정렬하세요)
    pub sort_changed: bool,
}

/// 표. 칸 내용은 `cell(ui, row, col)`로 그린다 (기본 글자 B3 text/primary).
///
/// ```ignore
/// Table::new("files", cols, rows.len()).sort(&mut sort).selected(&mut sel).show(ui, |ui, r, c| { ui.label(&rows[r][c]); });
/// ```
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct Table<'a> {
    id: Id,
    columns: Vec<Column>,
    rows: usize,
    sort: Option<&'a mut Option<(usize, SortDirection)>>,
    selected: Option<&'a mut Option<usize>>,
}

impl<'a> Table<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, columns: Vec<Column>, rows: usize) -> Self {
        Self { id: Id::unique(("ult-table", id_salt)), columns, rows, sort: None, selected: None }
    }
    /// 정렬 상태 (열 번호, 방향). 머리를 누르면 오름 → 내림 → 오름 …
    pub fn sort(mut self, sort: &'a mut Option<(usize, SortDirection)>) -> Self { self.sort = Some(sort); self }
    /// 선택 행 (누르면 바뀜)
    pub fn selected(mut self, sel: &'a mut Option<usize>) -> Self { self.selected = Some(sel); self }

    pub fn show(mut self, ui: &mut Ui, mut cell: impl FnMut(&mut Ui, usize, usize)) -> TableResponse {
        let c = colors(ui.ctx());
        let w = ui.available_width();
        let (hh, rh) = (40.0, 48.0);
        let total_h = hh + self.rows as f32 * rh;
        let (outer, response) = ui.allocate_exact_size(vec2(w, total_h), Sense::hover());
        let rr = radius(fd::RADIUS_LG);
        let p = ui.painter().clone();
        p.rect_filled(outer, rr, col(c.bg_surface_1));
        // 열 폭
        let fixed: f32 = self.columns.iter().filter_map(|c| c.width).sum();
        let fills = self.columns.iter().filter(|c| c.width.is_none()).count().max(1) as f32;
        let fill_w = ((w - fixed) / fills).max(40.0);
        let mut xs = Vec::with_capacity(self.columns.len());
        let mut x = outer.left();
        for col_ in &self.columns { let cw = col_.width.unwrap_or(fill_w); xs.push((x, cw)); x += cw; }

        // 머리
        let mut sort_changed = false;
        let cur = self.sort.as_deref().copied().flatten();
        for (ci, column) in self.columns.iter().enumerate() {
            let (cx0, cw) = xs[ci];
            let hr = Rect::from_min_size(pos2(cx0, outer.top()), vec2(cw, hh));
            let sorted = cur.filter(|(k, _)| *k == ci).map(|(_, d)| d);
            let g = galley(ui, &column.title, font(ty::B3));
            let icon_w = if sorted.is_some() { 4.0 + 14.0 } else { 0.0 };
            let content_w = g.size().x + icon_w;
            let tx = match column.align {
                CellAlign::Left => hr.left() + 16.0,
                CellAlign::Right => hr.right() - 16.0 - content_w,
                CellAlign::Center => hr.center().x - content_w / 2.0,
            };
            let fg = if sorted.is_some() { col(c.text_primary) } else { col(c.text_secondary) };
            p.galley(pos2(tx, hr.center().y - g.size().y / 2.0), g.clone(), fg);
            if let Some(d) = sorted {
                let ic = if d == SortDirection::Asc { crate::icons::ARROW_UP } else { crate::icons::ARROW_DOWN };
                paint_icon(&p, pos2(tx + g.size().x + 4.0 + 7.0, hr.center().y), ic, 14.0, col(c.icon_secondary));
            }
            if column.sortable && self.sort.is_some() {
                let btn = Rect::from_min_size(pos2(tx, hr.center().y - 10.0), vec2(content_w.max(10.0), 20.0));
                let r = ui.interact(btn, self.id.with(("th", ci)), Sense::click());
                r.widget_info(|| WidgetInfo::labeled(Role::ColumnHeader, true, &column.title));
                if r.clicked() {
                    let next = match sorted { Some(SortDirection::Asc) => SortDirection::Desc, _ => SortDirection::Asc };
                    if let Some(s) = self.sort.as_deref_mut() { *s = Some((ci, next)); }
                    sort_changed = true;
                }
                if r.has_focus() { paint_focus_ring(ui, btn, radius(fd::RADIUS_XS)); }
                r.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        }
        hline(&p, outer.left(), outer.right(), outer.top() + hh - 1.0, col(c.border_subtle));

        // 행
        let mut clicked_row = None;
        let sel = self.selected.as_deref().copied().flatten();
        for r_i in 0..self.rows {
            let row = Rect::from_min_size(pos2(outer.left(), outer.top() + hh + r_i as f32 * rh), vec2(w, rh));
            let rresp = ui.interact(row, self.id.with(("row", r_i)), if self.selected.is_some() { Sense::click() } else { Sense::hover() });
            let is_sel = sel == Some(r_i);
            let last = r_i + 1 == self.rows;
            let bg_rect = if last { row } else { row };
            let corner = if last { egui::CornerRadius { nw: 0, ne: 0, sw: rr.sw, se: rr.se } } else { egui::CornerRadius::ZERO };
            if is_sel { p.rect_filled(bg_rect, corner, col(c.state_selected)); } else if rresp.hovered() || ui.rect_contains_pointer(row) { p.rect_filled(bg_rect, corner, hover_fill(ui)); }
            if rresp.clicked() { clicked_row = Some(r_i); if let Some(s) = self.selected.as_deref_mut() { *s = Some(r_i); } }
            if !last { hline(&p, outer.left(), outer.right(), row.bottom() - 1.0, col(c.border_subtle)); }
            for (ci, column) in self.columns.iter().enumerate() {
                let (cx0, cw) = xs[ci];
                let cr = Rect::from_min_size(pos2(cx0 + 16.0, row.top()), vec2((cw - 32.0).max(0.0), rh));
                let layout = match column.align {
                    CellAlign::Left => Layout::left_to_right(Align::Center),
                    CellAlign::Right => Layout::right_to_left(Align::Center),
                    CellAlign::Center => Layout::centered_and_justified(egui::Direction::LeftToRight),
                };
                let mut child = ui.new_child(UiBuilder::new().max_rect(cr).layout(layout).id_salt(("cell", r_i, ci)));
                child.set_clip_rect(cr.intersect(ui.clip_rect()));
                child.visuals_mut().override_text_color = Some(col(c.text_primary));
                child.style_mut().override_font_id = Some(font(ty::B3));
                cell(&mut child, r_i, ci);
            }
        }
        p.rect_stroke(outer, rr, Stroke::new(fd::BORDER_WIDTH_DEFAULT, col(c.border_subtle)), StrokeKind::Inside);
        TableResponse { response, clicked_row, sort_changed }
    }
}
