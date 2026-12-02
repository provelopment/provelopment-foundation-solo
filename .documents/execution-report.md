# Execution report

**Work item:** finish the resolver boundary, begin sealed Page delivery preparation.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R32-LOCALE-SEGMENT-AMBIGUOUS-ENCODING-AND-SEALED-PAGE-PREPARATION-V1
supersedes=R31-REQUEST-RESOLUTION-ACCEPTANCE-CORRECTIONS-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `a1b415a6475e3a2946041a5799b388a95e6dee03` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `1fa2ad2cae59349761371c7ed9bca11640d2c151` |
| Documentation synchronized from `main` | `705c1fe` |
| **Implementation** | **`dc4c1c89036464ca95e7cd00455095056dd3ee2e`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The three assigned groups

| Assigned | State |
|---|---|
| Separate locale-segment normalization from the Page-token case policy; test the three combinations; preserve exact NFC unlisted tokens; decide the canonical-locale correction without leaking a Location; keep ledger and resolver in agreement | **done** — one shared rule, 12 assertions, 3 mutations |
| Distinguish an encoded percent that yields a second escape from ordinary unmatched text; refuse `%252F`, `%255C`, double-encoded traversal; review query/fragment, directional marks, bounds, round trips; saved preference must be a full Site locale | **done** — 6 refusals, 8 not-found forms, 3 round trips, 2 mutations |
| Begin the smallest coherent sealed Markdown/HTML Page delivery preparation, or report the concrete gaps instead of inventing rendering | **done, bounded** — one typed record, 4 cases, 4 mutations, gaps in §8 |

## 3. Locale normalization is now independent of the Page-token case rule

The two rules were previously fused: a case-sensitive claim was compared exactly, so `/EN-001/terms` was not
a route at all. They are now separate, and the locale segment is the one thing a Page token never governs.

| Request | Target claim | Before | Now |
|---|---|---|---|
| `/EN-001/terms` | `terms`, sensitive, `/en-001/terms` | 404 | **308 → `/en-001/terms`** |
| `/En-001/terms` | same | 404 | **308** |
| `/en-001/Terms` | same | 404 | 404 — the Page token is exact |
| `/en-001/TERMS` | same | 404 | 404 |
| `/EN-001/Terms` | same | 404 | 404 — only the locale normalized |
| `/EN-001/priv%C3%A9` | `privé`, unlisted, exact | 404 | **200, served, no `Location`** |
| `/EN-001/PRIV%C3%89` | same | 404 | 404 — the Page token is exact |
| `/SHOP` | entry `shop` (no locale segment) | 302 | 302 — the entry's own fold rule, not a locale rule |

* The **canonical spelling is the lowercase canonical full tag**, and the accepted literal preflight already
  requires it: an authored `/de-DE/legal` is refused at integration, which the new case asserts. So no valid
  claim is ever rewritten by this normalization, and the resolver's normalization applies only to a request.
* **The unlisted decision is explicit**: a locale-only variant of an unlisted claim is *served* at the request's
  own spelling. Correcting it would emit the unlisted canonical URL as a `Location`, which is the discovery the
  contract forbids — and an earlier `stable` 308 there was the defect, not a convenience.
* **Ledger and resolver agree by construction.** `RouteClaimV1::locale_segment_index()` is `None` for a
  locale-less entry, a Page entry claim and a base region, and `locale_normalised_path()` is derived from the
  same `locale_normalised_path` free function the resolver calls. The ledger's *exact* collision key is that
  normalized path, so two claims differing only in locale case collide there for exactly the reason the resolver
  would otherwise match both.

## 4. Ambiguous double encoding is refused, and literal text is not

`%252F` used to decode once to the four characters `%2F` and then be treated as ordinary unmatched text — a
`404`. That is the wrong outcome: a second decoder *would* read a separator there, so two decoders disagree
about what the request names. The boundary now refuses it before matching.

| Request | Before | Now |
|---|---|---|
| `/en-001%252Fhome` | 404 `no-route` | **400 `ambiguous-encoded-escape`** |
| `/en-001%255Chome` | 404 | **400 `ambiguous-encoded-escape`** |
| `/%252E%252E` (double-encoded traversal) | 404 | **400 `ambiguous-encoded-escape`** |
| `/%2525` | 404 | **400 `ambiguous-encoded-escape`** |
| `/100%25`, `/a%25z`, `/en-001/ho%252` | 404 | 404 — a percent that is not an escape is text |
| `/en-001/home?x=1`, `/en-001/home#top` | decoded as a path | **400 `path-not-separated-from-query-or-fragment`** |

