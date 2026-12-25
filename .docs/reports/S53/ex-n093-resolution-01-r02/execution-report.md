# Execution report — `N093-RESOLUTION-01` corrective attempt 2 (`S53`) — PRE-DISPATCH STOP

## Run identity

- **Role / assignment / stream / attempt:** EX / `.docs/assignments/N093-RESOLUTION-01-EX.md` **r3** with `.docs/handoffs/HO-N093-RESOLUTION-01-EX.md` **r3** / **S53** (`record_revision: 3`, not written by EX) / technical attempt **2 of 3** (remote candidate push withheld; **0 of 1** attempt-2 CI dispatches spent; formal attempt consumption deferred to EP under §12.1).
- **Workspace alias / access mode:** `solo-ex-n093-resolution-01-r02` / `local-only` on the single permanent private project root (exact private root supplied only in private Owner dispatch; no additional checkout, clone or worktree).
- **Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`. The actual serving model, provider, catalogue tag, entitlement and credit state are **not observable from inside this run and are not claimed** (`G09`). No silent provider switch, no paid processing, zero additional expenditure.
- **Pinned inputs verified at entry:** communication parent `seaop/communication@ec67254809e3e65d0c44fcc0980697fa69524fd0`; integrated baseline `refs/heads/solo-wo-118-avif-v4-r01@2e6443950d597468e919ecf8c7cc17a8c82e70cd` (tree `0280c0683ce04c3c4f91fe2d35573eafe17332da`, single parent `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`); preserved failed attempt-1 candidate `solo-wo-n093-resolution-01-r01@74a5c7c66f6cadbf6054f4c0660b36fb88bf8025` (unmoved, untouched).
- **Rehearsed local candidate (LOCAL-ONLY, NOT PUSHED TO REMOTE):** `264bbabe4f2f9370a4eafa686f780ebc1f486f0e` (tree `73fc47a861c1f71f7179920d6445e8d870394728`, single parent `2e6443950d597468e919ecf8c7cc17a8c82e70cd`). Remote `refs/heads/solo-wo-n093-resolution-01-r02` remains **ABSENT**.
- **Report decision scope:** one EX pre-dispatch stop submission returning to **EP** with complete preserved local rehearsal evidence. It confers no acceptance, no integration readiness, no closure, no gate waiver, and no attempt-counter reset.

## Outcome and work performed

**Outcome: STOPPED PRE-PUSH AND PRE-DISPATCH (`RT-N093-3` / `RT-N093-6` failure + Assignment r3 §3.1 / §3.4 / §7.1 / `SC-1` scope and no-reinvestigation stop).**

All three authorised corrective limbs were implemented inside the §4 write boundary and rehearsed on both local Linux (WSL2 Ubuntu 26.04.1 LTS, kernel `6.18.58.1-microsoft-standard-WSL2`, `rustc 1.99.1`) and local Windows (`Microsoft Windows NT 10.0.26300.0`, `rustc 1.99.1`) at `HEAD == 264bbabe4f2f9370a4eafa686f780ebc1f486f0e`:

1. **Both attempt-1 architecture-contract violations are CURED and verified green on BOTH hosts (`RT-N093-5` PASS):**
   - `cargo test --locked -p solo-cli --test check-architecture` exited `0` with `architecture=legal packages=4 targets=56 files=115 edges=222` on both Linux WSL2 and Windows 11.
   - `cargo test --locked -p solo-cli --test check-architecture -- --self-test` exited `0` with `self-check=passed cases=29` (23 forbidden fixtures refused, 5 legal twins accepted, 1 real-tree pass, 0 FAIL) on both hosts.
   - `cargo test --locked -p solo-cli --test check_architecture_fixtures` exited `0` with `35 passed; 0 failed` on both hosts (this exact target failed at step 17 in run `51595005145` with `33 passed; 2 failed`).
2. **All missing regression controls (`RT-N093-1` both limbs and `RT-N093-2` items 1–4) are implemented and PASS (`64 passed; 0 failed` in `solo-adapters --lib media_worker_host`).**
3. **CRITICAL PRE-DISPATCH REHEARSAL FINDING (`RT-N093-3` / `RT-N093-6` FAILED):**
   - During `RT-N093-6` (`STEP 07-n093-resolution-default`, `cargo test -p solo-cli --test n093_resolution --locked`), `linux::n093_r01_04_the_owned_group_proof_holds_under_bounded_concurrency` **FAILED** on invocation 17 of 32 in `0.32s` with the **exact original defect symptom**:
     `stdout=""`, `stderr="error: MEDIA_HOST_PROBE_REFUSED: HOST_DESCENDANT_UNVERIFIED\n"`, `left: Some(3)`, `right: Some(0)`.
   - Subsequent runs (`STEP 08-n093-resolution-t1` 32/32 in `0.27s`, `STEP 12` `n093_resolution` inside `workspace-all` 32/32 in `0.22s`, and `STEP 17` 32 direct release `group-parent` invocations 32/32 in `1s`, `wall_ms` 5–9 ms) passed. Under the strict no-retry-until-green and evidence-integrity rules, those later passes do **not** erase or override the observed failure in `STEP 07`.
   - **Engineering conclusion:** Attempt 1's carried-forward production correction — mapping **read-side** `ESRCH` (`3`) to `ProcessStateV1::Gone` inside `observe_process_state_v1` — is **proven insufficient** on a real Linux kernel to eliminate `HOST_DESCENDANT_UNVERIFIED` under concurrent `group-parent` execution.
   - **Why EX stopped lawfully before push and CI dispatch:**
     - The handoff pre-dispatch gate and §7.1 forbid dispatching CI while `RT-N093-6` is failed.
     - Assignment r3 §3.1 fixes the production meaning ("The production meaning is fixed: one errno, on a read, means absence; every other failure stays a typed refusal. Only its representation changes"), §3.4 states "Nothing else is authorised", and §2/§3.4/§8/§10 prohibit repeated root-cause investigation and speculative or out-of-scope production changes.
     - Therefore EX did **not** perform a new root-cause investigation, did **not** apply a speculative production change, did **not** push `solo-wo-n093-resolution-01-r02` to remote, and spent **0 of 1** authorised CI dispatches.
   - **Source-level observations routed to EP (explicitly unverified hypotheses, NOT claimed root causes):** Inspecting `observe_process_state_v1` (`crates/solo-adapters/src/media_worker_host_native.rs:460–480`) shows that `std::fs::File::open("/proc/{pid}/stat")` still maps only `ErrorKind::NotFound` (`ENOENT`, `2`) to `ProcessStateV1::Gone` and converts every other `open` error to `ProcessStateRefusalV1::Unreadable`. In Linux `fs/proc/base.c`, `proc_pid_permission()` / `proc_single_open()` can return `-ESRCH` (`3`, which Rust maps to `ErrorKind::Uncategorized`, not `NotFound`) during `openat()` itself if a task is reaped between VFS dentry lookup and permission/open completion. Other unexcluded paths include any other `open`/`read` error, empty read, or pre-signal observation failure. Which exact path fired on invocation 17 is **not established** because repeated root-cause investigation is prohibited by r3.

### Entry validation performed (observed)

- **Framework integrity:** `.seaop/manifest.json` version `0.9-pilot`, **32/32** entries verified SHA-256 byte-exact on both **raw Git blob bytes** (`git cat-file blob HEAD:<path>`) and **physical disk bytes** (`0` mismatches, `0` extra, `0` missing).
- **Checkout and refs:** single permanent worktree; `HEAD` = `seaop/communication` = `ec67254809e3e65d0c44fcc0980697fa69524fd0` = `origin/seaop/communication`; `git status --porcelain=v1` empty; only pre-existing ignored `.temp/` (empty) and `target/` (timestamps `18-Dec-26`, untouched throughout).
- **Live remote references (`git ls-remote origin`, observed):** `refs/heads/seaop/communication` = `ec672548…`; `refs/heads/solo-wo-118-avif-v4-r01` = `2e6443950d597468e919ecf8c7cc17a8c82e70cd` (unchanged); `refs/heads/solo-wo-n093-resolution-01-r01` = `74a5c7c6…` (preserved, unmoved); `refs/heads/solo-wo-n093-resolution-01-r02` = **absent** remotely and locally; `refs/heads/main` = `7b36b249…` (unmoved); `refs/heads/solo-wo-m1-02-r01` = `1f33e5fc…` and `refs/heads/solo-wo-m1-02-r03` = `14c7670c…` (unmoved).
- **Pinned baseline blobs verified at `2e644395…`:** all 8 pinned blobs (`media_worker_host.rs` `e9b81818…`, `media_worker_host_native.rs` `9a26e195…`, `media_worker_host_smoke.rs` `f1b48818…`, `n102_resolution.rs` `4dd619ea…`, `.github/workflows/rust-verify.yml` `8933fb2f…`, `Cargo.lock` `77f21645…`, `check_architecture.rs` `0bad0e02…`, `architecture_checks/source.rs` `1c99d348…`) match Assignment r3 §1 byte-for-byte.

### Exact architecture corrections and rationale

1. **Limb 1 — Linux `ESRCH` representation (Option (a), preferred):** Defined `const LINUX_ERRNO_ESRCH: i32 = 3;` privately inside `#[cfg(target_os = "linux")] mod linux` in `crates/solo-adapters/src/media_worker_host_native.rs`, with doc comments stating the procfs open/read teardown semantics and that the mapping is strictly one errno wide. Extracted `observe_opened_proc_stat_v1<R: Read>` called directly by `observe_process_state_v1`. Zero `libc::` paths were added anywhere in the file (test errnos in `n093_r01_02` likewise use documented local Linux `asm-generic` constants verified against Rust's Linux `ErrorKind`). `LINUX_ERRNO_ESRCH == 3` is proved against real kernel `raw_os_error()` on the deterministic open-while-live → reap → read test (`n093_r01_01`). `ProcessStateRefusalV1` keeps exactly two variants (`Unreadable`, `Malformed`).
2. **Limb 2 — Architecture-compliant assertion syntax:** Every new or edited assertion binds the observation to a local variable first and asserts on plain values via `assert_eq!` / `assert!` / `assert_ne!` with zero `matches!` macros and zero `libc::` paths inside macro arguments. Proved compliant by `RT-N093-5` passing on both Linux WSL2 and Windows 11.
3. **Limb 3 — Missing regression controls (`RT-N093-1`, `RT-N093-2`):** Inside `crates/solo-adapters/src/media_worker_host.rs` (`mod linux`), extracted `VerifiedGroupContextV1`, `GroupSupervisionOpsV1`, `RealGroupSupervisionOpsV1`, and `supervise_verified_group_descendant_v1` directly from `probe_group_after_readiness` with identical production control flow (leaving `validate_group_attempt_v1`, `terminate_owned_group_v1`, `install_linux_child_limits_v1`, `terminate_own_group_v1`, and `mod n102_resolution_tests` completely untouched). Added top-level `#[cfg(all(test, target_os = "linux"))] mod n093_regression_controls` exercising the real production supervision loop and `observe_opened_proc_stat_v1` for:
   - `RT-N093-1`: two real-kernel `/proc/<pid>/stat` handles opened before reap — handle #1 through pre-correction baseline `Unreadable` classification refuses with `Err(SmokeRefusalV1::HostDescendantUnverified)` (`HOST_DESCENDANT_UNVERIFIED`); handle #2 through corrected `observe_opened_proc_stat_v1` returns `Ok(ProcessStateV1::Gone)` and validates `Ok(GroupTerminationV1)`.
   - `RT-N093-2` item 1: pre-signal `Running { start_time: 0 }`, `Zombie`, `Gone`, `Unreadable`, and `Malformed` all refuse with `Err(SmokeRefusalV1::HostDescendantUnverified)` with `signal_calls == 0` and `reap_calls == 0`.
   - `RT-N093-2` item 2: post-signal PID recycle (`start_time` changed) refuses with `HostDescendantUnverified` for both `Running` (immediate loop exit, `sleep_calls == 0`) and `Zombie`; same-identity `Zombie` remains accepted.
   - `RT-N093-2` item 3: descendant staying `Running` with unchanged `start_time` through both a short poll deadline and full `GROUP_DEADLINE_MS` (`15_000` ms) refuses with `HostDescendantUnverified`; late `Gone` at `wall_ms == GROUP_DEADLINE_MS` refuses with `HostWallTimeout`.
   - `RT-N093-2` item 4: `EACCES`, `EPERM`, `EIO`, `EINTR` (verified `!read_error_is_task_absence_v1` plus bounded `EINTR` retries followed by `EIO`), `EINVAL`, `ETIMEDOUT`, `ENOENT`-on-read, synthetic no-errno failure, oversized (`>= 4096` bytes), non-UTF-8, and off-schema/truncated records all stay `Unreadable`/`Malformed` through `observe_opened_proc_stat_v1` and break out with `descendant_nonrunning = false` → `HostDescendantUnverified` through `supervise_verified_group_descendant_v1`.
   - Carried forward and tightened `crates/solo-cli/tests/n093_resolution.rs` (exact 9-key closed field order + host/timing observation line to stderr fd 2; `#[cfg(target_os = "linux")]`, compile-clean on Windows).

