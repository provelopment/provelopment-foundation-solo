# Execution report

**Work item:** the real v2-to-governed-media integration — build the accepted cascade input from the validated v2
candidate, take the accepted obligation plan from exactly that input, and route the package path through it.

```text
status=PARTIAL_BOUNDED_WITH_REPORTED_GAP
bounded_outcome=R38-V2-CASCADE-INPUT-AND-OBLIGATION-PLAN-V1
supersedes=R37-PROJECTION-FACTS-AND-IN-PASS-MOVEMENT-V1
reported_gap=governed-package-execution-not-yet-exercised
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `792699c45f3d9c6d493a303d0614702e7e9670db` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `aaa39154653f6d06a22e51b7d6455711c3b1d182` |
| Documentation synchronized from `main` (retirements included) | `def3164` |
| **Implementation and verified head** | **`f7ea13b`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. What was actually blocking the media path

The accepted graphic stack acquires, inspects, stages and packages, but its entry points speak over a
`GraphicCascadeInputV1`. Nothing produced one from a v2 candidate, so no media work could run over authored v2
declarations at all. That is the piece this run built — not a design, and not a second grammar.

`crates/solo-adapters/src/governed_graphic_delivery.rs`:

* `v2_graphic_cascade_input_v1(snapshot, binding)` — every inventoried owner is first resolved against the **complete**
  membership-bound inventory this crate already validates, then that validated declaration set becomes
  `ValidatedPropertyInputV1`, and the input is constructed as
  `GraphicCascadeInputV1::new(validated, PlatformGraphicBaselineV1::empty(binding), Vec::new())`.
* `graphic_obligation_plan_v1(input)` — the accepted `collect_mixed_graphic_obligations_v1` result, with the accepted
  refusal type kept rather than re-labelled.
* `prepare_governed_graphic_package_v1(...)` — delegates to the accepted `prepare_mixed_graphic_package_v1` and converts
  its outcome into `GovernedGraphicDeliveryV1`, keeping each approved **retained output** with the content key, MIME,
  geometry, output digest, namespace and winning owner it was approved under. An entry without its retained bytes is a
  refusal, never a delivery with a hole in it.

Parity mode is deliberate and load-bearing: an empty baseline with no `OwnerGraphicSelectionsV1` means no registered
default, no invented slot, no new authoring grammar, and installing a Platform library still changes nothing on its own.
The approved binding is the accepted type — never a fabricated table.


## 3. Evidence

`crates/solo-adapters/tests/governed_graphic_delivery.rs`, four cases, all exact rather than presence-based:

* `r38_01` — the input carries exactly the validated owners, in order, with no selection, no registered default, the
  accepted one-asset approved binding, and `is_slot_aware() == false`.
* `r38_02` — the plan is the exact authored obligation list **with** role, namespace, reference, declaring owner and
  exposure: `graphic.logo` and both ordered background layers at the Entity, the **internal** favicon at the Site, the
  **internal** banner at one Page and the **internal** social preview at the repeated Page id under the disjoint Facet.
  Six Entity obligations, zero Platform. It equals the accepted recomputation of the same input, and differs for a
  candidate whose logo reference changed.
* `r38_03` — every ordered public graphic value the Page projection exposes is a plan obligation with the same identity;
  the internal-only favicon projects no value yet stays an obligation, so parity holds with R37's effective values.
* `r38_04` — an unsupported extension and a traversal reference, both on owners nothing selects, refuse the whole
  candidate as `PROPERTY_DECLARATION_REFUSED` **before** any acquisition exists.

## 4. The gap, stated exactly

`prepare_governed_graphic_package_v1` has **no execution evidence**: it is thin delegation with no rule of its own, it is
in no production path, and nothing here claims an approved payload, content key or MIME type has been produced from a v2
candidate. `project_sealed_page_v1` still reads assets through the raw port and still accepts any present byte sequence
whose length agrees — the property that arbitrary image bytes cannot reach a rendered Page remains **unproven**, exactly
as recorded in R37.

Why it did not land in this run, precisely:

1. A fake `GraphicImageInspectPortV3` cannot produce `Inspected`, because `GraphicImageInspectionV1` has no constructor.
   That is a deliberate security invariant, and any in-process fake proof would have been fabricated evidence.
2. Real inspection needs the confined worker that only the `solo-cli` binary hosts, so the package proof belongs in
   `crates/solo-cli/tests/media_worker_host_smoke.rs`, whose harness already builds `Root`, `PlatformRoot` and the
   approved `Catalogue` from the installed product. That harness needs asset references that exist in the copied product
   tree; this fixture authors its own references, so matching them is the remaining work.
3. A `PlatformAssetCatalogueV1` cannot be empty (`EmptyCatalogue`) and its entries need declaration, licence and
   provenance, so the refusal-only package case I attempted needs that same installed catalogue.

The next unit is therefore small and specific: point the v2 fixture's references at identifiers the installed product
declares, then run the package path in the CLI harness on both hosts and assert the real content key, MIME, geometry,
output digest, winning owner and public eligibility — plus malformed-bytes refusal and whole-candidate refusal for an
invalid internal obligation.

## 5. Two-host verification

Technical run **`46896890139`** at `f7ea13b`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143515606634` | success |
| `verify (windows-2025)` | `143515607236` | success |
| `avif-reference-oracle` | `143515607322` | success |

Local gates (WSL Ubuntu 26.04): `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -D warnings` **zero** findings; `check-architecture` **legal**
`packages=4 targets=52 files=109 edges=222` — two new targets, two new files, **no new dependency and no new edge**.

Suites: `governed_graphic_delivery` **4**, `property_bridge` **3**, `page_rendering` **5**, `publication_manifest`
**29**, `candidate_seal` **8** (7 locally; `n147_05` needs `SOLO_TEST_SOURCE_FS_ROOT`, which CI provisions and where it
passed).

## 6. Residual scope

1. Governed package execution with real media, as described in §4.
2. Sealed render bound to approved delivery records instead of the raw asset port; direct Markdown images refused in the
   governed path rather than accepted unchecked.
3. Typed public location **values** (R37 projected identifier, kind and field order only).
4. C1 pure-CommonMark and admitted-GFM oracles with per-fixture diagnosis (597 exact, 78 divergent unchanged).
5. §6A.8 self-describing artefact envelope; application-output fixtures; cross-Page fragments; unlisted direct delivery;
   JSON modules; HTTP transport.

## 7. Outcome facts

```text
v2_cascade_input=built
parity_mode=true
invented_slots=0
registered_defaults=0
approved_binding=accepted_type
obligation_plan=accepted_recomputation
internal_obligations_in_plan=3
public_values_missing_from_plan=0
unselected_invalid_refusal=whole_candidate
package_execution_evidence=none
arbitrary_image_bytes_refused=unproven
sealed_render_asset_port=raw
new_dependency_roots=0
architecture_edges=222
governed_media_delivery=partial
c1_pure_commonmark_oracle=not_run
self_describing_artefact=not_completed
http_listener=false
activation=false
publication_authority=false
merge=false
```
