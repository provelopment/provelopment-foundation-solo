# Execution report

**Work item:** R119 — two Sites deliver one shared payload under a repeated local id, end to end.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=08a0aed — run 48237726407: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=8667d65 (accepted sealed-response and serde repair); canonical docs synchronised from main 57928c6
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. What was actually missing, and what now exists

The plan's first obligation was multi-Site delivery with **repeated local IDs** — and that was the one thing the previous rounds could only reach at artefact level. `r119_04` now runs the production path with two disjoint Sites, the second under the non-root base `/s`, where the local page id `guide` is used on **both** Sites:

- **Two Sites, three Pages, four owners.** The second Site carries a public landing (`home-secondary`) and, alongside it, an unlisted `guide` — the same local id the first Site already uses. `required_owners()` is four distinct qualified owners, so the local id never became an identity: each Page is its own owner with its own address.
- **One payload, one address per Site.** The inherited favicon is one retained payload delivered at exactly `https://example.org/_solo/media/{key}` and `https://secondary.example.org/s/_solo/media/{key}` — asserted as an exact set against a composition written by hand from the key, and each address resolves back to the same authored PNG bytes.
- **Named attributes, not substrings.** Each unlisted Page carries its own Site's exact `<link rel="icon" type="image/png" href="…">` element, and neither Site's mark-up names the other Site's address in any form.
- **Discovery stays public-only across Sites.** `public_discovery()` is exactly the two public landings, in order; both unlisted `guide` Pages are delivered and neither is discoverable.
- **The response path, per Site.** Both unlisted Pages answer as Pages with their own bodies through `respond_v1`; the second Site answers its own media address with the same bytes. A base-qualified path asked without its base, a bare path asked under the base, and one Site's media address asked of the other Site are all the same `NotFound` — no cross-Site disclosure.
- **Persisted and reloaded.** After every authored source is deleted, the artefact stores and reloads under its own inventory digest and returns the same two addresses, the same bytes, the same Page bodies and the same discovery.

## 2. The red cycle, and the two real facts it produced

The first hosted run at `da1bb49` failed on my own expectation, not on the implementation: I composed the media address as `…/_solo/media/sha256/{key}` when **the content key already carries its digest segment** (`sha256/<digest>.png`), so the composed address doubled it. The artefact was right; the test was wrong, and it now composes `…/_solo/media/{key}` from the key it reads. That is the kind of mistake only execution finds, and it is why the fixture was worth running rather than reasoning about.

A second defect was caught before pushing: a Site whose landing Page exists only as unlisted content has no entry a redirect could honestly correct to, so the second Site was given a public landing and the repeated local id stayed unlisted. The repeated-id property is proved where it matters, without inventing an unlistable Site root.

## 3. Remaining, stated plainly

1. **Slot-aware provenance is unproven.** v2 manifests expose no slot syntax, so no slot-aware record exists to assert; the record-level provenance evidence still covers the legacy envelope value only.
2. **Exact SVG geometry is unmet.** No authored SVG is rendered through this fixture, so no `<img width height>` is compared with an inspected intrinsic size.
3. **A missing canonical claim is still not proven to refuse**, and public intent is not yet independently verified from the artefact's own records and bytes.
4. **Alias/entry separation beyond `public_discovery()`** is unchanged.
5. Residuals unchanged: direct Markdown media, JSON modules, background presentation, private non-root coordinate collision, the reserved grammar proof, and the remaining acquisition and native items.

No live listener, deployment, activation, publication or release exists, and none was attempted.
