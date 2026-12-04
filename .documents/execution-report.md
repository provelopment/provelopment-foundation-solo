# Execution report

**Work item:** R63 — end-to-end delivery provenance and exact renderer matching.

```text
status=PRIMARY_LANDED_AND_VERIFIED_WITH_NAMED_SHORTFALL
start_revision=dbc1df9
verified_head=6b50dde
verified_run=47306965722
provenance_carried=payload→media→source→association→renderer
declaring_owner=payload_winning_owner_canonical_text
effective_owner=approved_package_owner_canonical_text
renderer_match=effective_owner+emitted_path+role
renderer_refusal=MediaSourceMismatch:provenance
candidate_digest=solo.unified-candidate.v5
pages_rendered_both=executed
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47306965722`** at `6b50dde`, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `dbc1df9` |
| Documentation synchronized from `main` | `d9065d4` |
| Provenance through media/source/association + renderer + v5 + `r63_01` | `1e9e9b4` — CI failed (`r47_01`) |
| `r47_01` compares the shared delivered identity, **verified head** | **`6b50dde`** |
| `main` before this report | `c194cce` |

Branch stays unmerged; `main` carries documentation only.

## 2. Provenance now runs the whole way

The checked delivery carries both halves of its provenance as complete canonical owner text —
`declaring_owner` from the payload's own winning owner, `effective_owner` from the approved package — and that
provenance is present on **`ProjectedMediaV1`**, on every ordered **`DeliverySourceV1`** that joins a shared record, and
on every **`DeliveryAssociationV1`**, each with accessors. The distinction the plan demanded is explicit and preserved:
`entry_position` is the delivered order, `origin_local_index` is the authored position inside the declaring owner.

**The renderer no longer matches on role and reference alone.** `RenderedGraphicMediaV1::derive` now requires the exact
ordered association whose **effective provenance is this Page's own owner** and whose emitted path and role match the
record; a record without that association is refused as `MediaSourceMismatch: provenance` — even when the bytes are
identical. That refusal is a real code path, not a comment.

The authoritative identity is bumped to `solo.unified-candidate.v5`: each payload frames its **authored reference**
beside owner, position and length, and each association frames its **declaring and effective owner** beside position,
role, namespace, reference, path and digest.

## 3. Both disjoint Pages actually render (`r63_01`)

The R61/R62 disjoint-Facet fixture, now carried through `project_candidate_page_v1`: two qualified Pages render from
one candidate, each with exactly one retained record, each HTML carrying its reserved `/_solo/media/sha256/` path, and
each governed media item asserting the **exact** provenance — `effective_owner()` equal to its own projection owner,
`declaring_owner()` equal to the association's, both in complete canonical form (`level=…;locale=…`),
`origin_local_index() == Some(0)`, one shared output identity across both Pages and two distinct bodies.
**Passed on both hosts.**

One accepted assertion was corrected, not weakened: `r47_01` asserted that two representations held byte-identical
delivery records, which was true only while records carried no owner provenance. Each Page now records its own
effective owner, so identical delivery identity is asserted field by field (path, content key, output digest, byte
length, MIME) instead of by whole-struct equality.

## 4. Unmet acceptance criteria — named, not claimed

1. **No executed negative for forged/foreign provenance.** The `provenance` refusal exists and is reachable, but no test
   yet constructs a record whose association names another owner; structural impossibility is not yet demonstrated at a
   private seam either.
2. **No independent expected-framing fixture for v5.** Preferred-owner independence, the valid R46 hidden-only change,
   a nondefault output change and native twin-root equality with distinct physical evidence remain unproven, and no test
   reconstructs the framing independently of the production helper.
3. **`locate_legacy_inspection` still does not explicitly distinguish `LegacyEnvelopeValue` from `LegacyAdd`**; the
   slot-aware path is unchanged from R62.
4. **Repeated Site/Page identifiers across disjoint Facets with distinct origins/base locators** (the N135 fixture) and
   locale-differing representation declarations were not attempted; the accepted fixture keeps distinct identifiers.
5. **Retained physical evidence still incomplete**: body mutation after the first transfer, presence change, catalogue
   same-byte replacement, foreign/absent root; `r58_01` still lacks exact causes and `r58_02` Platform counters and
   record-to-shared-byte digest/MIME agreement. Platform catalogue/source and held root are not retained on the final
   candidate, and the close is not bound to the exact opened revision/root/pin.
6. **Unchanged residuals**: canonical origin and base-prefixed namespace coordinate, alias versus public/unlisted
   separation, qualified labels and Site-label/decorative logo alt, self-describing stored artefact, complete required
   Page render validation, typed public locations, separate pure CommonMark and admitted-GFM oracles with actual output,
   direct Markdown media, unlisted direct delivery, JSON modules, background presentation, transport. Observation stays
   bounded and non-atomic over a quiescent source; no listener, activation, publication, deployment or merge exists.
