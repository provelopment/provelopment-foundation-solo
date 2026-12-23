# Execution report — MCA N102-RESOLUTION-01: Owner directive recorded, ETW route withdrawn prospectively, probable root cause identified, corrective engineering and independent verification ordered (S51)

## Run identity

- **Role / assignment / stream / attempt:** MCA / `N102-RESOLUTION-01` (Owner directive applied by MCA) / **S51** (S15 cross-referenced for product continuation) / attempt **1**.
- **Mode:** local project inspection (read-only against Git objects) plus **authorised non-report documentation writes** (master plan, decision, assignments, handoffs) and this report; **no implementation write**.
- **Authority:** the binding Owner directive of 23 December 2026 (G01 Owner governance), recorded verbatim at `.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` r1. MCA acted under its role authority for project/strategic direction and remediation routing. **No self-acceptance, no integration, no release, no deployment, no paid processing.**
- **Model:** `MODEL RECOMENDED: deepseek-v4.1-flash` (verbatim). Actual serving model, provider, catalogue tag, entitlement and credits are **not observable from inside this run** and are not claimed; no fallback was performed or observed.
- **Workspace alias:** `solo-mca-n102-resolution-01`. One permanent private project root; no additional clone, worktree or alternate root. No run scratch was required (no subprocess used for the work); no system-temp residue was created or retained.
- **Environment:** Microsoft Windows; PowerShell 7.7.1; Git available; `rustc`/`cargo` 1.99.1 present under the user profile but not on `PATH`; MSVC linker/Windows SDK not established by this run. **No build, test, lint, `cargo-deny`, advisory scan or CI dispatch was performed.**

## Entry validation and dispatch check

| Item | Required / expected | Observed at entry | Result |
|---|---|---|---|
| Repository | `provelopment/provelopment-foundation-solo` | `origin` fetch and push URLs match | **PASS** |
| Live communication tip | read at entry, never predicted | `HEAD` = `origin/seaop/communication` = `76c0bb9915df60caa700c3cd4e428f67ea9660b8` | **PASS** |
| Working branch | `seaop/communication` | `## seaop/communication...origin/seaop/communication` (no ahead/behind) | **PASS** |
| Framework manifest | version `0.9-pilot`; exact 32-entry inventory | 32 declared, 32 live, **0 mismatches** on disk SHA-256; no extra, none missing | **PASS (disk bytes)** |
| Technical base | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` reachable | resolved from `origin/solo-wo-118-avif-v4-r01`; tree `6ba6d6b5…` | **PASS** |
| Owner directive scope | N102 resolution, product continuation, dependency isolation | matches the mandatory outcomes; no inconsistent sub-directive | **PASS** |
| Stale / superseded dispatch | none | no competing N102 corrective order was live; the ETW route was the only outstanding one and is now superseded | **PASS** |
| Pre-existing working-tree modifications | not mine, not to be touched | four report files (`S14/…authorisation`, `S14/…review`, `S51/ex-n102-etw-prereq-02`, `S51/rev-n102-etw-prereq-01-confirm`) show CRLF-normalisation-only diffs (1,058 insertions / 1,058 deletions across four files); byte-identical to committed blobs | **Recorded, excluded from publication** |

*The manifest check used disk bytes. AGENTS.md additionally requires raw-Git-byte comparison for EX; that remains an EX duty and is not claimed here.*

## Outcome

**The directive is recorded and applied.** N102 is reclassified from a programme-wide verification gate to a **contained engineering defect**. The ETW-centric resolution route is **withdrawn prospectively** (no further session, elevation, capture or diagnostic clock; no Owner answer to `D-ETW-R4-01`). The **probable deterministic root cause** has been identified by direct code inspection of the pinned baseline. The **corrective engineering order** and a **narrow independent readiness disposition** are published, together with the EP **restructure-and-isolate** order. Product development, including the in-flight `M1-03` readiness review, is expressly kept independent of N102.

**No resolution is claimed.** No code was changed, no build or test was run, and the mandatory gate has not been observed passing on a corrected revision. Resolution requires the EX correction, the unchanged gate passing at the exact revision, and independent REV verification.

## Work performed

1. **Recorded the Owner directive verbatim** at `.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` r1, with the binding disposition, the supersession of the ETW route, the unchanged AC4 gate, the dependency-isolation requirement and the corrected definition of resolution. No paraphrase is substituted for the Owner's wording.
2. **Amended the MCA master plan** (`.docs/plan.md`): the N102 risk bullet now reflects a contained defect under active correction with ETW non-mandatory and the gate unweakened, and a new **N102 resolution direction** section records the seven binding effects. The milestone and outcome statements are unchanged; no requirement was removed.
3. **Identified the probable underlying defect** from the pinned objects (below) and supplied it to EX as an input to be **confirmed or refuted**, not as a conclusion to be assumed.
4. **Issued the corrective engineering order** `.docs/assignments/N102-RESOLUTION-01-EX.md` r1: exact base, candidate branch, write scope, minimum-sufficient correction, regression tests RT-1 to RT-4, full verification set, unchanged-gate requirement and stop rules.
5. **Commissioned the one narrow readiness gate** `.docs/assignments/N102-RESOLUTION-01-REV-READY.md` r1 (RD-1 to RD-7), so EX can execute on **ACCEPT** without a further planning cycle.
6. **Issued the EP restructure order** `.docs/assignments/N102-RESOLUTION-01-EP.md` r1: plan and state reconciliation, prospective ETW withdrawal without history rewrite, the full dependency-status table, the requirement that only `M1-02` verification/integration, `J1` and M1 closure remain N102-dependent, and the isolation of `M1-03` from N102.
7. **Published matching handoffs** `HO-N102-RESOLUTION-01-EP` r1 and `HO-N102-RESOLUTION-01-EX` r1 with Owner copy-paste dispatch blocks (private root omitted, no SHA predicted).

## Engineering finding — probable underlying failure (observed; EX to confirm or refute)

| Element | Exact observation at `cbfc2ffe` |
|---|---|
| Failing canary | `crates/solo-cli/tests/media_worker_host_smoke.rs`, `n102_01_extra_inheritable_handle_is_excluded`, call at line 3236; blob `f1b488181f424a0225e0981d2c83df8224a753d7` |
| Observed refusal | `N102ProbeRefusalV1::Worker(ImageWorkerRunRefusalV1::WriteFailed)`; repetition 1 of the 12-run Windows N102 repeat |
| Parent path (`#[cfg(windows)]`) | `crates/solo-adapters/src/media_worker_host.rs`, blob `8ae034999843c5a910e2db42a611cd3449345171`: `take_stdin()` then `stdin.write_all(&payload).is_ok()` at lines 4456–4472; `if !written { return Err(WriteFailed) }` at lines 4527–4529 |
| Child probe path | `crates/solo-adapters/src/graphic_image_inspection.rs`, blob `8d03aa1f2715069521d8afb6eefb04e4f3867c97`: probe modes answer and `return 0` at lines 763–774, **before any stdin read** |
| Probe tokens | exactly `probe-handle:`, `probe-environment:` and `probe-event:` (`ImageWorkerModeV1::from_token`) |
| Payload | `N102_PROBE_SOURCE_V1: [u8; 1] = [0x00]` — never read by a probe mode |

