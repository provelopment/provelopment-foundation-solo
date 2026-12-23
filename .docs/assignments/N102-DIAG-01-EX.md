# Assignment N102-DIAG-01-EX r5 — CONDITIONALLY AUTHORISED — NOT EXECUTABLE NOW (bounded Windows N102 event-identity repeatability diagnostic, evidence only)

- **Role / class / milestone / stream:** EX / bounded diagnostic execution (Spike, evidence only) / `N102-DIAG-01` / **S51**.
- **Authority decision / status: CONDITIONALLY AUTHORISED — DO NOT EXECUTE UNTIL BOTH CONDITIONS BELOW HOLD.** This is the **separate EP execution authorisation** that Owner route A §8.1 requires: it names the **workspace**, **both subjects**, the **fixed manifest schema**, the **window bounds**, the **host** and the **frozen budget**. It **does not bind** until **(1)** the corrected bounded operational ETW prerequisite (`N102-ETW-PREREQ-01-EX` **r2**, the revision that carries the explicit `win:Informational` level) has returned **and (2)** its independent confirmation (`N102-ETW-PREREQ-01-REV-CONFIRM` **r2**) has returned **CONFIRMED**. **Until both are recorded, T0 must not be taken and no build may occur.** No self-authorisation, no "provisional start", no partial preparation.
- **Revision note (r4, EP r30). Supersedes r3 in six respects and preserves everything else.** **(a)** Status changes from *PREPARED — NOT AUTHORISED* to **CONDITIONALLY AUTHORISED**, with the two binding gates above. **(b)** **C1**: repetitions run from **two distinct run-owned, initially empty per-subject `CARGO_TARGET_DIR`s** — the **shared target directory is withdrawn**, and with it the r3 feasibility rationale (§11 here). **(c)** **C3**: repetitions use **direct execution of the already-linked test binary**, never `cargo test`, with **exactly-one-test** proof required and a **zero-match result a failure**. **(d)** **C4**: **subject commit/tree and clean subject state recorded immediately before and after each build**, with the executable provenance chain stated (§9). **(e)** **C2**: **operational ETW must be demonstrated and confirmed before T0**, so this order **cannot bind on its own**. **(f)** **C5 and C6** are incorporated, with the closed stop list and the capability-only dispositions stated in advance. **Unchanged and carried forward:** subjects and identities, the exercised test and its blob, the observed failure, the frozen budget values, the prior-test-exposure limitation and its residue counts, the security-gate masking rule, the evidence inventory, and **DIAG-1 to DIAG-12** (extended, not weakened, by C1 to C6).
- **Revision note (r5, EP r31). ONE precise consistency correction, and nothing else.** **(a)** §6 now states the **explicit ETW level `win:Informational`** (numeric `0x04`) in the diagnostic's capture configuration, because the provider declares **only** that level and events **1** and **2** are declared at **level 4**; without it the diagnostic would inherit exactly the under-specified configuration that stopped the r1 prerequisite check before capture. **No provider, keyword, event, tool, bound, instrument or criterion changes** — the level is the **parameter value at which the already-authorised events are declared**. **(b)** The two gate references now name the **current** prerequisite and confirmation revisions (**r2** both), so the authority chain is not left pointing at a superseded r1. **Nothing else is re-worded.** **Subjects, trees, exercised test and its blob, observed failure, frozen budget, C1 to C6, DIAG-1 to DIAG-14, E-1 to E-8, Phase A to E, the stop list, exceptional recovery and the Owner route A boundaries are unchanged**; **the design is not reopened** and **no new scope is created.** The level correction was **EP's own defect** to fix (plan §4.16.7 and the ETW assignment r1 both omitted it); it is corrected here **prospectively** and the r1 ETW return that exposed it is preserved unmodified as evidence.

- **Required model capability / provider + tag / cloud authority / phase:** EX capability on the authorised host; `MODEL RECOMENDED: deepseek-v4.1-flash`; **single diagnostic phase**; no paid processing; no concurrent full-workspace build.

## 1. Objective

