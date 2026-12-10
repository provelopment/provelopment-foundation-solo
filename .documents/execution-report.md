# Execution report

**Work item:** R119 — the **Redirect** branch's own refusals with their control, in the same fixture as the accepted
Serve evidence; and an honest statement of where the `from_candidate` disagreement guard stands.

```text
status=DELIVERED AND TWO-HOST GREEN (Redirect); ONE GUARD STILL UNEXERCISED (§2)
head=5d013a9  run 48515649335 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=4f00ff8 (accepted Serve refusals + visibility selection); docs from main 7d924c5
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Redirect is a different branch, asked the same question

The accepted fixture exercised `Serve`. `ResolutionIntentV1::Redirect` is separate code with its own guards, so the
same real ledger now drives the **entry selection** (`GET /`, resolving to the landing representation) against three
stored states — inside the *same* test as the Serve cases, extended rather than duplicated:

- **Control:** the stored Page at the destination belongs to the destination's own owner → `Redirect { TemporaryRedirect,
  location = https://example.org/en-001/home }`. The correction answers.
- **Foreign owner:** the destination address holds another real owner's Page → not a `Redirect` at all, and exactly
  `Refused { NotFound }`. A correction answers about *one qualified owner's* destination.
- **Missing destination:** a representation was selected but nothing is stored at its address → never a redirect, and
  exactly `Refused { NotFound }`.

Each negative is asserted twice — "not the Redirect answer" and the exact refusal status — so a pass cannot come from a
differently-shaped answer. It runs where the branch lives: `respond_v1`'s own Redirect arm, resolving the request
itself against the ledger, not a hand-fed decision.

## 2. The `from_candidate` disagreement guard: not exercised, and why

Stated plainly rather than papered over. The guard is `page.facts().visibility() != entry.visibility` →
`Incomplete` with a `visibility:` detail. Its inputs are the candidate Page's facts, set by
`project_candidate_page_v1` from `canonical_visibility_v1(ledger, owner)`, and `required_representations_v1(ledger, …)`,
which reads the same canonical claim's `intent()`; `from_candidate` first requires the seal's manifest digest to equal
the ledger's. Both sides are therefore one claim of one revision of one ledger: disagreement is **unreachable through
the production pipeline** and reachable only by a candidate the pipeline cannot emit — a hand-built
`UnifiedCandidateV1` (acquisition, sealed candidate, owner projections, checked pin, observed assets, payload store).
Fabricating one is a forged candidate; the plan forbids it and this work will not do it.

The concrete seam required is a `#[cfg(test)]` constructor for candidate Page facts carrying a chosen visibility — the
same class of test-only constructor the MCA sanctioned on the artefact side. That is the next move, not a predicate
test dressed up as branch evidence.

## 3. Verified in the committed blob and executed on both hosts

```text
git show 5d013a9:crates/solo-adapters/src/publication_artefact.rs | grep -c the_response_boundary_refuses_a_foreign_owner_and_a_missing_target → 1
   … 'the owner agrees, so the stored Page answers'            → 1
   … "one owner's address to another owner's Page"             → 1
   … 'an entry selection to a Page of its own owner is a correction' → 1
   … 'a correction must not resolve one owner'                 → 1

run 48515649335: verify (ubuntu-24.04) success · verify (windows-2025) success · avif-reference-oracle success
local: cargo test -p solo-adapters --lib → 170 passed, 5 failed = exactly source_read_native::snapshot_proofs,
       the known local filesystem/reflink cases — they pass in both hosted jobs above
gates: fmt --all --check clean · workspace clippy --all-targets -D warnings clean
```

Accepted evidence untouched: canonical-claim refusal and control, Serve owner and missing-target refusals and control,
ledger-derived visibility selection, redirect destination-owner agreement for alias answers, exact 404 slash contract,
normalized media host, public-intent correspondence.

## 4. Remaining

1. **Disagreement guard** — the §2 seam, then the `Incomplete`/`visibility:` refusal beside a positive control.
2. **Governed media provenance at the private boundaries** — declaring/effective owner, role/slot/namespace/reference/
   exposure/origin/operation/order at the validated selection, approval and Page association (kept distinct from public
   sealed facts), plus legacy reference/local index/effective order via the prepared-entry seam.
3. **Shared validated authority and path** reuse beyond the corrected host, with an actual configured-HTTP media
   response over an http-bound mixed-case Site.
4. **Reload/routing detail** — alias and locale-spelling corrections, locale status/cache/Vary/body bytes, exact
   Site-base location/status, unlisted alias refusal, traversal output, same-host disjoint non-root bindings,
   alias/entry exclusion.
5. **Sealed delivery media residue** — SVG geometry and named attributes, direct Markdown media, JSON modules,
   background presentation, private non-root coordinate collision, reserved grammar proof, acquisition residuals.

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `5d013a9`, unmerged, clean, two-host green. This report is the only change on `main`.
