# Execution report

**Work item:** R119 — the payload path is bound to the resolver's revision, and the stored artefact answers after **every** authored source is deleted.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=ff39d11 — run 48304875669: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=e893486 (accepted multi-locale seal, unified acquisition, locale fork, Site-base alias); docs from main aa428a8
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Production defect fixed: the payload path trusted a foreign resolver

`respond_v1` (Page) already bound the decision to the verified identity with `decision.source_digest() !=
identity.manifest_sha256()`. `respond_payload_v1` did **not**: it used the resolver only for the preflight, so a resolver
built over **another revision** could preflight an address this artefact never emitted, and the payload path would answer
from the artefact anyway. The arm now resolves once and refuses `SealMismatch` when that decision's source digest is not
the caller-verified manifest digest, before consulting any verdict of its own.

The order is unchanged and deliberate: artefact manifest **and** candidate digest → resolver revision → preflight
refusals (authority, method, raw path) → exact emitted-address lookup. No second routing policy is introduced; the
resolver remains the only decider of what an address means.

## 2. Executed reload evidence (`r119_08`, both hosts)

`crates/solo-cli/tests/governed_v2_package.rs::r119_08` is the actual reload the earlier fixtures assumed:

1. one manifest — a Home in `en-001` **and** `fr-001`, an unlisted Guide, and a Site-base alias on a configured `:8443`
   base; one unified candidate; `from_candidate`; `artefact.store(store_root)` with `inventory_sha256()` held outside
   the store;
2. **every** authored source is deleted — both Page bodies *and* `assets/favicon.png`, which is where the media bytes
   come from;
3. `PublicationArtefactV1::load_expected(store_root, inventory)` reloads from the store alone.

On that reloaded artefact, asserted:

- `/en-001/home` and `/fr-001/home` each serve their own canonical URL;
- the entry forks three ways — no preference → `en-001`, `fr-001` → French, `en-001` → English — each with the expected
  `Location`;
- the unlisted Guide is **delivered** (`visibility = unlisted`, `discoverable = false`) while `GET /en-001/guide/` is
  **never** corrected: no `Location` names an unlisted representation, and the Site-base relay is unaffected;
- `https://www.example.org:8443/` still corrects to the canonical base and the boundary relays exactly that location;
- the media address taken from the record's own `emitted_path()` answers `SealedResponseV1::Media` with the payload bytes
  the store retained, equal to `payload_at_url(...).bytes()`, after the favicon file is gone;
- a resolver built over another revision (a one-word label change moves the manifest digest) is refused `SealMismatch`
  on **both** the payload and the Page path;
- a raw traversal path (`/en-001/../en-001/home`) is refused with a status, never looked up.

## 3. Verification actually run

```text
cargo fmt --all --check                                                       FMT_OK
cargo clippy --workspace --all-targets -- -D warnings                           exit 0
cargo clippy -p solo-cli --tests --target x86_64-pc-windows-msvc -D warnings     exit 0
cargo clippy -p solo-adapters --all-targets --target x86_64-pc-windows-msvc -D warnings  exit 0
cargo test -p solo-adapters                                                    166 passed; 5 failed
run 48304875669 @ ff39d11                       ubuntu-24.04=success windows-2025=success avif-oracle=success
```

The five local failures are `source_read_native::snapshot_proofs` reflink proofs — filesystem-only, untouched by this
change, green on both hosts. Whole-path suites cannot run locally (`catalogue-unavailable: Unsupported`), so `r119_08`
executed hosted.

## 4. Still not delivered — with the concrete reason

1. **Typed slot-aware cascade/package/approval fixtures** — the outstanding item, and the blocker for the rest of the
   private-media evidence. The slot-bearing types exist (`GraphicEntrySlotV1`, `DeliverySourceV1::slot()`,
   `graphic_asset_inventory::slot()`), but they are produced **inside** preparation from an approved cascade, and no
   test-layer builder for that cascade exists: `crates/solo-application/tests/` contains no fixture that mentions a slot.
   The only slot assertions today come through the v2 package path, which the plan excludes as the typed form.
2. **Independent public-intent records/bytes**, **same-host disjoint non-root bindings beyond the base relay**, and
   **origin/operation/order/private exclusion** records — all read from that same delivery source set, so they wait on 1.
3. **Representation-redirect visibility/owner disagreement** — still unreachable through authored manifests (assembly
   refuses an alias on a non-public representation, `r113_01`, and entry paths on a Page with no public representation,
   `r47_02`).
4. **No-canonical-claim** — the guard exists but no authored state produces a sealed representation without a canonical
   claim; `r115_03` remains selected-body refusal, not visibility evidence.
5. Long-standing residuals: direct Markdown media, JSON modules, background presentation, private non-root coordinate
   collision, reserved grammar proof, acquisition/native residuals.

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `ff39d11`, unmerged, two-host green. This report is the only change on `main`.