## Changed paths and exact revisions

### Rehearsed local-only candidate (NOT PUSHED TO REMOTE)

- **Local candidate branch:** `refs/heads/solo-wo-n093-resolution-01-r02` (LOCAL-ONLY; remote ref **absent**)
- **Candidate SHA:** `264bbabe4f2f9370a4eafa686f780ebc1f486f0e`
- **Candidate tree:** `73fc47a861c1f71f7179920d6445e8d870394728`
- **Single parent:** `2e6443950d597468e919ecf8c7cc17a8c82e70cd` (`merge-base --is-ancestor` verified)
- **Superseded unpublished local draft:** `7eeaf30de342163fac18dd1e6ba96f341040f110` (caught during rehearsal on Clippy `unused_mut` and test-only `EINTR` infinite retry loop in `FailingProcStatReader`; never pushed; unreferenced local object)

| Status | Path | Candidate blob SHA | Raw file SHA-256 |
|---|---|---|---|
| `M` | `crates/solo-adapters/src/media_worker_host.rs` | `e3482ce2cf4c02bef2c4a727d4b7443a4d95fb57` | `f6f61defc50bb4e53c3b4de9f7f4381c4e45e5ca6b8a1cd7d49ed84853e1e016` |
| `M` | `crates/solo-adapters/src/media_worker_host_native.rs` | `0b855eb257fb2f4d4b5ea0104b8f69157a9b6e86` | `db3c56de31fd33bc41aec938e2582edd7005133f9d4b1964fa25f86d6abd84cb` |
| `A` | `crates/solo-cli/tests/n093_resolution.rs` | `9226d6abcb3d5977e3a98e9bccc7e7dab4c48308` | `2bb7f655aff591e4c394f254148429e7e6ca608a4c29dd2942f70f90ad8e4564` |

