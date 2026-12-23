# Assignment N102-ETW-PREREQ-01-REV-CONFIRM r2 — AUTHORISED, CONDITIONAL ON THE CORRECTED PREREQUISITE RETURN — narrow independent confirmation of the C2 ETW limb only

- **Role / class / milestone / stream:** REV / bounded **confirmation** (documentation and read-only inspection) / readiness condition **C2** (operational ETW before T0) / **S51**.
- **Subordinate assignment.** Under the registered order `N102-DIAG-01`; **not** an additional work order; **register stays 38**; no branch, base SHA or target ref is created.
- **Status: AUTHORISED but NOT YET EXECUTABLE.** Its subject is the corrected ETW prerequisite return (`r2`), so it becomes executable **only once that return is published**.
- **The dependency this revision corrects.** r1 named the **r1 prerequisite return** as its subject. That return is a **pre-capture stop**: it demonstrates **no** operational capability, and r1's questions **cannot be answered PASS or NOT PASS against it**. **Do not execute this assignment against the r1 return as though capability had been demonstrated, and do not treat the r1 stop as a confirmation subject.** If, at your entry, **only** the r1 return exists, **stop and report its absence as the blocker — do not manufacture a subject, do not re-run the check, and do not substitute your own capture.**
- **Why it exists.** C2 gates a frozen build slot. Without an independent check, the gate's only evidence would be an **EX self-assessment accepted by the same EP that commissioned it**, contrary to **G10** and to **AGENTS.md decision rule 2**. This is the **minimum** confirmation required, and it is deliberately limited to **one** condition.
- **Model capability:** REV capability; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; no paid processing.

## 1. Subject and standard

- **Subject:** `.docs/reports/S51/ex-n102-etw-prereq-02/execution-report.md` (blob resolved at your entry from the live tip).
- **Standard it must be judged against:** `.docs/assignments/N102-ETW-PREREQ-01-EX.md` **r2** — **including its §7 fail-closed publication procedure**.
- **For context only, and not as a subject:** the r1 return `.docs/reports/S51/ex-n102-etw-prereq-01/execution-report.md` records the **stop** that r2 corrects. You may read it to understand what was corrected; **you do not confirm it, re-adjudicate it, or award it criteria.**

## 2. Questions — these and nothing else

Answer each with **PASS / NOT PASS / NOT APPLICABLE** and exact citation.

- **EC-1 Scope fidelity.** Did the run execute **only** through `logman.exe` and `tracerpt.exe` for capture and decode, **only** provider `Microsoft-Windows-Kernel-Process`, **only** keyword mask `0x10`, **the explicit level `win:Informational`**, and **only** event IDs 1 and 2 — with **no** additional provider, keyword, level, tool, wrapper or instrumentation, and with read-only inspection tooling used only as the r2 assignment §3 permits?
- **EC-2 Session discipline.** Was there **exactly one** session, uniquely named; was there **no** pre-existing residue before start; was the session **absent** after stop; and was there **no retry** of `logman start` (both `logman query -ets` outputs present)?
- **EC-3 Elevation boundary.** Was elevation used **only** for `logman start`/`stop`, with the session returning to non-elevated, and **no** persistent elevation, service, scheduled task, registry or environment change?
- **EC-4 Lifecycle evidence.** Do the decoded rows show **ProcessStart** for the single stimulus image with a **PID**, and **ProcessStop** for the **same PID** with **`ExitStatus = 7`** — and is the stimulus's own recorded PID and exit code consistent with them?
- **EC-5 Bounds and containment.** Did the session stay within **90 seconds** and **32 MB** circular; were outputs confined to run-owned scratch; was the `.etl` removed after conversion; and was run scratch removed with **absence verified**?
- **EC-6 Honest accounting.** Does the report affirmatively state that **no** compilation, subject materialisation, diagnostic preparation, T0, repetition, attempt or clock time was consumed — and is that consistent with everything it demonstrates?
- **EC-7 Privacy.** Were only the stimulus rows published, with no command lines, no unrelated process activity, no user names and no host name?

**Optional, and not scored:** if the report's publication section shows a **deviation from the r2 assignment §7 procedure**, state it as an observation in one line. **Do not widen the gate on it**: the seven questions above decide CONFIRMED or NOT CONFIRMED, and a publication-procedure defect belongs to the separate governance incident assessment, not to this gate.

## 3. What you may and may not do

**You may:** read this repository and its Git objects; use run-owned scratch under `.temp/`; publish **one** report by local Git.
**You may not:** start or stop any ETW session; compile anything; run any `cargo`, `rustc` or linker invocation; materialise a subject; perform any checkout, restore, stash, reset, clean, clone, worktree, archive, export or reconciliation; dispatch CI; modify any product, test, workflow, contract, fixture, state, plan, assignment, handoff or other Actor's report; or move, consume or reset any attempt. **Do not re-run the capability check** — you are confirming evidence, not producing it. **No general readiness review, no design review, no repeat capture.**

## 4. Disposition and return

Return **CONFIRMED** (C2's ETW limb is demonstrated) or **NOT CONFIRMED** (state the exact criterion that fails). **You are not asked to review** the diagnostic design, C1, C3, C4, C5, C6, the reconciliation instrument, the installation order, the licensing determination or the publication incident — **do not comment on them beyond noting that they are out of scope.** **This report is a gate input, not an acceptance**: it does not authorise the diagnostic, which binds only when EP records both this CONFIRMED verdict and its own r5 conditions, and **it does not discharge COND-D** (EP records that, on independently verified evidence).

## 5. Slot, alias and containment

- **Alias:** `solo-rev-n102-etw-prereq-01-confirm`. **Report slot:** `.docs/reports/S51/rev-n102-etw-prereq-01-confirm/execution-report.md` — **verified absent at issue; use only this slot and overwrite nothing.**
- **Run scratch:** `.temp/solo-rev-n102-etw-prereq-01-confirm/`, removed before your Owner return with absence verified. **No OS temporary directory.**
- **Publication:** local Git only, non-forced, isolated `GIT_INDEX_FILE`, explicit changed-path inventory; **apply the r2 assignment §7 fail-closed procedure to every Git command** — immediate exit-code checks, `hash-object -w`, object-ID validation as non-empty and 40 hex and existing and typed, isolated index seeded from the approved parent, verified staged inventory, validated tree/commit/parent/ancestry, remote re-read immediately before push, and rejection of any empty-source, deletion, wildcard, force or extra-destination refspec. **Unset `GIT_INDEX_FILE` before any normal status check**; **no direct API or MCP publication**. **On any failure or uncertain remote state, stop and inspect; do not blindly retry; do not recreate a missing ref without explicit recovery authority.**
- **Preserve** local `HEAD` (`b0541a2…`), the local branch, the **normal index**, the single worktree, and every unrelated tracked, untracked and ignored file.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`

