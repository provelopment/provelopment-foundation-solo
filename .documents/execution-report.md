# Execution report

**Work item:** R42 — close the package-boundary defects and integrate governed media into candidate-bound Page rendering.

```text
status=PRIMARY_REQUIREMENT_MET
package_boundary_defects=closed
renderer_integration=approved_media_bound_into_the_candidate_page
integrated_html=real_body_no_invented_media_url
retained_media=immutable_package_bytes_bound_into_the_page_identity
raw_asset_port=removed_from_the_governed_render_path
direct_markdown_images=refused_by_kind
parity_resolution=unchanged
v2_selection_grammar=none
publication_authority=false
```

The v2 candidate's approved media now render into that candidate's own Page, on Ubuntu and Windows, with the
real authored body as the document and the package's own retained bytes as the media evidence. The raw asset
port is gone from the governed render path, and a body that names its own image refuses.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `0e3f257` |
| Documentation synchronized from `main` | `0554800` |
| Boundary defects and renderer integration | `e2e9116` |
| Direct-image fixture correction | `07ec2d0` |
| **Verified head** | **`07ec2d0`** |
| `main` before this report | `1fb7f31` |

Branch `solo-wo-118-avif-v4-r01` remains unmerged; `main` carries documentation only.

## 2. Package boundary defects closed

**Legacy identity is explicit, never a guessed slot.** A package entry now records
`GraphicEntrySlotV1`: the exact slot a registration or selection named, or `LegacyEnvelope` for the parity
case, which reports **no** slot name at all. The invented `"primary"` token is gone. The public view keeps
the same typed identity; the preflight and governed views carry it through; `slot()` became `Option`, and
`payload_for_role` exists so a renderer cannot silently miss every legacy value.

**Completeness replaced the blanket count.** The parity selection tallies exactly the eligible scoped
effective public values and refuses `InspectionIncomplete` if it does not select every one of them. An
internal, suppressed, unrelated or unlisted candidate still packages empty **after** complete validation, so
the earlier `NothingRetained(plan.len())` rule — which also fired on legitimate empty packages — is removed.

**Counts are separated.** `ApprovedV2PackageV1` now reports authored obligations, selected entries, distinct
retained payloads and total bytes independently. `payload_count()` returns distinct payloads, not the plan
length; two identical PNGs are one payload and two entries.

**The parity binding is no longer trust-on-syntax.** Before a parity binding exists, the catalogue digest and
library version must be the accepted pin **and** the parsed catalogue's own version must agree with the
requested version. An arbitrary digest or mismatched catalogue can no longer present itself as verified, and
the Entity-only path still performs zero Platform asset reads.

## 3. Renderer integration

`project_sealed_page_v1` no longer takes a `&dyn GraphicAssetReadPort`. It takes
`ApprovedPageMediaV1`:

* the media must belong to **this** candidate revision, or the Page refuses `ForeignRevision("media")`;
* a body that names its own Markdown image refuses `DirectImageUnsupported` — there is no ungoverned read to
  fall back on;
* the Page carries `ProjectedMediaV1` items: role, slot identity, namespace, canonical MIME, geometry, derived
  content key, output digest and the **immutable retained bytes**;
* the delivered identity folded into `rendered_sha256` is now content-key based, not a source path.

The only production constructor is `ApprovedV2PackageV1::page_media()`. The test seam
`ApprovedPageMediaV1::test_seam_empty_v1` is empty by construction — it cannot carry bytes, a content key or a
digest — so no test can manufacture retained media evidence.

## 4. Executed cases and two-host evidence

Run **`47029278291`** at `07ec2d0`, attempt 1 — all three jobs success: `verify (ubuntu-24.04)`
`143989840930`, `verify (windows-2025)` `143989841241`, `avif-reference-oracle` `143989841366`.

