# Execution report

**Work item:** R109 — ACL containment before native access, settled-root refusal before the closing pass, and real same-root catalogue lifecycle evidence.

```text
status=TWO_HOST_GREEN
start_revision=0b2cf71034d0ded054bf1135374d272fe5804d15 (accepted, run 47833065413)
revision=928a50b (solo-wo-118-avif-v4-r01)
hosted_green=47986965227 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
superseded_red=47985608034 (9f98c24, one stale counter assertion, corrected in-run)
advisory=serde_json 1.0.157 preserved; cargo-deny gate unchanged
merge=false
```

## 1. Windows: containment is proved before any native call reads through a pointer

`judge_aces_within` now settles, **before** `GetAclInformation` or `GetAce` is reached:

- the ACL pointer is non-null, **four-byte aligned**, at or above the descriptor's **lower** bound, and has room inside the extent for the documented 8-byte ACL header;
- the size the ACL's own header **declares** (`AclSize`) is at least that header and does not run past `GetSecurityDescriptorLength`;
- the measured `AclBytesInUse` lies between the header size and the declared size, and the ACL's end cannot exceed the descriptor extent.

`descriptor_is_private` passes the lower bound it already computes, the test-only synthetic entry keeps an unbounded extent as before, and every later step (per-ACE alignment, offset, header room, type whitelist, `AceSize` bounds, `ACE_SID_OFFSET + 1` count, bounded `Sid::copy_within`) is unchanged.

Evidence: `r106_an_acl_beyond_the_descriptor_extent_is_never_walked` now also proves a descriptor lower bound above the ACL is refused, and the new `r109_an_acl_whose_declared_size_exceeds_the_descriptor_is_never_walked` proves a header declaring past the extent is never walked. Both run on the hosted Windows job, which passed.

Preserved unchanged: owner/token containment, SID bounds and alignment, native persistence and created-file judgement, privileged exclusion policy, exclusive relative-handle confinement, and the scoped anchor `READ_CONTROL`.

## 2. Acquisition: the refusal now costs less, and the mutation is real

The settled-root comparison against the retained opened root moved from after the closing pass to immediately after the body settle — **before** `close_candidate_graphics_v1`. A substituted candidate is now refused before the second asset pass, the staged inspection and the worker run are paid for. The R108 shared catalogue validation and retained-root mechanisms are untouched.

Real same-root filesystem lifecycle evidence, driven through the complete `unify_candidate_over_ports_v1` path with a port that mutates the **actual root file** between the opening and the closing read:

| test | filesystem mutation | evidence |
|---|---|---|
| `r109_01` | catalogue **removed** from the root | exact `catalogue-unavailable` cause, 2 transfers, 0 source reads |
| `r109_02` | same object rewritten **in place with its own identical bytes** | not refused for any catalogue content reason; 2 transfers, 0 source reads |
| `r109_03` | catalogue **replaced with other content** | catalogue refusal named, 2 transfers, 0 source reads |

This is deliberately distinct from R108's synthetic changed-fact case (`r108_05`, which altered reported links): here the bytes on disk change and the counters state what the acquisition actually did.

Strengthened whole-candidate evidence: `r108_02` now names **both** differing identities in one refusal (retained real object vs the injected substitute) and asserts that only **one** catalogue transfer was spent, because the refusal precedes the closing pass; `r108_04` additionally requires every projection to be **approved** and reports the declared body-member count it acquired.

## 3. Verification executed

Local: `cargo fmt --all --check` clean; workspace `clippy -D warnings` 0; **Windows-target** `clippy -D warnings` 0; architecture boundary fixtures **35** pass; `solo-application` `platform_asset_read` (11) + `platform_graphic_baseline` (1) pass; adapters lib **166** pass with only the five documented `snapshot_proofs` reflink cases failing on this filesystem; three `r107_*` tests pass.

Hosted at `928a50b`: **run `47986965227` — `verify (ubuntu-24.04)`, `verify (windows-2025)` and `avif-reference-oracle` all success.** The intermediate head `9f98c24` was red in run `47985608034` on exactly one stale assertion (`r108_02` still expected two catalogue transfers after the reordering made it one); the assertion was corrected to state the new, cheaper behaviour — not weakened.

## 4. Explicit remaining limitations

1. **Windows:** no new *inherit-only file refusal* fixture was added this round; the inherit-only judgement path is exercised by the accepted R102/R104 Windows tests, which passed hosted. Created-file and descendant authority, refusal residue and scoped anchor access are preserved but were not extended.
2. **Acquisition:** the opening-side unavailable counters and a dedicated **closing model mismatch** (as opposed to changed content) case are not separated out; `r109_03` covers changed content with the exact counters, and `r109_01` covers removal.
3. **Representation and media** obligations of the canonical WIP were **not advanced** this round.
4. Whole-path suites (`r5x`, `r9x`, `r108_*`, `r109_*`) require the verified fixture filesystem and run hosted only; locally they refuse loudly, exactly as accepted tests do.
5. Local-only limits unchanged: `snapshot_proofs` reflink cases and the hosted-only `cargo deny` gate.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted. `928a50b` is verified, not accepted.
