//! 갤러리 A: 기본 부품 (text · field · choice · badge · avatar · segmented · status · file · card · alert · empty)
use super::section;
use ultima_egui::prelude::*;

/// 데모 상태를 ui 메모리에 두고 꺼내 쓴다 (함수가 `fn(&mut Ui)`로 남도록)
fn with_state<T: Clone + Default + Send + Sync + 'static>(ui: &mut egui::Ui, key: &str, f: impl FnOnce(&mut egui::Ui, &mut T)) {
    let id = egui::Id::unique(("gallery-a", key));
    let mut v: T = ui.data_mut(|d| d.get_temp_mut_or_default::<T>(id).clone());
    f(ui, &mut v);
    ui.data_mut(|d| d.insert_temp(id, v));
}

#[derive(Clone)]
struct Form {
    name: String,
    email: String,
    search: String,
    bio: String,
    folder: u8,
}
impl Default for Form {
    fn default() -> Self {
        Self { name: "신유준".into(), email: "yujun@".into(), search: String::new(), bio: String::new(), folder: 0 }
    }
}

#[derive(Clone)]
struct Choices {
    a: bool,
    b: bool,
    c: bool,
    radio: u8,
    sw1: bool,
    sw2: bool,
    seg: u8,
    seg2: u8,
    chip: [bool; 3],
    tags: Vec<String>,
}
impl Default for Choices {
    fn default() -> Self {
        Self { a: true, b: false, c: true, radio: 1, sw1: true, sw2: false, seg: 0, seg2: 1, chip: [true, false, false], tags: vec!["디자인".into(), "온보딩".into(), "리서치".into()] }
    }
}

