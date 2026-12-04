# Design System: Thesis Linter GUI

The GUI design contract. GUI tasks cite it as `DESIGN: <section>`. It adapts the public *Hallmark* design skill (github.com/nutlope/hallmark, `skills/hallmark`: the Floor in `SKILL.md`, `references/flow.md` § App screens, `references/craft.md`, `references/interaction-and-states.md`, and the Almanac theme in `references/themes/almanac.md`) to a native `egui` window, so agents need neither the skill nor network access. When this file and the skill differ, this file wins.

## Scope and direction
- **Scope: app screen.** A tool someone works in: open a thesis, see what breaks the campus rules, fix it, export a copy or a report. Hallmark's marketing rules (hero, fold, word budget, section rhythm, photographs, reveals) do not apply. The bar is earned familiarity: the tool disappears into the task.
- **Theme: Almanac,** the register of a reference book: cool slate stock, a pale printed sheet, blue-black ink, a grotesk for structure, mono figures lined up in a column, two rule weights, square corners, and one deep magenta kept small. The theme lends palette, faces, radius, and surfaces only, never layout, navigation, or ornament.
- **Light only.** Hallmark never ships a dual-mode system unprompted, so there is one light theme. Set `egui` to light visuals regardless of the OS theme.
- **Signature: the printed sheet.** The findings list is set as a reference book sets a table: on the pale sheet, a 2px ink rule under the column heads, hairlines between rows, the paragraph number in mono right-aligned in its own column (`¶ 142`), and the selected row on a paper step. This is the one object the tool is known by.

## Tokens
All colors and fonts live in one `Theme` struct in `src/theme.rs`, applied through `egui::Visuals` and `egui::Style`. No other file uses a raw color literal or loads a font. Values are the Almanac OKLCH tokens converted to sRGB.

| Token | OKLCH | sRGB | Use |
|---|---|---|---|
| `paper` | 84% 0.012 245 | `#C4CBD2` | Central panel and status bar ground. |
| `paper_2` | 81% 0.012 245 | `#BBC2C8` | Top bar and left rail (the second neutral for chrome), hovered row. |
| `paper_3` | 77% 0.012 245 | `#AEB5BB` | Selected row, pressed control. |
| `sheet` | 93.5% 0.008 245 | `#E5EAEF` | The printed sheet under the findings table; text inputs; popups. |
| `ink` | 16% 0.020 245 | `#060E15` | Heads and primary text. |
| `ink_2` | 24% 0.018 245 | `#182027` | Body text and messages. |
| `muted` | 38% 0.016 245 | `#3B434B` | Labels, column heads, status, input edges. |
| `rule` | 73% 0.013 240 | `#A1A9AF` | 1px hairlines between rows and regions. |
| `rule_2` | 32% 0.018 240 | `#2B343B` | The one 2px rule under the table head and under the top bar. |
| `accent` | 45% 0.180 350 | `#970D63` | The primary button fill, the active tab underline, selection stroke. |
| `accent_2` | 37% 0.160 350 | `#75004B` | Primary button hover and press. |
| `accent_ink` | 97% 0.006 245 | `#F2F6F9` | Text on `accent` and `accent_2`. |
| `focus` | 46% 0.190 350 | `#9D0367` | The 2px focus ring. |
| `error` | 43% 0.16 28 | `#941714` | Error status text. |
| `success` | 40% 0.11 150 | `#005725` | Clean-run message. |

Contrast floor (WCAG 2.x relative luminance), checked by a test: `ink`, `ink_2`, and `muted` on `paper`, `paper_2`, `paper_3`, and `sheet` reach 4.5:1; `accent`, `error`, and `success` on `paper`, `paper_2`, and `sheet` reach 4.5:1; `accent_ink` on `accent` and `accent_2` reaches 4.5:1; `focus` on `paper` and `sheet` reaches 3:1. Magenta (`accent`, `accent_2`, `focus`) stays under 5% of the window: the one primary button, the active tab, the focus ring, the selection stroke.

## Type
Fonts are bundled in `assets/fonts/` (SIL OFL 1.1, license files beside them) and loaded with `include_bytes!`, so the Windows `.exe` and the Linux binary need no installed fonts. Two families, three weights in all.
- **UI face:** Hanken Grotesk, static instances cut from the variable font: Regular (400) for body, labels, and controls; SemiBold (600) for heads only; Italic (400) for in-text emphasis only. Labels, column heads, and tab names are this face a step smaller, sentence case, untracked, in `muted`.
- **Figure face:** IBM Plex Mono Regular, only for numerals that compare and machine values: paragraph numbers, counts, violation codes, cm and pt values. Never for a label, a head, or a button.

The scale is fixed at a ratio of about 1.2 from a 15 px body (an app range, not marketing sizes):

