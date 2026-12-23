# Assignment N102-RESOLUTION-01-INT-EX r1 — BOUNDED INTEGRATION of the independently accepted N102 corrective candidate (S51)

- **Role / class / milestone / stream:** EX / **bounded integration only** — no implementation, no rework, no re-verification of the candidate's correctness (that is already independently accepted), no self-acceptance / N102 contained-defect resolution / **S51** / integration attempt **1**.
- **Authority decision / status:** issued by EP under the binding Owner directive of 23 December 2026 (`.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` r1, items 6, 7 and 10), execution plan **r39 §4.28.2** and **§4.27.3** (the resolution, integration and progression route), and the independent outcome review **ACCEPT** at `seaop/communication@d6c5a9cf05e1449b311297292583c0669f3d4e90` (`.docs/reports/S51/rev-n102-resolution-01-review/execution-report.md`, review attempt 1). Status: **AUTHORISED — EXECUTABLE.** This instrument confers **no** authority to change the candidate, to accept, resolve, close, release or deploy, and **no** authority to advance `main`.
- **Required model capability / provider + tag / cloud authority / phase:** EX capability on the authorised permanent local project root, with Git ref operations and free public GitHub-hosted CI execution; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; zero additional expenditure; free GitHub-hosted CI only under G08 (public / no deployment).
- **Objective / purpose:** advance the single authorised target reference by a **non-rewriting fast-forward** from the expected tip to the accepted candidate, and produce the **unchanged** two-host gate evidence **at the integrated revision**, so that N102 resolution and closure can later be recorded on independently verified integrated evidence. Integration is **not** resolution and **not** closure.

## 1. Pinned inputs — exact values

- **Accepted candidate (the subject of this order):** `solo-wo-n102-resolution-01-r01@2e6443950d597468e919ecf8c7cc17a8c82e70cd`, tree `0280c0683ce04c3c4f91fe2d35573eafe17332da`, **single** parent `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`.
- **Target ref (the one authorised destination):** `refs/heads/solo-wo-118-avif-v4-r01`.
- **Expected target tip — re-read at issue by EP:** **`cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`** (tree `6ba6d6b5447624e006340540ff59856074e23fe5`). This equals the candidate's single parent, so the authorised act is a pure fast-forward and **no merge commit exists or may be created**.
- **Integrated revision:** by construction it **is** the candidate commit `2e6443950d597468e919ecf8c7cc17a8c82e70cd`. Do not predict a different value; verify the actual readback.
- **Accepted scope — re-verify, do not reinterpret:** `M crates/solo-adapters/src/media_worker_host.rs` (154 additions / 11 deletions) and `A crates/solo-cli/tests/n102_resolution.rs` (100 additions / 0 deletions), and **no other path**. Canary `crates/solo-cli/tests/media_worker_host_smoke.rs` blob-identical at `f1b488181f424a0225e0981d2c83df8224a753d7`; workflow `.github/workflows/rust-verify.yml` blob-identical at `8933fb2f1e0363962b62d49339e501428059439a`; `crates/solo-adapters/src/graphic_image_inspection.rs` unchanged at `8d03aa1f2715069521d8afb6eefb04e4f3867c97`.
- **Acceptance of record (consumed, not re-opened):** AC-1 to AC-8 of `N102-RESOLUTION-01-EX` r1 **PASS** at the candidate; the unchanged AC4 gate was observed passing there (`rust-verify` run `51321646620`, `workflow_dispatch`, head SHA `2e64439…`, conclusion `success`; `verify (windows-2025)` job `158546110100` steps **56** and **57** success; `verify (ubuntu-24.04)` job `158546110862` success; `avif-reference-oracle` job `158546113070` **skipped and not engaged**; `run_attempt` **1**). **Run `51321646620` is corroboration for this order, not its verification of record** — see §4.
- **Instruments and controls:** `.docs/execution-plan.md` **r39** §4.9 (AC4 gate, **unchanged**), §4.18 (consolidated publication control — **normative, applies in full**), §4.19 (recovery provision — applies on any failure or uncertain remote state), §4.27.3 and §4.28; `.docs/assignments/N102-RESOLUTION-01-EX.md` r1; `.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` r1.
- **`main`** `7b36b2495cc4f4132caf25705f8d8be5d03d2611` is **Owner-reserved** and untouched.

