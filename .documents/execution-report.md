# Execution report

**Work item:** R119 residual media-path correction — the one finding left open by the consolidated correction (R2-01,
Medium, production defect), executed on `solo-wo-118-avif-v4-r01` from `5e9f03b`.

```text
status=DELIVERED AND TWO-HOST GREEN
head=f936b1a  run 48765852242 (#913) — ubuntu-24.04=success (attempt 1) avif-oracle=success (attempt 1)
              windows-2025=success (attempt 2; attempt 1 failed an unrelated N102 canary, section 5)
base=5e9f03b (the revision the independent review measured; docs base 8b2b405)
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
changed=2 files, +267 −13
        crates/solo-adapters/src/publication_artefact.rs
        crates/solo-cli/tests/governed_v2_package.rs
        No schema, framing, profile, pin, media-grammar, gate or public-provenance change. No new dependency,
        package, target or file.
```

One commit on the branch: `f936b1a`, on top of `5e9f03b`. The four findings already accepted — R1-01, R2-02, R2-E1,
R3-01 — are untouched and re-verified as green, not re-implemented.

## 1. The defect, and what changed

`validate_declared_v1` derived each media coordinate as an **absolute** address and then handed that whole string to
the **path-only** length predicate. The predicate measured `https://example.org` as if it were part of a request
target, so every derived coordinate was charged its origin's bytes: at `https://example.org` a 2,048-byte media path
was counted as 2,067 and refused, even though the resolver accepts 2,048 and only refuses more than that.

The module already names the two coordinates this boundary needs. `SiteRouteV1::path_coordinate` is base plus suffix —
the request target a client sends. `SiteRouteV1::emitted` is origin plus base plus suffix — the address a document
names. The correction measures the first and keeps the exact agreement that the record's stored address **is** the
second:

```rust
let path = crate::page_projection::media_path("", record.content_key())…?;
let expected = route.emitted(&path);
if record.emitted_path() != expected { …corrupt-record, naming the emitted path… }
let coordinate = route.path_coordinate(&path);
if !path_is_reachable_v1(&coordinate)
    || coordinate_path_v1(record.emitted_path()) != Some(coordinate.as_str())
{ …corrupt-record, naming the emitted path… }
```

