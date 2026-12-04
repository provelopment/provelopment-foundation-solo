# Execution report

**Work item:** R55 — one combined acquisition transaction: both halves' first observations before any second
observation, then comparison, then inspection of the retained bytes.

```text
status=PRIMARY_REQUIREMENT_MET_WITH_NAMED_SHORTFALL
actual_transaction_order=assets_pass1_bodies_pass1_bodies_pass2_assets_pass2_inspect
first_observations_before_any_second=true
single_pass_stages=observe_whole_entity_v1,open_candidate_graphics_v1
two_pass_helpers_inside_union=0
retained_bytes_from=pass1
reads_after_comparison=0
inspection_source=retained_checked_bytes
cross_half_movement=asset_moved_during_body_half_refused
cross_half_refusal_token=asset-changed
cross_half_path=unify_candidate_over_ports_v1
transfers_leading_assets=2
transfers_trailing_assets=2
body_transfers=declared_x2
platform_union_pass=false
body_mutation_during_asset_half=false
new_wrapper=0
serving_authority=false
merge=false
```

Verified on Ubuntu and Windows: run **`47253970419`** at `6ef04de`, attempt 1, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `26726a8` |
| Documentation synchronized from `main` | `1cf5349` |
| Union coordinator, single-pass stages, cross-half case | `d31e02c` |
| Formatter output applied to the union case | **`6ef04de`** |
| **Verified head** | **`6ef04de`** |
| `main` before this report | `6328f7f` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The actual transaction, and why it is now one coordinator

The R54 order was assets (both passes **and** inspection) then bodies, so neither half's first observation preceded the
other's second, and the inspection of the assets happened before the bodies were observed at all. Both halves are now
split into single-pass stages over the existing confined readers — no new reader, no new decoder:

| Stage | What it is |
|---|---|
| `observe_whole_entity_v1(snapshot, port)` | **one** complete pass over every declared body member, retaining the exact bytes and the full typed evidence (presence, identity, length, links, timestamps, fingerprint, digest) |
| `settle_whole_entity_v1(first, second)` | requires the two passes to agree field by field, then builds the acquisition from the **first** pass's retained bytes |
| `open_candidate_graphics_v1(...)` | the one Platform pin, the plan, then **one** complete pass over every authored Entity asset, retaining bytes and evidence |
| `close_candidate_graphics_v1(opened, ...)` | the second asset pass, compared, then the staged inspection of the retained bytes and its verification |

`unify_candidate_over_ports_v1` — the body `unify_candidate_v1` now delegates to — runs exactly:

1. `open_candidate_graphics_v1` — complete first observation of **every authored Entity asset**;
2. `observe_whole_entity_v1` — complete first observation of **every declared body member**;
3. `observe_whole_entity_v1` again, then `settle_whole_entity_v1` — complete second body observation, compared;
4. `close_candidate_graphics_v1` — complete second asset observation, compared, then the retained-byte inspection.

Neither two-pass convenience helper (`acquire_whole_entity_v1`, `acquire_candidate_assets_v1`) is called inside the
coordinator; both are kept for callers that do not coordinate a union. Retained bytes come from the first pass, so
nothing is transferred into retention twice, and no source is read after the comparison.

## 3. Cross-half movement refusal, through the real construction path

`r55_01` drives `unify_candidate_over_ports_v1` through **one** instrumented port that implements both held
capabilities, records every transfer in order, and rewrites an authored **asset** at the moment of the first body read —
that is, while the bodies are being observed.

## 4. Executed evidence

