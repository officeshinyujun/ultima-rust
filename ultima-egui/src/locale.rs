//! 위젯 안 문구 (화면 글자 · 화면 낭독기 이름). 기본은 한국어, 영어 묶음 제공, 일부만 바꿔 쓸 수 있다.
//!
//! ```no_run
//! # fn demo(ctx: &egui::Context) {
//! use ultima_egui::{set_strings, Strings};
//! set_strings(ctx, Strings::english());                                   // 영어 UI
//! set_strings(ctx, Strings { close: "Dismiss".into(), ..Strings::english() }); // 일부만 덮기
//! # }
//! ```
//! 위젯마다 있는 빌더(`.close_label()` · `.label()` · `.remove_label()` · `.placeholder()` …)가 있으면 그게 이긴다.
//! 키 이름은 웹(`ultima-ds`의 `UltimaStrings`)과 같은 뜻 같은 이름 (camelCase ↔ snake_case).
use std::sync::{Arc, OnceLock};

use egui::{Context, Id};

/// 위젯 문구 묶음. 이름 · 숫자가 끼는 문구는 함수(`fn`)
#[derive(Clone, Debug)]
pub struct Strings {
    // ── 공통
    pub close: String,
    pub cancel: String,
    pub save: String,
    pub remove: String,
    pub remove_item: fn(&str) -> String,
    pub more: fn(&str) -> String,
    pub more_options: String,
    pub none: String,
    pub untitled: String,
    pub loading: String,
    pub optional: String,
    pub input: String,
    pub selected_count: fn(usize) -> String,
    pub clear_selection: String,
    // ── 알림
    pub dismiss_alert: String,
    pub dismiss_banner: String,
    pub dismiss_notification: String,
    pub notifications: String,
    pub banner: String,
    // ── 탐색
    pub main_nav: String,
    pub breadcrumb: String,
    pub expand_breadcrumb: String,
    pub pagination: String,
    pub previous_page: String,
    pub next_page: String,
    pub page_n: fn(usize) -> String,
    pub stepper: String,
    /// 단계 완료 표시 (화면 낭독기)
    pub step_complete: String,
    pub resize: String,
    // ── 입력
    pub select: String,
    pub search_to_select: String,
    pub type_and_enter: String,
    pub tag_input: String,
    pub tags: String,
    pub no_results: String,
    pub quantity: String,
    pub decrement: String,
    pub increment: String,
    pub slider: String,
    pub min_value: String,
    pub max_value: String,
    pub password: String,
    pub show_password: String,
    pub hide_password: String,
    pub otp_code: String,
    pub otp_digit: fn(&str, usize) -> String,
    pub edit: fn(&str) -> String,
    /// (라벨, 지금 값)
    pub edit_value: fn(&str, &str) -> String,
    pub rename: fn(&str) -> String,
    pub new_name: String,
    // ── 날짜
    pub pick_date: String,
    pub pick_range: String,
    pub previous_month: String,
    pub next_month: String,
    pub month_title: fn(i32, u32) -> String,
    /// 일요일부터
    pub weekdays_short: [String; 7],
    /// 일요일부터
    pub weekdays_long: [String; 7],
    /// (년, 월, 일, 요일 0=일, 오늘인지)
    pub date_label: fn(i32, u32, u32, u32, bool) -> String,
    // ── 명령 · 메뉴
    pub command_menu: String,
    pub command_placeholder: String,
    pub command_empty: String,
    pub command_hint_move: String,
    pub command_hint_run: String,
    pub command_hint_close: String,
    pub context_menu: String,
    // ── 콘텐츠
    pub copy_code: String,
    pub copied: String,
    pub activity: String,
    pub avatar_more: fn(usize) -> String,
    pub form_error_title: String,
    // ── 파일
    pub upload_name: fn(&str) -> String,
    pub cancel_upload: fn(&str) -> String,
    pub retry_upload: fn(&str) -> String,
    pub upload_failed: String,
    pub uploaded: String,
    pub dropzone_title: String,
    pub dropzone_hint: String,
    pub dropzone_active: String,
    // ── 표
    pub search_placeholder: String,
    pub batch_actions: String,
    pub columns: String,
    pub columns_menu: String,
    pub select_all: String,
    pub row_n: fn(usize) -> String,
    pub select_row: fn(&str) -> String,
    pub row_menu: fn(&str) -> String,
    pub row_more: fn(&str) -> String,
    pub row_actions: String,
    pub item_count: fn(usize) -> String,
    pub range_of: fn(usize, usize, usize) -> String,
    pub table_pages: fn(&str) -> String,
    pub empty_title: String,
    pub empty_description: String,
    // ── 색 (ColorPicker)
    pub pick_color: String,
    pub hue: String,
    pub saturation_brightness: String,
    /// 채도 · 명도 영역 값 글자 (채도 %, 명도 %)
    pub saturation_brightness_value: fn(u32, u32) -> String,
    pub alpha: String,
    pub hex: String,
    pub swatches: String,
}

