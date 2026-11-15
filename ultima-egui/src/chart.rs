//! 차트 (Figma: Bar Chart · Line Chart · Chart Legend · Chart Tooltip). 새 토큰 없이 시리즈 색 = brand/fg → feedback/info → success → warning
use egui::{pos2, vec2, Align2, Area, Color32, Frame, Id, Margin, Order, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Widget};
use ultima_tokens::{foundation as fd, shadow as sh, typography as ty, Semantic};

use crate::theme::{col, colors, font, radius, shadow};

/// 시리즈 하나
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub label: String,
    pub values: Vec<f32>,
    pub color: Option<Color32>,
}

impl Series {
    pub fn new(label: impl Into<String>, values: impl Into<Vec<f32>>) -> Self {
        Self { label: label.into(), values: values.into(), color: None }
    }
    pub fn color(mut self, c: Color32) -> Self { self.color = Some(c); self }
}

/// n번째 시리즈 기본 색
pub fn series_color(c: &Semantic, i: usize) -> Color32 {
    col([c.brand_fg, c.feedback_info, c.feedback_success, c.feedback_warning][i % 4])
}

fn nice_max(v: f32) -> (f32, f32) {
    if v <= 0.0 { return (1.0, 0.25); }
    let raw = v / 4.0;
    let p = 10f32.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|m| m * p).find(|s| *s >= raw).unwrap_or(10.0 * p);
    ((v / step).ceil() * step, step)
}

struct Plot {
    plot: Rect,
    max: f32,
    cw: f32,
}

fn frame_axes(ui: &Ui, rect: Rect, labels: &[String], max_v: f32) -> Plot {
    let c = colors(ui.ctx());
    let p = ui.painter();
    let (max, step) = nice_max(max_v);
    let plot = Rect::from_min_max(pos2(rect.left() + 32.0, rect.top() + 6.0), pos2(rect.right(), rect.bottom() - 20.0));
    let mut t = 0.0;
    while t <= max + 0.001 {
        let y = plot.bottom() - t / max * plot.height();
        p.hline(plot.x_range(), y.round() + 0.5, Stroke::new(1.0, col(c.border_subtle)));
        p.text(pos2(plot.left() - 8.0, y), Align2::RIGHT_CENTER, format!("{}", t as i64), font(ty::C1), col(c.text_tertiary));
        t += step;
    }
    let cw = plot.width() / labels.len().max(1) as f32;
    for (i, l) in labels.iter().enumerate() {
        p.text(pos2(plot.left() + cw * (i as f32 + 0.5), plot.bottom() + 4.0), Align2::CENTER_TOP, l, font(ty::C1), col(c.text_tertiary));
    }
    Plot { plot, max, cw }
}

fn chart_tooltip(ui: &Ui, id: Id, at: Pos2, title: &str, series: &[Series], idx: usize) {
    let c = colors(ui.ctx());
    Area::new(id).order(Order::Tooltip).fixed_pos(at + vec2(12.0, 8.0)).interactable(false).show(ui.ctx(), |ui| {
        Frame::new()
            .fill(col(c.bg_surface_2))
            .stroke(Stroke::new(1.0, col(c.border_default)))
            .corner_radius(radius(fd::RADIUS_MD))
            .inner_margin(Margin::symmetric(10, 8))
            .shadow(shadow(sh::S400))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                ui.set_min_width(120.0);
                ui.label(egui::RichText::new(title).font(font(ty::C1)).color(col(c.text_tertiary)));
                for (si, s) in series.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                        ui.painter().rect_filled(r, 2.0, s.color.unwrap_or(series_color(&c, si)));
                        ui.label(egui::RichText::new(&s.label).font(font(ty::C1)).color(col(c.text_secondary)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(format!("{}", s.values.get(idx).copied().unwrap_or(0.0))).font(font(ty::C1)).color(col(c.text_primary)));
                        });
                    });
                }
            });
    });
}

/// 세로 막대 차트. 카테고리 폭의 65%, 시리즈 사이 2, 위 모서리 radius/xs, hover 띠 + 툴팁
pub struct BarChart<'a> {
    labels: Vec<String>,
    series: &'a [Series],
    height: f32,
}

impl<'a> BarChart<'a> {
    pub fn new(labels: impl IntoIterator<Item = impl Into<String>>, series: &'a [Series]) -> Self {
        Self { labels: labels.into_iter().map(Into::into).collect(), series, height: 200.0 }
    }
    pub fn height(mut self, h: f32) -> Self { self.height = h; self }
}

