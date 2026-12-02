# Execution report

**Work item:** R30 resolver acceptance corrections.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R31-REQUEST-RESOLUTION-ACCEPTANCE-CORRECTIONS-V1
supersedes=R30-PURE-REQUEST-RESOLUTION-AND-BOUNDED-DIAGNOSTIC-SPELLINGS-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `2689deb1c297c757cf83909aedd89ac429c773d8` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `58cc20d16ad5806bdba97db164dd309e7ba19764` |
| Documentation synchronized from `main` | `295b670` |
| **Implementation** | **`1fa2ad2cae59349761371c7ed9bca11640d2c151`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The five correction groups

| Assigned | State |
|---|---|
| Refuse unlisted on any alias base; exact unlisted keeps NFC + locale rules | **done** — 4 assertions, 2 mutations |
| Site-level locale first, then the Page; charter-valid fallback; HTTP q grammar | **done** — 2 stages, 10 q-grammar cases, 2 mutations |
| 302 never shared; stable corrections preference-independent; key vs `Vary`; no dead alias root | **done** — 3 facts separated, 3 mutations |
| One URI boundary review: L/R/AL marks, port zero, bounds, NFC, encoding | **done** — 6 marks, port zero, byte bound, 2 mutations |
| Keep the bounded diagnostic forms and residual; extend WPT with browser cases | **done** — policy unchanged, 10 measured browser cases |

## 3. Visibility: unlisted content can no longer be exposed

The defect was concrete: an unlisted canonical claim reached through an **alias base** produced a 308 whose
`Location` was the unlisted canonical URL — publishing exactly the address the visibility contract forbids
discovering. The refusal now happens **before** any redirect is constructed:

* alias base + unlisted claim → **404 `unlisted-not-advertised`**, with `location() == None` and no
  representation in the answer;
* the canonical base still serves it, because that *is* its authorized address;
* **exact** matching now normalises the request to NFC, so `prive%CC%81` (NFD) resolves the authored `privé`
  while `PRIV%C3%89` still does not — NFC equivalence is not a case variant, and case remains the Page
  token's rule, including for the locale segment (`/EN-001/TERMS` is a different path from `/en-001/terms`).

## 4. Locale: the Site decides first, and only then the Page

The defect was that a preference was resolved against the *Page*, so an unsupported tag looked like a
missing translation and a `strict` Page refused requests it should have served. The ladder is now two
stages:

1. **Site.** The saved full locale, then the ordered `Accept-Language` tags exactly or through the Site's
   declared mapping table, then the Site default — every rung resolved against the locales the **Site**
   declares anywhere.
2. **Page.** That locale is resolved against the selected Page's public representations. Only when the Page
   has none does its authored same-Page missing-translation policy decide, and a `locale` fallback may only
   name a locale the **Site** declares, so no fallback can leave the declared set.

| Request | Before | Now |
|---|---|---|
| `/docs` (`strict`, `en-001`) + `es-ES` | 404 — a manufactured missing translation | **302 → `/en-001/docs`** |
| `/docs` + `fr` (`fr-001` is a Site locale) | 404 | 404 — a real missing translation |
| `/legal` (`locale: de-DE`) + `es-ES` | `de-de/legal` | **`en-001/legal`** — the default exists |
| `/legal` + `fr` | `de-de/legal` | `de-de/legal` — the Page lacks the selected locale |
| `/` + `de-DE;q=0.9, fr;q=0.2` | `fr-001` — Page-first fallthrough | **`en-001`** — the Site selected `de-DE` first |

`Accept-Language` quality now follows the HTTP grammar rather than `f32::from_str`: `0` or `1`, a dot, at
most three digits, `1` only followed by zeros. `NaN`, `inf`, `1e9`, `2`, `1.1`, `01`, `0.0001`, `abc`, an
empty value and a bare `q` all **drop the entry** instead of being promoted to weight 1; `q=0` is a stated
rejection; ties are broken by authored order; and a field over 1 024 bytes or over 32 entries is *no
preference at all* — a junk header degrades to the default and never becomes a client error.

## 5. Cache: three facts that were one

`CacheIntentV1` used to publish `authority` and `path` as `Vary` fields — pseudo-headers that do not exist —
and to call a served representation "permanent". It now keeps three facts apart:

| Fact | Type | Content |
|---|---|---|
| the **key** | `cache_key()` | `authority`, `path` — what makes two requests the same resource |
| the **`Vary` fields** | `vary_headers()` | `Accept-Language` only, spelled as the header is |
| **shareability** | `is_shareable()` | policy, not observation |

* Every preference-dependent **302 is unshareable**, including the one that carried no preference and
  selected the Site default, because the *next* request may carry one.
* A **served representation claims no cache lifetime** (`is_permanent() == false`); only a stable correction
  is permanent.
