# Execution report

**Work item:** R72 — checked pin retention and the nonpreferred required-output refusal.

```text
status=BOTH_FOCUSED_CASES_EXECUTED_ON_BOTH_HOSTS_PARTIAL
start_revision=851e9ba
verified_head=e4215ae
verified_run=47466989240
case_r71_01=ok_on_ubuntu_and_windows
case_r72_01=ok_on_ubuntu_and_windows
platform_pin=retained_on_candidate_from_checked_pin
caller_pin_strings=removed
nonpreferred_refusal=executed_names_owner_and_render_cause
exact_site_media_binding=not_done
confinement=not_done
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47466989240`** at `e4215ae`, all three jobs success. The log shows
both focused cases passing on each host:

```text
test r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted ... ok
test r72_01_a_nonpreferred_required_page_that_cannot_render_refuses_the_whole_artefact ... ok
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `851e9ba` |
| Documentation synchronized from `main` | R71 report `e547e0f` |
| Pin retention + refusal case, **verified head** | **`e4215ae`** |
| `main` before this report | `629ad0c` |

## 2. The checked pin is retained on the candidate

`UnifiedCandidateV1` now carries the exact `CheckedPlatformPinV1` its authoritative digest was framed with — the value
`CandidateAssetsV1::platform_pin()` supplied to `unified_candidate_digest_v1` — and exposes it through one narrow
accessor. It is **retained, never recomputed**: no catalogue re-read and no reconstruction from strings, so a caller
cannot present a pin the identity did not use. `from_candidate` takes the pin from the candidate; the caller arguments
are gone.

Executed evidence in `r71_01`: the case captures `candidate.platform_pin().library_version()` and
`catalogue_sha256()` **before** dropping the candidate, then asserts the reloaded artefact's `pin_library()` and
`pin_catalogue()` equal those exact values. The unified candidate digest itself was not touched — it is unchanged by
this retention.

## 3. The nonpreferred required-output refusal executed

`r72_01` builds the same two-Site, non-root fixture and makes the **nonpreferred** Site's body JSON, which the accepted
Markdown profile refuses, while the graphics approve normally and the preferred Page renders. `from_candidate` then
refuses the **whole** artefact, and the case asserts:

- the refusal token is `incomplete`;
- the detail **starts with `render:`**, so the cause is the renderer's own refusal, not a manifest or acquisition fault;
- the detail **names the exact nonpreferred qualified owner** (`page=home-secondary`);
- nothing is stored, because the refusal happens before any store call.

Together with `r71_01` this closes the "graphic approval is not a published Page" gap on the negative side: an
unsupported required output refuses rather than being omitted.

## 4. Unmet acceptance criteria

1. **Exact qualified Site and media binding is not done.** Each record is still checked by **origin prefix plus content-key
   suffix** against its own Page's origin, not by exact equality against the validated per-Site origin/base plus the
   reserved suffix. The artefact still stores one global `route_base`; per-Site `origin/base` and per-Page visibility are
   not persisted, and a lookalike base under the same origin would not yet be refused.
2. **Claim selection is still "first claim owning the owner"**, preferring a claim with a canonical path; it does not yet
   select `CanonicalRoute` explicitly and verify the complete sealed owner set against canonical claims.
3. **The mixed Platform source deletion is not exercised.** `r71_01` deletes both authored Entity bodies and the Entity
   graphic; the fixture declares no Platform graphic, so no Platform source or catalogue deletion is tested, and the
   platform evidence path of the reload proof is unproven.
4. **Confinement is not done**: reads remain guarded direct `std::fs` reads with `symlink_metadata` regular-file and size
   checks rather than held-root no-follow bounded-transfer primitives, and the trusted expectation is compared **after**
   payload reads, not against the canonical inventory body before any payload is read.
5. **Namespace proofs outstanding**: private non-root full-coordinate collision, reserved-grammar exclusion,
   alias/public-unlisted separation, and the N135_11-derived repeated Site/Page identifier fixture.
6. **Residuals unchanged**: `LegacyEnvelopeValue`/`LegacyAdd`, slot/exposure/origin/operation/source-output provenance,
   exact physical mapping, independent candidate digest framing (preferred owner, R46 hidden, nondefault output, twin
   roots), retained Platform catalogue/source/root, opened-to-close revision/root/pin, Entity namespace, body mutation,
   catalogue replacement, foreign/absent root, `r58` causes/counters/lookup; typed locations, pure CommonMark and
   admitted-GFM C1 oracles with actual output, direct Markdown media, unlisted direct delivery, JSON modules, background
   presentation, transport. No listener, activation, publication, deployment or merge exists.
