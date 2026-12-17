# Foundation Solo — active architecture contracts

## Binding technical sources

Until REV verifies consolidation, preserve every applicable technical requirement in these pinned sources. This document is an index and concise summary, not a waiver. When sources conflict, current approved amendments prevail; refer ambiguity to MCA. Legacy SOPs, WIP/report paths and process gates are not operational authority after cutover.

- [Current architecture and amendments](https://github.com/provelopment/provelopment-foundation-solo/blob/84b346aef8647a5c295834d36087c552bf49b36e/.documents/architecture.md)
- [Current Site addressing contract](https://github.com/provelopment/provelopment-foundation-solo/blob/84b346aef8647a5c295834d36087c552bf49b36e/.documents/site-addressing.md)
- [Accepted technical charter T31.0](https://github.com/provelopment/provelopment-foundation-solo/blob/eca36d0a7da73d8aacce4b5b18682231daaf0971/.documents/Architecture/ARCHITECTURE.md)
- [Prior exact technical baseline](https://github.com/provelopment/provelopment-foundation-solo/blob/fa7a4188de69e052dc1cb8f3fab289306226e0bf/.documents/Architecture/ARCHITECTURE.md)
- [Prior product definition](https://github.com/provelopment/provelopment-foundation-solo/blob/fa7a4188de69e052dc1cb8f3fab289306226e0bf/.documents/About/FOUNDATION-SOLO.md)
- [A1 engineering criteria, technical portion only](https://github.com/provelopment/provelopment-foundation-solo/blob/fa7a4188de69e052dc1cb8f3fab289306226e0bf/.documents/SOP/sop-architect.md#7b-a1-engineering-quality--permanent-acceptance-standard)
- [Previous detailed acceptance roadmap, technical obligations only](https://github.com/provelopment/provelopment-foundation-solo/blob/fa7a4188de69e052dc1cb8f3fab289306226e0bf/.documents/WIP/plan-roadmap.md)

## Invariants

- One Entity; qualified Facet/Site/Page/Representation identity independent of geography, locale and address. Each Site explicitly bound to canonical HTTP(S) base and declared aliases, no implicit publisher or unknown-host fallback.
- Strict versioned manifest and deterministic JSON-first source selection; confined sources, typed validation, ancestry-only governed properties, exact provenance, explicit exposure/suppression/cardinality, no private leakage.
- Inward-only Rust crates: solo-domain, solo-application, solo-adapters, solo-cli. Pinned toolchain and locked dependencies; preserve fail-closed architecture/security, reproducibility and meaningful refusal evidence.
- Validated content-addressed sealed publication, v4 framing, pinned store reload for serving authority, resolver-manifest binding, independent Site-local resolution, immutable snapshots and separate activation. Inclusive 2,048-byte encoded raw path limit excludes origin. Duplicate Accept-Language quality parameters invalidate their entry.
- Preserve ordered private selection/approval/Page-delivery provenance, public-safe minimal sealed inventory, exact approved bytes/digests and addressing; no automatic graphics defaults, no private exposure, no second authority.
- Standard Markdown and typed versioned JSON, 22 modules, one registry/validation/rendering authority, trusted extensions, responsive WCAG 2.2 AA design, full locale/RTL, public-only discovery, safe media and consent, SIMPLE contact; portable install/upgrade/recovery, explicit Uno migration. No runtime executable authoring, SPA or required provider.

Current verification baseline: existing exact-candidate workflow and accepted technical gates. SEAOP changes scheduling and local-first proof, not assurance strength. See [historical migration baseline report](https://github.com/provelopment/provelopment-foundation-solo/blob/3e5ecaf245ae710f5b14e872f27a14257a581aae/.docs/reports/MIG-01-mca.md) for inherited security and environment observations, not migration blockers. [Process-only closure audit](https://github.com/provelopment/provelopment-foundation-solo/blob/66990ebcf97e659eb980d37e32191ef638c12c46/.docs/reports/MIG-CLOSE-aud.md) is not technical certification. No product requirements waived.
