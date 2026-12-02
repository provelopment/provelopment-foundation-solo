# Execution report

**Work item:** seal whole-candidate content from one held root, harden every Markdown destination, and execute the
pinned conformance corpus.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R34-WHOLE-CANDIDATE-SEAL-MARKDOWN-DESTINATION-SAFETY-AND-C1-CORPUS-V1
supersedes=R33-REVISION-BOUND-PAGE-DELIVERY-MINIMAL-PROJECTION-AND-SAFE-MARKDOWN-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `7477039e02659f3ca007f87a8380a2b19a2df5f5` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `8e1d6b9ce5411cd24d3172db09ef0246decd6840` |
| Documentation synchronized from `main` | `46f680e` |
| **Implementation and verified head** | **`4d93f5db87fab1ebebeb7fa39689d0cc90ef4796`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. Whole-candidate sealing from one held root

R33 bound one representation to one revision, but the *evidence* was a single chosen read that a caller could obtain
anywhere. `candidate_seal` closes both halves of that.

| Requirement | How it is met |
|---|---|
| one held root | `seal_whole_candidate_v1(snapshot, port)` takes a single `SourceReadPort`. In production that is the one `ContentRootCapability` adopted from the operator-designated content root, whose identity, length, link count and change stamps come from the handle it opened. `n147_05` seals real files on both hosts through it and proves a **second** root holding different bytes produces a different digest. |
| declarations from the snapshot | every representation owner is enumerated from the snapshot's own tree and matched with `declaration_of`, so the members and locators are the authored ones. |
| both members recorded | each declared member is recorded as `Present { locator, identity, byte_len, sha256 }` or `ConfirmedAbsent`. Nothing is dropped. |
| dual-member selection | JSON confirmed absent **and** Markdown present is supplied as exactly that: an explicit absence plus a presence. JSON present ends the read order, so Markdown bytes are never offered beside it, and the R33 defect — supplying one observation and losing the other — cannot recur. |
| recheck before sealing | after each body the member is probed again on a fresh handle; identity, length and digest must still match, or the whole candidate is refused. |
| refusals | `empty-candidate`, `inconsistent-revision`, `read-refused`, `changed-during-seal`, `source-not-selected`, `body-not-deliverable` — each refuses the **whole** candidate, never a partial seal. |
| sealed delivery | `prepare_from_seal_v1(seal, resolution)` takes one Page's delivery from the seal: the resolution must name the seal's revision, be a served and publicly visible representation, and name an owner the seal covers. `is_sealed_whole_candidate()` is `true`; serving and publication authority remain `false`. |

Provenances are no longer substitutable: a read from another root, another revision or another locator is not
accepted on the strength of an agreeing logical path or FNV fingerprint, because the evidence carries the physical
identity, the exact SHA-256 and the confirmation of absence that the held root itself reported.

## 3. Every named Markdown destination defect is closed

| Defect in R33 | Now |
|---|---|
| `image_is_safe` tested a literal `..` and a prefix, so `images/a%2Fb.png`, `images/..%2Fx.png`, `images/x.png?v=1` and `images/x.png#f` passed | images are the **accepted typed Entity asset reference** (`AssetReferenceV1::parse`, `AssetNamespace::Entity`), which refuses percent escapes, query/fragment delimiters, separators, control characters, dot segments, leading/trailing dots, non-ASCII and any extension outside the seven admitted image extensions |
| the absolute-path branch checked the base prefix **before** normalising, so `/base/../elsewhere` escaped | the path is normalised first, then scoped; `/corporate/en-001/../en-001/home` still resolves in-base, so the fix is order, not blanket refusal |
| `authorised_paths` offered every Site's claims on the origin | the list is owner-qualified to the page's own Facet **and** Site, so another Site's route is never offered as a known internal target |
| the authority of an `http(s)` destination was unchecked beyond userinfo | a percent escape, a backslash or a control character in the authority is refused, and a control character anywhere in the destination is refused |
| `mailto` accepted extra parameters and never decoded | one decoded addr-spec, at most one `subject`, decoded and bounded to 256 bytes, no control characters, no encoded `,` `;` `&` delimiters, no other parameter key; an encoded `@` still decodes to the addr-spec's own separator |
| a cross-Page fragment was compared against **this** Page's anchors | a fragment-only reference must name a generated anchor; a cross-Page fragment is refused `unverifiable-fragment`, because the target's anchor set is not visible at this boundary |

