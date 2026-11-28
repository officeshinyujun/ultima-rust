//! 갤러리 E: 8단계 (Drag Value · Search · id로 포커스 · 단축키 표시 · Fill 끄기 · Window · 하위 메뉴 · Color Picker · 영어 문구)
use super::section;
use egui::Color32;
use ultima_egui::prelude::*;
use ultima_egui::{col, colors, font, tokens::typography as ty};

fn with_state<T: Clone + Default + Send + Sync + 'static>(ui: &mut egui::Ui, key: &str, f: impl FnOnce(&mut egui::Ui, &mut T)) {
    let id = egui::Id::unique(("gallery-e", key));
    let mut v: T = ui.data_mut(|d| d.get_temp_mut_or_default::<T>(id).clone());
    f(ui, &mut v);
    ui.data_mut(|d| d.insert_temp(id, v));
}

#[derive(Clone)]
pub struct Transform {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub fov: f64,
}
impl Default for Transform {
    fn default() -> Self { Self { pos: [12.0, 0.5, -4.25], yaw: 35.0, fov: 60.0 } }
}

pub const SWATCHES: [Color32; 16] = [
    Color32::from_rgb(0xca, 0x5f, 0x28),
    Color32::from_rgb(0xe5, 0x48, 0x4d),
    Color32::from_rgb(0xf5, 0xa5, 0x24),
    Color32::from_rgb(0x46, 0xa7, 0x58),
    Color32::from_rgb(0x12, 0xa5, 0x94),
    Color32::from_rgb(0x3e, 0x63, 0xdd),
    Color32::from_rgb(0x8e, 0x4e, 0xc6),
    Color32::from_rgb(0xd6, 0x40, 0x9f),
    Color32::from_rgb(0xed, 0xed, 0xed),
    Color32::from_rgb(0xb4, 0xb4, 0xb4),
    Color32::from_rgb(0x7e, 0x7e, 0x7e),
    Color32::from_rgb(0x52, 0x52, 0x52),
    Color32::from_rgb(0x2e, 0x2e, 0x2e),
    Color32::from_rgb(0x1a, 0x1a, 0x1a),
    Color32::from_rgb(0x0a, 0x0a, 0x0a),
    Color32::from_rgb(0xff, 0xff, 0xff),
];

#[derive(Clone)]
pub struct Colors {
    pub accent: Color32,
    pub fill: Color32,
    pub stroke: Color32,
}
impl Default for Colors {
    fn default() -> Self {
        Self { accent: Color32::from_rgb(0xca, 0x5f, 0x28), fill: Color32::from_rgba_unmultiplied(0x3e, 0x63, 0xdd, 0x99), stroke: Color32::from_rgb(0xed, 0xed, 0xed) }
    }
}

/// 검색칸 · 이름칸 Id (바깥에서 포커스 주기 예시 · 테스트 공용)
pub fn search_id() -> egui::Id { egui::Id::unique("gallery-e.search") }
pub fn name_id() -> egui::Id { egui::Id::unique("gallery-e.name") }

/// 단축키 검색칸 Id (테스트 공용)
pub fn hotkey_search_id() -> egui::Id { egui::Id::unique("gallery-e.hotkey-search") }

/// 단축키로 포커스 — Kbd 보이기/숨기기 · 배경 (Figma: Search Input · Shortcut, Kbd · Background)
pub fn search_hotkeys(ui: &mut egui::Ui) {
    use egui::{Key, KeyboardShortcut, Modifiers};
    section(ui, "Search · 단축키 표시 · Kbd 배경", |ui| {
        with_state(ui, "hotkey", |ui, s: &mut [String; 4]| {
            let c = colors(ui.ctx());
            ui.add(SearchInput::new(&mut s[0]).id(hotkey_search_id()).hotkey(KeyboardShortcut::new(Modifiers::COMMAND, Key::K)).width(200.0));
            ui.add(SearchInput::new(&mut s[1]).hotkey(KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::G)).show_hotkey(false).width(200.0));
            ui.add(SearchInput::new(&mut s[2]).hotkey(KeyboardShortcut::new(Modifiers::COMMAND, Key::J)).hotkey_background(KbdBackground::None).width(200.0));
            ui.add(SearchInput::new(&mut s[3]).hotkey(KeyboardShortcut::new(Modifiers::COMMAND, Key::L)).hotkey_background(KbdBackground::Color(col(c.bg_surface_3))).width(200.0));
            ui.add(Kbd::new("esc"));
            ui.add(Kbd::new("esc").background(KbdBackground::None));
            ui.add(Kbd::new("esc").background(KbdBackground::Color(col(c.bg_surface_3))));
        });
    });
}

