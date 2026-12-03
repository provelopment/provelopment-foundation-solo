# Execution report

**Work item:** R47 — the trusted owner-neutral inspected candidate and actual multi-representation rendering.

```text
status=PRIMARY_REQUIREMENT_MET
candidate=owner_neutral
projections=one_per_representation
payload_store=shared_from_one_acquisition
second_inspection=false
second_worker_run=false
source_reopened_by_path=false
render_path=projection_of_the_resolved_owner
representations_rendered_from_one_candidate=2
per_owner_selection_differs=true
serving_authority=false
publication_authority=false
atomic_snapshot=false
```

A candidate is no longer scoped to one representation. It holds one acquisition, one seal and an immutable
projection per representation, all selected from the same retained payloads, and a Page is rendered from the
projection of exactly its own owner. Verified on Ubuntu and Windows.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `b026cfd` |
| Documentation synchronized from `main` | `c54ba8d` |
| Owner-neutral candidate and multi-representation rendering | `730b5d3`, `1cd0dc6`, `b3ed716` |
| **Verified head** | **`b3ed716`** |
| `main` before this report | `67e0ec6` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. What changed

* `CandidateAssetsV1` carries every projectable owner of the candidate with the display intent its own ledger entry
  gives it, and `materialise_for(owner, …)` selects one owner's package from the **same** staged bytes. Selection
  is per owner; acquisition is not.
* `UnifiedCandidateV1` drops its single scoped package for `projections: Vec<OwnerProjectionV1>` plus the default
  owner. Each projection is either `Approved { package, media, index }` or `Refused { code }`, so an owner that
  selects nothing says so instead of disappearing. `package()`, `media()`, `index()`, `owner()` and `entity_root()`
  keep their meaning for existing callers by resolving to the default owner's projection.
* `unify_candidate_v1` projects **every** representation of the candidate from the one acquisition and refuses only
  if the default owner cannot be projected (`projection-refused`) — an assets refusal now says `assets-refused`, so
  a failure names its half.
* `project_candidate_page_v1` selects `candidate.projection_for(resolved_owner)` instead of demanding that the
  candidate be scoped to that owner, and takes the package's own root evidence from that projection. The
  `owner-substitution` refusal now means "this candidate holds no projection for that owner".
* The graphics-side guard pairs records with the bytes they checked rather than comparing counts with the plan: the

## 3. Executed evidence

Run **`47064158559`** at `b3ed716`, attempt 1 — all three jobs success: `verify (ubuntu-24.04)`
`144106735339`, `verify (windows-2025)` `144106735508`, `avif-reference-oracle` `144106734956`.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r47_01_one_candidate_renders_every_representation` | A candidate with two Pages and two representations: `projection_count() == 2`, both approved, two acquired body members, one authored obligation. `/en-001/home` and `/en-001/guide` both render **from the same candidate**, with different body digests, their own body text, and the same inherited delivery records. Both bodies are then deleted from the root and both still render to the identical digests | ok | ok |
| `r47_02_each_representation_selects_its_own_scope` | The second representation is authored `unlisted` (with the entry paths the route policy requires it to omit). Both projections are approved and share the same acquisition and Platform evidence, but the home projection selects the authored favicon while the unlisted projection selects **no public entry**; the home Page renders and carries exactly its one record, and the unlisted representation is refused by the accepted delivery boundary (`no-effective-source`) rather than rendered with unapproved graphics. After the bodies and the asset are deleted the home Page still renders identically | ok | ok |
| `r46_01`, `r46_02`, `r45_01`, `r45_02` | Two-representation combined acquisition, hidden-asset identity, retained bodies and portable identity — unchanged and green through the owner-neutral candidate | ok | ok |
| `r40_01…05`, `r42_01`, `r42_02`, `r44_01`, `r44_02` | Retained media, exact derived references, index and provenance, empty no-graphic candidate, direct-image refusal, internal-invalid-obligation refusal, every package refusal | ok | ok |
| `n130_04`, `n147_06`, markdown conformance, oracle | Retained parity binding, sealed body, C1 fixtures, AVIF reference oracle | ok | ok |

Local gates at the verified head: `cargo fmt --all` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**; `check-architecture` legal `packages=4 targets=53 files=111
edges=222`; `cargo test --workspace --exclude solo-cli` green except the five accepted R03 reflink proofs that need
the CI fixture filesystem.

## 4. Files touched

| File | Change |
|---|---|
| `crates/solo-adapters/src/governed_graphic_delivery.rs` | `ProjectableOwnerV1`, `OwnerProjectionV1`, `ProjectionStateV1`, `ApprovedProjectionV1`, `materialise_for`, the projection loop in `unify_candidate_v1`, owner-neutral accessors |
| `crates/solo-adapters/src/page_projection.rs` | Renders from the projection of the resolved owner |
| `crates/solo-adapters/src/candidate_seal.rs` | The declared-owner enumeration is shared with the projection build |
| `crates/solo-cli/tests/governed_v2_package.rs` | `r47_01`, `r47_02` |

## 5. Unmet acceptance criteria and residual scope

1. **Per-owner distinct authored graphics is not reachable.** The accepted v2 property bridge is entity-scoped:
   a representation-level `properties` declaration is not part of the cascade input, so `unify_candidate_v1`
   correctly refused (`projection-refused`, `inspection-incomplete`) instead of inventing a selection. The
   candidate now *would* carry such a difference — the projection machinery is per owner — but authoring it needs
   the property bridge to project representation-scoped declarations first. R47 therefore proves per-owner
   selection with authored **visibility**, which the ledger does carry.
2. **A disjoint Site/Facet with repeated IDs across owners** is still not exercised; it needs the same bridge work
   plus a second Site fixture.
3. **Unlisted direct delivery** is not implemented: an unlisted representation selects an empty package and is
   refused by the delivery boundary (`no-effective-source`), and no component serves `/_solo/media/…`.
4. Direct Markdown image admission, typed public location values, the separate pure-CommonMark and admitted-GFM
   oracles, and the self-describing stored artefact.
5. Asset settle remains one pass (body settle is two); the observation window stays explicitly non-atomic.

## 6. Outcome facts

```text
projections_per_candidate=one_per_representation
projection_states=approved_or_refused
projection_storage=immutable
payloads=shared_across_projections
acquisition_transactions_per_candidate=1
inspections_per_candidate=1
confined_worker_runs_per_candidate=1
body_passes=2
render_selection=resolved_owner_projection
pages_rendered_from_one_candidate=2
unlisted_projection_records=0
unlisted_render=refused_no_effective_source
files_removed_before_render=all_sources_and_assets
rendered_bytes_unchanged_after_removal=true
default_owner_semantics_preserved=true
new_dependency_roots=0
architecture_edges=222
live_listener=false
activation=false
merge=false
```

  accepted inspection refuses rather than skipping, so a count comparison could only reject a valid candidate.
