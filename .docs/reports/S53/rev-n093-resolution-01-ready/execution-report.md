# Execution report — `N093-RESOLUTION-01-REV-READY` r1: independent readiness review of `N093-RESOLUTION-01-EX` r1

## Run identity

**Role:** REV · **Assignment:** `.docs/assignments/N093-RESOLUTION-01-REV-READY.md` **r1** (receiving review assignment) · **Subject order under review:** `.docs/assignments/N093-RESOLUTION-01-EX.md` **r1** with `.docs/handoffs/HO-N093-RESOLUTION-01-EX.md` **r1** · **Stream / class:** `S53` / Standard independent **readiness** review (not an outcome review, not implementation) · **Readiness attempt:** 1 of 3 · **Plan:** `.docs/execution-plan.md` **r44** · **Workspace alias:** `solo-rev-n093-resolution-01-ready` · **Mode:** `local-only`, product-read-only; local-Git report publication only. **Model:** `MODEL RECOMENDED: deepseek-v4.1-flash` (verbatim). The actual serving model, provider, tag and entitlement are **not observable from inside this run and are not claimed**; no provider switch was performed or observed; zero paid processing, zero additional expenditure.

**Session independence.** This review ran in a session distinct from the preparing EP session named in the assignment. Every source line, blob, object and invariant below was read directly from the local Git object store and from the pinned blobs' own bytes; nothing was accepted from the subject order's own statements.

**Reviewed technical references.** Base `2e6443950d597468e919ecf8c7cc17a8c82e70cd` (tree `0280c0683ce04c3c4f91fe2d35573eafe17332da`, single parent `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`); failing comparator `solo-wo-m1-02-r03@14c7670c3b1206454e0c342d86000dd5be6b1303` (tree `2ab7c2003e3f8b6aedb4620d818823af0fac9608`, single parent `2e644395…`); allocated candidate branch `solo-wo-n093-resolution-01-r01` — verified **absent** locally and remotely, consistent with "not yet created". All six pinned blob identifiers were re-derived and match the order exactly. Full check transcript: `evidence/independent-readiness-checks.txt`.

## Outcome and work performed

**Readiness disposition: `ACCEPT WITH CONDITIONS`.**

`N093-RESOLUTION-01-EX` r1 is substantively ready for one bounded EX execution. It is grounded on the real baseline and comparator objects, every cited source site verifies against the pinned blobs, it correctly requires the cause to be **established rather than assumed**, it forbids flake classification and speculative fixes, it preserves every process-identity, termination, observation and confinement invariant, and it does **not** weaken, suppress, filter, reorder, `continue-on-error` or retry-until-green any N093 test, any N102 canary or repeat, the smoke suite, `n102_resolution.rs` or `rust-verify.yml`.

Two documentary defects remain in the live instrument, both mechanical and EP-owned, and both must be corrected **before** EX execution authority issues. They are attached to `RD-6` and `RD-1` below. Neither changes the engineering objective, the write boundary, the invariants, the budget, the stop conditions or any verification gate; neither is an editorial preference; and neither requires a further review cycle once EP discharges it in the post-readiness authorisation recorded on `S53`.

**What this run did.** It validated the live repository, the pinned communication reference, framework integrity (32/32 byte-exact on both raw Git bytes and physical disk bytes), the normal index and the workspace inventory; adjudicated `RD-1` to `RD-7` against the pinned objects and the consumed `M1-02-REV-REVIEW-03` r1 evidence; verified every cited source line, constant, test identity, workflow step identity and state record directly; assessed `§4.9` condition 5 including the byte-stability of all seven AC4 clauses; and assessed engineering scope, budget and cross-stream independence. It performed **no** build, test, lint, scan, reproduction, CI dispatch, ETW act, source edit, plan/state/assignment/handoff edit, integration, closure or retirement.

## Readiness adjudication `RD-1` to `RD-7`

| ID | Question | Result |
|---|---|---|
| `RD-1` | Source-grounded starting point and non-assumption integrity | **PASS** on all objects, sites and anti-assumption rules; **one accuracy defect** carried to `C-2` |
| `RD-2` | Narrow source and regression-test boundary sufficiency | **PASS** |
| `RD-3` | Process identity, termination and observation invariants `I-1`–`I-6` | **PASS** on `I-1`–`I-4` and `I-6`; `I-5` carries the identifier defect to `C-1` |
| `RD-4` | Finite budget, stop conditions and `§4.9` condition 4 | **PASS** |
| `RD-5` | **BLOCKING** no-weakening and `§4.9` condition 5 | **PASS** |
| `RD-6` | Regression evidence quality `RT-N093-1`–`RT-N093-4` | **CONDITION** — `RT-N093-4` unsatisfiable as written (`C-1`) |
| `RD-7` | Verification feasibility, downstream gates and shared-state alignment | **PASS** |

### `RD-1` — Source-grounded starting point and non-assumption integrity

Verified directly: baseline SHA, tree and single parent; comparator SHA, tree and single parent; the failing run `51352335822` attempt 1 / Ubuntu job `158650931243` / step 17; the passing comparator `51339706538` attempt 1 with jobs `158607537017` and `158607537398`; and the four `HostDescendantUnverified` source regions.

