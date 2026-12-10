# Execution report

**Work item:** R119 — the vector fixture's content key and MIME correspondence corrected, and genuine typed SVG delivery
proven through store, reload and response against independently computed expected facts.

```text
status=CORRECTED AND TWO-HOST GREEN
head=810cc82  run 48555433417 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=8c7e392 (accepted configured plain-HTTP delivery); docs from main 7db3f89
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The defect the MCA found, and the correction

The accepted fixture addressed its vector with `key_for`, whose key always ends `.png`, and built both the record and the
retained payload through helpers that hardcode `image/png`. The SVG bytes were therefore *addressed and labelled as a
PNG*: byte equality proved only that the same bytes came back, not that they came back **as the document they are**.

Test-only helpers now make key and MIME one fact:

- `key_for_extension(bytes, extension)` — the content key carries the extension the bytes deserve (`sha256/<digest>.svg`);
- `payload_typed(key, mime, bytes)` and `record_typed(key, emitted, mime, bytes)` — retained output and delivered record
  typed by their own key.

No production validation policy was introduced or relaxed: the helpers are fixture code, and the artefact's own
`image/png` helpers are untouched.

## 2. What the fixture now asserts

- the vector answers `Media` at its exact plain-HTTP emitted address, with `mime() == "image/svg+xml"` — the
  correspondence that was missing;
- `bytes()` equals the authored document and `sha256()` equals a digest computed **in the test** from those authored
  bytes, an independent expectation rather than the artefact's own word for itself;
- the delivered bytes are re-read as a document after reload: `xmlns`, `width="12"`, `height="8"`, `viewBox="0 0 12 8"`;
- **store → reload → response**: `artefact.store(root)`, `load_expected(root, artefact.inventory_sha256())`, then
  `respond_payload_v1` against the **reloaded** artefact yields the same address, the same `image/svg+xml` type, the same
  bytes and the same independently computed digest.

## 3. Execution evidence, stated exactly

```text
local, sandbox (repo target on a shared mount): test passes; the store refuses the parent chain (`adopt-parent:Unsafe`)
        and the test asserts that refusal is an `Io` refusal of the filesystem — not a silent skip. This matches the
        crate's existing in-crate precedent, which asserts the same `adopt-parent:` refusals (lines 4400 and 4459).
local, real filesystem (SOLO_TEST_STORE_BASE=$HOME/solo-store-base, ext4): the store is adopted, the reload branch runs,
        and the typed vector is answered from the reloaded artefact — the whole path above executes and passes.
hosted: run 48555433417 — both jobs green. The ubuntu job failed on exactly this reload branch twice while it was being
        made to work (`adopt-parent:Unsafe`, then `expected-inventory-digest`), which is how the correct root handling
        and the inventory-digest argument were found; at 810cc82 the suite passes.
local: fmt clean · clippy -p solo-adapters --all-targets -D warnings clean · --locked --offline
```

## 4. Not claimed

- The hosted runner's `target/` chain is not adopted by the store, so the reload assertions there take the asserted-refusal
  path. The store path is proven on a real local filesystem and by the accepted CLI `assemble → store → load_expected`
  evidence, which is where a store is genuinely hosted.
- No accepted evidence was re-asserted as a new increment: the configured plain-HTTP coordinate, its mixed-case host and
  its wrong-coordinate refusals are unchanged from `8c7e392`, and no new production behaviour was added.

## 5. Remaining

1. **Non-root Site addressing** — same-host disjoint non-root bindings, alias and locale-spelling corrections, locale
   status/cache/`Vary`/body bytes, exact Site-base location and status, unlisted alias refusal.
2. **Discovery** — alias and entry exclusion from inventory and discovery, unlisted reachability through its canonical
   address only.
3. **`r42_01` exact geometry expectations** at the sealed boundary (the delivered assertions use an authored vector in the
   artefact harness).

## 6. State

Branch `solo-wo-118-avif-v4-r01` at `810cc82`, unmerged, clean, two-host green. This report is the only change on `main`.
