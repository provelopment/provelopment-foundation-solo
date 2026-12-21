# Execution report — EP M1-02 corrective submission consumption, outcome-review commission and N102 risk disposition (S14, r21)

## Run identity

- **Role / class:** EP (Execution Planner); documentation-only planning, commission and risk-disposition run. No code, test, build, scan or CI action.
- **Dispatch:** Owner SEAOP dispatch, ROLE `EP`, ACTION "Consume M1-02 corrective EX submission, commission independent corrective outcome review attempt 2, and formally disposition the observed N102 recurrence under the binding AC4 resume conditions", STREAM `S14`, SUBJECT ORDER `M1-02-EX r2`, TECHNICAL ATTEMPT `2 of 3`, MODE `local-only, documentation-only`, workspace alias **`solo-ep-m1-02-corrective-review-authorise`**, report slot `.docs/reports/S14/ep-m1-02-corrective-review-authorisation/execution-report.md`.
- **Authority:** EP role authority (`.seaop/roles/ep.md`, `.seaop/procedures/ep.md`) over `.docs/execution-plan.md`, assignments, stream allocation, own reports/handoffs, and the review commission. No implementation, integration, closure, retirement, release or `main`-promotion authority (G03, G10).
- **Model declaration / serving session (G09):** the dispatch declared `MODEL RECOMENDED: deepseek-v4.1-flash`. The model, provider, catalogue tag, entitlement and credits **actually serving this session are not observable from inside the run** and are **not** claimed. No catalogue query, provider fallback or switch, overage, paid processing or framework waiver was performed. All findings derive from Git objects and published evidence and are independent of the serving route.
- **Repository / communication:** `https://github.com/provelopment/provelopment-foundation-solo`; live communication tip at entry **`d635cb33a2ca7fd76678b4c374960666babd1df7`** (verified by `git ls-remote` and object read), parent `3c2f1daf3b172da364883ddfe90ed3afd3b9b142`, tree `1baf25d433290f58d98c10256a1e650252e84721`. This run's publication SHA is reported in the Owner return and never predicted here.
- **Code refs (read-only):** candidate `solo-wo-m1-02-r01@1f33e5fc330a5cb8818425b3394a88c3036fbae3` (tree `b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a`, parent `129b9df0…`); base `solo-wo-118-avif-v4-r01@cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (tree `6ba6d6b5447624e006340540ff59856074e23fe5`); comparator `main@7b36b2495cc4f4132caf25705f8d8be5d03d2611`. No target was advanced.
- **Environment:** Microsoft Windows NT 10.0.26300.0; PowerShell 7.7.1; Git 2.56.0.windows.3; date 2026-12-21.

## Outcome and work performed

**Outcome: the submission is CONSUMED and COMMISSIONED FOR INDEPENDENT OUTCOME REVIEW ATTEMPT 2; it is NOT accepted, NOT integration-ready and NOT closure-eligible, because the mandatory Windows N102 gate failed at the candidate.** EP performed six bounded acts:

1. **Entry validation and authority check.** Verified repository identity, the single permanent project root and single worktree, the live communication tip against the dispatch pin, the candidate/parent/tree, the integrated base, `main`, S14 `record_revision: 7` (`authorised`, actor EX, attempt 2) and S50 `record_revision: 5` (`submitted-for-review`, actor OWN, unchanged), the authorised `M1-02-EX` r2 / `HO-M1-02-EX` r3 blobs, the absence of the review-02 slot, and the framework manifest. No superseded or stale assignment was accepted as authority.
2. **Submission verification.** Confirmed the publication delta (`24` added paths under `.docs/reports/S14/ex-m1-02-corrective/`, `0` modified, `0` deleted), the report blob `8b78e4c8c360fc89a171436389f3ac0a364ad76c`, and the presence of **23** evidence companions — distinct from the 1,700 KB raw log and JSON artefacts it contains.
3. **Corrective technical boundary verification (independent).** Confirmed one added technical file, its blob `236c19f7…`, **43,112 bytes**, **1,028 lines** and file SHA-256 `4108354b…` over raw Git bytes; the cumulative delta of two added test files and 2,341 insertions with zero modifications and zero deletions; and the byte-identical preservation of the reviewed target, production module, workflow, `governed_v2_package.rs`, `crates/solo-cli/Cargo.toml`, catalogue, both approved fixtures, the N102 test file and `Cargo.lock` at base, reviewed candidate and corrective candidate.
4. **Independent evidence checks.** Re-derived the two fixture source digests and the catalogue digest from raw Git bytes (439 / 482 bytes; `bf4377df…`, `cb742a3b…`, `ad8ea718…`); confirmed the five-run ancestry `cbfc2ffe → 8c2eea3f → e84b41d8 → 9505f692 → 0b04b982 → 129b9df0 → 1f33e5fc` and the E2 git facts; confirmed that line 3237 of the unchanged N102 test blob `f1b48818…` is exactly the reported `.expect("bounded event probe answer from the real child")`; confirmed that the candidate source contains **no** hard-coded expectation value (`b3b9efe4…`, `ce9ea48a…`, `021554e7…`, `12d04bbe…`, `438`, `496` all occur zero times) and names the prohibited helpers only in doc comments.
5. **Commission and disposition.** Issued `.docs/assignments/M1-02-REV-REVIEW-02.md` **r1 AUTHORISED** with `.docs/handoffs/HO-M1-02-REV-REVIEW-02.md`, alias `solo-rev-m1-02-review-02`, slot `.docs/reports/S14/rev-m1-02-review-02/execution-report.md`, review attempt 2, product-read-only; replaced S14 at `record_revision: 8` (`submitted-for-review`, actor REV, attempt 2) and advanced the execution plan to **r21** with the N102 recurrence, the integration hold and the proposed (unregistered) follow-on order recorded.
6. **Risk disposition.** Applied §4.9 verbatim, recorded the failure's location on the corrective candidate line rather than the unchanged baseline, assessed both reopening limbs, held the order against integration regardless of trigger interpretation, and preserved all seven conditions unchanged.

## Entry and submission validation (observed)

| Item | Required | Observed |
|---|---|---|
| Repository / root | `provelopment/provelopment-foundation-solo`, one permanent root | origin URLs match; the working tree is the established root; `git worktree list` shows one entry |
| Live communication tip | `d635cb33a2ca7fd76678b4c374960666babd1df7` | `origin/seaop/communication` resolves exactly; object present locally; tree `1baf25d4…`, parent `3c2f1daf…` |
| Candidate / parent / tree | `1f33e5fc…`, `129b9df0…`, `b1b2d12e…` | exact; `origin/solo-wo-m1-02-r01` = `1f33e5fc…` |
| Integrated base / comparator | `cbfc2ffe…` / `7b36b249…` | both unchanged |
| Framework manifest | `0.9-pilot`, 32 entries, SHA-256 over raw Git bytes, exact case-sensitive inventory | **32/32 match, 0 mismatches**; declared set equals the live inventory (32 = 31 `.seaop` files + `AGENTS.md`; `manifest.json` the excluded container); disk `manifest.json` hash equals the Git-bytes hash `9a722ba2…` |
| S14 / S50 state | r7 `authorised` EX attempt 2 / r5 `submitted-for-review` OWN | exact (S14 blob `a5a3840a…`); S50 read-only and unchanged |
| Assignment / handoff | `M1-02-EX` r2 AUTHORISED / `HO-M1-02-EX` r3 | blobs `a273a53e…` / `e25c3624…`, exact |
| Publication delta | 24 added paths under the corrective slot, zero modified or deleted | exactly 24 `A` entries; `24 files changed, 10,780 insertions(+)` |
| Report blob | `8b78e4c8c360fc89a171436389f3ac0a364ad76c` | exact; 547 lines |
| Review-02 slot | allocated and absent | absent at `d635cb33` (assignment, handoff and slot all absent) |
| Exclusivity | no competing M1-02 commission | no other M1-02 review, corrective or integration order exists at the tip |

A manifest hash match proves neither authority nor readiness and is recorded as an integrity check only. All pinned material was read from the Git object store; the stale working tree was never used as authority.

## Corrective technical boundary — independent verification

| Property | Result |
|---|---|
| `git diff --name-status 129b9df0..1f33e5fc` | exactly `A crates/solo-cli/tests/publication_artefact_payload_framing.rs` |
| `git diff --stat 129b9df0..1f33e5fc` | `1 file changed, 1028 insertions(+)` |
| `git diff --name-status/-stat cbfc2ffe..1f33e5fc` | `A` reviewed target, `A` payload target; `2 files changed, 2341 insertions(+)`; **zero** modified, **zero** deleted |
| New blob size / lines | object size `43112`; extracted bytes `43112`; line-oriented count **1,028** |
| New blob SHA-256 | `4108354bc6411a160a7daf4e5b04ed38d96a5d9cb0811019dad3aa52c76823b5` (matches the expected value) |
| Reviewed target / production / workflow | `4e3dd937…`, `5748f859…`, `8933fb2f…` — identical at base, `129b9df0` and `1f33e5fc` |
| `governed_v2_package.rs` / `crates/solo-cli/Cargo.toml` | `0e112f42…` / `9debd550…` — identical at all three revisions |
| Catalogue / fixtures / `Cargo.lock` | `a02db160…`; `c407077e…` 439 B; `3d738af7…` 482 B; `77f21645…` — identical |
| Media-worker test | `f1b48818…` — identical at all three revisions |
| Source-level expectation audit | prohibited helpers only in doc comments (lines 21–22, 614); binding route present; **no** expected value hard-coded anywhere in the file |

## Verification evidence read (not executed by EP)

`rust-verify` run **`50810943976`** (`workflow_dispatch`, head `1f33e5fc…`, created 2026-12-21T13:26:53Z): `verify (ubuntu-24.04)` job **`156808620667` success**; `verify (windows-2025)` job **`156808621155` failure**; `avif-reference-oracle` job **`156808623051` skipped**. The two new cases passed on both hosts inside the workspace all-targets step. The `m1_02_payload` evidence lines report, identically on both hosts, payload digests `b3b9efe4…` (438 bytes) and `ce9ea48a…` (496 bytes), independently authored inventory digests `021554e7…` and `12d04bbe…`, `payload_distinct/candidate_distinct/manifest_distinct/page_distinct/inventory_distinct/rows_exact/media_exact` all true, `reload_own=accepted`, both cross-root refusals `corrupt-record/expected-inventory-digest`, and `leakage=none`. EP read these as **claims to be adjudicated by REV**, not as accepted findings.

**A1 as reported:** `cargo-deny 0.20.2` (Linux archive `9f12ed4c…`, Windows archive `975a2214…`), RustSec `6fe4086e32f60eab01f048dee05c271c9b681994`, fetched 13:27:14Z / 13:27:25Z, `advisories ok: 0 errors, 0 warnings, 0 notes`, `bans/licenses/sources ok`, negative control fired, no R2 hold. **No version-exact OSV-style query is present in this attempt**, unlike attempt 1; REV must determine whether the authorised A1 obligation is fully met.

## N102 recurrence — exact evidence and the binding AC4 disposition

**Observed gate failure (authoritative).** `Windows N102 event-identity repeatability (Windows only, 12 runs)`, step **57** of Windows job **`156808621155`**, **FAILED on repetition 1**:

```
N102 event-identity stress failed on repetition 1
thread 'n102::n102_01_extra_inheritable_handle_is_excluded' (2804) panicked at
  crates\solo-cli\tests\media_worker_host_smoke.rs:3237:14:
