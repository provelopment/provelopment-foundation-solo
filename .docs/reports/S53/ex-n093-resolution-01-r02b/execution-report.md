# Execution report — `N093-RESOLUTION-01-EX` r4 (S53, attempt 2) — BOUNDED STOP: mechanism not conclusively established within budget, no candidate submitted

- **Role / assignment / stream / attempt:** EX / `.docs/assignments/N093-RESOLUTION-01-EX.md` **r4** / `S53` / **attempt 2 of 3**.
- **Outcome:** **BOUNDED STOP** under **`SC-1`** (remaining mechanism not conclusively identifiable on evidence within the budget) and **`SC-7`** (local budget exhausted), with **`SC-8`** in force (Tier-A gate set not performed, therefore candidate push and CI dispatch were **FORBIDDEN** and were **not** performed).
- **No source correction was submitted.** A correction was implemented and then **withdrawn** because the empirical evidence **falsified** its justification. It is not present in any commit.
- **Attempt accounting:** technical attempt 2 remains **ACTIVE and UNSPENT**; `rust-verify` dispatches spent by this run: **0 of 1**. No remote candidate exists. `S53.yaml` was **not** written.

## 1. Entry validation (observed)

| Check | Observed |
|---|---|
| Permanent checkout | single worktree, `git status --porcelain=v1` empty |
| `seaop/communication` | `c0a172039f3697fc6a2485d25116345e4abc83fb` == `origin/seaop/communication` |
| Base `solo-wo-118-avif-v4-r01` | `2e6443950d597468e919ecf8c7cc17a8c82e70cd` (unmoved) |
| Preserved local `r02` | `264bbabe4f2f9370a4eafa686f780ebc1f486f0e` present, never modified/pushed |
| `r02b` before run | absent locally **and** at `origin` |
| Report slot | absent at issue (exclusive) |
| `.temp` inventory at entry | **0 entries** (nothing to retain or delete) |
| Base blob identity | `media_worker_host.rs` `e9b81818…`, `media_worker_host_native.rs` `9a26e195…` — match the pinned values |

`T0` = `2026-12-25T19:36:44.9131772+08:00` (W. Australia Standard Time).

Environment: Linux WSL2 `6.18.58.1-microsoft-standard-WSL2`, `nproc=20`, load `0.06 0.10 0.09`,
`rustc 1.99.1`, `cargo 1.99.1`, `/proc` mounted `rw,nosuid,nodev,noexec,noatime`.

## 2. Real-kernel investigation (the evidence that decided the run)

Three bounded probes were written to the run scratch and are preserved under `evidence/`. None of
them is part of the product; all are read-only observations of `/proc/<pid>/stat` during task exit.

**2.1 `probe_open_esrch.py` — first (flawed) probe.** Wrapped `open()` **and** `read()` in one
`try`, so it could not tell which phase produced an `ESRCH`. It reported `WARM_OPEN_ERRNOS
[('ENOENT(2)', 200)]`, `WARM_READ_ERRNOS [('ESRCH(3)', 25)]`.

**2.2 `probe_exit_window.py` — raced `open()` against `SIGKILL`.** `OPEN_ERRNO_HISTOGRAM`
`[('ENOENT(2)', 581), ('ESRCH(3)', 131), ('OK', 5969232)]`, `FIRST_NONOK_OPEN_ERRNO`
`[('ENOENT(2)', 75), ('ESRCH(3)', 131), ('none', 94)]`.

**2.3 `probe_phase_split.py` — the decisive probe (separates the phases).**
`OPEN_ONLY: [('ENOENT(2)', 135), ('OK', 12089079)]` — **`open` never reported `ESRCH`**;
`READ_ONLY: [('ESRCH(3)', 45), ('OK', 12089034)]`.
Conclusion: the `ESRCH` in 2.2 was the **`read`** side (which `264bbabe…` already classifies as
`ProcessStateV1::Gone`), not the `open` side.

## 3. Hypotheses tested and their disposition

