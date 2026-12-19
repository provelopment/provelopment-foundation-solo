# Execution report — EX M1-09-INT-EX r2 (integration attempt 1): M1-09 candidate integration onto solo-wo-118-avif-v4-r01 (S13)

## Run identity

- Role: EX, Standard integration order, milestone M1-09, stream S13, integration attempt 1. Assignment `.docs/assignments/M1-09-INT-EX.md` r2 AUTHORISED (issued by EP on the independent REV integration-readiness decision M1-09-REV-INT-READY-01 r1 ACCEPT at `seaop/communication@49a8740b836c22a00fbe2bd710bceb15e15a339c:.docs/reports/S13/rev-m1-09-integration-ready/execution-report.md`), handoff `.docs/handoffs/HO-M1-09-INT-EX.md`. State at entry: `.docs/state/streams/S13.yaml` record_revision 10 (`integration-authorised`, actor EX, workspace `solo-ex-m1-09-integration`, `candidate_sha` `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`).
- Refs: pinned COMM `seaop/communication@46697f3193cb18c2910bcbd0621c623661b1e659` (live remote tip and local HEAD verified equal at entry and at the pre-push re-read). Candidate branch `solo-wo-m1-09-r01@cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (unchanged by this order). Prior target tip and candidate base `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (tree `1ba876a5542af0dcc6f9dce6b540a8b4a7396e16`). Target branch `solo-wo-118-avif-v4-r01` was fast-forwarded by this order to the integrated revision `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (tree `6ba6d6b5447624e006340540ff59856074e23fe5`). Read-only comparator `main@7b36b2495cc4f4132caf25705f8d8be5d03d2611`; unchanged.
- Model: Cline agent session. The dispatch recommended qualified Ollama Cloud `deepseek-v4.1-flash:1214-cloud`; the model powering the session is not observable from inside the run and is not asserted. No Ollama Cloud catalogue check, credit, inference, fallback or provider change is claimed (G09).
- Mode / workspace: local-only execution in the Owner-authorised isolated workspace whose public alias is `solo-ex-m1-09-integration` (a fresh clone of the authorisation publication, outside the permanent project root; the private path is not committed). The integration product tree and communication materialisation were kept distinct: the local target branch advanced by fast-forward, and the workspace returned to `seaop/communication` only for report, evidence and state publication. GitHub was read only through `gh`; local Git made every write. No direct GitHub/API/MCP write or merge was made.
- Environment (local, repository and GitHub operations only): Microsoft Windows NT 10.0.26300 (AMD64), PowerShell 7.7.1, git 2.56.0.windows.3, gh 2.103.2. **No MSVC linker is present on this host**, so no local cargo gate could run (IR-1); gates that cannot run locally are recorded as not run and the push-triggered two-host CI run is the §1 gate evidence at the integrated revision. This report is not a local gate result.
- Evidence run: unchanged `.github/workflows/rust-verify.yml` (blob `8933fb2f1e0363962b62d49339e501428059439a`), triggered by the integration push to `solo-wo-118-avif-v4-r01` at head `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`: **run `50484920046` — conclusion success, run attempt 1**; `verify (ubuntu-24.04)` job `155774758346` success; `verify (windows-2025)` job `155774758052` success; push-conditioned `avif-reference-oracle` job `155774758356` success. Evidence files under `.docs/reports/S13/ex-m1-09-integration/evidence/`: `gh-run-50484920046.log` (raw job logs, 1,858,579 bytes, 10,706 lines), `jobs-50484920046.json`, `run-50484920046.json`, `job-details-50484920046.jsonl`, `m1-09-evidence-lines.txt` (17 verbatim evidence lines), `target-readback.txt`, `ls-remote-before-push.txt`, `ls-remote-after-push.txt`, `commands-transcript.txt`.

## Outcome and work performed

**Executed the authorised M1-09 integration within r2 scope.** The accepted candidate was verified at entry against its exact pins and the target tip was confirmed undrifted; the target branch was advanced by a normal, non-forced fast-forward from `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` to `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; the push triggered the unchanged two-host `rust-verify` workflow plus the push-conditioned AVIF oracle at the exact integrated revision; all three jobs succeeded; the actual target readback was recorded; and this report, its evidence and S13 record_revision 11 are submitted for independent REV integrated-evidence confirmation.

