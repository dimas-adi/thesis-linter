//! Drawing for `ThesisLinterApp`: the four regions of DESIGN: Space and layout, file dialogs, and
//! the `eframe` entry point.

use super::{APP_TITLE, FilterTab, StatusKind, ThesisLinterApp, ViewState, label_for};
use crate::config::ProfileStore;
use crate::theme::{self, Theme};
use eframe::egui::style::ScrollAnimation;
use eframe::egui::{self, Align, Button, Label, Layout, Margin, RichText, Stroke, TextStyle, vec2};
use std::path::PathBuf;

const THEME: Theme = Theme::almanac();

impl ThesisLinterApp {
    fn pick_file(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Word document", &["docx"])
            .pick_file()
        {
            self.queue_file(&p);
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
        THEME.chrome_visuals(ui.visuals_mut());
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
        THEME.chrome_visuals(ui.visuals_mut());
        // WHY: the settings are laid out before the Save buttons, so Tab follows reading order, while
        // the buttons keep a fixed strip at the bottom however long the settings grow.
        let full = ui.available_rect_before_wrap();
        let strip = 8.0 + 2.0 * (8.0 + 32.0);
        let (settings, buttons) = full.split_top_bottom_at_y(full.bottom() - strip);
        ui.scope_builder(egui::UiBuilder::new().max_rect(settings), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("rail_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| self.settings(ui));
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(buttons), |ui| {
            ui.add(egui::Separator::default().spacing(8.0));
            let full = vec2(ui.available_width(), 32.0);
            if ui.add_sized(full, Button::new("Save dictionary")).clicked() {
                self.save_dictionary();
            }
            if ui.add_sized(full, Button::new("Save profile")).clicked() {
                self.save_profile();
            }
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        let p = &mut self.profile;
        ui.label(label("Profile name"));
        reveal(
            ui.add(egui::TextEdit::singleline(&mut p.profile_name).desired_width(f32::INFINITY)),
        );
        section(ui, "Page margins", true, |ui| {
            egui::Grid::new("margins").num_columns(2).show(ui, |ui| {
                for (name, val) in [
                    ("Top", &mut p.page.top_cm),
                    ("Left", &mut p.page.left_cm),
                    ("Bottom", &mut p.page.bottom_cm),
                    ("Right", &mut p.page.right_cm),
                ] {
                    ui.label(label(name));
                    reveal(
                        ui.add(
                            egui::DragValue::new(val)
                                .speed(0.05)
                                .range(0.0..=f64::MAX)
                                .suffix(" cm"),
                        ),
                    );
                    ui.end_row();
                }
            });
        });
        section(ui, "Typography", false, |ui| {
            ui.label(label("Font"));
            reveal(
                ui.add(
                    egui::TextEdit::singleline(&mut p.typography.font_name)
                        .desired_width(f32::INFINITY),
                ),
            );
            egui::Grid::new("typography").num_columns(2).show(ui, |ui| {
                ui.label(label("Body size"));
                reveal(
                    ui.add(
                        egui::DragValue::new(&mut p.typography.body_size_pt)
                            .speed(0.5)
                            .suffix(" pt"),
                    ),
                );
                ui.end_row();
                ui.label(label("Line spacing"));
                reveal(ui.add(egui::DragValue::new(&mut p.typography.line_spacing).speed(0.05)));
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
            let out = egui::ScrollArea::vertical()
                .id_salt("dictionary_scroll")
                .min_scrolled_height(150.0)
                .max_height(150.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.dictionary_text)
                            .lock_focus(false)
                            .desired_rows(6)
                            .desired_width(f32::INFINITY),
                    )
                });
            // WHY: a scroll request made inside the box would only scroll the box, not the rail.
            if out.inner.gained_focus() {
                ui.scroll_to_rect_animation(out.inner_rect, None, ScrollAnimation::none());
            }
        });
    }

    fn central(&mut self, ui: &mut egui::Ui) {
        match self.view_state() {
            ViewState::Empty => self.empty(ui),
            ViewState::Clean => {
                ui.label(text(
                    "No violations found.",
                    theme::section(),
                    THEME.success,
                ));
                ui.label(label(&format!(
                    "Checked with profile {}.",
                    self.profile.profile_name
                )));
                self.actions(ui);
            }
            ViewState::Findings => {
                self.summary(ui);
                self.tabs(ui);
                self.actions(ui);
                sheet(ui, |ui| self.table(ui));
            }
            ViewState::FilteredEmpty => {
                self.summary(ui);
                self.tabs(ui);
                self.actions(ui);
                let message = format!("No {} findings.", self.filter.label());
                sheet(ui, |ui| {
                    ui.label(label(&message));
                });
            }
        }
    }

    fn empty(&mut self, ui: &mut egui::Ui) {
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
    }

    fn summary(&self, ui: &mut egui::Ui) {
        let n = self.violations.len();
        let noun = if n == 1 { "finding" } else { "findings" };
        let name = self.file_name().unwrap_or_default();
        ui.add(
            Label::new(text(
                &format!("{n} {noun} in {name}"),
                theme::section(),
                THEME.ink,
            ))
            .truncate(),
        );
    }

    fn actions(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if primary(ui, "Fix and save copy…").clicked() {
                self.pick_fix_target();
            }
            if ui.button("Export HTML report…").clicked() {
                self.pick_html_target();
            }
        });
    }

    fn tabs(&mut self, ui: &mut egui::Ui) {
        // WHY: wrapping keeps a wide rail plus four-digit counts from widening the central panel.
        ui.horizontal_wrapped(|ui| {
            for tab in FilterTab::ALL {
                let selected = self.filter == tab;
                let color = if selected { THEME.ink } else { THEME.muted };
                let mut job = egui::text::LayoutJob::default();
                let name = ui.style().text_styles[&TextStyle::Small].clone();
                let figure = ui.style().text_styles[&TextStyle::Monospace].clone();
                job.append(&format!("{} ", tab.label()), 0.0, format(name, color));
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

    /// The findings table: column heads over a 2 px rule, then one row per finding.
    fn table(&self, ui: &mut egui::Ui) {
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
                                ui.label(text(label_for(&v.code), TextStyle::Body, THEME.ink));
                                ui.label(text(&v.code, TextStyle::Monospace, THEME.ink_2));
                            });
                            ui.add(
                                Label::new(text(&v.message, TextStyle::Body, THEME.ink_2)).wrap(),
                            )
                        },
                    );
                    rule(ui, r, Stroke::new(1.0, THEME.rule));
                }
            });
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        let color = match self.status_kind {
            StatusKind::Error => THEME.error,
            StatusKind::Info => THEME.muted,
        };
        let status = Label::new(text(&self.status, TextStyle::Small, color));
        ui.add(status.wrap().selectable(false));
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
    let body_style = ui.style().clone();
    ui.scope(|ui| {
        // WHY: a head shows its fill only when hovered, pressed, or focused, never a box at rest.
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.bg_stroke = Stroke::NONE;
        w.hovered.bg_stroke = Stroke::NONE;
        let head = egui::CollapsingHeader::new(text(title, theme::section(), THEME.ink))
            .default_open(open)
            .show_background(true)
            .show(ui, |ui| {
                ui.set_style(body_style);
                add(ui)
            });
        reveal(head.header_response);
    });
}