| Case | What it proves | Ubuntu | Windows |
|---|---|---|---|
| `r42_01_governed_media_render_into_the_candidate_bound_page` | Real authored Markdown becomes the document (`<h1 id="home">Home</h1>`, body text, no `<img>`, no `src=`); three media items whose bytes equal the package's retained payloads and whose digests recompute; 2×2 PNG favicon with **no** slot identity; Platform SVG logo; delivered identities equal the media content keys; candidate digest and rendered digest bound | ok | ok |
| `r42_02_direct_markdown_images_are_refused_by_the_governed_page` | A body naming `images/picture.webp` refuses `DirectImageUnsupported` | ok | ok |
| `r40_01_mixed_v2_candidate_retains_real_media` | Retained media with independent digest recomputation, geometry, namespaces, winning owner, visibility, bound revision | ok | ok |
| `r40_02_entity_only_candidate_packages_without_platform_reads` | Verified parity binding, no Platform read, retained payloads | ok | ok |
| `r40_03` / `r40_04` / `r40_05` | No-graphic candidate packages empty; malformed and missing sources refuse; an invalid `internal` obligation still refuses the whole candidate | ok | ok |
| `n130_04` | Limits and atomic refusal unchanged; the parity package carries its authored value with the legacy-envelope identity, real geometry, real digest, positive total, and still no publication authority and no route | ok | ok |
| `n147_06` | A sealed page renders without re-reading; a direct Markdown image now refuses `DirectImageUnsupported`; media from another revision refuses `ForeignRevision` | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero** findings; `check-architecture` legal; `cargo test --workspace`
green except the five accepted R03 reflink snapshot proofs, which need the CI btrfs mount and run there.

## 5. Files touched

| File | Change |
|---|---|
| `crates/solo-application/src/graphic_delivery_preparation.rs` | Typed `GraphicEntrySlotV1`, completeness tally, one shared `materialise_slot_v1`, parity selection over the accepted legacy values |
| `crates/solo-application/src/graphic_visibility_preflight.rs` | Carries the typed slot identity through |
| `crates/solo-adapters/src/governed_graphic_delivery.rs` | Approved-only boundary, separated counts, accepted-pin parity binding, `page_media()`, `payload_for_role` |
| `crates/solo-adapters/src/page_projection.rs` | `ApprovedPageMediaV1` / `ProjectedMediaV1`, revision binding, direct-image refusal, content-key identity, no raw asset port |
| `crates/solo-adapters/src/graphic_image_inspection.rs`, `lib.rs` | Export the new types; test seam mirrors the token |
| `crates/solo-adapters/tests/candidate_seal.rs` | `n147_06` exercises the governed path: no re-read, direct image refused, foreign media refused |
| `crates/solo-cli/tests/governed_v2_package.rs` | `r42_01`, `r42_02`; `r40_01`/`r40_02` moved to the new counts and role lookup |
| `crates/solo-cli/tests/media_worker_host_smoke.rs` | `n130_04` parity expectation and the slot-identity accessor |

## 6. Residual scope

1. Unlisted direct delivery (an unlisted representation still produces no discoverable package entry, by
   design); typed public location values; secondary source-read evidence; C1 separate pure-CommonMark and
   admitted-GFM oracles; self-describing artefact envelope; JSON modules; transport.
2. The Page still renders Markdown only; JSON bodies remain refused by kind, unchanged.

## 7. Outcome facts

```text
package_entries=r42_01:3 r40_02:2
distinct_payloads=r42_01:2 (identical PNGs shared) r40_02:1
page_media_bytes=equal_to_approved_retained_bytes
page_media_digests=independently_recomputed
page_html=real_body_no_img_no_src
direct_markdown_image=refused_direct-image-unsupported
foreign_revision_media=refused_foreign-revision
slot_identity=explicit_or_legacy_envelope
completeness=per_eligible_value
parity_binding=accepted_pin_verified
raw_asset_port_in_render_path=none
new_dependency_roots=0
architecture_edges=222
publication_authority=false
http_listener=false
activation=false
merge=false
```

