# Foundation Solo — DRAFT master plan (S10 MCA first pass)

**Status:** DRAFT only — no development, canonical-plan or release authority. Prepared by MCA (SOLO-MCA-01 r1, S10, attempt 1, GitHub-only) from pinned repository evidence at `seaop/communication@3aa7170eb8d054350d59cb0c1219bf29ce12bf44` and the approved read-only technical baseline `solo-wo-118-avif-v4-r01@9a5a38be61f8f9e0bcf7045ee32babf52f00422e`. It must be independently challenged by a premium MCA before the canonical `.docs/plan.md` is finalised. The canonical [master plan](../../plan.md) and [execution plan](../../execution-plan.md) are unchanged by this draft.

Bound by [project definition](../../project.md), [architecture](../../architecture.md) and its pinned technical sources; this plan restates neither scope nor literals. Remaining obligations only; accepted work stays in Git history (`solo-wo-118-avif-v4-r01:.documents/plan/history/accepted.md`, 101 accepted entries at the baseline).

## Completion target

A usable, secure, accessible, fast and portable Rust authoring and publishing foundation for exactly one Entity whose mandatory R03–R13 capabilities are implemented, independently verified at an exact revision and accepted, with distribution, upgrade, rollback and recovery proven. Release of a product artifact is a separate Owner decision; post-release verification is a distinct obligation. Uno remains a read-only functional benchmark, pinned for this assessment at `provelopment/provelopment-foundation-uno@main 0f615e3215df388f23aea536a7414efdad627f57` (observed 2026-12-17; not a dependency or porting target).

## Observed starting position (baseline 9a5a38be)

Accepted and pinned (evidence in `.docs/execution-report.md` and the draft execution plan):
- Four-crate inward-only Rust workspace, pinned toolchain, locked dependencies, fail-closed cargo-deny gate and architecture checker; hosted Ubuntu/Windows/AVIF-oracle jobs (last baseline run 48779579102 at 7062400, all green; 9a5a38be adds governance documents only).
- Sealed content-addressed artefact v4, pinned store reload and verified serving authority; request resolution, Site addressing, route ledger, Unicode/bidi, visibility; property registry/resolution; graphic inspection, Platform catalogue and governed graphic delivery; restricted CommonMark 0.31.2 + admitted GFM profile; media worker; candidate seal/acquisition; R119 accepted at `f936b1ad`; MIG-03A accepted increment at `7062400`.

Not present in the baseline (observed, not inferred):
- No HTTP transport or delivery adapter (no axum/tokio in the baseline lockfile), no Maud structural pre-render, and the CLI exposes only `bootstrap-preflight` — no `validate`, `seal`, `activate` or `preview`.
- No JSON module registry or renderer: `page_projection` refuses JSON bodies and declares `PAGE_PROJECTION_RENDERS_JSON_BODIES_V1 = false`; none of the 22 registered module IDs is implemented.
- No presentation system (tokens, shell, navigation, dictionaries/RTL), no public discovery/SEO output, no contact or integrations, no installation/upgrade/rollback/recovery, no Uno migration, no product documentation, packaging or release.
- The product is not yet usable by an author or operator: everything accepted so far is a validated engine seam proven through test harnesses.

## Strategy — how completion is best achieved

1. **Close publication authority first, as a small bounded set.** The remaining R03–R04 authority residuals define contracts every later capability consumes; closing them before new features prevents rework. Most are disjoint in write scope: artefact framing/store; Platform retention and revision pinning; entity acquisition and native directories; parser/typed locations/CommonMark C1; governed media and public projection; address-space/discovery completion. Parallelise disjoint orders; serialise shared files.
2. **Make the product real immediately after authority closure.** Deliver the first genuine local vertical slice: the §6A.15 CLI commands (`validate`, `seal`, `activate`, `preview`) and the conditionally selected Axum/Maud delivery adapters (outer adapter/CLI only, pinned versions, proving the outstanding C1–C4 gates) over the sealed artefact, verified reload and resolver, with real HTTP and browser evidence. After this slice no capability should be accepted only through a test seam. This retires the largest delivery risk: no product surface is integrated today.
3. **Build the authoring/module library as the value core, then parallelise product domains on stable interfaces.** Typed JSON modules (22 registered `1.0.0` IDs), one shared validation/rendering authority with Markdown, generated schemas/contracts and versioned browser controllers; accessible presentation and localisation; then discovery/SEO, media presentation and contact/integrations in parallel behind join gates.
4. **Start lifecycle engineering early against the sealed artefact contract.** Release payload, atomic activation, rollback and recovery are developed against the vertical slice, then proven in a clean-room drill joined to final capabilities and Uno migration.
5. **Harden and accept at the integrated candidate.** Security/A1, accessibility/performance under a pinned lab profile, stress matrices and documentation run at the exact candidate; product acceptance is independent; release and post-release verification are separate, Owner-authorised steps.
6. **Do not re-accept settled increments.** Each order is a delta on the accepted baseline; accepted evidence stays pinned by exact SHA and revision.

## Remaining milestones

