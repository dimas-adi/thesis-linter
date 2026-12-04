# Review Loop (`[opus]`, no code edits)

Read only in review phases and by `/loop-review`. `docs/AGENTS.md` still applies.

1. Start or resume per AGENTS: Phase Loop, step 1. `bash scripts/validate.sh` must be green before the review starts, even on a resume.
2. If the `thermo-nuclear-code-quality-review` skill is available, load it (the Skill tool in Claude Code; by name in other harnesses). Review only the scope named in the task.
3. Prefer measured proof: run throwaway scripts or tests outside the repo (or in a temp dir) instead of guessing. Mark anything not measured as "Reasoned".
4. Write `docs/reviews/<scope>.md`: a short "Checked, no finding" list, then one table, max 30 rows, columns `ID | File:Line | Category (Security/Quality) | Severity (High/Medium/Low) | Finding | Proof`. Merge similar Low findings into one row. Example row:
   `| S1 | backend/src/auth.ts:42 | Security | High | The failed-login count is read and written in two queries, so parallel requests pass the limit (R-007). | Measured: 30 parallel wrong logins gave 11x 401 instead of at most 5. |`
5. Write the fix tasks in `docs/TASKS.md` as their own numbered phase, never under the review phase:
   - Phase number: the one the review task names; otherwise the next free number (highest phase number in `docs/TASKS.md` + 1). Heading: `## Phase N: <scope> Fixes (PENDING, sonnet)`. Task IDs use that number (`TN.1`, `TN.2`, ...).
   - One task per High or Medium finding: `- [ ] **Tn.m** [model] (<finding ID>, <Severity>; <rule IDs it concerns>): change. Proof: <test name or check>.` Cite the rule IDs (`R-###`) whenever the finding concerns a rule.
   - Security tasks first, then deletions, then restructuring.
   - Low findings: one grouped `[haiku]` task, or list them under `Not fixing:` with a one-line reason.
6. Mark the review task `[x]` and the review phase DONE. Edit nothing except `docs/reviews/<scope>.md` and `docs/TASKS.md` (and `docs/ROADMAP.md` when a `/loop-*` command authorizes it). Write the Phase Completion Output (AGENTS: Output) and stop.
