# Execution report

**Work item:** R75 — one owner per representation, proven visibility, both-direction claim set and early verification.

```text
status=OWNER_UNIQUENESS_VISIBILITY_AND_EARLY_VERIFICATION_EXECUTED_PARTIAL
start_revision=45624a2
verified_head=ba78a36
verified_run=47478819234
owner_uniqueness=refused_even_with_distinct_urls
shared_payload_fixture=two_distinct_owners
page_visibility=persisted_inventory_v3
canonical_claim_set=checked_in_both_directions
trusted_expectation=compared_before_any_payload_read
resolver_owned_addressing=not_done
confined_bounded_io=not_done
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47478819234`** at `ba78a36`, all three jobs success. The four cases
below appear `... ok` **twice** in the log, once per host:

```text
test r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted ... ok
test r72_01_a_nonpreferred_required_page_that_cannot_render_refuses_the_whole_artefact ... ok
test r74_01_mixed_entity_and_platform_sources_are_deleted_and_the_artefact_still_reloads ... ok
test publication_artefact::artefact_tests::a_duplicate_qualified_owner_is_refused_even_with_distinct_urls ... ok
test publication_artefact::artefact_tests::a_shared_payload_resolves_at_every_exact_url_it_is_emitted_at ... ok
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `45624a2` |
| Owner uniqueness, visibility, claim set, early check | `ba78a36` (**verified**) |
| `main` before this report | `8d5156e` |

## 2. One qualified owner is one representation

`assemble` now refuses two Pages that claim the same **qualified owner**, even when their canonical URLs differ, with
`DuplicateRecord` and the owner as the detail. That was a real gap: the previous check only compared canonical URLs, so
the same owner rendered twice would have been accepted as two representations.

The fixture that hid it is corrected. `a_shared_payload_resolves_at_every_exact_url_it_is_emitted_at` used the **same**
owner for both Pages; it now uses two distinct owners (`…facet=main;site=corporate;page=home…` and
`…facet=secondary;site=corporate-secondary;page=home-secondary…`), and the regression case
`a_duplicate_qualified_owner_is_refused_even_with_distinct_urls` executes the refusal that fixture could never have
reached.

## 3. Visibility is persisted, and the claim set is checked both ways

Each Page now records the visibility the **resolver proved** — `page.facts().visibility()`, not an authored intention —
and the inventory carries it under `solo.publication-artefact.v3`. Assembly refuses any visibility that is neither
`public` nor `unlisted`, so a store cannot present a third state.

## 4. The trusted expectation is compared before anything is read

`load_expected` now compares the externally held inventory digest to the **canonical inventory body** as soon as the
inventory file has been parsed and before a single Page document or payload byte is read. A store that is not the
expected one is refused without transferring anything out of it. The self-digest in the trailer remains a separate
integrity check; the held expectation is what gates the reads.

## 5. Preserved

The R74 media namespace derivation is untouched: the expected address is still
`SiteRouteV1::new(checked origin, checked site base).emitted(media_path("", content_key))`, compared as a whole string,
with `emitted_urls` and `payload_at_url` unchanged and `assemble` still the private checked seam. The isolated mixed
Entity/Platform case still stores, drops, deletes both authored source kinds and reloads at both exact URLs.

## 6. Unmet acceptance criteria

1. **Resolver-owned canonical addressing is not done.** `split_origin_v1` is still the local origin splitting in the
   artefact, and the resolver's own validated Site binding (`OriginBindingV1` / `SiteBaseAddressV1`) was not wired into
   a canonical owner-to-resolution helper. No second resolver was introduced.
2. **The qualified Site origin is still reconstructed** from the rendered canonical URL rather than persisted from the
   resolver binding; only the base is persisted from the claim.
3. **Confined bounded artefact storage and loading is not done.** All reads remain guarded direct `std::fs` calls with
   `symlink_metadata` type and per-file size checks; there is no held-root capability, no exclusive create-new staging,
   no check-then-overwrite removal, and no aggregate bound. Counts are still bounded by constants, not enforced during
   parse.
4. **Ordered associations and source metadata are not persisted**, and payload bytes are still copied into an `Arc`
   rather than shared through `candidate.shared_allocation`.
5. **The required inventory is still owners plus URLs and visibility per Page, not an independently required
   owner+URL+visibility set** checked against rendered output.
6. **The origin-variety cases are not written**: HTTP scheme, nondefault port, IPv6 authority, Unicode encoded canonical
   path, case-sensitive exactness, and alias-versus-canonical separation.
7. **The N135_11 repeated-identifier fixture is not built**, and `r74_01` does not yet delete the disposable Platform
   catalogue nor assert geometry, shared allocation or payload counts.
8. **Unsupported required outputs still refuse rather than render**: unlisted and JSON representations are refused
   outright — accepted behaviour, still not support.
9. All earlier residuals are unchanged: legacy envelope, provenance, physical mapping, independent candidate digest
   framing, retained catalogue/source/root, opened-to-close revisions, Entity namespace, body mutation, catalogue
   replacement, foreign or absent root, `r58` causes and counters. Integrity is proven; authenticity and confinement are
   not. No listener, activation, publication, deployment or merge exists.


The canonical claim set is now cross-checked in both directions against the sealed representations: a canonical claim
with no sealed representation is refused as `unclaimed-canonical:<owner>`, and a sealed representation with no canonical
claim is refused as `no-canonical-claim:<owner>`. Previously only the second direction existed.
