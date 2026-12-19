# Execution report — EX M1-09-EX r5 (attempt 1): native filesystem/host evidence matrix (S13)

## Run identity

- Role: EX, Standard evidence order, stream S13, attempt 1. Assignment `.docs/assignments/M1-09-EX.md` r5 AUTHORISED (issued by EP on the independent REV readiness decision M1-09-REV-READY-01 r1 ACCEPT at `5334a85b5f00231e84798ed244e3228a2909729b:.docs/reports/S13/rev-m1-09-ready/execution-report.md`), handoff `.docs/handoffs/HO-M1-09-EX.md`. State at entry: `.docs/state/streams/S13.yaml` record_revision 3 (`authorised`, actor EX, workspace `solo-ex-m1-09`, `candidate_sha: null`). Subject order M1-09, attempt 1.
- Refs: pinned COMM `seaop/communication@04285387a7dffda22e14a6581b67969bc0203eba` (live remote tip and local HEAD verified equal at entry and again immediately before publication). Baseline `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (`solo-wo-118-avif-v4-r01`, verified equal). Candidate branch `solo-wo-m1-09-r01` created from the baseline under this assignment; final candidate SHA `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; the branch diff against the base is exactly one added test file (no production, harness, crate-root, manifest, lockfile or workflow change).
- Mode / workspace: local-only execution in the Owner-authorised isolated workspace with public alias `solo-ex-m1-09` (fresh clone outside the permanent checkout; the private root is not committed). The permanent checkout was not opened, modified or restored. Candidate tree and communication materialisation are distinct: the candidate branch is the base tree plus one new test file; the report, evidence, state and handoff are published to `seaop/communication` by local Git fast-forward from this run.
- Model: Cline agent session; the actual session model is recorded plainly rather than as an Ollama Cloud inference claim. The dispatch recommended `deepseek-v4.1-flash:1214-cloud`; no Ollama Cloud catalogue check, credit, inference or provider change is claimed (G09).
- Environment (local, repository work and dispatch only): Microsoft Windows [Version 10.0.26300.10251], PowerShell 7.7.1, git 2.56.0.windows.3, gh 2.103.2, rustc/cargo 1.99.1 installed. **No MSVC linker (`link.exe`) or Visual Studio/Windows Kits is installed on this host**: a local `cargo test --no-run` link attempt failed with `linker 'link.exe' not found` (exit 101), so local two-host gate evidence could not be produced here; the authorised free-CI `verify` route supplied both native hosts and every gate. GitHub access only through `gh`; local Git for all repository writes.
- Evidence run: GitHub Actions workflow `rust-verify` (unchanged, blob `8933fb2f1e0363962b62d49339e501428059439a`) executed by `workflow_dispatch` on `solo-wo-m1-09-r01` at head `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`: **run `50423296616` — conclusion success**; verify (ubuntu-24.04) job `155578626676` success; verify (windows-2025) job `155578627021` success; avif-reference-oracle job `155578628697` skipped by its push-only condition (not required for this order). Evidence files under `.docs/reports/S13/ex-m1-09/evidence/`: `gh-run-50423296616.log` (raw job logs, 1,723,855 bytes), `m1-09-evidence-lines.txt` (the verbatim `m1_09` lines), `jobs-50423296616.json` (job/step identities and conclusions), `commands-transcript.txt` (verbatim Actor command transcript).

## Outcome and work performed

**Executed the M1-09 evidence order within r5 scope.** The candidate branch `solo-wo-m1-09-r01` was created from the authorised baseline `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`, and one new, uniquely named integration test file was added:

- `crates/solo-adapters/tests/m1_09_native_host_matrix.rs` — test-only evidence matrix for NF-01 to NF-14. It uses the crate's public API and `std` only (no production edit, no existing harness edit, no crate-root registration, no manifest/lockfile/workflow change). Group A cases run on both hosts, Group B inside `#[cfg(target_os = "linux")] mod linux_matrix`, Group C and D inside `#[cfg(windows)] mod windows_matrix`. Every row prints one `m1_09 nf..` evidence line to the raw stdout handle (a direct handle write, not harness-captured `println!`) carrying the host facts, filesystem fact and observed tokens/refusals, so the raw CI job log records the observed outcome.

