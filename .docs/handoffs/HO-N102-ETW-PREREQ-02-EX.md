# Handoff HO-N102-ETW-PREREQ-02-EX r1 — READINESS REVIEW COMMISSIONED — ETW harness corrective engineering and regression tests (S51)

- **From / to role / action / access mode:** EP → **REV** (readiness review of the subject order) and, after that disposition, **EX** (execution of the reviewed order) / corrective engineering of a verification instrument / **local-review, then local execution**, with report publication by local Git.
- **Repo URL / stream / assignment ID + revision:** https://github.com/provelopment/provelopment-foundation-solo / **S51** / `N102-ETW-PREREQ-02-EX` **r1** — subordinate to the registered order `N102-DIAG-01`; **not** a register row and the register stays **38**.
- **Communication ref / code refs and SHAs:** `seaop/communication` — the exact publication SHA is stated in the EP return and **must be read from the live tip at entry, never predicted here**. Pinned defect record: the r4 return `.docs/reports/S51/ex-n102-etw-prereq-03/execution-report.md` (§9, §21 `D-2`, `D-3`, `L-1`) and the confirmation `.docs/reports/S51/rev-n102-etw-prereq-01-confirm-02/execution-report.md` (§13, §15, §16) at `28d36aa2fe7c092ecc9b24ee685f759421bec324`. Code reference: base `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; candidate branch `solo-wo-n102-etw-prereq-02-r01`. `main` `7b36b2495cc4f4132caf25705f8d8be5d03d2611` is Owner-reserved and untouched.
- **Workspace alias / report slot / subject order / state / attempt:** alias **`solo-ex-n102-etw-prereq-02`** (exact private root only in the private Owner dispatch); report slot **`.docs/reports/S51/ex-n102-etw-prereq-02b/execution-report.md`** (new slot; the `-01`, `-02` and `-03` slots are never written or amended); subject order **`N102-DIAG-01`**; state **`.docs/state/streams/S51.yaml`**; attempt **1**.
- **Read:** `AGENTS.md`; `.seaop/roles/ex.md`; `.seaop/procedures/ex.md`; `.seaop/skills/git-github/SKILL.md`; `.seaop/skills/model-allocation/SKILL.md`; `.seaop/skills/software-engineering/SKILL.md`; `.seaop/skills/verification/SKILL.md`.
- **Receiving-role assignment / required pinned evidence:** `.docs/assignments/N102-ETW-PREREQ-02-EX.md` **r1**; `.docs/execution-plan.md` **r36** §4.25.1–§4.25.2, §4.25.6, §4.20.12, §4.18, §4.19, §4.9; the r4 return and its confirmation. No external document store is required or permitted.
- **Model capability / provider route / cloud authority / phase:** EX capability on the authorised local root; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; zero additional expenditure.
- **Required output / routing / authority:** **REV first**: assess readiness of `.docs/assignments/N102-ETW-PREREQ-02-EX.md` r1 and return ACCEPT / ACCEPT WITH CONDITIONS / REVISE to EP. **EX does not act until EP issues the post-readiness revision.** On execution: candidate `solo-wo-n102-etw-prereq-02-r01` from `cbfc2ffe`, `tools/etw-prereq/**` only, RT-1 to RT-5 self-test with actual output, report at the allocated slot published by local Git, return to EP. **No ETW session, no elevation, no `logman` invocation, no product change, no diagnostic execution and no integration are authorised by this order.**

## Owner copy-paste dispatch (render privately AFTER readback; never commit the private root or predict your own SHA)

```
ROLE: REV (readiness review of N102-ETW-PREREQ-02-EX r1 and M1-03-EX r1) | ACTION: readiness review, not implementation | STREAM: S15/S51
REPO: https://github.com/provelopment/provelopment-foundation-solo | MODE: local-review+direct-docs
LOCAL: <exact private permanent root in private dispatch>
COMM: seaop/communication@<verified live tip at entry> | CODE: base cbfc2ffe1162bb8c079b7e5c1478e08b9f079975
READ: AGENTS.md; .seaop/roles/rev.md; .seaop/procedures/rev.md; .docs/execution-plan.md r36 (4.9, 4.18, 4.19, 4.20.12, 4.25); the r4 ETW return and its confirmation
SKILLS: .seaop/skills/git-github/SKILL.md; .seaop/skills/model-allocation/SKILL.md; .seaop/skills/review-assurance/SKILL.md
MODEL: REV capability / deepseek-v4.1-flash / single readiness pass
ASSIGNMENT: .docs/assignments/EP-RECOVERY-01-REV-READY.md r1 | HANDOFF: .docs/handoffs/HO-EP-RECOVERY-01-REV-READY.md r1 | REPORT: .docs/reports/S15/rev-ep-recovery-01-ready/execution-report.md
Review readiness of both subject orders independently against the pinned evidence. Do not implement, do not execute any ETW session, do not authorise EX, and do not accept your own work. Publish the local-Git report and return the disposition to EP.
```

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
