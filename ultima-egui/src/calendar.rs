//! 달력 (Figma: Calendar · Calendar Day · Date Picker). 외부 날짜 라이브러리 없이 그레고리력만.
use egui::{pos2, vec2, Align2, Frame, Id, Margin, Popup, PopupAnchor, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo};
use ultima_tokens::{foundation as fd, typography as ty};

use crate::button::{hover_fill, IconButton, Size};
use crate::overlay::popup_frame;
use crate::pickers::{paint_field, FieldLook};
use crate::theme::{col, colors, font, icon_font, radius};
use crate::util::fade;

/// 날짜 (년 · 월 1–12 · 일 1–31)
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    pub const fn new(year: i32, month: u32, day: u32) -> Self { Self { year, month, day } }
    pub fn days_in_month(year: i32, month: u32) -> u32 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            _ => if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 { 29 } else { 28 },
        }
    }
    /// 1970-01-01부터 날 수
    pub fn to_days(self) -> i64 {
        let (y, m, d) = (self.year as i64 - if self.month <= 2 { 1 } else { 0 }, self.month as i64, self.day as i64);
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (m + 9) % 12;
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }
    pub fn from_days(z: i64) -> Self {
        let z = z + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let y = (yoe + era * 400 + if m <= 2 { 1 } else { 0 }) as i32;
        Self::new(y, m, d)
    }
    pub fn add_days(self, n: i64) -> Self { Self::from_days(self.to_days() + n) }
    /// 달 더하기 (말일은 그 달 말일로)
    pub fn add_months(self, n: i32) -> Self {
        let total = self.year * 12 + self.month as i32 - 1 + n;
        let (y, m) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
        Self::new(y, m, self.day.min(Self::days_in_month(y, m)))
    }
    /// 0 = 일요일
    pub fn weekday(self) -> u32 { (self.to_days() + 4).rem_euclid(7) as u32 }
    /// 오늘 (UTC 기준 시스템 시계)
    pub fn today() -> Self {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        Self::from_days(secs.div_euclid(86_400))
    }
    /// "2026. 11. 18"
    pub fn format(self) -> String { format!("{}. {}. {}", self.year, self.month, self.day) }
}

/// 선택 방식
pub enum CalendarValue<'a> {
    /// 날짜 하나
    Single(&'a mut Option<Date>),
    /// 기간 (시작, 끝)
    Range(&'a mut Option<(Date, Option<Date>)>),
}

/// 달력 (Figma: Calendar). 폭 248 = 32 × 7 + 패딩 12 × 2, 헤더 32 + 요일 24 + 6주
pub struct Calendar<'a> {
    id: Id,
    value: CalendarValue<'a>,
    today: Date,
    min: Option<Date>,
    max: Option<Date>,
}

impl<'a> Calendar<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, value: CalendarValue<'a>) -> Self {
        Self { id: Id::unique(id_salt), value, today: Date::today(), min: None, max: None }
    }
    /// 오늘 표시 기준 (기본 시스템 날짜)
    pub fn today(mut self, d: Date) -> Self { self.today = d; self }
    pub fn min(mut self, d: Date) -> Self { self.min = Some(d); self }
    pub fn max(mut self, d: Date) -> Self { self.max = Some(d); self }
}

