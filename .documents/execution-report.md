# Execution report

**Work item:** R93 — acquisition authority closure, with the route residuals tightened in the same round.

```text
status=ACQUISITION_AUTHORITY_CLOSED_AND_VERIFIED
start_revision=ace476b
verified_head=6b01f6c
verified_run=47614048993
close_order=root_then_pin_then_revision_then_visibility
refusal_tokens=opened-root-mismatch_opened-pin-mismatch_opened-revision-mismatch_opened-visibility-mismatch
two_pass_transaction=unchanged
transfer_counts=unchanged
unicode_canonical=https://example.org/en-001/caf%C3%A9
alias_semantics=308_with_canonical_Location
windows_trusted_parent=unchanged
semantic_inventory=unchanged
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47614048993`** at `6b01f6c`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `ace476b431df22e8f8db96e97fe7c8e1c6843c9b` (verified R92) |
| Canonical documentation synchronised from `main` | `f516fa2` (branch commit `0bf9b0a`) |
| Acquisition closure + route residuals | `c5e8dc9` (run `47612677208`, **failure**), `946aa5f` (run `47613186659`, **failure**), `6b01f6c` (**verified**) |

## 2. The gap that was inspected and closed

`close_candidate_graphics_v1` carried `manifest_sha256` from the open and never compared it with the snapshot it was
closing over, and it settled assets and transferred the catalogue before any authority question was asked. It now decides
agreement **first**, before `settle_asset_observation_v1`, before `transfer_catalogue_once_v1` and before any inspection:

1. **Root** — the opened owner must still be an owner of the closing source, in that source's own ledger.
2. **Pin** — the closing source's approved parsed catalogue must demand exactly the Platform identifiers the pin was opened
   under, compared as sorted identifier sets (the acquisition is bound to *which* approved identifiers it holds).
3. **Revision** — the carried `manifest_sha256` must equal the closing source digest.
4. **Visibility** — the display intent the root carries at close must be the intent the open settled on.

Every refusal has its own token and names both sides. The two-pass capability transaction, the single catalogue transfer,
`transfer_catalogue_once_v1` / `verify_platform_observation_v1`, the settle observation, the retained-byte inspection and
the accepted transfer-count mechanisms are **unchanged**; `close_candidate_graphics_v1` is re-exported so the
discriminations are driven from integration tests rather than inferred.

## 3. Executed evidence — assertions actually reached

`r93_01`, executed on both hosts in the verified run, opens one real acquisition and then closes it four times:

- **Foreign root** → `Visibility("opened-root-mismatch: … is not an owner of the closing source")`, printed with the
  qualified owner that was refused.
- **Repinned library** → `PlatformRead("opened-pin-mismatch: opened=[] closing=["icons/icon-home.svg"]")`, printing both
  identifier sets.
- **Revised source** → `Binding("opened-revision-mismatch: opened=<opened digest> closing=<closing digest>")`, both
  digests asserted present in the token.
- **Absence evidence** → the very same source closes successfully, returning a non-empty evidence set and exactly one
  projected owner, so the three refusals are shown to be caused by the mismatched authority.

Route and media residuals were tightened **in the same round, not as a standalone verification**: `r91_01` now requires the
exact percent-encoded canonical URL `https://example.org/en-001/caf%C3%A9` (and still that it differs from the authored
spelling), and `r91_03` requires a public alias to answer **308** with the canonical URL as its `Location` while publishing
exactly one canonical Page and reloading with the sources deleted. Both passed in the same verified run, together with the
preserved R92 sensitive exactness, R90 delivery boundary, R89 pins, Linux parent ownership and inventory limits.

## 4. Two failures, and what they proved

- Run `47612677208` (`c5e8dc9`): the "repinned" fixture declared only **Entity** graphics, so its Platform identifier set
  was empty and the closure correctly refused it as a *revision*. The fixture, not the code, was wrong.
- Run `47613186659` (`946aa5f`): the refusal was correct (`opened=[]`, `closing=["icons/icon-home.svg"]`) but the assertion
  named the Entity asset. Corrected to the approved identifier actually named.

Both intermediate runs are recorded rather than hidden; only `6b01f6c` is claimed as verified.

## 5. Remaining limitations

1. **Windows trusted-parent/ACL enforcement is unchanged.** No enforceable trusted-ACL boundary was added this round.
2. **Semantic inventory validation is unchanged**: matching-anchor malformed declaration before payload, malformed-record
   versus expected-digest precedence, host-derived listing limits, symmetric pre-create/pre-transfer limits, bounded
   pre-create inventory-size refusal and the final bounded re-list all remain open.
3. **Catalogue replacement/changed/missing** evidence remains R57/R58's; this round added only the *pin authority*
   discrimination, not new catalogue-liveness cases. The catalogue transaction was inspected, not rewritten.
4. **Selected-locator and repeated-ID-after-reload assertions** were not extended; `r86_02` body isolation stands as
   accepted.
5. **Public/unlisted discovery/alias separation** and the unsupported-required-unlisted refusal were not re-executed.
6. No merge, activation, publication, deployment or release exists, and none was attempted.
