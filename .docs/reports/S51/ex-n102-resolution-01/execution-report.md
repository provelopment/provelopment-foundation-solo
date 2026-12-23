# Execution report

## Run identity

| Field | Value |
|---|---|
| Actor / role | EX |
| Assignment / handoff | `N102-RESOLUTION-01-EX` **r1** (`.docs/assignments/N102-RESOLUTION-01-EX.md` r1; `HO-N102-RESOLUTION-01-EX` r1), executed **as written**, not re-planned |
| Stream / attempt | **S51** / attempt **1** |
| Class / mode | corrective engineering of the N102 probe/test path; local execution with report publication by local Git; free public GitHub-hosted CI only (G08 public / no deployment) |
| Model declaration | `MODEL RECOMENDED: deepseek-v4.1-flash` (verbatim). The actual serving provider and tag are not observable from inside the run and are **not claimed** (G09) |
| Base | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`, tree `6ba6d6b5447624e006340540ff59856074e23fe5` |
| Candidate | branch `solo-wo-n102-resolution-01-r01` at **`2e6443950d597468e919ecf8c7cc17a8c82e70cd`**, tree `0280c0683ce04c3c4f91fe2d35573eafe17332da`, single parent `cbfc2ffe…` |
| Target | **none** — no integration, no target advancement, no promotion; `main` untouched |
| Workspace / slot | alias `solo-ex-n102-resolution-01`; run scratch `.temp/solo-ex-n102-resolution-01/` (removed at exit); report slot `.docs/reports/S51/ex-n102-resolution-01/execution-report.md` (new, exclusive) |
| Environment | Windows host, unprivileged interactive account (no `SeCreateSymbolicLinkPrivilege`, Developer Mode off); `cargo 1.99.1 (5f94df478 2026-08-27)`; `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, host `x86_64-pc-windows-msvc`, LLVM 23.1.1 |

## 1. Entry validation

| Item | Observed |
|---|---|
| Repository | `origin` fetch and push = `https://github.com/provelopment/provelopment-foundation-solo.git` — matches the dispatch |
| Live `seaop/communication` tip | **`5e61352c6c25cda9aa2f5beba8b7ec1029ef90e1`**, local `HEAD` and remote equal at entry; equals the COMM pin — **no drift** |
| `main` | remote `7b36b2495cc4f4132caf25705f8d8be5d03d2611` — Owner-reserved, never fetched for write, never touched |
| Base objects | `cbfc2ffe…` present; its three pinned blobs re-resolved by `git rev-parse <base>:<path>`: `media_worker_host.rs` **`8ae0349…`**, `graphic_image_inspection.rs` **`8d03aa1…`**, `media_worker_host_smoke.rs` **`f1b4881…`** — all three match the assignment and the MCA finding exactly |
| Candidate ref | absent on the remote at entry (`git ls-remote` returned nothing) — created new from the base, no existing branch moved |
| Framework manifest | `0.9-pilot`; **32 declared / 32 live** `.seaop` paths; **0** SHA-256 mismatches against the declared values, **0** missing, **0** extra |
| Local ref observation (recorded, not acted on) | the primary project checkout's local branch `solo-wo-118-avif-v4-r01` is stale at `7062400` while `origin/solo-wo-118-avif-v4-r01` is `cbfc2ffe…`; it is an ancestor of the base, not a divergence. The order names the base by **SHA**, so the run binds to the SHA and does not use or move that ref |
| Four modified reports | `.docs/reports/S14/ep-m1-02-authorisation`, `.docs/reports/S14/rev-m1-02-review`, `.docs/reports/S51/ex-n102-etw-prereq-02`, `.docs/reports/S51/rev-n102-etw-prereq-01-confirm` appear modified **in a fresh clone too**; `git diff --ignore-cr-at-eol` is empty and the insertions equal the deletions (1058/1058), so the difference is **CRLF↔LF checkout normalisation only**. They were never staged, never written and never normalised by this run |