/// Scrolls the rail to a control that just gained keyboard focus.
fn reveal(r: egui::Response) -> egui::Response {
    // WHY: egui does not scroll to a widget focused by Tab, so focus could land on a hidden field.
    if r.gained_focus() {
        r.scroll_to_me_animation(None, ScrollAnimation::none());
    }
    r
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
    let combo = egui::ComboBox::from_id_salt(id)
        .selected_text(current)
        .show_ui(ui, |ui| {
            for (v, caption) in options {
                ui.selectable_value(value, v.to_string(), caption);
            }
        });
    reveal(combo.response);
}

/// The one filled primary button.
fn primary(ui: &mut egui::Ui, caption: &str) -> egui::Response {
    let r = ui
        .scope(|ui| {
            THEME.primary_visuals(ui.visuals_mut());
            ui.add(Button::new(caption))
        })
        .inner;
    // WHY: the ring sits 2 px outside the `accent` fill, where it meets 3:1 against the ground.
    if r.has_focus() {
        THEME.focus_ring(ui.painter(), r.rect.expand(4.0));
    }
    r
}

/// The printed sheet: the one raised surface, filling the rest of the central panel.
fn sheet(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(THEME.sheet)
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            add(ui);
        });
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
        // WHY: a file queued last frame is checked now, after the frame that drew `Checking …`.
        self.run_queued();
        if let Some(p) = dropped.first() {
            self.queue_file(p);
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
        // WHY: egui draws no ring on a focused panel edge; its id is the one `Panel` gives its resize handle.
        let edge = ui.scope_id().with("rail").with("__resize");
        if ui.memory(|m| m.has_focus(edge))
            && let Some(r) = ui.ctx().read_response(edge)
        {
            THEME.focus_ring(ui.painter(), r.rect);
        }
        if self.queued.is_some() {
            ui.ctx().request_repaint();
        }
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
