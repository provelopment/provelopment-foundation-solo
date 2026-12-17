# EX report — MIG-05-EX r1 / S04 (Phase A integration)

- Actual provider/model/tag / phase / draft reference / escalation reason / actual usage (if available): dispatched route Ollama Cloud `deepseek-v4.1-flash:1214-cloud`; single first pass in a fresh session; no draft, no escalation, no premium challenge. Actual runtime: a Cline agent on Windows (Microsoft Windows NT 10.0.26300.0) using its non-interactive `pwsh` shell and local Git only inside the Owner project; the serving provider, exact tag and usage are not observable from inside the session (U6 stands). No inference or qualification is claimed.
- Outcome / decision / state: **Phase A COMPLETE — submitted for independent pre-promotion evidence review.** The authorised non-rewriting integration is built and published: integration commit X `f8000e0364f0cf62c18e81a8a32c2c3b9b978714`, tree `aea45ee1003c9bed4de3fe7038682211e44f1bb3`, parents `84b346aef8647a5c295834d36087c552bf49b36e` (main) and `70624006f402aaab38773d6bfad72769fb3575bd` (accepted candidate); remote ref `refs/heads/mig-05/integration-r1` read back at X with the same tree. S04 is `submitted-for-review` (record revision 6). No pull request, workflow dispatch, trigger, promotion or change to `main` was made (`main` remains `84b346aef8647a5c295834d36087c552bf49b36e`).
- Repository / relevant base, candidate, target or integrated SHA: `provelopment/provelopment-foundation-solo` (public, no deployment); communication `seaop/communication` pinned dispatch tip `8962a1dfcd4c14a3b127c42158b2538ac0911f38` (this publication follows it); `main` `84b346aef8647a5c295834d36087c552bf49b36e`; accepted candidate `70624006f402aaab38773d6bfad72769fb3575bd` on `solo-wo-118-avif-v4-r01`; accepted R119 `f936b1adbe62bb5fb223c43418327857b56cf73a`; merge base `d7319fdfc3c63a58bbf5a0884f188700c2684afe`; integrated commit X `f8000e0364f0cf62c18e81a8a32c2c3b9b978714`; integrated tree `aea45ee1003c9bed4de3fe7038682211e44f1bb3`.
- Work performed / actual scope: local Git only. Validated the Owner project root/origin/clean branch and `.temp/` containment, fast-forwarded the outer `seaop/communication` checkout to the pinned tip without switching branch, cloned the technical repository into `.temp/mig-05-integration`, verified the pinned inputs, created `mig-05/integration-r1` from `84b346a`, merged `7062400` with `--no-ff --no-commit`, resolved the seven expected conflicts, committed X, ran the Git-only AC4 checks, pushed the integration ref and read it back, then published this report, the S04 state and the REV handoff documentation-only to `seaop/communication`. No build, cargo, AVIF, test, cargo-deny or WSL run; no dependency, source or workflow edit; no PR, trigger, promotion or release.

## AC1 — workspace and identity

- Outer root `C:\Users\Sean\Documents\Provelopment\00.foundation-solo` (exact private root in Owner return; redacted here); origin `https://github.com/provelopment/provelopment-foundation-solo.git`; branch `seaop/communication`; clean at entry (`git status --porcelain` empty) at `1e0a18b`; `.temp` ignored by outer Git (`.gitignore:20:.temp/`).
- Containment: the project root and `.temp` are real directories (`Attributes=Directory`, no `LinkType`/`Target`), no reparse, junction or symlink; destination `.temp/mig-05-integration` absent before cloning; `target/` absent; no unrelated work.
- Outer fast-forward to pinned dispatch tip (no branch switch): `git merge --ff-only 8962a1dfcd4c14a3b127c42158b2538ac0911f38` → `Updating 1e0a18b..8962a1d Fast-forward`, 12 files changed; HEAD `8962a1dfcd4c14a3b127c42158b2538ac0911f38`, branch `seaop/communication`, clean.
- Clone: `git clone https://github.com/provelopment/provelopment-foundation-solo.git .temp/mig-05-integration` (exit 0). Inner identity: `git rev-parse --show-toplevel` = the `.temp/mig-05-integration` directory inside the Owner project; origin fetch/push = the approved remote; checked out `main` clean at `84b346aef8647a5c295834d36087c552bf49b36e`. No worktree, no external directory; the nested clone is not staged in outer Git (`.temp/` ignored; 0 untracked).

