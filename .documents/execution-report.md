# Execution report

**Work item:** R50 — exact resolved-owner binding, ordered graphic provenance, and one authoritative candidate
identity.

```text
status=PRIMARY_REQUIREMENT_MET_WITH_NAMED_SHORTFALL
materialise_inputs=checked_result_only
caller_supplied_resolved_owner=removed
graph_resolutions_per_candidate=1
owner_retrieved_by=exact_qualified_name_from_checked_resolution
legacy_match_fields=role+typed_reference+qualified_owner+local_index+slot_none+public
ordered_entries_preserved=4_of_4
identical_bytes_shared_content_key=true
delivery_index_rows_for_4_entries=3
delivery_index_collapses_identical_bytes=true
single_shared_payload_store=false
same_reference_twice_case=blocked_by_index_collapse
one_authoritative_identity=true
legacy_identity=alias
combined_physical_settle=false
site_qualified_path_mapping=not_this_run
new_candidate_abstraction=false
merge=false
```

Verified on Ubuntu and Windows: run `47095241550` at `2f205d7`, attempt 1, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `26817a1` |
| Documentation synchronized from `main` | `f701aa0` |
| Owner binding, ordered provenance, identity alias, `r50_01`, `r50_02` | `a64d2d0` |
| Flat layer fixture; legacy identity asserted as an alias | `ed9a678` |
| Index collapse recorded instead of hidden | **`2f205d7`** |
| **Verified head** | **`2f205d7`** |
| `main` before this report | `47f1fd4` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. Exact resolved-owner binding

`materialise_mixed_graphic_package_v1` no longer accepts a resolved owner. The cascade graph is resolved **once**,
inside `inspect_checked_mixed_graphic_candidate_v1`, and carried by the private checked result; selection then asks
that resolution for the owner by its exact qualified name:

```rust
let Some(resolved) = checked.graph().for_owner(request.target) else {
    return GraphicDeliveryPackageOutcomeV1::OwnerNotProjected;
};
```

So no independently supplied `ResolvedGraphicOwnerV1` and no caller-computed effective value can reach a package, no
owner re-resolves the cascade, and `CascadeRefused(GraphicCascadeFailureV1)` / `OwnerNotProjected` keep their typed
arms. The adapter no longer holds a graph of its own; the one resolution lives with the one acquisition.

## 3. Ordered graphic provenance

The legacy-entry matcher no longer matches by role and reference. It requires the authored **local index**, the
**absent slot** of a legacy envelope value, and the **public exposure**, together with role, typed reference and
qualified declaring owner. A value that repeats a reference at a distinct index, or two owners authoring the same
bytes, therefore stays distinguishable.

`r50_01` proves the selection side end to end: three ordered `graphic.background` layers beside a favicon, with the
first and third layers holding **identical bytes from different paths**. Four authored obligations produce four
package entries and four media items in authored order, the identical pair shares **one content key**, and the Page
still renders after every source file is deleted.

`r50_02` proves the shared-payload case across owners: two representations select the same authored graphic, both
select one payload with the same content key and the same output digest, each keeps its own entry and its own
delivery record, and both Pages report the one identity.

## 4. One authoritative identity

The earlier body-and-default-index `portable_identity` is now an **alias** of `candidate_digest`, so no competing

## 5. Executed evidence

Run **`47095241550`** at `2f205d7`, attempt 1 — `verify (ubuntu-24.04)` `144214333367`,
`verify (windows-2025)` `144214333496`, `avif-reference-oracle` `144214333035`, all success.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r50_01_ordered_layers_keep_every_value_and_dedup_only_bytes` | Three ordered background layers plus a favicon; layers 1 and 3 hold identical bytes from different paths. Four obligations → four entries, four media items in authored order, one shared content key for the identical pair, three delivered rows (the collapse below), Page renders after every source is deleted | ok | ok |
| `r50_02_one_shared_payload_serves_two_owners_and_one_identity` | Two representations select the same authored graphic: one acquisition, one content key and output digest in both packages, one entry and one record per owner, `portable_identity() == candidate_digest()`, both Pages report that identity | ok | ok |
| `r49_01`, `r48_01`, `r47_01`, `r47_02`, `r46_01`, `r46_02`, `r45_01`, `r45_02` | Owner-independent identity, three representations across two Sites, multi-representation rendering, combined acquisition, retained bodies, portable identity (now the alias) | ok | ok |
| `r42_01`, `r40_…`, `r44_…`, `n130_04`, `n147_06`, conformance, oracle | Every package refusal, empty candidate, direct-image refusal, retained parity binding, sealed body, C1 fixtures, AVIF oracle | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**; the `r50` cases cannot run on this workstation (the confined reader
refuses any filesystem that is not the verified fixture root), so the two-host run is their evidence.

## 6. Unmet acceptance criteria — named, not claimed

1. **The delivery index still collapses identical bytes.** Four authored entries produce three delivered rows: the
   identical pair shares one content key and the index, which keys rows by content, emits one path for it. Every
   ordered value survives selection and packaging (`entry_count == 4`), but one ordered layer loses its own delivered
   path. `r50_01` asserts the real count and states the defect rather than hiding it. The correct fix is an index
   keyed by ordered entry identity with the payload shared by content, which changes derived paths and was not
   attempted inside this run's budget.
2. **No single shared immutable payload store.** Two owners' packages hold content-identical payload vectors; nothing
   shares one buffer, and byte quotas are per package rather than candidate-wide unique bytes.
3. **A repeated identical reference at two indices is therefore unproven.** The manifest expresses it, the matcher
   distinguishes it, but the index collapse in (1) blocks the end-to-end case.
4. **The combined physical settle is not complete.** Both body passes still precede the graphics; the asset settle
   compares digest and length only, not identity, link count or timestamps; approved Platform evidence is not
   re-observed in the same window; the window stays non-atomic and the source must be quiescent.
5. **Site-qualified canonical origin/base/full emitted path mapping, reserved namespace ledger verification, nonroot
   base, alias and public/unlisted collision tests are not attempted.** Serving authority remains `false`.
6. Every approved projection is still materialised from its own package rather than from one deduplicated store, and
   the Platform pin is re-established per candidate rather than held as one shared checked result.
7. Direct Markdown images, unlisted direct delivery, typed public location values, separate pure-CommonMark and
   admitted-GFM oracles, the self-describing stored artefact, JSON modules and transport remain outstanding.
8. **Forgery tests remain structural, not adversarial.** No test constructs an illegal checked state: the only
   constructor refuses a plan it did not acquire and refuses a result that fails `couples_every_source`, and
   materialisation re-verifies both the exact ordered obligation list and that predicate on every call.

## 7. Outcome facts

```text
materialise_accepts_callers_resolved_owner=false
cascade_resolution_site=checked_result_construction
owner_lookup=exact_qualified_owner_of_that_resolution
typed_arms_preserved=true
legacy_match=role+reference+namespace+owner+local_index+slot_none+public
background_layers_authored=3
entries_preserved=4
media_items=4
delivered_rows=3
shared_content_keys=1
payload_identity_shared_across_owners=true
payload_buffers_shared_across_owners=false
identity_aliases=1
pages_reporting_one_identity=2
source_files_deleted_before_final_render=all
new_dependency_roots=0
live_listener=false
activation=false
merge=false
```

identity remains. `r45_02`, whose accepted expectation recomputed the retired canonical form, now asserts the alias
agrees with the one authoritative value; `r50_02` asserts both Pages report it.
