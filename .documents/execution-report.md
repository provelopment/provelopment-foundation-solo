# Execution report

**Work item:** R40 — native governed package execution from a v2 candidate.

```text
status=PRIMARY_REQUIREMENT_NOT_MET
native_case=executed_on_both_hosts
retained_media_from_v2_candidate=impossible_in_the_current_accepted_architecture
blocking_mechanism=parity_mode_slots_are_empty_so_the_package_materialises_nothing
bounded_outcome=R40-NATIVE-PACKAGE-EXECUTED-AND-EMPTY-DELIVERY-MADE_A_TYPED_REFUSAL-V1
```

**The primary unit is still not met, and this run shows exactly why.** The native case now executes on both
hosts against real roots, the installed approved library and the confined worker. It reaches the accepted
driver with a complete plan, a real Platform acquisition and a governed visibility entry — and the driver
approves a package that retains **nothing**, because package entries come only from slot-aware resolution
and a v2 candidate is in parity mode. That is not a fixture defect I can tune away; it is a property of the
accepted architecture, and §4 states it with the exact code path.

An approved package is now **evidence of retained media or it does not exist**: the boundary refuses
`NothingRetained(obligations)` instead of handing back an empty approval.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `c4f53efd992741d48e0db4df3085891cc5532b2f` |
| Documentation synchronized from `main` | `df192ef` |
| Native target and approved boundary | `ad3c3f1`, `96e523c` |
| **Verified head** | **`97f308a`** |
| `main` before this report | `0654750` |

Branch `solo-wo-118-avif-v4-r01` remains unmerged; `main` carries documentation only.

## 2. What landed

**A separate native target.** `crates/solo-cli/tests/governed_v2_package.rs` is a small, self-contained
integration target: a temporary Entity content root holding a known 2×2 PNG, a scratch copy of the installed
approved Platform library, the pinned catalogue and `CARGO_BIN_EXE_solo-cli`. The 13,208-line smoke harness
was not touched, and no helper extraction was needed. The setup is test-only scaffolding — every byte is
read, inspected, staged and packaged by the accepted confined readers, workers and driver, so no inspection
record can be fabricated in the test.

**An approved-only success boundary.** `prepare_v2_graphic_package_from_roots_v1` returns
`Result<ApprovedV2PackageV1, GovernedV2PackageRefusalV1>`. `ApprovedV2PackageV1` carries the exact source
digest of the integrated candidate, the scoped owner, the ledger-derived visibility token and display
intent, the approved Platform identifiers that were actually acquired, and the retained payloads with their
identities and bytes. A refused package can never arrive as `Ok`.

**Eligibility derived, not supplied.** The display intent comes from the accepted R20 visibility ledger of
the same integrated source (`snapshot.ledger()`), and a target the ledger does not govern refuses. The
caller-supplied eligibility of R39 is gone.

**Entity-only candidates resolve.** `ApprovedPlatformGraphicBindingV1::verified_parity` binds the verified
library version and catalogue digest with **no** approved read. Every `exact()` lookup misses, so it
promotes nothing and refuses any Platform registration naming an asset. No authored default, no selection,
no forced Platform obligation: parity is preserved.

**A package that retains nothing is a refusal.** `NothingRetained(usize)` reports the obligation count

## 3. Executed cases and two-host evidence

Run **`47016987479`** at `97f308a`, attempt 1 — all three jobs success: `verify (ubuntu-24.04)`
`143948800334`, `verify (windows-2025)` `143948800005`, `avif-reference-oracle` `143948800189`.

| Case | What it proves | Ubuntu | Windows |
|---|---|---|---|
| `r40_01_mixed_v2_candidate_retains_real_media` | Mixed Platform SVG logo + Entity PNG background/favicon; complete plan; real approved acquisition; governed visibility; boundary reports `NothingRetained(3)` | ok | ok |
| `r40_02_entity_only_candidate_packages_without_platform_reads` | Verified parity binding, no Platform read, no promotion; `NothingRetained(2)` | ok | ok |
| `r40_03_candidate_without_graphics_packages_empty` | A candidate authoring no graphic resolves and approves with zero obligations | ok | ok |
| `r40_04_malformed_and_missing_sources_refuse_whole_package` | Non-image bytes and an absent source each refuse the whole candidate | ok | ok |
| `r40_05_internal_invalid_obligation_refuses_whole_candidate` | An invalid obligation hidden by an `internal` exposure still refuses the whole candidate | ok | ok |

