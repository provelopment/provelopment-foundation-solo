# Assignment N102-ETW-PREREQ-01-REV-CONFIRM r3 — **PREPARED — NOT EXECUTABLE** — narrow independent confirmation of the corrected ETW evidence, scoped to `EC-2` and `EC-7` and only the conditions the correction affects

- **Role / class / milestone / stream:** REV / bounded **confirmation** (documentation and read-only inspection) / readiness condition **C2** / **S51**.
- **Subordinate assignment.** Under the registered order `N102-DIAG-01`; **not** an additional work order; **register stays 38**; no branch, base SHA or target ref is created.
- **Status: PREPARED — NOT EXECUTABLE.** r3 **supersedes r2**, which is **consumed and preserved unaltered in Git history**. **Activation requires all three:** (a) **S52 closure recorded** after independent verification under `PUBINC-01-REV-CLOSE-01`; (b) **any required fresh Owner authority** for the corrective session; (c) a **separate EP execution authorisation** for `N102-ETW-PREREQ-01-EX r3`. **In addition, this assignment becomes executable only once the r3 prerequisite return exists.** If, at your entry, only the r1 or r2 return exists, **stop and report that fact** — do not confirm a stop as if it were capability, and do not re-run the check.
- **Why a second confirmation round exists.** r2 returned **`NOT CONFIRMED`** with **`EC-1`, `EC-3`, `EC-4`, `EC-5` and `EC-6` PASS** and **`EC-2`** and **`EC-7`** **`NOT PASS`**. The correction addresses exactly those two criteria. **Re-running all seven questions against a new session would be a generic repeat of the whole review**, which this assignment expressly does not commission.
- **Model capability:** REV capability; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; no paid processing.

## 1. Subject and standard

- **Subject:** `.docs/reports/S51/ex-n102-etw-prereq-03/execution-report.md` (blob resolved at your entry from the live tip).
- **Standard:** `.docs/assignments/N102-ETW-PREREQ-01-EX.md` **r3** — in particular its **§6** evidence list, **§6.1** exclusions, **§7** publication control and **§11** criteria — read with `.docs/execution-plan.md` **§4.20.12**.
- **For context only, not as subjects:** the **r2 return** (`NOT CONFIRMED`) and the **r2 verdict**, and the **r1 return** (the earlier pre-capture stop). **You do not confirm, re-adjudicate or award criteria to any of them.**

## 2. Questions — these and nothing else

Answer each with **PASS / NOT PASS / NOT APPLICABLE** and exact citation.

- **`EC-2` — session discipline.** Does the report contain **both AUTHORITATIVE ELEVATED `logman query -ets` inventories, pre-start and post-stop, published IN FULL** — each showing the header and every running session name with its provider list — and does it affirmatively establish **unique-name absence before start** and **the run-owned session's absence after stop**, with **exactly one** session, **no retry** of `logman start`, and an explicit **(pre)/(post) set difference** for the run's own session name? **This is the criterion r2 failed.**
- **`EC-7` — privacy and evidence minimisation.** Does the report publish **only the stimulus lifecycle rows** — with **no unrelated process identifier in any base**, **no incidental executable name or path**, **no unrelated start/stop pair**, **no descriptive mention that names it**, **no command lines** beyond the authorised stimulus, **no user or account names** beyond the single integrity-level value, and **no host name or private absolute path**? **This is the second criterion r2 failed.**

**Then, and only to the extent the correction itself affects them**, state whether the new session's own **`EC-3` elevation boundary**, **`EC-5` bounds and containment** and **`EC-6` honest accounting** are established **for that session**, including that the **elevated inventory reads** fall inside the single bounded elevation and that the session returned to non-elevated. **Do not assess `EC-1` or `EC-4` as fresh criteria**: if the report shows the same provider, keyword, level, events, stimulus and correlation, that is **noted for consistency only**. **The historical `EC-1`, `EC-3`, `EC-4`, `EC-5` and `EC-6` passes are NOT transferred to the new session, and you must not present them as if they were.**

## 3. What you may and may not do

**You may:** read this repository and its Git objects; use run-owned scratch under `.temp/`; publish **one** report by local Git.
**You may not:** start or stop any ETW session; compile anything; run any `cargo`, `rustc` or linker invocation; materialise a subject; perform any checkout, restore, stash, reset, clean, clone, worktree, archive, export or reconciliation; dispatch CI; modify any product, test, workflow, contract, fixture, state, plan, assignment, handoff or other Actor's report; perform any reference recovery; or move, consume or reset any attempt. **Do not re-run the capability check** — you are confirming evidence, not producing it. **No general readiness review, no design review, no repeat capture.**

## 4. Disposition and return

Return **`CONFIRMED`** (both outstanding criteria are satisfied by durably published evidence) or **`NOT CONFIRMED`** (state the exact criterion and the exact missing evidence). **You are not asked to review** the diagnostic design, `C1`–`C6`, `COND-A`–`COND-F`, the reconciliation instrument, the installation order, the licensing determination or the publication incident — **do not comment on them beyond noting that they are out of scope.** **This report is a gate input, not an acceptance**: it does not authorise the diagnostic, and **it discharges no `COND-D`** — **EP alone records a `COND-D` discharge, on independently verified evidence.**

## 5. Slot, alias, containment and publication

- **Alias:** `solo-rev-n102-etw-prereq-01-confirm-02`. **Report slot:** `.docs/reports/S51/rev-n102-etw-prereq-01-confirm-02/execution-report.md` — a **DISTINCT new slot**, allocated here and to be verified absent at issue. **Do NOT write to, amend or overwrite** `.docs/reports/S51/rev-n102-etw-prereq-01-confirm/execution-report.md`: **the r2 verdict is preserved there, and a second confirmation must not overwrite the first.**
- **Run scratch:** `.temp/solo-rev-n102-etw-prereq-01-confirm-02/`, removed before your Owner return with absence verified. **No OS temporary directory for Actor-owned output.**
- **Publication:** **local Git only**, non-forced, under **`.docs/execution-plan.md` §4.18** (the consolidated publication control; it supersedes the r2 instrument clause). Isolated `GIT_INDEX_FILE` **inside the run scratch, absolute, distinct from `.git/index`, and OUTSIDE `.git/` entirely**; seeded from the approved parent read from the live tip; **unset before any normal status check**; removed with **absence verified**. **Exact path inventory as an exact list with per-path status, with zero/one/many handled; resolved refspec printed and validated; expected-parent equality re-read immediately before push; post-push assertion that exactly one reference advanced forward with no deletion and no additional destination; independent remote readback.** **On any failure or uncertain remote state, stop and route under §4.19; never retry blindly and never recreate a missing reference.** **No direct API or MCP publication.**
- **Preserve** local `HEAD` (`b0541a2…`), the local branch, the **normal index**, the single worktree, and every unrelated tracked, untracked and ignored file.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
