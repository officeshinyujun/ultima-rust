# Ultima for Rust (egui)

Figma(Ultima) 디자인 시스템을 **순수 네이티브 Rust**로. 웹뷰 없이 egui가 GPU로 직접 그립니다.

| crate | 내용 |
|---|---|
| `ultima-tokens` | Figma 토큰 상수 — `DARK` · `LIGHT` semantic 색, `palette`, `spacing`, `foundation`(radius · size · state · motion), `typography`, `shadow`. 어떤 Rust UI에서도 쓸 수 있음 |
| `ultima-egui` | egui 0.37 테마(폰트 Wanted Sans · lucide 아이콘 · 다크/라이트) + 위젯 |

## 쓰기

```toml
[dependencies]
egui = "0.37"
eframe = "0.37"
ultima-egui = { git = "https://github.com/officeshinyujun/ultima-rust" }
```

```rust
use ultima_egui::prelude::*;

// 앱 시작 때 한 번
ultima_egui::install(&cc.egui_ctx);
ultima_egui::set_theme(&cc.egui_ctx, Theme::Dark);

// 그리기
if ui.add(Button::new("업로드").secondary().leading_icon(icons::UPLOAD)).clicked() { /* … */ }
let r = ui.add(Button::new("정렬").secondary().trailing_icon(icons::CHEVRON_DOWN));
dropdown_menu(&r, 220.0, |ui| { ui.add(MenuItem::new("이름순")); });
ultima_egui::show_toasts(ctx); // 프레임 마지막에
```

- 색은 `ultima_egui::colors(ctx)` (지금 테마의 semantic), 글꼴은 `font(tokens::typography::B3)`.
- 아이콘은 lucide 폰트: `icons::FOLDER` 같은 `char` 상수 (2,300여 개).
- 떠 있는 면(팝업 · 메뉴 · 모달) 안에서는 hover가 자동으로 `state/hover-raised`로 바뀝니다.
- 위젯 안 문구(닫기 · 지우기 · 화면 낭독기 이름 · 명령 메뉴 안내 …)는 `Strings` — 기본 한국어.
  영어 UI는 `ultima_egui::set_strings(ctx, Strings::english())`, 일부만 바꾸려면 `Strings { close: "Dismiss".into(), ..Strings::english() }`.
  위젯마다 있는 빌더(`.close_label()` · `.label()` · `.remove_label()` · `.placeholder()`)가 이깁니다.

```rust
ui.add(DragValue::new(&mut yaw).prefix("Y").suffix("°").range(-180.0..=180.0)); // 끌어서 값 조절, 클릭하면 입력
let search = egui::Id::unique("app.search");
ui.add(SearchInput::new(&mut q).id(search));                                   // 바깥에서 포커스: request_focus(search)
Window::new("settings", "설정").open(&mut show).resizable(true).show(ctx, |ui| { /* … */ }); // 모달 아닌 도구 창
dropdown_menu(&r, 220.0, |ui| { sub_menu(ui, "가져오기", Some(icons::IMPORT), |ui| { ui.add(MenuItem::new("OBJ")); }); });
ui.add(ColorPicker::new(&mut color).alpha(true).swatches(&[/* … */]));
```

## 갤러리 · 스냅샷

```sh
cargo run -p ultima-egui --example gallery      # 데스크톱 갤러리
cargo test -p ultima-egui                       # 위젯 테스트 + target/ultima-snapshots/*.png
```

## 토큰 · 자산 갱신

토큰 · 폰트 · 아이콘은 웹 저장소 [ultima](https://github.com/officeshinyujun/ultima)에서 만들어 이 저장소에 넣습니다.
이 저장소를 `ultima/rust`에 두고 `ultima`에서 `npm run tokens` (Figma에서 다시 받으려면 `npm run tokens:pull`)를 실행하면
`ultima-tokens/src/generated.rs` · `tokens.css`, `ultima-egui/assets` (폰트 · lucide 폰트), `ultima-egui/src/icons.rs`가 갱신됩니다.

라이선스: 코드 MIT · Wanted Sans OFL-1.1 (`assets/fonts/OFL.txt`) · lucide ISC (`assets/LUCIDE-LICENSE`).