#[derive(Clone)]
pub struct Unfilled {
    pub text: [String; 3],
    pub sel: u8,
    pub num: f64,
    pub drag: f64,
    pub combo: Option<String>,
    pub date: Option<ultima_egui::Date>,
    pub color: Color32,
    pub otp: String,
    pub tags: Vec<String>,
    pub note: String,
}
impl Default for Unfilled {
    fn default() -> Self {
        Self {
            text: [String::new(), "litor".into(), String::new()],
            sel: 0,
            num: 4.0,
            drag: 12.5,
            combo: Some("a".into()),
            date: None,
            color: Color32::from_rgb(0x4f, 0x8c, 0xff),
            otp: "123".into(),
            tags: vec!["dark".into(), "flat".into()],
            note: String::new(),
        }
    }
}

/// 바탕 없는 입력 — `.filled(false)` (Figma: Fill 끄기). 왼쪽 기본, 오른쪽 바탕 없음
pub fn unfilled_fields(ui: &mut egui::Ui) {
    section(ui, "Fill 끄기 · filled(false)", |ui| {
        with_state(ui, "unfilled", |ui, s: &mut Unfilled| {
            let opts = [PickerOption::new("a", "Alpha"), PickerOption::new("b", "Beta")];
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for filled in [true, false] {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let k = filled as usize;
                        ui.add(SearchInput::new(&mut s.text[0]).filled(filled).width(160.0));
                        ui.add(TextInput::new(&mut s.text[1]).filled(filled).width(120.0).id_salt(("unfilled-text", k)).label("프로젝트 이름"));
                        ui.add(Select::new(("unfilled-sel", k), &mut s.sel, [(0, "Bezier"), (1, "Linear")]).filled(filled).width(120.0));
                        ui.add(DragValue::new(&mut s.drag).prefix("X").step(0.5).filled(filled).width(88.0));
                        ui.add(NumberStepper::new(&mut s.num).filled(filled).width(104.0));
                        ui.add(Combobox::new(("unfilled-combo", k), &opts, &mut s.combo).filled(filled).width(140.0));
                    });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let k = filled as usize;
                        ui.add(DatePicker::new(("unfilled-date", k), CalendarValue::Single(&mut s.date)).filled(filled).width(160.0));
                        ui.add(ColorPicker::new(&mut s.color).filled(filled).width(120.0).label(if filled { "채움 색" } else { "바탕 없는 색" }));
                        ui.add(ColorPicker::new(&mut s.color).swatch_only().filled(filled).label(if filled { "채움 견본" } else { "바탕 없는 견본" }));
                        ui.add(PasswordInput::new(("unfilled-pw", k), &mut s.text[2]).filled(filled).width(150.0));
                        let _ = OtpInput::new(("unfilled-otp", k), &mut s.otp).length(4).group(0).filled(filled).show(ui);
                        ui.scope(|ui| { ui.set_width(200.0); ui.add(TagInput::new(("unfilled-tags", k), &mut s.tags).filled(filled)); });
                    });
                }
                ui.add(TextArea::new(&mut s.note).hint("메모 (바탕 없음)").rows(2).filled(false).width(400.0));
            });
        });
    });
}