- `media_worker_host.rs:468` — the `HostDescendantUnverified` variant declaration. **Exact.**
- `media_worker_host.rs:485` — the token mapping to `"HOST_DESCENDANT_UNVERIFIED"`. **Exact.**
- `media_worker_host.rs:1914–1919` — the `validate_group_attempt_v1` refusal guard (`!descendant_nonrunning || descendant_start_before == 0 || descendant_start_after != descendant_start_before`), returning at `1918`. **Exact.**
- `media_worker_host.rs:3731–3734` — the pre-signal `observe_process_state_v1` start-time read with `_ => return Err(HostDescendantUnverified)`. **Exact.**
- `media_worker_host.rs:3756–3782` — the post-reap bounded poll loop, including `Err(_) => break` at `3776` and the `deadline_at` check at `3778`. **Exact.**
- `media_worker_host_native.rs:453–514` — `observe_process_state_v1` and `parse_proc_stat_v1`. **Exact.**

The failing test identity is exact: `fn n093_01_the_real_parent_terminates_its_owned_group_and_observes_the_descendant()` declared at `media_worker_host_smoke.rs:1694` under `#[cfg(target_os = "linux")]`, asserting at `1700`; the verbatim CI failure (`left: Some(3)`, `right: Some(0)`, empty stdout, `MEDIA_HOST_PROBE_REFUSED: HOST_DESCENDANT_UNVERIFIED`, `85 passed; 1 failed; … finished in 23.92s`) matches the retained evidence byte-for-byte. The `probe_group_after_readiness` extent is `3700–3802`, exactly as cited, and `validate_group_attempt_v1` is declared at `1886`.

**Non-assumption integrity is sound, and is the strongest feature of the order.** §2.3 states that the candidate mechanisms are "**candidate hypotheses to test against the code and Linux kernel/procfs semantics, NOT an assumed root cause and NOT a prescribed fix**", and requires EX to establish the mechanism, demonstrate it deterministically, and implement the **minimum justified correction**; it expressly forbids assuming a root cause, classifying the failure as a flake or dismissing it on non-reproduction, and shipping an unsupported change. The order therefore permits EX to investigate and correct within **one** bounded order, and adds no diagnostic-only or discretionary governance cycle.

**Defect (carried to `C-2`).** §1 states the Windows job succeeded "excluding the four `#[cfg(target_os = "linux")]` `n093_0*` cases". Verified census: `n093_01`, `n093_02` and `n093_03` are `#[cfg(target_os = "linux")]`; `n093_04` is `#[cfg(not(target_os = "linux"))]` (Windows only); `n093_06` is ungated. Three N093 cases are Linux-gated, not four, and the N093 contribution to the Ubuntu/Windows case-count difference is two, not four. The sentence is inherited from the consumed `M1-02-REV-REVIEW-03` r1 §8.1 note; this review does **not** ask anyone to edit that consumed evidence, and the correction is confined to the live subject order.

### `RD-2` — Narrow source and regression-test boundary sufficiency

The boundary is exact, narrow and sufficient.

- `crates/solo-adapters/src/media_worker_host.rs`, confined to the Linux `group-parent` observation/validation path: `probe_group_after_readiness` (`3700–3802`) and, conditionally, `validate_group_attempt_v1` (`1886`, guard `1914–1919`) for internal sub-reason plumbing only, plus `#[cfg(test)]` unit tests. **Both** refusal sites named in `RD-1`, the whole post-reap poll loop and the `try_wait` bracket lie inside this extent.
- `crates/solo-adapters/src/media_worker_host_native.rs`, conditional on the cause residing in `observe_process_state_v1` / `parse_proc_stat_v1` / `ProcessStateRefusalV1` (`453–514`, `440–445`). Verified consequence: this wording **excludes** `terminate_owned_group_v1` (`native:353`), `install_linux_child_limits_v1` (`native:177`) and `terminate_own_group_v1` (`native:526`), which is exactly what preserves `I-3` and `I-6`.
- Exactly one new regression target: `crates/solo-cli/tests/n093_resolution.rs`. Integration tests under `crates/solo-cli/tests/` are auto-discovered by Cargo, so this addition needs **no crate-root registration** — confirming that N093 does not consume the shared module-registration slot that M1-03 requires.
- Strictly read-only and byte-frozen at submission: `media_worker_host_smoke.rs` (`f1b48818…`), `n102_resolution.rs` (`4dd619ea…`), `.github/workflows/rust-verify.yml` (`8933fb2f…`), `Cargo.toml`, `Cargo.lock` (`77f2164…`), `deny.toml`, `rust-toolchain.toml`, all crate roots, and all other modules and fixtures.

Sufficiency is established from the code, not from assertion: every state in the refusal path is either a parameter of a permitted function or a value produced by a permitted helper, so a correction to either candidate mechanism is expressible inside the boundary. If the true cause proved to lie outside it — for example in group signalling — `SC-2` fires and EX stops and returns. That is fail-closed and correct, not a gap.

### `RD-3` — Process identity, termination and observation invariants `I-1`–`I-6`

`I-1` to `I-4` and `I-6` are faithful to the actual code and are preservable.

