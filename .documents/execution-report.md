# Execution report

**Work item:** R84 — authoritative origin through assembly, and a real non-HTTPS candidate projected, stored and reloaded.

```text
status=NON_HTTPS_CANDIDATE_PROJECTION_VERIFIED_BOTH_HOSTS
start_revision=e42fb25
verified_head=86d0962
verified_run=47512291067
assemble_https_reconstruction=deleted
page_origin=split_from_address_keeping_authored_scheme
site_base=validated_base_prefix_not_locale_inference
request=typed_base_scheme_host_port_plus_claim_path
https_reconstruction=none_on_the_artifact_path
fixture_bases=parameterised
r84_01=ok_on_both_hosts
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47512291067`** at `86d0962`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `e42fb25363537c0d1c00710e68973c8e790391ae` (verified R83) |
| Authored origin through assembly, typed prefix, HTTP candidate evidence | `86d0962` (**verified**) |
| `main` documentation synchronised at the start | `8225d1d` |

## 2. The last HTTPS reconstruction is gone, and the prefix is consumed directly

Two production changes, both on the real artifact path:

- **`assemble` no longer synthesises an origin.** It used to take `canonical_url.split_once("//")`, keep only the
  authority and write `format!("https://{authority}")`, so every stored media-route expectation was an HTTPS URL no matter
  what the manifest authored. It now splits `scheme://authority` **once** and keeps the scheme the address states
  (`page_origin_v1`), refusing a scheme that is neither `http` nor `https`, an empty authority and credentials. An `http`
  Page with a non-default port therefore keeps `http` and its port, and an IPv6 literal keeps its brackets.
- **The qualified Site base is the validated prefix, not an inference.** `from_candidate` used to take the claim's
  segments up to the locale index; it now takes `claim.base().prefix()` from the typed address, so a base with a prefix
  records it exactly once and no locale-index arithmetic can drop or duplicate it. An origin-root Site still records `""`.

R83's typed request construction and the upfront manifest-digest guard are unchanged: the request carries the base's own
scheme, canonical host text and effective port, with the claim's canonical path handed to the resolver's own encoder.

## 3. Executed evidence: a real `http` origin on port 8080, governed media, store and reload

`r84_01_a_non_https_candidate_projects_stores_and_reloads_exact_addresses` — printed `... ok` **twice** in the verified
run, once per host. It runs the production path with no shortcuts: the two-Site fixture now takes both canonical bases as
parameters, and this case states `http://example.org:8080` and `http://secondary.example.org:8080/s`, so nothing can pass
by assuming HTTPS. The case asserts, all values derived outside the artefact:

- both canonical Page URLs exactly — `http://example.org:8080/en-001/home` and
  `http://secondary.example.org:8080/s/en-001/home-secondary`;
- the prefixed Page's site base is `/s`, carried directly from the typed prefix;
- the one shared payload's **two** emitted media URLs, each under its own Page's origin and base
  (`{base}{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{key}`), and that each Page's bytes reference its own exact URL;
- the payload bytes are exactly the authored bytes;
- after `store` and `load_expected` with the authored Markdown and PNG deleted: both URLs, the `/s` base, the reloaded
  record's emitted media URL and the reloaded payload bytes, all identical.

Also green twice in the same run: `r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted` (the
accepted HTTPS regression, which now flows through the new origin split and typed prefix). Locally,
`cargo test -p solo-adapters --lib artefact` — **25 passed, 0 failed**; `cargo build`, `fmt --check` and
`clippy -D warnings` clean.

**Disclosure.** The first attempt of this run (`86d0962`) failed only on
`media_worker_host_smoke::n102::n102_02_parent_environment_is_excluded` in the Windows job — a case unrelated to this work
that printed both `... ok` and `FAILED` within that same run, i.e. it is order- or parallelism-sensitive. The failed jobs
were re-run unchanged and the run is now fully green; `r84_01` was `ok` in both attempts. The governed package gate cannot
run on this workstation at all (`catalogue-unavailable: Unsupported` for `Catalogue::load()`), including for the
pre-existing `r71_01`, so hosted CI is the only host that executes it.

## 4. Unmet acceptance criteria

1. **The remaining addressing variety is still unrendered.** IPv6, Unicode, sensitive spellings, aliases, N135_11 repeated
   local IDs and disjoint bases are supported by the typed base and the resolver but no fixture authors them, so they are
   not proven by an actual projection. Only the non-HTTPS + non-default-port case is executed.
2. **The independent required inventory is not built.** `assemble` still validates the required set from the pages it is
   handed rather than from an independently derived owner + canonical URL + visibility + origin/base inventory compared
   against the renderer, and there is still no stable typed token per representation.
3. **Dedicated negative cases are missing**: a mismatched ledger/candidate revision and a wrong expected inventory are
   guarded in code (R83) but only the latter has a case (`r71_01`); the revision refusal has none of its own.
4. **Artifact safety limits are unchanged**: listing limits are not derived from each host's legal maximum generated
   filename; per-file, count and aggregate limits are not all enforced both before creation and before transfer; there is
   no final bounded consistency pass; expected-digest precedence, duplicate profile/header with a matching expected digest,
   and the strict framing/key/digest/MIME/owner/route/visibility grammar are open.
5. **Native boundary items are unchanged**: the collision/unsafe-path distinction is still only half executed (occupied
   root refused as `ForeignRecord`/`root-exists`; no absent-parent case), no ancestor-link, hard-link, cross-device, FIFO or
   Windows-reparse negative is executed, and the Linux `mkdir`-then-open identity boundary remains non-atomic with no
   stronger claim.
6. **Unchanged product obligations**: mixed catalogue deletion, independent candidate bytes/MIME/length/digest/geometry/
   allocation/count/pin checks, `candidate.shared_allocation`, `media_path`/`route.emitted` exact lookups beyond the media
   assertions above, unsupported unlisted/JSON refusal, private non-root coordinate collision, the reserved-grammar proof
   and the alias/public-unlisted separation.
7. No listener, activation, publication, deployment, release or merge exists, and none was attempted.
