# Assignment N102-RESOLUTION-01-EP r1 — AUTHORISED — reconcile the plan, isolate N102, and install the corrective order (S51; S15 cross-referenced)

- **Role / class / milestone / stream:** EP / Standard **planning and documentation** (no implementation) / N102 contained-defect resolution and dependency isolation / **S51**, with **S15** cross-referenced.
- **Authority decision / status:** issued by **MCA** under the binding Owner directive of 23 December 2026, recorded at `.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` r1. Status: **AUTHORISED — DOCUMENTATION ONLY.** This is a restructure-and-reconcile order: it authorises no source, test, script, fixture, manifest, lockfile or workflow write; no build; no CI dispatch; no ETW session, elevation, `logman`, capture or decode; no diagnostic execution; no product correction; no integration; no release; no deployment; no G11 retirement; and no Owner-reserved decision.
- **Required model capability / provider + tag / cloud authority / phase:** EP planning and document-editing capability on the authorised permanent local project root; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; zero additional expenditure.
- **Objective / purpose:** bring `.docs/execution-plan.md` and the EP-owned stream state into agreement with the Owner directive, **isolate N102 from every unaffected product order**, withdraw the ETW-centric route prospectively, and install the corrective order `N102-RESOLUTION-01` so that EX can act on one narrow independent readiness disposition. Product delivery must continue in parallel and must not be delayed by this work.
- **Pinned repository input paths / revisions:** `seaop/communication` at the **verified live tip at entry** (exact SHA read at entry, never predicted); `.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` r1; `.docs/plan.md` (as amended by MCA); `.docs/execution-plan.md` **r36**, especially the status block, §4.1, §4.2 (`M1-02`, `M1-03`, `M2-01`), §4.9 (the AC4 gate, **unchanged**), §4.18, §4.19, §4.20.12, §4.24, §4.25 (all sub-paragraphs); `.docs/state/streams/S51.yaml`, `S15.yaml`; `.docs/assignments/N102-ETW-PREREQ-02-EX.md` r1 (superseded as the resolution route); `.docs/assignments/EP-RECOVERY-01-REV-READY.md` r1; `.docs/assignments/N102-RESOLUTION-01-EX.md` r1; `.docs/decisions/N102-ETW-PREREQ-02-OWNER-DECISION.md`; `.docs/state/streams/S14.yaml` (read-only). No external document store is referenced or permitted.

## 1. Required plan correction (next revision, r37)

