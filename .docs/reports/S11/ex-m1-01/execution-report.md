# Execution report — EX M1-01-EX r2 (attempt 1 continuation): baseline verification, A1 security/currency and pin re-proof (S11)

## Run identity

- Role: EX. Assignment: `.docs/assignments/M1-01-EX.md` r2 — CONTINUATION of attempt 1, Standard evidence-only verification order, M1-01, stream S11. State at entry: `.docs/state/streams/S11.yaml` record_revision 5, assignment M1-01-EX, actor EX, status `authorised`, attempt 1. Handoff `.docs/handoffs/HO-M1-01-EX.md`. Authority chain: EP commission M1-01-EP-01 r1 (`.docs/execution-report.md`, publication `seaop/communication@174d010563d90bf2457c43008ce0f2b124ff0cfc`, checked parent `65bca0f2711a5ac1ae9f82951520382018261808`) under the standing Owner operational verification direction (`.docs/project.md`, 18 Dec 2026), independent REV decision `70bd409b652c55a74b1ff9037bf24310f41ca93b:.docs/reports/S11/rev-m1-01/execution-report.md` (attempt 1 reviewed, AC1 open, held — not failed). Receiving role EX is distinct from the review assignment `.docs/assignments/M1-01-REV-02.md` r1. Continuation, not a reset: the attempt-1 checkpoint at `8857a0afc74c7fd3b758f20bf5bcba4efbef8787` is preserved by reference and summary (below) and was not discarded.
- Model route: dispatched Ollama Cloud `deepseek-v4.1-flash:1214-cloud`, single execution phase; no fallback or provider switch. Public catalogue check 2026-12-18: the tag `1214-cloud` is listed on the Ollama library tags page for `deepseek-v4.1-flash`. The actual serving provider, served tag, account credits and token usage are not observable from inside this session and are not claimed.
- Mode: local-only execution in the established permanent project root (workspace alias `solo-ex-m1-01`; private root redacted here per `.docs/project.md`). Repository: https://github.com/provelopment/provelopment-foundation-solo. Serial local schedule; no additional clone or worktree.
- Refs at entry: local HEAD and live `seaop/communication` both `28dd7eedbdd4579141d9488a704e936b002e947d` (`git ls-remote` agreed at entry and again before publication); working tree clean apart from the ignored pre-existing `target/`; one worktree; no stash; no `.temp/`. Verification baseline `solo-wo-118-avif-v4-r01@9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (tree `1ba876a5542af0dcc6f9dce6b540a8b4a7396e16`), read-only; no candidate branch; `candidate_sha` null; target `seaop/communication` for report publication only; no integration.
- Preserved pinned evidence read: attempt-1 submission `8857a0afc74c7fd3b758f20bf5bcba4efbef8787:.docs/reports/S11/ex-m1-01/execution-report.md`; REV decision `70bd409b652c55a74b1ff9037bf24310f41ca93b:.docs/reports/S11/rev-m1-01/execution-report.md` (G1, P1, P2, O1, O2 carried); EP commission report at `174d010563d90bf2457c43008ce0f2b124ff0cfc:.docs/execution-report.md`; `.docs/execution-plan.md` r4 (§1, M1-01 and D-PIN-01 definitions, operational verification routes); `.docs/plan.md`; `.docs/project.md`; `.docs/architecture.md`; S11 record_revision 5; S50 record_revision 1; D-PIN-01 assignment M1-01-MCA-01 r1.
- Environment actually used (this run): Windows 11 Pro 10.0.26300 x86_64 host (the same permanent host as attempt 1), PowerShell 7.7.1, Git 2.56.0.windows.3, GitHub CLI 2.103.2 (authenticated account `provelopment`, token scopes `gist`, `read:org`, `repo`, `workflow`; credential not disclosed), Docker Desktop 29.10.2 Linux engine (linux/amd64). No local build, test, cargo, cargo-deny or advisory-scan command was repeated: the attempt-1 local results at the exact baseline are retained unchanged (below) and the new evidence was obtained through the two authorised Actor-operated routes (R1a GitHub Actions `workflow_dispatch`; R1b pinned oracle in a clean Ubuntu 24.04 container).
## Outcome and work performed

**EX submission to independent REV review: continuation of attempt 1 executed at `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`. AC1 is now met: the unchanged `rust-verify` workflow ran at the exact baseline on both hosted hosts (`ubuntu-24.04` and `windows-2025`, Windows MSVC, all 972 Windows tests including the five previously privilege-failing tests, complete Linux verification including the Ubuntu-only steps, six N102 canaries and the 12-run `n102_01` repeat, release build/smoke, tripwires, architecture checker/self-test, cargo-deny 0.20.2 on both hosts), and the pinned AVIF oracle was measured natively at the exact baseline with the exact pinned toolchain and matched every pinned golden. AC2, AC3, AC4, AC5, AC6 and AC7 are met. P1/P2 precision is corrected; O1 upstream currency/support evidence is recorded with dated sources and currency findings are routed to EP/MCA. The advisory hold is not triggered. No product, test, fixture, manifest, lockfile, workflow, pin or dependency change was made; no workflow or trigger edit, no baseline push, no pull request, no candidate branch, no paid processing, integration, deployment or release.**

| Item | Result |
|---|---|
| Dispatch / authority validation | Pass: pinned and live communication `28dd7ee`; local HEAD `28dd7ee` clean; assignment r2, handoff, S11 record_revision 5, stream and slot consistent; baseline ref tip `9a5a38be` resolved read-only; workflow blob `8933fb2f...` at that ref |
| R1a two-host `verify` (unchanged workflow, `workflow_dispatch`) | PASS — run `50259965990` (event `workflow_dispatch`, head `9a5a38be...`, conclusion `success`): `verify (ubuntu-24.04)` job `155015906548` success, `verify (windows-2025)` job `155015906144` success (MSVC target), `avif-reference-oracle` job `155015908976` skipped as designed |
| R1b pinned AVIF oracle (Actor-operated Ubuntu 24.04 container) | PASS — environment identity, package versions, `avifdec` sha256 `845c02f6...`, Python 3.12.3, Pillow 10.2.0 all exact; `pristine_manifest_matches=true`; mutation rejections 3/3; alpha referee `positive_pin=matched`, `mutation_rejections=2/2`, `alias_refusal=verified`, `n123_gate reference=accepted` |
| P1/P2 precision | Corrected and independently re-verified (raw blob `Cargo.lock` sha256 `e891181e...`, 24,095 bytes; `b13ee98c...` is the Windows CRLF checkout digest; 104 entries = 100 crates.io registry + 4 workspace members) |
| AC7 / O1 currency and support | Recorded for every pinned component with source and access date 2026-12-18; currency findings routed to EP/MCA; no pin change |
| Security (AC2/AC4) | Preserved 18 Dec 2026 cargo-deny 0.20.2 + OSV result retained; fresh cargo-deny 0.20.2 gate in the dispatched run on both hosts: advisories/bans/licenses/sources `ok`, 0 errors, 0 warnings, DB commit `79da0be...`; advisory hold not triggered |
| Pin authority (AC3) | Unchanged from attempt 1; the six gaps remain routed to MCA under D-PIN-01 (S50); no pin changed, no accepted work reopened |

## Changed paths and exact revisions

- Published change: `.docs/reports/S11/ex-m1-01/execution-report.md` (this consolidated continuation report) and `.docs/state/streams/S11.yaml` (record_revision 6, `submitted-for-review`), committed together on `seaop/communication` against the checked parent `28dd7eedbdd4579141d9488a704e936b002e947d` and pushed by normal fast-forward. No other path changed.
- No change to product source, tests, fixtures, manifests, `Cargo.lock`, `deny.toml`, workflows, `AGENTS.md`, `.seaop/`, the plans or other streams (S50 untouched). The baseline tree was not modified (the container checkout was clean; the local permanent checkout never left `seaop/communication`).
- No candidate branch created (`solo-wo-m1-01-r01` reserved and not created); no push to `solo-wo-118-avif-v4-r01`, `main` or any technical ref; no integration; no release.
## R1a — free CI `verify` through the unchanged workflow (`workflow_dispatch`)

### Pre-dispatch validation (recorded at execution time, 2026-12-18T08:47Z, before dispatch)

| Check | Observed |
|---|---|
| Ref tip | `git ls-remote origin refs/heads/solo-wo-118-avif-v4-r01` → `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (equal to the approved baseline) |
| Workflow blob at that ref | `git ls-tree 9a5a38be ... .github/workflows/rust-verify.yml` → `8933fb2f1e0363962b62d49339e501428059439a` (3487 lines) |
| Triggers | `push` on `[main, solo-wo-118-avif-v4-r01]` (lines 38–47), `pull_request` on `[main]` (48–59), `schedule` cron `17 4 * * *` (60–61), `workflow_dispatch` with no inputs (line 62) |
| Permissions / secrets | Top-level `permissions: contents: read` (lines 64–65); the oracle job repeats `permissions: contents: read` (3154–3155); no `secrets.` reference, no `environment:`, no `continue-on-error:` anywhere in the file (grep of the blob; the only occurrence of those tokens is in comments) |
| Actions | The only `uses:` is `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1` with `persist-credentials: false` (lines 101–105 and 3160–3163) |
| Runners and timeouts | `verify` matrix: `ubuntu-24.04` and `windows-2025` only (lines 87–93), `timeout-minutes: 45` (line 80); `avif-reference-oracle`: `runs-on: ubuntu-24.04` (3152), `timeout-minutes: 15` (3153). No `runs-on` for any larger/paid runner |
| Oracle-job condition | `if: github.ref == 'refs/heads/solo-wo-118-avif-v4-r01' && github.event_name == 'push'` (line 3151) → not satisfied by `workflow_dispatch` |
| Cost / side-effect class | Repository `provelopment/provelopment-foundation-solo` is `private: false`, `visibility: public`, `archived: false` (`gh api repos/...`), workflow `rust-verify` id `410894724`, state `active`. G08 class public / no deployment; standard free GitHub-hosted runners only; the dispatch's only side effect is the workflow run itself |

