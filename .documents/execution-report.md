# Execution report

**Work item:** R46 — the whole-Entity graphic acquisition, the combined observation and the multi-representation
candidate.

```text
status=PRIMARY_REQUIREMENT_MET
graphic_acquisition=whole_plan_once_through_the_held_capability
combined_observation=bodies_and_assets_in_one_candidate_transaction
worker_runs_per_candidate=1
second_inspection=false
source_reopened_by_path=false
asset_evidence=one_record_per_authored_obligation
asset_evidence_checked_against_retained_bytes=true
identity_covers_nonpublic_obligations=true
representations_supported_by_one_acquisition=2
sealed_bodies_bound_to_retained_members=true
serving_authority=false
publication_authority=false
atomic_snapshot=false
```

The graphics half of a candidate is now the same acquisition as its bodies: one staged inspection of the whole
authored plan through one held Entity capability and one pinned Platform library, recorded per obligation and
folded into the portable identity, with the package materialised from exactly those retained bytes. Verified on
Ubuntu and Windows.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `067df4d` |
| Documentation synchronized from `main` | `af5d8fe` |
| Combined acquisition, whole-plan asset evidence | `b026cfd` |
| **Verified head** | **`b026cfd`** |
| `main` before this report | `2f6d276` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. What changed

The accepted staged mixed inspection was already the right machinery; it was simply not reachable as an
acquisition boundary. It is now split into its two honest halves, in the application crate:

* `inspect_mixed_graphic_candidate_staged_v1` — public: the whole-plan inspection **with the exact in-flight bytes**
  it checked, no record surviving a failure;
* `materialise_mixed_graphic_package_v1` — the selection-only half: same plan-identity and completeness refusals,
  then the accepted `select_package_records`, and nothing acquired.

`acquire_candidate_assets_v1` (adapters) builds the graphics half of the candidate: the Platform identifiers and
the approved binding, the plan, one staged inspection through the confined worker, and **one evidence record per
authored obligation** — namespace, reference, role, slot, exposure, confined logical path, byte length and source
digest — with each record's digest recomputed from the very bytes retained for it (`source-evidence-mismatch`
otherwise). `CandidateAssetsV1::materialise` then produces the package from those bytes.

`EntityAcquisitionV1::bind_assets` folds that evidence into the portable source identity, so the candidate identity
covers the manifest, **every declared body**, **every authored obligation in every exposure**, the verified Platform
pin and every approved output identity. `unify_candidate_v1` is the only entry point and now runs: bodies (two
passes) → graphics (one staged inspection) → bind → seal through the acquisition → materialise the package from the
acquired bytes. `prepare_v2_graphic_package_from_roots_v1` is the same path, so the composed entry point and the

## 3. Executed evidence

Run **`47055016905`** at `b026cfd`, attempt 1 — all three jobs success: `verify (ubuntu-24.04)`
`144076103418`, `verify (windows-2025)` `144076103707`, `avif-reference-oracle` `144076103756`.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r46_01_one_combined_acquisition_supports_every_representation` | A candidate with **two** Pages and two representations: one acquisition, `passes == 2`, two declared body members, one authored obligation, and `acquisition.asset_count() == package.obligation_count()`. Every representation the seal chose is asserted to be a body this acquisition retained, and the two bodies differ. The home Page renders; **both bodies are then deleted from the root**, the candidate reseals to the identical digest and renders the identical HTML and delivery records | ok | ok |
| `r46_02_hidden_asset_change_moves_the_candidate_identity` | Two roots with the same manifest, the same public favicon and an `internal` obligation no Page selects, differing **only** in that obligation's bytes (two valid encodings of the same pixels). Asserts two acquired obligations, exactly one internal record, different hidden source digests, **identical approved output identity**, and a moved `source_identity()` and `portable_identity()` | ok | ok |
| `r45_01`, `r45_02` | Retained-body acquisition and portable body identity, unchanged and still green through the new boundary | ok | ok |
| `r40_01…05`, `r42_01`, `r42_02`, `r44_01`, `r44_02` | Retained media, exact derived references, index and provenance, empty no-graphic candidate, direct-image refusal, internal-invalid-obligation refusal, limits and every package refusal — now through the single acquisition path | ok | ok |
| `n130_04`, `n147_06`, markdown conformance, oracle | Retained parity binding, sealed body, C1 fixtures, AVIF reference oracle | ok | ok |

Local gates at the verified head: `cargo fmt --all` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**; `cargo test --workspace --exclude solo-cli` green except the five
accepted R03 reflink proofs that require the CI fixture filesystem.

## 4. Files touched

| File | Change |
|---|---|
| `crates/solo-application/src/graphic_image_inspection.rs` | The staged whole-plan inspection is public, with the bytes it checked |
| `crates/solo-application/src/graphic_delivery_preparation.rs` | `materialise_mixed_graphic_package_v1`: selection only, over an inspection that already happened, with plan/obligation-order refusals |
| `crates/solo-application/src/lib.rs` | Exports both halves |
| `crates/solo-adapters/src/entity_acquisition.rs` | `AcquiredAssetV1`, the asset records, `bind_assets`, and the portable identity that covers them |
| `crates/solo-adapters/src/governed_graphic_delivery.rs` | `acquire_candidate_assets_v1`, `CandidateAssetsV1::materialise`, the pinned-binding and evidence helpers; `prepare_v2_graphic_package_from_roots_v1` is now that same path, and `unify_candidate_v1` runs the combined acquisition |
| `crates/solo-adapters/src/lib.rs` | Exports the assets acquisition |
| `crates/solo-cli/tests/governed_v2_package.rs` | `r46_01`, `r46_02` |

## 5. Residual scope

1. **One scoped package per candidate.** `CandidateAssetsV1` holds the whole plan's inspected bytes and selects per
   owner on demand, but `UnifiedCandidateV1` still carries the package of the one scoped owner it was built for, so
   a second representation's **graphics** cannot be selected from a different owner without another candidate.
   Bodies for every representation are already sealed and retained. Per-owner immutable projection records over one
   shared payload store is the next bounded step and it is now a selection change, not an acquisition change.
2. **A disjoint Site/Facet with repeated IDs** across owners is not yet exercised; the same per-owner projection is
   what it needs.
3. **Asset settle is one pass.** Body movement between the two passes refuses; asset movement is refused by the
   accepted confined read's own in-identity/out-identity and length checks, not by a second whole-plan inspection,
   and the observation window is stated as non-atomic in both places.
4. Unlisted direct delivery and the transport that answers `/_solo/media/…`; the paths are derived, indexed and
   emitted, and no component serves them.
5. Direct Markdown image admission, typed public location values, the separate pure-CommonMark and admitted-GFM
   oracles, and the self-describing stored artefact.

## 6. Outcome facts

```text
acquisition_transaction=one
body_passes=2
graphic_passes=1
graphic_engine=accepted_staged_v4_inspection
confined_worker_runs_per_candidate=1
obligations_acquired=whole_plan_all_exposures
obligation_evidence=namespace+reference+role+slot+exposure+path+length+digest
evidence_matches_retained_bytes=enforced
package_source=the_acquired_bytes
seal_source=the_acquisition
representations_sealed=all_declared
identity_inputs=manifest+bodies+obligations+platform_pin+approved_outputs
hidden_asset_changes_identity=true
approved_output_unchanged_for_hidden_change=true
physical_root_in_identity=false
serving_authority=false
publication_authority=false
new_dependency_roots=0
live_listener=false
activation=false
merge=false
```

candidate acquisition cannot drift apart.
