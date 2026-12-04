mod common;
use common::*;
use eframe::egui::{self, Color32, FontFamily, TextStyle};
use thesis_linter::theme::{self, Theme, contrast_ratio};

fn hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

#[test]
fn theme_tokens_meet_contrast_floor() {
    let t = Theme::almanac();
    let table = [
        (t.paper, "#C4CBD2"),
        (t.paper_2, "#BBC2C8"),
        (t.paper_3, "#AEB5BB"),
        (t.sheet, "#E5EAEF"),
        (t.ink, "#060E15"),
        (t.ink_2, "#182027"),
        (t.muted, "#3B434B"),
        (t.rule, "#A1A9AF"),
        (t.rule_2, "#2B343B"),
        (t.accent, "#970D63"),
        (t.accent_2, "#75004B"),
        (t.accent_ink, "#F2F6F9"),
        (t.focus, "#9D0367"),
        (t.error, "#941714"),
        (t.success, "#005725"),
    ];
    for (token, want) in table {
        assert_eq!(hex(token), want);
    }

    let mut pairs = Vec::new();
    for fg in [t.ink, t.ink_2, t.muted] {
        for bg in [t.paper, t.paper_2, t.paper_3, t.sheet] {
            pairs.push((fg, bg, 4.5));
        }
    }
    for fg in [t.accent, t.error, t.success] {
        for bg in [t.paper, t.paper_2, t.sheet] {
            pairs.push((fg, bg, 4.5));
        }
    }
    for bg in [t.accent, t.accent_2] {
        pairs.push((t.accent_ink, bg, 4.5));
    }
    for bg in [t.paper, t.sheet] {
        pairs.push((t.focus, bg, 3.0));
    }
    for (fg, bg, floor) in pairs {
        let ratio = contrast_ratio(fg, bg);
        assert!(
            ratio >= floor,
            "{} on {}: {ratio:.2} < {floor}",
            hex(fg),
            hex(bg)
        );
    }
    assert!((contrast_ratio(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);

    let ctx = egui::Context::default();
    t.apply(&ctx);
    let style = ctx.global_style();
    assert!(!style.visuals.dark_mode);
    assert_eq!(style.visuals.panel_fill, t.paper);
    assert_eq!(style.spacing.item_spacing, egui::vec2(8.0, 8.0));
    assert_eq!(style.spacing.button_padding, egui::vec2(12.0, 6.0));
    let sel = &style.visuals.selection;
    assert!(contrast_ratio(sel.stroke.color, sel.bg_fill) >= 4.5);
}

#[test]
fn bundled_fonts_are_installed() {
    let ctx = egui::Context::default();
    theme::install_fonts(&ctx);
    let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
    output.textures_delta.clear();
    let first = |family: FontFamily| ctx.fonts(|f| f.definitions().families[&family][0].clone());
    assert_eq!(first(FontFamily::Proportional), "HankenGrotesk-Regular");
    assert_eq!(first(FontFamily::Monospace), "IBMPlexMono-Regular");
    assert_eq!(first(theme::semibold()), "HankenGrotesk-SemiBold");
    assert_eq!(first(theme::italic()), "HankenGrotesk-Italic");
    let style = ctx.global_style();
    assert_eq!(style.text_styles[&TextStyle::Body].size, 15.0);
    assert_eq!(style.text_styles[&TextStyle::Small].size, 13.0);
    assert_eq!(style.text_styles[&TextStyle::Heading].size, 21.0);
    assert_eq!(style.text_styles[&theme::section()].size, 17.5);
    assert_eq!(
        style.text_styles[&TextStyle::Heading].family,
        theme::semibold()
    );
}

use thesis_linter::config::ProfileStore;
use thesis_linter::gui::{FilterTab, ThesisLinterApp, ViewState, label_for};
use thesis_linter::linter::Violation;

const THEME: Theme = Theme::almanac();

fn new_app(d: &std::path::Path) -> ThesisLinterApp {
    ThesisLinterApp::new(ProfileStore::new(d.join("profiles")))
}

/// A document with every violation code, the margin finding at paragraph 0.
fn every_code_doc(path: &std::path::Path) {
    let bad = "<w:p><w:pPr><w:spacing w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:r>\
<w:rPr><w:rFonts w:ascii=\"Arial\" w:hAnsi=\"Arial\"/><w:sz w:val=\"24\"/></w:rPr>\
<w:t xml:space=\"preserve\">TODO dua  spasi framework (Smith, 2020)</w:t></w:r></w:p>";
    let body = format!(
        "{}{}{bad}{}",
        heading_para("BAB 1", "center"),
        good_para("Gambar 1-1 Salah"),
        sect_pr(1440, 1440, 1440, 1440)
    );
    write_docx(path, &document_xml(&body));
}

fn texts(drawn: &[Drawn]) -> Vec<&str> {
    drawn.iter().map(|d| d.text.as_str()).collect()
}

#[test]
fn empty_state_shows_open_prompt() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = new_app(tmp.path());
    assert_eq!(app.view_state(), ViewState::Empty);
    let drawn = render(&mut app, 1280.0, 800.0);
    let t = texts(&drawn);
    assert!(
        t.contains(&"Open a thesis (.docx) or drop it here."),
        "{t:?}"
    );
    assert!(t.contains(&"Open thesis…"), "{t:?}");
    for head in ["Code", "Paragraph", "Finding", "Fix and save copy…"] {
        assert!(!t.contains(&head), "{head} drawn in the empty state");
    }
}

#[test]
fn clean_and_filtered_empty_states() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let clean = d.join("clean.docx");
    write_docx(
        &clean,
        &document_xml(&format!("{}{}", good_para("Isi."), good_sect_pr())),
    );
    let mut app = new_app(d);
    app.load_file(&clean);
    assert_eq!(app.view_state(), ViewState::Clean);
    let drawn = render(&mut app, 1280.0, 800.0);
    let done = drawn
        .iter()
        .find(|s| s.text == "No violations found.")
        .expect("clean message drawn");
    assert_eq!(done.color, THEME.success);
    assert!(texts(&drawn).iter().any(|t| t.contains("default_kampus")));

    let layout_only = d.join("margins.docx");
    write_docx(
        &layout_only,
        &document_xml(&format!(
            "{}{}",
            good_para("Isi."),
            sect_pr(1440, 1440, 1440, 1440)
        )),
    );
    app.load_file(&layout_only);
    assert_eq!(app.view_state(), ViewState::Findings);
    app.filter = FilterTab::Structure;
    assert_eq!(app.view_state(), ViewState::FilteredEmpty);
    let drawn = render(&mut app, 1280.0, 800.0);
    let none = drawn
        .iter()
        .find(|s| s.text == "No Structure findings.")
        .expect("filtered-empty message drawn");
    assert_eq!(none.color, THEME.muted);
}