The anchor algorithm now computes from the **pinned Unicode 18 data** — `icu_casemap`'s full root lowercase and
`icu_properties`' general categories — instead of Rust's `char::to_lowercase`/`is_alphanumeric`, which follow the
compiler's own Unicode version. `Über Straße` → `über-straße` and `Details & more` → `details-more` are asserted.

`n146_04` exercises seventeen hostile forms and two positive ones; `n146_05` proves a link into another Site on the
same origin is refused while an own-Site link beside it is authorised.

## 4. The C1 corpus is executed, and its counts are exact

The official fixtures are vendored, pinned by digest and read at run time (the C3 gate refuses source-loading macros,
so `include_str!` is not used anywhere):

| File | Upstream | Examples | SHA-256 |
|---|---|---|---|
| `commonmark-0.31.2.jsonl` | CommonMark 0.31.2, `spec.commonmark.org/0.31.2/spec.json` | 652 (all) | `0d9af323cf9be2106a8faf0ff360693f72fb8d83e09040469326dfda870c972f` |
| `gfm-0.29-gfm-admitted.jsonl` | GFM 0.29-gfm, `cmark-gfm 0.29.0.gfm.13 test/spec.txt` | 23 from the four admitted extension sections | `bd25a07c1dd824eafe1839af1d2ee646dd831228538d2a00cab231b8ad032c08` |

Measured through the **production parser and options**, with three separate counts:

```text
commonmark:  examples=652 grammar=576 attribute_order=0 policy={raw-html:72, missing-title-heading:4} unexplained=0
gfm-admitted: examples=23 grammar=21 attribute_order=0 policy={missing-title-heading:2}          unexplained=0
```

That is the honest reading: the pinned grammar reproduces the specification's own HTML for every example that the
*application* profile does not refuse, and every remaining example is refused for a **documented policy** reason —
raw HTML (72) or the one-non-empty-leading-H1 contract (6). There are **zero** unexplained differences, so no grammar
divergence hides behind a policy refusal and no policy refusal is counted as a grammar pass. Licence obligations
(CC-BY-SA 4.0 / BSD-2-Clause) are recorded beside the fixtures.


## 5. Nine mutations, each load-bearing

| Defect re-introduced | Result |
|---|---|
| the post-read recheck is skipped | `n147_03 … FAILED` |
| confirmed JSON absence is dropped from the observations | `n147_02 … FAILED` |
| Markdown bytes are offered beside present JSON | `n147_01 … FAILED` |
| a resolution from another revision is taken from the seal | `n147_04 … FAILED` |
| an unlisted representation is prepared from the seal | `n147_04 … FAILED` |
| the image rule becomes a prefix test again | `n146_04 … FAILED` |
| the base prefix is checked before normalisation | `n146_04 … FAILED` |
| an extra `mailto` parameter is accepted | `n146_04 … FAILED` |
| a cross-Page fragment is judged against this Page's anchors | `n146_04 … FAILED` |

## 6. Two-host verification

Technical run **`46863512987`** at `4d93f5d`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143398705077` | success |
| `verify (windows-2025)` | `143398704466` | success |
| `avif-reference-oracle` | `143398705259` | success |

Both hosts: cargo-deny 9, format 15, strict lint 16, workspace tests 17, image-inspection gates 21–55, architecture
58/59, architecture refusal self-test 60/61, test-failure tripwire 62/63, release build 64, Ubuntu byte-identical
release 68. The native seal case (`n147_05`) runs on the provisioned R03 fixture filesystem on both hosts, which is
why the workspace test step is green with real files rather than an in-memory stand-in.

## 7. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -D warnings`
**zero** findings; `check-architecture` **legal** `packages=4 targets=50 files=105 edges=222` (unchanged dependency
graph — no new crate, no gate moved).

Suites: `candidate_seal` **5** (one native case needs `SOLO_TEST_SOURCE_FS_ROOT` and fails loudly without it, by
design), `page_delivery_preparation` **3**, `page_rendering` **5**, `markdown_conformance` **2**,
`request_resolution` **13**, `host_conformance` **7**, `bidi_conformance` **8**, `confusables` **15**,
`unicode_conformance` **13**, `route_ledger` **9**, `site_addressing` **11**, `publication_manifest` **29**,
`source_body_preflight` **18**.

## 8. Changed paths