Establish whether **`n102_01_extra_inheritable_handle_is_excluded`** reproduces under controlled conditions at the **two exact pinned subjects**, capture evidence sufficient to **classify the cause if possible**, and state the competent corrective route — **or** a documented-limits outcome. **No root cause is assumed or claimed. Non-reproduction is not resolution. A diagnostic outcome authorises no remediation.**

## 2. Subjects (exact, immutable)

| Subject | Commit | Tree |
|---|---|---|
| Baseline | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` | `6ba6d6b5447624e006340540ff59856074e23fe5` |
| Corrective candidate | `1f33e5fc330a5cb8818425b3394a88c3036fbae3` (single parent `129b9df017146f2df440db60f00698176a13ee17`) | `b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a` |

The base is an **ancestor** of the candidate; the cumulative delta `cbfc2ffe..1f33e5fc` is **exactly two added test files, 2,341 insertions, zero modifications, zero deletions** (`A crates/solo-adapters/tests/publication_artefact_framing.rs`, `A crates/solo-cli/tests/publication_artefact_payload_framing.rs`). The exercised file `crates/solo-cli/tests/media_worker_host_smoke.rs` is blob **`f1b488181f424a0225e0981d2c83df8224a753d7`**, **byte-identical at both subjects**. Test: `n102_01_extra_inheritable_handle_is_excluded`, libtest path **`n102::n102_01_extra_inheritable_handle_is_excluded`**. Observed failure: rust-verify run `50810943976`, Windows job `156808621155`, step 57 (*Windows N102 event-identity repeatability, Windows only, 12 runs*), **repetition 1**, `Worker(WriteFailed)` at `media_worker_host_smoke.rs:3237`, after step 17 and step 56 passed.

## 3. Host and entry prerequisites (all recorded verbatim, all before T0)

- **Host:** the Owner-approved permanent Windows machine (Windows 11 Pro, build **26300**, **AMD64**), conditional approval **RETAINED**. **Host drift is a stop.** The host name is published privately only.
- **E-1 to E-3** exactly as the reviewed instrument states them: re-derive the entry state and **abort on drift**; host readiness (one worktree, no `.git/index.lock`, **no live `git`/`cargo`/`rustc`/rust-analyzer process**, free disk above a stated threshold); configuration snapshot unchanged (`core.autocrlf=true`, `core.ignorecase=true`, `core.symlinks=false`, `core.longpaths` unset, no custom filter drivers), before and after.
- **E-4 to E-8** remain binding exactly as the instrument §7 states them, including the **per-checkout collision gate**, containment, the **raw-index restoration as the final workspace act**, the ordered E-6 verification, byte-exactness of the tracked worktree, and stop-and-route on any mismatch.
- **Non-mutating toolchain and residue checks (nothing compiled):** elevation state; `where.exe link.exe` and `where.exe cl.exe` under a session-scoped `vcvars64.bat`; `set | findstr /I "WindowsSdkDir WindowsSDKVersion INCLUDE LIB"`; `rustc -vV` by absolute path (**must read `release: 1.99.1`, host `x86_64-pc-windows-msvc`**) and `cargo -V`; `rustup component list --installed --toolchain 1.99.1-x86_64-pc-windows-msvc` (**must still contain `rustc`, `cargo`, `clippy`, `rustfmt`**); **`logman query -ets` must show no trace residue**; and the **`PendingFileRenameOperations` recheck** — read the key, resolve every entry, and **assert that no entry targets or renames a path inside `…\2022\BuildTools`, `…\Windows Kits\10` or `C:\.cargo`**, with `vswhere -products * -property isRebootRequired` reading **`false`**. **A failed check is a stop, never a workaround.** **No reboot, no uninstall, no `InstallCleanup`, no registry key edit and no repeat installation is permitted to you or to EP.**

## 4. The workspace — Owner route A, exactly as approved (COND-E)

The workspace is the **permanent private project root** (exact path only in the private Owner dispatch), branch `seaop/communication`, `HEAD` `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844`. **The approved arrangement is controlled reconciliation under Owner route A**, and **only** the operations §8.1 enumerates are permitted, in the instrument's order: **(1)** capture the preservation manifest; **(2)** publish the **sanitised** manifest extract by local Git (non-forced, isolated index, parented on the then-current tip, **without moving the local branch**) **before the first workspace act**; **(3)** `git restore --` exactly the **five** named tracked deletions; **(4)** `git checkout --detach` at each subject, serially, **baseline first**; **(5)** `git checkout seaop/communication` to return; **(6)** **deliberate re-application of the same five deletions by deleting exactly those five paths**; **(7)** restoration of the preserved `.git/index` bytes as the **final workspace act** per §6.4(6); **(8)** verification in the fixed **E-6** order; **(9)** removal of authorised run-owned scratch, of the run-owned target directories and of the recorded recovery-containment copies; **(10)** publication of the final execution report by local Git **after** verification and cleanup.

**Prohibited** (the instrument's exhaustive list, binding): `git reset` in any mode, `git clean`, `git stash`, `git rm`, `git fetch`, `git pull`, `git remote update`, `git merge`, `git rebase`, `git cherry-pick`, `git switch -C`, `git branch -f`, `git update-ref`, `git am`, `git apply`, `git worktree`, `git clone`, any forced checkout or push, **any branch movement, creation or deletion**, any ref creation or deletion, **deletion of any working-tree file other than the five named paths**, and **any synchronisation of the local branch to the remote tip**. **The refused archive/tree-export arrangement is NOT authorised and must not be used under any name.** **No clone, no worktree, no alternate root.**

**The fixed manifest schema and the window bounds are exactly the reviewed instrument's**: §6.3 items 1 to 10 and the §6.4 Phase A to E order, with the **Phase B independent completeness-and-integrity gate** binding before Phase C, the **Phase B′ sanitised extract publication**, and the **6.4(2a)** rule that the window contains **exactly two** local-Git publications with **only** the declared reference effects (`origin`'s `refs/heads/seaop/communication` and the local `refs/remotes/origin/seaop/communication` advance to those commits; **`refs/heads/seaop/communication` does not move**; no other ref, tag or worktree changes; **any other reference change is a stop**). **The manifest must dynamically enumerate the actual entry workspace** — no historical count is a fixed execution-time count. **Build output is contained in the run-owned per-subject target directories (§9) and nowhere else**; any file created outside them and `.temp/<run>/` is a **stop**.

## 5. Phase order (no reordering)

**A** preparation and manifest capture (no workspace mutation) → **B** independent completeness/integrity gate → **B′** sanitised extract publication → **C** workspace mutation in the exact §6.4 step order (0 collision gate, 1 restore the five deletions, 2 detach baseline, 3 detach candidate, …) → **D** diagnostic execution (**this order**, only under the two gates) → **E** restoration, verification and cleanup. **Phase C may not begin until B is recorded as passed. Phase D may not begin until every r5 condition holds and C2 is CONFIRMED.**

## 6. Diagnostic capture during repetitions (COND-D, unchanged design)

**Bounded elevated inbox ETW, the same approved mechanism now proven by the prerequisite check:** Windows inbox `logman`, provider **`Microsoft-Windows-Kernel-Process`**, keyword `0x10`, **explicit level `win:Informational` (numeric `0x04`)**, **event IDs 1 (ProcessStart) and 2 (ProcessStop)** with `ExitStatus`, a **bounded circular run-owned trace**, `tracerpt` conversion, per-repetition correlation by **PID, parent/child relationship and timestamp**, and verified cleanup (`logman stop`, `logman delete`, `logman query -ets` clean). **The level is mandatory and is not optional**: the provider declares **only** `win:Informational` (4), both required events carry **level 4**, and `EnableLevel` is documented as a **maximum** compared as `event level ≤ EnableLevel` in the range 1 to 255 — so an invocation that omits it has **no documented basis for selecting the required events**. **Use the demonstrated configuration exactly**: the same provider, keyword, **level**, event scope, bounds and tools that the corrected prerequisite (`N102-ETW-PREREQ-01-EX` r2) proved operable on this host. **Do not expand the provider scope, add keywords, change the level, or introduce instrumentation or third-party capture software.** **There is NO typed-error-only fallback**: `Worker(WriteFailed)` carries no child PID, exit code or timing, so if the approved mechanism cannot supply lifecycle evidence the run **stops** and routes to EP for a separately reviewed alternative. **Capture is required for the repetitions; it is not required for the builds.**

## 7. Prior-test-exposure limitation (COND-A, carried unchanged)

The first phase remains **isolated-only by evidence-based justification** with its stated limitation: (i) the observed failure occurred at **repetition 1** of a dedicated loop, so in-process exposure within that step is minimal by observation; (ii) faithful reproduction of the failing job's prior exposure would require the **whole workspace suite** on both sides, which the approved budget expressly excludes; (iii) unchanged paths do not establish causal independence. **You must state explicitly that an isolated-only result cannot exclude an execution-order or prior-test-exposure effect**, and immediately before **every** repetition record the count of live `solo-cli` descendant processes (**expected 0**) and any leftover job/pipe residue. A non-zero count is **recorded as observed state** and does not by itself establish causation.

## 8. Security-gate masking (carried unchanged)

The component security gate sits **upstream** of the N102 canaries and the 12-run event-identity gate in `rust-verify.yml`. **This diagnostic issues no CI run**, so it neither depends on nor substitutes for that gate, **produces no verification-gate credit for M1-02**, and **cannot satisfy C-3**. Gate evidence must come from an unchanged two-host run at the exact lawful candidate. **A skipped or masked N102 is never reported as a successful N102.**

## 9. Per-subject target directories and executable provenance (C1 and C4)

### 9.1 Two distinct, initially empty, run-owned target directories

- **Baseline:** `…\.temp\solo-ex-n102-diag-01\target-baseline`
- **Candidate:** `…\.temp\solo-ex-n102-diag-01\target-candidate`

**Each must be verified EMPTY immediately before its build.** **No shared target directory. No compiled artefact copied between subjects. No substitution of another subject's executable. No cache reuse from the pre-existing `target/`, from `%CARGO_HOME%` build caches or from any other directory.** The **absolute resolved path** of each directory is recorded **privately** in the run record; **only the alias-relative path, the inventory and the hashes are published.** **Why:** `env!("CARGO_BIN_EXE_solo-cli")` is baked in as an **absolute** path at build time, so a **shared** directory would let the candidate build silently repoint the baseline test binary at the candidate `solo-cli.exe`.

### 9.2 Provenance, per subject, in this order

1. **Before the build:** record the **subject commit and tree** and the **expected clean materialised subject state** under the reconciled checkout; record that the subject's target directory is **empty**.
2. **Build:** exactly **one** invocation — `cargo build -p solo-cli --tests --locked` — with `CARGO_TARGET_DIR` **exported** so children inherit it, its effective value **printed and recorded**, and the exact command, exit code, timestamps and output captured. **Baseline first; candidate only after the baseline phase is complete.**
3. **Immediately after the build:** prove the directory now holds **exactly one** `debug\deps\media_worker_host_smoke-<hash>.exe` **and** its corresponding `debug\solo-cli.exe`; record **both** absolute paths, **both** SHA-256 values, and the file sizes and timestamps; re-record the subject commit and tree and the clean subject state.
4. **Immediately before that subject's repetitions:** **re-verify both SHA-256 values.**

**Drift, absence, a second `media_worker_host_smoke-*` executable, or ambiguous identity is a stop.** **A hash alone is not native linking proof**: the proof is that these exact executables were produced by the authorised invocation in that initially empty directory under the pinned toolchain and a resolved MSVC environment. **No `rust-lld` fallback, no additional build, no stale-artefact substitution. Successful baseline linking establishes the native capability limb only and does not automatically discharge every remaining COND-B requirement.**

## 10. Repetitions (C3) — direct execution, exactly one test

**Execute the already-linked test binary directly. Never `cargo test`.**

```
& "<subject target dir>\debug\deps\media_worker_host_smoke-<hash>.exe" `
    --exact n102::n102_01_extra_inheritable_handle_is_excluded --nocapture --test-threads=1
```

