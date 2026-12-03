# Execution report

**Work item:** R49 — close the inspected-result trust boundary, and give the candidate one owner-independent
portable identity.

```text
status=PRIMARY_REQUIREMENT_MET_WITH_NAMED_SHORTFALL
inspected_result=privately_constructed
materialise_inputs=checked_result+resolved_owner
role_only_comparison=removed
exact_ordered_obligation_equality=required
non_selected_bytes_verified=true
platform_pin=from_acquisition_not_request
cascade_failure=typed_not_flattened
graph_resolutions_per_candidate=1
owner_independent_digest=implemented
page_frames_and_reports=owner_independent_digest
preferred_owner_independence=proven
non_default_output_moves_digest=proven
hidden_non_selected_asset_moves_digest=unproven_no_role_valid_fixture
exact_ordered_provenance=not_this_run
asset_settle_fields=digest+length_only
platform_evidence_settle=false
site_qualified_path_mapping=not_this_run
new_candidate_abstraction=false
new_authoring_grammar=false
merge=false
```

Verified on Ubuntu and Windows: run `47077054889` at `26817a1`, attempt 1, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `8eef91a` |
| Documentation synchronized from `main` | `99ac490` |
| Checked whole-plan result, typed arms, candidate identity, `r49_01` | `dd08850` |
| Page frames and reports the owner-independent identity | **`26817a1`** |
| **Verified head** | **`26817a1`** |
| `main` before this report | `77ecf6f` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The trust boundary is now private

`materialise_mixed_graphic_package_v1` no longer takes an inspection set and a staged byte slice side by side, and it
no longer compares roles. The only way to hold the evidence is `inspect_checked_mixed_graphic_candidate_v1`, which
returns `CheckedMixedGraphicCandidateV1` — every field private, no public constructor, no mutable accessor:

* the **exact ordered obligations** the plan demanded, not a role list;
* the inspections that answered them, in the same order;
* the retained bytes, whose digest must equal the inspection at the same position;
* the **approved Platform pin the acquisition was actually bound to** (library version and the digest of the
  transferred catalogue bytes), so a replacement Platform request cannot be substituted at selection time.

Materialisation accepts that result plus the owner the caller already resolved, and refuses before selecting anything
when the result does not answer exactly this plan's ordered obligations (`InspectionFromAnotherCandidate` — a foreign
plan of identical shape cannot pass) or when the coupling no longer holds (`StageRecheckFailed` — a substituted,
reordered, truncated or missing buffer, selected or not). The root-default approval now compares against the acquired
pin instead of the compile-time constants.

Two catchalls are gone. A cascade refusal keeps its exact typed arm (`CascadeRefused(GraphicCascadeFailureV1)`, which
is where the accepted cardinality rule now surfaces), and a candidate that holds no projection for the owner is
`OwnerNotProjected` rather than an "inspection incomplete" claim. The graph is resolved **once** per candidate and each
projection is selected from that one resolution, so slot-aware behaviour is unchanged and owners cannot disagree.


## 3. One owner-independent candidate identity

`unified_candidate_digest_v1` frames, in a fixed order: the profile, the manifest digest, every declared body with its
presence and content digest, every qualified graphic obligation with its declaring owner, exposure, slot and source
digest, the acquired Platform pin, and then **every** owner's output mapping — qualified owner plus each payload's
role, slot, namespace, source digest, content key and output digest, each delivered media reference and each delivery
record — in projection order. No physical identity, link count, timestamp, path or process identifier enters it.

`ProjectedPageV1` now frames that identity (not `seal.digest()`) into `rendered_sha256` and reports it as
`candidate_digest()`. `r42_01`, whose accepted expectation was the body-only seal digest, was updated to the new
semantic — the only accepted assertion changed by this run, and it is strictly stronger: it also asserts the identity
is *not* the seal digest.

## 4. Executed evidence