- **M1 — Publication authority closure (R03–R04 residuals).** Baseline/advisory re-proof; artefact framing and physical store; Platform retention/revision pinning; entity acquisition/native directories; parser/typed locations/CommonMark C1; governed media/public projection; address-space and discovery completion; N102 diagnosis; host-evidence matrix. Exit: independent combined verification of every residual on one exact revision, two-host gates green, no open authority finding.
- **M2 — First real usable local vertical slice (R04.D, §6A.15).** CLI commands + delivery adapter + Maud pre-render + optional static export over sealed artefact/reload/resolver; real HTTP matrix and browser proof of the starter installation. Exit: an operator can validate, seal, activate and preview authored content through the product binary, with the real request path proven.
- **M3 — Authoring, 22-module library and presentation (R05–R06).** Typed JSON module pipeline/registry/generated schemas; 22-module rendering and progressive enhancement with no-JS behaviour; design system/shell/navigation/localisation/RTL/accessibility; diagnostics and guided preview/refresh; Uno 17-family parity benchmark. Exit: JSON and Markdown Pages render under one authority; starter and design system proven in real browsers.
- **M4 — Public discovery and website functionality (R07–R09).** Public-only discovery/SEO/structured data/social previews; owned media derivatives, captions, consent-gated video, accessible galleries; SIMPLE contact with replay protection and truthful outcomes, safe mailto/links, static booking/directions, analytics OFF by default. Exit: crawler/browser evidence for every visibility class; provider OFF/fault proof.
- **M5 — Lifecycle, distribution, upgrade/rollback/recovery and Uno migration (R10).** Version/compatibility rules, immutable release payload build/verify, clean-room install, atomic activation, rollback, recovery and authored-content preservation; explicit Uno migration outside the runtime; clean-room drill on Windows and Linux at the integrated candidate.
- **M6 — Hardening, nonfunctional assurance and first-adopter documentation (R11–R12).** A1 security review at the exact candidate; WCAG 2.2 AA automated and manual evidence for all 22 modules; Core Web Vitals lab profile and ≤200 KiB initial CSS+JS budget; resilience/stress matrices; verified installation/authoring/upgrade/security documentation; acceptance matrix.
- **M7 — Independent product acceptance and separately authorised first release (R12.C, R13).** Independent ACCEPT/REVISE/STOP on the exact candidate; Owner release authorisation; release publication without deployment and independent post-release verification.

## Quality targets (unchanged; measured at exact revisions)

Fail-closed security and privacy with no private leakage; WCAG 2.2 AA accessibility (AAA aspiration) proven by automated and manual checks; performance LCP ≤2.5 s, INP ≤200 ms, CLS ≤0.10 at p75 and ≤200 KiB compressed initial CSS+JS for the minimal starter under a pinned, reproducible lab profile; portability on Windows and Linux with locked dependencies; atomic activation, last-known-good retention and tested recovery; inward-only crates and generated schema/type parity; Uno functional parity as benchmark, never as scope expansion.

## Risks, decisions and Owner-reserved matters

| Ref | Risk / decision | Treatment |
|---|---|---|
| R1 | `main` is not the baseline: 292 changed paths vs candidate (406 ahead / 379 behind), stale lock (`serde_json 1.0.154`, `serde 1.0.229`), scheduled cargo-deny failures on 14 and 16 Dec 2026; baseline lock is `1.0.157`/`1.0.230`, last baseline run green | Verify only the baseline; re-prove the advisory gate on the current RustSec DB (M1-01); any promotion/integration to `main` remains separately Owner-authorised |
| R2 | N102: intermittent Windows isolation-canary failure, cause unresolved | Bounded diagnosis (M1-08); deterministic Windows gate required before hardening acceptance |
| R3 | New RustSec advisories hit pinned versions | Bounded dependency decision; Owner decision if §6A.2 pins must change |
| R4 | Product surface absent; risk of test-only churn | M2 vertical slice early; prefer product-path evidence thereafter |
| R5 | Conditional toolchain (Axum 0.8.9, Tokio 1.53.2, Maud 0.27.0, Node/Vite/Playwright) proof gates C1–C4 unexecuted | Prove them in the first orders that use them; mark UNVERIFIED until proven |
| R6 | RG10 release prerequisites (Security Maintainer designation, supported-version policy, attribution/NOTICE, SBOM) are Owner-reserved | Owner decision pack requested during M3, before M6-04 and any M7 step |
| R7 | External-video provider grammar and privacy contract not yet defined | Define and approve (MCA/Owner) before consent-gated video implementation (M4-02) |
| R8 | Field data may be absent (consent/traffic) | Use the pinned lab profile; never invent field data or enable analytics to obtain it |
| R9 | Native filesystem/Btrfs/host evidence gaps | Host-evidence matrix (M1-09) and clean-room lifecycle drill (M5-03) on Windows and Linux |
| R10 | Release/deployment/paid effects | Owner authority only; G08 public/no-deployment; free standard CI only |

## Governance

MCA owns this plan's strategic content; EP maintains the proposed Execution Plan and detailed orders; REV verifies readiness and each exact increment; AUD where required; Owner retains release, scope and reserved decisions. G11 applies: remove closed steps and consumed records after verified evidence. Proposed bounded corrections to `project.md`/`architecture.md` are recorded in the S10 execution report and are not applied on this pass.

