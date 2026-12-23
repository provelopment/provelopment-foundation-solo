# REV execution report — N102-CAPGATE-01-REV-READY r1, narrow independent readiness review of the proposed COND-B conditional first-build capability gate (S51, `solo-rev-n102-capgate-01-ready`)

**Role:** REV · **Assignment:** `.docs/assignments/N102-CAPGATE-01-REV-READY.md` **r1** (subordinate to registered order `N102-DIAG-01`; register **38**, unchanged) · **Handoff:** `.docs/handoffs/HO-N102-CAPGATE-01-REV-READY.md` **r1** · **Stream:** S51 (`record_revision 8`) · **Readiness attempt:** 1 (initial) · **Workspace alias:** `solo-rev-n102-capgate-01-ready` · **Run scratch:** `.temp/solo-rev-n102-capgate-01-ready/` (removed, absence verified).

## 0. Disposition

**READY WITH CONDITIONS.**

The proposed **conditional first-build capability gate** is **lawful within the existing frozen two-build allowance** (it is **build 1 of 2**, not an extra or third build), and the **executable-production assertion is technically sound** (`cargo build -p solo-cli --tests --locked` produces both required executables, verified against the pinned subjects and the official Cargo reference). It does **not** require any **new Owner clarification** to be lawful. However, two of the eight review questions return **NOT PASS** — both are **concrete, additive sequencing safeguards** that must be folded into the authority/execution instrument **before** EP issues a conditional first-build authority, without any redesign and without exceeding the freeze. Those, plus four lesser conditions, are enumerated in §13.

**This report is a readiness disposition and confers no execution authority, no build authority, no installation authority and no diagnostic authority.** COND-B remains **undischarged**; COND-E remains **undischarged**; diagnostic execution remains **NOT AUTHORISED**.

## 1. Entry authority and independence

| Item | Observed this session | Verdict |
|---|---|---|
| Live communication tip | `origin/seaop/communication` = **`4ddd88d13742de66fd9ff017a12a83ae6db53cd1`** = dispatched COMM pin | **current, not superseded** |
| Live main | `origin/main` = **`7b36b2495cc4f4132caf25705f8d8be5d03d2611`** = dispatched MAIN | **current** |
| Local HEAD / branch | `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844` on `seaop/communication` (permanent checkout, intentionally behind the communication tip) | **matches expected** |
| Normal index SHA-256 | `05bdcc992b8b83c10d96b35f5041ba69b9487d67edcda49f951f74cd734c37d5`; **no `.git/index.lock`** | **matches expected** |
| Worktrees | **one** (`C:/Users/Sean/Documents/Provelopment/00.foundation-solo  b0541a2 [seaop/communication]`) | **one** |
| Assignment currency | `N102-CAPGATE-01-REV-READY.md` present at the tip, title **r1 — AUTHORISED**; S51 r8 `next_action` (C) states the gate is **submitted, not authorised**, and this review "must return before any conditional first-build authority can bind" | **current, not superseded** |
| Report slot | `.docs/reports/S51/rev-n102-capgate-01-ready/execution-report.md` — **absent on disk** and **absent at the entry tip** (`git cat-file -e` → non-zero) | **available, exclusively this run** |
| Competing execution | single checkout; no second worktree; no index lock | **exclusive** |
| Entry working tree | 5 tracked deletions (`D`) + 2 untracked paths (`?? .docs/reports/`, `?? .docs/state/streams/S14.yaml`) | **preserved untouched** |

**Records read** (pinned at `4ddd88d1`, read-only via `git show`/`git cat-file`, never checked out): `AGENTS.md`; `.seaop/BOOTSTRAP.md`; `.seaop/manifest.json`; `.seaop/roles/rev.md`; `.seaop/procedures/rev.md`; `.seaop/skills/{git-github,model-allocation,review-assurance,verification}/SKILL.md`; `.docs/project.md`; `.docs/execution-plan.md` **r29** §4.15 in full and §§4.14/4.15 provenance; `.docs/state/streams/S51.yaml` **record_revision 8**; assignment **r1**; handoff **r1**; `.docs/assignments/N102-DIAG-01-EX.md` **r3**; `.docs/assignments/N102-INSTALL-01-EX.md` **r5**; `.docs/reports/S51/ep-n102-final-gates/execution-report.md` §10; `.docs/reports/S51/ep-n102-execution-gates/execution-report.md`; and the pinned subject blobs (§4). **Independence:** this session is independent of the EP r29 session that produced plan §4.15 and of the EP r28 session that produced the original proposal; EP's analysis was treated as **claims to test**, not evidence.