#[test]
fn error_status_uses_error_color() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = new_app(tmp.path());
    let status_color = |app: &mut ThesisLinterApp| {
        let status = app.status.clone();
        let drawn = render(app, 1280.0, 800.0);
        drawn
            .iter()
            .find(|s| s.text == status)
            .unwrap_or_else(|| panic!("status {status:?} not drawn"))
            .color
    };
    assert_eq!(status_color(&mut app), THEME.muted);
    app.load_file(&tmp.path().join("missing.docx"));
    assert!(app.status.starts_with("Error"));
    assert_eq!(app.view_state(), ViewState::Empty);
    assert_eq!(status_color(&mut app), THEME.error);
}

#[test]
fn findings_rows_show_label_code_and_paragraph() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("in.docx");
    every_code_doc(&doc);
    let mut app = new_app(tmp.path());
    app.load_file(&doc);
    let drawn = render(&mut app, 1280.0, 4000.0);
    let t = texts(&drawn);
    let codes = [
        ("MARGIN_ERROR", "Page margin"),
        ("FONT_ERROR", "Font"),
        ("SPACING_ERROR", "Line spacing"),
        ("HEADING_ERROR", "Chapter heading"),
        ("CAPTION_SEQ_ERROR", "Caption numbering"),
        ("CITATION_ORPHAN", "Citation without reference"),
        ("DRAFT_TOKEN_ERROR", "Draft marker"),
        ("DOUBLE_SPACE_ERROR", "Double space"),
        ("FOREIGN_TERM_NOT_ITALIC", "Foreign term not italic"),
    ];
    for (code, human) in codes {
        assert_eq!(label_for(code), human);
        assert!(t.contains(&code), "{code} not drawn");
        assert!(t.contains(&human), "{human} not drawn");
    }
    assert_eq!(label_for("NEW_CODE"), "NEW_CODE");
    let body = app.violations.iter().find(|v| v.paragraph > 0).unwrap();
    let para = format!("¶ {}", body.paragraph);
    let para_shape = drawn.iter().find(|d| d.text == para).expect("¶ drawn");
    assert_eq!(para_shape.color, THEME.ink_2);
    assert!(app.violations.iter().any(|v| v.paragraph == 0));
    assert!(t.contains(&"Document"));
    for v in &app.violations {
        assert!(t.contains(&v.message.as_str()), "{} not drawn", v.message);
    }
}

