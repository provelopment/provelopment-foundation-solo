# Execution report

**Work item:** R83 — projection through the manifest's own typed addressing; the artifact-local parser removed.

```text
status=TYPED_SITE_ADDRESSING_PROJECTION_BOTH_HOSTS
start_revision=6d35f33
verified_head=e42fb25
verified_run=47510158847
canonical_address_v1=deleted
canonical_scheme_v1=deleted
canonical_host_v1=deleted
parse_port_v1=deleted
artifact_encode_path=deleted
route_claim_base=validated_SiteBaseAddressV1
request=claim_base_scheme_host_port_plus_claim_path
resolver_route_encoding=only_encoder
https_reconstruction=none
manifest_revision=checked_before_any_projection
render_and_reload=r71_01_r72_01_r74_01_green_both_hosts
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47510158847`** at `e42fb25`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `6d35f33613977d46d9da9f8206bfda36d0b717a7` (verified R82) |
| Typed-base projection, local parser deleted, revision guard | `e42fb25` (**verified**) |
| `main` documentation synchronised at the start | `32e0f2d` |

Local gates before pushing: `cargo build -p solo-adapters` clean, `cargo test -p solo-adapters --lib artefact` — **25
passed, 0 failed**, `cargo fmt --check` clean, `cargo clippy --workspace --all-targets --all-features --locked --
-D warnings` clean.

## 2. The R82 artifact-local addressing is gone, and the manifest's typed base is the only authority

Deleted outright: `CanonicalAddressV1`, `CanonicalSchemeV1`, `canonical_host_v1`, `parse_port_v1`,
`CanonicalAddressV1::encode_path`, `HEX_DIGITS_V1`, and the three parser-level cases that only exercised them. There is no
second host parser, no second port parser and no second path encoder in the artifact.

In their place, `RouteClaimV1` carries the **validated** `SiteBaseAddressV1` the claim was bound to (scheme, canonical
host, effective port, prefix segments) — it is the same value `route_claim` already used to derive `origin_key()`, so the
ledger stores what the manifest validator accepted instead of a string a consumer must re-read. The production request is
now built by one function, `artefact_request_for_claim_v1`, which asks that base for its scheme, `host().text()` (brackets
kept for IPv6) and effective port, and passes the claim's canonical path unchanged:

```text
TrustedRequestV1::new(base.scheme(), base.host().text(), base.port(), Get, claim_path, None, None)
```

Consequences, all of them the point of the change:

- **No scheme is reconstructed.** The request carries the scheme the manifest authored, so an `http` base is no longer
  turned into an HTTPS request and `:80`/`:443` are no longer conflated.
- **No origin string is parsed.** The authority is the canonical host the validator produced, so case, IDNA, IPv6
  bracketing and port validity are decided once, in the validator, and never re-decided here.
- **No path is encoded twice.** The claim's canonical path is passed as stored and the resolver applies its own route
  encoding, which is now the only encoder in the path.
- **One manifest revision.** Before any claim is read, the ledger's manifest digest and the sealed candidate's digest are
  compared and a mismatch refuses with `revision:<ledger>:<seal>`, so a projection can never mix two manifest revisions.

The R81/R82 native write work is untouched: parent adopted once, exclusive relative root and media creation, create-new
relative writes, readback bounded to the declared length plus one, and facts re-read on the same handle after transfer.

## 3. Executed evidence: actual rendering through the resolver, and reload

The three integration cases that render through the resolver and then store and reload the artifact ran green **twice**,
once per host, in the verified run:

```text
test r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted ... ok
test r72_01_a_nonpreferred_required_page_that_cannot_render_refuses_the_whole_artefact ... ok
test r74_01_mixed_entity_and_platform_sources_are_deleted_and_the_artefact_still_reloads ... ok
```

`r71_01` renders a candidate-derived artifact, deletes the authored sources and reloads it; `r74_01` does the same across
mixed entity and platform sources; `r72_01` proves a required Page that cannot render refuses the whole artifact. All three
now flow through the typed base above, so the addressing change is proven on the production path rather than in isolation.
Also green twice in the same run: `a_payload_transfer_reads_through_the_retained_media_handle`,
`a_payload_longer_than_its_declared_length_is_refused` and `an_occupied_root_is_never_written_into`.

## 4. Unmet acceptance criteria

1. **Addressing variety is not yet rendered end to end.** HTTP with a non-default port, an IPv6 base, a Unicode prefix, a
   sensitive path, an alias and N135_11 repeated local IDs are supported by the typed base and the resolver, but no fixture
   manifest in this round authors them, so they are not proven by an actual projection. The parser cases that previously
   stood in for this were deleted rather than kept as a substitute — the gap is now visible instead of masked.
2. **The required-representation inventory is not independently derived before rendering.** The builder still walks the
   seal's representations and asks the ledger for the claim of each; the independent owner+canonical URL+visibility+
   qualified origin/base inventory, the stable typed tokens and the reverse exact-set comparison are not built.
3. **Artifact safety obligations remain open**: listing limits are still not derived from each host's legal maximum
   generated filename; per-file, count and aggregate limits are not all enforced both before creation and before transfer;
   there is no final bounded consistency pass; expected-digest precedence (re-digested tamper plus missing payload),
   duplicate-profile/header with a matching expected digest, and the strict framing/key/digest/MIME/owner/route/visibility
   grammar are unchanged.
4. **The collision/unsafe-path case is still only half executed**: an occupied root is refused as
   `ForeignRecord`/`root-exists`, but the absent-parent (`Io`) half has no case of its own. Ancestor-link, hard-link,
   cross-device, FIFO and Windows-reparse negatives remain unexecuted, and the Linux `mkdir`-then-open identity boundary is
   unchanged from R81 (not atomic, verified on the created handle afterwards, no stronger claim).
5. **Unchanged product obligations:** `media_path`/`route.emitted` exact lookups, ordered associations and source metadata,
   `candidate.shared_allocation`, mixed catalogue deletion, both URLs per payload, independent candidate bytes/MIME/
   length/digest/geometry/allocation/count/pin checks, unsupported unlisted/JSON refusal, private non-root coordinate
   collision, the reserved-grammar proof and the alias/public-unlisted separation.
6. No listener, activation, publication, deployment, release or merge exists, and none was attempted.
