# Execution report

**Work item:** R86 — complete the required representation inventory, exact persisted addressing, real addressing-diversity evidence and one accurate N102 diagnostic per refusal branch.

```text
status=INVENTORY_COMPLETED_EXACT_ADDRESSING_AND_N102_VERIFIED_CONFINEMENT_AND_MEDIA_EVIDENCE_OPEN
start_revision=0d259fa
verified_head=f0d4704
verified_run=47523153866
required_inventory=typed_owner_and_closed_visibility_with_resolver_encoded_address
renderer_owner_and_visibility=compared_typed_never_adopted
persisted_origin_and_base=shared_grammar_exact_equality
url_derived_origin_constructor=removed
addressing_diversity=ipv6_and_idna_and_repeated_local_ids_executed
listing_budget=derived_and_shared_by_both_host_readers
trusted_digest_precedence=before_parsing_executed
n102_branches=one_accurate_line_each_executed
n102_transient=still_unreproduced_now_attributable
native_confinement=none_closed
candidate_media_evidence=partial_later_and_unmet
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47523153866`** at `f0d4704`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`), including both Windows N102 gate steps.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `0d259fa784b4705299e91e4fd96cb4ca369ab811` (no file changes from verified R85 `be217b6`) |
| `main` documentation synchronised at the start | `01923ff` |
| First attempt (clippy `E0308`) | `1cc5742` — run `47520405231` |
| Second attempt (clippy `E0433`) | `ea32437` — run `47520839348` |
| Third attempt (`r86_02` assertion) | `1bd6524` — run `47521347022` |
| First fully green head | `854bf5f` — run `47521874182` |
| R86 verified head (Linux listing budget closed) | `f0d470471d38cf46f88bbde62ad8460839dce12c` — run `47523153866` |

**Evidence limitation, stated first.** This execution environment has the pinned `1.99.1-x86_64-pc-windows-msvc`
toolchain but **no linker** (`link.exe` is absent; only the MSVC target is installed and no Visual Studio or Windows Kits
tree exists). `cargo check`, `cargo build` and `cargo test` therefore cannot run here at all — they fail while linking
build scripts. Every compile and every executed assertion below was produced by the hosted workflow;
`cargo fmt --all -- --check` (which needs no linker) is the only local gate I could run, and it passed. Nothing in this
report is a local test result.

## 2. The required inventory is complete and typed

`RequiredRepresentationV1` now carries a **typed** `QualifiedOwnerV1`, the exact canonical URL, the origin, the Site base,
the **closed** `RepresentationVisibilityV1` and the encoded request target — all derived from the same-revision seal and
validated ledger **before any Page renders**.

- Owner matching is typed equality (`claim.owner() == owner`), not a re-parsed string; the reverse canonical set is a
  typed comparison too.
- Visibility is the ledger's own closed intent for that canonical claim (`intent().is_unlisted()`), never a renderer fact
  and never a `Debug` string. It is persisted as `RepresentationVisibilityV1::token()` and read back through
  `RepresentationVisibilityV1::parse_token`, so `Internal`, mixed case and any unknown token are refused as
  `visibility:<token>`.
- **The renderer is checked against the inventory, not consulted for it.** `from_candidate` refuses when the rendered
  Page's own `facts().owner()` differs from the required typed owner (`owner:<token>:<actual>`) and when
  `facts().visibility()` differs from the ledger's closed state (`visibility:<token>:<expected>:<actual>`). Two
  independent derivations must agree; neither is reconciled into the other.
- The persisted visibility previously came from `format!("{:?}", …).to_lowercase()`; that Debug dependency is gone.

## 3. One encoder, one address authority

- The expected canonical URL is `crate::canonical_route_url_v1(base, path)` and the resolver request target is
  `crate::canonical_request_target_v1(path)`. Both are the resolver's **own** `canonical_url`/`encode_path`; the artefact
  no longer builds `origin + decoded path`, and the request no longer hands the resolver a decoded path to decode a
  second time. A localized or escaped route therefore has exactly one spelling in the assertion and in the answer.
- Persisted addressing is judged by `crate::canonicalize_site_base_v1`, the same canonicalisation every authored base goes
  through — no second grammar. `ArtefactPageV1::exact_address_v1` requires `parsed.origin_key() == origin` and
  `parsed.prefix() == site_base` **exactly** (scheme, canonical host, effective port, prefix segments), then requires the
  canonical URL to be that exact origin followed at a **segment boundary** by a path inside that exact base. The previous
  `starts_with`/shape checks accepted a lookalike authority and a neighbouring base; both are now refused with their own
  token (`origin-boundary:`, `site-base-coordinate:`, `origin:`).
- `ArtefactPageV1::new` and its three builder setters are **removed**. `origin`, `site_base` and `visibility` are
  `Option`s set only by `addressed(…)`, so `None` is distinguishable from an origin-root base (`Some("")`), and `assemble`
  refuses an unaddressed Page as `unaddressed:<url>`. There is no URL-derived origin fallback anywhere, on the projection
  path or the reload path.

## 4. Executed evidence

Eight new unit cases in `solo-adapters` (suite 25 → 33 tests) and two new `solo-cli` integration cases. All of the
following are `ok` in run `47521874182` on both hosts:

- `an_unaddressed_page_is_refused_by_assembly` — `MalformedInventory`, detail begins `unaddressed:`.
- `a_lookalike_authority_and_a_neighbouring_base_are_refused` — `origin-boundary:` for
  `https://example.org.attacker.test/…` carried under origin `https://example.org` (a case the old `starts_with` test
  accepted), and `site-base-coordinate:` for a `/s` Site whose URL lives under `/secondary` (a case the old shape test
  accepted).