## AC2 — fetch and verify

- Inner clone: `git fetch origin main solo-wo-118-avif-v4-r01` (exit 0). `origin/main` = `84b346aef8647a5c295834d36087c552bf49b36e`; `origin/solo-wo-118-avif-v4-r01` = `70624006f402aaab38773d6bfad72769fb3575bd`.
- `git cat-file -t` confirms `84b346a`, `7062400` and `f936b1a` are commits. `git merge-base 84b346a 7062400` = `d7319fdfc3c63a58bbf5a0884f188700c2684afe` (matches the pinned merge base). `git merge-base --is-ancestor f936b1a 7062400` exit 0 — R119 reachable by ancestry, no separate R119 ref required.
- Remote `refs/heads/mig-05/integration-r1` absent before any write (`git ls-remote origin refs/heads/mig-05/integration-r1` returned nothing).

## AC3 — integrate without rewriting

- `git switch -c mig-05/integration-r1 84b346aef8647a5c295834d36087c552bf49b36e` (exit 0).
- `git merge --no-ff --no-commit 70624006f402aaab38773d6bfad72769fb3575bd` (exit 1 as expected; automatic merge stopped for conflicts). Exactly seven conflicted paths, no others:
  - `AA .documents/architecture.md` (add/add)
  - `AA .documents/execution-report.md` (add/add)
  - `AA .documents/mca-sop.md` (add/add)
  - `AA .documents/plan/delivery-plan.md` (add/add)
  - `AA .documents/plan/history/accepted.md` (add/add)
  - `AA .documents/plan/wip-plan.md` (add/add)
  - `UU .github/workflows/rust-verify.yml` (content)
- Resolutions per plan: six `.documents` paths to the `main` version (`git checkout 84b346a -- <six paths>`, exit 0); workflow to the candidate version (`git checkout 7062400 -- .github/workflows/rust-verify.yml`, exit 0); staged explicitly with `git add -- <seven paths>` (exit 0). No other path adjusted.
- Pre-commit: `git diff --name-only --diff-filter=U` empty; `git write-tree` = `aea45ee1003c9bed4de3fe7038682211e44f1bb3`; staged diff vs `84b346a`: 269 paths — 239 added, 30 modified, 0 deleted.
- Commit X: `git commit` (merge commit, exit 0) → X `f8000e0364f0cf62c18e81a8a32c2c3b9b978714`; commit message records both parents and the seven-path reconciliation.

## AC4 — verification (Git only)

