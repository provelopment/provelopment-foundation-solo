# Execution report — REV independent outcome review, M1-02 technical attempt 3 (M1-02-REV-REVIEW-03 r1) — S14

<!-- role: REV | stream: S14 | assignment: .docs/assignments/M1-02-REV-REVIEW-03.md r1 AUTHORISED | handoff: .docs/handoffs/HO-M1-02-REV-REVIEW-03.md r1 | subject order: M1-02 under .docs/assignments/M1-02-EX.md r3, technical attempt 3 | alias: solo-rev-m1-02-review-03 | mode: local-only, product-read-only -->

## 0. Disposition, stated once

**`ACCEPT IN PART`** — the technical objective of `M1-02` is achieved at the exact candidate
`solo-wo-m1-02-r03@14c7670c3b1206454e0c342d86000dd5be6b1303`, while **one verification limb remains unsatisfied**:
the complete two-host gate set. That is the definition the commission gives this disposition, and it is the
disposition the evidence supports. It is **not** an unqualified acceptance, and no acceptance of any kind is an
integration authority.

Four findings, kept distinct:

1. **Technical acceptance criteria — SATISFIED** at the exact candidate: `AC1`–`AC8` with the binding `C1`, all
   twelve `AC5-P` items, `C2-1`/`C2-2`, and `E1`/`E2` confirmed not reopened. Three scoped limitations and one
   documentary imprecision are recorded below, and none defeats a criterion.
2. **Verification obligations — NOT SATISFIED IN FULL.** `C-2` **satisfied** by the permitted per-host
   per-target route; `C-3` **satisfied** (Windows steps 59/61/63/64/66 executed, gates 56/57 unedited and
   fail-closed); `A1` **satisfied** as a candidate-specific, time-bound snapshot. The **mandatory unchanged
   two-host gate set is NOT satisfied**: the `ubuntu-24.04` job failed at step 17, and the Linux halves of steps
   18–71 were consequently skipped.
3. **Overall order acceptance — NOT ACCEPTED.** The order's own verification obligation is unmet at the exact
   candidate. Technical attempt 3 of 3 is a **failed final attempt**.
4. **Integration readiness — NOT READY.** No integration, and none may be inferred from this decision.

Consequences follow under `AGENTS.md` decision rule 2 and execution plan §4.32.5 and are stated at §9; they are
routed to **Owner / MCA through EP**, not to a fresh EX order.

## 1. Run identity, independence and entry validation

- **Role / class / stream / review attempt.** REV, Standard independent **outcome** review; stream **S14**;
  **review attempt 3**, the first execution of assignment `M1-02-REV-REVIEW-03` **r1 AUTHORISED** with handoff
  `HO-M1-02-REV-REVIEW-03` **r1**, `S14` `record_revision: 14`. The receiving role matches the assignment, the
  assignment is not stale or superseded, and its subject order (`M1-02`, executed under `M1-02-EX` r3 with
  `HO-M1-02-EX` r4) is correctly distinguished from this receiving assignment.
- **Mode.** `local-only`, **product-read-only**. The only paths this run wrote are this report slot and an
  `evidence/` directory beneath it, on `seaop/communication`. No product, test, fixture, manifest, lockfile,
  workflow, gate, pin, plan, state, assignment or handoff file was created, modified or deleted.
- **What this run did not do.** No build, test, lint, `cargo-deny`, advisory scan, architecture check or release
  build; no CI dispatch, re-run, retry or reproduction; no ETW, elevation, `logman`, capture or decode; no
  integration, retirement, closure, deployment, release or promotion; no additional clone, worktree or checkout.
  The two CI runs named here were read as published metadata and raw logs only.
- **Model route (G09 disclosure).** The dispatch declares `MODEL RECOMENDED: deepseek-v4.1-flash`. The model,
  provider, catalogue tag, entitlement and credit state actually serving this session are **not observable from
  inside the run and are not claimed**. No provider fallback, switch, overage or paid processing occurred.
- **Independence.** This session is distinct from the EX session that produced the candidate and from the EP
  session that prepared the commission; I adjudicated no work of my own. I did **not** adopt any earlier Actor's
  conclusion as evidence: every criterion below was re-derived from the candidate's own source bytes, from Git
  objects resolved in this repository, and from CI metadata and raw job logs retrieved independently. The
  identity of the other sessions is **not** observable from inside this run and is therefore **not** attested
  here; what is attested is that the artefacts, aliases and commit authorship are distinct and that no reviewed
  outcome is mine.
- **Entry validation, observed.**

| Item | Observed at entry |
|---|---|
| Repository / worktree | `provelopment/provelopment-foundation-solo`; one worktree; single permanent root |
| Branch / `HEAD` | `seaop/communication` at `e60f361ebc71bdd0efa950f29a96c879725a83b3` — equal to the pinned `COMM` |
| Working tree / index | `git status --porcelain=v1` = **0 entries**; normal index active; ignored entries `.temp/` and `target/` only |
| Framework pack | manifest `0.9-pilot`, **32** entries; **32/32** SHA-256 match over **raw Git bytes** and over **disk bytes**, 0 mismatches (integrity only — a match proves neither authority nor readiness) |
| Report slot | `.docs/reports/S14/rev-m1-02-review-03/` **absent** at entry, as allocated |
| Live communication tip | `e60f361…`, equal to the pinned publication; parent `93b5b9de…` (the consumed submission) reachable |
| Subject stream | `S14` `record_revision: 14`, `submitted-for-review`, actor `REV`, attempt 3, candidate `14c7670c…` |
| Stop conditions | **none** triggered: the candidate ref resolves to `14c7670c…`, the base is an ancestor, no competing M1-02 review or integration order exists, every cited blob resolves, and the pinned parent is reachable |

The published commission at `e60f361…` adds only `.docs/assignments/M1-02-REV-REVIEW-03.md`,
`.docs/handoffs/HO-M1-02-REV-REVIEW-03.md` and `.docs/reports/S14/ep-m1-02-r03-review/execution-report.md`, and
modifies `.docs/execution-plan.md` and `.docs/state/streams/S14.yaml`. That is documentation only, affects no
subject byte, and is recorded here as a non-impacting descendant change.

Inventory at entry was reconciled: no staged, modified or untracked project file existed, so there was no
unpublished substantive work to preserve or escalate, and no content-neutral difference to reconcile.

## 2. Candidate and object facts, re-derived in this repository