const KO_WEEK_FULL: [&str; 7] = ["일요일", "월요일", "화요일", "수요일", "목요일", "금요일", "토요일"];
const EN_WEEK_FULL: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const EN_MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

impl Strings {
    /// 한국어 (기본)
    pub fn korean() -> Self {
        Self {
            close: "닫기".into(),
            cancel: "취소".into(),
            save: "저장".into(),
            remove: "지우기".into(),
            remove_item: |n| format!("{n} 지우기"),
            more: |n| format!("{n} 더 보기"),
            more_options: "더 보기".into(),
            none: "없음".into(),
            untitled: "이름 없음".into(),
            loading: "불러오는 중".into(),
            optional: "(선택)".into(),
            input: "입력".into(),
            selected_count: |n| format!("{n}개 선택됨"),
            clear_selection: "선택 해제".into(),
            dismiss_alert: "안내 닫기".into(),
            dismiss_banner: "공지 닫기".into(),
            dismiss_notification: "알림 닫기".into(),
            notifications: "알림".into(),
            banner: "공지".into(),
            main_nav: "주 메뉴".into(),
            breadcrumb: "현재 위치".into(),
            expand_breadcrumb: "숨긴 경로 펼치기".into(),
            pagination: "페이지".into(),
            previous_page: "이전 페이지".into(),
            next_page: "다음 페이지".into(),
            page_n: |n| format!("{n}페이지"),
            stepper: "진행 단계".into(),
            step_complete: "완료".into(),
            resize: "크기 조절".into(),
            select: "선택".into(),
            search_to_select: "검색해서 선택".into(),
            type_and_enter: "입력 후 Enter".into(),
            tag_input: "태그 입력".into(),
            tags: "태그".into(),
            no_results: "결과 없음".into(),
            quantity: "수량".into(),
            decrement: "줄이기".into(),
            increment: "늘리기".into(),
            slider: "슬라이더".into(),
            min_value: "최솟값".into(),
            max_value: "최댓값".into(),
            password: "비밀번호".into(),
            show_password: "비밀번호 보기".into(),
            hide_password: "비밀번호 숨기기".into(),
            otp_code: "인증 코드".into(),
            otp_digit: |l, i| format!("{l} {i}번째 자리"),
            edit: |l| format!("{l} 편집"),
            edit_value: |l, v| format!("{l}: {v} — 편집"),
            rename: |v| format!("{v} 이름 바꾸기"),
            new_name: "새 이름".into(),
            pick_date: "날짜 선택".into(),
            pick_range: "기간 선택".into(),
            previous_month: "이전 달".into(),
            next_month: "다음 달".into(),
            month_title: |y, m| format!("{y}년 {m}월"),
            weekdays_short: ["일", "월", "화", "수", "목", "금", "토"].map(String::from),
            weekdays_long: KO_WEEK_FULL.map(String::from),
            date_label: |y, m, d, w, today| format!("{y}년 {m}월 {d}일 {}{}", KO_WEEK_FULL[w as usize % 7], if today { ", 오늘" } else { "" }),
            command_menu: "명령 메뉴".into(),
            command_placeholder: "명령이나 파일 이름을 입력하세요…".into(),
            command_empty: "맞는 항목이 없어요".into(),
            command_hint_move: "이동".into(),
            command_hint_run: "실행".into(),
            command_hint_close: "닫기".into(),
            context_menu: "컨텍스트 메뉴".into(),
            copy_code: "코드 복사".into(),
            copied: "복사했어요".into(),
            activity: "활동 기록".into(),
            avatar_more: |n| format!("외 {n}명"),
            form_error_title: "입력한 내용을 확인해 주세요".into(),
            upload_name: |n| format!("{n} 업로드"),
            cancel_upload: |n| format!("{n} 올리기 취소"),
            retry_upload: |n| format!("{n} 다시 올리기"),
            upload_failed: "올리지 못했어요 — 다시 시도하세요".into(),
            uploaded: "올림".into(),
            dropzone_title: "파일을 끌어다 놓거나 찾아보기".into(),
            dropzone_hint: "PDF · 문서 · 이미지, 파일 하나당 50 MB까지".into(),
            dropzone_active: "놓으면 바로 올라가요".into(),
            search_placeholder: "검색…".into(),
            batch_actions: "일괄 작업".into(),
            columns: "열".into(),
            columns_menu: "열 보이기".into(),
            select_all: "전체 선택".into(),
            row_n: |n| format!("{n}번째 행"),
            select_row: |l| format!("{l} 선택"),
            row_menu: |l| format!("{l} 메뉴"),
            row_more: |l| format!("{l} 더 보기"),
            row_actions: "행 메뉴".into(),
            item_count: |n| format!("{n}개"),
            range_of: |s, e, t| format!("{s}–{e} / {t}"),
            table_pages: |c| format!("{c} 페이지"),
            empty_title: "결과 없음".into(),
            empty_description: "검색어나 필터를 바꿔 보세요.".into(),
            pick_color: "색 선택".into(),
            hue: "색상".into(),
            saturation_brightness: "채도 · 명도".into(),
            saturation_brightness_value: |s, v| format!("채도 {s}%, 명도 {v}%"),
            alpha: "투명도".into(),
            hex: "HEX".into(),
            swatches: "견본".into(),
        }
    }