## 2. A live local fact you must not trip over

In the permanent checkout the **local** branch `solo-wo-118-avif-v4-r01` is **7 commits behind** the live remote tip: it sits at `70624006f402aaab38773d6bfad72769fb3575bd`, which is an **ancestor** of `cbfc2ffe…` (verified: `git merge-base --is-ancestor 70624006… cbfc2ffe…` exits 0). It is stale, not divergent, and it is **not authority**.

Therefore:

- the authorised push is bound to **the exact candidate object identifier**, not to a local branch name;
- a bare `git push origin solo-wo-118-avif-v4-r01` is **prohibited** — it would attempt to push the stale tip and be rejected, or worse, be misread;
- the **complete resolved refspec is printed and inspected immediately before invocation** (§4.18.2(3)); an empty source, a leading `:`, a wildcard, a force prefix, `--mirror`, `--all`, `--tags` or any additional destination is a **STOP**;
- you may fetch the explicit commits by SHA if your root lacks them; **fetching is not a checkout**, and no checkout switching, branch creation, worktree or clone is authorised.

## 3. The authorised act — exactly this, and nothing else

**3.1 Pre-conditions — all must hold; any failure is a STOP with no remote write.**

1. The repository resolves to `https://github.com/provelopment/provelopment-foundation-solo.git` for fetch **and** push.
2. `git ls-remote origin refs/heads/solo-wo-118-avif-v4-r01` equals **`cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`**. **Drift, absence or an unreadable reference stops the order** (§4.18.2(4), §4.19.2). Never push regardless; never re-create a reference; never rely on a single earlier read.
3. The candidate object exists and is a **commit**; its tree is `0280c0683ce04c3c4f91fe2d35573eafe17332da`; `git rev-list --parents -n 1 <candidate>` shows **exactly one** parent, equal to `cbfc2ffe…`.
4. `git merge-base --is-ancestor cbfc2ffe… 2e64439…` exits **0**, so the push is a fast-forward and never a rewrite.
5. `git diff --name-status cbfc2ffe… 2e64439…` is **exactly** `M crates/solo-adapters/src/media_worker_host.rs` and `A crates/solo-cli/tests/n102_resolution.rs`, with `--numstat` exactly `154 11` and `100 0`, and **no third path exists**. Either direction of mismatch is a STOP.
6. The candidate blob for `crates/solo-cli/tests/media_worker_host_smoke.rs` is `f1b4881…` and for `.github/workflows/rust-verify.yml` is `8933fb2f…`, both equal to the base.
7. There is no evidence of a concurrent writer against the target.

**3.2 The push.** One push, one destination, no force, no second ref:

```
git push origin 2e6443950d597468e919ecf8c7cc17a8c82e70cd:refs/heads/solo-wo-118-avif-v4-r01
```

Build the refspec by **explicit concatenation**; never interpolate a variable immediately followed by `:` (§4.18.4(E)). Print and inspect the **complete resolved refspec** first. Expect and record the effect: **exactly one authorised reference advanced forward**, **no deletion**, **no other destination affected**.

