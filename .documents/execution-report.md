# Execution report

**Work item:** R119 — governed **private** media provenance: the legacy per-value association at the validated
selection, across two declaring owners, with the graph's own effective order preserved.

```text
status=DELIVERED AND TWO-HOST GREEN
head=3d339e2  run 48523129727 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=8bc1c00 (accepted Serve visibility + extracted projection validation); docs from main 7962231
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. What was missing, and what the private selection now proves

`r119_09` already proved the shape of a legacy multi-value role at **one** owner (`slot = None`, `local_index ==
enumerate index`, one obligation per authored value, references in authored order). The unproven part was the
association the plan forbids flattening: two owners at **different levels** authoring the same role, where each value
keeps its own declaring owner, its own authored ordinal and its own exposure, while the plan's own order stays the
graph's order. That is now asserted against the real cascade, not against a description of it:

```text
references        = ["bg/entity.png", "bg/locale.png"]   ← graph order: entity layer before locale layer
declaring owners  = [entity owner, locale owner]        ← each value keeps its author, none is borrowed
local ordinals    = [0, 0]                              ← per-owner ordinals, not one flattening counter
exposure (internal)= [true, false]                      ← authored per value, not per role or per plan
operation         = the same authored legacy operation for both
slot              = None for both                       ← a legacy value never gains a slot from another layer
namespace/role    = Entity / GraphicBackground for both
len               = 2 · grants_publication_authority = false
```

Two details matter for the boundary this belongs to. First, the ordinals staying `[0, 0]` is the load-bearing fact: a
single counter across owners would have produced `[0, 1]` and silently rewritten which authored value is which. Second,
the whole list is the **private validated selection** — it carries references, owners and exposures, and carries no
bytes, no path and no authority, which is exactly the distinction the architecture draws between private provenance and
public sealed delivery facts.

## 2. Verification

```text
3d339e2 crates/solo-application/tests/graphic_asset_inventory.rs — r119_09 extended (section 5, layered legacy)
local: cargo test -p solo-application --test graphic_asset_inventory → 8 passed, 0 failed
       fmt --all --check clean · workspace clippy --all-targets -D warnings clean
run 48523129727: verify (ubuntu-24.04) success · verify (windows-2025) success · avif-reference-oracle success
```

Accepted evidence untouched: canonical-claim refusal and control, Serve owner/missing-target and visibility
disagreements, Redirect owner/missing-destination agreement and bounded visibility non-relay, extracted
`require_rendered_visibility_v1` validation, ledger-derived visibility selection, alias destination-owner agreement,
exact 404 slash contract, normalized media host, public-intent correspondence.

## 3. Remaining, stated plainly rather than implied

The assignment asks for four further strands. One was completed above; the rest are named with what blocks them here,
not deferred silently:

1. **Approval and Page-association provenance** — the obligation list is proven; the association from those obligations
   to the approved Platform output and to the Page that references them is the next seam, and it needs a real prepared
   package (the `TestPreparedEntryV1` used by the delivery tests lacks a legacy reference, local index and effective
   order field, so a truthful assertion there requires extending that test-only seam rather than reading values the
   production struct does not carry).
2. **Shared validated authority *and path* reuse** — the emitted media address is already refused unless derived
   (`the_derived_media_address_is_the_only_one_accepted`), and the host is canonicalised; what remains is an actual
   **configured-HTTP media response** (`respond_payload_v1` over an http-bound Site with a mixed-case `Host`), which is a
   response-boundary fact rather than an assembly fact and belongs in the same fixture family as §1 of the previous
   report.
3. **Independent sealed delivery evidence** — retained bytes at the package/sealed boundary: SVG geometry and named
   attributes, direct Markdown media, JSON modules, background presentation, private non-root coordinate collision,
   reserved grammar proof.
4. **Reload/routing detail** — alias and locale-spelling corrections, locale status/cache/Vary/body bytes, exact Site-base
   location/status, unlisted alias refusal, traversal output, same-host disjoint non-root bindings, alias/entry exclusion.

This run stopped after one complete strand rather than starting a second and leaving it unverified; the honest reason is
the size of each strand relative to a single execution window in this environment, where whole-path suites run only in
CI (locally, `catalogue-unavailable: Unsupported` blocks them and the five `source_read_native::snapshot_proofs` cases
fail on reflink support alone).

## 4. State

Branch `solo-wo-118-avif-v4-r01` at `3d339e2`, unmerged, clean, two-host green. This report is the only change on `main`.
