# C-1 CORRECTED COPY — superseding section 8.2 (two-host verification census)

**What this document is.** This is the C-1 corrected presentation of **section 8.2** of the preserved
EX corrective report. It supersedes **only** that section's two-host verification census — the Windows
column of the gate table and the classification of the skipped steps. It is published beside the C-1
report in `.docs/reports/S14/ex-m1-02-evidence-correction/`.

**Preserved original (unchanged; remains the evidential record):**

- path: `.docs/reports/S14/ex-m1-02-corrective/execution-report.md`
- blob: `8b78e4c8c360fc89a171436389f3ac0a364ad76c`
- section: `## 8. Verification results at the exact corrective candidate` → `### 8.2 Two-host authoritative verification — the unchanged rust-verify workflow` (original document lines 313–354)
- published: `seaop/communication@d635cb33a2ca7fd76678b4c374960666babd1df7`
- unchanged: re-verified byte-identical at entry tip `seaop/communication@e1e3ccd82104bac92256368c74c7f2e4eb79aaca`

**What is NOT changed.** Sections 8.1, 8.3 and 8.4 of the preserved report, and sections 9 to 15,
stand exactly as published. The measured payload evidence of 8.3 (derived lengths 438 / 496 and the
derived digests), the command disposition of 8.4, and the N102 finding of section 9 are unaffected by
this correction and are not restated here as altered facts. Every technical value is preserved.

**Authoritative source of the correction.** The preserved census companions of the same submission:

- `evidence/ci-jobs-50810943976.json` (blob `7eea93c6718325f659683de21befcd986c3aa54b`) — machine record, **73 steps per verify job**;
- `evidence/ci-50810943976-step-outcomes.txt` (blob `289eeeeaa368f82f06756a5bf02d324be128a44d`) — the same census in text.

Independent adjudication: REV M1-02 corrective outcome-review decision attempt 2
(`seaop/communication@f2c1d6b96bc9a5f71876b8a8ea184ed6238bbe27`,
`.docs/reports/S14/rev-m1-02-review-02/execution-report.md`, blob
`3a43563637e2b98e8d919cfcdd83dcc73ae9fa40`), finding **O1**, required section 8.2 to be corrected to the
authoritative census with the consequence stated plainly.

---

## 8.2 Two-host authoritative verification — the unchanged `rust-verify` workflow (corrected)

Pre-dispatch validation (recorded in `evidence/ci-dispatch.txt`, unchanged): workflow blob at the
candidate `8933fb2f1e0363962b62d49339e501428059439a` (**equal to the approved pin**);
`workflow_dispatch` present; push trigger limited to `main` and `solo-wo-118-avif-v4-r01` (so the
candidate push started nothing); `permissions: contents: read`; **no `secrets.*` reference**;
`persist-credentials: false`; `ubuntu-24.04` / `windows-2025` with `fail-fast: false`,
`timeout-minutes: 45`; no `continue-on-error` outside comments; no deployment, environment or release
step; standard hosted runners only.

- **Run:** `50810943976`, **head `1f33e5fc330a5cb8818425b3394a88c3036fbae3`**, `workflow_dispatch`, created 2026-12-21T13:26:53Z.
- **Jobs:** `verify (ubuntu-24.04)` = **156808620667** (**success**), `verify (windows-2025)` = **156808621155** (**failure**, see section 9), `avif-reference-oracle` = **156808623051** (`skipped` — push-conditioned, not required by M1-02).
- **Step census (re-derived from the machine record, 73 steps in each verify job):** **78 steps succeeded, 67 were skipped, and exactly one failed.**

**The 67 skips are not all host-inapplicable — this is the point of the correction.**

- **Linux job (156808620667):** 73 steps — **44 success, 29 skipped**. All 29 skips are
  **host-inapplicable** (Windows-only steps); no Linux step was prevented by a failure.
- **Windows job (156808621155):** 73 steps — **34 success, 38 skipped, 1 failure**. Of the 38 skips:
  - **24 are host-inapplicable** (Linux-only or Ubuntu-only steps: 3, 6, 9, 11, 12, 14, 19, 21, 23, 25, 27, 30, 33, 35, 37, 39, 41, 43, 46, 47, 49, 51, 52, 55);
  - **14 stepped past the step-57 failure without executing** (58–71): **five mandatory verification gates** (59, 61, 63, 64, 66), **one reporting step** (70), and **eight steps that would have been host-inapplicable regardless** (58, 60, 62, 65, 67, 68, 69, 71).

The step-57 failure therefore removed Windows-side mandatory verification that is **not** substitutable
by a host-inapplicable skip. Both categories are `skipped` in the machine record, but they have
different evidential meaning, and the table below separates them.

