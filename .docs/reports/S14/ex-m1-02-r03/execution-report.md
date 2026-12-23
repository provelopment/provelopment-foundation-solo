# Execution report — EX M1-02 technical attempt 3 (re-founded candidate) — S14

<!-- role: EX | stream: S14 | assignment: .docs/assignments/M1-02-EX.md r3 AUTHORISED | handoff: .docs/handoffs/HO-M1-02-EX.md r4 | attempt: 3 of 3 | alias: solo-ex-m1-02-r03 | mode: local-only, test-only -->

## 0. Outcome, stated plainly

**Submitted for independent review. Not accepted. Not integrated. Not closed.**

The re-founding this order exists to perform **succeeded exactly**: a fresh candidate on the authorised
integrated tip carries precisely the two accepted test files, byte-identically, with a single parent, and its
later integration can be a lawful fast-forward.

Two of the three carried conditions are satisfied at this candidate and one verification limb is **not**:

- **`C-2` — SATISFIED for this candidate, by the permitted per-host per-target route.** Each of the four named
  items (`publication_artefact_payload_framing`, `publication_artefact_framing`, `--lib`, `governed_v2_package`)
  is evidenced **individually, on each host**, from that target's own executed `Running` line and its own
  `test result:` line with exact counts. Aggregated workspace totals are not used anywhere for those items
  (§3).
- **`C-3` — SATISFIED.** The unchanged two-host `workflow_dispatch` at the exact candidate **actually executed**
  Windows steps **59, 61, 63, 64 and 66**, all `success`, with both mandatory N102 gates (steps 56 and 57)
  unedited, fail-closed and passing (§4). No step was reordered, skipped, weakened, filtered or made
  `continue-on-error`.
- **The complete two-host gate set — NOT SATISFIED.** The Windows job passed in full (41 success, 0 failure),
  but the **Ubuntu job failed at step 17** `Test (workspace, all targets, locked)`: the pre-existing test
  `n093_01_the_real_parent_terminates_its_owned_group_and_observes_the_descendant` refused with
  `MEDIA_HOST_PROBE_REFUSED: HOST_DESCENDANT_UNVERIFIED`. The candidate's own two targets passed on both hosts;
  the failing test and the media-worker production path are blob-identical to the base and outside this
  candidate's two-path delta. **No retry, rerun or reproduction was performed** and the failure is **not**
  recorded as a pass or as a flake (§5).

Consequences follow, and none of them is mine to draw: whether this submission is accepted, whether the Ubuntu
failure requires its own bounded order, and whether the mandatory N102 risk must be re-examined under §4.9
condition 5 are **EP's determinations**. `NF-05` remains an open GAP and is **never** a pass. Technical
attempt 3 of 3 is **consumed** by this construction and submission (§11).

## 1. Run identity, authority, entry validation and independence

- **Role / class / stream / attempt:** EX, Standard implementation order, M1-02, stream **S14**, **technical
  attempt 3 of 3** of the same objective. The counter is **not** reset and the objective is **not** renamed.
- **Authority:** `.docs/assignments/M1-02-EX.md` **r3 AUTHORISED**, `.docs/handoffs/HO-M1-02-EX.md` **r4**,
  `.docs/execution-plan.md` **r42 §4.31**, `.docs/state/streams/S14.yaml` `record_revision: 13`. The receiving
  role matches the assignment.
- **Mode:** `local-only`, **test-only**. No production delta of any kind.
- **Model route (G09 disclosure):** the dispatch declares `MODEL RECOMENDED: deepseek-v4.1-flash`. The model,
  provider, catalogue tag, entitlement and credit state **actually serving this session are not observable
  from inside the run and are not claimed**. No provider fallback, switch, overage or paid processing occurred.
- **Environment:** Microsoft Windows NT 10.0.26300.0; PowerShell 7.7.1; Git 2.56.0.windows.3; `gh` 2.x with an
  existing `repo`/`workflow`-scoped credential. Single run phase plus one CI observation phase.
- **Independence:** this session is distinct from the EP session that issued the order and from the REV session
  that adjudicated attempt 2. Nothing reviewed here is my own adjudication, and I accept none of it.

### 1.1 Entry validation (observed; evidence `evidence/entry-and-integrity.txt`)

| Item | Required | Observed |
|---|---|---|
| Repository / worktree | one permanent root, one worktree | exact; no clone, worktree or alternate root |
| Pinned communication reference | `seaop/communication@f3ff66c80d4ac4ee7009c9de6e1c56d16d1bf4e6` | exact at the remote; the live tip had not drifted |
| Working tree | clean, normal index | `git status --porcelain=v1` = **0 entries**; ignored `.temp/` and `target/` only |
| Framework manifest | `0.9-pilot`, 32 entries | **32/32 match** over raw Git bytes **and** disk bytes; 0 mismatches |
| Report slot | new and exclusive | `.docs/reports/S14/ex-m1-02-r03/` **absent** at entry |
| Base and target | `2e6443950d597468e919ecf8c7cc17a8c82e70cd` | exact; tree `0280c0683ce04c3c4f91fe2d35573eafe17332da`; **single parent** `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` |
| Candidate branch | `solo-wo-m1-02-r03`, not created | **absent** locally and remotely before this run |
| Preserved candidate | `solo-wo-m1-02-r01@1f33e5fc…` unmoved | exact; **not** rewritten, rebased, amended or force-integrated |
| `main` | Owner-reserved, read-only | `7b36b2495cc4f4132caf25705f8d8be5d03d2611`; untouched |
| Four-path line-ending correction | still corrected, no attribute exception | `.git/info/attributes` **absent**; all four paths byte-identical to their published blobs, 0 CR bytes |
| Host capability | build-capable or not, stated honestly | **not** build-capable: no `cargo`/`rustc`/`link` on PATH and no MSVC toolset |

