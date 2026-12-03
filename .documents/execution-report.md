# Execution report

**Work item:** R48 — distinct qualified graphics across representations and Sites from one acquired candidate, with
the acquisition integrity completed.

```text
status=PRIMARY_REQUIREMENT_MET
prior_diagnosis=retracted_the_bridge_was_correct
actual_refusal=PropertyResolutionRefusalV1_CardinalityExceeded
cause=deep_declaration_said_inherit_not_suppress
bridge_modified=false
distinct_graphics_per_representation=3
ownership_levels_used=entity+site+representation
sites_in_fixture=2
pages_rendered_from_one_candidate=3
body_reads_per_member_per_pass=1
asset_settle=second_filesystem_observation
second_decoder_run=false
second_worker_run=false
post_acquisition_source_reads=false
serving_authority=false
publication_authority=false
atomic_snapshot=false
```

One candidate acquires three bodies and three authored obligations once, selects a **different** graphic for each
of three representations across two Sites, and renders all three Pages after every source file is deleted.
Verified on Ubuntu and Windows.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `b3ed716` |
| Documentation synchronized from `main` | `fbc49b1` |
| Distinct qualified graphics, single body read, asset settle | `8eef91a` |
| **Verified head** | **`8eef91a`** |
| `main` before this report | `e0cf610` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The R47 diagnosis, corrected

The R47 report claimed the v2 property bridge was entity-scoped. That was wrong, and the refusal was recorded without
being read. A probe over the accepted code shows the bridge and the plan traversing every level exactly as built:

```text
plan.len=3
  obligation role=GraphicFavicon ref=favicon.png  owner=entity acme                       local_index=0 exposure=Public
  obligation role=GraphicFavicon ref=guide.png    owner=main/corporate/guide/en-001       local_index=0 exposure=Public
  obligation role=GraphicFavicon ref=partner.png  owner=main/partner                     local_index=0 exposure=Public
  cascade: every representation resolved
```

The typed refusal was `Legacy(PropertyResolutionRefusalV1 { kind: CardinalityExceeded, owner: <the representation>,
property: GraphicFavicon })`, and its cause was the fixture: a deeper declaration authored with
`"inheritance": "inherit"` **appends** to the inherited contexts, so a single-valued role received two values and the
accepted cardinality rule refused — correctly. The accepted modes are `inherit` and `suppress`; a level that replaces
its parent uses `"suppress"`. Nothing in the bridge or the domain needed to change, and nothing did.

## 3. What R48 proves

`r48_01` authors one candidate with two Sites and three representations:

| Owner | Level that wins | Selected reference |
|---|---|---|
| `main/corporate/home/en-001` | entity | `favicon.png` |
| `main/corporate/guide/en-001` | representation (`suppress`) | `guide.png` |
| `main/partner/home/en-001` | Site `partner` (`suppress`) | `partner.png` |

The single candidate acquires three bodies and three authored obligations, projects all three owners, selects the
graphic authored at each owner's own level, and renders three Pages on two different canonical hosts — each with its
own body, its own delivery record and a distinct rendered digest.

## 4. Acquisition integrity completed

* **One read per body per pass.** `observe_member` now returns the bytes it already transferred together with the
  evidence, and the acquisition retains those; the third read (a separate retention re-open) is gone.
* **The assets settle.** After the whole plan has been inspected once, every Entity obligation is observed a
  **second** time through the same confined reader, and its digest and length must still match the inspection record
  (`asset-changed`, `asset-settle-refused` otherwise). This is a second filesystem observation — never a second
  decoder run, never a second worker — so bodies and assets now share one acquisition window with a real settle

## 5. Executed evidence

Run **`47069756136`** at `8eef91a`, attempt 1 — all three jobs success: `verify (ubuntu-24.04)`
`144125835725`, `verify (windows-2025)` `144125835580`, `avif-reference-oracle` `144125835083`.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r48_01_distinct_qualified_graphics_across_representations_and_sites` | Two Sites, three representations, declarations at entity, Site and representation level with `suppress`. One acquisition: `passes == 2`, three body members, three authored obligations. Three projections, all approved, selecting `favicon.png`, `guide.png` and `partner.png` respectively, with three distinct output digests. Three Pages render on `example.org` and `partner.example.org`, each with its own body, one delivery record and a distinct rendered digest. Then **every body and every asset file is deleted** and all three render to exactly the same bytes | ok | ok |
| `r47_01`, `r47_02` | Multi-representation rendering and per-owner scope difference — unchanged, now through the settled acquisition | ok | ok |
| `r46_01`, `r46_02`, `r45_01`, `r45_02` | Combined acquisition, hidden-asset identity, retained bodies, portable identity | ok | ok |
| `r40_01…05`, `r42_01`, `r42_02`, `r44_01`, `r44_02` | Retained media, exact derived references, index and provenance, empty no-graphic candidate, direct-image refusal, internal-invalid-obligation refusal, every package refusal | ok | ok |
| `n130_04`, `n147_06`, markdown conformance, oracle | Retained parity binding, sealed body, C1 fixtures, AVIF reference oracle | ok | ok |

Local gates at the verified head: `cargo fmt --all` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**; `cargo test --workspace --exclude solo-cli` green except the five
accepted R03 reflink proofs that need the CI fixture filesystem.

## 6. Files touched

| File | Change |
|---|---|
| `crates/solo-adapters/src/entity_acquisition.rs` | `observe_member` returns the transferred bytes; the retention re-open is removed |
| `crates/solo-adapters/src/governed_graphic_delivery.rs` | `settle_entity_assets_v1`: a second confined observation of every Entity obligation, digest and length compared against the inspection |
| `crates/solo-cli/tests/governed_v2_package.rs` | `r48_01` and its three-owner fixture; the PNG marker helper is parameterised |

## 7. Unmet acceptance criteria and residual scope

1. **The checked-result coupling is still not private.** `materialise_mixed_graphic_package_v1` takes the inspection
   set and the staged bytes as two arguments and checks plan identity, obligation order by role and record/byte
   pairing — but a caller could still hand it a foreign set of the same shape. Coupling full ordered obligation
   identities, source evidence, checked bytes and inspections into one privately constructed result (and refusing a
   reordered or foreign same-shape set) is the outstanding integrity item and is **not** done in R48.
2. Platform acquisition is still per candidate rather than shared across owners (one run today, but the pin is
   re-established inside the acquisition rather than held as one checked result).
3. Ordered backgrounds with repeated references/bytes, exact legacy origin/operation provenance matching, and byte
   deduplication keyed by content identity while keeping every authored provenance are unchanged from R46.
4. Site-qualified path→payload lookup for a future transport, unlisted direct delivery, direct Markdown images, typed
   public location values, the separate C1 oracles and the self-describing stored artefact.

## 8. Outcome facts

```text
bridge_traversed_levels=5
fixture_declarations=entity+site+representation
inheritance_mode_for_override=suppress
cardinality_rule_respected=true
obligations_acquired=3
distinct_outputs_selected=3
projections=3
projections_approved=3
pages_rendered=3
hosts=2
body_reads_per_member_per_pass=1
asset_observations_per_acquisition=2
worker_runs_per_candidate=1
inspections_per_candidate=1
files_removed_before_final_render=all
rendered_bytes_unchanged_after_removal=true
new_dependency_roots=0
live_listener=false
activation=false
merge=false
```

  comparison on both.
