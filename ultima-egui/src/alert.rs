//! Alert · Banner (Figma: Alert · Banner)
use egui::{pos2, vec2, Align, Align2, Color32, Frame, Layout, Margin, Rect, Response, Role, Sense, Ui, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty, Semantic};

use crate::button::{Button, IconButton, Size};
use crate::text::{galley, galley_wrapped};
use crate::theme::{col, colors, icon_font, radius};

/// 안내 톤
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlertTone {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

impl AlertTone {
    fn paint(self, c: &Semantic) -> (Color32, Color32, char) {
        use crate::icons as i;
        let (b, f, ic) = match self {
            AlertTone::Info => (c.feedback_info_bg, c.feedback_info, i::INFO),
            AlertTone::Success => (c.feedback_success_bg, c.feedback_success, i::CIRCLE_CHECK),
            AlertTone::Warning => (c.feedback_warning_bg, c.feedback_warning, i::TRIANGLE_ALERT),
            AlertTone::Danger => (c.feedback_danger_bg, c.feedback_danger, i::CIRCLE_X),
        };
        (col(b), col(f), ic)
    }
}

/// [`Alert::show`] 결과
pub struct AlertResponse<R> {
    pub response: Response,
    /// 닫기를 눌렀는지 (`closable`일 때)
    pub closed: bool,
    /// actions 클로저가 돌려준 값
    pub inner: Option<R>,
}

/// 페이지 안 안내 상자 (Figma: Alert) — feedback/*-bg 배경 + 색 아이콘, 패딩 12, 사이 12, radius/lg
#[must_use = "show(ui)로 그려야 해요"]
pub struct Alert {
    tone: AlertTone,
    title: String,
    description: Option<String>,
    closable: bool,
    icon: Option<char>,
}

impl Alert {
    pub fn new(tone: AlertTone, title: impl Into<String>) -> Self {
        Self { tone, title: title.into(), description: None, closable: false, icon: None }
    }
    pub fn description(mut self, d: impl Into<String>) -> Self { self.description = Some(d.into()); self }
    /// 오른쪽 위 닫기 (×)
    pub fn closable(mut self, on: bool) -> Self { self.closable = on; self }
    pub fn icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }

    pub fn show(self, ui: &mut Ui) -> AlertResponse<()> {
        self.show_actions(ui, None::<fn(&mut Ui)>)
    }

    /// 제목 · 설명 아래 버튼 줄 (사이 8, 위 8)
    pub fn show_actions<R>(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui) -> R>) -> AlertResponse<R> {
        let c = colors(ui.ctx());
        let (bg, fg, def_icon) = self.tone.paint(c);
        let mut closed = false;
        let mut inner = None;
        let has_actions = actions.is_some();
        let resp = Frame::new().fill(col(c.bg_canvas)).corner_radius(radius(fd::RADIUS_LG)).show(ui, |ui| {
            Frame::new().fill(bg).corner_radius(radius(fd::RADIUS_LG)).inner_margin(Margin::same(12)).show(ui, |ui| {
                let content = ui.available_rect_before_wrap();
                ui.set_width(content.width());
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let (ir, _) = ui.allocate_exact_size(vec2(fd::SIZE_ICON_SM, ty::B4.line_height), Sense::hover());
                    ui.painter().text(pos2(ir.center().x, ir.top() + 2.0 + 8.0), Align2::CENTER_CENTER, self.icon.unwrap_or(def_icon), icon_font(fd::SIZE_ICON_SM), fg);
                    let close_w = if self.closable { fd::SIZE_CONTROL_SM - 4.0 + 12.0 } else { 0.0 };
                    let text_w = (ui.available_width() - close_w).max(40.0);
                    ui.allocate_ui_with_layout(vec2(text_w, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(text_w);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let g = galley_wrapped(ui, &self.title, ty::B4, text_w);
                        let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                        ui.painter().galley(r.min, g, col(c.text_primary));
                        if let Some(d) = &self.description {
                            let g = galley_wrapped(ui, d, ty::B3, text_w);
                            let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                            ui.painter().galley(r.min, g, col(c.text_secondary));
                        }
                        if let Some(a) = actions {
                            ui.add_space(6.0);
                            inner = Some(ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 8.0; a(ui) }).inner);
                        }
                    });
                    if self.closable {
                        let s = fd::SIZE_CONTROL_SM;
                        // 제목만 있는 한 줄이면 제목 줄 가운데(= 상자 가운데), 여러 줄이면 위로 붙여 -4
                        let one_line = self.description.is_none() && !has_actions;
                        let top = if one_line { content.top() + (ty::B4.line_height - s) / 2.0 } else { content.top() - 4.0 };
                        let r = Rect::from_min_size(pos2(content.right() + 4.0 - s, top), vec2(s, s));
                        closed = crate::util::place(ui, r, |ui| ui.add(IconButton::new(crate::icons::X, crate::strings(ui.ctx()).dismiss_alert.clone()).size(Size::Sm))).clicked();
                    }
                });
            });
        });
        let role = if matches!(self.tone, AlertTone::Warning | AlertTone::Danger) { Role::Alert } else { Role::Status };
        resp.response.widget_info(|| WidgetInfo::labeled(role, true, &self.title));
        AlertResponse { response: resp.response, closed, inner }
    }
}

