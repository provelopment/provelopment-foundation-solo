# Assignment N102-ETW-PREREQ-01-REV-CONFIRM r1 — AUTHORISED, CONDITIONAL ON THE PREREQUISITE RETURN — narrow independent confirmation of the C2 ETW limb only

- **Role / class / milestone / stream:** REV / bounded **confirmation** (documentation and read-only inspection) / readiness condition **C2** (operational ETW before T0) / **S51**.
- **Subordinate assignment.** Under the registered order `N102-DIAG-01`; **not** an additional work order; **register stays 38**; no branch, base SHA or target ref is created.
- **Status: AUTHORISED but NOT YET EXECUTABLE.** Its subject is the ETW prerequisite return, so it becomes executable **only once that return is published**. **If that return does not exist at your entry, stop and report that fact — do not manufacture a subject.**
- **Why it exists.** C2 gates a frozen build slot. Without an independent check, the gate's only evidence would be an **EX self-assessment accepted by the same EP that commissioned it**, contrary to **G10** and to **AGENTS.md decision rule 2**. This is therefore the **minimum** confirmation required, and it is deliberately limited to **one** condition.
- **Model capability:** REV capability; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; no paid processing.

## 1. Subject

`.docs/reports/S51/ex-n102-etw-prereq-01/execution-report.md` (blob resolved at your entry from the live tip) and `.docs/assignments/N102-ETW-PREREQ-01-EX.md` **r1** as the standard it was executed against.

## 2. Questions — these and nothing else

Answer each with **PASS / NOT PASS / NOT APPLICABLE** and exact citation.

- **EC-1 Scope fidelity.** Did the run use **only** `logman.exe` and `tracerpt.exe`, **only** provider `Microsoft-Windows-Kernel-Process`, **only** keyword mask `0x10`, and **only** event IDs 1 and 2 — with **no** additional provider, keyword, tool, wrapper or instrumentation?
- **EC-2 Session discipline.** Was there **exactly one** session, uniquely named; was there **no** pre-existing residue before start; and was the session **absent** after stop (both `logman query -ets` outputs present)?
- **EC-3 Elevation boundary.** Was elevation used **only** for `logman start`/`stop`, with the session returning to non-elevated, and **no** persistent elevation, service, scheduled task, registry or environment change?
- **EC-4 Lifecycle evidence.** Do the decoded rows show **ProcessStart** for the single stimulus image with a **PID**, and **ProcessStop** for the **same PID** with **`ExitStatus = 7`** — and is the stimulus's own recorded PID and exit code consistent with them?
- **EC-5 Bounds and containment.** Did the session stay within **90 seconds** and **32 MB** circular; were outputs confined to run-owned scratch; was the `.etl` removed after conversion; and was run scratch removed with **absence verified**?
- **EC-6 Honest accounting.** Does the report affirmatively state that **no** compilation, subject materialisation, diagnostic preparation, T0, repetition, attempt or clock time was consumed — and is that consistent with everything it demonstrates?
- **EC-7 Privacy.** Were only the stimulus rows published, with no command lines, no unrelated process activity, no user names and no host name?

## 3. What you may and may not do

**You may:** read this repository and its Git objects; use run-owned scratch under `.temp/`; publish **one** report by local Git.
**You may not:** start or stop any ETW session; compile anything; run any `cargo`, `rustc` or linker invocation; materialise a subject; perform any checkout, restore, stash, reset, clean, clone, worktree, archive, export or reconciliation; dispatch CI; modify any product, test, workflow, contract, fixture, state, plan, assignment, handoff or other Actor's report; or move, consume or reset any attempt. **Do not re-run the capability check** — you are confirming evidence, not producing it.

## 4. Disposition and return

Return **CONFIRMED** (C2's ETW limb is demonstrated) or **NOT CONFIRMED** (state the exact criterion that fails). **You are not asked to review** the diagnostic design, C1, C3, C4, C5, C6, the reconciliation instrument, the installation order or the licensing determination — **do not comment on them beyond noting that they are out of scope.** **This report is a gate input, not an acceptance**: it does not authorise the diagnostic, which binds only when EP records both this CONFIRMED verdict and its own r4 conditions.

## 5. Slot, alias and containment

- **Alias:** `solo-rev-n102-etw-prereq-01-confirm`. **Report slot:** `.docs/reports/S51/rev-n102-etw-prereq-01-confirm/execution-report.md` — **verified absent at issue; use only this slot and overwrite nothing.**
- **Run scratch:** `.temp/solo-rev-n102-etw-prereq-01-confirm/`, removed before your Owner return with absence verified. **No OS temporary directory.**
- **Publication:** local Git only, non-forced, isolated `GIT_INDEX_FILE`, explicit changed-path inventory; unset `GIT_INDEX_FILE` before any normal status check; **no direct API or MCP publication**.
- **Preserve** local `HEAD` (`b0541a2…`), the local branch, the **normal index**, the single worktree, and every unrelated tracked, untracked and ignored file.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