impl Widget for Calendar<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let c = colors(ui.ctx());
        let anchor = match &self.value {
            CalendarValue::Single(v) => v.unwrap_or(self.today),
            CalendarValue::Range(v) => v.map(|r| r.0).unwrap_or(self.today),
        };
        let mut view: Date = ui.data(|d| d.get_temp(self.id)).unwrap_or(Date::new(anchor.year, anchor.month, 1));
        let strs = crate::strings(ui.ctx());
        let resp = Frame::new().inner_margin(Margin::same(12)).show(ui, |ui| ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            ui.set_width(32.0 * 7.0);
            // 헤더 32
            ui.horizontal(|ui| {
                ui.set_height(32.0);
                ui.add_space(4.0);
                ui.label(egui::RichText::new((strs.month_title)(view.year, view.month)).font(font(ty::B4)).color(col(c.text_primary)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if ui.add(IconButton::new(crate::icons::CHEVRON_RIGHT, strs.next_month.clone()).size(Size::Sm)).clicked() { view = view.add_months(1); }
                    if ui.add(IconButton::new(crate::icons::CHEVRON_LEFT, strs.previous_month.clone()).size(Size::Sm)).clicked() { view = view.add_months(-1); }
                });
            });
            // 요일 24
            let (wr, _) = ui.allocate_exact_size(vec2(32.0 * 7.0, 24.0), Sense::hover());
            for (i, w) in strs.weekdays_short.iter().enumerate() {
                ui.painter().text(pos2(wr.left() + 16.0 + 32.0 * i as f32, wr.center().y), Align2::CENTER_CENTER, w, font(ty::C1), col(c.text_tertiary));
            }
            // 날짜 6주
            let first = Date::new(view.year, view.month, 1);
            let start = first.add_days(-(first.weekday() as i64));
            let (gr, _) = ui.allocate_exact_size(vec2(32.0 * 7.0, 32.0 * 6.0), Sense::hover());
            for k in 0..42 {
                let d = start.add_days(k);
                let cell = Rect::from_min_size(pos2(gr.left() + 32.0 * (k % 7) as f32, gr.top() + 32.0 * (k / 7) as f32), vec2(32.0, 32.0));
                let disabled = self.min.is_some_and(|m| d < m) || self.max.is_some_and(|m| d > m);
                let r = ui.interact(cell, self.id.with(("day", d.to_days())), if disabled { Sense::hover() } else { Sense::click() });
                let outside = d.month != view.month;
                let today = d == self.today;
                r.widget_info(|| WidgetInfo::labeled(Role::Button, !disabled, (strs.date_label)(d.year, d.month, d.day, d.weekday(), today)));
                let (selected, in_range) = match &self.value {
                    CalendarValue::Single(v) => (**v == Some(d), false),
                    CalendarValue::Range(v) => match v {
                        Some((a, Some(b))) => (d == *a || d == *b, d > *a && d < *b),
                        Some((a, None)) => (d == *a, false),
                        None => (false, false),
                    },
                };
                let p = ui.painter();
                if in_range { p.rect_filled(cell, 0.0, col(c.state_selected)); }
                if selected {
                    p.rect_filled(cell, radius(fd::RADIUS_MD), col(if r.hovered() { c.action_primary_hover } else { c.action_primary }));
                } else if r.hovered() && !disabled {
                    p.rect_filled(cell, if in_range { egui::CornerRadius::ZERO } else { radius(fd::RADIUS_MD) }, hover_fill(ui));
                }
                if d == self.today && !selected {
                    p.rect_stroke(cell, radius(fd::RADIUS_MD), Stroke::new(1.0, col(c.border_default)), StrokeKind::Inside);
                }
                let fg = if selected { c.text_on_action } else if outside { c.text_tertiary } else { c.text_primary };
                let a = if disabled { fd::STATE_OPACITY_DISABLED } else { 1.0 };
                p.text(cell.center(), Align2::CENTER_CENTER, d.day.to_string(), font(ty::B3), fade(col(fg), a));
                if r.clicked() {
                    match &mut self.value {
                        CalendarValue::Single(v) => **v = Some(d),
                        CalendarValue::Range(v) => {
                            **v = match **v {
                                Some((a, None)) if d >= a => Some((a, Some(d))),
                                Some((a, None)) => Some((d, Some(a))),
                                _ => Some((d, None)),
                            };
                        }
                    }
                    if outside { view = Date::new(d.year, d.month, 1); }
                }
            }
        }));
        ui.data_mut(|d| d.insert_temp(self.id, view));
        resp.response.widget_info(|| WidgetInfo::labeled(Role::Grid, true, (strs.month_title)(view.year, view.month)));
        resp.response
    }
}

/// 날짜 필드 + 달력 팝오버 (Figma: Date Picker). 아이콘 사방 8, 값 "2026. 11. 18", 기간이면 "2026. 11. 10 – 11. 15"
pub struct DatePicker<'a> {
    id: Id,
    value: CalendarValue<'a>,
    placeholder: Option<String>,
    width: f32,
    today: Option<Date>,
    filled: bool,
}

impl<'a> DatePicker<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, value: CalendarValue<'a>) -> Self {
        Self { id: Id::unique(id_salt), value, placeholder: None, width: 248.0, today: None, filled: true }
    }
    /// 기본: [`Strings::pick_date`](crate::Strings::pick_date) · 기간이면 [`Strings::pick_range`](crate::Strings::pick_range)
    pub fn placeholder(mut self, p: impl Into<String>) -> Self { self.placeholder = Some(p.into()); self }
    pub fn width(mut self, w: f32) -> Self { self.width = w; self }
    pub fn today(mut self, d: Date) -> Self { self.today = Some(d); self }
    /// 바탕 채우기 (기본 true). false면 어느 상태든 바탕 없이 테두리만
    pub fn filled(mut self, on: bool) -> Self { self.filled = on; self }
}

