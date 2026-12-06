# Execution report

**Work item:** R89 — parent ownership trust, independent candidate-media proof, and a real revision-mismatch negative.

```text
status=PARENT_OWNERSHIP_AND_CANDIDATE_PROOF_VERIFIED_UNICODE_ALIAS_DIVERSITY_OPEN
start_revision=71f922a
verified_head=dabd62f
verified_run=47593900592
linux_parent_trust=mode_and_effective_uid_ownership
rustix_feature=process_added_no_new_package
candidate_pins=manifest_candidate_catalogue_library_all_independent
asset_to_payload_identity=png_source_equals_output_svg_source_derives_output
cross_body_and_cross_site_exclusion=asserted
revision_mismatch_negative=r89_02_verified
unicode_route=none
public_alias_target=none
geometry=unavailable_at_candidate_seam
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47593900592`** at `dabd62f`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `71f922aecd5ac40e621b027f5c3749422f19ab38` (verified R88) |
| Parent ownership, mixed-source proof, revision negative (first attempt) | `179932a` (failed CI, see §4) |
| Final verified head | `dabd62f` (**verified**, `47593900592`) |
| `main` documentation synchronised at the start | `2d3e3e6` |

## 2. Linux parent trust now establishes ownership, not only permissions

`verify_private_parent` refused a parent only when a group or other write bit was set. A restrictive directory owned by a
**different principal** is not trust: that principal can widen its own mode whenever it likes. A parent is now trusted
only when **both** observations hold — no group/other write bit, **and** owned by this process's effective UID. The
decision is a pure predicate over the two facts actually observed (`parent_facts_are_private(mode, owner, euid)`), so the
ownership arm is exercised directly in a unit test with synthesised uid values — the only way an unprivileged test can
cover a directory owned by a second principal.

`rustix` gains **only the `process` feature** for `geteuid` (same version, same locked package, no Windows feature), used
instead of an `unsafe` libc block because this module denies `unsafe_code`.

Boundaries are stated and unchanged, not widened: a **same-identity** concurrent actor (another process as this uid, or a
privileged process acting as it) is outside the model; `mkdirat`-then-`openat2` is **not** claimed atomic; the post-open
name/identity agreement is what refuses a substitute, and it is unchanged.

## 3. Independent candidate-media and qualified representation evidence

`r88_01` is extended rather than repeated, and every new expectation is derived outside the artefact:

- **Content keys**: each key must contain the sha256 of its own bytes and end with the authored extension (`.png`/`.svg`).
- **Exact pins**: the manifest digest is the checked snapshot's own; the catalogue pin is the sha256 of the **installed**
  catalogue bytes (also checked against the approved constant); the library pin is the version the catalogue declares; the
  candidate's own pin names the same revision; the artefact carries the candidate identity.
- **Retained acquisition and revision binding**: the Platform root's disposable copy is read and must be byte-identical to
  the installed catalogue and carry the pinned digest — so the deletion at the end cannot be how the reload passes.
- **Ordered associations and source metadata**: every acquired asset names its declaring owner, each declaring Facet is a
  distinct qualified owner, both graphic namespaces are acquired, every asset carries its own digest, length and locator,
  and the authored PNG is identified by digest + length + `favicon.png` locator.
- **Source-to-output identity**: the PNG payload digest **is** its acquired source digest (byte-identical delivery); the
  Platform SVG is delivered as **normalised output**, so its delivered digest is asserted to *differ* from its source
  digest — the real pipeline behaviour, asserted rather than smoothed away.
- **No cross-body, no cross-Site association**: each Page carries only its own body and never the other's, each is
  qualified by its own origin (and base), neither names the other Site's origin, and every record is emitted under the
  Page's own origin and base.
- Preserved from the accepted case: both emitted URLs per payload, exact bytes/MIME/length/digest before and after reload,
  every URL resolving through `payload_at_url`, HTML references before and after, and the real catalogue deletion.

## 4. Local gates and disclosed mistakes

Local: `cargo test -p solo-adapters --lib` — **149 passed, 5 failed**, the five being the reflink
`source_read_native::snapshot_proofs` that require the verified fixture filesystem and run in hosted CI;
`cargo clippy -p solo-adapters --all-targets -- -D warnings` clean; `cargo fmt` clean; the governed package gate cannot run
on this host at all (`catalogue-unavailable`), so it is CI-only evidence.

Two mistakes in this round are disclosed rather than hidden:

1. A patch scoped by a bare `let assets = candidate.acquisition…` search rewrote the **r61_01** body instead of `r88_01`.
   It was caught by `cargo check`, the file was restored from the previous commit and the edit re-scoped to the `r88_01`
   function; `d2b02dd` records the repair.
2. The first two CI attempts failed on my **own** over-strict claims: the fixture declares both graphics in both Facets, so
   four assets are acquired (not two), and the SVG's delivered digest is not its source digest. The assertions were
   narrowed to the facts that actually hold (per-Facet declaring owners, two namespaces, PNG identity versus SVG
   derivation) — no product refusal was loosened.

## 5. Unmet acceptance criteria

1. **No Unicode route, sensitive-spelling or public-alias case was executed.** The R86 IPv6/IDNA origin case is preserved,
   but a Unicode *path*, a case-insensitive canonical spelling and an alias→canonical target are authored by no fixture,
   so they stay unproven by projection.
2. **Repeated-local-ID body isolation was not extended.** `r86_02` keeps its accepted assertions; the selected-locator and
   distinct-body-marker checks were added only to the mixed-source fixture, not to the repeated-ID fixture.
3. **Geometry is unavailable at the candidate seam.** `AcquiredAssetV1` exposes no width or height, so geometry is
   verified nowhere in this round; this is stated as a missing seam rather than silently skipped.
4. **Unsupported required unlisted/JSON exact refusal, private non-root coordinate collision, the reserved-grammar proof
   and alias/public-unlisted separation** remain open.
5. **Windows trusted-parent ACL enforcement is unchanged**: there is no explicit trusted-ACL check with a documented
   enforceable boundary; the accepted created-handle and post-open agreement mechanisms are untouched.
6. **Semantic inventory validation is unchanged**: matching-anchor malformed declarations before transfer, expected digest
   precedence over malformed records, listing limits derived from each host's legal maximum generated filename, symmetric
   pre-create and pre-transfer limits and the final bounded name re-list are all still open.
7. The N102 isolation canary did **not** recur in this round's runs; the R89 instrumentation (`refused=<step>`) stands and
   no retry was treated as a fix.
8. No merge, activation, publication, deployment or release exists, and none was attempted.


**`r89_02`** adds the revision-mismatch negative: a candidate is framed against one manifest and projected through a second
revision that differs only in a label (so every route is identical). The refusal must arrive **before any Page renders**
and must name the guard and both exact digests. Verified on both hosts.
