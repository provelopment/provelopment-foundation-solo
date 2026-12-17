# Foundation Solo — remaining plan

Status: MIG-02 readiness approved; S01/MIG-03A authorised, not started and now the live next dispatch. S02/MIG-03B r2 accepted for migration and hygiene only by the [REV decision](reports/MIG-03B-rev.md) (EX submission `d2a925d8c81134010637bad8a60b4af4cd06b089`, decision published directly after `242d4eaa85a97722d500eed4118d26bcd43740cf`): persistent local SEAOP migration, documentation parity and audited hygiene independently observed by read-only local inspection; verification limitations retained. Product cutover remains gated by MIG-05 to MIG-07.

Authority: SEAOP v0.8 (`AGENTS.md`, `.seaop/`); Owner authorised migration on 16 December 2026. MCA compared the EP plan with the approved migration baseline and confirmed the DAG. Binding migration constraints are reproduced below; REV requires only repository inputs. Current detailed product residuals remain in the pinned [delivery plan](https://github.com/provelopment/provelopment-foundation-solo/blob/84b346aef8647a5c295834d36087c552bf49b36e/.documents/plan/delivery-plan.md); preserve unconsumed obligations and do not reopen accepted work gratuitously.

## Current stage

MIG-03 - S01 / MIG-03A is authorised for REV under [HO-MIG-03A](handoffs/HO-MIG-03A.md) ([S01 record](state/streams/S01.yaml)); S02 / MIG-03B r2 is accepted for migration and hygiene by the [REV decision](reports/MIG-03B-rev.md) ([S02 record](state/streams/S02.yaml)). MIG-02 r1 is complete: EP submission `992984a4bdfcd14c35500c942359798e4f5a77c2`, MCA-reconciled inputs at `2d2454565fa495fe8b75df3d5b2cc4232a74ca44` and the [REV readiness decision](reports/MIG-02-rev.md); the consumed EP assignment, EP report and superseded handoffs are retired into history at `2d2454565fa495fe8b75df3d5b2cc4232a74ca44`. The consumed MIG-03B EX assignment and handoff and the MIG-03B-REV assignment and handoff are retired in the commit after the REV decision and remain reachable at `242d4eaa85a97722d500eed4118d26bcd43740cf`.

## Migration dependency DAG (remaining)

`{ MIG-03A ∥ MIG-03B } → MIG-04 → MIG-05 → MIG-06 → MIG-07` (MIG-02 readiness approval granted)

| Order | Stream | Actor | Predecessor → gate | Outcome | Assignment / record |
|---|---|---|---|---|---|
| MIG-02 r1 | — | EP → MCA → REV | MIG-01 preflight satisfied → REV readiness approval | Complete: plan, prepared assignments and readiness decision; consumed records retired to history | [REV decision](reports/MIG-02-rev.md) · history at `2d2454565fa495fe8b75df3d5b2cc4232a74ca44` |
| MIG-03A r1 | S01 | REV | MIG-02 readiness approved and published — satisfied; authorised, not started | Independent accept / bounded-remediation / reject decision on pending candidate `7062400` with exact evidence | [MIG-03A](assignments/MIG-03A.md) · [S01](state/streams/S01.yaml) · [HO-MIG-03A](handoffs/HO-MIG-03A.md) |
| MIG-03B r2 | S02 | EX -> REV | MIG-02 readiness approved and published; Owner directs use of existing `00.foundation-solo` project; validate exact root and origin; no new checkout without approval; unavailable host evidence may use free hosted CI under G08 | Accepted for migration and hygiene only: persistent local SEAOP documentation parity and audited hygiene independently observed; local verification limitations retained for later gates | [EX report](reports/MIG-03B-ex.md); [REV decision](reports/MIG-03B-rev.md); [S02](state/streams/S02.yaml); consumed order records in history at `242d4eaa85a97722d500eed4118d26bcd43740cf` |
| MIG-04 r1 | S03 | EP, with REV decision; EX only under a separate bounded order | Join: usable MIG-03A disposition and MIG-03B evidence both published | Security advisory and CI trigger reconciliation; N102 disposition | [MIG-04](assignments/MIG-04.md) |
| MIG-05 | S04 (reserved) | MCA/EP/REV/EX | Accepted candidate disposition, MIG-04 outcome, exact-revision dual-platform/security evidence, Owner approvals | Non-rewriting technical integration to `main` | To be assigned after MIG-04 |
| MIG-06 | — | MCA/REV/EX | Verified integration and Owner cutover | Sole SEAOP authority; retire legacy `.documents` documentation | To be assigned at MIG-05 closure |
| MIG-07 | — | AUD/Owner | MIG-06 and closure evidence | Independent migration audit | To be assigned after MIG-06 |

### Current independent review set

- **S01 / MIG-03A (REV, direct docs):** independent review of the pending candidate; no workspace, no candidate branch, no code writes.
- **S02 / MIG-03B r2 (accepted for migration and hygiene only):** EX reported a persistent local communication checkout, exact document parity, an empty `.temp` and bounded system-temp cleanup. REV independently observed the checkout, byte parity, legacy absence, an empty `.temp` and the absence of the named Cline log by read-only inspection, published directly to GitHub and retained every verification limitation. The local checkout remains at the EX submission, one documentation-only commit behind the remote tip; only the Owner or an authorised EX fast-forwards it. Do not switch the checkout or undo migration.

The two orders may overlap: both are read-only for product source and write disjoint records (`.docs/reports/MIG-03A-rev.md` and the published `.docs/reports/MIG-03B-rev.md`). S02 is accepted for migration and hygiene only; S01 is authorised and is the live next dispatch. Maintain separate decisions and state. Any concurrent EX order requires its own authorised workspace, non-overlapping scope and explicit dependency gate.

### Join gate MIG-03 → MIG-04

Both usable reports are required and verified on `seaop/communication`: MIG-03A disposition and MIG-03B evidence. MIG-03A may record a bounded evidence gap or remediation instead of acceptance; it must not wait indefinitely for MIG-04. MIG-04 reconciles outstanding issues; any missing acceptance evidence remains a gate before MIG-05. A missing report blocks the join; no fabricated closure.

## Unresolved technical and security issue routing

| ID | Open issue | Evidence | Routed to |
|---|---|---|---|
| U1 | Pending candidate `7062400` (exact private provenance and non-root coordinate increment) is unaccepted; hosted green is not independent acceptance | [execution report](https://github.com/provelopment/provelopment-foundation-solo/blob/84b346aef8647a5c295834d36087c552bf49b36e/.documents/execution-report.md), [run 914](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48779579102), [compare](https://github.com/provelopment/provelopment-foundation-solo/compare/f936b1adbe62bb5fb223c43418327857b56cf73a...70624006f402aaab38773d6bfad72769fb3575bd) | MIG-03A (REV) |
| U2 | Scheduled `main` failure: cargo-deny on both hosts; serde_json 1.0.154 advisories RUSTSEC-2026-0649, -0650, -0659; serde/serde_core 1.0.229 yanked; main and candidate lockfiles differ — current advisory state must be re-verified at exact revisions | [scheduled run 49683782484](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/49683782484), [MIG-01 report](reports/MIG-01-mca.md) | MIG-03B r2 recorded the lockfile state in its EX report (not independently re-verified by REV); MIG-04 reconciles remediation and authority |
| U3 | N102 intermittent probe-write cause unconfirmed; earlier candidate Windows isolation canaries failed intermittently; no gate weakening permitted | accepted history, [execution report](https://github.com/provelopment/provelopment-foundation-solo/blob/84b346aef8647a5c295834d36087c552bf49b36e/.documents/execution-report.md), [run 914](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48779579102) | MIG-03B r2 could not run N102 locally (Windows linker missing, see EX report); MIG-04 dispositions the residual |
| U4 | Local environments unverified from EP/MCA: Windows and Linux toolchains, linker, Btrfs/reflink fixtures, native harness, AVIF oracle, confined CLI; earlier reports of 175/5 reflink prerequisites, missing Windows linker and unavailable confined CLI | [MIG-01 report](reports/MIG-01-mca.md), accepted history | MIG-03B r2 readiness recorded in the EX report (Windows linker, Btrfs/reflink, AVIF tools and cargo-deny absent on the local Windows host); free hosted CI under G08 remains the usable evidence path |
| U5 | CI trigger safety for migration: main-based workflow `push`/`pull_request` targets `main`; scheduled/manual triggers also exist, and the technical branch additionally triggers its named branch. Main path filters ignore `.documents/**` but not `.docs/**` or `.seaop/**`, so documentation-only commits merged to `main` in MIG-05/06 would trigger full technical CI; confirm no deployment or paid trigger exists | `.github/workflows/rust-verify.yml` at `16607c9` / `main` `84b346a` (blob `76a9c0f`: `main` push and pull request, schedule, manual) and at candidate `7062400` (blob `8933fb2`: adds the `solo-wo-118-avif-v4-r01` push trigger); [MIG-01 report](reports/MIG-01-mca.md) | MIG-04 (trigger reconciliation; gate bodies preserved) |
| U6 | Actual Ollama Cloud account, client and tool qualification for the pinned model route is unverified; no inference or qualification is claimed | model-allocation skill; [project](project.md) | Each actor validates in its own dispatch; standing constraint, not a migration gate |

## Stream allocation and isolation

| Stream | Order | Actor | Candidate branch | Target | Workspace / isolation |
|---|---|---|---|---|---|
| S01 | MIG-03A | REV | None — read-only review; docs-only writes on `seaop/communication` | None | No local workspace required |
| S02 | MIG-03B | EX | None — no source changes; report published docs-only to `seaop/communication` via local Git with expected-tip check | None | Existing Owner-designated `00.foundation-solo` root, resolve exact path and verify origin at entry; preserve work; no new checkout without authority |
| S03 | MIG-04 | EP → REV; EX only under a separate bounded order | None at planning; any change is a separately authorised order | None | Assigned at MIG-04 start |
| S04 | MIG-05 | MCA/EP/REV/EX | Allocated at MIG-05; integration to `main` only under recorded authority | `main` | Separate approved EX checkout |

Current stream records: [S01](state/streams/S01.yaml) (authorised, not started) and [S02](state/streams/S02.yaml) (accepted for migration and hygiene, record revision 4); S02 evidence and REV decision are published. Non-code orders reference the existing candidate read-only and the communication target, not a new implementation branch. Record actual authority, dependencies, next action and revisions at each transition; keep shared publication serial/conflict-safe. Instantiate later streams when authorised, not before.

## Blocking risks and decisions

- REV readiness approval and current stream record precede MIG-03A. MIG-03B r2 is accepted for migration and hygiene only; its technical verification limitations remain with later gates before technical progression. Missing local platform is not a blanket CI blocker for this public project.
- MCA resolved the inaccessible bootstrap input by checking the approved baseline and incorporating its binding constraints below; no external project document access required.
- Dependency remediation, workflow changes, merges, deployment, paid runners, release and activation each require their own authority; none is granted by this plan.

## Local documentation synchronisation

GitHub remains authoritative; a local checkout is aligned to an exact revision, not automatically to future remote commits. Higher actors publish documentation remotely without modifying the Owner checkout. The Owner or authorised EX fast-forwards the existing clean communication checkout at handover checkpoints, after verifying ref/scope and preserving work. A later docs-only remote advance does not invalidate the earlier verified local snapshot; record both revisions. No automatic reset, source-branch switch or stale procedure restoration. Before actual candidate work, establish an approved isolated technical workspace with persistent current SEAOP inputs; communication source still equals legacy main, not the accepted technical candidate.

## Required audit and Owner gates

- Owner: existing S02 project allocation by identity; new checkout or worktree requires separate authority; approvals for MIG-05 integration, MIG-06 cutover and MIG-07 closure; release authority remains separate; the retained local build cache is an optional Owner decision (retain, or a later bounded Owner-authorised purge) recorded in the REV report. Previously approved migration may proceed within scope; do not seek duplicate plan approval.
- REV: MIG-02 r1 readiness granted on 16 December 2026; independent MIG-03A decision; S02 / MIG-03B outcome review accepted on 17 December 2026; review of every report.
- AUD: independent migration audit at MIG-07.

## Binding migration constraints — MCA reconciliation (16 Dec 2026)

- MIG-01/02: preserve both original histories, exact R119 and pending candidate, all accepted technical contracts, unfinished work and security/verification obligations; REV checks actual inventory and source references, not just the EP summary. Communication is operational for migration only; no competing product SOP after cutover.
- MIG-03/04: inspect exact candidate and prior evidence; independently adjudicate the pending increment without gratuitously reopening R119. Record current exact-lockfile security state, N102 limitations, host/tooling and hygiene. Free public Windows/Linux/AVIF CI permitted under G08; scheduled security checks remain. No gate weakening, silent advisory suppression or gratuitous workflow rewrite; separate bounded EX order for any justified dependency/config change. Dependabot PRs remain separate.
- MIG-05: compare endpoint trees (not only merge-base diff); preserve main-only technical/config changes and accepted implementation; both histories reachable. Choose exact accepted base/increment, plan non-rewriting integration; EX integrates locally under recorded authority, resolves conflicts explicitly, obtains re-review for material changes. Require exact integrated Windows/Linux, AVIF and applicable architecture, security, N102/N131/N135, deterministic build/release smoke evidence; no forced reset or blind merge.
- MIG-06: on verified integration and Owner cutover, complete retirement of old SOP, WIP/report and accepted-history files from active technical refs into Git history, not a new archive. Owner-directed correction retires redundant `.documents/` from the communication ref now, where all nine files remain reachable at the pinned main baseline and current required contracts/evidence are referenced by SHA. Do not delete them from original technical refs before this gate. Consolidate architecture/addressing and remaining obligations first; preserve LICENSE, product README, security/conduct/contributing documentation, fixtures and provenance. Root AGENTS on technical refs points to pinned communication authority; correct README/CONTRIBUTING and other stale links. EX alone repairs scoped technical/config comments (Cargo.toml, dependabot.yml, ignore rules as needed); scan active refs and nested rules; no deletion until replacement validated, evidence consumed and historical refs reachable.
- MIG-07: independent AUD verifies accepted code/history, remaining obligations, exact integration/security/platform evidence, compliance, local-only EX, hygiene and cost/deployment policy; exercise independent parallel lanes/join on genuinely non-conflicting work, not fabricated busywork. Owner accepts migration; retire consumed migration records into Git history. Release remains separately reserved. Recovery via authorised non-destructive revert or preserved verified ref; no history rewrite.

## Product delivery after migration

1. Publication engine R03–R04: remaining private-provenance and non-root coordinate work; physical mapping/no overwrite; independent candidate framing; retained Platform catalogue/source/root and revision/root/pin; exact approved catalogue/no refs; Entity namespace/body mutation/presence; acquisition causes/counters/lookup; native directory descendant authority/residue; bounded parser hygiene; typed public locations; pure CommonMark/admitted GFM C1; remaining governed media/public projection. Preserve accepted R119 and independent Site delivery.
2. Authoring/presentation R05–R06: strict JSON/Markdown, schemas/editor assistance, safe links/selection, diagnostics/preview, all 22 modules, trusted extensions, Uno parity benchmark, design system/navigation/localisation/RTL/accessibility/starter.
3. Website functionality R07–R09: SEO/canonical/alternate/sitemap/robots, accurate public structured data/social previews, owned and consent-gated media, accessible galleries, governed public facts, safe links/mailto, SIMPLE contact with replay protection, optional provider OFF/fault proof, maps/booking/analytics.
4. Lifecycle R10–R13: portable installation, upgrade/rollback/recovery, explicit Uno migration, author/operator docs, browser/accessibility/performance/security/licensing, independent verification and Owner-approved first release.

EP breaks remaining product work into actual dependency-linked deliverables/orders after the migration gates. Parallel EX only when scopes and dependencies permit; unique stream/checkout/ref. REV checks plan, evidence, compliance and burn-down. No active future-ideas backlog; recover optional ideas from history if Owner activates.
