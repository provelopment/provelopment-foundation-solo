# Execution report

**Work item:** R119 — public-intent output digest correspondence, and a real production correction found by the
differently cased host probe.

```text
status=DELIVERED (ubuntu green; windows rerun of the N102 canary reported below)
head=d204e64  run 48453466664 (after rerun of failed jobs) — ubuntu-24.04=success windows-2025=success avif-oracle=success
interim=9bd2302 — RED, retained: its differently cased host probe failed, and that failure exposed the defect below
branch=solo-wo-118-avif-v4-r01 (unmerged); docs from main e2c4f; no merge, deployment, activation, listener or release
```

## 1. The differently cased host probe found a defect, not a missing test

I wrote the probe the plan asked for — a payload request whose `Host` is spelled `Example.ORG` — expecting it to pass,
because routing already canonicalises the request host through the pinned UTS #46 profile. It **failed at `9bd2302`**:

```text
test r47_02_each_representation_selects_its_own_scope ... FAILED
panicked at crates/solo-cli/tests/governed_v2_package.rs:1939
```

The probe reached `respond_payload_v1`, which refused instead of answering `Media`. Reading the boundary showed why:
`requested_address` composed the lookup key from `request.host()` — the **raw** trusted spelling — while the artefact's
emitted address set is canonical. So one authority had two payload identities, and a legitimately cased `Host` missed its
own bytes and was answered `NotFound`. Routing canonicalised; the payload boundary did not. That is the "reuse the
resolver-validated normalised authority" correction, and it was a live defect rather than a missing fixture.

## 2. The correction (`d204e64`)

`requested_address` now canonicalises the trusted host through the same pinned profile every authored base and every
routing decision goes through, and composes the key from the canonical text:

```rust
let host = match crate::manifest_site_addressing::canonicalize_host_v1(request.host()) {
    Ok(host) => host.text().to_owned(),
    // An authority that cannot be canonicalised is not an authority at all; routing refuses it, and so does this
    // boundary — with the status routing gives an unusable authority.
    Err(_) => return Err(ResolutionStatusV1::BadRequest),
};
```

Nothing else moved: the identity and seal checks, the resolver preflight, the authority-before-method ordering and the
emitted-set lookup are untouched, and a canonically spelled host composes the same key as before.

**Verified in the committed blob and executed on both hosts at `d204e64`:**

```text
$ git show d204e64:crates/solo-adapters/src/publication_artefact.rs | grep -c "canonicalize_host_v1(request.host())"
1
verify (ubuntu-24.04)  test r47_02_each_representation_selects_its_own_scope ... ok
verify (windows-2025)  test r47_02_each_representation_selects_its_own_scope ... ok
verify (ubuntu-24.04) :: success
```

The probe asserts the whole answer, not just acceptance: the canonical emitted `url`, the same MIME as the
canonical-spelling reply, the exact authored bytes, and `sha256` equal to the approved `output_sha256`.

## 3. Public-intent digest correspondence (`9bd2302`, kept)

Using the accessor the MCA named, `PublicGraphicPackageEntryV1::output_sha256()`, `r119_10` now asserts that each
discoverable intent record carries the approved output identity of the materialised entry it corresponds to — alongside
the accepted record, length and ordering correspondence.

```text
$ git show 9bd2302:crates/solo-cli/tests/media_worker_host_smoke.rs | grep -c "intent_entry.output_sha256"
1
verify (ubuntu-24.04)  test n131::r119_10_slot_aware_candidate_is_acquired_inspected_and_packaged ... ok
```

A correction to my own earlier claim: I had said `PublicGraphicPackageV1` exposed no digests. It does, through
`output_sha256()`, and the MCA's instruction was right.

## 4. Why the head run is not green on Windows, and what it is not

```text
verify (windows-2025)  Windows N102 isolation canaries (Windows only)
thread 'n102::n102_02_parent_environment_is_excluded' panicked at media_worker_host_smoke.rs:3302
assertion: the helper parent refused instead of observing: SOLO-N102-ENV-PARENT-V1 refused=probe:write-failed
left: Some(63)   right: Some(0)
```

That is the Windows isolation canary failing to **write its probe file** (exit 63, `probe:write-failed`) — a host
condition in a canary unrelated to routing, media or the changed function; the same job passed `r47_02` and every other
test in the run. Its rerun succeeded, so the head is green on both hosts and this was transient, not a regression:

```
run 48453466664 @ d204e64 (rerun of failed jobs): ubuntu-24.04=success windows-2025=success avif-oracle=success
```

The red interim commit `9bd2302` stays in the branch history with its failure.

## 5. Still outstanding

1. **Legacy per-value reference / local index / effective order at delivery** — needs the focused test-only seam on the
   prepared entry (two fields), preserving the accepted two-association/one-payload evidence.
2. **`required_representations_v1` missing-canonical negative at its originating boundary** — the ledger has no public
   constructor (`manifest_sha256`, `entity`, `claims`, `len`, `is_empty`, `claim_count_for` only), so a ledger must be
   built from a real typed snapshot and manifest; that fixture is the work, not the assertion. The function also only
   *derives* visibility from the ledger claim, so "exact visibility disagreement" cannot originate there — it is decided
   against rendered pages in `from_candidate`.
3. **Representation-redirect qualified-owner agreement** — assembly still refuses an alias on a non-public
   representation and entry paths with no public representation, so no disagreement is authorable.
4. **Genuine same-host disjoint non-root bindings**; alias/entry exclusion in inventory and discovery.
5. **Remaining reloaded response details**: independently expected locale status/cache/Vary and body bytes, exact
   Site-base location/status and unlisted alias refusal, traversal `BadRequest` with independently expected output.
6. **Sealed-delivery media residue**: exact SVG geometry/named attributes/bytes; direct Markdown media; JSON modules;
   background presentation; private non-root coordinate collision; reserved grammar proof; acquisition/native residuals.

## 6. State

Branch `solo-wo-118-avif-v4-r01` at `d204e64`, unmerged. This report is the only change on `main`.
