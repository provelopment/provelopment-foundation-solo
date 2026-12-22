# Execution report - REV independent readiness review of the controlled permanent-checkout reconciliation proposal (S51, `N102-CTRL-RECON-01-REV-READY` r1)

- **Role:** REV. **Assignment:** `.docs/assignments/N102-CTRL-RECON-01-REV-READY.md` r1 (AUTHORISED at r25), handoff `.docs/handoffs/HO-N102-CTRL-RECON-01-REV-READY.md` r1. **Subject order:** `N102-DIAG-01` (S51). **Workspace alias:** `solo-rev-n102-ctrl-recon-01`.
- **Mode:** local-only, documentation and **read-only inspection**. No checkout, checkout switching, `git restore`, stash, reset, clean, clone, worktree, alternate root, source export, reconciliation, installation, build, test, lint, scan, CI dispatch, N102 reproduction, diagnostic execution or ETW session occurred. No attempt moved, nothing accepted, closed, integrated or retired.
- **Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
- **Model / provider / catalogue / entitlement / credit observability - honest disclosure:** **not observable to this session.** I attest no serving model, provider, catalogue tag, entitlement or credit balance and state no observed value rather than invent one. No paid processing was initiated by this run, and no silent provider fallback was taken or claimed. Independence is asserted on the only basis I can establish: this is a fresh session that neither authored the r24 proposal nor commissioned this review at r25, and it read the proposal from pinned objects rather than from any author's working state.

## 0. Disposition - issued once, explicitly

**READY WITH CONDITIONS.**

The **design** in `.docs/reports/S14/ep-m1-02-confirm-c5/execution-report.md` section 6 is lawfully scoped, uses **no** prohibited operation, is reversible in principle, and correctly states that permanent-checkout reconciliation is Owner-reserved and unauthorised. It is **not** executable as written: the preservation manifest is **materially incomplete** (it under-enumerates the untracked set, omits raw index-file identity, and omits the pre-existing ignored build tree), the restoration verification cannot prove exact entry equivalence, the interruption recovery depends on the executing Actor and on unpublished scratch, and the proposal is **silent** on its interaction with the frozen 45-minute global diagnostic clock.

All defects are **wording- and manifest-level** and are correctable by EP without changing the design. **None** is a prohibited operation and **none** is unfixable. Accordingly:

- conditions **P-1 to P-7** must be incorporated into the proposal **and into the Owner's decision wording** before the Owner is asked to decide (**they block the Owner decision**);
- conditions **E-1 to E-8** are **execution-time preconditions** that must be evidenced inside the run and **block execution**, not the decision;
- one **targeted independent re-review** of the amended section 6 and the decision wording is required (section 16) before the Owner decides.

**This disposition is not Owner approval and authorises nothing.** Actual reconciliation, checkout switching, restoration of deleted files and any alteration of workspace state remain **NOT AUTHORISED** and **Owner-reserved**. `N102-DIAG-01` remains PREPARED - NOT AUTHORISED; COND-B and COND-E remain undischarged; S51 diagnostic attempt 1 and M1-02 technical attempt 3 remain **unspent**.

## 1. Entry validation and independence

**Repository identity (observed).** `origin` = `https://github.com/provelopment/provelopment-foundation-solo.git`. Live tips read at entry with `git ls-remote`: `refs/heads/seaop/communication` = **`61863a7e0148173f4e46537deda0604dbea1ebf9`** (identical to the dispatch COMM pin); `refs/heads/main` = **`7b36b2495cc4f4132caf25705f8d8be5d03d2611`** (identical to MAIN); `refs/heads/solo-wo-118-avif-v4-r01` = `cbfc2ffe…`; `refs/heads/solo-wo-m1-02-r01` = `1f33e5fc…`.

**Ancestry and supersession.** Local `HEAD` `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844` is an **ancestor** of the live tip (`git merge-base --is-ancestor` exit 0); the local branch is **0 ahead / 47 behind** `origin/seaop/communication`. The dispatch is therefore **not superseded**: no descendant alters the assignment, the proposal, the subjects, the state revision or the reviewed scope. The 47 descents are the r24/r25 EP publications that are this review's **inputs**, not superseding authority.

**Framework integrity (observed, raw Git bytes at the live tip).** `.seaop/manifest.json` declares `version 0.9-pilot` and **32** entries. The inventory at `61863a7` under `AGENTS.md` + `.seaop` is **33** paths (32 declared + `manifest.json`), case-sensitive and unique. Every declared path was extracted with `git cat-file blob <tip>:<path>` into run-owned scratch and hashed with SHA-256: **32/32 match, 0 mismatch, 0 missing**. A match proves **integrity only**, not authority or readiness. The manifest lists the `review-assurance`, `verification`, `git-github`, `model-allocation`, `project-planning`, `software-engineering` and `cline-mcp` skills at `.seaop/skills/<name>/SKILL.md`; every skill path the handoff names resolves as declared, so no historical path was assumed.

**Dispatch validation.** Role **REV** matches the assignment's authorised role; stream **S51**; receiving Actor REV; subject order `N102-DIAG-01` (register stays at **38**; this review is a subordinate assignment, not a new order); model recommendation present; workspace alias `solo-rev-n102-ctrl-recon-01` matches both the assignment and the S51 state record; report slot absent (below); authority context present; no external document-store reference in any pinned input.

**State (observed at the live tip, blob `4e153e83a16d269138da2a412436c0acbb7f49e9`).** `S51.yaml` `record_revision 4`, `revision 4`, `status blocked`, `actor REV`, `workspace solo-rev-n102-ctrl-recon-01`, `attempt 1`, `base_sha cbfc2ffe…`, `candidate_sha 1f33e5fc…`. `next_action` names this review as the next executable local Actor and states the three outstanding Owner decisions. `attempt: 1` is the diagnostic attempt and remains **unspent**; nothing here consumes or resets it or the M1-02 technical attempt 3.

**Report slot.** `.docs/reports/S51/rev-n102-ctrl-recon-01-ready/execution-report.md` does **not** exist at `61863a7` (`git cat-file -e` exit **128**) and did **not** exist on disk before this run. It has never been used.

**Workspace exclusivity.** Exactly **one** worktree (`git worktree list` returns the single entry `C:/Users/Sean/Documents/Provelopment/00.foundation-solo  b0541a2 [seaop/communication]`). No other Actor run holds this alias. At entry `.temp/` contained only this run's own directory, i.e. the permanent root was **G05-clean**.

**Independence.** The proposal was authored by the EP r24 session and this review was commissioned by the EP r25 session (both named in `.docs/reports/S51/ep-n102-install-prereq/execution-report.md`). This session is neither; every fact it relies on was re-derived from pinned objects and read-only queries, and no claim from either EP report was adopted without independent verification (sections 2-4).

## 2. Verified proposal and subject identities

