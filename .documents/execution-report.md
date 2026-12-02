# Execution report

**Work item:** candidate-wide source consistency, sealed rendering integration, corrected C1 evidence, and the
authorized v2 property bridge.

```text
status=COMPLETE_BOUNDED_WITH_REPORTED_GAP
bounded_outcome=R35-CANDIDATE-SETTLE-SEALED-RENDER-AND-HONEST-C1-V1
supersedes=R34-WHOLE-CANDIDATE-SEAL-MARKDOWN-DESTINATION-SAFETY-AND-C1-CORPUS-V1
reported_gap=v2-effective-property-bridge-not-implemented
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `b54059c877a6c862230a0217ae9a89be38c619b0` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `4d93f5db87fab1ebebeb7fa39689d0cc90ef4796` |
| Documentation synchronized from `main` | `c55159d` |
| **Implementation and verified head** | **`a5cb94eb0745db93d97289b8f017601727f2da01`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The seal is now candidate-consistent, and honest about what that means

The R34 defect was structural: comparing a member with itself a millisecond later is not candidate-wide consistency,
and a member that vanishes after its own check looked exactly like "confirmed absent".

| Correction | How |
|---|---|
| two passes over the **whole** candidate | pass one reads and records every declared member of every representation; the settle pass then observes the complete declared set — present **and** absent — again |
| every fact compared | identity, byte length, link count, change stamps and SHA-256 must all still agree; `same_observation_as` is the single definition of "unchanged" |
| movement is movement | present→absent, absent→present, same-size rewrite and replacement with identical bytes are each a `changed-during-seal` refusal of the whole candidate |
| no content decision before consistency | selection and preflight run only after the settle pass, so a moved body is reported as movement rather than as a content failure |
| portable vs host evidence | the content digest frames only authored decisions and content hashes; `physical_evidence_digest_v1` frames identities, link counts and stamps separately |

`n147_03` exercises all five movements by name, `n147_06` proves the settle pass is what catches them, and `n147_05`
proves portability: an identical **twin root** yields the same content digest and a different physical evidence digest.

**The flags are corrected, not softened.** `CANDIDATE_SEAL_IS_WHOLE_CANDIDATE` is now `false`, because two passes over
one held root prove stability across an observation window and **not** an atomic snapshot of the content tree; a writer
that changes a member after the settle pass is not detected. `proves_observation_stability()` is `true`,
`proves_later_reads()` is `false`, and `CANDIDATE_SEAL_TRANSACTION_BOUNDARY_V1` records the achievable boundary
(`one-held-root-two-pass-observation-window; no-atomic-tree-snapshot`) so an operator knows the content root must stay
quiescent for a seal and a consumer must treat a seal as content identity, not as a lease on the filesystem.

## 3. Rendering comes from the seal

`project_sealed_page_v1(seal, snapshot, ledger, resolution, assets)` renders the seal's immutable chosen bytes and
**rereads nothing** — `n147_06` snapshots the port's read counters and asserts they are unchanged across a projection.
The rendered identity frames the candidate digest, the selected locator, the qualified owner, the canonical URL, the
language, the title, every delivered asset digest and the exact HTML, so a rendered Page cannot be re-attributed to
another candidate, member or Page.

Two bindings are enforced that a reference grammar cannot: every named Entity asset must be **delivered** through the
held asset port and its digest joins the identity, and a reference that parses but cannot be delivered refuses the Page
with `image-not-delivered`. `n147_06` covers both the delivered and the refused asset.

The substituted-evidence paths are named for what they are: `prepare_provisional_page_delivery_v1` and
`project_provisional_page_v1`, with documentation stating that their bytes are caller-obtained and that production
composition uses the seal.

## 4. C1 evidence: policy no longer excuses a grammar difference

The R34 measurement could report a grammar mismatch as a policy refusal, which is exactly how a divergence hides. It
cannot now.

| Correction | How |
|---|---|
| grammar decided only by bytes | `grammar_of` compares the pinned parser's output with the specification's own HTML; the application verdict is a **separate count** and never enters the verdict |
| strict fixture parsing | the id is parsed as a bare JSON number and panics if absent; a default of `0` had made every divergence unreportable, which is how this defect surfaced |
| byte preservation | the SHA-256 of the fixture bytes is asserted at run time on both hosts, and the fixtures are marked `-text` in `.gitattributes` because a Windows checkout had converted them to CRLF and made the digest host-dependent |
| no naive equivalence | the whitespace attribute-sorting comparison is removed; only exact bytes count as a grammar match |
| enumerated divergence | the set is pinned by fixture id and reason, so it can neither drift nor be re-labelled |

```text
commonmark:   examples=652 grammar_exact=576 divergent=76 profile_refused={missing-title-heading:568, raw-html:72, unknown-internal-target:2, heading-level-skip:1}
gfm-admitted: examples=23  grammar_exact=21  divergent=2  profile_refused={missing-title-heading:2}
```

The 78 divergences are **enumerated**, not absorbed: 76 CommonMark ids `21, 31, 148–191, 201, 308, 309, 344, 475–477,
491, 494, 524, 536, 602, 608, 611–617, 623, 625–631, 642, 643` and 2 GFM ids `279, 280`. Their recorded reason is
**renderer serialisation**, not grammar: comrak's default renderer re-serialises authored raw HTML blocks and inlines,
and writes task-list checkbox attributes in its own order and spelling, while the structural parse agrees. The
production profile refuses raw HTML on the syntax tree and emits its own checkbox markup, so no production path renders
those bytes. This is recorded for MCA review as a renderer divergence — the charter's STOP applies to claiming grammar
conformance over it, so **no grammar-conformance claim is made**.

## 5. The authorized v2 property bridge — reported, not implemented

The order authorized the bridge; this run did **not** implement it, because what blocks it is a contract question the
Owner must settle rather than a compatibility shim:

1. `validate_manifest_property_candidate_v1` walks a **`ParsedManifestCandidateV1`** — the 1.0.0 grammar — and its
   translation helpers are private to that walk. The v2 tree carries authored properties as `InertPropertiesV1` on the
   Entity, Facet, Site, Page and Representation declarations, and the v2 snapshot exposes neither an owner inventory
   nor a declaration list to feed the validator.
2. The resolver also needs an `EfsOwnershipGraph`. The v2 path builds one inside `build_visibility_parts_v1`, which is
   crate-visible, but it is not exposed together with the owner inventory in the order the validator requires.
3. A bridge therefore has to decide **which v2 declaration nodes are property owners and in what order they form the
   inventory**. That is a schema-contract decision, and an adapter that answers it quietly would be a silent widening.
4. Proposed amendment for Owner approval: state in §6.2G that the property owner inventory for schema 2.0.0 is
   Entity → Facet → Site → Page → Representation in authored order, that a declaration is inert unless it sits on one of
   those five nodes, and that the v2 bridge reuses the accepted 1.0.0 validator unchanged. With that sentence the bridge
   is a small testable adapter; without it, any implementation is an unreviewed schema decision.

`PAGE_PROJECTION_PROJECTS_PROPERTIES_V1` therefore stays `false`, the projection still exposes only the declared inert
count, and no description, image, colour, social card or structured data is invented.

## 6. Destination tightening found by the review

An `http(s)` destination must now carry an actual `//`-introduced authority, so `https:host` is refused rather than
retried as a relative reference. A `mailto:` recipient must be one bounded addr-spec with real local-part and domain
character classes, a dotted domain, and no leading, trailing or doubled dot. The renderer now reports the asset
references it validated, which is what lets the sealed projection bind them to delivered bytes.