1. **Record the directive and the MCA decision** by exact path and publication SHA, and state that the directive governs prospectively.
2. **Withdraw and supersede the ETW-centric resolution route prospectively, without rewriting history.** Mark §4.25.3 (`D-ETW-R4-01`) **WITHDRAWN — NOT TO BE ANSWERED**, and §4.25.6 (`N102-ETW-PREREQ-02`) **SUPERSEDED AS THE N102 RESOLUTION ROUTE**. Add a supersession banner that preserves the published text and the historical verdicts; do not delete it and do not amend any published report. State that `N102-DIAG-01` is not executed, no ETW session is required, and no operational start is replenished (r1 zero consumed, r2 one consumed, r4 one consumed, none available).
3. **Install the corrective order.** Add a new section (next free number; proposed §4.26, "N102 contained corrective engineering (r37)") recording: the EX instrument `.docs/assignments/N102-RESOLUTION-01-EX.md` r1 and handoff `HO-N102-RESOLUTION-01-EX` r1; the narrow readiness gate `.docs/assignments/N102-RESOLUTION-01-REV-READY.md` r1; the unchanged AC4 gate; the corrected definition of resolution; the report slot `.docs/reports/S51/ex-n102-resolution-01/execution-report.md`; the base `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; the candidate branch `solo-wo-n102-resolution-01-r01`; and the prohibition on integration, promotion and release.

4. **Reconcile §4.9 without weakening it.** Keep all seven AC4 conditions and the fail-closed gate. Record that **condition 3** (a production correction requires a separate authorised remediation order naming the change, exact revision and full verification set) is satisfied by `N102-RESOLUTION-01-EX` r1. Record that **condition 4** is not engaged by a corrective order that runs the standard mandatory gate as verification; if the corrected candidate still fails the gate, the order stops and reports and any further reproduction requires a fresh bounded order. Keep **condition 5** as a reopening trigger. **Do not delete, soften, reorder or make continue-on-error any condition.**
5. **Reconcile ETW-specific conditions.** Record that **`COND-D` operational** is not a precondition to N102 resolution, and that the `C2` ETW capability gate is not a precondition to N102 resolution. Both remain historical to the superseded diagnostic route; neither is waived, transferred or converted into a pass.
6. **Isolate dependencies — the core deliverable.** Add a dependency-status table covering **every remaining order in §4.1**. For each, state `N102-DEPENDENT` or `N102-FREE` and the exact predecessor evidence. **Only these may remain N102-dependent:** (a) the `M1-02` Windows verification and its separate integration authorisation; (b) `J1`; (c) M1 closure through `J1`. Every other order — in particular `M1-03`, `M1-04`, `M1-05`, `M1-06`, `M1-07`, `M2-01`, `M2-02`, `M2-03`, the `M3`–`M6` chain, `M7`, and the joins that do not consume `M1-02` — must be `N102-FREE` with the dependency proof stated. If any additional dependence is found, **remove it** only by replacing it with the genuine technical predecessor(s) and record the proof; do not invent a predecessor and do not alter a genuine technical gate.
7. **Preserve the invariants.** State expressly that: no acceptance criterion is weakened; no mandatory gate is skipped, reordered or made `continue-on-error`; no test is suppressed or retried until pass; the register remains **38** (`N102-RESOLUTION-01` is a subordinate corrective order, not a row); no attempt, build, repetition, diagnostic clock, operational start or expenditure is moved; and the product chain continues.

## 2. Required state correction (EP-owned)

- **S51:** record the directive, the prospective supersession of the ETW route, the corrective order, the dependency isolation result, the readiness gate and the next receiving Actor. Apply `.seaop/schemas/stream.schema.json`; increment `record_revision` once; do not rewrite historical content; preserve the ETW record as superseded evidence.
- **S15:** change it **only** if `M1-03`'s objective, scope, predecessor, base or readiness path is affected. It **must not be affected** by this order. If unchanged, record that explicitly in the EP report.
- **S14:** read-only. Do not modify the held M1-02 record except to record, when separately authorised, that its integration path is restored after N102 verification. Do not change its attempt, candidate, conditions or hold in this order.

## 3. Readiness-review reconciliation (no delay to product work)

Amend `.docs/assignments/EP-RECOVERY-01-REV-READY.md` on a **new revision** with a supersession banner: remove the superseded `N102-ETW-PREREQ-02` subject and require the **`M1-03` disposition to be returned independently and without waiting for N102**. Do not edit the published r1. The N102 corrective order's readiness is commissioned separately by MCA; EP's post-readiness act is limited to **discharging any conditions** on a later revision, not re-planning the order.

## 4. On the EX submission

Consume the submission without self-accepting it; commission the independent REV outcome review at a distinct slot; record **resolution** only after the REV verdict confirms all EX acceptance criteria and the unchanged gate passes at the exact revision. Restore `M1-02`'s integration path only through its existing **separate** integration authorisation. No resolution claim is permitted on non-reproduction, a passing subset, or the corrected harness alone.


## 5. Exclusions and mandatory constraints

- **No implementation write of any kind**, no `crates/**`, `Cargo.toml`, `Cargo.lock`, `.github/**`, `examples/**`, `tools/**` or fixture change. EP writes only its own plan, state, assignment/handoff and report.
- **No ETW session, elevation, `logman`, capture, decode, tracerpt or diagnostic execution.** No diagnostic clock, attempt, build or repetition.
- **No historical rewrite.** Superseded instruments and reports are preserved unaltered; the ETW record is marked superseded, not deleted.
- **No acceptance criterion weakened**, no gate skipped/reordered/`continue-on-error`, no test suppression.
- **No integration, promotion, release, deployment, paid processing or Owner-reserved decision.**
- **No G11 retirement** in this order. Retirement follows independent acceptance and closure under the normal rule.
- **Publication** applies execution plan §4.18 in full and §4.19 on any failure or uncertain remote state.

## 6. Predecessors / gates

No predecessor order must be closed before this documentation act. The directive is the authority. The **corrective order's readiness** is a separate gate and is commissioned at `.docs/assignments/N102-RESOLUTION-01-REV-READY.md` r1. This order does not authorise EX execution and does not discharge that gate.

## 7. Base / candidate / target / local workspace

Base for this documentation order: the verified `seaop/communication` live tip at entry. **No candidate branch is created**; the output is committed directly to `seaop/communication` under §4.18. Workspace alias **`solo-ep-n102-resolution-01`** (exact root only in the private Owner dispatch); run scratch `.temp/solo-ep-n102-resolution-01/`; report slot **`.docs/reports/S51/ep-n102-resolution-01/execution-report.md`** (new, exclusive).

## 8. Acceptance criteria (observable)

- **EP-AC1** The directive and the MCA decision are recorded in the plan and S51 by exact path and publication SHA.
- **EP-AC2** The ETW route is withdrawn/superseded prospectively in the plan and state, with the historical text preserved unaltered and no published report amended.
- **EP-AC3** The dependency-status table covers every remaining order; only the three legitimate dependants are `N102-DEPENDENT`, and each `N102-FREE` row states its genuine predecessor proof.
- **EP-AC4** The AC4 gate and all seven conditions are unchanged in substance; a grep/quote check demonstrates no deletion, softening, reorder or `continue-on-error`.
- **EP-AC5** The corrective order is installed with exact instrument, base, candidate, write scope, verification set, report slot and readiness gate; the register remains 38.
- **EP-AC6** `M1-03`'s readiness path is unaffected and can return independently; S51 (and S15 if justified) are schema-valid; `record_revision` incremented once.
- **EP-AC7** No implementation write, no resource moved, no reserved act; publication control evidence recorded per §4.18.5.

## 9. Verification / environment / evidence / output

Documentary and structural verification only: exact object reads, schema validation, grep/quote checks and a path diff. **No build, test, CI dispatch, ETW or diagnostic run.** Required output: the next `.docs/execution-plan.md` revision; the S51 state revision (and S15 only if justified); the amended readiness-review revision; `.docs/reports/S51/ep-n102-resolution-01/execution-report.md` published by local Git; and the Owner return with the publication readback. Separate observed, supplied, pending and not-run evidence; never record a partial gate as PASS.

## 10. Route

**Success** → MCA consumes the plan/state correction and the EX/REV readiness route proceeds. **Blocker** → stop and return to MCA with the exact defect, the affected path and the options; do not invent a predecessor or weaken a gate. **Rework** → increment the attempt and state the corrected criterion.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`