Run **`47253970419`** at `6ef04de`, attempt 1 — `verify (ubuntu-24.04)`, `verify (windows-2025)` and
`avif-reference-oracle` all success. The earlier attempt `47253198397` failed the format check only; `6ef04de` applies
the formatter output and is the verified head.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r55_01_union_orders_both_first_observations_before_any_second` | The coordinator's real order and counts through one instrumented port over both capabilities, a cross-half asset movement refused `asset-changed`, and the stable twin | ok | ok |
| `r54_01`, `r53_01`, `r53_02` | Two observations before retained-byte inspection with production transfer counts; distinct-payload byte total with A,A,B unequal lengths; same-byte replacement refused | ok | ok |
| `r52_01…03`, `r51_01`, `r50_01…02`, `r49_01`, `r48_01`, `r47_01…02`, `r46_01…02`, `r45_01…02`, `r44_01…02`, `r42_01…02`, `r40_01…05`, `n130_04`, `n147_06`, conformance, oracle | Required-projection refusal and budget edge, Site-qualified paths, ordered associations, shared allocation, governed rendering, every package refusal, parity binding, three representations over two Sites, C1 fixtures | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**. The native package suites stay gated on this workstation
(`SOLO_TEST_SOURCE_FS_ROOT`), so the two-host run is their execution evidence.

## 5. Unmet acceptance criteria — named, not claimed

1. **Platform is not yet a real part of the union.** The pin is bound once and the plan is built once, but no complete
   pass observes the approved Platform **sources** on their held root; Platform artwork is read only by the staged
   inspection, after both halves have settled. There is therefore no Platform drift case, no retained Platform port, and
   no Platform transfer counts, and the plan's "approved Platform source evidence in both passes" is unbuilt.
2. **No body mutation is instrumented.** The coordinator's body halves are proven by counts and order, not by mutating a
   body: no case rewrites a body during the asset half, and no case changes a body's presence between the passes.
3. **`r53_01` is still A,B,A.** The distinct-payload accounting regression uses `shared, other, shared-copy`, not the
   requested `A,A,B` adjacency, and no case asserts the exact ordered sum in the adjacent form.
4. **The retained ports do not enforce their bounds.** `RetainedEntityAssetsV1` ignores `max_bytes` and does not
   re-check reference namespace or length/digest consistency on each read; the same port for Platform does not exist.
5. **Comparison is by reference for assets, by full member equality for bodies.** Duplicate qualified obligations that
   resolve to one physical object are neither mapped to one checked evidence nor refused as inconsistent duplicates.
6. **Qualified provenance remains incomplete**: associations and the framed identity still lack the declaring versus
   effective owner, the local index, the exposure at declaration and the origin/operation that produced the value, and no
   ordered renderer matching is executed against them.
7. **Namespace comparison remains mixed** (emitted path plus suffix against the owning Site's claims), with no cross-Site
   alias or public/unlisted collision fixture and no post-deletion exact-path lookup; `declared_labels` still ignores
   `facet_id`, and the logo alt text still lacks the Site label and decorative case.
8. **Unchanged residuals:** self-describing stored artefact, complete required Page render validation, typed public
   location values, separate pure-CommonMark and admitted-GFM oracles with actual output, direct Markdown media, unlisted
   direct delivery, JSON modules, background presentation and transport. Observation is bounded and non-atomic over a
   quiescent source, the store and window are candidate-scoped in memory, forgery tests remain structural, and no
   listener, activation, publication or merge exists.

## 6. Outcome facts

```text
union_coordinator=unify_candidate_over_ports_v1
delegating_entry=unify_candidate_v1
order=assets1_bodies1_bodies2_assets2_inspect
single_pass_body_stage=observe_whole_entity_v1
body_settle_stage=settle_whole_entity_v1
asset_open_stage=open_candidate_graphics_v1
asset_close_stage=close_candidate_graphics_v1
two_pass_helpers_in_union=0
retained_bytes=first_pass
asset_transfers=2_per_source
body_transfers=declared_x2
inspection_transfers=0
reads_after_comparison=0
cross_half_movement=refused
cross_half_refusal=asset-changed
platform_pass1_observed=false
platform_retained_port=false
platform_drift_case=false
body_mutation_instrumented=false
r53_01_form=A_B_A
retained_port_bound_enforced=false
duplicate_obligation_mapping=false
qualified_provenance_complete=false
namespace_coordinate_mixed=true
qualified_label_lookup=false
artifact=false
page_render_validation=false
typed_location_values=false
c1_oracles=false
direct_markdown_media=false
unlisted_direct_delivery=false
json_modules=false
background_presentation=false
transport=false
serving_authority=false
live_listener=false
activation=false
merge=false
```


| Assertion | Executed evidence |
|---|---|
| Order | the first **2** transfers are assets, the next `declared × 2` are bodies, the last **2** are assets; the recorded sequence states the transaction directly |
| Counts | `declared` from one single-pass observation; every asset transferred exactly twice; **zero** transfers by the inspection |
| Cross-half refusal | the union refuses **`asset-changed`** — a refusal that is only reachable because the asset's second observation runs *after* the body half |
| Retained physical evidence | `physical_observations()` holds the two authored assets beside, never inside, the portable identity |
| Stable twin | the same coordinator over an untouched source unifies, with the same order and the same counts |
