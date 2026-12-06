# Execution report

**Work item:** R94 — physical root identity and whole-pin identity at closure.

```text
status=PHYSICAL_ROOT_AND_PIN_IDENTITY_CLOSED_AND_VERIFIED
start_revision=6b01f6c
verified_head=2be144f
verified_run=47615616329
root_contract=root_evidence_default_none_on_both_read_ports
entity_root_token=opened-entity-root-mismatch
platform_root_token=opened-platform-root-mismatch
pin_tokens=cause=version_cause=catalogue-digest_cause=catalogue-model
pin_without_platform_references=covered
two_pass_transaction=unchanged
r93_guards=preserved_and_run_first
windows_trusted_parent=unchanged
semantic_inventory=unchanged
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47615616329`** at `2be144f`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `6b01f6cb53c4f27b0d0503a1d174011083ce38a1` (verified R93) |
| Canonical documentation synchronised from `main` | `d540235` (branch commit `e55bb57`) |
| Physical root and pin identity | `2be144f` (**verified**) |

## 2. Root **identity**, not owner membership

R93 established that the opened owner is still an owner of the closing source. That is a statement about the document.
The R94 work makes the closure a statement about **objects**:

- `GraphicAssetReadPort` and `PlatformAssetLibraryReadPortV1` gained a narrow `root_evidence()` contract with a `None`
  default, mirroring `SourceReadPort`. It is an inward, additive extension: no existing implementation changed, and a
  port that cannot state its root still says so.
- The two held capabilities now state their own identity — `ContentRootCapability` and `PlatformRootCapabilityV1`
  return `Some(self.identity())`, the physical identity recorded when the capability was adopted.
- `open_candidate_graphics_v1` records both identities on the opened candidate; `close_candidate_graphics_v1` recomputes
  them from the closing capabilities and requires equality, refusing `opened-entity-root-mismatch` or
  `opened-platform-root-mismatch` with both sides printed. A root that stated an identity at open and states `None` at
  close is a mismatch (`closing=None`), never an assumption of agreement.

A twin root is byte-identical content in a different physical object, and is refused precisely because the comparison is
over identities rather than bytes or paths.

## 3. The pin as an identity, not an identifier list

The request's identifiers are not a pin. The opened candidate now carries the **whole** approved library identity: the
library version, the SHA-256 of the exact catalogue bytes the reader transferred, and the parsed catalogue model itself.
The closure requires all three, naming the cause separately: `opened-pin-mismatch: cause=version`,
`cause=catalogue-digest`, `cause=catalogue-model`. Candidates that declare **no** Platform reference are covered, because
the pin is established from the library identity alone rather than from what the manifest asks for.

The R93 guards remain in place and still run first (root membership, pin identifiers, carried revision, visibility), so
every R93 refusal keeps its accepted token; R94 adds the object-level checks after them.

## 4. Executed evidence — assertions actually reached

`r94_01`, executed on both hosts, closes **one** manifest through five arrangements:

- **Twin Platform root** (a second copy of the same product tree) → `opened-platform-root-mismatch`, with the two root
  identities printed as distinct values (`assert_ne!` on the capabilities' own evidence).
- **Missing evidence** (a delegating port that cannot state its root) → `opened-platform-root-mismatch … closing=None`.
- **Changed pin, `cause=version`** (`selected_version: "9.9.9"`).
- **Catalogue replacement, `cause=catalogue-digest`** (a substituted catalogue document).
- **Stable control** → the same manifest, roots and library close, returning non-empty asset evidence and one projected
  owner.

Preserved and green in the same run: `r93_01` (foreign root, repinned library, revised source, agreeing close),
`r91_01` (exact `https://example.org/en-001/caf%C3%A9`), `r91_03` (alias **308** with the canonical `Location`, one
canonical Page, source-deleted reload), the R90 delivery boundary, R89 pins, Linux parent ownership and every inventory
limit. The two-pass acquisition transaction, the settle observation and the single catalogue transfer are untouched; no
parallel acquisition mechanism was constructed.

## 5. Local versus hosted

Workspace clippy (`--workspace --all-targets --all-features --locked -D warnings`) is clean. Three
`source_read_native::snapshot_proofs` tests fail on the local WSL filesystem (reflink and in-place rewrite behaviour) and
pass in the hosted run that this report cites; that is the only local-vs-CI difference observed this round.

## 6. Remaining limitations

1. **Windows trusted-parent/ACL enforcement is unchanged**; the enforceable trusted-capability boundary is still open.
2. **Semantic inventory validation is unchanged**: matching-anchor malformed declaration before payload, malformed-record
   versus expected-digest precedence, host-derived listing limits, symmetric pre-create/pre-transfer limits, bounded
   pre-create inventory-size refusal and the final bounded re-list.
3. **Catalogue liveness (replaced on disk, changed, missing during the pass) remains R57/R58 evidence.** This round added
   pin-*presentation* discrimination, which is a different claim.
4. **Transfer counters are still R57's**; this round's refusals provably precede settling and transferring by code order,
   but were not instrumented with new counters.
5. **Selected-locator, repeated-ID-after-reload and public/unlisted separation** are not extended; `r86_02` and `r47_02`
   stand as accepted.
6. No merge, activation, publication, deployment or release exists, and none was attempted.