**Frozen files verified byte-identical (15/15):** `crates/solo-cli/tests/media_worker_host_smoke.rs` (`f1b48818…`), `crates/solo-cli/tests/n102_resolution.rs` (`4dd619ea…`), `.github/workflows/rust-verify.yml` (`8933fb2f…`), `Cargo.toml`, `Cargo.lock` (`77f21645…`), `deny.toml`, `rust-toolchain.toml`, `crates/solo-adapters/src/lib.rs`, `crates/solo-cli/src/main.rs`, `crates/solo-cli/tests/check_architecture.rs` (`0bad0e02…`), `crates/solo-cli/tests/architecture_checks/source.rs` (`1c99d348…`), `graph.rs`, `mod.rs`, `check_architecture_fixtures.rs`, and `ci_gate_tripwire.rs`. Complete diff and blob comparison archived in `evidence/candidate-264bbabe-diff.patch`.

### Communication-branch files published by this run

| Status | Path | Purpose |
|---|---|---|
| `A` | `.docs/reports/S53/ex-n093-resolution-01-r02/execution-report.md` | This execution report |
| `A` | `.docs/reports/S53/ex-n093-resolution-01-r02/evidence/candidate-264bbabe-diff.patch` | Complete local candidate diff, diffstat, and 15/15 frozen-blob byte-identity proof |
| `A` | `.docs/reports/S53/ex-n093-resolution-01-r02/evidence/linux-rehearsal-transcript.txt` | Redacted verbatim Linux WSL2 rehearsal transcript (including preserved `STEP 07` failure) |
| `A` | `.docs/reports/S53/ex-n093-resolution-01-r02/evidence/windows-rehearsal-transcript.txt` | Redacted verbatim Windows 11 MSVC rehearsal transcript |