- `an_explicitly_rendered_default_port_is_not_the_normalised_origin` — exact detail
  `origin:https://example.org:443:https://example.org`.
- `a_persisted_visibility_outside_the_closed_set_is_refused` — stored `Internal` refused as `visibility:Internal`.
- `an_older_artefact_profile_is_refused` — stored `solo.publication-artefact.v3` refused as `UnsupportedProfile`.
- `the_trusted_expectation_precedes_a_missing_payload` — a **re-digested** edit plus a deleted payload refuses as
  `expected-inventory-digest`, while the same store without an external expectation refuses as `MissingRecord`, so the two
  causes are discriminated. This is the evidence that the trusted digest is decided before record parsing: the comparison
  now sits immediately after the store's self-digest and before the parse loop.
- `a_duplicate_profile_line_is_refused_with_a_matching_expectation` — with the anchor set to the tampered body's own
  digest, a second `profile` line is refused as `duplicate-profile`, so the refusal is the parser's, not the digest's.
- `the_listing_budget_is_derived_from_the_generated_names` — measures the real widest names
  (`media_file_v1(4095, …)`, `page_file_v1(1023)`, the inventory and media names) at ≤ 64 host name units in **both**
  units (UTF-16 bytes as Windows reports them, and UTF-8 bytes as Linux does), asserts
  `MAX_NAME_BYTES_V1 == MAX_ENTRIES_V1 * MAX_GENERATED_NAME_UNITS_V1`, asserts that the Linux reader's own constants are
  the same two shared values, parses a **full 4096-name directory of real maximum-width names** successfully (251,732 of
  262,144 permitted bytes) and refuses one entry past the bound while stopping exactly at the bound.

Integration, through the production snapshot → candidate → projection → store → reload path:

- `r86_01_ipv6_and_idna_origins_project_store_and_reload_exactly` — an **IPv6 literal origin on a non-default port**
  (`http://[2001:db8::1]:8080`) and a **U-label authority** (`https://bücher.example/s`) canonicalised to
  `https://xn--bcher-kva.example`. Both exact canonical URLs, both carried origins, both carried bases, the single shared
  payload's exact bytes and its exact emitted URL under each origin and base, and both HTML references are asserted from
  values written in the test; then the artefact is stored, the candidate, snapshot, both Markdown bodies and the graphic
  are deleted, and the reload re-asserts both URLs, both origins, both bases, both exact `payload_at_url` resolutions and
  `emitted_urls(key).len() == 2`. A foreign path resolves to nothing, and the persisted inventory carries the closed
  `public` token on both Page records with no `Public` Debug spelling.
- `r86_02_repeated_local_ids_under_disjoint_bases_project_store_and_reload` — one Facet, two Sites, **one local Page id
  and one local route** on one origin under `/a` and `/b` (the N135_11 shape). Both Pages project at
  `https://example.org/a/en-001/home` and `https://example.org/b/en-001/home`, the two owners are distinct, and the reload
  after source deletion keeps both. Two tampered stores, each applied to the pristine inventory with its own matching
  external digest, are then refused by their own reason: a lookalike persisted origin (`origin:`) and a persisted base that
  is a string neighbour of the real one (`site-base-coordinate:`).

`cargo fmt --all -- --check` (local), `cargo clippy --workspace --all-targets --all-features -- -D warnings`, the full
`cargo test --workspace --all-targets --locked` step, the architecture checker and every prior N-gate passed on both
hosts. Three earlier attempts failed and were repaired forward, not by weakening an assertion: a `String` compared against
a typed owner in the reverse set, then a reference to `solo_domain` from a test crate that does not depend on it, then one
assertion because the second tamper had been applied to the already-tampered store.

