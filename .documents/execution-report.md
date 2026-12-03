# Execution report

**Work item:** R45 — the whole-Entity source/media acquisition boundary and the portable candidate identity.

```text
status=PRIMARY_REQUIREMENT_MET
acquisition=one_transaction_two_passes_whole_declared_source_set
passes=2
retained=checked_bytes
seal_reads_through_acquisition=true
per_page_whole_candidate_acquisition=false
portable_identity=manifest+observed_sources+platform_pin+approved_outputs
physical_root_in_portable_identity=false
post_acquisition_reads=false
serving_authority=false
publication_authority=false
atomic_snapshot=false
```

A candidate is now the state one held root was observed in, twice, over **every** source its manifest
declares; the seal reads through that observation, so a validated representation costs no second acquisition.
Verified on Ubuntu and Windows.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `5e99986` |
| Documentation synchronized from `main` | `1d543aa` |
| Whole-Entity acquisition, portable identity | `067df4d` |
| **Verified head** | **`067df4d`** |
| `main` before this report | `28a4359` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The acquisition boundary

`acquire_whole_entity_v1` is one bounded transaction over the manifest's **own** declared set — every
representation's declared JSON *and* Markdown candidate, whether or not that representation ends up choosing it:

1. both passes observe the whole set before anything is compared, so a later member moving cannot hide behind an
   earlier one;
2. each member's own handle supplies identity, length, links and stamps, and the read must agree with the probe,
   so a member that moves *during* its own read refuses rather than being recorded as absent;
3. the two passes' full evidence is compared member by member, and any difference refuses `changed` — a candidate
   never settles on a state no single observation saw;
4. only the pass that was just confirmed is retained, deduplicated by content identity.

`EntityAcquisitionV1` is itself the `SourceReadPort` the seal reads through, so `seal_whole_candidate_v1` on a
candidate performs **no** filesystem read at all, and `UnifiedCandidateV1` binds every sealed body to a retained
member (`content-mismatch` otherwise). The window is explicit: the acquisition is a two-pass observation, not an
atomic snapshot, and it says so in its own constants.

## 3. The portable candidate identity

`portable_identity()` is one SHA-256 over a canonical, ordered, self-describing record of:

* the manifest digest;
* the **source identity** — the manifest plus every declared member's presence, length and digest;
* the verified Platform pin;
* every approved output identity, in index order (derived path, digest, MIME, byte length).

The physical root is deliberately outside it: the same content through two roots is the same candidate, and the

## 4. Executed evidence

Run **`47049518770`** at `067df4d`, attempt 1 — all three jobs success: `verify (ubuntu-24.04)`
`144057595971`, `verify (windows-2025)` `144057595504`, `avif-reference-oracle` `144057595938`.

| Case | What it executes | Ubuntu | Windows |
|---|---|---|---|
| `r45_01_one_acquisition_supports_the_representations_without_reacquiring` | Two passes, one declared member, retained bytes, `acquisition.root() == entity_root()`; the Page's body digest equals the acquired member's digest; the source file is then **deleted from the root** and the candidate still reseals to the same digest, renders the same body and the same delivery records | ok | ok |
| `r45_02_portable_identity_is_the_content_and_not_the_root` | Two roots, identical manifest and bytes → equal source identity and equal portable identity while `entity_root()` differs; a third root with a changed body → different source identity and different portable identity; the identity is reproduced byte-for-byte from the candidate's own stated evidence | ok | ok |
| `r42_01`, `r44_01`, `r44_02`, `r42_02`, `r40_01…05` | Retained media, exact derived references, index/records/provenance, empty no-graphic candidate, direct-image refusal, limits and every package refusal — all still green through the new boundary | ok | ok |
| `n130_04`, `n147_06`, markdown conformance, oracle | Retained parity binding, sealed body, C1 fixtures, AVIF reference oracle | ok | ok |

Local gates at the verified head: `cargo fmt --all` clean; `cargo clippy --workspace --all-targets
--all-features --locked -- -D warnings` **zero**; the full workspace suite runs in CI, where the R03 fixture
filesystem those proofs require is mounted.

## 5. Files touched

| File | Change |
|---|---|
| `crates/solo-adapters/src/entity_acquisition.rs` | New: the two-pass whole-Entity source acquisition, its evidence, refusals, retained bytes and its `SourceReadPort` implementation |
| `crates/solo-adapters/src/candidate_seal.rs` | `declared_source_members` — the manifest's own declared set, unfiltered by what any selector chooses |
| `crates/solo-adapters/src/governed_graphic_delivery.rs` | `UnifiedCandidateV1` carries the acquisition, seals through it, binds sealed bodies to retained members, states `source_identity()` and `portable_identity()` |
| `crates/solo-adapters/src/lib.rs` | Exports the acquisition surface |
| `crates/solo-cli/tests/governed_v2_package.rs` | `r45_01` and `r45_02` |

## 6. Residual scope

1. **Assets are bound by their approved output identities, not by their own source digests.** The package does
   inspect every authored obligation (internal, suppressed, unlisted included) and refuses an invalid one, but a
   byte change to an asset that is neither approved nor rendered does not move the portable identity yet. Binding
   each obligation's source digest is the next honest step and needs the inspection evidence to reach the package
   record.
2. Unlisted direct delivery and the transport that answers `/_solo/media/…`; the paths are derived, indexed and
   emitted, and no component serves them.
3. Direct Markdown image admission via a governed direct-content mapping — still refused.
4. Typed public location values; the separate pure-CommonMark and admitted-GFM oracles; the self-describing stored
   artefact.
5. The seal remains a two-pass observation proof rather than an atomic whole-candidate snapshot, and both it and
   the acquisition state that.

## 7. Outcome facts

```text
acquisition_transaction=one
acquisition_passes=2
declared_set=every_representation_json_and_markdown
member_evidence=identity+length+links+stamps+digest
probe_read_agreement=enforced_per_member
cross_pass_agreement=enforced_member_by_member
retention=checked_bytes_deduplicated
seal_port=the_acquisition_itself
retained_bodies_bound_to_sealed_bodies=enforced
portable_identity_inputs=4
physical_root_in_identity=false
twin_roots_same_identity=true
changed_body_changes_identity=true
serving_authority=false
publication_authority=false
new_dependency_roots=0
architecture_edges=222
live_listener=false
activation=false
merge=false
```

root is stated separately by `entity_root()`.
