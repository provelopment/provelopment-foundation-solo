# Execution report

**Work item:** R61 — typed qualified identity end to end, disjoint-owner acceptance, authoritative digest.

```text
status=PRIMARY_LANDED_AND_VERIFIED_WITH_NAMED_SHORTFALL
start_revision=7c6db23
verified_head=5899ed9
verified_run=47291188604
duplicate_test=typed_MixedGraphicObligationV1_equality
reconstructed_tuple=false
debug_owner_string=false
owner_coordinate=entity/facet/site/page_typed_tokens
candidate_digest=solo.unified-candidate.v3
digest_added=declaring_owner+local_position+source_length+body_length
disjoint_owner_case=executed
first_fixture_integration=refused_repeated_site_page_route
second_fixture_assertion=corrected_from_2_to_1_entries
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 and Windows 2025: run **`47291188604`** at `5899ed9`, all three jobs success
(`fmt`, clippy `-D warnings`, oracle, every accepted suite).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `7c6db23` |
| Documentation synchronized from `main` | `69706fe` |
| Typed identity + digest v3 + `r61_01` | `5222191` — CI failed (fixture) |
| Second facet given its own Site/Page/route | `d53641d` — CI failed (assertion) |
| Delivery assertion corrected, **verified head** | **`5899ed9`** |
| `main` before this report | `8fd0a14` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The duplicate test is the typed obligation, not a tuple

`QualifiedCoordinateV1` and the debug-formatted owner string are gone. The duplicate test is now
`solo_application::MixedGraphicObligationV1` compared by equality — declaring owner, registered role, authored local
position, exposure and typed reference, all as authored. The recorded owner coordinate is built from the owner's own
typed identifiers (`entity:…;facet:…;site:…;page:…`, `-` for an absent level) by `qualified_owner_token_v1`, so it is
structured and portable rather than a rendering of host state.

## 3. The authoritative identity now frames the declaration

`unified_candidate_digest_v1` is bumped to `solo.unified-candidate.v3`. Its assets section frames, per obligation, the
**declaring owner**, the **authored local position**, the namespace, role, slot, exposure, reference, digest and the
**exact source length**; its bodies section frames each member's exact length beside kind, path, presence and digest.
`source_identity` remains a separate diagnostic value and `portable_identity` remains the alias.

## 4. Disjoint qualified owners, executed

`r61_01` builds a manifest with **two disjoint Facets** — `main` and `secondary`, each with its own Site, Page, route and
body — each declaring `favicon.png` at its own position 0, and reads the result through
`candidate.acquisition().assets()`. It asserts: two obligations; **distinct** structured owners; both owners starting
`entity:` (not a debug rendering); both at `local_index() == Some(0)`; one identical SHA-256; and exactly **one**
retained payload backing both declarations. **Passed on both hosts.**

Two failures were executed and corrected on the record, not papered over:
1. `5222191` failed at fixture integration — my first two-facet manifest repeated the Site and Page identifiers and the
   `/home` route, which the accepted ledger refuses, so the snapshot helper panicked before any assertion ran.
2. `d53641d` failed at the last assertion: the acquisition holds two obligations, but delivery is planned for the
   **targeted** owner, which selects one declaration over the shared source, so the delivered entry count is 1, not 2.
   The assertion now states that observed fact.

## 5. Unmet acceptance criteria — named, not claimed

1. **Provenance is not yet carried into package media, ordered delivery associations or the renderer's exact ordered
   matching.** `AcquiredAssetV1` and the candidate digest hold the declaration; `DeliveryAssociationV1`, the media
   records and `locate_legacy_inspection` still carry role/slot only, and `LegacyEnvelopeValue` / `LegacyAdd` matching
   remains unimplemented.
2. **No digest-sensitivity fixture**: no test yet shows the authoritative digest changing for a provenance-only
   change, nor an independent expected-digest reconstruction of the v3 framing.
3. **No duplicate-negative fixture**: an exact repeat of the typed obligation is refused in code but not exercised;
   structural impossibility is not yet demonstrated either.
4. **No foreign-evidence case** at a remaining callable seam.
5. **Retained physical evidence still incomplete**: body mutation after the first body read, body presence change,
   catalogue same-byte replacement, foreign/absent root, twin roots with equal portable digest and different physical
   evidence; `r58_01` still asserts presence rather than the exact cause, and `r58_02` still lacks Platform counters and
   record-to-shared-byte digest/MIME agreement.
6. **Platform physical evidence and held root identity are not yet retained on the final candidate** beside the Entity
   evidence, and the callable close is not bound to the exact opened revision/root/pin.
7. **Unchanged residuals**: canonical origin and base-prefixed namespace coordinate, alias versus public/unlisted
   separation, qualified labels and Site-label/decorative logo alt, self-describing stored artefact, complete required
   Page render validation, typed public locations, separate pure CommonMark and admitted-GFM oracles with actual
   output, direct Markdown media, unlisted direct delivery, JSON modules, background presentation and transport.
   Observation remains bounded and non-atomic over a quiescent source; no listener, activation, publication,
   deployment or merge exists.