A manifest match proves neither authority nor readiness; it is an integrity check only. The sibling-line
relationship was re-derived here rather than inherited: `git merge-base 2e64439… 1f33e5fc…` =
`cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`, and neither commit is an ancestor of the other.

## 2. The re-founding — exact boundary (evidence `evidence/candidate-construction-and-publication.txt`)

**This is reconstruction, not re-authoring.** The two blob objects were already present in the local object
store (from the preserved candidate) and were referenced **directly** through an isolated index; no byte of
either file was authored, edited, reformatted or re-hashed in this run.

| Property | Required by the order | Observed at this candidate |
|---|---|---|
| Candidate commit | new, on `solo-wo-m1-02-r03` only, from `2e64439…` | `14c7670c3b1206454e0c342d86000dd5be6b1303` |
| Candidate tree | not prescribed; must contain exactly the two additions | `2ab7c2003e3f8b6aedb4620d818823af0fac9608` |
| Parent count / parent | **exactly one**, equal to `2e64439…` | exactly one: `2e6443950d597468e919ecf8c7cc17a8c82e70cd` |
| Ancestry | base is an ancestor, so a later integration can fast-forward | `git merge-base --is-ancestor 2e64439… 14c7670c…` **exit 0** |
| `A crates/solo-adapters/tests/publication_artefact_framing.rs` | blob `4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3`, 1,313 insertions | **exact** (55,680 bytes; 1,313 LF; 0 CR; SHA-256 `f35ac23000fe…a1647`) |
| `A crates/solo-cli/tests/publication_artefact_payload_framing.rs` | blob `236c19f7fa35385a597a5604af5392beb9598ced`, 1,028 insertions | **exact** (43,112 bytes; 1,028 LF; 0 CR; SHA-256 `4108354bc641…823b5`) |
| Inventory | 2 files, 2,341 insertions, **0 modifications, 0 deletions**, no third path | `git diff --name-status` = exactly the two `A` rows; `--stat` = `2 files changed, 2341 insertions(+)`; `--numstat` = `1313 0` and `1028 0` |

Both required paths were **absent at the base** (`git cat-file -e` failed for each), so nothing was overwritten
and no pre-existing content was replaced. Because the diff is two additions and nothing else, every preserved
identity is unchanged by construction and was also re-resolved at the candidate:
workflow `8933fb2f1e0363962b62d49339e501428059439a`; `publication_artefact.rs`
`5748f8590bbe86350ca7d6e46da0558bb905b6ec` (**zero production delta**); `governed_v2_package.rs`
`0e112f42129f9772ebbd635a1f27662fa8a4bd48`; `Cargo.lock` `77f2164531b3234d73ea5f7759e8600a60f66068`;
`media_worker_host_smoke.rs` `f1b488181f424a0225e0981d2c83df8224a753d7`.

**Publication of the candidate.** Isolated `GIT_INDEX_FILE` under the run scratch, absolute path printed,
asserted distinct from `.git/index`, outside the Git directory, seeded by `read-tree 2e64439…^{tree}`; staged
inventory compared as an **exact path/status list** (not a count); tree and commit validated for existence,
type, exact parent and exact diff; then **one** refspec
`14c7670c3b1206454e0c342d86000dd5be6b1303:refs/heads/solo-wo-m1-02-r03`, printed and form-checked
(no leading colon, no wildcard, no force prefix, exactly one destination), pushed **non-forced**. Output:
`* [new branch] 14c7670c… -> solo-wo-m1-02-r03`; no `- [deleted]`, no forced update, no second destination.
Independent readback (`ls-remote` plus a fetch of the exact ref) resolved the same commit, tree, single parent,
the same two `A` rows and the same two blob identities **from the remote objects**. The push produced **no
workflow run** (the push trigger lists `main` and `solo-wo-118-avif-v4-r01` only), which was verified before
dispatch: the run analysed next was created by explicit `workflow_dispatch`, not by the push.

No tag, pull request, merge, rebase, amend, squash, force, mirror or all-refs push was made. No other reference
was affected. `solo-wo-m1-02-r01` was not touched.


## 3. `C-2` — the four named items, individually, on each host

Run **51352335822**, attempt **1**, `workflow_dispatch`, head
`14c7670c3b1206454e0c342d86000dd5be6b1303`, branch `solo-wo-m1-02-r03`, created `2026-12-23T14:10:06Z`.
Jobs: `verify (ubuntu-24.04)` **158650931243**; `verify (windows-2025)` **158650931805**;
`avif-reference-oracle` **158650934501** `skipped` (push-conditioned; not an M1-02 gate).