Candidate branch history (all pushed by local Git fast-forward to `solo-wo-m1-09-r01`; each correction superseded an earlier run that had failed a gate):

1. `828e0aa54b2079499e457d330969371090e34aa4` — initial test file (run `50418269730` failed `Strict lint` on three unused test imports).
2. `824714e2a218e43407c0604e6b9b7d09f08032ab` — unused imports removed (run `50418716492`: NF-05 asset probe used an unsupported extension; Windows NF-12 listed a directory after the ACL deny — both fixed).
3. `89aa2386dfc4b374f9e3d5eafaadd1bfe586c284` — NF-05 probe uses an accepted `.png` asset reference; NF-12 reads the post-condition listing after restoring the fixture ACL (run `50419638568` success, all gates green, but passing-test `println!` output is captured by `cargo test`, so no evidence lines reached the job log).
4. `2c2c69864a8ae1d0f2893f3b8b621c2c4b8c91da` — evidence lines written to the raw stdout handle (run `50420973969`: the architecture checker refuses a custom `macro_rules!` as `MacroUnsupported`).
5. `eb6b8b6aa9896c18bb31efcbf5e54005980c4897` — macro replaced with a plain `emit_evidence(&str)` function (run `50421650817` success with evidence lines for both hosts).
6. `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` — per-row host filesystem facts added (Linux `mountinfo` fstype; Windows `fsutil fsinfo volumeinfo` volume filesystem) and the `/proc` mount names recorded for NF-05. **Run `50423296616`: success on both hosts — final evidence run.**

The workflow was validated before each dispatch at the candidate revision: `workflow_dispatch` trigger present; `permissions: contents: read`; no `secrets.`; no `environment:`; no `continue-on-error` step; only `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1` (persist-credentials false); runners `ubuntu-24.04` and `windows-2025` only (45 min timeout, free GitHub-hosted public runners, no paid runner); the workflow blob is unchanged from the baseline (`8933fb2f1e0363962b62d49339e501428059439a`) and `Cargo.lock` blob is unchanged (`77f2164531b3234d73ea5f7759e8600a60f66068`). No pull request was opened, no baseline push, no workflow/trigger edit, no paid processing; the candidate branch push triggered no run by itself (the workflow triggers only on push to `main`/`solo-wo-118-avif-v4-r01`, PR to `main`, schedule and dispatch).

## Changed paths and exact revisions

Candidate branch `solo-wo-m1-09-r01` (created from base `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`), final tip `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`:

- `A  crates/solo-adapters/tests/m1_09_native_host_matrix.rs` — the only changed path against the base (six commits, all on that one file).
- Unchanged against the base: every production source file, `crates/solo-adapters/tests/host_conformance.rs` and every existing harness, crate roots, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `.github/workflows/rust-verify.yml` (blob `8933fb2f1e0363962b62d49339e501428059439a`).

Publication to `seaop/communication` against the checked parent `04285387a7dffda22e14a6581b67969bc0203eba` (this report cannot attest its own publication SHA; the publication SHA and readback are in the Owner return):

- `.docs/reports/S13/ex-m1-09/execution-report.md` — new, this report.
- `.docs/reports/S13/ex-m1-09/evidence/gh-run-50423296616.log` — new, raw job log of run `50423296616` (both hosts).
- `.docs/reports/S13/ex-m1-09/evidence/m1-09-evidence-lines.txt` — new, verbatim `m1_09` lines extracted from that log.
- `.docs/reports/S13/ex-m1-09/evidence/jobs-50423296616.json` — new, `gh run view 50423296616 --json jobs` output (job/step identities, conclusions, timestamps).
- `.docs/reports/S13/ex-m1-09/evidence/commands-transcript.txt` — new, verbatim Actor command transcript.
- `.docs/state/streams/S13.yaml` — record_revision 3 to 4: status `submitted-for-review`, actor REV, `candidate_sha` `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`, next_action for the independent REV outcome review; gate records the executed evidence summary; all other fields unchanged.
- `.docs/handoffs/HO-M1-09-REV.md` — new, REV outcome-review handoff with the Owner copy-paste dispatch.

No other path was added, changed or deleted. No plan, assignment r5, readiness record, S50 record or `.seaop` file was touched. The canonical `.docs/execution-report.md` remains the empty template.