A fifth iteration closed a defect my own first green head left behind. The derived budget only reached the Windows
reader: the Linux reader kept its own unrelated `64 * 1024` name cap, which a full legal media directory (4096 names of up
to 31 UTF-8 bytes, up to 126,976 bytes) already exceeded, so the product could create a directory its own reader could not
list on that host. Both readers now take `MAX_LISTING_ENTRIES_V1` and `MAX_LISTING_NAME_BYTES_V1` from the module root —
one derived whole-listing budget per host in that host's own units — and the budget test asserts the shared identity from
both sides. This was found by inspecting the final diff, not by a failing test.

## 5. N102 instrumentation is corrected and now discriminating

The five diagnostics were all emitted from the missing-token branch and the other four branches were silent. Each actual
refusal branch now prints **only its own** line before exiting `63`: `refused=token`, `refused=arity`, `refused=canary`,
`refused=current-exe`, `refused=probe:<kind>`, where the kind is a fixed token from the closed
`ImageWorkerRunRefusalV1` (`spawn-failed`, `limits-unverified`, `cleanup-failed`, `wall-timeout`, …) or `answer` for a
malformed child answer.

Executed on Windows in runs `47521874182` and `47523153866`, with identical lines in both:

```text
n102_05 branch=refused=token single_line=true
n102_05 branch=refused=canary single_line=true
n102_05 branch=refused=arity single_line=true
n102_06 repeats=3 refusals=0 distinct_lines=3
N102 gate: six required canaries executed and passed.
```

`n102_05` launches the real helper three times and asserts, for each case, exit `63`, **exactly one non-empty line**, and
that the line is exactly `<prefix> <expected>`. The three cases differ only in the property under test: no name argument,
a valid name with the canary removed, and a valid name with the canary present **plus** a fourth argument — so the arity
case cannot be explained by a missing canary. `n102_06` repeats the ordinary observation three times and asserts exit `0`,
the exclusion booleans, and that **no** `refused=` field appears at all.

The underlying transient is **not** eliminated and was not reproduced in this run. What changed is that it is now
attributable: the R84 failure printed nothing, which — with all five lines in one branch — proves the failing branch was
one of `arity`/`canary`/`current-exe`/`probe`, most plausibly `probe` (a confined-worker spawn, limit or cleanup failure on
the Windows runner). That stays a reasoned hypothesis, not a proven cause. No retry was added and no isolation gate was
relaxed; the Windows N102 gate now also asserts the three branch tokens and the two new evidence lines, and requires
exactly six passing cases.

## 6. Unmet acceptance criteria

1. **Native confinement is unchanged.** The trusted ancestor-safe bootstrap, the private parent, the Linux
   `mkdirat`/`openat2` identity and substitution boundary, the collision-versus-unsafe-path distinction in `store`, and the
   empty-root, leaf-collision, absent-parent, outside-root ancestor-link, hardlink, FIFO, cross-device and Windows reparse
   negatives are all still open. No foreign object was cleaned up, and no native case was added.
2. **Artifact safety is only partly advanced.** The listing count/byte budget is now derived from the legal generated
   names and shared by both host readers, with a full-directory and one-excess test, and the expected digest now precedes
   parsing with a discriminating test. Still open: symmetric per-file/count/aggregate/record limits **before any
   creation**, the final bounded consistency pass, record advance/alignment and buffer clearing, the strict canonical
   framing/key/digest/MIME/owner/route/visibility grammar, and expressing the budget as the sum of the artefact's own two
   directory sizes rather than one stated maximum name width multiplied by the entry bound.
3. **Candidate media evidence is only partly advanced.** Exact emitted URLs, both HTML references after reload,
   `payload_at_url`/`emitted_urls` and the shared payload's exact bytes are now asserted for the diversity fixtures. Still
   open: independent expected key/MIME/length/digest/geometry/allocation/count/pin, ordered associations and source
   metadata, the actual `candidate.shared_allocation`, and mixed catalogue deletion.
4. **No dedicated revision-mismatch negative** was added; the guard exists and refuses, but no executed test drives it.
   Unsupported required **unlisted** refusal, alias/public-unlisted separation, the reserved-grammar proof, the private
   non-root coordinate collision, JSON refusal beyond the accepted `r72_01`, direct Markdown media, background
   presentation and transport all remain unchanged.
5. The inventory remains profile `v4`. A `v3` store is refused as `UnsupportedProfile` and that refusal is now executed;
   no migration was written, because nothing is deployed.
6. No merge, activation, publication, deployment or release exists, and none was attempted. The technical branch
   `solo-wo-118-avif-v4-r01` remains unmerged at `f0d4704`.
