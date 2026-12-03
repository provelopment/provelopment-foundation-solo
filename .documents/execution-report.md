# Execution report

**Work item:** R51 — ordered delivery associations, a real shared immutable payload store, and the renderer's
repeated-reference acceptance.

```text
status=PRIMARY_REQUIREMENT_MET_WITH_NAMED_SHORTFALL
unique_delivery_paths=content_identity_only
associations_per_entry=1
records_per_distinct_payload=1
four_entries_three_paths=correct
renderer_repeated_reference=accepted
shared_payload_allocation=one_per_content_identity
identical_key_different_bytes=refused
candidate_distinct_payload_accounting=implemented
duplicate_authored_source=cascade_refused_by_design
non_default_projection_failure=not_fatal
site_qualified_path_mapping=not_this_run
combined_physical_settle=false
digest_section_count_framing=unchanged
new_dependency_roots=0
merge=false
```

Verified on Ubuntu and Windows: run `47105936786` at `6ced8b0`, attempt 1, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `2f205d7` |
| Documentation synchronized from `main` | `1dd03eb` |
| Ordered associations, ordered render comparison, shared payload store | `5797394` |
| `r51_01` restated against the accepted duplicate-source rule | `cc11a6a` |
| Fixture root holds every declared source; one capability serves both halves | **`6ced8b0`** |
| **Verified head** | **`6ced8b0`** |
| `main` before this report | `bbeced3` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. Entry-to-payload provenance is kept beside the unique path index

`DeliveryIndexV1` now carries **both** facts, because they are different facts:

* `associations()` — one `DeliveryAssociationV1` per authored entry, in package entry order, naming that entry's
  position, role, slot, namespace, reference, authored local index, derived suffix and output digest. Four authored
  entries produce four associations, so no ordered value can lose its provenance.
* `records()` — one record per **distinct content identity**. Four entries whose bytes occupy three content
  identities produce three records under three derived content-addressed paths; the two entries holding identical
  bytes share one path and one record, and the record's own `sources()` list keeps both entries. No second URL is
  invented for a declaration, and `serve`-by-role de-duplication — which silently dropped a same-role layer — is
  gone.

`r50_01` now asserts exactly this: `association_count() == 4`, `unique_payload_count() == 3`,
`records().len() == 3`, entry order exact, the identical pair sharing one suffix, and the shared record carrying two
sources; the Page delivers three records and still renders after every source is deleted.

## 3. The renderer accepts a repeated reference

`project_candidate_page_v1` required **exactly one** media item per effective graphic, so a second entry naming the
same reference was refused as `media-foreign-role: duplicate`. That rule is replaced by an exact **ordered**

## 4. The payload storage is genuinely shared

`SharedPayloadStoreV1` is one candidate-wide store keyed by the approved content key. It holds **one immutable
`Arc<[u8]>` allocation per distinct payload**, interning bytes on first use, refusing any key that would name
different bytes (`shared-payload-mismatch`), and accounting distinct payloads and distinct bytes rather than entries.
Every representation and every Page projection draws its retained bytes from it: `ProjectedMediaV1` now holds the
shared allocation, and `shares_allocation_with` reports whether two media are the same buffer.

`r50_02` proves it end to end: two owners select the same authored graphic, both media hold the **same allocation**,
the candidate counts one distinct payload whose byte count equals that one payload, both Pages report the one
authoritative identity, and the shared bytes are still exactly correct after every body and the source asset are
deleted.

## 5. A repeated authored *source* is refused by design

The two-host run surfaced the accepted rule rather than a defect: one owner naming the same reference at two local
indices is refused by the cascade as `DuplicateGraphicSource` for `graphic.background`, with the exact owner and
property. That is authored property semantics, which this run does not change. `r51_01` therefore asserts that typed
refusal and then proves the reachable repeated-payload case in the same root and one held capability: three ordered
entries over **two** distinct payloads, one derived path shared by the two entries holding identical bytes, one
content key for that pair, and a Page with two delivery records.

comparison: the page's own effective graphics and the media must be the same sequence on role, namespace and authored
reference. A repeated reference is now expected and correct; a substituted asset, a reordering, a missing entry or an
extra entry is still refused (`media-source-mismatch: sequence`, `media-incomplete`/`media-foreign-role:
cardinality`). The rendered identity frames every association, so a repeated layer changes the Page's identity by its
own position even though the delivered path is shared.

