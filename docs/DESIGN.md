# Design System: Thesis Linter GUI

The GUI design contract. GUI tasks cite it as `DESIGN: <section>`. It adapts the public *impeccable* design skill (github.com/pbakaus/impeccable, Apache-2.0: `reference/mode-operate.md`, `reference/craft-floor.md`, `reference/typeset.md`, `reference/colorize.md`) to a native `egui` window, so agents need neither the skill nor network access. When this file and the skill differ, this file wins.

## Mode and use scene
- **Mode: Operate.** The visitor completes a task: open a thesis, see what breaks the campus rules, fix it, export a copy or report. Scanability, consistency, and standard controls outrank expression. The world lends only type, palette, density, and one signature move; it never changes the layout model or replaces a standard control.
- **Use scene:** an Indonesian student or supervisor at a desk or in a library, in daylight, with the thesis open in Word beside the app, checking a long list of findings. So: light theme by default, dark theme when the OS asks for it, and a dense but calm table.
- **Signature move: the proofreader's margin.** Every finding is a line in a ruled list whose left gutter shows the paragraph number in mono numerals (`¶ 142`), like a supervisor's mark in the margin of a printed draft. Category is a full tinted chip, never a side stripe.

## Tokens
All colors live in one `Theme` struct in `src/theme.rs` (light and dark), applied through `egui::Visuals` and `egui::Style`. No other file uses a raw color literal. Values are sRGB hex chosen from OKLCH ramps with neutrals tinted toward the ink hue.

| Token | Light | Dark | Use |
|---|---|---|---|
| `ground` | `#F7F5F0` | `#16181D` | Central panel background (paper). |
| `rail` | `#EDE9E0` | `#1E2128` | Left settings rail and top bar. |
| `raised` | `#FFFFFF` | `#252932` | Text inputs, combo popups, the findings table body. |
| `rule` | `#D6D0C2` | `#343945` | Separators, table rules, input borders. |
| `ink` | `#1F2430` | `#E8E6E1` | Primary text. |
| `ink_muted` | `#545A68` | `#A9ADB8` | Secondary text, labels, column headers. |
| `accent` | `#24539E` | `#8DB0EC` | Primary button fill, selection, focus ring, active tab. |
| `on_accent` | `#FFFFFF` | `#10131A` | Text on `accent`. |
| `danger` | `#A8261C` | `#F0938A` | Error status text and icon. |
| `success` | `#2C6A39` | `#8FD19E` | Clean-run message. |
| `layout_bg` / `layout_fg` | `#E2EBF8` / `#1F4C8F` | `#1E2C45` / `#A9C3EE` | Layout chip. |
| `structure_bg` / `structure_fg` | `#ECE4F3` / `#5B3483` | `#2E2440` / `#CDB5EA` | Structure chip. |
| `academic_bg` / `academic_fg` | `#F6E7DB` / `#8A4512` | `#3D2A1D` / `#F0C29E` | Academic chip. |

Contrast floor (WCAG 2.x relative luminance): `ink`, `ink_muted`, `danger`, `success`, and every chip `fg` on its background reach at least 4.5:1 in both themes; `on_accent` on `accent` reaches 4.5:1. A test computes these from the tokens.

## Type
Fonts are bundled in `assets/fonts/` (SIL OFL 1.1, license files beside them) and loaded with `include_bytes!`, so the `.exe` and the Linux binary need no installed fonts.
- **UI face:** Atkinson Hyperlegible (Regular, Bold, Italic). Designed for legibility, which suits long finding lists.
- **Data face:** IBM Plex Mono Regular, only for paragraph numbers, violation codes, file sizes, and values in cm/pt. Never as a "technical" costume for labels or headings.