No write to `S53.yaml`, assignments, handoffs, `.docs/execution-plan.md`, `main`, `solo-wo-118-avif-v4-r01`, or any preserved branch.

## Acceptance criteria and verification evidence

### Invariants `I-1` to `I-6`

| Invariant | Disposition | Evidence |
|---|---|---|
| `I-1` | **PRESERVED** | Pre-signal owner/leader/descendant `pgid`/`sid` queries and live-leader `try_wait` bracket untouched in `probe_group_after_readiness` |
| `I-2` | **PRESERVED** | Pre-signal `Running { start_time > 0 }` guard preserved and proved fail-closed with `signal_calls == 0` on `start_time == 0`, `Zombie`, `Gone`, `Unreadable`, `Malformed` (`n093_rt2_01`) |
| `I-3` | **PRESERVED** | `terminate_owned_group_v1` and checked `Child::wait()` untouched; single `SIGKILL` and distinct leader reap preserved |
| `I-4` | **PRESERVED (incomplete against live symptom)** | Read-side mapping strictly one errno (`LINUX_ERRNO_ESRCH == 3`), all negative controls pass (`n093_r01_02`, `n093_r01_03`, `n093_rt2_02`–`04`), no artificial success; however live `STEP 07` still emitted `HOST_DESCENDANT_UNVERIFIED` |
| `I-5` | **PRESERVED** | `GROUP_DEADLINE_MS` (`15_000` ms), closed evidence schema, empty stderr, refusal tokens and exit `3` unchanged; verified in `n093_02`/`n093_03`/`n093_04`/`n093_06` and `n093_rt2_03` |
| `I-6` | **PRESERVED** | `install_linux_child_limits_v1`, `terminate_own_group_v1`, `n102_worker_mode_expects_stdin_v1`, both `WriteFailed` guards, `mod n102_resolution_tests`, Windows Job Object/handle-list confinement, and `n102_resolution.rs` (`4dd619ea…`) untouched; all 6 Windows N102 canaries and `n102_resolution` passed locally on Windows 11 |

### Regression requirements `RT-N093-1` to `RT-N093-6`

| ID | Result | Observed evidence at `264bbabe4f2f9370a4eafa686f780ebc1f486f0e` |
|---|---|---|
| `RT-N093-1` | **PASS** | `n093_r01_01_a_read_of_a_reaped_task_is_its_absence` and `n093_rt1_pre_correction_refuses_and_corrected_accepts_kernel_esrch` passed on real Linux kernel `6.18.58.1`: proved `raw_os_error() == Some(3)`, pre-correction refuses `HostDescendantUnverified`, corrected `observe_opened_proc_stat_v1` accepts `Ok(Gone)` → `Ok(GroupTerminationV1)` |
| `RT-N093-2` | **PASS** | All four negative controls passed in `solo-adapters --lib`: item 1 (`n093_rt2_01`), item 2 (`n093_rt2_02` Running & Zombie PID recycle), item 3 (`n093_rt2_03` deadline expiry & `HostWallTimeout`), item 4 (`n093_r01_02`, `n093_r01_03`, `n093_rt2_04`) |
| `RT-N093-3` | **FAIL** | `STEP 07-n093-resolution-default` (`cargo test -p solo-cli --test n093_resolution --locked`) FAILED at invocation 17/32 in `0.32s`: `MEDIA_HOST_PROBE_REFUSED: HOST_DESCENDANT_UNVERIFIED`, `left: Some(3)`, `right: Some(0)`. Later passing runs (`STEP 08`, `STEP 12`) are not counted as a pass |
| `RT-N093-4` | **PARTIAL (local only; CI not run)** | Frozen blobs `f1b48818…`, `4dd619ea…`, `8933fb2f…` byte-identical. Local WSL2: `n093_01`, `n093_02`, `n093_03`, `n093_06` PASS; `n102_resolution` `running 0 tests` (Windows-only). Local Windows 11: `n093_04`, `n093_06`, `n102_01`..`n102_06`, `n102_resolution` PASS. Remote CI: **not run** |
| `RT-N093-5` | **PASS (both hosts)** | Checked out at `HEAD == 264bbabe4f2f9370a4eafa686f780ebc1f486f0e` inside the single permanent worktree (§10.4). Both Linux WSL2 and Windows 11: `check-architecture` `exit=0` (`architecture=legal packages=4 targets=56 files=115 edges=222`), `--self-test` `exit=0` (`self-check=passed cases=29`), `check_architecture_fixtures` `exit=0` (`35 passed; 0 failed`) |
| `RT-N093-6` | **FAIL (pre-dispatch stop)** | Failed on `STEP 07-n093-resolution-default` (`HOST_DESCENDANT_UNVERIFIED`). `cargo-deny 0.20.2` **not run** locally (absent; installation prohibited). Linux loopback fixture tests (186 cases) and Windows symlink privilege tests (7 cases) failed solely for missing prohibited elevation (`SOLO_TEST_SOURCE_FS_ROOT` / `os error 1314`). All other checks passed on both hosts |