**The defect.** The Windows runner unconditionally requires a successful one-byte stdin write, including for probe modes that deliberately never read stdin and exit `0`. When the child closes its read end before the writer thread is scheduled, `write_all` fails with a broken pipe and the parent reports `WriteFailed`. `ChildExited` is checked before `WriteFailed`, so the observed refusal proves the child had already exited `0`: this is a **userspace scheduling race in the probe I/O contract**, not a handle-isolation, confinement or host failure. It matches an intermittent, low-rate failure in a tight repeat loop on a loaded runner.

**Consequence for the correction.** The minimum-sufficient fix is parent-side and mode-aware: do not write source to a mode that never reads it, while retaining the mandatory successful write and `WriteFailed` refusal for every source-consuming mode. The isolation assertions, handle allowlist, job limits, minimal environment, canaries and 12-run repeat remain untouched. EX must confirm the cause; if it differs, EX corrects the actual cause.


## Changed paths and exact revisions

**Created (7):**

| Path | Purpose |
|---|---|
| `.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` | Owner directive verbatim, binding disposition, root-cause finding, supersession and authority boundaries |
| `.docs/assignments/N102-RESOLUTION-01-EP.md` | EP restructure, reconciliation and dependency-isolation order |
| `.docs/assignments/N102-RESOLUTION-01-EX.md` | N102 corrective engineering order and regression/verification contract |
| `.docs/assignments/N102-RESOLUTION-01-REV-READY.md` | Narrow independent readiness review (RD-1 to RD-7) |
| `.docs/handoffs/HO-N102-RESOLUTION-01-EP.md` | EP handoff and Owner dispatch |
| `.docs/handoffs/HO-N102-RESOLUTION-01-EX.md` | REV readiness and EX execution handoff with Owner dispatch |
| `.docs/reports/S51/mca-n102-resolution-01/execution-report.md` | This report |

**Modified (1):**

| Path | Change |
|---|---|
| `.docs/plan.md` | N102 risk bullet reconciled; new **N102 resolution direction (Owner directive, 23 December 2026)** section. No milestone, outcome, requirement or acceptance statement weakened. |

**Not touched:** no `crates/**`, `Cargo.toml`, `Cargo.lock`, `.github/**`, `examples/**`, `AGENTS.md`, `.seaop/**`, `.docs/project.md`, `.docs/architecture.md`, `.docs/execution-plan.md`, `.docs/state/**`, the four CRLF-artefact report files, `main`, any candidate branch or the held `M1-02` candidate. **No implementation file was modified, as MCA may not.**

## Acceptance criteria and verification evidence

