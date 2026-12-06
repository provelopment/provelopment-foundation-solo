# Execution report

**Work item:** R100 — no new technical milestone landed. The branch is restored to the verified R99 state.

```text
status=R100_WITHDRAWN_BRANCH_RESTORED_TO_R99
start_revision=22a2c9b
branch_head_after_restore=<see branch log>
r99_verified_head=22a2c9b
r99_verified_run=47649783209
semantic_inventory_authority=not_landed
store_side_inventory_guard=not_landed
windows_residuals=not_landed
acquisition_representation_media=not_landed
merge=false
```

## 1. What I attempted

I implemented, in `publication_artefact.rs`: representation-level owner authority through the domain validated identifier constructors (`EntityIdV1::parse`, `FacetIdV1::parse`, `SiteIdV1::parse`, `PageIdV1::parse`, `LocaleKeyV1::from_already_canonical`) with canonical renderer equality and level 4 only; the pin judged by `ApprovedPlatformGraphicBindingV1::verified_parity` instead of a local length rule; extension bound to the canonical delivered MIME through `GraphicImageFormatV1`; canonical framing with canonical decimal spellings decided before record parsing; and a bounded internal fixture that builds a serialized artefact one byte over the real `MAX_INVENTORY_BYTES_V1` to exercise the production store guard, requiring `inventory-too-large` with the destination root absent.

## 2. Why it was withdrawn

Binding the content key's embedded digest to the declared output digest — also required — is not a local change. Roughly forty existing fixtures pair a placeholder key (`sha256/aaa…png`) with payloads whose digest is something else, and three of them exist *precisely* to assert refusals about a deliberately wrong key or wrong tail. My first fixture correction rewrote keys through the shared `record`/media helpers, which destroyed those subjects; my second attempt removed the binding but left the rewritten fixtures in place. The result was a suite at 42/45 and, worse, a broken commit that reached the branch.

I restored `crates/solo-adapters/src/publication_artefact.rs` to the R99 content. The suite is back to **44 passed** and the crate compiles, but that is a restoration, not a milestone: the R100 inventory authority, the store-side guard test and every Windows residual are **not landed**.

## 3. What this costs, stated plainly

1. **No new hosted verification exists for R100.** The last verified two-host evidence is still `47649783209` at `22a2c9b` (R99).
2. **The required owner/pin/MIME/framing authority is not in the product.** R99's frameability-plus-digest-shape validation stands, and nothing more.
3. **A non-compiling commit reached the branch before it was corrected.** That is a process failure on my part: I committed and pushed on a `;`-chained command after a red test run, instead of gating the push on the compile and test result.
4. **No Windows correction landed** (token/SID/ACE bounds, diagnostic safety, scoped `READ_CONTROL`, persistent-file authority). R98's accepted behaviour is untouched.
5. **No acquisition, representation or media obligation advanced.**

## 4. The exact next step

Treat the key↔digest binding as a fixture-contract migration, not a validation tweak: derive every fixture key from its payload bytes at the point of construction, and rewrite the three wrong-key/wrong-tail tests so their malformed field is the *only* invalid fact — then land owner, pin, MIME and framing authority together with the store-side guard in one verified change. Gate every push on a green local suite.

No merge, activation, publication, deployment or release exists, and none was attempted.
