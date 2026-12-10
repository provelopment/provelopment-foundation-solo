# Execution report

**Work item:** R119 — the three visibility disagreements (Serve, Redirect, assembly), plus the narrow extraction of the
`from_candidate` validation the MCA authorized, so the test exercises production code rather than a copy of it.

```text
status=DELIVERED AND TWO-HOST GREEN
head=8bc1c00  run 48518799244 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=5d013a9 (accepted Redirect refusals + control); docs from main 89e76f2
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Visibility at the response boundary, both directions, on both answers

Every stored Page in the accepted fixture was `public`, so the boundary's visibility half was never asked. The same
real ledger now asks it, with a **genuinely unlisted representation** in a second manifest so the agreeing case exists:

- **Serve, disagreement:** the destination's own owner, the destination's own address, but a Page that declares itself
  `unlisted` where the ledger decided discovery → `Refused { NotFound }`.
- **Redirect, disagreement:** the same artefact on the entry selection → not a correction at all, so the correction
  branch cannot absorb what `Serve` refuses.
- **Serve, agreement (the control):** request `/en-001/vault` on a manifest whose vault representation is `unlisted`,
  with a stored `unlisted` Page → `Page`, and the answer is **undiscoverable** (`discoverable: false`). Undiscoverable is
  a discovery decision, not an absence: the Page still answers its own route.
- **Serve, disagreement in the other direction:** the same vault address with a stored `public` Page → `Refused {
  NotFound }`.

That closes the symmetric half: a claim of discovery where the ledger decided unlisted is refused exactly as a
self-hidden Page where the ledger decided discovery.

## 2. The assembly's validation is now a named production function, not a restated comparison

Authorized narrow extraction: the inline check in `from_candidate` became

```rust
fn require_rendered_visibility_v1(rendered, required, token) -> Result<(), PublicationArtefactRefusalV1>
```

and `from_candidate` calls it — the comment at the call site says so, so a reader can see the fixture is exercising the
same code. The refusal keeps its exact kind (`Incomplete`) and detail contract `visibility:{token}:{required}:{rendered}`.
The unit test holds it to:

- `Public/Public` and `Unlisted/Unlisted` → accepted;
- `Public` rendered where `Unlisted` was required → `Incomplete`, detail `…:unlisted:public`;
- `Unlisted` rendered where `Public` was required → detail `…:public:unlisted`.

The two sides still come from different places (candidate facts vs validated ledger); equality is the only accepted
relation, and no value is derived from the other. What this does **not** claim: that a whole `UnifiedCandidateV1` with
disagreeing facts has been driven through `from_candidate`. That still needs a candidate the pipeline cannot emit, and
the extraction means such a fixture, when the seam exists, will test the same function asserted here.

## 3. Verified in the committed blob and executed on both hosts

```text
8bc1c00 crates/solo-adapters/src/publication_artefact.rs:
  require_rendered_visibility_v1 defined · called once from from_candidate · asserted in its own unit test
  the_response_boundary_refuses_a_foreign_owner_and_a_missing_target extended with the visibility cases
run 48518799244: verify (ubuntu-24.04) success · verify (windows-2025) success · avif-reference-oracle success
local: 171 passed, 5 failed = exactly source_read_native::snapshot_proofs (local filesystem/reflink; green hosted)
gates: fmt --all --check clean · workspace clippy --all-targets -D warnings clean
```

Accepted evidence untouched: canonical-claim refusal and control, Serve owner/missing-target refusals and control,
Redirect owner/missing-destination refusals and control, ledger-derived visibility selection, alias destination-owner
agreement, exact 404 slash contract, normalized media host, public-intent correspondence.

## 4. Remaining

1. **Candidate seam** — a `#[cfg(test)]` constructor for candidate Page facts with a chosen visibility, to drive §2's
   function through `from_candidate` itself.
2. **Governed media provenance at the private boundaries** — declaring/effective owner, role/slot/namespace/reference/
   exposure/origin/operation/order at the validated selection, approval and Page association (distinct from public
   sealed facts), plus legacy reference/local index/effective order through the prepared-entry seam.
3. **Shared validated authority and path** reuse beyond the corrected host, with an actual configured-HTTP media
   response over an http-bound mixed-case Site.
4. **Reload/routing detail** — alias and locale-spelling corrections, locale status/cache/Vary/body bytes, exact
   Site-base location/status, unlisted alias refusal, traversal output, same-host disjoint non-root bindings,
   alias/entry exclusion.
5. **Sealed delivery media residue** — SVG geometry and named attributes, direct Markdown media, JSON modules,
   background presentation, private non-root coordinate collision, reserved grammar proof, acquisition residuals.

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `8bc1c00`, unmerged, clean, two-host green. This report is the only change on `main`.