#[test]
fn filter_tabs_show_counts() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("in.docx");
    every_code_doc(&doc);
    let mut app = new_app(tmp.path());
    app.load_file(&doc);
    let drawn = render(&mut app, 1280.0, 800.0);
    let t = texts(&drawn);
    for tab in FilterTab::ALL {
        app.filter = tab;
        let want = format!("{} {}", tab.label(), app.filtered().len());
        assert!(t.contains(&want.as_str()), "{want} not drawn in {t:?}");
    }
}

#[test]
fn layout_fits_800x600_with_long_findings() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join(format!("{}.docx", "a".repeat(115)));
    assert_eq!(doc.file_name().unwrap().len(), 120);
    every_code_doc(&doc);
    let mut app = new_app(tmp.path());
    app.load_file(&doc);
    let long: String = (0..80).map(|i| format!("w{:03} ", i % 1000)).collect();
    assert_eq!(long.len(), 400);
    app.violations.truncate(2);
    app.violations.insert(
        0,
        Violation {
            code: "FONT_ERROR".into(),
            message: long.clone(),
            paragraph: 7,
        },
    );
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let drawn = render(&mut app, 800.0, 600.0);
    assert!(
        drawn.iter().any(|d| d.text == long),
        "long message not drawn"
    );
    for d in &drawn {
        assert!(d.clip.contains_rect(d.rect), "{:?} clipped", d.text);
        assert!(screen.contains_rect(d.rect), "{:?} off screen", d.text);
    }
}

fn every_token() -> [Color32; 15] {
    let t = THEME;
    [
        t.paper,
        t.paper_2,
        t.paper_3,
        t.sheet,
        t.ink,
        t.ink_2,
        t.muted,
        t.rule,
        t.rule_2,
        t.accent,
        t.accent_2,
        t.accent_ink,
        t.focus,
        t.error,
        t.success,
    ]
}

fn assert_only_tokens(scene: &Scene, state: &str) {
    let tokens = every_token();
    for c in scene.colors() {
        assert!(
            c.a() == 0 || tokens.contains(&c),
            "{state}: {} (alpha {}) is not a Theme token",
            hex(c),
            c.a()
        );
    }
}

/// The text shape `text` nearest the top left (`first`) or bottom right (`!first`) of the window.
fn find<'a>(scene: &'a Scene, text: &str, first: bool) -> &'a Drawn {
    let mut all: Vec<&Drawn> = scene.texts.iter().filter(|d| d.text == text).collect();
    all.sort_by(|a, b| (a.rect.min.x + a.rect.min.y).total_cmp(&(b.rect.min.x + b.rect.min.y)));
    let pick = if first { all.first() } else { all.last() };
    pick.copied()
        .unwrap_or_else(|| panic!("{text:?} not drawn"))
}

