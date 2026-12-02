# Execution report

**Work item:** the approved governed v2 property bridge, real effective Page facts, and the unified publication
candidate.

```text
status=COMPLETE_BOUNDED_WITH_REPORTED_GAP
bounded_outcome=R36-V2-GOVERNED-PROPERTY-BRIDGE-AND-EFFECTIVE-FACTS-V1
supersedes=R35-CANDIDATE-SETTLE-SEALED-RENDER-AND-HONEST-C1-V1
reported_gap=sealed-graphic-media-delivery-and-C1-per-fixture-diagnosis-not-completed
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `e2009ca8abc4222874b73eddcbd2940d75959977` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `a5cb94eb0745db93d97289b8f017601727f2da01` |
| Documentation synchronized from `main` (retirements included) | `c55159d` |
| **Implementation and verified head** | **`da25d48211a5cfea8aa875876aa41170ce30e1a9`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The governed v2 property bridge, as the clarification directs

`.documents/architecture.md` records the MCA clarification: §6.2G.1 already authorizes direct properties on Entity,
Facet, Site, Page and Representation, so the inventory is **every** such qualified owner, parent-before-child in
authored sibling order, including owners that declare nothing, with graph and declarations derived from the same
validated v2 bytes. `manifest_property_bridge` implements exactly that and nothing more.

| Requirement | Delivery |
|---|---|
| no second grammar | the v2 tree's `InertPropertiesV1` is translated by the **same** `translate_owner` (now crate-visible) and validated by the **same** 1.0.0 registry |
| every owner, ordered | Entity → Facet → Site → Page → Representation in authored order, with undeclared owners present (`n149_01` prints the seven-owner inventory of the fixture) |
| registry version refused first | a declared version other than `1.0.0` refuses before any translation |
| membership bound | the resolver is given the **complete** inventory as its required membership, so a graph differing from the authored tree can never answer |
| fail-closed | unknown key, refused level, invalid inheritance, invalid exposure and wrong entry shape each refuse the whole candidate (`n149_03`, five cases, each printing its own refusal code) |
| inheritance and suppression | the home representation inherits the Site's `seo.title`, the Page's `seo.description` and the Entity's `graphic.logo`; the notes Page `suppress`es the inherited title and leaves exactly one public value (`n149_02`) |
| no private fallback | only `PublicPropertyProjectionV1` values are read, so an `internal` exposure can never become a projected fact |

## 3. Real effective Page facts, not counts

`QualifiedPageFactsV1` now carries the catalogue's own effective public facts — SEO title, SEO description, contact
mailbox and the five graphic selections with their validated Entity asset references — plus `effective_fact_count()`.
`PAGE_PROJECTION_PROJECTS_PROPERTIES_V1` is now `true`, both composition paths read the facts from the same bridge, and
the document shell emits `<meta name="description">` **only** when the catalogue yields a public description. No
description, image, colour, card or structured data is invented, and no internal provenance is exposed.

## 4. Two-host verification

Technical run **`46879589396`** at `da25d48`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143454762093` | success |
| `verify (windows-2025)` | `143454762307` | success |
| `avif-reference-oracle` | `143454761733` | success |

Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`): `cargo fmt --all -- --check` clean;
`cargo clippy --workspace --all-targets --all-features --locked -D warnings` **zero** findings;
`check-architecture` **legal** `packages=4 targets=51 files=107 edges=222` — no dependency, edge or check moved.

Suites: `property_bridge` **3** (new), `candidate_seal` **6** (the native case requires `SOLO_TEST_SOURCE_FS_ROOT` and
fails loudly without it by design; CI provisions it), `page_delivery_preparation` **3**, `page_rendering` **5**,
`markdown_conformance` **2**, `request_resolution` **13**, `route_ledger` **9**, `site_addressing` **11**,
`publication_manifest` **29**, `source_body_preflight` **18**.

## 5. Changed paths

`crates/solo-adapters/src/manifest_property_bridge.rs` (**new**: ordered inventory, graph construction, shared
translation, membership-bound resolution), `crates/solo-adapters/src/property_resolution.rs` (shared `translate_owner`
made crate-visible, one new `UnresolvedOwner` refusal kind, crate-visible refusal constructor),
`crates/solo-adapters/src/page_projection.rs` (real effective facts, description meta, flag flipped, `PropertyRefused`
refusal kind, factored facts type), `crates/solo-adapters/src/lib.rs`,
`crates/solo-adapters/tests/property_bridge.rs` (**new**, 3 cases), `crates/solo-adapters/tests/page_rendering.rs`.
`main` — this report.

## 6. Reported gaps, stated exactly

The order asked for four things; two are delivered above and two are **not**, with the reason rather than a claim.

1. **Sealed graphic/media delivery — not completed.** `project_sealed_page_v1` still takes an independent
   `GraphicAssetReadPort` and binds only the delivered bytes' SHA-256 and length. Binding a consumed asset to the
   **candidate's own** root evidence requires the accepted graphic-delivery preparation to run per candidate — the
   obligation inventory, the approved media inspection (format, safety, bounded decode) for each referenced asset, and
   the retained immutable approved output with its derived public URL — and to fold those content identities into the
   candidate digest. That is a staged pipeline of its own, not a parameter change, and doing it half-way would bind a
   digest to bytes whose format was never inspected. The current state refuses an undelivered asset and never accepts
   arbitrary bytes as an image, which is the fail-closed half of the requirement.
2. **C1 per-fixture diagnosis — not completed.** The R35 divergence set (76 CommonMark, 2 admitted GFM) is still
   recorded as one reason. The order correctly rejects that: `602` and `608` are *malformed autolink* fixtures, not raw
   HTML, so the set must be split by running **pure CommonMark options** (no GFM) and the **admitted GFM options**
   separately, enabling raw-HTML pass-through only in the reference oracle, and comparing per fixture against the
   official exact output. Until that measurement exists, the honest position is the one reported: 597 of 675 fixtures
   byte-exact, 78 divergent, reason per fixture **unproven**.
3. **Unified publication candidate / self-describing artefact (§6A.8)** — unchanged from R35: staging exists, the
   envelope does not, and the observation-window limitation plus the quiescent-source requirement still stand.
4. **Residual probe→read movement** — the R35 two-pass settle already compares identity, length, links, stamps and
   digest for every declared member, and a `Located` probe followed by `ConfirmedAbsent` is `changed-during-seal`
   (proven by the `member-disappeared` case). The narrower case the order names — a *probe* reporting located and the
   immediately following *read* reporting absent, inside one pass — is refused today as `changed-during-seal` by the
   `read_present_bytes` path, but it is not yet covered by its own named fixture.

## 7. Outcome facts

```text
property_bridge_profile=schema-2.0.0-governed-property-bridge-v1
owner_levels=entity,facet,site,page,representation
inventory_includes_undeclared_owners=true
order=parent-before-child-authored-sibling
shared_translation_reused=true
second_grammar=false
registry_version_refused_first=true
membership_bound_to_complete_inventory=true
unknown_key_refused=true
refused_level_refused=true
invalid_inheritance_refused=true
invalid_exposure_refused=true
wrong_entry_shape_refused=true
inheritance_verified=true
suppression_verified=true
private_fallback=false
effective_facts_projected=true
description_meta_only_when_public=true
property_projection_flag=true
sealed_graphic_delivery=not_completed
c1_per_fixture_diagnosis=not_completed
c1_grammar_exact=597
c1_divergent=78
c1_divergence_reason_per_fixture=unproven
self_describing_artefact=not_completed
atomic_tree_snapshot=false
new_dependency_roots=0
architecture_edges=222
mutations=0
http_listener=false
transport_adapter=false
activation=false
publication_authority=false
release_authority=false
merge=false
```

## 8. Residual scope

1. Sealed graphic/media delivery bound to candidate evidence, as described in §6.1.
2. Per-fixture C1 diagnosis with separate pure-CommonMark and admitted-GFM oracles, as described in §6.2.
3. A named fixture for probe-located→read-absent inside one pass.
4. Self-describing immutable artefact under §6A.8; atomic-tree guarantee remains unclaimed.
5. Application rendering fixtures with independently expected HTML, anchors, links and task semantics.
6. Cross-Page fragment verification; unlisted direct delivery (noindex/nofollow, no discovery); full JSON module
   coverage; HTTP transport. No listener, activation, publication, deployment or merge.

