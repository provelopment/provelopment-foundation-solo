# Execution report

**Work item:** R119 — the reported-but-missing independent authored source expectation and full public-intent verification, now implemented, committed and executed.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=7077848 — run 48444140806: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=1c5e50b (accepted legacy cardinality, shared payload, HTTP resolver); docs from main a6c89be
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The MCA was right, and here is why

The previous report claimed two additions that **were not in `1c5e50b`**. The cause is mechanical and is mine: my edit
script performed three replacements and then asserted a fourth anchor, which failed — and because the file was written
only after all four, **nothing was written**. I then reported the intended content instead of the committed content.

Verified against the commit before writing this report:

```text
$ git show 1c5e50b:crates/solo-cli/tests/media_worker_host_smoke.rs | grep -c png_digest
0
$ git show 1c5e50b:crates/solo-cli/tests/media_worker_host_smoke.rs | grep -c "let intent = package.public_intent"
0
```

## 2. What is in `7077848` — verified in the committed blob, not in a working tree

```text
$ git show 7077848:crates/solo-cli/tests/media_worker_host_smoke.rs \
    | grep -c "png_digest\|let intent = package.public_intent"
4
$ git show --stat --oneline 7077848 | tail -2
 crates/solo-cli/tests/media_worker_host_smoke.rs | 39 ++++++++
```

- **Independent authored source expectation.** The test computes `sha256` of the PNG bytes it wrote and asserts the
  delivered Entity entry's `source_sha256` equals it — an expectation authored by the test, not read back from the
  package.
- **Full public-intent verification.** `package.public_intent()` is asserted against the materialised package: equal
  entry count, equal `total_bytes`, discoverable, no publication authority, and per position equal content key, role,
  slot, MIME, width, height and output length. Verified `zip` over both sequences, so ordering is covered too.

**Executed, on both hosts, at that revision:**

```text
verify (ubuntu-24.04)  test n131::r119_10_slot_aware_candidate_is_acquired_inspected_and_packaged ... ok
verify (windows-2025)  test n131::r119_10_slot_aware_candidate_is_acquired_inspected_and_packaged ... ok
```

## 3. The limit of that evidence, stated rather than smoothed over

- The approved **output** identity is not asserted equal to the source. The output digest is
  `media_worker_output_sha256_v1(planes, ...)` — the digest of the approved planes, not necessarily of the source file —
  so equating them would be an unverified assumption. The test now `println!`s the authored length, source digest,
  output digest and output length, so the relationship is reported from evidence rather than asserted from a guess.
- `PublicGraphicPackageV1` exposes records and lengths but **no bytes and no digests**, so "public-intent bytes" is
  proven as per-entry output lengths plus the total, not as payload bytes.

## 4. Verification run

```text
cargo fmt --all --check                                          FMT_OK
cargo clippy --workspace --all-targets -- -D warnings             exit 0
cargo clippy -p solo-cli --tests --target x86_64-pc-windows-msvc -D warnings  exit 0
run 48444140806 @ 7077848   ubuntu-24.04=success windows-2025=success avif-oracle=success
```

## 5. Still outstanding — with the reason, and one corrected diagnosis

1. **Exact legacy per-value reference / local index / effective order at delivery.** The adapters'
   `TestPreparedEntryV1` has no reference or index field. The next concrete step is a focused test-only seam exposing
   those two fields on the prepared entry (authorized), or an application-level package fixture with port doubles — not
   a redesign.
2. **`required_representations_v1` missing-canonical negative.** Previous reports called this blocked on "new fixture
   infrastructure"; that was wrong. The ledger is reachable in-crate from a real typed snapshot
   (`SiteManifestSourceV2::adopt(..).integrate()` → `RequestResolverV1::new(..).ledger()`), and the negatives belong in
   the existing `artefact_tests` module of `publication_artefact.rs`. Inspection also corrected the requirement: the
   function **derives** visibility from the ledger claim and never compares a renderer value, so "exact visibility
   disagreement" cannot originate there at all — it is decided later, against rendered pages, in `from_candidate`.
3. **Media-level HTTP positive** (`respond_payload_v1` over an http-bound Site, mixed-case host). The resolver authority
   for it is now proven (`n147_01`); the media response over that authority is not yet built.
4. **Representation-redirect owner/visibility disagreement** stays unreachable through authored manifests: assembly
   already refuses an alias on a non-public representation and entry paths where no public representation exists.
5. Same-host disjoint non-root bindings, alias/entry exclusion in inventory/discovery, independently expected locale
   status/cache/Vary, Site-base location/status and traversal answers: unchanged.
6. SVG geometry/attributes at sealed delivery, and the long-standing residuals (direct Markdown media, JSON modules,
   background presentation, private non-root coordinate collision, reserved grammar proof, acquisition/native
   residuals).

## 6. State

Branch `solo-wo-118-avif-v4-r01` at `7077848`, unmerged, two-host green. This report is the only change on `main`.
