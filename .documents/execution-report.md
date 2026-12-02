# Execution report

**Work item:** the current wip-plan — request resolution, locale negotiation and canonical route outcomes.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R30-PURE-REQUEST-RESOLUTION-AND-BOUNDED-DIAGNOSTIC-SPELLINGS-V1
supersedes=R29-IDNA-WPT-CONFORMANCE-AND-BOUNDED-DIAGNOSTIC-SPELLINGS-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `fedfb6625f161d2cc9b311fa5e8c5f7478329814` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `c97f781` (documentation synchronized from `main`) |
| **Implementation** | **`58cc20d16ad5806bdba97db164dd309e7ba19764`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The four assigned outcomes

| Assigned | State |
|---|---|
| Pure transport-neutral request resolver over one digest-bound snapshot | **done** — `manifest_request_resolution.rs`, 9 cases |
| Canonical URLs, statuses, locale selection, cache/Vary intent | **done** — every status asserted, no HTTP rendering |
| WPT `urltestdata.json` authority evidence, IPv4/IPv6, license and digest | **done** — 108 applicable cases, 0 discrepancies |
| Correct the misleading diagnostic documentation and audit the residual | **done** — and the audit found a **real missed lookalike** |

## 3. What the resolver is

`RequestResolverV1::new(&IntegratedSiteSnapshotV1)` builds its own route ledger from the snapshot, so a
resolver cannot exist whose claims came from another revision; `resolve` is total. The module writes no
file, opens no socket, resolves no DNS name, reads no cookie store and mutates no global, and every
authority claim on the result is a constant `false`.

Order is observable and deliberate:

1. **authority** — the adapter's, canonicalized through the same pinned profile every authored base goes
   through. A host that cannot be canonicalized is **400**; a valid origin no binding claims is **421**,
   never a default-Site fallback. There is no API that accepts `Host`, `X-Forwarded-Host` or `Forwarded`.
2. **method** — `GET`/`HEAD` only, **405** before any path work, so an unsupported method learns nothing
   about the path. An unknown origin is still refused 421 first.
3. **the decoding boundary** — percent-decoded **exactly once**, then UTF-8 validated.
4. **matching** — segment-boundary prefix, then the accepted route keys.

### The decoding boundary, stated as a split rather than a taste

| Input | Outcome |
|---|---|
| `%zz`, `%4`, `%` | 400 `malformed-percent-encoding` |
| `%FF` | 400 `invalid-utf8` |
| `%2F`, `%2f`, `%5C` | 400 `encoded-delimiter` |
| `\` | 400 `backslash-forbidden` |
| `.`, `..`, `.%2E` | 400 `dot-segment-forbidden` |
| `%00`, decoded C0/C1/DEL, `BN`/`LRE`/`RLE`/`LRO`/`RLO`/`PDF`/`LRI`/`RLI`/`FSI`/`PDI` | 400 `control-character` |
| 20 segments | 400 `path-too-long` |
| `en-001/home` (no leading `/`) | 400 `path-not-absolute` |
| `/a+b`, `/ho%20me`, `/home/`, `//`, `%252F` | **404** — well formed, not a route |

`%252F` decodes once to the literal text `%2F` and is never re-read as a separator: exactly one decoding
boundary, proven by that case. The control and format classes come from the **pinned** bidi data, not from
a handwritten table, so no Unicode list is transcribed here.

## 4. Outcomes are typed, not rendered

| Status | When |
|---|---|
| **200** | the request is the representation's canonical address |
| **308** | a stable correction: another origin (alias base), a declared alias route, or a spelling that is not the canonical one |
| **302** | a preference-dependent destination: a base entry, a locale-less Page entry, or a fallback |
| **400/404/405/421** | malformed, missing, unsupported method, unbound authority |

Canonical URLs are built from the **bound canonical base** and the representation's own accepted route,
with the prefix applied exactly once and deterministic uppercase UTF-8 percent encoding — `/fr-001/actualités`
becomes `/fr-001/actualit%C3%A9s`.

**Locale is negotiated separately from matching.** A canonical full-locale URL never consults a preference.
Only a locale-less Page entry does, and only through the authored rungs: saved preference, then ordered
`Accept-Language` tags resolved exactly or through the Site's **declared** table, then the Page's declared
missing-translation policy. `fr-FR` does not select `fr-001`; nothing is inferred from a tag's shape, from
geography, from a sibling Site or from another Page. A `strict` Page reports 404 for an unsupported
preference but still serves its default when no preference was expressed — the policy governs a *missing*
translation, not the absence of one.

**Unlisted content stays unadvertised.** It answers its own exact path and nothing else: never an entry
target, never a preference candidate, never a redirect destination, never a case variant.

**Cache/Vary intent** names the inputs actually consulted: a served route varies on authority and path
only, a saved preference makes the answer unshareable, an `Accept-Language` field adds that field, and a
refusal varies on what it consulted before it refused.

