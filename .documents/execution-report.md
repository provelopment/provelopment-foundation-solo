# Execution report

**Work item:** R118 — owner-to-Site emitted addressing, exact Page references and post-reload payload identity inside the verified unlisted lifecycle.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=4c8936e — run 48070873031: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=f387a9e (accepted R117 tree); canonical docs synchronised from main 9639703
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, publication or release
```

## 1. What was accepted before, and preserved

R117's visibility propagation, delivery/discovery separation, restored gates, `public_discovery()` view and the N131 gate correction are untouched, as is R116's retained-allocation identity (`shared_allocation`, pointer-equality proof, exact emitted-path assertion) and every earlier milestone. Nothing in R118 changes production behaviour: the increment is proof, and it is proof of what the artefact already promises.

## 2. What this increment actually establishes

`r47_02` previously asserted the lifecycle but took the artefact's own reported path at face value. It now asserts the addressing contract itself, on the graphics-bearing public/unlisted fixture, after both Pages have been stored and reloaded with every authored source deleted:

- **One Site, one whole address.** `emitted_urls(key)` returns exactly one entry for the payload both owners share, because both resolve on the same Site; the two-Site case is proven separately by the existing artefact suite, so this is a scoped claim, not a weakened one.
- **The address is a URL, not a filename.** It starts with the Site's scheme and host and carries the content identity; it equals the record's own `emitted_path()`, so a bare filename, a relative path or another Site's address cannot satisfy it.
- **Resolution runs through the whole address.** `payload_at_url(url)` returns the payload for the exact URL — the lookup is by address, never by content key — and the bytes returned are the authored PNG.
- **Each Page carries its own exact reference.** The full address appears in **both** the public Home and the unlisted Guide as a complete quoted attribute value. A filename substring, which would match an address composed for another owner or Site, no longer passes.
- **Post-reload identity.** The reloaded artefact answers the same address with the same payload, and the reloaded record agrees with the pre-store record on content key, MIME type, output digest, output length and emitted path.

## 3. Executed evidence

- Local gates on the pushed tree: `cargo fmt --all --check`, workspace `cargo clippy --all-targets -D warnings`, Windows-target clippy for `solo-adapters --all-targets` and `solo-cli --tests`.
- Hosted: **run `48070873031` at `4c8936e` — `verify (ubuntu-24.04)`, `verify (windows-2025)` and `avif-reference-oracle` all success**, first attempt, with the whole locked workspace suite, the N131 five-case gate and its four mutation probes, the architecture and unsafe guards, and the native suites.
- Whole-path suites cannot execute on this local filesystem (`catalogue-unavailable: Unsupported` reading the Platform catalogue), so they were executed on the verified hosted filesystems. That is a filesystem limitation, not a skipped assertion.

## 4. Explicit remaining limitations

1. **Independently authored media provenance is still unmet.** Per-record role, slot, namespace, reference, declaring and effective owner, local ordering, origin/operation and source-versus-output digest and length are not carried on the artefact record and therefore cannot be asserted. This requires the package entry's provenance to be plumbed into the artefact, and the stored inventory format is a byte-exact contract, so it must be done as its own coherent increment with its own verification — not bolted onto this one.
2. **Exact SVG geometry is not asserted.** The fixture's authored graphic is a PNG; equality of emitted bytes with the platform source is asserted by digest, but a rendered SVG's geometry is not compared with its inspected dimensions.
3. **Two-Site emitted addressing is proven in the artefact suite, not in the unlisted lifecycle.** Adding a second Site to the unlisted fixture is the next step there.
4. **A wrong visibility is refused but not proven by a test.** The artefact's `visibility:<owner>:<declared>:<proved>` refusal remains in force and was the R117 diagnostic; no test yet constructs the disagreement, because there is no seam to inject a lie into a sealed candidate.
5. The selected locator is asserted for two distinct owners, not for repeated-ID owners; unlisted alias/entry separation beyond `public_discovery()`, direct Markdown media, JSON modules, background presentation and transport remain open.
6. Private non-root coordinate collision, the reserved grammar proof, the bounded native residuals and the remaining acquisition evidence are untouched.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted.
