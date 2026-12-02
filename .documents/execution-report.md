# Execution report

**Work item:** governed media delivery toward the immutable candidate and rendered Page, plus the projection
corrections and the assigned verification obligations.

```text
status=PARTIAL_BOUNDED_WITH_REPORTED_GAP
bounded_outcome=R37-PROJECTION-FACTS-AND-IN-PASS-MOVEMENT-V1
supersedes=R36-V2-GOVERNED-PROPERTY-BRIDGE-AND-EFFECTIVE-FACTS-V1
reported_gap=governed-media-delivery-not-integrated
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `3263c23b63f9328ed1ffea9971b040fb7e59ecec` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `da25d48211a5cfea8aa875876aa41170ce30e1a9` |
| Documentation synchronized from `main` (retirements included) | `436183d` |
| **Implementation and verified head** | **`aaa39154653f6d06a22e51b7d6455711c3b1d182`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The unproven media claim is withdrawn, not repeated

R36 reported that the sealed path refused undelivered assets and never accepted arbitrary bytes as an image. The work
order is right that only the first half was true: `project_sealed_page_v1` accepts **any** present byte sequence whose
length agrees with the port's report and records its SHA-256, so nothing about format, class or provenance is checked.
That property was **unproven**, and it is now recorded as such rather than claimed.

Why the integration did not land this run, stated precisely:

1. The accepted inspection result `GraphicImageInspectionV1` exposes readers only — no constructor — and carries an
   obligation, an independently re-derived geometry, two digests and worker facts. A test cannot fabricate one, so any
   wiring I could have written this run would have been untestable code asserting a property nobody exercised.
2. The accepted entry point `prepare_mixed_graphic_package_v1` consumes a `GraphicCascadeInputV1`, which needs a
   `ValidatedPropertyInputV1`, a `PlatformGraphicBaselineV1` and per-owner `OwnerGraphicSelectionsV1`. The bridge
   therefore is **v2 tree → cascade input**, and it must be built before a package or a delivery record can exist.
3. The order forbids a competing media reader, so inventing a parallel single-asset sequencer that calls the worker
   port directly was rejected: that is exactly the duplication the order names.

Consequence: `sealed_graphic_delivery` does not exist yet, the raw asset port still serves the sealed path, and no part
of the acceptance claim rests on it. This is the first item of the next run.

## 3. Movement inside one seal pass is now refused

`read_member` recorded a member whose **own probe located it** and whose **own read found it gone** as
`MemberEvidenceV1::ConfirmedAbsent`, which contradicts the settle contract: a positive absence must be observed, not
inferred from a disappearance. It is now `ChangedDuringSeal` with detail `read-absent`. The probe/read comparison also
covers the **link count and both timestamps** in addition to identity and length, so a timestamp-only change and a
link-count change refuse inside the pass instead of surviving to settle. The portable content digest and the
host-specific `physical_evidence_digest_v1` split is unchanged.

Named regressions (`tests/candidate_seal.rs`, new `VanishOnRead` movement):
`n150_01` member vanishes between its own probe and read → `read-absent`; `n150_02` identical-bytes replacement by a
different object and a same-size rewrite both refuse. The pre-existing settle cases still pass, including
`member-disappeared`, `member-appeared`, same-size rewrite and identity replacement across passes.


## 4. Projection corrections

| Defect the order named | Correction |
|---|---|
| `.first()` dropped background layers | every ordered effective public value of every graphic key is projected |
| the reference string lost its namespace | `ProjectedGraphicV1` carries role, typed `AssetNamespace` and the authored reference |
| governed location facts were absent | `ProjectedLocationFactV1` carries fact id, kind and the authored field order |
| inert count in production facts | removed; `effective_fact_count()` now counts real facts including graphics and locations |
| document metadata | `<title>` is the catalogue's effective public `seo.title`; the H1 stays the rendered content's own |
| description escaping | unchanged and still applied to the emitted meta element |
| internal provenance or fallback exposed | none: only `public` values are read, so an internal-only key projects nothing |

Evidence (`tests/property_bridge.rs`, rewritten from presence to exact assertions):
`n149_01` asserts the **exact** 11-owner lineage and order, including undeclared owners and the same Page id under a
disjoint Facet and Site, plus the exact ordered declaring owners. `n149_02` asserts exact public values: one title,
four ordered background layers with `entity`/`platform`/`entity`/`entity` namespaces, the single public logo, an
**internal-only** key projecting nothing, undeclared keys projecting nothing, the inherited location fact with
`countryCode`, `locality`, `namedPlace` in authored order, suppression leaving exactly `["Notes only"]`, and the
disjoint repeated Page id resolving to `["Archive home"]`. `n149_03` asserts **refusal kinds**, not presence: unknown
key → `PROPERTY_UNKNOWN_KEY`; Entity-level `seo` → declaration refused; invalid inheritance, invalid exposure, wrong
entry shape and unknown location field → declaration refused; and cardinality, which is a resolution rule, proven
where it happens — the declarations validate, and resolution refuses `PROPERTY_RESOLUTION_REFUSED` because two
effective values exceed the accepted maximum of one **before** public filtering hides one of them.

## 5. Two-host verification

Technical run **`46886767886`** at `aaa3915`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143479910542` | success |
| `verify (windows-2025)` | `143479911308` | success |
| `avif-reference-oracle` | `143479911239` | success |