| Criterion | Result | Evidence |
|---|---|---|
| IAC-1 Entry verification | Met: candidate, base, target, trees, single-path diff, blob, six-commit fast-forward eligibility and unchanged workflow all equal the pins; no drift | Entry verification below; `evidence/commands-transcript.txt` §2 |
| IAC-2 Non-rewriting integration | Met: `git merge --ff-only` and a normal non-forced push only; target tip `cbfc2ffe…`; candidate unchanged `cbfc2ffe…`; no merge commit, rebase, cherry-pick, reset, force, forced refspec or mirror | Integration and readback below; `evidence/target-readback.txt` |
| IAC-3 Scope integrity | Met: diff from prior tip to integrated revision is exactly `A crates/solo-adapters/tests/m1_09_native_host_matrix.rs`; integrated tree `6ba6d6b5…`; no other path or ref changed by the integration push | Integration and readback below; `evidence/ls-remote-before-push.txt`, `evidence/ls-remote-after-push.txt` |
| IAC-4 Verification at the integrated revision | Met via the push-triggered two-host CI run `50484920046`: all §1 gates and the oracle succeeded at `cbfc2ffe…`; local gates not run (IR-1) and recorded as not run | Verification gates below; raw log and jobs JSON |
| IAC-5 Evidence limitations preserved | Met: NF-05 remains an open GAP; accepted classes unchanged; RF-2 job-level binding, RN-1, RN-2, RF-3 and RF-4 stated accurately; no new NF claim or re-adjudication | Accepted limitations below |
| IAC-6 Readback and publication | Met: target readback recorded; report/evidence/state published by local Git fast-forward to `seaop/communication`; remote readback verified in Owner return | Changed paths below; `evidence/target-readback.txt` |
| IAC-7 Recovery | Met: stop-before-push conditions checked at entry and immediately before push; no rollback needed; recovery anchor `9a5a38be…` / tree `1ba876a5…` recorded | Entry verification and integration below |

## Entry verification (IAC-1)

Entry checks were run against the pinned communication publication and live GitHub state before any write to the target branch. The workspace was a fresh clone; single worktree; clean status; the report slot was absent; `.temp/` did not exist before this run created its own scratch directory. SEAOP manifest `0.9-pilot`: 32 of 32 SHA-256 values equal on raw Git blob bytes and on disk bytes; exact case-sensitive inventory `AGENTS.md` + all `.seaop` files except `manifest.json` = 32 declared, 0 missing, 0 extra, 32 unique.

