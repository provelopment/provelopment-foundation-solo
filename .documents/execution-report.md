# Execution report

**Work item:** R108 — one exact single-link catalogue authority, retained-root acquisition identity, and whole-candidate lifecycle evidence.

```text
status=TWO_HOST_GREEN
start_revision=1cb0fc624838c5a88b20aadc7d79bbf5cceb2140 (accepted, run 47824230113)
revision=0b2cf71 (solo-wo-118-avif-v4-r01)
hosted_green=47833065413 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
superseded_red=47828881152, 47831016037 (both at intermediate heads, both fixed in-run)
advisory=serde_json 1.0.157 preserved; cargo-deny gate unchanged
merge=false
```

## 1. One exact single-link catalogue authority

The rule for a transferred catalogue now lives in exactly one place, `solo_application::approve_transferred_catalogue_v1`: the transfer is non-empty; the length the port reported is the length of the bytes that actually arrived; it lies inside `MAX_PLATFORM_CATALOGUE_BYTES_V1`; the object is carried by **exactly one** directory entry; and the reported fingerprint is the fingerprint of **these** bytes (`fingerprint_of`). Both the Platform library read and the acquisition's catalogue transfer call it instead of keeping private copies — the adapter's earlier `links == 0` rule from R107 is gone. A candidate that declares no Platform reference is judged by the same authority.

Evidence: `r107_transferred_catalogue_facts_are_validated` (honest accepted; short length, empty object, `links = 0`, `links = 2`, wrong fingerprint and past-bound length each refused, causes `catalogue-not-singly-linked` / `catalogue-facts-disagree`). The synthetic Platform fixtures in `solo-application/tests/platform_asset_read.rs` and `platform_graphic_baseline.rs` now report the fingerprint of the bytes they hand over, so the authority is exercised honestly rather than bypassed.

## 2. Retained-root acquisition identity

`OpenedCandidateGraphicsV1::entity_root()` exposes the root the opening recorded **before any transfer**. `unify_candidate_over_ports_v1` now proves the chain instead of assuming it: the retained opened root must equal the root both Entity ports agreed; the settled body acquisition's own root must equal that retained root; either disagreement refuses `root-substituted` with the two identities named; and the package root is bound to the **retained** identity, never to a fresh live reading. The closing live comparison (`root-changed`) is kept as a change detector only. No live transfer was added — the two-pass mechanism is untouched.

## 3. Whole-candidate lifecycle evidence

Five tests in `governed_v2_package` drive the **actual complete path**, `unify_candidate_over_ports_v1`, with counting ports; none is a transfer-helper-only test:

| test | scenario | asserted |
|---|---|---|
| `r108_01` | body and graphic ports over two physical roots | `root-disagreement`, 0 catalogue transfers, 0 source reads |
| `r108_02` | body port reports another object after the settle | `root-substituted` (`settled-body-root-is-not-the-retained-root`), exactly 2 catalogue transfers |
| `r108_03` | Platform library that cannot state its root | `platform-root-identity-unprovable` |
| `r108_04` | stable candidate with **no** Platform reference | **2** catalogue transfers, **0** Platform source reads, both pages projected |
| `r108_05` | closing transfer reports a changed catalogue | `catalogue-not-singly-linked` from the shared authority, 2 transfers, 0 source reads |

## 4. Verification executed

Local: `cargo fmt --all --check` clean; workspace `clippy -D warnings` 0; **Windows-target** `clippy -D warnings` 0; architecture boundary fixtures **35** pass; `solo-application` `platform_asset_read` (11) and `platform_graphic_baseline` (1) pass; adapters lib **166** pass with only the five documented `snapshot_proofs` reflink cases failing on this filesystem; three `r107_*` tests pass.

Hosted at `0b2cf71`: **run `47833065413` — `verify (ubuntu-24.04)`, `verify (windows-2025)` and `avif-reference-oracle` all success.** Two intermediate heads were red and are recorded rather than hidden: `47828881152` (`99ed61b`) failed on the retained-root refusal cause, the projection count, and the synthetic ports that reported a zero fingerprint; `47831016037` (`2093ad3`) failed only the projection count. Each cause was corrected, not suppressed.

## 5. Explicit remaining limitations

1. **Windows:** no new work landed beyond R107's descriptor-extent owner containment. Bounded ACL containment beyond the SID/owner bounds, secure descendant authority with actual created-file positives, scoped anchor `READ_CONTROL`, and refusal-residue checks remain open.
2. **Acquisition:** same-root inter-pass catalogue **same-byte replacement / removal** and the opening-side exact `catalogue-unavailable` counter evidence are not added; only the closing-transfer change is covered (`r108_05`).
3. **Representation and media** obligations of the canonical priorities were **not advanced** this round.
4. The five `r108_*` and the accepted `r5x`/`r9x` whole-path tests require the verified fixture filesystem (`SOLO_TEST_SOURCE_FS_ROOT`) and therefore run hosted only; locally they refuse loudly, exactly as accepted `r55_01` does.
5. Local-only limitations unchanged: `snapshot_proofs` reflink cases and the hosted-only `cargo deny` gate.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted. `0b2cf71` is verified, not accepted.