### Dispatch and run identity

- Command: `gh workflow run rust-verify.yml --repo provelopment/provelopment-foundation-solo --ref solo-wo-118-avif-v4-r01` (no workflow, trigger or ref edit).
- Run: **`50259965990`** — https://github.com/provelopment/provelopment-foundation-solo/actions/runs/50259965990
- Event `workflow_dispatch`; head SHA `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`; created `2026-12-18T08:47:23Z`; completed `2026-12-18T08:57:51Z`; conclusion **`success`**.

| Job | Job ID | Conclusion | Started – completed | Steps |
|---|---|---|---|---|
| `verify (ubuntu-24.04)` | `155015906548` | **success** | 08:47:28Z – 08:54:43Z | 73 (0 non-success) |
| `verify (windows-2025)` | `155015906144` | **success** | 08:47:27Z – 08:57:51Z | 73 (0 non-success) |
| `avif-reference-oracle` | `155015908976` | skipped | 08:47:26Z – 08:47:25Z | (event-conditioned on `push`; not run by design) |

### Host identity and toolchain (job logs)

| Identity | `ubuntu-24.04` | `windows-2025` |
|---|---|---|
| `commit=` | `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` | `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` |
| `tree=` | `1ba876a5542af0dcc6f9dce6b540a8b4a7396e16` | `1ba876a5542af0dcc6f9dce6b540a8b4a7396e16` |
| `lock_sha256=` | `e891181e22e086c7d05e5428c0ba17a1261cea9f993be2044fc3b92d9c268ea3` (LF checkout) | `b13ee98c34237660aa823abdfcc136e6101be8eb2252c6ee010dc99c00c78946` (Git for Windows CRLF checkout) |
| `runner_os=` / `runner_arch=` | Linux / X64 | Windows / X64 |
| `image=` | `ubuntu24-20261129.29.1` | `win25-vs2026-20261213.340.1` |
| Toolchain | `1.99.1-x86_64-unknown-linux-gnu` installed; `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)` | `1.99.1-x86_64-pc-windows-msvc` installed; `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`; asserted host `x86_64-pc-windows-msvc` (**Windows MSVC target confirmed**) |
### Two-host `verify` results (both jobs: 73 steps, no non-success step)

