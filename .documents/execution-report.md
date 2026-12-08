# Execution report

**Work item:** R111 — Windows persistent-creation security, representation obligations, narrow acquisition evidence.

```text
status=TWO_HOST_GREEN (one increment withdrawn)
start_revision=a995b1f04ed39bd7071f710147f539ded490d134 (accepted, run 47992010188)
revision=1c653f3 (solo-wo-118-avif-v4-r01)
hosted_green=47999366785 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
superseded_red=47995377061, 47996504854, 47997987607
merge=false
```

## 1. Windows persistent-creation security — attempted, then WITHDRAWN

First obligation, **not delivered**. Built: `create_file_in` judging the descriptor the new file actually received from its own handle before returning it (scoped `READ_CONTROL`/`DELETE`, disposition-based residue removal); `well_known_sid` bounded through `Sid::copy_within` over the extent the call reported, with unbounded `copy_from` retired; and two native fixtures — a real private directory (protected DACL granting only its owner, SID copied through the bounded mechanism) where a real file is created, judged and kept, and a real directory carrying an inherit-only `Everyone` write grant where the create refuses `UntrustedParent` with an empty listing.

Run `47997987607` showed this changing accepted Windows behaviour: `r96_windows_an_inherited_foreign_write_grant_is_refused` and every accepted store/reload suite (`r71_01`, `r74_01`, `r84_01`, `r86_01`, `r86_02`, `r88_01`, `r91_01`, `r91_03`, `r110_01`) failed there. Rather than weaken gates or leave a red head, the whole native-module increment was **withdrawn** in `1c653f3`: `crates/solo-adapters/src/source_read_native.rs` restored to accepted `a995b1f`. Accepted R109/R110 containment, corrected fixtures, owner/token bounds, privileged exclusion and exclusive relative handles stand unchanged and the Windows host is green.

Consequence: the first obligation **remains open**; the synthetic-ACL evidence is still the only proof of the inherit-only refusal. A next attempt must be behaviour-preserving — judge the created entry without changing the access mask or disposition the accepted create path depends on.

## 2. Narrow acquisition evidence (delivered)

`r109_02` requires the same-byte catalogue replacement to be refused by the exact cause `platform-changed: catalogue`, with two catalogue transfers and zero Platform source reads, and — where the host exposes a stable file identity — a different identity before and after the replacement (written beside and renamed over). `file_index` is unstable on Windows, so the identity comparison is made where it can be made and the exact cause carries the evidence everywhere; that bound is stated in the test. Preserved: shared catalogue validation, retained-root identity, early refusal before the closing pass, counting through ports (two passes, each locator once) and no extra live transfers.

## 3. Alias, visibility, selected-body and media — NOT advanced

No new public/unlisted, alias `Location`, selected-locator or post-reload body-exclusion evidence. Accepted proofs (`r91_03`, `r72_01`, `r88_01`, `r110_01`) unchanged.

## 4. Verification

Local: fmt clean; workspace clippy 0; **Windows-target clippy 0** for `solo-adapters` all targets and `solo-cli` tests; `unsafe_boundary` 22 pass; architecture fixtures 35; adapters lib 166 with only the five documented reflink proofs failing here. Hosted at `1c653f3`: run `47999366785` — all three jobs success.

## 5. Remaining limitations

1. Windows persistent-creation security open: created-file/descendant authority before a handle escapes, native private-file positive, filesystem inherit-only negative, safe residue, completed scoped anchor `READ_CONTROL`.
2. Alias/visibility/selected-body/media not advanced.
3. Opening-side catalogue-unavailable counters and a dedicated closing model-mismatch case unseparated.
4. Whole-path suites run hosted only; local-only limits unchanged.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted. `1c653f3` is verified, not accepted.