* A saved preference **is not a header**: it never appears in `vary_headers()`, it sets
  `consulted_saved_preference()`, and it makes the answer unshareable.
* An **alias Page entry is corrected before negotiation**, so the 308 consults no header at all
  (`vary_headers()` empty, `consulted_saved_preference()` false) and cannot refuse because a preference
  selects nothing. The real chain is asserted hop by hop: alias entry **308** → canonical entry **302** →
  representation **200**, three different addresses, so it terminates.
* An **alias base root** is refused when the Site has no entry preference or its landing Page has no public
  representation, so no correction leads to a 404 (`has_public_landing` is a declared question, not a
  negotiation).

## 6. The URI boundary, reviewed against the charter

| Question | Answer now |
|---|---|
| Directional marks with `L`/`R`/`AL` classes | **refused** — LRM, RLM and ALM beside the `BN`, embedding, override and isolate classes; six marks asserted |
| Empty request target | the absolute form of `/`, i.e. the Site entry — documented and asserted |
| Port zero | **400 `malformed-authority`**, before the origin lookup |
| Bounded input | path bounded to 2 048 bytes *before* decoding; `Accept-Language` to 1 024 bytes / 32 entries |
| Locale normalisation vs Page case | NFC only, never case: `/EN-001/TERMS` and `/en-001/terms` are different; `%45N-001` is the same |
| Canonical spelling vs wire encoding | compared **decoded**, so `%6F` and `o` are one route and no redirect loop is possible; the emitted URL re-encodes deterministically (`actualités` → `%C3%A9`) |
| Unlisted redirects | refused before construction, so no `Location` can name one |
| Well-formed but unmatched | still **404**, never 400 — the split is encoding versus matching |
| Forwarded authority | still no API can supply one; the host is re-canonicalized, never trusted |

## 7. WPT authority evidence, extended with measured browser cases

The corpus subset is unchanged and still accepted (108 applicable cases, 0 discrepancies). Two questions it
could not answer are now decided by **independent cases measured in Chromium** against the live URL Standard
(`n140_07`, ten cases, four boundary rules):

| Authority | Browser | This boundary | Rule |
|---|---|---|---|
| `%65xample.org` | `example.org` | **refused** | adapter must normalize; a decoded host is never trusted, and no disallowed syntax is silently normalized |
| `example%2Eorg` | `example.org` | **refused** | same |
| `exa%2Fmple.org` | fails | refused | same |
| `[::ffff:127.0.0.1]` | `[::ffff:7f00:1]` | `[::ffff:127.0.0.1]` | published spelling |
| `[::ffff:7f00:1]` | `[::ffff:7f00:1]` | `[::ffff:127.0.0.1]` | published spelling |
| `[0:0:0:0:0:ffff:7f00:1]` | `[::ffff:7f00:1]` | `[::ffff:127.0.0.1]` | published spelling |
| `[::1]`, `[2001:db8::0:1]` | identical | identical | agrees with the browser |
| `example.org.`, `0x7f.1` | `example.org.`, `127.0.0.1` | **refused** | declared strictness, unchanged |

The mapped-IPv6 difference is **declared, not silent**: four spellings fold to **one** published text, that
text is stable under its own canonicalization, and the browser's hexadecimal rendering canonicalizes to it —
so two spellings of one address can never become two origins. The dotted form is what RFC 5952 §5
recommends; the browser's is hexadecimal. The residual is a *rendering* difference on one address class, not
an identity or acceptance difference, and it is reported rather than papered over.

## 8. Diagnostics: the bounded policy is preserved unchanged

Authored + canonical + fold for insensitive claims, authored alone for exact-only claims, with the residual
detection limitation exactly as R30 stated it: the other case variants of those three forms, any spelling
outside them, and arbitrary bidi or combining material are not enumerated. A fold-only lookalike is still
found (`n138_14`), an exact-only claim still creates no finding, and the reserved-namespace check is
untouched. No diagnostic policy was altered by this run.


## 9. Every correction is shown load-bearing

| Defect re-introduced | Result |
|---|---|
| an unlisted claim redirects through an alias base (Location leak) | `n141_06 … FAILED` |
| an alias Page entry negotiates before it corrects | `n142_01 … FAILED` |
| any `Accept-Language` tag is treated as a supported Site locale | `n141_05 … FAILED` |
| a preference-dependent 302 becomes shareable | `n141_08 … FAILED` |
| the cache key is published as `Vary` fields | `n141_08 … FAILED` |
| a parseable `q` value is promoted to weight 1 (`NaN`, `1e9`) | `n142_02 … FAILED` |
| the decoded segment is matched without its NFC spelling | `n141_02 … FAILED` |
| an alias base root redirects to a canonical base that answers nothing | `n141_07 … FAILED` |
| port zero is accepted as an origin | `n141_09 … FAILED` |
| the implicit directional marks pass the control check | `n141_09 … FAILED` |