### Complete pre-dispatch rehearsal matrix at `HEAD == 264bbabe4f2f9370a4eafa686f780ebc1f486f0e`

**Linux WSL2 host:** Ubuntu 26.04.1 LTS, kernel `6.18.58.1-microsoft-standard-WSL2`, `/proc` `rw,nosuid,nodev,noexec,noatime`, 20 CPUs, `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`, `T0=2026-12-25T09:55:25Z`, `loadavg` `2.81 1.77 1.25` at start. Total Linux rehearsal wall-clock: ~5 min (`69s` part 1 + `221s` part 2).

| Step | Command | Exit | Elapsed | Result |
|---|---|---|---|---|
| `01-fmt` | `cargo fmt --all -- --check` | `0` | `3s` | **PASS** |
| `02-clippy` | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | `0` | `3s` | **PASS** |
| `03-arch-real` | `cargo test --locked -p solo-cli --test check-architecture` | `0` | `19s` | **PASS** (`architecture=legal packages=4 targets=56 files=115 edges=222`) |
| `04-arch-self-test` | `cargo test --locked -p solo-cli --test check-architecture -- --self-test` | `0` | `18s` | **PASS** (`self-check=passed cases=29`) |
| `05-arch-fixtures` | `cargo test --locked -p solo-cli --test check_architecture_fixtures` | `0` | `16s` | **PASS** (`35 passed; 0 failed`) |
| `06-adapters-lib` | `cargo test -p solo-adapters --lib --locked` | `101` | `3s` | **187 passed; 5 failed** (all 5: `SOLO_TEST_SOURCE_FS_ROOT`/`UNSUPPORTED_FS_ROOT` absent; no elevated mount) |
| `06b-adapters-media` | `cargo test -p solo-adapters --lib --locked media_worker_host` | `0` | `2s` | **PASS** (`64 passed; 0 failed` — all N093 & N102 unit tests pass) |
| `07-n093-res-default` | `cargo test -p solo-cli --test n093_resolution --locked` | `101` | `4s` | **FAIL** (`invocation 17`: `HOST_DESCENDANT_UNVERIFIED`, `exit 3`, `0.32s`) |
| `08-n093-res-t1` | `cargo test -p solo-cli --test n093_resolution --locked -- --test-threads=1` | `0` | `3s` | `1 passed` (`invocations=32 workers=4 elapsed_ms=264 min_wall_ms=9 worst_wall_ms=30`; does not override step 07) |
| `09-media-smoke` | `cargo test -p solo-cli --test media_worker_host_smoke --locked` | `101` | `24s` | `42 passed; 44 failed` (`n093_01/02/03/06` PASS; all 44 failures: `SOLO_TEST_SOURCE_FS_ROOT`) |
| `10-media-smoke-t1` | `cargo test -p solo-cli --test media_worker_host_smoke --locked n093 -- --test-threads=1` | `0` | `3s` | **PASS** (`4 passed; 0 failed`: `n093_01`, `n093_02`, `n093_03`, `n093_06`) |
| `11-n102-resolution` | `cargo test -p solo-cli --test n102_resolution --locked` | `0` | `2s` | `running 0 tests` (platform-inapplicable `#![cfg(windows)]`; not claimed as pass) |
| `12-workspace-all` | `cargo test --workspace --all-targets --locked --no-fail-fast` | `101` | `133s` | All non-loopback tests passed (incl. `n093_resolution` 32/32, `check_architecture_fixtures` 35/35); all 186 failures solely `SOLO_TEST_SOURCE_FS_ROOT`/`UNSUPPORTED_FS_ROOT` |
| `13-tripwire-normal` | `cargo test --locked -p solo-cli --test ci_gate_tripwire` | `0` | `2s` | **PASS** (`1 passed; 0 failed`) |
| `14-tripwire-injected` | `SOLO_CI_INJECT_TEST_FAILURE=1 cargo test --locked -p solo-cli --test ci_gate_tripwire` | `101` | `2s` | **PASS (refused as required)** (`SOLO_CI_TRIPWIRE_INJECTED_FAILURE`, `0 passed; 1 failed`) |
| `15-release-build` | `cargo build --workspace --release --locked` | `0` | `51s` | **PASS** |
| `16-release-smoke` | release `solo-cli` accepted (`exit 0`) & refused (`exit 2`) byte-exact check | `0` | `0s` | **PASS** (`release_smoke=verified accepted_exit=0 refused_exit=2`) |
| `17-bounded-gp-reps` | 32 direct `solo-cli --internal-media-host-probe-v1 group-parent` invocations | `0` | `1s` | `32/32` passed (`min_wall_ms=5`, `max_wall_ms=9`, loadavg before `0.29`, after `0.27`) |
| `cargo-deny 0.20.2` | `--config deny.toml --locked --all-features check` | — | — | **NOT RUN** (absent on local WSL2 host; software installation prohibited) |