#[test]
fn every_drawn_color_is_a_token() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("in.docx");
    every_code_doc(&doc);
    let mut app = new_app(tmp.path());
    let mut gui = Gui::new(1280.0, 800.0);

    let empty = gui.settle(&mut app, 30);
    assert_only_tokens(&empty, "empty state");
    let open = find(&empty, "Open thesis…", true).rect.center();
    assert_only_tokens(&gui.hover(&mut app, open), "hovered Open thesis…");

    app.load_file(&doc);
    let findings = gui.settle(&mut app, 30);
    assert_only_tokens(&findings, "findings state");
    for caption in ["Export HTML report…", "Fix and save copy…"] {
        let at = find(&findings, caption, true).rect.center();
        assert_only_tokens(&gui.hover(&mut app, at), caption);
    }

    let name = find(&findings, "default_kampus", true).rect.center();
    gui.click(&mut app, name);
    gui.key(&mut app, egui::Key::A, egui::Modifiers::COMMAND);
    let typing = gui.settle(&mut app, 20);
    assert!(
        gui.ctx.memory(|m| m.focused()).is_some(),
        "Profile name field not focused"
    );
    assert_only_tokens(&typing, "focused Profile name after Ctrl+A");

    gui.key(&mut app, egui::Key::Escape, egui::Modifiers::NONE);
    let switcher = find(&findings, "default_kampus", false).rect.center();
    let combo = gui.click(&mut app, switcher);
    assert!(
        combo
            .texts
            .iter()
            .filter(|d| d.text == "default_kampus")
            .count()
            >= 3,
        "profile combo box not open"
    );
    assert_only_tokens(&combo, "open profile combo box");
}

/// The topmost opaque fill painted under `pos`.
fn fill_at(scene: &Scene, pos: egui::Pos2) -> Color32 {
    scene
        .fills
        .iter()
        .rev()
        .find(|p| p.color.a() == 255 && p.rect.contains(pos) && p.clip.contains(pos))
        .map(|p| p.color)
        .unwrap_or_else(|| panic!("no fill under {pos:?}"))
}

#[test]
fn hover_changes_fill_in_every_region() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("in.docx");
    every_code_doc(&doc);
    let mut app = new_app(tmp.path());
    app.load_file(&doc);
    let mut gui = Gui::new(1280.0, 800.0);
    let away = egui::pos2(1270.0, 790.0);
    let start = gui.settle(&mut app, 30);
    for caption in [
        "Open thesis…",
        "Save profile",
        "Typography",
        "Export HTML report…",
    ] {
        let at = find(&start, caption, true).rect.center();
        let resting = gui.hover(&mut app, away);
        let rest = fill_at(&resting, at);
        if caption == "Typography" {
            let boxed = resting
                .strokes
                .iter()
                .any(|p| p.color.a() > 0 && p.width > 0.0 && p.rect.contains(at));
            assert!(!boxed, "a box is drawn around the resting {caption} head");
        }
        let hover = fill_at(&gui.hover(&mut app, at), at);
        gui.frame(&mut app, vec![button(at, true)]);
        let press = fill_at(&gui.settle(&mut app, 10), at);
        gui.frame(
            &mut app,
            vec![egui::Event::PointerMoved(away), button(away, false)],
        );
        assert_ne!(
            rest,
            hover,
            "{caption}: hover fill {} equals rest",
            hex(hover)
        );
        assert_ne!(
            hover,
            press,
            "{caption}: press fill {} equals hover",
            hex(press)
        );
        assert_ne!(
            rest,
            press,
            "{caption}: press fill {} equals rest",
            hex(press)
        );
        assert!(
            contrast_ratio(THEME.ink, press) < contrast_ratio(THEME.ink, hover),
            "{caption}: press {} is not darker than hover {}",
            hex(press),
            hex(hover)
        );
    }
}

/// Tabs through every control and returns, per focused widget, its rect and the frame drawn.
fn tab_walk(gui: &mut Gui, app: &mut ThesisLinterApp) -> Vec<(egui::Id, egui::Rect, Scene)> {
    let mut seen = Vec::new();
    for _ in 0..80 {
        gui.key(app, egui::Key::Tab, egui::Modifiers::NONE);
        let scene = gui.settle(app, 3);
        let Some(id) = gui.ctx.memory(|m| m.focused()) else {
            continue;
        };
        if seen.iter().any(|(s, _, _)| *s == id) {
            break;
        }
        let rect = gui.focused_rect().expect("focused widget has a response");
        seen.push((id, rect, scene));
    }
    seen
}

/// The topmost opaque fill painted inside `rect` under its center, if any.
fn own_fill(scene: &Scene, rect: egui::Rect) -> Option<Paint> {
    let c = rect.center();
    scene
        .fills
        .iter()
        .rev()
        .find(|p| {
            p.color.a() == 255 && p.rect.contains(c) && rect.expand(1.0).contains_rect(p.rect)
        })
        .copied()
}

