# Execution report

**Work item:** R70 — candidate-derived artefact construction, using the authorized internal interfaces.

```text
status=CONSTRUCTOR_IMPLEMENTED_CI_VERIFIED_NO_END_TO_END_RELOAD_TEST
start_revision=4e7821b
verified_head=cefb1f3
verified_run=47345860892
candidate_derived_constructor=implemented
required_inventory=sealed_owner_set
addressing=ledger_claim_origin_and_canonical_path
renderer=production_project_candidate_page_v1
multi_site_record_binding=per_page_origin
end_to_end_reload_test=not_executed
artefact_unit_cases=7_passed
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47345860892`** at `cefb1f3`, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `4e7821b` |
| Documentation synchronized from `main` (R69 report) | `e14026e` |
| Candidate-derived constructor, **verified head** | **`cefb1f3`** |
| `main` before this report | `96a1c28` |

## 2. The constructor now exists and is derived from the accepted candidate

R69 withdrew this because I could not see the accessors. They exist, and the construction is now implemented in
`crates/solo-adapters/src/publication_artefact.rs`:

1. `candidate.seal().representations()` enumerates the required outputs, and **`RepresentationSealV1::owner()`** gives
   each one's qualified owner; `QualifiedOwnerV1::canonical_text()` is the authoritative identity recorded.
2. The **route ledger's own claim** for that owner supplies the addressing: `claim.origin()` and
   `claim.canonical_path()`, so a caller supplies no host, path, count or HTML.
3. The claim's address is resolved by the production `RequestResolverV1`; a non-`200` answer refuses the whole artefact.
4. The Page is rendered by the production `project_candidate_page_v1`; a render refusal refuses the **whole** artefact
   and names the owner and the renderer's own detail, so an unsupported required output can never be silently omitted.
5. Records come from `page.delivery_records()`, payloads from `page.media()` with **one shared payload per content
   identity** (a second Page reusing a key must agree exactly on digest and length or the artefact is refused), and the
   Page document is the exact rendered HTML.
6. Candidate identity is `seal.digest()`, the revision is `seal.manifest_sha256()`, and the required inventory is the
   sealed owner set — the `assemble` checks that made a caller count or caller strings impossible are unchanged.

**Multi-Site addressing is per Page, not per artefact.** Each record must now sit under **its own Page's origin** rather
than one artefact-wide base, so an entity publishing several Sites under different origins is validated per Site.

Executed evidence: the workspace builds, `cargo clippy --workspace --all-targets --all-features -- -D warnings` is
clean, and **7 artefact unit cases pass** in both CI jobs.

## 3. Unmet acceptance criteria

1. **No end-to-end reload test was executed.** The native integration test the plan asks for — real mixed multi-Page
   candidate, `from_candidate`, store, drop the candidate, delete the disposable authored body/Entity/Platform sources,
   reload through the confined reader and compare exact Page and media bytes, digests, MIME, lengths and qualified
   paths — **was not written**. The constructor is therefore implemented and compiled, and its inputs are checked, but
   **no test has yet run it against a real candidate**. That is the honest state: construction code exists, executed
   acceptance evidence does not. I ran out of budget before the fixture work; I did not claim the test.
2. **Nonpreferred-required-Page-invalid-body refusal is untested** for the same reason, though the code path exists
   (any render refusal refuses the whole artefact).
3. **No trusted expected inventory digest** held outside the store is compared on load; integrity is checked but not
   established against an independent expectation.
4. **Payload reads remain direct `std::fs` with a `symlink_metadata` regular-file and size guard**, not the workspace's
   held-root confined primitives with bounded transfer; the plan's confinement requirement is still open, and a
   pre-check is not confinement.
5. **Namespace work outstanding**: no private non-root collision test at the construction boundary, no reserved-grammar
   impossibility proof, no alias versus public/unlisted separation, and the N135-derived repeated Site/Page identifier
   fixture with distinct locators was not attempted.

## 4. Residuals (unchanged, preserved)

`LegacyEnvelopeValue`/`LegacyAdd` separation, complete output provenance, independent candidate digest proof (preferred
owner, R46 hidden-only change, nondefault output, twin roots), retained Platform catalogue/source/root and
opened-to-close revision/root/pin binding, Entity namespace, body mutation and presence, catalogue same-byte
replacement, foreign/absent root, `r58_01`/`r58_02` strengthening; typed public locations, separate pure CommonMark and
admitted-GFM C1 oracles with actual output, direct Markdown media, unlisted direct delivery, JSON modules, background
presentation, transport. Observation stays bounded and non-atomic over a quiescent source. No listener, activation,
publication, deployment or merge exists.