Measured: the request path — Site prefix and real key suffix, **excluding the origin** — against the unchanged common
inclusive 2,048-byte bound (`MAX_REQUEST_TARGET_PATH_BYTES_V1`, which the resolver's own bound is defined as). The
second clause keeps the two facts bound together: the path that was measured is the path the stored absolute address
carries, so the origin is excluded rather than merely ignored.

Nothing else moved. The canonical/alias base checks, the route/entry claim checks under every base of a Site, the
media grammar and derivation, the framing and profile, and every refusal token are as reviewed at `5e9f03b`. The
change cannot admit a coordinate the resolver would refuse: the measured quantity is exactly what the resolver
measures, at the same value, from the same helper.

## 2. Boundary evidence — positive and negative, both directions

Two cases, at the two levels that matter. Both derive the length from the real approved key grammar and measure it
independently; neither reads a length back out of the artefact it is checking.

| Case | What it proves |
|---|---|
| `r2_01_a_media_coordinate_inside_the_bound_is_a_delivery_without_its_origin` (`solo-adapters`, unit) | 2,047 and 2,048 path bytes both assemble, store, and reload against the identity held outside the store, and the reloaded payload answers at the exact address with the exact bytes, MIME and digest. Each case also asserts its absolute address is **longer** than 2,048, so an origin-counting measurement would have refused both. |
| `r2_01_a_media_path_at_the_request_bound_serves_and_one_byte_over_is_refused` (`solo-cli`, end to end) | A real v2 manifest, real Entity root, installed catalogue and confined worker; a **non-root** Site whose prefix is part of the measured path; the artefact stored, then proven through `VerifiedServingArtefactV1::verify` with the expected-identity pin held outside the store. At 2,047 and 2,048 path bytes `respond_payload_v1` returns `Media` with the exact URL, bytes, MIME and digest. At 2,049 the manifest still unifies — its authored coordinate is reachable — and publication authority refuses the derived coordinate as `corrupt-record` naming that address. The resolver then refuses a 2,049-byte target itself with `BadRequest`, before any lookup. |

The 2,049 refusal was already covered at `5e9f03b` by
`r2_01_a_media_coordinate_no_request_can_name_is_refused`; it is retained unchanged and still passes, so the negative
direction is proved at assembly in both the unit and the end-to-end fixture.

Actual measured boundary results. The unit case is the one run with `--nocapture`; the end-to-end case asserts the
same two lengths by construction rather than printing them as its evidence:

```text
r2_01_media bound=2048 suffix=88 over=refused
r2_01_media_path bound=2048 path=2047 absolute=2066 delivered
r2_01_media_path bound=2048 path=2048 absolute=2067 delivered
```

2,066 and 2,067 are the absolute lengths at the origin `https://example.org`; both exceed the bound while the paths
they carry are inside it. That gap is precisely the defect the correction removes, and the fixture is sized so a
regression to origin-counting fails it rather than passing quietly.

## 3. The four accepted corrections, preserved and re-verified

No line of this deliverable touches them; they are listed so their survival is checked rather than assumed.

- **R1-01 — serving authority by construction.** `VerifiedServingArtefactV1` still has private fields and one
  constructor, which reloads with `load_expected` against the caller-held inventory digest and then requires the
  manifest, candidate and inventory to agree. Both response entry points still take that type and nothing else, and
  still return `SealMismatch` for a resolver bound to another manifest. Unchanged at
  `publication_artefact.rs:1515–1529, 5289–5329, 5385–5433, 5572–5592`; the end-to-end fixture in section 2 reaches
  media through that authority, not around it.
- **R2-02 — duplicate quality parameters.** Untouched; `request_resolution` still reports 15 passing cases, the
  duplicate-`q` ladder among them.
- **R2-E1 — independent media identity.** Untouched; `governed_v2_package` still reports 74 passing cases, including
  the derived key, both non-root addresses and the valid-key unassigned-prefix refusal.
- **R3-01 — Case 01's own verdict.** Untouched; both hosted N131 gates ran on this candidate and reported
  `authentic=accepted` and `mutation=rejected`, and the focused N135 gate reported `authentic=accepted`.

## 4. Verification actually performed

Local, on this machine (Windows host; Ubuntu 26.04 WSL for anything that must link or run):

```text
cargo fmt --all -- --check                                                    clean
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings clean (rustc 1.99.1)
cargo test -p solo-adapters --lib r2_01                                      2 passed
cargo test -p solo-adapters --test site_addressing --test route_ledger \
    --test request_resolution                                                12 + 10 + 15 passed
cargo test -p solo-adapters                                                  175 passed, 5 failed
```

The five failures are `source_read_native::snapshot_proofs`, which refuse — before doing any work — when
`SOLO_TEST_SOURCE_FS_ROOT` does not name the R03 reflink fixture filesystem. This checkout has no Btrfs image and no
`mkfs.btrfs`, so those five cannot run here; they are untouched by this change and pass on the hosted Ubuntu job,
which builds that image.

The `solo-cli` native harness cannot run here at all: this checkout refuses with
`PlatformRead("catalogue-unavailable: Unsupported")` from the confined worker, and the *previously accepted*
`r119_08` case fails identically, so the cause is the environment and not this candidate. The Windows checkout also
cannot link (no MSVC linker). The end-to-end boundary case therefore takes its execution evidence from the hosted
hosts, where it ran; that is stated as the limit it is rather than glossed over.

Hosted, exact candidate `f936b1a`, run
[48765852242](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48765852242) (rust-verify
#913):

```text
verify (ubuntu-24.04)   success   attempt 1
avif-reference-oracle   success   attempt 1
verify (windows-2025)   success   attempt 2  (attempt 1: unrelated N102 canary, section 5)
```

Both hosts' raw logs name the new cases as executed and passing:

```text
ubuntu  10:42:11  test publication_artefact::artefact_tests::r2_01_a_media_coordinate_inside_the_bound_is_a_delivery_without_its_origin ... ok
ubuntu  10:42:11  test publication_artefact::artefact_tests::r2_01_a_media_coordinate_no_request_can_name_is_refused ... ok
ubuntu  10:43:00  test r2_01_a_media_path_at_the_request_bound_serves_and_one_byte_over_is_refused ... ok
windows 10:55:01  test publication_artefact::artefact_tests::r2_01_a_media_coordinate_inside_the_bound_is_a_delivery_without_its_origin ... ok
windows 10:55:55  test r2_01_a_media_path_at_the_request_bound_serves_and_one_byte_over_is_refused ... ok
```

Suite counts on the candidate: `solo-adapters` lib 180 passed (Ubuntu) and 182 passed (Windows, host-specific cases);
`governed_v2_package` 74 passed on both hosts. Gates: N131 `authentic=accepted` and `mutation=rejected`, N135
`authentic=accepted` on Ubuntu; the Windows N102 gate reported all six required canaries executed and passed.
Format, strict lint, the whole locked workspace test on both hosts, the architecture checker and refusal self-test,
the test-failure tripwires, the release build and both release smokes are green in the same run.

## 5. Failures, stated plainly

Attempt 1 of the Windows job failed in the step **Windows N102 isolation canaries**, case
`n102_06_observation_path_is_repeatable`, at `media_worker_host_smoke.rs:3468`: on its first repetition the helper
parent exited 63 with `SOLO-N102-ENV-PARENT-V1 refused=probe:write-failed`, meaning its probe write failed before the
observation that repetition exists to repeat. That case exercises worker handle and environment isolation; it touches
no media path, no artefact validation and no code this deliverable changed, and the same case passed on the earlier
candidate `5e9f03b`. I re-ran **only the failed job** on the same commit — no source change, no filter, no
`continue-on-error`, no gate edit — and it passed with the gate's own six-canary evidence line. The rerun is reported
rather than presented as a clean first attempt: a one-off probe-write failure on a hosted Windows runner is a real
event, and it should not be read as either a defect in this correction or a silent retry. Ubuntu and the AVIF oracle
were green on attempt 1 and were not re-run.

## 6. Remaining

Nothing assigned to R2-01 is outstanding. Not attempted, and still absent: any change to the 2,048-byte bound, the
media grammar or key derivation, the v4 framing, the profile, the pins, the gates, the accepted N135 filter, a second
publication authority, a listener or activation, and any deployment or release. The delivery-plan backlog — crawler
robots, sitemap and alternates, remaining publication-engine work, install/upgrade/rollback and release — is unchanged
and not commissioned here.

Residual evidence limits, so they are not mistaken for proof: the positive boundary is proved by the two asserted
cases at 2,047 and 2,048 path bytes together with the 2,049 refusals, not by a sweep of every length; the end-to-end
case's execution evidence is hosted, because no host here can run the confined harness; and the Windows job's green is
attempt 2 after the unrelated canary failure described in section 5.

## 7. State

Branch `solo-wo-118-avif-v4-r01` at `f936b1a`, unmerged and clean, two-host green with the AVIF oracle on the exact
candidate. Documentation base is `main` at `8b2b405`; this report is the only change it carries for this run.
Acceptance of the R2-01 correction, and any milestone disposition, remain with the MCA and independent review.
