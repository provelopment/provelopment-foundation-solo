# Foundation Solo — remaining plan

Status: MIG-02 r1 EP planning published on `seaop/communication`; awaiting REV readiness decision. MIG-03A and MIG-03B are prepared and parallel-ready but not started; no EX workspace has been dispatched. Product cutover and product orders remain gated through MIG-05–MIG-07.

Authority: SEAOP v0.6 (`AGENTS.md`, `.seaop/`); Owner authorised publication and project-level migration on 16 December 2026. This plan elaborates the migration DAG published in the MIG-02 inputs; the linked Google Docs approved plan returned HTTP 401 in the EP direct-GitHub access mode (`docs.google.com/document/d/1QHxurN2q5tcs3nbI0Ti54gq7mgqSxtvYO3-UfdTNkss`), so [HO-MIG-02-REV](handoffs/HO-MIG-02-REV.md) asks REV readiness to confirm this transcription against the approved document. Current detailed product residuals remain in the pinned [delivery plan](https://github.com/provelopment/provelopment-foundation-solo/blob/84b346aef8647a5c295834d36087c552bf49b36e/.documents/plan/delivery-plan.md); do not discard unconsumed obligations or reopen accepted work gratuitously.

## Current stage

MIG-02 — communication ref and extracted records validated. EP outcome: [report](reports/MIG-02-ep.md). Next gate: REV readiness approval of this plan and the prepared assignments, delivered by [HO-MIG-02-REV](handoffs/HO-MIG-02-REV.md).

## Migration dependency DAG (remaining)

`MIG-02 readiness approval → { MIG-03A ∥ MIG-03B } → MIG-04 → MIG-05 → MIG-06 → MIG-07`

| Order | Stream | Actor | Predecessor → gate | Outcome | Assignment / record |
|---|---|---|---|---|---|
| MIG-02 r1 | — | EP → REV | MIG-01 preflight satisfied → REV readiness approval | Plan, assignments, report and REV handoff published | [assignment](assignments/MIG-02.md) · [report](reports/MIG-02-ep.md) · [handoff](handoffs/HO-MIG-02-REV.md) |
| MIG-03A r1 | S01 | REV | MIG-02 readiness approved and published | Independent accept / bounded-remediation / reject decision on pending candidate `7062400` with exact evidence | [MIG-03A](assignments/MIG-03A.md) |
| MIG-03B r1 | S02 | EX | MIG-02 readiness approved **and** Owner supplies exact Windows and Linux local workspace paths | Local environment, hygiene and exact-revision verification findings; no source changes | [MIG-03B](assignments/MIG-03B.md) |
| MIG-04 r1 | S03 | EP, with REV decision; EX only under a separate bounded order | Join: MIG-03A decision **and** MIG-03B report both published | Security advisory and CI trigger reconciliation; N102 disposition | [MIG-04](assignments/MIG-04.md) |
| MIG-05 | S04 (reserved) | MCA/EP/REV/EX | Accepted candidate disposition, MIG-04 outcome, exact-revision dual-platform/security evidence, Owner approvals | Non-rewriting technical integration to `main` | To be assigned after MIG-04 |
| MIG-06 | — | MCA/REV/EX | Verified integration and Owner cutover | Sole SEAOP authority; retire legacy `.documents` documentation | To be assigned at MIG-05 closure |
| MIG-07 | — | AUD/Owner | MIG-06 and closure evidence | Independent migration audit | To be assigned after MIG-06 |

### Parallel-ready set (only after REV readiness approval)

- **S01 / MIG-03A (REV, direct docs):** independent review of the pending candidate; no workspace, no candidate branch, no code writes.
- **S02 / MIG-03B (EX, local read-only plus docs report):** no candidate branch and no source edits; requires Owner-allocated exact Windows and Linux paths, a separate approved local checkout and workspace for report publication to `seaop/communication`. Not dispatchable until those paths exist.

The two orders may overlap: both are read-only for product source and write disjoint records (`.docs/reports/MIG-03A-rev.md` and `.docs/reports/MIG-03B-ex.md`). Neither starts before REV readiness approval. No other EX order may open until Owner confirms MIG-03B's workspace allocation.

### Join gate MIG-03 → MIG-04

Both sides are required and verified on `seaop/communication`: the MIG-03A decision report and the MIG-03B evidence report. A missing or incomplete side blocks MIG-04 and is reported, not assumed.

## Unresolved technical and security issue routing

| ID | Open issue | Evidence | Routed to |
|---|---|---|---|
| U1 | Pending candidate `7062400` (exact private provenance and non-root coordinate increment) is unaccepted; hosted green is not independent acceptance | [execution report](https://github.com/provelopment/provelopment-foundation-solo/blob/84b346aef8647a5c295834d36087c552bf49b36e/.documents/execution-report.md), [run 914](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48779579102), [compare](https://github.com/provelopment/provelopment-foundation-solo/compare/f936b1adbe62bb5fb223c43418327857b56cf73a...70624006f402aaab38773d6bfad72769fb3575bd) | MIG-03A (REV) |
| U2 | Scheduled `main` failure: cargo-deny on both hosts; serde_json 1.0.154 advisories RUSTSEC-2026-0649, -0650, -0659; serde/serde_core 1.0.229 yanked; main and candidate lockfiles differ — current advisory state must be re-verified at exact revisions | [scheduled run 49683782484](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/49683782484), [MIG-01 report](reports/MIG-01-mca.md) | MIG-03B records exact lockfile state; MIG-04 reconciles remediation and authority |
| U3 | N102 intermittent probe-write cause unconfirmed; earlier candidate Windows isolation canaries failed intermittently; no gate weakening permitted | accepted history, [execution report](https://github.com/provelopment/provelopment-foundation-solo/blob/84b346aef8647a5c295834d36087c552bf49b36e/.documents/execution-report.md), [run 914](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48779579102) | MIG-03B reproduces where locally possible; MIG-04 dispositions the residual |
| U4 | Local environments unverified from EP/MCA: Windows and Linux toolchains, linker, Btrfs/reflink fixtures, native harness, AVIF oracle, confined CLI; earlier reports of 175/5 reflink prerequisites, missing Windows linker and unavailable confined CLI | [MIG-01 report](reports/MIG-01-mca.md), accepted history | MIG-03B (EX local verification) |
| U5 | CI trigger safety for migration: workflow `push`/`pull_request` triggers only on `main`, and its path filters ignore `.documents/**` but not `.docs/**` or `.seaop/**`, so documentation-only commits merged to `main` in MIG-05/06 would trigger full technical CI; confirm no deployment or paid trigger exists | `.github/workflows/rust-verify.yml` at pinned `16607c9`; [MIG-01 report](reports/MIG-01-mca.md) | MIG-04 (trigger reconciliation; gate bodies preserved) |
| U6 | Actual Ollama Cloud account, client and tool qualification for the pinned model route is unverified; no inference or qualification is claimed | model-allocation skill; [project](project.md) | Each actor validates in its own dispatch; standing constraint, not a migration gate |

## Stream allocation and isolation

| Stream | Order | Actor | Candidate branch | Target | Workspace / isolation |
|---|---|---|---|---|---|
| S01 | MIG-03A | REV | None — read-only review; docs-only writes on `seaop/communication` | None | No local workspace required |
| S02 | MIG-03B | EX | None — no source changes; report published docs-only to `seaop/communication` via local Git with expected-tip check | None | Owner-supplied exact Windows and Linux paths plus separate approved local checkout |
| S03 | MIG-04 | EP → REV; EX only under a separate bounded order | None at planning; any change is a separately authorised order | None | Assigned at MIG-04 start |
| S04 | MIG-05 | MCA/EP/REV/EX | Allocated at MIG-05; integration to `main` only under recorded authority | `main` | Separate approved EX checkout |

No candidate-writing stream exists yet, so `.docs/state/streams/` records are not instantiated; instantiate them when the first candidate branch is authorised (expected at MIG-05 or the first product order).

## Blocking risks and decisions

- REV readiness approval is the only gate before REV may execute MIG-03A; MIG-03B additionally waits on Owner workspace paths. No EX dispatch occurs before both exist.
- The approved migration plan Google Doc was not directly retrievable from the EP access mode (HTTP 401); transcription confirmation is requested in [HO-MIG-02-REV](handoffs/HO-MIG-02-REV.md).
- Dependency remediation, workflow changes, merges, deployment, paid runners, release and activation each require their own authority; none is granted by this plan.

## Required audit and Owner gates

- Owner: S02 workspace allocation; approvals for MIG-05 integration, MIG-06 cutover and MIG-07 closure; release authority remains separate.
- REV: readiness of MIG-02 r1 (initial plan validation before any EX dispatch); independent MIG-03A decision; review of every report.
- AUD: independent migration audit at MIG-07.

## Product delivery after migration

1. Publication engine R03–R04: remaining private-provenance and non-root coordinate work; physical mapping/no overwrite; independent candidate framing; retained Platform catalogue/source/root and revision/root/pin; exact approved catalogue/no refs; Entity namespace/body mutation/presence; acquisition causes/counters/lookup; native directory descendant authority/residue; bounded parser hygiene; typed public locations; pure CommonMark/admitted GFM C1; remaining governed media/public projection. Preserve accepted R119 and independent Site delivery.
2. Authoring/presentation R05–R06: strict JSON/Markdown, schemas/editor assistance, safe links/selection, diagnostics/preview, all 22 modules, trusted extensions, Uno parity benchmark, design system/navigation/localisation/RTL/accessibility/starter.
3. Website functionality R07–R09: SEO/canonical/alternate/sitemap/robots, accurate public structured data/social previews, owned and consent-gated media, accessible galleries, governed public facts, safe links/mailto, SIMPLE contact with replay protection, optional provider OFF/fault proof, maps/booking/analytics.
4. Lifecycle R10–R13: portable installation, upgrade/rollback/recovery, explicit Uno migration, author/operator docs, browser/accessibility/performance/security/licensing, independent verification and Owner-approved first release.

EP breaks remaining product work into actual dependency-linked deliverables/orders after the migration gates. Parallel EX only when scopes and dependencies permit; unique stream/checkout/ref. REV checks plan, evidence, compliance and burn-down. No active future-ideas backlog; recover optional ideas from history if Owner activates.