| Item | Pinned value | Observed at entry |
|---|---|---|
| Candidate tip `solo-wo-m1-09-r01` | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` | Equal (local object and remote) |
| Candidate tree | `6ba6d6b5447624e006340540ff59856074e23fe5` | Equal |
| Candidate base / merge base | `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` | Equal; merge base equals base |
| Candidate commits from base | Six, linear, no merge commit | `git rev-list --count` = 6; `--merges` empty; candidate tip parent chain linear |
| Candidate diff from base | Exactly `A crates/solo-adapters/tests/m1_09_native_host_matrix.rs` | Equal; numstat 1409 0; single path |
| Added file blob | `6d0f6ad9ad7c7fb332f893847930a7893322fcd6`, 60,028 bytes, 1,409 LF-terminated lines | Equal; mode 100644 |
| Target tip `solo-wo-118-avif-v4-r01` | `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` | Equal (no drift); target tree `1ba876a5542af0dcc6f9dce6b540a8b4a7396e16` equal |
| Fast-forward eligibility | Target tip ancestor of candidate | `git merge-base --is-ancestor` exit 0; working tree clean |
| Workflow at both tips | blob `8933fb2f1e0363962b62d49339e501428059439a` | Identical at target and candidate; only workflow file at both tips |
| `Cargo.lock` at both tips | blob `77f2164531b3234d73ea5f7759e8600a60f66068` | Identical at target and candidate |
| Comparator `main` | `7b36b2495cc4f4132caf25705f8d8be5d03d2611` | Equal, read-only |

Workflow validation before push (target-tip blob `8933fb2f…`, 227,520 bytes): push trigger branches `[main, solo-wo-118-avif-v4-r01]` with documentation-only `paths-ignore` that does not list the added test path, so the integration push runs it; `pull_request` to `main`, `schedule` and `workflow_dispatch` also present; jobs `verify` (`ubuntu-24.04` and `windows-2025`, 45-minute timeout) and `avif-reference-oracle` (`ubuntu-24.04`, 15-minute timeout, conditioned `github.ref == 'refs/heads/solo-wo-118-avif-v4-r01' && github.event_name == 'push'`); `permissions: contents: read` at workflow and job level; no secrets reference; no `environment:`; zero step-level `continue-on-error` keys; only external action `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1` with `persist-credentials: false`; standard free public GitHub-hosted runners only, no paid/larger runner; no deployment or release step. Repository public (`visibility: public`, `archived: false`); target branch unprotected; no rulesets; open pull requests are three Dependabot requests to `main` only; `rust-verify` active (workflow id `410894724`). No cost, deployment or behavioural difference from the validated expectation was found; no stop condition applied.

## Integration, scope integrity and target readback (IAC-2, IAC-3, IAC-7)

- Local integration: a local branch `solo-wo-118-avif-v4-r01` was created tracking `origin/solo-wo-118-avif-v4-r01` at `9a5a38be…` (tree `1ba876a5…`), then `git merge --ff-only origin/solo-wo-m1-09-r01` exited 0: `Updating 9a5a38b..cbfc2ff Fast-forward`, 1 file changed, 1,409 insertions, `create mode 100644 crates/solo-adapters/tests/m1_09_native_host_matrix.rs`. HEAD became `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` with tree `6ba6d6b5447624e006340540ff59856074e23fe5`; its single parent is `eb6b8b6aa9896c18bb31efcbf5e54005980c4897` (no merge commit, no rebase, no cherry-pick, no reset). `git diff --name-status 9a5a38be…HEAD` is exactly `A crates/solo-adapters/tests/m1_09_native_host_matrix.rs`.
- Push: after re-reading the remote tips immediately before the push (target still `9a5a38be…`, candidate `cbfc2ffe…`, `main` `7b36b249…`, `seaop/communication` `46697f3193…`), the integration push was a **normal, non-forced push** with an explicit refspec: `git push origin refs/heads/solo-wo-118-avif-v4-r01:refs/heads/solo-wo-118-avif-v4-r01` (credential helper bound to the gh CLI for that single invocation only). No `--force`, no `--force-with-lease`, no leading `+` refspec, no `--mirror`, no `--tags`, no other ref was pushed. Result (exit 0): `9a5a38b..cbfc2ff  solo-wo-118-avif-v4-r01 -> solo-wo-118-avif-v4-r01`.
- Target readback after the push (`evidence/target-readback.txt`; `git ls-remote` and `gh api`): remote target tip `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; commit tree `6ba6d6b5447624e006340540ff59856074e23fe5`; single parent `eb6b8b6aa9896c18bb31efcbf5e54005980c4897`; GitHub compare `9a5a38be…cbfc2ffe…` reports `status: ahead`, `ahead_by: 6`, `behind_by: 0`, `total_commits: 6`, one added file `crates/solo-adapters/tests/m1_09_native_host_matrix.rs` (sha `6d0f6ad9ad7c7fb332f893847930a7893322fcd6`, additions 1409, deletions 0).
- No other ref changed by the integration push: `git ls-remote origin` snapshots before and after differ only in `refs/heads/solo-wo-118-avif-v4-r01`; candidate `solo-wo-m1-09-r01` remained `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; `main` remained `7b36b2495cc4f4132caf25705f8d8be5d03d2611`; `seaop/communication` remained `46697f3193cb18c2910bcbd0621c623661b1e659` until the separate report publication below. Both snapshots are pinned in evidence.
- Recovery and stop-before-push checks: every pinned value matched at entry and again immediately before the push; the local fast-forward and push succeeded; the workflow matched the validated expectation; no material conflict appeared. No rollback was required. Recovery anchor recorded: pre-integration tip `solo-wo-118-avif-v4-r01@9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (tree `1ba876a5542af0dcc6f9dce6b540a8b4a7396e16`); candidate branch never rewritten and remains reachable. Any future rollback would be a separate authorised history-preserving revert.