| Role | Face | Size (pt) | Color |
|---|---|---|---|
| `title` | UI Bold | 18 | `ink` |
| `section` | UI Bold | 14 | `ink` |
| `body` | UI Regular | 14 | `ink` |
| `label` | UI Regular | 13 | `ink_muted` |
| `data` | Mono Regular | 13 | `ink` |
| `status` | UI Regular | 13 | `ink_muted`, or `danger` for errors |

Map roles onto `egui::TextStyle` (`Heading`=title, `Body`, `Button`=body, `Small`=label, `Monospace`=data, plus a named `section` style). Line length of messages in the table wraps inside its column; nothing overflows the window at 800x600.

## Space and layout
- **Scale:** 4, 8, 12, 16, 24, 32 px. `item_spacing` 8x8, `button_padding` 12x6, panel inner margin 16. More space above a section heading (24) than below it (8).
- **Regions:** top bar (app name, Open, document name, profile switcher), left rail (profile settings in collapsible sections: Page margins, Typography, Chapters and captions, Foreign terms; Save buttons pinned at the rail bottom), central panel (summary and filter tabs, action bar, findings table), bottom status bar.
- **Corners:** 6 px on buttons, inputs, chips; 0 on panels. No shadows except egui popups (offset 0x2, blur 8, `rule` at 40% alpha).
- **Minimum window:** 800x600; the rail is resizable between 260 and 420 px.

## States
Every state is designed, not default:
- **Empty (no document):** the central panel shows a centered message `Open a thesis (.docx) or drop it here.` with the primary `Open thesis…` button below it. No table header.
- **Loading:** linting a large file shows `Checking <file name>…` in the status bar.
- **Clean:** `No violations found.` in `success` with the profile name.
- **Findings:** summary line `<n> findings in <file name>`; filter tabs show counts (`All 12`, `Layout 3`, `Structure 4`, `Academic 5`).
- **Filtered empty:** `No <tab> findings.` in `ink_muted`.
- **Error:** status bar text in `danger`, starting with `Error` (R-050), naming the problem and the recovery.
- **Disabled:** Fix and Export buttons stay visible but disabled with no document, at 40% opacity of their normal colors.
- **Focus:** a 2 px `accent` ring on the focused widget; keyboard navigation reaches every control.
- **Hover:** buttons lighten or darken one ramp step; table rows show a `rail` tint.

## Copy
- English, the product's own words. Controls name their action: `Open thesis…`, `Fix and save copy…`, `Export HTML report…`, `Save profile`, `Save dictionary`. A trailing `…` means a dialog opens.
- Each violation code has a human label shown in the table, with the code itself in `data` style beside it: `MARGIN_ERROR` → `Page margin`, `FONT_ERROR` → `Font`, `SPACING_ERROR` → `Line spacing`, `HEADING_ERROR` → `Chapter heading`, `CAPTION_SEQ_ERROR` → `Caption numbering`, `CITATION_ORPHAN` → `Citation without reference`, `DRAFT_TOKEN_ERROR` → `Draft marker`, `DOUBLE_SPACE_ERROR` → `Double space`, `FOREIGN_TERM_NOT_ITALIC` → `Foreign term not italic`.
- Errors name the problem and the recovery, e.g. `Error: could not read thesis.docx (not a Word document). Open a .docx file saved by Word.`

## Bans
From the impeccable craft floor; a task may not reintroduce them:
- Cards wrapped around every group, and any card nested in a card. Group with space, headings, and rules instead.
- A colored bar down one side of a box (side stripe), for any state or category.
- Gradient text, glass or blur effects, glowing halos, purple-to-blue gradients.
- Pure black (`#000000`) or untinted gray text; gray text on a colored chip.
- Emoji or Unicode glyphs standing in for icons. Use text labels, or drawn `egui` shapes in one stroke weight.
- A label or kicker above a heading, and decorative section numbers.
- Monospace for anything that is not data.
- Bounce or elastic easing. Motion, if any, is egui's default 0.1 s fade and nothing else.
- A modal dialog for anything except the OS Open and Save dialogs.