Local gates (WSL Ubuntu 26.04): `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -D warnings` **zero** findings; `check-architecture` **legal**
`packages=4 targets=51 files=107 edges=222` — no dependency, edge or check moved.

Suites: `property_bridge` **3**, `candidate_seal` **8** (locally 7 pass and `n147_05` fails loudly without
`SOLO_TEST_SOURCE_FS_ROOT`, which CI provisions — it passed there), `page_rendering` **5**,
`page_delivery_preparation` **3**, `markdown_conformance` **2**, `request_resolution` **13**, `route_ledger` **9**,
`site_addressing` **11**, `publication_manifest` **29**, `source_body_preflight` **18**, `host_conformance` **7**.

## 6. Remaining gaps, stated exactly

1. **Governed media delivery — not integrated.** The v2 → `GraphicCascadeInputV1` bridge (validated input, baseline,
   per-owner selections) must exist first, then `prepare_mixed_graphic_package_v1` supplies approved output bytes,
   content keys and delivery records, and `project_sealed_page_v1` consumes that record instead of the raw port. Until
   then no claim is made that malformed or wrong-format bytes are refused, and no public URL is derived from a source
   path.
2. **C1 diagnostic baseline — not completed.** No pure-CommonMark oracle, no separate admitted-GFM run, no per-fixture
   differences beyond the R35 totals (597 exact, 78 divergent). The raw-HTML attribution remains a hypothesis, and
   `602`/`608` remain unexplained rather than explained away.
3. **Immutable artefact envelope (§6A.8)** — unchanged; the two-pass observation window and the quiescent-source
   requirement still stand, and no whole-candidate atomic snapshot is claimed.
4. Application-output rendering fixtures, cross-Page fragment verification, unlisted direct delivery, full JSON module
   coverage and HTTP transport remain open.

## 7. Outcome facts

```text
seal_in_pass_movement=refused
seal_probe_read_compares=identity,length,links,stamps,digest
seal_read_absent_detail=read-absent
graphic_values_per_key=all-ordered
graphic_namespace=typed
background_layers=4
location_facts=projected-typed
internal_only_key=projects-nothing
document_title=effective-public-seo-title
h1=content-own
inert_count_in_facts=false
property_bridge_order=exact
refusal_kinds=asserted
cardinality=proven-at-resolution
governed_media_delivery=not_integrated
arbitrary_image_bytes_refused=unproven
c1_pure_commonmark_oracle=not_run
c1_per_fixture_diagnosis=not_completed
self_describing_artefact=not_completed
atomic_tree_snapshot=false
new_dependency_roots=0
architecture_edges=222
http_listener=false
activation=false
publication_authority=false
merge=false
```