## 7. Two-host verification

Technical run **`46872477653`** at `a5cb94e`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143429981661` | success |
| `verify (windows-2025)` | `143429981006` | success |
| `avif-reference-oracle` | `143429981627` | success |

Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`): `cargo fmt --all -- --check` clean;
`cargo clippy --workspace --all-targets --all-features --locked -D warnings` **zero** findings;
`check-architecture` **legal** `packages=4 targets=50 files=105 edges=222` — no dependency, edge or gate moved.

Suites: `candidate_seal` **6** (the native case requires `SOLO_TEST_SOURCE_FS_ROOT` and fails loudly without it, by
design; CI provisions it), `page_delivery_preparation` **3**, `page_rendering` **5**, `markdown_conformance` **2**,
`request_resolution` **13**, `route_ledger` **9**, `site_addressing` **11**, `publication_manifest` **29**,
`source_body_preflight` **18**.

## 8. Changed paths

`crates/solo-adapters/src/candidate_seal.rs` (two-pass settle, whole-fact comparison, portable/physical digest split,
honest flags, recorded boundary), `crates/solo-adapters/src/page_projection.rs` (sealed composition, asset delivery,
unified record, provisional naming), `crates/solo-adapters/src/page_delivery_preparation.rs` (provisional naming,
shared framed digest), `crates/solo-adapters/src/markdown_profile.rs` (authority, addr-spec, reported assets),
`crates/solo-adapters/src/lib.rs`, `crates/solo-adapters/tests/candidate_seal.rs` (movement port, six cases),
`crates/solo-adapters/tests/markdown_conformance.rs` (independent grammar oracle, strict ids, runtime digests,
enumerated divergences), `crates/solo-adapters/tests/{page_rendering.rs,page_delivery_preparation.rs}`, `.gitattributes`.
`main` — this report.

