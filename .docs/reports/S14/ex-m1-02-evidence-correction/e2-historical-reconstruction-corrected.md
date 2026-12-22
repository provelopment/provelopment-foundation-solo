C-1 CORRECTED COPY — provenance and single-change statement
===========================================================

Preserved original (unchanged; remains the evidential record):
  path      : .docs/reports/S14/ex-m1-02-corrective/evidence/e2-historical-reconstruction.md
  blob      : cbf46a5e0b067755442fcc15dee23f93258e253d
  published : seaop/communication@d635cb33a2ca7fd76678b4c374960666babd1df7
  unchanged : re-verified byte-identical at entry tip seaop/communication@e1e3ccd82104bac92256368c74c7f2e4eb79aaca

This corrected copy is published beside the C-1 report in
.docs/reports/S14/ex-m1-02-evidence-correction/. It supersedes ONLY the presentation of the preserved
original; the original was not modified, overwritten, renamed or deleted.

The single correction applied
  In the original, the sentence "The reconstruction stops at the" was truncated at the boundary of the
  "What is unavailable (and is not invented)" section, and its continuation survived only as the
  orphaned fragment "records." at the very end of the file. The two preserved fragments are here
  reflowed into the single whole sentence "The reconstruction stops at the records." and the orphan is
  removed from the tail. No missing wording, command, timestamp, exit code or observation is invented:
  the join adds only the single inter-word space that reflow requires (the stored fragment carries no
  leading space), and no other content changes.

Recovery limitation (stated, not fabricated)
  The recovered sentence is terse. What the original author intended to say after "records." is not
  recoverable from the preserved material and is deliberately not supplied. The boundary it marks is
  already stated in full by the "What is unavailable (and is not invented)" list immediately above it,
  so no substantive content depends on the unrecovered elaboration.

Independent adjudication of the defect
  REV M1-02 corrective outcome-review decision attempt 2
  (seaop/communication@f2c1d6b96bc9a5f71876b8a8ea184ed6238bbe27,
  .docs/reports/S14/rev-m1-02-review-02/execution-report.md,
  blob 3a43563637e2b98e8d919cfcdd83dcc73ae9fa40), section 6.2, recorded this as a low-materiality
  residue of the same presentation class as O2, with E2 discharged as to substance. This copy changes
  presentation only; the document remains an explicitly labelled historical reconstruction, not a
  contemporaneous transcript.
===========================================================
# E2 — historical reconstruction of the final attempt-1 candidate, ref advance, push and dispatch

**This document is a reconstruction. It is not a contemporaneous transcript.**

The attempt-1 evidence file `evidence/commands-transcript.txt` (published at
`seaop/communication@585dfc4732c3d4d49151580b8e17ee2d4ee189ad:.docs/reports/S14/ex-m1-02/evidence/commands-transcript.txt`,
preserved unchanged) stops before the final candidate: it records neither the commit that produced
`129b9df017146f2df440db60f00698176a13ee17`, nor the branch-ref advance, nor the push, nor the dispatch
of run `50789902223`. Its RF-1 note also speaks of four `gh workflow run` invocations where five runs exist.

This reconstruction fills exactly that gap, from authoritative Git and GitHub records only. It invents
no command line, no timestamp and no exit code: where a contemporaneous fact is unavailable, that is
stated rather than supplied.

## What is established (authoritative, reproducible)

1. **The final attempt-1 commit object.** `git log -1 --format='%H%n%T%n%P%n%aI%n%cI%n%s' 129b9df0`:

   - commit `129b9df017146f2df440db60f00698176a13ee17`
   - tree `52cf6fe3d327bd855bcdf71229146915bd79ea3c`
   - **exactly one parent** `0b04b982a473869b7a1acd84a71ee4edfa6103fb` (itself parented on
     `9505f692c784d783b6c3dee39858bb182f4a14cc`, the head of failed run `50787370489`)
   - author and committer `Sean Moore <development@provelopment.com>`, both `2026-12-21T19:23:56+08:00`
     (**11:23:56Z**)
   - subject `EX: M1-02 candidate: publish the exact independently authored inventory text as evidence (S14)`
   - `git show --stat` = **1 file changed, 10 insertions(+)**, in
     `crates/solo-adapters/tests/publication_artefact_framing.rs`

   Raw capture: `evidence/e2-authoritative-git-records.txt`.

