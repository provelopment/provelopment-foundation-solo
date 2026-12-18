# Execution report — REV M1-01-REV-02 r1 (review attempt 2): independent review of the M1-01-EX attempt 1 continuation submission and M1-01 closure-readiness decision (S11)

## Run identity

- Role: REV, independent outcome review and closure-readiness decision. Assignment: `.docs/assignments/M1-01-REV-02.md` r1 AUTHORISED, an EP-issued formal issuer record published at `seaop/communication@174d010563d90bf2457c43008ce0f2b124ff0cfc` under M1-01-EP-01 r1; handoff `.docs/handoffs/HO-M1-01-REV-02.md`; alias `solo-rev-s11`; report slot `.docs/reports/S11/rev-m1-01-r2/execution-report.md` (this report). Subject order: M1-01-EX r2, attempt 1 continuation, evidence-only, submitted at `b74c429d152ac5d24f2773a63585be600d2853c6:.docs/reports/S11/ex-m1-01/execution-report.md` for verification revision `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`. The review assignment is distinct from the subject order. This is review attempt 2 of the M1-01 verification objective. Review attempt 1 is the decision `70bd409b652c55a74b1ff9037bf24310f41ca93b:.docs/reports/S11/rev-m1-01/execution-report.md`, which an Owner dispatch commissioned without issuer records (finding G1). State at entry: `.docs/state/streams/S11.yaml` record_revision 6, assignment M1-01-EX, status `submitted-for-review`, actor REV, attempt 1 (subject attempt), `candidate_sha` null.
- Model route: dispatched Ollama Cloud `glm-5.4:cloud`, an independent qualified family different from the EX route `deepseek-v4.1-flash:1214-cloud`; fresh session, single review phase; no fallback or provider switch. Public catalogue check on 18 Dec 2026: the tag `glm-5.4:cloud` is listed on the Ollama library tags page. The actual serving provider, served tag, account credits and token usage are not observable from inside this session and are not claimed.
- Mode: local-review+direct-docs. Product source, tests, fixtures, manifests, the lockfile and workflows were read-only; writes are limited to this report, the S11 state and the decision recorded here. The run used the established permanent project root named in the private dispatch, on the serial local schedule (Owner standing workspace rule); no additional clone or worktree was created.
- Refs at entry: the dispatched pin, the local HEAD and the live `seaop/communication` were all `b74c429d152ac5d24f2773a63585be600d2853c6` (`git ls-remote`). The working tree was clean, with one worktree, no stash and no `.temp/`. The remote baseline `solo-wo-118-avif-v4-r01` was still `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (tree `1ba876a5542af0dcc6f9dce6b540a8b4a7396e16`) and `main` was still `7b36b2495cc4f4132caf25705f8d8be5d03d2611`. The preserved attempt-1 submission `8857a0afc74c7fd3b758f20bf5bcba4efbef8787`, the prior REV decision `70bd409b…` and the EP commission `174d010…` all resolve in this repository.
- Environment: Windows NT 10.0.26300, PowerShell 7.7.1, Git 2.56.0.windows.3, GitHub CLI 2.103.2; 18 Dec 2026, with registry and advisory checks timestamped 11:49 to 11:56 UTC. External access was read-only: GitHub API `GET` requests (run, jobs, job logs, repository, pull requests, releases, workflows, one upstream repository and one advisory-database commit), crates.io version lookups and OSV queries. Not run by REV: any build, test, cargo, cargo-deny, CI or workflow dispatch, oracle execution, container, integration or release command.

## Outcome and work performed

**REV decision: ACCEPT; M1-01 is closure-ready.** The EX continuation submission is accurate. Every claim that REV could check against the repository, GitHub, the advisory data and the public registries was confirmed, and nothing was found that contradicts a claim. AC1 to AC7 are met on the recorded evidence and AC8 compliance is confirmed. The advisory hold (R2) is not triggered. Acceptance covers only the evidence recorded at verification revision `9a5a38be…` and at the times stated below. M1-01 is evidence-only: no candidate, integration, promotion, release, deployment, D-DEP approval, next-order authorisation or reserved decision is contained in or follows from this decision. The six pin-authority gaps and the currency and support findings stay open for EP and MCA (see Closure obligations).

| Item | REV result |
|---|---|
| Entry authority, allocation and framework | Pass. Dispatch role, repository, mode, stream, attempts and pinned SHAs match the repository records. The issuer allocated the alias and the slot, and the slot was free. The permanent root matched the private dispatch and held no other Actor's uncommitted work. Manifest `0.9-pilot`: 32 of 32 entries match by SHA-256 of raw Git bytes and 32 of 32 by disk bytes, with an exact 33-file inventory. The review model family differs from the EX route. |
| Submission integrity | Confirmed. Commit `b74c429` changes only the EX report and the S11 state. No product, test, fixture, manifest, lockfile, workflow or pin changed. The remote baseline tip is unchanged, and no `solo-wo-m1-01-r01` or review ref exists on the remote. |
| R1a two-host `verify` (AC1) | Confirmed from the GitHub Actions API and both job logs; see the criterion table. |
| R1b pinned AVIF oracle (AC1) | Confirmed as consistent: the values EX reports equal the pinned goldens and the output of the GitHub-hosted oracle run at the byte-identical parent revision. EX's container execution itself is supplied and was not re-run. |
| Security (AC2, AC4) | Confirmed in both job logs at RustSec database commit `79da0be…`. REV's own OSV query found 0 applicable advisories after affected-range triage. |
| Pin authority (AC3) | Enumeration confirmed and unchanged. It is evidence, not a disposition; D-PIN-01 (S50) is still the separate pending MCA decision. |
| Currency and support (AC7) | Confirmed at twelve components and at the `svgtypes` upstream repository. Findings F1 to F6 are triaged and routed; none is dismissed and none authorises an upgrade. |
| G1 | Remedied prospectively: this review runs under an EP-issued assignment and handoff, and no retrospective record was created. |

## Changed paths and exact revisions

- New `.docs/reports/S11/rev-m1-01-r2/execution-report.md` (this report) and `.docs/state/streams/S11.yaml` (record_revision 7, status `accepted`, actor EP). The updated record parses and passes a check against `.seaop/schemas/stream.schema.json`: required keys present, no additional key, allowed status and actor, attempt range, SHA patterns and unique predecessors. Both are committed together on `seaop/communication` against the checked parent `b74c429d152ac5d24f2773a63585be600d2853c6` and pushed by normal fast-forward. No other path changed. The publication SHA and the post-publication readback are reported in the Owner return, because a commit cannot attest its own publication.
- REV retires no record in this commit. EP retires the consumed M1-01 records under G11 after it pins this decision's publication SHA.
- REV created no scratch that persists: the per-run directory `.temp/rev-m1-01-r2/` held read-only job logs and a small schema-check script and was removed after the checks.

## Acceptance criteria and verification evidence

Observed by REV in this run unless marked supplied.

| Criterion | EX status | REV assessment |
|---|---|---|
| AC1 two-host, oracle, architecture and security results at the exact revision | Met | Agreed: met. R1a, R1b and the retained attempt-1 results are supported (details below). |
| AC2 current cargo-deny 0.20.2 evidence over the locked graph | Met | Agreed. Observed in both job logs at 08:47:44Z (Linux) and 08:48:05Z (Windows) at database commit `79da0be…`. The result is time-limited. |
| AC3 every charter §6A.2 deviation enumerated with authority or a stated gap | Met | Agreed. The enumeration is unchanged at the immutable baseline; six gaps are stated and routed. An enumeration is not a disposition. |
| AC4 no untriaged material warning and no known malicious or applicable critical or high vulnerability | Met | Agreed. cargo-deny: 0 errors and 0 warnings on both hosts. Tests: 0 failed, 0 ignored. Strict lint under `-D warnings` succeeded. REV's OSV check: 0 applicable advisories. |
| AC5 R119 and MIG-03A not re-accepted; baseline not treated as promotion | Met | Agreed. The references are evidence only; the baseline tip is unchanged and there is no merge, release, tag or promotion. |
| AC6 advisory hold recorded if triggered | Not triggered | Agreed. Neither EX nor REV found an applicable advisory or an untriaged material warning. |
| AC7 upstream version currency and support status with evidence | Met | Agreed. The values REV checked agree with the submission. F1 to F6 are triaged findings routed to EP and MCA. |
| AC8 compliance and hygiene | Met | Agreed. See G1 and compliance (AC8). |

### R1a detail (observed from the run and job logs)

- Run `50259965990`: event `workflow_dispatch`, head SHA `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`, branch `solo-wo-118-avif-v4-r01`, attempt 1, conclusion `success`, created 08:47:23Z, completed 08:57:51Z, triggered by the `provelopment` account.
- Jobs: `verify (ubuntu-24.04)` 155015906548 success; `verify (windows-2025)` 155015906144 success; `avif-reference-oracle` 155015908976 skipped with no steps, because its condition requires a `push`.
- Steps: 73 per job. Linux: 44 succeeded and 29 skipped as host-inapplicable. Windows: 41 succeeded and 32 skipped as host-inapplicable. None failed, was cancelled or timed out.
- Identity lines in the logs: `commit=9a5a38be…`, `tree=1ba876a5…`, `lock_sha256=e891181e…` on Linux and `b13ee98c…` on the Windows line-ending-converted checkout; runner images `ubuntu24-20261129.29.1` and `win25-vs2026-20261213.340.1`; `rustc 1.99.1` and `cargo 1.99.1` on both; host `x86_64-pc-windows-msvc` on Windows, so the MSVC target is confirmed.
- Workspace test step: 52 targets; 971 passed, 0 failed, 0 ignored on Linux; 972 passed, 0 failed, 0 ignored on Windows. REV summed these from the step's own `test result` lines.
- The five previously failing tests each show `... ok` on Windows: `a_reparse_point_root_is_refused`, `an_intermediate_reparse_point_is_refused_by_the_bootstrap_walk`, `r03c2_08_leaf_intermediate_and_hard_links_are_refused`, `a_leaf_that_is_a_link_is_refused`, `n127::n127_03_separate_native_root_symlink_hardlink_and_changed_source_refused`.
- Windows only: N102 canaries `n102_01` to `n102_06` each `ok`; `n102_06 repeats=3 refusals=0 distinct_lines=3`; twelve `N102 repeat n/12 passed` lines; `12/12 consecutive native Windows runs passed`.
- Both hosts: `architecture=legal packages=4 targets=53 files=112 edges=222`; `self-check=passed cases=29`; `metadata=ok workspace_members=4`; the injected tripwire line `SOLO_CI_TRIPWIRE_INJECTED_FAILURE`; `release_smoke=verified accepted_exit=0 refused_exit=2`.
- Ubuntu only: `negative_probe=refused exit=1 advisory=RUSTSEC-2026-0009` on a throwaway `time 0.3.46` fixture (`time` is not in the baseline lock); `supported_fstype: fstype=btrfs block=4096`; `forbidden_import_probe=verified injected_exit=1 restored_sha256=a764cf88…`; `clean_release_sha256_a=b2c9b720…`; `clean_release_bytes=4807656`; `reproducibility=verified`; and the unmount and mountpoint-removal lines.

### R1b detail (the pinned AVIF oracle)

- The baseline workflow blob `8933fb2f1e0363962b62d49339e501428059439a` (3487 lines) is the workflow that ran. The range from `70624006…` to `9a5a38be…` differs in four governance files only, so the oracle scripts and the AVIF fixtures are byte-identical at the baseline.
- Supplied by EX and not re-run: the container execution. It used the official `ubuntu:24.04` image (`sha256:b70dd3c4…`) on the host's Docker Desktop Linux engine, installed the pinned packages, ran the seven workflow oracle scripts in order with exit code 0 and cleaned up.
- Observed by REV: `reference-goldens.json` at the baseline is `state: pinned`. It holds the tool pins EX reports (`avifdec` sha256 `845c02f6…`, `libavif-bin` 1.0.4-1ubuntu3, `libdav1d` 1.4.1-1build1, `python3-pil` 10.2.0-1ubuntu1.5, Python 3.12.3) and every measured value EX lists for the seven fixtures and the two negatives.
- Observed by REV: the GitHub-hosted `avif-reference-oracle` job of run `48779579102` (a push at `70624006…`, job 149964169925, success) logged the same toolchain and digests: `avifdec` `845c02f6…`, `libavif.so.16` `c9196de5…`, `libdav1d.so.7` `314d5371…`, Pillow 10.2.0, Python 3.12.3. It logged `pristine_manifest_matches=true`, `mutation_rejections=3/3`, `self-test: 21 passed, 0 failed`, `n123_reference positive_pin=matched` with the same PNG, RGBA and display digests, `mutation_rejections=2/2`, `alias_refusal=verified` and `n123_gate reference=accepted`. These equal the values EX reports from its container run.
- Assessment: the pinned goldens are reproducible with the pinned toolchain on Ubuntu 24.04, and EX's measurements agree with them. A container is adequate for this oracle, which compares decoded bytes and digests and does not measure time.

### Attempt-1 evidence and P1/P2

- The attempt-1 local results are preserved at `8857a0af…`, were supplied by EX, and were not repeated. They remain valid at the same baseline.
- P1 and P2 are corrected accurately. Observed: the raw Git blob `9a5a38be:Cargo.lock` is 24,095 bytes with no carriage returns and 964 line feeds, SHA-256 `e891181e22e086c7d05e5428c0ba17a1261cea9f993be2044fc3b92d9c268ea3`. It has 104 `[[package]]` entries, 100 of them with a crates.io registry source.

### Security (AC2, AC4) and the advisory hold (AC6)

- Observed: `security_gate=pass db_commit=79da0be5562ad9d0ef2455b2ec0144c376375db4` in both job logs, fetched at 08:47:44Z and 08:48:05Z. The four classes report 0 errors and 0 warnings. The scanner archives are pinned in the logs by digest. The advisory-database commit exists and is dated 2026-12-17T13:23:43Z.
- Observed: REV sent one OSV `querybatch` request at 2026-12-18T11:49:00Z for the 100 registry packages. 9 packages returned 34 advisory records. REV then read the affected range of every record. Each one is fixed below the pinned version: `comrak` (0.17.0 or earlier), `idna` (1.0.0), `image` (0.23.12 or earlier), `quick-xml` (0.41.0), `rustix` (0.38.19 or earlier, and 1.1.6), `serde_json` (1.0.156 and 1.0.157), `smallvec` (1.6.1 or earlier), `zerovec` (0.10.4 or earlier) and `zerovec-derive` (0.10.3 or earlier). No record is applicable to the locked versions, and no unmaintained, unsound or malicious record was returned.
- Time limits: the security statement holds for the EX scans, for the dispatched cargo-deny gate (08:47 to 08:48Z) and for REV's OSV check (11:49Z). No clearance after those times is claimed, and every later code-bearing acceptance re-proves A1, as the plan already requires.

### Currency and support findings (AC7)

REV checked twelve components on crates.io, the `svgtypes` upstream repository and the latest `rust` and `cargo-deny` releases. Every checked value agrees with the submission. Dependabot pull requests #2, #3 and #4 are open and unmerged; no other pull request is open, and there are no releases or tags.

The findings are triaged: each is identified, sourced and routed. None is an untriaged material warning and none is an advisory, so the advisory hold is not triggered. They are material planning input. REV does not treat any of them as dismissed or as an approved upgrade.

- **F1 `svgtypes`, highest significance.** The upstream repository `linebender/svgtypes` is archived (observed: `archived: true`, last push 2026-11-13), and pin 0.16.1 is one patch behind the latest release 0.16.2, which was published before the repository was archived. The crate re-parses untrusted SVG attributes in the SVG inspection path (`graphic_svg_inspection.rs`). An upstream that no longer maintains the crate will publish no fix for a future defect or advisory. Any remedy (a move to 0.16.2, a maintained fork or replacement, or vendoring) is a dependency change that needs separate authority and fresh A1 evidence. This is a maintenance and supply-chain continuity risk, not a present vulnerability. It needs a bounded disposition with a deadline gate before integrated supply-chain assurance at M6-01.
- **F2 `comrak`.** The pin is a major version behind (0.56.0 against 1.4.0). `comrak` is the Markdown parser, a security-sensitive position with a history of XSS and denial-of-service advisories; none applies to 0.56.0. An upgrade crosses a major version and needs a behaviour review against the pinned CommonMark and GFM corpora under a separate order.
- **F4 `oxideav-avif`.** The pin is two pre-1.0 releases behind (0.0.18 against 0.0.20) in five weeks. It parses untrusted AVIF input in the AVIF inspection path (`graphic_avif_inspection.rs`), and it is also the charter decoder gap under D-PIN-01. The confined worker and the golden digests limit the impact, but the currency of this parser deserves early attention.
- **F3 `windows-sys`.** The pin has a large breaking-series gap (0.61.2 against 0.101.0). It has low direct security weight and is costly to upgrade.
- **F5 and F6.** The patch-level lags (`syn`, `svgtypes`, `icu_locale`) are routine. The toolchain pins (`rustc` one stable release behind at 1.100.1; `cargo-deny` two minor versions behind at 0.22.3) are also routine. A scanner that is behind may lack newer detection behaviour, so F6 belongs in tooling planning.

### Pin authority against architectural disposition (AC3)

The enumeration, preserved at `8857a0af…` and confirmed at `70bd409b…`, records an authority or a stated gap for each charter §6A.2 deviation. The baseline is immutable, so the enumeration is unchanged, and REV's spot check agrees with it. `crates/solo-adapters/Cargo.toml` at the baseline holds the reported pins. The charter literals at `eca36d0a7da73d8aacce4b5b18682231daaf0971:.documents/Architecture/ARCHITECTURE.md` (lines 1288 to 1305) differ from the baseline at `serde` and `serde_json` (authority in accepted history), at `rustix` (charter `=1.1.5`, baseline `=1.1.6`) and at the image decoder row (charter native `libdav1d`, baseline `oxideav-avif`).

An enumeration is not a disposition. Whether the six pins (`rustix`, `gif`, `quick-xml`, `svgtypes`, `oxideav-avif`, `libc`) are supported by existing authority, need a charter or ledger amendment, or need dependency remediation is still the separate MCA decision D-PIN-01 (S50, assignment `D-PIN-01-MCA-01` r1, record_revision 1, not yet decided). This review makes no disposition and approves no pin change, and the acceptance of M1-01 does not pre-empt that decision.

### G1 and compliance (AC8)

- G1 is remedied prospectively. The EP publication `174d010…` issued the review assignment and handoff as formal issuer records and stated that no retrospective record was created. This review is commissioned by them. REV found no record that backdates authority for the earlier review, and REV created none.
- EX authority and scope: the continuation ran under EP commission `174d010…` and the standing Owner operational verification direction. It was evidence-only. EX wrote only its report slot and the S11 state. Its report follows the template, and it binds its evidence to the exact SHA, run and job IDs.
- Side effects: the dispatch's only side effect is run `50259965990`. There is no workflow or trigger edit, no baseline push, no pull request for CI, no candidate branch and no paid processing.
- EX scratch and residue: EX reports `.temp/ex-m1-01/` removed at exit, and `.temp/` was absent at REV entry. No container or image for the EX oracle run exists now, and no `ubuntu:24.04` image is present. Containers, images and volumes that belong to other work are present and were not touched. REV found no top-level system-temp entry written in the EX run window (top level only). The ignored `target/` directory holds 680 files and 138,640,769 bytes, the same count and size EX recorded.
- Prior evidence is preserved and reachable: the attempt-1 submission at `8857a0af…` and the prior decision at `70bd409b…`, which the D-PIN-01 assignment and the S50 record pin.

### Administrative inconsistencies and reviewer notes

These are recorded, not corrected. No retrospective record is created.

- **A1, identifier.** The D-PIN-01 assignment file and title use `D-PIN-01-MCA-01`. Plan r4, the S11 record at revision 5, the EX report and the S50 gate refer to the same order as `M1-01-MCA-01 r1`. EP should use one identifier at its next plan revision.
- **A2, wording.** The EX report describes each host job as 73 steps with 0 non-success. The precise statement is 44 succeeded and 29 skipped on Linux, and 41 succeeded and 32 skipped on Windows, where skipped means host-inapplicable by the workflow's own design.
- **A3, state field.** The `workspace` field of the S11 record keeps the subject-order EX alias `solo-ex-m1-01` through the review and EP phases. REV kept this convention; the REV alias `solo-rev-s11` is recorded here.
- **A4, alerts.** Dependabot alerts are disabled for the repository (the alerts endpoint returns 404). Enabling them is a repository-setting decision outside M1-01.
- **A5, scheduled runs.** Scheduled `rust-verify` runs on `main` keep failing (latest run 50277733404 at 10:37:33Z on `main@7b36b249…`). That branch is not the baseline, so this is not M1-01 evidence. It is already a recorded plan risk.
- **N1, security wording.** The submission states an OSV result of 0 vulnerabilities. REV's raw query returned records for 9 packages, and 0 were applicable after range triage. Future security statements should report the query time and the count that remains after affected-range triage, and should rest on the range-matching cargo-deny gate.
- **N2, oracle command record.** The EX report records the oracle commands by reference to the pinned workflow scripts, not as a verbatim command transcript, and it persists no raw container log. REV accepts this for this order, because the scripts are byte-pinned in the workflow, the reported values equal the pinned goldens, and the hosted oracle run reproduces them. EP should require a persisted raw log and command transcript in future Actor-operated verification orders.

### Closure obligations for EP

Acceptance permits closure only if EP's closure transaction keeps the unresolved obligations live, as G10 and G11 require.

- **C1.** Pin the publication SHA of this decision in the closure evidence. Then retire the consumed M1-01 records (assignments, reports, handoffs and the S11 state) so that they stay reachable in history.
- **C2.** Carry into the execution plan, as remaining work with an accountable owner and a gate, the six pin-authority gaps (already routed to D-PIN-01 under S50) and the currency and support findings F1 to F6. F1, the archived `svgtypes` upstream, needs a bounded disposition with a deadline gate no later than integrated supply-chain assurance at M6-01. Plan r4 does not yet list F1 to F6, because it predates the submission. This acceptance authorises no upgrade, pin change or D-DEP approval.
- **C3.** Preserve the time limits of the security statement and the rule that every code-bearing acceptance re-proves A1. If a later authorised scan finds an applicable critical or high advisory, or an untriaged material warning, the R2 advisory hold applies to every dependent code-bearing order.

REV will confirm EP's closure against these obligations when EP submits it.

## Deviations, blockers and not-run checks

- No blocker remains against AC1 to AC8.
- Not run by design: any build, test, lint, cargo-deny or oracle execution; any CI or workflow dispatch; any container; any integration, release or paid processing. The EX run outputs were read from GitHub's records and were not regenerated.
- Supplied and not re-observed: EX's container oracle execution; the attempt-1 local results at `8857a0af…`; EX's OSV query at 04:16Z.
- Not claimed: any security clearance after 11:49Z; the actual serving model; an explanation of why the earlier OSV queries returned 0 records where REV's raw query returned records that do not apply.
- Limit of the corroboration: the hosted oracle run that reproduces EX's values is at parent `70624006…`, which is byte-identical outside four governance files. No GitHub-hosted oracle run exists at `9a5a38be…` itself.
- Limit of the hygiene check: the system-temp check covered the top level of the temp directory only.
- Operational notes: some early read-only lookups in this run failed and were repeated. Three `gh api` calls used a mistyped repository slug and returned 404 or an empty result. Two lookup scripts had a syntax error. A few log filters returned nothing because their patterns were over-escaped. REV repeated each with the correct input and checked the quoted log strings by literal matching. These calls had no effect on the repository or on remote state.

## Workspace, documentation parity and hygiene

- Entry: branch `seaop/communication` at `b74c429…`, equal to the remote tip; clean apart from the ignored `target/`; one worktree, no stash, no `.temp/`.
- REV created `.temp/rev-m1-01-r2/` for read-only job logs, a re-downloaded Windows job log and a small schema-check script, and removed it, and the then empty `.temp/`, after the checks. REV created no build output and no system-temp file. Git object-store reads were done in memory. No other Actor's checkout, cache or IDE artefact was touched.
- Documentation parity before publication: the checkout equals the pinned publication plus this report and the S11 state. Remote readback, file-set parity and the post-publication SHA are reported in the Owner return.

## Remaining work and next handoff

- EP: close M1-01 under G11 against obligations C1 to C3, then consider the next serial order under separate authorisation. The authorisation of M1-09 and of M1-08 is a separate EP decision.
- MCA: the bounded disposition of the six pin-authority gaps under D-PIN-01 (S50). REV suggests that EP pass F1 and F4 to that decision as input. Any charter amendment or dependency change routes to the Owner.
- Owner: there is no routine verification task. Reserved decisions remain D-Video, D-Release, D-Target, any D-DEP or dependency change, and release.
- REV creates no assignment or handoff, because it has no assignment authority. The proposed next route is returned to the Owner for the authorised issuer.
