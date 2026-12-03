# Execution report

**Work item:** R52 — complete required-projection approval, a bounded authoritative payload store, and exact
Site-qualified delivery lookup.

```text
status=PRIMARY_REQUIREMENT_MET_WITH_NAMED_SHORTFALL
required_public_projection_failure=candidate_refusal
required_refusal_owner_independent=true
tolerated_refusal=unlisted_owner_not_projected_only
candidate_payload_budget=enforced_before_retention
candidate_budget_arithmetic=checked
over_budget_partial_approval=none
package_total_bytes=unique_not_per_entry
emitted_path=canonical_origin_plus_base_plus_suffix
index_path_to_payload_lookup=exact
renderer_path_source=stored_emitted_path
foreign_site_index=refused
reserved_namespace_collision=refused
combined_physical_settle=false
identity_section_count_framing=false
serving_authority=false
new_dependency_roots=0
merge=false
```

Verified on Ubuntu and Windows: run **`47116415468`** at `0ece884`, attempt 1, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `6ced8b0` |
| Documentation synchronized from `main` | `5483a95` |
| Required-projection refusal, bounded store, Site-qualified paths | `1f89c01` |
| Accepted media assertions restated on the Site-qualified form | **`0ece884`** |
| **Verified head** | **`0ece884`** |
| `main` before this report | `c5184c2` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. A failed required projection refuses the candidate

`unify_candidate_v1` now decides the whole candidate's approval **before** it reports any owner's result:

* Each owner's projection carries the ledger's own display intent, so `public` is *required* and `unlisted` is not.
* After the projection pass, **any** refused projection refuses the candidate with `required-projection-refused`,
  carrying the owner description and the underlying code. The preferred owner changes nothing: preferring the page
  that fits and preferring the page that does not produce the same kind and the same failed owner.
* The one tolerated refusal is the accepted unlisted outcome, `unlisted` + `owner-not-projected`, which stays an
  explicit exclusion with its own typed code. An invalid obligation is never converted into an exclusion: anything
  else — a scoped limit, an inconsistent index, a missing binding — is fatal.
* The accepted empty-discovery state is untouched: a representation that selects nothing is still an **approved
  empty package**, not a refusal (as `r47_02` establishes), so an unlisted Page is empty rather than excluded.

`r52_01` executes the real non-default failure: a two-Page fixture where the guide Page selects two graphics against

## 3. The payload store is the one authoritative store, and it is bounded

* **One allocation per content identity, candidate-wide.** The store interns the accepted package's output bytes
  once; the package's own `retained` vector holds the store's `Arc<[u8]>` rather than a copy, the media hold the same
  allocation, and the index names it through the content key. `ApprovedV2PackageV1::total_bytes` is now the **unique**
  byte total, so two entries holding one content identity contribute it once.
* **Same key means the same payload, everywhere.** Interning refuses a key whose bytes differ, and the index refuses a
  shared key whose digest, byte length, MIME or geometry disagree, so one key can never name two payloads or two
  formats across owners.
* **The budget is decided before anything is retained.** `intern` adds the length with `checked_add` (overflow refuses
  as `payload-budget-overflow`), refuses as `payload-budget-exceeded` when the candidate would exceed the payload
  ceiling or the byte ceiling, and pushes nothing on refusal. A refused owner therefore leaves no partial approved
  result — the whole candidate refuses through §2.
* **The bound is the existing governed bound, applied candidate-wide.** The candidate may retain at most
  `max_entries` distinct payloads and `max_total_bytes` distinct bytes — the same documented governed constants
  (16, 8 MiB) that bound one scoped package, now applied to the union, which is strictly narrower than the sum of the
  scoped bounds. Ordered entry, authored obligation and distinct payload counts stay separate numbers
  (`entry_count`, `obligation_count`, `association_count`, `shared_payload_count`).
* The scoped preparation API keeps using a store of its own, under the same bounds, so the scoped and candidate-wide
  paths cannot disagree about what fits.

`r52_02` executes the exact edge: two Pages each selecting a different single payload, so each scoped package fits.
The exact candidate total is approved; one byte less refuses the candidate with `required-projection-refused`
carrying `payload-budget-exceeded`. `r50_02` continues to prove that both owners of one graphic hold **the same**
allocation, that the candidate counts one distinct payload and its exact bytes, and that the bytes survive the
deletion of every source.

## 4. Delivery paths are Site-qualified and resolve exactly

* The validated Site binding is turned into one `SiteRouteV1` (canonical origin + base) **once per owner**, and each
  owner's index is built with it. Every record and every ordered association carries one `emitted_path` —
  `origin + base + derived suffix` — computed at index construction from the content key alone. No authored path is
  involved, and nothing is re-assembled at render time.
* `DeliveryIndexV1::lookup(path)` answers an exact Site-qualified path with its immutable record (payload digest, MIME,
  byte length, geometry, ordered sources); `lookup_entry(path)` answers with the ordered association. There is no
  suffix-only transport lookup and no raw source path anywhere in the mapping.
* The renderer emits `record.emitted_path()` verbatim for the favicon `href` and the logo `src`, and the Page identity
  now frames the emitted paths as well as the associations.
* The Page refuses an index built for another Site (`media-site-mismatch`) and refuses any emitted path its **own**
  Site's route and alias ledger already claims (`media-path-collision`), so the reserved namespace is checked against
  the existing route grammar rather than assumed free. Holding a route grants no serving authority; the flag stays
  `false` and no listener exists.

