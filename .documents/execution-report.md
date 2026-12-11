# Execution report

**Work item:** the current WIP assignment — exact private provenance at the selection, approval and Page-delivery
boundaries, and the private non-root coordinate collision and reserved grammar — executed on
`solo-wo-118-avif-v4-r01` from independently accepted R119 `f936b1a`.

```text
status=DELIVERED AND TWO-HOST GREEN, FIRST ATTEMPT
head=7062400  run 48779579102 (#914) — ubuntu-24.04=success avif-oracle=success windows-2025=success (all attempt 1)
base=f936b1a (independently accepted R119; docs base main 51ae0e1)
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
changed=2 files, +281 −0
        crates/solo-adapters/src/page_projection.rs   (+164, one #[cfg(test)] module only)
        crates/solo-cli/tests/governed_v2_package.rs  (+117, one case)
        No production behaviour, schema, framing, profile, pin, gate, bound or public-provenance change.
```

One commit on the branch, `7062400`, on top of `f936b1a`. The four findings accepted at `5e9f03b` and the residual
R2-01 correction accepted at `f936b1a` are untouched and re-verified green, not re-opened or re-implemented.

## 1. The exact obligations, and what was already proven

The plan names two obligations and requires the existing evidence to be inspected first. That inspection decided what
this round had to add, and it is reported here so the new cases are read as a delta rather than a repetition.

| Obligation | Already established (inspected, not repeated) | Genuinely absent before this round |
|---|---|---|
| Exact qualified declaring/effective owner, selected locator, namespace, authored order and correspondence to approved output at the private selection/approval and Page-delivery boundaries | `r90_01` (real two-Facet fixture, approval → delivery index → associations): effective owner, declaring-owner *presence*, namespace token, entry order, authored reference, emitted URL per base. `r03c1_08`, `r03c1_03` (property resolution): the declaring owner of a value is the level that authored it — entity, facet, site, Page, representation. `ordered_provenance_tests` (unit, synthetic): the refusals for substituted, reordered or foreign provenance. `r47_02`: the selected locator per representation | **No case anywhere read `DeliveryRecordV1::sources()`** — a record's own provenance was produced and never asserted. The declaring owner was only ever asserted as `is_some()` at the index, and never at a Page record. The authored local index and the record positions were unasserted. `selected_locator` had never been tied to the owner or to the record it describes. The delivered digest had only been compared with the *delivered* bytes, never with the authored bytes by a second implementation |
| Private non-root coordinate collision and reserved grammar, through the owning validation boundary, accepted and refused with exact cause | `n136_04/06/09`, `r2_01` (ledger and address index): case-fold, skeleton, base-region, reserved-namespace and prefix-once rules over root and non-root Sites, accepted and refused. `site_addressing`: a reserved Site prefix is refused at the address index | **`PageProjectionRefusalKindV1::MediaPathCollision` had no test at all.** The production refusals at `DeliveryIndexV1::of` and at the Page boundary were unexercised, so the property that makes them correct — that the compared coordinate is the base-prefixed path and not the base-less suffix — was unproven. One shared content-addressed output carrying two ordered sources was likewise unproven at that boundary |

The reserved grammar already accepted at the ledger and address-index boundaries was therefore not repeated; what was
missing was the reserved **media** namespace meeting the claims of the Site that would answer it.

## 2. The two cases

### 2.1 Provenance at both boundaries — the real fixture

`r_prov_01_inherited_provenance_locator_and_order_reach_the_delivery_records` (`solo-cli`, end to end). The declaration
sits on the **Entity** and is inherited by two Pages, so neither Page authored the value it delivers: the declaring
owner is the Entity, the effective owner is the representation, and they must stay two facts. Everything asserted is
derived outside the artefact:

```text
digest  = sha256 of the authored PNG bytes, through sha256_media_worker_bytes_v1 — a second implementation,
          not the artefact's own publication digest
key     = sha256/<digest>.png
address = https://example.org + RESERVED_MEDIA_ROUTE_PREFIX_V1 + /sha256/<digest>.png
owners  = QualifiedOwnerV1::entity(...) and the two representation owners, from the manifest's own identifiers
locator = the member each representation declared
```

