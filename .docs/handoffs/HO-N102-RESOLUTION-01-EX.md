# Handoff HO-N102-RESOLUTION-01-EX r1 — NARROW READINESS COMMISSIONED — correct the underlying N102 probe failure (S51)

- **From / to role / action / access mode:** MCA → **REV** (narrow readiness review of the subject order) and, on the disposition, **EX** (execution of the reviewed order) / local review, then local execution with report publication by local Git.
- **Repo URL / stream / assignment ID + revision:** https://github.com/provelopment/provelopment-foundation-solo / **S51** / `N102-RESOLUTION-01-EX` **r1**.
- **Communication ref / code refs and SHAs:** `seaop/communication` — the exact publication SHA of this package is stated in the MCA return and **must be read from the live tip at entry, never predicted here**. Base **`cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`**; candidate branch to be created **`solo-wo-n102-resolution-01-r01`**; `main` `7b36b2495cc4f4132caf25705f8d8be5d03d2611` is Owner-reserved and untouched.
- **Workspace alias / report slot / subject order / state / attempt:** alias **`solo-ex-n102-resolution-01`** (exact private root only in the private Owner dispatch); report slot **`.docs/reports/S51/ex-n102-resolution-01/execution-report.md`** (new, exclusive); subject **N102 corrective engineering**; state `.docs/state/streams/S51.yaml` (EP owns the record; EX updates only the field assigned to it); attempt **1**.
- **Read:** `AGENTS.md`; `.seaop/roles/ex.md`; `.seaop/procedures/ex.md`; `.seaop/skills/git-github/SKILL.md`; `.seaop/skills/model-allocation/SKILL.md`; `.seaop/skills/software-engineering/SKILL.md`; `.seaop/skills/verification/SKILL.md`.
- **Receiving-role assignment / required pinned evidence:** `.docs/assignments/N102-RESOLUTION-01-EX.md` r1; `.docs/handoffs/HO-N102-RESOLUTION-01-EX.md` r1; `.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` r1; `.docs/execution-plan.md` r36 §4.9, §4.18, §4.19; the pinned baseline blobs named in the assignment. No external document store is required or permitted.
- **Model capability / provider route / cloud authority / phase:** EX capability on the authorised local root; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; zero additional expenditure; free public GitHub-hosted CI only under G08.
- **Required output / routing / authority:** **REV first** — a narrow readiness disposition on RD-1 to RD-7; **ACCEPT** authorises EX to execute r1 immediately, **ACCEPT WITH CONDITIONS** requires EP to discharge them on a later revision, **REVISE** stops execution. On execution: confirm or refute the cause, correct the actual defect, add RT-1 to RT-4, run the full verification set and the unchanged Windows gate via free CI, publish the local-Git report, return the candidate SHA and exact results to EP/MCA. **No ETW, no diagnostic, no integration, no promotion, no release, no suppression.**

## Owner copy-paste dispatch (render privately AFTER readback; never commit the private root or predict your own SHA)

```
ROLE: REV | ACTION: narrow readiness review of N102-RESOLUTION-01-EX r1 | STREAM: S51
REPO: https://github.com/provelopment/provelopment-foundation-solo | MODE: local-review+direct-docs
LOCAL: <exact private permanent root in private dispatch>
COMM: seaop/communication@<verified live tip at entry> | CODE: base cbfc2ffe1162bb8c079b7e5c1478e08b9f079975
READ: AGENTS.md; .seaop/roles/rev.md; .seaop/procedures/rev.md; .docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md; .docs/assignments/N102-RESOLUTION-01-EX.md r1; .docs/execution-plan.md r36 (4.9, 4.18, 4.19)
SKILLS: .seaop/skills/git-github/SKILL.md; .seaop/skills/model-allocation/SKILL.md; .seaop/skills/review-assurance/SKILL.md; .seaop/skills/verification/SKILL.md
MODEL: REV capability / deepseek-v4.1-flash / single readiness pass
ASSIGNMENT: .docs/assignments/N102-RESOLUTION-01-REV-READY.md r1 | HANDOFF: .docs/handoffs/HO-N102-RESOLUTION-01-EX.md r1 | REPORT: .docs/reports/S51/rev-n102-resolution-01-ready/execution-report.md
Test the diagnosis against the code, answer RD-1 to RD-7, identify any weakening as blocking, publish the local-Git report and return ACCEPT / ACCEPT WITH CONDITIONS / REVISE. Do not build, do not run ETW, do not authorise EX yourself.

After an ACCEPT, the executing EX Actor uses:
ROLE: EX | ACTION: N102 corrective engineering (confirm/refute cause, correct the defect, regression tests, unchanged gate) | STREAM: S51
REPO: https://github.com/provelopment/provelopment-foundation-solo | MODE: local-only
LOCAL: <exact private permanent root in private dispatch>
COMM: seaop/communication@<verified live tip at entry> | CODE: base cbfc2ffe1162bb8c079b7e5c1478e08b9f079975; candidate solo-wo-n102-resolution-01-r01
READ: AGENTS.md; .seaop/roles/ex.md; .seaop/procedures/ex.md; .docs/assignments/N102-RESOLUTION-01-EX.md r1; .docs/execution-plan.md r36 (4.9, 4.18, 4.19)
SKILLS: .seaop/skills/git-github/SKILL.md; .seaop/skills/model-allocation/SKILL.md; .seaop/skills/software-engineering/SKILL.md; .seaop/skills/verification/SKILL.md
MODEL: EX capability / deepseek-v4.1-flash / single pass / free public CI only
ASSIGNMENT: .docs/assignments/N102-RESOLUTION-01-EX.md r1 | HANDOFF: .docs/handoffs/HO-N102-RESOLUTION-01-EX.md r1 | REPORT: .docs/reports/S51/ex-n102-resolution-01/execution-report.md
```

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
