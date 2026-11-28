# AGENTS.md — Ultima for Rust (egui)

Guide for AI coding agents working **in** this repo or **building egui apps with** `ultima-egui`.
Doc comments and UI copy are Korean; keep that style.

## What this is

- Native Rust port of the **Ultima** design system (dark-first, flat: surface tones + 1px borders, radius 8/12, 32px controls).
  No webview — egui paints everything.
- Visual source of truth: Figma (`mypj_v2` · `Ultima`) and the web repo [`ultima`](https://github.com/officeshinyujun/ultima)
  (`src/styles/*.css` holds the exact metrics this port copies).
- Workspace crates:
  - `ultima-tokens` — tokens as consts: `DARK`/`LIGHT: Semantic`, `palette`, `spacing`, `foundation`, `typography`, `shadow`.
    `src/generated.rs` and `src/tokens.css` are **GENERATED** (don't edit).
  - `ultima-egui` — egui 0.37 theme + widgets. `assets/` (Wanted Sans OTF, lucide.ttf) and `src/icons.rs` are **GENERATED**.

Regenerating: clone this repo at `ultima/rust`, then in `ultima` run `npm run tokens` (or `npm run tokens:pull` to pull Figma first).

## Commands

```sh
cargo build -p ultima-egui --example gallery   # must be warning-free
cargo test  -p ultima-egui                      # unit + kittest interaction tests + snapshots
cargo run   -p ultima-egui --example gallery    # desktop gallery (dark/light toggle)
```

Snapshot tests (`tests/snap_*.rs`, `tests/snapshot.rs`) render offscreen with wgpu and write PNGs to
`target/ultima-snapshots/*.png` — **open them and compare with the web docs** after visual changes.
Gallery code lives in `examples/gallery_ui/{mod,a,b,c,d,e}.rs` and is shared by the example and the tests.

## Rules (follow these)

1. **Colors only via the current theme:** `let c = ultima_egui::colors(ui.ctx());` then `col(c.text_primary)` etc.
   Never hard-code `Color32` values. Fonts via `font(tokens::typography::B3)`, icons via `icon_font(size)` + `icons::*`,
   radii via `radius(tokens::foundation::RADIUS_MD)`, disabled via `fade(color, foundation::STATE_OPACITY_DISABLED)`.
2. **Hover backgrounds:** use `hover_fill(ui)` — it returns `state_hover_raised` inside popups/menus/modals automatically.
   Keyboard focus ring: `paint_focus_ring(ui, rect, radius)`. Selection in menus/lists = check icon only.
   Field hover border = `c.border_hover` (`border_strong` only for Checkbox/Radio outlines, selected cards, done steps).
3. **Widget shape:** builder struct implementing `egui::Widget` (`ui.add(X::new(..).opt(..))`) or `.show(ui, ..)` for containers.
   egui-style state: take `&mut bool` / `&mut String` / `&mut T`; persistent internal state in `ui.data_mut` keyed by `Id`.
4. **Ids:** `egui::Id::new` is deprecated in 0.37 → `Id::unique(salt)` (salt must be `Hash + Debug`).
5. **Manual placement:** don't use `ui.put` (it moves the parent cursor and causes overlaps in horizontal layouts) —
   use `ultima_egui::place(ui, rect, |ui| ui.add(widget))`. Wrap multi-row content inside `Frame::show` in `ui.vertical(..)`.
6. **Glyphs:** Wanted Sans has no ⌘ ⇧ ⌥ ↵ arrows, and kittest panics on missing glyphs — render shortcut text with
   `key_job(text, font, color)` (maps them to lucide icons).
7. **Accessibility:** set `resp.widget_info(.. egui::Role::..)`; text inputs without a hint need a name
   (`crate::input_group::name_node(&resp, "이름")`) — kittest fails the build on unnamed widgets. Label-less controls still need a name
   (`Switch::without_label(&mut v, "새 파일 알림")`). Icon buttons take a label (also used as tooltip).
8. **Metrics must match the web CSS** (sizes, paddings, radii, which token per state). When unsure, read
   `ultima/src/styles/{primitives,components}.css` and the React component for behavior.
9. **Add every new widget** to `prelude`, to a gallery part, and to a snapshot/interaction test.
10. **No hard-coded UI copy in widgets.** Built-in visible text and screen-reader names come from `crate::strings(ctx)`
    (`src/locale.rs`, `Strings::korean()` default / `Strings::english()`); keep a builder override (`.label()`, `.close_label()`,
    `.placeholder()` …) that wins. Key names mirror the web `UltimaStrings` (camelCase ↔ snake_case) — add new keys to both.
    **Never call `strings(ctx)` / `colors` inside a `widget_info(|| …)` or `accesskit_node_builder` closure** (the context is locked → deadlock);
    read it before.
11. **Commits:** Conventional-commit style. **Do not add AI co-author / "Generated with" trailers.**

## Using it (apps)

```toml
[dependencies]
egui = "0.37"
eframe = "0.37"
ultima-egui = { git = "https://github.com/officeshinyujun/ultima-rust" }
```

```rust
use ultima_egui::prelude::*;

// once at startup (eframe CreationContext)
ultima_egui::install(&cc.egui_ctx);               // fonts (Wanted Sans + lucide) + dark/light styles
ultima_egui::set_theme(&cc.egui_ctx, Theme::Dark);

// per frame
if ui.add(Button::new("업로드").secondary().leading_icon(icons::UPLOAD)).clicked() { /* … */ }
Field::new("이름").required().show(ui, |ui| ui.add(TextInput::new(&mut name).hint("홍길동")));
Field::new("이메일").required().error(Some("이메일 형식이 아니에요")).show(ui, |ui| ui.add(TextInput::new(&mut email)));
ui.add(Select::new("folder", &mut folder, [(0, "General Knowledge"), (1, "Onboarding")]));
ui.add(Slider::new(&mut size, 0.0..=100.0).show_value(true).format(|v| format!("{v:.0} MB")));
Tabs::new("tabs", &mut tab).tab("전체").tab(Tab::new("공유됨").count(3)).show(ui);

let r = ui.add(Button::new("정렬").secondary().trailing_icon(icons::CHEVRON_DOWN));
dropdown_menu(&r, 220.0, |ui| { ui.add(MenuItem::new("이름순")); menu_separator(ui); ui.add(MenuItem::new("삭제").danger()); });

ultima_egui::set_strings(ctx, Strings::english());   // English widget copy (default Korean)
ui.add(DragValue::new(&mut x).prefix("X").step(0.25));            // drag to change, click to type, ↑↓
let search = egui::Id::unique("app.search");
ui.add(SearchInput::new(&mut q).id(search));                      // focus from outside: ui.memory_mut(|m| m.request_focus(search))
ui.add(SearchInput::new(&mut q).hotkey(KeyboardShortcut::new(Modifiers::COMMAND, Key::K)).show_hotkey(false)); // ⌘K focus, Kbd hidden
ui.add(Kbd::new("esc").background(KbdBackground::None));      // or ::Color(c) · app-wide set_kbd_background(ctx, …)
ui.add(TextInput::new(&mut name).filled(false));                  // no background in any state, border only (Figma: Fill off)
ui.add(Button::new("취소").secondary().background(ultima_egui::col(ultima_egui::colors(ctx).bg_surface_2))); // Secondary = border only by default; background at rest (Figma: Background)
ui.add(Button::new("보관").soft());                               // fill only, no border (default bg/surface-3; .background(c) sets the fill)
Window::new("diag", "진단").open(&mut show_diag).resizable(true).footer(|ui| { ui.add(Button::new("닫기")); }).show(ctx, |ui| { /* … */ });
dropdown_menu(&r, 220.0, |ui| { sub_menu(ui, "가져오기", Some(icons::IMPORT), |ui| { ui.add(MenuItem::new("OBJ")); }); });
ui.add(ColorPicker::new(&mut accent).swatches(&[Color32::RED]));   // or .alpha(true) / .swatch_only().label("채우기")

Dialog::new("confirm", "폴더를 삭제할까요?").description("되돌릴 수 없어요.").show(ctx, &mut open, |ui| {
    dialog_footer(ui, |ui| { ui.add(Button::new("삭제").danger()); ui.add(Button::new("취소").secondary()); });
});
toast(ctx, Toast::success("파일 3개를 올렸어요").action("실행 취소", || {}));
ultima_egui::show_toasts(ctx);                    // once per frame, last
```

Widget catalog (`ultima_egui::prelude::*`):
- Actions: `Button IconButton` (`Variant` Primary · Secondary · Soft · Ghost · Danger · `Size` · `IconVariant`), `Toggle ToggleGroup` (single · multiple), `button_group(GroupButton)` · `button_group_with` (Variant: Secondary · Soft · Ghost) · `split_button`
- Text: `Text` (`Tone`)
- Inputs: `Field TextInput TextArea SearchInput DragValue ColorPicker Select Combobox MultiSelect(PickerOption) TagInput NumberStepper Checkbox Radio radio_group Switch Slider RangeSlider Calendar DatePicker(CalendarValue, Date) Dropzone InputGroup PasswordInput OtpInput InlineEdit`
  — every field-type input has `.filled(bool)` (default true; web `filled={false}`, Figma `Fill`). Inside widgets paint the field background with `crate::field::field_bg(ui, hovered, focused, filled)` / `pickers::paint_field(FieldLook { filled, .. })`.
- Display: `Badge Tag(TagColor) Chip Avatar avatar_group Kbd(KbdBackground) Spinner Skeleton skeleton_lines Progress FileIcon FileChip UploadItem Card card_text FolderCard List ListItem Table(Column) DataTable(BatchAction) TreeView(TreeNode) BarChart LineChart chart_legend(Series) EmptyState Alert Banner Separator CodeBlock(`.language("rust"|"tsx"|…)` = light built-in highlighter) code Timeline(TimelineItem, TimelineTone)`
- Navigation & layout: `Tabs Tab SegmentedControl Breadcrumb Pagination pagination_range Stepper Step AppShell Rail RailItem Sidebar Accordion Collapsible Resizable` (thin floating scrollbars are part of the theme)
- Overlays: `dropdown_menu context_menu MenuItem menu_separator sub_menu sub_menu_width Window popover hover_card tooltip/TooltipExt Dialog Drawer toast/Toast show_toasts CommandMenu CommandItem command_hotkey`
- Forms: `Form FormSection ErrorSummary SettingRow validate Rule`
- Locale: `Strings set_strings strings` (`Strings::korean()` default · `Strings::english()`)
- Theme/helpers: `install set_theme theme colors col font icon_font radius shadow paint_shadow hover_fill paint_focus_ring fade place key_job format_hotkey set_kbd_background tokens icons`