pub fn drag_values(ui: &mut egui::Ui) {
    section(ui, "Drag Value", |ui| {
        with_state(ui, "transform", |ui, t: &mut Transform| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for (i, axis) in ["X", "Y", "Z"].iter().enumerate() {
                        ui.add(DragValue::new(&mut t.pos[i]).prefix(*axis).step(0.25).width(96.0));
                    }
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add(DragValue::new(&mut t.yaw).prefix("Yaw").suffix("°").range(-180.0..=180.0).width(120.0));
                    ui.add(DragValue::new(&mut t.fov).prefix("FOV").suffix("°").range(10.0..=120.0).size(Size::Sm).width(104.0));
                    let mut off = 4.0;
                    ui.add(DragValue::new(&mut off).prefix("W").suffix("px").enabled(false).width(88.0));
                });
            });
        });
    });
}

pub fn focus_by_id(ui: &mut egui::Ui) {
    section(ui, "Search · id로 포커스", |ui| {
        with_state(ui, "search", |ui, s: &mut (String, String)| {
            ui.add(SearchInput::new(&mut s.0).id(search_id()).width(240.0));
            ui.add(TextInput::new(&mut s.1).hint("이름").label("이름").id(name_id()).width(200.0));
            if ui.add(Button::new("검색칸으로").secondary().size(Size::Sm).leading_icon(icons::SEARCH)).clicked() {
                ui.memory_mut(|m| m.request_focus(search_id()));
            }
            if ui.add(Button::new("이름칸으로").secondary().size(Size::Sm)).clicked() {
                ui.memory_mut(|m| m.request_focus(name_id()));
            }
        });
    });
}

pub fn windows(ui: &mut egui::Ui) {
    section(ui, "Window", |ui| {
        with_state(ui, "windows", |ui, s: &mut (bool, bool, bool, f64)| {
            if ui.add(Button::new("설정 창").secondary().leading_icon(icons::SETTINGS)).clicked() { s.0 = true; }
            if ui.add(Button::new("단축키 안내").secondary().leading_icon(icons::KEYBOARD)).clicked() { s.1 = true; }
            let ctx = ui.ctx().clone();
            let origin = ui.min_rect().left_top();
            if s.3 == 0.0 { s.3 = 8.0; }
            let (mut snap, mut grid) = (s.2, s.3);
            Window::new("gallery-settings", "보기 설정")
                .open(&mut s.0)
                .default_pos(origin + egui::vec2(0.0, 48.0))
                .resizable(true)
                .actions(|ui| { ui.add(IconButton::new(icons::ROTATE_CCW, "기본값으로").size(Size::Sm)); })
                .footer(|ui| {
                    ui.add(Button::new("적용").size(Size::Sm));
                    ui.add(Button::new("취소").secondary().size(Size::Sm));
                })
                .show(&ctx, |ui| {
                    ui.add(Switch::new(&mut snap, "격자에 맞추기"));
                    Field::new("격자 간격").show(ui, |ui| ui.add(DragValue::new(&mut grid).suffix("px").range(1.0..=256.0).width(120.0)));
                });
            Window::new("gallery-keys", "단축키")
                .open(&mut s.1)
                .default_pos(origin + egui::vec2(380.0, 48.0))
                .default_width(280.0)
                .show(&ctx, |ui| {
                    for (k, t) in [("⌘K", "명령 메뉴"), ("⌘F", "찾기"), ("⌘⇧H", "찾아 바꾸기")] {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(t).font(font(ty::B3)).color(col(colors(ui.ctx()).text_primary)));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.add(Kbd::new(k)));
                        });
                    }
                });
            s.2 = snap;
            s.3 = grid;
        });
    });
}