/// The texts drawn inside `rect`, to name a widget in a failure.
fn words_in(scene: &Scene, rect: egui::Rect) -> Vec<String> {
    scene
        .texts
        .iter()
        .filter(|d| rect.contains(d.rect.center()))
        .map(|d| d.text.clone())
        .collect()
}

#[test]
fn focus_ring_visible_on_every_control() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("in.docx");
    every_code_doc(&doc);
    let mut app = new_app(tmp.path());
    app.load_file(&doc);
    let mut gui = Gui::new(1280.0, 800.0);
    gui.settle(&mut app, 30);
    let walk = tab_walk(&mut gui, &mut app);
    let reached: Vec<String> = walk
        .iter()
        .flat_map(|(_, rect, scene)| words_in(scene, *rect))
        .collect();
    for control in [
        "Open thesis…",
        "Page margins",
        "Save profile",
        "All 12",
        "Academic 4",
        "Fix and save copy…",
        "Export HTML report…",
    ] {
        assert!(
            reached.iter().any(|w| w == control),
            "Tab never reaches {control}: {reached:?}"
        );
    }
    let mut failures = Vec::new();
    for (_, rect, scene) in &walk {
        let fill = own_fill(scene, *rect);
        let ring_ok = scene.strokes.iter().any(|p| {
            let around = p.rect.expand(1.0).contains_rect(rect.shrink(2.0))
                && rect.expand(8.0).contains_rect(p.rect);
            if !around || p.width < 2.0 || p.color.a() != 255 {
                return false;
            }
            let ground = fill_at(scene, egui::pos2(p.rect.left() - 1.5, p.rect.center().y));
            let inner = p.rect.shrink(p.width);
            let on_fill = fill.is_some_and(|f| !inner.contains_rect(f.rect));
            contrast_ratio(p.color, ground) >= 3.0
                && (!on_fill || fill.is_some_and(|f| contrast_ratio(p.color, f.color) >= 3.0))
        });
        if !ring_ok {
            failures.push(format!("{rect:?} {:?}", words_in(scene, *rect)));
        }
    }
    assert!(
        failures.is_empty(),
        "no visible focus ring on: {failures:#?}"
    );
}

const RAIL_HEADS: [&str; 4] = [
    "Page margins",
    "Typography",
    "Chapters and captions",
    "Foreign terms",
];

/// One rail Tab stop: its response and the texts drawn inside it.
struct Stop {
    response: egui::Response,
    words: Vec<String>,
    /// Top of the widget relative to the Profile name field, so scrolling does not change it.
    content_y: f32,
}

#[test]
fn rail_tab_order_follows_reading_order() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = new_app(tmp.path());
    let mut gui = Gui::new(800.0, 600.0);
    gui.settle(&mut app, 30);
    let rail_right = 280.0;
    let in_rail = |r: &egui::Response| r.rect.center().x < rail_right && r.rect.min.y > 48.0;

    // Open every section from the keyboard.
    let mut opened = vec!["Page margins".to_string()];
    for _ in 0..60 {
        gui.key(&mut app, egui::Key::Tab, egui::Modifiers::NONE);
        let scene = gui.settle(&mut app, 3);
        let Some(r) = gui.focused() else { continue };
        let words = words_in(&scene, r.rect);
        if let Some(head) = RAIL_HEADS.iter().find(|h| words.iter().any(|w| w == *h))
            && !opened.iter().any(|o| o == head)
        {
            gui.key(&mut app, egui::Key::Space, egui::Modifiers::NONE);
            gui.settle(&mut app, 30);
            opened.push(head.to_string());
        }
    }
    assert_eq!(opened.len(), RAIL_HEADS.len(), "opened only {opened:?}");

    // Walk once around from the top bar.
    if let Some(id) = gui.ctx.memory(|m| m.focused()) {
        gui.ctx.memory_mut(|m| m.surrender_focus(id));
    }
    let mut stops: Vec<Stop> = Vec::new();
    let mut name_id = None;
    for _ in 0..80 {
        gui.key(&mut app, egui::Key::Tab, egui::Modifiers::NONE);
        let scene = gui.settle(&mut app, 3);
        let Some(r) = gui.focused() else { continue };
        if !in_rail(&r) {
            if stops.is_empty() {
                continue;
            }
            break;
        }
        let name = *name_id.get_or_insert(r.id);
        let top = gui
            .ctx
            .read_response(name)
            .expect("Profile name field laid out");
        stops.push(Stop {
            words: words_in(&scene, r.rect),
            content_y: r.rect.min.y - top.rect.min.y,
            response: r,
        });
    }
    let names: Vec<Vec<String>> = stops.iter().map(|s| s.words.clone()).collect();
    assert!(
        stops[0].words.iter().any(|w| w == "default_kampus"),
        "rail does not start with Profile name: {names:?}"
    );
    let n = stops.len();
    assert!(n > 12, "only {n} rail stops: {names:?}");
    assert_eq!(stops[n - 2].words, ["Save dictionary"], "{names:?}");
    assert_eq!(stops[n - 1].words, ["Save profile"], "{names:?}");
    let settings = &stops[..n - 2];
    for pair in settings.windows(2) {
        assert!(
            pair[1].content_y >= pair[0].content_y - 0.5,
            "{:?} comes after {:?} but sits above it",
            pair[1].words,
            pair[0].words
        );
    }
    for head in RAIL_HEADS {
        assert!(
            settings.iter().any(|s| s.words.iter().any(|w| w == head)),
            "{head} never focused: {names:?}"
        );
    }
    assert!(
        settings.iter().any(|s| s.response.rect.height() > 100.0),
        "dictionary box never focused: {names:?}"
    );
    for s in &stops {
        let r = &s.response;
        assert!(
            r.interact_rect.contains_rect(r.rect.shrink(0.5)),
            "{:?} focused while clipped: {:?} in {:?}",
            s.words,
            r.rect,
            r.interact_rect
        );
    }
}

