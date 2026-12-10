# Execution report

**Work item:** R119 — the production shared validated authority/path correction: a payload address is composed from the
request facts the resolver validated, not from a second reading of the request.

```text
status=PRODUCTION CORRECTION DELIVERED AND TWO-HOST GREEN
head=86d37b5  run 48539822428 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=e31d0a2 (accepted SVG retention + coordinate refusals); docs from main b95ab6a
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The defect, stated exactly

`respond_payload_v1` asked `resolver.resolve(request)` for a verdict and then **recomputed** the address itself:
`requested_address` re-canonicalised `request.host()` through `canonicalize_host_v1` and re-decoded `request.raw_path()`
through `canonical_request_path_v1`. Reusing a *verdict* is not reusing *facts*: two canonicalisations are two opinions,
and an address composed by the boundary could name a target the resolver never decided. The resolver had already done
both derivations once, and threw the results away.

## 2. The correction

- `ValidatedRequestFactsV1` (`manifest_request_resolution.rs`): the canonical `origin` and canonical encoded `path` a
  resolution validated, with `origin()`, `path()` and `address()`. Composed **from the origin key the resolver already
  built** for its binding lookup and from the segments its single decoding boundary already produced — it performs no
  canonicalisation and no decoding of its own.
- The facts are recorded in the resolver's own consult record at the one point where the authority and the target have
  both been validated (`consulted.validated = Some(...)`, immediately after `consulted.path = true`), and every answer
  constructor carries them (`refused_answer`, `stable_answer`, `preference_answer`), so a served page, a correction, a
  locale preference answer and a route-level refusal all name the same validated facts.
- `RequestResolutionV1::validated_request()` exposes them. `None` means "the authority or method was refused, so no
  address was ever validated" — the boundary then refuses rather than inventing one.
- `respond_payload_v1` now composes its lookup key **only** from `decision.validated_request()`. `requested_address`,
  `canonical_request_path_v1` and this module's `SiteAddressSchemeV1` import are gone: there is no second decoder, no
  second canonicaliser and no dead helper left behind. Clippy `-D warnings` over `solo-adapters` and `solo-cli`, all
  targets, is clean, which is what proves the old path no longer exists.

One decode, one canonicalisation, one address — produced by routing and consumed by delivery.

## 3. What the existing fixtures now prove through that path

The payload boundary fixture resolves against `PublicationArtefactV1::load_expected(&store_root, &inventory)`, i.e. a
genuine **store → reload** artefact, and asserts the replied `url()`, `mime()`, `bytes()` and `sha256()` against the
retained record. With the address now derived from validated facts, those assertions additionally prove that the address
routing validated **is** the address the reloaded artefact emits and serves — sealed output after store/reload, read
through the shared path rather than a parallel one. Also unchanged and still green through it: exact emitted address,
mixed-case `Host`, escaped spellings the decoder normalises, unbound authority, overlong target, escaped delimiter,
authority-before-method, and the accepted wrong-scheme/port coordinates.

## 4. Verification

```text
86d37b5 · crates/solo-adapters/src/manifest_request_resolution.rs, crates/solo-adapters/src/publication_artefact.rs
local: fmt --all clean · clippy -p solo-adapters -p solo-cli --all-targets -D warnings clean · --locked --offline
hosted: run 48539822428 — both jobs executed the whole governed suite, including every payload-boundary assertion
        through the shared validated-facts path (a `None` there would surface as a refusal, so the positive Media
        assertions are the evidence the facts are present and exact)
```

No accepted evidence was re-asserted as a new increment; the only test-facing change is the two assertion blocks accepted
at `e31d0a2`, and this commit's production edit.

## 5. Remaining, precisely

1. **Configured HTTP media delivery** — no fixture yet binds a Site to `http://` and *serves* a payload; the coordinate is
   proven refused when wrong and proven accepted only for `https`. This needs an http-bound snapshot fixture, not an
   assertion over the existing one.
2. **`r42_01` SVG geometry** — the exact geometry expectations the MCA names are not yet asserted at the sealed boundary;
   the accepted retention assertions use the approved-package fixture instead.
3. **Routing/discovery residue** — alias and locale-spelling corrections, locale status/cache/Vary/body bytes, exact
   Site-base location/status, unlisted alias refusal, disjoint non-root bindings, alias/entry exclusion in inventory and
   discovery.

## 6. State

Branch `solo-wo-118-avif-v4-r01` at `86d37b5`, unmerged, clean, two-host green. This report is the only change on `main`.