Each row below is that target's **own executed** `Running` line and its **own** `test result:` line from the
unchanged workflow step 17 (`Test (workspace, all targets, locked)`), with exact counts. Full extract:
`evidence/ci-51352335822-c2-per-target-evidence.txt`.

| Item | `ubuntu-24.04` | `windows-2025` |
|---|---|---|
| `publication_artefact_payload_framing` | `Running tests/publication_artefact_payload_framing.rs` 14:13:16.395Z → `test result: ok. 2 passed; 0 failed; 0 ignored` 14:13:16.558Z | `Running tests\publication_artefact_payload_framing.rs` 14:13:20.983Z → `test result: ok. 2 passed; 0 failed; 0 ignored` |
| `publication_artefact_framing` | `Running tests/publication_artefact_framing.rs` 14:12:15.150Z → `test result: ok. 6 passed; 0 failed; 0 ignored` 14:12:15.325Z | `Running tests\publication_artefact_framing.rs` 14:12:37.293Z → `test result: ok. 6 passed; 0 failed; 0 ignored` |
| `--lib` (`solo-adapters` lib target) | `Running unittests src/lib.rs (solo_adapters-7bf176ce2f5beec2)` 14:12:01.179Z → `test result: ok. 184 passed; 0 failed; 0 ignored` 14:12:01.946Z | `Running unittests src\lib.rs (solo_adapters-692d0cfac4b70243.exe)` 14:12:25.869Z → `test result: ok. 186 passed; 0 failed; 0 ignored` |
| `governed_v2_package` | `Running tests/governed_v2_package.rs` 14:12:50.071Z → `test result: ok. 75 passed; 0 failed; 0 ignored` 14:12:52.460Z | `Running tests\governed_v2_package.rs` 14:13:00.180Z → `test result: ok. 75 passed; 0 failed; 0 ignored` |

The remaining lib and binary unit targets were executed in the same step and are recorded for completeness,
not as substitutes: `solo-application` lib 15 passed (both hosts), `solo-domain` lib 3 passed (both hosts),
`solo-cli` bin unit tests 8 passed (both hosts).

**Why the CI route was used.** This host is not build-capable (no `cargo`/`rustc` on PATH, no MSVC linker or
Windows SDK), so the verbatim local invocation route the order prefers for `C-2` was **not available**, and no
local `cargo` gate is recorded as run. The order's permitted alternative — each named target evidenced
individually per host from the unchanged free CI run — is therefore the route used, and it is used strictly:
**no aggregated total, bare green job or combined line appears in support of any of the four items.** The
workspace all-targets suite remains the additional authorised gate it always was and is the execution vehicle
here, never a substitute for the per-item evidence.

**Honest limitation.** These records evidence that each named target compiled and ran and passed at the exact
candidate on each host; they are not a per-command `cargo test -p … --test …` invocation with its own exit code
and timestamp, which this host could not produce. `C-2` as written is **not** retrospectively satisfied for
attempt 2 by this run, and this report makes no such claim.


## 4. `C-3` — Windows steps 59/61/63/64/66 actually executed

Evidence: `evidence/ci-51352335822-c3-windows-mandatory-steps.txt` and the authoritative per-step census in
`evidence/ci-51352335822-step-census.txt`.

**Windows job `158650931805` `verify (windows-2025)`: `status=completed`, `conclusion=success`, 41 success,
0 failure, 32 host-inapplicable or oracle skips.** The mandatory downstream steps the condition exists to reach
therefore ran, and their outcomes are:

| Step | Name | Outcome |
|---|---|---|
| 56 | Windows N102 isolation canaries (Windows only) | **success** — `N102 gate: six required canaries executed and passed.` |
| 57 | Windows N102 event-identity repeatability (Windows only, 12 runs) | **success** — `N102 event-identity repeatability: 12/12 consecutive native Windows runs passed.` |
| 59 | Architecture checker on the real checkout (Windows) | **success** |
| 61 | Architecture refusal self-test (Windows) | **success** |
| 63 | Test-failure tripwire (Windows) | **success** (the injected-failure run shows the expected `test result: FAILED` inside the tripwire's own control and the step concludes success, which is the tripwire behaving correctly) |
| 64 | Release build (workspace, locked) | **success** |
| 66 | Release CLI smoke on the built binary (Windows) | **success** |
| 70 | Job summary (Windows) | **success** (reporting) |

**Both mandatory N102 gates are preserved unchanged and fail-closed.** The workflow used is the unchanged
`.github/workflows/rust-verify.yml` at blob `8933fb2f1e0363962b62d49339e501428059439a`, identical at the base and
at the candidate; **no workflow, trigger, filter, order or `continue-on-error` change** was made by this run, and
none was needed. The Linux-side counterparts of Windows-only steps are recorded `skipped` by definition and are
nowhere counted as passes.

**What `C-3` does and does not establish.** It establishes that on this candidate the block is gone and the
Windows mandatory steps execute with the gate set intact. It does **not** establish any N102 resolution claim:
the intermittency remains an open, unproven risk under §4.9 condition 2, and one passing 12/12 repetition inside
one job is evidence about this run only. **No N102 result is inherited or converted into an M1-02 acceptance
fact**; §4.9 condition 5 keeps any observed N102 failure a live reopening trigger.

## 5. The Linux failure — recorded, not explained away

The Ubuntu job `158650931243` `verify (ubuntu-24.04)` is `conclusion=failure`, census **15 success, 57 skipped,
1 failure**. The single failure is step 17 `Test (workspace, all targets, locked)` at
`2026-12-23T14:13:16Z`. Verbatim (evidence `evidence/ci-51352335822-ubuntu-step17-failure.txt`):

```
thread 'n093_01_the_real_parent_terminates_its_owned_group_and_observes_the_descendant' (7934) panicked at
crates/solo-cli/tests/media_worker_host_smoke.rs:1700:5:
assertion `left == right` failed: the group proof must succeed:
stdout="" stderr="error: MEDIA_HOST_PROBE_REFUSED: HOST_DESCENDANT_UNVERIFIED\n"
  left: Some(3)
 right: Some(0)
test result: FAILED. 85 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.92s
```

What is established, and what is not:

- **Established.** The failure is at the exact candidate, in a **pre-existing** test whose file is blob
  `f1b488181f424a0225e0981d2c83df8224a753d7` at both the base and the candidate, in a path this candidate's
  two-path delta does not touch. The candidate's own two targets passed on the **same host in the same step**,
  and the whole Windows job passed. The failure occurred in the Linux `/proc`-descendant observation path —
  the same area `NF-05` already records as a GAP (the cross-mount descendant refusal was never observed
  end-to-end). Because step 17 aborted, the Linux halves of steps 18–71 were `skipped`, so the **two-host gate
  set is incomplete at this candidate** and the verification obligation of the order is **not** satisfied.
- **NOT established.** Any cause. No host-load, kernel, cgroup or concurrency instrumentation accompanies either
  run. I do **not** call this a runner flake, and I do **not** call it a candidate defect.
- **Comparator, read independently and used for nothing else.** At the unchanged base revision `2e64439…`,
  `workflow_dispatch` run **51339706538** attempt 1 (`2026-12-23T13:07:06Z`) had `verify (ubuntu-24.04)`
  job **158607537398** `success` with step 17 `success`. That shows the failure is **not deterministic on the
  base**, and it is **not** evidence of M1-02 acceptance, `C-3`, or any N102 fact.
- **No retry.** Per the order's prohibition, I did **not** rerun, re-dispatch, retry the failed step or attempt
  any reproduction to obtain a green result. The red result stands as the verification outcome of this run.

**Net verification status of this submission: `C-2` satisfied, `C-3` satisfied, the complete two-host gate set
NOT satisfied.** Whether the Linux failure needs its own bounded order, and whether §4.9 condition 5 is engaged,
are EP determinations. I make neither.


## 6. A1 — candidate-specific security snapshot

Evidence: `evidence/ci-51352335822-a1-security.txt` (raw extracted lines, both hosts).

| Element | `ubuntu-24.04` (step 9) | `windows-2025` (step 10) |
|---|---|---|
| Scanner and provenance | `cargo-deny 0.20.2`, archive `cargo-deny-0.20.2-x86_64-unknown-linux-musl.tar.gz` sha256 `9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f`, version asserted by the workflow | `cargo-deny 0.20.2`, archive sha256 `975a22143262fd27476d19ee00c7af67978426e40e1dee94eed6bbade1cf87dc`, version asserted by the workflow |
| RustSec database revision | commit `6c06395c4661f1b5e775137d274fe4a5b7bab578`, commit date `2026-12-23T11:09:34+01:00` | same commit |
| Exact query time | fetched `2026-12-23T14:10:25Z`, scan immediately after | fetched `2026-12-23T14:10:40Z`, scan immediately after |
| Raw findings | `advisories ok: 0 errors, 0 warnings, 0 notes`; `bans ok 0/0/0`; `licenses ok 0/0/102`; `sources ok 0/0/0` | `advisories ok 0/0/0`; `bans ok 0/0/0`; `licenses ok 0/0/102`; `sources ok 0/0/0` |
| Applicable findings after triage | **0** (the 102 licence notes are cargo-deny informational licence inventory, not findings) | **0** |
| Negative control | Ubuntu step 11 `RUSTSEC-2026-0009` throwaway-manifest probe produced `advisories FAILED: 1 errors` as designed — the scanner and fail-closed route are proven live; **not** a finding about this candidate | not applicable on Windows (Ubuntu-only step, recorded `skipped`) |
| R2 disposition | **no R2 advisory hold arises at this candidate** | same |

Bindings and limits, stated so nothing is over-claimed: the scan covers all four classes over the **unchanged
locked graph** (`Cargo.lock` blob `77f2164531b3234d73ea5f7759e8600a60f66068`, identical at base and candidate),
with `deny.toml` unchanged, fail-closed and no ignores; the clearance is **candidate-specific and time-bound**
and is not a standing clearance; **`F1`–`F6` remain undisposed**, including `F6` (`cargo-deny 0.20.2` against
0.22.3, a scanner that may lack newer detection behaviour). No OSV-style version-exact advisory query was run
(it is not one of the six required elements) and **no OSV result is invented**.

## 7. `AC1`–`AC8` re-confirmed at the fresh candidate

The criteria are unchanged and were not narrowed, relaxed or reinterpreted. Because the candidate's diff is two
additions and nothing else, every criterion resting on preserved bytes is preserved here by construction, and
each was re-resolved at `14c7670c…` rather than inherited.

| Criterion | Disposition at this candidate | Basis |
|---|---|---|
| **AC1** Framing and trusted digest boundary unchanged | **SATISFIED — preserved** | `publication_artefact.rs` blob `5748f859…` at base and candidate ⇒ the v4 profile constant, `grants_serving_authority`, inventory format and `load_expecting` trust order are unchanged; `governed_v2_package.rs` `0e112f42…` and the workflow `8933fb2f…` unchanged |
| **AC2** Independent expected identity | **SATISFIED — preserved, and extended** | reviewed target blob `4e3dd937…` unchanged (hand-authored inventory plus positive and negative proof); the payload target `236c19f7…` independently authors a payload-bearing inventory for two roots |
| **AC3** Preferred/default root | **SATISFIED — preserved** | reviewed target unchanged (`publication-default` occurrences intact); no production default-root preference exists |
| **AC4** Nondefault root | **SATISFIED — preserved** | reviewed target unchanged (`publication-custom`); no implicit fallback |
| **AC5** Twin-root independence including payload bytes | **SATISFIED — re-executed on both hosts** | the twelve `AC5-P` items pass on `ubuntu-24.04` and `windows-2025` in this run (§8); stored payload bytes unequal (438 vs 496 canonical bytes), own-identity reload accepted, both cross-root loads refused |
| **AC6** Occupied/foreign-root refusal | **SATISFIED — preserved** | reviewed target unchanged (occupied-root, foreign-record and parent-untrusted tokens intact) |
| **AC7** Collision and mismatch refusals | **SATISFIED — preserved** | reviewed target unchanged (`corrupt-record`, `duplicate-record`, `missing-record`, `expected-inventory-digest`) |
| **AC8** Honest capability limits and two-host reporting | **SATISFIED — and this time as presented** | host limits are stated in the artefact, no atomic snapshot is claimed, `NF-05` is left open, and every check in this report is reported per host with host-inapplicable skips distinguished and **nothing unrunnable reported as a pass** — the Linux failure in §5 is reported as a failure |

**`C1` preserved unchanged:** the roots are explicit caller configurations of the location-agnostic
`store(root)` / `load_expected(root, expected)` interfaces; "preferred/default" is a caller-side label only, with
no production default-root preference, path constant, search order, discovery rule, environment lookup,
working-directory default, fallback or configuration authority. The production module being byte-identical at
base and candidate is the strongest available evidence for the negative half of `C1`.


## 8. The twelve `AC5-P` items — mapped individually at this candidate

All references are to `crates/solo-cli/tests/publication_artefact_payload_framing.rs` at blob
`236c19f7fa35385a597a5604af5392beb9598ced` — the identical blob the accepted attempt-2 review adjudicated,
re-read in this session at this candidate with the assertions below spot-checked line by line. The executions are
**new** at this candidate. Per-host emitted lines: `evidence/ci-51352335822-m1_02-payload-evidence-lines.txt`.

Both hosts emitted, identically: `payload_a_sha256=b3b9efe4c530cdb4624cd695a69157976cf9d9d165c55491f3a098d16eb65e4c`
len 438; `payload_b_sha256=ce9ea48a3d7bc41673f969727c49eb5dd111d27451d27adab403faf3fa3362d5` len 496;
`inventory_a=021554e711d01dbfcb6a66e8bff44f82cd0eb61551bb992838e01dc22028d496`,
`inventory_b=12d04bbe67362668b75b34400cf99cebacd688c9fe2f3a1d4ea2434d3b25f5c9`;
`payload_distinct=true candidate_distinct=true manifest_distinct=true page_distinct=true inventory_distinct=true
rows_exact=true media_exact=true reload_own=accepted cross_a_to_b=corrupt-record/expected-inventory-digest
cross_b_to_a=corrupt-record/expected-inventory-digest leakage=none`.

| # | Requirement | Test function, lines, assertion | Executed evidence at this candidate | Disposition |
|---|---|---|---|---|
| 1 | Genuinely payload-bearing artefact per root | `build_artefact` 471–516 builds through the **real** confined inspector (`env!("CARGO_BIN_EXE_solo-cli")`) into a `unify_candidate_v1` + `from_candidate` artefact; `expected_payload` asserts `!canonical.is_empty()` 561–564; `assert_root_holds_exactly` requires exactly one stored payload 754 | `payload_a_len=438`, `payload_b_len=496` on both hosts | **SATISFIED** |
| 2 | Exactly one expected graphic payload per artefact | manifest text declares exactly one `graphic.logo`; `independent_inventory` asserts `page.records().len()==1` 643–647 **and** `artefact.media().len()==1` 648–652 | both artefacts, both hosts | **SATISFIED** |
| 3 | Unequal stored payload bytes, asserted on bytes read from disk | `stored_media` 701–714 reads `root/media/`; `assert_ne!(stored_media(&root_a), stored_media(&root_b))` **1007–1011** compares **names and bytes read from disk**; corroborated by `media[0].1 == payload.canonical` 755–758 and `assert_ne!(payload_a.canonical, payload_b.canonical)` 848–851 | `payload_distinct=true`; digests `b3b9efe4…` vs `ce9ea48a…` on both hosts | **SATISFIED** — asserted on **stored** bytes, never on source names or source bytes |
| 4 | Distinct candidate, manifest and inventory identities | `assert_ne!` on `manifest_sha256()` **884–888**, `candidate_digest()` **889–893**, and the two independently authored inventory digests **929–932** | `manifest_distinct=true candidate_distinct=true inventory_distinct=true` | **SATISFIED** |
| 5 | Distinct Page bytes | `assert_ne!(artefact_a.pages()[0].html(), artefact_b.pages()[0].html())` **894–898** | `page_distinct=true` on both hosts | **SATISFIED** |
| 6 | Independently authored inventory text and digest | `independent_inventory` 616–698 composes every row by hand and digests **its own body** with `independent_sha256::to_hex`; the stored file must equal it byte-for-byte 726–730 and the trailer digest is re-derived from the stored body 735–744 | `rows_exact=true media_exact=true`; both inventory digests reproduced identically on both hosts | **SATISFIED** — with the scoped limitation at §8.1 |
| 7 | Expected payload bytes, length and digest independently established (`C2-1`) | `expected_payload` 536–574: the pinned-source digest is asserted **549–553** and fails closed *before* derivation; `sanitize_svg_v1` 554; `canonical()` 560; length taken from those bytes 565; digest from this file's own SHA-256 566; that implementation is itself held to the published NIST vectors in a separate case | `a_source_sha256=bf4377df…1c1c` → `a_payload_sha256=b3b9efe4…`; `b_source_sha256=cb742a3b…1b5c` → `b_payload_sha256=ce9ea48a…`, identical on both hosts; `sha256_vectors empty=ok abc=ok twoblock=ok` on both hosts | **SATISFIED** |
| 8 | Exact expected `media` and `record` rows match the stored `media/` listings | `expected_record_row` 585–594, `expected_media_row` 597–602 and `expected_media_file` 605–608 are embedded in the authored inventory; the stored `media/` listing must be exactly that one name with those bytes 753–768, and the directory must equal exactly `inventory.txt` + `media/<expected>` + `page-0.html` 772–786 | `rows_exact=true media_exact=true` | **SATISFIED** |
| 9 | Own-identity reload of each root | `load_expected(&root_a, &digest_a)` and `(&root_b, &digest_b)` **953–978**, then field-by-field comparison of candidate, manifest, Page bytes, payload content key, MIME, length and bytes | `reload_own=accepted` on both hosts | **SATISFIED** |
| 10 | Both-direction cross-root refusal as `CorruptRecord` / `corrupt-record` / `expected-inventory-digest` | `assert_refusal(&load_refusal(&root_b, &digest_a), …)` **985–990** and the converse **991–996**; kind, token and detail each asserted in `assert_refusal` 799–808 | `cross_a_to_b` and `cross_b_to_a` both `corrupt-record/expected-inventory-digest` on both hosts | **SATISFIED** |
| 11 | No fallback, leakage, substitution, overwrite or silent repair | both roots asserted absent before the store **912–919**; each root's complete entry set must equal exactly the three expected entries 772–786; `before_a`/`before_b` snapshots **983–984** must be unchanged after both refusals **997–1006**; the two `media/` listings must remain distinct **1007–1011** | `leakage=none` on both hosts | **SATISFIED** |
| 12 | Separate Linux and Windows evidence, one line per case per host | `emit_evidence` 413–418 writes directly to raw stdout; each case emits its own `m1_02_payload` line carrying `host=os=…` | Linux `sha256_vectors` 14:13:16.396Z and `ac5p` 14:13:16.555Z; Windows `sha256_vectors` 14:13:20.991Z and `ac5p` 14:13:21.183Z; **both cases explicitly `… ok` on both hosts** | **SATISFIED** |

### 8.1 Scoped limitation on item 6 (does not defeat the item)

The Page row of the authored inventory takes its Page digest and length from `page.html()` — the artefact's own
Page bytes, digested with this file's own SHA-256. It does not use the prohibited `html_sha256()` helper, and the
Page bytes are independently asserted to equal the stored `page-0.html` and to be distinct between roots. But that
one field is artefact-derived rather than independently derived, because no independent Page-byte derivation
exists inside the authorised boundary. The payload, media, record, content-key, emitted-path, pin and owner rows
are fully independent. This is the same scoped limitation the accepted review recorded; it does not weaken items
3, 6 or 7.

### 8.2 Non-substitutes, confirmed rejected as proof

Different fixture **names**, different **source** bytes, an empty payload set, a `media()` emptiness assertion,
distinct Page bytes alone, distinct inventory text alone, the accepted M1-09 graphic-free shape, unrelated media
tests and a green CI run are each **not** relied on for item 3. Item 3 rests on the bytes read back from each
root's stored `media/` directory; item 7 rests on the derived bytes.

## 9. `C2-1` / `C2-2` re-confirmed at this candidate

- **`C2-1` — the expectation is derived, never observed.** The pinned mirror is read, its digest asserted against
  the pinned constant and **failing closed before any derivation**; `sanitize_svg_v1(...).canonical()` then yields
  the expected bytes, its length and its digest from this file's own SHA-256; the content key is derived from that
  digest. No production helper (`ArtefactMediaV1::output_sha256()`, `publication_artefact_sha256_v1`,
  `inventory()`, `inventory_sha256()`, `html_sha256()`) supplies an expectation, and the observed values
  (`b3b9efe4…`, `ce9ea48a…`, `021554e7…`, `12d04bbe…`, 438, 496) are **not** hard-coded anywhere in the source.
  The in-file SHA-256 is itself held to the published NIST vectors. **Re-confirmed.**
- **`C2-2` — the retained bytes correspond byte-for-byte, failing closed.** The bytes are read back from disk and
  compared against the derived canonical bytes (`media[0].1 == payload.canonical`), with the derived file name and
  derived length also asserted; a mismatch fails the case. There is no branch that assigns an observation to an
  expectation, no golden capture, no mock inspector and no confinement bypass. Observed `payload_a_len=438` /
  `payload_b_len=496` with equal digests on both hosts, and the two cases `… ok` on both hosts.
  **Re-confirmed.** What `C2-1` does **not** establish (unchanged): the independent *correctness* of
  `sanitize_svg_v1` itself, which is outside this order.

## 10. `E1` and `E2`

Both were **discharged** at attempt 2 on their own evidence and are **not reopened** here; this run neither
edits nor replaces the attempt-2 slot. Their corrected artefacts remain reachable at
`.docs/reports/S14/ex-m1-02-corrective/evidence/` in Git history. Nothing in this candidate depends on them, and
no new `E`-class defect was introduced: this run's transcript discloses one discarded invalid method and one
consolidated poll sequence rather than hiding either.


## 11. Technical attempt accounting

- **Attempt 3 of 3 is CONSUMED** by this construction and submission, and only now. It was unspent at issue and
  remained unspent until the candidate existed and was submitted.
- Attempt 1 produced `129b9df017146f2df440db60f00698176a13ee17`; corrective attempt 2 produced
  `1f33e5fc330a5cb8818425b3394a88c3036fbae3`; attempt 3 produced
  `14c7670c3b1206454e0c342d86000dd5be6b1303`.
- The counter is **not reset to 1**, the objective is **not renamed**, and no clean ledger was manufactured. If
  this attempt fails review, the escalation and exhaustion rules of AGENTS.md decision rule 2 apply **as
  written**; that consequence is EP's to apply, not mine.

## 12. Preserved obligations and unresolved findings (none converted into a pass)

| Item | Status after this run |
|---|---|
| **`NF-05`** — Linux `/proc`-descendant confinement row | **OPEN GAP.** Never a pass, never waived, never an M1-02 gate. This run neither claims nor advances it; the §5 Ubuntu failure occurred in the same observation area and is **not** treated as evidence either way about `NF-05` |
| Mandatory N102 risk and all seven binding AC4 conditions (§4.9) | **UNCHANGED and in force.** The intermittency remains an open, unproven risk; steps 56/57 stay mandatory and fail-closed; any production correction still requires its own authorised remediation order; any reproduction still requires a fresh bounded order; condition 5 remains a live reopening trigger |
| `F1`–`F6` currency and support findings | **UNDISPOSED.** `F6` (`cargo-deny 0.20.2` vs 0.22.3) is live and is restated with this A1 snapshot |
| `D-PIN-01` / `S50` | `record_revision: 5`, `submitted-for-review`, unchanged; not read as authority, not edited |
| `D-1` workspace authority | **unresolved, Owner-routed.** Not repeated: no clone, worktree or alternate root was created |
| Permanent-checkout reconciliation | **open, Owner-routed**; the checkout was preserved exactly as found |
| Model-framework governance matter (`.seaop/skills/model-allocation/SKILL.md`, `.docs/project.md` line 17) | **open**; `.seaop/` was not touched and §4.9's seven AC4 clauses remain byte-identical |
| Owner-reserved `D-Target`, release and deployment | **untouched.** `main` remains `7b36b2495cc4f4132caf25705f8d8be5d03d2611` |
| The §5 Ubuntu failure | **NEW, OPEN, UNEXPLAINED.** Recorded, not retried, not classified, not waived. Routing is EP's |
| Attempt-2 evidence, attempt-1 slot, C-1 slot and their confirmations | **preserved.** Nothing retired; no G11 retirement was performed by this run |
| `PUBINC-F01` (MAJOR) and the §4.18/§4.19 controls | **applied** to both publications of this run (candidate and report) |

**No claim of resolution, acceptance, integration, closure, audit or release is made anywhere in this report.**


## 13. Workspace, hygiene and publication

- **Workspace:** the single established permanent private project root, alias `solo-ex-m1-02-r03`. No clone,
  worktree, sibling checkout or alternate root. Run scratch confined to `.temp/solo-ex-m1-02-r03/`; no
  compilation was attempted, so no target directory was created for this run.
- **Preserved:** `HEAD` and the checked-out branch on `seaop/communication`; the normal Git index; the worktree;
  every pre-existing local branch; the ignored `target/` directory. The only reference this run created is
  `refs/heads/solo-wo-m1-02-r03` at the candidate, created against an expected-absent old value, plus the
  remote-tracking refs advanced by ordinary fetches.
- **Entry and exit cleanliness:** `git status --porcelain=v1` returned **0 entries** at entry and is returned to
  that state at exit; the staged work of this run used a scoped `GIT_INDEX_FILE` that was unset before any normal
  status inspection, and the isolated index is removed with its absence verified.
- **System-temp hygiene:** the only Actor-owned OS-temp use was one probe file family created and removed inside
  the same loop during the framework integrity check; **zero** run-owned system-temp residue was verified at exit.
- **Stale or divergent local references (reported, not moved):** local `refs/heads/solo-wo-118-avif-v4-r01` stands
  at `70624006f402aaab38773d6bfad72769fb3575bd` while the remote is `2e64439…`. That divergence pre-dates this
  run, is documented in the plan as the stale ancestor, and is **not** mine to move; no Owner-reserved reference
  was touched.
- **Report publication:** this report and its evidence companions are published to `seaop/communication` through
  local Git as a normal non-forced fast-forward against the re-read live tip, with the staged inventory compared
  as an exact path/status list and the resolved refspec printed and form-checked before invocation. The
  published commit identifier, its remote readback and the post-publication cleanup are **not** stated here —
  a file cannot attest its own publication or its own later cleanup (§4.18.3); they are returned in the Owner
  return.
- **Changed paths by this run:** the two candidate test files on `solo-wo-m1-02-r03` only, plus this report slot
  and its `evidence/` directory on `seaop/communication`. No product, fixture, dependency, manifest, lockfile,
  workflow, gate, corpus, crate-root or shared-harness file changed, and no stream-state, assignment, handoff or
  plan file was modified.
- **Declared normalisation:** every file authored by this run was normalised deliberately to **UTF-8, no BOM,
  LF** before it was hashed and published, and each written blob's content identity was then verified byte for
  byte against the normalised authored file. The normalisation is stated here rather than assumed; it is
  line-terminator and encoding only, and it changes no character of any record.

## 14. Limitations of this run (stated, not softened)

- This host is **not build-capable**, so **no local gate was executed**. Every compilation-dependent result in
  this report comes from the unmodified free public CI workflow at the exact candidate and is attributed to that
  host, not to this machine. Nothing here should be read as a local gate result.
- `C-2` is satisfied by the permitted per-host per-target CI route, **not** by four verbatim local command
  records. The distinction is stated in §3 and is not blurred.
- The Ubuntu failure's cause is **not established**, and no rerun was performed, so its frequency and any
  dependence on runner state are unknown.
- The A1 clearance is **candidate-specific and time-bound**; it is not a standing clearance, and scanner currency
  (`F6`) remains undisposed.
- The serving model, provider, catalogue tag, entitlement and credits are **not observable** and are not claimed.
- I did not execute the sanitiser or the tests myself, so I make **no** claim about `sanitize_svg_v1`'s own
  correctness; I verify only that the expectation is derived by an independent path from the artefact under test.
- No ETW, elevation, `logman`, capture, decode or diagnostic activity occurred; no diagnostic attempt, build
  slot, repetition or clock was used.

## 15. Next route — return to EP for independent outcome review

This submission is **not** an acceptance, an integration or a closure, and I do not adjudicate it. EP consumes it
**without self-accepting** and commissions an independent **REV** outcome review at a distinct slot against
`AC1`–`AC8` with the binding `C1` definition, the twelve `AC5-P` items, `C2-1`/`C2-2`, `E1`/`E2`, `C-2`, `C-3`
and the **exact** candidate `solo-wo-m1-02-r03@14c7670c3b1206454e0c342d86000dd5be6b1303`.

Two matters for EP's decision, flagged rather than decided:

1. **The §5 Ubuntu failure.** The two-host gate set is red at this candidate on `ubuntu-24.04`, in a pre-existing
   and unchanged test in the `/proc`-descendant area, while the same gate passed at the base about an hour
   earlier and the whole Windows job passed here. Whether that needs a bounded order of its own, and whether
   §4.9 condition 5 is engaged, is EP's determination.
2. **Any future integration** must name this exact candidate and the expected target tip `2e64439…`, and can be a
   fast-forward only while that tip has not advanced. A later M1-03 integration would move the tip and require a
   fresh re-founding, exactly as §4.31.7 records.

**Evidence inventory for this slot** (`.docs/reports/S14/ex-m1-02-r03/evidence/`):
`entry-and-integrity.txt`; `candidate-construction-and-publication.txt`; `commands-transcript.txt`;
`ci-51352335822-step-census.txt`; `ci-51352335822-jobs.json`; `ci-51352335822-c2-per-target-evidence.txt`;
`ci-51352335822-c3-windows-mandatory-steps.txt`; `ci-51352335822-a1-security.txt`;
`ci-51352335822-ubuntu-step17-failure.txt`; `ci-51352335822-m1_02-payload-evidence-lines.txt`;
`ci-51352335822-raw-log.txt` (verbatim capture, escape sequences in caret notation);
`ci-51352335822-raw-log-readable.txt` (same log, caret-notation markup removed);
`base-run-51339706538-comparator.txt`.

