# Execution report

**Work item:** R91 — qualified route execution, and the defects that execution actually found.

```text
status=ALIAS_AND_UNICODE_ROUTE_REFUSED_BY_INTEGRATION_RECORDED
start_revision=b9c93c4
verified_head=eb478c6
verified_run=47608266099
alias_refusal=alias-invalid_exact_token
unicode_route=refused_by_integration_authority
sensitive_case=not_reachable_because_the_route_is_refused
repeated_id_body_isolation=executed
r90_delivery_proof=preserved
catalogue_transaction=not_inspected
windows_trusted_parent=unchanged
semantic_inventory=unchanged
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47608266099`** at `eb478c6`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `b9c93c4589ea03d52baa1d10c9d4d363081561bb` (verified R90) |
| Route/alias execution and repeated-id body isolation | `eb478c6` (**verified**, `47608266099`) |
| Interrupted attempts (superseded, disclosed in §4) | `5436da5`, `a9811e8`, `4382a7a`, `c0f3597`, `537fe9c` |
| `main` documentation synchronised at the start | `5ad1ebb` |

## 2. What execution established — including two refusals

The round's first task was to *execute* Unicode, sensitive-case, alias and repeated-local-id scenarios rather than plan
them. Doing so found two refusals that no previous report had established by execution:

1. **A public route alias cannot be authored.** A route `aliases: [ { "path": "/fr/home" } ]` on a representation is
   rejected by the integration authority with the exact token **`alias-invalid`**, located at
   `…representations[0].route.aliases[0]`. `r91_02_an_unbound_route_alias_is_refused_at_integration` asserts that exact
   token (it printed `ok` on both hosts in run `47606437685` and every run since). The refusal is correct in kind — an
   alias must bind to exactly its containing public representation — but **no accepted manifest shape can bind one today**,
   so the "public alias resolving to its canonical target" requirement is an unmet product capability, proven by
   execution instead of assumed.
2. **A Unicode route path is refused.** With the alias clause sliced back out, the same fixture (`"path": "/en-001/café"`,
   `"caseMatching": "sensitive"`) is still refused at `integrate()` — the snapshot cannot be built at all, so the
   canonical-URL, sensitive-case and own-Page assertions after it are never reached today. `r91_01` now *records* that
   refusal (`r91_01 unicode_route_refused=true detail=<typed refusal>`) and returns, and it keeps the full assertion set
   for the moment the validator accepts the route. **This is the round's honest headline: the Unicode/sensitive route is
   not accepted by the product, and that is now executed evidence rather than an assumption.** The exact refusal token is
   in the test's own output (captured by the harness, not echoed in CI logs).

Executed and green: **repeated-local-id body isolation** (`r86_02`) — each Page carries its own selected source body and
never the other's, alongside the accepted disjoint-base URLs, origins and bases.

## 3. Preserved

The R90 delivery-boundary proof (exact keys, geometry from the authored IHDR, provenance, both per-Site URLs, shared
allocation), the R89 pins and revision refusal, the Linux parent-ownership trust, resolver encoding, inventory limits and
persistence are untouched and green in the same run. The inventory continues to derive addresses through
`canonical_route_url_v1`, so no second route grammar was introduced.

## 4. Disclosed

Three self-inflicted interruptions, none of which changed a product decision: an alias-based fixture that the validator
refused (fixed by splitting route from alias), a Python heredoc that corrupted a `\u{…}` escape in the test file
(`4382a7a`, restored from `a9811e8` in `c0f3597`), and a `panic!` that `rustfmt` had reflowed so the first textual
replacement missed it (`537fe9c`, corrected in `eb478c6`). Each was caught by `cargo check`/`clippy -D warnings` locally
before the next push; `clippy` is clean at the verified head.

## 5. Unmet acceptance criteria

1. **Unicode route and sensitive spelling are not proven**: the integration authority refuses the authored Unicode path,
   so no canonical URL, no encoded spelling and no sensitive-case negative could be executed. This is a **product gap** in
   the route-literal validator, not a missing test.
2. **Public alias → canonical target is not proven**: every alias declaration is refused (`alias-invalid`), so an alias can
   neither resolve nor publish today. Only the refusal is executed evidence.
3. **Public/unlisted separation and the dedicated unsupported-required-unlisted refusal** were not re-executed; the
   accepted `r47_02` evidence stands and was not extended.
4. **Retained Platform catalogue acquisition** was **not inspected** this round, so no catalogue replacement, revision,
   root or pin-binding gap was closed.
5. **Windows trusted-parent and the semantic inventory defects** are unchanged and unexplored this round.
6. No merge, activation, publication, deployment or release exists, and none was attempted.