## 9. Outcome facts

```text
seal_passes=two
seal_candidate_wide_settle=true
seal_compares_identity_length_links_stamps_digest=true
seal_present_to_absent_is_movement=true
seal_flags_whole_candidate=false
seal_proves_observation_stability=true
seal_proves_later_reads=false
seal_transaction_boundary=one-held-root-two-pass-observation-window; no-atomic-tree-snapshot
content_digest_portable=true
physical_evidence_digest_separate=true
sealed_render_reads_nothing=true
rendered_identity_binds_candidate_locator_owner=true
asset_delivery_required_for_images=true
provisional_paths_named=true
https_requires_authority=true
mailto_addr_spec_strict=true
c1_grammar_independent_of_policy=true
c1_runtime_fixture_sha256=true
c1_fixtures_byte_exact=-text
c1_attribute_sorting_equivalence=none
commonmark_grammar_exact=576
commonmark_divergent=76
gfm_grammar_exact=21
gfm_divergent=2
divergence_reason=renderer-serialisation(raw-html,task-list)
grammar_conformance_claimed=false
property_bridge_implemented=false
property_projection=false
json_body_rendering=false
http_listener=false
transport_adapter=false
activation=false
publication_authority=false
release_authority=false
merge=false
```

## 10. Residual scope

1. **v2 property bridge** — reported above with a proposed amendment; not implemented and not faked.
2. **Atomic tree snapshot** — the seal proves observation-window stability only; no immutable whole-tree staging
   capability exists, so whole-candidate completeness is not claimed.
3. **Renderer divergence** — 78 fixtures are enumerated for MCA review; attribute-order equivalence was rejected as
   evidence, so the honest position is "grammar exact for 597 of 675 fixtures, renderer divergence on 78, policy
   refusals reported separately".
4. **Application rendering fixtures** — comparing actual application output against independently derived expected
   differences (headings, anchors, links, tasks) remains open; only structural assertions exist today.
5. **Cross-Page fragments** stay refused until a target Page's anchor set is composed.
6. **Unlisted direct delivery** stays an obligation distinct from discovery, refused at this stage.
7. No listener, transport adapter, activation, publication, release, deployment or merge.

