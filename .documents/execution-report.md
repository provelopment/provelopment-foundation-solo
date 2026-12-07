# Execution report

**Work item:** R104 — advisory remediated and containment hardened; two inventory rules withdrawn after hosted evidence.

```text
status=VERIFIED_LOCALLY_HOSTED_VERDICT_PENDING
start_revision=789a35c (unaccepted)
advisory_update=77ceec7
catalogue_pin_attempt=c466c65 (withdrawn in d306adb)
ordering=4696121
key_rule_withdrawn=e51a68e
dependency_change=serde_json 1.0.154 -> 1.0.157 (Cargo.lock, crates/solo-adapters/Cargo.toml, crates/solo-cli/Cargo.toml)
last_accepted_baseline=4175fda (run 47654911476)
hosted_runs=47791285863 (catalogue pin red), 47792274773 (catalogue pin withdrawn, key rule red)
merge=false
```

## 1. RUSTSEC-2026-0649 remediated, narrowly

The advisory is patched at **serde_json >= 1.0.157** (rustsec.org, issued 7 December 2026). The workspace pinned `=1.0.154` exactly in two manifests, so those two exact pins moved to `=1.0.157` and `cargo update -p serde_json --precise 1.0.157` re-locked it. The lock diff is exactly one crate: version and checksum, nothing else. No advisory suppression, no cargo-deny change, no blanket upgrade, no unrelated dependency.

## 2. Windows parser and memory containment

- **Branches that actually execute.** The two synthetic cases were entering no branch at all: `0x13` does not carry `INHERIT_ONLY_ACE` (`0x08`) and `0x7f` does, so both were skipped by the flag filter and their assertions were vacuous. They now use `0x1b` (which does carry `0x08`) and `0x73` (which does not), and the inherited case adds a **foreign trustee under the same flags** as the control that proves the SID comparison ran.
- **Lower bound and alignment.** The walk refuses an unaligned ACL or ACE, and an ACE whose offset is inside the ACL header, before any field of the entry is trusted; the upper bound was already measured from the entry's own offset.
- Preserved untouched: the corrected `ACE_SID_OFFSET + 1` count, aligned `u32` SID storage, `EqualSid` equality, no raw SID dumps, scoped `READ_CONTROL`, parent authority before a persistent create, and the R98 owner policy.
- **Hosted evidence for the corrected offset stands:** run `47783444330` ran the whole Windows suite — every R98 case, the persistence controls and the artefact store — with the parser fix in place.

## 3. Inventory ordering landed

Each section records its rank and a line arriving after a later section has begun is refused as that late line (`r104_a_section_out_of_order_is_refused`; the canonical order every other fixture uses is the control). Framing, canonical decimals, the validated trailer and the approved library version all stand.

## 4. What was withdrawn, and why

Two rules were correct about fixtures and wrong about production, and the hosted `governed_v2_package` suite said so by refusing **every** artefact it projects:

1. **Catalogue pin (`c466c65`, withdrawn in `d306adb`).** `solo_application::APPROVED_PLATFORM_CATALOGUE_SHA256_V1` is the right authority and the fixtures now name it, but the pin those artefacts actually carry is not that constant. Enforcing it refused production.
2. **Content-key embedded digest equality (`e51a68e`).** Fixtures carry a key that embeds their own digest; production keys do not embed the emitted-output digest.

Neither gate was weakened to pass; both were removed, with the fixture-side improvements kept, because replacing one broken baseline with another is the outcome the Owner prohibited. Both need the **projection** to carry the approved catalogue and a key whose digest is the emitted output before they can be enforced.

## 5. Verification

Locally, every increment was gated on locked formatting, workspace `clippy -D warnings`, the Windows all-target check and the artefact suite (49–51 tests as rules were added and withdrawn). The reflink `snapshot_proofs` and `governed_v2_package` suites are hosted-only here as previously documented. The final head's hosted verdict was still running when this report was written; the previous head's red was the withdrawn key rule.

## 6. Remaining limitations

1. Catalogue pin and key-digest equality await a projection that carries them.
2. Delivered extension/MIME is enforced through the approved formats; the multi-extension case is not narrowed to one canonical spelling.
3. Acquisition, representation and media obligations did not advance.
4. The last accepted two-host baseline is still `4175fda`.

No merge, activation, publication, deployment or release exists, and none was attempted.
