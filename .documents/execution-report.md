# Execution report

**Work item:** R53 — the combined physical observation boundary, deterministic movement refusal, the package-byte
accounting defect, and the framed qualified candidate identity.

```text
status=PRIMARY_REQUIREMENT_MET_WITH_NAMED_SHORTFALL
package_byte_total=own_entry_distinct_payloads
package_byte_arithmetic=checked
repeated_payload_length_bug=corrected
combined_observation_window=open_assets_bodies_close
settle_evidence_fields=identity_length_links_stamps_fingerprint_digest_presence
same_byte_replacement=refused
different_byte_replacement=refused
window_is_atomic_snapshot=false
identity_framing=named_counted_length_framed_sections_v2
namespace_check_at_construction=true
platform_drift_case=not_executed
qualified_provenance_complete=false
artifact_and_render_validation=false
serving_authority=false
new_dependency_roots=0
merge=false
```

Verified on Ubuntu and Windows: run **`47125927420`** at `f2d70b2`, attempt 1, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `0ece884` |
| Documentation synchronized from `main` | `b4eb109` |
| Byte total, observation window, framed identity, construction-time namespace check | `22d4217` |
| Settle matched by obligation reference; movement case made identity-independent | **`f2d70b2`** |
| **Verified head** | **`f2d70b2`** |
| `main` before this report | `af71b38` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The package byte total defect is corrected

`approved()` summed the package's unique bytes by reading the retained length at `counted.len() - 1` — the number of
distinct keys seen so far — instead of at the entry's own position. With entries `A, A, B` where `A` is the shared
payload, the second distinct key read `retained[0]`, so a repeated payload silently reported the *first* payload's
length in place of the payload that had been skipped.

The length is now read at that payload's own index, each addition is `checked_add` (`package-bytes-overflow` refuses
rather than wrapping), and `r53_01` pins the result: three ordered entries over two content identities of **unequal
length**, `entry_count == 3`, `unique_payload_count == 2`, and `package.total_bytes() == shared.len() + other.len()`
equal to the candidate store's own `shared_payload_bytes()`. The same case proves one shared key carries one set of
metadata — MIME, geometry, byte length and digest of exactly the retained bytes — and that the two entries holding
identical bytes share one allocation and one delivered path.

## 3. One combined observation window, settled on complete evidence

* `AssetObservationWindowV1` is opened over **every authored Entity asset** before anything is inspected or selected,
  recording the complete physical evidence of each: handle identity, byte length, link count, both timestamps, the byte
  fingerprint, the digest of exactly the transferred bytes, and presence.
* The candidate then acquires every **declared body** inside that open window, and settles the window last:
  `settle_asset_observation_v1` observes the same authored set again and requires **every** field of every observation
  to be equal, then requires the settled evidence to be the evidence of the bytes that were actually inspected. The
  comparison is by authored reference, not by position, because the inspection set covers Platform obligations too.
* Movement is therefore deterministic: a source rewritten to the **same bytes** is a movement (its object, links or
  stamps moved), and different bytes are refused by the digest as well. `r53_02` executes both, and also shows a window
  reopened after the first state is internally consistent before the second change moves it.
* The limit is stated in the type rather than implied: `AssetObservationWindowV1::is_atomic_snapshot()` is always
  `false`. The window is a bounded pair of observations over a source that must stay quiescent; a movement that begins
  and ends between two observations is unobservable by construction, and no atomic filesystem snapshot is claimed.

## 4. The candidate identity is explicitly framed

`unified_candidate_digest_v1` now emits `solo.unified-candidate.v2`: every section is **named and counted**, and the
framing length-prefixes every field, so two different candidates cannot concatenate to the same input and a reader can
reconstruct which section and which entry each contribution belongs to. The sections are `bodies` (each declared
member's kind, path, presence and digest), `assets` (each obligation's namespace, role, slot, exposure, reference and
digest), `pin` (the approved Platform library version and catalogue digest), `owners` with per-owner `payloads`,
`media`, `records` — now including each record's emitted path, byte length and MIME — `associations` (entry position,
role, namespace, reference, emitted path and digest) and `store` (unique payload count and unique bytes). No host fact
enters it, and the owner-independent alias is preserved.


## 6. Executed evidence

