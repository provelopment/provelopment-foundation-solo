# Execution report

**Work item:** R54 — two actual complete-set observations, inspection of the retained checked bytes, and deterministic
movement refusal through the production acquisition path.

```text
status=PRIMARY_REQUIREMENT_MET_WITH_NAMED_SHORTFALL
inspection_before_observation=R53_defect_confirmed_and_corrected
actual_source_order=pin_plan_observe_observe_inspect_retained_verify
authored_asset_observations=2
body_observations=2
inspection_source=retained_checked_bytes
source_reads_after_observation=0
settle_evidence_fields=7
movement_refusal_token=asset-changed
movement_case=production_acquisition_via_proxied_port
transfers_per_asset=2
inspection_transfers=0
physical_observations_retained_on_candidate=true
physical_evidence_in_portable_identity=false
combined_union_window=not_interleaved
platform_source_movement=not_executed
new_observation_wrapper=0
serving_authority=false
merge=false
```

Verified on Ubuntu and Windows: run **`47248004513`** at `26726a8`, attempt 1, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `f2d70b2` |
| Documentation synchronized from `main` | `1cf5349` |
| Two complete observations before inspection; retained-bytes inspection; physical observations on the candidate | **`26726a8`** |
| **Verified head** | **`26726a8`** |
| `main` before this report | `777fe76` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The ordering defect the MCA identified was real, and is corrected at the source

Inspection **did** precede the observation window. The verified R53 code ran
`inspect_checked_mixed_graphic_candidate_v1` first — the port read and the confined worker inspected the filesystem — and
only afterwards opened an observation and settled it immediately, so the "before inspection" claim in the R53 report was
false, and the real sequence was inspection followed by three asset observations, never two complete passes.

The actual sequence now, in `acquire_candidate_assets_v1`, is exactly:

1. the one Platform pin and the plan (no source read, no second binding acquisition);
2. **observation 1** over every authored Entity asset obligation, in plan order, retaining the exact bytes and the typed
   physical evidence — handle identity, length, links, both timestamps, fingerprint, digest, presence;
3. **observation 2** over the same set, requiring every field of every observation to be equal, else `asset-changed`;
4. the staged inspection, served by `RetainedEntityAssetsV1` — a read port that answers **only** the references the
   observation retained and refuses anything else as a missing source, so the inspection consumes the retained bytes and
   reopens nothing;
5. `verify_inspection_against_observation_v1`: each inspection must carry the digest the observation retained for that
   authored reference.

Bodies keep their own two complete passes (`acquire_whole_entity_v1`), unchanged. No source is read after step 3: there
is no late read between observation and inspection, and none after inspection.

## 3. Deterministic movement refusal through the production path

`r54_01` drives the real acquisition over a port that delegates to the held capability, records every transfer and
rewrites one authored asset after the very first observation.

| Case | Executed evidence |
|---|---|
| Stable twin, two authored assets | exactly **4** transfers — two complete observations of two assets — and **no** fifth; the inspection is served from the retained bytes and `verify_inspection_against_observation_v1` accepts; the window retains 2 sources |
| Moving twin, one asset rewritten after its first observation | the second complete observation disagrees and the acquisition is refused with **`asset-changed`**, with both passes having run (4 transfers) before the comparison |

This is the production acquisition, not a helper-only path, and it is the movement set the plan asks for at the asset

## 5. Executed evidence

