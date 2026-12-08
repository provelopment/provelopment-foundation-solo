# Execution report

**Work item:** R119 increment 1 — the delivered payload's authored provenance and named HTML attribute read back from the record.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=ac587e2 — run 48077929085: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=4c8936e (accepted R118 tree); canonical docs synchronised from main 28fb3d6
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, publication or release
```

## 1. What the plan asked for, and what this increment answers

The plan puts the media evidence boundary first: prove **ordered role/slot/namespace/reference/owners/exposure/origin/operation and source/output facts** using the existing private approval, package and Page association authorities, and keep internal provenance out of the v4 artefact inventory. `DeliverySourceV1` and `DeliveryRecordV1` already retain those facts — they simply were not readable, so nothing could assert them.

- **Production (accessor-only, no behaviour change).** `DeliverySourceV1` now exposes `declaring_owner()` and `effective_owner()`. The values were already stored; the two are deliberately separate facts — the owner that authored an inherited value is not the owner the value is delivered for — and reading one as the other would hide exactly the inheritance the plan wants proved. No new authority, no recomputation, no change to any emitted byte.
- **Evidence.** `r47_02` now reads the provenance back from the record and asserts, per source: the role it answers, that a legacy envelope value names **no slot** (its identity is the role alone), its typed namespace, the authored reference, its position among its owner's authored values, its effective owner, and that a declaring owner is retained. Ordered provenance is asserted on the ordered `sources()` sequence, so an invented or reordered entry cannot pass.
- **Source versus output.** The retained output's byte length and SHA-256 are compared with the authored payload's own bytes and digest — independent of anything the pipeline reports about itself. R118's reloaded-bytes equality already proves the retained allocation is the authored one, so this pins the *output* facts to the *source* facts rather than to a self-consistent pair.
- **Named attribute.** The reference is now asserted as the whole element a browser reads, `<link rel="icon" type="image/png" href="…">`, in both the public and the unlisted Page — not as a substring of the address, which a filename or another Site's address would also satisfy.
- **One payload, two owners.** Both Pages' records carry the same content key while their sources report different effective owners — the shared output and the per-owner delivery fact at once.
- **No leakage.** The stored inventory is asserted to publish no authored asset directory; the private source path never reaches the artefact.

Nothing was added to the v4 artefact inventory, as the plan requires; the provenance stays on the private authority and is asserted there.

## 2. Executed evidence

- Local: `cargo fmt --all --check`, workspace `cargo clippy --all-targets -D warnings`, Windows-target clippy for `solo-adapters --all-targets` and `solo-cli --tests`.
- Hosted: **run `48077929085` at `ac587e2` — `verify (ubuntu-24.04)`, `verify (windows-2025)` and `avif-reference-oracle` all success**, with the full locked workspace suite, the N131 gate and its mutation probes, the architecture and unsafe guards and the native suites. Whole-path suites cannot execute on this local filesystem (`catalogue-unavailable: Unsupported`), so they ran on the verified hosted filesystems.

## 3. Remaining, stated plainly

1. **Multi-Site public/unlisted delivery with repeated local IDs is not yet demonstrated.** This round proves one Site with two owners; the two-Site address pair is proven only at artefact level. The fixture work is identified (`two_page_manifest` → a two-facet variant, both Sites carrying a Page with the same local id, base `/s` on the second) but was not attempted, because a wrong fixture would have cost a red hosted cycle and this increment was ready and honest.
2. **Exact SVG geometry is still unmet.** The favicon payload is a PNG, so geometry is asserted only as identity across the two owners and across reload; no authored SVG's width/height is compared with the `<img width height>` a Page emits.
3. **Slot-aware provenance is unproven.** Only the legacy envelope value (no slot) is asserted; the slot-aware branch has no record-level provenance assertion yet.
4. **Fail-closed on a missing canonical claim is not evidenced.** The `visibility:<owner>:<declared>:<proved>` refusal exists and is what R117 fixed, but no test yet constructs the missing or disagreeing claim.
5. **The transport-neutral production response path is untouched.** No blocker is claimed: this increment did not reach it, and reporting a narrower round instead of an architectural blocker would be dishonest, so the position is simply that the Page still terminates at the sealed artefact.
6. Long-standing residuals unchanged: selected locators for repeated-ID owners, unlisted alias/entry separation beyond `public_discovery()`, direct Markdown media, JSON modules, background presentation, private non-root coordinate collision, the reserved grammar proof, and the remaining acquisition and native residuals.
