//! # Ultima for egui
//!
//! Figma(Ultima) 디자인 시스템을 egui로. 웹뷰 없이 GPU로 직접 그린다.
//!
//! ```no_run
//! # fn demo(ctx: &egui::Context, ui: &mut egui::Ui) {
//! use ultima_egui::prelude::*;
//! ultima_egui::install(ctx);                      // 앱 시작 때 한 번: 폰트(Wanted Sans) · 다크/라이트 스타일
//! ultima_egui::set_theme(ctx, Theme::Dark);
//! if ui.add(Button::new("업로드").secondary().leading_icon(icons::UPLOAD)).clicked() {}
//! # }
//! ```
//!
//! - 색 · 간격 · 글자 값은 [`tokens`] (= `ultima-tokens`), 지금 테마 색은 [`colors`].
//! - 아이콘은 lucide 폰트 — [`icons`]의 char 상수.
//! - 위젯 안 문구(닫기 · 지우기 · 화면 낭독기 이름 …)는 [`Strings`] — 기본 한국어, `set_strings(ctx, Strings::english())`.

pub mod icons;
mod locale;
pub use locale::{set_strings, strings, Strings};
mod theme;
mod util;
mod button;
// --- A: primitives (text · field · choice · badge · avatar · segmented · status · file · card · alert · empty)
mod text;
mod choice;
mod badge;
mod avatar;
mod status;
mod field;
mod segmented;
mod file_icon;
mod card;
mod alert;
mod empty;
pub use field::*;
pub use segmented::*;
pub use file_icon::*;
pub use card::*;
pub use alert::*;
pub use empty::*;
pub use text::*;
pub use choice::*;
pub use badge::*;
pub use avatar::*;
pub use status::*;
// --- B: navigation · data · disclosure · form (tabs · tree · list · table · breadcrumb · app shell · accordion · pagination · stepper · slider · form)
mod bkit;
mod tabs;
mod tree;
mod list;
mod table;
mod app_shell;
mod accordion;
mod pagination;
mod slider;
mod form;
mod pickers_inline;
pub use tabs::*;
pub use tree::*;
pub use list::*;
pub use table::*;
pub use app_shell::*;
pub use accordion::*;
pub use pagination::*;
pub use slider::*;
pub use form::*;
pub use pickers_inline::*;
// --- C: overlays (menu · popover · tooltip · dialog · drawer · toast · command · pickers · calendar · chart)
mod overlay;
pub use overlay::*;
mod toast;
pub use toast::*;
mod pickers;
pub use pickers::*;
mod calendar;
pub use calendar::*;
mod command;
pub use command::{command_hotkey, CommandItem, CommandMenu};
mod chart;
pub use chart::*;
mod files;
pub use files::*;
// --- D: 7단계 (data table · toggle · input group · resizable · content)
mod data_table;
pub use data_table::*;
mod toggle;
pub use toggle::*;
mod input_group;
pub use input_group::*;
mod resizable;
pub use resizable::*;
mod content;
pub use content::*;
mod highlight;
// --- E: 8단계 (drag value · window · color picker · sub menu · locale)
mod drag_value;
pub use drag_value::*;
mod window;
pub use window::*;
mod color_picker;
pub use color_picker::*;

pub use button::*;
pub use theme::*;
pub use ultima_tokens as tokens;
pub use ultima_tokens::Theme;
pub use util::*;

/// 자주 쓰는 것 한 번에
pub mod prelude {
    pub use crate::{icons, Button, IconButton, IconVariant, Size, Theme, Variant};
    // B: navigation · data · disclosure · form
    pub use crate::{
        pagination_range, validate, Accordion, AppShell, Breadcrumb, BreadcrumbItem, CellAlign, Collapsible, Column, ErrorSummary, Form,
        FormSection, List, ListItem, NumberStepper, PageItem, Pagination, Rail, RailItem, RangeSlider, Rule, SettingRow, Sidebar, Slider,
        SortDirection, Step, Stepper, Tab, Table, Tabs, TagInput, TreeNode, TreeView,
    };
    pub use crate::{
        avatar_group, avatar_group_max, card_text, radio_group, skeleton_lines, Alert, AlertTone, Avatar, AvatarSize, AvatarTone, Badge, BadgeVariant, Banner,
        BannerTone, Card, Checkbox, Chip, EmptyState, Field, FileChip, FileIcon, FileIconSize, FileKind, FolderCard, Kbd, KbdBackground, Progress, ProgressTone,
        Radio, SegmentedControl, Select, Skeleton, Spinner, SpinnerSize, Switch, Tag, TagColor, Text, TextArea, TextInput, Tone,
    };
    pub use crate::{context_menu, dialog_footer, dropdown_menu, menu_separator, popover, show_toasts, toast, tooltip};
    pub use crate::{Combobox, Dialog, DialogSize, Drawer, DrawerSize, MenuItem, MultiSelect, PickerOption, Toast, ToastTone, TooltipExt};
    pub use crate::{Calendar, CalendarValue, Date, DatePicker};
    pub use crate::{chart_legend, command_hotkey, BarChart, CommandItem, CommandMenu, LineChart, Series};
    pub use crate::{Dropzone, UploadItem, UploadStatus};
    // D: 7단계
    pub use crate::{button_group, button_group_with, code, hover_card, split_button, BatchAction, ButtonGroupResponse, CodeBlock, DataTable, GroupButton, InlineEdit, InputGroup};
    pub use crate::{OtpInput, PasswordInput, Resizable, Separator, Timeline, TimelineItem, TimelineTone, Toggle, ToggleGroup};
    // E: 8단계
    pub use crate::{format_hotkey, set_kbd_background, set_strings, strings, sub_menu, sub_menu_width, ColorPicker, DragValue, SearchInput, Strings, Window};
}