**Why `cargo test` is forbidden:** any `cargo` invocation re-enters the build planner; if a fingerprint input has changed (a source mtime touched by checkout or restore, an environment variable, a differing `RUSTFLAGS`) Cargo would **recompile**, which would be an unauthorised further build. Direct execution compiles **nothing by construction**, resolves **no** `PATH` entry (the bin path is baked in at compile time), and `--test-threads=1` keeps one test process for deterministic correlation.

**Required per repetition:** the **harness's own** `running 1 test` line; the test identity line for `n102::n102_01_extra_inheritable_handle_is_excluded`; the result line (`test result: ok. 1 passed; 0 failed` or the failure); the process exit code; the start/end timestamps; the pre-repetition residue count; the captured ETW lifecycle rows for that repetition; and raw **and** ANSI-stripped logs. **A zero-match result is a FAILURE** — `running 0 tests`, or no test line with exit 0, means **the diagnostic did not execute**, and it must be recorded as a failure of that repetition and of the run, **never aggregated into a pass rate**. **A clean process exit alone is never a successful repetition.**

**Serial, one process per repetition, no retry of a failed repetition.** Repetition counts are bounded by §11 and may be **reduced** under §12; they may never exceed 20 per subject or 40 total.

## 11. Accounting (C5) and the withdrawn feasibility rationale