| Property | Re-derived value |
|---|---|
| Candidate commit | `14c7670c3b1206454e0c342d86000dd5be6b1303` (`solo-wo-m1-02-r03`) |
| Candidate tree / parents | tree `2ab7c2003e3f8b6aedb4620d818823af0fac9608`, **exactly one** parent `2e6443950d597468e919ecf8c7cc17a8c82e70cd` |
| Base / target | `solo-wo-118-avif-v4-r01@2e6443950d597468e919ecf8c7cc17a8c82e70cd`, tree `0280c0683ce04c3c4f91fe2d35573eafe17332da`, single parent `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`; **still the remote tip** |
| Ancestry | `git merge-base --is-ancestor 2e64439… 14c7670c…` succeeds — a later integration is fast-forward eligible while the tip has not advanced |
| Diff | exactly `A crates/solo-adapters/tests/publication_artefact_framing.rs` (blob `4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3`, 1,313 lines, 55,680 bytes) and `A crates/solo-cli/tests/publication_artefact_payload_framing.rs` (blob `236c19f7fa35385a597a5604af5392beb9598ced`, 1,028 lines, 43,112 bytes); `--numstat` `1313 0` and `1028 0`; `--stat` `2 files changed, 2341 insertions(+)`; **no third path, no modification, no deletion** |
| Preserved identities | `publication_artefact.rs` `5748f8590bbe86350ca7d6e46da0558bb905b6ec`; `media_worker_host.rs` `e9b81818490b348711b81825c80300fb99074ccd`; `media_worker_host_smoke.rs` `f1b488181f424a0225e0981d2c83df8224a753d7`; `Cargo.lock` `77f2164531b3234d73ea5f7759e8600a60f66068`; `crates/solo-cli/tests/governed_v2_package.rs` `0e112f42129f9772ebbd635a1f27662fa8a4bd48`; workflow `8933fb2f1e0363962b62d49339e501428059439a` — **all byte-identical at base and candidate** |
| Preserved evidence candidate | `solo-wo-m1-02-r01@1f33e5fc330a5cb8818425b3394a88c3036fbae3` **unmoved** at the remote; not rewritten, rebased or force-integrated |
| Remote reference set | `main` `7b36b2495cc4f4132caf25705f8d8be5d03d2611` (untouched); `seaop/communication` `e60f361…`; candidate, base and preserved refs all as recorded |
| Working-copy integrity | the candidate files were extracted read-only into run scratch and each was verified **byte-exact** by re-hashing to its blob identifier before being read; the worktree was never checked out to the candidate |

**Workflow identity and gates, read from the workflow object itself.** The executed workflow at the candidate is
blob `8933fb2f…` (227,520 bytes), identical to the base. Its push trigger is `branches: [main,
solo-wo-118-avif-v4-r01]`, so the candidate branch push produced no run and the analysed run was created by
explicit `workflow_dispatch`. Steps 56 and 57 are hard-fail steps — `throw` on a missing, filtered, ignored or
failing required canary, exact six-name and exact-count assertions, and twelve consecutive repetitions — and no
`continue-on-error` key is set to `true` or to an expression anywhere in the file. Nothing was reordered,
filtered or weakened for this run.

**The recorded workflow divergence, verified and left as an observation.**
`.github/workflows/rust-verify.yml` on `main` and on `seaop/communication` is blob
`76a9c0fa41f75d66551be64b4ce4b07eb2bf8b1a`, which is **not** the technical line's file. The gate executed at any
candidate is that candidate's own file, so no run identity, `C-3` limb or N102 fact depends on the divergence; it
is recorded for the Owner, and no workflow edit or promotion is authorised by this review.

## 3. Finding 1 — technical acceptance criteria: SATISFIED

The criteria are the ones the commission reproduces unmodified; none was narrowed, relaxed or reinterpreted to
fit the delivery. Because the diff is two additions and nothing else, every criterion resting on preserved bytes
is preserved by construction — and each was nevertheless re-resolved at `14c7670c…` rather than inherited.

| Criterion | Disposition | Basis verified in this run |
|---|---|---|
| **AC1** Framing and trusted digest boundary unchanged | **SATISFIED** | `publication_artefact.rs` blob `5748f859…` identical at base and candidate; the reviewed target asserts the profile literal `solo.publication-artefact.v4`, the `grants_serving_authority` constant and accessor are `false`, `MEDIA_DIRECTORY_V1` is `media`, the digest field is `inventory-sha256`, and the stable tokens of all eight refusal kinds are asserted against independent literals (framing target, AC1/AC8 case) |
| **AC2** Independent expected identity | **SATISFIED** | reviewed target composes its own inventory text and digests that body with its own SHA-256, compares it byte-for-byte with the stored inventory, reloads against its own digest, and carries the **negative** half — a one-character change to the expectation is refused as `CorruptRecord`/`corrupt-record`/`expected-inventory-digest`; the payload target independently authors a payload-bearing inventory for two roots |
| **AC3** Preferred/default root | **SATISFIED** | store and reload at the explicitly supplied `publication-default` root beneath an isolated test-owned parent, with its own authored digest; the root is asserted absent before the store; no production default-root preference exists (`C1`) |
| **AC4** Nondefault root | **SATISFIED** | same at `publication-custom` with its own candidate, manifest and inventory identities; the neighbouring root's expectation is refused in both directions, so no implicit fallback or discovery is available to be used |
| **AC5** Twin-root independence including payload bytes | **SATISFIED** | reviewed target proves distinct candidate, manifest, inventory and Page identities with cross-root refusal (payload dimension explicitly recorded as not exercisable there); the payload target closes the payload dimension — unequal **stored** payload bytes, own-identity reload, both cross-root refusals — and both ran on both hosts |
| **AC6** Occupied/foreign-root refusal | **SATISFIED**, with the recorded limitation at §3.4 | occupied root → `ForeignRecord`/`foreign-record`/`root-exists`, with pre-existing names and bytes recorded before and after and the parent's entry list unchanged; world-writable parent → `Io`/`parent-untrusted` with no root created; absent parent → `Io`/`adopt-parent:` with no root created |
| **AC7** Collision and mismatch refusals | **SATISFIED** | seven cases on independent byte-copies of one pristine store: duplicate required owner → `duplicate-record`; stale trailer → `corrupt-record`/`inventory-sha256`; wrong caller expectation → `corrupt-record`/`expected-inventory-digest`; mutated Page bytes → `corrupt-record`/`page-0.html`; truncated Page → `corrupt-record`/`page-0.html`; unnamed entry → `foreign-record`/`stray.bin`; named-but-absent → `missing-record`/`page-0.html`; the pristine store is re-verified unchanged, so nothing was repaired or substituted |
| **AC8** Honest capability limits and two-host reporting | **SATISFIED** | the artefact asserts no serving authority on store or reload; the target states `nf05=open-GAP` and `atomic_whole_tree_snapshot=not-claimed`; per-host outcomes are reported separately, Linux-only and Windows-only checks are `skipped` by definition and never counted as passes, and the Ubuntu failure is reported as a failure (§8) |