| Role | Face | Size (px) | Color |
|---|---|---|---|
| `title` | Hanken SemiBold | 21 | `ink` |
| `section` | Hanken SemiBold | 17.5 | `ink` |
| `body` | Hanken Regular | 15 | `ink_2` |
| `label` | Hanken Regular | 13 | `muted` |
| `figure` | Plex Mono Regular | 13 | `ink_2` |
| `status` | Hanken Regular | 13 | `muted`, or `error` for errors |

Map roles onto `egui::TextStyle` (`Heading`=title, `Body`, `Button`=body, `Small`=label, `Monospace`=figure, plus a named `section` style). A head is one weight and one color. Messages wrap inside their column; nothing overflows the window at 800x600.

## Space and layout
- **Scale:** 2, 4, 8, 12, 16, 24, 40 px; no other spacing value. `item_spacing` 8x8, `button_padding` 12x6, panel inner margin 16. More space above a section head (24) than below it (8).
- **Controls:** 32 to 40 px tall; two button sizes at most. Square corners on panels and the sheet; 2 px radius on buttons, inputs, and tabs; no shadows anywhere except the OS's own popups.
- **Shell:** a top bar (the wordmark `Thesis Linter` in `section` style, `Open thesis…`, the document file name, the profile switcher) over a 2px `rule_2` line; a resizable left rail, 260 to 420 px, holding profile settings in collapsible sections (Page margins, Typography, Chapters and captions, Foreign terms) with both Save buttons pinned at its bottom; the central panel; a status bar along the bottom.
- **Central panel:** the summary line, the filter tabs, the action bar (`Fix and save copy…` as the one filled primary, `Export HTML report…` as a hairline-outlined secondary), then the sheet holding the findings table full width.
- **Surface ladder:** space first, then a hairline, then a paper step. No card, no box drawn around a group, no card inside anything. The sheet is the only raised surface.
- **Minimum window:** 800x600.

## States
Every region that shows data has its states designed, not left to defaults:
- **Empty (no document):** the central panel shows `Open a thesis (.docx) or drop it here.` and the primary `Open thesis…` button beneath it. No table, no tabs.
- **Loading:** while a file is checked, the status bar says `Checking <file name>…`.
- **Clean:** `No violations found.` in `success`, with the profile name.
- **Findings:** the summary `<n> findings in <file name>`; tabs carry counts in the figure face (`All 12`, `Layout 3`, `Structure 4`, `Academic 5`).
- **Filtered empty:** `No <tab> findings.` in `muted` on the sheet.
- **Error:** the status bar text in `error`, starting with `Error` (R-050), saying what broke and what to do. Never color alone: the word `Error` carries it too.
- **Controls, every one:** default; hover (one signal: a paper step, or `accent_2` on the primary); focus (a 2px `focus` ring, shown at once, never animated); active (one step darker); disabled (the control stays visible at 55% opacity and does nothing); loading where an action takes time.

## Copy
- English, the product's own words, sentence case. Controls name their action: `Open thesis…`, `Fix and save copy…`, `Export HTML report…`, `Save profile`, `Save dictionary`. A trailing `…` means a dialog opens.
- Each violation code has a human label shown in the table, with the code itself beside it in the figure face: `MARGIN_ERROR` → `Page margin`, `FONT_ERROR` → `Font`, `SPACING_ERROR` → `Line spacing`, `HEADING_ERROR` → `Chapter heading`, `CAPTION_SEQ_ERROR` → `Caption numbering`, `CITATION_ORPHAN` → `Citation without reference`, `DRAFT_TOKEN_ERROR` → `Draft marker`, `DOUBLE_SPACE_ERROR` → `Double space`, `FOREIGN_TERM_NOT_ITALIC` → `Foreign term not italic`. The category (Layout, Structure, Academic) is plain `label` text, never a colored chip.
- Errors say what happened, why if known, and what to do, with no "Oops" and no exclamation mark: `Error: could not read thesis.docx (not a Word document). Open a .docx file saved by Word.`
- Punctuation: a true ellipsis `…`, curly quotes, no em or en dash in UI text.

## Bans
The Hallmark Floor and app-screen rules, restated for `egui`; no task may reintroduce them:
- A color or font used anywhere outside the `Theme` tokens.
- An eyebrow or kicker above a head; a label, tab, or column head in capitals or tracked letters.
- One word in a head set apart by italic, color, or weight.
- A card, a boxed group, or a card inside a card; a colored bar down one side of a row or box.
- Middle-dot-joined meta strings (`a · b · c`), arrows glued to text, decorative status dots.
- An emoji or Unicode glyph standing in for an icon (the pilcrow `¶` is typography, not an icon).
- A purple-to-blue gradient, any gradient, glow, or shadow on a surface.
- Mono for anything that is not a figure or a machine value.
- Motion that is not state: no animated entrance, no bounce; egui's default 0.1 s fade on hover is the only motion.
- A modal dialog for anything except the OS Open and Save dialogs.
- An invented figure anywhere in the UI or sample data.
