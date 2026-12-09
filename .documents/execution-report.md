# Execution report

**Work item:** R119 — the typed slot-aware cascade fixture, the legacy multi-value parity fixture, and the guard between them.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=374faa1 — run 48309988992: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=ff39d11 (accepted payload revision binding, stored reload of locales/base alias/non-default media); docs from main d67318d
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Typed slot-aware fixture — executed locally, not inferred

`crates/solo-application/tests/graphic_asset_inventory.rs::r119_09` builds the cascade through the **existing typed
interfaces** — `ApprovedPlatformAssetV1`, `ApprovedPlatformGraphicBindingV1`, `PlatformGraphicBaselineRecordV1`,
`PlatformGraphicBaselineV1`, `validate_declared_properties_v1`, `OwnerGraphicSelectionsV1`,
`GraphicSlotSelectionV1::append`, `GraphicCascadeInputV1::new`, `collect_mixed_graphic_obligations_v1` — with no invented
JSON syntax and no forged approval. `cargo test -p solo-application --test graphic_asset_inventory` →
**8 passed, 0 failed**, printing `r119_09 slot_obligations=3 legacy_obligations=2 mixed=refused`.

Slot-aware candidate (approved Platform root registration at the named `primary` slot + two authored named slots):

- the root registration is planned **first**, in the **Platform** namespace, at `slot = Some("primary")`, with
  **no** EFS declaring owner, `local_index = 0`, role `graphic.logo`, `exposure = public`;
- `graphic.favicon` at `primary`: `origin = AuthoredSelection`, declaring owner = the Bali `en-001` representation,
  namespace `entity`, reference `icons/favicon.png`, `exposure = public`, not internal;
- `graphic.social-preview` at `primary`: same owner and namespace, reference `social/preview.png`,
  `exposure = internal`, `is_internal() = true` — the private value is **planned and marked internal**, never dropped;
- counts: `platform_count = 1`, `entity_count = 2`, and the plan grants no publication authority.

## 2. Legacy multi-value parity candidate — and a real contract finding

The first version of this fixture put a legacy multi-value role **beside** the named slots in one candidate and was
refused: `MixedGraphicPlanRefusalV1 { kind: AmbiguousGraphicFormat }`. That refusal is the contract, not a fixture
mistake — a slot-aware candidate that also authored an unqualified legacy value would double-count or reinterpret the two
formats — so the test now proves three things instead of one:

- **parity candidate** (legacy only, empty Platform baseline, no selections): the two authored `graphic.background`
  values are two independent obligations with `slot() = None`, `local_index` 0 and 1, the same declaring owner
  (the Bali `en-001` representation), namespace `entity`, `exposure = public`, references `bg/one.png` then
  `bg/two.png`, and no Platform obligations;
- **the mixed candidate** is refused with `MixedGraphicPlanRefusalKindV1::AmbiguousGraphicFormat`, asserted by kind;
- both plans are deterministic (identical `Debug` shape on a second collect) and neither grants publication authority.

So multi-value legacy selection and named-slot selection are proven, and the boundary between them is proven as a
refusal rather than papered over.

## 3. Verification actually run

```text
cargo fmt --all --check                                                        FMT_OK
cargo clippy --workspace --all-targets -- -D warnings                           exit 0
cargo clippy -p solo-application --all-targets --target x86_64-pc-windows-msvc -D warnings  exit 0
cargo test -p solo-application --test graphic_asset_inventory                   8 passed; 0 failed
run 48309988992 @ 374faa1                     ubuntu-24.04=success windows-2025=success avif-oracle=success
```

This increment needs no worker, no catalogue and no root, so it is executed **locally** as well as on both hosts — the
first media-evidence increment that is not hosted-only.

## 4. Still not delivered — with the concrete reason

1. **Independent source/output facts and role/slot/namespace/reference/exposure/origin/operation/order at the inspection
   and delivery layers.** The plan/obligation layer is now proven typed; the next layer needs a real inspection
   (`InspectedGraphicAssetSetV1`) and a prepared package, which require the confined worker and the Platform catalogue —
   hosted-only, and the remaining piece of the private-media evidence matrix.
2. **Normalized media authority reuse positives** (HTTP scheme, normalized host) and the **representation-redirect
   owner/visibility negatives** — the negatives remain unreachable through authored manifests (assembly already refuses
   an alias on a non-public representation, `r113_01`, and entry paths on a Page with no public representation,
   `r47_02`); the positives need a fixture whose Site is bound at the configured HTTP scheme.
3. **Originating no-canonical-claim** — the guard exists but no authored state produces a sealed representation without
   a canonical claim; `r115_03` stays selected-body refusal.
4. **Genuine same-host disjoint non-root bindings** and **alias/entry exclusion in inventory/discovery** beyond the base
   relay.
5. Long-standing residuals: direct Markdown media, JSON modules, background presentation, private non-root coordinate
   collision, reserved grammar proof, acquisition/native residuals.

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `374faa1`, unmerged, two-host green. This report is the only change on `main`.