Run **`47077054889`** at `26817a1`, attempt 1 — `verify (ubuntu-24.04)` `144150923648`, `verify (windows-2025)`
`144150924225`, `avif-reference-oracle` `144150924119`, all success.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r49_01_candidate_identity_is_owner_independent_and_covers_every_output` | One snapshot unified twice, preferring the corporate Page and then the partner Page: both carry the same identity; the identity differs from the seal digest; the Page reports the candidate identity; changing the partner Site's selected `partner.png` — an output of a **non-default** owner — moves the identity | ok | ok |
| `r48_01` | Three representations, two Sites, three distinct qualified graphics from one acquisition, rendered after every body and asset file is deleted | ok | ok |
| `r47_01`, `r47_02`, `r46_01`, `r46_02`, `r45_01`, `r45_02` | Multi-representation rendering, per-owner scope, combined acquisition, hidden-asset identity, retained bodies, portable identity | ok | ok |
| `r42_01` | Governed media render into the candidate-bound Page — now asserting the owner-independent identity | ok | ok |
| `r40_01…05`, `r42_02`, `r44_01`, `r44_02`, `n130_04`, `n147_06`, conformance, oracle | Every package refusal, empty candidate, direct-image refusal, retained parity binding, sealed body, C1 fixtures, AVIF oracle | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**; `cargo test --workspace --exclude solo-cli` green except the five
accepted R03 reflink proofs that need the CI fixture filesystem. `r49_01` cannot run on this workstation at all — the
confined reader refuses any filesystem that is not the verified fixture root — so the two-host run is its evidence.

## 5. Files touched

| File | Change |
|---|---|
| `crates/solo-application/src/graphic_delivery_preparation.rs` | `CheckedMixedGraphicCandidateV1`, `CheckedPlatformPinV1`, `inspect_checked_mixed_graphic_candidate_v1`; `materialise_…` reworked to the checked seam; pin-based root-default approval; typed arms |
| `crates/solo-application/src/graphic_visibility_preflight.rs` | Carries the typed arms instead of a generic refusal |
| `crates/solo-application/src/lib.rs` | Re-exports the checked result and its constructor |
| `crates/solo-adapters/src/governed_graphic_delivery.rs` | Holds the checked result and one resolved graph; `unified_candidate_digest_v1`; `candidate_digest()`; pin accessor |
| `crates/solo-adapters/src/page_projection.rs` | Page identity frames and reports the owner-independent digest; `framed_digest_v1` shared at crate scope |
| `crates/solo-adapters/src/graphic_image_inspection.rs` | Diagnostics harness carries the new arms |
| `crates/solo-cli/tests/governed_v2_package.rs` | `r49_01`; `r42_01` expectations updated to the candidate identity |


## 6. Unmet acceptance criteria — named, not claimed

1. **Exact ordered provenance is not complete.** Selection still matches legacy values by role, reference, declaring
   owner and origin local index, but ordered effective entries with 2–4 ordered backgrounds, repeated identical
   references at distinct indices and exact origin/operation provenance are unchanged from R46/R48.
2. **Shared payload bytes across owners are not deduplicated.** Each approved owner package holds its own payload
   vectors; budgets and counts are per package, not one deduplicated immutable store.
3. **The settle comparison is digest and length only.** `settle_entity_assets_v1` re-reads every Entity obligation and
   compares the digest and the transferred length — not the physical identity, link count or timestamps — and the
   approved Platform evidence is not re-observed in the same window. The window stays non-atomic and the source must
   be quiescent.
4. **A hidden, non-selected asset is not proven to move the identity.** The identity frames every obligation by
   construction, but proving it needs a role-valid *unselected* obligation (for example `graphic.social-preview`) and
   its dimension rules were not satisfied in this run. Only the non-default *selected* output case is proven.
5. **Site-qualified canonical origin/base/full emitted path mapping, reserved namespace ledger verification, nonroot
   base, and alias/public/unlisted collision tests are not attempted.** Serving authority remains `false`.
6. Direct Markdown images, unlisted direct delivery, typed public location values, separate pure-CommonMark and
   admitted-GFM oracles, the self-describing stored artefact, JSON modules and transport remain outstanding.
7. **Forgery tests are structural, not adversarial.** No test constructs an illegal checked state, because the type
   cannot hold one: the only constructor refuses a plan it did not acquire and refuses to return a result that fails
   `couples_every_source`, and materialisation re-verifies that predicate on every call. What is exercised end to end
   is the legitimate path on every acquisition plus the exact-order and coupling refusals.

## 7. Outcome facts

```text
checked_result_construction=sole_public_constructor
checked_result_fields=private
ordered_obligation_identity=exact
staged_byte_coupling=re_verified_per_materialisation
platform_pin_source=acquisition
foreign_same_shape_plan=refused
reordered_or_missing_bytes=refused
cascade_refusal=typed
owner_missing=typed
graph_resolutions=1
slot_aware_behaviour=unchanged
identity_inputs=manifest+bodies+qualified_assets+pin+all_owner_outputs
preferred_owner_independence=proven
non_default_selected_output_moves_identity=proven
hidden_unselected_asset_moves_identity=unproven
page_identity=owner_independent
new_dependency_roots=0
live_listener=false
activation=false
merge=false
```
