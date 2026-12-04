# Execution report

**Work item:** R64 — exact ordered provenance validation with discriminating negatives.

```text
status=PRIMARY_LANDED_AND_VERIFIED_WITH_NAMED_SHORTFALL
start_revision=6b50dde
verified_head=7b06c12
verified_run=47319427216
ordered_check=count+position+role+namespace+reference+declaring+effective+index
refusal=MediaSourceMismatch:ordered-provenance
unit_cases=6_same_source_same_bytes
local_unit_result=6_passed
all_roles_compared=true
existential_lookup_replaced=true
digest_changed=false
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47319427216`** at `7b06c12`, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `6b50dde` |
| Documentation synchronized from `main` | `1762622` |
| Ordered provenance check + six negative unit cases, **verified head** | **`7b06c12`** |
| `main` before this report | `671902b` |

Branch stays unmerged; `main` carries documentation only. **No digest format change was made this round.**

## 2. The ordered comparison is exact and complete, not existential

`project_candidate_page_v1` no longer zips role, namespace and reference alone. A single private check,
`verify_ordered_provenance_v1`, requires one equal count across effective graphics, approved media and ordered
associations, and then, **position by position**:

- the same role, typed namespace and authored reference;
- the Page's own **effective** owner on both the media and the association;
- a **present declaring owner** on the media, and that same declaring owner on the association;
- the **identical authored local position** (`origin_local_index`), distinct from `entry_position`;
- `association.entry_position() == position`, so the ordered sequence cannot be permuted.

It refuses as `MediaSourceMismatch` with detail `ordered-provenance`. Every role is compared, not only the rendered
favicon and logo; the existential effective-owner/path/role lookup that the MCA identified remains only as the
favicon/logo *rendering* selection, and it is now downstream of this complete check rather than a substitute for it.

## 3. Discriminating negatives, executed at the private seam

Six unit cases in `ordered_provenance_tests` all use **one identical source** — the same reference, the same content
key and the same retained bytes — so each outcome is caused by provenance alone:

| Case | Result |
|---|---|
| identical provenance across two ordered layers | accepted |
| substituted declaring owner on the second layer | `ordered-provenance` |
| foreign effective owner (another Page) | `ordered-provenance` |
| two layers over one source, delivered reordered | `ordered-provenance` |
| association naming a different ordered position | `ordered-provenance` |
| an extra association over the same bytes | refused |

`cargo test -p solo-adapters --lib ordered_provenance` on the workstation: **6 passed, 0 failed**, and the full suite
is green on both CI hosts. `r63_01` additionally asserts both owners' canonical texts against **hand-written expected
strings** (level and full locale included), so the serialization is checked independently of the production helper.

## 4. Unmet acceptance criteria — named, not claimed

1. **The rendered Page identity does not yet frame the association provenance.** `rendered_sha256` still folds
   entry position, role, namespace, reference, origin index, suffix and output digest; declaring and effective owner
   reach it only through the candidate digest. Either a rendered-identity extension or an explicit documented binding
   remains to be chosen by the MCA.
2. **`locate_legacy_inspection` still distinguishes `LegacyEnvelopeValue` from `LegacyAdd` only by requiring an absent
   slot**; it does not compare an authored origin or operation token, which the plan asks for.
3. **Namespace, label and stored-artefact requirements were not advanced this round**: `declared_labels` Facet
   matching, Site label and decorative logo alt, the canonical origin with a full base-prefixed namespace coordinate
   verified against the route/alias ledger, alias versus public/unlisted separation, and the self-describing stored
   artefact all remain open. The plan's ordering was explicit: provenance first, and these were not reached within this
   round's budget.
4. **No independent digest-framing fixture**: preferred-owner independence, the R46 hidden-only change, a nondefault
   output change and native twin-root equality with distinct physical evidence are still unproven, and the v5 framing
   is still only exercised through production code.
5. **Repeated Site/Page identifiers across disjoint Facets with distinct origins and locale-differing representation
   declarations** (the N135 fixture) remain unattempted.
6. **Retained physical evidence still incomplete**: body mutation after the first transfer, presence change, catalogue
   same-byte replacement, foreign/absent root; `r58_01` exact causes and `r58_02` Platform counters with
   record-to-shared-byte digest/MIME agreement. Platform catalogue/source and held root are not retained on the final
   candidate, and the close is not bound to the exact opened revision/root/pin.
7. **Unchanged residuals**: complete required Page render validation, typed public locations, separate pure CommonMark
   and admitted-GFM oracles with actual output, direct Markdown media, unlisted direct delivery, JSON modules,
   background presentation, transport. Observation stays bounded and non-atomic over a quiescent source; no listener,
   activation, publication, deployment or merge exists.
