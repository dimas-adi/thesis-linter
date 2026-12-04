use crate::config::{ProfileConfig, ProfileStore};
use crate::linter::{self, Violation};
use crate::theme::{self, Theme};
use crate::{fixer, report};
use eframe::egui::{self, Align, Button, Label, Layout, Margin, RichText, Stroke, TextStyle, vec2};
use std::path::{Path, PathBuf};

pub const APP_TITLE: &str = "Thesis Linter";
const THEME: Theme = Theme::almanac();

/// The human label shown for a violation code (DESIGN: Copy); unknown codes show themselves.
pub fn label_for(code: &str) -> &str {
    match code {
        "MARGIN_ERROR" => "Page margin",
        "FONT_ERROR" => "Font",
        "SPACING_ERROR" => "Line spacing",
        "HEADING_ERROR" => "Chapter heading",
        "CAPTION_SEQ_ERROR" => "Caption numbering",
        "CITATION_ORPHAN" => "Citation without reference",
        "DRAFT_TOKEN_ERROR" => "Draft marker",
        "DOUBLE_SPACE_ERROR" => "Double space",
        "FOREIGN_TERM_NOT_ITALIC" => "Foreign term not italic",
        _ => code,
    }
}

/// What the central panel shows (DESIGN: States).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewState {
    /// No document, or the last check of it failed.
    Empty,
    /// The document was checked and has no violations.
    Clean,
    /// The current tab lists at least one violation.
    Findings,
    /// The document has violations, but none on the current tab.
    FilteredEmpty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterTab {
    All,
    Layout,
    Structure,
    Academic,
}

impl FilterTab {
    pub const ALL: [FilterTab; 4] = [
        FilterTab::All,
        FilterTab::Layout,
        FilterTab::Structure,
        FilterTab::Academic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            FilterTab::All => "All",
            FilterTab::Layout => "Layout",
            FilterTab::Structure => "Structure",
            FilterTab::Academic => "Academic",
        }
    }

    /// The category tab a code belongs to: Layout, Structure, or Academic.
    fn category(code: &str) -> FilterTab {
        [FilterTab::Layout, FilterTab::Structure]
            .into_iter()
            .find(|t| t.matches(code))
            .unwrap_or(FilterTab::Academic)
    }

    fn matches(self, code: &str) -> bool {
        match self {
            FilterTab::All => true,
            FilterTab::Layout => ["MARGIN_ERROR", "FONT_ERROR", "SPACING_ERROR"].contains(&code),
            FilterTab::Structure => ["HEADING_ERROR", "CAPTION_SEQ_ERROR"].contains(&code),
            // WHY: Academic is "everything not layout/structure" so new codes never vanish from the UI.
            FilterTab::Academic => !Self::Layout.matches(code) && !Self::Structure.matches(code),
        }
    }
}

/// All GUI state and actions live here (no egui types) so `cargo test` covers them headlessly.
pub struct ThesisLinterApp {
    store: ProfileStore,
    pub profile: ProfileConfig,
    pub profile_names: Vec<String>,
    pub docx_path: Option<PathBuf>,
    pub violations: Vec<Violation>,
    pub filter: FilterTab,
    pub status: String,
    /// Editable text of `profiles/foreign_terms.txt` (one word per line).
    pub dictionary_text: String,
    /// Name the loaded profile has on disk; a different name in the Name box is a copy or a rename.
    saved_name: String,
    /// Whether the last lint of `docx_path` succeeded.
    lint_ok: bool,
}

impl ThesisLinterApp {
    pub fn new(store: ProfileStore) -> Self {
        let (profile, status) = match store.resolve(None) {
            Ok(p) => (p, "Ready. Open or drop a .docx file.".to_string()),
            Err(e) => (
                ProfileConfig::default_named("default_kampus"),
                format!("Error: {e:#}"),
            ),
        };
        let dictionary_text = store.load_dictionary_text();
        let mut app = ThesisLinterApp {
            store,
            dictionary_text,
            saved_name: profile.profile_name.clone(),
            profile,
            profile_names: Vec::new(),
            docx_path: None,
            violations: Vec::new(),
            filter: FilterTab::All,
            status,
            lint_ok: false,
        };
        app.refresh_profiles();
        app
    }

    pub fn refresh_profiles(&mut self) {
        self.profile_names = self.store.list();
        if !self.profile_names.contains(&self.profile.profile_name) {
            self.profile_names.push(self.profile.profile_name.clone());
            self.profile_names.sort();
        }
    }