**Windows 11 host:** `Microsoft Windows NT 10.0.26300.0`, 20 CPUs, `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`, `T0=2026-12-25T10:05:25Z`, total elapsed `721s` (~12 min; combined local verification wall-clock ~17 min, well within the 45-minute cap).

| Step | Command | Exit | Elapsed | Result |
|---|---|---|---|---|
| `win-01-fmt` | `cargo fmt --all -- --check` | `0` | `1.9s` | **PASS** |
| `win-02-clippy` | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | `0` | `8.4s` | **PASS** |
| `win-03-arch-real` | `cargo test --locked -p solo-cli --test check-architecture` | `0` | `99.2s` | **PASS** (`architecture=legal packages=4 targets=56 files=115 edges=222`) |
| `win-04-arch-self-test` | `cargo test --locked -p solo-cli --test check-architecture -- --self-test` | `0` | `9.0s` | **PASS** (`self-check=passed cases=29`) |
| `win-05-arch-fixtures` | `cargo test --locked -p solo-cli --test check_architecture_fixtures` | `0` | `26.2s` | **PASS** (`35 passed; 0 failed`) |
| `win-06-adapters-lib` | `cargo test -p solo-adapters --lib --locked` | `101` | `30.3s` | `184 passed; 2 failed` (both: `os error 1314` `SeCreateSymbolicLinkPrivilege`) |
| `win-07-n093-res` | `cargo test -p solo-cli --test n093_resolution --locked` | `0` | `15.3s` | `running 0 tests` (platform-inapplicable Linux-only body; compile-clean) |
| `win-08-media-smoke` | `cargo test -p solo-cli --test media_worker_host_smoke --locked` | `101` | `21.2s` | `81 passed; 1 failed` (`n093_04`, `n093_06`, all 6 `n102_01`..`n102_06` PASS; sole failure `n127_03` `os error 1314`) |
| `win-09-n102-res` | `cargo test -p solo-cli --test n102_resolution --locked` | `0` | `15.5s` | **PASS** (`1 passed; 0 failed`: `rt2_probe_burst_never_reports_a_write_failure`) |
| `win-10-workspace-all` | `cargo test --workspace --all-targets --locked --no-fail-fast` | `101` | `266.4s` | All non-privilege tests passed; all 7 failures across 5 targets solely `os error 1314` |
| `win-11-tripwire-norm` | `cargo test --locked -p solo-cli --test ci_gate_tripwire` | `0` | `0.6s` | **PASS** (`1 passed; 0 failed`) |
| `win-12-tripwire-inj` | `SOLO_CI_INJECT_TEST_FAILURE=1 cargo test --locked -p solo-cli --test ci_gate_tripwire` | `101` | `0.6s` | **PASS (refused as required)** (`SOLO_CI_TRIPWIRE_INJECTED_FAILURE`, `0 passed; 1 failed`) |
| `win-13-release-build` | `cargo build --workspace --release --locked` | `0` | `208.4s` | **PASS** |
| `win-14-release-smoke` | release `solo-cli.exe` accepted (`exit 0`) & refused (`exit 2`) byte-exact check | `0` | — | **PASS** (`release_smoke=verified accepted_exit=0 refused_exit=2`) |
| `cargo-deny 0.20.2` | `--config deny.toml --locked --all-features check` | — | — | **NOT RUN** (absent on local Windows host; software installation prohibited) |

### Acceptance criteria `AC-1` to `AC-10`