## 5. The diagnostic policy was wrong, and the audit found a missed lookalike

R29 claimed that a fold key "is a string no authored spelling of the route can be", and dropped it from the
diagnostic pass. **That was wrong.** Full default folding maps a final sigma to the ordinary sigma and
expands `ß` to `ss`, and the accepted matcher compares fold keys — so `/strasse` genuinely *does* reach an
insensitive `/STRAßE`. Dropping the fold form did not remove an invented spelling; it removed a reachable
one.

Both statements are kept, because the two facts are different:

* **root lowercase** is what a canonical URL uses. It maps a capital sigma to the ordinary `σ` and leaves an
  existing `ς` alone, so it can itself *produce* a final sigma (`ΟΔΟΣ` → `οδος`).
* **full fold** maps a final sigma to the ordinary `σ` and expands `ß` to `ss`, which is exactly why it is
  the collision key and why `/strasse` reaches `/STRAßE`.

The policy is now: **authored + canonical + fold for claims the router compares insensitively, and the
authored spelling alone for as exact-only claim.** The fold form is not decoration — the audit produced a
pair that *only* the fold form detects:

| Claim A | Claim B | Found by |
|---|---|---|
| `/STRAßE` (insensitive) | `/strаsse` (Cyrillic `а`) | **fold only** — authored `/STRAßE` and canonical `/straße` both miss it |
| `/STRAßE` (insensitive) | `/strаße` (Cyrillic `а`) | canonical *and* fold |
| `/STRAßE` (**sensitive**) | `/strаsse` | **nothing** — and that is correct |

The third row is the defect R29 fixed and this run preserves: a case-sensitive claim is reachable by its
exact spelling alone, so the fold form must not create a finding for it, or a false cross-visibility
refusal. Both directions are asserted, and both are shown load-bearing by mutation.

### Residual limitation, stated before publication

The set is **bounded, not exhaustive**. It does not enumerate the other case variants of those three forms
(`/STRASSE`, `/StrAsSe`), any spelling outside them, or the visual consequences of arbitrary bidi or
combining material. A lookalike that exists only in an uncounted variant is therefore not detected. Two
claims can never be *reached* by one spelling — the collision key refuses that at ledger build — so this is
a residual **detection** gap on an accepted, still-refused-by-collision design, not an ambiguity the router
can serve.

The reserved-namespace check is unchanged and remains deliberately conservative: it is a detection rule
that refuses on suspicion, not a claim about reachability.

## 6. WPT authority evidence

`url/resources/urltestdata.json` at WPT commit **`d29e99bec8fbf722fda01122834433e967427c6d`**
(2026-11-27), 234 507 bytes, SHA-256 `24b83b7d…d7bd4bef`, vendored unmodified with the BSD 3-Clause notice
in `tests/data/idna/README.md`.

It is the **URL parser's** corpus, so only the authority-only subset is applicable: an absolute `http`/`https`
URL with no credentials, no query, no fragment, no percent escape in the authority, an empty path and a port
that is not itself under test. Every excluded family is counted rather than skipped:

| Excluded | Count |
|---|---|
| relative input (base not null) | 342 |
| non-declared scheme | 308 |
| not an authority (path, query, fragment, separator) | 52 |
| percent-encoded authority (decoded by the adapter, not here) | 76 |
| credentials (a different boundary) | 24 |
| tab/newline preprocessing (removed by the URL standard) | 3 |
| port under test (`http://foo:-80/` fails on the port) | 2 |
| reader note | 118 |

| Applicable outcome | Count |
|---|---|
| accepted with exactly the expected host | 10 |
| expected failure, refused | 82 |
| refused for the browser-numeric rule | 5 |
| refused for strict LDH (`STD3`) | 1 |
| refused for the trailing root dot | 3 |
| refused where **UTS #46 itself** refuses (`xn--` labels) | 7 |
| discrepant | **0** |

IPv4 abbreviations, integer and hex forms and bracketed IPv6 all land in those classifications, and the
bracketed IPv6 serialization agrees with the browser output for every applicable case — there is no
mapped-IPv6 spelling difference to report. The accepted `IdnaTestV2.txt` (6 394 rows) and `toascii.json`
(87 cases) results are unchanged.


## 7. Every change is shown load-bearing

| Defect re-introduced | Result |
|---|---|
| an unknown authority falls back to a bound Site | `n141_03 … FAILED` |
| the decoded path is decoded a second time (`%252F` becomes a separator) | `n141_09 … FAILED` |
| the saved preference is dropped from the ladder | `n141_04 … FAILED` |
| an unlisted representation becomes a preference candidate | `n141_05 … FAILED` |
| the canonical URL applies the Site prefix twice | `n141_07 … FAILED` |
| an insensitive hit never reports a spelling correction | `n141_02 … FAILED` |
| the fold spelling is dropped from the diagnostic set | `n138_14 … FAILED` |