Nothing in the dispatch was stale or superseded; every mandatory instrument was reachable at the pinned tip.

## 2. The cause — confirmed, not refuted

The MCA finding is **confirmed**, on the exact baseline objects, without needing to force the race:

1. **The child never reads stdin in a probe.** `graphic_image_inspection.rs` reaches
   `if mode.is_n102_probe() { … write answer … return 0 }` (lines 763–774) **before** the
   `stdin.lock().read_to_end(...)` that every source-consuming mode uses (lines 776–787). The only
   probe parameter is carried on the argument vector; the fixed `N102_PROBE_SOURCE_V1` byte is never consumed.
2. **The parent wrote unconditionally.** In the Windows arm the writer thread was created for every
   mode — `std::thread::spawn(move || stdin.write_all(&payload).is_ok())` — with no reference to
   `mode_token`.
3. **`WriteFailed` is reachable only from that write.** The refusal order is `CleanupFailed` →
   `WallTimeout` → `ChildExited` → `WriteFailed` → `OutputOversize` → `LimitsUnverified`. The recorded
   observation was `Worker(WriteFailed)`, so `ChildExited` had already been satisfied: the child had
   **exited 0** before the refusal was chosen.
4. **Therefore** the only remaining failing predicate was `written == false`, i.e. the writer thread's
   `write_all` returned `Err`. A probe child that has answered and exited has closed the read end of
   its stdin pipe, so a write scheduled after that exit fails with a broken pipe. That is a
   **userspace scheduling race in the probe I/O contract** — not a handle-isolation, confinement, job,
   attribute-list, environment or host failure. The isolation assertions were never implicated.

**What would have refuted it** and did not appear: a probe answer with `exit != 0` (which would have
produced `ChildExited` instead of `WriteFailed`), a differing refusal token, or any path by which a
probe could consume the source byte.

**Honest negative-limb statement (RT-2).** The same 64-probe regression test was run **against the
unmodified base code** before the correction was applied: 8 consecutive invocations × 64 probes =
**512 real probes, 0 reproductions** on this host (`write_failed=0` in every run). The race is
timing-dependent and was not forced locally. The structural proof above is therefore given instead,
exactly as the order's RT-2 provides for. Note this does **not** contradict the upstream observation
(`rust-verify` run `50810943976`, Windows job `156808621155`, repetition 1), which occurred on a
loaded hosted runner.

## 3. The correction — minimum sufficient set

| Element | Exact change |
|---|---|
| One closed predicate | `n102_worker_mode_expects_stdin_v1(mode_token: Option<&str>) -> bool` — `false` **exactly** for a token that begins `probe-handle:`, `probe-environment:` or `probe-event:` (the closed constants plus a required colon), `true` for `None` and every other token. Private, no public API. |
| Windows arm | `expects_stdin == true` → unchanged writer thread, unchanged `write_all` result, unchanged `WriteFailed`. `expects_stdin == false` → the parent takes and **drops** its stdin write end without writing, no writer thread exists, and no `WriteFailed` is reachable on that branch. The existing `take_stdin()` `else` branch (`SpawnFailed`) is untouched. |
| Linux arm | Same predicate and same shape, so the two arms cannot drift. **Defensive only** (O-2): no Linux failure evidence for this defect exists or is claimed, because off Windows the probes refuse before answering. |
| `written` | `Some(handle) => handle.join().unwrap_or(false)`, `None => !expects_stdin`. A source-consuming mode whose stdin end were missing still yields `false` and therefore the **unchanged** `WriteFailed`. |
| Explicitly unchanged | the child's probe behaviour and its `is_n102_probe()` branch; the `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` two-entry list and the suspended-then-resumed spawn; the job limits and their readback; the minimal environment; the six canaries; the 12-run repeat; every isolation assertion; the parent-side positive control; the mandatory successful-write requirement for every source-consuming mode. No new mode, no new dependency, no manifest, lockfile, workflow or crate-root change. |