- **`I-1`** matches the live-leader bracket exactly: descendant group and session must equal the owner (`3725–3728`) and the pre-signal `child.try_wait()` must be `Ok(None)` (`3736–3738`), both before the single group signal at `3740`. No child-reported text sets any accepted identity field.
- **`I-2`** matches `3731–3734` exactly, including the `start_time > 0` requirement and the fail-closed `_` arm that issues zero group signal.
- **`I-3`** matches `3740` (one `terminate_owned_group_v1` group `SIGKILL`) and `3750–3752` (`group_wait_signal_v1(child.wait())`, leader reap established only by that checked wait), and it keeps signal, leader reap and descendant observation as strictly distinct facts, with no descendant reap claimed.
- **`I-4`** is the load-bearing clause and is correctly drafted. Verified baseline behaviour: only `File::open` `NotFound` maps to `Gone`; every other open error and every read error becomes `ProcessStateRefusalV1::Unreadable`; oversized or malformed records become `Malformed`. No non-teardown error is converted into success today, so `I-4` **preserves an existing fail-closed property** rather than inventing one. Its permission to narrow handling to the exact kernel teardown semantics is bounded by `deadline_at` and conditioned on the fail-closed negative controls at `RT-N093-2` — the correct structure: it permits the minimum lawful correction while forbidding artificial success.
- **`I-6`** names precisely what must remain untouched: `install_linux_child_limits_v1` (`native:177`), `terminate_own_group_v1` (`native:526`), `n102_worker_mode_expects_stdin_v1` (`4276`), both platform `WriteFailed` source-consuming guards inside `run_confined_image_worker_platform_v1` (`4300`, `4453`, `4601`), the Windows Job Object and `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` confinement, and the six N102 canaries plus the 12-run `n102_01` repeat. All verified present at the baseline.

**`I-5` carries the identifier defect to `C-1`.** `I-5` is otherwise exact: a single `GROUP_DEADLINE_MS` of `15_000` ms, `0 < wall_ms < GROUP_DEADLINE_MS`, the fixed success-line schema, empty stderr, and exit status `3` with unchanged refusal tokens. But it enumerates refusal coverage for "`N093-02`, `N093-03`, `N093-04`, `N093-05`, `N093-06` and `N093-07`" — and `n093_05` and `n093_07` do not exist. Verified: the smoke file contains only `n093_01`, `n093_02`, `n093_03`, `n093_04` and `n093_06`, and `git log --all -S n093_05` and `-S n093_07` over that file return **no commit at all**, so neither identifier has ever existed in this repository. Because `media_worker_host_smoke.rs` is byte-frozen read-only, the shortfall cannot be closed by EX.

### `RD-4` — Finite budget, stop conditions and `§4.9` condition 4

**PASS.** §5 sets a genuinely finite, double-sided budget and a closed stop set.

- **Local:** ≤ 64 bounded `group-parent` repetitions per check at both default and `--test-threads=1` parallelism, total local investigation and test wall-clock ≤ 30 minutes, with mandatory recording of `T0`, OS and kernel version, `/proc` mount options, load average, concurrency and exact outcomes. Where no build-capable Linux host exists it requires an honest `not run` with the exact host limitation, and forbids installing software, elevating privileges or altering the permanent checkout outside run scratch. This is exactly the "own budget, stop rule and host-load record" that `§4.9` condition 4 demands.
- **Remote:** strictly at most **2** `workflow_dispatch` runs in total on the candidate branch, of which **exactly 1** at `run_attempt = 1` on the final submitted candidate SHA, with retry-until-green on unchanged bytes prohibited, zero paid runners, zero paid services and zero workflow edits. This is consistent with `G08` public / no deployment and enlarges no authorisation.
- **Stop conditions `SC-1`–`SC-7`** are complete and each routes to EP rather than to a workaround: unestablished cause or out-of-scope defect; boundary or contract conflict; N102 reopening or regression; candidate CI failure without re-run; an applicable critical/high advisory or untriaged material warning; reference or ancestry drift; budget exhaustion.

`§4.9` **condition 4 compliance:** satisfied in form and in substance. The order authorises bounded reproduction-class activity with a finite iteration cap, an explicit stop rule, a mandatory host-load and environment record, and — decisively — it forbids any resolution claim from non-reproduction (condition 2), requiring the mechanism to be **established and demonstrated** rather than inferred from a green run. Condition 4 is therefore engaged and discharged by the instrument itself rather than waived.

### `RD-5` — **BLOCKING**: no-weakening and `§4.9` condition 5

**PASS. No weakening found. `RD-5` does not block.**

**(a) All seven AC4 clauses remain byte-identical.** The seven numbered clauses were extracted by pattern from `.docs/execution-plan.md` — by content, not by line index — at `93b5b9de…` (r43 EX submission), at `26c8e752…` (r43 REV review publication) and at `r44` (HEAD). Each extraction returned exactly seven clauses and the three extracted blocks hash identically. The r44 commissioning revision altered no AC4 clause, and the subject order **restates** the gate rather than editing it, keeping steps 56/57 mandatory and fail-closed and requiring them at both the candidate and the integrated revision.

**(b) Nothing in the order weakens, suppresses, skips, filters, reorders, `continue-on-error`s or retries-until-green any gate.** Verified positively rather than from the order's own prose: `media_worker_host_smoke.rs`, `n102_resolution.rs` and `rust-verify.yml` are byte-frozen at their baseline blobs; the workflow object contains no `continue-on-error` and its steps 56 and 57 are hard `throw` failures with exact six-canary-name, exact-count and 12-repetition assertions; §7 prohibits `#[ignore]`, filter exclusion, weaker assertions, relaxed timeouts, artificial success, confinement bypass and retry-until-green; and `SC-4` forbids re-running a failed candidate run.

