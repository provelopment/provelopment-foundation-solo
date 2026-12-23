# Assignment N102-ETW-PREREQ-02-EX r1 — READINESS REVIEW COMMISSIONED — corrective engineering and regression tests for the ETW prerequisite harness (S51)

- **Role / class / milestone / stream:** EX / corrective engineering of a **verification instrument** (no product code, no product behaviour change) / subordinate to the registered order `N102-DIAG-01` / **S51**. Not a register row; the register stays **38**.
- **Authority decision / status:** issued by EP at r36 under the Owner direction of `EP-RECOVERY-01` ("N102 and the ETW orchestration defects are engineering problems to resolve"). Status: **READINESS REVIEW COMMISSIONED — EXECUTION NOT AUTHORISED** until the independent readiness disposition in `.docs/assignments/EP-RECOVERY-01-REV-READY.md` r1 is returned and EP has discharged any imposed conditions on a later revision. **EX must not act on this revision.** The **session part is additionally Owner-reserved** and is not authorised here (§6).
- **Required model capability / provider + tag / cloud authority / phase:** EX capability on the authorised permanent local project root; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; zero additional expenditure.
- **Objective / purpose:** the ETW prerequisite has now failed twice, at zero monetary cost but at the cost of two Owner-authorised operational starts, for **defects in its own control harness** rather than in the host, the configuration or the product. The harness has been **ad hoc run-scratch code with no version control, no review and no tests**, which is why the same class of defect recurred. This order fixes the five evidenced defects and makes the harness a **durable, reviewed, tested repository artefact** so the defects cannot silently return.
- **Pinned repository input paths / revisions:** `seaop/communication@28d36aa2fe7c092ecc9b24ee685f759421bec324` — the r4 return `.docs/reports/S51/ex-n102-etw-prereq-03/execution-report.md` (**§9, §21 D-2, D-3, L-1** are the defect record) and the narrow confirmation `.docs/reports/S51/rev-n102-etw-prereq-01-confirm-02/execution-report.md` (**§13, §15, §16** are the deficiency record and the recovery inputs). Governing: `.docs/execution-plan.md` **r36** §4.25.1–§4.25.2, §4.25.6, §4.20.12 (field-level evidence and privacy specification, binding and unchanged), §4.18 (consolidated publication control), §4.19 (recovery provision), §4.9 (the AC4 N102 resume gate, unchanged). Base code revision `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`. No external document store is referenced or permitted.
- **Scope — the five evidenced defects, and nothing else:**
  1. **Readiness is completion-signalled, not time-based.** Remove the fixed readiness window. Sequencing between the elevated inventory phase and the non-elevated stimulus gate must depend on a **positive completion signal** emitted by the inventory phase. A bounded absolute ceiling may exist only as a **fault stop** and must never grant readiness.
  2. **The operational start is inhibited on gate failure.** If readiness has not positively completed, `logman start` **must not be issued**. Fail-closed covers the start, not only the stimulus, so the single authorised start cannot be spent on a session that cannot produce the mandated evidence.
  3. **Complete inventory parsing.** Derive session names and provider lists from the tool's **own column structure** (widths taken from the separator row) or an equivalent structured source, so names that overflow the fixed-width column are still queried. The two-or-more-space column split is prohibited.
  4. **Three-way coverage accounting, never merged.** Each inventory reports separately, in **both entries and distinct names**: (a) not queried, (b) queried but emitting no Provider section, (c) queried with a published provider list. Case (b) records the verbatim detail output, so a permitted NOT-EMITTED record can only follow a real read.
  5. **Evidence and privacy unchanged.** Plan §4.20.12 remains binding in full. No field, exclusion or bound is relaxed to make coverage easier; the permitted field set (session name, status, type, provider name, GUID, level, `KeywordsAny`) is retained.

## 1. Durability requirement — the harness must become a reviewed repository artefact

The harness is to be committed, for the first time, under **`tools/etw-prereq/`** on the candidate branch, containing: the harness source, a short `README.md` stating its purpose and exact invocation contract, the **pinned fixture files**, and a **self-test entry point** that runs without elevation and without starting any ETW session. **This is the primary corrective measure:** both previous failures were possible because the harness existed only in run scratch.

**Writes permitted:** `tools/etw-prereq/**` **only** (new directory). No `Cargo.toml`, `Cargo.lock`, `crates/**`, `.github/**`, manifest, workflow, `examples/**` or documentation change. The tooling must not be a Cargo workspace member and must not alter any build, test or CI behaviour.

