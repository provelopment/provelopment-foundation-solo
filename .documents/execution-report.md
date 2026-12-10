# Execution report

**Work item:** R119 — the redirect destination qualified-owner agreement, delivered with the trailing-slash contract
asserted correctly.

```text
status=DELIVERED AND TWO-HOST GREEN
head=c800ad5  run 48476696392 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=8ac75ec (accepted visibility predicate); docs from main 310ddc9
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The MCA's correction, accepted, and what it changes

Both red revisions `cad7177` and `1f42d8a` failed the **same invalid assertion**: that `/en-001/home/` should be
corrected. The resolver contract makes that spelling **404 NoRoute** — `RefusalKindV1::NoRoute → ResolutionStatusV1::NotFound`
— so the test's `may_correct == true` expectation was wrong, and my earlier reading of that failure as evidence of an
owner mismatch was wrong with it. The owner comparison was never disproved; it was tested against an expectation that
cannot hold. This report records the contract, not the symptom.

## 2. The correction, delivered (`c800ad5`)

A resolver `Redirect` representation *is* the destination representation, so its owner is the owner the correction
speaks for. The redirect arm now enforces that agreement against the stored Page, exactly as `Serve` does:

```rust
if let Some(resolved) = representation.as_ref()
    && resolved.owner().canonical_text() != page.owner()
{
    return SealedResponseV1::Refused { status: ResolutionStatusV1::NotFound };
}
```

The two relays the plan names are preserved by construction: a **representation-free Site-base** correction carries no
owner at all and never reaches the comparison; an **alias or entry** selection carries the selected representation's
owner, which must be the stored Page's owner — and the configured entry correction asserted in the same test is the
positive that proves this comparison permits a legitimate correction rather than refusing it.

Before this change a correction could name one qualified owner's destination while the artefact answered with another
owner's Page. That is now refused as a missing target, with no `Location` invented for it.

## 3. The trailing-slash expectation, corrected to the contract

```text
for path in ["/en-001/home/", "/en-001/guide/"] {
    assert_eq!(decision.status(), ResolutionStatusV1::NotFound, "… the resolver does not route");
    assert_eq!(
        respond_v1(…),
        SealedResponseV1::Refused { status: ResolutionStatusV1::NotFound },
        "… refused as an unrouted target, with no Location"
    );
}
```

Both variants now assert the exact refusal instead of one silently accepting any `Refused` and the other expecting a
correction that the contract forbids. The configured entry path below it remains the proven correction positive.

**Verified in the committed blob at `c800ad5`:**

```text
git show c800ad5:crates/solo-adapters/src/publication_artefact.rs | grep -c 'resolved.owner().canonical_text() != page.owner()'  → 1
git show c800ad5:crates/solo-cli/tests/governed_v2_package.rs     | grep -c 'is a trailing-slash spelling the resolver does not route' → 1
git show c800ad5:crates/solo-cli/tests/governed_v2_package.rs     | grep -c 'is refused as an unrouted target, with no Location'     → 1
git show c800ad5:crates/solo-adapters/src/publication_artefact.rs | grep -c 'visibility_disagreement_is_refused_at_its_own_boundary' → 1
```

## 4. Executed evidence, on both hosts, at this revision

```text
verify (ubuntu-24.04)  test publication_artefact::artefact_tests::visibility_disagreement_is_refused_at_its_own_boundary ... ok
verify (ubuntu-24.04)  test r47_02_each_representation_selects_its_own_scope ... ok
verify (windows-2025)  test publication_artefact::artefact_tests::visibility_disagreement_is_refused_at_its_own_boundary ... ok
verify (windows-2025)  test r47_02_each_representation_selects_its_own_scope ... ok
run 48476696392 @ c800ad5: ubuntu-24.04=success windows-2025=success avif-oracle=success
```

Local gates: `cargo fmt --all --check` clean; workspace `clippy --all-targets -- -D warnings` clean. Every accepted
increment is untouched — normalized media host, public-intent digest correspondence, shared legacy output cardinality,
the projection evidence and the visibility predicate test.

## 5. Remaining, with the actual obstacle for each

1. **Controlled owner / missing-target negatives at the response boundary.** A negative needs an artefact that stores a
   Page whose owner differs from the resolved destination's owner, or a `Redirect` whose destination has no stored Page.
   Assembly refuses to author either, so this needs a focused test-only artefact constructor — the next piece of
   infrastructure, not a weakened constructor.
2. **Public representation alias / locale correction positive.** Needs a fixture that authors an alias and a locale
   variant for the same representation; the existing fixture corrects only through the configured entry path.
3. **`required_representations_v1` missing-canonical negative** with a ledger built from a real typed snapshot and an
   unmatched owner — the ledger has no public constructor, so the real snapshot is the work.
4. **Legacy per-value reference / local index / effective order** through the focused seam on the prepared entry.
5. **Shared validated authority/path reuse and the configured HTTP media response** at the payload boundary.
6. Media residue: exact SVG geometry/named attributes/bytes at sealed delivery; and the long-standing reload items —
   locale status/cache/Vary/body bytes, Site-base location/status and unlisted alias refusal, traversal output,
   same-host disjoint non-root bindings, alias/entry exclusion in inventory and discovery.

## 6. State

Branch `solo-wo-118-avif-v4-r01` at `c800ad5`, unmerged, clean, two-host green. The earlier red revisions `cad7177` and
`1f42d8a` remain in history; both failed the invalid slash expectation recorded in §1. This report is the only change on
`main`.
