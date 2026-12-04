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