Run **`47125927420`** at `f2d70b2`, attempt 1 — `verify (ubuntu-24.04)`, `verify (windows-2025)` and
`avif-reference-oracle` all success.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r53_01_package_bytes_count_each_distinct_payload_at_its_own_entry` | Three ordered entries over two payloads of unequal length: the package total is the two distinct payloads (not the first twice), equal to the store's own unique bytes, with identical metadata and one allocation on the shared key | ok | ok |
| `r53_02_observation_window_refuses_deterministic_movement` | A same-byte replacement is refused as movement; a reopened window is consistent; different bytes move it again; the window declares it is not an atomic snapshot | ok | ok |
| `r52_01`, `r52_02`, `r52_03`, `r51_01`, `r50_01`, `r50_02`, `r49_01`, `r48_01`, `r47_02`, `r47_01`, `r46_01`, `r46_02`, `r45_01`, `r45_02`, `r44_01`, `r44_02`, `r42_01`, `r42_02`, `r40_01…05`, `n130_04`, `n147_06`, conformance, oracle | Required-projection refusal and exact budget edge, Site-qualified paths and nonroot base, ordered associations and duplicate-source refusal, shared allocation across owners, governed media rendering, every package refusal, retained parity binding, three representations across two Sites, C1 fixtures | ok | ok |

Local gates at the verified head: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**. The native package suites are gated on this workstation
(`SOLO_TEST_SOURCE_FS_ROOT` must name the R03 fixture filesystem), so the two-host run is their execution evidence.

## 7. Unmet acceptance criteria — named, not claimed

1. **Platform source drift is not executed.** The window observes every authored Entity asset; the approved Platform
   library is bound through the pinned catalogue and its parity digest, and a drifted catalogue is refused by the
   binding, but no case moves a Platform source inside the window. The deterministic movement set executed here is the
   Entity one: same-byte replacement and different-byte replacement.
2. **The native positive twin-root observation is not re-executed in this round.** The R46/R49/R50 twin-root and
   retained-parity evidence stands, and `r53_02` is a negative movement case; no new positive pass shows two roots
   agreeing over the combined window.
3. **Qualified provenance is still incomplete.** Associations carry entry position, role, slot, namespace, typed
   reference, local index, suffix, emitted path, digest, MIME and the store's accounting, but **not** the declaring
   versus effective qualified owner, the exposure at declaration, or the origin/operation that produced the value; the
   exact legacy origin/operation match is therefore still not carried end to end.
4. **Cross-Site alias and public/unlisted collision fixtures are not executed.** The construction-time check compares
   against the owning Site's own claims, and reserved-namespace refusal belongs to the accepted route grammar, but no
   new fixture drives a foreign Site's alias or a public/unlisted separation through the index.
5. **No post-deletion lookup proof.** `r52_03` and `r53_01` read from the store, and R50 proves bytes survive source
   deletion, but no case deletes the sources and then resolves an exact emitted path.
6. **The physical evidence is deliberately outside the identity** and is not carried as a separate section: the
   candidate digest is host-independent by construction, so the window's identities, links and stamps are reported but
   never folded in. A separate physical-evidence record with its own stated identity does not exist yet.
7. **Unchanged from R52:** the self-describing stored artefact, complete required Page render validation, typed public
   location values, separate pure-CommonMark and admitted-GFM oracles with actual output, direct Markdown media,
   unlisted direct delivery, JSON modules, background presentation and transport.
8. **Forgery tests remain structural, not adversarial**, and the store and window are candidate-scoped in memory.

## 8. Outcome facts

```text
byte_total_position_bug=fixed
byte_total_checked_arithmetic=true
byte_total_test=A_A_B_unequal_lengths
shared_key_metadata_identical=true
observation_window_order=assets_then_bodies_then_settle
settle_compared_fields=7
settle_match=obligation_reference
same_byte_replacement=refused
different_byte_replacement=refused
window_atomic_snapshot=false
window_quiescent_source_required=true
identity_version=solo.unified-candidate.v2
identity_sections=bodies_assets_pin_owners_payloads_media_records_associations_store
identity_field_framing=length_prefixed
identity_section_counts=explicit
namespace_check_at_construction=media-path-collision
namespace_check_at_render=retained
platform_drift_case=false
twin_root_positive_this_round=false
qualified_provenance_complete=false
cross_site_alias_fixture=false
post_deletion_lookup_proof=false
physical_evidence_in_identity=false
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

## 5. Namespace safety is decided at construction

The delivery index refuses a path the **owning Site's** route and alias ledger already claims while it is being built
(`media-path-collision`), not only when a Page happens to render; the render-time comparison stays as defence in
depth, together with the exact Site-route equality check (`media-site-mismatch`). `unify_candidate_v1` supplies each
owner's own claims from the one route ledger the candidate's source integrated, a pure derivation that reads nothing.
