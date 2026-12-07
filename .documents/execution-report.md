# Execution report

**Work item:** R106 — inventory identity corrections (shared key-digest authority, profile order), Windows SID lower-bound/alignment and descriptor-extent bounding; delivered-extension narrowing attempted and withdrawn on hosted evidence.

```text
status=TWO_HOST_GREEN
start_revision=2fbc98e91419be2602475d4152b5125c0b000c1c (accepted, run 47805830815)
inventory_identity_and_windows=02637c9
extension_withdrawn_and_macro_removed=2ab4c51
branch_head=2ab4c51 (solo-wo-118-avif-v4-r01)
hosted_red=47812091160 (extension narrowing + layout macro)
hosted_green=47813225502 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
advisory=serde_json 1.0.157 preserved; cargo-deny gate unchanged
merge=false
```

## 1. One key-digest authority (`02637c9`)

The content-key embedded digest equality moved out of the loader's record arm into `validate_declared_v1` — the validator that **assembly, store and load all call** — so no path can write or read a store another path would refuse, and there is no duplicate parse. Expected-digest precedence is untouched: the expected inventory digest is still decided before the declaration is judged.

Isolated negatives with controls:

- `r106_assembly_refuses_a_key_that_embeds_another_digest` — assembly refuses a key naming other bytes (`CorruptRecord`, detail is the key); the honest key for the same payload assembles.
- `r105_a_key_that_embeds_another_digest_is_refused` — loader path, with the honest key as the control that passes the key rule and refuses later for the missing payload.
- `r106_a_profile_that_does_not_lead_is_refused` — the profile now leads the inventory; a late profile is a late header, and a second profile keeps its own `duplicate-profile` cause.
- `r105_a_record_for_an_earlier_page_is_refused` and `r105_an_interleaved_page_and_record_store_is_not_refused_by_ordering` — the interleaved serializer order stays exactly as accepted.

## 2. Windows bounds (`02637c9`)

- `Sid::copy_within` now proves the **lower bound** it is given, the four-byte alignment Windows requires, and the end, before the SID header is read.
- The token path supplies that lower bound from the bytes `GetTokenInformation` actually filled, keeping the returned-length checks and the aligned storage.
- `judge_aces_within` bounds the walked ACL by the **self-relative descriptor extent** (`GetSecurityDescriptorLength`): an ACL whose reported end runs past the descriptor is unreadable, never agreement; `r106_an_acl_beyond_the_descriptor_extent_is_never_walked` pins both directions.
- Preserved: the corrected `ACE_SID_OFFSET + 1` count, aligned `u32` SID storage, `EqualSid`, no raw dumps, scoped `READ_CONTROL`, parent authority before a persistent create, the R98 policy and the corrected synthetic selectors.

## 3. Delivered extension — attempted, withdrawn on evidence

`GraphicImageFormatV1::canonical_extension()` was exposed and the delivered key was required to state that one spelling (`jpeg` refused for `jpg`, parameter tails refused). **Hosted run `47812091160` refused two governed reloads** — `r74_01` and `r88_01` — with `corrupt-record: sha256/ce9ea48a….svg`: production delivers **SVG** media keys, which `GraphicImageFormatV1` (png, jpeg, webp) does not cover. The narrowing was withdrawn rather than patched blind (`2ab4c51`); the accepted rule (exact canonical MIME, accepted extension of that format) is restored, and `canonical_extension` remains exposed for the next attempt, which must take its authority from the delivery layer — `GraphicImageFormatV3::canonical_extension` in `graphic_delivery_preparation.rs`, currently private.

The same run also refused `std::mem::offset_of!` in the token path as `MacroUnsupported` under the architecture boundary contract. That macro is gone; the SID lower bound is the filled buffer itself. `cargo test -p solo-cli --test check_architecture_fixtures` now passes **35** tests locally.

## 4. Verification executed

Local per increment: `cargo fmt --all --check`; workspace `clippy -D warnings` exit 0; **Windows-target** `clippy -D warnings` exit 0; Windows all-target `cargo check` clean; **56 → 55** artefact tests as the withdrawn negative was removed; **164** adapters lib tests with only the five documented `snapshot_proofs` reflink cases failing (filesystem-limited, green hosted); **3** domain lib tests; architecture fixtures **35** pass.

Hosted at the pushed head `2ab4c51`: **run `47813225502` — `verify (ubuntu-24.04)=success`, `verify (windows-2025)=success`, `avif-reference-oracle=success`**, with the unchanged `cargo-deny` gate and `serde_json` 1.0.157 still locked.

## 5. Explicit unmet criteria

1. **Canonical delivered extension/MIME** is not landed (see §3). It needs `GraphicImageFormatV3`'s canonical extension made public and reused, so SVG, AVIF and GIF delivered keys are covered with one authority.
2. **Content-acquisition residuals** (WIP line 10: transferred catalogue fact length/link/fingerprint bounds, retained body/graphic root identity, inter-pass same-root catalogue replacement/change/removal, closing pin/model comparisons, exact catalogue-unavailable cause and counters) did **not** advance in this run. No transfer, provider, credential or allowance exists.
3. Route/media residuals (WIP line 11) and the remaining active list (line 12) are untouched.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted. `2ab4c51` is verified, not accepted.