**`C1` preserved and not weakened.** The roots are explicit caller configurations of the location-agnostic
`store(root)` / `load_expected(root, expected)` interfaces; "preferred/default" is a caller-side label only — the
labels `publication-default`, `publication-custom`, `publication-payload-a` and `publication-payload-b` are
test-side strings, and the module knows none of them. No production default-root preference, path constant,
search order, discovery rule, environment lookup, working-directory default, fallback or configuration authority
exists, and AC5's identity dimensions include payload bytes. The byte-identical production module is the
strongest available evidence for the negative half of `C1`; the positive half is the executed behaviour above.

### 3.1 The twelve `AC5-P` items, adjudicated individually

All references are to `crates/solo-cli/tests/publication_artefact_payload_framing.rs` at blob `236c19f7…`, read in
this session at the candidate. Executed evidence is the `m1_02_payload` line each case writes to raw stdout, which
I read in **both** raw job logs: `… ac5p host=os=linux arch=x86_64 …` at `14:13:16.555Z` and
`… ac5p host=os=windows arch=x86_64 …` at `14:13:21.183Z`, identical in every value.

| # | Requirement | Function, lines and assertion | Evidence and host | Disposition |
|---|---|---|---|---|
| 1 | Each root genuinely payload-bearing | `build_artefact` 471–516 builds through the **real** confined inspector (`env!("CARGO_BIN_EXE_solo-cli")`) via `unify_candidate_v1` + `from_candidate`; `expected_payload` asserts the derived payload is non-empty 561–564; `assert_root_holds_exactly` requires exactly one stored payload 754 | both roots non-vacuous; `payload_a_len=438`, `payload_b_len=496`; Linux and Windows | **SATISFIED** |
| 2 | Exactly one expected graphic payload per artefact | `manifest_text` 425–463 declares exactly one `graphic.logo` over one approved catalogue identifier 439–446; `independent_inventory` asserts `page.records().len()==1` 643–647 **and** `artefact.media().len()==1` 648–652 | both artefacts, both hosts | **SATISFIED** |
| 3 | Unequal **stored** payload bytes | `stored_media` 701–714 reads `root/media/`; `assert_ne!(stored_media(&root_a), stored_media(&root_b))` **1008–1012** compares names **and bytes read from disk**; corroborated by `media[0].1 == payload.canonical` 755–758 and `assert_ne!(payload_a.canonical, payload_b.canonical)` 849–852 | `payload_distinct=true`; digests `b3b9efe4…` / `ce9ea48a…`, both hosts | **SATISFIED** — asserted on stored bytes, never on fixture names or source bytes |
| 4 | Distinct candidate, manifest and inventory identities | `assert_ne!` on `manifest_sha256()` 885–889, `candidate_digest()` 890–894, and the two independently authored inventory digests 930–933 | `candidate_distinct=true`, `manifest_distinct=true`, `inventory_distinct=true`; both hosts | **SATISFIED** |
| 5 | Distinct Page bytes | `assert_ne!(pages[0].html(), pages[0].html())` 895–899 | `page_distinct=true`; both hosts | **SATISFIED** |
| 6 | Independently authored inventory text and digest | `independent_inventory` 616–698 composes every row and digests **its own body** with `independent_sha256::to_hex` 692; stored inventory must equal that text byte-for-byte 726–730; the trailer digest is re-derived from the stored body 735–744 | `rows_exact=true`, `media_exact=true`; both hosts | **SATISFIED**, with the scoped limitation at §3.4 |
| 7 | Expected payload bytes, length and digest derived (`C2-1`) | `expected_payload` 536–574: pinned source digest asserted **549–553** and failing closed **before** any derivation; `sanitize_svg_v1` 554; `canonical()` 560; length taken from those bytes 565; digest from this file's own SHA-256 566; that implementation is held to the published NIST vectors by its own case 812–833 | `a_source_sha256=bf4377df…1c1c` → `a_payload_sha256=b3b9efe4…`; `b_source_sha256=cb742a3b…1b5c` → `b_payload_sha256=ce9ea48a…`; `sha256_vectors … empty=ok abc=ok twoblock=ok`; both hosts | **SATISFIED** |
| 8 | Exact expected `media` and `record` rows match the stored `media/` listing | `expected_record_row` 585–594, `expected_media_row` 597–602 and `expected_media_file` 605–608 are embedded in the authored inventory; the stored listing must be exactly that one name with those bytes 753–768; the root's directory must equal exactly `inventory.txt` + `media/<expected>` + `page-0.html` 772–786 | `rows_exact=true`, `media_exact=true`; both hosts | **SATISFIED** |
| 9 | Each root reloads against its own expectation, field by field | `load_expected(&root_a, &digest_a)` and `(&root_b, &digest_b)` 954–979, then candidate, manifest, Page bytes, content key, MIME, length and bytes compared individually | `reload_own=accepted`; both hosts | **SATISFIED** |
| 10 | Both-direction cross-root refusal as `CorruptRecord`/`corrupt-record`/`expected-inventory-digest` | `assert_refusal(&load_refusal(&root_b, &digest_a), …)` 986–991 and the converse 992–997; `assert_refusal` asserts kind, token and detail 799–808 | `cross_a_to_b` and `cross_b_to_a` both `corrupt-record/expected-inventory-digest`; both hosts | **SATISFIED** |
| 11 | No fallback, leakage, substitution, overwrite or silent repair | both roots asserted absent before the store 913–920; each root's complete entry set must equal exactly the three expected entries 772–786; `before_a`/`before_b` snapshots 984–985 must be unchanged after both refusals 998–1007; the two `media/` listings must remain distinct 1008–1012 | `leakage=none`; both hosts | **SATISFIED**, with the scoped limitation at §3.4 |
| 12 | Separate Linux and Windows evidence, one line per case per host | `emit_evidence` 413–418 writes to raw stdout (not the captured buffer); each case emits its own line carrying `host=os=…`: the vectors case 829–832 and the AC5-P case 1016–1027 | four lines read in the raw logs — `sha256_vectors` and `ac5p` on `os=linux` and on `os=windows`, each case `ok` | **SATISFIED** |

### 3.2 `C2-1` and `C2-2`

- **`C2-1` — the expectation is derived, never observed. RE-CONFIRMED.** The pinned mirror is read; its digest is
  asserted against an in-file constant and **fails closed before any derivation** (`assert_eq!` at 549–553, ahead
  of `sanitize_svg_v1` at 554). `canonical()` yields the expected bytes 560, the expected length is the length of
  exactly those bytes 565, the expected digest is computed by this file's own FIPS 180-4 implementation 566, and
  the content key is derived from that digest 567. **No production helper supplies an expectation**: the
  identifiers `ArtefactMediaV1::output_sha256()`, `publication_artefact_sha256_v1`, `inventory()`,
  `inventory_sha256()`, `html_sha256()` and `canonical_digest()` appear in this file **only in the prose that
  forbids their use**; I searched the source and found no call site. **No observed value is a hard-coded
  expectation**: I searched for `b3b9efe4`, `ce9ea48a`, `021554e7`, `12d04bbe`, `438` and `496` and found **zero**
  occurrences in the source. Independently of the test, I hashed the pinned fixture bytes at the candidate and
  reproduced both pinned source constants exactly — `icon-about.svg` 439 bytes → `bf4377df…1c1c`, `icon-home.svg`
  482 bytes → `cb742a3b…1b5c` — so the first link of the derivation chain is a true repository fact and not a
  self-referential constant. That the derived lengths (438, 496) differ from the source lengths (439, 482) is
  further proof that the expectation is produced by canonicalisation rather than copied.
