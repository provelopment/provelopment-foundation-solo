# Execution report

**Work item:** R119 — package/association provenance. **No production or test code was added this window**; this
report states the blocker precisely rather than claiming progress, because the remaining strand cannot be completed
and verified inside one execution window here.

```text
status=BLOCKED ON VERIFICATION COST (see §2); no new commit on the technical branch
head=3d339e2 (unchanged, two-host green — run 48523129727)
start=3d339e2 (accepted layered legacy provenance); docs from main b9e8dd8
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. What this window established about the interfaces (read, not guessed)

The MCA's steer is right: the facts exist. `DeliveryAssociationV1` (`page_projection.rs`) carries the whole private
Page association — `entry_position`, `content_key`, `suffix`, `emitted_path`, `role`, `slot`, `namespace`, `reference`,
`origin_local_index`, `declaring_owner`, `effective_owner`, `output_sha256` — and production already enforces the join
from the other side: `RenderedGraphicMediaV1::derive` refuses a record whose ordered association names another owner,
another emitted path or another role (`MediaSourceMismatch`/`provenance`), and `verify_ordered_provenance_v1` refuses
any reordered, missing, extra or substituted entry.

What production does **not** expose to a cheap fixture is a `DeliveryAssociationV1` produced from a real prepared
package: the type is built inside the projection pipeline from `package.entries()` plus the Page's projected graphics.
The existing `ordered_provenance_tests` therefore construct associations by hand, and the only real-package seam
(`TestPreparedEntryV1` in `graphic_image_inspection.rs`) maps exactly the fields the *package entry* carries —
content key, role, slot, mime, format, geometry, source/output digests, payload — and none of the association-only
fields, because the package entry genuinely does not carry them.

## 2. The blocker, stated as a cost rather than a preference

Asserting reference/owner/ordinal/order facts *from a real package* requires driving
`prepare_mixed_graphic_package_v1` **and** `project_candidate_page_v1` to a projected Page, i.e. the
`governed_v2_package.rs` harness (candidate seal, acquisition, adapters, snapshot, ledger, projection), and that suite
does not run locally: whole-path suites report `catalogue-unavailable: Unsupported` here, and the five
`source_read_native::snapshot_proofs` cases fail on reflink support alone. Every iteration on such a fixture is therefore
a push plus a full CI round-trip (≈8–10 minutes each), and the harness is thousands of lines I did not have budget in
this window to read well enough to extend safely.

Two honest options were available, and I rejected both as worse than reporting:
- extend `TestPreparedEntryV1` with association-only fields the production package does not carry — that would assert
  values the package never produced, which is the "no invented facts" line the plan draws;
- assert association provenance through the hand-built fixtures — already covered by the accepted
  `ordered_provenance_tests`, so it would be another standalone defensive increment, which the MCA has excluded.

## 3. Accepted evidence still standing (unchanged)

Layered legacy acquisition provenance with distinct declaring owners, per-owner local ordinals `[0, 0]` and authored
exposure; Serve/Redirect owner, missing-target and visibility disagreements with their controls; the extracted
`require_rendered_visibility_v1` validation; ledger-derived visibility selection; derived-media-address refusal;
canonicalised media host; exact 404 slash contract; public-intent correspondence.

## 4. The next move, concretely

1. In `crates/solo-cli/tests/governed_v2_package.rs`, take an existing projected-Page fixture and assert
   `page.associations()` entry by entry against the prepared package's `entries()`: `entry_position` sequence,
   `reference`, `declaring_owner` vs `effective_owner`, `origin_local_index`, `slot == None` for legacy values, and
   `output_sha256` equal to the payload's digest — the association is the join, and both sides now exist.
2. Then the same fixture supplies the sealed-delivery side (retained bytes, SVG geometry/attributes) and the
   configured-HTTP media response (`respond_payload_v1`, mixed-case `Host`).
3. Routing residue after that: alias and locale-spelling corrections, locale status/cache/Vary/body bytes, Site-base
   location/status, unlisted alias refusal, traversal output, disjoint non-root bindings, alias/entry exclusion.

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `3d339e2`, clean, unmerged, two-host green at run 48523129727. This report is the only
change on `main`. I did not push an unverified commit to make the window look productive.
