# OWNER DIRECTIVE — N102 RESOLUTION — recorded and applied by MCA

**Status: BINDING — received 23 December 2026.** This record transcribes the Owner directive and states MCA's binding disposition. It is **not** an implementation, integration, release, deployment, paid-processing or `main`-promotion authority. It creates no diagnostic authority and authorises no ETW session. The directive **supersedes, prospectively only**, the ETW-centric N102 route recorded at execution plan r36 §4.25 and the reserved question `D-ETW-R4-01`. Every historical instrument, verdict and report remains published, unaltered and reachable.

## 1. The directive, verbatim

```
OWNER DIRECTIVE — N102 RESOLUTION

## Mandatory outcomes

1. N102 MUST be resolved.
2. N102 MUST NOT suspend or delay unrelated project development.
3. ETW is not a mandatory diagnostic method.
4. Engineering Actors are authorised to select technically appropriate diagnostic and corrective
   methods within existing operational and security boundaries.
5. EP MUST restructure execution dependencies to isolate N102 from unaffected development.
6. EX MUST investigate and correct the underlying failure, not merely its diagnostic tooling.
7. REV MUST independently verify the resolution against the applicable technical acceptance criteria.
8. No test suppression, weakened acceptance criteria or unsupported declaration of resolution is
   permitted.
9. Existing ETW-specific procedural restrictions must be reconciled with this Owner directive. They
   must not perpetuate unnecessary diagnostic dependency.
10. Product development MUST continue toward complete Foundation Solo delivery.

## MCA execution direction

Treat N102 as a contained engineering defect requiring resolution, not a programme-wide gate.

Exercise engineering autonomy. Select the most effective diagnostic approach, implement the
correction, verify the result and close the defect.

Continue all independently executable product development in parallel within the established
workspace scheduling constraints.

Return evidence of engineering progress and resolution, not another cycle of diagnostic planning.

**END OF DIRECTIVE**
```

*Transcription note: the directive is reproduced above with line wrapping only; no word, item or qualification is added, removed or reordered. It is Owner-authored content and is not MCA's summary.*
## 2. Binding disposition

1. **N102 is a contained engineering defect, not a programme-wide gate.** It is resolved by correcting the failing media-worker isolation canary's underlying defect. It does not hold the programme.
2. **ETW is not a mandatory diagnostic method and is not a prerequisite to N102 resolution.** The ETW prerequisite route (`N102-ETW-PREREQ-01`, `N102-ETW-PREREQ-02`), the diagnostic `N102-DIAG-01`, and the reserved Owner question `D-ETW-R4-01` are **superseded prospectively as the N102 resolution route**. `D-ETW-R4-01` is **withdrawn and is not to be answered**; no further ETW session, elevation, `logman`, capture, decode or diagnostic clock is required. No operational start is replenished, and the consumed r2 and r4 starts remain consumed.
3. **`COND-D` operational** (the ETW-session evidence condition) is **not a precondition to N102 resolution**. It remains a historical condition of the superseded diagnostic route and is not transferred, waived or converted into a pass.
4. **The AC4 N102 gate at execution plan §4.9 remains binding and is not weakened.** The N102 isolation canaries and the 12-run `n102_01` event-identity repeat remain **mandatory, fail-closed and unedited**. No test suppression, skip, reorder, `continue-on-error`, retry-until-pass, weakened assertion or fixture-only substitution is permitted. A corrected revision must **pass the actual gate** at its exact revision.
5. **Engineering actors select the diagnostic and corrective method** within the existing G08 public/no-deployment class and G09 security boundaries. No paid runner, paid service, deployment, release or dependency change is authorised.
6. **EP restructures execution dependencies** so that N102 gates only what genuinely depends on it. The only legitimate dependants are the M1-02 verification/integration that runs the mandatory Windows gate, `J1`, and M1 closure. Every other product order — including `M1-03`, `M1-04`, `M1-05`, `M1-06`, `M1-07`, `M2-01`, `M2-02`, `M2-03` and the M3–M7 chain — must be demonstrably free of N102 dependency. The corrective order must not sit on the critical path of any product order.
7. **EX investigates and corrects the underlying failure**, not merely its diagnostic tooling. The ETW harness work was diagnostic tooling; it is no longer the route. The failing canary's own defect is the target.
8. **REV independently verifies** the correction against the unchanged acceptance criteria in a session distinct from the EX that produced it. MCA, EP or EX may not self-accept.
9. **Product development continues in parallel.** The in-flight independent readiness review of `M1-03` must return on its own merits and must not be held, delayed or re-scoped by the N102 correction.
10. **No resolution may be declared** on non-reproduction, on a passing subset, or on a corrected harness alone. Resolution requires: the identified cause corrected in code, regression evidence that the defective path is removed, and the unchanged mandatory gate observed passing at the exact integrated revision, independently verified.

