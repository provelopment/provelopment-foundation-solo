# Execution report

**Work item:** correct the delivery provenance binding and land the minimal Page presentation slice.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R33-REVISION-BOUND-PAGE-DELIVERY-MINIMAL-PROJECTION-AND-SAFE-MARKDOWN-V1
supersedes=R32-LOCALE-SEGMENT-AMBIGUOUS-ENCODING-AND-SEALED-PAGE-PREPARATION-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `4fbec81567df441f401bd7094aef633061376dd8` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `dc4c1c89036464ca95e7cd00455095056dd3ee2e` |
| Documentation synchronized from `main` | `20b1c82` |
| **Implementation** | **`652c20738f46d3e2709eefea25bd5f1a419d9ba6`** |
| **Verified head** (edge-gate value moved) | **`8e1d6b9ce5411cd24d3172db09ef0246decd6840`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The provenance defect is closed

The R32 boundary took four independent caller-supplied values — a revision string, a resolution, a candidate set
and observations — so they could name different things. Two of the R32 cases proved exactly that: `n144_04`
accepted an all-zero revision with an unrelated resolution, and `n144_02` accepted a Markdown member the manifest
never declared. Both are gone.

| Input | Before | Now |
|---|---|---|
| revision | caller string, unvalidated | the snapshot's own checked SHA-256 **and** byte length; there is no revision parameter |
| target | caller resolution, unbound | the resolution must name the snapshot's revision (`RequestResolutionV1` now carries its source digest) |
| declarations | caller `SourceCandidateSetV1` | read from the snapshot's tree for the resolved owner: Facet, Site, Page and locale all exact |
| bytes | caller observations | the accepted read evidence (`SourceReadOutcomeV1`), whose member and locator must equal the declaration and whose fingerprint must still describe its own bytes |

Refusals, each proven: `foreign-revision` (a resolution from another revision), `undeclared-source` (another Page's
locator, or a member the manifest never declared), `inconsistent-read-evidence` (bytes changed after the read),
`missing-source` (read evidence that established nothing), `not-served` (a 302 or a 404), `unlisted`,
`body-not-deliverable`, `source-not-selected`, `foreign-owner`.

**Provisional, not sealed.** `PAGE_DELIVERY_SEALS_WHOLE_CANDIDATE_V1` is `false` and
`is_sealed_whole_candidate()` returns `false`. The record binds one representation to one revision; sealing the
whole candidate still needs the R03.C transaction over every Page's sources, so the profile name says
`revision-bound-page-delivery-preparation-v1` rather than claiming a seal. No fabricated revision remains possible:
the digest frames the snapshot's own manifest SHA-256 and byte length.

Same bytes at another declared locator are a **different** delivery (`n145_03`): the two fixture bodies are
byte-identical, the body digests match, and the delivery digests do not, because owner, declared route and locator
are part of a delivery.

## 3. Unlisted stays a stage limitation, not a finished policy

The preparation refuses an unlisted representation **at this stage**, and the code and report say so explicitly:
`PageDeliveryRefusalKindV1::Unlisted` documents that an unlisted direct route must still be served later, without
projection, navigation, alternates, sitemap entries or discovery, and with `noindex`/`nofollow`. The R31/R32
guarantees that unlisted content never advertises itself are unchanged and re-verified: no canonical redirect, no
alias `Location`, and the exact-case unlisted Page token still resolves only by its own spelling.

## 4. Minimal qualified Page projection

`project_page_v1` composes a Page from facts that are **validated and effective** at this boundary, and nothing else:

| Fact | Source |
|---|---|
| owner, Site label, Page label | the snapshot's own declaration tree for the resolved owner |
| locale and `lang` | the representation's authored locale |
| canonical URL, visibility, cache intent | the resolver's own answer, carried unchanged |
| body bytes, locator, member, media type | the revision-bound preparation |
| title | the Markdown body's own H1 visible text |
| declared property count | the declaration tree, **count only** |

**Properties are inert and this is stated, not papered over.** Schema 2.0.0 keeps authored `properties` as
`InertPropertiesV1`; the accepted property validator consumes the v1 candidate grammar, so no property value,
description, image, colour or social card is projected here and `PAGE_PROJECTION_PROJECTS_PROPERTIES_V1` is
`false`. Inventing any of them would be the guessing the work order forbids.

The emitted document carries exactly: doctype, `lang`, character set, viewport, the content `<title>`, a canonical
link **because the page is public**, and the content. The rendered digest is framed over revision, canonical URL,
language, title and the exact HTML, so two renders of one revision and one body are the same digest and a changed
body or revision is not.

## 5. The safe Markdown slice

The parser is the charter's own pin, `comrak =0.56.0` (§6A.2), `default-features = false`, with exactly the admitted
GFM extensions enabled at run time (tables, task lists, strikethrough, autolinks). Refusal happens **on the syntax
tree, before any renderer**, at the node's source line and column.