| # | Hypothesis | Evidence | Disposition |
|---|---|---|---|
| H1 | `r02` fixed only the **read** side, so an **`open`-side `ESRCH`** in the exit window still refuses | `probe_phase_split.py`: `open` produced only `ENOENT`/`OK` across 12 M opens | **FALSIFIED** — correction withdrawn |
| H2 | The descendant's 8 000 ms self-lifetime expires before the parent observes it (pre-signal `Zombie`/`Gone`) | observed wall times `min_wall_ms=9…11`, `worst_wall_ms=30…41`, failing batch `finished in 0.26s` | **FALSIFIED** (8 000 ms ≫ 41 ms) |
| H3 | Read-side mid-teardown `ESRCH` | present and reproduced (`READ_ONLY ESRCH 45`) | **already corrected** in `264bbabe…`; not the residual cause |
| H4 | Post-signal observation returns `Err(Unreadable)` → loop `break` → `descendant_nonrunning=false` → refusal | captured once (see §4) | **SUPPORTED but not conclusively attributed** |

The fail-closed collapse point is structural: in `supervise_verified_group_descendant_v1` any
observation `Err(..)` breaks the poll loop with `descendant_nonrunning = false`, and
`validate_group_attempt_v1` then returns `SmokeRefusalV1::HostDescendantUnverified` — the observed
token — because the descendant check precedes the wall-clock check.


## 4. Reproduction (bounded, budgeted)

Instrumentation was temporary and file-based (`SOLO_N093_DIAG`), writing one file **per process** so
concurrent invocations could not interleave; it never touched stdout, stderr, the refusal tokens,
exit codes or the deadline. It has been **fully reverted**.

| Batch | Invocations | Result |
|---|---|---|
| 1 | 64 (2 × 32) | **run 1 pass** (`elapsed_ms=254`, `worst_wall_ms=36`); **run 2 FAILED** at **invocation 2**, `exit=3`, `stderr="error: MEDIA_HOST_PROBE_REFUSED: HOST_DESCENDANT_UNVERIFIED"`, `finished in 0.26s` |
| 2 | 64 (2 × 32) | 32/32 and 32/32 pass (`elapsed_ms 315 / 252`) |
| 3 | 64 (2 × 32) | 32/32 and 32/32 pass (`elapsed_ms 283 / 262`) |
| **Total** | **192** | 1 failure, 191 passes (within the ≤ 6 × 64 cap) |

The failing invocation's single-process diagnostic recorded:

```
N093DIAG stage=loop-error detail=Unreadable
N093DIAG stage=loop-no-verdict detail=start_before=1077898 start_after=0
```

so the refusal arose in the **post-signal observation loop**, not at the pre-signal check, and the
loop ended with **no verdict** because the observation was classified `Unreadable`.

The same interleaved log contains a fragment `Some(3)`, which suggests the underlying errno was
`ESRCH`. **This is not conclusive**: `probe_phase_split.py` shows `open` never yields `ESRCH`, while
`read`-side `ESRCH` is already mapped to `Gone` by `264bbabe…`. The two observations cannot both be
true of the shipped path, so the exact stage/errno remains **unattributed**. Conclusive attribution
requires per-process logging at the exact moment of failure; the 128 invocations that followed used
exactly that logging and did not reproduce the failure.


## 5. Work performed, then reverted (nothing retained)

1. Created local branch `solo-wo-n093-resolution-01-r02b` at `2e644395…` and seeded the three §4
   paths from `264bbabe…` (authorised carry-forward).
2. Implemented an `open`-side absence predicate (`open_error_is_task_absence_v1`) plus two kernel
   tests, and a `ScriptedGroupOps` test proving the loop refuses on `Unreadable` and accepts `Gone`.
   The adapters suite built and 15 of 16 targeted tests passed; the new real-kernel **open**-`ESRCH`
   test **failed to observe any `open`-side `ESRCH` in 120 rounds**.
3. Ran `probe_phase_split.py`, which showed why: `open` never reports `ESRCH`.
4. **Reverted** the open-side predicate and both tests as unjustified (§8: no broadening without
   proven kernel semantics; `AC-1`: no speculative cause).
