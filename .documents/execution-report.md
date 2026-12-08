# Execution report

**Work item:** R113 — representation, visibility and media delivery.

```text
status=TWO_HOST_GREEN
start_revision=52364042ffc7cb9a3ccb23742d6975ddfa723091 (accepted, run 48026326632)
revision=12333fc (solo-wo-118-avif-v4-r01)
hosted_green=48031461116 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
merge=false
```

## 1. Mandatory exact alias `Location` (delivered)

`r113_01` decides the alias case at the resolver, with no candidate and no worker, and asserts the `Location` as a **mandatory exact value**: a public alias answer is a `308` whose `Location` is the canonical URL exactly and never an echo of the alias. This is stronger than the accepted `r91_03`, which checks the same value only if a `Location` happens to be present.

The same test authors an alias on an **unlisted** representation and requires the integrator to refuse it, naming the separation it broke: `unlisted-aliases at entity.facets[0].sites[0].pages[1].representations[0].route.aliases`. Aliases therefore belong to public discovery only.

## 2. Locale negatives (delivered)

`r113_02` changes only the representation it targets — its own locale and the route segment that carries it — so the integrator is asked about that representation rather than about the Site default. Two distinct refusals, each naming the exact field:

- `en-01` (not a language tag) → `locale-not-yet-validated at ...representations[0].locale`
- canonical `en-001` whose route carries `en-002` → `locale-path-mismatch at ...representations[0].route.path`

## 3. Unlisted direct delivery (delivered)

The delivery half of `r113_02` integrates a manifest whose second representation is unlisted with no entry paths, then resolves both routes: the public Page and the unlisted Page are each served with `200` at their own authored address, so an unlisted representation is **delivered but not advertised**. Discovery separation for aliases is covered by section 1; the accepted selection separation (`r47_02`) is unchanged.

## 4. Media provenance — NOT advanced

No new independently established media provenance was added this round: authored role, slot, namespace, reference, declaring/effective owner, local ordering, source/output facts, SVG geometry, owner-to-Site emitted addressing, candidate-to-artefact allocation identity and each Page's own HTML references remain as the accepted `r90_01`, `r88_01` and `r86_02` establish them. I chose not to weaken or duplicate accepted proofs, and the remaining additions need fixtures I could not validate outside the hosted host in this round.

Likewise the own/foreign body separation **after reload** was not added: `r86_02` still proves it before persistence only, and the post-reload half needs the hosted-only whole-path fixtures. `r110_01`'s accepted raw-Markdown exclusion is untouched — it is not a substitute for competing rendered-body isolation, and that distinction is recorded here rather than papered over.

## 5. Preserved

R112's native security mechanisms are untouched by this round: bounded SID copying over the allocation's own address bounds, created-file descriptor judgement before a writable handle escapes, checked same-handle cleanup, scoped anchor `READ_CONTROL`, unchanged staging behaviour. The accepted sensitive-route publication lifecycle remains, and no native parser, persistence or acquisition recovery round was undertaken.

## 6. Verification executed

Local: `fmt` clean; workspace `clippy -D warnings` 0; **Windows-target** `clippy -D warnings` 0 for `solo-adapters` all targets and for `solo-cli` tests; both new suites pass locally because they need no worker (`r113_01`, `r113_02`); `unsafe_boundary` passes; the whole-path suites remain hosted-only.

Hosted at `12333fc`: run `48031461116` — **all three jobs success**.

## 7. Explicit remaining limitations

1. Media provenance and per-Page HTML reference evidence: not advanced (section 4).
2. Own/foreign rendered-body isolation after reload: not added; only the pre-persistence half is proven.
3. The exact unsupported **required**-unlisted refusal and public-only **discovery** beyond alias separation are not yet pinned by a dedicated test.
4. Opening-side `catalogue-unavailable` counters and the dedicated closing model-mismatch case remain unseparated.
5. Local-only limits unchanged: the five `snapshot_proofs` reflink cases and the hosted-only `cargo deny` gate.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted. `12333fc` is verified, not accepted.
