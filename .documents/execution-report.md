# Execution report

**Work item:** R43 — unify the candidate and render actual governed graphics into its Page.

```text
status=PRIMARY_REQUIREMENT_MET
integrated_html=real_body_plus_referenced_favicon_and_logo
media_references=derived_content_paths_under_one_reserved_prefix
candidate_root_binding=seal_and_package_share_one_held_root_or_refuse
owner_binding=package_owner_must_equal_sealed_owner
empty_media_bypass=closed_by_per_graphic_completeness
retained_media=immutable_package_bytes_bound_into_the_page_identity
serving_authority=false
publication_authority=false
```

A schema 2.0.0 candidate now produces approved retained media, seals its own sources through the **same held
Entity root**, and renders a Page whose HTML references those graphics by a derived content-addressed path.
The two substitution risks the review named and the empty-media bypass are refused by kind, on Ubuntu and
Windows.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `07ec2d0` |
| Documentation synchronized from `main` | `1a374fc` |
| Root/owner binding, completeness, HTML references | `11dbfce` |
| Content-key shape correction for the derived path | `2b6892c` |
| **Verified head** | **`2b6892c`** |
| `main` before this report | `abc4a86` |

Branch `solo-wo-118-avif-v4-r01` remains unmerged; `main` carries documentation only.

## 2. Candidate-root substitution

* `SourceReadPort` gained one defaulted query, `root_evidence()`, returning the physical identity of the single
  root a port reads through. `ContentRootCapability` returns its own held handle's identity; in-memory ports
  return nothing, so they cannot claim a root.
* `SealedCandidateV1` records the evidence of the root it sealed through.
* `ApprovedV2PackageV1` records the root it was prepared through, and the **only** constructor that can set it
  is `prepare_v2_graphic_package_from_held_roots_v1`, which takes the held capability and reads the evidence
  from it. The generic entry point records `None`, and its setter is private.
* `project_sealed_page_v1` refuses `ForeignRoot` unless the media's root equals the seal's root, so a package
  prepared from root A cannot be attached to a body sealed from root B even when both hold the same manifest
  bytes.

## 3. Owner substitution

The approved media carry the owner the package was prepared for, and the projection refuses
`OwnerSubstitution` when it is not the sealed owner. A package prepared for another branch can no longer be
attached to this Page.

## 4. The empty-media bypass

The projection now requires exactly one media item per eligible effective public graphic the page selects
(`MediaIncomplete` when one is missing, `MediaForeignRole` when one is duplicated or unselected), so neither an
empty nor a partial media set can silently drop or add a graphic. The test seam stays empty by construction —
no bytes, no key, no owner — and is refused outright whenever the page selects a graphic.

## 5. Actual HTML graphic references

* The favicon is emitted as `<link rel="icon" type="image/png" href="…">`; the logo as
  `<header><img src="…" alt="<document title>" width="…" height="…"></header>`.
* Both paths are derived from the approved content key alone:
  `{site base}/_solo/media/sha256/<64 lowercase hex>.<safe extension>`. The digest is checked byte by byte and
  the extension is a short lowercase alphanumeric token, so the path carries no scheme, no traversal and no
  authored filename.
* `RESERVED_MEDIA_ROUTE_PREFIX_V1` is documented as a **derived identity path** under a reserved routing
  contract for a later transport. `PAGE_PROJECTION_GRANTS_SERVING_AUTHORITY_V1` stays `false`: emitting a
  reference grants no authority, and a content key is still not a URL.
* Every other role (for example the background) stays a typed ordered record on the Page; no presentation is
  invented for it, and no graphic role is invented at all. A body that names its own Markdown image still
  refuses `DirectImageUnsupported`.

## 6. Executed cases and two-host evidence

Run **`47036889020`** at `2b6892c`, attempt 1 — all three jobs success: `verify (ubuntu-24.04)`
`144015235622`, `verify (windows-2025)` `144015235893`, `avif-reference-oracle` `144015235938`.

| Case | What it proves | Ubuntu | Windows |
|---|---|---|---|
| `r42_01_governed_media_render_into_the_candidate_bound_page` | The authored body is the document and the governed graphics are referenced: the exact `<link rel="icon" …>` and `<img src=… alt="Home">` derived from the media content keys; three media items whose bytes equal the package's retained payloads with independently recomputed digests; 2×2 PNG favicon with no slot identity; Platform SVG logo; content-key delivered identities; bound candidate digest | ok | ok |
| `r43_01_media_from_another_entity_root_is_refused` | Package from root A, seal from root B holding the same manifest bytes and body but different asset bytes → `ForeignRoot` | ok | ok |
| `r43_02_missing_media_refuses_instead_of_dropping_a_graphic` | A page that selects a favicon and receives the empty seam → `MediaIncomplete` | ok | ok |
| `r42_02_direct_markdown_images_are_refused_by_the_governed_page` | A body naming `images/picture.webp` → `DirectImageUnsupported` | ok | ok |
| `r40_01…05`, `n130_04`, `n147_06` | Retained media, verified parity binding, empty no-graphic package, malformed/missing/internal refusals, limits and atomic refusal, and a sealed page that re-reads nothing — all unchanged | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**; `cargo test --workspace` green except the five accepted R03
reflink snapshot proofs, which need the CI btrfs mount and run there.

## 7. Files touched

| File | Change |
|---|---|
| `crates/solo-application/src/source_read.rs` | Defaulted `SourceReadPort::root_evidence()` |
| `crates/solo-adapters/src/source_read.rs` | `ContentRootCapability` states its held handle's identity |
| `crates/solo-adapters/src/candidate_seal.rs` | `SealedCandidateV1` records the root it read |
| `crates/solo-adapters/src/governed_graphic_delivery.rs` | Root evidence on the approved package, private setter, `prepare_v2_graphic_package_from_held_roots_v1` |
| `crates/solo-adapters/src/page_projection.rs` | Root and owner binding, per-graphic completeness, `RenderedGraphicMediaV1`, `media_path`, reserved media prefix, favicon/logo markup, four new refusal kinds |
| `crates/solo-adapters/src/lib.rs` | Exports the new constructor, constants and refusal surface |
| `crates/solo-cli/tests/governed_v2_package.rs` | `r42_01` now asserts the derived references; new `r43_01` (foreign root) and `r43_02` (missing media) |

## 8. Residual scope

1. Unlisted direct delivery; the direct-content acquisition and governed URL mapping that direct Markdown
   images would need before they can be admitted.
2. Typed public location values, secondary source-read evidence, the separate pure-CommonMark and admitted-GFM
   oracles, and the self-describing artefact envelope.
3. JSON modules and a transport that actually answers the reserved media prefix. The prefix is emitted, and no
   component serves it yet: the projection deliberately grants no serving authority.
4. The seal remains a two-pass observation proof, not an atomic whole-candidate snapshot, and it says so.

## 9. Outcome facts

```text
package_root_evidence=held_capability_identity
seal_root_evidence=recorded
page_media_root_binding=enforced
page_media_owner_binding=enforced
media_completeness=one_item_per_selected_graphic
empty_seam_with_selected_graphic=refused_media-incomplete
html_favicon=<link rel="icon" type="image/png" href="/_solo/media/sha256/…">
html_logo=<img src="/_solo/media/sha256/…" alt="<title>" width height>
content_key_shape=sha256/<64 lowercase hex>.<safe extension>
reserved_prefix=/_solo/media
serving_authority=false
publication_authority=false
new_dependency_roots=0
architecture_edges=222
live_listener=false
activation=false
merge=false
```