| Item | Position |
|---|---|
| **Frozen maxima** | baseline **≤ 20**, candidate **≤ 20**, total **≤ 40** repetitions; **1 build per subject, 2 builds maximum**; **45-minute global clock**; **zero additional expenditure**; **no concurrent full-workspace build**; **no automatic retry**; no reset, no enlargement, no reinterpretation |
| **Build slots** | An **attempted build consumes its slot regardless of outcome.** Baseline build = **build 1 of 2**; candidate build = **build 2 of 2**. A failed build is **never** a free or automatic repeat |
| **S51 diagnostic attempt 1** | Consumed **only** at the **first submission containing diagnostic evidence**. A **capability-only** return (no diagnostic evidence) leaves it **UNSPENT** |
| **M1-02 technical attempt 3** | **UNSPENT**; untouched; must not be reset or replenished |
| **Clock** | **T0 = the first diagnostic preparation command**, and **not before** C2 is CONFIRMED |

**The dispositions, stated so no return has to invent one.** A failed baseline build, ETW unavailability at the first repetition, and clock exhaustion after build 1 are each a **lawful capability-only return with attempt 1 unspent**. **Any** completed and recorded repetition means **diagnostic evidence exists**; if it is submitted, **attempt 1 is consumed** and the submission is a diagnostic submission regardless of how far the run got. **A further build beyond the remaining frozen allowance requires an explicit Owner budget decision.** EP does not enlarge, reset, recycle or reinterpret the allowance and authorises no remedy run.