| Rule | Evidence |
|---|---|
| raw HTML block or inline node | refused `raw-html` (`<div>`, `<b>`, `<script>`) |
| one non-empty leading H1, no second H1, no level jump | refused `missing-title-heading`, `duplicate-title-heading`, `heading-level-skip` |
| links: `https`, `http`, `mailto` only | `javascript:`, `data:`, `file:` refused `unsafe-scheme`; `//host` refused `protocol-relative`; `user:pw@host` refused `userinfo`; malformed escapes refused |
| `mailto:` one recipient, optional `subject` | two recipients refused `unsafe-mailto`; a governed one renders |
| internal targets | outside the base prefix refused `out-of-base-link`; not on the ledger refused `unknown-internal-target` |
| fragments | a fragment that names no generated anchor refused `unknown-fragment` |
| images | `https://…` refused `remote-image`; `../x` refused `unsafe-image`; `images/x.webp` resolves to `content/assets/images/x.webp` |
| anchors | `Details & more` → `details-more`, `Über Straße` → `über-straße`, `!!!` → `section`, repeats → `-2`, `-3` |
| inert code and read-only tasks | authored `<script>` appears only as `&lt;script&gt;`; checkboxes carry `disabled` and no `name`/`<form>` |
| encoding | a byte-order mark and non-UTF-8 refused `invalid-encoding` |

`n146_01` is the source-to-rendered case: manifest bytes → snapshot → resolver → read evidence → projected Page, and
it asserts the real HTML — document shape, `lang="en-001"`, escaped title, three generated anchors, a table, an
emphasis node, a validated external link, a validated internal link, a fragment link, the asset image path, the
escaped script, both digests, redacted `Debug`, determinism, and a changed body changing only the rendered digest.


## 6. Twelve mutations, each load-bearing

| Defect re-introduced | Result |
|---|---|
| a resolution from another revision is accepted | `n145_02 … FAILED` |
| another Page's locator is accepted | `n145_02 … FAILED` |
| bytes changed after the read are accepted | `n145_02 … FAILED` |
| an unlisted representation is prepared | `n145_02 … FAILED` |
| raw HTML reaches the renderer | `n146_02 … FAILED` |
| a `javascript:`/`data:` destination is accepted | `n146_02 … FAILED` |
| credentials in a link are accepted | `n146_02 … FAILED` |
| any image destination is accepted | `n146_02 … FAILED` |
| a body with no H1 reaches the renderer | `n146_02 … FAILED` |
| the rendered digest stops covering the HTML | `n146_01 … FAILED` |
| the title is interpolated unescaped | `n146_01 … FAILED` |
| the anchor algorithm stops collapsing a run | `n146_03 … FAILED` |

## 7. Security and architecture controls changed, and why

Adding the charter's own Markdown pin is the only dependency change, and it is visible in three reviewed places
rather than smuggled in:

1. **`crates/solo-adapters/Cargo.toml`** — `comrak = { version = "=0.56.0", default-features = false }`, the exact
   §6A.2 pin, with no CLI, syntax-highlighting, resolver or shortcode feature compiled in.
2. **`crates/solo-cli/tests/architecture_checks/graph.rs`** — `comrak` joins the approved adapter externals with its
   justification recorded, and its **sixteen** locked transitive nodes are enumerated in the approved closure
   (`caseless`, `entities`, `fastrand`, `fearless_simd`, `fearless_simd_macros`, `finl_unicode`, `memchr-n`, `phf`,
   `phf_codegen`, `phf_generator`, `phf_shared`, `rustc-hash`, `tinyvec`, `typed-arena`, `unicode-normalization`
   plus the root). The closure is still enumerated, so no transitive component can appear silently.
3. **`deny.toml`** — the licence allowlist gains exactly `BSD-2-Clause` (comrak), `Zlib` (tinyvec) and
   `Unicode-DFS-2016` (`finl_unicode`), with the attribution/NOTICE obligation recorded next to the existing
   Unicode-3.0 one. Nothing is suppressed: no `ignore`, no `skip`, no exception, no reduced threshold.

The CI workflow pinned `edges=198` and the gate **refused** the new graph — correctly. The approved count is now
`222` (198 + the 24 edges the pin adds) with the arithmetic in the workflow comment; the value stays exact, so any
further graph change still fails. That is a recorded re-approval of a known dependency, not a relaxation.

## 8. Two-host verification

Technical run **`46853862191`** at `8e1d6b9`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143365219747` | success |
| `verify (windows-2025)` | `143365219913` | success |
| `avif-reference-oracle` | `143365219493` | success |

Both hosts: cargo-deny 9, format 15, strict lint 16, workspace tests 17, image-inspection gates 21–55, architecture
58/59, architecture refusal self-test 60/61, test-failure tripwire 62/63, release build 64, Ubuntu byte-identical
release 68. The preceding run `46852052696` failed **only** at the architecture edge gate (steps 58/59) and was
repaired forward in `8e1d6b9`; no test, lint or product code changed in that commit.

## 9. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -D warnings`
**zero** findings; `check-architecture` **legal** `packages=4 targets=48 files=102 edges=222`.