## 2. Framework and model observability

**Framework:** `.seaop/manifest.json` `version 0.9-pilot`, **32 entries**; **32/32 SHA-256 match on raw Git bytes** at `4ddd88d1` (`git cat-file blob <tip>:<path>` → file → SHA-256), **0 mismatched, 0 missing**. Manifest consistency is not authority.

**Model:** dispatched `MODEL RECOMMENDED: deepseek-v4.1-flash` (model-allocation skill default `deepseek-v4.1-flash:1214-cloud`). **Serving model, provider, catalogue tag, account entitlement and credit state are NOT observable from this session and none is claimed.** No paid processing, no silent provider fallback. Per G09 the non-observability is disclosed rather than asserted.

## 3. Latest installation publication context (used as host context only)

The current communication tip `4ddd88d1` is EX's Phase I installation report (`parent ed39e79`, `tree f8b9a453…`, report blob `e275a498…`, one added path `.docs/reports/S51/ex-n102-install-01/execution-report.md`, **+388/−0**). Reported outcome **INSTALLATION COMPLETE — PRESENCE CHECKS PASSED**; MSVC v143 `14.44.35207`, Windows SDK `10.0.26100.0`, Rust `1.99.1 x86_64-pc-windows-msvc` unchanged; no build, repetition, attempt or diagnostic clock consumed. **Used as current host context only.** I do **not** re-open G-3b/G-5, the installation order or licensing; formal installation consumption remains EP's responsibility. Crucially, that report **itself states** presence is not capability and COND-B is undischarged — which is the premise of this review.

## 4. Verified pinned technical subjects (independent re-derivation)

| Fact | Value | Source |
|---|---|---|
| Baseline commit / tree | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` / **`6ba6d6b5447624e006340540ff59856074e23fe5`** | `git rev-parse` — **matches expected** |
| Candidate commit / tree | `1f33e5fc330a5cb8818425b3394a88c3036fbae3` / **`b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a`** | `git rev-parse` — **matches expected** |
| Base is ancestor of candidate | yes (`git merge-base --is-ancestor` exit 0) | **confirmed** |
| Cumulative delta `cbfc2ffe..1f33e5fc` | **exactly two added test files**, +2,341/−0: `A crates/solo-adapters/tests/publication_artefact_framing.rs` (1,313), `A crates/solo-cli/tests/publication_artefact_payload_framing.rs` (1,028) | `git diff --name-status`/`--stat` — **matches expected** |
| `crates/solo-cli/tests/media_worker_host_smoke.rs` blob | **`f1b488181f424a0225e0981d2c83df8224a753d7` at BOTH subjects** | `git rev-parse` — **matches expected** |
| `crates/solo-cli/Cargo.toml` | identical blob `9debd550…` at both subjects | `git rev-parse` |
| `rust-toolchain.toml` | `channel = "1.99.1"`, `components = ["rustfmt","clippy"]` | read |

**Source inspection (read-only, no execution):**
- `crates/solo-cli/Cargo.toml`: **single** `[[bin]] name="solo-cli" path="src/main.rs"` (lines 10–12), **no `required-features`**; **one explicit** `[[test]] name="check-architecture" path="tests/check_architecture.rs" harness=false` (lines 31–34). Every other file under `crates/solo-cli/tests/` is an auto-discovered integration-test target (thus `media_worker_host_smoke` is an auto-discovered integration test, `test=true` by default).
- `crates/solo-cli/tests/media_worker_host_smoke.rs`: module doc (line 4) states every case launches the compiled `solo-cli` binary via `CARGO_BIN_EXE_solo-cli` and **no case searches `PATH`**; line 19 `const BIN: &str = env!("CARGO_BIN_EXE_solo-cli");`; `#[cfg(windows)] mod n102 {` at lines **3188–3189**; `use super::BIN;` (line 3198); `#[test] fn n102_01_extra_inheritable_handle_is_excluded()` at line **3218**; the child is launched through `run_n102_event_probe_v1(Path::new(BIN), …)` (line 3236) — i.e. the **same** `solo-cli` binary, **no separate worker executable**.
- `crates/solo-cli/src/main.rs`: the reserved internal mode `--internal-media-host-probe-v1 <parent|child>` documented at lines 12–15 and dispatched **before** the public adapter at line **131** (`if let Some(report) = run_internal_media_host_probe_v1(&arguments) { return ExitCode::from(emit_internal_probe(…)); }`). One binary, one reserved mode. **Confirmed.**