`r52_03` executes the nonroot base (`https://example.org/docs`): the route is exactly that origin and base, each
record's emitted path is `origin + base + suffix`, the exact lookup returns the same digest, MIME and byte length, the
retained bytes are the package's, no emitted path contains an authored file name, the document carries both emitted
paths, the favicon `href` is the exact emitted path, and the logo `src` is too.

an entry ceiling of one. Unifying from either owner refuses with the same kind; under the hard limits both
projections are approved (1 and 2 media), three distinct payloads are retained and no publication authority exists.


## 5. Executed evidence

Run **`47116415468`** at `0ece884`, attempt 1 — `verify (ubuntu-24.04)`, `verify (windows-2025)` and
`avif-reference-oracle` all success.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r52_01_required_projection_refusal_is_owner_independent` | A required public projection that cannot fit refuses the candidate from either preferred owner with the same kind and the failed owner named; the same fixture is fully approved under the hard limits and no authority is granted | ok | ok |
| `r52_02_candidate_byte_budget_is_exact_and_owner_independent` | Two distinct payloads, one per scoped package: unique count and unique bytes, the exact bound approved, one byte less refused as `payload-budget-exceeded` while each scoped package alone still fits | ok | ok |
| `r52_03_emitted_paths_are_site_qualified_and_resolve_exactly` | Nonroot base `/docs`: exact route, `origin + base + suffix` per record, exact path lookup with matching digest/MIME/bytes, no authored file name in a delivered path, favicon `href` and logo `src` emitted verbatim | ok | ok |
| `r47_02`, `r47_01`, `r50_01`, `r50_02`, `r51_01`, `r42_01`, `r42_02`, `r44_01`, `r44_02`, `r45_01`, `r45_02`, `r46_01`, `r46_02`, `r48_01`, `r49_01`, `r40_01…05`, `n130_04`, `n147_06`, conformance, oracle | Unlisted-versus-public selection in one candidate, ordered associations and duplicate-source refusal, shared allocation across owners, governed media rendering, every package refusal, retained parity binding, three representations across two Sites, C1 fixtures | ok | ok |

`r42_01` and `r44_01` previously expected the suffix-only reserved path in the document; the accepted renderer now
writes the Site-qualified path the plan required, so both expectations moved to that form, and `r44_01` pins the
record's emitted path to its Site-qualified derivation.

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**. The native package suites are gated on this workstation
(`SOLO_TEST_SOURCE_FS_ROOT` must name the R03 fixture filesystem), so the two-host run is their execution evidence.


## 6. Unmet acceptance criteria — named, not claimed

1. **The combined physical settle is still not one window.** Both body passes finish before the graphics; the asset
   settle compares digest and length, not physical identity, link count, stamps or approved Platform evidence in the
   same observation; the window is non-atomic and the source must be quiescent. Deterministic same-root movement
   (body replaced during graphics, same-byte replacement, hidden asset) is not executed as one settle.
2. **The authoritative candidate identity still has no explicit section/count framing.** Its inputs grew (emitted
   paths join associations) and the alias is preserved, but the stable section and count boundaries, the complete
   body/asset/owner/association/path/payload evidence framing and the exact Platform version/catalogue digest inside
   the identity remain unimplemented; physical evidence is not carried separately.
3. **Qualified provenance is not fully carried into the associations.** They hold entry position, role, slot,
   namespace, typed reference, local index, suffix, emitted path and digest, but not the declaring versus effective
   qualified owner, the exposure at declaration, or the origin/operation that produced the value.
4. **The candidate budget reuses the existing governed constants candidate-wide** rather than a separately derived
   narrower pair, and it has no separate ordered-entry or obligation ceiling of its own; the reasoning is stated in
   §3, but "explicitly documented narrower consistent bound" is only partly satisfied.
5. **A cross-Site alias and a public/unlisted collision are not executed end to end.** The checks are exact string
   comparisons against the owning Site's ledger and the rendered Site's binding, but no fixture exercises a foreign
   Site's alias or a path claimed by another Site's Page.
6. **No post-acquisition read is proven for the Site-qualified path.** The index and the lookup are built from the
   store and `r50_02` proves the bytes survive source deletion, but `r52_03` does not delete its sources after
   resolving the exact paths.
7. **Background presentation, typed public location values, separate pure-CommonMark and admitted-GFM oracles, the
   self-describing stored artefact, direct Markdown media, unlisted direct delivery, JSON modules and transport**
   remain exactly where R51 left them.
8. **Forgery tests remain structural, not adversarial**, and the store is candidate-scoped in memory rather than a
   persisted artefact with its own stated identity.

## 7. Outcome facts

```text
required_projection_refusals_are_fatal=true
tolerated_exclusions=unlisted_owner_not_projected
empty_discovery=approved_empty_package
candidate_unique_payload_ceiling=16
candidate_unique_byte_ceiling=8388608
budget_checked_arithmetic=true
budget_refusal_before_retention=true
package_total_bytes=unique
allocations_per_content_identity=1
store_shared_by_packages_media_index=true
emitted_path_derivation=validated_binding_once
path_lookup=exact_string
foreign_site_index=media-site-mismatch
route_or_alias_collision=media-path-collision
renderer_emits=stored_emitted_path
favicon_href_site_qualified=true
logo_src_site_qualified=true
nonroot_base_executed=true
combined_physical_settle=false
identity_section_count_framing=false
typed_location_values=false
background_presentation=false
direct_markdown_media=false
unlisted_direct_delivery=false
json_modules=false
transport=false
serving_authority=false
live_listener=false
activation=false
merge=false
```