**`8e1d6b9..4d93f5d`** — `crates/solo-adapters/src/candidate_seal.rs` (**new**),
`crates/solo-adapters/src/markdown_profile.rs` (destinations, anchors, two new refusal kinds),
`crates/solo-adapters/src/page_delivery_preparation.rs` (shared framed digest, `declaration_of` made crate-visible),
`crates/solo-adapters/src/page_projection.rs` (owner-qualified authorised paths),
`crates/solo-adapters/src/lib.rs`, `crates/solo-adapters/tests/candidate_seal.rs` (**new**, 5 cases),
`crates/solo-adapters/tests/markdown_conformance.rs` (**new**, 2 cases),
`crates/solo-adapters/tests/data/markdown/{README.md,commonmark-0.31.2.jsonl,gfm-0.29-gfm-admitted.jsonl}` (**new**),
`crates/solo-adapters/tests/page_rendering.rs` (two-Site fixture, 2 new cases, hardened table).
**`main`** — this report.


## 9. Outcome facts

```text
seal_profile=whole-candidate-source-seal-v1
seal_is_whole_candidate=true
seal_reads_through_one_held_root=true
seal_records_confirmed_absence=true
seal_rechecks_before_sealing=true
seal_refuses_change_foreign_partial=true
seal_reports_serving_authority=false
seal_reports_publication_authority=false
sealed_page_delivery=true
sealed_page_delivery_authority=false
dual_member_json_absent_markdown_chosen=proven
redundant_markdown_refused=true
markdown_image_grammar=typed-entity-asset
markdown_normalise_then_scope=true
authorised_paths_owner_qualified=true
markdown_authority_rejects_percent_backslash_control=true
mailto=one-decoded-addr-spec-one-bounded-subject
fragment_only_requires_generated_anchor=true
cross_page_fragment=refused-unverifiable
anchor_primitives=icu18-casemap+icu18-properties
commonmark_corpus=652
commonmark_grammar_matches=576
commonmark_policy_refusals=76
gfm_admitted_corpus=23
gfm_grammar_matches=21
gfm_policy_refusals=2
unexplained_differences=0
attribute_order_differences=0
fixtures_read_at_runtime=true
new_dependency_roots=0
architecture_edges=222
mutations=9
seal_cases=5
rendering_cases=5
conformance_cases=2
property_projection=false
json_body_rendering=false
http_listener=false
transport_adapter=false
activation=false
publication_authority=false
release_authority=false
deployment_authority=false
r03c_open=true
r04c_open=true
r04d_open=true
r05_open=true
stage03_open=true
```

## 10. Residual scope, stated exactly

1. **Effective Page projection (the v2 property bridge) — not attempted.** The work order asked for it "if feasible
   after the above", and it is not: schema 2.0.0 keeps authored `properties` as `InertPropertiesV1`, while the accepted
   validator `validate_manifest_property_candidate_v1` walks the **v1** candidate grammar. A shared path therefore
   needs a new, Owner-reviewed bridge from the v2 tree into `DeclaredOwnerPropertiesV1` plus the ownership graph,
   and a second property grammar written here would be exactly what the order forbids. `PAGE_PROJECTION_PROJECTS_PROPERTIES_V1`
   stays `false`, the declared inert count is still exposed, and no description, image, colour, social card or
   structured data is invented.
2. **Whole-candidate sealing is content identity, not a sealed artefact.** The seal binds every representation's every
   declared member to one revision and one held root, but the immutable publication artefact of charter §6A.8 — a
   single stored, self-describing artefact with its own envelope — is still later work, as is any activation.
3. **Cross-Page fragment verification** needs the target representation's rendered anchor set. It is refused today
   rather than guessed, and becomes checkable once the projection composes a page set.
4. **The C1 measurement is a grammar measurement plus a policy ledger**, not a full CommonMark/GFM *renderer*
   conformance claim: `attribute_order=0` shows comrak's own renderer agrees with every fixture, but this crate's
   renderer output is compared only through the application refusals and the structural HTML tests. A dedicated
   renderer-equivalence gate on the accepted profile remains open.
5. **Unlisted direct delivery** is still refused at this stage and must later be served without projection,
   navigation, alternates or discovery, with `noindex`/`nofollow`. Discovery and unlisted routing stay distinct.
6. **No listener, transport adapter, activation, publication, release, deployment or merge.**

