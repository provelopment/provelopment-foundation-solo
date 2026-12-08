# Execution report

**Work item:** R117 — the visibility propagation defect, delivery/discovery separation, and the superseded stage expectations that encoded the conflation.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=f387a9e — run 48065573489: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=887b375 (R116 head; tree = accepted R114 5fe71cf), canonical main docs synced at 0eb44a5
branch=solo-wo-118-avif-v4-r01 (unmerged, docs sync 0d7650f); no merge, deployment or publication
```

## 1. Accepted R116 allocation identity preserved

The retained-allocation correction (`from_candidate` stores the sealed candidate's own projected buffer via `shared_allocation`, refusing `allocation:<key>` and `allocation-bytes:<key>`, proven by `std::ptr::eq` in `r114_01` with each Page's exact emitted path) is unchanged and still in history at `a2da810`, two-host green in run `48049183806`. Nothing in R117 touches it.

## 2. The actual visibility propagation defect

R115's single diagnosis covered two independent defects; R117 separates them by execution.

**Selection conflation.** `select_package_records` gated the whole media package on `admits_public_entries()` (Public only): an unlisted representation selected no media while its effective graphics stayed non-empty, and the projection correctly refused it as `media-incomplete:cardinality`. It now uses `admits_delivery()` (Public ∪ Unlisted, `internal` still excluded); `public_intent()` no longer maps entries or byte totals for a case discovery does not admit; `OwnerProjectionV1::is_required` covers the complete sealed canonical inventory; the withdrawn seal and page-delivery gate removals and `public_discovery()` are restored.

**Visibility propagation.** Removing the gate was not sufficient, and the next hosted run said exactly why:

```text
incomplete: visibility:required:…;page=guide;locale=en-001|https://example.org/en-001/guide:unlisted:public
```

The renderer stamped `RepresentationVisibilityV1::Public` on **every** Page at both construction sites and relied on the delivery gate to refuse unlisted representations before the stamp could matter. The ledger decided `unlisted`; the Page claimed `public`; the artefact refused the disagreement instead of reconciling it. Both sites now carry the visibility that is actually decided — the validated ledger claim for the representation's own canonical route (`canonical_visibility_v1`), and the preparation's own target — and the retired stage doc ("unlisted representations stay refused at this bounded stage") is corrected.

## 3. Superseded expectations corrected, not relabelled

- `r47_02`: an unlisted Page selects **1** record (its eligible inherited favicon) and still selects no public entry — not 0.
- `n130_02`: unlisted stages its eligible payload and byte length; **internal** is the case that yields nothing.
- `n131_05`: the unlisted preflight stages its eligible delivery payload; discovery, publication authority and routing stay false.
- The preflight `is_empty` doc no longer claims unlisted is always empty.

`r47_02` now executes the graphics-bearing lifecycle for real: both owners approved with the inherited favicon, exact authored body and selected locator per Page, exact persisted visibility, store, reload after every authored source was deleted, both directly lookupable, `public_discovery()` exactly Home, one retained allocation serving both. `r115_03` asserts the renderer's own refusal exactly — `render:<qualified owner>:missing-title-heading at 0:0` — beside a **supported unlisted control that delivers**, so a cardinality or visibility refusal can no longer pass as it.

## 4. The N131 gate encoded the retired invariant

Both hosts' gates forbade any positive `unlisted_entries` count. `n131_05` now prints the fact it measures (`unlisted_delivery_payloads`), and both gates assert that count is positive **exactly once** — strictly stronger: unlisted delivery is required, discovery stays forbidden, and all four mutation probes are unchanged. The new rationale line also had to use each host's own comment form; that parse failure was found by execution, not assumption.


## 5. Executed evidence

`48049183806` @ `a2da810` green (R116 allocation identity) · `48058086132` @ `94a31c3` red, exposing `unlisted:public` (the propagation defect) · `48060464796` @ `45b8596` red in `r115_03` only, with `r47_02`, `n130_02`, `n131_05` green · `48061549918` @ `05bc787` red, N131 gate rejected the now-positive `unlisted_entries` · `48063711580` @ `e9daa9a` red on Windows only, PowerShell comment form · **`48065573489` @ `f387a9e` green on both hosts plus the AVIF oracle**.

Local gates on the pushed tree: `cargo fmt --all --check`, workspace `clippy --all-targets -D warnings`, Windows-target clippy for `solo-adapters --all-targets` and `solo-cli --tests`. Whole-path suites cannot execute locally (`catalogue-unavailable: Unsupported` reading the Platform catalogue on this filesystem), so they ran on the verified hosted filesystems: a filesystem limitation, not a skip.

## 6. Explicit remaining limitations

1. Independently authored media provenance is unmet: per-record role, slot, namespace, reference, declaring and effective owner, local ordering, origin/operation and source-versus-output digest and length are not yet asserted.
2. Exact SVG geometry is not asserted; the emitted-path assertion is stronger than a filename but is not yet a per-Page exact HTML attribute reference set, and the selected locator is asserted for the two-Page fixture rather than for repeated-ID owners.
3. Owner-to-Site emitted addressing for media is asserted at Page level, not as a full owner-to-Site mapping.
4. Unlisted alias/entry separation beyond `public_discovery()`, direct Markdown media, JSON modules, background presentation and transport remain open.
5. Private non-root coordinate collision, the reserved grammar proof and remaining acquisition/native residuals are untouched.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted.
