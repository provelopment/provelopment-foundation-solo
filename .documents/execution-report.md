# Execution report

**Work item:** R119 — the response-boundary refusals delivered *with* their control, and the projection's own
visibility decision, both over one real integrated ledger.

```text
status=DELIVERED AND TWO-HOST GREEN
head=4f00ff8  run 48486812778 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=1544ce9 (accepted canonical-claim refusal); docs from main bc38416
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The response boundary, three ways, so each refusal is attributable

`respond_v1` resolves the request itself and then answers from what the artefact stored. One real ledger — the same
manifest/adopt/integrate/`RequestResolverV1::new` path as the accepted canonical-claim case — now holds an assembled
artefact against it three ways in a single test:

- **Control:** the stored Page belongs to the destination's own qualified owner → `Page`, with `owner()` equal to that
  owner and `url()` equal to the artefact's own address. The boundary answers.
- **Foreign owner:** the same request, the same address, but the stored Page belongs to another real owner in the same
  Site → `Refused { NotFound }`.
- **Missing target:** the resolved representation has nothing stored at its address (the artefact holds a different
  address) → `Refused { NotFound }`.

Without the control, either refusal could be produced by a boundary that refuses everything; with it, each refusal is
the owner guard and the missing-target guard doing their own work. The artefact is built with `assemble`'s real
signature and the ledger's own `manifest_sha256()`, so nothing is fabricated and no constructor was weakened.

## 2. The projection's visibility is the ledger's decision, not a stamped constant

`canonical_visibility_v1` decides a rendered Page's discoverability from the canonical claim in the validated ledger —
the same claim the required inventory is built from, which is why the two cannot disagree. That is now proven over a
real integrated manifest with **one public and one unlisted** representation:

```text
home  → RepresentationVisibilityV1::Public
vault → RepresentationVisibilityV1::Unlisted   (route kept, undiscoverable)
absent→ RepresentationVisibilityV1::Public     (no claim is not an unlisted claim)
```

The third case is asserted deliberately and documented: this function answers only the discovery question, so an owner
the ledger never claims is not "unlisted" here — delivery for such an owner is refused by its own guard, which the
accepted canonical-claim evidence covers. That separation is the point: a predicate test is not projection evidence,
and neither is projection evidence for the delivery guard.

## 3. Verified in the committed blob and executed on both hosts

```text
git show 4f00ff8:crates/solo-adapters/src/publication_artefact.rs | grep -c the_response_boundary_refuses_a_foreign_owner_and_a_missing_target → 1
git show 4f00ff8:crates/solo-adapters/src/publication_artefact.rs | grep -c 'the owner agrees, so the stored Page answers'                    → 1
git show 4f00ff8:crates/solo-adapters/src/publication_artefact.rs | grep -c "one owner's address to another owner's Page"                    → 1
git show 4f00ff8:crates/solo-adapters/src/page_projection.rs      | grep -c the_rendered_visibility_is_the_ledgers_own_decision            → 1

verify (ubuntu-24.04)  the_response_boundary_refuses_a_foreign_owner_and_a_missing_target ... ok
verify (ubuntu-24.04)  the_rendered_visibility_is_the_ledgers_own_decision ... ok
verify (windows-2025)  the_response_boundary_refuses_a_foreign_owner_and_a_missing_target ... ok
verify (windows-2025)  the_rendered_visibility_is_the_ledgers_own_decision ... ok
```

Local: `cargo test -p solo-adapters --lib` → 170 passed, 5 failed, and the five are exactly
`source_read_native::snapshot_proofs` (the known local filesystem/reflink cases, green hosted — they pass in both jobs
above). Gates: `cargo fmt --all --check` clean; workspace `clippy --all-targets -- -D warnings` clean. Every accepted
increment is untouched: canonical-claim refusal and its positive control, redirect destination-owner agreement, exact
404 slash contract, visibility predicate, normalized media host, public-intent correspondence.

## 4. Remaining, with the specific next move

1. **Governed media provenance at the private boundaries** — declaring/effective owner, role/slot/namespace/reference/
   exposure/origin/operation/order at the validated selection, approval and Page association, kept distinct from the
   public sealed delivery facts; plus exact legacy per-value reference/local index/effective order through the
   prepared-entry seam.
2. **Shared validated authority/path reuse** in the media lookup beyond the host already corrected, and an actual
   configured-HTTP media response with mixed-case host.
3. **Reload/routing detail**: alias and locale-spelling correction expectations, locale status/cache/Vary/body bytes,
   exact Site-base location/status and unlisted alias refusal, traversal `BadRequest` output, same-host disjoint
   non-root bindings, alias/entry exclusion in inventory and discovery.
4. **Sealed delivery media residue**: SVG geometry and named attributes, direct Markdown media, JSON modules,
   background presentation, private non-root coordinate collision, reserved grammar proof, acquisition/native residuals.

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `4f00ff8`, unmerged, clean, two-host green. This report is the only change on `main`.