| Criterion | Evidence | Result |
|---|---|---|
| Directive recorded verbatim | fenced block at decision §1; no paraphrase substituted | **PASS** |
| ETW route withdrawn prospectively, history preserved | decision §2.2 and §4; plan direction bullet 2; no historical file edited | **PASS** |
| AC4 gate unweakened | decision §2.4; plan direction bullet 4; EX order §1/§7; §4.9 quoted as unchanged | **PASS** |
| Underlying failure targeted, not diagnostic tooling | decision §3; EX order §1–§2; EP order §1.3/§1.5 | **PASS** |
| Corrective order complete and bounded | EX order §2–§8: exact base, candidate, scope, RT-1–RT-4, AC-1–AC-8, stop rules | **PASS** |
| Independent verification required | decision §2.8/§2.10; EX order §5/§8; REV readiness RD-1–RD-7; EP order §4 | **PASS** |
| Product development unaffected | decision §2.9; plan direction bullet 7; EP order §1.6/§3 requires `M1-03` to return independently | **PASS** |
| Dependency isolation ordered | EP order §1.6; decision §2.6 | **PASS** |
| No test suppression / weakened criterion | decision §2.4; EX order §7; explicit prohibition in every instrument | **PASS** |
| No implementation / reserved act | changed-path list; no build/test/CI/ETW/elevation performed | **PASS** |
| Manifest and base integrity | 32/32 disk hashes; live tip and base resolved | **PASS** |
| Publication controlled | staged path set limited to the eight paths above; §4.18 sequence applied; post-push readback in the Owner return | **PASS (readback pending publication)** |


## Deviations, blockers and not-run checks

- **D-1 — the root cause is probable, not proven.** It is a code-reading finding supported by the refusal order (`WriteFailed` can only be reached after a clean `0` exit) and the child's no-read probe path. **No execution was performed.** EX must confirm or refute it; the order requires the actual cause to be corrected if it differs.
- **D-2 — no technical evidence was produced in this run.** No build, test, lint, `cargo-deny`, advisory scan, CI dispatch, ETW session, elevation or `logman` invocation occurred. **No technical verification is claimed.** The verification reported here is documentary and structural.
- **D-3 — the four CRLF-only modified report files are pre-existing.** They are byte-identical to their committed blobs and show as modified because of the `eol=lf` clean-filter interaction recorded by EP at r36. They were **not staged, not rewritten and not committed**; they remain excluded.
- **D-4 — EP's plan/state correction is not yet done.** `.docs/execution-plan.md` and `S51.yaml` still describe the ETW route until EP executes `N102-RESOLUTION-01-EP`. This decision and the plan direction supersede it prospectively; **no Actor may execute the ETW route in the interim**, and the next act is the EP restructure and/or the REV readiness, both of which read this decision.
- **Not run, and disclosed as not run:** build, test, lint, scan, CI, ETW, elevation, `logman`, diagnostic execution, integration and G11 retirement. **No blocker prevents the next act.**

## Workspace, documentation parity and hygiene

- One permanent private project root used; **no second checkout, clone or worktree**; no concurrent local run created.
- **No run scratch and no system-temp residue.** No subprocess was used for the work; no `.temp/` entry was created by this run.
- No secrets, credentials, host name, user name, private absolute root or private path is committed. The public workspace aliases are used; exact roots remain in the private dispatch only.
- Local `HEAD` and `origin/seaop/communication` were equal at entry. Publication is a normal fast-forward on `seaop/communication` with a path-limited stage; the post-publication readback is stated in the Owner return and is **not predicted here**.

## Remaining work and next handoff

**Next acts, in the order that avoids delay:**

1. **REV — narrow readiness** of `N102-RESOLUTION-01-EX` r1 at `.docs/assignments/N102-RESOLUTION-01-REV-READY.md` r1, alias `solo-rev-n102-resolution-01-ready`, slot `.docs/reports/S51/rev-n102-resolution-01-ready/execution-report.md`. On **ACCEPT**, EX may execute the corrective order immediately.
2. **EP — restructure and isolate** at `.docs/assignments/N102-RESOLUTION-01-EP.md` r1: plan/state reconciliation, prospective ETW withdrawal without history rewrite, dependency-status table, `M1-03` kept independent. This may run in parallel with (1) within the serial local scheduling rule.
3. **EX — correction** at `.docs/assignments/N102-RESOLUTION-01-EX.md` r1 after the readiness disposition.
4. **REV — independent outcome verification** on the EX submission, under a separate EP commission.
5. **EP — resolution record** only after (4), and restoration of the `M1-02` integration path only through its own separate authorisation.
6. **Product delivery continues throughout** — the `M1-03` readiness review returns on its own merits and is not held by N102.

**Remaining legitimate N102 dependants:** `M1-02` Windows verification/integration, `J1`, M1 closure. **Everything else proceeds.**

*End of report — the Owner directive is recorded and applied; the ETW route is withdrawn prospectively without rewriting history; the probable underlying probe I/O race is identified for EX to confirm or refute; the corrective order, the narrow readiness gate and the EP isolation order are published; no implementation, build, test, CI, ETW, elevation, diagnostic attempt or expenditure was performed; no resolution is claimed.*