At boundary 1 (`UnifiedCandidateV1::projection_for` → `approved()` → `ProjectedMediaV1` / `DeliveryIndexV1`) each Page
must show exactly one inherited graphic whose declaring owner is the Entity, whose effective owner is that Page, whose
namespace is `entity`, whose reference and authored local index are the declared ones, whose content key is the derived
key, and whose digest equals the independently computed one; the ordered association must name the same facts, entry
position 0, and the exact absolute address.

At boundary 2 (`project_candidate_page_v1` → `ProjectedPageV1`) the same facts must survive into the Page:
`facts().owner()`, `selected_locator()` equal to the declared member, one delivery record with the same key, digest,
address and MIME, and `record.sources()` — the mapping a transport is allowed to answer from — carrying the declaring
owner, the effective owner, the namespace, the reference and the authored local position.

### 2.2 The private coordinate and its collision — at the boundary that owns it

`media_coordinate_tests` (`solo-adapters`, unit; two cases). `DeliveryIndexV1::of` is where a derived media path meets
the claims of the Site that would answer it, so it is the owning boundary for both questions.

```text
case a  a_non_root_media_coordinate_collides_only_with_its_own_base_prefixed_claim
        base /shop  →  coordinate /shop/_solo/media/sha256/<digest>.png
        no claim                                    accepted
        claim on the base-less suffix               accepted   (a different coordinate: a root Site's path)
        claim on a sibling coordinate               accepted   (whole-coordinate equality, never a prefix)
        claim on the exact coordinate               REFUSED    media-path-collision, detail "route"
        the same at the root, where they coincide    REFUSED    media-path-collision
        an accepted index grants no serving authority
case b  one_content_addressed_output_keeps_both_ordered_sources_and_their_owners
        1 record, 2 associations, 2 sources; roles in authored order; declaring owner retained on each;
        authored positions 0 and 1; both entries name the one address
```

Case (a) is the discrimination the plan asks for: the refusal fires on the base-prefixed coordinate and **not** on the
base-less suffix, which is exactly the comparison that would silently miss a collision under a non-root base. Case (b)
is the architecture's "distinct ordered association per effective value even when multiple values share one
content-addressed output", asserted on the record's own source list rather than inferred from the bytes.

Measured, printed by the cases themselves:

```text
media_coordinate base=/shop suffix=88 claimed=refused sibling=accepted base_less=accepted
media_coordinate records=1 associations=2 sources=2 addresses=1
r_prov_01 owners=2 declaring=1 locator=declared records=2
```


## 3. The accepted work, preserved and re-verified

Nothing in this deliverable changes production code: the adapter addition is a `#[cfg(test)]` module and the CLI
addition is one test. The accepted guarantees are nevertheless re-verified rather than assumed.

- **R1-01 — serving authority by construction.** Unchanged; the cases here hold a delivery index, which grants no serving
  authority, and never a verified serving authority.
- **R2-02 — duplicate quality parameters.** Untouched; `request_resolution` still reports its 15 passing cases.
- **R2-E1 — independent media identity.** Untouched; `governed_v2_package` reports 75 passing cases, including the derived
  key and both non-root addresses.
- **R3-01 — Case 01's own verdict.** Untouched; N131 ran `authentic=accepted` and `mutation=rejected` in this run.
- **R2-01 — media path measured without its origin.** Untouched; its cases pass in this run, at 2,047 and 2,048 path
  bytes and at the 2,049 refusals.

## 4. Verification actually performed

Local, on this machine (Windows host; Ubuntu 26.04 WSL with rustc 1.99.1 for anything that must link or run):

```text
cargo fmt --all -- --check                                                     clean
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings   clean
cargo test -p solo-adapters --lib media_coordinate -- --nocapture             2 passed (both new cases)
cargo test -p solo-adapters --lib                                             177 passed, 5 failed
cargo test -p solo-adapters --test governed_graphic_delivery \
    --test page_delivery_preparation --test publication_manifest \
    --test request_resolution --test route_ledger --test site_addressing       4+3+29+15+10+12 passed
cargo test -p solo-application                                                120 passed across ten targets
```

The five `solo-adapters --lib` failures are `source_read_native::snapshot_proofs`, which refuse before doing any work when
`SOLO_TEST_SOURCE_FS_ROOT` does not name the R03 reflink fixture filesystem. This checkout has no Btrfs image and no
`mkfs.btrfs`, so they cannot run here; they are untouched by this change and pass on the hosted Ubuntu job, which builds
that image.