**The r3 feasibility rationale is WITHDRAWN.** The r3 order justified feasibility on a **single shared** `CARGO_TARGET_DIR` letting the candidate build reuse dependency artefacts. **C1 forbids that.** With **two initially empty** directories each build pays **full dependency compilation**, so the r3 basis for fitting two builds plus up to forty repetitions into 45 minutes **no longer holds**. **Feasibility is now genuinely open and is not claimed.** It is governed at execution by measurement and by §12.

## 12. Clock checkpoints (protective, not entitlements)

| At | Must be complete | Only lawful response |
|---|---|---|
| **T+0** | C2 CONFIRMED; E-1/E-2/E-3 re-derived; entry manifest captured; `logman query -ets` clean; `PendingFileRenameOperations` recheck passed | **Do not start** |
| **T+6** | Manifest complete and digest-verified; **Phase B passed**; Phase B′ extract published | Reduce repetitions; if the gate cannot pass, **stop before any build** |
| **T+8** | Baseline materialised; collision gate passed; baseline target dir **empty** | **Stop before build 1** |
| **T+15** | Baseline build complete; both executables found and hashed; subject/tree re-recorded | **Stop** — build 1 consumed, capability-only return |
| **T+24** | All baseline repetitions complete (or deliberately reduced and recorded); baseline binaries re-verified **intact** | **Reduce**; the baseline binaries must be hashed **intact before** the candidate build |
| **T+28** | Candidate materialised; candidate target dir **empty** | **Stop before build 2** — capability-only return |
| **T+35** | Candidate build complete; both executables found and hashed; subject/tree re-recorded | **Stop** — build 2 consumed |
| **T+38** | **Last permitted repetition start** | No repetition starts after this |
| **T+40** | In-flight activity terminated; capture stopped | Terminate regardless of state |
| **T+45** | Restoration, verification and cleanup complete (E-6 order) | **Restoration always wins** |

