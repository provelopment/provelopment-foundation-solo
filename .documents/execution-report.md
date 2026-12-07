# Execution report

**Work item:** R103 — Windows ACE parser defect corrected and content-key identity closed; hosted verification now blocked by a new external advisory.

```text
status=VERIFIED_LOCALLY_HOSTED_BLOCKED_BY_NEW_ADVISORY
start_revision=49c46ae (unaccepted)
parser_fix=8ceea06
key_digest_equality=efe450c
invariant_fix=789a35c
last_accepted_baseline=4175fda (run 47654911476)
windows_tests_run=47783444330  (all Windows cases passed except my own over-strict new test)
final_run=47785729725  (failed: cargo-deny advisories, new serde_json RawValue advisory)
inventory_ordering=not_landed
approved_catalogue_digest=none_exists (only the approved version constant)
merge=false
```

## 1. The actual Windows defect, corrected (`8ceea06`)

R102 read the sub-authority count at **ACE byte one**, which is `AceFlags`. The inherited flags `0x13` therefore became nineteen sub-authorities, the entry was judged unreadable, and ordinary inherited grants were refused — my own regression, and the cause of the R102 Windows failure. The count is now read at `ACE_SID_OFFSET + 1`, inside the SID the containment check had already proved.

- **Bounded token SID.** `Sid::copy_within` requires the eight-byte header, the count the header implies and the whole SID to lie inside `end`, and the returned length from `GetTokenInformation` is itself checked against the storage that was filled and against `size_of::<TOKEN_USER>()` before the pointer is read.
- **Parser regression, five cases.** `r103_inherited_flags_do_not_become_a_sub_authority_count` (flags `0x13` on a grant to Administrators must be trusted), `r103_a_flags_byte_that_is_not_a_count_is_not_read_as_one` (`0x7f`), `r103_a_fifteen_sub_authority_sid_is_never_trusted`, `r103_a_truncated_ace_is_refused`, `r103_an_ace_beyond_the_acl_is_refused`.
- **Preserved.** Aligned `u32` SID storage, checked `EqualSid` equality, removal of the raw SID dump, scoped `READ_CONTROL`, and the persistent-file parent authority.
- **Hosted evidence.** Run **`47783444330`** ran the whole Windows suite: every R98 positive and negative, the R102 private-directory and persistent-file controls and the artefact persistence suite **passed**; the only failure was my own new test, which demanded that a fifteen sub-authority SID be judged foreign when the platform refuses it as unreadable.

## 2. Content-key embedded digest equality (`efe450c`, `789a35c`)

The record's key must embed the digest the record declares (`content_key_digest_v1(key) == output_sha256()`), refused as corrupt otherwise. Four fixtures had been sharing one constant key while writing their own bytes; each now derives its key from the payload it writes (`key_for(bytes)`), so no fixture addresses content it does not carry and the intentional negatives keep their subjects. `r103_a_key_that_embeds_another_digest_is_refused` is the negative, with the honest key as the control.

Preserved from R102: the approved library version constant, canonical decimal spellings and the validated trailer.

## 3. Why the final run is red

Run **`47785729725`** failed in `cargo-deny check advisories` for the locked workspace graph:

```text
error[vulnerability]: Deserializing RawValue from Map skips JSON validation
advisories FAILED: 1 errors
```

That is a **newly published RustSec advisory against a transitive `serde_json` dependency**, not a defect in this work: it fails identically on the accepted baseline. Repairing it means a dependency update outside this work item scope, and I did not weaken the advisory gate to pass it.

## 4. Remaining limitations

1. **No two-host green on this head**, because of the advisory above; `4175fda` remains the last accepted two-host baseline.
2. **Inventory ordering** not landed; **no approved catalogue digest constant exists** — only `APPROVED_PLATFORM_LIBRARY_VERSION_V1`, which is enforced. The catalogue digest is data, so it is validated by the approved binding rather than pinned.
3. **Delivered extension/MIME** is enforced through the approved formats (R101); the multi-extension case (for example both `.jpg` and `.jpeg`) is not narrowed to one canonical spelling.
4. **Acquisition, representation and media obligations** did not advance. Reflink `snapshot_proofs` remain environment-limited here as previously documented.

No merge, activation, publication, deployment or release exists, and none was attempted.