## Verification gates at the integrated revision (IAC-4)

**Local gates: not run (IR-1).** This EX host has no MSVC linker, so no local `cargo fmt`, clippy, test, `cargo-deny`, architecture check, build or reproducibility execution was performed. The push-triggered two-host `rust-verify` run below is the §1 gate evidence at the exact integrated revision; this report is not a local gate result.

CI run at integrated revision `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (push event; workflow `rust-verify`, id `410894724`; run `50484920046`, run attempt 1, created 2026-12-19T12:02:33Z, completed 2026-12-19T12:12:23Z, conclusion **success**):

| Job | Job ID | Runner (label) | Conclusion | Steps | Start–finish (UTC) |
|---|---|---|---|---|---|
| `verify (ubuntu-24.04)` | `155774758346` | GitHub Actions 1000007537 (`ubuntu-24.04`) | success | 73: 44 succeeded, 29 skipped (host-inapplicable), 0 failed | 12:02:35–12:09:48 |
| `verify (windows-2025)` | `155774758052` | GitHub Actions 1000007535 (`windows-2025`) | success | 73: 41 succeeded, 32 skipped (host-inapplicable), 0 failed | 12:02:36–12:12:23 |
| `avif-reference-oracle` | `155774758356` | GitHub Actions 1000007536 (`ubuntu-24.04`) | success | 10: 10 succeeded, 0 skipped, 0 failed | 12:02:36–12:03:16 |

Per-host step outcomes are the succeeded and host-inapplicable skipped counts above; full step identities and conclusions are in `evidence/jobs-50484920046.json`. Host identity recorded in the logs: `ubuntu24-20261129.29.1` / Linux kernel `7.0.0-1020-azure`; `win25-vs2026-20261213.340.1` / Microsoft Windows [Version 10.0.26100.34034]. Both jobs record `commit=cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` and `tree=6ba6d6b5447624e006340540ff59856074e23fe5` in their `Record revision and runner identity` steps.

| §1 gate | Result at integrated revision (CI run `50484920046`) | Evidence / token |
|---|---|---|
| Format — `cargo fmt --all -- --check` | Success on both hosts | Step conclusions in `jobs-50484920046.json` |
| Strict lint — `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Success on both hosts | Step conclusions |
| Workspace tests — `cargo test --workspace --all-targets --locked --no-fail-fast` | Success both hosts: Ubuntu 53 targets, 979 passed, 0 failed, 0 ignored; Windows 53 targets, 981 passed, 0 failed, 0 ignored; m1_09 target 8 tests (Linux) / 9 tests (Windows), all 17 test outcomes `ok` | Log test-result lines; `evidence/m1-09-evidence-lines.txt` |
| Component security gate — pinned `cargo-deny 0.20.2` with `deny.toml` (advisories, bans, licenses, sources) | `security_gate=pass` both hosts; RustSec database commit `5b2b7853b76ff541d8c5af72de0f8b919abed179`; fetched 2026-12-19T12:02:48Z (Ubuntu) and 12:03:26Z (Windows); Ubuntu-only negative probe `negative_probe=refused exit=1 advisory=RUSTSEC-2026-0009` | Raw log; `evidence/commands-transcript.txt` §4 |
| Workspace package set | `metadata=ok workspace_members=4` both hosts | Raw log |
| Architecture checker — `cargo test --locked -p solo-cli --test check-architecture` | `architecture=legal packages=4 targets=54 files=113 edges=222` on both hosts | Raw log |
| Architecture refusal self-test — `-- --self-test` | `self-check=passed cases=29` on both hosts | Raw log |
| CI gate tripwire — normal and `SOLO_CI_INJECT_TEST_FAILURE=1` | Normal run passes; injected-fault run refused as designed on both hosts (`SOLO_CI_TRIPWIRE_INJECTED_FAILURE` observed; injected test failed) | Step conclusions; raw log |
| Release build — `cargo build --workspace --release --locked` | Success both hosts | Step conclusions |
| Release CLI smoke | `release_smoke=verified accepted_exit=0 refused_exit=2` both hosts | Raw log |
| Deterministic rebuild comparison | `reproducibility=verified` (Ubuntu-only); `clean_release_sha256_a=clean_release_sha256_b=b2c9b72084c9f8a7820b153e4a021975a1aeff51a667f6949568afd74abb33cf`; `clean_release_bytes=4807656` | Raw log |
| AVIF reference oracle (push-conditioned) | Success; 10/10 steps; `parser_refusals=verified`, `self-test: 21 passed, 0 failed`, `pristine_manifest_matches=true`, `mutation_rejections=3/3`, `n123_reference mutation_rejections=2/2`, `n123_gate reference=accepted`, `oracle_cleanup=complete` | Raw log; `jobs-50484920046.json` |

