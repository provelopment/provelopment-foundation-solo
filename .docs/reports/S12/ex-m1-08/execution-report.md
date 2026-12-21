# Execution report — M1-08-EX, N102 Windows isolation-canary investigation

## Run identity

| Field | Value |
|---|---|
| Role / class | EX / Spike (no implementation authority) |
| Assignment | `.docs/assignments/M1-08-EX.md` r4 **AUTHORISED**, attempt 1 |
| Stream / state at entry | S12, `record_revision: 3`, `authorised`, actor EX, workspace `solo-ex-m1-08`, attempt 1 |
| Mode | local-only |
| Dispatch communication pin | `seaop/communication@2cfb20a3ac8027a7483b82a2ddc9bc51db17feb8` — verified equal to the live tip at entry |
| Code base / verification revision | `solo-wo-118-avif-v4-r01@cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (tree `6ba6d6b5447624e006340540ff59856074e23fe5`; single parent `eb6b8b6aa9896c18bb31efcbf5e54005980c4897`) |
| Candidate branch | `solo-wo-m1-08-r01` — allocated, **not created** (no code delta) |
| Workspace | alias `solo-ex-m1-08`; private root reported only in the Owner return; fresh clone outside the permanent project root |
| Authorised model route | Ollama Cloud `deepseek-v4.1-flash:1214-cloud` (dispatch: `deepseek-v4.1-flash`) — **not observable from inside this session**; recorded as D-3, not claimed |
| Execution host (this Actor) | Windows 11 Pro `10.0.26300` build `26300`, x64; `cargo`/`rustc` `1.99.1` (`x86_64-pc-windows-msvc`); `rust-toolchain.toml` channel `1.99.1` (match) |
| Verification environment used | GitHub-hosted `windows-2025` runner, four fresh images, through the unchanged `rust-verify` workflow |

## Outcome and work performed

**Observed by this run**

* Entry validation passed: communication pin equals the live tip; S12 record_revision 3 is
  `authorised` for actor EX; the SEAOP manifest (`0.9-pilot`, 32 entries) matches the on-disk bytes
  **32/32** with an exact inventory; the base SHA, tree and single parent match the dispatch; the
  candidate branch is absent locally and remotely; the report slot did not exist and was created
  only by this EX under the allocated path.
* **Native canary route: blocked.** This host has the pinned toolchain but no linker: no
  `link.exe`, no Visual Studio/Build Tools, no Windows SDK, and `rust-lld` alone cannot link without
  the MSVC CRT and SDK import libraries. `cargo test -p solo-cli --test
  media_worker_host_smoke --locked --no-run` therefore failed with `error: linker link.exe not
  found` (raw log committed as `evidence/native-build-linker-failure.log.txt`). Installing an SDK is a
  host-provisioning change requiring Owner authority and was not attempted.
* **Authorised R1 route validated and used.** The unchanged `rust-verify` workflow was dispatched by
  `workflow_dispatch` on the exact ref after recording: `contents: read`, no secrets, no
  write-capable/deployment/release step, matrix `ubuntu-24.04` + `windows-2025`, oracle job
  push-only (skipped), free public runners. One dispatch is exactly one documented matrix
  repetition (6 canaries + 12 `n102_01` repeats = 18 canary executions).
* **Repeat matrix executed at the exact revision: 4 of 4 permitted repetitions, 72 canary
  executions, 0 failures, 13.47 s of canary wall-clock.** Runs `50742898482`, `50744340290`,
  `50745230143`, `50746222068`; every run `success`, steps 56 and 57 `success` in all four.
* **Cause: not established.** The failure did not reproduce within the R4 budget. The limits, the
  budget arithmetic and the stop-rule evidence are recorded under AC3/AC4 and in
  `evidence/matrix-summary.md`.

**Not run, and why**

* Native canary execution — no linker/SDK on this host (D-2).
* Any workflow, trigger, gate, manifest, lockfile or product edit; baseline push; pull request for
  CI; paid processing — all forbidden by this order.
* No instrumentation was added, so no candidate-branch standard gates were owed (AC5).

## Changed paths and exact revisions

This submission's publication commit on `seaop/communication` — SHA reported in the Owner return,
not predicted here. Contents:

* `.docs/reports/S12/ex-m1-08/execution-report.md` — this report
* `.docs/reports/S12/ex-m1-08/evidence/environment.md`
* `.docs/reports/S12/ex-m1-08/evidence/commands.md` — verbatim command transcript
* `.docs/reports/S12/ex-m1-08/evidence/matrix-summary.md`
* `.docs/reports/S12/ex-m1-08/evidence/run-50742898482-windows-n102-raw.log.txt`
* `.docs/reports/S12/ex-m1-08/evidence/run-50744340290-windows-n102-raw.log.txt`
* `.docs/reports/S12/ex-m1-08/evidence/run-50745230143-windows-n102-raw.log.txt`
* `.docs/reports/S12/ex-m1-08/evidence/run-50746222068-windows-n102-raw.log.txt`
* `.docs/reports/S12/ex-m1-08/evidence/native-build-linker-failure.log.txt`
* `.docs/state/streams/S12.yaml` — `record_revision: 4`, `submitted-for-review`

No product source, test, fixture, dependency pin, manifest, lockfile, gate, workflow or
configuration file was changed. The candidate branch was not created; the base remains the
verification revision.

## Acceptance criteria and verification evidence

**AC1 — six canaries executed at the exact revision with counts and identities: MET.**
Step 56 ran `n102_01` … `n102_06` in each of four independent repetitions at `cbfc2ffe…`. Each run
recorded `test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 76 filtered out` and
`N102 gate: six required canaries executed and passed.` Each canary emitted its own evidence line
carrying its identities; for repetition 4, verbatim (ANSI stripped):

```
n102_01 extra_event_signaled=false control_event_signaled=false local_witness=true parent_positive_control=true child_pid=6644
n102_02 parent_canary_excluded=true system_root_present=true line=SOLO-N102-ENV-PARENT-V1 canary_present=0 system_root_present=1 pid=1840 status=0
n102_03 injected_steps_reached=11 cleanup_observed=[(1,false) … (9,true),(10,true),(11,true)]
n102_04 concurrent_probe_pid=7608 unaffected=true
n102_05 branch=refused=token single_line=true
n102_06 repeats=3 refusals=0 distinct_lines=3
```

Process identities differ in every repetition (`child_pid` 932 / 4304 / 3896 / 6644; `pid`
1596 / 4084 / 2736 / 1840; probe `4904 / 3548 / 1384 / 7608`), and within repetition 4 the twelve
repeats ran under twelve distinct child processes with identical identity facts — the asserted
property held under process-identity variation, which is what the canary exists to establish.

**AC2 — documented repeat matrix within the R4 budget, with actual failures/successes and
timings: MET.** 4 repetitions × (6 + 12) = **72 executions**, 0 failures; step 56 spans
0.80 / 0.67 / 0.46 / 0.70 s and step 57 spans 3.34 / 2.87 / 2.02 / 2.61 s; total canary wall-clock
**13.47 s** against the 60-minute cap. Repetitions were dispatched sequentially, each finishing
before the next was issued; this Actor's host was idle throughout, so no concurrent build/test load
was created. Per-run windows and counts: `evidence/matrix-summary.md` §1; raw logs per run.

**AC3 — cause or documented limits, with budget and stop-rule evidence: MET AS DOCUMENTED LIMITS;
NO CAUSE ESTABLISHED.** The intermittent failure did not reproduce: 0 failing repetitions out of 4
and 0 failing executions out of 72. With zero failures in four repetitions the 95 % upper
confidence bound on a per-repetition failure probability is ≈ 53 %, so the matrix cannot
distinguish a rare, environment-dependent fault from one already resolved, and **no deterministic
explanation is claimed**. Stop rule: budget exhausted (R4 item 2); the reproduction rule (item 1)
was never satisfied; no host/environment block affected the dispatched route.

Historical episodes are *supplied* context only, not reproduced here: the accepted project history
at the base revision records R60 (a `n102_04` Windows failure on attempt 1 with a passing rerun,
"raw logs not inspected") and R84 (a Windows N102 isolation-canary step failure on attempt 1 with
attempt 2 green, "cause not established"). Two recent nightly failures were examined and are
**not** N102: both failed at the component security gate (`RUSTSEC-2026-0659` plus `error[yanked]`
for `serde`/`serde_core`), and because steps 56/57 run after that gate they were `skipped`,
yielding no N102 data. Ordering matters for this order: an unrelated red gate masks the canaries
entirely.

**AC4 — if unresolved, REV/MCA disposition with evidence and resume gate, mandatory gate
unchanged: MET AS ROUTING.** This submission routes to independent REV outcome review. The
mandatory isolation gate is unchanged: no step was edited, skipped, weakened or reordered, and
steps 56/57 both executed and passed in every repetition. Because the cause remains unresolved,
REV — and MCA if REV requires it — must record an evidenced disposition and an explicit resume gate
before any remediation is attempted.

**AC5 — instrumentation restricted to the pre-agreed test-only scope, with standard gates at that
candidate revision: NOT APPLICABLE.** No instrumentation was added: no new test file, no edit to
`media_worker_host_smoke.rs`, no candidate branch. The base is the verification revision, so no
candidate-revision gate set was owed.

## Deviations, blockers and not-run checks

* **D-1 — workspace root (disclosed, not silent).** The dispatch's `LOCAL:` value was the
  unsubstituted placeholder `<Owner-supplied isolated workspace root for alias solo-ex-m1-08>`,
  and no alias checkout existed. The alias workspace was materialised at the canonical sibling path
  used by every other actor alias in this project, outside the permanent project root, then
  validated for identity, branch, status, exclusivity and report slot. No finding depends on the
  root's name; logs are portable if the Owner specifies a different root.
* **D-2 — native route blocked (environment, not a deviation of scope).** This host has no linker
  and no Windows SDK, so no Rust target links; the N102 canaries cannot be executed natively here.
  Not remediable without an Owner-authorised host-provisioning change, which was not attempted.
* **D-3 — model route not verifiable.** Neither the catalogue tag nor credits/account state of
  `deepseek-v4.1-flash:1214-cloud` is observable from inside this session, and no client field
  attests it. This Actor performed **no provider switch**; the allocated route can be neither
  confirmed nor denied here. Flagged for REV: the evidence in this report is produced by GitHub-
  hosted runners and by host inspection and is therefore independent of the model route, but the
  authorisation gap must be dispositioned rather than assumed satisfied.
* **D-4 — one clone, two trees.** The diagnostic revision (product) and the publication revision
  (`seaop/communication`) are held as distinct checkouts inside a single clone: the product
  revision was checked out for the native build attempt, and `seaop/communication` only for
  report/state publication, as the assignment directs ("return to `seaop/communication` for report
  publication only"). No product file was modified in either tree.
* **Advisory queries.** One advisory GitHub code-search query was issued (`n102`, scoped to this
  repository) and returned 0 results; after affected-range triage, applicable: **0**. It was not
  relied on for any finding and contributed nothing to the AC evidence.
* **Not-run checks, stated plainly.** Native canaries (D-2); any candidate-revision gate set (no
  candidate exists); a canary-only dispatch that bypasses earlier gates (impossible without a
  workflow edit, which this order forbids).

## Workspace, documentation parity and hygiene

* Scratch: one per-run directory under `.temp/` held the build logs, the redirected
  `TEMP`/`TMP` for child processes and one helper script. It was removed at exit and verified
  absent; no run-owned residue remains in system temp, since child processes were redirected into
  the run directory (G05).
* Durable evidence was promoted out of scratch into the allocated report slot before cleanup; the
  raw logs committed here are the evidence, not summaries of it.
* The permanent project checkout was used for **read-only identity queries only** (refs, log,
  object lookups, `ls-tree`, `grep` over objects). Nothing was written, fetched or checked out
  there, and its pre-existing state — behind origin by 19 commits with five uncommitted deletions
  belonging to another actor's work — was left exactly as found.
* No destructive Git operation, no force push, no `git clean`, no blanket deletion, and no
  modification of another Actor's workspace or product files.
* Documentation parity: the report and its evidence live only in the publication tree; the product
  tree contains no report material. Final local state is a clean worktree at the publication commit
  on `seaop/communication`, with remote parity confirmed by readback after the push (commit SHA and
  file paths verified through the remote, not assumed from the local push result).

## Remaining work and next handoff

* **Next Actor: independent REV outcome review** of AC1–AC5 at this publication. REV decides
  acceptance, rework or escalation; EX does not self-accept and has not closed anything.
* **Unresolved cause (AC4)** requires an evidenced REV/MCA disposition and an explicit resume gate.
  Any production correction needs a separately authorised remediation order.
* **Not altered:** the open NF-05 GAP, F1–F6 currency/dependency obligations, D-PIN-01 (S50), the
  M1-01 and M1-09 acceptance/closure evidence, and the Owner-reserved D-Target and release
  decisions. None was reopened, closed or re-decided here.
* **For higher-actor consideration (a proposal, not a decision):** the matrix could not reproduce
  the fault inside the permitted budget, and the canaries sit downstream of two gates that have
  failed independently of N102 within the last two days. A future repetition order would be more
  informative if it (a) ran on a host able to build the workspace, and (b) could reach the canary
  steps without being masked by an unrelated gate — both of which need authorisation outside this
  order.



