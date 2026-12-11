# Foundation Solo — enduring product and architecture contracts

## Intent

Build a first-class Rust implementation of Uno's applicable single-Entity website authoring and publishing concept. Prefer the best sustainable solution, not a literal TypeScript port. Uno and other projects are read-only functional references; retain attribution and verify rights before adopting assets or source.

## Invariants

- Exactly one Entity; one or more Facets, Sites, Pages and explicitly authored region-qualified localized representations. No Hub/Spoke, tenancy or implicit publisher.
- Independently addressable, concurrently active Sites; an explicit default is entry preference only. Stable qualified EFS identity is separate from location, locale and addressing. The [Site addressing contract](site-addressing.md) governs independent address bindings; no inferred Host authority.
- Typed governed properties with ancestry-only resolution, provenance, suppression, explicit exposure and role cardinality. Additive contact and location facts; no private leakage or automatic graphic fallback. No location-derived route or locale.
- Explicit manifest authority, strict JSON, deterministic JSON-first source selection (only absent JSON permits Markdown), confined sources, whole-candidate validation, safe diagnostics, no authored executable code.
- Full locale identity, pinned Unicode NFC/full default case folding versus root lowercase canonical spelling, independent locale path normalization, explicit sensitive claims, exact-case unlisted claims, no unlisted discovery, no cross-Page fallback. Unlisted is not privacy.
- Four Rust crates with inward-only dependencies: domain, application/ports, adapters, CLI composition root. Preserve safe typed boundaries and executable dependency checks.
- Publish-time validated content-addressed sealed artifacts, immutable serving snapshots, atomic activation/recovery, transport-neutral request resolver, optional Axum or compatible delivery adapters. Maud structural HTML and minimal TypeScript progressive enhancement; no SPA, React, runtime plugin loading or mandatory server for compatible static delivery.
- Standard Markdown and declarative JSON; twenty-two existing module IDs, exact contract versions, one registry/validation/rendering authority, trusted extensions, generated schemas, accessible preview and author diagnostics.
- Responsive design system, navigation, theme/width preferences, complete localized interface dictionaries, RTL, accessible media, responsive images, accurate SEO and structured data, public-only discovery. WCAG 2.2 AA and existing approved performance budgets; prove with real browsers and representative manual checks.
- Safe mailto and SIMPLE contact only, private delivery independent of public facts, server-side authorization and atomic expiring attempt-token deduplication; no automatic retries, advanced forms or false delivery claims. Optional providers OFF by default.
- Owned media plus optional consent-gated external video (no provider connection before consent); bounded inspection, safe SVG, captions, keyboard controls and reduced motion. Exact provider grammar and privacy contract to be defined before implementation.
- Portable establishment, preview, update, upgrade and recovery; immutable versioned release, separate authored content and secrets. Support explicit Uno-to-Solo migration outside the runtime, with loss/refusal reporting.

## Detailed technical reference

