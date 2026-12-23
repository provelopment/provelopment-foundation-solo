# Execution report

## Run identity

| Field | Value |
|---|---|
| Actor / role | **EP** |
| Assignment / handoff | Owner dispatch *SEAOP — N102 closure and M1-02 progression*, §3; the authorisation route is fixed at execution plan §4.29.7 |
| Stream / attempt | **S14** / authorisation act, following N102 closure; M1-02 **technical attempt 3** authorised |
| Class / mode | documentation-only **progression authorisation**. No implementation, integration, CI dispatch, build, test, scan, ETW, diagnostic act or promotion |
| Model declaration | `MODEL RECOMENDED: deepseek-v4.1-flash`; the serving provider and tag are not observable from inside the run and are **not claimed** (G09) |
| Instruments produced | `.docs/assignments/M1-02-EX.md` **r3 (AUTHORISED)**, `.docs/handoffs/HO-M1-02-EX.md` **r4**, `.docs/state/streams/S14.yaml` **`record_revision: 13`**, execution plan **r42 §4.31** |
| Code refs | base and target `2e6443950d597468e919ecf8c7cc17a8c82e70cd`, tree `0280c0683ce04c3c4f91fe2d35573eafe17332da`; preserved candidate `1f33e5fc330a5cb8818425b3394a88c3036fbae3`, tree `b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a`; new candidate branch `solo-wo-m1-02-r03`; `main` `7b36b2495cc4f4132caf25705f8d8be5d03d2611` |
| Workspace / slot | alias `solo-ep-n102-closure` (same run); slot `.docs/reports/S14/ep-m1-02-progression/execution-report.md` (new, exclusive) |

## 1. Why this act is separate

The N102 resolution and closure transaction was performed first, published, and verified by readback (the closure report `.docs/reports/S51/ep-n102-resolution-01-closure/execution-report.md` and plan §4.30, with the retirement following in its own verified transaction). §4.29.7 requires the M1-02 progression authorisation to be issued **after** that transaction and **not inside it**. This run is that separate act. It is not a continuation of N102, and **M1-02 inherits nothing from N102**.

## 2. The reconciled base, established from the objects

| Fact | Observation |
|---|---|
| Integrated target tip, re-read from the remote at issue | `refs/heads/solo-wo-118-avif-v4-r01` = `2e6443950d597468e919ecf8c7cc17a8c82e70cd` |
| Integrated tree | `0280c0683ce04c3c4f91fe2d35573eafe17332da`, single parent `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` |
| Preserved M1-02 candidate | `solo-wo-m1-02-r01@1f33e5fc330a5cb8818425b3394a88c3036fbae3`, tree `b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a`, single parent `129b9df017146f2df440db60f00698176a13ee17` — **unmoved** |
| Merge base of the two | exactly `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` |
| Ancestry, both directions | `1f33e5fc…` is **not** an ancestor of `2e64439…`, and `2e64439…` is **not** an ancestor of `1f33e5fc…` |
| Cumulative deliverable of the preserved candidate | exactly `A crates/solo-adapters/tests/publication_artefact_framing.rs` (1,313) and `A crates/solo-cli/tests/publication_artefact_payload_framing.rs` (1,028) |

**Consequence, stated as a fact rather than a preference.** The preserved candidate and the integrated revision are **sibling lines**. Advancing the target to `1f33e5fc…` would **not** be a fast-forward, and no non-fast-forward integration is authorised anywhere in this plan. **A fresh M1-02 candidate on `2e64439…` is required**, and it is a **re-founding, not a re-authoring**: the same two added test files, byte-identical at blobs `4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3` and `236c19f7fa35385a597a5604af5392beb9598ced`, and nothing else.

## 3. Attempt accounting

Attempt 1 produced `129b9df0…`; corrective attempt 2 produced `1f33e5fc…`. **Technical attempt 3 is UNSPENT at issue.** It is consumed **only** when the fresh candidate is constructed and submitted. The counter is **not** reset to 1, the objective is **not** renamed, and no clean ledger is manufactured. If attempt 3 fails review, the escalation and exhaustion rules apply as written. If the fresh candidate cannot be produced inside the boundary, attempt 3 is **not** consumed and the order returns to EP.

## 4. `C-2` — exact disposition

