#![allow(dead_code)]
use std::io::Write;
use std::path::Path;

const W_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

/// Wraps body XML in a `w:document` root.
pub fn document_xml(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<w:document xmlns:w=\"{W_NS}\" xmlns:v=\"urn:schemas-microsoft-com:vml\" \nxmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\" \nxmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \nxmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" \nxmlns:wps=\"http://schemas.microsoft.com/office/word/2010/wordprocessingShape\"><w:body>{body}</w:body></w:document>"
    )
}

/// Section properties with margins given in twips.
pub fn sect_pr(top: u32, left: u32, bottom: u32, right: u32) -> String {
    format!(
        "<w:sectPr><w:pgMar w:top=\"{top}\" w:right=\"{right}\" w:bottom=\"{bottom}\" \
w:left=\"{left}\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr>"
    )
}

/// Margins that match the default profile (4/4/3/3 cm).
pub fn good_sect_pr() -> String {
    sect_pr(2268, 2268, 1701, 1701)
}

/// Packs a `word/document.xml` string into a minimal valid `.docx` archive.
pub fn write_docx(path: &Path, document: &str) {
    let file = std::fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default();
    let parts: [(&str, &str); 3] = [
        (
            "[Content_Types].xml",
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/></Types>",
        ),
        (
            "_rels/.rels",
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>",
        ),
        ("word/document.xml", document),
    ];
    for (name, content) in parts {
        zip.start_file(name, opts).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

/// Body paragraph that satisfies the default profile's font/size/spacing rules.
pub fn good_para(text: &str) -> String {
    format!(
        "<w:p><w:pPr><w:spacing w:line=\"360\" w:lineRule=\"auto\"/></w:pPr>\
<w:r><w:rPr><w:rFonts w:ascii=\"Times New Roman\" w:hAnsi=\"Times New Roman\"/><w:sz w:val=\"24\"/></w:rPr>\
<w:t xml:space=\"preserve\">{text}</w:t></w:r></w:p>"
    )
}

/// Chapter-style heading (heading style, so the body size rule is skipped).
pub fn heading_para(text: &str, jc: &str) -> String {
    format!(
        "<w:p><w:pPr><w:pStyle w:val=\"Heading1\"/><w:jc w:val=\"{jc}\"/></w:pPr>\
<w:r><w:rPr><w:rFonts w:ascii=\"Times New Roman\" w:hAnsi=\"Times New Roman\"/></w:rPr><w:t>{text}</w:t></w:r></w:p>"
    )
}

/// Paragraph made of runs with an explicit italic flag, otherwise default-profile formatting.
pub fn run_para(runs: &[(&str, bool)]) -> String {
    let rs: String = runs
        .iter()
        .map(|(t, it)| {
            format!(
                "<w:r><w:rPr><w:rFonts w:ascii=\"Times New Roman\" w:hAnsi=\"Times New Roman\"/>{}<w:sz w:val=\"24\"/></w:rPr>\
<w:t xml:space=\"preserve\">{t}</w:t></w:r>",
                if *it { "<w:i/>" } else { "" }
            )
        })
        .collect();
    format!("<w:p><w:pPr><w:spacing w:line=\"360\" w:lineRule=\"auto\"/></w:pPr>{rs}</w:p>")
}

/// Writes `body` to `<dir>/t.docx` and runs `thesis-linter check --json` on it.
pub fn lint_body(dir: &Path, body: &str, extra: &[&str]) -> (bool, serde_json::Value) {
    let docx = dir.join("t.docx");
    write_docx(&docx, &document_xml(body));
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_thesis-linter"))
        .current_dir(dir)
        .arg("check")
        .arg(&docx)
        .arg("--json")
        .args(extra)
        .output()
        .unwrap();
    let json = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)));
    (out.status.success(), json)
}