## Acceptance criteria and verification evidence

### Host identities, filesystems and commands

| Alias | Host identity | Filesystem |
|---|---|---|
| H-L | GitHub-hosted `ubuntu-24.04` runner `GitHub Actions 1000007531` (`ubuntu-24.04` label), image `ubuntu24-20261129.29.1`, Linux x86_64, kernel `7.0.0-1018-aws`; job `verify (ubuntu-24.04)` id `155578626676` | Btrfs loop image `/dev/loop2` mounted at `/home/runner/work/_temp/solo-r03-50423296616-1-btrfs` with content root `.../content` (`SOLO_TEST_SOURCE_FS_ROOT`; fixture log `supported_fstype: fstype=btrfs block=4096`); tmpfs at `/home/runner/work/_temp/solo-r03-50423296616-1-tmpfs` (`SOLO_TEST_UNSUPPORTED_FS_ROOT`; `unsupported_fstype: fstype=tmpfs block=4096`) |
| H-W | GitHub-hosted `windows-2025` runner `GitHub Actions 1000007532` (`windows-2025` label), image `win25-vs2026-20261213.340.1`, Microsoft Windows [Version 10.0.26100.34034], x86_64; job `verify (windows-2025)` id `155578627021` | NTFS (`volume_fs=NTFS` in every Windows evidence line, read by `fsutil fsinfo volumeinfo` on the runner temp volume); runner workspace `D:\a\provelopment-foundation-solo\provelopment-foundation-solo` |