    fn error(&mut self, e: anyhow::Error) {
        self.status = format!("Error: {e:#}");
    }

    pub fn load_file(&mut self, path: &Path) {
        self.docx_path = Some(path.to_path_buf());
        self.recheck();
    }

    pub fn recheck(&mut self) {
        let Some(path) = self.docx_path.clone() else {
            return;
        };
        match linter::lint_file(&path, &self.profile) {
            Ok(v) => {
                self.status = format!("{} violation(s) in {}", v.len(), path.display());
                self.violations = v;
                self.lint_ok = true;
            }
            Err(e) => {
                self.violations.clear();
                self.lint_ok = false;
                self.error(e);
            }
        }
    }

    pub fn view_state(&self) -> ViewState {
        if self.docx_path.is_none() || !self.lint_ok {
            ViewState::Empty
        } else if self.violations.is_empty() {
            ViewState::Clean
        } else if self.count(self.filter) == 0 {
            ViewState::FilteredEmpty
        } else {
            ViewState::Findings
        }
    }

    /// Number of violations the given tab lists.
    fn count(&self, tab: FilterTab) -> usize {
        self.violations
            .iter()
            .filter(|v| tab.matches(&v.code))
            .count()
    }

    fn file_name(&self) -> Option<String> {
        let path = self.docx_path.as_ref()?;
        let name = path.file_name().unwrap_or(path.as_os_str());
        Some(name.to_string_lossy().into_owned())
    }

    pub fn filtered(&self) -> Vec<&Violation> {
        self.violations
            .iter()
            .filter(|v| self.filter.matches(&v.code))
            .collect()
    }

    /// Re-lints the loaded document (if any) and shows `message`, followed by the lint status.
    fn report_saved(&mut self, message: String) {
        self.recheck();
        self.status = if self.docx_path.is_some() {
            format!("{message} {}", self.status)
        } else {
            message
        };
    }

    pub fn save_profile(&mut self) {
        let name = self.profile.profile_name.clone();
        // WHY: a typed name that matches another profile would silently replace that file.
        if name != self.saved_name && self.store.exists(&name) {
            return self.error(anyhow::anyhow!(
                "profile '{name}' already exists; choose another name"
            ));
        }
        // WHY: the saved profile must be the one the next launch resolves.
        match self
            .store
            .save(&self.profile)
            .and_then(|()| self.store.set_active(&name))
        {
            Ok(()) => {
                self.saved_name = name.clone();
                self.refresh_profiles();
                self.report_saved(format!("Saved profile '{name}'."));
            }
            Err(e) => self.error(e),
        }
    }

    /// Writes `dictionary_text` to `foreign_terms.txt` and swaps the old words for the new ones.
    pub fn save_dictionary(&mut self) {
        if let Err(e) = self.store.save_dictionary(&self.dictionary_text) {
            return self.error(e);
        }
        let mut profile = self.profile.clone();
        let added = std::mem::take(&mut profile.dictionary_added);
        // WHY: drop only the words the old dictionary added, so terms in the profile survive.
        profile
            .academic
            .foreign_terms_must_italicize
            .retain(|t| !added.iter().any(|a| a.eq_ignore_ascii_case(t)));
        self.profile = self.store.with_dictionary(profile);
        self.report_saved("Saved dictionary.".to_string());
    }

    pub fn switch_profile(&mut self, name: &str) {
        match self
            .store
            .load(name)
            .and_then(|p| self.store.set_active(name).map(|()| p))
        {
            Ok(p) => {
                self.saved_name = p.profile_name.clone();
                self.profile = p;
                self.refresh_profiles();
                self.recheck();
                if self.docx_path.is_none() {
                    self.status = format!("Switched to '{name}'.");
                }
            }
            Err(e) => self.error(e),
        }
    }

    pub fn auto_fix(&mut self, out: &Path) {
        let Some(input) = self.docx_path.clone() else {
            return self.error(anyhow::anyhow!("no document loaded"));
        };
        if let Err(e) = self.profile.validate() {
            return self.error(e);
        }
        let result = fixer::fix_file(&input, out, &self.profile)
            .and_then(|()| linter::lint_file(out, &self.profile));
        match result {
            Ok(rem) => {
                self.status = format!(
                    "Saved fixed copy {} ({} remaining)",
                    out.display(),
                    rem.len()
                )
            }
            Err(e) => self.error(e),
        }
    }