- **`C2-2` — the retained bytes correspond byte-for-byte, failing closed. RE-CONFIRMED.** The bytes read back from
  disk are compared against the derived canonical bytes as whole byte sequences (`media[0].1 ==
  payload.canonical`, 755–758), with the derived file name 759–763 and derived length 764–768 also asserted; length
  inequality alone is not the standard used. There is no branch that assigns an observation to an expectation, no
  golden capture, no mock inspector and no confinement bypass: the fixture is built through the real
  `CARGO_BIN_EXE_solo-cli` executable, and both cases report `ok` on both hosts.
- **What `C2-1` does not establish (unchanged).** The independent *correctness* of `sanitize_svg_v1` itself, which
  is outside this order. This review makes no claim about it.

### 3.3 `E1` and `E2`

Both were discharged at attempt 2 and are **not reopened**, and I re-adjudicated nothing about their substance.
Confirmed here only as the commission requires: **(a)** their corrected artefacts remain reachable in Git history
at `.docs/reports/S14/ex-m1-02-corrective/evidence/` at the current communication tip — for example
`e1-run-50787908441.txt`, `e2-jobs-50789902223.json`, `e2-historical-reconstruction.md` and the corrected
verification census; **(b)** this candidate depends on neither — its entire delta is two previously accepted test
files, and neither file cites, imports or reproduces an `E`-class artefact; **(c)** the attempt-3 transcript
introduces no new `E`-class defect and hides no discarded or invalid method — it discloses, in the transcript
itself, one discarded invalid framework-check method (a text-re-encoded hash that produced false mismatches,
replaced by a byte-exact method) and one consolidated poll sequence, exactly as it claims.

### 3.4 Scoped limitations and one documentary imprecision (none defeats a criterion)

1. **Item 6, Page row.** The Page row of the authored inventory takes its digest and length from `page.html()` —
   the artefact's own Page bytes, digested by this file's own SHA-256. It does not use the prohibited
   `html_sha256()` helper, and the Page bytes are independently asserted to equal the stored `page-0.html` and to
   be distinct between roots. But that one field is artefact-derived rather than independently derived, because
   no independent Page-byte derivation exists inside the authorised boundary. The payload, media, record,
   content-key, emitted-path, pin and owner rows are fully independent. This does not weaken items 3, 6 or 7.
2. **Item 11, pre-existing entries.** In the payload target each root is asserted absent before its own store, so
   the "pre-existing entries untouched" dimension is carried by the reviewed target's AC6/AC7 cases (occupied
   root unchanged, pristine store re-verified), which ran on both hosts — not by the payload target itself.
3. **AC6, `Io` / `root-unsafe`.** The three refusals are distinct facts in the production source: three separate
   branches of one create call emit `ForeignRecord`/`root-exists`, `Io`/`root-unsafe` and `Io`/`parent-untrusted`
   from three distinct literals, so distinctness is preserved by construction. Executed at this candidate:
   `root-exists` (occupied root, contents unchanged), `parent-untrusted` (untrusted parent, no root created) and
   `adopt-parent:` (absent parent). **`root-unsafe` is not exercised by any case at this candidate.** The
   reviewed target's evidence line labels it `[preserved,covered-by-in-file-test]`, and that label is
   **imprecise**: the in-file test it points at
   (`a_root_beneath_a_symlinked_parent_is_refused_as_unsafe`, `publication_artefact.rs:4444`, which does execute
   on Linux inside the 184/186-passing lib target) asserts `Io` with a detail beginning `adopt-parent:`, not
   `Io`/`root-unsafe`. The distinctness AC6 requires is intact; the coverage claim is overstated, and I record it
   as a documentary defect rather than a criterion failure.
4. **`--lib` interpretation.** `C-2`'s third item is evidenced by the `solo-adapters` library target (184 passed on
   Ubuntu, 186 on Windows), which is the crate owning the module under test; the other library targets
   (`solo-application` 15, `solo-domain` 3) are recorded separately and are not offered as substitutes. The order
   does not spell the package, so this is a reasonable reading; it is recorded so the reading stays visible.

**Finding 1 result: SATISFIED.** The technical objective is achieved at the exact candidate, with the four
recorded qualifications above and no criterion defeated.

## 4. Finding 2 — verification obligations: NOT SATISFIED IN FULL

Run **51352335822**, attempt **1**, `workflow_dispatch`, head `14c7670c3b1206454e0c342d86000dd5be6b1303`, branch
`solo-wo-m1-02-r03`, created `2026-12-23T14:10:06Z`, concluded `failure`. Jobs: `verify (ubuntu-24.04)`
**158650931243** `failure`; `verify (windows-2025)` **158650931805** `success`; `avif-reference-oracle`
**158650934501** `skipped`. The branch holds **exactly one run** with `run_attempt = 1` — verified from the API, so
there is no re-run, retry or second dispatch. All of the metadata and both raw job logs were retrieved
independently in this session, not taken from the submission.

### 4.1 `C-2` — the four named items, per item and per host: SATISFIED

This host is not build-capable (no `cargo` or `rustc` on `PATH`, no MSVC linker), which I confirmed read-only
without compiling anything; the verbatim local-invocation route was therefore unavailable to the EX, and the
prospective route §4.31.4 permits — each target's **own** `Running` line and **own** `test result:` line on each
host from the unchanged free CI run — is the route actually used. I verified every cell in the raw logs:

| Item | `ubuntu-24.04` | `windows-2025` |
|---|---|---|
| `publication_artefact_payload_framing` | own `Running tests/publication_artefact_payload_framing.rs` at `14:13:16.395Z` → `test result: ok. 2 passed; 0 failed; 0 ignored` | own `Running tests\publication_artefact_payload_framing.rs` → `test result: ok. 2 passed; 0 failed; 0 ignored` |
| `publication_artefact_framing` | own `Running tests/publication_artefact_framing.rs` at `14:12:15.150Z` → `test result: ok. 6 passed; 0 failed; 0 ignored` | own `Running tests\publication_artefact_framing.rs` → `test result: ok. 6 passed; 0 failed; 0 ignored` |
| `--lib` (`solo-adapters`) | own `Running unittests src/lib.rs (solo_adapters-…)` at `14:12:01.179Z` → `test result: ok. 184 passed; 0 failed; 0 ignored` | own `Running unittests src\lib.rs (solo_adapters-…exe)` → `test result: ok. 186 passed; 0 failed; 0 ignored` |
| `governed_v2_package` | own `Running tests/governed_v2_package.rs` at `14:12:50.071Z` → `test result: ok. 75 passed; 0 failed; 0 ignored` | own `Running tests\governed_v2_package.rs` → `test result: ok. 75 passed; 0 failed; 0 ignored` |