- Advisory queries: no separate OSV or other advisory query was run by this order; the cargo-deny gate above ran with current RustSec data at the recorded commit and passed. No R2 advisory hold applies from this evidence. The M1-01 time-limited statement remains time-limited to 18 December 2026 and is not extended by this report; this run supplies fresh cargo-deny evidence at the integrated revision on 19 December 2026.
- No re-run was necessary: the single push-triggered run at the integrated revision succeeded; no retry or alternate dispatch was made. No workflow/trigger edit, PR-for-CI or paid processing was used.

### m1_09 evidence at the integrated revision (verbatim lines pinned in `evidence/m1-09-evidence-lines.txt`)

The 17 evidence lines in the integrated-revision run correspond to the accepted matrix on the same hosts. Observed values: Ubuntu kernel `7.0.0-1020-azure` on the lines that carry kernel; Windows build `Microsoft Windows [Version 10.0.26100.34034]` on NF-09 and NF-11. NF-05 line remains: `host=os=linux arch=x86_64 kernel=7.0.0-1020-azure root=/proc adopted=true descendant=SOURCE_NONE_EFFECTIVE asset=refused:ASSET_SOURCE_MISSING mounts_beneath_proc=2 mounts=/proc/sys/fs/binfmt_misc,/proc/sys/fs/binfmt_misc` — recorded as found; it is a GAP, not a pass and not a waiver. No row is re-adjudicated by this integration order.

## Accepted evidence limitations preserved (IAC-5)