    /// English
    pub fn english() -> Self {
        Self {
            close: "Close".into(),
            cancel: "Cancel".into(),
            save: "Save".into(),
            remove: "Remove".into(),
            remove_item: |n| format!("Remove {n}"),
            more: |n| format!("More options for {n}"),
            more_options: "More options".into(),
            none: "None".into(),
            untitled: "Untitled".into(),
            loading: "Loading".into(),
            optional: "(optional)".into(),
            input: "Input".into(),
            selected_count: |n| format!("{n} selected"),
            clear_selection: "Clear selection".into(),
            dismiss_alert: "Dismiss".into(),
            dismiss_banner: "Dismiss announcement".into(),
            dismiss_notification: "Dismiss notification".into(),
            notifications: "Notifications".into(),
            banner: "Announcement".into(),
            main_nav: "Main navigation".into(),
            breadcrumb: "Breadcrumb".into(),
            expand_breadcrumb: "Show hidden path".into(),
            pagination: "Pagination".into(),
            previous_page: "Previous page".into(),
            next_page: "Next page".into(),
            page_n: |n| format!("Page {n}"),
            stepper: "Progress".into(),
            step_complete: "completed".into(),
            resize: "Resize".into(),
            select: "Select".into(),
            search_to_select: "Search…".into(),
            type_and_enter: "Type and press Enter".into(),
            tag_input: "Add tag".into(),
            tags: "Tags".into(),
            no_results: "No results".into(),
            quantity: "Quantity".into(),
            decrement: "Decrease".into(),
            increment: "Increase".into(),
            slider: "Slider".into(),
            min_value: "Minimum".into(),
            max_value: "Maximum".into(),
            password: "Password".into(),
            show_password: "Show password".into(),
            hide_password: "Hide password".into(),
            otp_code: "Verification code".into(),
            otp_digit: |l, i| format!("{l}, digit {i}"),
            edit: |l| format!("Edit {l}"),
            edit_value: |l, v| format!("{l}: {v} — edit"),
            rename: |v| format!("Rename {v}"),
            new_name: "New name".into(),
            pick_date: "Pick a date".into(),
            pick_range: "Pick a date range".into(),
            previous_month: "Previous month".into(),
            next_month: "Next month".into(),
            month_title: |y, m| format!("{} {y}", EN_MONTHS[(m.clamp(1, 12) - 1) as usize]),
            weekdays_short: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(String::from),
            weekdays_long: EN_WEEK_FULL.map(String::from),
            date_label: |y, m, d, w, today| {
                format!("{}, {} {d}, {y}{}", EN_WEEK_FULL[w as usize % 7], EN_MONTHS[(m.clamp(1, 12) - 1) as usize], if today { ", today" } else { "" })
            },
            command_menu: "Command menu".into(),
            command_placeholder: "Type a command or file name…".into(),
            command_empty: "No matching items".into(),
            command_hint_move: "Move".into(),
            command_hint_run: "Run".into(),
            command_hint_close: "Close".into(),
            context_menu: "Context menu".into(),
            copy_code: "Copy code".into(),
            copied: "Copied".into(),
            activity: "Activity".into(),
            avatar_more: |n| format!("{n} more"),
            form_error_title: "Please check your entries".into(),
            upload_name: |n| format!("Uploading {n}"),
            cancel_upload: |n| format!("Cancel upload of {n}"),
            retry_upload: |n| format!("Retry upload of {n}"),
            upload_failed: "Upload failed — try again".into(),
            uploaded: "Uploaded".into(),
            dropzone_title: "Drag files here or browse".into(),
            dropzone_hint: "PDF · documents · images, up to 50 MB each".into(),
            dropzone_active: "Drop to upload".into(),
            search_placeholder: "Search…".into(),
            batch_actions: "Bulk actions".into(),
            columns: "Columns".into(),
            columns_menu: "Show columns".into(),
            select_all: "Select all".into(),
            row_n: |n| format!("Row {n}"),
            select_row: |l| format!("Select {l}"),
            row_menu: |l| format!("{l} menu"),
            row_more: |l| format!("More options for {l}"),
            row_actions: "Row actions".into(),
            item_count: |n| if n == 1 { "1 item".into() } else { format!("{n} items") },
            range_of: |s, e, t| format!("{s}–{e} of {t}"),
            table_pages: |c| format!("{c} pages"),
            empty_title: "No results".into(),
            empty_description: "Try a different search or filter.".into(),
            pick_color: "Pick a color".into(),
            hue: "Hue".into(),
            saturation_brightness: "Saturation and brightness".into(),
            saturation_brightness_value: |s, v| format!("Saturation {s}%, brightness {v}%"),
            alpha: "Opacity".into(),
            hex: "HEX".into(),
            swatches: "Swatches".into(),
        }
    }
}