The newer accepted technical-branch charter (including media refinements) is also retained as an immutable reference: [technical charter at T31.0](https://github.com/provelopment/provelopment-foundation-solo/blob/eca36d0a7da73d8aacce4b5b18682231daaf0971/.documents/Architecture/ARCHITECTURE.md). Where it adds accepted technical refinements, preserve them; new live contracts supersede conflicting older addressing requirements.

The previously accepted physical grammar, twenty-two module contracts, exact toolchain selections, validation/refusal ledgers, A1 security and quality requirements, and lifecycle contracts remain binding technical references except where the Owner's new direction above supersedes them. They are preserved in Git history rather than duplicated as hundreds of kilobytes of live documentation:

- [Previous Architecture Charter — exact technical baseline](https://github.com/provelopment/provelopment-foundation-solo/blob/fa7a4188de69e052dc1cb8f3fab289306226e0bf/.documents/Architecture/ARCHITECTURE.md)
- [Previous product definition](https://github.com/provelopment/provelopment-foundation-solo/blob/fa7a4188de69e052dc1cb8f3fab289306226e0bf/.documents/About/FOUNDATION-SOLO.md)
- [Previous A1 engineering criteria, Architect SOP §7B](https://github.com/provelopment/provelopment-foundation-solo/blob/fa7a4188de69e052dc1cb8f3fab289306226e0bf/.documents/SOP/sop-architect.md#7b-a1-engineering-quality--permanent-acceptance-standard)

These links are technical references only; old operational approval gates, WIP slots, reporting paths and IA SOP are retired. New approved technical amendments belong here or in narrowly scoped linked contracts if genuinely necessary. Do not implement unresolved schema changes by guesswork. Current task direction is in the live wip-plan.

## Schema 2.0.0 governed property integration

MCA clarification (2026-12-02): archived charter §6.2G.1 already authorizes direct properties on Entity, Facet, Site, Page and Representation. The v2 property inventory includes every such qualified owner, including owners without local declarations, traversed parent-before-child in authored sibling order. Derive the ancestry graph and declarations from the same validated v2 manifest bytes. Translate using the existing typed registry grammar and shared validation/resolution implementation; no second grammar, no silent inert-property omission, no changes to registry 1.0.0, envelopes, allowed levels, inheritance, suppression, exposure, cardinality or provenance. Unknown/invalid declarations refuse the whole candidate. This is a compatible implementation clarification, not a new schema or Owner scope amendment. Public projection contains only validated effective eligible facts, never internal provenance or private fallback. Preserve the accepted opt-in graphic baseline rules and do not activate automatic defaults.

## Governed graphic delivery in parity and slot-aware modes

MCA clarification (2026-12-03): the existing legacy-envelope parity mode preserves effective property resolution when no Platform baseline registration or explicit slot selection is authored. It does not prohibit delivery of explicitly authored, validated effective graphics. The common package materialisation path must consume both parity-mode legacy provenance values and slot-aware selections, matching exact inspected obligations, preserving exposure, qualified origin, original local index, namespace and effective order. No synthetic authored slot, new manifest grammar, automatic Platform default or catalogue amendment is authorized by this clarification. All authored obligations must validate before any package exists; only eligible effective public values materialise in the public package. A legitimately empty eligible selection succeeds after full validation, regardless of authored obligation count. Missing or ambiguous evidence for an eligible value refuses the whole package. Retained content identity and internal provenance remain distinct from public delivery URLs and publication authority.

## Quality

Keep current supported dependencies, pinned and audited; preserve existing security, architecture, reproducibility and two-host verification. Test positive and negative behavior, mutation sensitivity where relevant, and actual publication/browser outcomes once available. Distinguish specified, implemented, verified and accepted. Never mask a failure or claim unrun evidence. Prefer simple maintainable designs and author-facing value over administrative work.

## Governed media evidence and sealed delivery boundary

MCA clarification (2026-12-08): prove authored role, slot, namespace, reference, declaring/effective owner, exposure, local and effective order, origin/operation, source/output facts and inspected geometry against independently authored expectations at the private validated selection, approval and Page-delivery association boundaries. Preserve a distinct ordered association per effective value even when multiple values share one content-addressed output. The sealed delivery inventory carries the minimal serving-safe mapping and integrity facts, not internal authoring provenance; verify the correspondence to approved output before sealing and verify exact output addresses, HTML, metadata and bytes after reload. Do not extend the current `solo.publication-artefact.v4` framing merely to persist test evidence. No internal provenance, source references or private facts may enter publicly retrievable files or responses (technical charter §6A.8). Any genuinely necessary future format change requires a separately defined versioned contract; no silent change of v4 or second publication authority.

## Verified publication and request-coordinate authority

MCA clarification (2026-12-11, R119 accepted): the typed Page and media response boundary requires a serving authority constructed only by a successful pinned store reload, checking expected manifest, candidate and inventory digests. Candidate assembly and ordinary unpinned reload remain non-serving. Bind each response to the matching resolver manifest; preserve exact qualified Page/visibility and emitted media address agreement, and refuse mismatches without fallback. The independently trusted expected identity is a trusted host/activation obligation, not established merely by accepting a caller-supplied digest; live activation and listener remain separate work. Preserve the existing immutable v4 framing and source-independent verified delivery.

Use one inclusive 2,048-byte raw request-path budget for address validation and resolution. Measure complete encoded paths, including Site prefix and route or real derived media suffix, excluding scheme and origin. Validate canonical and migration-alias base/claim reachability under each applicable Site binding; refuse unreachable derived media coordinates before delivery and retain exact absolute emitted-address agreement. Duplicate case-insensitive Accept-Language quality parameters invalidate only their entry, without replacing a prior weight or discarding valid neighbours. Preserve Site-local fallback, cache distinction and public-only discovery; crawler-facing enforcement remains separate.
