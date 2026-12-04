# Execution report

**Work item:** R66 — canonical Site namespace, base-qualified rendering, logo alternative text.

```text
status=PRIMARY_PARTIAL_VERIFIED_WITH_NAMED_SHORTFALL
start_revision=4733c3d
verified_head=2fd3ef9
verified_run=47330096522
namespace_coordinate=base_prefixed_path_vs_ledger_claims
absolute_url_vs_path_comparison=removed
coordinate_self_check=route_emitted_equals_record_path
logo_alt=validated_site_label
repeated_identifier_fixture=refused_by_accepted_ledger
base_qualified_case=executed
stored_artifact=not_started
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47330096522`** at `2fd3ef9`, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `4733c3d` |
| Documentation synchronized from `main` | `4dd0e0c` |
| Namespace coordinate + logo alt + new cases | `41b0c00` — CI failed (reused-identifier fixture refused; relative img assertion) |
| Base-qualified fixture, **verified head** | **`2fd3ef9`** |
| `main` before this report | `23f43de` |

Branch stays unmerged; `main` carries documentation only.

## 2. One validated namespace coordinate

The media collision check no longer mixes coordinates. It derives
`SiteRouteV1::path_coordinate(record.suffix())` — the Site's own base followed by the reserved suffix — and compares
**that**, and only that, against the origin-scoped ledger claims; a record whose absolute path is not exactly the
coordinate its own route derives is refused as `MediaSiteMismatch: coordinate` before any collision question is asked.
The previous comparison of a base-less suffix, and of an absolute URL, against a claimed path was a different
coordinate and could miss a claimed path under a non-root base. The same route helper is used at construction and at
render, so there is no second route resolver.

## 3. Logo alternative text

The document shell's logo now carries the **validated Site label** as its alternative text instead of the Page or SEO
title, which describes the Site the image identifies. The accepted case that asserted the old title was corrected to
the validated label rather than deleted, and `r66_02` proves the behaviour for two different Sites: each Page's
`<img>` carries its own Site label, and `alt="Home"` never appears.

## 4. Base-qualified Site rendering (`r66_01`)

Two Facets, the second bound to `https://secondary.example.org/s` under the non-root base `/s`, both selecting one
shared source. Each rendered Page asserts its own labels, its own canonical URL
(`https://secondary.example.org/s/en-001/home-secondary`), its own canonical owner text, a retained record whose content
key and byte length agree with the shared payload, and that the non-root Site's HTML emits its **base-prefixed** media
path while the root Site does not. **Passed on both hosts.**

## 5. Unmet acceptance criteria — named, not claimed

1. **The actual repeated-identifier fixture does not exist.** A manifest reusing one Site identifier and one Page
   identifier across disjoint Facets was attempted and **refused by the accepted address ledger at integration**
   (`snapshot` refused before any assertion ran). The base-qualified case keeps distinct identifiers, so no accepted
   fixture yet renders two Pages that share a Site or Page identifier. The refusal is the current, executed answer:
   repeated local identifiers across disjoint Facets are not accepted by the ledger as it stands.
2. **The self-describing stored publication artefact was not started.** No versioned artefact inventory, no
   store-and-reload from a disposable root, no corruption/missing/foreign-record refusal, and no source-independent
   delivery exists yet. This remains the primary unpublished milestone.
3. **Namespace safety is partial**: the reserved media namespace is compared as one base-prefixed coordinate, but the
   alias versus public/unlisted separation and a proof that grammar makes a reserved collision impossible are not
   delivered, and no private-boundary refusal test for a legal-but-colliding path was added.
4. **Provenance and physical evidence remain as reported before**: `locate_legacy_inspection` still separates
   `LegacyEnvelopeValue` from `LegacyAdd` only by the absent-slot rule; no independent digest-framing fixture,
   preferred-owner invariance, R46 hidden-only change, nondefault output or twin-root proof; retained body
   mutation/presence, catalogue same-byte replacement, foreign/absent root, `r58_01`/`r58_02` strengthening, Platform
   evidence and revision/root/pin close binding all still outstanding.
5. **Unchanged residuals**: complete required Page render validation, typed public locations, separate pure CommonMark
   and admitted-GFM oracles with actual output, direct Markdown media, unlisted direct delivery, JSON modules,
   background presentation, transport. Observation stays bounded and non-atomic over a quiescent source; no listener,
   activation, publication, deployment or merge exists.
