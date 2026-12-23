# Handoff HO-M1-03-EX r1 — READINESS REVIEW COMMISSIONED — `M1-03` product order (S15)

- **From / to role / action / access mode:** EP → **REV** (readiness review of the subject order) and, after that disposition, **EX** (execution of the reviewed order) / product implementation / **local-review, then local execution**, with report publication by local Git.
- **Repo URL / stream / assignment ID + revision:** https://github.com/provelopment/provelopment-foundation-solo / **S15** / `M1-03-EX` **r1**.
- **Communication ref / code refs and SHAs:** `seaop/communication` — the exact publication SHA of this package is stated in the EP return and **must be read from the live tip at entry, never predicted here**. Code reference: base **`cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`** on `solo-wo-118-avif-v4-r01`; candidate branch to be created `solo-wo-m1-03-r01`. `main` `7b36b2495cc4f4132caf25705f8d8be5d03d2611` is Owner-reserved and untouched.
- **Workspace alias / report slot / subject order / state / attempt:** alias **`solo-ex-m1-03`** (exact private root only in the private Owner dispatch); report slot **`.docs/reports/S15/ex-m1-03/execution-report.md`** (new slot, used exclusively); subject order **`M1-03`**; state **`.docs/state/streams/S15.yaml`**; attempt **1**.
- **Read:** `AGENTS.md`; `.seaop/roles/ex.md`; `.seaop/procedures/ex.md`; `.seaop/skills/git-github/SKILL.md`; `.seaop/skills/model-allocation/SKILL.md`; `.seaop/skills/software-engineering/SKILL.md`; `.seaop/skills/verification/SKILL.md`.
- **Receiving-role assignment / required pinned evidence:** `.docs/assignments/M1-03-EX.md` **r1**; `.docs/execution-plan.md` **r36** §4.2 (`M1-03`), §4.8, §4.18, §4.19, §4.25.4; `.docs/architecture.md`; M1-01 acceptance `708c7f3…`; M1-09 closure `7376c36…` (NF-05 GAP open). No external document store is required or permitted.
- **Model capability / provider route / cloud authority / phase:** EX capability on the authorised local root; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; zero additional expenditure.
- **Required output / routing / authority:** **REV first**: assess readiness of `.docs/assignments/M1-03-EX.md` r1 and return ACCEPT / ACCEPT WITH CONDITIONS / REVISE to EP. **EX does not act until EP issues the post-readiness revision.** On execution: candidate `solo-wo-m1-03-r01` from `cbfc2ffe`, confined writes as listed in the assignment, targeted tests and standard gates, report at the allocated slot published by local Git, return to EP with the candidate SHA and exact check results. **No integration, no promotion, no release, no deployment, no N102 work and no M1-02 change is authorised by this order.**

## Owner copy-paste dispatch (render privately AFTER readback; never commit the private root or predict your own SHA)

```
ROLE: REV (readiness review of M1-03-EX r1) | ACTION: readiness review, not implementation | STREAM: S15
REPO: https://github.com/provelopment/provelopment-foundation-solo | MODE: local-review+direct-docs
LOCAL: <exact private permanent root in private dispatch>
COMM: seaop/communication@<verified live tip at entry> | CODE: base cbfc2ffe1162bb8c079b7e5c1478e08b9f079975
READ: AGENTS.md; .seaop/roles/rev.md; .seaop/procedures/rev.md; .docs/execution-plan.md r36 (4.2 M1-03, 4.18, 4.19, 4.25.4)
SKILLS: .seaop/skills/git-github/SKILL.md; .seaop/skills/model-allocation/SKILL.md; .seaop/skills/review-assurance/SKILL.md
MODEL: REV capability / deepseek-v4.1-flash / single readiness pass
ASSIGNMENT: .docs/assignments/EP-RECOVERY-01-REV-READY.md r1 | HANDOFF: .docs/handoffs/HO-EP-RECOVERY-01-REV-READY.md r1 | REPORT: .docs/reports/S15/rev-ep-recovery-01-ready/execution-report.md
Review readiness of the two subject orders named in the assignment, independently and against the pinned evidence. Do not implement, do not execute the ETW session, do not authorise EX, and do not accept your own work. Publish the local-Git report and return the disposition to EP.
```

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