- Revision for every row: candidate `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (base `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`), run `50423296616` (`workflow_dispatch`, head verified).
- Command for every row: workflow step **Test (workspace, all targets, locked)** — `cargo test --workspace --all-targets --locked --no-fail-fast` — step conclusion **success (exit 0)** on both hosts. The new target `crates/solo-adapters/tests/m1_09_native_host_matrix.rs` ran 8 tests on Linux and 9 tests on Windows, all passed, 0 failed, 0 ignored.
- Evidence reference for every row: `.docs/reports/S13/ex-m1-09/evidence/gh-run-50423296616.log` (raw job logs) and its extract `evidence/m1-09-evidence-lines.txt`; job/step identities in `evidence/jobs-50423296616.json`; command transcript in `evidence/commands-transcript.txt`.

### NF-01 to NF-14 evidence matrix (one record per row per required host)

| Row | Host | FS | Test identity (`crates/solo-adapters/tests/m1_09_native_host_matrix.rs::`) | Observed outcome (verbatim evidence line tokens) | Class |
|---|---|---|---|---|---|
| NF-01 | H-L | Btrfs | `m1_09_nf01_verified_reload_returns_stored_bytes_digest_inventory_and_visibility` | `reload=verified visibility=public inventory_sha256=3baad34762d9819ad47f600668a803af9ecc14119519e5eafc8f23ccbeced1f2 mechanism=linux-openat2-beneath-otmpfile-excl-ficlone-immutable-clone` | NATIVE-PASS |
| NF-01 | H-W | NTFS | `m1_09_nf01_verified_reload_returns_stored_bytes_digest_inventory_and_visibility` | `reload=verified visibility=public inventory_sha256=3baad34762d9819ad47f600668a803af9ecc14119519e5eafc8f23ccbeced1f2 mechanism=windows-ntcreatefile-obj-dont-reparse-file-id-info` | NATIVE-PASS |
| NF-02 | H-L | Btrfs | `m1_09_nf02_reload_refusal_on_a_mismatched_store` | `mismatched_identity=corrupt-record tampered_inventory=corrupt-record tampered_bytes=corrupt-record restored=verified` — typed refusals `CorruptRecord` `expected-inventory-digest`, `CorruptRecord` `expected-identity`, corrupt page digest; no serving authority minted; restored store verified as control | NATIVE-REFUSAL |
| NF-02 | H-W | NTFS | `m1_09_nf02_reload_refusal_on_a_mismatched_store` | same tokens and typed refusals; restored control verified | NATIVE-REFUSAL |
| NF-03 | H-L | Btrfs | `m1_09_nf03_store_root_precondition_refusal` | `occupied=foreign-record untrusted=parent-untrusted absent=io-refused` — `ForeignRecord root-exists` (nothing written); `Io parent-untrusted` for a 0o777 parent; `Io` for an absent parent | NATIVE-REFUSAL |
| NF-03 | H-W | NTFS | `m1_09_nf03_store_root_precondition_refusal` | `occupied=foreign-record untrusted=parent-untrusted absent=io-refused` — untrusted parent via `icacls /grant *S-1-1-0:(W)`; nothing written in any refused case | NATIVE-REFUSAL |
| NF-04 | H-L | Btrfs | `m1_09_nf04_linux_no_follow_confinement` | `leaf_link=SOURCE_UNSAFE_PATH middle_link=SOURCE_UNSAFE_PATH root_link=SOURCE_UNSAFE_PATH type_mismatch_leaf=SOURCE_UNSAFE_PATH type_mismatch_dir=SOURCE_UNSAFE_PATH absent=SOURCE_NONE_EFFECTIVE` | NATIVE-REFUSAL |
| NF-05 | H-L | procfs (`/proc` adopted root) | `m1_09_nf05_linux_proc_descendant_confinement` | `root=/proc adopted=true descendant=SOURCE_NONE_EFFECTIVE asset=refused:ASSET_SOURCE_MISSING mounts_beneath_proc=2 mounts=/proc/sys/fs/binfmt_misc,/proc/sys/fs/binfmt_misc` — recorded as found; no body returned, no cross-mount refusal reached (see note) | GAP |
| NF-06 | H-L | Btrfs | `m1_09_nf06_linux_duplicate_name_refusal` | `fstype=Some("btrfs") control=chosen second_name=SOURCE_COLLISION class=two-name-object` — single-name control read; hard link → `IdentityCollision` `SOURCE_COLLISION` | NATIVE-REFUSAL |
| NF-07 | H-L | Btrfs | `m1_09_nf07_linux_reflink_immutable_instant` | `fstype=btrfs mechanism=linux-openat2-beneath-otmpfile-excl-ficlone-immutable-clone first=snapshot second=fresh named_entries=1 leaked_fds=0` — in-place rewrite after the first read; second read fresh bytes; no named destination; no leaked descriptor; fixture filesystem asserted `btrfs` | NATIVE-PASS |
| NF-08 | H-L | tmpfs | `m1_09_nf08_linux_reflink_refusal_without_reflink` | `fstype=tmpfs refusal=SOURCE_UNSUPPORTED mechanism=linux-openat2-beneath-otmpfile-excl-ficlone-immutable-clone` — typed `Unsupported`, never a silent copy; fixture filesystem asserted `tmpfs` | NATIVE-REFUSAL |
| NF-09 | H-W | NTFS | `m1_09_nf09_windows_reparse_point_refusal` | `junction=SOURCE_UNSAFE_PATH symlink=SOURCE_UNSAFE_PATH real_dir=adopted` — directory junction and directory symbolic link refused as roots; the real directory at another path adopted and read | NATIVE-REFUSAL |
| NF-10 | H-W | NTFS | `m1_09_nf10_windows_handle_type_refusal_and_accepted_directory_handle` | `file_handle=SOURCE_UNSAFE_PATH directory_handle=accepted identity_equal=true reparse_handle=SOURCE_UNSAFE_PATH` — transferred regular-file handle refused; transferred directory handle accepted (identity equal to bootstrap) and reads; junction handle refused | NATIVE-PASS |
| NF-11 | H-W | NTFS | `m1_09_nf11_windows_sharing_mode_behaviour` | `preexisting_writer=SOURCE_OBSERVATION_IO_ERROR writer_denied=true delete_denied=true after_release=ok` — pre-existing write handle → typed `OtherIo` refusal; reader's read/share-read handle denies a competing writer and a delete; both succeed after release | NATIVE-PASS |
| NF-12 | H-W | NTFS | `m1_09_nf12_windows_staging_confinement` | `junction_component=SOURCE_UNSAFE_PATH symlink_root=SOURCE_UNSAFE_PATH host_denied=SOURCE_OBSERVATION_PERMISSION_DENIED staged=false` — redirect proved before refusal; ACL-denied staging disposition refuses before any plaintext; no staging-owned entry in the retained root | NATIVE-PASS |
| NF-13 | H-W | NTFS | `m1_09_nf13_windows_retained_root_removed_negative_case` | `removed_root=refused code=SOURCE_UNSAFE_PATH replacement_entries=0` — removed retained root cannot receive a staged byte; replacement directory at the same name holds no entry | NATIVE-REFUSAL |
| NF-14 | H-W | NTFS | `m1_09_nf14_windows_reflink_clone_non_claim` | `class=NOT-CLAIMED mechanism=windows-ntcreatefile-obj-dont-reparse-file-id-info immutable_instant=NF-11-read-handle-sharing` | NOT-CLAIMED |

Host-inapplicable (AC2): on the Windows host the Group B tests (NF-04 to NF-08) are not compiled (`#[cfg(target_os = "linux")]`) and did not run; on the Linux host the Group C and D tests (NF-09 to NF-14) are not compiled (`#[cfg(windows)]`) and did not run. They are recorded as skipped-as-host-inapplicable and are never counted as a pass for the counterpart host.