Run **`47248004513`** at `26726a8`, attempt 1 — `verify (ubuntu-24.04)`, `verify (windows-2025)` and
`avif-reference-oracle` all success.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r54_01_two_complete_observations_precede_inspection` | The production acquisition over a proxied port: two complete observations of two authored assets (4 transfers, no fifth), retained-bytes inspection verified against the observation, and a movement between the observations refused `asset-changed` | ok | ok |
| `r53_01`, `r53_02` | The distinct-payload byte total with A,A,B entries of unequal length; a same-byte replacement refused as movement | ok | ok |
| `r52_01…03`, `r51_01`, `r50_01…02`, `r49_01`, `r48_01`, `r47_01…02`, `r46_01…02`, `r45_01…02`, `r44_01…02`, `r42_01…02`, `r40_01…05`, `n130_04`, `n147_06`, conformance, oracle | Required-projection refusal and exact budget edge, Site-qualified paths and nonroot base, ordered associations and duplicate-source refusal, shared allocation across owners, governed media rendering, every package refusal, retained parity binding, three representations across two Sites, C1 fixtures | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**. The native package suites are gated on this workstation
(`SOLO_TEST_SOURCE_FS_ROOT` must name the R03 fixture filesystem), so the two-host run is their execution evidence.

## 6. Unmet acceptance criteria — named, not claimed

1. **The union set is not observed inside one interleaved window.** The authored assets get two complete passes and the
   declared bodies get two complete passes, but the halves run in sequence (bodies, then assets). A body that moves
   during the asset half, or an asset that moves during the body half, is outside the other half's comparison window and
   is not refused by it. Only a movement that survives into the second observation of its own half is caught.
2. **No body mutation is instrumented through the production path.** `r54_01` moves an authored asset; a body rewritten
   between its two passes is refused by the existing acquisition comparison, but no instrumented case proves it, and no
   case mutates a body during the graphic half.
3. **Platform source movement is still not executed.** The approved Platform library is bound through the pinned
   catalogue and the parity digest, and Platform reads stay on the pinned root, but no case moves a Platform source or
   catalogued artwork inside either observation.
4. **The native positive twin-root and "no reads after candidate construction" proofs are not re-executed** in this
   round: the retained-bytes port is proven to add no transfer by `r54_01`, but no new case asserts a zero read count
   across a whole `unify_candidate_v1` on two distinct roots.
5. **Qualified provenance is still incomplete**: associations and the framed identity carry role, slot, namespace,
   typed reference, local index, suffix, emitted path, digest and MIME, but not the declaring versus effective owner,
   the exposure at declaration, or the origin/operation (`LegacyEnvelopeValue`/`LegacyAdd`) that produced the value.
6. **Namespace comparison remains mixed.** The construction-time check compares an emitted path and a suffix against the
   owning Site's claims rather than one origin-and-base-prefixed coordinate across the complete route and alias ledger;
   no cross-Site alias or public/unlisted collision fixture is executed, and no post-deletion exact-path lookup is
   proven.
7. **Qualified labels are still wrong.** `declared_labels` ignores `facet_id`, and the logo's alt text does not yet use
   the Site label or the decorative case.
8. **Unchanged residuals:** the self-describing stored artefact, complete required Page render validation, typed public
   location values, separate pure-CommonMark and admitted-GFM oracles with actual output, direct Markdown media, unlisted
   direct delivery, JSON modules, background presentation and transport. The store and the observation are
   candidate-scoped in memory, forgery tests remain structural, and no listener, activation, publication or merge
   exists.

## 7. Outcome facts

```text
observation_passes_assets=2
observation_passes_bodies=2
inspection_reads_retained_bytes=true
retained_port_refuses_unobserved=true
inspection_verified_against_observation=true
transfers_stable_twin=4
transfers_moving_twin=4
transfers_during_inspection=0
movement_refusal=asset-changed
movement_refusal_path=acquire_candidate_assets_v1
settle_compared_fields=identity_length_links_stamps_fingerprint_digest_presence
window_atomic_snapshot=false
physical_observations_accessor=present
physical_evidence_in_identity=false
union_window_interleaved=false
body_mutation_instrumented=false
platform_movement_case=false
twin_root_positive_this_round=false
qualified_provenance_complete=false
namespace_coordinate_mixed=true
cross_site_alias_fixture=false
post_deletion_lookup_proof=false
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

half: a same-byte object replacement in R53 and a changed authored asset here. The refusal is typed, named by reference,
and produced before any inspection or worker run for the moving candidate.

## 4. Physical evidence is retained separately from the portable identity

`UnifiedCandidateV1::physical_observations()` returns the complete observations the two passes recorded — identity,
links, timestamps, fingerprint, length, digest — as host facts held beside the candidate. They are **not** an input to
`unified_candidate_digest_v1`, which continues to frame only portable content, so two hosts recording identical authored
content produce one identical identity and two different physical records. No extra verifier, wrapper or dependency root
was introduced.
