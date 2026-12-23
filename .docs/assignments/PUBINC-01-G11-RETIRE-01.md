# Assignment PUBINC-01-G11-RETIRE-01 r1 — **AUTHORISED — EXECUTABLE NOW** — mechanical G11 retirement of the consumed S52 records (S52, closing)

- **Role / class / stream:** **REV** / mechanical **G11 retirement** (documentation only) / **S52**, now **closed**.
- **Authority.** The Owner dispatch of 23 December 2026 (EP formal close) directs EP to commission the mechanical G11 retirement; **S52 was formally closed at the r34 publication** (plan §4.22) after release conditions 1–3 were independently verified and condition 4 was recorded. **This order is the commission.** It authorises **only** the mechanical deletions and the single report addition enumerated below. **It authorises no audit, no re-verification, no re-adjudication, no technical act, no recovery, no reference movement and no edit of historical evidence.**
- **Status: AUTHORISED — EXECUTABLE NOW.** The S52 governance hold is released on the verified publication of the r34 closure record; this order is **bookkeeping**, not technical progression. It adds **no** register row (register stays **38**) and consumes **no** diagnostic resource.
- **Model capability:** REV capability; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; no paid processing.

## 1. Exact eligible deletions — twelve paths

1. `.docs/assignments/PUBINC-01-AUD-01.md`
2. `.docs/handoffs/HO-PUBINC-01-AUD-01.md`
3. `.docs/assignments/PUBINC-01-REV-CLOSE-01.md`
4. `.docs/handoffs/HO-PUBINC-01-REV-CLOSE-01.md`
5. `.docs/assignments/PUBINC-01-REV-CLOSE-CONFIRM-01.md`
6. `.docs/handoffs/HO-PUBINC-01-REV-CLOSE-CONFIRM-01.md`
7. `.docs/state/streams/S52.yaml`
8. `.docs/reports/S52/ep-n102-governance-correction/execution-report.md`
9. `.docs/reports/S52/rev-pubinc-01-close/execution-report.md`
10. `.docs/reports/S52/ep-pubinc-final-correction/execution-report.md`
11. `.docs/assignments/PUBINC-01-G11-RETIRE-01.md`
12. `.docs/handoffs/HO-PUBINC-01-G11-RETIRE-01.md`

**Delete these and nothing else.** Items 11 and 12 are this order and its handoff: read them first, then retire them in the same publication. **Git history preserves every deleted byte**; the closure record and the preserved reports pin the evidence.

## 2. Exact preserve list — do not delete, do not edit

`.docs/execution-plan.md` (**§4.22 closure record and §4.23 Owner decision**); `.docs/reports/S52/aud-pubinc-01/execution-report.md` (**authoritative finding record**); `.docs/reports/S52/rev-pubinc-final-confirm/execution-report.md` (**independent verification record**); `.docs/reports/S52/ep-pubinc-formal-close/execution-report.md` (**closure report**); `.docs/reports/S52/rev-pubinc-g11-retire/execution-report.md` (**added by this retirement**); `.docs/decisions/N102-ETW-PREREQ-01-OWNER-DECISION.md` (**live Owner decision**); **every S51 assignment, handoff, state and report**; `.docs/project.md`, `.docs/plan.md`, `.docs/architecture.md`; **every framework, product, test, workflow, configuration, fixture and crate path**.

## 3. Publication — mechanical and fail-closed

- **Alias:** `solo-rev-pubinc-g11-retire-01`. **Report slot:** `.docs/reports/S52/rev-pubinc-g11-retire/execution-report.md` — **verify absent at entry**. **Run scratch:** `.temp/solo-rev-pubinc-g11-retire-01/` — create it **before** any run-owned output; `TEMP`/`TMP` inside it; remove it with **absence verified**.
- **Approved parent:** the **live tip of `seaop/communication` at entry**. Require that the tip **contains this order at `.docs/assignments/PUBINC-01-G11-RETIRE-01.md` and the closure report at `.docs/reports/S52/ep-pubinc-formal-close/execution-report.md`**; then use that tip as the parent. **Do not predict a SHA and do not use `HEAD`.**
- **Expected exact inventory: 13 paths — 12 `D` (the list in §1) and 1 `A` (your report). No `M`, no other addition, no other deletion.**
- Apply **`.docs/execution-plan.md` §4.18 and §4.19 in full**: isolated `GIT_INDEX_FILE` **inside the run scratch, absolute, distinct from `.git/index`, outside `.git/` entirely**; seeded from the approved parent tree; every Git exit checked; exact inventory as a path/status collection with zero/one/many handling; tree/commit validated; exact parent; ancestry/fast-forward; pre-push remote readback equals the parent; refspec by explicit concatenation, printed and validated, destination exactly `refs/heads/seaop/communication`; normal non-forced single-destination push; actual output and independent readback; expected effect affirmed (one forward advance, no deletion, no other destination). **On any failure or uncertain state: stop and inspect; no blind retry; no reference recovery.**
- **Credential handling:** use process-scoped `GCM_INTERACTIVE=never` and `GIT_TERMINAL_PROMPT=0` where supported; **no persistent configuration change, no weakened authentication, no credential exposure**.
- **Preserve** local `HEAD` (`b0541a2…`), the local branch, the normal index, the single worktree and every unrelated tracked, untracked and ignored file. **No checkout, restore, stash, reset, clean, clone, worktree, reconcile or recovery.**

## 4. Output

Return to **EP**: the exact deleted paths, the exact added path, the commit/tree/blob identifiers, the resolved refspec, pre-push and post-push readback, the ref-set diff, the isolated-index and scratch absences, workspace preservation, and any deviation. **Do not edit any historical report or the plan.** **After this retirement S52 has no live state; the durable closure record is plan §4.22 and the preserved pinned reports.** **This order is not a technical gate and does not precede, enable or block S51 progression.**
