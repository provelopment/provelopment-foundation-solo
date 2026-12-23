# Assignment N102-CAPGATE-01-REV-READY r1 — AUTHORISED (narrow independent readiness review of the proposed COND-B conditional first-build capability gate; documentation and read-only only)

- **Role / class / milestone / stream:** REV / readiness review (documentation and read-only inspection) / `N102-DIAG-01` readiness condition **COND-B** / **S51**.
- **Subordinate assignment.** This is a **subordinate** assignment under the registered order `N102-DIAG-01`. It is **not** an additional work order, the **remaining-work register stays at 38**, and no new candidate branch, base SHA or target ref is created.
- **Authorised now.** This review is **AUTHORISED and executable now** as a documentation-only and read-only act. It confers **no** execution authority on anyone and **no** build authority of any kind.

## 1. What you are reviewing, and what you are NOT reviewing

**Subject.** The **proposed** COND-B conditional first-build capability gate, exactly as stated in:
- `.docs/execution-plan.md` at the entry revision, section **4.15**, in the paragraphs *"First-build capability arrangement — the executable analysis the Owner required"*, *"The exact build and the no-build invocation mechanism"*, *"Attempt and clock accounting, stated precisely"* and *"Two consequences disclosed, because they are material"*; and
- the r28 proposal it supersedes in form (`.docs/reports/S51/ep-n102-final-gates/execution-report.md` section 10), which remains the provenance of the original five-element proposal.

**Purpose.** The arrangement changes the **sequencing** of an existing diagnostic prerequisite: it converts the baseline's single authorised build into a **conditional capability gate** that both proves native compile-and-link capability and serves as the diagnostic's baseline build. Because it is a sequencing change carrying a conditional build authority, it requires **independent readiness** before it can bind.

**Explicitly OUT OF SCOPE — do not reopen, re-adjudicate or re-review:**
- The **accepted controlled-reconciliation design** and its Owner decision instrument (`.docs/reports/S51/ep-n102-readiness-completion/execution-report.md`, §§6–8, blob `b50adb606ec9785380040261c2ea04433113239f`). Its readiness is **independently CONFIRMED** by `.docs/reports/S51/rev-n102-ctrl-recon-confirm-02/execution-report.md`. **Do not commission or perform any further review of it.**
- Any **previously completed** readiness criterion, including **RC-1 to RC-10**, **P-1 to P-7**, **E-1 to E-8**, **RCF2-1 to RCF2-6**, and the diagnostic readiness criteria (**DIAG-1 to DIAG-12**).
- The **installation order** `N102-INSTALL-01-EX` r5 and the **G-5** authorisation. Installation is settled; do not re-adjudicate it.
- The **licensing determination** and **G-3b**, which EP has discharged on the explicit Owner return (plan section 4.15). You may record a disagreement, but you are not asked to re-litigate it.
- The **frozen budget's values**. You review **compliance with** the freeze, not whether the freeze is correctly sized.
## 2. The eight bounded review questions — and nothing else

Give an explicit **PASS / NOT PASS / NOT APPLICABLE** verdict for each, with reasoning and exact citations.

**CG-1 — Lawfulness of conditional first-build authority.** Is it lawful under SEAOP and existing Owner authority for EP to authorise **one** build whose purpose is to prove capability, given that installation alone cannot discharge COND-B and that COND-B is a stated precondition of the diagnostic? Address specifically whether this needs an explicit **Owner** clarification or whether **independent EP authority plus this review** is sufficient, and say so plainly. **If you conclude Owner authority is required, state the exact question the Owner must answer and why existing authority does not settle it.**

**CG-2 — Required executable production.** The proposal asserts that `cargo build -p solo-cli --tests --locked` produces **both** required executables and that **no separate worker binary exists**. Verify this against the pinned subjects and state whether the assertion is sound, including the dependency logic by which the `[[bin]]` target is built when `--tests` is selected and `env!("CARGO_BIN_EXE_solo-cli")` is referenced. **If you find the assertion unsound, state exactly what is missing and what lawful alternative exists that does not add a build.** EP has made the gate **fail-closed** (both paths and both SHA-256 values must be verified; absence is a gate failure); assess whether that protection is sufficient.

