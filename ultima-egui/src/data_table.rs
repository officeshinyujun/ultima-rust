//! Data Table (Figma: Data Table) — Table 위에 선택 열 · 행 메뉴 · 툴바(검색 · 열 보이기) · 일괄 작업 바 · 페이지 푸터
use egui::{pos2, vec2, Align, Align2, CornerRadius, Id, Layout, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{galley, hline, paint_icon};
use crate::button::{hover_fill, paint_focus_ring, Button, IconButton, Size};
use crate::choice::Checkbox;
use crate::field::TextInput;
use crate::overlay::{dropdown_menu, MenuItem};
use crate::pagination::Pagination;
use crate::table::{CellAlign, Column, SortDirection};
use crate::theme::{col, colors, font, icon_font, radius};

/// 일괄 작업 버튼 (선택이 1개 이상일 때 툴바 자리에)
#[derive(Clone, Debug)]
pub struct BatchAction {
    pub label: String,
    pub icon: Option<char>,
    pub danger: bool,
}

impl BatchAction {
    pub fn new(label: impl Into<String>) -> Self { Self { label: label.into(), icon: None, danger: false } }
    pub fn icon(mut self, i: char) -> Self { self.icon = Some(i); self }
    /// 지우기처럼 되돌리기 어려운 작업 — Danger sm
    pub fn danger(mut self) -> Self { self.danger = true; self }
}

/// [`DataTable::show`] 결과
pub struct DataTableResponse {
    pub response: Response,
    /// 눌린 일괄 작업 번호 ([`DataTable::batch_action`] 넣은 순서)
    pub batch_action: Option<usize>,
    /// 눌린 행 (칸 안 버튼 · 체크박스 제외)
    pub clicked_row: Option<usize>,
    /// 정렬이 바뀌었는지 (데이터를 다시 정렬하세요)
    pub sort_changed: bool,
    /// 검색어가 바뀌었는지 (데이터를 다시 거르세요)
    pub search_changed: bool,
    /// 페이지가 바뀌었는지
    pub page_changed: bool,
}

type RowMenu<'a> = Box<dyn FnMut(&mut Ui, usize) + 'a>;

/// 데이터 표 (Figma: Data Table). 칸 내용은 `cell(ui, row, col)` (기본 글자 B3 text/primary).
///
/// ```ignore
/// let r = DataTable::new("files", cols, rows.len())
///     .selection(&mut selected).sort(&mut sort).search(&mut query, "파일 검색").visible_columns(&mut visible)
///     .batch_action(BatchAction::new("이동").icon(icons::FOLDER_INPUT))
///     .batch_action(BatchAction::new("삭제").icon(icons::TRASH_2).danger())
///     .row_menu(|ui, row| { ui.add(MenuItem::new("열기")); })
///     .pagination(&mut page, 5, 42, 10)
///     .show(ui, |ui, r, c| { ui.label(&rows[r][c]); });
/// ```
#[must_use = "show(ui, …)로 그려야 해요"]
pub struct DataTable<'a> {
    id: Id,
    columns: Vec<Column>,
    rows: usize,
    selection: Option<&'a mut Vec<usize>>,
    sort: Option<&'a mut Option<(usize, SortDirection)>>,
    search: Option<(&'a mut String, String)>,
    visible: Option<&'a mut Vec<bool>>,
    batch: Vec<BatchAction>,
    row_menu: Option<RowMenu<'a>>,
    /// (페이지, 페이지 수, (시작, 끝, 전체))
    page: Option<(&'a mut usize, usize, (usize, usize, usize))>,
    empty: Option<(String, String)>,
}

impl<'a> DataTable<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, columns: Vec<Column>, rows: usize) -> Self {
        Self {
            id: Id::unique(("ult-data-table", id_salt)),
            columns,
            rows,
            selection: None,
            sort: None,
            search: None,
            visible: None,
            batch: vec![],
            row_menu: None,
            page: None,
            empty: None,
        }
    }
    /// 선택 열 (맨 앞, 폭 40) — 선택된 행 번호들
    pub fn selection(mut self, sel: &'a mut Vec<usize>) -> Self { self.selection = Some(sel); self }
    /// 정렬 (머리 클릭: 오름 → 내림)
    pub fn sort(mut self, sort: &'a mut Option<(usize, SortDirection)>) -> Self { self.sort = Some(sort); self }
    /// 툴바 왼쪽 검색 (폭 240)
    pub fn search(mut self, query: &'a mut String, hint: impl Into<String>) -> Self { self.search = Some((query, hint.into())); self }
    /// 툴바 오른쪽 "열" 메뉴로 열 보이기/숨기기 (열마다 bool)
    pub fn visible_columns(mut self, v: &'a mut Vec<bool>) -> Self { self.visible = Some(v); self }
    /// 일괄 작업 버튼 (선택이 있을 때)
    pub fn batch_action(mut self, a: BatchAction) -> Self { self.batch.push(a); self }
    /// 행 메뉴 열 (맨 뒤, 폭 48) — 항목은 [`MenuItem`]으로
    pub fn row_menu(mut self, f: impl FnMut(&mut Ui, usize) + 'a) -> Self { self.row_menu = Some(Box::new(f)); self }
    /// 푸터: 왼쪽 "1–10 / 42", 오른쪽 Pagination. `page`는 1부터
    pub fn pagination(mut self, page: &'a mut usize, page_count: usize, total_rows: usize, page_size: usize) -> Self {
        let p = (*page).max(1);
        let start = if total_rows == 0 { 0 } else { (p - 1) * page_size + 1 };
        let end = (p * page_size).min(total_rows);
        self.page = Some((page, page_count, (start, end, total_rows)));
        self
    }
    /// 결과 없을 때 제목 · 설명 (기본: [`Strings::empty_title`](crate::Strings::empty_title) · [`Strings::empty_description`](crate::Strings::empty_description))
    pub fn empty(mut self, title: impl Into<String>, description: impl Into<String>) -> Self { self.empty = Some((title.into(), description.into())); self }

    pub fn show(mut self, ui: &mut Ui, mut cell: impl FnMut(&mut Ui, usize, usize)) -> DataTableResponse {
        let c = colors(ui.ctx());
        let strs = crate::strings(ui.ctx());
        let empty = self.empty.clone().unwrap_or_else(|| (strs.empty_title.clone(), strs.empty_description.clone()));
        let w = ui.available_width();
        let mut out = DataTableResponse { response: ui.allocate_response(vec2(0.0, 0.0), Sense::hover()), batch_action: None, clicked_row: None, sort_changed: false, search_changed: false, page_changed: false };
        let selected_n = self.selection.as_ref().map_or(0, |s| s.len());

        // ── 툴바 · 일괄 작업 바
        if selected_n > 0 && !self.batch.is_empty() {
            // 툴바와 같은 높이 (control md 32) — 선택해도 표가 움직이지 않게
            let (bar, _) = ui.allocate_exact_size(vec2(w, fd::SIZE_CONTROL_MD), Sense::hover());
            ui.painter().rect(bar, radius(fd::RADIUS_MD), col(c.bg_surface_2), Stroke::new(1.0, col(c.border_default)), StrokeKind::Inside);
            let inner = Rect::from_min_max(pos2(bar.left() + 12.0, bar.top()), pos2(bar.right() - 8.0, bar.bottom()));
            let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
            child.spacing_mut().item_spacing = vec2(8.0, 0.0);
            child.label(egui::RichText::new((strs.selected_count)(selected_n)).font(font(ty::B4)).color(col(c.text_primary)));
            for (i, a) in self.batch.iter().enumerate() {
                let mut b = Button::new(&a.label).size(Size::Sm);
                b = if a.danger { b.danger() } else { b.secondary() };
                if let Some(ic) = a.icon { b = b.leading_icon(ic); }
                if child.add(b).clicked() { out.batch_action = Some(i); }
            }
            child.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(Button::new(&strs.clear_selection).ghost().size(Size::Sm)).clicked() {
                    if let Some(s) = self.selection.as_deref_mut() { s.clear(); }
                }
            });
            ui.add_space(12.0);
        } else if self.search.is_some() || self.visible.is_some() {
            let (bar, _) = ui.allocate_exact_size(vec2(w, fd::SIZE_CONTROL_MD), Sense::hover());
            if let Some((q, hint)) = self.search.as_mut() {
                let sr = Rect::from_min_size(bar.min, vec2(240.0_f32.min(w), bar.height()));
                let r = crate::util::place(ui, sr, |ui| ui.add(TextInput::new(q).hint(hint.as_str()).leading_icon(crate::icons::SEARCH).width(sr.width()).id_salt(self.id.with("search"))));
                if r.changed() { out.search_changed = true; }
            }
            if let Some(vis) = self.visible.as_deref_mut() {
                vis.resize(self.columns.len(), true);
                let mut child = ui.new_child(UiBuilder::new().max_rect(bar).layout(Layout::right_to_left(Align::Center)));
                let b = child.add(Button::new(&strs.columns).secondary().size(Size::Sm).leading_icon(crate::icons::COLUMNS_3));
                let cols = &self.columns;
                dropdown_menu(&b, 200.0, |ui| {
                    for (i, column) in cols.iter().enumerate() {
                        let on = vis[i];
                        if ui.add(MenuItem::new(&column.title).selected(on)).clicked() {
                            // 하나는 꼭 남긴다
                            if !on || vis.iter().filter(|v| **v).count() > 1 { vis[i] = !on; }
                        }
                    }
                });
            }
            ui.add_space(12.0);
        }

        // ── 표
        let visible: Vec<usize> = (0..self.columns.len()).filter(|i| self.visible.as_ref().is_none_or(|v| v.get(*i).copied().unwrap_or(true))).collect();
        let has_sel = self.selection.is_some();
        let has_menu = self.row_menu.is_some();
        let (hh, rh) = (40.0, 48.0);
        let empty_h = 152.0;
        let foot_h = if self.page.is_some() { 48.0 } else { 0.0 };
        let body_h = if self.rows == 0 { empty_h } else { self.rows as f32 * rh };
        let (outer, response) = ui.allocate_exact_size(vec2(w, hh + body_h + foot_h), Sense::hover());
        out.response = response;
        let rr = radius(fd::RADIUS_LG);
        let p = ui.painter().clone();
        p.rect_filled(outer, rr, col(c.bg_surface_1));

        // 열 폭
        let lead = if has_sel { 40.0 } else { 0.0 };
        let trail = if has_menu { 48.0 } else { 0.0 };
        let fixed: f32 = visible.iter().filter_map(|i| self.columns[*i].width).sum();
        let fills = visible.iter().filter(|i| self.columns[**i].width.is_none()).count().max(1) as f32;
        let fill_w = ((w - lead - trail - fixed) / fills).max(40.0);
        let mut xs = Vec::with_capacity(visible.len());
        let mut x = outer.left() + lead;
        for i in &visible {
            let cw = self.columns[*i].width.unwrap_or(fill_w);
            xs.push((x, cw));
            x += cw;
        }

        // 머리 40 (C2 text/secondary)
        let cur = self.sort.as_deref().copied().flatten();
        for (k, ci) in visible.iter().enumerate() {
            let column = &self.columns[*ci];
            let (cx0, cw) = xs[k];
            let hr = Rect::from_min_size(pos2(cx0, outer.top()), vec2(cw, hh));
            let sorted = cur.filter(|(s, _)| s == ci).map(|(_, d)| d);
            let g = galley(ui, &column.title, font(ty::C2));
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
                    if let Some(s) = self.sort.as_deref_mut() { *s = Some((*ci, next)); }
                    out.sort_changed = true;
                }
                if r.has_focus() { paint_focus_ring(ui, btn, radius(fd::RADIUS_XS)); }
                let _ = r.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        }
        if let Some(sel) = self.selection.as_deref_mut() {
            let hr = Rect::from_min_size(outer.min, vec2(40.0, hh));
            let n = self.rows;
            let all_on = n > 0 && (0..n).all(|r| sel.contains(&r));
            let partial = !all_on && !sel.is_empty();
            let mut v = all_on;
            let cr = Rect::from_center_size(hr.center(), vec2(16.0, 16.0));
            crate::util::place(ui, cr, |ui| ui.add(Checkbox::without_label(&mut v, strs.select_all.clone()).indeterminate(partial).enabled(n > 0)));
            if v != all_on {
                sel.clear();
                if v { sel.extend(0..n); }
            }
        }
        hline(&p, outer.left(), outer.right(), outer.top() + hh - 1.0, col(c.border_subtle));

        // 행 48
        let body_top = outer.top() + hh;
        if self.rows == 0 {
            let er = Rect::from_min_size(pos2(outer.left(), body_top), vec2(w, empty_h));
            let cx = er.center().x;
            let tile = Rect::from_center_size(pos2(cx, er.top() + 32.0 + 20.0), vec2(40.0, 40.0));
            p.rect(tile, radius(fd::RADIUS_MD), col(c.bg_surface_2), Stroke::new(1.0, col(c.border_subtle)), StrokeKind::Inside);
            p.text(tile.center(), Align2::CENTER_CENTER, crate::icons::SEARCH_X, icon_font(20.0), col(c.icon_secondary));
            p.text(pos2(cx, tile.bottom() + 8.0 + 10.0), Align2::CENTER_CENTER, &empty.0, font(ty::B4), col(c.text_primary));
            p.text(pos2(cx, tile.bottom() + 8.0 + 20.0 + 4.0 + 8.0), Align2::CENTER_CENTER, &empty.1, font(ty::C1), col(c.text_tertiary));
        }
        for r_i in 0..self.rows {
            let row = Rect::from_min_size(pos2(outer.left(), body_top + r_i as f32 * rh), vec2(w, rh));
            let last = r_i + 1 == self.rows && foot_h == 0.0;
            let corner = if last { CornerRadius { nw: 0, ne: 0, sw: rr.sw, se: rr.se } } else { CornerRadius::ZERO };
            let rresp = ui.interact(row, self.id.with(("row", r_i)), Sense::click());
            let is_sel = self.selection.as_ref().is_some_and(|s| s.contains(&r_i));
            if is_sel {
                p.rect_filled(row, corner, col(c.state_selected));
            } else if ui.rect_contains_pointer(row) {
                p.rect_filled(row, corner, hover_fill(ui));
            }
            if rresp.clicked() { out.clicked_row = Some(r_i); }
            if r_i + 1 < self.rows { hline(&p, outer.left(), outer.right(), row.bottom() - 1.0, col(c.border_subtle)); }
            if let Some(sel) = self.selection.as_deref_mut() {
                let mut on = is_sel;
                let cr = Rect::from_center_size(pos2(row.left() + 20.0, row.center().y), vec2(16.0, 16.0));
                crate::util::place(ui, cr, |ui| ui.add(Checkbox::without_label(&mut on, (strs.select_row)(&(strs.row_n)(r_i + 1)))));
                if on != is_sel {
                    if on { sel.push(r_i); sel.sort_unstable(); } else { sel.retain(|x| *x != r_i); }
                }
            }
            for (k, ci) in visible.iter().enumerate() {
                let column = &self.columns[*ci];
                let (cx0, cw) = xs[k];
                let cr = Rect::from_min_size(pos2(cx0 + 16.0, row.top()), vec2((cw - 32.0).max(0.0), rh));
                let layout = match column.align {
                    CellAlign::Left => Layout::left_to_right(Align::Center),
                    CellAlign::Right => Layout::right_to_left(Align::Center),
                    CellAlign::Center => Layout::centered_and_justified(egui::Direction::LeftToRight),
                };
                let mut child = ui.new_child(UiBuilder::new().max_rect(cr).layout(layout).id_salt(("dt-cell", r_i, ci)));
                child.set_clip_rect(cr.intersect(ui.clip_rect()));
                child.visuals_mut().override_text_color = Some(col(c.text_primary));
                child.style_mut().override_font_id = Some(font(ty::B3));
                cell(&mut child, r_i, *ci);
            }
            if let Some(menu) = self.row_menu.as_mut() {
                let br = Rect::from_center_size(pos2(row.right() - 24.0, row.center().y), vec2(28.0, 28.0));
                let b = crate::util::place(ui, br, |ui| ui.add(IconButton::new(crate::icons::ELLIPSIS, (strs.row_menu)(&(strs.row_n)(r_i + 1))).size(Size::Sm)));
                dropdown_menu(&b, 180.0, |ui| menu(ui, r_i));
            }
        }

        // 푸터 48
        if let Some((page, count, (start, end, total))) = self.page.as_mut() {
            let range = if *total == 0 { (strs.range_of)(0, 0, 0) } else { (strs.range_of)(*start, *end, *total) };
            let fr = Rect::from_min_size(pos2(outer.left(), outer.bottom() - foot_h), vec2(w, foot_h));
            hline(&p, fr.left(), fr.right(), fr.top(), col(c.border_subtle));
            p.text(pos2(fr.left() + 16.0, fr.center().y), Align2::LEFT_CENTER, range.as_str(), font(ty::C1), col(c.text_tertiary));
            let inner = Rect::from_min_max(pos2(fr.left() + 16.0, fr.top()), pos2(fr.right() - 16.0, fr.bottom()));
            let before = **page;
            // 오른쪽 정렬: 지난 프레임에 잰 폭만큼 왼쪽에서 시작하는 가로(→) ui (오른→왼 레이아웃이면 번호가 거꾸로 놓인다)
            let wid = self.id.with("pager-w");
            let pw: f32 = ui.data(|d| d.get_temp(wid)).unwrap_or(280.0);
            let pr = Rect::from_min_max(pos2((inner.right() - pw).max(inner.left()), inner.top()), inner.max);
            let mut child = ui.new_child(UiBuilder::new().max_rect(pr).layout(Layout::left_to_right(Align::Center)));
            let r = child.add(Pagination::new(page, *count));
            if (r.rect.width() - pw).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(wid, r.rect.width()));
                ui.ctx().request_repaint();
            }
            if **page != before { out.page_changed = true; }
        }
        p.rect_stroke(outer, rr, Stroke::new(fd::BORDER_WIDTH_DEFAULT, col(c.border_subtle)), StrokeKind::Inside);
        out.response.widget_info(|| WidgetInfo::labeled(Role::Table, true, ""));
        out
    }
}
