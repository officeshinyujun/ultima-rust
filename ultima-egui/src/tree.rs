//! TreeView (Figma: Tree Item · Tree View) — 폴더 트리. 들여쓰기 20, 연결선, 오른쪽 개수(text/tertiary)
//! ↑ ↓ 이동 · → 펼치기/첫 자식 · ← 접기/부모 · Home End · Enter/Space 선택
use egui::{pos2, vec2, Id, Key, Rect, Response, Role, Sense, Ui, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::bkit::{galley, paint_galley_left, paint_icon, vline};
use crate::button::{hover_fill, paint_focus_ring};
use crate::theme::{col, colors, font, radius};
use crate::util::fade;

/// 트리 노드
#[derive(Clone, Debug, Default)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    /// 기본: 폴더 (펼치면 열린 폴더)
    pub icon: Option<char>,
    /// 오른쪽 개수 (옅은 숫자)
    pub count: Option<u32>,
    pub children: Vec<TreeNode>,
    pub disabled: bool,
}

impl TreeNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), ..Default::default() }
    }
    pub fn icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }
    pub fn count(mut self, n: u32) -> Self { self.count = Some(n); self }
    pub fn child(mut self, node: TreeNode) -> Self { self.children.push(node); self }
    pub fn children(mut self, nodes: impl IntoIterator<Item = TreeNode>) -> Self { self.children.extend(nodes); self }
    pub fn disabled(mut self, on: bool) -> Self { self.disabled = on; self }
}

struct Row<'n> {
    node: &'n TreeNode,
    level: usize,
    parent: Option<usize>,
    open: bool,
}

/// 폴더 트리. 선택 · 펼침은 호출하는 쪽이 들고 있는다.
///
/// ```ignore
/// TreeView::new("kb", &nodes, &mut selected, &mut expanded).show(ui);
/// ```
#[must_use = "show(ui)로 그려야 해요"]
pub struct TreeView<'a> {
    id: Id,
    nodes: &'a [TreeNode],
    selected: &'a mut Option<String>,
    expanded: &'a mut Vec<String>,
}