**CG-3 — Native linking proof.** Does producing and hashing `solo-cli.exe` and the `media_worker_host_smoke-*.exe` test binary actually demonstrate **native compile-and-link capability**, and does it convert tool presence into demonstrated capability **without overclaiming**? State what it does **not** prove. Confirm that this still does **not** discharge COND-B by itself and that presence is never reported as capability.

**CG-4 — No implicit additional builds.** Assess the proposed repetition mechanism — direct execution of the already-linked test binary at `--exact n102::n102_01_extra_inheritable_handle_is_excluded --nocapture --test-threads=1`, **never** `cargo test` — and whether it genuinely prevents any implicit Cargo build, including under changed fingerprints (source mtimes touched by checkout or restore, environment variables, `RUSTFLAGS`). Identify any residual route by which an unauthorised second compile could occur, and the minimum additional safeguard if one exists.

**CG-5 — Attempt accounting.** Verify the claim that the gate build consumes **no** S51 diagnostic attempt, that **diagnostic attempt 1 is consumed only at the first submission containing diagnostic evidence**, and that **M1-02 technical attempt 3** is untouched. Confirm that a **capability-only** return leaves attempt 1 **unspent**, or state the correct accounting.

**CG-6 — Frozen budget compliance.** Verify that the gate build is **build 1 of the two** (not an extra build, not a third build), that all frozen maxima are respected, and that the clock treatment is correct: because the build draws on the frozen allowance, the gate sits **inside** the 45-minute global clock with **T0 at the gate's first preparation command**, with no new repetition after **T+38**, in-flight termination at **T+40**, and cleanup within **T+40–T+45**. **Assess and state whether the disclosed consequence is acceptable**: a failed gate consumes half the build allowance and makes the two-subject diagnostic infeasible under the current freeze, so recovery would require **Owner authority to enlarge the budget** and must never be an automatic retry.

**CG-7 — Capture and workspace prerequisites.** Verify the two disclosed dependencies: **(a)** the gate needs **no** ETW capture privilege (capture remains a precondition of **repetitions**, not of the gate); and **(b)** the gate **cannot execute without COND-E**, because the baseline `cbfc2ffe…` is not the permanent checkout's HEAD (`b0541a2…` on `seaop/communication`), the archive export is **refused and binding**, and no clone, worktree or alternate root is authorised — so a recorded workspace route is a prerequisite of **COND-B** as well as of the diagnostic. **State whether that dependency is correctly characterised, and whether it was lawful for EP to surface it rather than obscure it.** EP has identified but **not** proposed a permanent-checkout-only capability build, on the ground that it would be a build outside the two-subject freeze; say whether you agree it must not be taken without separate authority.

**CG-8 — Failure and recovery boundaries.** Verify that a linker failure, a missing `link.exe`, toolchain-version drift, trace residue, an unauthorised environmental change, or a missing required executable are each a **stop and return to EP**; that the build slot is **consumed whether or not the build succeeds**; that **no workaround, substitution or `rust-lld` fallback** is permitted; and that **no automatic retry** exists. Confirm that recovery authority is correctly reserved and that the diagnostic's own attempt is not spent by a failed gate.
## 3. Pinned inputs you must retrieve and verify yourself