5. Restored all three §4 files to base content, deleted the untracked test target, deleted the
   `r02b` branch (it pointed at `base_sha` with **zero** unique commits — nothing was lost), and
   restored `seaop/communication`.

Final local state: `HEAD` = `seaop/communication` = `c0a172039f3697fc6a2485d25116345e4abc83fb`,
`git status --porcelain=v1` empty apart from this report slot, 1 worktree, `264bbabe…` preserved.

## 6. Tier A / Tier B

- **Tier A: NOT PERFORMED.** Under `SC-8` a candidate push and CI dispatch are forbidden while the
  full Tier-A set is unperformed; with no justified correction there was no candidate to gate.
- **Tier B item 1 (`cargo-deny 0.20.2`): recorded honestly as `not run`** — `cargo deny --version`
  returns `error: no such command: 'deny'` locally; installation is prohibited and was not attempted.
- Tier B items 2 and 3 (loop-mount fixtures, `SeCreateSymbolicLinkPrivilege`): **not exercised**;
  no local PASS is claimed.

## 7. Findings and limitations (honest)

- **`F-1` (material):** the residual `HOST_DESCENDANT_UNVERIFIED` is a **post-signal observation
  classified `Unreadable`**, occurring roughly once per ~190 invocations under 4-way concurrency.
  The exact errno/stage is not conclusively attributed within budget.
- **`F-2`:** the `r02` read-side `ESRCH` correction is **confirmed effective and necessary**
  (`READ_ONLY ESRCH 45`), and is **not** the residual cause.
- **`F-3`:** the pre-signal self-exit theory is disproved by measured wall times.
- **`F-4`:** the structural hazard is that *any* transient observation error is converted into
  `HOST_DESCENDANT_UNVERIFIED` rather than a distinct, diagnosable refusal, which is what makes the
  mechanism hard to attribute. Any future correction should be justified by captured errno evidence
  and must not widen accepted errnos beyond proven kernel absence semantics (`I-4`).
- **Not observed / not run:** complete Tier-A suite; release build; tripwires; N093/N102 targeted
  runs; architecture rehearsal; both-host CI. **No claim is made about any of them.**
- **Model/serving disclosure (`G09`):** the assignment's recommended route `deepseek-v4.1-flash` was
  followed as recorded; the actual serving model, provider, tag and entitlement are **not observable
  from inside the run** and are not claimed. Single pass, zero additional expenditure, zero paid
  compute, zero dispatches.

## 8. Stop conditions engaged

- **`SC-1`** — the remaining mechanism could not be conclusively established and a correction could
  not be confined to an evidence-supported, non-widening change within the budget.
- **`SC-7`** — the §7.3 local budget (≤ 90 min; ≤ 6 × 64 invocations) was exhausted (3 batches,
  192 invocations).
- **`SC-8`** — Tier-A unperformed ⇒ candidate push and CI dispatch **forbidden**; neither occurred.

Prohibitions observed: no `S53.yaml` write; no edit to any frozen file or the architecture checker;
no mutation of `r02@264bbabe…` or `r01@74a5c7c6…`; no second CI dispatch; no force operation; no
integration; no `main` write; no elevation or system installation; no retry-until-green.

## 9. Next route

Return to **EP**. The decision required is a **fresh bounded order** that either (a) authorises a
longer, instrumented investigation whose budget is sized to capture the failing invocation's exact
stage and errno (per-process logging is ready and preserved here), or (b) re-scopes the residual
defect. Technical attempt 2 of 3 remains **active and unspent**; the single authorised `rust-verify`
dispatch remains **unspent**. Independent REV review, integration and closure are **not**
commissioned by this report.

## 10. Hygiene

Run scratch `.temp/solo-ex-n093-resolution-01-r02b/` (probes, transcripts, diagnostic logs) was
created for this run only and is removed with verified absence before return; its durable content is
preserved here under `evidence/`. Temporary system-temp copies made early in the run
(`r02_native.rs`, `r02_host.rs`) were deleted and verified absent (`False`/`False`). No `git clean`,
no recursive deletion outside the run scratch, no sweep of unrelated paths.
