# Execution report - REV review of EX M1-01-EX r1: baseline verification, A1 security/currency and pin re-proof (S11)

## Run identity

- Role: REV, independent review of the EX submission. Subject order: M1-01-EX r1, attempt 1, Standard evidence-only order. Its assignment `.docs/assignments/M1-01-EX.md` r1 AUTHORISED and handoff `.docs/handoffs/HO-M1-01-EX.md` are evidence of the subject order and not the commission for this review. State at entry: `.docs/state/streams/S11.yaml` record_revision 2, assignment M1-01-EX, status `submitted-for-review`, actor REV. Controlling conditions: independent REV readiness acceptance `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md` (R1 with note N1 on the evidence route; R2 with note N2 on the pin-authority enumeration and the advisory hold).
- Review commission: the Owner dispatch (private) at the pinned publication instructed this one review and the publication of its report and state. At entry the live tip equalled the pin and contained no issuer record for the review: no `.docs/assignments/M1-01-REV.md`, no `.docs/handoffs/HO-M1-01-REV.md`, and no REV alias or slot allocated by an issuer. REV wrote nothing and raised this with the Owner before proceeding. The Owner directed that the review proceed under the Owner dispatch as the commission for this one review, with the absent issuer records recorded as a governance note routed to EP (finding G1). No standing delegation and no self-issued assignment is inferred. Report slot named by the Owner dispatch: `.docs/reports/S11/rev-m1-01/execution-report.md` (this report).
- Model route: dispatched as an independent qualified family per the execution plan, fresh session, single review phase, no fallback. The actual serving provider, served model tag and token or credit usage are not observable from inside this session and are not claimed.
- Mode: local-review+direct-docs. Product source, tests, manifests, the lockfile and workflows are read-only; writes are limited to this report and the S11 state. The run used the established permanent project root on the serial local schedule (Owner standing rule, `.docs/project.md`); no REV alias was allocated.
- Refs: dispatched and live communication pin `seaop/communication@8857a0afc74c7fd3b758f20bf5bcba4efbef8787` (parent `46283553cc97f715f19b0c89e01637e57635d9c8`; `git ls-remote` agreed at entry and again before writing). Verification baseline `solo-wo-118-avif-v4-r01@9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (tree `1ba876a5542af0dcc6f9dce6b540a8b4a7396e16`). Read-only comparator `main@7b36b2495cc4f4132caf25705f8d8be5d03d2611`.
- Environment: Windows 10.0.26300, PowerShell 7.7.1, Git 2.56.0.windows.3, gh 2.103.2; 18 Dec 2026. No build, test, cargo, cargo-deny or advisory scan, CI dispatch, integration or release command was run. External access was limited to read-only GitHub API `GET` requests and one OSV `querybatch` request for the baseline's registry packages.

## Outcome and work performed

**REV decision: NOT ACCEPTED FOR CLOSURE; HELD FOR OWNER-HELD ROUTES. The EX submission is an accurate and complete record of the evidence obtainable through lawful routes on the recorded host, and every claim that can be checked against the repository, the remote or public advisory data was confirmed. AC2, AC3, AC5 and AC6 are met and AC4 is met on the security scan. AC1 is not met: exact-baseline two-host `verify` evidence, AVIF oracle measurements and a full mandatory-test pass on a lawful Windows host are absent. The advisory hold (R2) is not triggered. No EX rework is directed and attempt 1 is not a failed attempt, because the missing evidence depends on routes reserved to the Owner. M1-01 stays open. This review grants no EX authority, integration, D-DEP approval, reserved decision or release.**

| Item | Result |
|---|---|
| Dispatch and live state | Live tip equalled the pin at entry. The subject order was authorised, executed and submitted consistently: the S11 record conforms to `.seaop/schemas/stream.schema.json` on comparison (13 required keys, no additional key, allowed status and actor values, `candidate_sha` null as documented for the evidence-only order) and `record_revision` moved once from 1 to 2 |
| Framework integrity | Manifest `0.9-pilot`: exact inventory of 33 files; 32 of 32 entries match by SHA-256 of raw Git bytes at the pin and 32 of 32 by disk bytes |
| Submission integrity | Commit `8857a0a` changes only the EX report and the S11 record. No product, test, manifest, lockfile or workflow path changed. The remote baseline branch is still `9a5a38be` and no `solo-wo-m1-01-r01` branch exists |
| Repository-checkable claims | Confirmed: baseline tree and parent; workflow blobs `8933fb2f` (baseline) and `76a9c0fa` (`main` and communication); `rustix` commit `65656f11` (11 Nov 2026, manifest and lock only) is an ancestor of the baseline; `70624006..9a5a38be` differs in four governance files only; every cited baseline pin and line number; charter section 6A.2 literals; workflow triggers, the `verify` matrix and the event-conditioned oracle job (lines 3150 to 3151); the five failing tests, the N102 canaries, the tripwire strings and the oracle goldens |
| Pin-authority enumeration (AC3) | Confirmed against the accepted-history ledger `9a5a38be:.documents/plan/history/accepted.md`: authority for `serde` and `serde_json` (R104 not accepted, R105 accepted bounded, the 9 Dec 2026 R119 increment); no `rustix` version-change entry and no entry naming `gif`, `quick-xml`, `svgtypes`, `oxideav-avif`, `libdav1d`, `libc` or `getrlimit`; no other 6A.2 literal differs |
| Security and currency (AC2, AC4, R2) | Supplied by EX and not re-run: cargo-deny 0.20.2 with 0 errors and 0 warnings over four classes. Re-checked independently: OSV returned 0 vulnerabilities for the 100 registry packages (04:16 UTC). The cargo-deny 0.20.2 Windows archive digest and advisory-db commit `79da0be` match the submission. The scheduled recheck on `main` (run `49832900676`, failure at `84b346ae`) concerns the divergent `main` lock and is not baseline evidence |
| GitHub evidence (R1, N1) | Confirmed: 0 runs at `9a5a38be`. The latest run on the baseline branch is `48779579102` (push, success, `70624006`, 11 Dec 2026). No manual dispatch exists on that branch, and a manual dispatch would run `verify` only |

## Changed paths and exact revisions

- New `.docs/reports/S11/rev-m1-01/execution-report.md` (this report) and `.docs/state/streams/S11.yaml` (record_revision 3, status `blocked`, actor OWN). Both are committed together on `seaop/communication` against the checked parent `8857a0afc74c7fd3b758f20bf5bcba4efbef8787` and pushed by normal fast-forward. No other path changed. No record is retired: the EX report and the subject assignment and handoff are still needed for the resumed submission. The publication SHA and the post-publication readback are reported in the Owner return.

## Acceptance criteria and verification evidence

Observed by REV in this run unless marked supplied.

| Criterion | EX status | REV assessment |
|---|---|---|
| AC1 exact-revision two-host, oracle, architecture and security results | Partial | Agreed: not met. The local Windows results are supplied by EX and run on target `x86_64-pc-windows-gnullvm`, not the CI `windows-2025` MSVC target. The mandatory test command exits 101 on that host. Linux-host and oracle-measurement evidence is absent |
| AC2 current cargo-deny 0.20.2 evidence | Met | Agreed on the supplied cargo-deny evidence, corroborated by the independent OSV result. The lock is unchanged (digest note P1) |
| AC3 every 6A.2 deviation enumerated with authority or a stated gap | Met | Confirmed by inspection of the baseline manifests, the charter and the ledger |
| AC4 no untriaged material warning and no malicious or applicable critical or high vulnerability | Met on the security scan | Agreed for the scan. The part that depends on a complete warning-free test run stays open with AC1 |
| AC5 R119 and MIG-03A not re-accepted; baseline not treated as promotion | Met | Confirmed: the references are evidence only |
| AC6 advisory hold recorded if triggered | Not triggered | Agreed: EX found no advisory and the independent query found none, so the hold is not activated |

- R1 and N1: the submission names its route per evidence class, records the Linux-host and oracle results as explicit gaps and holds them for the Owner, as required.
- R2 and N2: the unnamed pins and the `libdav1d` decoder difference are enumerated with stated gaps. No pin was changed.

## Findings

- **G1, governance, routed to EP (no effect on the reviewed evidence).** The review-commission records for this review were not issued: the live tip holds no REV assignment or handoff for M1-01, and an issuer allocated no REV alias or slot. The review rests on the explicit Owner instruction recorded under Run identity. EP should record the commission and allocation for this review in the form it decides and apply normal issuance to later reviews.
- **P1, evidence precision (no gate effect).** The submission gives the `Cargo.lock` SHA-256 as `b13ee98c34237660aa823abdfcc136e6101be8eb2252c6ee010dc99c00c78946`. That value is the digest of the baseline lock after Git's Windows line-ending conversion on checkout (964 line endings converted, 25,059 bytes), which REV reproduced exactly. The raw Git blob `9a5a38be:Cargo.lock` (24,095 bytes) has SHA-256 `e891181e22e086c7d05e5428c0ba17a1261cea9f993be2044fc3b92d9c268ea3` and is identical at `70624006`. The submission does not state which form it hashed; its before-and-after comparison is unaffected.
- **P2, evidence precision (no gate effect).** The lock has 104 package entries: 100 with a crates.io registry source and the 4 workspace members without one. The submission describes these as 104 locked crates.io name-version pairs, which is imprecise. REV's query covered the 100 registry packages.
- **O1, open point for EP and MCA (not an EX defect).** Criterion 7B(e2) of the A1 standard at `fa7a4188de69e052dc1cb8f3fab289306226e0bf:.documents/SOP/sop-architect.md` makes version currency a tested attribute. Neither the order's acceptance criteria nor the submission records the currently published stable version and support status of each pinned component. Three open Dependabot version-update pull requests against `main` (#2 `syn` 3.0.10, #3 `svgtypes` 0.16.2, #4 `windows-sys` 0.101.0) show newer upstream releases for three baseline pins, and Dependabot alerts are disabled for the repository. Whether M1-01 must carry an explicit currency statement belongs to the EP and MCA pin-authority and planning decision. None of these updates is accepted, merged or authorised.
- **O2, hygiene observation (no gate effect).** `.temp` is absent and the rustup directory holds only the MSVC toolchain, as the submission states. The cargo home also holds three cargo-internal dotfiles that the submission's inventory omits: `.global-cache`, `.package-cache` and `.package-cache-mutate`. The last two last changed before the EX run. The last write to `.global-cache` falls inside the EX run window and is equally consistent with the IDE rust-analyzer process, so no EX residue is asserted.

## Deviations, blockers and not-run checks

- Blocker on AC1, held for the Owner: (a) the R1 route for two-host `verify` evidence at the exact baseline; (b) the AVIF oracle measurement, by a native run of the pinned `reference_oracle.py` or an explicit Owner acceptance of the gap; (c) a lawful Windows host for the five tests that need `SeCreateSymbolicLinkPrivilege` and for confirmation of the CI MSVC target.
- Not run by design: any build, test, lint, cargo-deny or advisory scan; any CI dispatch, workflow or trigger edit, branch creation, push to a technical ref, pull request, integration, release or paid processing. The run outputs in the EX report (test counts, timings, artefact digests, cargo-deny and OSV output) are supplied by EX and were not re-run.
- Not claimed: any security clearance beyond the recorded EX scan and the REV OSV query at their stated times; the actual serving model; how GitHub serves a manual dispatch on a non-default branch.
- The Dependabot-alerts query was refused because alerts are disabled for the repository. No repository setting or authorisation scope was changed.

## Workspace, documentation parity and hygiene

- Entry: branch `seaop/communication` at `8857a0a`, equal to the remote tip; clean apart from the ignored `target/` directory (680 files at entry); one worktree, no stash, no `.temp`.
- This run created no scratch directory, build output or system-temp file; the Git object store was read in memory. Two of this run's own read-only `git log` and `git branch` calls stalled in a pager because paging was not disabled first. The six run-owned processes were stopped and none remained at the last check. Harness-owned Cline logs in system temp were not touched.
- Local and remote documentation parity before publication: the checkout equals the pin. Parity and readback after publication are reported in the Owner return.

## Remaining work and next handoff

- Owner: decide how to resume the held attempt 1 checkpoint at `9a5a38be`. The options are to perform the manual `workflow_dispatch` of the unchanged workflow on `solo-wo-118-avif-v4-r01` or to provide a native Linux host for the `verify` evidence; to provide a native run of the pinned oracle or to accept the oracle-measurement gap explicitly; and to designate a Windows host able to run the five privilege-dependent tests and confirm the MSVC target.
- EP: act on G1; record the bounded disposition of the pin-authority gaps (`rustix`, `gif`, `quick-xml`, `svgtypes`, `oxideav-avif` against the `libdav1d` charter row, `libc`) with MCA and the Owner where a dependency change is proposed; consider O1; and issue the continuation authorisation under which EX records the resulting run IDs and evidence.
- REV: review the resumed submission. M1-09 and M1-08 remain unauthorised drafts, and their authorisation is a separate EP decision under the plan.
- REV creates no assignment or handoff (no assignment authority). The proposed next route is returned to the Owner for the authorised issuer.