The distinction is the point: **an escape left inside the decoded text can only come from a second encoding**,
so it is refused, while a bare `%` that does not begin two hexadecimal digits is ordinary text and stays a
not-found. An incomplete escape (`%`, `%4`) never reaches matching at all — it is refused at the wire level, as
before. Every canonical URL the boundary emits was also re-resolved and asserted to be a **fixed point**
(`200`, same location) for a plain route, a percent-encoded non-ASCII route and a sensitive route, so no
correction can loop.

## 5. A saved preference is a full Site locale; only a browser is mapped

The defect was concrete: `select_site_locale` applied the Site's declared mapping table to the *saved*
preference, so a stored `de` silently became `de-DE`. The mapping exists to translate the bare language tags a
browser sends, and nothing else.

| Input | Rung | Result on `/legal` |
|---|---|---|
| `Accept-Language: de` | browser, mapped | `302 → /de-de/legal` |
| saved `de` | saved, **not** mapped | `302 → /en-001/legal` — no full locale, so the default |
| saved `de-DE`, `de-de`, `DE-DE` | saved, full tag | `302 → /de-de/legal` |
| saved `es-ES` | saved, unsupported | `302 → /en-001/legal` |
| saved `de-DE` + `Accept-Language: fr` | saved wins | `302 → /de-de/legal` |

A saved preference is still never a `Vary` field and still makes the answer unshareable, so §3 of the R31
report continues to hold unchanged.

## 6. Sealed Page delivery preparation — what it is

`prepare_sealed_page_delivery_v1` binds four things into one immutable, content-addressed record:

| Input | Source |
|---|---|
| one sealed revision digest | the integrated snapshot's own `source_digest()`, checked for canonical lowercase hex |
| one **served** resolution | `RequestResolutionV1` — a representation with its canonical URL and visibility |
| one deterministically selected member | the accepted JSON-first selection over declared candidates and supplied observations |
| one preflighted body | the accepted `preflight_selected_body`, copied into an inert owned candidate |

The record carries the media type of the **source** member (`text/markdown; charset=utf-8` or
`application/json; charset=utf-8`, never `text/html`), the resolver's `CacheIntentV1` **unchanged** so a delivery
step cannot invent shareability, and a SHA-256 digest framed with explicit lengths over profile, revision,
owner, canonical URL, member, media type, cache policy and body. It renders nothing, writes nothing, creates no
route, exposes no writer, and reports `false` for serving authority, publication authority and "is a rendered
response". Its `Debug` form redacts the URL and the body.

Four cases (`n144_01..04`) prove: the binding and redaction; JSON wins and Markdown requires a reported-absent
JSON (with redundant Markdown body bytes refused); every refusal is whole (redirect, refusal, unlisted,
non-canonical revision, absent member, empty body, byte-order mark, non-JSON body) and names only a token; and
the digest changes with the body, the revision and the target, and is stable for identical inputs.


## 7. Ten mutations, each load-bearing

| Defect re-introduced | Result |
|---|---|
| the locale segment is compared case-sensitively | `n143_01 … FAILED` |
| every claim is treated as having a locale segment (Page token stops being exact) | `n143_01 … FAILED` |
| an unlisted locale-only variant is corrected with a redirect | `n143_01 … FAILED` |
| a double encoding is accepted instead of refused | `n141_09 … FAILED` |
| a query or fragment is decoded as part of the path | `n141_09 … FAILED` |
| a saved preference is translated by the declared browser mapping | `n143_02 … FAILED` |
| an unlisted representation is prepared for public delivery | `n144_03 … FAILED` |
| any text is accepted as a revision digest | `n144_03 … FAILED` |
| the delivery digest stops binding the body | `n144_04 … FAILED` |
| the delivery digest stops binding the revision | `n144_04 … FAILED` |

## 8. What the next increment needs, stated concretely

The delivery record is the honest maximum for this run. A **served** Page needs three things this repository
does not yet have accepted, and inventing any of them would be the placeholder work the work order forbids:

1. **A presentation profile and renderer (R05).** There is no accepted Markdown profile, no HTML structural
   contract, no `Maud` view and no sanitization of rendered output for Page bodies. A renderer written now would
   define, by assertion, the very profile that stage owns. The record therefore carries the *source* media type
   and never claims `text/html`.
