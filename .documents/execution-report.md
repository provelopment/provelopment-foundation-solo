# Execution report

**Work item:** R119 — genuine same-host disjoint non-root Site addressing and the whole reloaded routing surface, the
independent approved output behind the retained vector, exact private delivery provenance, and the residual visibility
assertions.

```text
status=DELIVERED AND TWO-HOST GREEN
head=32e773f  run 48702430711 (#908) — ubuntu-24.04=success windows-2025=success avif-oracle=success, attempt 1,
              no rerun
start=d505cd4 (accepted genuine SVG reload); docs from main 012604a
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
changed=crates/solo-cli/tests/governed_v2_package.rs (+978/-38), crates/solo-adapters/src/publication_artefact.rs
        (+25, inside its own `mod tests`). No production behaviour changed.
```

## 1. One host, two disjoint non-root Sites (`r119_10`, new)

The earlier fixtures reached two prefixes only across two hosts. The accepted addressing contract allows sibling
disjoint prefixes on one normalized authority and forbids a root prefix that overlaps another, so the single-host
shape was the residue. `r119_10` now binds `https://example.org/a` and `https://example.org/north` on **one** authority,
adds `https://example.org/north-legacy` as a migration alias of the second, and lets both Sites reuse the local Page id
`home`. The candidate is projected, **stored**, every authored source of both locales is deleted, and everything below
is asserted on the artefact reloaded from the private store.

- **Addresses and prefixes.** Four representations at exactly `/a/en-001/home`, `/a/fr-001/home`,
  `/north/en-001/home` and `/north/en-001/guide`, each carrying `origin = https://example.org` and its own Site base
  (`/a` or `/north`) as the ledger proved it.
- **Base-relative correction and base status.** The root belongs to no binding (`404`); each base answers its own
  Site's entry as a `302` to the representation its prefix produces; each Site-local entry path `/a/home` and
  `/north/home` corrects with the prefix applied once; the alias base `/north-legacy` relays a representation-free `308`
  to `https://example.org/north`; the representation alias `/a/en-001/reach-us` and the non-canonical locale spelling
  `/a/EN-001/home` both correct `308` to `/a/en-001/home`. Every row is checked on the resolver *and* relayed through
  `respond_v1` with the resolver's own cache intent.
- **Locale status, cache, `Vary` and body bytes.** A served representation is `200`, shareable, not permanent, carries
  no `Vary` field, and its cache key is exactly `[Authority, Path]`; its body is byte-identical to the stored Page and
  its digest is the stored Page's own. The two locales are two different bodies. The entry fork is a `302` that is never
  shareable and is never permanent, and — measured, not assumed — its `Vary` field is present exactly when the request
  carried an `Accept-Language` header. That was this fixture's own first failed attempt: the field records a header
  actually consulted, so a header-less fork has none, while shareability is a policy and stays false either way.
- **Slash contract.** `/a/`, `/a/en-001/home/` and `/north/en-001/home/` are `404`: a trailing slash is a different path
  and never a second address for stored content.
- **Prefix isolation.** `/a/en-001/guide` and `/north/en-001/reach-us` name no Site.
- **Unlisted alias refusal.** `/north-legacy/en-001/guide` is `unlisted-not-advertised` / `404` with no `Location`,
  while the *public* representation on the same alias base is corrected. The unlisted Page itself is delivered,
  `visibility == "unlisted"`, `discoverable == false` — through the typed accessors, not a `Debug` rendering.
- **Traversal.** `/a/en-001/../home` and `/a/%2e%2e/home` are `400` at the resolver and at the payload boundary.
- **Non-root media.** One payload, exactly `https://example.org/a/_solo/media/<key>` and
  `https://example.org/north/_solo/media/<key>`, each resolving to the authored bytes and their digest and each
  answering `respond_payload_v1` with its own exact address, MIME, bytes and digest; a third prefix on the same host is
  bound to nothing.
- **Validated request facts.** Absent for an unbound authority and for an unsupported method (both decided before any
  address exists), present for a route-level `no-route` refusal with exactly `origin = https://example.org`,
  `path = /a/en-001/nope` and `address = https://example.org/a/en-001/nope`.
- **Alias and entry exclusion.** Public discovery is exactly the three public representations and never the unlisted
  one; the inventory holds exactly four `page` rows, their canonical URL column is exactly the four delivered
  addresses, their Site-base column is `/a` twice and `/north` twice, and no line contains a base address, an alias
  base, an entry path or a representation alias.

## 2. The independent approved output (`r74_01`, extended)

The accepted vector evidence proved *correspondence*: the digest was computed from the retained bytes. The
transformation contract is `sanitize_svg_v1` — the approved authored document goes in, one canonical document comes
out — so the test now runs it and derives the expected output independently: bytes, `canonical_len()` and
`canonical_digest()`, all from the approved file, none from the artefact. Measured on the executed run:

```text
approved_source_bytes=482  approved_source_sha256=cb742a3b1aa0007ec0c3f26f898e5833c6e67476e136b8eae3c52e2f2c751b5c
approved_output_bytes=496  approved_output_sha256=ce9ea48a3d7bc41673f969727c49eb5dd111d27451d27adab403faf3fa3362d5
retained_bytes=496          approved_geometry=24x24
```

The retained payload is asserted byte-equal to that approved output, and the authored source's own length and digest
are stated separately as their own facts rather than assumed equal to the output's. Delivered bytes, delivered length
and delivered digest are then each asserted against the approved output after the mandatory store and reload. Geometry
is asserted from the approved output's inspected facts as exact named attribute values (`width="24"`, `height="24"`,
anchored so `stroke-width` cannot satisfy them) plus the `viewBox` the approved document declares.

