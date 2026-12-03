# Execution report

**Work item:** R44 — the unified source/media candidate and its immutable delivery index.

```text
status=PRIMARY_REQUIREMENT_MET
unified_candidate=one_held_root_one_revision_one_owner
media_token_supplied_by_caller=none
delivery_index=immutable_ordered_records_per_content_identity
provenance=role_slot_namespace_reference_origin_index_per_source
validation_boundary=role_namespace_reference_match
html_graphics=favicon_link_and_logo_image_from_index_records
serving_authority=false
publication_authority=false
```

A schema 2.0.0 candidate is now one object: its sealed sources and its approved media come from the same held
Entity root capability, in the same revision, for the same owner, and the Page that renders it carries an
immutable delivery index mapping every derived path to exactly the payload it delivers. Verified on Ubuntu and
Windows.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `2b6892c` |
| Documentation synchronized from `main` | `0182f71` |
| Unified candidate, delivery index, provenance | `a06c673` |
| Index deduplicated by content identity | `461cc05` |
| Typed sources per delivery record | `5e99986` |
| **Verified head** | **`5e99986`** |
| `main` before this report | `6de7a25` |

Branch `solo-wo-118-avif-v4-r01` remains unmerged; `main` carries documentation only.

## 2. Unified source/media candidate

`unify_candidate_v1` takes **one** held Entity root capability and one verified Platform library root: it seals
the candidate's sources through the capability, approves the authored graphics through the same capability, and
refuses when the two halves disagree about the manifest or the root (`revision-mismatch`), or when the capability
cannot state its root (`root-unavailable`). `UnifiedCandidateV1` carries the seal, the approved package, the
media and the index; `project_sealed_page_v1` is gone and `project_candidate_page_v1(&UnifiedCandidateV1, …)` is
the only way a Page receives governed media.

The independently supplied media value and its `#[doc(hidden)]` empty seam are deleted. A renderer can no longer
be handed a manifest-only media token, and no test can fabricate retained bytes or an empty media set for a
candidate that authored graphics. The substitution negatives the old seam made constructible are removed with
it; `r44_02` keeps the accepted no-graphic case as a real unified candidate.

## 3. Immutable delivery index

`DeliveryIndexV1` is built once, from the approved entries, in their order. It holds **one record per distinct
retained payload**, so `index.len()` equals the package's distinct payload count, and a record names every
authored source that resolves to it:

* derived path suffix under `/_solo/media/sha256/<64 lowercase hex>.<safe extension>`;
* content key, output digest, exact byte length, MIME, geometry;
* one `DeliverySourceV1` per authored value: role, slot identity (`None` for the parity envelope), namespace,
  reference and origin local index.

A second source at the same path must agree on digest, length and MIME or the index refuses
(`media-source-mismatch`). The Page carries the candidate's own records unchanged, and the favicon link and logo
image are emitted from those exact suffixes, so every emitted path is a record and every record is reachable at

## 4. Provenance and the validation boundary

A package entry now records the authored reference and the winning value's origin local index; both travel
through the governed payload into the projected media and into the delivery sources. The Page matches each
eligible effective graphic by **role, namespace and authored reference**:

| Situation | Refusal |
|---|---|
| No media for a selected graphic | `media-incomplete` |
| Media for the role but a different source | `media-source-mismatch` |
| Duplicated or unselected media | `media-foreign-role` |
| Media from another revision | `foreign-revision` |
| Media approved for another owner | `owner-substitution` |
| Media read through another root | `foreign-root` |
| A body naming its own Markdown image | `direct-image-unsupported` |
| A content key outside the accepted shape | `media-reference-invalid` |

## 5. Executed cases and two-host evidence

Run **`47043956504`** at `5e99986`, attempt 1 — all three jobs success: `verify (ubuntu-24.04)`
`144038973024`, `verify (windows-2025)` `144038972932`, `avif-reference-oracle` `144038972689`.

| Case | What it proves | Ubuntu | Windows |
|---|---|---|---|
| `r42_01_governed_media_render_into_the_candidate_bound_page` | One unified candidate; the exact `<link rel="icon">` and `<img src=… alt="Home">`; three media whose bytes equal the retained payloads with independently recomputed digests; delivered pairs equal the records; bound candidate digest | ok | ok |
| `r44_01_delivery_index_maps_every_reference_to_its_retained_payload` | Index length equals the distinct payload count; every entry maps to a record naming its source; every record's bytes re-hash to its digest and length; the favicon record's provenance; the background shares that one delivery and gets no invented presentation | ok | ok |
| `r44_02_no_graphic_candidate_renders_with_an_empty_delivery_index` | A real no-graphic candidate unifies, renders with an empty index and no media element, and its body digest equals the seal's chosen digest | ok | ok |
| `r42_02_direct_markdown_images_are_refused_by_the_governed_page` | `images/picture.webp` → `direct-image-unsupported` | ok | ok |
| `r40_01…05`, `n130_04`, `n147_06` | Retained media, verified parity binding, empty no-graphic package, malformed/missing/internal refusals, limits and atomic refusal, and the seal's own carried body | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**; `cargo test --workspace` green except the five accepted R03
reflink snapshot proofs, which need the CI btrfs mount and run there.

its own path.

## 6. Files touched

| File | Change |
|---|---|
| `crates/solo-application/src/graphic_delivery_preparation.rs` | Package entry records the authored reference and origin local index; both travel with the entry |
| `crates/solo-adapters/src/governed_graphic_delivery.rs` | Payload provenance, `UnifiedCandidateV1` + `unify_candidate_v1`, media items built from approved entries |
| `crates/solo-adapters/src/page_projection.rs` | `DeliveryIndexV1` / `DeliveryRecordV1` / `DeliverySourceV1`, `project_candidate_page_v1`, source-exact completeness, records on the Page |
| `crates/solo-adapters/src/lib.rs` | Exports the unified candidate, index and record surface |
| `crates/solo-adapters/tests/candidate_seal.rs` | `n147_06` keeps its seal-side assertions and names where the render cases now live |
| `crates/solo-cli/tests/governed_v2_package.rs` | `r42_01`/`r42_02` render through the unified candidate; new `r44_01` (index, provenance, records) and `r44_02` (no-graphic candidate) |

## 7. Residual scope

1. Unlisted direct delivery; the shared direct-content acquisition and governed URL mapping that direct Markdown
   images would need before they can be admitted.
2. Typed public location values, secondary source-read evidence, the separate pure-CommonMark and admitted-GFM
   oracles, and the self-describing stored artefact.
3. JSON modules and a transport that answers the reserved media prefix. The prefix is emitted and indexed, and no
   component serves it yet: the projection deliberately grants no serving authority.
4. The seal remains a two-pass observation proof, not an atomic whole-candidate snapshot, and it says so.

## 8. Outcome facts

```text
candidate_halves=seal_and_package_from_one_held_capability
seal_root_evidence=recorded_and_compared
page_media_owner_binding=enforced
page_media_root_binding=enforced
index_records=one_per_distinct_payload
index_order=approved_entry_order
record_sources=typed_per_authored_value
emitted_references=record_suffixes_only
media_completeness=role_namespace_and_reference
html_favicon=<link rel="icon" type="image/png" href="/_solo/media/sha256/…">
html_logo=<img src="/_solo/media/sha256/…" alt="<title>" width height>
serving_authority=false
publication_authority=false
new_dependency_roots=0
architecture_edges=222
live_listener=false
activation=false
merge=false
```

