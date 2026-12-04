# Active Tasks Checklist

## Phase 0: Human Setup (DONE, Human) — tasks in docs/TASKS-DONE.md

## Phase 1: Harness (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 2: Core Engine Review (DONE, Opus) — tasks in docs/TASKS-DONE.md

## Phase 3: Core Engine Fixes (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 4: GUI Review (DONE, Opus) — tasks in docs/TASKS-DONE.md

## Phase 5: GUI Fixes (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 6: Linux Support (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 7: Rename to Thesis Linter (DONE, Sonnet) — tasks in docs/TASKS-DONE.md

## Phase 8: GUI Redesign (DONE, Sonnet)
Read `docs/DESIGN.md` before every task; it is the design contract (D-008, adapted from the Hallmark skill and its Almanac theme) and its Bans apply to every task. GUI state and actions stay egui-free (SPEC: GUI logic); new GUI tests go in `tests/gui_design.rs` and use the headless render from `tests/gui_state.rs` (move the shared `render` and `collect` helpers into `tests/common/mod.rs`, including each text shape's color). Existing GUI tests keep passing; the `Save dictionary` and `Save profile` labels stay as they are (R-063). No change to `linter`, `structure`, `fixer`, `config`, or `report`.

- [x] **T8.1** [sonnet] (R-067): Add `src/theme.rs` with a `Theme` struct holding every DESIGN: Tokens entry (one light theme), `Theme::almanac()`, and `apply(&egui::Context)` that sets light `Visuals` (panel and window fills, widget fills and strokes per state, selection, hyperlink, error color, square panels and 2 px control radius, no shadows) and `Style` spacing from DESIGN: Space and layout. Call it once on startup; the app stays light whatever the OS theme is. Add a pure `contrast_ratio(a, b) -> f32` (WCAG 2.x). No `Color32` literal outside `src/theme.rs`. Proof: `theme_tokens_meet_contrast_floor`: every pair in the DESIGN: Tokens contrast floor meets its ratio (4.5 for text pairs, 3.0 for `focus`), and each token's sRGB value equals the DESIGN table; `grep -rn "Color32::from_rgb" src | grep -v src/theme.rs` prints nothing.
- [x] **T8.2** [sonnet] (R-068): In `src/theme.rs`, add `install_fonts(&egui::Context)` that loads the four TTF files in `assets/fonts/` (`HankenGrotesk-Regular`, `-SemiBold`, `-Italic`, `IBMPlexMono-Regular`) with `include_bytes!`, makes Hanken Grotesk Regular the first `Proportional` font and IBM Plex Mono the first `Monospace` font, registers `SemiBold` and `Italic` as named families, and sets the `TextStyle` sizes from DESIGN: Type (with a named `section` style; heads use `SemiBold`). Proof: `bundled_fonts_are_installed`: after `install_fonts`, the font definitions list `HankenGrotesk-Regular` first for `Proportional` and `IBMPlexMono-Regular` first for `Monospace`, `TextStyle::Body` is 15.0, and `TextStyle::Small` is 13.0.
- [x] **T8.3** [sonnet] (R-069, R-071, R-073): Draw the DESIGN: States. Add `pub fn view_state(&self) -> ViewState` (`Empty`, `Clean`, `Findings`, `FilteredEmpty`) on `ThesisLinterApp`, and render each as DESIGN describes, with the status bar colored by `error` for `Error` statuses and `muted` otherwise. Proof: `empty_state_shows_open_prompt` (headless render with no document has the prompt text and an `Open thesis…` text shape, and no `Code` header), `clean_and_filtered_empty_states` (a clean file shows `No violations found.`; a document with only Layout findings on the Structure tab shows `No Structure findings.`), and `error_status_uses_error_color` (after loading a missing file, the status text shape's color equals the theme's `error`).
- [x] **T8.4** [sonnet] (R-070): Rebuild the findings table as the DESIGN signature (the printed sheet): on the `sheet` token, column heads in `label` style over a 2px `rule_2` line, 1px `rule` hairlines between rows, the paragraph number right-aligned in the figure face (`¶ <n>`, or `Document` for 0), the category as plain `label` text (no chip), the human label from DESIGN: Copy with the code beside it in the figure face, and the wrapped message. Add `pub fn label_for(code: &str) -> &'static str` with the nine labels, falling back to the code itself. Filter tabs show `<label> <count>`. Proof: `findings_rows_show_label_code_and_paragraph` (one document with all nine codes renders each human label, each code, and `¶ <n>` for a body finding and `Document` for a margin finding), `filter_tabs_show_counts` (tab texts carry counts equal to `filtered().len()` for each tab).
- [x] **T8.5** [sonnet] (R-069, R-072): Lay out the regions from DESIGN: Space and layout: the top bar (`Thesis Linter`, `Open thesis…`, the document file name, the profile switcher), the resizable left rail (260 to 420 px) with collapsible sections and both Save buttons pinned at its bottom, the central panel with summary, tabs, and an action bar (`Fix and save copy…` as the primary button, `Export HTML report…` as secondary), and the status bar. Set the minimum window size to 800x600 in `run`. Proof: `layout_fits_800x600_with_long_findings`: with a 400-character message and a 120-character file name, every text shape at 800x600 lies inside its clip rect and the screen; `save_buttons_stay_on_screen_with_long_dictionary` still passes.
- [x] **T8.6** [haiku] (R-067 to R-073): Change the markers of R-067 to R-073 in `docs/SPEC.md` to *(existing test: <name>)* with the test names above, and raise `BASE_TEST_PASS`. Proof: `grep -c "not yet tested" docs/SPEC.md` prints `0`; `bash scripts/validate.sh` exits 0.

## Phase 9: GUI Design Review (PENDING, Opus)
- [ ] **T9.1** [opus] (R-063, R-067 to R-073): Review `src/gui.rs`, `src/theme.rs`, and `tests/gui_design.rs` against `docs/DESIGN.md` (Tokens, Type, Space and layout, States, Copy, Bans) and the cited rules, per AGENTS: Review Loop. Measure at least: contrast of every token pair actually drawn (not only the pairs in the test), text overflow at 800x600 and 1280x800 with long messages, keyboard reach of every control, and any color literal or ban that slipped in. Write fix tasks into Phase 10. Proof: `docs/reviews/gui-design.md` exists with the findings table, and Phase 10 in `docs/TASKS.md` has one task per High or Medium finding.

## Phase 10: GUI Design Fixes (PENDING, Sonnet)
Tasks are written by Phase 9.