## 3. MCA engineering finding — probable underlying failure (observed; EX to confirm or refute)

This finding is read directly from the pinned baseline objects at `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; **no build, test, CI dispatch or execution was performed by MCA**. It is an engineering input to the EX order, **not** a substitute for investigation and **not** a resolution claim.

| Element | Exact observation |
|---|---|
| Failing test | `crates/solo-cli/tests/media_worker_host_smoke.rs`, `n102_01_extra_inheritable_handle_is_excluded`, call at line 3236 (blob `f1b488181f424a0225e0981d2c83df8224a753d7`) |
| Observed refusal | `N102ProbeRefusalV1::Worker(ImageWorkerRunRefusalV1::WriteFailed)` — repetition 1 of the 12-run Windows N102 repeat |
| Parent write path (`#[cfg(windows)]`) | `crates/solo-adapters/src/media_worker_host.rs` (blob `8ae034999843c5a910e2db42a611cd3449345171`): `worker.take_stdin()` then a writer thread running `stdin.write_all(&payload).is_ok()` (lines 4456–4472); later `if !written { return Err(ImageWorkerRunRefusalV1::WriteFailed) }` (lines 4527–4529) |
| Child probe path | `crates/solo-adapters/src/graphic_image_inspection.rs` (blob `8d03aa1f2715069521d8afb6eefb04e4f3867c97`): `if mode.is_n102_probe() { … write answer … return 0 }` **before any stdin read** (lines 763–774) |
| Payload | `N102_PROBE_SOURCE_V1: [u8; 1] = [0x00]` — one byte, never read by a probe mode |

**The defect.** On Windows the platform runner **always** spawns a stdin writer and requires `write_all` to succeed, including for the three N102 probe modes that deliberately never read stdin and exit `0` immediately. When the child answers and closes its read end before the writer thread is first scheduled, the one-byte write fails with a broken pipe and the parent reports `WriteFailed`. The refusal order proves the child had already exited `0` (`ChildExited` is checked before `WriteFailed`), so this is a **userspace scheduling race in the probe's I/O contract** — not a handle-isolation failure, not a confinement failure, not a host fault and not a product-isolation defect. It exactly matches an intermittent, low-rate failure in a tight repeat loop on a loaded runner.

**Required confirmation.** EX must reproduce or otherwise establish the actual cause on the corrected evidence path, and correct the actual cause if it differs. The isolation assertions themselves (the extra inheritable event, the non-inheritable control and the parent-side positive control) are **not** implicated by this finding and remain unchanged.


## 4. Supersession, accounting and record effects

- **No historical record is rewritten.** The r4 return, its narrow confirmation, every ETW instrument and verdict, and the M1-08 closure remain exactly as published.
- **No register row is added or removed.** `N102-RESOLUTION-01` is a subordinate corrective order under the registered `N102-DIAG-01`, exactly as `N102-ETW-PREREQ-02` was; the register remains **38**.
- **No resource moves.** No diagnostic attempt, build, repetition, diagnostic clock, operational start or expenditure is moved, replenished or created by this record.
- **EP owns the execution-plan and state correction.** MCA does not edit `.docs/execution-plan.md` or stream state. EP's action is commissioned at `.docs/assignments/N102-RESOLUTION-01-EP.md` r1.
- **The EX correction** is commissioned at `.docs/assignments/N102-RESOLUTION-01-EX.md` r1, subject to one narrow independent readiness disposition.
- **The independent verification** follows the EX submission under a separate EP commission; it is not performed by this record.

## 5. Authority boundaries

This record grants no implementation write, no candidate integration, no `main` promotion, no release, no deployment, no paid processing, no ETW session, no elevation, no diagnostic execution and no self-acceptance. `D-Target`, release, deployment and paid processing remain Owner-reserved. All security, privacy, publication-control and evidence-integrity obligations in `AGENTS.md`, the git-github skill and execution plan §4.18/§4.19/§4.20.12 remain in force.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`