**(c) Limb 2 of condition 5 is explicitly identified and its obligations are carried.** The order touches `media_worker_host*.rs`, so limb 2 ("any change touching the media-worker isolation/probe path") is engaged **prospectively**, and both `§4.33.5` and the `S53` record state this in terms rather than by implication. Its obligations are satisfied in form: `I-6` (isolation paths and N102 confinement untouched), `RT-N093-4` (structural non-weakening checks), `AC-6` (N102 stdin/probe/confinement unweakened and Windows steps 56/57 fail-closed at the candidate **and** the integrated SHA), `SC-3` (any N102 canary or repeat failure stops the run), and preservation of N102 formal closure without silent waiver and without speculative `S51` reopening.

Limb 1 ("any observed N102 failure in CI on the baseline line") is correctly **not** engaged: `n093_01` is a Linux group-ownership/descendant proof, not an N102 isolation canary, and the baseline comparator passed step 17 on both hosts.

### `RD-6` — Regression evidence quality `RT-N093-1`–`RT-N093-4`

**CONDITION.** `RT-N093-1`, `RT-N093-2` and `RT-N093-3` are observable, falsifiable and genuinely preventive. `RT-N093-4` is **unsatisfiable as written** and is the subject of condition `C-1`.

- **`RT-N093-1`** requires the exact identified failure state to be demonstrated so that the pre-correction logic fails with `HostDescendantUnverified` and the corrected logic handles it lawfully under `I-4`. It is falsifiable in both directions and it prevents a "fixed by inspection" submission. It is satisfiable inside the boundary: unit and/or fault-model proof is expressly allowed, which is the only route available when the runner will not reproduce, and it does not require the mechanism to be observed in the wild.
- **`RT-N093-2`** is the strongest preventive clause. Its four negative controls cover pre-signal non-running or zero start-time refusal **before any group signal**, post-signal PID recycle (both `Running` and `Zombie`), a descendant that stays `Running` through deadline expiry, and non-teardown `/proc` errors refused fail-closed and never classified as `Gone`. Each maps onto a real branch verified at `3731–3734`, `1914–1919`, `3771–3773` and `3760–3769`. This is exactly the counterweight that makes `I-4`'s narrow teardown allowance safe.
- **`RT-N093-3`** requires a bounded 32–64-invocation multi-threaded `group-parent` stress on Linux, asserting exit `0`, empty stderr, the exact `media_host_group=terminated` schema, `leader_reaped=1`, `descendant_nonrunning=1` and `0 < wall_ms < 15_000` on **every** invocation, with host and timing observation lines. It is bounded, deterministic in its assertions and directly aimed at a concurrency-dependent mechanism. The platform-inapplicable skip is correctly required to never falsify Linux proof.
- **`RT-N093-4`** requires confirmation of byte-identical blobs for the three frozen files **and** that "all `n093_01`..`n093_07` and `n102_01`..`n102_06` + `n102_resolution` tests execute and pass". The byte-identity limb is sound. The identifier range is not: `n093_05` and `n093_07` do not exist and never have, and `media_worker_host_smoke.rs` is read-only, so this limb cannot be satisfied by any lawful action EX may take.

**Why this is a readiness defect rather than a nitpick.** Under the project's no-fabrication regime, EX must either report the criterion unmet through no fault of its own, or be under pressure to record a pass for tests that do not exist — an evidence-integrity hazard under `G07` — or attempt to create the missing cases in a byte-frozen file, which `SC-2` correctly forbids. Any of those outcomes damages a criterion, an attempt, or both. The remedy is a one-line identifier correction owned by EP, so the defect is bounded and does not justify withholding readiness for the engineering work itself.

The same defective range appears in `AC-5` and, as a token list, in `I-5`; `AC-5`'s platform parenthetical (`n093_04`/`n093_06` on `windows-2025`) is already **correct** and must be retained.

### `RD-7` — Verification feasibility, downstream gates and shared-state alignment

**PASS.** The verification set, the downstream gates and the shared state are consistent and actionable.

- **§8 verification** is the full unchanged standard gate set at the exact candidate SHA: `fmt`, strict `clippy`, the four targeted test binaries, the workspace suite with `--no-fail-fast`, pinned `cargo-deny 0.20.2` with scanner provenance and a negative control, the architecture checker and its `--self-test`, the tripwire normal and injected runs, the release build and CLI smoke, and the unchanged two-host `workflow_dispatch` with the Windows step list `56/57/59/61/63/64/66`. Raw logs and verbatim command transcripts are required under `evidence/`, and unrunnable local checks must be recorded `not run`, never as PASS. This satisfies the verification skill's exact-revision, exact-command, pass/fail/not-run discipline.
- **Downstream gates are correctly separated and none is conferred by readiness:** independent REV outcome review (`N093-RESOLUTION-01-REV-REVIEW`, distinct session and slot), then a **separate** integration authorisation (`N093-RESOLUTION-01-INT-EX`, non-forced fast-forward with re-read expected tip plus the unchanged two-host gate at the integrated SHA), then independent integrated confirmation (`N093-RESOLUTION-01-INT-REV-CONFIRM`), then G11 closure. Acceptance is not integration, and closure of `S53` is correctly identified as satisfying limb 1 of the `M1-02` resume gate.
- **`S53` shared state** is coherent: `record_revision` 1, `submitted-for-readiness`, actor `REV`, attempt 1, `base_sha` pinned, `candidate_sha` `null`, candidate ref allocated but not created, and `next_action` naming REV. Schema-valid; schema validity alone is not treated as readiness.
- **`M1-02` preservation** holds: `S14` at `record_revision` 15, `escalated`, actor `OWN`, attempt 3 exhausted, candidate `14c7670c…` preserved, and `D-M1-02-RESUME-01` an outstanding Owner decision. `N093` introduces no `M1-02` dependency and no fourth attempt.
- **`M1-03` independence** is confirmed on the objects, not only in the state text (see below).
- **§4.18 / §4.19** are cited and applied by the order, including the isolated-index requirement inside `.temp/solo-ex-n093-resolution-01/` and the no-self-attestation rule.