| ID | Status | Basis |
|---|---|---|
| `AC-1` | **MET IN FORM / CHALLENGED BY LIVE EVIDENCE** | Attempt 1's read-side `ESRCH` mechanism was demonstrated on the real kernel without re-investigation, but `STEP 07` proved read-side `ESRCH` alone does not eliminate `HOST_DESCENDANT_UNVERIFIED` |
| `AC-2` | **NOT MET** | Both architecture-contract violations are cured inside §4 without modifying any contract or frozen file, **but** the carried-forward read-side `ESRCH` fix did not resolve all `HOST_DESCENDANT_UNVERIFIED` failures |
| `AC-3` | **PASS** | Invariants `I-1`–`I-5` preserved without weakening |
| `AC-4` | **FAIL** | `RT-N093-1` and `RT-N093-2` PASS; `RT-N093-3` FAILED on `STEP 07` |
| `AC-5` | **PARTIAL / REMOTE NOT RUN** | `media_worker_host_smoke.rs` (`f1b48818…`) byte-identical; applicable cases passed locally on both hosts (`n093_01/02/03/06` WSL2, `n093_04/06` Windows); remote CI not run |
| `AC-6` | **PARTIAL / REMOTE NOT RUN** | `I-6` preserved, `n102_resolution.rs` (`4dd619ea…`) byte-identical, all 6 N102 canaries and `n102_resolution` passed locally on Windows; remote CI Windows steps 56 & 57 not run |
| `AC-7` | **NOT RUN** | Single authorised `rust-verify` CI dispatch withheld pre-dispatch; `cargo-deny 0.20.2` not run locally (absent; no installation); `F1`–`F6` and `NF-05` carried unchanged |
| `AC-8` | **LOCAL VERIFIED / REMOTE CANDIDATE UNPUBLISHED** | Single-parent local commit `264bbabe…` on `2e644395…`, exact 3-path diff, all 15 frozen files byte-identical, all remote refs unmoved; remote `solo-wo-n093-resolution-01-r02` intentionally absent |
| `AC-9` | **MET (in progress; post-publication readback in Owner return)** | Report and redacted raw evidence authored for `.docs/reports/S53/ex-n093-resolution-01-r02/` via isolated index under `.temp/solo-ex-n093-resolution-01-r02/`, zero self-attestation (§4.18.3) |
| `AC-10` | **PARTIAL / PRE-DISPATCH STOP** | `RT-N093-5` architecture-contract rehearsal **PASS** on both hosts at `264bbabe…`, **but** `RT-N093-6` **FAILED** on `STEP 07`; CI dispatch lawfully withheld |

### CI, A1 security, N102 non-regression, and attempt/dispatch accounting

- **Remote CI:** **NOT RUN** (`0` dispatches issued; `0` runs created on `solo-wo-n093-resolution-01-r02`). Attempt 1's failed run `51595005145` on `solo-wo-n093-resolution-01-r01` remains unchanged (`run_attempt = 1`).
- **A1 security (`cargo-deny 0.20.2`):** **NOT RUN** locally on either Windows or WSL2 (scanner binary absent on both hosts; software installation prohibited by §7.3/§10) and **NOT RUN** remotely (CI withheld). No A1 clearance is claimed; `F1`–`F6` and `NF-05` remain open and undisposed.
- **N102 non-regression:** Locally on Windows 11 at `264bbabe…`, all six isolation canaries (`n102_01`–`n102_06`) and `n102_resolution` (`rt2_probe_burst_never_reports_a_write_failure`) passed; `n102_resolution.rs` (`4dd619ea…`), `n102_worker_mode_expects_stdin_v1`, and both platform `WriteFailed` source-consuming guards are unchanged. Remote CI Windows steps 56 and 57 (12-run `n102_01` repeat) are **NOT RUN**.
- **Attempt and dispatch accounting:** Attempt-2 remote CI budget spent: **0 of 1** (`S53` lifetime remote dispatches remain **1 of 2** — run `51595005145` from attempt 1). No remote candidate branch was pushed; under §12.1, formal disposition of attempt 2 belongs to EP.

## Deviations, blockers and not-run checks

- **Primary blocker (stop condition):** `STEP 07-n093-resolution-default` (`RT-N093-3` / `RT-N093-6`) failed at invocation 17 of 32 with `MEDIA_HOST_PROBE_REFUSED: HOST_DESCENDANT_UNVERIFIED` (`exit 3`, `0.32s`) despite faithful implementation of attempt 1's carried-forward read-side `ESRCH` fix. Investigating which remaining path caused invocation 17 or changing `observe_process_state_v1` beyond read-side `ESRCH` is outside Assignment r3's fixed three-limb scope (§3.1, §3.4) and prohibited by the no-repeated-root-cause-investigation and no-speculative-correction rules.
- **Disclosed local draft supersession and two clean checkout transitions:** First unpublished local candidate `7eeaf30de342163fac18dd1e6ba96f341040f110` failed Clippy on one `unused_mut` warning and hung in `n093_r01_02` because `std::io::Read::read_to_end` retries `ErrorKind::Interrupted` (`EINTR`) indefinitely on an always-`EINTR` test reader. To rebuild cleanly without `git commit --amend`, `git reset`, `git stash`, or mutating the normal index, the checkout returned cleanly to `seaop/communication`, updated unpublished local `refs/heads/solo-wo-n093-resolution-01-r02` via `git update-ref` to fresh single-parent commit `264bbabe…` built from `2e644395…` via isolated index, checked out `solo-wo-n093-resolution-01-r02` to execute the entire fresh rehearsal at `264bbabe…`, and restored `seaop/communication` cleanly afterwards. Disclosed transparently because §10.4 anticipated one transition.
- **Cargo target-name note:** `crates/solo-cli/Cargo.toml` registers `tests/check_architecture.rs` under `[[test]] name = "check-architecture"` (hyphen, matching `.github/workflows/rust-verify.yml:2676/2690`), so the rehearsal ran `cargo test --locked -p solo-cli --test check-architecture` (plus `-- --self-test` and `--test check_architecture_fixtures`).
- **Host-capability limitations (honestly reported, never claimed PASS):**
  1. `cargo-deny 0.20.2` absent on local Windows and WSL2 hosts (software installation prohibited).
  2. Linux loopback XFS/ext4 fixture tests (186 tests across 10 targets requiring `SOLO_TEST_SOURCE_FS_ROOT` / `SOLO_TEST_UNSUPPORTED_FS_ROOT`) require elevated `sudo mount -o loop` (prohibited).
  3. Windows symlink fixture tests (7 tests across 5 targets) require `SeCreateSymbolicLinkPrivilege` (`os error 1314`, elevation prohibited).