Each of the four is present **twice**, with the target's own pair of lines and exact counts. **No aggregated
workspace total, bare green job, or single combined line supports any of the four** — I checked the surrounding
log text and no aggregate is offered in their place. The submission states plainly that the CI route was used
rather than four verbatim local command records, and why, and it presents the workspace all-targets suite as the
additional authorised gate and execution vehicle, never as a substitute. **`C-2` is satisfied at this candidate.**

### 4.2 `C-3` — Windows mandatory steps actually executed: SATISFIED

Windows job `158650931805`: `status=completed`, `conclusion=success`, **73 steps, 41 success, 32 skipped,
0 failure**. From the per-step census I verified each mandatory step's own `started_at`/`completed_at` (non-empty,
i.e. genuinely executed) and `conclusion`:

| Step | Name | Outcome |
|---|---|---|
| 56 | Windows N102 isolation canaries (Windows only) | **success** — `N102 gate: six required canaries executed and passed.` |
| 57 | Windows N102 event-identity repeatability (Windows only, 12 runs) | **success** — `N102 event-identity repeatability: 12/12 consecutive native Windows runs passed.` |
| 59 | Architecture checker on the real checkout (Windows) | **success** — `architecture=legal packages=4 targets=57 files=116 edges=222` |
| 61 | Architecture refusal self-test (Windows) | **success** — `self-check=passed cases=29` |
| 63 | Test-failure tripwire (Windows) | **success** — see the control explanation below |
| 64 | Release build (workspace, locked) | **success** |
| 66 | Release CLI smoke on the built binary (Windows) | **success** — `release_smoke=verified accepted_exit=0 refused_exit=2` |

Step 63's `success` is the correct behaviour, and I verified why from the step body and the log rather than
accepting the label: the step first runs the tripwire unmodified and requires exactly one passing test; it then
sets `SOLO_CI_INJECT_TEST_FAILURE=1`, requires the injected run to **exit non-zero**, requires the
`SOLO_CI_TRIPWIRE_INJECTED_FAILURE` diagnostic and exactly one failed test — observed
`test result: FAILED. 0 passed; 1 failed; …` with `injected_exit=101` — and only then clears `LASTEXITCODE` and
exits 0. The internal `FAILED` is the tripwire's *control*, and the step's own conclusion is `success` because the
control behaved as required. Both N102 gates are unedited, fail-closed and passing; the workflow object is
identical at base and candidate; nothing was reordered, skipped, filtered, weakened or made `continue-on-error`.
**`C-3` is discharged.** That establishes reachability and execution on this candidate; it establishes **no** N102
resolution fact (§8.7).

### 4.3 The mandatory unchanged two-host gate set: **NOT SATISFIED**

The `ubuntu-24.04` job `158650931243` is `conclusion=failure` with **73 steps: 15 success, 57 skipped, 1 failure**.
The single failure is step 17 `Test (workspace, all targets, locked)`, started `14:10:56Z`, failed `14:13:18Z`;
there is no second failure anywhere in the job. Because step 17 failed, the Linux halves of steps 18–71 are
`skipped` — **aborted, not host-inapplicable** — so the two-host gate set is incomplete at this candidate. The
order requires the unchanged two-host gate at the exact candidate; the plan §1 gate set is therefore **not**
delivered, and the obligation to record a complete gate set or an honest `not run` is met only in the negative
sense that the submission records the failure honestly and does not present it as a pass.

Step 17 runs `cargo test --workspace --all-targets --locked --no-fail-fast`, so the workspace suite did run to
completion on Ubuntu and every target reported; the failure is a single test result within it (§8). The
candidate's own two targets passed on that same host in that same step — `publication_artefact_framing` 6 passed
and `publication_artefact_payload_framing` 2 passed, both at `14:12:15.150Z`–`14:13:16.558Z`.

**This is the limb that fails.** Nothing else in the verification set does.

### 4.4 `A1` — candidate-specific security snapshot: SATISFIED, candidate-specific and time-bound

Verified from both raw job logs, independently of the submission's extract:

| Element | `ubuntu-24.04` | `windows-2025` |
|---|---|---|
| Scanner and provenance | `cargo-deny 0.20.2`; archive `cargo-deny-0.20.2-x86_64-unknown-linux-musl.tar.gz`, sha256 `9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f`; version asserted by the workflow after extraction | `cargo-deny 0.20.2`; archive sha256 `975a22143262fd27476d19ee00c7af67978426e40e1dee94eed6bbade1cf87dc`; version asserted by the workflow |
| RustSec database | commit `6c06395c4661f1b5e775137d274fe4a5b7bab578`, commit date `2026-12-23T11:09:34+01:00` | same commit and date |
| Exact query (fetch) time | `2026-12-23T14:10:25Z`, scan immediately after | `2026-12-23T14:10:40Z`, scan immediately after |
| Raw counts, four classes | `advisories ok: 0 errors, 0 warnings, 0 notes`; `bans ok: 0/0/0`; `licenses ok: 0/0/102`; `sources ok: 0/0/0` | identical |
| Applicable after triage | **0** — the 102 licence notes are cargo-deny informational inventory of the locked graph, not findings | **0** |
| Negative control | step 11 `RUSTSEC-2026-0009` throwaway-manifest probe → `advisories FAILED: 1 errors`, exit 1 as designed; scope is a deliberately vulnerable throwaway manifest, and it is **not** a finding about this candidate | Ubuntu-only step; recorded `skipped`, never as a pass |

The scan covers all four classes over the **unchanged locked graph** (`Cargo.lock` blob `77f21645…`, identical at
base and candidate), with `deny.toml` byte-identical and fail-closed. **Limits, stated so nothing is over-claimed:**
the clearance is **candidate-specific and time-bound**, not a standing clearance; **`F1`–`F6` remain undisposed**,
including `F6` (`cargo-deny 0.20.2` against 0.22.3, a scanner that may lack newer detection behaviour); and **no
OSV-style version-exact query was run and none is invented**. The `R2` disposition at this candidate is that no
advisory hold arises.

**Finding 2 result: NOT SATISFIED IN FULL.** `C-2`, `C-3` and `A1` are satisfied; the mandatory complete two-host
gate set is not, and the failure is attributable to no candidate byte.

## 5. Finding 3 — overall order acceptance: NOT ACCEPTED