**Two non-blocking observations** are recorded at the end of this report rather than as conditions, because both readings of each are fail-closed and neither weakens a gate.

## Conditions — both must be discharged by EP before EX execution authority issues

### `C-1` — attached to `RD-6` (affects `AC-5` and `I-5`)

**Requirement.** Replace the non-existent N093 test identifiers in the live subject order with the verified existing set, and state the per-host expectation explicitly.

**Minimum remedy — exactly three edits, no more:**

1. **`RT-N093-4`:** replace "all `n093_01`..`n093_07`" with "`n093_01`, `n093_02`, `n093_03`, `n093_04` and `n093_06`", and state that on `ubuntu-24.04` the executed set is `n093_01`, `n093_02`, `n093_03`, `n093_06` while on `windows-2025` it is `n093_04`, `n093_06`; and state that `n102_resolution.rs` is a Windows-only target (`#![cfg(windows)]` at file scope) so that target's evidence is Windows-host.
2. **`AC-5`:** replace "`n093_01`..`n093_07`" with the same explicit five-identifier set, **retaining unchanged** the already-correct parenthetical "`n093_04`/`n093_06` on `windows-2025`".
3. **`I-5`:** replace the list "`N093-02`, `N093-03`, `N093-04`, `N093-05`, `N093-06` and `N093-07`" with "`N093-02`, `N093-03`, `N093-04` and `N093-06`".

**Verification basis.** The smoke file contains five N093 cases; `n093_01`–`n093_03` are `#[cfg(target_os = "linux")]`, `n093_04` is `#[cfg(not(target_os = "linux"))]`, and `n093_06` is ungated. `git log --all -S n093_05` and `-S n093_07` over `media_worker_host_smoke.rs` return no commit, so neither identifier has ever existed.

**Not a condition:** no change to `media_worker_host_smoke.rs`, to any test, to any gate, to the budget or to the invariants. This is a correction of the instrument, not of the work.

### `C-2` — attached to `RD-1`

**Requirement.** Correct the §1 comparator sentence so the platform census is accurate.

**Minimum remedy — exactly one edit.** Replace "Windows runs 82 cases in `media_worker_host_smoke`, excluding the four `#[cfg(target_os = "linux")]` `n093_0*` cases" with a statement consistent with the verified census: three N093 cases are Linux-gated (`n093_01`, `n093_02`, `n093_03`), `n093_04` is Windows-only, `n093_06` runs on both hosts, so the N093 contribution to the Ubuntu/Windows case-count difference is two cases and the remainder of that difference lies in other Linux-only tests of the workspace suite.

**Bound.** This condition does **not** require editing `.docs/reports/S14/rev-m1-02-review-03/evidence/independent-ci-facts.txt`, the review report or any other consumed evidence: `PUBINC-F05` keeps historical evidence unedited, and the correction is confined to the live subject order.

### Discharge

Both conditions are dischargeable by EP alone, in the post-readiness authorisation, without a new review cycle: record the corrected instrument revision, cite this report's verified census, and set `S53` to `authorised` / actor `EX` / workspace `solo-ex-n093-resolution-01`, re-confirming the live target tip as `base_sha` if `M1-03` has integrated meanwhile. EX must not act until both are discharged.

## `N102` condition-5 assessment

- **N102 formal closure is preserved and not reopened.** `N102-RESOLUTION-01` remains RESOLVED and CLOSED under G11 at `.docs/reports/S51/ep-n102-resolution-01-closure/execution-report.md` and plan §4.30; `S51` is not reopened, ETW remains withdrawn, and no `S51` record is cited as authorising anything here.
- **All seven AC4 clauses stand byte-identically** — verified by content extraction across `93b5b9de…`, `26c8e752…` and `r44`, not by inspection of the order's own claims.
- **Limb 1 is not engaged.** No N102 case failed in either comparator: Windows job `158650931805` passed steps 56 and 57 at the candidate, and both gates passed in the baseline comparator run `51339706538`. `n093_01` is a Linux group-ownership/descendant proof, not an N102 isolation canary.
- **Limb 2 is engaged prospectively and discharged by the instrument.** Because the write boundary includes `media_worker_host*.rs`, the risk is re-examined under a fresh authorised order held behind this readiness gate; `I-6`, `RT-N093-4`, `AC-6` and `SC-3` carry the resulting obligations, and steps 56/57 plus `n102_resolution` must pass fail-closed at both the candidate and the integrated SHA, independently verified by REV.
- **No silent waiver.** Condition 2 (never describe the intermittency as resolved) is respected: `N093` targets a different symptom and no N102 risk is claimed resolved by this order. Condition 1 (steps 56/57 mandatory and fail-closed) is untouched. Condition 4 is engaged and discharged by the order's own bounded budget. Condition 5 is the trigger for this very order, not something the order disposes of.
- **Risk re-examination obligation, for the record.** The refusal token originates in the same confined-host module whose isolation behaviour the N102 gates exercise, and it arises in the `/proc`-descendant observation area that `NF-05` already carries as an open GAP. That makes `N093` materially relevant to robustness and to `NF-05` currency, and it must not be read as closing, narrowing or advancing `NF-05`. `NF-05` remains OPEN and is carried honestly by `AC-7`.

