# C-1 evidence-diff summary — the three authorised corrections and their sources

**Assignment.** `M1-02-EVIDENCE-CORRECTION-EX` r1 (documentation-only, evidence-only), discharging
condition **C-1** of the independent REV corrective outcome-review decision attempt 2. Stream **S14**.

**Scope of this summary.** Exactly which evidence was corrected, from which preserved original, on
which authority, and what exactly changed. Nothing outside the three corrections was edited.

**Preserved originals (unchanged, and byte-identical at entry).** The whole
`.docs/reports/S14/ex-m1-02-corrective/` tree — 1 execution report + 23 evidence companions — was
enumerated at the submission `seaop/communication@d635cb33a2ca7fd76678b4c374960666babd1df7` and again
at the entry tip `seaop/communication@e1e3ccd82104bac92256368c74c7f2e4eb79aaca`: **24/24 paths and blob
ids identical, 0 differences.** Full ledger: `original-evidence-identities.txt`.

| Preserved original | Blob |
|---|---|
| `.docs/reports/S14/ex-m1-02-corrective/execution-report.md` (section 8.2 corrected) | `8b78e4c8c360fc89a171436389f3ac0a364ad76c` |
| `.docs/reports/S14/ex-m1-02-corrective/evidence/commands-transcript.txt` (entry 21 reflowed) | `c3392ea1b75e0c085db4c18a55eab1c56dd4e6e1` |
| `.docs/reports/S14/ex-m1-02-corrective/evidence/e2-historical-reconstruction.md` (orphan reflowed) | `cbf46a5e0b067755442fcc15dee23f93258e253d` |

**Independent authority for the three defects.** REV decision attempt 2
(`seaop/communication@f2c1d6b96bc9a5f71876b8a8ea184ed6238bbe27`,
`.docs/reports/S14/rev-m1-02-review-02/execution-report.md`, blob
`3a43563637e2b98e8d919cfcdd83dcc73ae9fa40`): finding **O1** (section 8.2 Windows column overstatement),
finding **O2 / §6.3(ii)** (transcript entry-21 split), and the **§6.2** record of the E2 orphaned
fragment. Condition **C-1** required exactly these three corrections.

---

## Correction A — section 8.2 Windows verification census

- **Published superseding copy:** `section-8.2-windows-verification-census-corrected.md`
- **Original:** `.docs/reports/S14/ex-m1-02-corrective/execution-report.md` §8.2 (lines 313–354), blob `8b78e4c8…`
- **Authoritative source:** `evidence/ci-jobs-50810943976.json` (blob `7eea93c6718325f659683de21befcd986c3aa54b`; 73 steps in each verify job) and `evidence/ci-50810943976-step-outcomes.txt` (blob `289eeeeaa368f82f06756a5bf02d324be128a44d`)
- **Run:** `50810943976` — Linux job `156808620667` **success**; Windows job `156808621155` **failure**; oracle job `156808623051` **skipped** (push-conditioned).

**Exact row changes (Windows column only):**

| Gate (Windows column) | Original claimed | Corrected to | Machine step |
|---|---|---|---|
| Architecture checker on the real checkout | `success` | `skipped` — mandatory gate prevented by the earlier step-57 failure | 59 |
| Architecture refusal self-test | `success` | `skipped` — mandatory gate prevented by the earlier step-57 failure | 61 |
| Test-failure tripwire | `success` | `skipped` — mandatory gate prevented by the earlier step-57 failure | 63 |
| Release build (workspace, locked) | `success` | `skipped` — mandatory gate prevented by the earlier step-57 failure | 64 |
| Release CLI smoke | `success` | `skipped` — mandatory gate prevented by the earlier step-57 failure | 66 |
| Job summary (previously merged with cleanup) | `success` | `skipped` — reporting step prevented by the earlier step-57 failure | 70 |
| Snapshot-test filesystem cleanup (split out) | `success` (merged row) | `skipped` — host-inapplicable (Ubuntu-only step) | 71 |

**Classification change (the substantive point).** The original sentence said 67 steps were skipped
"as host-inapplicable". That was wrong for the Windows job: of its **38** skips, **24** are
host-inapplicable and **14** are steps 58–71 that were **prevented by the step-57 failure** — 5
mandatory verification gates, 1 reporting step, and 8 that would have been host-inapplicable anyway.
The corrected text separates the categories with the exact step numbers.

**Statement added.** "The mandatory Windows verification set was incomplete at the corrective
candidate", with the explicit rule that no skipped gate is a pass.

**Deliberately NOT changed:**
- the aggregate census **78 success / 67 skipped / 1 failure** — re-derived from the machine record and already correct;
- the **N102 failure** (step 57, repetition 1, `Worker(WriteFailed)` at `media_worker_host_smoke.rs:3237`);
- the **Linux outcomes** (44 success, 29 host-inapplicable skips, 0 failures);
- the **oracle disposition** (`skipped`, push-conditioned);
- every measured value in §8.3 and the command disposition in §8.4.

