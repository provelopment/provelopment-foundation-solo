# Execution report

**Work item:** R119 — redirect qualified-owner agreement attempted and withdrawn on evidence; the defensive boundary
fixture that did land; and a real gap exposed in the accepted correction test.

```text
status=DELIVERED AND TWO-HOST GREEN
head=8ac75ec  run 48461240091 — ubuntu-24.04=success windows-2025=success avif-oracle=success
retained red=cad7177 (redirect owner comparison broke a legitimate correction)
             1f42d8a (tightened refusal expectation did not hold)
branch=solo-wo-118-avif-v4-r01 (unmerged); docs from main 5868dc3; no merge, deployment, activation, listener or release
```

## 1. The redirect owner comparison: attempted, and withdrawn on evidence

The gap is real. `respond_v1`'s `Serve` arm refuses when the resolved representation's owner differs from the stored
Page's owner (`representation.owner().canonical_text() != page.owner()`), while its `Redirect` arm agreed only on
**visibility** and never on owner. I implemented the same comparison in the redirect arm (`cad7177`).

It failed at the first correction the suite exercises:

```text
test r47_02_each_representation_selects_its_own_scope ... FAILED
panicked at crates/solo-cli/tests/governed_v2_package.rs:1852
```

A **legitimate** correction — `/en-001/home/` onto the public Home Page — was refused. So a correction's resolved
representation does not carry the corrected Page's owner in the form `Serve` compares, and copying the `Serve`
comparison verbatim turns a working delivery into a refusal. I withdrew it rather than ship a comparison whose meaning I
had not established. What has to be answered first is what owner a correction's representation carries and what the
agreement is supposed to assert; the fix then follows from that, not from pattern-matching `Serve`.

## 2. What that attempt exposed in the accepted evidence

Tightening the surrounding branch (`1f42d8a`) showed the accepted test was weaker than it read. In

```rust
for (path, may_correct) in [("/en-001/home/", true), ("/en-001/guide/", false)] {
    ...
    SealedResponseV1::Refused { .. } => {}
```

`/en-001/home/` answers **Refused**, not `Redirect` (run 48459867002) — so the `may_correct == true` arm, including the
`location == HOME_URL` assertion, has never executed. The only correction the suite actually proves is the configured
entry path asserted a few lines below. The refusal is now recorded in the test as the observed fact, and restoring a
real correction assertion for `/en-001/home/` is the next piece of work, alongside the owner question in §1.

## 3. What did land: the visibility guard at its own boundary

`visibility_agrees` is the originating boundary for both serve and redirect agreement, and it now has a test at that
boundary rather than only through whole-artefact fixtures — all four disagreeing inputs (`None` twice, `public` vs
resolved-listed-as-unlisted, `unlisted` vs resolved-listed, plus an exposure it never agrees with) and both agreed pairs:

```text
$ cargo test -p solo-adapters --lib visibility_disagreement
test publication_artefact::artefact_tests::visibility_disagreement_is_refused_at_its_own_boundary ... ok

verify (ubuntu-24.04)  test publication_artefact::artefact_tests::visibility_disagreement_is_refused_at_its_own_boundary ... ok
verify (windows-2025)  test publication_artefact::artefact_tests::visibility_disagreement_is_refused_at_its_own_boundary ... ok
```

Executed locally and on both hosts, and present in the committed blob:

```text
$ git show 8ac75ec:crates/solo-adapters/src/publication_artefact.rs | grep -c visibility_disagreement_is_refused_at_its_own_boundary
1
```

The accepted payload-host canonicalisation, public-intent digest correspondence and every earlier increment are
untouched; `r47_02` (which carries the media and page delivery evidence) is green on both hosts at this head.

## 4. Verification

```text
cargo fmt --all --check                                            FMT_OK
cargo clippy --workspace --all-targets -- -D warnings              CLIPPY_OK
cargo test -p solo-adapters --lib visibility_disagreement          1 passed
run 48461240091 @ 8ac75ec   ubuntu-24.04=success windows-2025=success avif-oracle=success
```

## 5. Remaining, in the order I would take it

1. **What a correction's representation carries.** Establish the owner semantics of `Redirect`'s representation, then
   implement qualified-owner agreement in the redirect arm and prove it with a correction that succeeds *and* one that
   is refused — including restoring a real `/en-001/home/` correction assertion.
2. **`required_representations_v1` missing-canonical negative** at its originating boundary, with a ledger built from a
   real typed snapshot and an unmatched owner (the ledger has no public constructor, so the fixture is the work).
3. **Legacy per-value reference / local index / effective order** through the focused test-only seam on the prepared
   entry, preserving the accepted two-association/one-payload evidence.
4. Same-host disjoint non-root bindings; alias/entry exclusion in inventory and discovery; locale cache/Vary, Site-base
   location/status, traversal output; SVG geometry/attributes/bytes and the remaining media residue.

## 6. State

Branch `solo-wo-118-avif-v4-r01` at `8ac75ec`, unmerged, clean, two-host green. The red commits `cad7177` and `1f42d8a`
stay in history with their failures. This report is the only change on `main`.