bounded event probe answer from the real child: Worker(WriteFailed)
```

**Facts EP verified independently.** The failing case identity is `n102::n102_01_extra_inheritable_handle_is_excluded`; the reported location is exact (line 3237 of blob `f1b48818…` is the `.expect("bounded event probe answer from the real child")`); the six isolation canaries passed at step 56 (`N102 gate: six required canaries executed and passed.`); the **same case passed twice earlier in the same run** (step 17 at 13:29:56Z inside the workspace test step, and step 56 at 13:31:38Z with `extra_event_signaled=false control_event_signaled=false local_witness=true parent_positive_control=true child_pid=7824`); the failure followed 0.5 s later; the N102 test file, the media-worker production path, the workflow and every gate definition are byte-identical to the base and the reviewed candidate; and the run's own census shows the Windows job aborted at step 57 with steps 58–71 `skipped`.

**Applicability of §4.9.** The failure occurred on the **corrective candidate** `1f33e5fc…`, not on the unchanged integrated baseline `cbfc2ffe…`; reopening limb (a) names a failure "on the baseline line" and limb (b) names "any change touching the media-worker isolation/probe path", and this order changed neither the path nor the workflow. **Neither limb is literally satisfied.** That reading does not soften anything: condition 1 makes the gate mandatory and fail-closed on **every** verification of the media-worker path, and it failed here. Condition 2 forbids describing the risk as resolved (the 4-repetition M1-08 result cannot distinguish a rare fault; 95 % upper bound ≈52.7 %). Condition 3 requires a separate authorised remediation order for any production correction. Condition 4 requires a fresh authorised bounded order with its own budget, stop rule and host-load record for any further reproduction. Condition 5 keeps the risk re-examined. Condition 6 requires future matrix orders to record canary position downstream of the security gate and to supply native evidence only from a host able to build. Condition 7 confirms the gate authorises no remediation, integration, closure or technical order.

**Disposition (EP).** (i) The order is **HELD AGAINST INTEGRATION**: no acceptance, integration, closure, retirement or promotion can follow this submission while the mandatory gate is red. (ii) The **N102 risk is re-examined and remains unresolved**; no root cause is asserted, and the unchanged test blob does not conclusively establish causal independence from the corrective test (the new test does exercise the confined inspector, so an interaction cannot be excluded on source identity alone). (iii) **No gate was edited, skipped, reordered, weakened or waived**, and **no opportunistic rerun** is authorised to obtain a green result. (iv) **M1-02 technical attempt 3 is NOT consumed** — a mandatory-gate failure is not an M1-02 acceptance defect and must not be laundered into an extra attempt. (v) The historical **G11 closure of the bounded M1-08 investigation is not erased**; it was an accepted investigation, never a fault resolution. (vi) A **fresh authorised bounded order** is required before any renewed reproduction, and a **separate remediation order** before any production change.

## Observations recorded for REV adjudication (EP did not decide them)

- **EP-O1 — Windows gate table overstatement.** The submission's §8.2 table reports `success` in the Windows column for the architecture checker, refusal self-test, tripwire, release build and release CLI smoke, while its own census line and the authoritative step outcomes show those steps `skipped` after the abort at step 57. The census governs; the table overstates Windows completion. Materiality and effect are for REV.
- **EP-O2 — attempt-2 transcript presentation defect.** Entry 21 ends mid-sentence (`… were`) and its continuation appears after entry 45. Nothing is hidden by the gap in substance, but the transcript is not a clean verbatim record; REV must record it rather than silently repair it.
- **EP-O3 — A1 completeness.** No version-exact OSV-style advisory query accompanies the `cargo-deny` snapshot, unlike attempt 1. REV must decide whether the authorised A1 obligation is met by the configured gate alone.
- **EP-O4 — targeted commands.** The four named targeted Cargo commands were not separately invoked; their coverage rests on the workspace all-targets step. REV must adjudicate equivalence without retrospectively weakening the requirement.
- **EP-O5 — expected values first visible in CI.** The derived lengths and digests appear only at run time; the source contains no hard-coded expectation. EP's check supports the C2-1 claim, but the admissibility judgment is REV's.
- **EP-O6 — Windows verification incompleteness.** Because the job aborted, several mandatory plan §1 gates (release build, architecture checker and self-test, tripwires) did **not run on Windows at all** at this candidate. Even if N102 were ignored, the two-host gate set is incomplete on Windows; REV must record that as a separate verification-gate finding.

## Recommended N102 follow-on route (proposed; not registered, not authorised)

EP recommends a **separately registered bounded diagnostic order**, class **Spike** (as M1-08), `EX → REV`, proposed identifier **`N102-DIAG-01`**, stream **S51**. It is **not** added to the register in this revision: the remaining-work count stays **37** until the competent authority registers it (independent REV readiness for a proposed order, or the Owner where a reserved decision applies). On authorisation it becomes order 38.

- **Basis:** the observed mandatory-gate failure at `1f33e5fc…` (run `50810943976`, Windows job `156808621155`, step 57, repetition 1), §4.9 condition 4 (fresh bounded order) and condition 5 (re-examine on observed failure), and the fact that no root cause has ever been established (M1-08 closed as an investigation).
- **Dependencies:** none beyond the observed reproduction and a recorded host-load policy; the M1-02 corrective evidence and candidate are preserved; no dependency on M1-02 acceptance.
- **Scope:** bounded reproduction and diagnostic characterisation of `n102_01_extra_inheritable_handle_is_excluded` on **one explicitly authorised Windows host and one explicitly authorised candidate revision**; capture of child-process lifecycle, host-load state and typed failures; **no production change, no test weakening, no workflow edit, no gate edit**.
- **Budget and stop conditions:** an explicit bounded repetition count and wall-clock budget recorded before execution (M1-08 used four matrix repetitions / 72 canary executions / 13.47 s); a recorded host-load state; **no concurrent full-workspace build on the same host**; stop on the first unauthorised condition, host drift or budget exhaustion; **explicitly distinguish non-reproduction from resolution**.
- **Classification rule:** if at least three consistent observable failures or a deterministic cause emerge, the order must classify the cause and route correction; a production correction then requires a **separate authorised remediation order**. If it does not reproduce, the documented-limits conclusion applies and no resolution may be claimed.
- **Intended evidence:** verbatim commands, exit codes, hosts, timestamps, run/job ids, raw logs (with an ANSI-stripped companion), per-repetition outcomes, host-load record, and exact candidate and blob identities.
- **Independent readiness:** required before any EX execution; REV validates the order and budget and independently assesses the outcome.
- **Reserved routing:** architecture or scope change → MCA; workspace, compute, paid runners, deployment, release or target → Owner. **No diagnostic execution is launched in this session.**

## Changed paths and exact revisions

Published together on `seaop/communication` as **one** non-forced fast-forward commit parented on `d635cb33a2ca7fd76678b4c374960666babd1df7` (the publication SHA is reported in the Owner return, never predicted here):

- `.docs/execution-plan.md` — **replaced** at revision **r21** (status paragraph, §4 register header, §4.1 status paragraph and M1-02 row, §4.2 new submitted/commissioned block with the r20 block marked consumed, §4.3 topological note, §4.5 workspace aliases, a new r21 report-slot/state bullet with the r7 state clause marked superseded, §4.7 new N102 recurrence risk bullet and the proposed follow-on; **§4.9 unedited**).
- `.docs/assignments/M1-02-REV-REVIEW-02.md` — **new** (r1 AUTHORISED review commission).
- `.docs/handoffs/HO-M1-02-REV-REVIEW-02.md` — **new**.
- `.docs/state/streams/S14.yaml` — **replaced**, `record_revision: 7 → 8`, `status: submitted-for-review`, `actor: REV`, `attempt: 2`, `candidate_sha: 1f33e5fc…`, `workspace: solo-rev-m1-02-review-02`.
- `.docs/reports/S14/ep-m1-02-corrective-review-authorisation/execution-report.md` — **new** (this report).

**Not changed:** `.seaop/`, `AGENTS.md`, `.docs/project.md`, `.docs/architecture.md`, `.docs/plan.md`, the canonical `.docs/execution-report.md` (empty template), S50, the D-PIN-01 records, every existing assignment/handoff/report under `.docs/`, the M1-02 attempt-1 and corrective evidence, and all product, test, fixture, manifest, lockfile, workflow, `deny.toml` and pin files. **No record was retired** (no G11 retirement), no order was deleted, and the register count is unchanged at 37.

**Mechanics:** the five intended paths were authored inside the materialised `d635cb33…` tree, hashed with `git hash-object -w --path=…`, and committed through a scoped `GIT_INDEX_FILE` under `.temp/ep-m1-02-corrective-review-authorise/index/` seeded from `d635cb33…`, so only those paths differ. `GIT_INDEX_FILE` was cleared and verified unset before the permanent index was inspected; the commit is pushed by explicit SHA so the local branch is not advanced.

## Deviations, limitations and not-run checks

- **Observed:** every pin, blob, tree, diff, count, digest, manifest hash, state field, evidence line and step outcome recorded above.
- **Not run and not claimed:** no build, `cargo fmt`, `clippy`, `test`, `cargo-deny`, advisory scan, architecture checker, tripwire, release build, CI dispatch or N102 reproduction; no implementation or product write; no acceptance, integration, closure or retirement.
- **Permanent checkout (preserved, not reconciled).** The working tree remains at `b0541a2` on `seaop/communication`, **behind the live tip**, with its **five pre-existing tracked `.docs` deletions**, an untracked `.docs/reports/**` tree, and an untracked `.docs/state/streams/S14.yaml` that is **stale at `record_revision: 2`** (8,422 bytes). This run did **not** reconcile or overwrite any of it: the dispatch forbids checkout reconciliation, and permanent-checkout reconciliation remains an Owner-routed open obligation. Publication used Git objects and an isolated index only.
- **Remote-inspection effects (disclosed):** `git fetch origin` updated `.git/FETCH_HEAD` and remote-tracking refs (the local branch was 34 behind at entry and remains behind); no local branch, `HEAD`, normal index or working-tree file was moved or changed by this run.
- **Model observability (disclosed):** the serving model, provider, tag, entitlement and credits are not observable in-session and are not claimed.
- **Preserved obligations:** NF-05 open GAP; F1–F6; D-PIN-01 / S50 r5; the N102 unresolved risk and all seven binding AC4 conditions; D-1; permanent-checkout reconciliation; the model-framework governance matter; the Owner-reserved D-Target and release decisions; the original and corrective M1-02 evidence and the M1-08 closure pins.
- **No blocker** prevented this commission. The submission itself is blocked from integration by the observed mandatory gate failure.

## Workspace, documentation parity and hygiene

- **Workspace:** the one established permanent private project root (exact path only in the Owner return), alias `solo-ep-m1-02-corrective-review-authorise`. `git worktree list` shows one entry; no clone, worktree, sibling clone or alternate root was created; D-1 was not repeated.
- **Scratch:** one run-owned directory `.temp/ep-m1-02-corrective-review-authorise/` (materialised `.seaop`, `.docs` and `AGENTS.md` from raw Git bytes, extracted candidate and test blobs, the publication name-status capture, the isolated index and staging copies). It is **removed and verified absent** after publication and readback, reported in the Owner return; nothing was installed, no child process was left running, and no run-owned system-temp path was created.
- **Parity:** the published tree carries exactly the five intended documentation changes on top of `d635cb33…` and no product material. Communication materialisation was never mixed with technical checkout content; the permanent checkout is deliberately **not** claimed to be at parity (see the deviation above).

## Remaining work and next route

- **Immediate next Actor:** independent **REV** executing `.docs/assignments/M1-02-REV-REVIEW-02.md` r1 and `.docs/handoffs/HO-M1-02-REV-REVIEW-02.md` (alias `solo-rev-m1-02-review-02`, slot `.docs/reports/S14/rev-m1-02-review-02/execution-report.md`, S14 `record_revision: 8`, permanent private project root). **Product-read-only.**
- **Then:** EP consumes the REV decision and routes accordingly — a fresh authorised bounded `N102-DIAG-01` order (proposed, requiring registration and independent readiness), or an authorised route decision for M1-02 short of integration. M1-02 technical attempt 3 and any integration authorisation remain **unspent and unauthorised**.
- **Register:** **37** remaining orders; one proposed, unregistered follow-on (`N102-DIAG-01`) that would become order 38 only on authorisation.
- **Preserved:** AC4 N102 resume gate (§4.9, unedited), NF-05 GAP, F1–F6, D-PIN-01, `main`/D-Target, and all Owner-reserved decisions.