| Gate | `ubuntu-24.04` (job 155015906548) | `windows-2025` (job 155015906144) |
|---|---|---|
| Locked metadata / package-set gate | step success; `metadata=ok workspace_members=4` | step success; `metadata=ok workspace_members=4` |
| Format (`cargo fmt --all -- --check`) | step success | step success |
| Strict lint (`-D warnings`, all targets, all features) | step success (`Finished` dev profile 17.24 s) | step success |
| Workspace tests (`--workspace --all-targets --locked --no-fail-fast`) | **52 targets, 971 passed, 0 failed, 0 ignored** | **52 targets, 972 passed, 0 failed, 0 ignored** |
| Architecture checker (real checkout) | `architecture=legal packages=4 targets=53 files=112 edges=222` | `architecture=legal packages=4 targets=53 files=112 edges=222` |
| Architecture refusal self-test | `self-check=passed cases=29` | `self-check=passed cases=29` |
| Test-failure tripwire (normal) | step success | step success |
| Test-failure tripwire (injected `SOLO_CI_INJECT_TEST_FAILURE=1`) | `SOLO_CI_TRIPWIRE_INJECTED_FAILURE: deliberate test-only fault for CI failure-sensitivity evidence`; `test result: FAILED. 0 passed; 1 failed` (intended red) | `SOLO_CI_TRIPWIRE_INJECTED_FAILURE: ...` (intended red) |
| Release build (`--release --locked`) | step success | step success |
| Release CLI smoke | `release_smoke=verified accepted_exit=0 refused_exit=2` | `release_smoke=verified accepted_exit=0 refused_exit=2` |
| Component security gate (pinned cargo-deny 0.20.2) | `advisories ok: 0/0/0`, `bans ok: 0/0/0`, `licenses ok: 0/0/102 notes`, `sources ok: 0/0/0`; `security_gate=pass db_commit=79da0be5562ad9d0ef2455b2ec0144c376375db4 fetched_at=2026-12-18T08:47:44Z`; scanner asset `cargo-deny-0.20.2-x86_64-unknown-linux-musl.tar.gz` sha256 `9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f` | same four classes `ok`; `security_gate=pass db_commit=79da0be... fetched_at=2026-12-18T08:48:05Z`; scanner asset `cargo-deny-0.20.2-x86_64-pc-windows-msvc.tar.gz` sha256 `975a22143262fd27476d19ee00c7af67978426e40e1dee94eed6bbade1cf87dc` |
| Lock assertion by the gate | `DENY_LOCK_SHA256` = the pre-run value; lock unchanged | same |
| Ubuntu-only: advisory negative probe | `negative_probe=refused exit=1 advisory=RUSTSEC-2026-0009` (`time@0.3.46`) | not applicable (skipped) |
| Ubuntu-only: R03 btrfs snapshot filesystem | `mkfs.btrfs` (btrfs-progs v6.6.3); loop device mounted; `supported_fstype: fstype=btrfs block=4096`; `test the_mandatory_btrfs_fixture_stages_anonymous_objects ... ok`; cleanup step `unmounted=...`, `removed_mountpoint=...`, `removed_image=/home/runner/work/_temp/solo-r03-50259965990-1.img`, step success | not applicable (skipped) |
| Ubuntu-only: forbidden-import / bypass refusal with restore | `pre_injection_real_tree=legal`; `forbidden_import_probe=verified injected_exit=1 restored_sha256=a764cf884d33ff5c04ea62aa469f4d2af97d43ec0335e0a986121c33669a224a` | not applicable (skipped) |
| Ubuntu-only: two clean release builds byte-for-byte | `clean_release_sha256_a=b2c9b72084c9f8a7820b153e4a021975a1aeff51a667f6949568afd74abb33cf`, `clean_release_sha256_b=` same, `clean_release_bytes=4807656`, `reproducibility=verified` | not applicable (skipped) |
| Windows-only: N102 isolation canaries | not applicable (skipped) | 6 canaries passed, 0 failed (`n102_01`…`n102_06`); `n102_06 repeats=3 refusals=0 distinct_lines=3` |
| Windows-only: N102 event-identity repeatability (12 runs) | not applicable (skipped) | `N102 repeat 1/12 passed` … `N102 repeat 12/12 passed` (12/12) |
| Deliberate RED oracle sensitivity | step success (no stdout in log) | step success |
| Job summary | step success | step success |

### The five previously privilege-failing tests on `windows-2025` (MSVC)

All five now execute and pass on the hosted Windows runner (attempt 1 could not create symlink fixtures on the unprivileged local host, `os error 1314`):