Row notes:

- **NF-02 / NF-03** are asserted as typed refusals only; neither is recorded as a successful adoption, reload or read (AC3). The NF-02 control shows the restored store still verifies, so the refusals are caused by the mismatches.
- **NF-05 (GAP, observed as found).** `/proc` was adopted as the root (`adopted=true`). The public locator namespaces are the only descendant paths this seam exposes: `pages/…` (candidate read) and `assets/…` (Entity asset read). Both were probed: `pages/probe.en-001.json` → `SOURCE_NONE_EFFECTIVE` (the kernel answered ENOENT on the same mount; a typed absence, no body); `assets/m109/probe.png` → `ASSET_SOURCE_MISSING`. The runner's kernel mount table showed two entries beneath `/proc` (`/proc/sys/fs/binfmt_misc` twice, the systemd binfmt_misc mount), neither nameable through `pages/…` or `assets/…`, so the probe resolution never crosses a mount boundary and the row's claimed cross-mount refusal was not observed through the public seam. Per the assignment and REV note N2 the outcome is recorded as found and as a GAP: no claim is made; the row routes to EP/MCA for a separately reviewed bounded verification-infrastructure order if the claim is still required. (The baseline unit test exercises the same kernel rule from `/` with descendant `proc`; that is a different configuration and is not substituted for the row.)
- **NF-07 (observation limit).** The clone handle is internal to the native read. Through the public seam the observable sequence is: first read returns the source bytes on Btrfs; an in-place rewrite of the source does not change the bytes already returned; a second read returns the fresh rewritten bytes (re-snapshot); no named directory entry is created; no descriptor is left open; the mechanism is the `otmpfile` + `ficlone` path; and the NF-08 tmpfs refusal (`SOURCE_UNSUPPORTED`) proves the clone is mandatory rather than a silent copy.
- **NF-13** is bounded negative evidence that feeds M1-04 and does not discharge it.

### Standard gates at the candidate revision (run `50423296616`, both hosts)

