# Execution report

**Work item:** R41 — materialise validated legacy effective graphics through the governed package machinery.

```text
status=PRIMARY_REQUIREMENT_MET
native_case=executed_on_both_hosts
retained_media_from_v2_candidate=real_bytes_independent_digest_geometry_owner_visibility
parity_property_resolution=unchanged
v2_selection_grammar=not_introduced
platform_defaults=not_activated
publication_authority=false
```

The R39/R40 acceptance unit is met. A schema 2.0.0 candidate now produces **real retained media** through
the accepted confined readers, workers and driver, on Ubuntu and Windows, from the native integration target
— and parity-mode property resolution is untouched, no v2 selection grammar exists and no Platform default
was activated.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `c4f53efd992741d48e0db4df3085891cc5532b2f` |
| Documentation synchronized from `main` | `5e530ca` |
| Materialisation through the shared step | `3b52417` |
| N130 parity expectation and payload counting | `c411832`, `0e3f257` |
| **Verified head** | **`0e3f257`** |
| `main` before this report | `e820f84` |

Branch `solo-wo-118-avif-v4-r01` remains unmerged; `main` carries documentation only.

## 2. What the approved decision changed, exactly

**Resolution is untouched.** `resolve_parity_graph` still returns the legacy effective values, the authored
exposure and the origin owner. A candidate that registers no default and authors no selection still resolves
byte-identically, so "installing a library changes nothing" still holds at the resolution layer.

**Materialisation is where the values now reach the package.**
`crates/solo-application/src/graphic_delivery_preparation.rs`:

* `select_package_records` branches once: a candidate whose roles carry no slots is the parity case.
* The parity branch walks `role.legacy()`, keeps the values whose authored exposure is public — which is
  exactly the accepted legacy public projection, because that projection is the public filter over the same
  resolved list — and takes the graphic reference and the origin owner from the value itself.
* `locate_legacy_inspection` pairs each value with its planned obligation by role, namespace, reference and
  declaring owner; two matches are ambiguous, none is another candidate.
* `materialise_slot_v1` is the **one** materialisation step, shared by both modes: the accepted digest
  recheck, staging, content key, payload coalescing, quota enforcement and entry construction are the
  accepted ones, moved verbatim and called from both branches. There is no second implementation to drift.
* The slot-aware branch keeps its own public-projection check and its Platform root-registration approval
  check untouched.
* The parity slot name is the accepted constant `GRAPHIC_PRIMARY_SLOT_V1`; no slot identity is invented.

## 3. Executed cases and two-host evidence

Run **`47022467264`** at `0e3f257`, attempt 1 — all three jobs success: `verify (ubuntu-24.04)`
`143967324097`, `verify (windows-2025)` `143967323932`, `avif-reference-oracle` `143967323629`.

| Case | What it proves | Ubuntu | Windows |
|---|---|---|---|
| `r40_01_mixed_v2_candidate_retains_real_media` | Platform SVG logo + Entity PNG background/favicon: three entries, real retained bytes, each digest recomputed from the bytes handed back, 2×2 geometry, Entity and Platform namespaces, derived content keys, the authoring Entity as winning owner, ledger-derived public intent, manifest revision bound | ok | ok |
| `r40_02_entity_only_candidate_packages_without_platform_reads` | Verified parity binding, no Platform read, no promotion, two retained payloads | ok | ok |
| `r40_03_candidate_without_graphics_packages_empty` | Nothing authored, nothing planned, nothing retained | ok | ok |
| `r40_04_malformed_and_missing_sources_refuse_whole_package` | Non-image bytes and an absent source each refuse the whole candidate | ok | ok |
| `r40_05_internal_invalid_obligation_refuses_whole_candidate` | An invalid obligation behind an `internal` exposure still refuses the whole candidate | ok | ok |
| `n130_04_deterministic_package_limits_and_authority` | Quotas and atomic refusal unchanged; the parity package now carries its authored public value with the parity slot, real geometry, a real digest and a positive total, while still asserting no publication authority and no routed URL | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero** findings; `check-architecture` **legal** `packages=4
targets=53 files=110 edges=222` — no new dependency, no new edge; `cargo test --workspace` green except the
five accepted R03 reflink snapshot proofs, which cannot run on this host's filesystem and run in the CI
btrfs mount instead.

## 4. The accepted test that had to change, and why that is not a weakened gate

`n130_04` asserted that a parity candidate packages **nothing**:

```text
assert!(parity.entries().is_empty(), "a parity candidate carries no slot identity to package");
assert!(parity.payload_manifest().is_empty());
assert_eq!(parity.total_bytes(), 0);
assert!(!parity.discoverable());
```

That assertion encoded exactly the gap the Owner decision removes, so it cannot survive unchanged. It now
asserts the new truth with the same strictness and keeps every invariant it existed to protect:

* one authored public legacy value → one entry, one payload, the accepted parity slot, real geometry, a real
  digest and a positive package total;
* the value's identity is the **authoring owner**, so nothing was defaulted — no registration was supplied
  and none was invented;
* `!publication_authority()` and `!routes_any_url()` are still asserted, so the package still carries no
  serving authority;
* `discoverable()` is now asserted **true**, which is the intended consequence for an *authored public*
  value; an unlisted or internal candidate still produces nothing.

The package total is also compared against the sum over **distinct content identities**, never over entries,
and the R40 case asserts the entry-byte sum can only be the greater of the two — two identical PNGs share one
payload, and counting entries would double count.

## 5. Residual scope

1. Renderer integration: bind the approved delivery into candidate-bound Page composition; the raw
   `GraphicAssetReadPort` in `project_sealed_page_v1` is unchanged, and direct Markdown images still have no
   governed mapping and must refuse.
2. Typed public location values; secondary source-read evidence; C1 separate pure-CommonMark and
   admitted-GFM oracles; self-describing artefact envelope; unlisted direct delivery; JSON modules;
   transport.

## 6. Outcome facts

```text
native_target=separate
native_case_executed=both_hosts
retained_payloads=r40_01:3 r40_02:2 r40_03:0
independent_digest_recomputation=yes
geometry=asserted
role_namespace_content_key=asserted
winning_owner=authoring_entity
visibility=derived_from_accepted_ledger
manifest_revision=bound
parity_resolution=byte_identical
new_resolution_semantics=none
materialisation_implementations=1
v2_selection_grammar=none
platform_defaults_activated=none
new_dependency_roots=0
architecture_edges=222
publication_authority=false
http_listener=false
activation=false
merge=false
```

