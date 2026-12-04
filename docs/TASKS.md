# Active Tasks Checklist

## Phase 0: Human Setup (DONE, Human) — tasks in docs/TASKS-DONE.md

## Phase 1: Harness (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 2: Core Engine Review (DONE, Opus) — tasks in docs/TASKS-DONE.md

## Phase 3: Core Engine Fixes (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 4: GUI Review (DONE, Opus) — tasks in docs/TASKS-DONE.md

## Phase 5: GUI Fixes (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 6: Linux Support (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 7: Rename to Thesis Linter (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 8: GUI Redesign (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 9: GUI Design Review (DONE, Opus)
- [x] **T9.1** [opus] (R-063, R-067 to R-073): Review `src/gui.rs`, `src/theme.rs`, and `tests/gui_design.rs` against `docs/DESIGN.md` (Tokens, Type, Space and layout, States, Copy, Bans) and the cited rules, per AGENTS: Review Loop. Measure at least: contrast of every token pair actually drawn (not only the pairs in the test), text overflow at 800x600 and 1280x800 with long messages, keyboard reach of every control, and any color literal or ban that slipped in. Write fix tasks into Phase 10. Proof: `docs/reviews/gui-design.md` exists with the findings table, and Phase 10 in `docs/TASKS.md` has one task per High or Medium finding.

## Phase 10: GUI Design Fixes (PENDING, Sonnet)
Findings and measurements are in `docs/reviews/gui-design.md`. Read `docs/DESIGN.md` before every task; its Bans apply. GUI state and actions stay egui-free (SPEC: GUI logic). New GUI tests go in `tests/gui_design.rs`. Where a proof needs input, extend the headless `render` in `tests/common/mod.rs` with a variant that takes `egui::Event`s per frame (pointer move and press, `Key::Tab`, `Key::Space`) and returns fills and strokes as well as text shapes. Existing tests keep passing unchanged. No change to `linter`, `structure`, `fixer`, `config`, or `report`.

- [ ] **T10.1** [sonnet] (M5, Medium; R-067): In `Theme::visuals`, set `text_cursor` (and any other `Visuals` color still inherited from `Visuals::light()`) from the tokens. Proof: `every_drawn_color_is_a_token`: renders the empty state, the findings state, a hovered button, a focused Profile name field after Ctrl+A, and the open profile combo box (settled for 30 frames). Every fill, stroke, and text color drawn is a `Theme` token or transparent.
- [ ] **T10.2** [sonnet] (M1, Medium; DESIGN: States): Give hover and press a visible signal on `paper_2` ground (top bar and rail): a hovered control's fill differs from the ground under it, and a pressed one is one step darker than hovered. Section heads included; no box drawn around a head at rest (DESIGN: Bans). Proof: `hover_changes_fill_in_every_region`: in the top bar (`Open thesis…`), the rail (`Save profile`, a section head), and the central panel (`Export HTML report…`), the fill under the pointer changes on hover and again on press.
- [ ] **T10.3** [sonnet] (M2, Medium; DESIGN: States): Make the focus ring visible on every focusable control: section heads draw the 2 px `focus` ring when focused, and on the primary button the ring sits outside the `accent` fill (or another treatment) so it reaches 3:1 against both the fill and the ground. Proof: `focus_ring_visible_on_every_control`: Tab through every control in the findings state at 1280x800. For each focused widget, a stroke at least 2 px wide is drawn around its rect, and the stroke color reaches 3:1 against the ground outside the widget and against the widget's own fill, unless the ring lies wholly outside that fill.
- [ ] **T10.4** [sonnet] (M3, Medium; R-063): Fix the rail keyboard order and reach. Tab visits the rail top to bottom (Profile name, each section head and its fields, then Save dictionary and Save profile), and a focused rail control scrolls into view. Both Save buttons stay pinned and on screen (R-063). Proof: `rail_tab_order_follows_reading_order`: at 800x600 with every section open, the rail Tab order matches visual top-to-bottom order, ends with the two Save buttons, includes the dictionary box, and every focused rail control lies inside its clip rect. `save_buttons_stay_on_screen_with_long_dictionary` still passes.
- [ ] **T10.5** [sonnet] (M4, Medium; R-072): Keep the filter tabs inside the central panel at any count and rail width, for example by wrapping the tab row, so the sheet never grows wider than the window. Proof: `layout_fits_800x600_with_wide_rail_and_many_findings`: at 800x600, with the rail dragged to 420 px and at least 1200 findings (four-digit `All` count), every text shape lies inside its clip rect and the window.
- [ ] **T10.6** [sonnet] (M6, Medium; DESIGN: States): Add the Loading state. A drop or an Open dialog result sets the status to `Checking <file name>…` and asks for a repaint, and the lint runs on the next frame. `load_file` stays synchronous for existing callers. Proof: `loading_status_shows_checking`: after a file is dropped (an `egui::RawInput` with `dropped_files`), the first rendered frame draws `Checking <file name>…` in the status bar, and a later frame shows the findings.
- [ ] **T10.7** [sonnet] (M7, Medium; R-050): In the GUI only, turn a failed document check into DESIGN: Copy form: `Error: could not read <file name> (<short reason>). Open a .docx file saved by Word.`. The reason must be plain words, with no OS error codes, archive internals, or absolute paths. The status still starts with `Error` (R-050), and CLI messages stay as they are. Proof: `open_errors_say_what_to_do`: a missing path, a non-zip file named `.docx`, and a zip without `word/document.xml` each produce a status that starts with `Error: could not read <file name>`, ends with `Open a .docx file saved by Word.`, and contains neither `os error` nor the temp directory path.
- [ ] **T10.8** [sonnet] (Q1, Medium; SPEC: GUI logic): Split `src/gui.rs` into `src/gui/mod.rs` (`ThesisLinterApp` state and actions, `ViewState`, `FilterTab`, `label_for`, `APP_TITLE`; no egui import) and `src/gui/view.rs` (all drawing, file dialogs, `impl eframe::App`, `run`). In the same task, delete the duplication: one const table of `(code, label, category)` drives `label_for`, `FilterTab::matches`, and the category column; `recheck` and `export_html` share one lint-and-store step; `central` dispatches with one `match` on `ViewState`; the status keeps its error kind as data, not as a `starts_with("Error")` test. Public paths used by tests stay the same. Proof: `grep -n "egui" src/gui/mod.rs` prints nothing; `wc -l src/gui/*.rs` shows each file under 600 lines; every existing GUI test passes unchanged.
- [ ] **T10.9** [haiku] (L1, Low; DESIGN: Copy, Type): (a) curly quotes in `Saved profile ‘…’.` and `Switched to ‘…’.`; (b) tab names in the `label` style (`TextStyle::Small`; `muted`, or `ink` when selected); (c) make the status label non-selectable, so it is not a Tab stop. Proof: `status_copy_matches_design`: after a save or a switch the status contains no `'`, the tab text shapes are 13 px, and in a Tab walk the status label never takes focus.

Not fixing:
- L1 (a): the status after a check keeps `violation(s)`, because `load_file_populates_violations_and_status` asserts that word; the summary line above the tabs already uses the DESIGN wording.
- L2: The `accent` ring on inputs and drag values comes from `selection.stroke`. Changing it to `focus` would recolor selected text to `focus` on `paper_2` (4.41:1, under 4.5), and both colors are the same magenta, above 3:1 against the ground. The hovered and selected row in DESIGN describe a row-selection feature that does not exist; add one through `/loop-feature` if wanted.
