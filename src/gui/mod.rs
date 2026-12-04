//! GUI state and actions. Nothing here touches the window toolkit, so `cargo test` covers every
//! action headlessly; `view` draws this state.

use crate::config::{ProfileConfig, ProfileStore};
use crate::linter::{self, Violation};
use crate::{fixer, report};
use std::path::{Path, PathBuf};

mod view;
pub use view::run;

pub const APP_TITLE: &str = "Thesis Linter";

/// Each violation code with its human label (DESIGN: Copy) and the filter tab it belongs to.
const CODES: [(&str, &str, FilterTab); 9] = [
    ("MARGIN_ERROR", "Page margin", FilterTab::Layout),
    ("FONT_ERROR", "Font", FilterTab::Layout),
    ("SPACING_ERROR", "Line spacing", FilterTab::Layout),
    ("HEADING_ERROR", "Chapter heading", FilterTab::Structure),
    (
        "CAPTION_SEQ_ERROR",
        "Caption numbering",
        FilterTab::Structure,
    ),
    (
        "CITATION_ORPHAN",
        "Citation without reference",
        FilterTab::Academic,
    ),
    ("DRAFT_TOKEN_ERROR", "Draft marker", FilterTab::Academic),
    ("DOUBLE_SPACE_ERROR", "Double space", FilterTab::Academic),
    (
        "FOREIGN_TERM_NOT_ITALIC",
        "Foreign term not italic",
        FilterTab::Academic,
    ),
];

/// The human label shown for a violation code (DESIGN: Copy); unknown codes show themselves.
pub fn label_for(code: &str) -> &str {
    CODES
        .iter()
        .find(|(c, _, _)| *c == code)
        .map_or(code, |(_, label, _)| label)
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
        // WHY: an unknown code counts as Academic, so a new code never vanishes from the UI.
        CODES
            .iter()
            .find(|(c, _, _)| *c == code)
            .map_or(FilterTab::Academic, |(_, _, tab)| *tab)
    }

    fn matches(self, code: &str) -> bool {
        self == FilterTab::All || Self::category(code) == self
    }
}

/// Whether the status line reports an error (drawn in `error`) or anything else (drawn in `muted`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Error,
}

/// All GUI state and actions, so `cargo test` covers them without a window.
pub struct ThesisLinterApp {
    store: ProfileStore,
    pub profile: ProfileConfig,
    pub profile_names: Vec<String>,
    pub docx_path: Option<PathBuf>,
    pub violations: Vec<Violation>,
    pub filter: FilterTab,
    pub status: String,
    pub status_kind: StatusKind,
    /// Editable text of `profiles/foreign_terms.txt` (one word per line).
    pub dictionary_text: String,
    /// Name the loaded profile has on disk; a different name in the Name box is a copy or a rename.
    saved_name: String,
    /// Whether the last lint of `docx_path` succeeded.
    lint_ok: bool,
    /// A file to check on the next frame, so the Loading state is drawn first.
    queued: Option<PathBuf>,
}

impl ThesisLinterApp {
    pub fn new(store: ProfileStore) -> Self {
        let (profile, problem) = match store.resolve(None) {
            Ok(p) => (p, None),
            Err(e) => (ProfileConfig::default_named("default_kampus"), Some(e)),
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
            status: String::new(),
            status_kind: StatusKind::Info,
            lint_ok: false,
            queued: None,
        };
        match problem {
            None => app.info("Ready. Open or drop a .docx file.".to_string()),
            Some(e) => app.error(e),
        }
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

    fn info(&mut self, message: String) {
        self.status = message;
        self.status_kind = StatusKind::Info;
    }

    fn fail(&mut self, message: String) {
        self.status = message;
        self.status_kind = StatusKind::Error;
    }

    fn error(&mut self, e: anyhow::Error) {
        self.fail(format!("Error: {e:#}"));
    }

    /// Shows the Loading state for `path`; `run_queued` checks it.
    pub fn queue_file(&mut self, path: &Path) {
        self.info(format!("Checking {}…", file_name(path)));
        self.queued = Some(path.to_path_buf());
    }

    /// Checks the file `queue_file` queued, if any.
    pub fn run_queued(&mut self) {
        if let Some(path) = self.queued.take() {
            self.load_file(&path);
        }
    }

    pub fn load_file(&mut self, path: &Path) {
        self.docx_path = Some(path.to_path_buf());
        self.recheck();
    }

    pub fn recheck(&mut self) {
        let Some(path) = self.docx_path.clone() else {
            return;
        };
        if self.lint(&path) {
            let n = self.violations.len();
            self.info(format!("{n} violation(s) in {}", path.display()));
        }
    }

    /// Lints `path` and stores the result; on failure clears the findings and shows why.
    fn lint(&mut self, path: &Path) -> bool {
        match linter::lint_file(path, &self.profile) {
            Ok(v) => {
                self.violations = v;
                self.lint_ok = true;
            }
            Err(e) => {
                self.violations.clear();
                self.lint_ok = false;
                self.fail(check_error(path, &e));
            }
        }
        self.lint_ok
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
        self.docx_path.as_deref().map(file_name)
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
        let status = if self.docx_path.is_some() {
            format!("{message} {}", self.status)
        } else {
            message
        };
        self.info(status);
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
                self.report_saved(format!("Saved profile ‘{name}’."));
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
                    self.info(format!("Switched to ‘{name}’."));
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
            Ok(rem) => self.info(format!(
                "Saved fixed copy {} ({} remaining)",
                out.display(),
                rem.len()
            )),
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
        if !self.lint(&input) {
            return;
        }
        match report::write_html(&input, out, &self.profile, &self.violations) {
            Ok(()) => self.info(format!("Exported report {}", out.display())),
            Err(e) => self.error(e),
        }
    }
}

fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// The status for a document that could not be checked (DESIGN: Copy): what broke, in plain words
/// with no path or OS code, and what to do.
fn check_error(path: &Path, e: &anyhow::Error) -> String {
    let name = file_name(path);
    let reason = unreadable_reason(e);
    format!("Error: could not read {name} ({reason}). Open a .docx file saved by Word.")
}

fn unreadable_reason(e: &anyhow::Error) -> &'static str {
    use zip::result::ZipError;
    for cause in e.chain() {
        if let Some(io) = cause.downcast_ref::<std::io::Error>() {
            return match io.kind() {
                std::io::ErrorKind::NotFound => "file not found",
                std::io::ErrorKind::PermissionDenied => "permission denied",
                _ => "the file could not be read",
            };
        }
        if let Some(zip) = cause.downcast_ref::<ZipError>() {
            return match zip {
                ZipError::FileNotFound => "no document text inside",
                _ => "not a Word document",
            };
        }
    }
    // WHY: the size limit is the one untyped error that is not damage; its text comes from `read_limited`.
    if e.chain().any(|c| c.to_string().contains("byte limit")) {
        "document too large"
    } else {
        "damaged document"
    }
}
