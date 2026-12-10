# Execution report

**Work item:** R119 — the canonical-claim requirement exercised at its own boundary, against a real ledger.

```text
status=DELIVERED AND TWO-HOST GREEN
head=1544ce9  run 48483884484 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=c800ad5 (accepted redirect destination owner agreement); docs from main dcd874c
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. What landed, and why it is the real boundary

`required_representations_v1` is where the canonical-claim requirement originates. Until now it had no test at that
boundary: the requirement was only ever satisfied implicitly by whole-artefact assembly, so the refusal path had never
been asked a question. It now is, with a ledger built the only honest way — real manifest bytes, the real manifest
source, real integration, `RequestResolverV1::new`:

```rust
let source = crate::SiteManifestSourceV2::adopt(MANIFEST.as_bytes()).expect("the fixture parses");
let snapshot = source.integrate().expect("the fixture integrates");
let resolver = crate::RequestResolverV1::new(&snapshot).expect("one ledger");
```

No fabricated claim set, no test-only constructor, and no weakening of assembly or any public constructor. The fixture
authors one Page with one canonical route, and the test then asks the boundary both questions:

- **A claimed owner** yields exactly one requirement, and it is that owner — the sealed value, not a re-parsed spelling.
- **An unclaimed owner** (`page=absent`, same Entity, Facet, Site and locale) is refused `Incomplete` with the detail
  `no-canonical-claim:{owner}` — the owner named, not dropped, and not matched to the first route that happens to fit.

## 2. One thing I deliberately did not do

`Result::expect_err` needs `Debug` on the success type, and the private `RequiredRepresentationV1` has none. Adding a
derive to production code to make a test read more neatly would be exactly the kind of convenient weakening this work is
supposed to avoid, so the test matches on the result and reports the count it actually got instead:

```rust
let refusal = match required_representations_v1(std::slice::from_ref(&unclaimed), resolver.ledger()) {
    Ok(required) => panic!("…yet {} requirement(s) came back", required.len()),
    Err(refusal) => refusal,
};
```

## 3. Verified in the committed blob and executed on both hosts

```text
git show 1544ce9:crates/solo-adapters/src/publication_artefact.rs | grep -c an_owner_without_a_canonical_claim_is_incomplete_at_its_own_boundary → 1
git show 1544ce9:crates/solo-adapters/src/publication_artefact.rs | grep -c 'resolver.ledger()'                                 → 3
git show 1544ce9:crates/solo-adapters/src/publication_artefact.rs | grep -c 'no-canonical-claim:'                               → 2
git show 1544ce9:crates/solo-adapters/src/publication_artefact.rs | grep -c 'resolved.owner().canonical_text() != page.owner()' → 1

verify (ubuntu-24.04)  test publication_artefact::artefact_tests::an_owner_without_a_canonical_claim_is_incomplete_at_its_own_boundary ... ok
verify (ubuntu-24.04)  test r47_02_each_representation_selects_its_own_scope ... ok
verify (windows-2025)  test publication_artefact::artefact_tests::an_owner_without_a_canonical_claim_is_incomplete_at_its_own_boundary ... ok
verify (windows-2025)  test r47_02_each_representation_selects_its_own_scope ... ok
```

Locally the whole module passes — `cargo test -p solo-adapters --lib artefact_tests` → 58 passed, 0 failed — and the
gates are clean: `cargo fmt --all --check`, workspace `clippy --all-targets -- -D warnings`. Every accepted increment is
untouched, including the redirect destination-owner agreement (`OWNER=1` above) and the exact 404 slash contract.

## 4. Remaining, with the specific obstacle and the next move

1. **Owner / missing-target refusal at the response boundary.** `respond_v1` refuses a correction whose destination
   owner disagrees, and a representation with nothing stored at its address — but neither negative can be authored
   through assembly, which refuses to build the artefact such a case needs. The next move is a `#[cfg(test)]`
   artefact constructor that stores a Page under a chosen owner, used only by tests; the production validation stays as
   it is.
2. **Required/rendered visibility disagreement at projection.** The predicate is proven (`visibility_agrees`); the
   projection seam where a rendered Page's decided visibility is compared with the requirement still needs its own
   fixture, and it is the evidence that a predicate test cannot supply.
3. **Governed media provenance** — declaring/effective owner, origin, operation and exposure at the sealed payload
   boundary, plus exact legacy reference/local index/effective order through the focused prepared-entry seam.
4. **Shared validated authority and path reuse** in the media lookup beyond the host already corrected, and an actual
   configured-HTTP media response.
5. **Reload and routing residue**: alias/locale-spelling correction detail, locale status/cache/Vary/body bytes, exact
   Site-base location/status and unlisted alias refusal, traversal `BadRequest` output, same-host disjoint non-root
   bindings, alias/entry exclusion in inventory and discovery.
6. **Sealed delivery media residue**: SVG geometry and named attributes, direct Markdown media, JSON modules,
   background presentation, private non-root coordinate collision, reserved grammar proof, acquisition/native residuals.

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `1544ce9`, unmerged, clean, two-host green. This report is the only change on `main`.
