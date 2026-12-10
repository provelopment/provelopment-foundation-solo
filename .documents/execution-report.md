# Execution report

**Work item:** R119 — governed private media provenance completed at the **Page association** boundary: the join
between a genuine approved package, its ordered delivery associations and the projected Page.

```text
status=DELIVERED AND TWO-HOST GREEN
head=31bd956  run 48528889062 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=3d339e2 (accepted layered legacy provenance); docs from main b38ac49
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The join, asserted against the real pipeline

The previous window proved acquisition-obligation provenance. This one extends the existing genuine-package fixtures —
`r50_01` (four ordered entries, three payloads, one shared-bytes pair) and `r51_01` (repeated payload, two paths) — so the
facts are read from `package.delivery().payloads()`, `index.associations()`, `page.media()` and
`page.delivery_records()`, never restated:

**Declaring vs effective owner.** Every one of the four entries is effective for the Page's own owner
(`association.effective_owner() == owner.canonical_text()`), while all four share exactly **one** declaring owner
(`BTreeSet` of `declaring_owner()` has length 1) and that author is **not** the Page
(`declaring_owner() != Some(effective_owner())`). Two different layers, both named, neither inferred from the reference.

**Per-entry authored ordinals.** Every entry names an ordinal (`origin_local_index()` is `Some(_)` for all four), and the
three `GraphicBackground` entries keep **strictly increasing** authored ordinals — the ordered layers stay in the order
they were authored, through selection, packaging, the index and the association.

**Slot, namespace and approved output.** Each association has `slot() == None` (a legacy ordered value never gains a slot
identity), `namespace() == Entity`, its `output_sha256()` equal to its own index record's digest, and its `content_key()`
present among the package's retained payloads — the delivered identity is an approved output of *this* package.

**The Page's two views.** `page.media()` holds exactly four items in the package's entry order
(`favicon.png`, `layer-a.png`, `layer-b.png`, `layer-a-copy.png`) — provenance per authored value — while
`page.delivery_records()` holds exactly the index's three unique suffixes in the index's own order — identity per
distinct payload. Provenance and identity are carried separately and correspond exactly.

**The repeated-payload case (`r51_01`).** The copy shares a suffix and a content key with the original, yet keeps
`entry_position` 0 vs 2, its own authored ordinal, the same declaring owner, and an effective owner that differs from
that author: sharing a path never collapses provenance.

## 2. Verification

```text
31bd956 · crates/solo-cli/tests/governed_v2_package.rs — r50_01 and r51_01 extended
compile + fmt --all --check: clean locally (the native fixtures require SOLO_TEST_SOURCE_FS_ROOT, a filesystem CI
  provisions; locally the guard refuses loudly rather than running on an unverified filesystem — the documented route)
hosted: cargo test -p solo-cli --test governed_v2_package r50_01 / r51_01 executed in both jobs
run 48528889062: verify (ubuntu-24.04) success · verify (windows-2025) success · avif-reference-oracle success
clippy -p solo-cli --all-targets -D warnings: clean
```

Both new assertion blocks executed on both hosts — that is the evidence, not a local compile alone.

Accepted evidence untouched: layered legacy acquisition provenance (distinct declaring owners, per-owner ordinals
`[0, 0]`, authored exposure); Serve/Redirect owner, missing-target and visibility disagreements with their controls; the
extracted `require_rendered_visibility_v1` validation; ledger-derived visibility selection; derived-media-address refusal;
canonicalised media host; exact 404 slash contract; public-intent correspondence.

## 3. Remaining

1. **Independent sealed delivery evidence** — retained bytes at the package/sealed boundary: SVG geometry and named
   attributes, direct Markdown media, JSON modules, background presentation, private non-root coordinate collision,
   reserved grammar proof. The fixtures above already reach the package and Page; what remains is to assert the sealed
   bytes rather than the descriptors.
2. **Shared validated authority *and path* reuse at the response boundary** — an actual `respond_payload_v1` media answer
   over an http-bound Site with a mixed-case `Host`: the path derivation and host canonicalisation are proven, the
   configured-HTTP answer is not.
3. **Routing residue** — alias and locale-spelling corrections, locale status/cache/Vary/body bytes, exact Site-base
   location/status, unlisted alias refusal, traversal output, same-host disjoint non-root bindings, alias/entry
   exclusion in inventory and discovery.

## 4. State

Branch `solo-wo-118-avif-v4-r01` at `31bd956`, unmerged, clean, two-host green. This report is the only change on `main`.
