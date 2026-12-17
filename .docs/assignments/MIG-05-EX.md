# Assignment MIG-05-EX r1 — bounded non-rewriting integration of the accepted candidate onto `main` (DRAFT; not dispatched)

- Role EX (bounded order, reviewed by REV); S04; **DRAFT, not dispatched**: prepared by MIG-05-EP r1 for later dispatch. Dispatch requires REV acceptance of the MIG-05 plan (MIG-05-REV), the REV outcome review of MIG-04A (S06) accepted, the Owner records OD-1 (isolated workspace), and the MCA or Owner dispatches with the exact communication tip and the verified SHAs. No action may be taken on this draft before that dispatch.
- Authority granted by a dispatch: local Git only, in the Owner-approved isolated checkout; documentation publication to `seaop/communication` by local Git with an expected-tip check. **Not authorised**: tool installation, IDE or persistent configuration change, external target allocation, dependency or source edit, workflow edit, pull request, workflow dispatch or trigger, force-push, reset, rebase, history rewrite, deployment or release. The persistent Owner `00.foundation-solo` checkout on `seaop/communication` is the SEAOP working view and is not the technical workspace for this order.
- Model: Ollama Cloud `deepseek-v4.1-flash:1214-cloud`; single first pass; verify actual account and tool support and record the actual model; no silent fallback; no paid processing.
- Pinned inputs: `main` `84b346aef8647a5c295834d36087c552bf49b36e`; accepted candidate `70624006f402aaab38773d6bfad72769fb3575bd` on `solo-wo-118-avif-v4-r01`; accepted R119 `f936b1adbe62bb5fb223c43418327857b56cf73a`; merge base `d7319fdfc3c63a58bbf5a0884f188700c2684afe`; [MIG-05-EP report](../reports/MIG-05-ep.md) (endpoint reconciliation and dispositions); [plan](../plan.md); [MIG-04-REV decision](../reports/MIG-04-rev.md) (D1 to D5).

## Phase A — build the isolated integration ref (the work of this order)

- AC1 workspace and identity: use only the Owner-approved isolated checkout named in the dispatch; verify the repository root, the origin URL and that the persistent `seaop/communication` checkout is untouched; no worktree; preserve any unrelated work.
- AC2 fetch and verify: fetch `main`, `solo-wo-118-avif-v4-r01` and R119 explicitly; confirm `84b346a`, `7062400`, `f936b1a`; stop and report if any differs, because the expected tree is then invalid.
- AC3 integrate without rewriting: create `mig-05/integration-r1` from `84b346a`; `git merge --no-ff --no-commit 7062400`; the merge must report exactly seven conflicted paths — six add/add under `.documents/` and one content conflict on `.github/workflows/rust-verify.yml`; any other conflict is a stop condition; resolve the six `.documents` paths to the `main` version and the workflow to the candidate version; stage explicitly; commit X recording both parents.
- AC4 verify the result (Git only; no build, cargo, AVIF or test run is required — hosted CI is the verification path):
  - the commit tree equals `aea45ee1003c9bed4de3fe7038682211e44f1bb3`; a mismatch stops the order (report the evidence; do not adjust silently);
  - `84b346a`, `7062400` and `f936b1a` are ancestors of X;
  - the diff from `84b346a` to X lists exactly the 275 endpoint paths with the recorded statuses (239 added, 36 modified) and the diff from `7062400` to X lists exactly the six `.documents` paths;
  - the workflow blob at X is the candidate `8933fb2f1e0363962b62d49339e501428059439a`, `Cargo.lock` is `77f2164531b3234d73ea5f7759e8600a60f66068`, `deny.toml` is `30aec7084dc6c9dcd7e7468fef14bb388993caba`, and the six `.documents` blobs equal `main`'s;
  - `.docs/` and `.seaop/` are absent from X.
- AC5 publish the ref: push `HEAD:refs/heads/mig-05/integration-r1` (new branch, no force); read back the remote ref and the commit tree; publish the report, S04 state and REV handoff documentation-only to `seaop/communication` with an expected-tip check and no force; verify remote availability.
- AC6 stop: no pull request, no workflow dispatch, no trigger, no promotion, no change to `main`. The Owner (or an explicit delegate) performs the pre-promotion trigger (OD-2).
- The report must state: X, its tree, both parents, the conflict list and resolutions, the ancestry and diff checks, the ref readback, the exact command output for the tree SHA, and any deviation.

## Phase B — promotion (separate recorded authority; not part of this order)

- Preconditions, all recorded: the Owner-triggered pre-promotion `rust-verify` run at X (`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`) succeeded on attempt 1 with no suppression; REV has recorded verification of that evidence at commit X and tree `aea45ee1...` with no material difference under the MIG-04-REV re-review rule and no N102 failure; the Owner records promotion authority (OD-3); `main` is still `84b346a` and the candidate is still `7062400`.
- Action: in the isolated checkout, push X to `refs/heads/main` as a fast-forward with an expected-tip check and no force; read back `refs/heads/main`; record the resulting push run and the next scheduled run. If `main` moved, stop: the tree must be retested.
- Post-promotion: report the push-run outcome and the next scheduled-run outcome; any failure, or any N102 failure, stops and routes a bounded investigation (no rerun-to-green). No security closure until both runs are green.
- Rollback (only under recorded authority): before promotion none is needed (`main` untouched); after promotion, a non-destructive revert on `main` only, keeping `main` `84b346a`, `7062400`, `f936b1a` and the integration ref reachable; no history rewrite.

## Verification / environment / evidence
- All checks are Git-only. Local build, link, test, AVIF and cargo-deny are unavailable on this host (S06 submission: no Windows MSVC linker or SDK, no Btrfs or reflink, no AVIF tools, no cargo-deny) and are not required: free hosted CI under G08 supplies the technical verification. Hygiene: per-run scratch inside the authorised `.temp/`, no persistent setting, no new authentication flow, run-owned tool logs removed and reported; the 32 local branches including local-only `solo-wo-*` refs are preserved and not claimed as remotely backed up.
- Required output paths: `.docs/reports/MIG-05-EX.md`; updated `.docs/state/streams/S04.yaml`; next handoff to REV for the pre-promotion evidence review. Route: blocker to MCA/Owner.