The `solo-cli` native harness cannot run here at all. The new case was run and refused with
`assets-refused: PlatformRead("catalogue-unavailable: Unsupported")` from the confined Platform catalogue reader; the
**previously accepted** `r47_02` fails identically on this host, so the cause is the environment and not this candidate.
Its execution evidence is therefore hosted, and that is stated as the limit it is rather than glossed over.

Hosted, exact candidate `7062400`, run
[48779579102](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48779579102) (rust-verify
#914), **attempt 1 for every job**:

```text
verify (ubuntu-24.04)   success   attempt 1
avif-reference-oracle   success   attempt 1
verify (windows-2025)   success   attempt 1
```

Both hosts' raw logs name the new cases as executed and passing:

```text
ubuntu   12:10:15  test page_projection::media_coordinate_tests::a_non_root_media_coordinate_collides_only_with_its_own_base_prefixed_claim ... ok
ubuntu   12:10:15  test page_projection::media_coordinate_tests::one_content_addressed_output_keeps_both_ordered_sources_and_their_owners ... ok
ubuntu   12:10:21  test result: ok. 182 passed; 0 failed          (solo-adapters lib)
ubuntu   12:10:59  test r_prov_01_inherited_provenance_locator_and_order_reach_the_delivery_records ... ok
ubuntu   12:10:59  test result: ok. 75 passed; 0 failed           (governed_v2_package)
windows  12:11:08  test page_projection::media_coordinate_tests::a_non_root_media_coordinate_collides_only_with_its_own_base_prefixed_claim ... ok
windows  12:11:08  test page_projection::media_coordinate_tests::one_content_addressed_output_keeps_both_ordered_sources_and_their_owners ... ok
windows  12:11:09  test result: ok. 184 passed; 0 failed          (solo-adapters lib)
windows  12:11:49  test r_prov_01_inherited_provenance_locator_and_order_reach_the_delivery_records ... ok
windows  12:11:49  test result: ok. 75 passed; 0 failed           (governed_v2_package)
```

The Windows N102 isolation canaries and the N131/N135 gate steps ran inside this same job and the job passed, so the run
is a whole gate pass and not a job-level green over a skipped step. Format, strict lint, the whole locked workspace test
on both hosts, the architecture checker and refusal self-test, the test-failure tripwires, the release build and both
release smokes are green in the same run.

## 5. Failures and limits, stated plainly

No hosted failure occurred in this run: all three jobs passed on attempt 1, including the Windows N102 canaries that
failed intermittently on the previous candidate. That is an observation, not a diagnosis — the intermittent N102
probe-write cause retained as unconfirmed at `f936b1a` remains unconfirmed here, is carried forward as a verification
limitation, and was neither investigated nor masked in this round.

Evidence limits, so they are not mistaken for proof: the positive provenance case asserts two Pages over one inherited
Entity declaration, not every authoring level (the per-level declaring owner is already established by `r03c1_08` and
`r03c1_03`); the ordered shared-output case is asserted at the index boundary with that boundary's own constructor,
because a real candidate authoring two values that resolve to one file cannot be executed on this host; and the collision
case proves the coordinate comparison it names, not a sweep of every Site base.

## 6. Remaining

Delivered: the two obligations this assignment named. Not attempted, and still absent: any change to production
behaviour, the v4 framing, the profile, the 2,048-byte bound, the media grammar or key derivation, the pins, the gates,
the accepted N135 filter, a second publication authority, a listener or activation, and any deployment or release.

Still open in the R03–R04 delivery plan for later assignments, and not commissioned here: physical mapping/no overwrite,
independent candidate framing (preferred/nondefault/twin roots), retained Platform catalogue/source/root and
opening/closing revision/root/pin, exact approved catalogue/no refs, Entity namespace and body mutation/presence,
acquisition exact causes/counters/lookup, native created-directory descendant authority/residue, bounded parser hygiene,
typed public locations, and pure CommonMark/admitted GFM C1 evidence.

## 7. State

Branch `solo-wo-118-avif-v4-r01` at `7062400`, unmerged and clean, two-host green with the AVIF oracle on the exact
candidate at attempt 1. Documentation base is `main` at `51ae0e1`; this report is the only change it carries for this run.
Acceptance of this increment, and any milestone disposition, remain with the MCA and independent review.

