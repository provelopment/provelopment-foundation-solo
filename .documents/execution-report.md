# Execution report

**Work item:** R119 — the approved Platform vector, delivered typed and geometry-exact after a mandatory successful
store and reload, at each of its bound Site addresses; the filesystem refusal is no longer accepted as evidence.

```text
status=DELIVERED AND TWO-HOST GREEN
head=d505cd4  run 48690177290 — ubuntu-24.04=success windows-2025=success avif-oracle=success (after rerunning an
              unrelated Windows-only flake, `n121_01`, which asserts four distinct child PIDs and saw a reused one)
start=810cc82 (accepted corrected SVG key/MIME); docs from main c7826e7
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The escape hatch is gone

The controlled in-crate fixture no longer contains any store attempt, any `SOLO_TEST_STORE_BASE` knob, or the generic
`Io` refusal assertion. A filesystem refusal no longer discharges anything: the only store/reload evidence in this work is
the real integration fixture, where a successful reload is **mandatory**.

## 2. `r74_01` extended — the genuine approved vector, after deletion and reload

The existing fixture (authored Entity PNG + approved Platform SVG, both sources deleted, `private_store_root`) now also
establishes:

- **Independent expectations from the approved file.** The Platform source is read from disk *before* deletion, and the
  geometry it declares (`width`, `height`, `viewBox`) is extracted from that document. Nothing about geometry is taken
  from the artefact's report.
- **Finding, and why the expectation is shaped this way.** The retained vector is not the authored byte spelling: it is
  the canonical document the SVG inspection produces (attributes sorted, `stroke="currentColor"` resolved, whitespace
  normalised). Byte equality with the authored file would therefore be a false expectation — an earlier attempt asserted
  it and failed on both hosts. What must correspond is the *geometry*, and it does: every declared value survives
  canonicalisation unchanged. The attribute match is anchored (` width="`), because `stroke-width="2"` also contains
  `width="` and is not geometry — a second failure this fixture found and fixed.
- **Key and type.** The payload is addressed by a `.svg` key and carries `image/svg+xml`.
- **Two bound Site addresses, written out in the test.** One retained vector, emitted at
  `https://example.org/_solo/media/<key>.svg` and `https://secondary.example.org/s/_solo/media/<key>.svg` — an origin-root
  Site and a `/s` base Site on a different host, asserted as an exact set rather than "at least one address".
- **Mandatory reload, then typed delivery at each address.** After `store` → `load_expected` (both `.expect`), each
  address is answered through `respond_payload_v1`: `Media` at that exact address, `image/svg+xml`, the pre-reload
  retained bytes, the digest of those bytes, and the same declared geometry and namespace.
- **HTML correspondence.** A reloaded Page names one of those two exact emitted addresses.

## 3. Verification

```text
d505cd4 · crates/solo-cli/tests/governed_v2_package.rs (test only) · crates/solo-adapters/src/publication_artefact.rs
  (the in-crate store block and its escape hatch removed; the accepted typed-delivery assertions remain)
local: fmt clean · clippy -p solo-cli -p solo-adapters --all-targets -D warnings clean · --locked --offline
hosted: run 48690177290 — ubuntu-24.04 success, windows-2025 success (after the unrelated `n121_01` PID-reuse flake was
  rerun), avif-reference-oracle success. `r74_01` reported `... ok` on the Windows job in the same run.
run history, stated plainly: `ada2db8` did not compile (a `&&str` in the new loop) and was fixed in `d505cd4`; the first
  Windows attempt at `d505cd4` failed only on the unrelated `n121_01` PID assertion.
```

No accepted evidence was re-asserted as a new increment: the configured plain-HTTP coordinate, its mixed-case host and
its wrong-coordinate refusals are untouched, and the controlled typed-SVG response assertions remain as accepted.

## 4. Remaining

1. **Same-host non-root Site addressing** — two Sites on one host with disjoint non-root bases, base-relative
   corrections, and the exact status/cache/`Vary` of a base answer.
2. **Routing residue** — alias and locale-spelling corrections, unlisted alias refusal, traversal output.
3. **Discovery** — alias and entry exclusion from inventory and discovery.

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `d505cd4`, unmerged, clean, two-host green. This report is the only change on `main`.
