# Execution report

**Work item:** R56 — Platform participation in both existing union passes, retained Platform inspection, and the
observation-boundary and retained-port defects.

```text
status=PARTIAL_REQUIREMENT_MET_WITH_NAMED_SHORTFALL
start_revision=6ef04de
docs_synchronized=bebf056
actual_order=platform_and_asset_pass1_bodies_pass1_bodies_pass2_platform_pass2_asset_pass2_inspect
platform_pass1_observed=true
platform_pass2_compared=true
platform_retained_inspection=true
live_platform_port_in_inspection=false
live_entity_port_in_inspection=false
platform_movement_refusal=platform-changed
platform_drift_case=not_executed
catalogue_transfers_per_union=3
platform_source_transfers=2_per_source
entity_asset_transfers=2_per_source
body_transfers=declared_x2
inspection_transfers=0
entity_retained_port_bound_enforced=true
entity_retained_port_namespace_rechecked=false
body_settle_compares=revision_root_members
absent_root_refused=true
r53_01_form=A_B_A
serving_authority=false
merge=false
```

Verified on Ubuntu and Windows: run **`47257674647`** at `94a44b8`, attempt 1, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `6ef04de` |
| Documentation synchronized from `main` (verified ancestor of this run) | `bebf056` |
| Pinned set retained, Platform pass 1 + pass 2, retained Platform port, bound and settle fixes | **`94a44b8`** |
| **Verified head** | **`94a44b8`** |
| `main` before this report | `76b49ea` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. Platform now takes part in both passes

The pin already transferred the requested artwork and threw the set away, and the close then handed the **live** Platform
root to the staged inspection, so Platform was never observed by the union and was read live during inspection.

* `pinned_platform_binding_v1` returns the acquired set (`PinnedPlatformBindingV1`), so the artwork the pin paid for is
  observed rather than read a second time before the first pass.
* `observe_platform_sources_v1` completes the **first** Platform observation: the catalogue is transferred through the
  port and required to equal the approved immutable catalogue bytes the pin was given
  (`catalogue-not-the-approved-bytes`), and every requested source is recorded with its identity, length, fingerprint,
  digest and exact bytes. The no-reference case holds the catalogue alone — the verified parity binding of the accepted
  pin, not a filesystem catalogue invented for it.
* `verify_platform_observation_v1` completes the **second** Platform observation with the same approved request
  identities: the catalogue is transferred again and compared on bytes, identity, length and fingerprint, and every
  source on identifier, identity, length, fingerprint and digest. Any movement refuses **`platform-changed`**, named by
  identifier (or `catalogue`), before anything is inspected.
* `retain_platform_observation_v1` builds `RetainedPlatformAssetsV1`, the port the inspection actually receives: it
  answers only the retained catalogue and retained sources, refuses an unknown identifier (`MissingSource`) and an
  over-bound request (`OversizeSource` / `CatalogueOversize`), and cannot reach a live Platform filesystem. No live port
  of either namespace is passed into the inspection.

## 3. Observation-boundary and retained-port defects corrected

| Defect | Correction |
|---|---|
| `settle_whole_entity_v1` compared members only | now also compares both passes' manifest SHA and root, and refuses an absent root (`root-unavailable`), so a substitute observation of another revision or root cannot settle |
| `RetainedEntityAssetsV1` ignored `max_bytes` | the caller's bound is enforced; an over-bound retained source is refused `OversizeSource` |
| Retained Entity reference namespace unvalidated | **still unmet**: the retained port does not re-check the reference namespace or re-derive length/digest consistency on each read |


## 4. Actual execution order and transfer counts

`unify_candidate_over_ports_v1` — its structure is unchanged; the accepted Entity coordinator is not redesigned — now
runs:

1. the one Platform pin (catalogue + each requested source: **1st** transfer) and the plan;
2. the **first** complete Entity asset observation (each authored asset: **1st** transfer);
3. the **first** complete body observation (each declared member: **1st** transfer);
4. the complete **second** body observation, compared;
5. the complete **second** Platform observation, compared;
6. the complete **second** Entity asset observation, compared, then the inspection of the retained bytes of both
   namespaces.

Every first observation of every half precedes every second observation. Counts per union: Platform source **2**,
catalogue **3** (the pin's own read plus the observation's read in the first pass, then one in the second — the duplicated
first-pass catalogue read is a redundancy I did not remove), Entity asset **2**, body `declared × 2`, inspection **0**.
These counts are read from the code paths; no instrumented Platform counter was executed, which is the first unmet item.

## 5. Executed evidence

Run **`47257674647`** at `94a44b8`, attempt 1 — `verify (ubuntu-24.04)`, `verify (windows-2025)` and
`avif-reference-oracle` all success. The Platform path is exercised end to end on both hosts by the accepted cases that
carry Platform graphics through the union — `r46_01`, `r46_02`, `r47_01`, `r47_02`, `r48_01`, `r49_01`, `r51_01`,
`r52_01` — which now perform the Platform first pass, the Platform second pass and the retained Platform inspection,
alongside `r55_01`, `r54_01`, `r53_01`, `r53_02`, `r52_02…03`, `r50_01…02`, `r45_01…02`, `r44_01…02`, `r42_01…02`,
`r40_01…05`, `n130_04`, `n147_06`, conformance and the oracle. Local gates at the verified head: `cargo fmt --all --
--check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` **zero**. The native
package suites stay gated on this workstation (`SOLO_TEST_SOURCE_FS_ROOT`), so the two-host run is their evidence.

## 6. Unmet acceptance criteria — named, not claimed

1. **No instrumented Platform drift or transfer-count case exists.** `platform-changed` is implemented and reachable
   (catalogue or source movement between the passes), but no test moves a Platform source — neither a same-byte
   replacement nor changed content — and no test counts Platform transfers or asserts zero live Platform reads after the
   settle. The counts in §4 come from the code, not from execution.
2. **No Platform presence-change case**: a source that disappears between the passes is refused as
   `platform-live-read-refused`, not as a compared movement, and nothing proves it.
3. **The catalogue is transferred twice in the first pass**, once by the pin and once by the observation. The plan asks
   for no repeated binding read; this redundancy remains.
4. **The retained Entity port does not re-check namespace or length/digest consistency** on each read; it enforces the
   transfer bound only. The retained Platform port enforces bound and identifier but not the reference grammar.
5. **No foreign-observation refusal case**: the new revision and root comparisons and the absent-root refusal are
   unexecuted.
6. **`r53_01` is still A,B,A**, not the requested A,A,B adjacency, and its ordered-sum assertion is unchanged.
7. **Duplicate qualified obligations** that resolve to one physical object are neither mapped to one checked evidence nor
   refused as inconsistent duplicates.
8. **No zero-transfer-after-settle case including rendering**, and no render or lookup after source deletion.
9. **Qualified provenance stays incomplete** (declaring versus effective owner, local index, exposure, origin/operation),
   the namespace coordinate stays mixed, `declared_labels` still ignores `facet_id`, the logo alt text still lacks the
   Site label and decorative case, and no cross-Site alias or public/unlisted collision fixture exists.
10. **Unchanged residuals:** self-describing stored artefact, complete required Page render validation, typed public
    location values, separate pure-CommonMark and admitted-GFM oracles with actual output, direct Markdown media,
    unlisted direct delivery, JSON modules, background presentation and transport. Observation remains bounded and
    non-atomic over a quiescent source, both retained ports and the store are candidate-scoped in memory, forgery tests
    remain structural, and no listener, activation, publication, deployment or merge exists.