- `git rev-parse HEAD` → `f8000e0364f0cf62c18e81a8a32c2c3b9b978714`.
- `git rev-parse 'HEAD^{tree}'` → `aea45ee1003c9bed4de3fe7038682211e44f1bb3` — equals the expected tree.
- `git rev-list --parents -n 1 HEAD` → `f8000e0364f0cf62c18e81a8a32c2c3b9b978714 84b346aef8647a5c295834d36087c552bf49b36e 70624006f402aaab38773d6bfad72769fb3575bd`.
- Ancestry (`git merge-base --is-ancestor <sha> HEAD`): `84b346a` exit 0; `7062400` exit 0; `f936b1a` exit 0.
- `git diff --name-status 84b346a X`: 269 paths — 239 `A`, 30 `M`. Endpoint comparison `git diff --name-status 7062400 84b346a`: 275 paths. `git diff --name-status 7062400 X`: exactly six `M` paths — the six `.documents` records above (six of the 275 endpoint differences retain `main`'s blobs).
- Blobs at X: `.github/workflows/rust-verify.yml` `8933fb2f1e0363962b62d49339e501428059439a` (the candidate's); `Cargo.lock` `77f2164531b3234d73ea5f7759e8600a60f66068`; `deny.toml` `30aec7084dc6c9dcd7e7468fef14bb388993caba`. Six `.documents` blobs equal `main`'s: `architecture.md` `25b7ad42d24244dad4c2b614b37845b211a71dad`, `execution-report.md` `c0833deea1098f0decbe363552985e76ea7aa813`, `mca-sop.md` `ddd3b95214c85b8f140fc7dd7bfe0d46a1510a8d`, `plan/delivery-plan.md` `165103de792517eedb3c1a85d5115dbc77d88c32`, `plan/history/accepted.md` `03e0cd43391958be96ef316f32e800a25a0afecd`, `plan/wip-plan.md` `0fb32b5135815f1429ea63af6d8c39268214a239`.
- `git ls-tree -r --name-only X`: 352 leaves; 0 paths under `.docs/` or `.seaop/`.
- Not run by design (assignment): build, link, cargo, cargo-deny, AVIF oracle, tests — free hosted CI is the verification path. No check weakened or skipped silently.

## AC5 — publication and readback

- Push: `git push origin HEAD:refs/heads/mig-05/integration-r1` → `* [new branch] HEAD -> mig-05/integration-r1` (exit 0, no force; the server's pull-request suggestion link was not used).
- Readback: `git ls-remote origin refs/heads/mig-05/integration-r1` → `f8000e0364f0cf62c18e81a8a32c2c3b9b978714 refs/heads/mig-05/integration-r1`; `git fetch origin mig-05/integration-r1` then `git rev-parse FETCH_HEAD` = `f8000e0364f0cf62c18e81a8a32c2c3b9b978714`, `git rev-parse 'FETCH_HEAD^{tree}'` = `aea45ee1003c9bed4de3fe7038682211e44f1bb3`, `git rev-list --parents -n 1 FETCH_HEAD` = `f8000e0... 84b346a... 7062400...` (both parents).
- `git ls-remote origin refs/heads/main` → `84b346aef8647a5c295834d36087c552bf49b36e` (unchanged).
- Documentation: this report, the updated S04 state and the REV handoff are committed and pushed documentation-only to `seaop/communication` by local Git from the outer checkout with an expected-tip check (`refs/heads/seaop/communication` `8962a1dfcd4c14a3b127c42158b2538ac0911f38` before the commit) and no force; the remote readback is recorded in the Owner return.

## AC6 — stop conditions honoured

- No pull request opened; no workflow dispatch, trigger, promotion or release; `main` unchanged. The Owner (or an explicit delegate under OD-2) performs the pre-promotion `workflow_dispatch` on exact ref `mig-05/integration-r1`, verifying the run's `head_sha` equals X `f8000e0364f0cf62c18e81a8a32c2c3b9b978714` before relying on it. Under C1 the oracle job is skipped by its accepted condition at X; both `verify` jobs must succeed on attempt 1 with no suppression.

## Workspaces, scratch and hygiene

- Entry: outer checkout clean at `1e0a18b`; `.temp` present and empty (0 items); `target/` absent; no active writers; platform Windows NT 10.0.26300.0.
- Run scratch: `$env:TEMP/$env:TMP/$env:TMPDIR` redirected process-scoped to `.temp/mig-05-ex-run/tmp` for each command; removed at exit. `.temp` at exit contains only the authorised integration clone `.temp/mig-05-integration` (404 files, 43,547,228 logical bytes; retained until migration completion per C3/OD-1, deleted only under the Owner's later cleanup authority) — no other run residue.
- System temp: the hosting tool created one command log `C:\Users\Sean\AppData\Local\Temp\cline\proceed-while-running-1797490854661-klbr3hu.log` (0 bytes) when a long command was auto-backgrounded; identified, removed and verified absent; recorded as the acknowledged G05 tool exception; no deliberate outside-project write.
- Outer checkout at exit: `seaop/communication` at the publication commit, clean; the nested clone ignored and unstaged; `target/` absent.

## Deviations / failed or not-run checks

- Two of my own Git-quoting slips in the inner shell (an unquoted `HEAD^{tree}` in PowerShell and a compound command producing empty output) were corrected and re-run; both were read-only and changed no repository state. No blocker and no material deviation from the assignment.

## Next assignment / handoff / authority

- [HO-MIG-05-REV](../handoffs/HO-MIG-05-REV.md): Owner triggers `rust-verify` (`workflow_dispatch`) on `mig-05/integration-r1` at exact X `f8000e0364f0cf62c18e81a8a32c2c3b9b978714` (OD-2); REV then performs the focused pre-promotion evidence review at X / tree `aea45ee1003c9bed4de3fe7038682211e44f1bb3` and records the outcome; Owner then records OD-3 promotion authority for the separately authorised Phase B. No promotion, trigger, PR or release authority follows from this report.