## Engineering scope and budget feasibility

**Scope is sufficient and does not exceed the minimum necessary corrective scope.** The order authorises exactly the two source files that can contain the defect plus one new regression target, and nothing else. Both candidate mechanisms identified in the consumed review are reachable inside that boundary: the pre-signal start-time read failure at `3731–3734`, and the post-reap poll loop's `Err(_) => break` at `3776` interacting with the `Unreadable` classification in `observe_process_state_v1`. A fix confined to either mechanism, or to a bounded retry strictly before `deadline_at`, is expressible without touching signalling, confinement or any crate root. No wider write set is needed and none is requested.

**The regression allocation is sufficient for meaningful proof.** One new target, `crates/solo-cli/tests/n093_resolution.rs`, can carry the bounded concurrent stress of `RT-N093-3` and the structural checks of `RT-N093-4`, while `RT-N093-1` and `RT-N093-2` are satisfiable through `#[cfg(test)]` unit tests in `media_worker_host.rs`, which the order permits — necessary because `observe_process_state_v1` and `parse_proc_stat_v1` are `pub(crate)` and cannot be exercised from an integration test. The allocation therefore supports fault-model proof of the exact `/proc` teardown state rather than only a probabilistic green stress run.

**The budget permits meaningful investigation and a justified correction, but it is tight and should be treated as such.** Two `workflow_dispatch` runs in total, with exactly one at `run_attempt = 1` on the final candidate and no retry on unchanged bytes, leaves at most one preliminary two-host observation before the decisive run. That is enough to test a hypothesis on real Ubuntu hardware and then submit a once-verified candidate; it is not enough to iterate. Combined with `SC-7` (budget exhaustion stops), this is honest rather than generous, and it is correctly paired with `SC-4`, which forbids re-running a failed candidate.

**Local capability is the binding constraint, and the order handles it lawfully.** Per plan §4.10 the permanent Windows checkout lacks the MSVC linker and Windows SDK, so local Windows compilation and execution are `not run` with the exact host limitation — the order requires that honesty and forbids installing software or elevating privileges. Linux native evidence must therefore come from the free public CI under `G08` public / no deployment, which is authorised. No gate is waived by this arrangement: it is a genuine host limitation, disclosed rather than converted into a pass.

**Genuine execution blocker versus non-blocking observation, distinguished.** The only genuine hazard to a clean execution is `C-1`: without it EX faces an acceptance criterion that no lawful action can satisfy. Nothing else here would stop EX acting. The `SC-4` scope question and the `n102_resolution` platform note are observations: both readings of each are fail-closed, neither weakens a gate, and neither requires authority to proceed.

**No root cause is prescribed and no implementation method is mandated.** The order names hypotheses, forbids treating them as conclusions, and requires EX to establish, demonstrate and then correct. `RT-N093-1`'s acceptance of unit/fault-model proof prevents the order from silently requiring reproduction on a hostile runner, and `SC-1` provides the honest exit if the mechanism cannot be established. That is the correct shape for a defect whose frequency is unknown.

## `M1-03` independence confirmation

**`M1-03` remains authorised and executable and has zero `N093` dependency, confirmed on the objects.**

- `S15` `record_revision` 4 states M1-03 is **both N102-FREE and N093-FREE**, and `§4.33.6` records the reconciled base `2e644395…`.
- The file sets are disjoint: `N093` writes only `crates/solo-adapters/src/media_worker_host.rs`, conditionally `media_worker_host_native.rs`, and the new `crates/solo-cli/tests/n093_resolution.rs`; `M1-03` writes `platform_asset_catalogue.rs`, `platform_asset_read.rs`, `platform_graphic_baseline.rs`, the `platform_asset_*` application files, `governed_graphic_delivery.rs`, its five test files and **exactly one added export name in `crates/solo-adapters/src/lib.rs`**.
- The one potential collision — `crates/solo-adapters/src/lib.rs` — does not arise: `N093`'s boundary excludes all crate roots, and its new test target is auto-discovered by Cargo under `crates/solo-cli/tests/`, so it requires no module registration. `N093` therefore does not consume the serialised module-adding slot, and the two orders cannot contend for it.
- Consequence for sequencing: whichever accepted order integrates first advances `refs/heads/solo-wo-118-avif-v4-r01` by non-forced fast-forward and the other re-founds its disjoint blobs onto the advanced tip. Both paths are already recorded in `§4.33.6` and in each stream's gate text, and neither depends on the other's acceptance.

## Product progression