## 5. CG-1 — Lawfulness of conditional first-build authority — **PASS**

**Evidence.** The Owner-approved frozen budget (DIAG-01-EX r3 §9, "approve-40-reps-2-builds-45-min-global-zero-spend") authorises **two builds total, one per subject**, and the diagnostic consumes "the one authorised build per subject (`cargo build -p solo-cli --tests --locked`; two maximum)". The proposed gate is **the baseline's single authorised build — build 1 of the two** (plan §4.15(a)/(c); §10 table "Attempt accounting"). It adds **no** build, **no** spend, **no** clock, **no** repetition; it reorders the already-authorised baseline build to occur first and serve double duty as capability proof and as the diagnostic's baseline build.

**Reasoning.** The circularity (COND-B needs native linking; linking needs a build; the build needs authority) is broken **without enlarging authority** because the build in question is **already inside the approved allowance**; only its **sequencing/purpose** changes. Therefore the arrangement needs **no new Owner clarification to be lawful**: it stays inside the existing 2-build authorisation, which does not restrict the builds' purpose. Independent EP authority **plus** this readiness review **plus** a recorded workspace route (COND-E) are sufficient to bind it. **Stated plainly: Owner clarification is NOT required for the arrangement's lawfulness; no new Owner question is added** (consistent with plan §4.15 line 880).

**Material limitation (binds CG-1 to CG-7).** This lawfulness depends on the gate build being **reused** by the same run as the diagnostic baseline build. If the gate were a **separate** run, its run-owned artifacts are deleted at run end (G05), forcing a **baseline rebuild** at the diagnostic — a **third build**, outside the freeze. Hence the gate **must** be same-run with the diagnostic, which is why the CG-7 condition (§11) is also a condition on CG-1's lawfulness.

## 6. CG-2 — Required executable production — **PASS**

**Assertion under test.** `cargo build -p solo-cli --tests --locked` produces **both** `target\debug\solo-cli.exe` **and** the `media_worker_host_smoke-<hash>.exe` integration-test executable, and **no separate worker binary exists**.

**Independent verification (Cargo reference, retrieved this session):**
- Cargo Book, *cargo build → Target Selection*: **"Binary targets are automatically built if there is an integration test or benchmark being selected to build. This allows an integration test to execute the binary… The CARGO_BIN_EXE_<name> environment variable is set when the integration test is built and run…"**
- Cargo Book, *--tests*: **"Build all targets that have the test = true manifest flag set. By default this includes the library and binaries built as unittests, and integration tests."**
- Cargo Book, *CARGO_BIN_EXE_<name>*: **"…Binaries are automatically built when the test is built, unless the binary has required features that are not enabled."**

**Reasoning.** `media_worker_host_smoke` is an auto-discovered integration test (`test=true`); `--tests` selects it; its `env!("CARGO_BIN_EXE_solo-cli")` reference causes Cargo to build the single `[[bin]] solo-cli` **and set the env var**. The one documented caveat ("unless the binary has required features that are not enabled") is **moot**: the `[[bin]]` declares **no `required-features`** (verified in `Cargo.toml`). No separate worker binary exists (the "confined child" is `solo-cli.exe --internal-media-host-probe-v1`, the same binary). The two required artifacts are `target\debug\solo-cli.exe` (the `CARGO_BIN_EXE` target) and `target\debug\deps\media_worker_host_smoke-<hash>.exe`.

