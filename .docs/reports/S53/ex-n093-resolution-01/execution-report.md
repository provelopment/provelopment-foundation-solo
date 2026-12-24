# EX execution report — `N093-RESOLUTION-01` attempt 1 (S53)

- **Role / assignment / stream / attempt:** EX / `.docs/assignments/N093-RESOLUTION-01-EX.md` **r2** / **S53** / technical attempt **1 of 3** (now **consumed**).
- **Workspace alias / access mode:** `solo-ex-n093-resolution-01` / `local-only`. No additional checkout, clone or worktree was created.
- **Decision scope of this report:** one EX engineering submission that **stopped under `SC-4`**. It records the established cause, the correction implemented, the local verification actually performed, and the exact candidate CI failure. It confers no acceptance, no integration, no closure and no attempt reset.

## 1. Outcome in one paragraph

The cause of `HOST_DESCENDANT_UNVERIFIED` in `n093_01` **was established on evidence and is verified deterministically on a real Linux kernel**, and a minimum correction was implemented and passes every local check that could be run. The candidate `solo-wo-n093-resolution-01-r01` was published at `74a5c7c66f6cadbf6054f4c0660b36fb88bf8025` and one `rust-verify` `workflow_dispatch` was issued at that exact SHA. **Both hosts then failed step 17**, not in the product logic but because the project's own source-boundary contract refuses two constructs this attempt introduced. `SC-4` forbids re-running or retrying the failed run, so the run stopped and returned to EP **without** a second dispatch and **without** a corrected candidate.

## 2. Entry validation (observed)

- `.seaop/manifest.json` `0.9-pilot`, **32/32** entries verified before work; checkout clean at `seaop/communication` `a233a0deab6d301b5f6f7af36622cd203dfacd46`, equal to `origin`.
- Pinned base `2e6443950d597468e919ecf8c7cc17a8c82e70cd` present; tree `0280c0683ce04c3c4f91fe2d35573eafe17332da`; **no `.docs/` and no `.seaop/` in that tree**, so the reporting workspace is `seaop/communication`-only and `HEAD` was always going to differ from the published parent.
- Frozen blobs re-derived at the base: `media_worker_host_smoke.rs` `f1b48818…`, `n102_resolution.rs` `4dd619ea…`, `rust-verify.yml` `8933fb2f…`, `Cargo.lock` `77f2164…`, `media_worker_host_native.rs` `9a26e195…`, `media_worker_host.rs` `e9b81818…`.
- Candidate ref absent locally and remotely before creation; report slot `ex-n093-resolution-01` absent.
- **Communication pin.** No numeric `COMM` was supplied to this run; the handoff carries a placeholder. The live tip was resolved and re-read as `a233a0de…`, whose sole parent is `f3acc37…` (the r45 authorisation publication) and whose own parent is the readiness pin `faaf68e1…`. The tip commit touches **two files only** — the handoff title line and three lines of the EP authorisation report — so it is content-neutral for this order and ancestry is complete. Non-impact documented, not inferred.
- **Reading adopted for the residual `AC-5` wording.** `AC-5` says the five cases "pass on `ubuntu-24.04` (and `n093_04`/`n093_06` on `windows-2025`)", while `n093_04` is `#[cfg(not(target_os = "linux"))]` — re-derived from the frozen blob at line `1888`. `RT-N093-4` states the per-host expectation explicitly and unambiguously (`ubuntu-24.04`: `01/02/03/06`; `windows-2025`: `04/06`), and EP adjudicated `AC-5`'s platform treatment as already correct at assignment §10.2. This run therefore applied the per-host requirement of `RT-N093-4` and treated `AC-5` as a summary of it. **No gate was reinterpreted to make work easier**; the point is recorded because a reviewer must see it.

## 3. Established cause (`AC-1`, `RT-N093-1`)

`probe_group_after_readiness` observes the descendant after the single group `SIGKILL` and the checked leader reap in a bounded loop. The loop has exactly one exit that refuses **immediately**, without waiting for the deadline: `Err(_) => break`, which leaves `descendant_nonrunning = false`, and `validate_group_attempt_v1` converts that into `HostDescendantUnverified` — exit `3`, empty stdout, the exact observed CI symptom.

`observe_process_state_v1` produced that `Err` because of an asymmetry between two adjacent syscalls:

| Ordering | Kernel result | Classification before this attempt |
|---|---|---|
| open while the task lives, task reaped, **then read** | `Err`, `raw_os_error == 3` (**`ESRCH`**) | `ProcessStateRefusalV1::Unreadable` → refuse |
| open after the task is reaped | `Err`, `raw_os_error == 2` (`ENOENT`) | `ProcessStateV1::Gone` → accept |
| unreaped zombie | `Ok`, state `Z` | `ProcessStateV1::Zombie` → accept |

Row 1 and row 2 are **one physical condition** — no task with that pid exists — reported by the kernel one syscall apart. The pre-existing code therefore let the winner of a race between `open` and `read` decide a safety verdict. `n093_01` had just sent `SIGKILL` to the descendant's whole process group, so this loop runs precisely inside that teardown window; a shared CI runner decides which syscall wins.