- `test source_read_native::windows_confinement_proofs::a_reparse_point_root_is_refused ... ok`
- `test source_read_native::windows_confinement_proofs::an_intermediate_reparse_point_is_refused_by_the_bootstrap_walk ... ok`
- `test r03c2_08_leaf_intermediate_and_hard_links_are_refused ... ok`
- `test a_leaf_that_is_a_link_is_refused ... ok`
- `test n127::n127_03_separate_native_root_symlink_hardlink_and_changed_source_refused ... ok`

No test was skipped or weakened: 0 ignored on both hosts; the injected tripwire failure is the only red step and is the designed failure-sensitivity proof.
## R1b — pinned native AVIF oracle measurement (Actor-operated clean Ubuntu 24.04 container)

### Environment identity

- Host: the established permanent project root on Windows 11 Pro 10.0.26300 x86_64; Docker Desktop 29.10.2 Linux engine (`OSType=linux`, `Arch=amd64`).
- Container: `seaop-ex-m1-01-oracle` (run-owned) from the official image `docker.io/library/ubuntu:24.04`, image digest `sha256:b70dd3c4c01054b2d52f59986b17a9b070612a0a8eee1bc8a8dde885bd120e18` (`docker pull`, 2026-12-18).
- Inside the container: `PRETTY_NAME="Ubuntu 24.04.5 LTS"`, `VERSION_ID="24.04"`, `VERSION_CODENAME=noble`, `dpkg --print-architecture` = `amd64`, kernel `6.18.58.1-microsoft-standard-WSL2` (the Docker Desktop Linux VM kernel). The r2 assignment expressly authorises "a clean official Ubuntu 24.04 container via the Linux container capability recorded on the host"; the kernel is recorded here for completeness and is not presented as a bare-metal host. Attempt 1's exclusions applied to WSL/shared-mount substitution for verification hosts; this route is the separately authorised R1b container route.
- Container checkout of the exact baseline: `git init` + `git fetch --depth 1 origin 9a5a38be61f8f9e0bcf7045ee32babf52f00422e` + `git checkout FETCH_HEAD` (public repository, read-only; `git status --porcelain` clean); `git rev-parse HEAD` = `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`; tree `1ba876a5542af0dcc6f9dce6b540a8b4a7396e16`; `sha256sum Cargo.lock` = `e891181e22e086c7d05e5428c0ba17a1261cea9f993be2044fc3b92d9c268ea3`.

### Pinned toolchain verification (dpkg / digest, inside the container)

| Pin (from `reference-goldens.json`, `state: pinned`) | Expected | Observed |
|---|---|---|
| `avifdec` sha256 | `845c02f6194140824189018c87d4fff400655070615466f6610f3904ba4cc096` | **`845c02f6194140824189018c87d4fff400655070615466f6610f3904ba4cc096`** (`/usr/bin/avifdec`) |
| `avifdec --version` | `Version: 1.0.4 (dav1d [dec]:1.4.1, libgav1 [dec]:0.18.0, aom [enc/dec]:v3.8.2, rav1e [enc]:0.7.1 (UNKNOWN), svt [enc]:v1.7.0)` / `libyuv : available (1883)` | exact match |
| `libavif-bin` | `1.0.4-1ubuntu3` | `libavif-bin=1.0.4-1ubuntu3` (`libavif16=1.0.4-1ubuntu3`) |
| `libdav1d` | `1.4.1-1build1` | `libdav1d7=1.4.1-1build1` |
| `python3-pil` | `10.2.0-1ubuntu1.5` | `python3-pil=10.2.0-1ubuntu1.5` |
| Python | `Python 3.12.3` | `Python 3.12.3` (`python3` 3.12.3-0ubuntu2.1, `python3.12` 3.12.3-1ubuntu0.19) |
| Pillow | 10.2.0 | `pillow=10.2.0` |
| CLI capabilities | `--codec`, `--jobs` (and `--depth`) | all three flags present in `avifdec --help` |

Linked libraries (recorded for identity): `libavif.so.16` sha256 `c9196de5e0bb027bba04524c56b0a9a5e573d4777870fdea6db78b2624c89a2f`; `libdav1d.so.7` sha256 `314d53716c5f74d39dcfcfe29e341671ad25bf43022a218e54d019c35ce5222c`. Fixture source digests matched the pinned `source_sha256` values (`abc_color_irot_alpha_irot.avif` `b371cc88…`, `…_NOirot.avif` `f2c8cd6d…`, `clap_irot_imir_non_essential.avif` `33f869fc…`, `fox-profile0.10bpc…` `1564a6cd…`, `fox-profile0.8bpc…` `a0ae1ad1…`, `fox-profile2.12bpc…` `ce734812…`, `white_1x1.avif` `ea4e43d1…`).

### Method

The seven `run` scripts of the baseline `avif-reference-oracle` job (blob `8933fb2f…` at `9a5a38be`) were extracted verbatim from the workflow file in the container and executed in order against the baseline checkout, with `RUNNER_TEMP=/work/runner_temp` and `FIXTURES=crates/solo-cli/tests/fixtures/avif`, following the workflow's oracle sequence (`avifdec --codec dav1d` Y4M planes and display-oriented RGBA, parser proof, full recomputation of every pinned fact with three mutation rejections, associated-alpha referee, cleanup). The container runs as root and has no `sudo`; the only adjustment was removing the `sudo ` prefix from the install step's two `apt-get` lines. Everything else, including all measurement, verification, mutation and referee logic, is the pinned workflow's own code.

### Results (exit codes and actual output)