    pub fn export_html(&mut self, out: &Path) {
        let Some(input) = self.docx_path.clone() else {
            return self.error(anyhow::anyhow!("no document loaded"));
        };
        if let Err(e) = self.profile.validate() {
            return self.error(e);
        }
        // WHY: the report must describe the file as it is now, never a cached or failed lint.
        match linter::lint_file(&input, &self.profile) {
            Ok(v) => {
                self.violations = v;
                self.lint_ok = true;
            }
            Err(e) => {
                self.violations.clear();
                self.lint_ok = false;
                return self.error(e);
            }
        }
        match report::write_html(&input, out, &self.profile, &self.violations) {
            Ok(()) => self.status = format!("Exported report {}", out.display()),
            Err(e) => self.error(e),
        }
    }

    fn pick_file(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Word document", &["docx"])
            .pick_file()
        {
            self.load_file(&p);
        }
    }

    fn pick_fix_target(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Word document", &["docx"])
            .set_file_name("fixed.docx")
            .save_file()
        {
            self.auto_fix(&p);
        }
    }

    fn pick_html_target(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("HTML", &["html"])
            .set_file_name("report.html")
            .save_file()
        {
            self.export_html(&p);
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(text(APP_TITLE, theme::section(), THEME.ink));
            if ui.button("Open thesis…").clicked() {
                self.pick_file();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut chosen = None;
                egui::ComboBox::from_id_salt("profile_switcher")
                    .selected_text(self.profile.profile_name.clone())
                    .width(160.0)
                    .truncate()
                    .show_ui(ui, |ui| {
                        for n in &self.profile_names {
                            if ui
                                .selectable_label(*n == self.profile.profile_name, n)
                                .clicked()
                            {
                                chosen = Some(n.clone());
                            }
                        }
                    });
                ui.label(label("Profile"));
                // WHY: switching inside the closure would borrow self twice; defer until the UI borrow ends.
                if let Some(n) = chosen {
                    self.switch_profile(&n);
                }
                if let Some(name) = self.file_name() {
                    ui.add_space(16.0);
                    ui.add(Label::new(text(&name, TextStyle::Body, THEME.ink_2)).truncate());
                }
            });
        });
    }

    fn rail(&mut self, ui: &mut egui::Ui) {
        // WHY: bottom-up first, so the Save buttons stay pinned however long the settings grow.
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            let full = vec2(ui.available_width(), 32.0);
            if ui.add_sized(full, Button::new("Save profile")).clicked() {
                self.save_profile();
            }
            if ui.add_sized(full, Button::new("Save dictionary")).clicked() {
                self.save_dictionary();
            }
            ui.separator();
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("rail_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.settings(ui));
            });
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        let p = &mut self.profile;
        ui.label(label("Profile name"));
        ui.add(egui::TextEdit::singleline(&mut p.profile_name).desired_width(f32::INFINITY));
        section(ui, "Page margins", true, |ui| {
            egui::Grid::new("margins").num_columns(2).show(ui, |ui| {
                for (name, val) in [
                    ("Top", &mut p.page.top_cm),
                    ("Left", &mut p.page.left_cm),
                    ("Bottom", &mut p.page.bottom_cm),
                    ("Right", &mut p.page.right_cm),
                ] {
                    ui.label(label(name));
                    ui.add(
                        egui::DragValue::new(val)
                            .speed(0.05)
                            .range(0.0..=f64::MAX)
                            .suffix(" cm"),
                    );
                    ui.end_row();
                }
            });
        });
        section(ui, "Typography", false, |ui| {
            ui.label(label("Font"));
            ui.add(
                egui::TextEdit::singleline(&mut p.typography.font_name)
                    .desired_width(f32::INFINITY),
            );
            egui::Grid::new("typography").num_columns(2).show(ui, |ui| {
                ui.label(label("Body size"));
                ui.add(
                    egui::DragValue::new(&mut p.typography.body_size_pt)
                        .speed(0.5)
                        .suffix(" pt"),
                );
                ui.end_row();
                ui.label(label("Line spacing"));
                ui.add(egui::DragValue::new(&mut p.typography.line_spacing).speed(0.05));
                ui.end_row();
            });
        });
        section(ui, "Chapters and captions", false, |ui| {
            let s = &mut p.structure;
            ui.label(label("Chapter numbering"));
            let prefix = s.chapter_prefix.clone();
            choice(
                ui,
                "chapter_numbering",
                &mut s.chapter_numbering,
                [
                    ("roman", format!("{prefix} I")),
                    ("arabic", format!("{prefix} 1")),
                ],
            );
            ui.label(label("Caption numbering"));
            let figure = s.figure_prefix.clone();
            choice(
                ui,
                "caption_separator",
                &mut s.caption_separator,
                [
                    (".", format!("{figure} 1.1")),
                    ("-", format!("{figure} 1-1")),
                ],
            );
        });
        section(ui, "Foreign terms", false, |ui| {
            ui.label(label("Dictionary, one word per line"));
            // WHY: only the text box scrolls, so a long dictionary never pushes the Save buttons off screen.
            egui::ScrollArea::vertical()
                .id_salt("dictionary_scroll")
                .max_height(150.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.dictionary_text)
                            .desired_rows(6)
                            .desired_width(f32::INFINITY),
                    );
                });
        });
    }

    fn central(&mut self, ui: &mut egui::Ui) {
        let state = self.view_state();
        if state == ViewState::Empty {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.label(text(
                    "Open a thesis (.docx) or drop it here.",
                    TextStyle::Body,
                    THEME.ink_2,
                ));
                ui.add_space(4.0);
                if primary(ui, "Open thesis…").clicked() {
                    self.pick_file();
                }
            });
            return;
        }
        let name = self.file_name().unwrap_or_default();
        if state == ViewState::Clean {
            ui.label(text(
                "No violations found.",
                theme::section(),
                THEME.success,
            ));
            ui.label(label(&format!(
                "Checked with profile {}.",
                self.profile.profile_name
            )));
        } else {
            let n = self.violations.len();
            let noun = if n == 1 { "finding" } else { "findings" };
            ui.add(
                Label::new(text(
                    &format!("{n} {noun} in {name}"),
                    theme::section(),
                    THEME.ink,
                ))
                .truncate(),
            );
            self.tabs(ui);
        }
        ui.horizontal(|ui| {
            if primary(ui, "Fix and save copy…").clicked() {
                self.pick_fix_target();
            }
            if ui.button("Export HTML report…").clicked() {
                self.pick_html_target();
            }
        });
        if state != ViewState::Clean {
            self.sheet(ui, state);
        }
    }

    fn tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for tab in FilterTab::ALL {
                let selected = self.filter == tab;
                let color = if selected { THEME.ink } else { THEME.muted };
                let mut job = egui::text::LayoutJob::default();
                let body = ui.style().text_styles[&TextStyle::Body].clone();
                let figure = ui.style().text_styles[&TextStyle::Monospace].clone();
                job.append(&format!("{} ", tab.label()), 0.0, format(body, color));
                job.append(&self.count(tab).to_string(), 0.0, format(figure, color));
                let r = ui.add(Button::new(job).frame_when_inactive(false));
                if selected {
                    let y = r.rect.bottom() - 1.0;
                    ui.painter()
                        .hline(r.rect.x_range(), y, Stroke::new(2.0, THEME.accent));
                }
                if r.clicked() {
                    self.filter = tab;
                }
            }
        });
    }

    /// The printed sheet: the findings table on `sheet`, or the filtered-empty message.
    fn sheet(&self, ui: &mut egui::Ui, state: ViewState) {
        egui::Frame::new()
            .fill(THEME.sheet)
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                if state == ViewState::FilteredEmpty {
                    ui.label(label(&format!("No {} findings.", self.filter.label())));
                    return;
                }
                let head = row(
                    ui,
                    |ui| ui.label(label("Paragraph")),
                    |ui| ui.label(label("Category")),
                    |ui| ui.label(label("Finding")),
                );
                rule(ui, head, Stroke::new(2.0, THEME.rule_2));
                egui::ScrollArea::vertical()
                    .id_salt("findings_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for v in self.filtered() {
                            let r = row(
                                ui,
                                |ui| {
                                    if v.paragraph == 0 {
                                        ui.label(label("Document"))
                                    } else {
                                        let n = format!("¶ {}", v.paragraph);
                                        ui.label(text(&n, TextStyle::Monospace, THEME.ink_2))
                                    }
                                },
                                |ui| ui.label(label(FilterTab::category(&v.code).label())),
                                |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(text(
                                            label_for(&v.code),
                                            TextStyle::Body,
                                            THEME.ink,
                                        ));
                                        ui.label(text(&v.code, TextStyle::Monospace, THEME.ink_2));
                                    });
                                    ui.add(
                                        Label::new(text(&v.message, TextStyle::Body, THEME.ink_2))
                                            .wrap(),
                                    )
                                },
                            );
                            rule(ui, r, Stroke::new(1.0, THEME.rule));
                        }
                    });
            });
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        let color = if self.status.starts_with("Error") {
            THEME.error
        } else {
            THEME.muted
        };
        ui.add(Label::new(text(&self.status, TextStyle::Small, color)).wrap());
    }
}