#[test]
fn layout_fits_800x600_with_wide_rail_and_many_findings() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("in.docx");
    every_code_doc(&doc);
    let mut app = new_app(tmp.path());
    app.load_file(&doc);
    let codes = ["MARGIN_ERROR", "HEADING_ERROR", "DRAFT_TOKEN_ERROR"];
    app.violations = (0..1200)
        .map(|i| Violation {
            code: codes[i % 3].into(),
            message: format!("Finding number {i} in this document."),
            paragraph: i + 1,
        })
        .collect();
    let mut gui = Gui::new(800.0, 600.0);
    let start = gui.settle(&mut app, 5);
    let rail = start
        .fills
        .iter()
        .find(|p| p.color == THEME.paper_2 && p.rect.height() > 400.0)
        .expect("rail drawn")
        .rect;
    let y = rail.center().y;
    let mut x = rail.right();
    gui.frame(&mut app, vec![egui::Event::PointerMoved(egui::pos2(x, y))]);
    gui.frame(&mut app, vec![button(egui::pos2(x, y), true)]);
    while x < 440.0 {
        x += 20.0;
        gui.frame(&mut app, vec![egui::Event::PointerMoved(egui::pos2(x, y))]);
    }
    gui.frame(&mut app, vec![button(egui::pos2(x, y), false)]);
    let scene = gui.settle(&mut app, 10);
    let rail = scene
        .fills
        .iter()
        .find(|p| p.color == THEME.paper_2 && p.rect.height() > 400.0)
        .expect("rail drawn")
        .rect;
    assert!(rail.width() >= 419.0, "rail is {} px wide", rail.width());
    assert!(
        scene.text("All 1200").is_some(),
        "four-digit All tab not drawn"
    );
    let screen = gui.screen();
    for d in &scene.texts {
        let clip = d.clip;
        // WHY: a row cut by the findings scroll edge is scrolling, not overflow; only its height may leave the clip.
        let fits_clip =
            clip.x_range().contains(d.rect.left()) && clip.x_range().contains(d.rect.right());
        assert!(
            fits_clip,
            "{:?} leaves its clip: {:?} in {:?}",
            d.text, d.rect, clip
        );
        if clip.contains_rect(d.rect) {
            assert!(
                screen.contains_rect(d.rect),
                "{:?} off screen: {:?}",
                d.text,
                d.rect
            );
        } else {
            let cut_by_sheet_scroll = clip.min.y > 100.0 && clip.max.y < 560.0;
            assert!(
                cut_by_sheet_scroll,
                "{:?} clipped outside the findings scroll: {:?} in {:?}",
                d.text, d.rect, clip
            );
        }
    }
}