| Step | Exit | Output |
|---|---|---|
| 02 install/identity | 0 | `manifest_state=pinned`; identity files written (table above) |
| 03 Y4M/RGBA extraction | 0 | 4 Y4M (`white_1x1`, `fox-profile0.8bpc.yuv420`, `fox-profile0.10bpc.yuv420`, `fox-profile2.12bpc.yuv420`) and 2 PNG (positive `…_irot` + negative `…_NOirot`) decoded; 5 measurement JSONs produced |
| 04 parser proof | 0 | `self-test: 21 passed, 0 failed`; absent-input refusals exit 2 for both Y4M and PNG; `parser_refusals=verified` |
| 05 recompute every pinned fact + mutations | 0 | **`pristine_manifest_matches=true`**; `mutation_rejected=source_sha256`, `mutation_rejected=plane_sha256`, `mutation_rejected=rgba_sha256`; `mutation_rejections=3/3` |
| 06 associated-alpha referee | 0 | `n123_reference positive_pin=matched`; `negative_measured=true`; `same_coded_rgba=true same_display_rgba=true alpha_differences=0 rgb_differences=0`; `mutation_rejections=2/2`; `cleanup=complete`; `alias_refusal=verified`; `n123_gate reference=accepted` |
| 07 cleanup | 0 | `oracle_cleanup=complete` (`measured/`, `tool/` and referee files removed; verified absent) |
### Measured values versus the pinned goldens (all equal; `pristine_manifest_matches=true`)

| Fixture | Geometry / chroma / depth | Measured aggregate or RGBA digests | Match |
|---|---|---|---|
| `white_1x1.avif` (Y4M) | 1×1, `444`, 8-bit | aggregate `babab0b045e26527837a92d3bef9250ee5150cdd826d0db79d7ca3435abbac28`; Y `3e151409ace91cb3394fecd59e92b5dc42c0aad29993a1858f2f70a0866a539b`; U/V `76be8b528d0075f7aae98d6fa57a6d3c83ae480a8469e668d7b0af968995ac71` | equal |
| `fox-profile0.8bpc.yuv420.avif` (Y4M) | 1204×800, `420jpeg`, depth 8 | aggregate `ea256608b4df99f3931321787a5574df001f1a7e5a16e2874706028660986f52`; Y `a0d2f16c5eec8b8cf6c4f973b8e2bfea864fb868e45789e785cb9d688444325d` (stride 1204); U `f83510f5f8ef19abc9dba602555e159de9391322a2d89d47957adb49343b1e29`; V `c054abd53416e5809fda27e101136a41d8573e05675d9a07072cb0e6cd75a0b2` (stride 602) | equal |
| `fox-profile0.10bpc.yuv420.avif` (Y4M) | 1204×800, `420p10`, depth 10 | aggregate `0aff22577675f13e73682aa7ad25d2e51373e16edcaa43d2cd7f7f5eb97b5c2a`; Y `8d5c27f7416fe85d83f2ab7e05d30aa6d811a1e5076120b2e5845685291c2ad3` (stride 2408); U `3f199ee6d40855562447c55096dbee64f9d816100f3720f9347358ba18cceeab`; V `81df894fb38bbd92a7d7ceaf1589ea24ad4f98435a762d0173d0ab9600ac8b0d` (stride 1204) | equal |
| `fox-profile2.12bpc.yuv420.avif` (Y4M) | 1204×800, `420p12`, depth 12 | aggregate `9b6d6347e6fd6d810189d7f7f9005aeec869069a28e83b79914b5481ac6cfa00`; Y `801efc14eb584b92dd2fb38b38c3d9bdd8ece7f23a154701411f956be0647b00` (stride 2408); U `b652cb6b6e57456a5030a57a16db97a4539fd26da7a24c80f01a178feffd0b10`; V `2e699cbfb5062e22a1f4ebc937b86e9aecf7c8059a484fc24f5259bedd227244` (stride 1204) | equal |
| `abc_color_irot_alpha_irot.avif` (PNG, coded 512×256, display 256×512) | alpha min 128, max 255, non-opaque samples 123952 | `png_sha256` `20c06c7c94427c97ef962b5529a633a42f90f4c05bebc1c99ef0b813fd12f97b`; `rgba_sha256` `5102863ca73f618c60944e490aa3982e7a1afd6975f4d0edf12b40ac85c88f82`; `rgba_display_sha256` `950be879c536c208d4e2dc0cdb8aa698e73922b4a57e8070c4fea389c84cc744` | equal |
| Negative `abc_color_irot_alpha_NOirot.avif` | refused by authored media policy; same coded RGBA | `rgba_sha256` `5102863c…`, `alpha_differences=0`, `rgb_differences=0`; `alias_refusal=verified` | equal |

### Cleanup

- Step 07 removed `$RUNNER_TEMP/measured`, `$RUNNER_TEMP/tool` and the referee files and verified their absence (`oracle_cleanup=complete`); the container checkout stayed clean (`git status --porcelain` empty after the run).
- At exit the run removed the run-owned container (`docker rm -f seaop-ex-m1-01-oracle`) and the run-owned image (`docker rmi ubuntu:24.04`: `Untagged`, `Deleted sha256:b70dd3c4…`). `docker ps -a` shows no run-owned container; `docker images ubuntu` is empty; no run-owned volume was created.
## P1/P2 precision corrections (REV binding corrections, independently re-verified)