fn text(s: &str, style: TextStyle, color: egui::Color32) -> RichText {
    RichText::new(s).text_style(style).color(color)
}

/// A label, column head, or tab name: the UI face a step smaller, in `muted`.
fn label(s: &str) -> RichText {
    text(s, TextStyle::Small, THEME.muted)
}

fn format(font_id: egui::FontId, color: egui::Color32) -> egui::TextFormat {
    egui::TextFormat {
        font_id,
        color,
        ..Default::default()
    }
}

/// A collapsible rail section with more space above its head than below it.
fn section(ui: &mut egui::Ui, title: &str, open: bool, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(16.0);
    egui::CollapsingHeader::new(text(title, theme::section(), THEME.ink))
        .default_open(open)
        .show(ui, add);
}

/// A combo box over fixed string values, each shown with its own caption.
fn choice<const N: usize>(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    options: [(&str, String); N],
) {
    let current = options
        .iter()
        .find(|(v, _)| v == value)
        .map_or_else(|| value.clone(), |(_, c)| c.clone());
    egui::ComboBox::from_id_salt(id)
        .selected_text(current)
        .show_ui(ui, |ui| {
            for (v, caption) in options {
                ui.selectable_value(value, v.to_string(), caption);
            }
        });
}

/// The one filled primary button.
fn primary(ui: &mut egui::Ui, caption: &str) -> egui::Response {
    ui.scope(|ui| {
        THEME.primary_visuals(ui.visuals_mut());
        ui.add(Button::new(caption))
    })
    .inner
}