/// A file dropped onto the window from the test.
#[derive(Debug)]
struct Dropped(std::path::PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

#[test]
fn loading_status_shows_checking() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("in.docx");
    every_code_doc(&doc);
    let mut app = new_app(tmp.path());
    let mut gui = Gui::new(1280.0, 800.0);
    gui.settle(&mut app, 3);
    let drop = egui::RawInput {
        dropped_files: vec![std::sync::Arc::new(Dropped(doc.clone()))],
        ..Default::default()
    };
    let first = gui.frame_with(&mut app, drop);
    let checking = first
        .text("Checking in.docx…")
        .unwrap_or_else(|| panic!("no Checking status in {:?}", texts(&first.texts)));
    assert_eq!(checking.color, THEME.muted);
    assert!(
        gui.ctx.has_requested_repaint(),
        "no repaint asked for after the drop"
    );
    let later = gui.settle(&mut app, 3);
    let n = app.violations.len();
    assert!(n > 0);
    assert!(
        later.text(&format!("{n} findings in in.docx")).is_some(),
        "findings not shown: {:?}",
        texts(&later.texts)
    );
    assert!(later.text("Checking in.docx…").is_none());
}

#[test]
fn open_errors_say_what_to_do() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let not_zip = d.join("notes.docx");
    std::fs::write(&not_zip, "plain text, not a zip archive").unwrap();
    let no_body = d.join("empty.docx");
    {
        use std::io::Write;
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&no_body).unwrap());
        zip.start_file("word/styles.xml", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"<w:styles/>").unwrap();
        zip.finish().unwrap();
    }
    let temp_dir = d.to_string_lossy().into_owned();
    for (path, name) in [
        (d.join("missing.docx"), "missing.docx"),
        (not_zip, "notes.docx"),
        (no_body, "empty.docx"),
    ] {
        let mut app = new_app(d);
        app.load_file(&path);
        let status = &app.status;
        let head = format!("Error: could not read {name} (");
        assert!(status.starts_with(&head), "{status}");
        assert!(
            status.ends_with("). Open a .docx file saved by Word."),
            "{status}"
        );
        assert!(!status.contains("os error"), "{status}");
        assert!(!status.contains(&temp_dir), "{status}");
        let reason =
            &status[head.len()..status.len() - "). Open a .docx file saved by Word.".len()];
        assert!(
            reason.chars().all(|c| c.is_ascii_alphabetic() || c == ' '),
            "reason is not plain words: {reason:?}"
        );
    }
}

#[test]
fn status_copy_matches_design() {
    let tmp = tempfile::tempdir().unwrap();
    let doc = tmp.path().join("in.docx");
    every_code_doc(&doc);
    let mut app = new_app(tmp.path());
    app.save_profile();
    assert!(
        app.status.starts_with("Saved profile ‘default_kampus’."),
        "{}",
        app.status
    );
    assert!(!app.status.contains('\''), "{}", app.status);
    let store = ProfileStore::new(tmp.path().join("profiles"));
    store.init("kampus_b").unwrap();
    app.switch_profile("kampus_b");
    assert_eq!(app.status, "Switched to ‘kampus_b’.");
    assert!(!app.status.contains('\''), "{}", app.status);
    app.switch_profile("default_kampus");

    app.load_file(&doc);
    let mut gui = Gui::new(1280.0, 800.0);
    let scene = gui.settle(&mut app, 5);
    for tab in FilterTab::ALL {
        app.filter = tab;
        let name = format!("{} {}", tab.label(), app.filtered().len());
        let shape = scene
            .text(&name)
            .unwrap_or_else(|| panic!("{name} not drawn"));
        assert_eq!(shape.size, 13.0, "{name} is not in the label size");
    }
    app.filter = FilterTab::All;
    let selected = scene
        .text(&format!("All {}", app.violations.len()))
        .unwrap();
    assert_eq!(selected.color, THEME.ink);
    let other = scene.text("Structure 2").unwrap();
    assert_eq!(other.color, THEME.muted);

    let status = scene.text(&app.status).expect("status drawn").rect;
    for (_, rect, scene) in tab_walk(&mut gui, &mut app) {
        assert!(
            !rect.contains(status.center()),
            "the status line takes focus: {:?}",
            words_in(&scene, rect)
        );
    }
}
