# Execution report

**Work item:** R65 — bound expected provenance, qualified labels, transitive rendered identity.

```text
status=PRIMARY_LANDED_AND_VERIFIED_WITH_NAMED_SHORTFALL
start_revision=7b06c12
verified_head=4733c3d
verified_run=47324987151
expected_provenance=resolved_declaration
comparison=media_and_association_vs_expected
mutual_agreement_is_not_evidence=true
refusal=MediaSourceMismatch:ordered-provenance
unit_cases=7_same_source_same_bytes
local_unit_result=7_passed
label_lookup=facet_qualified
rendered_identity=documented_transitive_binding
digest_format_changed=false
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47324987151`** at `4733c3d`, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `7b06c12` |
| Documentation synchronized from `main` | `47bcb66` |
| Expected provenance, labels, transitive binding, **verified head** | **`4733c3d`** |
| `main` before this report | `48642be` |

Branch stays unmerged; `main` carries documentation only. **No digest format change and no new abstraction.**

## 2. The comparison defect the MCA named is closed

`effective_property_facts` no longer discards provenance: the expected graphics are read from the **resolved property
record** (`origin_owner`, `origin_local_index`, exposure), filtered to public exposure exactly as the public projection
is. Each expected graphic therefore carries the declaring owner and authored position the author actually declared.

`verify_ordered_provenance_v1` now compares **both** the media item **and** its ordered association to that expected
value — role, namespace, reference, declaring owner, authored position, effective owner and `entry_position` — instead
of comparing the two records to each other. Two records that agree on the same wrong declaring owner, or on the same
wrong authored position, are now refused: **agreement is not evidence**. The expected provenance stays internal; no
accessor exposes an authored declaration through the public Page facts.

Seven unit cases at the private seam, each with one identical source, content key and retained bytes:
identical provenance accepted; **mutually consistent wrong declaring owner refused**; **mutually consistent wrong
origin index refused**; foreign effective owner, reorder, wrong ordered position and an extra association each refused
with `ordered-provenance`. `cargo test -p solo-adapters --lib ordered_provenance` on the workstation: **7 passed**.

## 3. Qualified labels and the documented identity binding

`declared_labels` is now **Facet-qualified** before any Site is considered, so two disjoint Facets that reuse a Site
identifier read their own labels rather than each other's. The fixture was given distinct labels for the second Facet
(`Corporate Secondary` / `Home Secondary`) and `r63_01` asserts each rendered Page's own `site_label` and `page_label`,
so the correction is exercised rather than merely compiled.

Per the MCA's selection, the rendered identity binds association provenance **transitively**: the identity folds the
authoritative candidate digest, which since v5 already frames every payload's declaring owner, authored position and
reference and every association's declaring and effective owner. The binding is documented at the identity construction
and asserted directly in `r63_01` (`page.candidate_digest() == Some(candidate.candidate_digest())`). No second format
was introduced to repeat the owner fields.

## 4. Unmet acceptance criteria — named, not claimed

1. **The N135-style dual-render fixture was not built**: repeated Site/Page identifiers across disjoint Facets with
   distinct origins and qualified locators, distinct labels and locale-differing representation declarations. The
   accepted fixture still uses distinct identifiers, so local-ID reuse is proven only by the Facet-qualified label
   units, not by a rendered accepted fixture. An earlier attempt at reused identifiers with one shared origin was
   refused by the ledger, so this needs a distinct-origin fixture rather than an invalid one.
2. **`locate_legacy_inspection` still distinguishes `LegacyEnvelopeValue` from `LegacyAdd` only by requiring an absent
   slot**; an authored origin/operation token is not compared.
3. **Namespace coordinate correction not completed**: the collision check still compares the record's suffix and
   absolute path against claimed routes rather than resolving one canonical origin plus full base-prefixed coordinate at
   construction; alias versus public/unlisted separation is unchanged.
4. **Stored publication artefact not started**; no self-describing artefact exists yet.
5. **No independent digest-framing fixture**: preferred-owner invariance, the R46 hidden-only change, a nondefault
   output change and native twin-root equality with distinct physical evidence remain unproven, and slot, exposure,
   origin and operation are still not framed in the candidate identity.
6. **Retained physical evidence still incomplete**: body mutation after the first transfer, presence change, catalogue
   same-byte replacement, foreign/absent root; `r58_01` exact causes and `r58_02` Platform counters with
   record-to-shared-byte digest/MIME agreement; Platform evidence and held root are not retained on the final candidate
   and the close is not bound to the exact opened revision/root/pin.
7. **Unchanged residuals**: complete required Page render validation, typed public locations, separate pure CommonMark
   and admitted-GFM oracles with actual output, direct Markdown media, unlisted direct delivery, JSON modules,
   background presentation, transport. Observation stays bounded and non-atomic over a quiescent source; no listener,
   activation, publication, deployment or merge exists.
