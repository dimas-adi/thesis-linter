//! The Almanac theme from `docs/DESIGN.md`: color tokens, text styles, and bundled fonts.
//! This is the only file that holds a color literal or loads a font.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow,
    Stroke, TextStyle, Visuals, vec2,
};
use std::sync::Arc;

/// Every color token in DESIGN: Tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub paper: Color32,
    pub paper_2: Color32,
    pub paper_3: Color32,
    pub sheet: Color32,
    pub ink: Color32,
    pub ink_2: Color32,
    pub muted: Color32,
    pub rule: Color32,
    pub rule_2: Color32,
    pub accent: Color32,
    pub accent_2: Color32,
    pub accent_ink: Color32,
    pub focus: Color32,
    pub error: Color32,
    pub success: Color32,
}

const HANKEN_REGULAR: &str = "HankenGrotesk-Regular";
const HANKEN_SEMIBOLD: &str = "HankenGrotesk-SemiBold";
const HANKEN_ITALIC: &str = "HankenGrotesk-Italic";
const PLEX_MONO: &str = "IBMPlexMono-Regular";

/// The SemiBold face, for heads only.
pub fn semibold() -> FontFamily {
    FontFamily::Name(HANKEN_SEMIBOLD.into())
}

/// The Italic face, for in-text emphasis only.
pub fn italic() -> FontFamily {
    FontFamily::Name(HANKEN_ITALIC.into())
}

/// The `section` text style (DESIGN: Type).
pub fn section() -> TextStyle {
    TextStyle::Name("section".into())
}

/// Corner radius of buttons, inputs, and tabs.
const CONTROL_RADIUS: u8 = 2;
/// Inner margin of every panel.
pub const PANEL_MARGIN: i8 = 16;

impl Theme {
    pub const fn almanac() -> Theme {
        Theme {
            paper: Color32::from_rgb(0xC4, 0xCB, 0xD2),
            paper_2: Color32::from_rgb(0xBB, 0xC2, 0xC8),
            paper_3: Color32::from_rgb(0xAE, 0xB5, 0xBB),
            sheet: Color32::from_rgb(0xE5, 0xEA, 0xEF),
            ink: Color32::from_rgb(0x06, 0x0E, 0x15),
            ink_2: Color32::from_rgb(0x18, 0x20, 0x27),
            muted: Color32::from_rgb(0x3B, 0x43, 0x4B),
            rule: Color32::from_rgb(0xA1, 0xA9, 0xAF),
            rule_2: Color32::from_rgb(0x2B, 0x34, 0x3B),
            accent: Color32::from_rgb(0x97, 0x0D, 0x63),
            accent_2: Color32::from_rgb(0x75, 0x00, 0x4B),
            accent_ink: Color32::from_rgb(0xF2, 0xF6, 0xF9),
            focus: Color32::from_rgb(0x9D, 0x03, 0x67),
            error: Color32::from_rgb(0x94, 0x17, 0x14),
            success: Color32::from_rgb(0x00, 0x57, 0x25),
        }
    }

    /// Light visuals built from the tokens: square panels, 2 px controls, no shadows.
    pub fn visuals(&self) -> Visuals {
        let radius = CornerRadius::same(CONTROL_RADIUS);
        let hairline = |c| Stroke::new(1.0, c);
        let widget = |fill, stroke: Stroke, fg| egui::style::WidgetVisuals {
            bg_fill: fill,
            weak_bg_fill: fill,
            bg_stroke: stroke,
            corner_radius: radius,
            fg_stroke: Stroke::new(1.0, fg),
            expansion: 0.0,
        };
        let mut v = Visuals::light();
        v.dark_mode = false;
        v.override_text_color = None;
        v.weak_text_color = Some(self.muted);
        v.widgets.noninteractive = widget(self.paper, hairline(self.rule), self.ink_2);
        v.widgets.noninteractive.corner_radius = CornerRadius::ZERO;
        v.widgets.inactive = widget(self.sheet, hairline(self.muted), self.ink_2);
        // WHY: buttons paint `weak_bg_fill`; transparent keeps secondary buttons hairline-only.
        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        v.widgets.hovered = widget(self.paper_2, hairline(self.muted), self.ink);
        // WHY: egui draws a focused widget with the `active` visuals, so its stroke is the 2px focus ring.
        v.widgets.active = widget(self.paper_3, Stroke::new(2.0, self.focus), self.ink);
        v.widgets.open = widget(self.paper_2, hairline(self.muted), self.ink);
        // WHY: egui draws selected text in the selection stroke color; `accent` on `paper_3` misses 4.5:1.
        v.selection.bg_fill = self.paper_2;
        v.selection.stroke = Stroke::new(2.0, self.accent);
        v.hyperlink_color = self.accent;
        v.faint_bg_color = self.paper_2;
        v.extreme_bg_color = self.sheet;
        v.text_edit_bg_color = Some(self.sheet);
        v.code_bg_color = self.sheet;
        v.warn_fg_color = self.error;
        v.error_fg_color = self.error;
        v.panel_fill = self.paper;
        v.window_fill = self.sheet;
        v.window_stroke = hairline(self.rule);
        v.window_corner_radius = CornerRadius::ZERO;
        v.menu_corner_radius = CornerRadius::ZERO;
        v.window_shadow = Shadow::NONE;
        v.popup_shadow = Shadow::NONE;
        v.text_cursor.stroke = Stroke::new(2.0, self.ink);
        v.ime_composition.active_underline_stroke = Stroke::new(2.0, self.ink);
        v.ime_composition.inactive_underline_stroke = Stroke::new(2.0, self.muted);
        v.striped = false;
        v.disabled_alpha = 0.55;
        v
    }