The weak HTML assertion is gone. Every reloaded Page must now contain the exact element for **its own** Site's address
— `<img src="{own address}" alt="{that Site's label}" width="24" height="24">` — and must name **no** other Site's
address, so the two-host leakage the `>=1 contains either URL` check could not see is now a failure.

## 3. Exact private provenance (`r50_01`, `r51_01`, extended)

- `r50_01`: the declaring owner of all four entries is exactly `Some(QualifiedOwnerV1::entity(..).canonical_text())` —
  not "one non-Page owner among the `Some` values", which a `filter_map` cannot distinguish from an absent owner — and
  the authored ordinals are exactly `[Some(0), Some(0), Some(1), Some(2)]`. The approved media slice, the delivery
  index's ordered associations and the projected Page's own media are compared **positionally** (reference, ordinal,
  declaring owner, content key, output digest), each association's `entry_position` is its own index, and each item's
  bytes are the package's own retained payload.
- `r51_01`: the same exact Entity declaring owner on all three entries, the exact ordinals `[Some(0), Some(1),
  Some(2)]`, and the same positional approved-payload/association correspondence with the retained bytes.

Deduplication, public intent and the accepted association counts are unchanged: four entries, four associations, three
distinct paths and one shared content identity where the bytes agree. No provenance was invented and no slot, index or
approval was synthesised.

## 4. Residual visibility assertions (`publication_artefact.rs`, `mod tests`)

- The projection-mismatch refusal is now asserted to be `Incomplete` in **both** directions, not only in the first.
- A correction whose stored destination matches the resolved representation's owner *and* address but is itself
  `unlisted` is asserted as the boundary's exact `Refused { status: NotFound }` with no `Location`, not merely as "not a
  redirect". With the owner and missing-target guards both passing, only the visibility disagreement can produce that
  answer.

Both are folded into the existing fixtures; no new constructor, candidate seam or defensive round was added.

## 5. Verification

Hosted: run [48702430711](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48702430711)
(rust-verify #908, attempt **1**, no rerun) — `verify (ubuntu-24.04)` success, `verify (windows-2025)` success,
`avif-reference-oracle` success, overall conclusion success, 02:59:48Z → 03:10:05Z.

Local execution, and why it is described in this much detail: this checkout's Windows host has neither an MSVC linker
nor a reflink-capable filesystem, and `source_read_native` requires `FICLONE` on the fixture root, so the native suite
cannot run there and no local claim on it is made. The suite was therefore executed on a **reflink-capable XFS loopback
filesystem inside a privileged container** running the pinned `rustc 1.99.1`, with a separate tmpfs as the non-reflink
root — the same two-filesystem arrangement the workflow constructs with btrfs and tmpfs:

```text
cargo fmt --all -- --check                                                       clean
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings    clean
cargo test --workspace --all-targets --locked --no-fail-fast    959 passed, exactly 2 failed
  both failures are environment-only and unrelated to this change:
    source_set_staging::the_mandatory_btrfs_fixture_stages_anonymous_objects  — asserts FSTYPE == "btrfs"; the
      container kernel has no btrfs, so the supported root there is XFS-with-reflink
    source_set_staging::a_real_permission_denial_refuses_as_permission_denied — the container runs as root, so a mode
      change cannot deny
  both are green on the hosted runners, where the workflow mounts real btrfs and runs unprivileged
cargo test -p solo-cli --test governed_v2_package --locked      73 passed (r119_10, r74_01, r50_01, r51_01 among them)
cargo test -p solo-cli --test check-architecture                architecture=legal packages=4 targets=53 files=112
                                                                edges=222
cargo test -p solo-cli --test check-architecture -- --self-test self-check=passed cases=29
SOLO_CI_INJECT_TEST_FAILURE=1 cargo test -p solo-cli --test ci_gate_tripwire  refused, exit 101 (as designed)
```

## 6. Failed attempts, stated plainly

- `r119_10`'s first execution failed on the entry-fork `Vary` assertion for the header-less request. The expectation was
  wrong, not the product: the field records a header that was actually consulted. The assertion now states that
  relationship explicitly and still requires the fork to be unshareable in every case.
- The full local run initially failed `governed_v2_package` and both architecture fixtures. The architecture failures
  were the container copy having no `.git` ("the checkout anchor is not a Git working tree root") and disappeared once
  it had one. `r51_01` failed with `catalogue-unavailable: CatalogueUnavailable`, reproduced three times in a row.
- Cause: `r119_04` and `r51_01` both created `PlatformRoot::new("repeated")` — one directory, deleted and re-copied by
  each — so one case's cleanup could remove the other's catalogue mid-read. It is now `r119-repeated-platform`. That is
  a fixture-naming collision, not product behaviour: no assertion, expectation or gate was changed, and the two cases'
  evidence is exactly what it was.
- The `n121_01` PID-reuse intermittency observed at `d505cd4` was **not** touched. It did not recur in run 48702430711
  and no unrelated gate was weakened in response to it.

## 7. Remaining

Nothing assigned to this outcome is outstanding. Deliberately not attempted, and still absent: a second publication
authority, a `solo.publication-artefact.v4` framing change, schema amendment, mutable-source fallback, listener,
activation, deployment or release. `unlisted` remains a discovery decision and never privacy.

## 8. State

Branch `solo-wo-118-avif-v4-r01` at `32e773f`, unmerged, clean, two-host green on attempt 1. This report is the only
change on `main`.