| Item | Correction recorded | Independent verification in this run |
|---|---|---|
| P1 canonical `Cargo.lock` identity | Canonical identity is the raw Git blob SHA-256 **`e891181e22e086c7d05e5428c0ba17a1261cea9f993be2044fc3b92d9c268ea3`** (blob 24,095 bytes, LF). The previously published `b13ee98c34237660aa823abdfcc136e6101be8eb2252c6ee010dc99c00c78946` is the Windows CRLF checkout digest only (964 line-ending conversions, 25,059 bytes). | Local binary-safe extract `git cat-file blob 9a5a38be:Cargo.lock` → 24,095 bytes, 0 CRLF, 964 LF lines, sha256 `e891181e…`. Corroborated by the dispatched run: Linux job `lock_sha256=e891181e…`; Windows job `lock_sha256=b13ee98c…`; container `sha256sum Cargo.lock` = `e891181e…`. |
| P2 package count | The lock has **104 package entries: 100 crates.io registry packages plus 4 workspace members**; the OSV query covers the 100 registry packages. | Counted from the raw blob: `[[package]]` = 104; `source = "registry+https://github.com/rust-lang/crates.io-index"` = 100; `name = "solo-…"` workspace members = 4. Container/CI `metadata=ok workspace_members=4`. |

## AC7 — O1 upstream version currency and support status (access date 2026-12-18)

Sources: crates.io API `GET https://crates.io/api/v1/crates/<name>` and `…/<name>/<version>` (max stable, newest, publication dates, yanked flag, licence, repository); GitHub API `repos/<owner>/<repo>` (`archived`, `pushed_at`); `https://static.rust-lang.org/dist/channel-rust-stable.toml`; `gh api repos/EmbarkStudios/cargo-deny/releases/latest`; `gh api repos/actions/checkout/releases/latest`. All pinned versions are published and **not yanked**.

| Component (baseline pin) | Pin published | Current stable upstream (2026-12-18) | Currency | Upstream support signal |
|---|---|---|---|---|
| `serde 1.0.230` | 2026-12-08 | 1.0.230 | current | `serde-rs/serde` active, pushed 2026-12-08, not archived |
| `serde_json 1.0.157` | 2026-12-07 | 1.0.157 | current | `serde-rs/json` active, pushed 2026-12-07 |
| `image 0.25.10` | 2026-03-10 | 0.25.10 | current | `image-rs/image` active, pushed 2026-11-11 |
| `gif 0.14.2` | 2026-04-09 | 0.14.2 | current | `image-rs/image-gif` active, pushed 2026-10-29 |
| `quick-xml 0.42.0` | 2026-08-22 | 0.42.0 | current | `tafia/quick-xml` active, pushed 2026-12-14 |
| `svgtypes 0.16.1` | 2026-01-09 | 0.16.2 (2026-11-04) | one patch behind | **`linebender/svgtypes` reports `archived: true`** (pushed 2026-11-13) — upstream repository archived (read-only) |
| `oxideav-avif 0.0.18` | 2026-11-13 | 0.0.20 (2026-12-13) | two pre-1.0 releases behind | `OxideAV/oxideav-avif` active, pushed 2026-12-13; young 0.0.x crate |
| `comrak 0.56.0` | 2026-10-06 | 1.4.0 (2026-12-09) | major version behind | `kivikakk/comrak` active, pushed 2026-12-16 |
| `icu_casemap 2.4.0` | 2026-10-22 | 2.4.0 | current | `unicode-org/icu4x` active, pushed 2026-12-18 |
| `icu_locale 2.4.0` | 2026-10-22 | 2.4.1 (2026-12-18) | one patch behind | `unicode-org/icu4x` active |
| `icu_locale_core 2.4.0` | 2026-10-22 | 2.4.0 | current | `unicode-org/icu4x` active |
| `icu_normalizer 2.4.0` | 2026-10-22 | 2.4.0 | current | `unicode-org/icu4x` active |
| `icu_properties 2.4.0` | 2026-10-22 | 2.4.0 | current | `unicode-org/icu4x` active |
| `idna 1.1.0` | 2025-08-21 | 1.1.0 | current | `servo/rust-url` active, pushed 2026-12-17 |
| `idna_adapter 1.2.2` | 2026-04-27 | 1.2.2 | current | `hsivonen/idna_adapter` not archived, pushed 2026-04-27 |
| `rustix 1.1.6` | 2026-10-27 | 1.1.6 | current | `bytecodealliance/rustix` active, pushed 2026-11-30 |
| `windows-sys 0.61.2` | 2025-10-06 | 0.101.0 (2026-11-30) | large 0.x breaking-series gap | `microsoft/windows-rs` active, pushed 2026-12-18 |
| `syn 3.0.9` | 2026-10-12 | 3.0.10 (2026-11-09) | one patch behind | `dtolnay/syn` active, pushed 2026-12-10 |
| `libc 0.2.191` | 2026-10-16 | 0.2.191 | current | `rust-lang/libc` active, pushed 2026-12-15 |
| `rustc 1.99.1` (2026-10-13) | — | stable channel `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 0.101.0`, channel date 2026-11-27 | one stable release behind current stable | Rust stable release channel; 1.99.1 is a recent stable, not a long-term branch |
| `cargo-deny 0.20.2` (CI pin) | — | 0.22.3 (2026-12-03) | two minor versions behind | `EmbarkStudios/cargo-deny` active, pushed 2026-12-08 |
| `actions/checkout` pin `3d3c42e5aac5ba805825da76410c181273ba90b1` | — | latest release `v7.0.1` (2026-07-20); tag `v7.0.1` resolves to the pinned SHA `3d3c42e5…` | current | `actions/checkout` release and git ref |