pub fn gallery(ui: &mut egui::Ui) {
    section(ui, "Text", |ui| {
        ui.vertical(|ui| {
            ui.add(Text::h3("Knowledge Base"));
            ui.add(Text::s1("섹션 제목 S1"));
            ui.add(Text::s2("소제목 S2"));
            ui.add(Text::b3("본문 B3 — 다른 팀원에게 보이는 정보예요.").secondary());
            ui.add(Text::c1("캡션 C1 · 2일 전").tertiary());
            ui.add(Text::label("Label"));
            ui.add(Text::b4("브랜드 링크").tone(Tone::Brand));
        });
    });

    with_state::<Form>(ui, "form", |ui, f| {
        super::section(ui, "Field · TextInput · TextArea · Select", |ui| {
            let col_w = 280.0;
            ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(16.0, 20.0);
            ui.horizontal_top(|ui| {
            ui.allocate_ui(egui::vec2(col_w, 0.0), |ui| {
                ui.set_width(col_w);
                Field::new("이름").required().show(ui, |ui| ui.add(TextInput::new(&mut f.name).hint("홍길동")));
            });
            ui.allocate_ui(egui::vec2(col_w, 0.0), |ui| {
                ui.set_width(col_w);
                Field::new("이메일").required().error(Some("이메일 형식이 아니에요")).show(ui, |ui| ui.add(TextInput::new(&mut f.email)));
            });
            ui.allocate_ui(egui::vec2(col_w, 0.0), |ui| {
                ui.set_width(col_w);
                Field::new("회사").optional().helper("팀원에게만 보여요").show(ui, |ui| ui.add(TextInput::new(&mut f.search).hint("(선택)")));
            });
            });
            ui.horizontal_top(|ui| {
            ui.allocate_ui(egui::vec2(col_w, 0.0), |ui| {
                ui.set_width(col_w);
                Field::unlabeled().show(ui, |ui| ui.add(TextInput::new(&mut f.search).hint("Search…").leading_icon(icons::SEARCH)));
            });
            ui.allocate_ui(egui::vec2(col_w, 0.0), |ui| {
                ui.set_width(col_w);
                Field::new("폴더").show(ui, |ui| {
                    ui.add(Select::new("folder", &mut f.folder, [(0, "General Knowledge"), (1, "Onboarding"), (2, "Documents")]))
                });
            });
            ui.allocate_ui(egui::vec2(col_w, 0.0), |ui| {
                ui.set_width(col_w);
                Field::new("비활성").show(ui, |ui| ui.add(TextInput::new(&mut f.name).enabled(false)));
            });
            });
            ui.allocate_ui(egui::vec2(col_w * 2.0 + 12.0, 0.0), |ui| {
                ui.set_width(col_w * 2.0 + 12.0);
                Field::new("소개").helper("최대 200자").show(ui, |ui| ui.add(TextArea::new(&mut f.bio).hint("어떤 일을 하는지 적어 주세요")));
            });
            });
        });
    });

    with_state::<Choices>(ui, "choices", |ui, s| {
        section(ui, "Checkbox · Radio · Switch", |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.add(Checkbox::new(&mut s.a, "새 파일 알림"));
                ui.add(Checkbox::new(&mut s.b, "주간 요약 메일"));
                ui.add(Checkbox::new(&mut s.c, "일부 선택").indeterminate(true));
                ui.add(Checkbox::new(&mut s.a, "비활성").enabled(false));
            });
            ui.add_space(24.0);
            ui.vertical(|ui| {
                radio_group(ui, &mut s.radio, &[(0, "모두에게 공개"), (1, "팀에게만"), (2, "나만 보기")]);
            });
            ui.add_space(24.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                ui.add(Switch::new(&mut s.sw1, "멘션 알림"));
                ui.add(Switch::new(&mut s.sw2, "자동 저장"));
                ui.add(Switch::new(&mut s.sw1, "비활성").enabled(false));
            });
        });
        section(ui, "Badge · Tag · Chip", |ui| {
            ui.add(Badge::new(12));
            ui.add(Badge::new("NEW").brand());
            ui.add(Badge::new(3).danger());
            Tag::new("초안").show(ui);
            Tag::new("추천").color(TagColor::Brand).show(ui);
            Tag::new("완료").color(TagColor::Success).show(ui);
            Tag::new("검토 중").color(TagColor::Warning).show(ui);
            Tag::new("실패").color(TagColor::Danger).show(ui);
            Tag::new("새 버전").color(TagColor::Info).show(ui);
            let mut remove = None;
            for (i, t) in s.tags.iter().enumerate() {
                if Tag::new(t.as_str()).color(TagColor::Brand).removable(true).show(ui).removed { remove = Some(i); }
            }
            if let Some(i) = remove { s.tags.remove(i); }
            for (i, l) in ["전체", "PDF", "이미지"].iter().enumerate() {
                if ui.add(Chip::new(*l, s.chip[i]).icon(if i == 0 { icons::LAYERS } else { icons::FILE })).clicked() { s.chip[i] = !s.chip[i]; }
            }
        });
        section(ui, "Avatar · SegmentedControl", |ui| {
            ui.add(Avatar::new("신").size(AvatarSize::Xs));
            ui.add(Avatar::new("Kevin Lee").size(AvatarSize::Sm));
            ui.add(Avatar::new("mia@mail.com"));
            ui.add(Avatar::new("신유준").size(AvatarSize::Lg).tone(AvatarTone::Brand));
            ui.add(Avatar::new("Anna Berg").size(AvatarSize::Xl).tone(AvatarTone::Success));
            avatar_group(ui, [Avatar::new("Kevin"), Avatar::new("Anna").tone(AvatarTone::Info), Avatar::new("Mia").tone(AvatarTone::Brand), Avatar::new("Leo"), Avatar::new("정민"), Avatar::new("Sora")]);
            ui.add_space(12.0);
            ui.add(SegmentedControl::new(&mut s.seg, [(0, "Folders"), (1, "Tags")]));
            ui.add(SegmentedControl::new(&mut s.seg2, [(0, "그리드"), (1, "목록")]).icons(&[icons::LAYOUT_GRID, icons::LIST]).size(Size::Sm));
        });
    });

    section(ui, "Kbd · Spinner · Skeleton · Progress", |ui| {
        ui.add(Kbd::new("⌘K"));
        ui.add(Kbd::new("Shift"));
        ui.add(Spinner::new().size(SpinnerSize::Sm));
        ui.add(Spinner::new());
        ui.add(Spinner::new().size(SpinnerSize::Lg));
        ui.allocate_ui(egui::vec2(240.0, 0.0), |ui| {
            ui.set_width(240.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 10.0;
                ui.add(Progress::new(0.6));
                ui.add(Progress::new(1.0).tone(ProgressTone::Success).show_value(true));
                ui.add(Progress::new(0.35).tone(ProgressTone::Danger).show_value(true));
                ui.add(Progress::indeterminate());
            });
        });
        ui.allocate_ui(egui::vec2(240.0, 0.0), |ui| {
            ui.set_width(240.0);
            ui.horizontal(|ui| {
                ui.add(Skeleton::circle(32.0));
                ui.vertical(|ui| { skeleton_lines(ui, 3); });
            });
        });
    });

    section(ui, "FileIcon · FileChip", |ui| {
        for n in ["Guide.pdf", "Roadmap.docx", "Q3.xlsx", "Deck.key", "shot.png", "intro.mp4", "src.zip", "app.rs", "notes"] {
            ui.add(FileIcon::new(n));
        }
        ui.add(FileIcon::new("Big.pdf").size(FileIconSize::Lg));
        ui.add(FileIcon::new("small.pdf").size(FileIconSize::Sm));
        FileChip::new("Onboarding-Guide.pdf").bytes(2_516_582).removable(true).show(ui);
        FileChip::new("Q3-Metrics.xlsx").bytes(48_200).clickable(true).show(ui);
    });

    with_state::<u8>(ui, "card", |ui, sel| {
        section(ui, "Card · FolderCard", |ui| {
          ui.vertical(|ui| {
          ui.horizontal_top(|ui| {
            ui.allocate_ui(egui::vec2(260.0, 0.0), |ui| {
                ui.set_width(260.0);
                Card::new().show(ui, |ui| {
                    ui.add(Text::s2("기본 카드"));
                    ui.add(Text::b3("surface-1 + border/subtle, radius 12, 패딩 16").secondary());
                });
            });
            ui.allocate_ui(egui::vec2(260.0, 0.0), |ui| {
                ui.set_width(260.0);
                Card::new().interactive().show(ui, |ui| card_text(ui, "클릭 가능한 카드", Some("hover 시 surface-2")));
            });
          });
          ui.horizontal_top(|ui| {
            for (i, (t, m)) in [("Onboarding", "15 Files"), ("Integrations", "5 Files"), ("Documents", "10 Files")].iter().enumerate() {
                if ui.add(FolderCard::new(*t).meta(*m).selected(*sel == i as u8).width(220.0)).clicked() { *sel = i as u8; }
            }
          });
          });
        });
    });

    with_state::<bool>(ui, "alert-closed", |ui, closed| {
        section(ui, "Alert · Banner", |ui| {
          ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 16.0;
            ui.allocate_ui(egui::vec2(600.0, 0.0), |ui| {
                ui.set_width(600.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 12.0;
                    if !*closed && Alert::new(AlertTone::Info, "새 버전을 쓸 수 있어요").description("새로고침하면 Ultima 2.4가 적용돼요.").closable(true).show(ui).closed {
                        *closed = true;
                    }
                    Alert::new(AlertTone::Success, "동기화가 끝났어요").closable(true).show(ui);
                    Alert::new(AlertTone::Warning, "저장 공간이 거의 찼어요")
                        .description("50 GB 중 46 GB를 쓰고 있어요.")
                        .show_actions(ui, Some(|ui: &mut egui::Ui| { ui.add(Button::new("업그레이드").size(Size::Sm)); ui.add(Button::new("정리하기").secondary().size(Size::Sm)); }));
                    Alert::new(AlertTone::Danger, "연결이 끊겼어요").description("변경 사항이 저장되지 않을 수 있어요.").closable(true).show(ui);
                });
            });
            ui.allocate_ui(egui::vec2(900.0, 0.0), |ui| {
                ui.set_width(900.0);
                ui.spacing_mut().item_spacing.y = 8.0;
                Banner::new(BannerTone::Neutral, "정기 점검: 11월 20일 02:00 – 03:00 동안 업로드가 멈춰요.").action("자세히").closable(true).show(ui);
                Banner::new(BannerTone::Brand, "새 기능: 폴더를 끌어다 정리할 수 있어요.").show(ui);
                Banner::new(BannerTone::Warning, "저장 공간이 거의 찼어요.").closable(true).show(ui);
            });
          });
        });
    });

    section(ui, "EmptyState", |ui| {
        ui.allocate_ui(egui::vec2(480.0, 0.0), |ui| {
            ui.set_width(480.0);
            Card::new().padding(0.0).show(ui, |ui| {
                EmptyState::new("폴더가 비어 있어요").description("파일을 끌어다 놓거나 새로 만들어 시작하세요.").show_actions(ui, |ui| {
                    ui.add(Button::new("업로드").secondary().leading_icon(icons::UPLOAD));
                    ui.add(Button::new("새 폴더").leading_icon(icons::PLUS));
                });
            });
        });
    });
}