impl Default for Strings {
    fn default() -> Self { Self::korean() }
}

fn key() -> Id { Id::unique("ultima.locale.strings") }

/// 앱 전체 문구 바꾸기 (다음 프레임부터 모든 위젯에)
pub fn set_strings(ctx: &Context, strings: Strings) {
    ctx.data_mut(|d| d.insert_temp(key(), Arc::new(strings)));
}

/// 지금 문구 (설정 안 했으면 한국어)
pub fn strings(ctx: &Context) -> Arc<Strings> {
    static KO: OnceLock<Arc<Strings>> = OnceLock::new();
    ctx.data(|d| d.get_temp::<Arc<Strings>>(key())).unwrap_or_else(|| KO.get_or_init(|| Arc::new(Strings::korean())).clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_override() {
        let ctx = Context::default();
        assert_eq!(strings(&ctx).close, "닫기");
        set_strings(&ctx, Strings::english());
        assert_eq!(strings(&ctx).close, "Close");
        assert_eq!((strings(&ctx).month_title)(2026, 11), "November 2026");
        assert_eq!((Strings::korean().remove_item)("a.pdf"), "a.pdf 지우기");
        set_strings(&ctx, Strings { close: "Dismiss".into(), ..Strings::english() });
        assert_eq!(strings(&ctx).close, "Dismiss");
    }
}