- Dependabot version-update pull requests against `main`: **#2** `syn` 3.0.9 → 3.0.10, **#3** `svgtypes` 0.16.1 → 0.16.2, **#4** `windows-sys` 0.61.2 → 0.101.0 — all verified `state: open`, `merged: false`, 2026-12-18. They are evidence of newer upstream releases only; none is accepted, merged or authorised.
- **Currency findings routed to EP/MCA (no pin change; not advisories and not untriaged warnings):** **F1** `svgtypes` upstream repository is archived (support/maintenance risk; last release 0.16.2); **F2** `comrak` is a major version behind (0.56.0 vs 1.4.0); **F3** `windows-sys` is a large breaking-series gap behind (0.61.2 vs 0.101.0); **F4** `oxideav-avif` is two pre-1.0 releases behind (0.0.18 vs 0.0.20) and is also the §6A.2 decoder gap under D-PIN-01; **F5** patch-level behind: `syn` 3.0.9 → 3.0.10, `svgtypes` 0.16.1 → 0.16.2, `icu_locale` 2.4.0 → 2.4.1; **F6** toolchain/CI pins not current: `rustc 1.99.1` vs stable 1.100.1, `cargo-deny 0.20.2` vs 0.22.3. Any upgrade is a pin/dependency change requiring a separate D-DEP/Owner-authorised order with fresh A1 evidence.
## R2/N2 pin-authority enumeration and the six D-PIN-01 gaps (AC3 — retained, unchanged)

The full baseline-manifest versus charter §6A.2 enumeration is preserved at `8857a0afc74c7fd3b758f20bf5bcba4efbef8787:.docs/reports/S11/ex-m1-01/execution-report.md` (table of every §6A.2 row, location, finding, authority or gap) and was confirmed by REV at `70bd409b652c55a74b1ff9037bf24310f41ca93b`. Nothing in the manifests, lock or charter changed at the baseline, so the enumeration is unchanged; restated in summary:

- Authority evidenced: `serde =1.0.230` (accepted-history R119 increment) and `serde_json =1.0.157` (accepted-history R104/R105). Matching §6A.2 literals: `comrak =0.56.0`, the ICU4X 2.4.0 family (`icu_casemap`, `icu_locale`, `icu_locale_core`, `icu_normalizer`, `icu_properties`), `idna =1.1.0`, `idna_adapter =1.2.2`, `windows-sys =0.61.2`, `syn =3.0.9`, `rustc 1.99.1` / Rust 2024 / four crates, `cargo-deny 0.20.2`, `image =0.25.10` (version match).
- **Six pin-authority gaps, routed by EP to MCA under D-PIN-01 (S50, assignment M1-01-MCA-01 r1):** `rustix =1.1.6` (commit `65656f111b4d8ef8012fc3d394a316193a54ad59`; no accepted-history version-change entry); `gif =0.14.2`; `quick-xml =0.42.0`; `svgtypes =0.16.1`; `oxideav-avif =0.0.18` versus the §6A.2 native `libdav1d` decoder row; `libc =0.2.191`.
- No pin, manifest, lockfile, workflow or product file was changed; no dependency change is authorised or implied; accepted work was not reopened. Disposition is pending under S50/MCA.

## Attempt-1 evidence retained (preserved at `8857a0afc74c7fd3b758f20bf5bcba4efbef8787`)

Retained by reference and not repeated (assignment: complete AC1 without needlessly repeating accepted local verification). Attempt-1 local results at the exact baseline, on the local host with pinned `rustc 1.99.1` in run-owned scratch, target `x86_64-pc-windows-gnullvm` (no MSVC linker on the host):

| Attempt-1 gate | Result (at 8857a0af) |
|---|---|
| `cargo metadata --locked` | 104 packages; 4 workspace members |
| `cargo fmt --all -- --check` | exit 0, no diff |
| Strict clippy (host gnu and target gnullvm, `-D warnings`) | exit 0, no warnings |
| Workspace tests (`--no-fail-fast`) | 967 passed, 5 failed (host privilege `os error 1314`), 0 ignored, 52 targets |
| Architecture checker / refusal self-test | `architecture=legal packages=4 targets=53 files=112 edges=222`; `self-check=passed cases=29` |
| CI gate tripwire normal / injected | pass / designed failure (`SOLO_CI_TRIPWIRE_INJECTED_FAILURE`) |
| Release build and CLI smoke | build sha256 `899dad22…` (4,456,960 bytes); smoke accepted 0 / refused 2 |
| Oracle parser self-test | `self-test: 21 passed, 0 failed` |
| cargo-deny 0.20.2 (advisories, bans, licenses, sources) | all `ok`, 0 errors, 0 warnings; RustSec DB commit `79da0be5562ad9d0ef2455b2ec0144c376375db4` (commit date 2026-12-17), fetched 2026-12-18T03:28:06Z |
| OSV `querybatch` over the 100 registry packages | 104 results, 0 vulns (2026-12-18T04:16Z) |

The attempt-1 security result and its time limits are preserved as previously obtained evidence; no later security clearance is claimed beyond the recorded scans (attempt-1 OSV 04:16Z; dispatched cargo-deny gate 08:47–08:48Z at the same DB commit). The attempt-1 AC1 gaps (two-host `verify`, AVIF oracle measurements, five privilege-dependent tests, MSVC target) are closed by R1a/R1b above.

## Acceptance criteria