/// 공지 톤
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BannerTone {
    #[default]
    Neutral,
    Brand,
    Warning,
}

/// [`Banner::show`] 결과
pub struct BannerResponse {
    pub response: Response,
    pub action_clicked: bool,
    pub closed: bool,
}

/// 화면 맨 위 한 줄 공지 (Figma: Banner) — 높이 40, 가운데 정렬, 오른쪽 닫기
#[must_use = "show(ui)로 그려야 해요"]
pub struct Banner {
    tone: BannerTone,
    message: String,
    action: Option<String>,
    closable: bool,
    icon: Option<char>,
}

impl Banner {
    pub fn new(tone: BannerTone, message: impl Into<String>) -> Self {
        Self { tone, message: message.into(), action: None, closable: false, icon: None }
    }
    /// 오른쪽 링크 버튼 (Ghost sm)
    pub fn action(mut self, label: impl Into<String>) -> Self { self.action = Some(label.into()); self }
    pub fn closable(mut self, on: bool) -> Self { self.closable = on; self }
    pub fn icon(mut self, icon: char) -> Self { self.icon = Some(icon); self }

    pub fn show(self, ui: &mut Ui) -> BannerResponse {
        use crate::icons as i;
        let c = colors(ui.ctx());
        let (bg, fg, def_icon) = match self.tone {
            BannerTone::Neutral => (c.bg_surface_3, c.icon_secondary, i::MEGAPHONE),
            BannerTone::Brand => (c.brand_bg, c.brand_fg, i::SPARKLES),
            BannerTone::Warning => (c.feedback_warning_bg, c.feedback_warning, i::TRIANGLE_ALERT),
        };
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Region, true, &self.message));
        ui.painter().rect_filled(rect, 0.0, col(c.bg_canvas));
        ui.painter().rect_filled(rect, 0.0, col(bg));
        let g = galley(ui, &self.message, ty::B3);
        let action_w = self.action.as_ref().map(|a| galley(ui, a, ty::BUTTON_MEDIUM_SMALL).size().x + 20.0);
        let total = 16.0 + 8.0 + g.size().x + action_w.map_or(0.0, |w| 8.0 + w);
        let mut x = rect.center().x - total / 2.0;
        let cy = rect.center().y;
        ui.painter().text(pos2(x + 8.0, cy), Align2::CENTER_CENTER, self.icon.unwrap_or(def_icon), icon_font(fd::SIZE_ICON_SM), col(fg));
        x += 24.0;
        let gw = g.size().x;
        ui.painter().galley(pos2(x, cy - g.size().y / 2.0), g, col(c.text_primary));
        x += gw + 8.0;
        let mut action_clicked = false;
        if let (Some(a), Some(w)) = (&self.action, action_w) {
            let r = Rect::from_min_size(pos2(x, cy - fd::SIZE_CONTROL_SM / 2.0), vec2(w, fd::SIZE_CONTROL_SM));
            action_clicked = crate::util::place(ui, r, |ui| ui.add(Button::new(a).ghost().size(Size::Sm))).clicked();
        }
        let mut closed = false;
        if self.closable {
            let s = fd::SIZE_CONTROL_SM;
            let r = Rect::from_min_size(pos2(rect.right() - 8.0 - s, cy - s / 2.0), vec2(s, s));
            closed = crate::util::place(ui, r, |ui| ui.add(IconButton::new(i::X, crate::strings(ui.ctx()).dismiss_banner.clone()).size(Size::Sm))).clicked();
        }
        BannerResponse { response, action_clicked, closed }
    }
}