- **`M1-02` remains escalated with the attempt allowance exhausted.** `S14` `record_revision` 15 records `escalated`, actor `OWN`, workspace `null`, attempt 3 of 3, technical attempt 3 a failed final attempt, and `ACCEPT IN PART` with the technical objective achieved but the complete verification obligation not satisfied. No fourth attempt, no counter reset, no objective renaming and no verification waiver is permitted or contemplated here.
- **The preserved `M1-02` candidate and evidence are unchanged.** `solo-wo-m1-02-r03@14c7670c3b1206454e0c342d86000dd5be6b1303` (tree `2ab7c2003e3f8b6aedb4620d818823af0fac9608`, blobs `4e3dd937…` and `236c19f7…`) and `solo-wo-m1-02-r01@1f33e5fc…` were checked for presence only and are unmoved at the remote.
- **`D-M1-02-RESUME-01` remains an outstanding Owner decision.** It is the specific Owner decision at `§4.33.4` item 4, required because three technical attempts are exhausted and `stream.schema.json` caps `attempt` at 3, so EP authority cannot authorise a fourth attempt, a counter reset, an unaccepted integration or a two-host waiver. It is **non-blocking** for `S53` and `S15`.
- **`M1-03` remains authorised and executable** on reconciled base `2e644395…`, unaffected by this review.
- **`N093` introduces no unrelated implementation dependency.** It depends only on the consumed independent review findings, the pinned baseline and comparator, and this readiness gate. It adds no dependency, no manifest change, no workflow change and no new gate elsewhere in the DAG.
- **`N102` formal closure is preserved**, subject to the condition-5 risk re-examination recorded above; `NF-05` stays OPEN and `F1`–`F6` stay undisposed and are carried honestly.

## Observations — recorded, not conditions

- **`O-1` — `SC-4` scope.** `SC-4` reads "the unchanged two-host `rust-verify` run at the candidate SHA fails on any step (do **not** re-run or retry the failed run; report the exact failure and return)", while §5 permits at most two dispatches. It is not explicit whether `SC-4` also triggers on the **preliminary** dispatch or only on the final submitted candidate. Both readings are fail-closed and neither weakens any gate. Recorded so that whichever reading EX adopts is disclosed in its report; clarifying the wording is EP drafting discretion and is not required for readiness.
- **`O-2` — `n102_resolution` runs zero tests on Ubuntu.** The target is `#![cfg(windows)]` at file scope, so the step-17 Ubuntu log correctly reports `running 0 tests`. `RT-N093-4`'s "execute and pass" for that target is therefore satisfiable only on `windows-2025`. Folded into `C-1` limb 1 as a per-host statement, and recorded separately so the point is not lost if EP prefers a lighter edit.
- **`O-3` — `ProcessStateRefusalV1` has exactly two variants** (`Unreadable`, `Malformed`). `I-4`'s enumeration of `EACCES`/`EPERM`, `EIO`, oversized/truncated and malformed payloads maps cleanly onto those two, and the baseline already never converts them into `Gone`. If EX narrows teardown handling it must do so inside these two variants or via a bounded retry that never converts them into success; adding a third variant is not required and would itself be a contract change touching `I-5`. Noted for EX's benefit only.

## Deviations, blockers and not-run checks

- **No blocker prevents EP proceeding to discharge `C-1` and `C-2` and issuing the post-readiness execution authorisation.**
- **Not run, and disclosed as not run:** no build, no test execution, no lint, no scan, no `cargo-deny`, no reproduction, no `group-parent` invocation, no CI dispatch or re-run, no ETW session, no elevation, no source or product edit, no plan/state/assignment/handoff edit, no integration, no closure, no retirement, no additional clone, worktree or checkout. **No technical verification is claimed by this report**; what it reports is object-level, byte-level, source-level and documentary verification performed locally against the pinned Git objects.
- **Evidence classification.** Objects, blobs, source lines, constants, test identifiers, workflow step identities, `§4.9` clause stability and state records are **observed** by this run. CI run, job and step outcomes are **supplied** by the consumed `M1-02-REV-REVIEW-03` r1 evidence and cross-read here, not re-fetched. Nothing relevant is **pending** or **unknown** except the actual root cause of the `N093` failure, which by design is EX's to establish and which this review deliberately does not pre-empt.
- **`D-1` — stale local branch references are reported, not moved.** Two local references in the permanent checkout are behind their remote counterparts. The local ref `refs/heads/solo-wo-118-avif-v4-r01` sits at `70624006f402aaab38773d6bfad72769fb3575bd` while `origin/solo-wo-118-avif-v4-r01` is at the authorised integrated tip `2e6443950d597468e919ecf8c7cc17a8c82e70cd`; and the local ref `refs/heads/main` sits at `84b346aef8647a5c295834d36087c552bf49b36e` while `origin/main` is at the Owner-reserved `7b36b2495cc4f4132caf25705f8d8be5d03d2611`. Both are pre-existing local artefacts and **neither is moved here**, because moving either would be a shared or Owner-reserved reference write with no authority in this assignment under `§4.19.1`; every technical object this review needed was resolved by full SHA from the object store instead. Reported for EP/Owner attention. These are disclosures about the checkout, not defects in the subject order, and they do not affect any readiness finding. Confirmed unmoved at the end of the run.
- **`D-2` — pre-existing ignored build output.** An ignored `target/` tree exists in the permanent checkout. It was not created by this run, is not run-owned, and was preserved untouched. No `.temp/` existed at entry.