| Item | Verified value (my own observation) |
|---|---|
| Proposal under review (section 6 source) | `.docs/reports/S14/ep-m1-02-confirm-c5/execution-report.md` at `61863a7`, blob **`e91aed83f3fe18beaa9d4396d898e3d9563d05c5`**, 260 lines; section 6 at lines 165-233 |
| Assignment r1 | blob **`4ea96afdd1777573d583275229c763253db083dd`** |
| Handoff r1 | blob **`05230deaeb915d52ae2fa1302b3d1775e13c3a87`** |
| S51 state `record_revision 4` | blob **`4e153e83a16d269138da2a412436c0acbb7f49e9`** |
| Execution plan r25 | blob **`7a6b2adc8ba76f023a1205a8ac0b5f29d87259e8`**; section 4.9 at line 693, 4.10 at 708, 4.11 at 722 |
| REV C-1 confirmation (consumed by EP at r25) | blob **`80d01e8c774a12af429af316dd15824cdeea0bc4`** - C-1 **CONFIRMED**, EC-1..EC-6 confirmed, EC-7 issued |
| REV N102 readiness decision | blob **`83840f19d2ff85d72b46348d52f0dc43608b48ff`** - ACCEPT WITH CONDITIONS, RD-1..RD-10, COND-A..COND-F |
| Diagnostic assignment r3 | blob **`bd5ae7762aa9fe36013a547bf21485bedd5681f5`** |
| Baseline subject | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; `git cat-file -t` = **commit**; tree **`6ba6d6b5447624e006340540ff59856074e23fe5`** (as pinned); authored `2026-12-19 09:09:39 +0800`; parent `eb6b8b6a…` |
| Candidate subject | `1f33e5fc330a5cb8818425b3394a88c3036fbae3`; `git cat-file -t` = **commit**; tree **`b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a`** (as pinned); authored `2026-12-21 21:26:11 +0800`; single parent **`129b9df017146f2df440db60f00698176a13ee17`** |
| Base ancestor of candidate | `git merge-base --is-ancestor cbfc2ffe 1f33e5fc` exit **0** |
| Cumulative delta `cbfc2ffe..1f33e5fc` | **exactly two `A` records** - `crates/solo-adapters/tests/publication_artefact_framing.rs`, `crates/solo-cli/tests/publication_artefact_payload_framing.rs`; **0 modified, 0 deleted** |
| Exercised test file at both subjects | `crates/solo-cli/tests/media_worker_host_smoke.rs` = **`f1b488181f424a0225e0981d2c83df8224a753d7`** at **both** - byte-identical |
| `.gitignore` | **`f45dd49524748e9b08f6678271edfc22ac39b97f`** at base, at candidate **and** at the local entry `HEAD`; contents read verbatim and confirm `.temp/` and `/target/` are ignored |
| `.gitattributes` | **`d6b9c9ffa5cb3503d6f19c89d567bbb0438e004e`** at both subjects; the entry `HEAD` carries a **different** blob `027359ecea739c325da73236f3441579e7b5d342` (fewer `-text` pins) - RC-10 |
| Tracked `.docs` / `.seaop` at either subject | **None.** Neither subject has any `.docs` or `.seaop` entry; both carry `.documents` (9 files). `git ls-tree -r <subject> -- .docs/reports .docs/state` returns **0** rows for both |

**Consequence of the last row, which the proposal does not state.** Detaching at either subject **deletes the whole tracked governance tree from the worktree** (10 `.docs` files - including the five the proposal restores - and **32 `.seaop` files**) and recreates `.documents/`. The window therefore runs with **no `.seaop`/`.docs` on disk** and with the subjects' product-era `AGENTS.md`. That is a restorable tracked-state change, but it must be stated as an expected mid-window condition and covered by the recovery runbook, because an interrupted window leaves the Actor without its on-disk framework and role documents.

## 3. Independent workspace inventory (RC-1 evidence)

All rows observed with read-only commands; status used `git --no-optional-locks status --porcelain=v1` so the index was not refreshed.

