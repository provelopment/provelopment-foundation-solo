# Execution report

**Work item:** R119 — actual configured plain-HTTP delivery: a Site bound to `http://plain.example:8080` answers its own
Page, its own payload and its own vector document at the authority the resolver validated.

```text
status=CONFIGURED PLAIN-HTTP DELIVERY DELIVERED AND TWO-HOST GREEN
head=8c7e392  run 48544265790 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=86d37b5 (accepted shared validated request facts); docs from main 56357e1
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The fixture

Every accepted media assertion so far used an HTTPS Site, so plain HTTP had only ever been *refused* at the wrong
coordinate and never *served* at its own. `publication_artefact::artefact_tests::a_configured_plain_http_site_answers_its_own_page_and_media`
closes that: a Site whose canonical base is `http://plain.example:8080` — plain scheme **and** a non-default port, the
two facts HTTPS fixtures cannot vary — integrated through `SiteManifestSourceV2::adopt → integrate → RequestResolverV1::new`
and assembled into a real artefact with two independently retained outputs.

## 2. What it proves, all through the accepted validated-facts path

- **Page**: `respond_v1` over `(Http, plain.example, 8080)` serves the representation at `http://plain.example:8080/en-001/home`,
  its own emitted address, for the manifest's own owner.
- **Payload**: `respond_payload_v1` over the same coordinate answers `Media` at the exact emitted address
  (`scheme://host:port/path`, plain HTTP asserted, not inferred), with the retained bytes and the retained digest — the
  answer names the payload's own `output_sha256()`, read from the artefact, not computed in the test.
- **Mixed-case `Host` over plain HTTP**: `PLAIN.Example:8080` is the same authority; the canonicalisation happens once,
  inside the resolver, and the answer names the unchanged emitted address and the same bytes. Nothing in the boundary
  re-reads the host — that is the accepted correction, exercised here with a scheme it had not been exercised with.
- **Independent sealed vector output**: a second retained output, an SVG document the test authored
  (`xmlns`, `width="12"`, `height="8"`, `viewBox="0 0 12 8"`), is answered byte-for-byte, and the delivered bytes are then
  read back as a document: its namespace and all three geometry attributes are still there. The sealed answer **is** the
  retained output, checked independently of the store pipeline (the accepted store→reload evidence covers the png
  payload through the same corrected path).
- **Closed coordinate**: the same host at `https` on 8080, and on plain HTTP at port 80, are both
  `Refused { MisdirectedRequest }` — before any address lookup, because the authority is a coordinate.

## 3. Verification

```text
8c7e392 · crates/solo-adapters/src/publication_artefact.rs (test module only — no production change)
local: the new test runs and passes; `cargo test -p solo-adapters --lib` = 172 passed, 5 failed — the 5 are the
       documented reflink-only `source_read_native::snapshot_proofs`, green hosted
       fmt --all clean · clippy -p solo-adapters --all-targets -D warnings clean · --locked --offline
hosted: run 48544265790 — both jobs green, including this test and every accepted assertion
```

Not repeated as new increments: the shared validated authority/path implementation and its accepted HTTPS regression
evidence, retained-SVG attribute presence in the approved-package fixture, the coordinate refusals accepted at `e31d0a2`
(this run asserts the complementary *positive* delivery at a plain-HTTP coordinate, and closes the loop with a different
scheme, not a second copy of the refusal).

## 4. Remaining

1. **SVG retention across store→reload** — the vector above is sealed independently of the store; the accepted reload
   assertions cover the png payload. A vector payload carried through `assemble → store → load_expected` and answered
   afterwards is the one delivery fact still unproven.
2. **Site addressing/routing residue** — alias and locale-spelling corrections, locale status/cache/`Vary`/body bytes,
   exact Site-base location and status, unlisted alias refusal, same-host disjoint non-root bindings, alias/entry
   exclusion in inventory and discovery.
3. **`r42_01` exact geometry expectations** at the sealed boundary (the assertions delivered here use an authored vector
   in the artefact harness instead).

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `8c7e392`, unmerged, clean, two-host green. This report is the only change on `main`.