fn file_menu(ui: &mut egui::Ui) {
    ui.add(MenuItem::new("새 장면").icon(icons::FILE_PLUS).hint("⌘N"));
    ui.add(MenuItem::new("열기…").icon(icons::FOLDER_OPEN).hint("⌘O"));
    menu_separator(ui);
    sub_menu(ui, "가져오기", Some(icons::IMPORT), |ui| {
        ui.add(MenuItem::new("OBJ"));
        ui.add(MenuItem::new("FBX"));
        sub_menu(ui, "glTF", None, |ui| {
            ui.add(MenuItem::new(".gltf (텍스트)"));
            ui.add(MenuItem::new(".glb (바이너리)"));
        });
    });
    sub_menu(ui, "내보내기", Some(icons::SHARE), |ui| {
        ui.add(MenuItem::new("PNG"));
        ui.add(MenuItem::new("SVG"));
    });
    menu_separator(ui);
    ui.add(MenuItem::new("닫기").hint("⌘W"));
}

pub fn submenus(ui: &mut egui::Ui) {
    section(ui, "하위 메뉴", |ui| {
        let r = ui.add(Button::new("파일").secondary().trailing_icon(icons::CHEVRON_DOWN));
        dropdown_menu(&r, 220.0, file_menu);
        let (rect, area) = ui.allocate_exact_size(egui::vec2(220.0, 32.0), egui::Sense::click());
        let c = colors(ui.ctx());
        ui.painter().rect(rect, 8.0, col(c.bg_surface_1), egui::Stroke::new(1.0, col(c.border_subtle)), egui::StrokeKind::Inside);
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "오른쪽 클릭", font(ty::C1), col(c.text_tertiary));
        context_menu(&area, 220.0, file_menu);
    });
}

pub fn color_pickers(ui: &mut egui::Ui) {
    section(ui, "Color Picker", |ui| {
        with_state(ui, "colors", |ui, s: &mut Colors| {
            ui.add(ColorPicker::new(&mut s.accent).swatches(&SWATCHES).label("강조 색"));
            ui.add(ColorPicker::new(&mut s.fill).alpha(true).width(190.0).label("채우기"));
            ui.add(ColorPicker::new(&mut s.stroke).swatch_only().label("선 색"));
            ui.add(ColorPicker::new(&mut s.stroke).swatch_only().size(Size::Sm).label("선 색 (작게)"));
        });
    });
}

/// 영어 문구로 바꿔 보는 묶음 (스냅샷 · 예제 공용)
pub fn locale_sample(ui: &mut egui::Ui) {
    section(ui, "Locale", |ui| {
        with_state(ui, "locale", |ui, s: &mut (usize, f64, Vec<String>, Option<ultima_egui::Date>)| {
            if s.0 == 0 { s.0 = 3; s.1 = 2.0; }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 12.0;
                ui.horizontal(|ui| {
                    ui.add(Pagination::new(&mut s.0, 8));
                    ui.add(NumberStepper::new(&mut s.1).range(0.0..=9.0));
                });
                ui.add(TagInput::new("locale-tags", &mut s.2));
                ui.horizontal_top(|ui| {
                    let cal = ui.add(Calendar::new("locale-cal", CalendarValue::Single(&mut s.3)).today(ultima_egui::Date::new(2026, 11, 18)));
                    let _ = cal;
                    ui.vertical(|ui| {
                        ui.set_width(320.0);
                        Alert::new(AlertTone::Info, "Strings").description("set_strings(ctx, Strings::english())").closable(true).show(ui);
                        let _ = Dropzone::new().show(ui);
                    });
                });
            });
        });
    });
}

pub fn gallery(ui: &mut egui::Ui) {
    drag_values(ui);
    focus_by_id(ui);
    search_hotkeys(ui);
    unfilled_fields(ui);
    windows(ui);
    submenus(ui);
    color_pickers(ui);
    ui.horizontal(|ui| {
        let mut en = ui.data(|d| d.get_temp::<bool>(egui::Id::unique("gallery-e.en"))).unwrap_or(false);
        if ui.add(Switch::new(&mut en, "영어 문구 (Strings::english)")).changed() {
            ultima_egui::set_strings(ui.ctx(), if en { Strings::english() } else { Strings::korean() });
        }
        ui.data_mut(|d| d.insert_temp(egui::Id::unique("gallery-e.en"), en));
    });
    ui.add_space(12.0);
    locale_sample(ui);
}
