# Execution report

**Work item:** R119 — independent media expectations, public-intent verification, exact legacy associations, and configured-HTTP authority.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=1c5e50b — run 48323574063: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=ca378fc (accepted inspected typed packages); docs from main 3bbd6ac
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. r119_10 strengthened — facts now expected independently, not read back

The accepted hosted fixture gained four kinds of evidence, without repeating any accepted acquisition work:

- **Independent digest and length expectations.** The test computes `sha256` of the PNG bytes it authored and asserts the
  delivered Entity entry's `source_sha256` equals it, its `output_sha256` equals it (an approved PNG keeps its own bytes
  as the approved output) and its `output_bytes` equals the authored length. These are authored expectations, not package
  read-backs.
- **Public-intent verification.** `package.public_intent()` is now asserted against the materialised package: equal entry
  count, equal `total_bytes`, discoverable, no publication authority, and per position equal content key, role, slot,
  MIME, width, height and output length. The discoverable view cannot drift from what is delivered.
- **Exact legacy associations.** The legacy-envelope package is asserted to carry **exactly two** entries, both with the
  **same** content key and the same approved output digest (the two authored sources are byte-identical), while
  `payload_manifest().len() == 1`: two ordered associations, one retained content identity.
- Bounded private exclusion, slot/namespace/owner identity and geometry checks are unchanged and still green.

## 2. Configured HTTP authority — a new locally executed positive

`crates/solo-adapters/tests/request_resolution.rs::n147_01` is the first **positive** configured-`http:` fixture; every
earlier http case was a negative. It adopts a manifest whose only Site is `http://plain.example:8080` through the
accepted boundaries and asserts:

- `GET http://plain.example:8080/en-001/home` → `Ok` / 200 with canonical URL `http://plain.example:8080/en-001/home`;
- `GET http://PLAIN.Example:8080/...` → the **same** canonical address: the host is normalised before comparison, so the
  media path that reuses this decision cannot hold a second spelling policy;
- `http://plain.example.` (trailing dot) → status `BadRequest` / 400: a non-canonical spelling is **refused**, never
  silently rewritten;
- `https://plain.example:443` and `http://plain.example:80` → `UnknownAuthority`: scheme and effective port are part of
  the origin.

Both hosts green; the suite runs 14/14 locally, so this evidence is not hosted-only.

## 3. Two of my own mistakes, retained

1. The first version asserted `resolver.serves_http()` was true for an `http:` binding and failed. `serves_http` is a
   **no-authority claim** (always false on a resolver, like `is_publication_authorized`), not a scheme report; the test
   now asserts the no-authority meaning and proves the scheme through the served canonical URL instead.
2. The trailing-dot leg first used `RequestRefusalKindV1::BadRequest`, which does not exist — `BadRequest` is the
   resolution *status*. Corrected to the status/`code()` boundary.

## 4. Verification

```text
cargo fmt --all --check                                                FMT_OK
cargo clippy --workspace --all-targets -- -D warnings                   exit 0
cargo clippy -p solo-adapters --all-targets -p solo-cli --tests \
             --target x86_64-pc-windows-msvc -- -D warnings             exit 0
cargo test -p solo-adapters --test request_resolution                   14 passed (incl. n147_01)
run 48323574063 @ 1c5e50b   ubuntu-24.04=success windows-2025=success avif-oracle=success
                            (n131::r119_10 ... ok)
```

## 5. Still not delivered — exact reasons

1. **Legacy value indices and per-value ordering at delivery.** The adapters' `TestPreparedEntryV1` exposes no reference
   or local-index field, so `Some(0)`/`Some(1)` cannot be asserted through that seam. Closing it needs an
   application-level package fixture with the four port doubles; not attempted this round rather than faked.
2. **`required_representations_v1` negatives (missing/ambiguous canonical claim, visibility disagreement).** The function
   is crate-private and its ledger can only be produced by `RequestResolverV1` from a typed snapshot; `artefact_tests`
   has no snapshot fixture, so the negatives remain unoriginated — creating one would be new fixture infrastructure, not
   a strengthening of existing evidence.
3. **Representation-redirect owner/visibility disagreement** stays unreachable through authored manifests (assembly
   already refuses an alias on a non-public representation and entry paths where no public representation exists).
4. **Media-level HTTP positive** (`respond_payload_v1` over an http-bound Site) is not built; this round proves the
   authority the media path reuses, not the media response itself.
5. Same-host disjoint non-root bindings, alias/entry exclusion in inventory/discovery, independently expected locale
   status/cache/Vary, Site-base location/status and traversal answers: unchanged from the previous report.
6. SVG geometry/attributes at sealed delivery and long-standing residuals (direct Markdown media, JSON modules,
   background presentation, private non-root coordinate collision, reserved grammar proof, acquisition/native residuals).

## 6. State

Branch `solo-wo-118-avif-v4-r01` at `1c5e50b`, unmerged, two-host green. This report is the only change on `main`.