**3.3 Expected post-push effect — affirm it, do not infer it (§4.18.4(D)).** Publication is complete only when **both** the actual push output **and an independent remote readback** (`git ls-remote`, plus a fetch-and-show readback of the integrated revision's two paths) show the target at `2e6443950d597468e919ecf8c7cc17a8c82e70cd`. A zero exit status is **not** evidence of the expected effect; the output must contain **no `- [deleted]`** and no forced-update marker. If the effect is not positively established, **STOP** and report under §4.19 — do not retry, do not re-push, do not re-create anything.

## 4. Verification at the integrated revision — the required evidence

Because the integrated revision **is** the accepted candidate commit, run `51321646620` already exists at that commit. It is **corroboration only**; the verification of record for this order is the one you take, at the integrated ref state. The route follows from the workflow definition (`8933fb2f…`, identical at base and candidate) and is stated exactly, so that no gate is assumed:

- the workflow's `push` trigger is **`branches: [main]`** only, so **the integration push does not run the two-host `verify` job**;
- the `avif-reference-oracle` job carries `if: github.ref == 'refs/heads/solo-wo-118-avif-v4-r01' && github.event_name == 'push'`, so **the integration push does run it** (free `ubuntu-24.04`, `contents: read`, 15-minute timeout, no secrets, no deployment, no write step). Report its **actual** run and job identifiers and conclusion. It is **not** an N102 gate; a failure of it is reported honestly, is **not** evidence of an N102 regression, and **does not** authorise any revert, workflow edit or second target write — stop and report instead;
- the two-host evidence of record is therefore the **unchanged `rust-verify` `workflow_dispatch` on `solo-wo-118-avif-v4-r01` at the integrated SHA**, which execution plan §4.7 route (1) authorises for an EX under a bounded order. Record the run identifier, `run_attempt`, both `verify` job identifiers, and **step 56 ("Windows N102 isolation canaries") and step 57 ("Windows N102 event-identity repeatability (Windows only, 12 runs)") by number and conclusion**.

**Acceptance criteria — observable, each required:**

- **AC-INT-1 — exact target readback.** Independent remote readback shows `refs/heads/solo-wo-118-avif-v4-r01` = `2e6443950d597468e919ecf8c7cc17a8c82e70cd`, and the integrated revision's tree is `0280c0683ce04c3c4f91fe2d35573eafe17332da`.
- **AC-INT-2 — exact integrated inventory.** The post-integration diff `cbfc2ffe…..<integrated>` is **exactly** the two accepted paths with the accepted statuses and line counts, and nothing else.
- **AC-INT-3 — pure fast-forward.** The push was a non-rewriting fast-forward from the expected tip; no merge commit, rebase, squash, amend or force; the integrated commit is **bit-for-bit the accepted candidate object** (identifier unchanged).
- **AC-INT-4 — gate definition unchanged.** `.github/workflows/rust-verify.yml` at the integrated revision is blob `8933fb2f…`, identical to the base, so no gate was edited, reordered, disabled, filtered or made `continue-on-error`.
- **AC-INT-5 — unchanged two-host gate observed at the integrated revision.** The `workflow_dispatch` run identified above is `success` with `run_attempt` **1**, both `verify` jobs reported, and **steps 56 and 57 both `success`**. No suppression, skip, reorder, `continue-on-error`, retry-until-pass, weakened assertion or fixture-only pass exists or is claimed. **A partial gate is never recorded as PASS.**
- **AC-INT-6 — oracle reported honestly.** The push-triggered `avif-reference-oracle` run is reported with its actual identifiers and conclusion, explicitly **not** claimed as an N102 gate or an AVIF-release gate.
- **AC-INT-7 — other refs unaffected.** `main` remains `7b36b2495cc4f4132caf25705f8d8be5d03d2611`; the candidate branch remains at `2e64439…`; `seaop/communication` advanced **only** by your report publication.
- **AC-INT-8 — no-weakening statement.** The report states affirmatively that no acceptance criterion, gate, canary, repetition or refusal was weakened, suppressed, skipped, reordered or retried, and that the mandatory successful-write requirement and the `WriteFailed` refusal remain intact for every source-consuming mode.

Local limbs: run the standard gates you can run at the integrated revision (`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`; the targeted N102 tests; the workspace suite; the architecture checker and its self-test; `cargo build --workspace --release --locked`), or record each as **not run** with the reason. This host has no MSVC linker, so a local limb may legitimately be not-run; the CI dispatch supplies the authoritative gate evidence (M1-09 reviewer note IR-1). **Separate observed, supplied, pending and not-run evidence. Install nothing. Use no paid runner.**

## 5. Write scope, refs and workspace

- **Writes permitted:** your own report slot only. **No source, test, workflow, manifest, lockfile, fixture, crate-root or documentation change of any kind** — the candidate is integrated **as accepted**, not repaired. If you believe any correction is needed, **stop and return to EP**; do not fix it, do not rebase it and do not open a new attempt.
- **Refs:** the single push in §3.2, and the normal fast-forward report publication to `seaop/communication`. **No branch creation, no tag, no pull request, no `main`, no force form.** `main` and every other branch are out of scope.
- **Workspace:** alias **`solo-ex-n102-resolution-01-int`** (exact private root only in the private Owner dispatch); run scratch `.temp/solo-ex-n102-resolution-01-int/`; **report slot** `.docs/reports/S51/ex-n102-resolution-01-int/execution-report.md` (new, exclusive — verified absent at issue). Do not write the consumed ETW slots or the resolution-review slot. Do not alter another Actor's checkout or product files. **No S51 or S15 state field is yours to write; EP alone replaces the shared records.**
- **Local containment:** no checkout switching, no worktree, no clone, no alternate root — this order needs no working-tree change. Keep the four pre-existing CRLF-only working-tree report modifications **excluded and preserved**; do not stage, normalise, clean or restore them.

## 6. Exclusions and stop rules

- **No re-review, no re-test of the candidate's correctness, no rework, no new technical attempt.** The candidate is accepted; your job is the ref advance, the evidenced gate and the honest report.
- **Stop immediately, with no remote write,** on: target drift or absence; an unexpected target value; any unexpected diff path, status or count; a missing or multi-parent candidate; a non-zero `merge-base --is-ancestor`; any ambiguity about the refspec; any evidence of a concurrent writer.
- **Stop immediately, after preserving evidence and performing no recovery act,** on: a push output showing `- [deleted]`, a forced update or any effect other than one forward advance; a readback that disagrees with the push output; any network, authentication or permission error whose outcome is not positively established; any state you cannot positively characterise. Route to EP under §4.19 and **do not** retry, re-push, delete, restore or re-create any reference.
- **No ETW session, elevation, `logman`, capture, decode or diagnostic clock. No diagnostic attempt, `T0`, subject materialisation or reproduction experiment.** The frozen `N102-DIAG-01` budget is untouched: your free-CI verification consumes **no** diagnostic attempt, build slot, repetition or clock.
- **No release, deployment, `main` promotion, dependency change, workflow edit or paid processing.**
- **No historical rewrite.** Do not edit the r4 ETW evidence, the M1-02 records, the accepted candidate, the outcome review or any published verdict.
- **`M1-03` and `M1-02` are not yours.** `M1-03-EX` r2 is authorised independently and unaffected by this order; `M1-02` remains held and its restoration requires its own separate authorisation.

## 7. Required outputs and route

- The exact refspec you printed, the push's actual output summary, the independent readback, and the integrated revision identity.
- The exact integrated inventory, with the blob equalities required by AC-INT-2 and AC-INT-4.
- The `workflow_dispatch` run, job and step identities with conclusions, and the oracle run reported honestly.
- Local limbs run or not-run with reasons; observed, supplied and not-run evidence separated; no partial gate recorded as PASS.
- `.docs/reports/S51/ex-n102-resolution-01-int/execution-report.md` published by local Git under **§4.18** in full, applying **§4.19** on any failure or uncertain remote state; the report states no commit, tree or blob identifier of its own, no post-publication readback and no post-publication cleanup.
- Your return to EP naming the integrated revision, the checks and their results, and any blocker or limitation.

**On your return** → EP commissions the **independent integrated-revision confirmation** (`.docs/assignments/N102-RESOLUTION-01-INT-REV-CONFIRM.md`, slot `.docs/reports/S51/rev-n102-resolution-01-int-confirm/execution-report.md`, alias `solo-rev-n102-resolution-01-int-confirm`), and only after that confirmation does EP record N102 resolution and closure under G11 and issue the separate `M1-02` progression authorisation. **A blocker** → stop and return; no retry, no widening, no self-acceptance.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