pub fn viol_codes(v: &serde_json::Value) -> Vec<String> {
    v["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["code"].as_str().unwrap().to_string())
        .collect()
}

/// Runs `thesis-linter config ...` in `dir`.
pub fn config(dir: &Path, args: &[&str]) {
    let st = std::process::Command::new(env!("CARGO_BIN_EXE_thesis-linter"))
        .current_dir(dir)
        .arg("config")
        .args(args)
        .status()
        .unwrap();
    assert!(st.success());
}

/// Packs `body` into `<dir>/in.docx`, runs `check --fix out.docx --json`, and returns the JSON
/// result with the fixed `word/document.xml`.
pub fn fix_body(dir: &Path, body: &str) -> (serde_json::Value, String) {
    use std::io::Read;
    write_docx(&dir.join("in.docx"), &document_xml(body));
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_thesis-linter"))
        .current_dir(dir)
        .args(["check", "in.docx", "--fix", "out.docx", "--json"])
        .output()
        .unwrap();
    let json = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
    let mut xml = String::new();
    zip::ZipArchive::new(std::fs::File::open(dir.join("out.docx")).unwrap())
        .unwrap()
        .by_name("word/document.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    (json, xml)
}

/// `(code, paragraph)` pairs of a `check --json` result.
pub fn viol_pairs(v: &serde_json::Value, key: &str) -> Vec<(String, u64)> {
    v[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            (
                x["code"].as_str().unwrap().to_string(),
                x["paragraph"].as_u64().unwrap(),
            )
        })
        .collect()
}

use eframe::egui;

/// One text shape from a headless render: its text, color, bounding rectangle, and clip rectangle.
pub struct Drawn {
    pub text: String,
    pub color: egui::Color32,
    pub rect: egui::Rect,
    pub clip: egui::Rect,
    /// The largest font size in the text, in points.
    pub size: f32,
}

/// The color the glyphs of a text shape are painted in.
fn text_color(t: &egui::epaint::TextShape) -> egui::Color32 {
    let section = t.galley.job.sections.first().map(|s| s.format.color);
    let color = t
        .override_text_color
        .or(section)
        .unwrap_or(t.fallback_color);
    if color == egui::Color32::PLACEHOLDER {
        t.fallback_color
    } else {
        color
    }
}

pub fn collect(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<Drawn>) {
    match shape {
        egui::Shape::Vec(v) => v.iter().for_each(|s| collect(s, clip, out)),
        egui::Shape::Text(t) => out.push(Drawn {
            text: t.galley.text().to_string(),
            color: text_color(t),
            rect: egui::Rect::from_min_size(
                t.pos + t.galley.rect.min.to_vec2(),
                t.galley.rect.size(),
            ),
            clip,
            size: t
                .galley
                .job
                .sections
                .iter()
                .map(|s| s.format.font_id.size)
                .fold(0.0, f32::max),
        }),
        _ => {}
    }
}

/// A filled or stroked shape from a headless render. `width` is 0 for a fill; a stroked
/// rectangle's `rect` is the stroke's outer edge.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub color: egui::Color32,
    pub rect: egui::Rect,
    pub width: f32,
    pub clip: egui::Rect,
}

/// Everything one headless frame painted.
#[derive(Default)]
pub struct Scene {
    pub texts: Vec<Drawn>,
    pub fills: Vec<Paint>,
    pub strokes: Vec<Paint>,
    /// Every color a glyph, text background, or underline was painted in.
    pub text_colors: Vec<egui::Color32>,
}

impl Scene {
    /// Every color painted in this frame, transparent ones included.
    pub fn colors(&self) -> Vec<egui::Color32> {
        let mut all: Vec<egui::Color32> = self
            .fills
            .iter()
            .chain(&self.strokes)
            .map(|p| p.color)
            .collect();
        all.extend(&self.text_colors);
        all
    }

    /// The first text shape whose text is `text`.
    pub fn text(&self, text: &str) -> Option<&Drawn> {
        self.texts.iter().find(|d| d.text == text)
    }
}

fn paint(
    out: &mut Vec<Paint>,
    color: egui::Color32,
    rect: egui::Rect,
    width: f32,
    clip: egui::Rect,
) {
    out.push(Paint {
        color,
        rect,
        width,
        clip,
    });
}

fn collect_scene(shape: &egui::Shape, clip: egui::Rect, out: &mut Scene) {
    use egui::epaint::ColorMode;
    match shape {
        egui::Shape::Vec(v) => v.iter().for_each(|s| collect_scene(s, clip, out)),
        egui::Shape::Rect(r) => {
            paint(&mut out.fills, r.fill, r.rect, 0.0, clip);
            if r.stroke.width > 0.0 {
                let w = r.stroke.width;
                // WHY: a stroke's rect is its outer edge, whichever side of the shape rect it sits on.
                let outer = match r.stroke_kind {
                    egui::StrokeKind::Inside => r.rect,
                    egui::StrokeKind::Middle => r.rect.expand(w / 2.0),
                    egui::StrokeKind::Outside => r.rect.expand(w),
                };
                paint(&mut out.strokes, r.stroke.color, outer, w, clip);
            }
        }
        egui::Shape::LineSegment { points, stroke } => {
            let rect = egui::Rect::from_two_pos(points[0], points[1]);
            paint(&mut out.strokes, stroke.color, rect, stroke.width, clip);
        }
        egui::Shape::Path(p) => {
            let rect = egui::Rect::from_points(&p.points);
            paint(&mut out.fills, p.fill, rect, 0.0, clip);
            if let ColorMode::Solid(c) = p.stroke.color {
                paint(&mut out.strokes, c, rect, p.stroke.width, clip);
            }
        }
        egui::Shape::Circle(c) => {
            let rect = egui::Rect::from_center_size(c.center, egui::Vec2::splat(c.radius * 2.0));
            paint(&mut out.fills, c.fill, rect, 0.0, clip);
            paint(&mut out.strokes, c.stroke.color, rect, c.stroke.width, clip);
        }
        egui::Shape::Mesh(m) => {
            let rect = m.calc_bounds();
            for v in &m.vertices {
                paint(&mut out.fills, v.color, rect, 0.0, clip);
            }
        }
        egui::Shape::Text(t) => {
            collect(shape, clip, &mut out.texts);
            // WHY: mirrors epaint's text tessellation, so selection fills and placeholder colors count too.
            for row in &t.galley.rows {
                let visuals = &row.row.visuals;
                for (i, v) in visuals.mesh.vertices.iter().enumerate() {
                    let color = match t.override_text_color {
                        Some(c) if visuals.glyph_vertex_range.contains(&i) => c,
                        _ if v.color == egui::Color32::PLACEHOLDER => t.fallback_color,
                        _ => v.color,
                    };
                    out.text_colors.push(color);
                }
            }
            if t.underline.width > 0.0 {
                out.text_colors.push(t.underline.color);
            }
        }
        _ => {}
    }
}