**On "a more precise single-invocation target selection".** Not required: `--tests` already implies the bin build for the selected integration test, and `--bins --tests` would be an equally single build but no more correct. **Note (not a defect):** `--tests` also compiles the explicit `check-architecture` harness and the crate's unit-test/`--test` binaries; these are harmless byproducts of the **one** build command and do not affect the two required artifacts.

**Fail-closed sufficiency.** Requiring **both** paths **and both** SHA-256, with **absence of either = gate failure consuming the build slot and no second build**, is **sufficient** — provided the provenance binding in CG-3 is present. **PASS.**

## 7. CG-3 — Native linking proof — **PASS (with a provenance-binding condition)**

**What successful production of both executables establishes.** A successful `cargo build -p solo-cli --tests --locked` under the pinned `rustc 1.99.1 / x86_64-pc-windows-msvc`, inside a `vcvars64.bat` environment whose `link.exe`/`cl.exe` resolve to the installed MSVC v143 `14.44.35207`, proves that `rustc` invoked a **native MSVC linker** and it **succeeded** for both the binary and the test harness. Tool presence is thereby **converted into demonstrated native compile-and-link capability — and only that**. The plan's pre-build evidence enumerates `where.exe link.exe`/`cl.exe`, the `WindowsSdkDir`/`WindowsSDKVersion`/`INCLUDE`/`LIB` environment, `rustc -vV`/`cargo -V`, `logman query -ets` residue and a **run-owned, initially empty** `CARGO_TARGET_DIR` (which prevents stale/unrelated binary substitution for that build).