Focused suites: `page_delivery_preparation` **3**, `page_rendering` **3**, `request_resolution` **13**,
`host_conformance` **7**, `bidi_conformance` **8`, `confusables` **15**, `unicode_conformance` **13**,
`route_ledger` **9**, `site_addressing` **11**, `publication_manifest` **29**, `source_body_preflight` **18**.

A local `source_read` run still fails 23 cases because those suites require the R03 fixture filesystem
(`SOLO_TEST_SOURCE_FS_ROOT`); `/tmp` here is tmpfs and no source in that module was touched. CI provisions the
fixture filesystem (step 14) and passes it on both hosts.


## 10. Changed paths

**`dc4c1c8..8e1d6b9`** — `crates/solo-adapters/src/page_delivery_preparation.rs` (rewritten: revision-bound,
snapshot-declared, read-evidence-bound, provisional), `crates/solo-adapters/src/page_projection.rs` (**new**),
`crates/solo-adapters/src/markdown_profile.rs` (**new**), `crates/solo-adapters/src/manifest_request_resolution.rs`
(the resolution now carries its source digest), `crates/solo-adapters/src/lib.rs`,
`crates/solo-adapters/Cargo.toml`, `crates/solo-adapters/tests/page_delivery_preparation.rs` (rewritten, 3 cases),
`crates/solo-adapters/tests/page_rendering.rs` (**new**, 3 cases),
`crates/solo-cli/tests/architecture_checks/graph.rs` (approved root and closure), `deny.toml` (three licences),
`.github/workflows/rust-verify.yml` (exact edge gate), `Cargo.lock`. **`main`** — this report.

## 11. Outcome facts

```text
delivery_profile=revision-bound-page-delivery-preparation-v1
projection_profile=minimal-qualified-page-projection-v1
markdown_profile=commonmark-0.31.2+gfm-0.29-gfm.tables+tasklists+strikethrough+autolinks
markdown_parser_pin=comrak=0.56.0
revision_source=snapshot-digest-and-byte-length
resolution_names_revision=true
declarations_from_snapshot=true
bytes_from_read_evidence=true
sealed_whole_candidate=false
fabricated_revision_possible=false
cross_revision_refused=true
cross_owner_refused=true
undeclared_member_refused=true
changed_source_refused=true
same_body_other_locator=distinct-delivery
unlisted_stage_limitation=true
unlisted_direct_serve_required_later=true
properties_projected=false
properties_inert_count_exposed=true
json_bodies_rendered=false
raw_html_on_tree_refused=true
refusal_precedes_rendering=true
link_schemes=https,http,mailto
unsafe_schemes_refused=javascript,data,file,blob,vbscript,protocol-relative,userinfo
image_base=content/assets/
anchors=charter-6.2D.4
rendered_digest_bound_to_revision=true
page_serving_authority=false
page_publication_authority=false
new_dependency_roots=1
new_closure_nodes=15
architecture_edges=222
licence_allowlist_added=BSD-2-Clause,Zlib,Unicode-DFS-2016
mutations=12
delivery_cases=3
rendering_cases=3
resolver_cases=13
http_listener=false
transport_adapter=false
activation=false
publication_authority=false
release_authority=false
deployment_authority=false
r03c_open=true
r04b_open=true
r04c_open=true
r04d_open=true
r05_open=true
stage03_open=true
```

## 12. Residual scope, stated exactly

1. **Whole-candidate sealing (R03.C).** One representation is bound to one revision; a sealed publication artefact
   needs the whole-candidate transaction and its set digest. `PAGE_DELIVERY_SEALS_WHOLE_CANDIDATE_V1` stays `false`
   until then.
2. **Property projection (R04.C/D).** Schema 2.0.0 keeps `properties` inert and the accepted validator consumes the
   v1 grammar. A page-level projection of governed facts — description, image, social card, structured data — needs
   that bridge, so none of it is emitted and the count is exposed instead.
3. **JSON bodies (R05/§6.2E).** The twenty-two-module catalogue, its schemas and its renderer are later work; a JSON
   body is prepared and then refused for rendering rather than rendered by a placeholder.
4. **The C1 Markdown conformance gate (§6A.10).** The pinned CommonMark 0.31.2 and GFM 0.29-gfm fixtures have not
   been executed. The profile is implemented against the pin with explicit options and its own refusal matrix, but
   "conformant with the pinned grammar" is **not** claimed. If those fixtures show a grammar difference, an explicit
   bounded adapter or an Owner-reviewed amendment is required — never a quiet switch.
5. **Theme, navigation, dictionaries and transport.** No shell beyond the minimal document, no navigation, no
   dictionary, no listener, no activation, no publication and no deployment.