## 6. Executed evidence

Run **`47105936786`** at `6ced8b0`, attempt 1 — `verify (ubuntu-24.04)` `144251637594`,
`verify (windows-2025)` `144251636931`, `avif-reference-oracle` `144251637577`, all success.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r50_01_ordered_layers_keep_every_value_and_dedup_only_bytes` | Four ordered entries over three payloads: four associations, three records, exact order, one shared suffix with two sources, Page renders three records after deletion | ok | ok |
| `r50_02_one_shared_payload_serves_two_owners_and_one_identity` | Two owners, one shared allocation, one distinct payload and its exact byte count, one identity reported by both Pages, bytes correct after source deletion | ok | ok |
| `r51_01_repeated_source_is_refused_but_repeated_payload_is_associated_twice` | `DuplicateGraphicSource` for a repeated authored reference, then the copied-bytes case: three associations, two payloads, one shared path, two delivery records | ok | ok |
| `r42_01`, `r48_01`, `r49_01`, `r47_01`, `r47_02`, `r46_01`, `r46_02`, `r45_01`, `r45_02`, `r44_01`, `r44_02`, `r40_01…05`, `n130_04`, `n147_06`, conformance, oracle | Media rendering, three representations across two Sites, owner-independent identity, every package refusal, empty candidate, retained parity binding, C1 fixtures, AVIF oracle | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**; the `r50`/`r51` cases cannot run on this workstation because the
confined reader refuses any filesystem that is not the verified fixture root, so the two-host run is their evidence.

## 7. Unmet acceptance criteria — named, not claimed

1. **A non-default required projection failure still does not refuse the whole candidate.** The default owner's
   refusal is fatal (`projection-refused`, unchanged and accepted); any other owner's refusal is retained as
   `Refused { code }` so one unlisted or ineligible representation cannot destroy the candidate. The plan's stricter
   rule — any *required* public projection failure refuses approved construction regardless of the preferred owner —
   is not implemented, and no negative test exists for it.
2. **Candidate-wide byte budgets.** Distinct-payload count and bytes are accounted (`shared_payload_count`,
   `shared_payload_bytes`) but no candidate-wide budget is enforced: the per-package limits still apply, and an
   over-budget candidate is not refused on the shared total.
3. **Site-qualified immutable delivery mapping is not attempted**: canonical origin/base/full emitted path lookup
   from the shared store, reserved namespace ledger verification, nonroot base, alias and public/unlisted collision
   checks. Serving authority remains `false`.
4. **The combined physical settle is still incomplete.** Both body passes precede the graphics; the asset settle
   compares digest and length only, not physical identity, links or stamps; approved Platform evidence is not
   re-observed in the same window; the window is non-atomic and the source must be quiescent.
5. **The authoritative digest has no explicit section/count framing.** Its inputs are unchanged from R49/R50 (manifest,
   every body, every qualified asset, the pin, every owner's outputs) and the alias is preserved, but the plan's
   explicit section and count boundaries are not implemented.
6. **Backgrounds remain typed ordered records.** They are selected, packaged, delivered and provable in order, but
   they have no presentation treatment; no CSS or HTML treatment was invented, as instructed.
7. Residuals unchanged: typed public location values, separate pure-CommonMark and admitted-GFM oracles, the
   self-describing stored artefact, direct Markdown images, unlisted direct delivery, JSON modules and transport.
8. **Forgery tests remain structural, not adversarial**, and the payload store is candidate-scoped in memory — it is
   not yet a persisted artefact with its own stated identity.



## 8. Outcome facts

```text
ordered_entries=4
delivery_associations=4
distinct_payloads=3
unique_delivery_paths=3
sources_on_shared_record=2
renderer_duplicate_rule=replaced_by_ordered_sequence
repeated_payload_across_paths=one_path_two_associations
repeated_authored_source=refused_duplicate_graphic_source
shared_store_allocations_per_payload=1
identical_key_different_bytes=refused
shared_bytes_after_source_deletion=exact
owners_sharing_one_allocation=2
default_projection_refusal=fatal
non_default_projection_refusal=retained
candidate_distinct_payload_bytes=accounted_not_budgeted
site_qualified_path_mapping=false
combined_physical_settle=false
new_dependency_roots=0
live_listener=false
activation=false
merge=false
```