- **NF-05 remains an open `GAP`**: the `/proc`-descendant confinement row was exercised on a real kernel but only typed absence (`SOURCE_NONE_EFFECTIVE`) and `ASSET_SOURCE_MISSING` were observed; it is never a pass and never waived (CO-1; plan §4.8). The integrated-revision CI green result of that test is not evidence of cross-mount confinement (RN-1); the GAP record is authoritative. Integration does not close, waive or alter the GAP; route remains EP/MCA for a separately reviewed bounded verification-infrastructure order if the claim is still required.
- **Accepted classes unchanged**: NATIVE-PASS NF-01 (Linux and Windows), NF-07, NF-10, NF-11; NATIVE-REFUSAL NF-02 (Linux and Windows), NF-03 (Linux and Windows), NF-04, NF-06, NF-08, NF-09, NF-12 (RF-1), NF-13; NOT-CLAIMED NF-14; NF-05 GAP open. No new NF claim, no matrix expansion and no re-adjudication.
- **RF-2 (per-evidence-line identity, job-level binding)**: in this integrated-revision run, ten of the seventeen evidence lines carry neither kernel nor build — the Ubuntu NF-01, NF-02 and NF-03 lines lack kernel, and the Windows NF-01, NF-02, NF-03, NF-10, NF-12, NF-13 and NF-14 lines lack build. The kernel or build is fixed by the job-level `Record revision and runner identity` lines of the same pinned log (Ubuntu kernel `7.0.0-1020-azure`, image `ubuntu24-20261129.29.1`; Windows build `Microsoft Windows [Version 10.0.26100.34034]`, image `win25-vs2026-20261213.340.1`). RF-2 applies to the test file as integrated code; no per-line claim is made beyond what the evidence carries.
- **RN-2**: the `leaked_fds=0` token in the NF-07 line is a fixed string; the enforced check is the assertion before it that the descriptor count is unchanged.
- **RF-3** (filesystem identification limits: Windows NTFS identified by `volume_fs=NTFS`/`fsutil` volume info; NF-05 filesystem only `root=/proc`) and **RF-4** (pinned-log fidelity limits) remain recorded. No evidence is weakened or waived.
- The accepted M1-09 outcome is preserved as recorded: M1-09 remains accepted for the evidenced host-records with NF-05 open; integration does not alter the accepted outcome, and closure remains for EP after independent REV confirmation of the integrated evidence under G11.

## Changed paths and exact revisions