**Before spending build 2**, at **T+24**, compute the **measured** baseline build duration and per-repetition duration and require that the remaining time covers the candidate materialisation, a candidate build of **no less** than the measured baseline duration, **at least one** candidate repetition, and a **≥ 5 minute** restoration reserve. **If it does not, first reduce the planned candidate repetitions (floor of one), then stop before the candidate build.** **Fewer than one completed repetition on either subject yields no diagnostic evidence and a capability-only disposition** — an accounting rule about whether evidence exists, **not** a claim about sufficiency. **EP invents no minimum sufficient repetition count.** **Forty repetitions are a ceiling, never a quota**, and **if the measured baseline build alone exceeds roughly fourteen minutes the two-subject objective becomes improbable**. **Empirical 45-minute feasibility has not been demonstrated and is not claimed.**

## 13. The closed list of stops (C6)

**Each of these stops diagnostic activity and returns to EP, with restoration completed first and no workaround:** **missing linker**; **toolchain drift**; **native linking failure**; **missing or ambiguous executable**; **binary identity drift**; **zero-match test execution**; **trace residue**; **ETW capture failure**; **unauthorised environmental change**; **host drift**; **clock exhaustion**; **containment failure**; **manifest integrity failure**; **restoration failure**; **unauthorised reference change**; **security or architecture escalation**; plus the stops already carried — **three consistent observable failures**, a **deterministic cause**, any **workload or repetition limit**, an applicable **security hold**, **inadequate failure capture** for the classification sought, and any need for an **unauthorised code, test, workflow or instrumentation change**. **No opportunistic workaround. No substitution. No additional build. No automatic retry. No diagnostic extension.**

## 14. Exceptional recovery — named Actor and boundaries (Owner-approved §8.2)

**The competent recovery Actor is `EX`** — a fresh session of the same role or a **different EX session** — acting under the published runbook and the published manifest. **The authority survives loss or unavailability of the original executing Actor.** It becomes active **only** if an authorised window that has begun (Phase C or later) is **interrupted or cannot complete inside the cap**. It permits **restoration, verification and cleanup only** — return to `b0541a2…`, re-apply the five deletions, restore the index bytes per §6.4(6), run the E-6 ordered verification, remove run-owned scratch and the recorded recovery-containment copies, and report — and **preserves the raw-index restoration order and the two permitted 6.4(2a) reference effects, and nothing else**. It **does not** permit further diagnostic processing, further builds, further repetitions, automatic retry, additional expenditure or new compute, and **does not** extend the cap. It **requires** the elapsed time beyond the cap, the cause and the actions to be recorded, and the deviation to be **independently assessed** before the result is relied on. **If the entry state cannot be proven, stop and report rather than improvise.**

## 15. Evidence inventory (new slot `.docs/reports/S51/ex-n102-diag-01/` only)

The EX report; **host identity** (OS build, CPU count, memory, elevation state, filesystem) with the host name **withheld**; exact **toolchain identity** (`rustc -vV`, `cargo -V`, `rustup component list`); **both subject SHAs and trees verified before and after each build**, with the expected clean materialised subject state; the **preservation manifest and its own digest**, and the **sanitised extract publication** SHA; the exact **command transcripts** with timestamps and exit codes for every build and every repetition; the **per-subject target-directory inventories** and **both executable paths with SHA-256 values** (at build and re-verified before repetitions); a **per-repetition outcome table** (index, side, start/end, exit code, harness `running 1 test` and result lines, typed error if any); **raw logs and ANSI-stripped companions**; **pre-repetition residue counts**; the **ETW lifecycle rows** per repetition (or the explicit absence with the reason and the stop); **timing and resource observations**; the **T+5/T+25 projections** and any repetition reduction with its reason; the **restoration verification transcript** in E-6 order; and **cleanup with zero-residue verification**. **No production, test, workflow, gate, contract or fixture path is touched.** **No unrelated process activity, command lines, user names or private absolute paths are published.**

