# Execution report

**Work item:** R82 — resolver-owned canonical addressing, and a bounded write readback.

```text
status=CANONICAL_ADDRESSING_VALIDATED_BOTH_HOSTS
start_revision=2a29660
verified_head=6d35f33
verified_run=47507923568
split_origin_v1=deleted
scheme=stated_scheme_kept_http_80_https_443
authority=validated_lowercased_no_idna_no_userinfo
ipv6=bracketed_literal_with_own_port
port=explicit_port_used_zero_and_overflow_refused
path_encoding=single_escape_per_byte_hex_uppercased
write_readback=bounded_expected_plus_one
post_transfer_facts=rechecked_on_same_handle
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47507923568`** at `6d35f33`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `2a296609e52a14c2bbf2f8c8ebe8f44f4594184a` (verified R81) |
| Canonical address, bounded readback, accessor confinement | `6d35f33` (**verified**) |
| `main` documentation synchronised at the start | `d5aa14b` |

Executed locally before pushing: `cargo test -p solo-adapters --lib artefact` — **28 passed, 0 failed** (25 from R81 plus
the three canonical cases below); `cargo fmt --check` clean; `cargo clippy --workspace --all-targets --all-features
--locked -- -D warnings` clean. The same lib suite is green on both CI hosts.

## 2. Resolver-owned canonical addressing — `split_origin_v1` is gone

`from_candidate` no longer rebuilds a request by stripping a scheme and assuming 443. A claim's origin is parsed into
`CanonicalAddressV1 { scheme, authority, port }`, and the request carries exactly that:

- **The scheme is stated, not assumed.** `https` defaults to 443 and `http` to 80, so a plain-HTTP claim is no longer
  turned into an HTTPS request on a port it never named. A bare authority (`example.com`) is not an origin and is refused.
- **A stated port is the port used**; `:0` and anything past `u16` are refused.
- **IPv6 literals keep their brackets** (`[2001:db8::1]:8443`); an unclosed or malformed literal is refused.
- **Credentials, an embedded path, a trailing separator, an empty label, a leading or trailing hyphen, a non-ASCII host
  needing IDNA, a space and a backslash are refused rather than repaired.** Refusing an IDNA host is deliberate: the store
  will not guess a punycode form the claim did not state.
- **The path is encoded exactly once** (`CanonicalAddressV1::encode_path`): every byte outside the RFC 3986 path set
  becomes an upper-case triplet, so `/café/` requests `/caf%C3%A9/`; an existing well-formed escape is kept rather than
  escaped twice; a broken escape (`%zz`) and a relative path are refused.

Executed cases (`publication_artefact::artefact_tests`):

```text
a_canonical_origin_keeps_the_scheme_it_states
a_canonical_origin_handles_ipv6_and_refuses_what_it_cannot_encode
a_canonical_path_is_encoded_exactly_once
```

The first asserts `http` and `https` parse to different addresses with their own default ports, and that a bare
authority, `ftp://` and an empty authority are all `None`. The second asserts the bracketed literal and its port, the
default-port form, and nine refused spellings: credentials, a trailing slash, an embedded path, a space, an IDNA host, a
leading hyphen, a doubled dot, port 0 and port 70000. The third asserts pass-through, Unicode, one-space encoding, no
double escape, one hex case, and two refusals.

## 3. The create-new readback is bounded and the handle is asked again

`create_persistent_in` now reads back at most **expected length plus one** through the same handle
(`std::io::Read::by_ref(&mut file).take(ceiling)`), instead of reading to the end of whatever the file had become, and it
requires the readback to be exactly the declared bytes at exactly the declared length. It then reads the handle's facts a
second time and refuses with `Changed` unless they are identical to the facts taken before the transfer, so a rewrite or a
second link added in between is a refusal rather than a report about an object that no longer exists. The R81 guarantees
are preserved unchanged: parent adopted once, exclusive relative root and media creation, create-new relative writes, and
verification on the handle that wrote the bytes.

## 4. Unmet acceptance criteria

1. **The unsafe-path half of the collision distinction is not executed as its own case.** An occupied root is refused as
   `ForeignRecord`/`root-exists` by the existing cases, but no case yet exercises a root whose parent is absent (expected
   `Io`/`adopt-parent:...`). The path exists and is reached in other fixtures; it is not claimed as proven here.
2. **Listing limits are not yet derived from the legal maximum generated filename on either host**, and the cumulative
   multi-buffer excess case is not yet written. The Windows budget is cumulative per listing (R81), but its constant is
   still 64 KiB.
3. **Store/load symmetry limits are incomplete**: per-file, count and aggregate limits are not all enforced both before
   creation and before content transfer, and there is no final bounded consistency pass. Expected-digest precedence
   (re-digested tamper, missing payload), duplicate-profile/header with a matching expected digest, and the strict
   framing/key/digest/MIME/owner/route/visibility grammar are unchanged.
4. **Render-level addressing evidence is unchanged.** HTTP with a non-default port, IPv6, Unicode, sensitive-path, alias
   and N135_11 repeated local IDs are proven only at the address parser, not through an actual render, because the ledger
   fixtures for them do not exist yet. There is still no equivalence assertion between `encode_path` and the ledger's own
   path text.
5. **The Linux `mkdir`-then-open identity boundary is unchanged from R81**: not atomic, verified on the created handle
   afterwards, and no stronger claim is made. Ancestor-link, hard-link, cross-device, FIFO and Windows-reparse negatives
   remain unexecuted.
6. **Not attempted this round:** the independent representation inventory (owner+URL+visibility+origin/base) completed
   before render, mixed catalogue deletion, both-URLs-per-payload, independent candidate bytes/MIME/length/digest/
   geometry/allocation/count/pin checks, `media_path`/`route.emitted` lookups, `candidate.shared_allocation`, the
   unsupported unlisted/JSON refusal work, private non-root coordinate collision, the reserved-grammar proof, and the
   alias/public items.
7. No listener, activation, publication, deployment, release or merge exists, and none was attempted.