2. **The effective public projection of a Page's own facts (R04.C/D).** Properties, graphics, navigation and
   the dictionary/theme inputs are projected per owner in the accepted property and graphic contracts, but no
   accepted contract composes them into a page-level projection, and the graphic package is explicitly
   unpublished. Composing them here would invent the composition order and the suppression rules.
3. **A transport adapter.** Status lines, headers, `Vary` as an actual header field, conditional requests and a
   body writer belong to an optional delivery adapter (`Axum` or compatible). None exists, and the resolver and
   this record both remain transport-neutral by design, with `is_http_response()` and the authority constants
   pinned `false`.

The technically grounded next boundary is therefore: **`R33` — an accepted Page presentation profile plus the
page-level public projection composition**, after which the delivery record can gain a rendered byte payload and
a transport adapter can render it. Until then this record is the correct unit of evidence: it proves exactly
which bytes, for which representation, at which revision, with which cache intent, and nothing about how they
would look on a wire.

## 9. Two-host verification

Technical run **`46824332731`** at `dc4c1c8`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143265546900` | success |
| `verify (windows-2025)` | `143265547240` | success |
| `avif-reference-oracle` | `143265547422` | success |

Both hosts: deny 9, format 15, strict lint 16, workspace tests 17, N134 51/53, N135 52/54, real-tree
architecture 58/59, Ubuntu byte-identical release 68.

## 10. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -D
warnings` clean; release build success; `check-architecture` **legal** `packages=4 targets=47 files=99
edges=198` — two new files and one new test target, and **edges unchanged**, so the new module adds no
dependency.

Focused suites: `request_resolution` **13 passed** (was 11), `page_delivery_preparation` **4** (new),
`host_conformance` **7**, `bidi_conformance` **8**, `confusables` **15**, `unicode_conformance` **13**,
`route_ledger` **9**, `site_addressing` **11**, `publication_manifest` **29**, `source_body_preflight` **18**.

A local `--no-fail-fast` workspace run still fails only in the suites that require the R03 fixture filesystems
(`SOLO_TEST_SOURCE_FS_ROOT`, `SOLO_TEST_UNSUPPORTED_FS_ROOT`); `/tmp` here is tmpfs and no source in those
modules was touched. CI supplies those fixtures and passes them on both hosts.


## 11. Changed paths

**`1fa2ad2..dc4c1c8`** — `crates/solo-adapters/src/manifest_route_ledger.rs` (locale segment index, the shared
`locale_normalised_path`, locale-normalized exact collision key),
`crates/solo-adapters/src/manifest_request_resolution.rs` (locale-aware matching, unlisted locale-variant serve,
ambiguous escape and query/fragment refusals, saved preference no longer mapped),
`crates/solo-adapters/src/page_delivery_preparation.rs` (**new**: the sealed delivery record),
`crates/solo-adapters/src/lib.rs` (module and re-exports),
`crates/solo-adapters/tests/request_resolution.rs` (13 cases), `crates/solo-adapters/tests/page_delivery_preparation.rs`
(**new**, 4 cases). **`main`** — this report.

## 12. Outcome facts

```text
resolver_profile=transport-neutral-request-resolution-v1
page_delivery_profile=sealed-page-delivery-preparation-v1
resolver_cases=13
page_delivery_cases=4
statuses_asserted=200,302,308,400,404,405,421
refusal_kinds=17
locale_segment_rule=bcp47-ascii-case-insensitive
locale_canonical_spelling=lowercase-canonical-full-tag
locale_normalisation_scope=localized-routes-only
entry_path_locale_normalised=false
base_prefix_locale_normalised=false
ledger_locale_key=shared-with-resolver
unlisted_locale_variant=served
unlisted_locale_redirect=false
authored_uppercase_locale=refused-at-preflight
decode_faults_asserted=17
ambiguous_double_encoding=refused
literal_percent=not-found
query_or_fragment_in_path=refused
not_found_forms_asserted=8
canonical_round_trip=200
saved_preference=full-site-locale-only
browser_preference=declared-mapping
delivery_members=json,markdown
delivery_json_first=true
delivery_renders=false
delivery_media_type=source-member
delivery_digest=sha256-length-framed
delivery_serving_authority=false
delivery_publication_authority=false
delivery_unlisted=refused
delivery_revision_checked=true
new_dependencies=0
architecture_edges=198
markdown_profile_accepted=false
page_projection_accepted=false
transport_adapter=false
http_listener=false
publication_authority=false
release_authority=false
deployment_authority=false
r04b_open=true
r04c_open=true
r04d_open=true
r03c_open=true
stage03_open=true
```