## 16. Acceptance criteria (observable IDs)

- **DIAG-1** both subject SHAs and trees verified **before and after** each build, with no drift, plus the expected clean materialised subject state recorded each time (extended by **C4**).
- **DIAG-2** host, toolchain and **per-subject binary provenance** recorded, including both executable paths and both SHA-256 values per subject, and the target directory's initially-empty state (extended by **C1**/**C4**).
- **DIAG-3** exactly **one build per side**, **≤ 2 builds** total, and **≤ 40 repetitions** (≤ 20 per side), all inside the frozen maxima and the global cap, with **two distinct initially empty target directories** and **no shared directory** (extended by **C1**).
- **DIAG-4** verbatim per-repetition records with raw **and** ANSI-stripped logs.
- **DIAG-5** the prior-test-exposure limitation stated for the isolated-only phase, plus recorded per-repetition residue counts.
- **DIAG-6** ETW lifecycle evidence captured **or** its absence recorded honestly with the stop.
- **DIAG-7** reproducibility classified, and on three consistent failures or a deterministic cause the cause classified **or** the remaining uncertainty stated explicitly.
- **DIAG-8** the competent corrective route stated with **no** remediation, resolution or integration claim.
- **DIAG-9** no product, test, workflow, gate or fixture change.
- **DIAG-10** containment and zero-residue cleanup verified, including both target directories and the recovery-containment copies.
- **DIAG-11** independent REV outcome review returns **ACCEPT** or bounded rework — **and this review is where C1, C3, C4, C5 and C6 are verified in operation**.
- **DIAG-12** the seven AC4 conditions are preserved verbatim and **no attempt is reset**.
- **DIAG-13 (C3)** every repetition shows **exactly one** test executed, with a **zero-match result recorded as a failure**.
- **DIAG-14 (C2)** T0 was taken **only after** the ETW prerequisite returned and its confirmation returned **CONFIRMED**, and the entry state evidences both.

## 17. Prohibitions (in addition to the stop list)

**No `cargo test` for repetitions.** No `cargo build` beyond the two authorised, one per subject. No `cargo check`, `cargo clippy`, `cargo fmt --check`, or any compiling `rustc` or linker invocation. No `rust-lld` substitution. No subject export, no clone, no worktree, no alternate root, no `git archive`. No shared target directory and no artefact copying. No additional provider, keyword or instrumentation. No CI dispatch. No N102 reproduction outside this order's repetitions. No product, manifest, lockfile, workflow, gate, contract or fixture change. No licence acceptance. No installation, no uninstallation, no reboot, no registry edit, no `PendingFileRenameOperations` clearing. No attempt reset or replenishment. No self-review: **the outcome review is a different Actor in a fresh session**, not the EX and not the EP that authored this order.

## 18. Output, route and containment

- **Alias:** `solo-ex-n102-diag-01`. **Report slot:** `.docs/reports/S51/ex-n102-diag-01/execution-report.md`. **Run scratch:** `.temp/solo-ex-n102-diag-01/` (containing both per-subject target directories and the recovery copies), removed at Phase E with **absence verified**.
- **Publication:** **local Git only**, non-forced, isolated `GIT_INDEX_FILE`; **exactly two** publications inside the window per **6.4(2a)** (the sanitised manifest extract and the final report), plus the report's own remote readback. **No direct API or MCP publication.**
- **Route:** publish and return to **EP**, then to **independent REV outcome review** in a fresh session. On reproduction with sufficient causal evidence EP routes a **separately authorised remediation order**; on non-reproduction EP records **documented limits**. **A capability-only return is a complete outcome and must be submitted as one.**
- **Authority reminder:** **this order does not bind until both gates hold.** If either is unsatisfied at your entry, **do not begin** — report that fact and return.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