- **Not run:** remote push of `solo-wo-n093-resolution-01-r02`; remote `rust-verify` `workflow_dispatch`; remote Windows steps 56, 57, 59, 61, 63, 64, 66; remote Linux steps 17–71; `cargo-deny 0.20.2` and A1 negative control; ETW; elevation; software installation; integration; acceptance; closure.
- **Unavoidable run-owned ext4 temp path:** Because WSL2 `/mnt/c` (`drvfs`) mounts directories as `0777` (triggering fail-closed `UntrustedParent` refusals in unrelated confinement tests), the WSL2 rehearsal scripts created `/tmp/solo-ex-n093-resolution-01-r02` (`chmod 0700`) as `TMPDIR`/`TEMP`/`TMP` and removed it on exit via `trap` with verified absence (`EXT4_TMP_CLEANUP=VERIFIED_ABSENT`).
- **Stale local references reported, not moved (§4.19.1):** local `refs/heads/main` (`84b346a`) and local `refs/heads/solo-wo-118-avif-v4-r01` (`7062400`) remain behind their remotes and were not moved. Local unpushed `refs/heads/solo-wo-n093-resolution-01-r02` (`264bbabe…`) is retained locally only (remote ref absent) to preserve the rehearsed commit for EP/Owner inspection; EP/Owner may direct its removal if desired.
- **No self-attestation (§4.18.3):** This report states no commit, tree or blob SHA for its own publication, no post-publication readback, and no post-publication scratch-removal result; those are returned in the Owner return.

## Workspace, documentation parity and hygiene

- **Single permanent project root; one worktree only.** Checkout restored to `seaop/communication` at `ec67254809e3e65d0c44fcc0980697fa69524fd0` (matching remote tip), `git status --porcelain=v1` empty, normal Git index intact and never used for candidate construction.
- **Pre-existing ignored build output preserved:** `target/` was not modified (`18-Dec-26` timestamps unchanged); all Linux and Windows rehearsal build outputs used separate `CARGO_TARGET_DIR` paths under `.temp/solo-ex-n093-resolution-01-r02/`.
- **Run scratch:** `.temp/solo-ex-n093-resolution-01-r02/` held authored source copies, isolated indexes (`index-candidate`, `index-report`), build caches (`target-linux`, `target-win`), rehearsal logs and scripts; removed with verified absence before final return (verified in Owner return).
- **Privacy redaction:** All private absolute workspace paths, home paths, username, and local hostname were redacted (`<private-root>`, `<private-home>`, `<private-user>`, `<private-host>`) across all published evidence files and verified zero-leak before publication.
- **Publication controls:** Publication of this report and evidence bundle applies §4.18.2–§4.18.4 in full (isolated index in `.temp/solo-ex-n093-resolution-01-r02/`, `hash-object -w --no-filters`, existence/type/byte verification, explicit collection inventory comparison, explicit-concatenation refspec inspection, expected-parent remote re-read, normal non-forced fast-forward push, independent remote readback, and local communication-branch fast-forward synchronisation).

## Remaining work and next handoff

**Return route: EP / Owner.** Do not commission independent REV outcome review (no candidate was pushed or CI-verified).

1. **EP — adjudicate the pre-dispatch stop and remaining `HOST_DESCENDANT_UNVERIFIED` failure:**
   - Decide attempt-2 accounting under §12.1 (0 remote candidate pushes, 0 of 1 CI dispatches spent).
   - Authorise a **narrow bounded diagnostic + corrective scope** permitting EX to capture the exact failing syscall/errno/branch on live concurrent `group-parent` invocations (e.g., whether `File::open("/proc/{pid}/stat")` returns `ESRCH` via `proc_pid_permission()`/`proc_single_open()`, or another observation refusal) and, once proved deterministically on the real kernel, extend the one-errno-wide/minimum justified classification inside `observe_process_state_v1` / `probe_group_after_readiness` while preserving `I-1`–`I-6` and carrying forward the already-verified architecture-compliant `LINUX_ERRNO_ESRCH`, assertion syntax, and `RT-N093-1`/`RT-N093-2` controls from `264bbabe…` (`evidence/candidate-264bbabe-diff.patch`).
2. **Unrelated product progression remains unaffected:** `M1-03-EX` r3 stays `AUTHORISED — EXECUTABLE` and both `N102`-FREE and `N093`-FREE; `M1-02` stays escalated (`D-M1-02-RESUME-01` awaits Owner); `N102` formal closure and `§4.9` stand unweakened; `NF-05` and `F1`–`F6` stand unchanged; `main` remains Owner-reserved.