Two fixture defects were found by the run and corrected as fixture corrections, not weakened acceptance: the
accepted Entity reader resolves references beneath the `assets/` namespace segment, so a declaration says
`favicon.png` and never `assets/favicon.png`; and the hidden obligation uses the accepted
`graphic.social-preview` key. The domain also enforces favicon-must-be-PNG, which is why the Platform vector
is the logo rather than the favicon.

Local gates: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features
--locked -D warnings` **zero** findings; `check-architecture` **legal** `packages=4 targets=53 files=110
edges=222` — no new dependency, no new edge.

## 4. The exact mechanism, with code paths

1. `crates/solo-application/src/graphic_delivery_preparation.rs:683` — `select_package_records` walks
   `for role in resolved.roles() { for resolution in role.slots() { … } }`. Entries exist only where a role
   has **slots**.
2. `crates/solo-domain/src/property_resolution.rs:2714-2746` — `resolve_parity_graph` builds every role with
   `slots: Vec::new()` and puts the authored values in `legacy`. A candidate is in parity mode whenever
   `baseline.is_empty() && selections.is_empty()` (`:2600`).
3. `crates/solo-application/src/platform_asset_catalogue.rs` — the installed `1.0.0` library declares
   **no** default registrations (`platform/assets/catalogue-1.0.0.json` has no `defaults`), so installing it
   cannot make a candidate slot-aware. That is the deliberate R37 parity invariant.
4. There is no v2 manifest grammar for `OwnerGraphicSelectionsV1`.

Therefore, for any v2 candidate today: complete obligations, a real inspection, an approved package — and
zero retained payloads. The obligation plan and the acquisition are real; the *materialisation* step has no
slots to consume.

## 5. The decision that unblocks R40

Three routes, all of which change accepted behaviour and are therefore the Owner/MCA's call, not mine:

1. **Consume legacy values in the package step.** Materialise entries from `role.legacy()` when `slots` is
   empty. Smallest code change, but it makes every existing parity project emit package entries, which is
   precisely the "installing a library changes nothing" invariant being redefined.
2. **Author selections in v2.** Give the manifest an accepted selection grammar mapping onto
   `OwnerGraphicSelectionsV1`. Keeps parity intact and is the architecturally intended slot-aware route, but
   it is new authoring surface and new product scope.
3. **Register approved defaults in the library.** Declare the `1.0.0` catalogue's default registrations, so
   a slot-aware baseline exists. Preserves explicit authoring, but changes every candidate's effective
   graphics the moment the library is installed.

My recommendation is (2): it is the only route that leaves parity mode and its invariant intact while
producing genuine retained media from an authored v2 candidate.

## 6. Residual scope

1. The retained-output unit above — blocked on §5.
2. Renderer integration: approved delivery bound into candidate-bound Page composition; the raw
   `GraphicAssetReadPort` in `project_sealed_page_v1` is unchanged, and direct Markdown images still have no
   governed mapping and must refuse.
3. Typed public location values; secondary source-read evidence; C1 separate oracles; self-describing
   artefact envelope; unlisted direct delivery; JSON modules; transport.

## 7. Outcome facts

```text
native_target=separate
native_case_executed=both_hosts
plan_obligations=exact
platform_acquisition=real_approved_source
visibility=derived_from_accepted_ledger
approved_package_without_payloads=refused
retained_media_from_v2_candidate=none
reason=parity_roles_carry_no_slots
sealed_render_asset_port=raw
new_dependency_roots=0
architecture_edges=222
renderer_integration=not_started
http_listener=false
activation=false
publication_authority=false
merge=false
```

instead of an empty approval.