const PARA_WIDTH: f32 = 72.0;
const CATEGORY_WIDTH: f32 = 80.0;

/// One table row: the paragraph column right-aligned, the category column, then the rest.
fn row(
    ui: &mut egui::Ui,
    para: impl FnOnce(&mut egui::Ui) -> egui::Response,
    category: impl FnOnce(&mut egui::Ui) -> egui::Response,
    rest: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Rect {
    ui.horizontal_top(|ui| {
        column(ui, PARA_WIDTH, Align::Max, para);
        column(ui, CATEGORY_WIDTH, Align::Min, category);
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            rest(ui);
        });
    })
    .response
    .rect
}

fn column(
    ui: &mut egui::Ui,
    width: f32,
    align: Align,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) {
    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(align), |ui| {
        ui.set_width(width);
        add(ui);
    });
}

/// A full-width rule in the item spacing below `above`.
fn rule(ui: &mut egui::Ui, above: egui::Rect, stroke: Stroke) {
    let y = above.bottom() + ui.spacing().item_spacing.y / 2.0;
    ui.painter().hline(ui.max_rect().x_range(), y, stroke);
}

impl eframe::App for ThesisLinterApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let dropped: Vec<PathBuf> = ui.ctx().input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if let Some(p) = dropped.first() {
            self.load_file(p);
        }
        let margin = Margin::same(theme::PANEL_MARGIN);
        let top = egui::Panel::top("top_bar")
            .frame(
                egui::Frame::new()
                    .fill(THEME.paper_2)
                    .inner_margin(Margin::symmetric(theme::PANEL_MARGIN, 8)),
            )
            .show_separator_line(false)
            .show(ui, |ui| self.top_bar(ui));
        let r = top.response.rect;
        ui.painter().hline(
            r.x_range(),
            r.bottom() - 1.0,
            Stroke::new(2.0, THEME.rule_2),
        );
        egui::Panel::bottom("status_bar")
            .frame(
                egui::Frame::new()
                    .fill(THEME.paper)
                    .inner_margin(Margin::symmetric(theme::PANEL_MARGIN, 8)),
            )
            .show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("rail")
            .resizable(true)
            .size_range(260.0..=420.0)
            .default_size(280.0)
            .frame(egui::Frame::new().fill(THEME.paper_2).inner_margin(margin))
            .show(ui, |ui| self.rail(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(THEME.paper).inner_margin(margin))
            .show(ui, |ui| self.central(ui));
    }
}

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        APP_TITLE,
        options,
        Box::new(|cc| {
            theme::setup(&cc.egui_ctx);
            Ok(Box::new(ThesisLinterApp::new(ProfileStore::new(
                crate::config::default_dir(),
            ))))
        }),
    )
}