impl Widget for DatePicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let ctx = ui.ctx().clone();
        let c = colors(&ctx);
        let strs = crate::strings(&ctx);
        let placeholder = self.placeholder.clone().unwrap_or_else(|| if matches!(self.value, CalendarValue::Range(_)) { strs.pick_range.clone() } else { strs.pick_date.clone() });
        let text = match &self.value {
            CalendarValue::Single(v) => v.map(|d| d.format()),
            CalendarValue::Range(v) => v.map(|(a, b)| match b {
                Some(b) if b.year == a.year => format!("{} – {}. {}", a.format(), b.month, b.day),
                Some(b) => format!("{} – {}", a.format(), b.format()),
                None => format!("{} –", a.format()),
            }),
        };
        let mut open: bool = ctx.data(|d| d.get_temp(self.id.with("open"))).unwrap_or(false);
        let (rect, resp) = ui.allocate_exact_size(vec2(self.width, fd::SIZE_CONTROL_MD), Sense::click());
        paint_field(ui, rect, FieldLook { hovered: resp.hovered(), focused: open, invalid: false, enabled: true, filled: self.filled });
        let p = ui.painter();
        p.text(pos2(rect.left() + 8.0 + 8.0, rect.center().y), Align2::CENTER_CENTER, crate::icons::CALENDAR, icon_font(16.0), col(c.icon_secondary));
        match &text {
            Some(t) => p.text(pos2(rect.left() + 8.0 + 16.0 + 8.0, rect.center().y), Align2::LEFT_CENTER, t, font(ty::B3), col(c.text_primary)),
            None => p.text(pos2(rect.left() + 8.0 + 16.0 + 8.0, rect.center().y), Align2::LEFT_CENTER, &placeholder, font(ty::B3), col(c.text_tertiary)),
        };
        if resp.clicked() { open = !open; }
        let is_range = matches!(self.value, CalendarValue::Range(_));
        let before = match &self.value { CalendarValue::Single(v) => v.map(|d| (d, None)), CalendarValue::Range(v) => **v };
        let mut value = self.value;
        if open {
            let shown = Popup::new(self.id.with("pop"), ctx.clone(), PopupAnchor::from(rect), ui.layer_id())
                .open(true)
                .frame(popup_frame(&ctx).inner_margin(Margin::ZERO))
                .gap(4.0)
                .align(egui::RectAlign::BOTTOM_START)
                .show(|ui| {
                    let mut cal = Calendar::new(self.id.with("cal"), match &mut value { CalendarValue::Single(v) => CalendarValue::Single(v), CalendarValue::Range(v) => CalendarValue::Range(v) });
                    if let Some(t) = self.today { cal = cal.today(t); }
                    ui.add(cal);
                });
            let popup_rect = shown.map(|s| s.response.rect);
            let after = match &value { CalendarValue::Single(v) => v.map(|d| (d, None)), CalendarValue::Range(v) => **v };
            if after != before && (!is_range || after.is_some_and(|r| r.1.is_some())) { open = false; }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) { open = false; }
            if ui.input(|i| i.pointer.any_pressed()) {
                if let Some(pp) = ui.input(|i| i.pointer.interact_pos()) {
                    if !rect.contains(pp) && !popup_rect.is_some_and(|r| r.contains(pp)) { open = false; }
                }
            }
        }
        ctx.data_mut(|d| d.insert_temp(self.id.with("open"), open));
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, text.clone().unwrap_or(placeholder.clone())));
        resp
    }
}

#[cfg(test)]
mod tests {
    use super::Date;
    #[test]
    fn dates() {
        assert_eq!(Date::new(2026, 11, 1).weekday(), 0); // 일요일
        assert_eq!(Date::new(1970, 1, 1).to_days(), 0);
        assert_eq!(Date::from_days(Date::new(2024, 2, 29).to_days()), Date::new(2024, 2, 29));
        assert_eq!(Date::new(2026, 1, 31).add_months(1), Date::new(2026, 2, 28));
        assert_eq!(Date::new(2026, 12, 31).add_days(1), Date::new(2027, 1, 1));
    }
}