## 2. Regression tests — required and observable

Fixtures are captured, sanitised `logman` outputs pinned into `tools/etw-prereq/fixtures/`. The self-test must prove, with reported output:

- **RT-1** Name extraction returns **every** listed session, including names that overflow the fixed-width column, and returns the **same set** as the separator-derived column parse. A fixture-driven negative case must demonstrate that the old two-or-more-space split loses the overflowing names.
- **RT-2** When the readiness signal is absent or a fault is recorded, the harness **does not issue** the start and reports the inhibition with a non-zero exit status.
- **RT-3** Readiness is granted **only** by the completion signal: a fixture with a long simulated inventory completes without any fixed-timing dependency, and a fixture with a withheld completion signal is **not** granted readiness even after a short inventory.
- **RT-4** Coverage accounting produces three separate counts — not queried, queried-but-non-emitting, queried-with-provider-list — in both entries and distinct names, and **never merges** them.
- **RT-5** The privacy projection emits only the §4.20.12 permitted fields from a fixture containing out-of-scope data, and the out-of-scope data does not appear in the output.

**AC-1** the self-test runs to completion with zero elevation and zero ETW session; **AC-2** RT-1 to RT-5 each pass and each has at least one negative case that fails as designed; **AC-3** the report publishes the actual self-test output, not a summary claim; **AC-4** no product, build, workflow or dependency file is touched.

## 3. Exclusions and mandatory constraints

- **No ETW session, no elevation, no `logman start`, no `tracerpt`, no capture and no decode are part of this order.** The session is a separate Owner-authorised act (§6).
- **No N102 product correction, no diagnostic preparation, no T0, no build, no repetition, no clock, no subject materialisation.**
- Do not change any criterion's **substance**. Correction 4 affects only **coverage accounting and the satisfiability of the mandated provider-list requirement for sessions whose detail output emits no Provider section**. If EX concludes that a criterion's **wording** must change rather than its evidence production, **stop and return to EP** — EP alone may revise an instrument, and any revision returns through readiness.
- Do not weaken, reinterpret or reopen the historical r2 and r4 verdicts; both remain as published.
- Publication applies plan §4.18 in full; on any failure or uncertain remote state, stop and route under §4.19.

## 4. Predecessors / gates

The r4 return and its narrow confirmation, both consumed by EP (§4.25.1). Readiness gate: independent REV disposition of this assignment. **The session part additionally requires fresh Owner authority** (`.docs/decisions/N102-ETW-PREREQ-02-OWNER-DECISION.md`) and a **separate EP authorisation on a later revision**.

## 5. Base / candidate / target / local workspace

Base **`cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`**; candidate branch **`solo-wo-n102-etw-prereq-02-r01`**; **no target integration** — the branch exists for durability and review, and any later integration requires its own authorisation. **`main` is Owner-reserved and must not be touched.** Workspace alias **`solo-ex-n102-etw-prereq-02`** (exact root only in the private Owner dispatch); run scratch `.temp/solo-ex-n102-etw-prereq-02/`; report slot **`.docs/reports/S51/ex-n102-etw-prereq-02b/execution-report.md`** (a new slot; the existing `ex-n102-etw-prereq-01`, `-02` and `-03` slots are never written, amended or overwritten).

## 6. The session part — not authorised here

After an accepted harness, **one** bounded elevated session with **one start attempt and no retry** may be executed **only** on fresh Owner authority and a separate EP authorisation, under the unchanged configuration (provider `Microsoft-Windows-Kernel-Process`, keyword `0x10`, explicit level `win:Informational`, one stimulus `C:\Windows\System32\cmd.exe /c exit 7`, ≤ 90 s, ≤ 32 MB bincirc, one elevation used only for start, stop and the two authoritative inventory reads), publishing **both** authoritative elevated inventories in full and **only** the stimulus lifecycle rows.

- **Required output paths:** the candidate branch and its exact commit SHA; the committed `tools/etw-prereq/` tree; `.docs/reports/S51/ex-n102-etw-prereq-02b/execution-report.md`; `.docs/state/streams/S51.yaml` update; return to EP with the actual self-test output and any blocker.
- **Route:** success → EP consumes the submission, commissions independent REV outcome review, and then decides whether to ask the Owner for the one session. Blocker → stop and return with the exact failing test and its evidence. Rework → EP increments the attempt and states the corrected criterion.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`