`M1-02` is **not accepted as delivered**. The order's technical objectives are achieved at the exact candidate,
but the order also requires the unchanged two-host gate set at that candidate (§8.5 of `M1-02-EX` r3, and the
`C-3` limb's own independence requirement), and that gate set is incomplete. An acceptance that overlooked the
incomplete gate would be a silent waiver of a mandatory limb, which `G10` and §4.9 condition 1 forbid.

What the delivery nevertheless establishes, and what it does not:

- **Established.** The re-founding is exact: two accepted test blobs, byte-identical, on the current integrated
  tip, with a single parent, a two-path addition-only diff, and fast-forward eligibility intact. Every technical
  criterion in `AC1`–`AC8` with `C1`, all twelve `AC5-P` items, `C2-1`/`C2-2` and the non-reopening of `E1`/`E2`
  holds at the exact candidate on both hosts. `C-2` and `C-3` are discharged.
- **Not established.** A complete, green, two-host verification of the candidate. The Ubuntu failure is
  unexplained (§8.3) and its cause is not attributable to the candidate or exonerated by it.

The consequence for the attempt ledger is EP's to record and mine to state: **technical attempt 3 of 3 is
CONSUMED and, on this disposition, a failed final attempt.** The counter is not reset, the objective is not
renamed, and no clean ledger is manufactured.

## 6. Finding 4 — integration readiness: NOT READY

- **No integration authority exists or is conferred here.** Integration requires a separate authorisation naming
  this exact candidate and the expected target tip, and it can be a fast-forward only while
  `solo-wo-118-avif-v4-r01` has not advanced. At this review the remote tip is still `2e64439…`, so the object
  condition for a fast-forward holds — but the authorisation condition does not, and acceptance is not
  integration.
- **On this disposition, integration is not available at all**, because a disposition other than unqualified
  acceptance is not a basis on which EP may seek the separate integration authorisation (§4.32.5). That is a
  consequence of the verification limb, not of the candidate's bytes.
- **M1-03 and unaffected product progression are preserved.** `M1-03-EX` r2 remains AUTHORISED–EXECUTABLE and
  N102-FREE at `S15 record_revision 3`, with its candidate ref still absent at the remote. The prospective
  interaction is unchanged and is worth restating because it now has a live consequence: whichever of `M1-02` and
  `M1-03` integrates first advances the target tip, so the other must re-found its candidate on the new tip and
  its own integration authorisation must say so. Nothing in this report holds, delays or re-scopes `M1-03`, and
  `M2-01` depends on `M1-03` and `M1-04`, not on this review.

## 7. The single disposition, and why not the other three

**Disposition: `ACCEPT IN PART`.**

- **Not `ACCEPT`.** The commission forbids an unqualified acceptance while the two-host gate set is incomplete,
  and it is incomplete.
- **Not `ACCEPT WITH CONDITIONS`.** That option requires named, **dischargeable** conditions, each with the
  evidence that would discharge it. The only evidence that would discharge the failed limb is a green two-host
  run at this candidate, and every route to it is closed: a re-run or retry of the failed CI run is a retry to
  obtain a green result, expressly prohibited; a fresh dispatch is a reproduction-class act governed by §4.9
  condition 4 and needs its own bounded authority; and no fourth technical attempt exists. A condition that
  cannot lawfully be discharged is not a condition — it is an unmet obligation, and naming it as a condition
  would soften the finding.
- **Not `REJECT`.** No criterion and no limb fails in a way that says the candidate cannot be accepted as
  delivered. The candidate is exactly the previously accepted deliverable, re-founded byte-identically; the
  failing test and the production module it exercises are byte-identical at base and candidate and lie outside
  the two-path delta; and the same test passed at the base revision about an hour earlier. `REJECT` would
  misattribute an unexplained environmental or pre-existing condition to the delivery.

`ACCEPT IN PART` is therefore not a compromise between positions: it is the only disposition the evidence
supports, and it carries the full escalation consequence of a failed final attempt.

## 8. Separate finding — the Ubuntu `N093` step-17 failure

### 8.1 The available facts, established independently

| Fact | Value verified in this run |
|---|---|
| Run / job / step | `51352335822` attempt 1 → `verify (ubuntu-24.04)` job `158650931243` → step 17 `Test (workspace, all targets, locked)`, `14:10:56Z` → `14:13:18Z`; the job's **only** failed step of 73 |
| Test identity | `n093_01_the_real_parent_terminates_its_owned_group_and_observes_the_descendant`, `#[cfg(target_os = "linux")]`, `crates/solo-cli/tests/media_worker_host_smoke.rs:1694`; assertion at **1700** |
| Verbatim failure | `panicked at crates/solo-cli/tests/media_worker_host_smoke.rs:1700:5: assertion `left == right` failed: the group proof must succeed: stdout="" stderr="error: MEDIA_HOST_PROBE_REFUSED: HOST_DESCENDANT_UNVERIFIED\n" left: Some(3) right: Some(0)` |
| Suite result | `test result: FAILED. 85 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.92s` |
| File and module bytes | test file blob `f1b48818…` and production module blob `e9b81818…`, **byte-identical at base `2e64439…` and candidate `14c7670c…`**; the failing test lies **outside** the candidate's two-path delta |
| Refusal origin | `SmokeRefusalV1::HostDescendantUnverified` (token `HOST_DESCENDANT_UNVERIFIED`, `media_worker_host.rs:485`) is raised by `validate_group_attempt_v1` — guard at `1914–1919`, `return` at `1918` — when `descendant_nonrunning` is false, or `descendant_start_before == 0`, or the descendant's start-time identity changed between the two observations (and at `3733` in the probe path): **the proof could not establish that the same descendant process had stopped**, not that a signal failed to be sent; the log does not say which of the three conditions fired |
| Candidate's own targets | passed on the **same host in the same step**: `publication_artefact_framing` 6 passed, `publication_artefact_payload_framing` 2 passed |
| Windows | job `158650931805` passed in full — **but this says nothing about `n093_01`**: the test is Linux-only, and the Windows run of the same suite reports `82 passed; 0 failed` against Ubuntu's 86 cases, the difference being the four `n093_0*` Linux-only cases |
| Retries | **none**: the branch holds exactly one run, `run_attempt = 1` |

### 8.2 The verification obligation is not satisfied

The order requires the unchanged two-host gate set at the exact candidate, with both N102 gates unedited and
fail-closed, and either the plan §1 gate set or an honest `not run` record. The Linux job aborted at step 17 and
the Linux halves of steps 18–71 were skipped. **The obligation is therefore not satisfied**, plainly and without
qualification; the verdict at §5 follows from that fact and from nothing else.

### 8.3 Causation is not established — and neither label applies

No host-load, kernel, cgroup, `proc`-mount or concurrency instrumentation accompanies either run. No retry,
re-run or reproduction was performed, so the failure's **frequency is unknown** and any dependence on runner
state is unknown. I therefore **do not** call this a flake, and I **do not** call it a candidate defect. It is an
observed, single, unexplained refusal in the descendant-observation path, in a file and module that this candidate
does not touch.

Two mechanisms are worth recording as *possibilities only*, because they shape any future bounded scope and neither
is evidence of anything now. First, the probe's own `descendant_start_before == 0` / start-identity-stability test
is exactly the kind of `/proc` observation that a busy or differently-mounted runner can perturb — the same area
`NF-05` already records as an open GAP. Second, step 17 runs each test binary with the harness's default
parallelism, so `n093_01` runs concurrently with the suite's other process-spawning cases; adding two test targets
to the workspace does not change that intra-binary concurrency, but it does change what the host has done
immediately beforehand. Neither possibility is established, and an explanation offered now would be speculation.

### 8.4 The comparator's exact use, and its limits

Comparator run `51339706538` attempt 1 (head `2e64439…`, created `2026-12-23T13:07:06Z`) is `success` with
`verify (windows-2025)` `158607537017` and `verify (ubuntu-24.04)` `158607537398` both `success`, step 17 included.
That establishes **one** thing: the failure is **not deterministic on the base revision**. It is **not** M1-02
acceptance, **not** a `C-3` fact, and **not** any N102 fact. It also does not establish that the candidate is
innocent — only that the same bytes passed an hour earlier in one run.

### 8.5 The §4.9 condition-5 classification — I **agree** with EP's reading, with one recorded caveat

Condition 5, byte-identical and binding, reads: *"**Reopening triggers:** any observed N102 failure in CI on the
baseline line, or any change touching the media-worker isolation/probe path, requires the risk to be re-examined
under a fresh authorised order."* Applied on its own terms:

- **Second limb — no change touching the media-worker isolation/probe path.** Not engaged, and the proof is
  object-level rather than argumentative: `media_worker_host.rs` is blob `e9b81818…` and
  `media_worker_host_smoke.rs` is blob `f1b48818…` at **both** the base and the candidate, and the candidate's
  whole delta is two added test files in two other crates. There is no change to touch that path.
- **First limb — no observed N102 failure in CI on the baseline line.** Not engaged, on two independent grounds.
  *First*, no N102 case failed anywhere: the N102 gates are the six required canaries and the twelve
  event-identity repetitions at Windows steps 56/57, and both steps passed on this candidate. `n093_01` is a
  **different** proof — the `N093` group-ownership/descendant observation — and its failure is not an N102
  failure. *Second*, even if one treated the whole media-worker host suite as N102-relevant, the observed failure
  is at the **candidate** revision, while the baseline line's own run passed step 17 on both hosts. Neither the
  letter nor the purpose of the condition is met by a candidate-line failure of a non-N102 case.
- **The risk is nevertheless not resolved, and I record that expressly.** Condition **2** still forbids
  describing the intermittency as resolved, fixed or closed; condition **1** keeps steps 56/57 mandatory and
  fail-closed on every verification of that path; condition **4** keeps any reproduction behind a fresh authorised
  bounded order with its own budget, stop rule and host-load record. Nothing here weakens any of them, and this
  review asserts **no** N102 fact and does **not** reopen N102's formal closure.
- **The caveat, stated so the agreement is not read more broadly than it is.** The refusal token is raised by the
  same confined-host module whose isolation behaviour the N102 gates exercise, and it arises in the
  `/proc`-descendant observation area that `NF-05` already carries as an open GAP. That overlap makes the finding
  **materially relevant to robustness and to `NF-05`'s currency**; it does not engage condition 5, because
  condition 5 is written about a failure *on the baseline line* and about a *change* to that path, and neither
  exists here. A passing Windows repetition or a non-reproduction must not be converted into resolution, and I
  convert nothing.

### 8.6 Is a separate bounded order required? Recommendation, and the smallest useful scope

**No separate `N093` order is required as a precondition to disposing of M1-02**, and I neither issue, request nor
authorise one. The reasoning is technical:

1. The disposition at §5 does not depend on attribution. It depends on one fact — the two-host gate set is
   incomplete — which is already established, and further investigation cannot change that fact for this
   candidate.
2. §4.32.4's contingency is **not** met on the evidence: **(a)** attribution to the media-worker isolation/probe
   path is not established (the refusal *originates* there, which is not the same as the defect *being* there);
   **(b)** no baseline-line failure is established — the comparator passed step 17 on both hosts; **(c)** no change
   to that path is shown to be necessary. EP's reading of its own contingency holds against the facts.
3. An order written before attribution would be an unbounded experiment, and any reproduction inside it would
   fall under condition 4 with its own budget, stop rule and host-load record.

**If** the Owner or EP later decides attribution is needed — for example because `NF-05`'s currency must be
advanced, or because a future acceptance is to rest on a green two-host gate — the smallest useful scope I can
identify is:

- **Subject:** `n093_01_…` only, at the exact revision where it failed, with the parent module and test bytes
  unchanged, on the `ubuntu-24.04` runner family.
- **Question:** does the refusal depend on execution concurrency or host state? The discriminating observation is
  the same single test under (i) the harness's default parallelism, exactly as step 17 runs it, and (ii) explicit
  `--test-threads=1`, repeated a bounded number of times, with T0, load average, `proc` mount options and the
  probe's own observed identity pair recorded.
- **Evidence needed for a corrective decision:** whether the refusal reproduces at all; whether it correlates with
  concurrency or host load; **which** guard fired — `descendant_nonrunning` false versus `descendant_start_before
  == 0` versus a changed start identity, which the current log does not distinguish; and whether the same
  behaviour appears at the base revision under the same conditions.
- **Prohibitions it must carry:** no product change, no gate edit, no test suppression or retry-until-pass, no
  weakening of steps 56/57, and its own REV readiness, outcome review and closure route.

That is advice. It authorises nothing, starts nothing, and no Actor may treat it as a standing authority.

### 8.7 Independence from N102

`M1-02` inherits nothing from the N102 resolution and closure. No N102 gate result, run identity or limb is
evidence about M1-02, and the N102 closure at `.docs/reports/S51/ep-n102-resolution-01-closure/execution-report.md`
with execution plan §4.30 is **context only**. Conversely, nothing here is evidence about N102: steps 56/57 passing
on this candidate is a `C-3` reachability fact, not a resolution fact, and N102's formal closure stands untouched
by this review. `NF-05` remains an open GAP and is nowhere treated as a pass.

## 9. Attempt accounting, escalation and the decision now required

- **Attempt ledger.** Attempt 1 produced `129b9df0…`; corrective attempt 2 produced `1f33e5fc…`; attempt 3 produced
  `14c7670c…` and is **CONSUMED**. The counter is not reset, the objective is not renamed, and no clean ledger is
  manufactured.
- **Consequence of this disposition.** `ACCEPT IN PART` is not an unqualified acceptance, so under §4.32.5 and
  `AGENTS.md` decision rule 2, **attempt 3 is a failed final attempt** and the escalation and exhaustion rules
  apply **as written**, routed to **Owner / MCA through EP**. **No fourth technical attempt exists or may be
  authorised**, by this review, by EP, or by any relabelled repetition of the same objective.
- **Checkpoint preserved for the escalation** (decision rule 2 requires it to survive):
  - *Objective:* M1-02 — residual physical mapping/no-overwrite and independent candidate framing on the
    immutable v4 artefact/store.
  - *Failed criterion:* the mandatory complete two-host gate set at `solo-wo-m1-02-r03@14c7670c…`; the Linux job
    `158650931243` of run `51352335822` attempt 1 failed at step 17, and the Linux halves of steps 18–71 were
    skipped. `C-2`, `C-3` and `A1` are discharged; `AC1`–`AC8` and all twelve `AC5-P` items hold.
  - *Cause:* **not established.** No instrumentation, no retry, no reproduction; frequency unknown; explicitly
    not labelled a flake and not labelled a candidate defect.
  - *Options available to the Owner / MCA:* (i) decide that M1-02 is disposed of on the technical outcome with the
    incomplete two-host gate recorded as a carried verification limitation — an acceptance-basis decision that is
    reserved and that I do not take; (ii) authorise a separate bounded `N093` attribution order of the kind
    outlined at §8.6, independent of M1-02, and decide afterwards whether any lawful verification route to a green
    two-host gate exists; (iii) hold M1-02 and leave `M1-03` and unaffected progression to run.
  - *Resume gate:* no resumption of M1-02 delivery work on the same objective is available. Any future
    verification of this candidate, and any acceptance resting on an incomplete gate, requires a recorded
    Owner/MCA decision with EP's escalation on the record.
- **What this review does not do.** It does not reset the counter, rename the objective, authorise a fourth
  attempt, authorise a re-run or reproduction, waive or weaken any gate, accept the order, integrate, retire,
  close, release or promote anything, or take any Owner-reserved decision.

## 10. Preserved obligations — none converted into a pass

| Item | Status after this review |
|---|---|
| **`NF-05`** — Linux `/proc`-descendant confinement row | **OPEN GAP.** Never a pass, never waived, never an M1-02 gate. The §8 refusal occurred in the same observation area and is **not** treated as evidence either way about `NF-05` |
| Mandatory N102 risk and all seven binding AC4 conditions (§4.9) | **UNCHANGED and in force**, condition 5 applied as written at §8.5, condition 2 unrelaxed, condition 4 still governing any reproduction |
| `F1`–`F6` currency and support findings | **UNDISPOSED.** `F6` (`cargo-deny 0.20.2` vs 0.22.3) is live and is restated with the A1 snapshot |
| `D-PIN-01` / S50 | `record_revision: 5`; unchanged, not read as authority, not edited by this run |
| `D-1` workspace authority | **unresolved, Owner-routed**; not repeated — no clone, worktree or alternate root was created |
| Permanent-checkout reconciliation | **open, Owner-routed**; the one established checkout was preserved exactly as found |
| Model-framework governance matter | **open**; `.seaop/` untouched, and §4.9's seven clauses remain byte-identical |
| Owner-reserved `D-Target`, release, deployment, paid processing | **untouched**; `main` remains `7b36b249…` |
| `PUBINC-F01` (MAJOR) and the §4.18/§4.19 controls | **applied** in full to this publication; the identifiers, readback and cleanup are returned outside this published set (§4.18.3) |
| Attempt-1, attempt-2, C-1 slots and the N102 closure evidence | **preserved**; nothing retired, no G11 deletion performed |
| The §8 Ubuntu failure | **OPEN, UNEXPLAINED, UNATTRIBUTED.** Recorded, not retried, not classified, not waived |

## 11. Work product, scope and hygiene

- **Changed paths, this run.** This report and its `evidence/` companions only, on `seaop/communication`. No
  product, test, fixture, manifest, lockfile, workflow, gate, corpus, crate-root or shared-harness file changed;
  no plan, state, assignment or handoff changed; no record retired.
- **Declared normalisation.** Every file authored by this run was normalised to **UTF-8, no BOM, LF** before being
  hashed and published, and each written blob's content was then compared byte-for-byte with the authored file.
  The normalisation is stated rather than assumed; it is encoding and line-terminator only and changes no
  character of any record.
- **Evidence independence.** The CI metadata was read from the API, and the raw job logs were downloaded and
  searched in this session; the step census, the per-target `Running`/`test result:` pairs, the `m1_02_payload`
  lines, the A1 counts and the `n093_01` panic text quoted here were all read from those logs, not from the
  submission's extracts. The two compact companions published with this report record what I derived.
- **Scratch containment.** All scratch — extracted candidate and base source bytes, workflow object, both raw
  logs, the isolated index and the census output — lived under the authorised run directory
  `.temp/rev-m1-02-review-03/` and was removed before return, with its absence verified. No system-temp path was
  used, so there is no run-owned system-temp residue. Nothing was retained across runs.
- **Workspace and index preservation.** The normal index was used for all ordinary inspection and remains active
  and intact; the isolated publication index lived inside run scratch, outside `.git/`, was seeded from the exact
  re-read communication parent, and was removed with `GIT_INDEX_FILE` unset before any final status check. The
  worktree, local `HEAD`, every local branch, ignored files and the Owner-reserved references were preserved; the
  only reference effect was the single authorised forward advance of `refs/heads/seaop/communication`.
- **No self-attestation.** Per §4.18.3 this file states no commit, tree or blob identifier of its own publication,
  no post-publication readback and no post-publication cleanup result. Those are returned to the Owner outside
  the published set.
- **Stale local reference, reported and not moved.** The local branch `refs/heads/solo-wo-118-avif-v4-r01` stands at
  an older revision while the remote is `2e64439…`. The divergence pre-dates this run, is documented in the plan
  as the stale ancestor, and is **not** mine to move; no reference under Owner reservation was touched.

## 12. Next route

**Return to EP** with this decision. EP consumes it without self-accepting: on a disposition other than
unqualified acceptance, EP records attempt 3 as a failed final attempt and escalates to **Owner / MCA** under
`AGENTS.md` decision rule 2 with the checkpoint at §9. `M1-03` and unaffected product progression are preserved and
are not held, delayed or re-scoped by this review. No integration, closure, retirement, release or promotion
follows from anything here.

**Evidence companions published with this report** (`.docs/reports/S14/rev-m1-02-review-03/evidence/`):

- `independent-ci-facts.txt` — the run, job and step facts, both host tallies, and the per-target census I derived
  from the API and the two raw job logs.
- `independent-raw-ci-lines.txt` — the raw A1 security lines for both hosts, the negative control, the `n093_01`
  failure lines, the refusal-origin lines in the production module, and the step-63 tripwire control lines.
- `independent-object-and-source-checks.txt` — the object, blob, ancestry and preserved-identity checks, the
  workflow gate facts, the pinned fixture digests re-derived from candidate bytes, the prohibited-helper and
  hard-coded-value searches, the AC6 refusal-distinctness lines, and the framework-pack integrity result.