| Criterion | Status | Evidence |
|---|---|---|
| AC1 exact-revision two-host/oracle/architecture/security results with OS, commands, exit codes and SHA | **Met** | R1a run `50259965990` at `9a5a38be` (ubuntu-24.04 job `155015906548` success, windows-2025 job `155015906144` success, MSVC, 5 privilege tests pass, Ubuntu-only steps, N102 canaries + 12/12 repeat, release smoke, tripwires, cargo-deny); R1b pinned oracle `pristine_manifest_matches=true`, referee `n123_gate reference=accepted`; attempt-1 local results retained |
| AC2 current cargo-deny 0.20.2 evidence over the locked graph | **Met** | Preserved 18 Dec 2026 result plus the dispatched run's fresh gate on both hosts (0 errors, 0 warnings, DB `79da0be…`, lock unchanged) |
| AC3 every charter §6A.2 manifest deviation enumerated with authority or stated gap | **Met** | Attempt-1 enumeration retained; six gaps routed to D-PIN-01/MCA (S50); no pin change |
| AC4 no untriaged material warning and no known malicious or applicable critical/high vulnerability | **Met** | cargo-deny advisories/bans/licenses/sources `ok` on both hosts at the current DB (0 errors, 0 warnings); OSV 0 hits (preserved); all tests pass on both hosts with 0 ignored; no compiler/clippy warnings under `-D warnings` |
| AC5 R119 and MIG-03A not re-accepted; baseline not treated as promotion | **Met** | References are evidence only; no acceptance, promotion, integration or release claimed |
| AC6 advisory hold recorded if triggered | **Not triggered** | No unremediated applicable advisory and no untriaged material warning; hold not activated |
| AC7 explicit upstream version currency and support status with evidence for each pinned component | **Met** | O1 table above (access date 2026-12-18); Dependabot PRs #2/#3/#4 open and unmerged; currency findings F1–F6 routed to EP/MCA |
## Deviations, blockers and not-run checks

- **No blocker remains against AC1–AC7.** The R1a and R1b routes both executed successfully at the exact baseline; the previously held AC1 gaps are closed by actual observed results.
- **Not repeated by design:** local fmt/clippy/tests/architecture/self-test/tripwires/release build/smoke/cargo-deny/OSV from attempt 1 (retained by reference). No local cargo, build or scan ran in this continuation.
- **OSV not re-queried:** the 2026-12-18T04:16Z OSV result (0 vulns over the 100 registry packages) is preserved as previously obtained evidence; the dispatched runs added a fresh cargo-deny 0.20.2 gate over the same locked graph at the same RustSec DB commit `79da0be…` on both hosts. No clearance after those times is claimed.
- **R1b environment limits (recorded for REV):** the clean Ubuntu 24.04 environment was an official `ubuntu:24.04` container (`sha256:b70dd3c4…`) on the host's Docker Desktop Linux engine (kernel `6.18.58.1-microsoft-standard-WSL2`). This is the route the r2 assignment authorises ("clean official Ubuntu 24.04 container via the Linux container capability recorded on the host"). The pinned toolchain was verified by package version and `avifdec` sha256 before any measurement; the measurement, verification, mutation and referee logic were the baseline workflow's own scripts, unmodified except removal of the `sudo ` prefix (container runs as root).
- **R1a scope limits:** `workflow_dispatch` cannot run the push-only `avif-reference-oracle` job (confirmed: job `155015908976` skipped); the dispatch's only side effect was run `50259965990` — no branch, PR, tag, release, environment or deployment was created or triggered; the baseline branch tip and `main` were unchanged after the run (`git ls-remote`).
- **Log-reading limitation:** the "Deliberate RED oracle sensitivity" step recorded success on both hosts but emitted no stdout into the job log; the record is its successful step conclusion within a 73-step job with zero non-success steps.
- **Operational notes (no effect on evidence):** the first read-only Git invocation of this run (`git log`) stalled in the pager because paging was not disabled first; the stalled run-owned `git`/`less` chain was terminated and all later Git commands used `--no-pager`. One early container exec call stalled while parallel Docker CLI calls contended; it produced no effect and was superseded. Harness-owned Cline logs in system temp were not touched.
- **Currency findings F1–F6 (AC7)** are routed to EP/MCA; they are not advisories or untriaged warnings and do not trigger the advisory hold. No pin change was made.

## Workspace, documentation parity and hygiene

- Entry: branch `seaop/communication` at `28dd7eedbdd4579141d9488a704e936b002e947d` (equal to remote), clean except the pre-existing ignored `target/` (680 files, 138,640,769 bytes at entry — the IDE's active rust-analyzer cache, preserved under G05); one worktree; no stash; no `.temp/`.
- Per-run scratch: `.temp/ex-m1-01/` inside the project (extract script, sudo shim, two CI job logs, `lock.blob`, currency script); removed at exit (see Owner return for post-write verification). No system-temp files were created by this run; no `.temp/` retained.
- Container scratch: everything (`/work`, `/work/runner_temp`, steps, logs, checkout) lived inside the run-owned container and was removed with it; the container and the pulled image were removed at exit and verified absent.
- The permanent checkout never left `seaop/communication`; the baseline was never checked out or modified locally. No other Actor's checkout, stream, cache or IDE artefact was touched.
- Publication: this report and `.docs/state/streams/S11.yaml` (record_revision 6) committed together and pushed fast-forward to `seaop/communication` against the checked parent `28dd7ee`; post-publication remote readback, SHA and parity are reported in the Owner return (a commit cannot attest its own publication).

## Remaining work and next handoff

- Route: independent REV review of this continuation submission at the publication SHA and verification revision `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` under the issued assignment `.docs/assignments/M1-01-REV-02.md` r1 and handoff `.docs/handoffs/HO-M1-01-REV-02.md` (alias `solo-rev-s11`, slot `.docs/reports/S11/rev-m1-01-r2/execution-report.md`). No EX authority, promotion, integration, D-DEP approval, reserved decision or release follows from this report.
- EP / MCA: bounded disposition of the six pin-authority gaps under D-PIN-01/S50 (unchanged); consideration of currency findings F1–F6 (AC7) — any upgrade requires a separate authorised order with fresh A1 evidence; no pin change here.
- Advisory hold (R2): not triggered by this continuation; if a later authorised scan finds an unremediated applicable critical/high advisory or untriaged material warning, the authorisation of every dependent code-bearing order is held until a separately authorised remediation order closes.
- No assignment or handoff file is created by EX (no assignment authority).