**What it does NOT prove.** It does **not** prove correct diagnostic behaviour (that is the diagnostic's separate concern, COND-E/repetitions/ETW); a hash alone does not prove *how* the binary was produced; and it does **not** discharge COND-B by itself. **Presence/installation evidence remains insufficient** (the EX installation report explicitly states presence ≠ capability; INSTALL r5: "Installation success alone does not authorise the diagnostic, does not discharge COND-B").

**Provenance-binding gap (minimum condition).** To bind the produced binaries to the **baseline subject** within the same run-owned evidence, the gate must record the **exact baseline commit/tree and clean subject state immediately before and after the build** (consistent with DIAG-1's before/after subject verification). The plan's pre-build list (§4.15(b)) covers host/toolchain/linker/residue/target-dir but does **not** explicitly enumerate subject commit/tree capture. This is a **binding condition** (§13 C4), not a redesign. With it, the evidential connection "authorised build → subject → resulting binaries" is sound. **PASS.**

## 8. CG-4 — Prevention of implicit additional builds — **NOT PASS (as currently specified)**

**The invocation under test.** Direct execution of the **already-linked** test binary —
`& "<CARGO_TARGET_DIR>\debug\deps\media_worker_host_smoke-<hash>.exe" --exact n102::n102_01_extra_inheritable_handle_is_excluded --nocapture --test-threads=1` — **never** `cargo test`.

**Exact test-name verification (PASS sub-point).** The module is `#[cfg(windows)] mod n102` (line 3189); the test is `#[test] fn n102_01_extra_inheritable_handle_is_excluded()` (line 3218). The libtest path is therefore exactly **`n102::n102_01_extra_inheritable_handle_is_excluded`** — the plan's `--exact` filter is correct.

**No-implicit-build mechanism (PASS sub-point).** Executing the linked libtest harness compiles nothing by construction, resolves no `PATH` entry (the bin path is baked in at compile time), and `--test-threads=1` keeps one test process. No Cargo fingerprint evaluation occurs. `cargo` is not re-entered.

**DEFECT — cross-subject binary invalidation in a shared target dir (the assigned crux).** `env!("CARGO_BIN_EXE_solo-cli")` bakes an **absolute** path (`<CARGO_TARGET_DIR>\debug\solo-cli.exe`) into the **baseline** test binary **at baseline-build time**. If the **candidate** build (build 2) writes into the **same** `CARGO_TARGET_DIR`, it **overwrites** `debug\solo-cli.exe` with the **candidate** binary (and may overwrite the identically-hashed test executable). Thereafter the baseline test binary would spawn the **candidate** `solo-cli.exe` — wrong subject — unless the baseline repetitions are already fully complete. The plan's safeguard ("provenance re-verified immediately before each subject's repetitions; drift is a **stop**") would **detect** this and **halt**, but a safeguard that reliably halts the diagnostic does **not enable** the two-subject objective; the plan does not state the sequencing or containment that avoids the drift. Also, the plan's claim "an initially empty `CARGO_TARGET_DIR` guarantees **exactly one** `media_worker_host_smoke-*.exe`" is true for **one** build only; across two builds in one dir it is not.

**Minimum correction (stays within two builds; no extra build, no subject export).** Specify **either** (A) **two distinct run-owned, initially-empty `CARGO_TARGET_DIR`s — one per subject** — so each subject's baked `CARGO_BIN_EXE` path and test binary remain that subject's throughout (and "exactly one test exe" holds per dir); **or** (B) an **explicit sequence** proving **all** baseline repetitions complete and the baseline binaries hashed **while intact**, before the candidate build, with a demonstration that the baseline test binary's baked path never resolves to the candidate `solo-cli.exe`. **Option A is the recommended robust form.** Additionally, repetition evidence must show the harness ran **exactly one** test (§13 C3). **NOT PASS** as written.

## 9. CG-5 — Attempt accounting — **PASS**

**Governing rule (verified).** AGENTS.md decision rule 2: "EX takes authorised work in-progress and submits for review… **Attempt 1 is initial; increment for each corrective submission on the same objective**." An attempt is therefore consumed by a **submission**, not by a start. DIAG-01-EX r3 §9/§19: this is **S51 diagnostic attempt 1**; it consumes **no** M1-02 technical attempt (M1-02 technical attempt 3 unspent and must not be reset); **"anything that compiles consumes the build budget"**; "two things consume the frozen budget: the one authorised build per subject… and the single-test repetitions."

**Assessment of EP's claims.**
- "Diagnostic attempt 1 is consumed only at the first submission containing diagnostic evidence" — **supported** by decision rule 2.
- "A capability-only return leaves the diagnostic attempt unspent" — **supported**: a capability-only return submits **no** diagnostic evidence, so no diagnostic attempt is consumed.
- "A failed capability gate consumes one build slot but not necessarily a diagnostic attempt" — **supported**: the build compiles (build slot consumed) but produces no submitted diagnostic evidence (attempt unspent).

**Correct accounting if the first build fails before any repetition:** **build 1 consumed**, clock partially consumed, **diagnostic attempt 1 UNSPENT**, capability return. The distinctions are honoured: **readiness attempt** (this review, attempt 1) ≠ **diagnostic attempt** (S51 attempt 1) ≠ **technical corrective attempt** (M1-02 attempt 3, untouched) ≠ **build-slot** (one of 2) ≠ **execution-window** (the 45-min clock) ≠ **evidence submission** (the trigger for attempt consumption). A failed build is **not** a free/automatic repeat: the slot is gone. **PASS.**

## 10. CG-6 — Frozen budget and global clock — **PASS (with a material feasibility limitation)**

**Verified compliance.** The gate is **build 1 of 2, one build per subject** (not a third build). All frozen maxima are respected: ≤ 20 repetitions/subject, ≤ 40 total, **2 builds max**, 45-min global wall-clock covering preparation, both builds, all repetitions, trace capture and cleanup, **zero additional spend**, **no concurrent full-workspace build**, **no automatic retry**. Because the build draws on the frozen allowance, the plan places the gate **inside** the 45-min clock with **T0 at the gate's first preparation command**, **no new repetition after T+38**, in-flight termination by **T+40**, cleanup within **T+40–T+45** (plan §4.15(g)/(h); §10 "Global clock accounting"). T0 is correctly pinned to the **first preparation command**, not the first repetition/compiler invocation.

**Failure consequence (correctly disclosed).** If build 1 fails, only build 2 remains, which **cannot** cover one build per subject across two subjects → the two-subject objective is **infeasible** under the freeze → recovery requires **explicit Owner authority to enlarge the frozen budget** and must **never** be an automatic retry (plan §4.15 consequence (i)). No budget reset is claimed or implied.

**Material feasibility limitation.** A **single** 45-minute window that must contain the gate build **plus** (on success, same run) subject materialisation (COND-E), the candidate build, up to **forty** ETW-captured repetitions, and restoration/cleanup is **plausibly infeasible**; the plan honestly states **"Feasibility is not claimed."** For readiness this is a **disclosed limitation, not a silent defect**, but it is material: **clock exhaustion after build 1 has the same practical consequence as a gate failure** — build 1 spent, artifacts deleted at run end (G05), and only one build left, making the diagnostic infeasible without Owner enlargement. The authority/execution instrument must therefore make explicit that **clock exhaustion after build 1 is a lawful capability return with attempt 1 unspent and re-attempt requires Owner enlargement** (§13 C5). This is a limitation, not a reason to fail the accounting. **PASS.**

## 11. CG-7 — Capture and workspace prerequisites — **NOT PASS (sequencing protection)**

**Dependency characterisation (correct — PASS sub-points).**
- The **first build requires no ETW capture privilege**; capture remains a precondition of **repetitions**, not of the gate. **Correct.**
- The **gate cannot execute without COND-E**: the baseline `cbfc2ffe…` is **not** the permanent checkout's HEAD (`b0541a2…` on `seaop/communication`); the archive export is **refused and binding**; no clone, worktree or alternate root is authorised; so building the baseline requires checkout switching / controlled reconciliation (COND-E) **and** a recorded workspace route. **Correct.**
- A **permanent-checkout-only capability build** (building the checkout's own tree instead of a diagnostic subject) would fall **outside** the two-subject freeze and would be a build with its **own** authority requirement; EP identifies but does **not** take it. **I agree it must not be taken without separate authority.**

**DEFECT — the sequencing does not protect build 1 from stranding.** The plan places the gate **inside** the diagnostic clock with **T0 at the gate's first preparation command** and states "the build slot is consumed whether or not it succeeds" and "no repetitions before the applicable capability **and** capture gates hold." Combined with **G05** (run-owned scratch/`CARGO_TARGET_DIR` is removed at run end), this creates a real exposure: if T0 is taken and build 1 runs **before operational ETW capture capability is demonstrated**, and ETW then proves unavailable, the run must stop before repetitions, the baseline artifacts are deleted at run end, build 1 is gone, and only one build remains → the diagnostic is infeasible and only an Owner budget enlargement can recover it. In other words the ordering as written can **consume the baseline build slot while a known mandatory capture prerequisite remains unavailable** — exactly the risk the assignment asks me to test.

**Minimum correction.** Gate **T0 (and therefore the baseline build)** on **demonstrated operational ETW capture capability (COND-D operational)** **and** a **recorded workspace route (COND-E)**. Because G05 deletes run-owned artifacts at run end and a separate capability run would force a third build (§5), the baseline build must occur **inside a run that can actually reach repetitions**. **NOT PASS** as written; the two dependency statements themselves are correct.

## 12. CG-8 — Failure and recovery boundaries — **PASS (with a completeness condition)**

**Verified stop-and-return coverage.** A **missing `link.exe`**, a **native linking failure**, **toolchain-version drift**, a **missing required executable**, and **ambiguous executable identity** are each a **stop and return to EP** (plan §4.15(e); §10 "Failure stop"): the build slot is **consumed whether or not the build succeeds**; **no workaround, no substitution** (`rust-lld.exe` is expressly **not** an approved substitute); **no automatic retry**; **no third build, ever**; **no repetitions** before the capability and capture gates hold. **Trace residue** is a pre-check (`logman query -ets`) and residue is a stop. **Unauthorised environmental change** is a stop. **Containment failure** and **restoration/integrity failure** fall under the general stop rule and G05/G10. **Recovery authority** remains the approved **exceptional recovery under §8.2** — **restoration-only, not diagnostic extension** — reserved, subject to formal recording and a separate reviewed execution instrument; EP does **not** perform recovery. A failed gate does **not** spend the diagnostic attempt (CG-5). **PASS.**

**Completeness condition.** The execution instrument should **explicitly enumerate** as stops: **clock exhaustion**, **containment failure**, and **restoration/integrity failure** (currently implicit via the frozen clock caps and G05/G10). Minor addition (§13 C6).

## 13. Overall readiness disposition — READY WITH CONDITIONS

The arrangement is **lawful** (CG-1) and **technically sound** in its executable-production assertion (CG-2) and native-linking proof (CG-3). Two questions return **NOT PASS** as currently written — **CG-4** (cross-subject binary invalidation in a shared target dir) and **CG-7** (build-1 stranding if ETW is not ready at T0) — and both are resolved by **concrete, additive safeguards** that keep the freeze intact and require **no redesign**. Therefore: **READY WITH CONDITIONS.** **Conditional readiness is not accepted work and confers no execution authority.**

**Conditions to be satisfied BEFORE EP issues a conditional first-build authority** (amend the authority/execution instrument; each is concrete and checkable):

- **C1 (CG-4).** Specify **per-subject distinct run-owned, initially-empty `CARGO_TARGET_DIR`s** (one for the baseline/build-1, one for the candidate/build-2), **or** an explicit sequence proving all baseline repetitions complete and baseline binaries hashed **while intact** before the candidate build, with a demonstration that the baseline test binary's baked `CARGO_BIN_EXE` path never resolves to the candidate `solo-cli.exe`. Still exactly one build per subject, two total.
- **C2 (CG-7).** Do **not** start the gate clock (T0) / consume build 1 until **operational ETW capture capability (COND-D operational)** is demonstrated **and** a **recorded workspace route (COND-E)** exists, so build 1 is only ever taken inside a run that can reach repetitions (G05 deletes artifacts at run end).
- **C3 (CG-4).** Repetition evidence must show the harness executed **exactly one** test (e.g. `running 1 test` / `1 passed`); a **zero-match** success must be treated as failure, not a pass.
- **C4 (CG-3).** Record the exact **baseline commit/tree and clean subject state immediately before and after the build** in the gate's own evidence (consistent with DIAG-1).
- **C5 (CG-6/CG-7).** State explicitly that **clock exhaustion after build 1**, or **ETW unavailability after build 1**, is a **lawful capability return with attempt 1 unspent**, and that any re-attempt requires **explicit Owner budget enlargement** (no reset, no retry).
- **C6 (CG-8).** Explicitly enumerate **clock exhaustion**, **containment failure** and **restoration/integrity failure** as stop-and-return conditions in the execution instrument.

**Execution-time conditions** (cannot be satisfied before authority; verified at execution): measured host identity and `rustc 1.99.1`/`cargo 1.99.1` unchanged; `link.exe`/`cl.exe` resolve under `vcvars64.bat`; `logman query -ets` shows no residue; each per-subject target dir empty at its build; exactly one `media_worker_host_smoke-*.exe` per dir; both SHA-256 recorded and failing-closed on absence; subject commit/tree == baseline before/after; ETW session starts/ends cleanly for repetitions; per-subject binary identity re-verified immediately before that subject's repetitions (drift = stop); restoration/cleanup per G05/G10.

## 14. Genuinely required Owner clarification

**None for the arrangement's lawfulness.** The gate stays inside the Owner-approved **two-build** frozen budget and adds no spend, clock or repetition, so **no new Owner question is added** (consistent with plan §4.15 line 880). The only Owner-reserved decisions are **pre-existing**: the **workspace route A/B/C** (COND-E) and, **contingently**, **budget enlargement if the gate or the clock fails**. The conditional host re-determination remains available only if the Owner intends a different host. EP's r29 omission of formal recording of the workspace and recovery approvals is a repository-recording task for EP's next consumption session (Owner approval is explicit; I do not amend the authority record).

## 15. Preserved authority and attempt accounting

Preserved unchanged and **not** disturbed by this review: actual reconciliation **NOT AUTHORISED**; **E-1 to E-8** unsatisfied; **C-1** discharged, **C-2/C-3** outstanding and unauthorised; **COND-B undischarged**; **COND-E undischarged**; **operational ETW capability pending**, no typed-error-only fallback; **Phase I installation AUTHORISED under G-5** (not by this review), completed, awaiting EP consumption; **diagnostic execution NOT AUTHORISED**; frozen budget unchanged; all seven binding **AC4** conditions; **S51 diagnostic attempt 1 UNSPENT**; **M1-02 technical attempt 3 UNSPENT**; **M1-02 integration held**; **register 38**; **NF-05** open, **F1–F6** and scanner currency live; **D-PIN-01/S50** and **D-1** unmodified; model-framework governance open; **D-Target and release Owner-reserved**. **This review consumes no S51 diagnostic attempt and no M1-02 technical attempt; its own readiness attempt is 1 (initial).**

## 16. Workspace preservation, containment and cleanup

**Preserved and re-verified before publication:** `HEAD` `b0541a2…` unchanged; local `refs/heads/seaop/communication` `b0541a2…` **did not move**; `.git/index` SHA-256 `05bdcc99…C37D5` **unchanged, never written**; **one** worktree; **no** index lock; the same **5 tracked deletions** and the **2 untracked paths** (`?? .docs/reports/`, `?? .docs/state/streams/S14.yaml`) preserved byte-for-byte (including the on-disk EX Phase P report). **No checkout switch, restore, stash, reset, clean, clone, worktree, `git archive`, source export, build, test, lint, scan, CI, ETW, installation, elevation or licence acceptance occurred.**

**Scratch:** all intermediate materialisations were held only in run-owned `.temp/solo-rev-n102-capgate-01-ready/`; **no operating-system temporary directory was used** (a stray `mhash.bin` was checked for and confirmed absent). The run-owned scratch is removed at the end of this run with absence verified and reported in the Owner return (a commit cannot attest its own subsequent cleanup).

## 17. Publication method (this file cannot attest its own publication)

Local Git only, **non-forced**, with an **isolated `GIT_INDEX_FILE`** outside `.git/index`: report authored **UTF-8 without BOM, LF-only, newline-terminated**, byte-verified; blob written with `git hash-object -w --no-filters`; isolated index seeded from the **live tip `4ddd88d1`** tree; the **single** report path added with `git update-index --add --cacheinfo`; tree via `git write-tree`; commit via `git commit-tree` with **parent `4ddd88d1`**; pushed non-forced to `refs/heads/seaop/communication`; `GIT_INDEX_FILE` unset before any normal status check. **Expected changed-path inventory: exactly ONE added path** — `.docs/reports/S51/rev-n102-capgate-01-ready/execution-report.md`; **0 modified, 0 deleted**. **Expected reference effect:** remote `refs/heads/seaop/communication` and local `refs/remotes/origin/seaop/communication` advance to the publication commit; `refs/heads/seaop/communication` and `HEAD` do not move; no tag/branch/worktree/other change. **No direct API or MCP publication.** The resulting commit/tree/blob identity and remote readback are reported in the Owner return.

## 18. Limitations (all disclosed)

- **Observed:** entry tip, refs, index, worktrees, status, framework hashes, subject trees/blobs, the four source files, Cargo reference wording, S51/DIAG/INSTALL/plan/assignment/handoff records, and the entry/exit workspace state.
- **Supplied, not re-observed:** the installation report's host measurements (accepted as current host context only, not re-adjudicated); the Owner licensing/approval facts (Owner-authoritative; EP records them).
- **Not established and not claimed:** actual native compile-and-link capability (no build was run — a readiness review that compiles is out of scope); operational ETW capability; any diagnostic outcome; the empirical feasibility of the full diagnostic within one 45-minute window.
- **Independence:** independent of the EP r29/r28 proposing sessions; EP's analysis was treated as claims tested against Git bytes and the Cargo reference.

*End of report — disposition **READY WITH CONDITIONS**: CG-1 PASS, CG-2 PASS, CG-3 PASS (condition C4), CG-4 NOT PASS (conditions C1, C3), CG-5 PASS, CG-6 PASS (limitation, condition C5), CG-7 NOT PASS (condition C2, C5), CG-8 PASS (condition C6). The arrangement is lawful within the frozen two-build allowance and needs no new Owner clarification; six concrete, additive conditions must be folded into the authority/execution instrument before any conditional first-build authority binds. No build, test, lint, scan, CI, ETW, installation, elevation, licence acceptance, checkout switch, restore, stash, reset, clean, clone, worktree, export, reconciliation, integration, deployment or release occurred. Register 38. COND-B and COND-E undischarged.*