This was proved **on the real kernel**, deterministically, by ordering alone (open live, reap, then read): three consecutive runs returned `ESRCH` on the read, `ENOENT` on a fresh open, and a successful `Z` record for an unreaped zombie. It is not a flake claim and no ETW session, elevation or re-run of the failing comparator was used.

## 4. Correction implemented (`AC-2`, `AC-3`)

One classification change, inside the `#[cfg(target_os = "linux")]` module, exactly where the cause lives:

- `observe_process_state_v1` now maps a **read** failure whose errno is `ESRCH` to `ProcessStateV1::Gone`, the same absence a later `open` already reports as `ENOENT`. The predicate is one errno wide; every other failure stays `Unreadable`, and off-schema records stay `Malformed`.
- `media_worker_host.rs` was **not touched**: its `Err(_) => break` remains the fail-closed arm for genuine errors, so the byte-frozen instrument and the whole proof ordering are unchanged.

Invariants: `I-1` unchanged (no identity input altered); `I-2` preserved **and strengthened by inspection** — a pre-signal `Gone` still falls to the refusal arm with zero signal issued, and the changed function's only two call sites were audited to confirm it; `I-3` unchanged (one `SIGKILL`, one checked reap); `I-4` satisfied narrowly, because absence is accepted only on the one teardown errno and nothing inconclusive is ever converted; `I-5` unchanged (deadline, schema, tokens, exit `3`); `I-6` untouched.

Added `crates/solo-cli/tests/n093_resolution.rs` (32 bounded invocations, 4 concurrent workers, exact schema, `0 < wall_ms < 15 000`, empty stderr) and three `#[cfg(test)]` unit cases in the native module: the kernel-semantics proof, a fail-closed control over `EACCES`/`EPERM`/`EIO`/`EINTR`/`EINVAL`/`ETIMEDOUT` and a no-errno failure, and an off-schema/malformed control.

## 5. Local verification actually performed (observed)

Run on **Ubuntu 26.04.1 LTS, kernel `6.18.58.1-microsoft-standard-WSL2`**, `/proc` `rw`, 20 CPUs, loadavg `6.57` at entry, with the pinned `cargo`/`rustc` **1.99.1** already present — no software was installed and no privilege was elevated. The base tree was materialised by `git archive` into run scratch, so **no branch switch, checkout or worktree change ever occurred**.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | clean (after normalising four formatting deltas) |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit `0` |
| `cargo test -p solo-adapters --lib --locked n093_r01` | 3 passed, 0 failed |
| `cargo test -p solo-cli --test n093_resolution --locked` | 1 passed — `invocations=32 workers=4 elapsed_ms=311 worst_wall_ms=42 deadline_ms=15000` |
| `cargo test -p solo-cli --test media_worker_host_smoke --locked n093` | `n093_01`, `n093_02`, `n093_03`, `n093_06` all passed, unedited |
| `cargo test -p solo-cli --test n102_resolution --locked` | `running 0 tests` — correct, the target is `#![cfg(windows)]` |
| `cargo check --workspace --all-targets --locked` (**Windows**, MSVC 1.99.1) | exit `0` |
| 64 direct bounded `group-parent` invocations at base | 64/64 exit `0` (the race did not reproduce; non-reproduction was **not** treated as evidence of anything) |
| Scope audit, candidate tree vs base, SHA-256 per file | exactly **1 modified** + **1 added**, 0 removed |

## 6. Candidate publication (observed)

Single-parent commit on `solo-wo-n093-resolution-01-r01`, parent equal to the authorised base, base an ancestor (fast-forward eligible), changed-path inventory exactly `M crates/solo-adapters/src/media_worker_host_native.rs` and `A crates/solo-cli/tests/n093_resolution.rs`. Published through an isolated index at `.temp/solo-ex-n093-resolution-01/index-candidate` — absolute, outside `.git/`, distinct from `.git/index`, seeded with `read-tree <base>^{tree}` — with blob existence, type and length validated before use, and the resolved refspec `74a5c7c6…:refs/heads/solo-wo-n093-resolution-01-r01` inspected to contain no deletion, wildcard, force prefix or second destination. The push was a normal non-forced creation (`* [new branch]`), and the branch was confirmed by independent remote readback.

**Candidate SHA: `74a5c7c66f6cadbf6054f4c0660b36fb88bf8025`.**

## 7. Candidate CI failure — exact (`SC-4`)

One `workflow_dispatch` run, `run_attempt = 1`, `event = workflow_dispatch`, `headSha = 74a5c7c6…`, the only run on that branch: **run `51595005145`**. Result: `verify (windows-2025)` **failure**, `verify (ubuntu-24.04)` **failure**, `avif-reference-oracle` skipped. Both jobs failed at the **same step, 17 — "Test (workspace, all targets, locked)"** (`33 passed; 2 failed`), in the project's own architecture gate, not in the product logic:

- `the_real_tree_satisfies_the_source_boundary_contract` — `the real tree violates the boundary contract`, with violations both located at `crates/solo-adapters/src/media_worker_host_native.rs`:
  1. `category: MacroUnsupported`, `detail: "macro arguments are not parseable and cannot be inspected"`;
  2. `detail: "dynamic loading is not inspectable and is forbidden (libc::ESRCH)"`.
- `the_self_test_matrix_is_complete_and_passing` — `self-test failures: ["real-tree"]`, i.e. a direct consequence of the first.

Reproduced locally against a Git working-tree copy of the candidate, so the two constructs are confirmed rather than guessed. `libc::ESRCH` is refused outright by the contract even though `libc::kill`/`SIGKILL` are accepted, and one of the new test macros is not parseable by its macro-argument inspector. **No product assertion, no N093/N102 case and no confinement invariant failed**; the gate refused the shape of this attempt's own additions.

`SC-4` was invoked: the failed run was **not** re-run, **no** second dispatch was issued, and **no** corrected candidate was pushed. One of the two authorised dispatches remains unspent.

## 8. Why the local rehearsal did not catch this (`G07`, disclosed)

A defect. `§8` item 4 requires `cargo test --workspace --all-targets --locked --no-fail-fast`, and I did **not** run it before dispatching; I ran only the targeted N093/N102 filters, the lib tests and a Windows `cargo check`. That was the gap: the architecture gate lives in `check_architecture_fixtures`, which no targeted filter reached. Worse, the gate's first act is a checkout-anchor test that a `git archive` tree cannot satisfy, so a naive local run of that one target fails for an unrelated reason and would still have masked the real violation. Rehearsing it properly requires a Git working-tree copy of the candidate, which is what finally reproduced it here. **The lesson for a corrective attempt is concrete: rehearse in a disposable Git working tree, and run the whole workspace, before spending a dispatch.** Recording this costs this report some credit and is the honest account.

## 9. What a corrective attempt needs (for EP, not performed here)

Both defects are in the shape of this attempt's own additions and are correctable **inside the same `§3` boundary** — no frozen file, no contract edit, no contract weakening:

1. **Replace `libc::ESRCH`** with a private documented constant local to the Linux module (errno `3`), so no uninspectable `libc` symbol is named. The `libc` dependency then stays used only through the allowlisted `kill`/`SIGKILL`/rlimit items.
2. **Re-shape the new test assertions** so no macro argument is beyond the inspector's parser — bind each observation to a local first and assert on plain values, avoiding nested `matches!` and inline guard forms.
3. Keep the classification logic itself: it is unchanged by either defect and remains the evidence-backed minimum correction.

The engineering finding of this attempt — the `ESRCH`/`ENOENT` asymmetry and the one-line classification that resolves it — stands independently of the CI failure and can be carried forward verbatim. **The candidate at `74a5c7c6…` must not be integrated**: it fails step 17 on both hosts.

## 10. Reporting, hygiene and route

- **Files changed in the candidate:** `crates/solo-adapters/src/media_worker_host_native.rs` (modified) and `crates/solo-cli/tests/n093_resolution.rs` (added). Nothing else; `media_worker_host.rs`, `media_worker_host_smoke.rs`, `n102_resolution.rs`, `rust-verify.yml`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `rust-toolchain.toml` and every crate root are byte-identical to the base.
- **Files changed on `seaop/communication`:** this report only. `S53.yaml` was **not** written (EP alone replaces it); `main` and the target branch were not touched.
- **Hygiene:** all work was done in `.temp/solo-ex-n093-resolution-01/` — extracted base and candidate trees, two build targets, the isolated candidate index, the diagnostic probe and its binaries. Subprocess `TEMP`/`TMP` were not needed outside that directory. Run-owned scratch was removed and its absence verified before return; no blanket clean was performed and the pre-existing ignored `target/` tree was left untouched. The normal index was never used for publication, and no branch was switched, reset or stashed.
- **Not run, and reported as not run:** `cargo test --workspace --all-targets --locked --no-fail-fast` locally; a Git-working-tree local rehearsal before dispatch; `cargo-deny 0.20.2` with provenance, RustSec DB commit and negative control; `cargo build --workspace --release --locked` and the release CLI smoke; the `check-architecture` self-test and tripwire controls; the tripwire `SOLO_CI_INJECT_TEST_FAILURE=1` control; any ETW act; any elevation; any second dispatch.
- **Not claimed:** acceptance, `AC-1`–`AC-9` satisfaction as a set, integration readiness, closure, or that `n093_01` now passes on real Ubuntu CI.

**Next route: EP.** This is a `SC-4` return, not a submission for acceptance. EP holds these decisions: whether attempt 1 is recorded as the initial (failed) technical attempt and a corrective attempt 2 is authorised under a new candidate ref or a fresh commit on the existing one; whether the two contract defects are treated as bounded mechanical corrections rather than a new boundary question; and whether the remaining single dispatch is reallocated to the corrected candidate. Independent REV outcome review was **not** reached and must not be commissioned for this candidate.


