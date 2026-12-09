# Execution report

**Work item:** R119 — the accepted typed candidates carried through real acquisition, confined inspection and an approved package, on the slot-aware and legacy envelope paths.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=ca378fc — run 48318062166: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=af76e59 (accepted 374faa1 planning + mixed-format refusal); docs from main aad4cf6
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Beyond planning: real acquisition, real workers, real approval

`crates/solo-cli/tests/media_worker_host_smoke.rs::n131::r119_10` starts from the same typed inputs R119 already
accepts and drives them all the way through the production path — `prepare_mixed_graphic_package_v1` over a real Entity
root, a real approved Platform root, the real inert catalogue and `ConfinedGraphicInspectAdapterV4` — so inspection,
Platform pinning, selection and retention are all the shipped code, not a fixture. Execution is hosted: the suite
refuses to run without `SOLO_TEST_SOURCE_FS_ROOT`, and both locked hosts ran it green.

Slot-aware package, asserted record by record:

- scoped to exactly the requested representation (`package.owner()`), eligibility `Public`, discoverable, **no**
  publication authority, **two** entries in registry-then-slot order;
- `graphic.logo`: `slot = primary`, namespace **Platform**, **no** winning EFS owner, **no** local index — the approved
  root registration arriving at delivery with its own identity;
- `graphic.favicon`: `slot = primary`, namespace **Entity**, winning owner = the declaring representation, reference
  `logo.png`, and its own distinct content key — two distinct ordered associations;
- every entry: retained payload digest equals the approved `output_sha256`, retained length equals `output_bytes`,
  measured geometry non-zero, a 64-hex source digest of its own, and `total_bytes` equals the retained sum;
- the authored `internal` `graphic.social-preview` was planned (`entity_count = 2`) and inspected, yet **no entry** of it
  exists: the internal exclusion is validated end to end, not filtered by the fixture.

## 2. A failure I had to correct, retained

The first push of this test failed on **both** hosts:

```text
assertion `left == right` failed:  left: None  right: Some(0)
  at crates/solo-cli/tests/media_worker_host_smoke.rs:13444  (favicon.origin_local_index())
```

The expectation was mine and it was wrong, not the implementation: a **named-slot** selection carries no legacy local
index, because a local index is the position of a value inside the legacy envelope. The test now asserts that
distinction explicitly, and the legacy form gets its own package so the index-bearing form is evidenced instead of
assumed.

## 3. Legacy envelope package, independently

A second package in the same test uses the adapters' own typed seam (`TestPackageSeamV1` with
`TestMixedFormatV1::LegacyEnvelope` and `TestMixedDeclarationV1`s) through
`prepare_unpublished_graphic_package_from_roots_v1`. It asserts clean construction and approval refusals, non-empty
delivery, discoverability, no authority, no routing, and for every entry: `slot == "legacy-envelope"` (no invented slot
identity), the `graphic.background` role, non-zero geometry, 64-hex source/output digests and non-empty approved payload.
No JSON was invented and no approval was forged on either path.

## 4. Verification

```text
cargo fmt --all --check                                       FMT_OK
cargo clippy --workspace --all-targets -- -D warnings          exit 0
cargo clippy -p solo-cli --tests --target x86_64-pc-windows-msvc -D warnings  exit 0
run 48318062166 @ ca378fc   ubuntu-24.04=success  windows-2025=success  avif-oracle=success
                            (n131::r119_10 ... ok on both hosts)
```

`cargo test -p solo-application --test graphic_asset_inventory` stays green locally (8 passed), so the accepted planning
evidence is unchanged.

## 5. Still not delivered — with the reason

1. **Normalized media authority reuse positives** (configured HTTP scheme, normalized host) — no fixture binds a Site at
   the configured HTTP scheme yet; the validated-host path is only exercised for the default port case.
2. **Representation-redirect owner/visibility agreement and missing-target refusal** — assembly already refuses an alias
   on a non-public representation and entry paths on a Page with no public representation, so no authored manifest
   reaches these states; no defensive seam was found that does not weaken assembly, and none was forced.
3. **Originating no-canonical-claim** — the guard exists; no authored state produces a sealed representation without a
   canonical claim. `r115_03` remains selected-body refusal, not visibility evidence.
4. **Authored SVG geometry/named attributes and public-intent entry bytes** — this round's package used PNG sources, so
   the SVG-at-delivery proof is unchanged from earlier increments rather than extended here.
5. **Same-host disjoint non-root bindings** and alias/entry exclusion in inventory/discovery beyond the base relay.
6. Long-standing residuals: direct Markdown media, JSON modules, background presentation, private non-root coordinate
   collision, reserved grammar proof, acquisition/native residuals.

## 6. State

Branch `solo-wo-118-avif-v4-r01` at `ca378fc`, unmerged, two-host green. This report is the only change on `main`.