---

## Correction B — transcript entry 21 presentation split

- **Published corrected copy:** `commands-transcript-corrected.txt`
- **Original:** `.docs/reports/S14/ex-m1-02-corrective/evidence/commands-transcript.txt`, blob `c3392ea1b75e0c085db4c18a55eab1c56dd4e6e1`
- **Raw diff:** `corrections-unified-diff.txt`

**Before (two fragments):**

```
21. Run-owned artefacts created by the probe (`libl2.rmeta`, `libl3.rmeta` in the repository root) were
...
45. ... fast-forward push; remote SHA and path readback recorded in the Owner return.

    removed; `git status --porcelain` then matched the entry state exactly.
```

**After (one whole entry 21; the tail is gone):**

```
21. Run-owned artefacts created by the probe (`libl2.rmeta`, `libl3.rmeta` in the repository root) were removed; `git status --porcelain` then matched the entry state exactly.
```

**What changed:** the continuation sentence was **moved** from the tail onto the truncated entry and
the orphan tail lines were removed. **Nothing else changed** — every other entry, command, argument,
timestamp, exit code and observation is identical, and entry identities 1–45 are preserved (verified
by unified diff: one modified line, two removed lines, no other hunk).

**Recorded (as required):** this was a **presentation split**, not a lost command — the independent
REV adjudication O2 / §6.3(ii) confirmed the continuation was always present in the same document.

---

## Correction C — E2 orphaned fragment

- **Published corrected copy:** `e2-historical-reconstruction-corrected.md`
- **Original:** `.docs/reports/S14/ex-m1-02-corrective/evidence/e2-historical-reconstruction.md`, blob `cbf46a5e0b067755442fcc15dee23f93258e253d`
- **Raw diff:** `corrections-unified-diff.txt`

**Before (two fragments):**

```
Any command line presented for those steps would be a fabrication. The reconstruction stops at the
...
records.
```

**After (one whole sentence; the orphan is gone):**

```
Any command line presented for those steps would be a fabrication. The reconstruction stops at the records.
```

**What changed:** the orphaned fragment `records.` was joined to the truncated sentence "The
reconstruction stops at the", and the orphan tail was removed. The join adds only the single
inter-word space reflow requires; the stored fragment carries no leading space. **No wording,
command, timestamp, exit code or historical observation was invented.** The recovered sentence is
terse and its intended extension is not recoverable — that limitation is recorded in the corrected
copy rather than filled in.

**Deliberately NOT changed:** the document stays an explicitly labelled historical reconstruction
(not a contemporaneous transcript); the "What is established" / "What is unavailable (and is not
invented)" separation stands; and the complete five-run narrative is untouched —
`50785250335` failure, `50785827594` failure, `50787370489` failure, `50787908441` success at the
**superseded** candidate, `50789902223` success at the **reviewed** candidate (three failures, two
successes), with every head SHA, timestamp, outcome and cause preserved verbatim.

---

## Verification performed by this correction run

- All three originals were read from **pinned Git objects** at
  `seaop/communication@d635cb33a2ca7fd76678b4c374960666babd1df7`; no working-tree copy was used.
- The original evidence directory was re-enumerated at the entry tip and confirmed **byte-identical
  (24/24 blobs)**; it was not written to at any point in this run.
- The two reflowed bodies were produced by exact-string replacement against the pinned blobs, with a
  pre-check that each target string occurs **exactly once** and that the orphan is **the file tail**;
  the corrected bodies were then diffed against the originals and the only hunks are those shown
  above.
- The census was re-derived independently from the machine record (73 steps per verify job → 78/67/1)
  and the per-step Windows outcomes were read directly, not inferred.

## What this run did **not** do

No build, test, lint, advisory scan, CI dispatch, N102 reproduction, diagnostic execution, toolchain
installation, product/test/workflow/contract change, plan/state/assignment/handoff write, branch move,
integration, deployment, release or G11 retirement. No original evidence was overwritten.

## Published files in this directory

| File | Role |
|---|---|
| `execution-report.md` | mandatory EX run report (EC-1…EC-7 status, preservation, attempt accounting, route) |
| `section-8.2-windows-verification-census-corrected.md` | Correction A superseding copy |
| `commands-transcript-corrected.txt` | Correction B corrected copy |
| `e2-historical-reconstruction-corrected.md` | Correction C corrected copy |
| `evidence-diff-summary.md` | this summary |
| `corrections-unified-diff.txt` | unified diffs for Corrections B and C |
| `original-evidence-identities.txt` | the 24 preserved-original blob identities |