    /// Turns `v` into the visuals of the one filled primary button: `accent`, `accent_2` on hover and
    /// press, and no stroke (see `focus_ring`).
    pub fn primary_visuals(&self, v: &mut Visuals) {
        let w = &mut v.widgets;
        for (state, fill) in [
            (&mut w.inactive, self.accent),
            (&mut w.hovered, self.accent_2),
            (&mut w.active, self.accent_2),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.fg_stroke.color = self.accent_ink;
        }
        w.inactive.bg_stroke = Stroke::NONE;
        w.hovered.bg_stroke = Stroke::NONE;
        w.active.bg_stroke = Stroke::NONE;
    }

    /// A 2 px `focus` ring just inside `rect`, for controls that draw no ring of their own.
    pub fn focus_ring(&self, painter: &egui::Painter, rect: egui::Rect) {
        painter.rect_stroke(
            rect,
            CornerRadius::same(CONTROL_RADIUS),
            Stroke::new(2.0, self.focus),
            egui::StrokeKind::Inside,
        );
    }

    /// Turns `v` into the visuals of the `paper_2` chrome (top bar and rail): hover and press stay a
    /// paper step darker than the ground under them.
    pub fn chrome_visuals(&self, v: &mut Visuals) {
        let w = &mut v.widgets;
        for (state, fill) in [
            (&mut w.hovered, self.paper_3),
            (&mut w.open, self.paper_3),
            (&mut w.active, self.rule),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
        }
    }

    /// Sets the light visuals and DESIGN: Space values on `ctx`, whatever the OS theme is.
    pub fn apply(&self, ctx: &egui::Context) {
        ctx.set_theme(egui::ThemePreference::Light);
        let visuals = self.visuals();
        ctx.all_styles_mut(|style| {
            style.visuals = visuals.clone();
            let s = &mut style.spacing;
            s.item_spacing = vec2(8.0, 8.0);
            s.button_padding = vec2(12.0, 6.0);
            s.interact_size.y = 32.0;
            s.window_margin = Margin::same(PANEL_MARGIN);
            s.menu_margin = Margin::same(8);
            s.indent = 16.0;
            // WHY: the scroll fade is a gradient, which DESIGN: Bans forbids.
            s.scroll.fade.strength = 0.0;
        });
    }
}

/// WCAG 2.x contrast ratio between two opaque colors, from 1.0 to 21.0.
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    fn luminance(c: Color32) -> f32 {
        // WHY: WCAG 2.x linearizes sRGB with this piecewise curve before weighting the channels.
        let lin = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Installs the bundled faces and the DESIGN: Type scale on `ctx`.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        (
            HANKEN_REGULAR,
            &include_bytes!("../assets/fonts/HankenGrotesk-Regular.ttf")[..],
        ),
        (
            HANKEN_SEMIBOLD,
            &include_bytes!("../assets/fonts/HankenGrotesk-SemiBold.ttf")[..],
        ),
        (
            HANKEN_ITALIC,
            &include_bytes!("../assets/fonts/HankenGrotesk-Italic.ttf")[..],
        ),
        (
            PLEX_MONO,
            &include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf")[..],
        ),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    // WHY: egui's default fonts stay behind the bundled ones as glyph fallbacks only.
    let defaults = fonts.families.get(&FontFamily::Proportional).cloned();
    let fallbacks = defaults.unwrap_or_default();
    let family = |first: &str| {
        std::iter::once(first.to_owned())
            .chain(fallbacks.iter().cloned())
            .collect::<Vec<_>>()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, family(HANKEN_REGULAR));
    fonts.families.insert(semibold(), family(HANKEN_SEMIBOLD));
    fonts.families.insert(italic(), family(HANKEN_ITALIC));
    fonts
        .families
        .get_mut(&FontFamily::Monospace)
        .expect("egui defines a monospace family")
        .insert(0, PLEX_MONO.to_owned());
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::new(21.0, semibold())),
            (section(), FontId::new(17.5, semibold())),
            (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
            (
                TextStyle::Button,
                FontId::new(15.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Small,
                FontId::new(13.0, FontFamily::Proportional),
            ),
            (
                TextStyle::Monospace,
                FontId::new(13.0, FontFamily::Monospace),
            ),
        ]
        .into();
        style.drag_value_text_style = TextStyle::Monospace;
    });
}

/// Startup setup: bundled fonts, then the Almanac theme.
pub fn setup(ctx: &egui::Context) {
    install_fonts(ctx);
    Theme::almanac().apply(ctx);
}