impl<'a> TreeView<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, nodes: &'a [TreeNode], selected: &'a mut Option<String>, expanded: &'a mut Vec<String>) -> Self {
        Self { id: Id::unique(("ult-tree", id_salt)), nodes, selected, expanded }
    }

    /// 그리기. 선택이 바뀌면 `changed()`
    pub fn show(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let mut rows: Vec<Row> = Vec::new();
        fn walk<'n>(list: &'n [TreeNode], level: usize, parent: Option<usize>, exp: &[String], out: &mut Vec<Row<'n>>) {
            for n in list {
                let open = !n.children.is_empty() && exp.contains(&n.id);
                out.push(Row { node: n, level, parent, open });
                let me = out.len() - 1;
                if open { walk(&n.children, level + 1, Some(me), exp, out); }
            }
        }
        walk(self.nodes, 0, None, self.expanded, &mut rows);

        let width = ui.available_width();
        let h = fd::SIZE_CONTROL_MD;
        let total = rows.len() as f32 * (h + 2.0) - if rows.is_empty() { 0.0 } else { 2.0 };
        let (area, mut resp) = ui.allocate_exact_size(vec2(width, total.max(0.0)), Sense::hover());
        let mut changed = false;
        let mut toggle: Option<(String, bool)> = None;
        let mut focus_to: Option<usize> = None;
        let mut select: Option<String> = None;
        for (i, row) in rows.iter().enumerate() {
            let n = row.node;
            let rect = Rect::from_min_size(pos2(area.left(), area.top() + i as f32 * (h + 2.0)), vec2(width, h));
            let rid = self.id.with(&n.id);
            let enabled = !n.disabled && ui.is_enabled();
            let r = ui.interact(rect, rid, if enabled { Sense::click() } else { Sense::hover() });
            let has_children = !n.children.is_empty();
            let sel = self.selected.as_deref() == Some(n.id.as_str());
            r.widget_info(|| WidgetInfo::selected(Role::TreeItem, enabled, sel, &n.label));
            if r.clicked() {
                select = Some(n.id.clone());
                if has_children { toggle = Some((n.id.clone(), !row.open)); }
            }
            if r.has_focus() {
                ui.input(|inp| {
                    if inp.key_pressed(Key::ArrowDown) && i + 1 < rows.len() { focus_to = Some(i + 1); }
                    if inp.key_pressed(Key::ArrowUp) && i > 0 { focus_to = Some(i - 1); }
                    if inp.key_pressed(Key::Home) { focus_to = Some(0); }
                    if inp.key_pressed(Key::End) { focus_to = Some(rows.len() - 1); }
                    if inp.key_pressed(Key::ArrowRight) {
                        if has_children && !row.open { toggle = Some((n.id.clone(), true)); } else if row.open && i + 1 < rows.len() { focus_to = Some(i + 1); }
                    }
                    if inp.key_pressed(Key::ArrowLeft) {
                        if row.open { toggle = Some((n.id.clone(), false)); } else if let Some(p) = row.parent { focus_to = Some(p); }
                    }
                    if (inp.key_pressed(Key::Enter) || inp.key_pressed(Key::Space)) && enabled {
                        select = Some(n.id.clone());
                        if has_children { toggle = Some((n.id.clone(), !row.open)); }
                    }
                });
            }
            let hovered = enabled && r.hovered();
            let p = ui.painter();
            let rr = radius(fd::RADIUS_MD);
            if sel { p.rect_filled(rect, rr, col(c.state_selected)); } else if hovered { p.rect_filled(rect, rr, hover_fill(ui)); }
            let a = if enabled { 1.0 } else { fd::STATE_OPACITY_DISABLED };
            let mut x = rect.left() + 8.0;
            // 들여쓰기 + 연결선 (폭 level*20-8, 선은 d*20+7)
            if row.level > 0 {
                for d in 0..row.level { vline(p, x + d as f32 * 20.0 + 7.0, rect.top(), rect.bottom(), fade(col(c.border_default), a)); }
                x += row.level as f32 * 20.0 - 8.0 + 8.0;
            }
            let active = sel || hovered;
            let icon = n.icon.unwrap_or(if row.open || (sel && has_children) { crate::icons::FOLDER_OPEN } else { crate::icons::FOLDER });
            paint_icon(p, pos2(x + 8.0, rect.center().y), icon, fd::SIZE_ICON_SM, fade(col(if active { c.icon_primary } else { c.icon_secondary }), a));
            x += 16.0 + 8.0;
            let mut right = rect.right() - 4.0;
            if let Some(cnt) = n.count {
                let g = galley(ui, cnt.to_string(), font(ty::C1));
                right -= 4.0 + g.size().x;
                p.galley(pos2(right, rect.center().y - g.size().y / 2.0), g, fade(col(c.text_tertiary), a));
                right -= 8.0;
            }
            let lg = galley(ui, &n.label, font(ty::B3));
            paint_galley_left(p, x, rect.center().y, lg, fade(col(if active { c.text_primary } else { c.text_secondary }), a), right - x);
            if r.has_focus() { paint_focus_ring(ui, rect.shrink(fd::STATE_FOCUS_OFFSET + 1.0), rr); }
            if enabled { r.on_hover_cursor(egui::CursorIcon::PointingHand); }
        }
        if let Some(s) = select {
            if self.selected.as_deref() != Some(s.as_str()) { *self.selected = Some(s); changed = true; }
        }
        if let Some((nid, open)) = toggle {
            if open { if !self.expanded.contains(&nid) { self.expanded.push(nid); } } else { self.expanded.retain(|x| x != &nid); }
            changed = true;
        }
        if let Some(fi) = focus_to { ui.memory_mut(|m| m.request_focus(self.id.with(&rows[fi].node.id))); }
        if changed { resp.mark_changed(); }
        resp
    }
}
