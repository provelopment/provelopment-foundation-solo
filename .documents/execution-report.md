# Execution report

**Work item:** R114 — whole-path representation evidence.

```text
status=TWO_HOST_GREEN
start_revision=12333fce8389dcafc6420e9cc703a0cf34a54573 (accepted, run 48031461116)
revision=5fe71cf (solo-wo-118-avif-v4-r01)
hosted_green=48036259139 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
merge=false
```

## 1. Whole-path representation evidence (delivered)

`r114_01` carries the accepted repeated-ID disjoint-base fixture all the way to a stored and reloaded artefact. Every expected fact is derived from what the test authors — the manifest and the two markdown locators — and never from the artefact under test:

- **Qualified owners, independently expected.** The coordinate is computed in the test (`site=corporate`, `site=services`, `page=home`, `locale=en-001`, `facet=main`, `entity=acme`) and asserted per Page; `required_owners()` must be exactly those two. The authored locator that feeds each Page (`pages/home.en-001.md`, `pages/services-home.en-001.md`) is named in the failure message, so a mismatch identifies which authored source was selected for the wrong Page.
- **Allocation identity.** One shared payload: its digest and length are recomputed from its own bytes, its MIME is the authored one, every emitted address resolves back to that same content key, and each Page's record references that key and its HTML names its own emitted payload file.
- **Competing rendered-body isolation, before persistence and after reload.** Each Page renders the body authored at its own locator and never the other Page's. After the artefact is stored, both authored locators and the graphic source are deleted, the reload is made from the artefact's own recorded digest, and each reloaded Page must still carry its own body, still exclude the competing one, and reload **exactly** the bytes that were projected.

This is deliberately separate evidence from the accepted raw-Markdown exclusion (`r110_01`), which proves only that the markdown source is not embedded; it is not used as a substitute for competing rendered-body isolation, and both now stand as distinct proofs.

## 2. Public/unlisted delivery, discovery and required-unlisted refusal — NOT delivered

No new evidence was added for public versus unlisted **artefact** delivery, public-only discovery enumeration, or the exact unsupported required-unlisted whole-candidate refusal. The accepted selection and delivery separation (`r47_02`, `unlisted-aliases` at integration, `no-effective-source` at delivery) stands unchanged.

I did not attempt an assertion whose expected value I could not establish independently this round: what the artefact's discovery enumeration contains for an unlisted representation is exactly the fact under test, and guessing it would have produced a test that asserts the implementation back to itself. This is the remaining gap to close, and it needs the artefact's discovery surface to be read first.

## 3. Media provenance — partially advanced, not completed

Advanced: candidate-to-artefact **allocation identity** (one allocation, digest and length recomputed from its own bytes, every emitted address resolving to the same key) and **each Page's own HTML references** (each Page names its own emitted payload file).

Not advanced: authored **role, slot, namespace, reference, declaring/effective owner, local ordering, source/output facts, exact SVG geometry, owner-to-Site emitted addressing**. Those remain as the accepted `r90_01` and `r88_01` establish them. No production defect was revealed by the proofs executed this round, so none was corrected.

## 4. Local diagnosis, recorded rather than deferred

The whole-path suites were re-diagnosed locally instead of being assumed unrunnable: `r86_02` refuses at candidate unification with `assets-refused: PlatformRead("catalogue-unavailable: Unsupported")` on this host. The fixture-filesystem limitation is therefore unchanged and precisely located, and the whole-path evidence in section 1 is validated by the two-host run rather than locally: **run `48036259139` passed `r114_01` on both Ubuntu and Windows.**

Local gates: `fmt` clean; workspace `clippy -D warnings` 0; **Windows-target** `clippy -D warnings` 0 for `solo-adapters` all targets and for `solo-cli` tests; `unsafe_boundary` passing.

## 5. Preserved

R113's mandatory exact alias `Location`, locale negatives and direct route resolution are untouched, with no additional resolver round. R112's native security mechanisms are untouched: bounded SID copying, created-file descriptor judgement before a writable handle escapes, checked same-handle cleanup, scoped anchor `READ_CONTROL`, unchanged staging. Inventory, acquisition and delivery authorities are unchanged, and no narrow native or acquisition work was undertaken.

## 6. Explicit remaining limitations

1. Public/unlisted artefact delivery, public-only discovery enumeration and the exact unsupported required-unlisted whole-candidate refusal (section 2).
2. Media provenance fields listed in section 3.
3. Whole-path suites still cannot run on this host (`catalogue-unavailable: Unsupported` at unification); they are validated by the hosted two-host run only.
4. Local-only limits unchanged: the five `snapshot_proofs` reflink cases and the hosted-only `cargo deny` gate.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted. `5fe71cf` is verified, not accepted.