## 10. Two-host verification

Technical run **`46818226553`** at `1fa2ad2`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143245111265` | success |
| `verify (windows-2025)` | `143245111041` | success |
| `avif-reference-oracle` | `143245111353` | success |

Both hosts: deny 9, format 15, strict lint 16, workspace tests 17, N134 51/53, N135 52/54, real-tree
architecture 58/59, Ubuntu byte-identical release 68.

## 11. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -D
warnings` clean; release build success; `check-architecture` **legal** `packages=4 targets=46 files=97
edges=198` (**edges unchanged**, no new dependency).

Focused suites: `request_resolution` **11 passed** (was 9), `host_conformance` **7** (was 6),
`bidi_conformance` **8**, `confusables` **15**, `unicode_conformance` **13**, `route_ledger` **9**,
`site_addressing` **11**, `publication_manifest` **29**.

A full local `--no-fail-fast` workspace run fails **only** in the suites that require the R03 fixture
filesystems (`SOLO_TEST_SOURCE_FS_ROOT`, `SOLO_TEST_UNSUPPORTED_FS_ROOT`): the reflink snapshot proofs, the
bootstrap CLI, the asset readers and the seed suite. This shell's `/tmp` is tmpfs, which has no reflink, and
no source file in those modules was touched. CI supplies those fixtures and passes them on both hosts.

## 12. Changed paths

**`58cc20d..1fa2ad2`** — `crates/solo-adapters/src/manifest_request_resolution.rs` (visibility, two-stage
locale, q grammar, cache intent, port zero, byte bound, directional marks, NFC, alias corrections),
`crates/solo-adapters/src/lib.rs` (the re-exported cache key and `Vary` types),
`crates/solo-adapters/tests/request_resolution.rs` (11 cases, four new behaviours, NFD and chain proofs),
`crates/solo-adapters/tests/host_conformance.rs` (`n140_07`, ten measured browser cases). **`main`** — this
report.

## 13. What is still not done, stated plainly

* **No HTTP listener, rendering, activation, publication or deployment.** The resolver returns a typed
  status, a location and cache intent; a caller renders them. `is_http_response()` is a constant `false`.
* **`Vary` is intent, not a header**, and the resolver still claims no cache lifetime for a served
  representation. It does not decide a caller's caching policy.
* **A resolver is rebuilt per snapshot, not cached.** Nothing here measures or caches that.
* **No geographic, sibling, variant or extension-based locale handling exists**, by design.
* **Mapped IPv6 renders in the RFC 5952 dotted form**, not the browser's hexadecimal one — declared,
  covered by measured cases, and identity-preserving.
* **The diagnostic spelling set remains bounded**, as in §8.
* Still absent by charter: request matching beyond routes, redirect chains longer than the entry correction,
  canonical-URL emission to clients, sitemaps, assets and any provider setup.

## 14. Outcome facts

```text
resolver_profile=transport-neutral-request-resolution-v1
resolver_cases=11
host_conformance_cases=7
statuses_asserted=200,302,308,400,404,405,421
refusal_kinds=15
decode_faults_asserted=13
not_found_forms_asserted=6
directional_marks_refused=6
port_zero=refused
path_byte_bound=2048
accept_language_byte_bound=1024
accept_language_entries=32
qvalue_grammar=0-or-1-dot-3-digits
qvalue_malformed_dropped=10
qvalue_zero=rejected
qvalue_ties=authored-order
locale_stage_one=site
locale_stage_two=page
unsupported_preference=continue-to-default
strict_page_unsupported_tag=served
locale_fallback=site-declared-only
cross_page_fallback=false
cross_site_fallback=false
language_prefix_inference=false
alias_entry_negotiates=false
alias_entry_vary_headers=0
alias_root_without_landing=refused
unlisted_alias_location_leak=false
unlisted_exact_nfc=true
unlisted_case_variant=false
cache_key=authority,path
vary_headers=accept-language
temporary_redirect_shareable=false
served_representation_permanent=false
saved_preference_is_header=false
chain=308,302,200
percent_encoded_authority=refused
mapped_ipv6_published=[::ffff:127.0.0.1]
mapped_ipv6_spellings_folded=3
browser_authority_cases=10
url_authority_cases=108
url_authority_discrepant=0
diagnostic_spellings_insensitive=exact,canonical,fold
diagnostic_spellings_exact_only=exact
new_dependencies=0
architecture_edges=198
http_listener=false
request_serving=false
publication_authority=false
public_route_authority=false
release_authority=false
deployment_authority=false
r04b_open=true
r04c_open=true
r04d_open=true
r03c_open=true
stage03_open=true
```