## Workspace, documentation parity and hygiene

- **One permanent private project root; no second checkout, clone or worktree.** The established checkout was used for the whole run, and no branch switch, reset, clean, stash or detached checkout was performed. Every technical object was read by full SHA from the object store, so the stale local `solo-wo-118-avif-v4-r01` ref did not need to be moved or relied upon.
- **Product-read-only respected.** No product, test, workflow, manifest, lockfile, plan, state, assignment or handoff file was modified. The only paths this run authored are its own authorised slot `.docs/reports/S53/rev-n093-resolution-01-ready/execution-report.md` and the evidence companion beneath that directory.
- **Run scratch.** `.temp/solo-rev-n093-resolution-01-ready/` was created by this run for the isolated publication index required by `§4.18.4(B)`; no scratch existed at entry. The isolated `GIT_INDEX_FILE` is an asserted absolute path inside that directory, distinct from `.git/index` and outside `.git/` entirely, seeded with `read-tree` from the exact authorised communication parent rather than from `HEAD`. `TEMP`/`TMP`/`TMPDIR` redirection was not required because no subprocess was spawned.
- **No secrets or private detail published.** No credential, token, host name, user name or private absolute path is committed; the private root appears only in the private Owner return.
- **Publication controls applied.** Publication used the six mandatory `§4.18.2` controls and the retained `§4.18.3` controls: object existence and type validation on the written blobs, variable validation immediately before each consuming command, resolved-refspec inspection, expected-parent equality against the re-read remote, an affirmatively asserted expected post-push effect, and an uncertain-state stop. The refspec was built by explicit concatenation, never by interpolating a variable directly before `:` — the documented `PUBINC-F04(e)` failure class. The push is a normal non-forced fast-forward to the single authorised destination, and `§4.19` was held ready for any uncertain remote state.
- **No self-attestation.** Per `§4.18.3` this report states no commit, tree or blob identifier for its own publication, no post-publication readback and no post-publication cleanup result. Those are returned **outside** the published set in the Owner return: the validated object identifiers, the isolated-index absolute path and its verified separation and later absence, the exact staged and published path inventory with statuses, the resolved refspec, the independent remote readback, the expected-effect assertion, and the workspace and index preservation result.
- **Documentation parity.** The report and its evidence companion are the only additions; no existing documentation was restated, and no consumed record was duplicated or re-published.

## Remaining work and next handoff

**Return route: Owner / EP. This review dispatches nothing and does not dispatch EX directly.**

1. **EP — discharge `C-1` and `C-2`** in the post-readiness authorisation for `N093-RESOLUTION-01-EX` r2 (or an equivalent corrected revision), citing this report's verified census. Both are documentary, EP-owned and require no further review cycle.
2. **EP — record the post-readiness execution authorisation on `S53`:** `status: authorised`, `actor: EX`, `workspace: solo-ex-n093-resolution-01`, `record_revision` 2, re-confirming the live target tip as `base_sha` if `M1-03` has integrated meanwhile, and dispatching `HO-N093-RESOLUTION-01-EX` r2 with the corrected instrument pinned.
3. **EX — execute `N093-RESOLUTION-01-EX` r2** within the narrow boundary, establish the cause, implement the minimum justified correction, satisfy `I-1`–`I-6`, `RT-N093-1`–`RT-N093-4` and `AC-1`–`AC-9`, keep the three frozen files byte-identical, publish the candidate branch and report under `§4.18`, and return to EP. No integration, no `main` write, no `S53` write, no retry-until-green.
4. **Then, in order and each behind its own authority:** independent REV outcome review (`N093-RESOLUTION-01-REV-REVIEW`), separate integration authorisation (`N093-RESOLUTION-01-INT-EX`), independent integrated confirmation (`N093-RESOLUTION-01-INT-REV-CONFIRM`), and G11 closure of `S53` — which satisfies limb 1 of the `M1-02` resume gate.
5. **Independent of all of the above:** `M1-03-EX` r3 stands authorised and executable on `2e644395…`, serialised in the single permanent root; `D-M1-02-RESUME-01` awaits the Owner; `NF-05`, `F1`–`F6` and `D-PIN-01` are unchanged; `main` remains Owner-reserved under `D-Target`.

**Report decision scope.** This report grants and withholds exactly one thing: the independent readiness disposition `ACCEPT WITH CONDITIONS` for `.docs/assignments/N093-RESOLUTION-01-EX.md` r1. It confers no execution authority, no acceptance, no integration authority, no closure, no release, no deployment, no `main` promotion and no permission to edit any instrument, plan or state record. It does not accept, review or re-open any technical candidate, and it does not pre-empt EX's root-cause determination.

*End of report — `ACCEPT WITH CONDITIONS` on `RD-1` through `RD-7`; blocking `RD-5` passed with all seven AC4 clauses verified byte-identical; two bounded documentary conditions (`C-1` on `RD-6`/`AC-5`/`I-5`, `C-2` on `RD-1`) arising from N093 identifiers that do not exist; N102 closure preserved and condition 5 engaged prospectively and discharged in form; engineering scope, evidence allocation and budget feasible within one bounded order; M1-03 independence confirmed on the objects; no implementation, build, test, CI dispatch, ETW act, integration, closure or retirement performed.*