/// A headless window that keeps its `egui` state between frames and takes input events.
pub struct Gui {
    pub ctx: egui::Context,
    frame: eframe::Frame,
    pub size: egui::Vec2,
}

impl Gui {
    /// A window of the given size with the startup theme and fonts.
    pub fn new(width: f32, height: f32) -> Gui {
        let ctx = egui::Context::default();
        thesis_linter::theme::setup(&ctx);
        Gui {
            ctx,
            frame: eframe::Frame::_new_kittest(),
            size: egui::vec2(width, height),
        }
    }

    pub fn screen(&self) -> egui::Rect {
        egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)
    }

    /// Runs one frame with `input` (its screen rect is set to the window).
    pub fn frame_with(
        &mut self,
        app: &mut thesis_linter::gui::ThesisLinterApp,
        mut input: egui::RawInput,
    ) -> Scene {
        input.screen_rect = Some(self.screen());
        let mut output = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(app, ui, &mut self.frame));
        output.textures_delta.clear();
        let mut scene = Scene::default();
        for clipped in &output.shapes {
            collect_scene(&clipped.shape, clipped.clip_rect, &mut scene);
        }
        scene
    }

    /// Runs one frame with the given events.
    pub fn frame(
        &mut self,
        app: &mut thesis_linter::gui::ThesisLinterApp,
        events: Vec<egui::Event>,
    ) -> Scene {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        self.frame_with(app, input)
    }

    /// Runs `n` frames with no input and returns the last.
    pub fn settle(&mut self, app: &mut thesis_linter::gui::ThesisLinterApp, n: usize) -> Scene {
        let mut last = Scene::default();
        for _ in 0..n {
            last = self.frame(app, Vec::new());
        }
        last
    }

    /// Moves the pointer to `pos`, then settles.
    pub fn hover(
        &mut self,
        app: &mut thesis_linter::gui::ThesisLinterApp,
        pos: egui::Pos2,
    ) -> Scene {
        self.frame(app, vec![egui::Event::PointerMoved(pos)]);
        self.settle(app, 30)
    }

    /// Presses and releases the primary button at `pos`, then settles.
    pub fn click(
        &mut self,
        app: &mut thesis_linter::gui::ThesisLinterApp,
        pos: egui::Pos2,
    ) -> Scene {
        self.frame(app, vec![egui::Event::PointerMoved(pos)]);
        self.frame(app, vec![button(pos, true)]);
        self.frame(app, vec![button(pos, false)]);
        self.settle(app, 30)
    }

    /// Presses `key` with `modifiers`, then releases it.
    pub fn key(
        &mut self,
        app: &mut thesis_linter::gui::ThesisLinterApp,
        key: egui::Key,
        modifiers: egui::Modifiers,
    ) -> Scene {
        self.frame(app, vec![key_event(key, modifiers, true)]);
        self.frame(app, vec![key_event(key, modifiers, false)])
    }

    /// The response of the widget that has keyboard focus, as drawn in the last frame.
    pub fn focused(&self) -> Option<egui::Response> {
        let id = self.ctx.memory(|m| m.focused())?;
        self.ctx.read_response(id)
    }

    /// The rect of the widget that has keyboard focus, as drawn in the last frame.
    pub fn focused_rect(&self) -> Option<egui::Rect> {
        self.focused().map(|r| r.rect)
    }
}

pub fn button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

pub fn key_event(key: egui::Key, modifiers: egui::Modifiers, pressed: bool) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

/// Runs `eframe::App::ui` for several frames at a fixed size, after the startup theme and fonts,
/// and returns the last frame's text shapes.
pub fn render(
    app: &mut thesis_linter::gui::ThesisLinterApp,
    width: f32,
    height: f32,
) -> Vec<Drawn> {
    Gui::new(width, height).settle(app, 5).texts
}