| Fact | Observed at entry |
|---|---|
| Branch / `HEAD` | `seaop/communication` / **`b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844`** |
| Entry status text (`--porcelain=v1 --branch`) | header `## seaop/communication...origin/seaop/communication [behind 47]`; **5** ` D` entries; **2** `??` entries |
| Tracked deletions (5) | `.docs/assignments/D-PIN-01-MCA-01.md` → `24ae6faa4716efe9aff9e55230eb3991625a3de2`; `.docs/execution-plan.md` → `8f4695f58e172e025189171c6efb024d8071def6`; `.docs/handoffs/HO-D-PIN-01-MCA-01.md` → `f8dfc2820490b6e559aeae85aca3a641b7db6e30`; `.docs/project.md` → `663a2fb6ea8b71846cae3882c0f5f5535f157281`; `.docs/state/streams/S50.yaml` → `ebf08ced3ccb15c52579d01e90659aafe27ed662` |
| **Untracked entries (status)** | **2** directory/status entries: `.docs/reports/` and `.docs/state/streams/S14.yaml` |
| **Untracked files (actual, `--untracked-files=all`)** | **7** - `.docs/reports/S12/ep-m1-08-closure/execution-report.md`; `.docs/reports/S12/ep-m1-08-review-authorisation/execution-report.md`; `.docs/reports/S12/rev-m1-08-review/execution-report.md`; **`.docs/reports/S14/rev-m1-02-confirm-01/execution-report.md`**; `.docs/reports/S14/rev-m1-02-ready/execution-report.md`; `.docs/reports/S14/rev-m1-02-review/execution-report.md`; `.docs/state/streams/S14.yaml` |
| Untracked files under `.docs/reports/` | **6** |
| Tracked paths at `HEAD` under `.docs/reports/` | **0** |
| Index entries | **146**; `git ls-files -s` canonical LF-joined SHA-256 = **`2b3260487fb00a9316ae07ea7ad741b3b3bab8258f88bf0756be7acde7c634d1`** (13,165 bytes of canonical text) |
| Raw index file `.git/index` SHA-256 | **`05bdcc992b8b83c10d96b35f5041ba69b9487d67edcda49f951f74cd734c37d5`** |
| Worktrees | **1** |
| Local branches | **33** (main, `seaop/communication`, and 31 `solo-wo-*`) - the proposal's "35 `solo-wo-*`" is an inventory inaccuracy |
| Remote-tracking refs | **36** (`origin/HEAD`, `origin/main`, `origin/mig-05/integration-r1`, `origin/seaop/communication`, 3 dependabot, 30 `solo-wo-*` incl. `solo-wo-m1-09-r01`) |
| Ignored entries | **`!! .temp/`** (only this run's directory at entry) and **`!! target/`** - pre-existing, **680 files, 138,640,769 bytes**, containing `debug/`, `flycheck0/`, `tmp/`, `.rustc_info.json`, `CACHEDIR.TAG` |
| Index lock | none (`.git/index.lock` absent) |
| Relevant config | `core.autocrlf=true`; `core.eol` unset; `core.ignorecase=true`; `core.symlinks=false`; `core.longpaths` unset; `core.filemode=false`; `core.protectNTFS` unset; repository **not** shallow; pack 32.01 MiB, 1,190 loose + 10,831 packed objects |
| Disk | C: **145.6 GB** free |
| Checkout churn `b0541a2` ↔ `cbfc2ffe` | **A=249, M=33, D=42** (324 paths); **29,083,808 bytes** written, 237,192 bytes deleted |
| Checkout churn `b0541a2` ↔ `1f33e5fc` | 326 paths |
| Candidate switch `cbfc2ffe` ↔ `1f33e5fc` | **2** paths |
| Case-insensitive duplicate paths in either subject tree | **0** |
| Symlink (120000) / gitlink (160000) entries in either subject tree | **0** |
| Longest path in either subject tree | **86** characters (root is 55, so the deepest absolute path is ~141, well under MAX_PATH) |
| Custom smudge/clean/ident/working-tree-encoding attributes | **none** (only `text`, `eol` and `binary` rules) |

**Finding on the proposal's inventory.** The proposal (6.1 and 6.3(4), and again in 6.4(5) and 6.7(A)) states **six** untracked files. The actual count is **seven**: the set it lists omits **`.docs/reports/S14/rev-m1-02-confirm-01/execution-report.md`**, which is present on disk and untracked. The five deletions match exactly, and the two untracked *status* entries match, but the file-level enumeration is one short. Because `git status --porcelain` reports the whole `.docs/reports/` directory as a single `??` entry, a text-only comparison cannot detect a change inside it - so a manifest written to the proposal's list would verify "six unchanged" while leaving the seventh **unhashed and unverified**. This is a **material** manifest defect (P-1), not a cosmetic one.

**Second finding: what the manifest cannot prove as specified.** The proposal captures `git ls-files -s` "so the index can be proved unchanged". That proves the **logical** entry set, and it is achievable, because a checkout back to `b0541a2` reconstructs the same 146 logical entries. It does **not** prove **raw index-file identity**: any checkout rewrites `.git/index` (stat data, extensions), so the file's bytes - currently `05bdcc99…` - will differ afterwards. The standing preservation requirement in the dispatch names "raw index identity where lawfully observable". It **is** observable here, so it must either be preserved and restored byte-for-byte (P-2) or the Owner must explicitly accept logical-only equivalence. Left as written, the proposal makes a verification claim it cannot honour.

**Third finding: ignored state is invisible to the proposed verification.** The permanent root already carries an ignored 132 MiB `target/` tree with a `flycheck0/` directory, i.e. evidence of prior `cargo check`/rust-analyzer activity. `git status` cannot see changes inside ignored paths, so a stray build (or a background rust-analyzer running `cargo check`) could write into `target/` and the proposed post-window `git status` comparison would stay silent. This is both a containment finding (RC-6) and a preservation finding (P-3).

## 4. RC-1 - Preservation manifest completeness: **NOT ADEQUATE AS WRITTEN** (conditions P-1, P-2, P-3)

The proposal's manifest (6.3) requires: entry status text; `HEAD` + `git ls-files -s`; for each of the five deletions a blob id **and** a byte copy; for each of the (claimed) six untracked files a byte copy **and** a SHA-256; `git worktree list`; `git branch -vv`. That is the right *shape* and it correctly refuses to treat the local changes as garbage (6.2). It is not sufficient to restore and **prove** the entry state:

1. **Wrong untracked count (6 of 7).** A seventh untracked file exists. A manifest fixed to a literal count will either omit it or fail spuriously; it must be **count-agnostic** - "every untracked file present at capture time, enumerated individually" - with the observed seven as the current instance (P-1).
2. **No raw index-file identity.** Only the logical entry text is captured; `.git/index` bytes (`05bdcc99…`) are neither preserved nor restored nor verified, yet the proposal says the index is "proved unchanged" (P-2).
3. **No ignored-state preservation.** `target/` (680 files, 138,640,769 bytes) and the `.temp/` state are not recorded, so their invariance cannot be claimed and cannot be checked (P-3).
4. **No ref snapshot beyond branches.** `git branch -vv` covers local branches and upstreams, but not every remote-tracking ref or `origin/HEAD`; a `git for-each-ref` snapshot is the exact artefact and costs nothing (part of P-2/E-1).
5. **No per-path worktree byte identity for tracked files.** Only the five deleted paths and the untracked files are hashed. Files the checkouts rewrite (A=249, M=33) are restored by content equivalence only; nothing proves their **working-tree bytes** returned to the entry bytes after line-ending filtering. With `core.autocrlf=true` and a **different `HEAD` `.gitattributes` blob** from either subject, this is a real (if small) risk, and it is cheap to close: hash every tracked worktree file before and after (E-8).
6. **Location contradiction and no durability.** 6.3 keeps the manifest "in run-owned scratch outside the repository", while 6.4 puts `CARGO_TARGET_DIR` under `.temp/` **inside** the repository (the only location G05 permits). Two locations are implied, and neither is published, so the manifest lives only on local disk under the executing Actor's control (RC-8, P-5).

**Required:** adopt the manifest specified in P-1/P-2/P-3/E-8 verbatim in the amended 6.3 and restate it as a requirement inside the Owner decision. **Actor:** EP. **Evidence:** amended text plus decision wording. **Independent re-review:** yes (section 16). **Blocks Owner decision: yes** - the Owner must not be asked to decide on a manifest that under-enumerates the protected data or claims an index guarantee it cannot deliver.

## 5. RC-2 - Authority boundary: **CORRECT IN SUBSTANCE** (conditions P-1, P-5, P-7)

The proposal states, correctly and in the right places: this arrangement **materially amends** the permanent workspace (6.5); permanent-checkout reconciliation is **Owner-reserved** and D-1 applies (6.5); **no lawful arrangement exists today** and COND-E is blocked (6.7); an **explicit** Owner decision is required, with three lawful routes (6.7 A/B/C); the refused export arrangement is **not** re-proposed under another name (preamble to 6; "EP does not reissue the same arrangement"). It also correctly distinguishes "preserve the existing local changes exactly" from "reconcile them", which would be a different decision. It assumes no authority it does not have and no step exceeds documentation/read-only scope - nothing has been executed.

Three corrections are needed:

- the fixed "six" must become "every untracked file present at capture time" (P-1), or the Owner wording under-scopes protection;
- the proposal must state that the **window itself requires a separate EP EX authorisation** naming the workspace, subjects, manifest, window bounds and clock rule - Owner approval plus this review is not an execution authority (P-7);
- the proposal must state that the five deletions are **re-applied by deliberate file deletion** as part of the authorised route, so the Owner is openly authorising that modification rather than reading it as an implementation detail.

**Explicit distinction:** permission to **review** the proposal (this assignment) is not permission to **execute** it, and the Owner's r25 approval of "independent readiness review" is **not** approval of reconciliation. **The exact additional Owner decision required** is route A or B of section 17 - affirmative and specific, naming the workspace, the subjects, the permitted acts, the manifest, the recovery authority, the budget interaction and the separate EP authorisation - or route C, refusal.

## 6. RC-3 - Prohibited-operation compliance: **COMPLIANT** (condition P-6 for explicit closure)

Every operation in 6.4 was checked against the prohibited list. **No step uses** `git reset` (any mode), `git clean`, `git stash`, `git rm`, a forced push, a forced checkout, `git checkout -f`, `git switch -f`, a branch move, ref creation or deletion, deletion of unrelated untracked files, a clone, a worktree, an alternate source root or a source export. The steps are: `git restore -- <5 paths>`; `git checkout --detach <sha>` twice; `git checkout seaop/communication`; deletion of exactly the five restored paths; verification. `git restore` of the five tracked paths is a lawful working-tree write under the Owner route, and the re-applied deletions touch **only** those five paths and nothing untracked.

**Gap (a live risk rather than a present defect):** the proposal does not prohibit `git fetch`, `git pull`, `git remote update`, `git merge`, `git rebase`, `git cherry-pick`, `git switch -C`, `git branch -f` or other reflog-writing operations, and it does not require a post-window assertion that `seaop/communication` still points at `b0541a2`. The local branch is deliberately **47 behind** origin; an Actor "synchronising" it mid-window would destroy the entry state and breach the Owner's workspace rule. P-6 closes this with explicit prohibition plus the ref assertion in E-6.

## 7. RC-4 - Collision analysis: **CLAIM CONFIRMED AND STRENGTHENED**

The proposal's claim is that at `cbfc2ffe` there are **zero** tracked paths under `.docs/reports/` and `.docs/state/`, so a detached checkout cannot overwrite or delete the untracked entries. **Confirmed, and stronger than claimed:** `git ls-tree -r cbfc2ffe -- .docs/reports .docs/state` returns **0** rows, and so does the same query at `1f33e5fc`; in fact **neither subject contains any `.docs` path at all**. The same is true of `.seaop`. Therefore no subject path can collide with any of the seven untracked files, and the same test at `1f33e5fc` gives the same result.

Beyond the two named directories I checked the other collision classes independently:

| Risk | Result |
|---|---|
| File-versus-directory conflict | None: neither subject has a path at `.docs`, `.docs/reports`, `.docs/state`, `.temp` or `target`, and every untracked entry is under `.docs/` |
| Case-insensitive Windows collision | **0** duplicate paths after case folding in both subject trees (`core.ignorecase=true` confirmed, so this test matters) |
| Symlinks / reparse points | **0** mode-120000 and **0** mode-160000 entries in both trees; `core.symlinks=false` would materialise any symlink as a plain file, so none can silently redirect a write |
| Ignored-file conflict | `target/` and `.temp/` exist as root directories; neither subject has a `target` or `.temp` path, so no tracked path can be written into them by a checkout |
| Parent-directory conflict | None today. It must still be re-tested immediately before **each** checkout (E-4), because the property is state-dependent |
| Git attributes / checkout filters | No custom smudge/clean/ident/working-tree-encoding drivers exist; only `text`/`eol`/`binary`. The **entry tree's** `.gitattributes` differs from the subjects', so line endings transform differently mid-window - a byte-fidelity matter, not a collision (E-8) |
| Entry tree vs subject trees | 324 paths differ from `b0541a2` to `cbfc2ffe` (A=249, M=33, D=42); the governance tree is deleted during the window and `.documents/` appears. Tracked changes, restorable by the return checkout |

**Important limit of the claim:** zero tracked paths under two directories does **not** prove the whole checkout is collision-free; it proves it for those two directories. The remaining classes above are covered by the per-checkout gate (E-4), and I found no collision in them today.

## 8. RC-5 - Detachment and restoration sequence: **SOUND IN ORDER, INCOMPLETE** (P-4, P-6, E-4, E-5, E-7)

The proposed order - restore the five deletions, detach at the baseline, detach at the candidate, `git checkout seaop/communication`, re-apply the five deletions, verify - is **correctly ordered**. The re-application must come **after** the final checkout (a deletion performed earlier would simply be undone), and the untracked files are untouched in every order. Step necessity:

- **Step 1 (`git restore` of the five)** is defensible but not strictly required - a checkout copes with locally deleted tracked files - yet it is worth keeping precisely because it makes an interrupted window trivially recoverable (the worktree then matches `HEAD`). If kept, the restored bytes must be **verified** against the five blob ids; they will match, because all five paths are `*.md`/`*.yaml` and therefore `eol=lf` under both attribute sets, so filtering cannot alter them.
- **Steps 2-3 (detached checkouts)** are the only way to materialise the subjects without a clone, worktree or export. They are cheap: `cbfc2ffe → 1f33e5fc` differs by **2 files**; the expensive waves are `b0541a2 ↔ subject` (324/326 paths, 29.08 MB written).
- **Step 4** returns to `b0541a2` because the local branch has not moved; correct, and it must be asserted afterwards (the branch must **not** advance to the 47-commits-newer remote tip).
- **Step 5** re-creates the entry state including the five deletions; because the five are `eol`-pinned, deleting them reproduces the entry state exactly (they have no bytes in the entry state).

**Missing from the sequence:** a per-checkout collision gate and expected-status check (E-4); an explicit statement that the window runs **without `.docs`/`.seaop` on disk** and that governance must be read from pinned objects during it; the fetch/pull/merge prohibition and the branch-still-at-`b0541a2` assertion (P-6); the ordering of return-and-restore against the diagnostic clock (P-4); and the verification ordering that restores the raw index **last** (E-7).

## 9. RC-6 - Build-output containment: **PARTIALLY ADEQUATE** (conditions P-3, E-5)

**Confirmed:** the `.gitignore` blob is `f45dd495…` at both subjects (and at entry `HEAD`) and ignores `.temp/` and `/target/`; a run-owned `CARGO_TARGET_DIR` under `.temp/<run>/target` is therefore ignored at both subjects and outside the tracked tree; no build artefact can enter the index; `git status` after the window cannot show build output as untracked, because ignored paths are not reported at all. The proposal's binary-provenance requirement (per-side SHA-256 of `solo-cli.exe` and `media_worker_host_smoke-*.exe`, serial subjects) is present and correct in principle.

**Not sufficient:**

1. **Pre-existing `target/` is a live trap.** 680 files / 132.7 MiB already sit there, including `flycheck0/`. If **any** cargo invocation in the window omits `CARGO_TARGET_DIR`, artefacts land in `target/`, are invisible to `git status`, and may be **stale-reused** by a later invocation - a direct threat to "one build per subject". The proposal must (a) require the variable on **every** cargo invocation including child processes, (b) require proof that `target/` was not modified (inventory + hashes before/after), and (c) record the binary hashes **before and after** each phase so a reused binary is detectable (P-3, E-5).
2. **Background build activity is evidenced.** `target/flycheck0` proves rust-analyzer or its flycheck runner has executed `cargo` in this workspace. A live editor session could start a `cargo check`/`cargo build` **concurrently**, breaching "no concurrent full-workspace build", perturbing the diagnostic and writing `target/`. The proposal must require, before T0, that rust-analyzer/editor build features be disabled or the editor closed, and that no `cargo`/`rustc` process is live (E-5).
3. **`git status` cannot see ignored residue.** Post-window verification must use `git --no-optional-locks status --ignored` **and** an explicit inventory comparison of `target/` and `.temp/`; a bare `git status` is silent about exactly the paths this design uses (E-6).
4. **Unstated invariants:** `--locked` on every cargo command (so `Cargo.lock` cannot be rewritten), disclosure that `%CARGO_HOME%` registry state may change outside the repository, and a statement that `.etl`/CSV trace output and conversions live only under `.temp/<run>/` and are removed before the scratch is deleted.

## 10. RC-7 - Restoration verification: **INSUFFICIENT AS WRITTEN** (P-2, P-3, E-6, E-7, E-8)

The proposal's post-window checks (6.4, last paragraph) are: deletions re-applied; untracked files byte-identical; entry status text match; `HEAD`, index digest, branch tips and the single worktree unchanged; zero live `solo-cli` descendants; no `.etl` residue. That is a good skeleton, and the review agrees with the dispatch that a matching `git status` string alone is **not** proof and that a matching `git ls-files -s` digest does **not** prove raw index-file identity. This ordered verification is what a verifier must actually perform, and it is the minimum that closes the gaps:

1. `git rev-parse --abbrev-ref HEAD` = `seaop/communication`; `git rev-parse HEAD` = `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844`.
2. `git for-each-ref` snapshot identical to the manifest's (all local and remote-tracking refs, `origin/HEAD` included) - in particular `refs/heads/seaop/communication` still `b0541a2…` and still 47 behind.
3. `git worktree list` = exactly one entry.
4. Restore the preserved `.git/index` bytes **as the final workspace act**, then hash `.git/index` = `05bdcc99…`, **before** running any command that could refresh the index.
5. `git --no-optional-locks status --porcelain=v1 --branch` text identical to the manifest (5 ` D`, 2 `??`, same order).
6. `git ls-files -s` canonical digest = `2b326048…` (method fixed: LF-joined stdout, UTF-8, 146 entries, 13,165 bytes).
7. Per-file SHA-256 of **every** untracked file (7 today) equal to the manifest - compared file by file, not directory by directory.
8. Per-file SHA-256 of every **tracked** worktree file (146) equal to the pre-window map (E-8) - the only proof of byte-exact entry equivalence under `core.autocrlf=true` and a `.gitattributes` that changes mid-window.
9. Ignored-state equality: `git --no-optional-locks status --ignored` entry set unchanged, plus a `target/` inventory (relative path + size + SHA-256 for its 680 files) identical to the pre-window inventory, and `.temp/` containing nothing but, at most, the run directory until scratch removal.
10. No `.etl`, no CSV conversion residue, no new file anywhere outside `.temp/`; scratch removed and its absence verified.

**Finding:** the existing preservation requirement therefore **cannot** be met by the proposal as written (raw index bytes, ignored state and per-file tracked byte identity are unaddressed). It **can** be met by the amendment in P-2, P-3, E-6, E-7 and E-8, which restores the raw index file last and hashes every tracked and untracked worktree file. **This review does not weaken the requirement**; it supplies the prospective amendment route the dispatch asks for, and it leaves the choice between byte-exact index restoration and an explicit Owner concession on logical-only equivalence to the Owner (P-2).

## 11. RC-8 - Interruption and recovery: **PARTIALLY ADEQUATE** (condition P-5; E-2, E-6)

The proposal correctly identifies the hazard (6.5): if the session dies mid-window the workspace is left detached at a subject with five files restored, and recovery "is deterministic - `git checkout seaop/communication`, then re-apply the five deletions from the manifest - but it requires someone to do it". Determinism is **essentially correct** at every transition, including interruption *during* a checkout: the worktree may be partially written, but `git checkout b0541a2` restores tracked content and the deletions are re-applied from the manifest. What is missing is everything around that:

- **No recovery authority.** Recovery is itself a workspace modification, which the Owner reserves. As written, a crash leaves the workspace in a state **nobody is authorised to repair**. The Owner decision must name the recovery authority (who may complete restoration, to what state, without further approval) and its stop conditions (P-5).
- **No durable manifest or runbook.** The manifest lives only in local scratch under the executing Actor; if that Actor is lost, or scratch is swept, recovery depends on an unpublished file. The manifest's **path list and hashes** must be published in the EX report **before the first workspace act**, so a different Actor - or the Owner - can verify and restore without the original Actor (P-5).
- **`index.lock` undefined.** An interrupted command can leave `.git/index.lock`, after which every git command fails. The runbook must define: verify no live git process holds the lock (process list, not guesswork), then remove the stale lock, and record the act.
- **Normal cleanup versus exceptional recovery.** Deleting `.temp/<run>` is cleanup; restoring tracked content and the entry state is **authorised recovery**, distinct from cleanup, and must never be treated as "tidying".
- **Disk exhaustion / restart.** 145.6 GB free against a 32 MiB pack and a build target of a few GB makes exhaustion unlikely; a stated abort threshold on free space is adequate. `.temp` is on disk and survives a restart, but absolute paths must be recorded.
- **Monitoring.** A separate heartbeat process is **not necessary** for a window of this length and adds moving parts. Timestamped checkpoints (before restore, after each checkout, after each build, before return, after return, after verification) make an interruption detectable by the next reader, and that is sufficient.

## 12. RC-9 - Frozen global diagnostic budget: **NOT ADDRESSED** (condition P-4)

Section 6 says nothing about the 45-minute **global** cap, and that silence is a defect: the reconciliation **is preparation**, and T0 is the first preparation command. Two facts make feasibility answerable rather than speculative:

- **Switching is cheap in bytes:** `b0541a2 ↔ cbfc2ffe` is 324 paths / 29.08 MB written each way, and the candidate switch is **2 files**. On this host (NTFS, 32 MiB pack, no long paths, no symlinks) that is seconds, not minutes - but it is **unmeasured** and must be measured, not assumed.
- **Build time on Windows is unmeasured** for this workspace; the host cannot even link today (no MSVC linker/SDK). The dominant costs are two `cargo build -p solo-cli --tests --locked` runs, up to 40 single-test repetitions, elevated ETW capture, and the return plus restoration.

**Required (P-4):** state that manifest capture, the restore and the first checkout **start the clock**; that the candidate switch is near-free while the builds dominate; that a projection be recorded at **T+5** and **T+25**, and that if the projection exceeds **T+38 the repetitions are reduced** within the frozen 20/20 maxima - never the cap extended, never a third build; and that the **return checkout, re-application of the deletions and full verification are mandatory** and occur **after the diagnostic clock stops**, as a workspace-preservation act, with any overrun disclosed. The frozen cap must not be read as permission to leave the workspace unrestored: an unrestored workspace is a containment failure, not a budget saving.

**The 5-minute reserve (T+40 to T+45)** is sufficient for a **successful** run (return checkout of a 146-file tree, deletion of five files, hashing ~153 files, ref and index checks) but is **not** a safe place to begin restoration while any diagnostic process is still live. The return must therefore start no later than T+40, must be executed regardless of cap state, and the diagnostic must stop well before it (the T+38 cutoff already provides that). If EP concludes the window cannot fit even with reduced repetitions, that is a design change to route, not a cap extension.

## 13. RC-10 - Residual risks and independence

Grouped by what can remove them. **No risk in group D** - nothing prevents readiness once group A is adopted.

**A. Removable by precise procedure (adopt P/E conditions):** the untracked-set under-enumeration; the missing raw index identity; the invisible ignored tree; the missing per-file tracked-byte map; the undefined recovery authority and unpublished manifest; the unstated clock interaction; the unstated fetch/pull prohibition; the unstated `--locked`/`CARGO_TARGET_DIR` invariants; the unstated mid-window absence of `.docs`/`.seaop`; the per-checkout collision gate.

**B. Requiring additional evidence inside the run:** the Windows build durations (unmeasured - no linker on the host today); whether the test binary or the test itself writes anywhere inside the repository (only an `--ignored` diff plus a full-tree file inventory can answer it); whether the two builds reuse or rebuild the exercised test target when the sources are byte-identical (record the per-phase binary hashes); whether ETW can supply the lifecycle evidence COND-D needs (separate approval, unchanged); whether any background process touches the workspace during the window (process inventory before T0 and before return).

**C. Requiring explicit Owner acceptance:** (i) that the worktree temporarily loses `.docs`/`.seaop` and runs on the subjects' product-era `AGENTS.md`; (ii) that the raw `.git/index` is restored byte-for-byte, **or** that logical-only index equivalence plus the `git ls-files -s` digest is accepted instead; (iii) that the seven untracked files are preserved exactly and **not** reconciled; (iv) that the pre-existing ignored `target/` is outside the preservation scope but must remain unmodified; (v) the recovery authority delegation; (vi) that a mandatory post-cap restoration may run outside the 45-minute diagnostic clock; (vii) that the local `seaop/communication` branch stays 47 behind origin and must not be synchronised.

**D. Preventing readiness:** **none**, provided group A is adopted before the Owner decision.

**Additional material risks worth naming explicitly, with the review's own observations:**

- `core.autocrlf=true` on the host, with an entry-tree `.gitattributes` **blob different from both subjects** (`027359ec…` vs `d6b9c9ff…`). Restored worktree bytes can therefore differ from committed blob bytes for text files not pinned by `eol=`, and the five deletions are `eol=lf`-pinned so they are safe - but the ~249 rewritten files are only safe if the return checkout is performed with the entry tree's attributes in effect, which it is, and only **provable** by E-8.
- **Raw versus filtered hashing.** Any manifest digest taken with `git hash-object --path` measures *filtered* bytes, not on-disk bytes. The manifest must record **raw file SHA-256** for the untracked files and **raw file SHA-256** for the tracked worktree map, and keep blob ids separately. The proposal says "SHA-256 of the on-disk bytes" for the untracked files, which is correct; it says nothing about the tracked map.
- **Local branch divergence.** `seaop/communication` is 47 behind, `main` 1 behind; 33 local branches and 36 remote refs. A checkout must not touch any of them, and the ref snapshot must prove it.
- **Concurrent Actor or user activity.** The permanent root is a live working directory; the 47 commits ahead on origin show another stream is actively publishing. A concurrent Actor writing into this checkout during the window would corrupt both the diagnostic and the entry state. The window must record that no other Actor run is authorised on this root at the same time, and must treat any unexpected status line as a stop.
- **Entry-state drift between this review and the window.** This review's hashes (`05bdcc99…`, `2b326048…`, 7 untracked files, 5 deletions) are a **snapshot at 2026-12-22**. E-1 re-derives them at the window and aborts on drift.
- **Windows filesystem semantics.** Case-insensitivity and `core.ignorecase=true` are real constraints, but the trees contain no case duplicates and no symlinks; path length is safe. `core.protectNTFS` default protection is in force (no reserved names in the trees).
- **Build artefacts outside `CARGO_TARGET_DIR`.** The only known sink is the pre-existing `target/`; a stray `cargo` without the variable is the whole risk, and P-3/E-5 close it.
- **Recovery-manifest integrity.** The manifest must hash **itself** (or be published with its own SHA-256 in the EX report) so a tampered or truncated manifest is detectable; otherwise the recovery evidence is only as trustworthy as an unverified local file.
- **Restoration failure / host interruption.** Both are handled by the runbook plus a mandatory stop-and-route rule: **any** verification mismatch stops the run and returns to the Owner; it is never "fixed" by more switching (the proposal already says this correctly and it is preserved verbatim in the decision wording).

## 14. Consolidated mandatory corrections

### 14.1 Pre-decision conditions - must appear in the amended section 6 **and** in the Owner decision wording

**P-1 - Untracked-set enumeration (affects 6.1, 6.3(4), 6.4(5), 6.7(A)).** Replace every literal "six untracked files" with: "every untracked file present at manifest capture, enumerated individually by path with a byte copy and a raw-file SHA-256; the manifest is regenerated at capture time and its own SHA-256 recorded". Record the current instance as **seven** (section 3) and require the count to be re-derived, not remembered. **Actor:** EP. **Evidence:** amended text. **Re-review:** yes. **Blocks Owner decision:** yes.

**P-2 - Raw index identity (affects 6.3(2), 6.4(5) and the 6.4 verification).** Add: preserve a **byte copy of `.git/index`** and its SHA-256 (now `05bdcc99…`); after the final checkout restore those bytes **as the last workspace act** and verify the hash before any index-refreshing command; keep the `git ls-files -s` canonical digest (`2b326048…`) as the logical check; add a `git for-each-ref` snapshot so every ref, remote-tracking included, is proved unchanged. Alternatively the **Owner** may record that logical-only index equivalence is accepted - but that concession must be the Owner's, not EP's. **Actor:** EP (text), Owner (if conceding). **Evidence:** amended text; decision wording. **Re-review:** yes. **Blocks Owner decision:** yes.

**P-3 - Ignored-state preservation and containment (affects the 6.4 containment and verification clauses).** Add: record the pre-existing ignored artefacts (`target/`: 680 files, 138,640,769 bytes, inventory with sizes and SHA-256; `.temp/` state) as an **untouched** set; require `CARGO_TARGET_DIR` on **every** cargo invocation including children; verify `target/` unmodified after the window; verify with `git --no-optional-locks status --ignored` **and** inventory comparison; require rust-analyzer/editor build activity to be stopped and no live `cargo`/`rustc` process before T0. **Actor:** EP. **Evidence:** amended text plus the pre-window inventory published in the EX report. **Re-review:** yes. **Blocks Owner decision:** yes (scope of preservation).

**P-4 - Clock interaction (affects 6.4/6.5; new clause).** Add: the window's preparation starts the diagnostic clock (T0 = first preparation command); switching is cheap by evidence but build time is unmeasured; record projections at **T+5** and **T+25**; reduce repetitions (never extend the cap, never a third build) if the projection exceeds T+38; and the **return, restoration and verification are mandatory, run after the diagnostic clock stops, and are never skipped because the cap was reached**. **Actor:** EP. **Evidence:** amended text. **Re-review:** yes. **Blocks Owner decision:** yes.

**P-5 - Recovery authority and durable manifest (affects 6.5).** Add: the Owner delegates **recovery authority** (who may restore the entry state after an interruption, without a further approval, and its stop conditions); the manifest's **path list and hashes are published in the EX report before the first workspace act**; a **written recovery runbook** is published with it (return checkout, re-apply the five deletions, stale-`index.lock` handling, verification); normal cleanup and exceptional recovery are distinguished. **Actor:** EP (text), Owner (delegation). **Evidence:** amended text, runbook, decision wording. **Re-review:** yes. **Blocks Owner decision:** yes.

**P-6 - Explicit prohibitions (affects 6.4).** Add verbatim: no `git fetch`, `pull`, `remote update`, `merge`, `rebase`, `cherry-pick`, `git switch -C`, `git branch -f`; no reflog-writing operation; no forced operation of any kind; no branch movement; no ref creation or deletion; `git restore` limited to the five named paths; the re-applied deletions limited to those same five paths; and `refs/heads/seaop/communication` must still be `b0541a2…` afterwards, **not** advanced to origin. **Actor:** EP. **Evidence:** amended text. **Re-review:** not required if the supplied text is adopted verbatim. **Blocks Owner decision:** yes.

**P-7 - Separate EP EX authorisation for the window (affects the 6.4 preamble and 6.7).** State that the Owner's route-A approval plus this review's acceptance is **not** an execution authority: a **separate EP EX authorisation** must name the workspace, both subjects, the published manifest and its SHA-256, the window bounds and the clock rule, and may issue only after the Owner decision. **Actor:** EP. **Evidence:** amended text. **Re-review:** no (text adoption). **Blocks Owner decision:** yes (the wording must not imply that approval alone authorises execution).

### 14.2 Execution-time preconditions - must be evidenced during the run

| ID | Precondition | Evidence required |
|---|---|---|
| **E-1** | Re-derive the entry state and abort on drift from this review's snapshot: `HEAD` `b0541a2…`, branch `seaop/communication`, 0 ahead / 47 behind, index `05bdcc99…`, `ls-files -s` `2b326048…`, exactly the five deletions with the section 3 blob ids, exactly the untracked files then present | Manifest file plus its own SHA-256 in the EX report, published **before** the first workspace act |
| **E-2** | Host readiness: one worktree; no `.git/index.lock`; no live `git`/`cargo`/`rustc`/rust-analyzer process; free disk above a stated threshold (145.6 GB observed) | Timestamped process list, worktree list, disk reading |
| **E-3** | Configuration snapshot unchanged: `core.autocrlf=true`, `core.ignorecase=true`, `core.symlinks=false`, `core.longpaths` unset, no custom filter drivers | `git config --list --show-origin` capture before and after |
| **E-4** | Before **each** checkout: compute the target-vs-current name set and assert no target path equals, prefixes or case-folds onto any untracked or ignored path; abort on any conflict. After each: `git rev-parse HEAD` equals the subject and `git --no-optional-locks status --porcelain` equals the expected text | Captured output per checkout |
| **E-5** | Containment: `CARGO_TARGET_DIR` on every invocation and inherited by children; `--locked` on every cargo command; per-phase SHA-256 of `solo-cli.exe` and the test binary immediately after each build and again after the phase; `target/` inventory unchanged; no rust-analyzer/cargo activity | Build transcripts, binary hashes, target inventory diff |
| **E-6** | Restoration: return to `b0541a2`, re-apply the five deletions, restore the preserved `.git/index` bytes **last**, then the ordered verification of RC-7 (refs, worktree, status text, `ls-files -s`, per-file untracked hashes, per-file tracked hashes, ignored state, no residue) | Full verification transcript with each comparison and result |
| **E-7** | Stop-and-route rule: **any** mismatch stops the run, is reported to the Owner, and is not "fixed" by further switching; a failed checkout, a stale lock or an unexpected status line is a stop | Stop record naming the exact mismatch |
| **E-8** | Byte-exactness of the tracked worktree: SHA-256 of **every** tracked worktree file (146) before the window and after restoration, compared path by path | Two maps plus the comparison result |

## 15. Preserved authority and attempt accounting

Nothing below was created, waived, retired, reset or moved by this review. All of it is carried forward unchanged:

- **C-1** DISCHARGED on the independent REV confirmation (`80d01e8c…`; EC-1..EC-6 confirmed, EC-7 issued) and **consumed**; it satisfied neither C-2 nor C-3.
- **C-2 and C-3** remain **outstanding and unauthorised**; both still require a build-capable Windows host and a lawful workspace.
- **M1-02** technical criteria satisfied in substance; **integration hold** in force; **technical attempt 3 unspent**.
- **S51 diagnostic attempt 1 unspent**; readiness attempt 1 complete.
- **N102** remains an **unresolved, unproven** risk; non-reproduction is not resolution.
- All **seven binding AC4 conditions** (plan section 4.9) preserved verbatim and unrelaxed.
- Historical **M1-08 closure** preserved as a bounded investigation, never a fault resolution.
- **NF-05** open GAP; **F1-F6** and the scanner-currency obligation; **D-PIN-01 / S50** `record_revision 5` with its pre-existing revision-field discrepancy (recorded, not modified); **D-1** workspace authority; the model-framework governance matter; Owner-reserved **D-Target** and release.
- **`N102-INSTALL-01-EX` r1** remains **PREPARED - NOT AUTHORISED**; **`N102-DIAG-01-EX` r3** and its handoff remain **PREPARED - NOT AUTHORISED / NOT ISSUED**. Installation component identifiers remain **unverified**, the export arrangement remains **REFUSED** and is not re-proposed here under any name.
- Register remains at **38** orders; S51 stays `record_revision 4`, `status blocked`, `actor REV` until EP consumes this report and moves it lawfully.

## 16. Independent re-review requirement

**One targeted independent re-review is required before the Owner decides**, scoped strictly to: the amended section 6 **6.3/6.4/6.5/6.7** text, the P-1 to P-7 wording, and the Owner decision text in section 17. It need not re-open RC-2, RC-3, RC-4 or RC-6 (already dispositioned satisfactory here) nor re-verify the subject identities (pinned and verified). Its purpose is narrow and mechanical: confirm the count-agnostic enumeration, the raw-index restoration placement, the ignored-state verification, the clock clause, the recovery authority and the prohibition list are present **exactly**, with no new prohibited operation introduced by the edits.

**E-1 to E-8 are execution-time evidence and are not part of that re-review**; they are verified by the executing Actor and by the independent outcome review of the window. Reviewing the design a third time cannot substitute for the run's own evidence, and this review does not ask for it.

## 17. Exact recommended Owner decision wording

The Owner should record **one** of the three routes verbatim. Route A is the only one this review supports as READY WITH CONDITIONS; B and C remain lawful Owner choices. **Recording any route here is the Owner's act, not this review's recommendation to skip the re-review in section 16.**

### Route A - approve the independently reviewed controlled reconciliation arrangement (recommended, subject to section 16)

> **Owner decision - controlled reconciliation of the permanent checkout for `N102-DIAG-01` (S51), route A.**
>
> I authorise **controlled reconciliation of the permanent workspace** `C:\Users\Sean\Documents\Provelopment\00.foundation-solo` (branch `seaop/communication`, `HEAD` `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844`), for the **bounded window** defined below, for the sole purpose of materialising baseline `solo-wo-118-avif-v4-r01@cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (tree `6ba6d6b5447624e006340540ff59856074e23fe5`) and candidate `solo-wo-m1-02-r01@1f33e5fc330a5cb8818425b3394a88c3036fbae3` (tree `b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a`) on this host.
>
> **Permitted operations, and nothing else:** (1) capture the preservation manifest; (2) `git restore --` of exactly the five named tracked deletions; (3) `git checkout --detach <subject>` at each of the two subjects, serially, baseline first; (4) `git checkout seaop/communication` to return; (5) re-application of the same five deletions by deleting exactly those five paths; (6) restoration of the preserved `.git/index` bytes as the final workspace act; (7) verification; (8) removal of authorised run-owned scratch.
>
> **Prohibited:** `git reset` in any mode, `git clean`, `git stash`, `git rm`, any forced checkout or forced push, any branch movement, any ref creation or deletion, `git fetch`, `git pull`, `git remote update`, `git merge`, `git rebase`, `git cherry-pick`, `git switch -C`, `git branch -f`, any reflog-writing operation, deletion of any untracked file, and any clone, worktree, alternate source root or source export. `refs/heads/seaop/communication` must still be `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844` (47 behind origin) when the window closes, and must not be synchronised.
>
> **Preservation manifest (published in the execution report before the first workspace act, with its own SHA-256):** the entry `git status --porcelain=v1 --branch` text; `HEAD` and the branch; a `git for-each-ref` snapshot of every local and remote-tracking ref; `git worktree list`; the canonical `git ls-files -s` digest; a byte copy of `.git/index` with its SHA-256; for each of the five tracked deletions its blob id and a byte copy; for **every untracked file present at capture time** (seven today: six under `.docs/reports/` including `.docs/reports/S14/rev-m1-02-confirm-01/execution-report.md`, plus `.docs/state/streams/S14.yaml`) a byte copy and a raw-file SHA-256; the pre-existing ignored `target/` inventory (680 files, 138,640,769 bytes) and `.temp/` state; and a raw SHA-256 map of every tracked worktree file.
>
> **Restoration requirements:** the entry state must be re-established exactly - the five deletions re-applied, every untracked file byte-identical, every tracked worktree file byte-identical, the `.git/index` bytes restored and hash-verified, `git ls-files -s` digest identical, `HEAD` and branch unchanged, all refs unchanged, one worktree, `target/` unmodified, and no residual artefact outside `.temp/`. **Any mismatch stops the work and returns to me; it is not corrected by further switching**, and the workspace is never left detached or unrestored.
>
> **Frozen diagnostic budget (unchanged, not enlarged):** 20 baseline + 20 candidate repetitions maximum, 40 total; one build per subject, two maximum; a 45-minute **global** wall clock with **T0 = the first preparation command**, no new repetition after T+38, in-flight termination by T+40, T+40 to T+45 reserved for cleanup; zero additional expenditure; no concurrent full-workspace build; no automatic retry. Manifest capture, restoration and the first checkout fall **inside** the clock; the mandatory return checkout, restoration and verification follow the diagnostic stop and are executed **even if the cap is reached**, with any overrun disclosed. If the projection at T+5 or T+25 exceeds T+38, repetitions are reduced within the frozen maxima and the cap is **not** extended.
>
> **Recovery authority:** if the window is interrupted for any reason (process loss, restart, disk exhaustion, stale `index.lock`, failed checkout), EP is authorised to restore the entry state using the published manifest and runbook **without a further approval** - return to `b0541a2`, re-apply the five deletions, restore the index bytes, verify, and report - and must stop and report if the entry state cannot be proven. This authority covers restoration only; it authorises no diagnostic work.
>
> **Independent review conditions:** the independent REV readiness review of this arrangement must be **completed and accepted** (targeted re-review of the amended wording per that review's section 16) **before** any workspace act, and the window's outcome must be independently reviewed against the manifest.
>
> **Separate EP execution authorisation:** my approval is a precondition, **not** an execution authority. A **separate EP EX authorisation** must name this workspace, both subjects, the published manifest and its SHA-256, the window bounds, the host and the frozen budget, and EP must issue it only after the independent review is accepted. No installation, no software provisioning and no diagnostic execution is authorised by this decision; `N102-DIAG-01` remains PREPARED - NOT AUTHORISED until every other condition is discharged.

### Route B - authorise a different lawful arrangement

> **Owner decision - route B.** I do **not** approve the controlled reconciliation of the permanent checkout. I authorise the following different arrangement instead: `<the Owner names it - for example a separately identified build host, or a specific one-off exception of the Owner's own definition>`, with these containment and cleanup terms: `<Owner's terms>`. The refused temporary Git archive export arrangement is **not** revived by this decision, and COND-E remains blocked until the arrangement I name is specified, independently reviewed and separately authorised by EP.

### Route C - refuse all workspace routes and retain the diagnostic hold

> **Owner decision - route C.** I refuse all workspace routes for `N102-DIAG-01`. COND-E remains blocked. The diagnostic is not executed, `N102-DIAG-01` remains PREPARED - NOT AUTHORISED with diagnostic attempt 1 unspent, **C-3 stays unreachable**, **N102 remains an open, unproven risk**, and M1-02 stays held against integration. No reconciliation, checkout switching, restoration or workspace alteration is authorised now or by inference.

## 18. Related findings returned to EP (not resolved by this review)

These are recorded exactly as the dispatch directs and are **outside** this review's scope; I neither resolved them nor acted on them.

**Finding A - official Microsoft component identifiers remain unverified.** EP should retrieve the exact relevant official component-catalogue sections (or an authoritative Microsoft component directory) in a form that avoids the previous truncation, and quote the workload, MSVC v143 x64/x86 and Windows 11 SDK identifier strings. **No installer was downloaded and no installation research was performed during this workspace-only review**, as the dispatch requires.

**Finding B - the S51 `next_action` appears to require build-capable-host approval before installation authorisation, although installation is a precondition of capability.** EP must distinguish, in one place: (1) the existing **conditional** Owner installation approval; (2) **installation prerequisite verification** (identifier strings, installer authenticity, licence reading); (3) the **separate installation authorisation**; (4) **installation execution** and its evidence; (5) **post-installation capability evidence** (the eight non-building checks); (6) the **final diagnostic host determination**; (7) the **separate diagnostic authorisation**. The current ordering risk is circular - capability cannot be evidenced before installation, yet the host is authorised "after capability".

**Finding C - the existing conditional host approval must not be ignored or re-requested without cause.** The Owner has already conditionally approved the permanent Windows machine as the intended diagnostic host (subject to verified native build and capture capability) at r25. EP should not present this as a fresh open decision; it should state precisely which limb remains genuinely outstanding (capability evidence and installation authorisation), so the Owner is not asked twice for the same decision.

## 19. Publication, workspace preservation and hygiene

- **Permanent workspace preserved.** `HEAD` remained `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844` on branch `seaop/communication`; the normal index was never used for publication and was not refreshed (all status reads used `--no-optional-locks`); the five pre-existing deletions and the seven pre-existing untracked files were **not touched**; no checkout, `git restore`, stash, reset, clean, clone, worktree, export or reconciliation occurred; `target/` was not written.
- **Report authored in run-owned scratch, not in the worktree.** The report was written under `.temp/solo-rev-n102-ctrl-recon-01/stage/` and published from there, so the permanent working tree gained **no** file and the entry inventory is unchanged by this run (still 5 deletions, 7 untracked files).
- **Publication mechanics.** An **isolated `GIT_INDEX_FILE`** under the run scratch was seeded from `61863a7` with `git read-tree`, the report blob was inserted with `git update-index --add --cacheinfo`, a tree and commit were built with parent `61863a7`, and the commit was pushed **non-forced** to `refs/heads/seaop/communication`. The variable was unset afterwards. No local branch, `HEAD` or other ref was moved; the push was addressed so that no local ref had to move. **No direct API publication was used.** The exact publication SHA and the remote readback are reported in the Owner return, because a file cannot attest its own publication.
- **Hygiene.** The report is UTF-8 without BOM, LF-only and newline-terminated, matching `.gitattributes`. Run-owned scratch (`docs/`, `manifest/`, `stage/`, `lsfiles-s.txt`, the isolated index) is removed before return with its absence verified; no system-temp use occurred and no unrelated file was touched. All scratch writes used absolute paths resolved and printed before the first write.

## 20. Next route and executable next-Actor prompt

**Route: return to EP.** This review authorises nothing downstream. EP should: (1) amend section 6 and the decision wording with **P-1 to P-7**; (2) commission the **targeted independent re-review** of section 16; (3) only then place **route A** (or B/C) before the Owner; and (4) record the three findings in section 18. EP must not treat this disposition as approval, must not issue the window authorisation before the Owner decision and the accepted re-review, and must not weaken any condition. **Nothing may be executed on the strength of this report.**

### 20.1 Executable next-Actor prompt to EP (Owner copy-paste; render privately)

```
ROLE: EP | ACTION: consume the REV readiness disposition on the controlled reconciliation proposal (READY WITH CONDITIONS), amend section 6 and the Owner decision wording with P-1..P-7, and commission the targeted independent re-review | STREAM: S51
REPO: https://github.com/provelopment/provelopment-foundation-solo | MODE: local-only documentation and planning | LOCAL: <exact private permanent root in private dispatch>
COMM: seaop/communication@<the REV publication SHA reported in its Owner return> | CODE: no candidate; baseline cbfc2ffe1162bb8c079b7e5c1478e08b9f079975 / candidate 1f33e5fc330a5cb8818425b3394a88c3036fbae3
READ: AGENTS.md; .seaop/roles/ep.md; .seaop/procedures/ep.md; .docs/assignments/N102-CTRL-RECON-01-REV-READY.md; .docs/reports/S51/rev-n102-ctrl-recon-01-ready/execution-report.md (RC-1..RC-10, P-1..P-7, E-1..E-8, section 17 wording)
SKILLS: .seaop/skills/git-github/SKILL.md; .seaop/skills/model-allocation/SKILL.md; .seaop/skills/project-planning/SKILL.md; .seaop/skills/review-assurance/SKILL.md
MODEL: EP planning capability / deepseek-v4.1-flash / single planning phase
ASSIGNMENT: (EP issues the re-review assignment) | REPORT: .docs/reports/S51/ep-<run>/execution-report.md
Do: verify the REV publication at your own entry; amend the proposal's section 6 (6.1 untracked count -> count-agnostic; 6.3 add raw .git/index preservation, ignored-state inventory, per-file tracked map, published manifest and runbook, scratch inside .temp/ per G05; 6.4 add the fetch/pull/merge prohibition and the branch-still-at-b0541a2 assertion, the clock clause, the per-checkout collision gate; 6.5 add recovery authority; 6.7 restate in the corrected terms); record findings A, B and C; commission ONE targeted independent re-review limited to the amended wording and the Owner decision text; publish by local Git with an isolated GIT_INDEX_FILE; return to the Owner only after the re-review is accepted. Do not reconcile, switch checkout, restore files, build, test, scan, dispatch CI, install anything, reproduce N102, or move any attempt. Apply G08; no paid processing or deployment.
```

## 21. Limitations of this review, stated plainly

- **Observed:** every hash, path, blob id, tree id, ref, count, size and configuration value in sections 1-4 was read from this repository with read-only commands during this session. Where the proposal asserted a fact, I re-derived it; where I could not, I said so.
- **Not established:** Windows build durations, ETW capture capability, and whether the test or its worker writes anywhere inside the repository. These are **pending** and belong to the run's own evidence (group B of RC-10); I did not measure them and claim no value for them.
- **Not run, and no credit claimed:** no checkout, switch, restore, stash, reset, clean, clone, worktree, export, reconciliation, build, test, lint, scan, CI dispatch, N102 reproduction, diagnostic execution, ETW session, installation or installer download. No gate credit is issued and no verification gap is closed.
- **Deliberate restraint:** I did **not** create the recovery manifest, did **not** copy the deleted or untracked bytes, and did **not** hash the untracked files - the assignment forbids preparing the manifest, and a review that builds the artefact it is reviewing would contaminate the very state it must leave untouched.
- **Model observability:** not observable, as disclosed in the header; no attestation is invented.
- **Scope limits:** I reviewed **this** proposal and did not substitute a preferred design. P-1 to P-7 are the minimum amendments needed to make it complete, not a redesign.

---

*End of report. Disposition: **READY WITH CONDITIONS**. The design is lawfully scoped, uses no prohibited operation, is reversible in principle and correctly states the missing Owner authority; it is not executable as written because the preservation manifest under-enumerates the protected files (7 untracked, not 6), omits raw index identity and the ignored build tree, cannot prove byte-exact restoration, has no recovery authority or published manifest, and is silent on the frozen 45-minute global clock. P-1 to P-7 must be adopted before the Owner decides; E-1 to E-8 must be evidenced in the run; one targeted independent re-review of the amended wording is required. Nothing was executed, no attempt moved, no obligation waived, and actual reconciliation remains NOT AUTHORISED and Owner-reserved.*

