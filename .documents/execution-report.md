# Execution report

**Work item:** R92 — corrected route fixtures, and the Unicode, sensitive and alias scenarios actually executed.

```text
status=UNICODE_SENSITIVE_AND_ALIAS_ROUTES_EXECUTED_AND_VERIFIED
start_revision=eb478c6
verified_head=ace476b
verified_run=47610330011
fixture_shape=verbatim_route_object_with_matching_entry_path
alias_shape=same_locale_en-001_reach-us
adoption_and_integration=separate_required_successes
early_return=removed
alias_request=issued_and_names_canonical_target
validator_modified=false
selected_locator=not_asserted
retained_catalogue=not_inspected
windows_trusted_parent=unchanged
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47610330011`** at `ace476b`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `eb478c6a56d34c1ac06089db01448f0c4d2ffd36` (verified R91) |
| Corrected fixtures and executed route scenarios | `ace476b` (**verified**) |
| `main` documentation synchronised at the start | `2967f8f` |

## 2. The fixtures are corrected, and the validator was not touched

- **The alias is now the shape the product accepts.** The R91 alias `/fr/home` broke the containing representation's
  `en-001` locale contract and was rightly refused. It is replaced by a **same-locale** alias
  `/en-001/reach-us` — the shape the accepted route-literal tests author (`/fr-fr/accueil` with
  `/fr-fr/presentation`).
- **No substring surgery.** R91 sliced the alias clause out of a fixture, which consumed the route object's closing brace.
  Each case now builds a **structurally valid manifest directly** from a verbatim route object plus its matching entry
  path (`route_manifest(graphics, route, entry)`), so a case can neither consume a brace nor leave a fragment.
- **Adoption and integration are separate, required successes** in every case (`adopt` then `integrate`, each with its own
  failure message), and the catch-all successful early return is gone: a route the parser reads but the integrator refuses
  is a failure, not a pass.
- **No validator change.** A correctly authored fixture was accepted by the existing authority, so the R91 suspicion of a
  validator defect is withdrawn: the defect was in the fixtures.

## 3. Executed evidence — assertions actually reached

- **`r91_01` Unicode route** (`/en-001/café`, default case matching): the manifest **parses and integrates**; the resolver
  answers the canonical request target `200` and names a canonical URL that is the **encoded** spelling (asserted
  different from `https://example.org/en-001/café`); the artefact publishes **exactly that URL** once, owned by the
  approved projection's owner (not inferred from the URL), with one payload whose key is exactly
  `sha256/<digest>.png` computed from its bytes, one emitted URL, and that URL present in the Page HTML; after `store`
  and with **both authored sources deleted**, `load_expected` returns the identical Page bytes and `payload_at_url`
  resolves the same payload.
- **`r91_02` sensitive route** (`/en-001/Contact`, `caseMatching: "sensitive"`): parses and integrates; the authored
  spelling resolves `200` and the canonical URL keeps `/Contact`; the other spelling (`/en-001/contact`) is **not** `200`
  and **names no representation** at all.
- **`r91_03` public alias**: the manifest parses and integrates; the canonical route resolves `200`; an **actual alias
  request** to `/en-001/reach-us` is issued and is **answered** (`< 400`) with a target equal to the canonical URL
  (a serve or a redirect, both accepted); the artefact then publishes **exactly one** Page, at that canonical URL — no
  duplicate publisher — and after `store` with the sources deleted the reload holds one Page with identical bytes.

Preserved and green in the same run: the R90 delivery-boundary proof (exact keys, IHDR geometry, provenance, per-Site URLs,
shared allocation), the R89 pins and revision refusal, the Linux parent-ownership trust, resolver encoding, inventory
limits and persistence, and the repeated-local-id body isolation from R91.

## 4. Unmet acceptance criteria

1. **Selected-locator evidence is not asserted.** The repeated-local-id case proves body isolation and distinct URLs, but
   the per-Page *selected source locator* is still not checked at the projection boundary.
2. **Repeated-ID reload assertions are unchanged** beyond what `r86_02` already covers; no new reload-with-locator case
   was added.
3. **Visibility obligations were not re-executed**: public/unlisted separation and the dedicated unsupported-required-
   unlisted refusal rest on the accepted `r47_02` evidence and were not extended this round.
4. **Retained Platform catalogue acquisition was not inspected**, so no catalogue replacement, revision, root or
   pin-binding gap was closed.
5. **Windows trusted-parent and the semantic inventory defects** (matching-anchor malformed declarations, expected-digest
   precedence, host-derived listing limits, symmetric limits, final bounded re-list) are unchanged.
6. No merge, activation, publication, deployment or release exists, and none was attempted.
