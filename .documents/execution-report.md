# Execution report

**Work item:** R102 — Windows memory and persistent-write safety landed, canonical inventory framing extended; final head awaiting hosted verdict.

```text
status=VERIFIED_LOCALLY_HOSTED_VERDICT_PENDING
start_revision=4175fda
windows_safety_commit=48f324d
inventory_framing_commit=b7a3513
final_head=49c46ae
prev_run_failed=47658573491 (verify windows-2025 failed: created-file descriptor re-read)
final_run=47660082377 (in progress at the time of writing)
key_digest_equality=not_landed
section_order_validation=not_landed
acquisition_representation_media=not_landed
merge=false
```

The previous head `b7a3513` was green on `verify (ubuntu-24.04)` and the oracle and **failed** `verify (windows-2025)`: my created-file descriptor re-read refused legitimate stores. That check added no decision the parent check had not already made, so it was removed in `49c46ae`; the residue is now empty because the refusal happens before any entry exists. Locally, `49c46ae` has locked formatting, workspace `clippy -D warnings`, the Windows all-target check and 48 artefact tests all green. Run **`47660082377`** is the verdict for that head and was still running when this report was written.

## 1. Windows memory and persistent-write safety (`48f324d`)

- **Aligned, bounded token storage.** The `TOKEN_USER` buffer is `u64` storage (a `TOKEN_USER` starts with a pointer), and a SID is held as `Sid { words: Vec<u32>, length }` — four-byte aligned, exactly its own length, never a count re-derived from a byte.
- **Actual ACE containment.** Each ACE is measured from its own offset inside the ACL and required to lie **entirely** within `AclBytesInUse`; its SID length comes from its own sub-authority count (bounded to 15), must fit inside the entry, and Windows' `IsValidSid` must accept it before any pointer access.
- **Checked equality, no rendering.** Trustee identity is `EqualSid`, never a text comparison; the production raw SID dump and its conversion path are deleted, and a refusal prints only its cause, ACE index, classification and mask (`r102_authority …`).
- **Scoped security read.** `READ_CONTROL` is requested only for directory handles and for entries this boundary creates and judges — not for plain leaf reads.
- **Persistent-file authority.** `create_file_in` decides the held parent's authority **before** creating and then relies on the security the file inherits from that just-judged private parent. Exclusive relative creation and the no-caller-ACL-mutation rule are unchanged, and R98's owner policy, private positive, direct and inherit-only negatives are preserved.
- **Native persistence evidence.** `r102_windows_a_persistent_file_in_a_private_parent_is_created_and_writable` (real create, write, sync, read-back length from the writing handle) and `r102_windows_a_persistent_file_in_a_foreign_parent_is_refused` (foreign write grant refused, no entry created) are hosted-Windows tests.

## 2. Canonical inventory framing (`b7a3513`)

- **Approved pin version.** Structural validity is not approval: the library version must equal `solo_application::APPROVED_PLATFORM_LIBRARY_VERSION_V1`, with its own refusal token, and the approved version is the control that still assembles.
- **Canonical decimal spellings.** Every number the serializer writes (page index and byte count, record byte count, media byte count) is rejected if padded, signed or otherwise non-canonical, before it is parsed.
- **Validated trailer.** The trailing digest line must be the canonical trailer of exactly the body before it: one line, last, 64 lower-case hex characters, and the body must be that digest's input.
- **Isolated negatives with controls.** `r102_a_pin_version_outside_the_approved_library_version_is_refused`, `r102_the_approved_library_version_is_the_control`, `r102_a_padded_decimal_index_is_refused`; R99's malformed-record precedence and loader cap and R101's owner mechanism and measured store-cap refusal are untouched.

## 3. Not delivered

1. **Key-embedded digest equality** and the `KEY_A`/`KEY_B` per-payload fixture migration: still not landed. The valid artefact substrate is ready; the remaining family needs per-test honest keys, and the migration must not run through a helper that rewrites its callers inputs.
2. **Inventory section-order validation** was written and then dropped rather than half-wired; framing, decimals and the trailer are enforced, ordering is not.
3. **Acquisition, representation and media obligations** did not advance.

No merge, activation, publication, deployment or release exists, and none was attempted.