## 8. Two-host verification

Technical run **`46812344592`** at `58cc20d`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143225440658` | success |
| `verify (windows-2025)` | `143225440270` | success |
| `avif-reference-oracle` | `143225440680` | success |

Both hosts: deny 9, format 15, strict lint 16, workspace tests 17 — now carrying the resolver suite and the
234 KB `urltestdata.json` — N134 51/53, N135 52/54, real-tree architecture 58/59, Ubuntu reproducible
release 68. The new vendored corpus passed on Windows first time under the `-text` rule.

## 9. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -D
warnings` clean; `request_resolution` **9 passed**, `host_conformance` **6**, `bidi_conformance` **8**,
`confusables` **15**, `unicode_conformance` **13**, `route_ledger` **9**, `site_addressing` **11**,
`publication_manifest` **29**; `check-architecture` **legal** `packages=4 targets=46 files=97 edges=198`
(**edges unchanged**, no new dependency); release build success; `cargo-deny 0.20.2`
advisories/bans/licenses/sources ok; both Linux route gates extracted from the workflow and run unmodified:
N134 and N135 `authentic=accepted mutation=rejected`, exit 0.

Five `source_read_native::snapshot_proofs` cases fail **locally only** and are unrelated: they require the
`R03` snapshot fixture filesystem environment variable, and this shell's `/tmp` is tmpfs, which has no
reflink. CI provides a reflink-capable fixture filesystem and those five passed on both hosts in this run
and in the previous one; no source file in that module was touched.

## 10. Changed paths

**`c97f781..58cc20d`** — added `crates/solo-adapters/src/manifest_request_resolution.rs`,
`crates/solo-adapters/tests/request_resolution.rs`,
`crates/solo-adapters/tests/data/idna/urltestdata.json`; edited `manifest_route_ledger.rs` (the bounded
spelling set and its corrected documentation), `manifest_site_snapshot.rs` (the `candidate()` accessor the
locale policy needs, from the same bytes), `lib.rs`, the IDNA corpus README (commit pin, digest, BSD
notice), and `host_conformance.rs` (the authority-only WPT case). **`main`** — this report.

## 11. What is still not done, stated plainly

* **No HTTP listener, no rendering, no activation, no publication, no deployment.** The resolver returns a
  typed status, a location and cache intent; a caller renders them. `is_http_response()` is a constant
  `false`.
* **A resolver is rebuilt per snapshot, not cached.** Building the ledger per resolver is intentional here
  and would be the wrong shape for a hot path; a serving process would hold one resolver per resolved
  revision. Nothing in this increment measures or caches that.
* **`Vary` is intent, not a header.** It names the inputs consulted; it does not decide the caller's cache
  policy.
* **No geographic, sibling, variant or extension-based locale handling exists**, by design. Only the
  declared mapping table and the declared missing-translation policy are consulted.
* **The diagnostic spelling set is bounded**, as stated in §5, and that remains a detection limitation.
* Still absent by charter: request matching beyond routes, redirect chains, canonical-URL emission to
  clients, sitemaps, assets, and any provider setup.

## 12. Outcome facts

```text
resolver_profile=transport-neutral-request-resolution-v1
resolver_cases=9
statuses_asserted=200,302,308,400,404,405,421
refusal_kinds=15
decode_faults_asserted=13
not_found_forms_asserted=6
locale_sources=explicit-url,saved-preference,accept-language-exact,accept-language-mapped,site-default,missing-translation-locale
cross_page_fallback=false
cross_site_fallback=false
language_prefix_inference=false
unlisted_reachable_exactly=true
unlisted_selectable=false
cache_vary_inputs=authority,path,accept-language,saved-preference
diagnostic_spellings_insensitive=exact,canonical,fold
diagnostic_spellings_exact_only=exact
fold_only_lookalike_found=true
exact_only_false_finding_removed=true
reserved_namespace_policy=unchanged-conservative
urltestdata_commit=d29e99bec8fbf722fda01122834433e967427c6d
urltestdata_bytes=234507
urltestdata_sha256=24b83b7d2f1b29d041822c8b055c94f961caa7a284eaf019d0d5e040d7bd4bef
url_authority_cases=108
url_authority_accepted=10
url_authority_refused_expected=82
url_authority_refused_declared=9
url_authority_refused_profile=7
url_authority_discrepant=0
url_excluded_relative=342
url_excluded_non_declared_scheme=308
url_excluded_not_an_authority=52
url_excluded_percent_encoded=76
url_excluded_credentials=24
url_excluded_tab_or_newline=3
url_excluded_port_under_test=2
idna_cases=6394
idna_discrepant=0
toascii_cases=87
toascii_discrepant=0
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