**Not satisfied as written, and not recorded as satisfied.** The four named commands — `publication_artefact_payload_framing`, `publication_artefact_framing`, `--lib`, `governed_v2_package` — were never separately invoked at `1f33e5fc…`, and the accepted review said so plainly. **This decision does not retroactively validate attempt 2 and does not amend the contract retrospectively.**

`C-2`'s second limb is exercised **prospectively, for the fresh candidate only**: where a build-capable host is available the four commands are run individually with verbatim records; where none is available, each of the four items must be evidenced **individually per host** by that target's own `Running` and `test result:` lines from the unchanged free CI run. **Aggregated totals are not acceptable evidence** for those items, and the workspace all-targets suite remains the **additional** gate it always was — an execution vehicle for per-item evidence, never a substitute for it.

## 5. `C-3` — exact disposition

**Not discharged by the N102 closure, and carried as a mandatory acceptance limb.** `C-3` requires a fresh authorised verification that reaches Windows steps **59/61/63/64/66** with the gate set intact — resolve the block, never route around it — and independence forbids inheriting any N102 result. N102's closure changes **reachability**, not satisfaction: those steps are now reachable for the first time on this line, so the fresh candidate's unchanged two-host run must **actually execute** them and the submission must record their per-host outcomes. **No step may be reordered, skipped, weakened, filtered or made `continue-on-error`**, and a Windows job that aborts before them is a **failed limb**, not a conditional pass.

## 6. Independence

M1-02 progression is **not** a consequence of N102 closing. `AC1`–`AC8` with the binding `C1` definition, the twelve `AC5-P` items, `C2-1`/`C2-2` and the discharged `E1`/`E2` corrections are **retained unchanged** and are reviewed at the fresh candidate. **No N102 gate result may stand as an M1-02 pass**, and the closure decision is context only.

## 7. Preserved obligations

`NF-05` remains an open GAP and is never a pass; `F1`–`F6` remain undisposed; `D-PIN-01`/S50 stays at `record_revision: 5`; `D-1`, permanent-checkout reconciliation and the model-framework matter are untouched; `D-Target`, release, deployment and paid processing remain Owner-reserved. **§4.9 and its seven AC4 clauses remain byte-identical and binding.** The preserved candidate `1f33e5fc…` and its branch are unmoved, and the closed N102 candidate branch is untouched.

## 8. `M1-03`

**Unaffected.** `M1-03-EX` r2 remains **AUTHORISED — EXECUTABLE**, `N102-FREE`, at S15 `record_revision: 3`, alias `solo-ex-m1-03`, base `cbfc2ffe…`, candidate branch `solo-wo-m1-03-r01`. Its independence is preserved and nothing in this record authorises, delays, narrows or widens it. **One prospectively recorded interaction, not a dependency:** whichever of M1-02 and M1-03 integrates first advances the target tip, so the other must then re-found its candidate on the new tip; that requirement is stated in each order's own future integration authorisation and is not created here.

## 9. Not run, and not authorised

No build, test, lint, `cargo-deny`, advisory scan, CI dispatch or reproduction run. No integration, promotion, release or deployment. No ETW or diagnostic act. No product, test, workflow, manifest, lockfile or fixture change. No unrelated planning or framework amendment; `.seaop/` untouched.

## 10. Workspace and publication

Measured at entry and re-measured at exit. Publication applies **§4.18** in full and would apply **§4.19** on any failure or uncertain remote state: declared UTF-8-without-BOM/LF normalisation, `hash-object -w --no-filters` with identifier, existence and type validation, an isolated `GIT_INDEX_FILE` inside the run scratch and outside `.git/`, an exact staged path list with a status per path, the commit parent asserted from the commit object, ancestry proved for fast-forward, the resolved refspec printed and inspected before invocation and built by explicit concatenation, a normal non-forced push to the single authorised destination, and the isolated index removed with `GIT_INDEX_FILE` unset before any normal status check.

**Per §4.18.3 this report does not state its own commit, tree or blob identifier, its post-publication readback or its post-publication cleanup.** Those observations are returned in the EP Owner return.

## 11. Next route

**EX** executes `M1-02-EX` r3 — the re-founding run — at alias `solo-ex-m1-02-r03`, slot `.docs/reports/S14/ex-m1-02-r03/execution-report.md`, base `2e64439…`, branch `solo-wo-m1-02-r03`, under handoff `HO-M1-02-EX.md` r4. On return, EP consumes the submission without self-accepting and commissions an independent REV outcome review; integration then requires its own separate authorisation.
