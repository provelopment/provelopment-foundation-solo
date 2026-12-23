# Handoff HO-M1-03-EX r2 — AUTHORISED — `M1-03` product order (S15)

- **From / to role / action / access mode:** EP → **EX** / product implementation / **local execution**, with report publication by local Git. Readiness is complete: no further review precedes execution.
- **Repo URL / stream / assignment ID + revision:** https://github.com/provelopment/provelopment-foundation-solo / **S15** / `M1-03-EX` **r2**.
- **Communication ref / code refs and SHAs:** `seaop/communication` — the exact publication SHA of this package is stated in the EP return and **must be read from the live tip at entry, never predicted here**. Code reference: base **`cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`**; candidate branch to be created **`solo-wo-m1-03-r01`**; `main` `7b36b2495cc4f4132caf25705f8d8be5d03d2611` is Owner-reserved and untouched.
- **Workspace alias / report slot / subject order / state / attempt:** alias **`solo-ex-m1-03`** (exact private root only in the private Owner dispatch); report slot **`.docs/reports/S15/ex-m1-03/execution-report.md`** (new, exclusive; verified absent at `749f1bb`); subject order **`M1-03`**; state **`.docs/state/streams/S15.yaml`** is **EP-owned and EX writes no field in it**; attempt **1**.
- **Read:** `AGENTS.md`; `.seaop/roles/ex.md`; `.seaop/procedures/ex.md`; `.seaop/skills/git-github/SKILL.md`; `.seaop/skills/model-allocation/SKILL.md`; `.seaop/skills/software-engineering/SKILL.md`; `.seaop/skills/verification/SKILL.md`.
- **Receiving-role assignment / required pinned evidence:** `.docs/assignments/M1-03-EX.md` **r2**; `.docs/execution-plan.md` **r38** §4.2 (`M1-03`), §4.8, §4.18, §4.19 and §4.27.4–§4.27.7; `.docs/architecture.md`; the readiness report `749f1bbd0d04748f08460f4360b6afb9cacbd83c:.docs/reports/S15/rev-ep-recovery-01-ready-02/execution-report.md`; M1-01 acceptance `708c7f3…`; M1-09 closure `7376c36…` (NF-05 GAP open). No external document store is required or permitted.
- **Model capability / provider route / cloud authority / phase:** EX capability on the authorised local root; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; zero additional expenditure; free public GitHub-hosted CI only under G08.
- **Required output / routing / authority:** **EX executes r2 now.** Create candidate `solo-wo-m1-03-r01` from `cbfc2ffe`; write only the five named source files, their five named tests, new test files in those two `tests/` directories, and **one added export name** in `crates/solo-adapters/src/lib.rs` for the AC-4 lifecycle type; run the targeted `platform_asset_catalogue`, `platform_asset_read` and `platform_graphic_baseline` tests, the standard gates and the unchanged two-host `rust-verify` on the candidate; publish the report at its slot by local Git; return the candidate SHA and exact results to EP. **No integration, no promotion, no release, no deployment, no N102 work and no M1-02 change.** **Neither N102 acceptance nor N102 integration is a precondition: do not wait for either.**

## Owner copy-paste dispatch (render privately AFTER readback; never commit the private root or predict your own SHA)

```
ROLE: EX | ACTION: M1-03 product implementation at r2 (authorised) | STREAM: S15
REPO: https://github.com/provelopment/provelopment-foundation-solo | MODE: local-only
LOCAL: <exact private permanent root in private dispatch>
COMM: seaop/communication@<verified live tip at entry> | CODE: base cbfc2ffe1162bb8c079b7e5c1478e08b9f079975; candidate solo-wo-m1-03-r01
READ: AGENTS.md; .seaop/roles/ex.md; .seaop/procedures/ex.md; .docs/assignments/M1-03-EX.md r2; .docs/execution-plan.md r38 (4.2 M1-03, 4.8, 4.18, 4.19, 4.27.4-4.27.7)
SKILLS: .seaop/skills/git-github/SKILL.md; .seaop/skills/model-allocation/SKILL.md; .seaop/skills/software-engineering/SKILL.md; .seaop/skills/verification/SKILL.md
MODEL: EX capability / deepseek-v4.1-flash / single pass / free public CI only
ASSIGNMENT: .docs/assignments/M1-03-EX.md r2 | HANDOFF: .docs/handoffs/HO-M1-03-EX.md r2 | REPORT: .docs/reports/S15/ex-m1-03/execution-report.md
Execute AC-1 to AC-6 with the AC-4 lifecycle boundary exactly as authorised, run the targeted tests, the standard gates and the unchanged two-host CI, publish the local-Git report, and return the candidate SHA and exact results to EP. Do not integrate, promote, release, deploy, touch N102, or write any S15 state field.
```

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