**Target branch (integration):** `solo-wo-118-avif-v4-r01` advanced from `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` to `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` by non-forced fast-forward. Only path changed by that advance: `A crates/solo-adapters/tests/m1_09_native_host_matrix.rs` (the accepted candidate's six commits, blob `6d0f6ad9ad7c7fb332f893847930a7893322fcd6`). No production, manifest, lockfile, workflow, documentation, fixture or other path changed. Candidate branch unchanged. No other ref changed by the integration push.

**Publication to `seaop/communication`** (local Git fast-forward against checked parent `46697f3193cb18c2910bcbd0621c623661b1e659`; this report cannot attest its own publication SHA, which is reported in the Owner return):

- `.docs/reports/S13/ex-m1-09-integration/execution-report.md` — new, this report.
- `.docs/reports/S13/ex-m1-09-integration/evidence/gh-run-50484920046.log` — new, raw job logs of run `50484920046` (all three jobs; 1,858,579 bytes, 10,706 lines).
- `.docs/reports/S13/ex-m1-09-integration/evidence/jobs-50484920046.json` — new, `gh run view 50484920046 --json jobs` output (job/step identities and conclusions).
- `.docs/reports/S13/ex-m1-09-integration/evidence/run-50484920046.json` — new, run metadata from `gh api actions/runs/50484920046`.
- `.docs/reports/S13/ex-m1-09-integration/evidence/job-details-50484920046.jsonl` — new, per-job API records (runner names, labels, times).
- `.docs/reports/S13/ex-m1-09-integration/evidence/m1-09-evidence-lines.txt` — new, the 17 verbatim `m1_09` evidence lines from the raw log.
- `.docs/reports/S13/ex-m1-09-integration/evidence/target-readback.txt` — new, target/candidate/main/comm refs, commit and compare readback.
- `.docs/reports/S13/ex-m1-09-integration/evidence/ls-remote-before-push.txt`, `ls-remote-after-push.txt` — new, full `git ls-remote` snapshots before and after the integration push (only target ref changed).
- `.docs/reports/S13/ex-m1-09-integration/evidence/commands-transcript.txt` — new, verbatim Actor command transcript.
- `.docs/state/streams/S13.yaml` — record_revision 10 to 11: status `submitted-for-review`, actor `REV`, milestone/gate/next_action/target_ref updated to record the executed integration, target readback, CI run `50484920046`, preserved limitations and the route to independent REV integrated-evidence confirmation; other fields retained (`assignment` M1-09-INT-EX, revision 2, attempt 1, workspace `solo-ex-m1-09-integration`, base/candidate SHAs).

No other path was added, changed or deleted on `seaop/communication` by this run. No plan, assignment, workflow, product, test, manifest, lockfile, `.seaop` or prior report was changed. The canonical `.docs/execution-report.md` remains the empty template. No record is retired by this run.

## Acceptance evidence summary and checks of this run

Required outcomes of the dispatch, by status:

- **Done — entry verification and stop checks (IAC-1, IAC-7):** all candidate/base/target/tree/blob/workflow pins verified at entry and re-read before the push; no drift; no stop condition; recovery anchor recorded.
- **Done — non-rewriting integration, scope integrity and target readback (IAC-2, IAC-3):** local `git merge --ff-only`; normal non-forced push; target tip `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; tree `6ba6d6b5447624e006340540ff59856074e23fe5`; diff exactly one added file; candidate, `main` and communication unchanged by the integration push.
- **Done — verification at the integrated revision (IAC-4):** push-triggered two-host `rust-verify` run `50484920046` success on `ubuntu-24.04`, `windows-2025` and the push-conditioned `avif-reference-oracle`; run/job IDs, step outcomes, raw logs and gate tokens recorded. Local gates not run (IR-1) and recorded as not run.
- **Done — evidence limitations preserved (IAC-5):** NF-05 remains `GAP`; accepted classes unchanged; RF-2 job-level binding, RN-1, RN-2, RF-3 and RF-4 stated; no new NF claim or re-adjudication.
- **Done — publication and successor routing (IAC-6):** report, evidence and S13 record_revision 11 published together by local Git fast-forward; remote readback reported in the Owner return; next route is independent REV integrated-evidence confirmation under a separately issued assignment.

Checks of this run, by status:

- **Observed:** the live communication, target and candidate tips equal to their pins at entry and at the pre-push re-read; the SEAOP manifest `0.9-pilot` 32/32 SHA-256 values on raw Git bytes and disk with exact 32-entry inventory; local Git object identities (trees, merge base, commit chain, single-path diff and blob); the unchanged workflow blob at both tips and its triggers, jobs, permissions, action pin and runners; the public repository, unprotected target branch, empty rulesets and open PR set; the fast-forward merge result, push result, post-push refs, commit parent, compare result and `ls-remote` before/after difference; CI run `50484920046`, its three jobs, step counts and conclusions, runner identities, raw job logs, gate tokens, test totals, m1_09 test outcomes and oracle tokens; the S13 state schema shape and field changes; workspace status and scratch disposition.
- **Supplied, not re-adjudicated:** the accepted M1-09 evidence, accepted classes and REV outcome-review decision; the REV integration-readiness decision and EP authorisation; the Owner dispatch, model route and workspace alias; the prior M1-01 and M1-08 records. The internal claims of prior reports are not re-reviewed beyond the pins used.
- **Pending:** none for this integration submission; independent REV confirmation of the integrated evidence, EP closure under G11 and record retirement remain downstream.
- **Not run:** local cargo gates (no MSVC linker; IR-1), local build/test/clippy/cargo-deny/architecture checks; no `workflow_dispatch` or CI re-run beyond the single push-triggered run; no separate advisory/OSV query; no rollback (not required); no integration of any other ref; no deployment, release or `main` promotion.

## Deviations, blockers and not-run checks

- **Permanent checkout (Owner boundary).** The shell's starting directory was the permanent checkout. The first command printed the current directory and listed that directory's top-level names with `Get-ChildItem`; `Test-Path` also confirmed the authorised workspace was absent before it was created. No Git command ran there, no file content was read and no file, ref or configuration there was changed; no index refresh was triggered. It was not used for any work. The condition (including pre-existing state reported by earlier runs) is left for Owner disposition.
- **Permanent-checkout Git object read during manifest verification (deviation, read-only).** In the first raw-Git manifest verification, the .NET child-process loop for `git cat-file blob HEAD:<path>` did not set an explicit working directory and inherited the shell's default working directory, which was the permanent checkout, so it read the HEAD blobs of the 32 manifest files from that checkout instead of the authorised workspace. The command was read-only (`git cat-file`); it changed no file, ref, index or configuration and performed no network operation. The verification was repeated inside the authorised workspace with the process working directory set explicitly to the workspace: 32/32 raw Git blob SHA-256 values and 32/32 disk values matched the manifest. No other Git command ran in the permanent checkout. The read-only access is reported honestly for Owner awareness.
- **Other Actors' workspaces.** Not accessed.
- **Model route.** See Run identity; the actual session model is not asserted and no Ollama Cloud catalogue, credit or inference claim is made.
- **Local gate availability (IR-1).** No MSVC linker; local gates not run; the two-host CI run is the §1 evidence and this report is not a local gate result.
- **System temp.** Commands before the workspace and TEMP/TMP/TMPDIR redirect ran with the Windows default TEMP; they created no run-owned file there deliberately. During long polling, the tool harness wrote its own `proceed-while-running…log` under its application temp directory; it is harness-owned, not run-owned, and was left untouched. No run-owned system-temp residue remains.
- **Intervening publications.** None during entry and integration; the pinned communication tip stayed `46697f3193…` until this report publication.
- **Blockers.** None.

## Workspace, documentation parity and hygiene

- Workspace: fresh clone at the pinned communication publication, single worktree, clean at entry; the local `solo-wo-118-avif-v4-r01` branch is at `cbfc2ffe…` after the fast-forward and push; the candidate branch was never modified; report/evidence/state changed only on `seaop/communication`.
- **Scratch (G05).** `TEMP`, `TMP` and `TMPDIR` were redirected to `<workspace>/.temp/ex-m1-09-integration` after the workspace existed. It held the transient raw-blob extraction, the extracted target workflow, and the `ls-remote` before/after snapshots (the snapshots were promoted into `evidence/`). All scratch is removed at exit and zero run-owned residue remains; the exact disposition is reported in the Owner return. No `target/` build cache exists in the workspace (no local build was run).
- **Documentation parity.** Local and remote parity of the changed paths and the whole tree after publication is verified after the push and reported in the Owner return.

## Remaining work and next handoff

- **Next actor: REV (integrated-evidence confirmation)** under a separately issued assignment by EP, pinned to the publication SHA of this report (reported in the Owner return) — REV confirms the integrated evidence: actual target readback (`solo-wo-118-avif-v4-r01@cbfc2ffe…`), integrated tree/diff, the push-triggered CI run `50484920046` (both host jobs and oracle), the preserved limitations and this report's evidence.
- **Then EP:** on REV confirmation, close M1-09 under G11 and retire the retained acceptance records; the NF-05 GAP stays open with its EP/MCA route; the M1-08 EX authorisation remains gated on M1-09 being accepted, integrated and closed; F1 to F6 and D-PIN-01 (S50) are unchanged; no deployment, release or `main` promotion follows from this order (promotion to `main` remains Owner-reserved, D-Target).
- **Records for later retirement (G11):** this report, its evidence, S13 record_revision 11 and the M1-09 integration assignment/handoff are consumed only as the EP closure decision provides; until then they stay reachable at their exact SHA and paths.
- **Publication:** report, evidence and S13 record_revision 11 are published together to `seaop/communication` by local Git fast-forward from checked parent `46697f3193cb18c2910bcbd0621c623661b1e659`; the resulting publication SHA and remote readback are reported in the Owner return.