- **Format check** — `cargo fmt --all -- --check`: success on both hosts.
- **Strict lint** — `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: success on both hosts.
- **Workspace tests** — `cargo test --workspace --all-targets --locked --no-fail-fast`: `ubuntu-24.04` 53 targets, 979 passed, 0 failed, 0 ignored; `windows-2025` 53 targets, 981 passed, 0 failed, 0 ignored.
- **Component security gate** — pinned `cargo-deny 0.20.2` with `deny.toml` (advisories, bans, licenses, sources): `security_gate=pass` on both hosts, RustSec database commit `5d94d31d658764648610f41b095c1408ac29fa34` (fetched 2026-12-19T01:10:07Z Linux, 01:10:18Z Windows); Ubuntu-only advisory negative probe refused `RUSTSEC-2026-0009` (exit 1) as designed.
- **Workspace package-set gate** — `metadata=ok workspace_members=4` on both hosts.
- **Architecture checker on the real checkout** — `architecture=legal packages=4 targets=54 files=113 edges=222` on both hosts; **architecture refusal self-test** — `self-check=passed cases=29` on both hosts.
- **Test-failure tripwire** — the normal run passes; the `SOLO_CI_INJECT_TEST_FAILURE=1` injected run is refused as designed, both hosts.
- **Release build** — `cargo build --workspace --release --locked`: success on both hosts; **release CLI smoke**: success on both hosts; **two clean release builds compared byte-for-byte** (Ubuntu-only): success.
- **avif-reference-oracle** — job `155578628697` skipped by its push-only condition; not required by this order.
- **Advisory queries** — none were part of this order (no OSV or other advisory query was run; no raw/applicable count to report).
- **Per-host step outcomes (AC8)** — `ubuntu-24.04`: 73 steps, 44 succeeded, 29 skipped as host-inapplicable, 0 failed; `windows-2025`: 73 steps, 41 succeeded, 32 skipped as host-inapplicable, 0 failed. The skipped steps are the counterpart host's identity, lint, security gate, package gate and host-specific media/architecture/tripwire/release steps, plus the Ubuntu-only advisory probe, R03 fixture setup/cleanup, forbidden-import probe and reproducibility comparison. Full step lists are in `evidence/jobs-50423296616.json`.

### Acceptance criteria

| Criterion | Result | Evidence |
|---|---|---|
| AC1 completed NF-01 to NF-14 matrix with per-row identity, filesystem, revision, test, command, exit code, outcome, class and pinned evidence | Met (NF-05 is an explicit GAP with its reason) | Matrix above; `evidence/m1-09-evidence-lines.txt`; `evidence/gh-run-50423296616.log` |
| AC2 native Linux and Windows evidence; no WSL/shared/virtual mount or skip used; skips recorded | Met | Both hosts are GitHub-hosted `ubuntu-24.04` (Btrfs/tmpfs fixture mounts under `/home/runner/work/_temp`) and `windows-2025` (NTFS); counterpart-host skips listed; no WSL, 9p, virtiofs, overlay or network share used |
| AC3 refusals typed and never counted as success | Met | NF-02, NF-03, NF-04, NF-06, NF-08, NF-09, NF-13 are distinct refusal records; NF-01, NF-10, NF-11, NF-12 are distinct positive records |
| AC4 NF-07 only on a reflink FS and NF-08 only without reflink; no Windows reflink claim; NF-14 NOT-CLAIMED | Met | `fstype=btrfs` / `fstype=tmpfs` in the evidence lines and fixture log; NF-14 `class=NOT-CLAIMED` with NF-11 evidence |
| AC5 new, uniquely named test file only; existing harness, production source and crate roots unmodified; candidate from base; standard gates pass | Met | Branch diff: `A crates/solo-adapters/tests/m1_09_native_host_matrix.rs` only; gates green on both hosts in run `50423296616` |
| AC6 raw logs and verbatim transcripts durable and pinned | Met | `evidence/gh-run-50423296616.log`, `evidence/m1-09-evidence-lines.txt`, `evidence/jobs-50423296616.json`, `evidence/commands-transcript.txt`, pinned by this publication's Git object |
| AC7 evidence bound to exact revision and per-command OS/filesystem/toolchain/exit code; re-run after change | Met | All runs at exact head SHAs; final evidence at `cbfc2ffe…`; every evidence line carries host, kernel/build and filesystem; workflow records toolchain 1.99.1; commands and exit codes in the transcript and log |
| AC8 per-host step outcomes and honest unavailable-host reporting | Met | Step outcome counts above and in `jobs-50423296616.json`; local host linker limitation stated in this report |
| AC9 report at the slot published by local Git fast-forward, candidate branch published, remote readback verified | Met | Published together on `seaop/communication`; candidate ref at `cbfc2ffe…`; readback reported in the Owner return |

## Deviations, blockers and not-run checks

- **Local host linker limitation (no blocker).** This host has no MSVC `link.exe` or Windows SDK; local `cargo test --no-run` failed with exit 101 (`linker 'link.exe' not found`). Local gate execution was therefore **not run** here; the authorised free-CI `verify` route (assignment "Acceptable routes") supplied both native hosts, every gate and every NF row. Nothing was weakened or waived, and nothing was assigned to the Owner.
- **Iterative candidate corrections.** Six candidate commits were needed; runs `50418269730` (unused test imports, clippy), `50418716492` (NF-05 asset extension; NF-12 post-condition listing after ACL deny), `50420973969` (architecture checker refuses `macro_rules!`) failed and were superseded; run `50419638568` succeeded but had no evidence lines in the log (passing-test `println!` is captured) and run `50421650817` succeeded before the per-row filesystem fact was added. All superseded runs remain in GitHub Actions history as real results; only run `50423296616` at `cbfc2ffe…` is the evidence run, and evidence was re-bound to each changed candidate revision (AC7).
- **NF-05 is a GAP.** As recorded above and per REV note N2, the row's claimed cross-mount refusal is not observable through the public seam with `/proc` adopted as root; the recorded observation is a typed absence (`SOURCE_NONE_EFFECTIVE`) and `ASSET_SOURCE_MISSING`. No claim is made. Route: EP/MCA bounded verification-infrastructure order if the claim is still required.
- **Model route.** The named Ollama Cloud route was not claimed; no catalogue check, credit or provider change is claimed (G09).
- **Not run:** local cargo gates (no linker); no advisory query (none was part of this order); the `avif-reference-oracle` job was skipped by its push-only condition (not required).
- **Observed / supplied / pending.** Observed: all commands, CI runs, logs, evidence lines, gate lines and readbacks recorded here. Supplied, not re-adjudicated: the pinned assignment r5, handoff, plans, REV readiness decision and baseline tree/workflow definition. Pending: none. Blockers: none.
- **No production, dependency, pin, workflow, deployment or release change.** No integration; target-ref policy unchanged: no integration without separate authorisation.

## Workspace, documentation parity and hygiene

- Workspace: Owner-authorised isolated workspace alias `solo-ex-m1-09` (fresh clone of the repository, outside the permanent checkout; the private root is not committed). The permanent checkout was not opened, modified, restored or committed.
- Candidate tree vs communication materialisation: the candidate branch `solo-wo-m1-09-r01` is the baseline plus one new test file; the report, evidence, state and handoff were added on a separate switch to `seaop/communication` at `04285387…` and pushed fast-forward; the two trees were never mixed.
- **Scratch (G05).** All local scratch lived under `<workspace>/.temp/m1-09-run` (TEMP/TMP/TMPDIR redirected there for cargo/rustfmt/rustc and later tool invocations): run logs `run-50418716492.log`, `run-50419638568.log`, `run-50420973969.log`, `run-50421650817.log`, `run-50423296616.log`, `jobs-50421650817.json`, `jobs-50423296616.json`, `parse-check.rmeta` and a tooling sentinel directory (about 6.7 MB before cleanup). Durable evidence was promoted to the report slot (`evidence/`); the scratch directory was removed at exit with zero residue. The partial `<workspace>/target` build cache from the failed local link attempt (128 files, about 11.9 MB, regenerable) was removed at exit.
- **System temp.** The initial clone and read-only ref inspection ran before the TEMP redirect; no run-owned files were left in the system temp directory (recent entries there were unrelated application logs and ambiguous GUID `.tmp` files owned by other processes, left untouched).
- **Documentation parity.** Local and remote `.docs` file-set parity after the push is verified after publication and reported in the Owner return.

## Remaining work and next handoff

- **Submission → independent REV outcome review** under a separately issued review assignment (`.docs/handoffs/HO-M1-09-REV.md` carries the Owner copy-paste dispatch; the assignment itself is issued by EP). The reviewer should check the candidate diff (`A crates/solo-adapters/tests/m1_09_native_host_matrix.rs` only), run `50423296616` at `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (both host jobs), the NF matrix and classes, and the NF-05 GAP disposition.
- **GAP routing:** NF-05 is routed to EP/MCA for a separately reviewed bounded verification-infrastructure order if the claim is still required. No evidence is waived.
- **Not changed:** F1 to F6 live obligations; D-PIN-01 (S50) and its review; M1-08 (unauthorised r3 draft, next serial order); the permanent-checkout condition; any product, dependency, pin or workflow state.
- **Records for later retirement (G11):** this report, the evidence files, the S13 record (record_revision 4), the M1-09-EX assignment r5 and the HO-M1-09-EX handoff are consumed only when the M1-09 order is independently closed; until then they stay reachable at their exact SHA and paths.
- **Publication:** the report, evidence, state and handoff were published together to `seaop/communication` by local Git fast-forward from this run; the resulting publication SHA and remote readback are reported in the Owner return (this report cannot attest its own publication SHA).