## 4. Regression evidence — RT-1 to RT-4

| Test | Where | Result |
|---|---|---|
| **RT-1** classifier exhaustiveness | `media_worker_host::n102_resolution_tests::rt1_probe_modes_never_expect_the_source_transfer` (new, in-file unit test) | **PASS** — `false` for `probe-handle:4242:4294967280`, `probe-environment:SOLO_N102_PARENT_CANARY`, `probe-event:4242:4294967280`; `true` for `None` and all seven closed mode tokens; a bare prefix without its colon is treated conservatively as source-consuming. Per **F-1**, the test asserts the seven mode tokens and the three probe prefixes and **nothing about format tokens** |
| **RT-2** defective path removed | `crates/solo-cli/tests/n102_resolution.rs::rt2_probe_burst_never_reports_a_write_failure` (new, Windows-gated, 64 bounded iterations through `run_n102_event_probe_v1`) | **PASS** — `probes=64 answered=64 write_failed=0 extra_event_signaled=false control_event_signaled=false`; every answer keeps the existing contract (`attempted`, `witness`, non-zero pid, and the production validation's own pid/exit/reap agreement). Negative limb reported honestly in §2 |
| **RT-3** source modes not weakened | `n102_resolution_tests::rt3_source_modes_keep_the_mandatory_transfer` plus the retained `if !written { return Err(WriteFailed) }` in both arms | **PASS for the predicate limb**; the `written` guard is retained textually on the source branch in both arms and the diff shows no change to it. **Documented limitation:** no closed mode can induce a deterministic failed source write without adding a mode, so no such control was invented; an existing decode path still passes (step 17, both hosts) |
| **RT-4** no canary weakening | blob equality of the canary file; six canaries executed | **PASS** — `crates/solo-cli/tests/media_worker_host_smoke.rs` is **byte-identical** to the base blob `f1b488181f424a0225e0981d2c83df8224a753d7`; the six canaries execute unchanged and pass on Windows (local and CI). Only **additions** exist in the correction: the predicate, the two guarded arms and the new unit tests |

## 5. Verification set — actual results

Every local result binds to the candidate tree `0280c06…`; every CI result binds to
`2e6443950d597468e919ecf8c7cc17a8c82e70cd`.

| Check | Result | Evidence |
|---|---|---|
| `cargo fmt --all -- --check` | **PASS** (exit 0 after one `cargo fmt --all` on the new test file) | local, candidate tree |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **PASS** | local, exit 0 |
| Targeted N102: `media_worker_host_smoke n102_` (six canaries) | **PASS** 6/6 — `n102_01 extra_event_signaled=false control_event_signaled=false local_witness=true parent_positive_control=true`, `n102_02 … canary_present=0 system_root_present=1`, `n102_03 injected_steps_reached=11`, `n102_04 unaffected=true`, `n102_05` three single-line branches, `n102_06 repeats=3 refusals=0` | local Windows host |
| `n102_01` repeated 12× locally with the gate's own assertions | **12/12 PASS**, exact evidence line each time, single-case pass count each time | local Windows host |
| Targeted RT tests | RT-1/RT-3 PASS (2 unit tests); RT-2 PASS (64/64 at the real confined spawn) | local Windows host |
| `cargo test --workspace --all-targets --locked --no-fail-fast` | **49 of 54 test binaries PASS**; 5 binaries with **7 failures**, every one of them a symlink/reparse-point fixture this unprivileged account cannot create: `source_read_native::windows_confinement_proofs::{a_reparse_point_root_is_refused, an_intermediate_reparse_point_is_refused_by_the_bootstrap_walk}`, `r03c2_08_leaf_intermediate_and_hard_links_are_refused`, `windows_matrix::{m1_09_nf09_windows_reparse_point_refusal, m1_09_nf12_windows_staging_confinement}`, `a_leaf_that_is_a_link_is_refused`, `n127::n127_03_…`. All seven report `os error 1314` — "A required privilege is not held by the client" — raised while **creating the fixture**, before any product path | local Windows host; see §7 |
| Architecture checker + self-test | **PASS** — `architecture=legal packages=4 targets=55 files=114 edges=222` | local; CI steps 59/61 (Windows) and 58/60 (Linux) success |
| `cargo build --workspace --release --locked` | **PASS** (4 m 39 s) | local; CI step 64 success on both hosts |
| `cargo-deny 0.20.2` with `deny.toml` | **Not run locally** — the binary is not installed and no tooling was installed for it. **Run and PASS in CI**: step 10, "Component security gate — cargo-deny 0.20.2 (Windows, verified archive)", success; the Ubuntu job's own security gate passed within a successful job | CI |
| **Unchanged `rust-verify` workflow by `workflow_dispatch` on the candidate** | **PASS — run `51321646620`, conclusion `success`, head SHA `2e64439…`** | see below |

**The unchanged gate, at the candidate revision:**

| Step | Job | Result |
|---|---|---|
| 17 — Test (workspace, all targets, locked) | `158546110100` verify (windows-2025) / `158546110862` verify (ubuntu-24.04) | **success** on both — the seven local fixture failures do not occur on a host with the privilege, confirming they are environmental |
| **56 — Windows N102 isolation canaries** | `158546110100` | **success** — log: `N102 gate: six required canaries executed and passed.`; `n102_01 extra_event_signaled=false control_event_signaled=false local_witness=true parent_positive_control=true child_pid=4528` |
| **57 — Windows N102 event-identity repeatability (12 runs)** | `158546110100` | **success** — log: `N102 repeat 1/12 passed` … `N102 repeat 12/12 passed`; `N102 event-identity repeatability: 12/12 consecutive native Windows runs passed.` |
| 10 — cargo-deny 0.20.2 | `158546110100` | success |
| 15 / 16 — format / strict lint | `158546110100` | success / success |
| 59 / 61 — architecture checker / self-test | `158546110100` | success / success |
| 64 — release build (locked) | `158546110100`, `158546110862` | success on both |
| avif-reference-oracle | `158546113070` | skipped — the job is conditional and was not engaged; **no AVIF gate is claimed from this run** |

No suppression, skip, reorder, `continue-on-error`, retry-until-pass, weakened assertion or
fixture-only pass was introduced anywhere, and no workflow, manifest or lockfile was touched.

## 6. Acceptance criteria

| Criterion | Result |
|---|---|
| **AC-1** cause confirmed or refuted on evidence | **PASS** — confirmed by the four-step structural chain (§2), with the honest statement that the race was not forced locally (512 probes) |
| **AC-2** the three probe modes cannot reach `WriteFailed` | **PASS** — on the probe branch no writer thread exists and the parent's write end is dropped; `written` is `true`; RT-2 exercises it 64× per run |
| **AC-3** source-consuming modes keep the mandatory write and refusal | **PASS** — predicate `true` for all seven and for `None`; the `WriteFailed` arm is unchanged in both platform arms; RT-3 |
| **AC-4** canary passes on Windows with isolation assertions unchanged and executing | **PASS** — `n102_01` passes at the candidate on the hosted Windows host and locally; assertions untouched (blob-equal file) |
| **AC-5** unchanged Windows N102 canaries and 12-run repeat pass at the candidate in free CI | **PASS** — run `51321646620`, job `158546110100`, steps 56 and 57, both success |
| **AC-6** RT-1 to RT-4 pass and their limbs are reported honestly | **PASS** — §4, including RT-2's non-reproduction statement and RT-3's documented limitation |
| **AC-7** full verification set run and reported with exact IDs | **PASS with one disclosed local not-run** — `cargo-deny` was not installed locally and is reported from CI, not from this host; everything else ran |
| **AC-8** diff confined to the write scope; no product, manifest, lockfile, workflow, dependency or crate-root change; no integration or promotion | **PASS** — exactly two paths (`M media_worker_host.rs`, `A n102_resolution.rs`), both inside the named scope. **AC-8 mapping (O-3):** read as *write-scope-confined*, with **no behaviour change on the production `mode_token = None` path** (the predicate returns `true`, so the writer thread and the refusal are exactly as before), and **no** manifest, lockfile, workflow, dependency or crate-root change |

## 7. Deviations, blockers and not-run checks

- **No blocker.** The correction is complete, pushed and green at the unchanged gate.
- **Seven local full-suite failures — environmental, not candidate.** All are symlink/reparse-point
  fixture creations rejected with `os error 1314` on an account without
  `SeCreateSymbolicLinkPrivilege` (verified: `whoami /priv` contains no `SeCreate` entry and the
  Developer-Mode flag is absent). None touches the media-worker path; the affected sources are
  byte-identical to the base. The same suite passes in CI step 17 on both hosts.
- **`cargo-deny` not run locally** — the binary is absent; installing toolchain-adjacent tooling was
  not done. CI step 10 supplies the result.
- **RT-2 negative limb not reproduced locally** — 512 probes, zero failures; structural proof given.
- **Linux arm is defensive only (O-2)** — no Linux failure evidence is claimed for this defect.
- **`is_n102_probe` doc-comment inaccuracy (O-4)** — pre-existing, outside the write scope, **not fixed** here.
- **Scratch hygiene disclosure (G05).** During the manifest check one command created 32 throwaway
  `seaop-blob-*` files in the system temp directory before the check was abandoned as unsuitable;
  they were removed at once and **zero** remained (`system_temp_seaop_blob_residue=0`). The primary
  project checkout's `.temp/` was empty at entry and is empty again (`primary_temp_entries=0`). No
  other system-temp path was written by this run.
- **Deliberately not run:** any ETW session, elevation, `logman`, capture, decode or diagnostic clock;
  any diagnostic attempt, `T0`, subject materialisation or reproduction experiment; any paid runner,
  paid service, deployment or release; any integration, target advancement or promotion.

## 8. Workspace, documentation parity and hygiene

- One separate per-run checkout for this EX at the `solo-ex-n102-resolution-01` alias; no worktree, no
  clone of another Actor's checkout, no alternate root; `main` never written.
- The candidate tree and the communication materialisation are **separate branches of this one
  checkout**: the code work was committed and pushed from `solo-wo-n102-resolution-01-r01`, and this
  report is published from the `seaop/communication` branch against its verified live parent, by a
  normal fast-forward push with no force, no deletion and no second destination.
- Exactly one path is staged for this publication (this report); the four CRLF-only modifications are
  excluded and preserved.
- Run scratch `.temp/solo-ex-n102-resolution-01/` is removed at exit; the report carries no private
  absolute root, host or user name, credential or secret.
- **No self-attestation:** this file states no commit, tree or blob identifier of its own, and no
  post-publication readback or cleanup. Those are in the Owner return.

## 9. Remaining work and next handoff

1. **EP** consumes this submission without self-accepting and commissions the independent REV
   **outcome** review at a distinct slot, against the candidate `2e64439…`, the unchanged gate and
   this evidence.
2. **`M1-02` integration** is restored only through its own separate authorisation after that
   independent verification; nothing here accepts, integrates, closes, promotes or releases
   anything, and **no resolution is declared**.
3. **S51 state**: per plan §4.26.3 no S51 field is assigned to EX; this report is the required
   update-in-substance, and **EP alone** replaces the shared record.
4. If the outcome review finds any defect, the next attempt increments against the same objective and
   the criterion is restated by EP; no retry-until-green is permitted.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`