- `.docs/execution-plan.md` at your entry revision — section **4.15** in particular.
- `crates/solo-cli/Cargo.toml` at **`cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`** — the single `[[bin]]` and the explicit `[[test]]`.
- `crates/solo-cli/tests/media_worker_host_smoke.rs` at **`cbfc2ffe…`** — expect blob **`f1b488181f424a0225e0981d2c83df8224a753d7`**, **identical at both subjects**. Read line **19** (`const BIN: &str = env!("CARGO_BIN_EXE_solo-cli");`), the module comment at line **4**, the `#[cfg(windows)] mod n102` block starting near line **3188**, and `fn n102_01_extra_inheritable_handle_is_excluded` at line **3218**.
- `crates/solo-cli/src/main.rs` at **`cbfc2ffe…`** — the reserved `--internal-media-host-probe-v1` dispatch, lines **13–17**.
- `rust-toolchain.toml` at **`cbfc2ffe…`** — channel **1.99.1**.
- Subjects: baseline `solo-wo-118-avif-v4-r01@cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (tree `6ba6d6b5447624e006340540ff59856074e23fe5`); candidate `solo-wo-m1-02-r01@1f33e5fc330a5cb8818425b3394a88c3036fbae3` (tree `b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a`). The cumulative delta is exactly two added test files.
- `.docs/assignments/N102-DIAG-01-EX.md` **r3**, for the frozen budget, the lawful non-building capability verification and the existing build accounting.
- `.docs/assignments/N102-INSTALL-01-EX.md` **r5**, for what installation does and does not prove.

**Verify independently. Do not adopt EP's figures on trust**; where your measurement differs, report the difference.

## 4. Authority you may and may not exercise

**You may:** read this repository and its Git objects; use run-owned scratch under `.temp/`; publish **one** report by local Git.

**You may not:** perform any checkout, checkout switching, `git restore`, stash, reset, clean, clone, worktree, `git archive`, source export or workspace reconciliation; run any installer download, installation, elevation or licence acceptance; run **any** `cargo build`, `cargo check`, `cargo test`, `cargo clippy`, `cargo fmt --check`, compiling `rustc` invocation or linker invocation; start any ETW session; dispatch any CI run; modify any product, test, workflow, contract, fixture, state, plan, assignment, handoff or other Actor's report; or consume, reset or move any attempt.

**A read-only inspection of a Git object is expected; executing anything from it is not.** A readiness review that compiles is out of scope and must not occur.

## 5. Acceptance criteria

- **CG-1 … CG-8** each carry an explicit verdict with reasoning and citations.
- **One overall readiness disposition**: **READY**, **READY WITH CONDITIONS**, **NOT READY**, or **DEFECT REMAINS**. A conditional disposition must state each condition as a concrete, checkable requirement, and must be honest that conditional readiness is **not** accepted work.
- Any **material defect** you find must be stated with the exact text or fact at fault and the **minimum** correction required — not a redesign.
- **Do not** propose re-opening the reconciliation instrument, the installation order or the licensing determination.
- **Do not** authorise anything. A readiness disposition is **not** execution authority and confers no build, installation or diagnostic permission.

## 6. Return route

Return to **EP** with the disposition. If **READY** or **READY WITH CONDITIONS** and the conditions are discharged, EP may issue a **conditional first-build capability gate authorisation** and revise `N102-DIAG-01-EX` to r4 to carry it — **only** when a recorded workspace route also exists, because the gate depends on COND-E. If **NOT READY** or **DEFECT REMAINS**, EP corrects the arrangement and re-issues this review at a higher revision. **Attempt 1 is the initial readiness attempt; increment for each corrective submission on the same objective.**

## 7. Report slot, alias and containment

- **Workspace alias:** `solo-rev-n102-capgate-01-ready`.
- **Report slot:** `.docs/reports/S51/rev-n102-capgate-01-ready/execution-report.md` — **verified absent in the working tree and absent at the entry tip** when this assignment was issued. Use this slot only; do not overwrite any other report.
- **Run scratch:** `.temp/solo-rev-n102-capgate-01-ready/`, removed before your Owner return with absence verified. No operating-system temporary directory. No clone, worktree or source export.
- **Publication:** local Git only, with an isolated `GIT_INDEX_FILE` and an explicit changed-path inventory, non-forced. Unset `GIT_INDEX_FILE` before any normal status check. No remote API or MCP publication.
- **Preserve** local `HEAD`, the local branch, the normal index, and all unrelated tracked, untracked and ignored files, including the EX Phase P report present on disk.

## 8. Preserved boundaries — do not disturb

Actual reconciliation is **NOT AUTHORISED**; **E-1 to E-8** remain unsatisfied execution-time conditions; **Phase I installation is AUTHORISED under G-5 but this assignment confers none of that authority**; **diagnostic execution remains NOT AUTHORISED**; **COND-B and COND-E remain undischarged**; the **frozen budget** is unchanged (40 repetitions maximum, 20 per subject, two builds maximum, one build per subject, 45-minute global clock, T0 at the first diagnostic preparation command, no new repetition after T+38, in-flight termination at T+40, zero additional expenditure, no concurrent full-workspace build, no automatic retry); the **elevated inbox ETW** requirement stands with **no typed-error-only fallback**; **all seven binding AC4 conditions** are preserved; **S51 diagnostic attempt 1** and **M1-02 technical attempt 3** remain **unspent**; **C-1** is discharged, **C-2/C-3** outstanding and unauthorised; **M1-02 integration** is held; **register 38**.