2. **The remote branch carried that commit.** The corrective push performed by this run was a normal
   fast-forward whose parent is `129b9df0`, and the remote readback taken at entry of this run showed
   `refs/heads/solo-wo-m1-02-r01` at `129b9df0` **before** the corrective commit existed. A
   `workflow_dispatch` run exists whose recorded head SHA is `129b9df0`, which can only be produced
   from a ref whose tip was `129b9df0` at dispatch time.

3. **The dispatch and its outcome.** `gh run view 50789902223 --json …` (exit 0):

   - `databaseId` `50789902223`, `event` `workflow_dispatch`, **`headSha` `129b9df0…`**
   - `createdAt` **2026-12-21T11:24:06Z**, `updatedAt` **2026-12-21T11:34:35Z**
   - `conclusion` **success**, `attempt` 1
   - `url` https://github.com/provelopment/provelopment-foundation-solo/actions/runs/50789902223

   Raw capture: `evidence/e2-run-50789902223.json`, `evidence/e2-jobs-50789902223.json`.
   The preserved attempt-1 record agrees:
   `{"attempt":1,"conclusion":"success","headSha":"129b9df017146f2df440db60f00698176a13ee17","status":"completed","url":"…/runs/50789902223"}`
   (published at the attempt-1 slot, preserved unchanged).

4. **Ordering.** The commit object's committer time is 11:23:56Z; the run was created at 11:24:06Z.
   The push therefore completed inside a **ten-second window** after the commit object was written and
   before the dispatch was accepted.

## What is unavailable (and is not invented)

The following contemporaneous facts were **not** captured by attempt 1 and cannot be recovered from
authoritative records. They are deliberately left unstated:

- the exact `git commit` / `git commit-tree` invocation, its stdout and its exit code;
- the exact command that advanced `refs/heads/solo-wo-m1-02-r01` (for example `git update-ref` or the
  `git push` refspec itself), its stdout and its exit code;
- the exact `git push` invocation, its stdout and its exit code;
- the exact `gh workflow run …` invocation for run `50789902223`, its stdout and exit code;
- wall-clock timestamps for the push and for the dispatch beyond the two bounds above.

Any command line presented for those steps would be a fabrication. The reconstruction stops at the records.

## Corrected five-run narrative (authoritative)

Each row is a `workflow_dispatch` run of the unchanged `rust-verify` workflow on branch
`solo-wo-m1-02-r01`, read from GitHub:

| Run | Head | Created (UTC) | Completed (UTC) | Outcome | Cause |
|---|---|---|---|---|---|
| `50785250335` | `8c2eea3f1e541d8bfd5603db8862797fb0cb696a` | 2026-12-21T10:57:04Z | 2026-12-21T10:58:24Z | **failure** (both hosts) | strict lint: `chunks_exact` constant chunk size ×2, assertion on a constant |
| `50785827594` | `e84b41d885e3f8b29020701ac1f31ecdfdd573b4` | 2026-12-21T11:00:37Z | 2026-12-21T11:05:55Z | **failure** (both hosts) | test: `assets-refused: Package("port-refused-v3")` — the graphic-bearing fixture needs the confined inspector executable a `solo-adapters` test target cannot supply |
| `50787370489` | `9505f692c784d783b6c3dee39858bb182f4a14cc` | 2026-12-21T11:09:33Z | 2026-12-21T11:11:04Z | **failure** (both hosts) | strict lint: empty line after doc comment |
| `50787908441` | `0b04b982a473869b7a1acd84a71ee4edfa6103fb` | 2026-12-21T11:12:36Z | 2026-12-21T11:22:07Z | **success** (both hosts) | first fully green run, at a **superseded** candidate |
| `50789902223` | `129b9df017146f2df440db60f00698176a13ee17` | 2026-12-21T11:24:06Z | 2026-12-21T11:34:35Z | **success** (both hosts) | the reviewed candidate |

Three failures, two successes. No superseded result is presented as current, and no run is reported
as a pass that did not pass.

Raw capture: `evidence/e2-five-run-narrative.txt`.

## Runs visible in the same query that are not part of the attempt-1 narrative

`50795262688` (event `schedule`, head `main@7b36b2495cc4f4132caf25705f8d8be5d03d2611`, **failure**,
created 2026-12-21T11:56:41Z) is the divergent-`main` lockfile advisory failure already recorded in
plan §4.7; it verifies nothing about any M1-02 candidate. `50810943976` (`workflow_dispatch`, head
`1f33e5fc330a5cb8818425b3394a88c3036fbae3`) is this corrective attempt's own run and is reported
separately.