impl Widget for BarChart<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        let max_v = self.series.iter().flat_map(|s| s.values.iter().copied()).fold(0.0, f32::max);
        let Plot { plot, max, cw } = frame_axes(ui, rect, &self.labels, max_v);
        let hover_idx = resp.hover_pos().filter(|p| plot.contains(*p)).map(|p| (((p.x - plot.left()) / cw) as usize).min(self.labels.len().saturating_sub(1)));
        let p = ui.painter();
        if let Some(i) = hover_idx {
            p.rect_filled(Rect::from_min_size(pos2(plot.left() + cw * i as f32, plot.top()), vec2(cw, plot.height())), radius(fd::RADIUS_SM), crate::button::hover_fill(ui));
        }
        let n = self.series.len().max(1) as f32;
        let gw = cw * 0.65;
        let bw = (gw - 2.0 * (n - 1.0)) / n;
        for (si, s) in self.series.iter().enumerate() {
            let color = s.color.unwrap_or(series_color(c, si));
            for (i, v) in s.values.iter().enumerate() {
                let h = v / max * plot.height();
                let x = plot.left() + cw * i as f32 + (cw - gw) / 2.0 + si as f32 * (bw + 2.0);
                let r = Rect::from_min_max(pos2(x, plot.bottom() - h), pos2(x + bw, plot.bottom()));
                let rr = egui::CornerRadius { nw: fd::RADIUS_XS as u8, ne: fd::RADIUS_XS as u8, sw: 0, se: 0 };
                p.rect_filled(r, rr, color);
            }
        }
        if let (Some(i), Some(pos)) = (hover_idx, resp.hover_pos()) {
            chart_tooltip(ui, resp.id.with("tip"), pos, &self.labels[i], self.series, i);
        }
        resp
    }
}

/// 꺾은선 차트. 선 1.5, hover 때 세로 기준선 + 점(반지름 3, 배경색 2px 테두리) + 툴팁, `area`면 10% → 0% 채움
pub struct LineChart<'a> {
    labels: Vec<String>,
    series: &'a [Series],
    height: f32,
    area: bool,
}

impl<'a> LineChart<'a> {
    pub fn new(labels: impl IntoIterator<Item = impl Into<String>>, series: &'a [Series]) -> Self {
        Self { labels: labels.into_iter().map(Into::into).collect(), series, height: 200.0, area: false }
    }
    pub fn height(mut self, h: f32) -> Self { self.height = h; self }
    /// 아래 영역 채우기
    pub fn area(mut self, on: bool) -> Self { self.area = on; self }
}

impl Widget for LineChart<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        let max_v = self.series.iter().flat_map(|s| s.values.iter().copied()).fold(0.0, f32::max);
        let Plot { plot, max, cw } = frame_axes(ui, rect, &self.labels, max_v);
        let px = |i: usize| plot.left() + cw * (i as f32 + 0.5);
        let py = |v: f32| plot.bottom() - v / max * plot.height();
        let hover_idx = resp.hover_pos().filter(|p| plot.contains(*p)).map(|p| (((p.x - plot.left()) / cw) as usize).min(self.labels.len().saturating_sub(1)));
        let p = ui.painter();
        if let Some(i) = hover_idx { p.vline(px(i).round() + 0.5, plot.y_range(), Stroke::new(1.0, col(c.border_default))); }
        for (si, s) in self.series.iter().enumerate() {
            let color = s.color.unwrap_or(series_color(c, si));
            let pts: Vec<Pos2> = s.values.iter().enumerate().map(|(i, v)| pos2(px(i), py(*v))).collect();
            if self.area && pts.len() > 1 {
                // 세로 그라디언트 근사: 열마다 사다리꼴, 위 10% → 아래 0%
                let mut mesh = egui::Mesh::default();
                for w in pts.windows(2) {
                    let (a, b) = (w[0], w[1]);
                    let base = mesh.vertices.len() as u32;
                    let top = color.gamma_multiply(0.10);
                    mesh.colored_vertex(a, top);
                    mesh.colored_vertex(b, top);
                    mesh.colored_vertex(pos2(b.x, plot.bottom()), Color32::TRANSPARENT);
                    mesh.colored_vertex(pos2(a.x, plot.bottom()), Color32::TRANSPARENT);
                    mesh.add_triangle(base, base + 1, base + 2);
                    mesh.add_triangle(base, base + 2, base + 3);
                }
                p.add(Shape::mesh(mesh));
            }
            p.add(Shape::line(pts.clone(), Stroke::new(1.5, color)));
            if let Some(i) = hover_idx {
                if let Some(pt) = pts.get(i) {
                    p.circle(*pt, 3.0, color, Stroke::new(2.0, col(c.bg_canvas)));
                }
            }
        }
        if let (Some(i), Some(pos)) = (hover_idx, resp.hover_pos()) {
            chart_tooltip(ui, resp.id.with("tip"), pos, &self.labels[i], self.series, i);
        }
        resp
    }
}

/// 범례: 점 8 (radius 2) + 라벨 C1 text/secondary, 사이 6, 항목 사이 16
pub fn chart_legend(ui: &mut Ui, series: &[Series]) {
    let c = colors(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(16.0, 4.0);
        for (i, s) in series.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (r, _) = ui.allocate_exact_size(vec2(8.0, 16.0), Sense::hover());
                ui.painter().rect_filled(Rect::from_center_size(r.center(), vec2(8.0, 8.0)), 2.0, s.color.unwrap_or(series_color(c, i)));
                ui.label(egui::RichText::new(&s.label).font(font(ty::C1)).color(col(c.text_secondary)));
            });
        }
    });
}
