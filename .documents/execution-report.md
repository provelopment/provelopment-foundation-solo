# Execution report

**Work item:** R90 — independent delivery evidence at the existing projection/delivery boundary.

```text
status=DELIVERY_BOUNDARY_PROOF_VERIFIED_ROUTE_DIVERSITY_OPEN
start_revision=dabd62f
verified_head=b9c93c4
verified_run=47604064702
delivery_surface=projections_approved_associations_projectedmedia
content_key=exact_sha256_digest_plus_authored_extension
geometry=png_ihdr_equality_and_svg_nonzero
provenance=owner_reference_namespace_entry_order_per_association
urls=exact_per_site_base_plus_reserved_namespace_plus_key
allocation=shares_allocation_with_both_payloads_across_facets
acquired_asset_changed=false
unicode_route=none
public_alias=none
repeated_id_isolation=none
retained_catalogue_capability=none
windows_trusted_parent=none
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47604064702`** at `b9c93c4`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`), on the first attempt.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `dabd62f6497dd6df7630caf07ed6fe5ff10cd9b2` (verified R89) |
| Delivery-boundary proof (`r90_01`) | `b9c93c4` (**verified**, `47604064702`) |
| `main` documentation synchronised at the start | `7e48604` |

## 2. What `r90_01` proves, and where

It reads exactly the interfaces the renderer and the artefact consume — `UnifiedCandidateV1::projections`,
`OwnerProjectionV1::{is_required, approved, refusal_code}`, `DeliveryIndexV1::associations`,
`DeliveryAssociationV1`, `ProjectedMediaV1` — and asserts, with no artefact involved:

- **Exact authored obligations**: four qualified authored acquisitions (two graphics declared by each of the two Facets)
  against two approved, required projections.
- **Exact canonical content keys**: `sha256/<digest>.<authored extension>` — an equality, not a substring — where the
  digest is recomputed here from the retained bytes via `publication_artefact_sha256_v1`, and the extension is taken from
  the canonical MIME.
- **Digest and length**: each delivery's `output_sha256`/`output_bytes` are the sha256 and byte length of exactly the
  bytes it retains.
- **Geometry**: the PNG delivery's width/height equal the width/height **its own IHDR states**, parsed from the authored
  fixture bytes; the normalised SVG delivery is required to carry non-zero geometry. No geometry was added to
  `AcquiredAssetV1`.
- **Provenance and order**: every ordered association keeps its `entry_position` equal to the package's own entry index,
  names the same content key, digest and effective owner as the payload it delivers, keeps the same authored
  `reference`, and reports the namespace it was authored in (`entity` for the PNG, `platform` for the catalogue SVG).
- **Exact per-Site URLs**: each emitted path is asserted equal to *Site base + reserved media namespace + that exact key*,
  for both fixture Sites, and each payload is delivered under **exactly one URL per Site** (two URLs per payload, none
  invented, none shared between Sites).
- **Actual shared allocation identity**: `shares_allocation_with` is asserted for both payloads across the two Facets —
  the same immutable allocation, not merely equal bytes.

Preserved unchanged from R89: the mixed-fixture pins (manifest/candidate/catalogue/library), retained catalogue copy
identity, PNG source-to-output identity with SVG normalised-output derivation, cross-body and cross-Site exclusion, the
revision-mismatch refusal (`r89_02`), the Linux parent-ownership trust, resolver encoding and persistence.

Local gates: `cargo check --tests -p solo-cli` clean, `cargo fmt` clean; the governed package gate still cannot run on
this workstation (`catalogue-unavailable`), so the executed evidence for `r90_01` and every other governed case is hosted
CI on both operating systems.

## 3. Unmet acceptance criteria

1. **No Unicode route, sensitive-spelling or public-alias case was executed.** The product modules for Unicode literals,
   bidi/confusable handling and the visibility policy exist, but no fixture authors a Unicode path, a case-insensitive
   canonical spelling, or an alias that must resolve to its canonical target, so none is proven by projection.
2. **Public/unlisted separation and a dedicated unsupported-required-unlisted refusal are not executed**, and the JSON
   residual is covered only by the accepted `r72_01`.
3. **Repeated-local-ID source and body isolation is not extended**: `r86_02` keeps its accepted assertions; the selected
   locator and distinct-body-marker checks were added to the mixed fixture only.
4. **Retained Platform catalogue acquisition and closing revision binding through the existing `read_catalogue`
   capability is not established**: the R89 evidence binds the pin to the installed catalogue bytes and to the
   disposable copy, but not through that capability seam with a closing revision check.
5. **Windows trusted-parent ACL enforcement is unchanged** — no explicit trusted-ACL or documented enforceable-boundary
   check was added; the accepted created-handle and post-open agreement mechanisms are untouched.
6. **Semantic inventory validation defects remain**: matching-anchor malformed declarations before transfer, expected
   digest precedence over malformed records, listing limits derived from each host's legal maximum generated filename,
   symmetric pre-create/pre-transfer limits and the final bounded name re-list are all still open.
7. The N102 isolation canary did not recur in this round's run; the R89 `refused=<step>` instrumentation stands and no
   retry was treated as a fix.
8. No merge, activation, publication, deployment or release exists, and none was attempted.
