# Execution report

**Work item:** R116 — allocation identity restored and verified; selection-authority correction attempted and withdrawn.

```text
status=INCREMENT 1 TWO-HOST GREEN; INCREMENT 2 WITHDRAWN (no red head)
start_revision=887b37538f2b2fce449e5d424a7c127c17f5daa3 (tree identical to accepted 5fe71cf)
verified_revision=a2da810 — run 48049183806: verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
withdrawn_revision=084037f — run 48049606494: failure, reverted by bfbf82d
head=bfbf82d — tree byte-identical to the verified a2da810 (`git diff --quiet a2da810 HEAD` → identical)
merge=false
```

## 1. Delivered and verified: the retained payload allocation, proven by pointer

`from_candidate` no longer copies a payload. It stores the sealed candidate's **own retained projected buffer** obtained through `shared_allocation`, and refuses `allocation:<key>` when the candidate cannot hand that buffer back and `allocation-bytes:<key>` when the retained buffer no longer describes the record's digest and length. `r114_01` proves this by pointer equality — `std::ptr::eq(retained.as_ptr(), published.bytes().as_ptr())` — while candidate and artefact are both alive, and its media reference assertion now names each Page's **exact emitted path** rather than a shared filename. Two-host green at `a2da810`, as the Owner required before any visibility work.

## 2. Attempted, hosted-verified, and withdrawn: separate delivery from discovery eligibility

The correction was implemented as instructed and is preserved in `084037f` for re-application:

- `select_package_records` gated the entire media package on `admits_public_entries()` (Public only), so an unlisted representation received no media while its effective graphics stayed non-empty — and the projection then correctly refused it as `media-incomplete:cardinality`. Selection now uses a new `admits_delivery()` = Public ∪ Unlisted, keeping `internal` excluded; whole-plan inspection, exact cardinality and ordered provenance were left untouched.
- `public_intent()` no longer maps entries or byte totals for a case public discovery does not admit: an unlisted package contributes no entry, no total and `discoverable = false`.
- `OwnerProjectionV1::is_required` now covers the complete sealed canonical representation inventory (public and unlisted), with `internal` the only exclusion.
- The withdrawn R115 seal and page-delivery gate removals and `public_discovery()` were restored.
- `r47_02` was rewritten as the **graphics-bearing** lifecycle (both Pages keep the eligible inherited favicon, render their own body and selected locator, persist, reload after source deletion, both directly lookupable, discovery exactly Home); `r115_03` was restored with a **supported unlisted control** plus the unsupported selected-body refusal naming the owner and the body cause.

Hosted run `48049606494` failed four tests, and the diagnosis is the valuable part:

| test | reading |
|---|---|
| `n130_02_privacy_boundary_and_late_refusal_are_whole` | a `solo-application` contract test that **encodes the conflated predicate**: it asserts the privacy boundary as "unlisted produces no entries". The conflation is not only in `select_package_records`; it is written into the accepted privacy test's expectations. |
| `n131_05_whole_candidate_privacy_and_legacy_parity` | same conflation, legacy-parity side. |
| `r47_02` | the graphics-bearing lifecycle, downstream of the same expectation. |
| `r115_03` | the restored control/refusal pair, likewise. |

So the next increment must change those two `solo-application` suites **together with** the selection predicate — the delivery/discovery separation cannot be landed by editing production alone while the privacy contract tests still assert unlisted means empty. I withdrew the increment rather than leave a red head, because fixing four test suites could not be verified within this round.

## 3. Explicit remaining limitations

1. Unlisted representations are still **not deliverable in production**: both gates remain (withdrawn), and the selection predicate still conflates delivery with discovery. This is the single blocker for public/unlisted artefact delivery and public-only discovery.
2. `public_discovery()` is not present in the verified tree.
3. Independently authored media provenance (role, slot, namespace, reference, declaring/effective owner, local ordering, source/output facts), exact SVG geometry, Site-specific emitted addressing for media, and per-Page exact media references beyond the emitted-path assertion remain unmet.
4. The exact underlying selected-body refusal token for `r115_03` was not established — the withdrawn assertion accepted a body-ish cause, which is weaker than the Owner's requirement.

## 4. Preserved

R114 competing-body isolation and exact rendered-byte reload, R113 alias/locale/direct resolution, R112 native security mechanisms, and every accepted inventory, acquisition, representation and delivery authority are untouched: the verified tree is byte-identical to `a2da810`, which differs from R114 only by the allocation fix and its proof.

Local gates on the attempted revisions were clean: `fmt`, workspace clippy, Windows-target clippy for `solo-adapters` all targets and `solo-cli` tests; the five local `snapshot_proofs` reflink failures remain filesystem-only. No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted.