| Gate | Linux | Windows |
|---|---|---|
| Checkout (pinned SHA, credentials not persisted) | success | success |
| Revisions / runner identity recorded | success | success |
| Pinned toolchain installed and asserted | success | success |
| Locked dependency fetch | success | success |
| Component security gate — `cargo-deny 0.20.2` | **success** | **success** |
| Workspace package-set gate | success | success |
| Format check | success | success |
| Strict lint (`-D warnings`) | **success** | **success** |
| **Test (workspace, all targets, locked)** | **success** | **success** |
| N108 / V2 / V3 / AVIF / N122 / N124–N130 / N131–N135 gates | success | success |
| `Windows N102 isolation canaries (Windows only)` | skipped (host-inapplicable) | **success** |
| `Windows N102 event-identity repeatability (Windows only, 12 runs)` | skipped (host-inapplicable) | **FAILURE** |
| Architecture checker on the real checkout | success | **skipped — not run: mandatory gate prevented by the step-57 failure (step 59)** |
| Architecture refusal self-test | success | **skipped — not run: mandatory gate prevented by the step-57 failure (step 61)** |
| Test-failure tripwire (normal + injected `SOLO_CI_INJECT_TEST_FAILURE=1`) | success | **skipped — not run: mandatory gate prevented by the step-57 failure (step 63)** |
| Release build (workspace, locked) | success | **skipped — not run: mandatory gate prevented by the step-57 failure (step 64)** |
| Release CLI smoke | success | **skipped — not run: mandatory gate prevented by the step-57 failure (step 66)** |
| Forbidden import / bypass refusal with restore | success | skipped (Ubuntu-only step) |
| Two clean release builds compared byte-for-byte | success | skipped (Ubuntu-only step) |
| Job summary | success | **skipped — reporting step not run: prevented by the step-57 failure (step 70)** |
| Snapshot-test filesystem cleanup | success | skipped (Ubuntu-only step) |

Authoritative per-step machine-readable record: `evidence/ci-50810943976-step-outcomes.txt`, consistent
with `evidence/ci-jobs-50810943976.json`.

### The consequence, stated plainly

**The mandatory Windows verification set was incomplete at the corrective candidate.** At
`1f33e5fc330a5cb8818425b3394a88c3036fbae3`, the Windows-side **architecture checker**, **architecture
refusal self-test**, **test-failure tripwire**, **release build (workspace, locked)** and **release CLI
smoke** did not execute at all. They were prevented by the earlier failure of step 57, not skipped as
inapplicable to the host, and **no skipped gate is a pass**. The job summary (step 70) is a reporting
step; its absence does not add a verification gate to the missing set, but it is recorded as a skip
rather than as a success.

This matters for interpretation in three ways:

1. **The gap is real and located on Windows only.** The same five gates ran and passed on
   `ubuntu-24.04` in the same run (Linux steps 58, 60, 62, 64, 65). The two-host gate set is therefore
   **half-proven**: Linux complete, Windows incomplete.
2. **The technical demonstration is not carried by the missing gates.** Both new cases ran `... ok`
   inside the workspace test step on **both** hosts (Windows step 17 and Linux step 17), which is why
   the AC5-P property remains demonstrated. Section 8.3's measured values are untouched by this
   correction.
3. **No substitute is claimed.** The workflow's workspace all-targets step is an additional authorised
   gate, not a substitute for the individually specified gates; the four targeted commands of section
   8.4 were still not separately invoked. Nothing in this corrected section upgrades any skipped step
   to a pass, and nothing here discharges the outstanding verification conditions.

### What this correction did not change

- **The N102 failure is unchanged.** Step 57 `Windows N102 event-identity repeatability (Windows only,
  12 runs)` failed on **repetition 1** with `bounded event probe answer from the real child:
  Worker(WriteFailed)` at `crates/solo-cli/tests/media_worker_host_smoke.rs:3237`; step 56 (isolation
  canaries) passed. Section 9 stands.
- **The Linux outcomes are unchanged** — every Linux step succeeded except its 29 host-inapplicable
  (Windows-only) skips.
- **The oracle disposition is unchanged** — `avif-reference-oracle` = `156808623051`, `skipped`
  (push-conditioned, not required by M1-02).
- **The aggregate census figure was already correct** — 78 success / 67 skipped / 1 failure is
  confirmed from `ci-jobs-50810943976.json` and is retained. The defect was the **per-gate Windows
  column** (which reported `success` for six steps the machine record shows as `skipped`) and the
  phrase that treated all 67 skips as host-inapplicable. Both are corrected above; nothing else in
  the census is altered.

