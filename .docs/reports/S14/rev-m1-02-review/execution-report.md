# Execution report — REV M1-02 independent outcome review with explicit AC5 disposition (S14, review attempt 1)

## 1. Run identity, authority and scope

- **Role / class / milestone / stream / attempt:** REV, Standard independent outcome review, M1-02, stream S14, review attempt 1. Mode `local-only`, **product-read-only**. Executes `.docs/assignments/M1-02-REV-REVIEW-01.md` r1 **AUTHORISED** with `.docs/handoffs/HO-M1-02-REV-REVIEW-01.md`. It grants no integration, deployment, release or `main`-promotion authority, and it is not the subject order under review.
- **Subject order under review:** M1-02 (`.docs/execution-plan.md` r18 §4.2), executed under `.docs/assignments/M1-02-EX.md` r1 AUTHORISED.
- **Model route (G09 disclosure):** `MODEL RECOMENDED: deepseek-v4.1-flash` per Owner direction. The model, provider, catalogue tag, entitlement and credits **actually serving this session are not observable from inside the run** and are not claimed. No catalogue check, provider fallback, provider switch or paid processing was performed. **Independence:** this reviewing session is distinct from the EX session that produced the candidate; no work product in this candidate was authored here, and no self-review occurred.
- **Authorised writes:** this report slot only — `.docs/reports/S14/rev-m1-02-review/execution-report.md` — published to `seaop/communication` by local Git with an isolated index under `.temp/rev-m1-02-review/`. No product, test, fixture, manifest, lockfile, workflow, `deny.toml`, pin, plan, state, assignment or handoff write; no retirement; no build, test, lint, `cargo-deny`, advisory scan or CI dispatch.
- **Environment:** Microsoft Windows NT 10.0.26300.0; PowerShell 7.7.1; Git 2.56.0.windows.3; Python 3.13.17 (used only for read-only digest/JSON verification in run-owned scratch; nothing installed). Date 2026-12-21.

## 2. Entry validation

All checks performed against Git objects, not the stale working tree.

| Item | Required | Observed |
|---|---|---|
| Repository | `provelopment/provelopment-foundation-solo` | `origin` fetch/push URL matches |
| Permanent root | one established checkout | `C:/Users/Sean/Documents/Provelopment/00.foundation-solo`; `HEAD b0541a2` on `seaop/communication`, behind 29 |
| Live communication tip | `26d95505b79f697cd1c49b3b78b6647ce8bd6fa0` | `origin/seaop/communication` = `26d95505…` — **match** |
| Candidate tip | `129b9df017146f2df440db60f00698176a13ee17` | `origin/solo-wo-m1-02-r01` = `129b9df0…` — **match** |
| Base tip / tree | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` / `6ba6d6b5…` | exact match, unchanged |
| `main` comparator | `7b36b2495cc4f4132caf25705f8d8be5d03d2611` | unchanged |
| Framework manifest | version `0.9-pilot`, 32 declared entries, SHA-256 over raw Git bytes | **32/32 matches**, 0 mismatches, exact inventory equality (`AGENTS.md` + every `.seaop` file except `manifest.json`; 32 live = 32 declared, no extra, none missing) |
| S14 state | `record_revision: 4`, `submitted-for-review`, actor `REV`, attempt 1 | exact match; workspace `solo-rev-m1-02-review`; `candidate_sha 129b9df0…` |
| S50 state | `record_revision: 5`, `submitted-for-review`, actor `OWN` | read, unchanged |
| Assignment / handoff | present, consistent, `AUTHORISED` | consistent; subject order distinguished from receiving assignment |
| Exclusivity | no competing M1-02 outcome-review order | `.docs/assignments/` at the parent holds only `D-PIN-01-MCA-01`, `M1-02-EX`, `M1-02-REV-READY-01`, `M1-02-REV-REVIEW-01` |
| Report slot | allocated and absent | `.docs/reports/S14/rev-m1-02-review/execution-report.md` **absent** at `26d95505` (that tree holds only `ep-m1-02-authorisation/`, `ep-m1-02-review-authorisation/`, `ex-m1-02/`, `rev-m1-02-ready/`) |

**Historical-reference inconsistency (recorded as note N1, non-material).** The assignment's stop conditions and the handoff name `585dfc47…` as the live communication tip, whereas the current authorised tip is `26d95505…`. Independently verified: `26d95505` has exactly one parent, `585dfc4732c3d4d49151580b8e17ee2d4ee189ad`. The intervening publication is EP's own authorisation commit (five documentation paths: the review assignment, its handoff, the EP run report, S14 `record_revision: 4`, and `.docs/execution-plan.md` r18). It **does not** change the subject technical order: candidate, base, candidate tree, production blob, workflow blob and target tips are identical before and after it. No authority conflict arises, so no reconciliation block applies; the stale reference is recorded rather than silently overridden.

## 3. Candidate identity and scope verification (independent)

| Property | Required | Observed (independently) |
|---|---|---|
| Ahead / behind base | 5 ahead, 0 behind | `git rev-list --left-right --count cbfc2ffe...129b9df0` = `0 5` — **confirmed** |
| Diff | exactly one added file, 1,313 insertions, 0 deletions | `A crates/solo-adapters/tests/publication_artefact_framing.rs`; `1 file changed, 1313 insertions(+)` — **confirmed**; no modification, deletion or rename |
| Candidate tree | `52cf6fe3d327bd855bcdf71229146915bd79ea3c` | exact match |
| Base tree | `6ba6d6b5447624e006340540ff59856074e23fe5` | exact match |
| Test blob | `4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3` | exact match |
| Production blob | unchanged `5748f8590bbe86350ca7d6e46da0558bb905b6ec` | identical at base **and** candidate — **zero production delta confirmed** |
| Workflow blob | `8933fb2f1e0363962b62d49339e501428059439a` | unchanged at base and candidate |
| `governed_v2_package.rs` | unchanged `0e112f42129f9772ebbd635a1f27662fa8a4bd48` | unchanged |
| Commit chain | five non-forced commits | `8c2eea3f → e84b41d8 → 9505f692 → 0b04b982 → 129b9df0`, all fast-forwards |
| Target advancement | none | `solo-wo-118-avif-v4-r01` still `cbfc2ffe`; `main` still `7b36b249` |

The test target was read in full (1,313 lines): six `#[test]` functions, **zero `#[ignore]`**, its own canonical serializer (`independent_body`, `independent_inventory`) and its own FIPS 180-4 SHA-256 (`mod independent_sha256`). The production module was inspected directly: `PUBLICATION_ARTEFACT_PROFILE_V1`, `PUBLICATION_ARTEFACT_GRANTS_SERVING_AUTHORITY`, the `inventory-sha256` trailer, `fn load_expecting`, the `pub fn store(&self, root: &Path)` / `pub fn load(root: &Path)` / `pub fn load_expected(…)` signatures (no default-root concept), all nine AC1-named in-file tests, `root-unsafe` and `parent-untrusted`, and the in-file `a_root_beneath_a_symlinked_parent_is_refused_as_unsafe` — all present in the **unchanged** blob.

**Independence grep (candidate target only).** `inventory()`, `inventory_sha256()`, `html_sha256()` and `publication_artefact_sha256_v1` appear **only** in doc comments (lines 8, 477, 478) — never as a call. The single production digest call is `solo_application::sha256_media_worker_bytes_v1(&bytes)` at line 296, used to assert the copied fixture catalogue equals the approved digest `ad8ea718…`; it is a fixture-integrity cross-check on the **input catalogue**, not an expectation of the artefact under test, and it is disclosed as such.

**Inspection caveat (mine, not the candidate's).** `git archive | tar -x` on this Windows host applies EOL conversion, so the materialised scratch tree is not byte-exact for text files. Every digest, blob and JSON check below was taken from `git cat-file blob <commit>:<path>`, i.e. the authoritative Git bytes. A first-pass digest mismatch traced to this artefact was resolved against the authoritative blob (628 bytes, **CR = 0**), which hashes correctly.

## 4. AC1–AC8 disposition matrix

### AC1 — Framing and trusted digest boundary unchanged — **SATISFIED**

*Required property:* v4 profile constant, `grants_serving_authority` value, inventory format and `load_expecting` trust order unchanged against `cbfc2ffe…`, provable by a region-restricted diff; the nine named in-file tests and `governed_v2_package` unmodified and green.

*Exact evidence:* production blob `5748f8590bbe86350ca7d6e46da0558bb905b6ec` at **both** ends — the diff `cbfc2ffe..129b9df0` contains **no production path at all**, so every region of the module is unchanged by construction, a stronger proof than a region-restricted diff. All nine named test functions resolve in the blob. `governed_v2_package.rs` blob `0e112f42…` unchanged and executed in the workspace test step on both hosts (`Running tests/governed_v2_package.rs` at 11:26:16Z Linux and `Running tests\governed_v2_package.rs` at 11:28:41Z Windows in `run-50789902223.log`). Library suite `test result: ok. 182 passed; 0 failed` (Linux, 11:25:46Z) and `ok. 184 passed; 0 failed` (Windows, 11:27:40Z).

*Independent observations:* the target also asserts the profile and grants values against its **own** literals (`EXPECTED_PROFILE_V1`, an explicit `bool` binding) in `m1_02_ac1_ac8_framing_constants_and_honest_capability_limits`, and all eight refusal tokens against `kind.token()`. The host-gated 182/184 difference is explained by host-conditional in-file tests, not by a suppressed test.

*Limitations:* none material. *Correction required:* none.

### AC2 — Independent expected identity — **SATISFIED** (within the stated limit)

*Required property:* author the expected inventory text and its digest by hand inside the new file, with no call into the production derivation path; record the digest and text; prove the positive and the negative (one-character change refused).

*Exact evidence:* `independent_body` (lines 480–551) composes the text row by row from typed public accessors; `independent_inventory` (554–563) appends the `inventory-sha256` trailer computed by `independent_sha256::to_hex`; `assert_store_is_exactly_what_was_authored` (567–624) compares the **stored `inventory.txt` bytes** with the authored text, recomputes the digest over exactly the stored **body** (`stored[..body_end]`), and checks the trailer is the canonical trailer of that body. Positive: `load_expected(&root, &digest)` accepts and the reload is compared field by field, plus `independent_inventory(&reloaded) == independent_inventory(&artefact)`. Negative: `changed[0]` flipped, `assert_ne!` guards the mutation, then `CorruptRecord` / `corrupt-record` / `expected-inventory-digest` — asserted, not narrated.

*Digest reproducibility (my own re-derivation from the authoritative blob):* the committed `evidence/attested-inventory-text.txt` is 628 bytes with CR = 0; its body (everything before the `inventory-sha256` field, including the trailing newline of the final row) hashes under Python `hashlib` to **`f81e291ab56e088b920f5bb148f2e55909928626493d82cdac47b46f30a8c7a7`** — exactly the trailer value, exactly the `ac2_ac3`/`ac4` `default_inventory_sha256` value on **both** hosts, and exactly the digest the target emits in the `ac2_authored_inventory` line. The nondefault/twin identity `b1247b5fe73255e626556b5d8a39fa56cddfa4c03edc240643bf6193c31923e5` is likewise identical on both hosts. Byte-identical digests across hosts is also a determinism observation.

*Limitations (stated, not waived):* the `record` and `media` branches of `independent_body` read `record.output_sha256()`, a production-provided field, and neither branch is exercised by these graphic-free fixtures (the evidence text carries no `record` or `media` row; the target asserts `page.records().is_empty()`). Independence is established for the exercised shape (profile/candidate/manifest/pin/required/page + trailer), **not** for record or payload rows. *Correction required:* none for AC2 as authorised; the limit matters only for the corrective route in §9, which must author its own independent payload expectation.

### AC3 — Preferred/default root — **SATISFIED**

*Required property (with C1):* store and reload at the explicit `publication-default` root beneath an isolated test-owned parent, with its own hand-authored identity, asserting exact reloaded bytes, digest, inventory and payload set.

*Exact evidence:* `StoreParent::new` creates a **private** (`0o700` on unix) uniquely named parent under the test-owned scratch root; `parent.root("publication-default")` only joins a name and **creates nothing**; the test asserts `!root.exists()` before the store, so the store's exclusive create is what makes the root ("absent before, present after" observed, not assumed). Reload compares candidate, manifest, pin, required owners, and per-page owner/URL/origin/site-base/visibility/bytes; the payload set is compared exactly (`expected` vs the `media/` listing, both empty here); a one-character change is refused `corrupt-record` / `expected-inventory-digest`.

*Limitations:* the payload set is empty by fixture design (see AC5). *Correction required:* none for AC3.

### AC4 — Nondefault root, no implicit fallback — **SATISFIED**

*Required property:* the same at `publication-custom` under the **same** parent, supplied as a different explicit argument, with its own exact independent identity, and a load supplying the other root's expectation must refuse rather than succeed by discovery.

*Exact evidence:* both roots are siblings under one `StoreParent`; two distinct artefacts (different Entity labels, canonical origins and Markdown bodies) yield distinct manifest, candidate and inventory digests (`assert_ne!` on all three); each root reloads against its own identity; **both** directions of cross-expectation are refused `CorruptRecord` / `corrupt-record` / `expected-inventory-digest`. AC3 and AC4 are demonstrably two configurations, not one run twice: different tests, roots, fixtures and digests.

*Limitations:* the module holds no default-root concept at all (`pub fn store(&self, root: &Path)` and `pub fn load(root: &Path)` are the whole interface), so "no fallback" is structurally true as well as behaviourally asserted. *Correction required:* none for AC4.

### AC5 — Twin-root independence — **PARTIALLY SATISFIED: payload-bytes clause UNMET**

*Required property (AC5 read with binding C1):* two distinct explicitly supplied roots, each holding its own independently identifiable artefact with **distinct candidate digest, manifest digest, inventory digest, Page bytes and payload bytes**, no cross-root identity leakage; a cross-root load in both directions refused `corrupt-record` / `expected-inventory-digest`.

| C1 identity dimension | Demonstrated on the exact candidate? | Evidence |
|---|---|---|
| candidate digest | **yes** | `assert_ne!(artefact_a.candidate_digest(), artefact_b.candidate_digest())`; `distinct_candidate=true` on both hosts |
| manifest digest | **yes** | `assert_ne!` on `manifest_sha256()`; `distinct_manifest=true` |
| inventory digest | **yes** | `f81e291a…` vs `b1247b5f…`; both re-derived by me |
| Page bytes | **yes** | `assert_ne!` on `pages()[0].html()`, and again on the reloaded pair; `distinct_pages=true` |
| **payload bytes** | **NO** | `assert!(artefact_a.media().is_empty() && artefact_b.media().is_empty())` — an emptiness assertion; evidence token `payloads=none[not-exercisable]`; **no payload is constructed at all** |
| cross-root refusal both directions | **yes** | `load_expected(root_a, digest_b)` and the converse, each `CorruptRecord` / `corrupt-record` / `expected-inventory-digest` |
| reload of each root | **yes** | `load_expected(&root_a, &digest_a)` and B, distinct reloaded Page bytes |

*Disposition: partially satisfied, payload clause unmet.* Four of the five identity dimensions and the cross-root refusal are established on admissible, candidate-specific evidence. The fifth — **distinct payload bytes** — is not demonstrated and cannot be inferred: the twins carry no payload, the assertion is that media is *empty*, and the test's own comment and the evidence token both record the dimension as not exercisable. Distinct Page bytes are **not** a substitute (the assignment forbids it and C1 names them separately). Successful CI on both hosts does not discharge it: a green run of an emptiness assertion is not evidence of an unconstructed property. The EX phrase "PASS with a recorded limitation" is therefore **not** convertible into an accepted criterion, and this review does not convert it.

**Consequence:** M1-02 cannot receive unconditional acceptance or closure. AC5's payload clause remains a live residual obligation of the order. The rework direction is §9.

### AC6 — Occupied/foreign-root refusal — **SATISFIED**

*Required property:* occupied root refuses `ForeignRecord` / `foreign-record` / `root-exists`, with pre-existing names and bytes recorded unchanged before and after; no overwrite, no partial adoption, no entry created; `Io`/`root-unsafe` and `Io`/`parent-untrusted` stay distinct facts.

*Exact evidence:* the occupied root is pre-populated with four entries the artefact never names — `owner-note.txt` (bytes `an owner file that must survive`), a foreign `inventory.txt`, a directory `existing/` and a nested `existing/kept.bin` — and **both** the root's own recursive entry set and the **parent's** entry list are captured before and after and compared equal (`directory_entries`, sorted `(relative name, bytes)` pairs, recursing into directories). Refusal asserted as `PublicationArtefactRefusalKindV1::ForeignRecord`, token `foreign-record`, detail `root-exists`. The untrusted-parent case sets `0o777` (or grants Everyone write via `icacls`) and asserts `Io` / `io` / `parent-untrusted` **and** `!untrusted_root.exists()`; the absent-parent case asserts `Io` / `io` with detail beginning `adopt-parent:` **and** `!absent_root.exists()`.

*Independent observations:* `root-unsafe` is not re-created by this target (it needs a host-level link/mount), but it remains a distinct `Io` fact in the module and is covered by the **unmodified** in-file test `a_root_beneath_a_symlinked_parent_is_refused_as_unsafe`, which I confirmed resolves in the unchanged blob. The evidence line states this explicitly (`unsafe=io/root-unsafe[preserved,covered-by-in-file-test]`) rather than implying the new target produced it.

*Limitations:* the Windows ACL fixture is applied with `icacls /grant *S-1-1-0:(W)`; the assertion is on the resulting refusal, which held on Windows. *Correction required:* none.

**Reviewer note N2 honoured:** the target asserts the **implemented** kind (`ForeignRecord`/`root-exists`) and the stale `store` rustdoc was **not** edited to match — provable by the production blob being byte-identical to the base, so no refusal semantics were changed to match prose and no prose was changed to match semantics.

### AC7 — Collision and mismatch refusals — **SATISFIED**

*Required property:* duplicate identity → `DuplicateRecord`/`duplicate-record`; mismatched inventory → `CorruptRecord`/`corrupt-record` with detail `inventory-sha256` or `expected-inventory-digest`; mismatched stored bytes or length → `CorruptRecord`/`corrupt-record`; unnamed record → `ForeignRecord`/`foreign-record`; named-but-absent record → `MissingRecord`/`missing-record`; no silent repair or substitution.

*Exact evidence:* seven cases, each on its **own byte-for-byte clone** of one pristine store, so no case can mask another. Two are deliberately hard — a self-consistent trailer (`write_self_consistent_inventory`) recalculates the trailer over the tampered body, so the store's own self-digest agrees and only a **semantic** check can refuse:

| Case | Tamper | Asserted result |
|---|---|---|
| 1 | extra `required` line duplicating an existing owner, trailer recomputed | `DuplicateRecord` / `duplicate-record` / the duplicated owner; repeated identically on a second load |
| 2 | one hex character of the stored candidate digest changed, trailer not recomputed | `CorruptRecord` / `corrupt-record` / `inventory-sha256` |
| 3 | caller expectation differs by one character | `CorruptRecord` / `corrupt-record` / `expected-inventory-digest` |
| 4 | stored Page byte flipped with `^= 0x20` (length unchanged) | `CorruptRecord` / `corrupt-record` / `page-0.html` |
| 5 | stored Page truncated by one byte | `CorruptRecord` / `corrupt-record` / `page-0.html` |
| 6 | `media/stray.bin` added, not named by the inventory | `ForeignRecord` / `foreign-record` / `stray.bin` |
| 7 | `page-0.html` deleted | `MissingRecord` / `missing-record` / `page-0.html` |

*Independent observations:* after all seven cases the pristine store is re-verified against the authored artefact and still yields the same digest — an explicit **no silent repair** check rather than an inference. Case 1's repeat load proves determinism of the refusal, not a transient. *Limitations:* cases 4/5 assert the record-level detail `page-0.html`, which is the module's implemented behaviour. *Correction required:* none.

### AC8 — Honest capability limits and two-host reporting — **SATISFIED**

*Required property:* two-host outcomes reported per host; host-inapplicable checks explicit skips; unrunnable checks not run, never pass; unsupported-host refusal recorded; NF-05 untouched; no atomic-snapshot claim anywhere in report or code comments.

*Exact evidence:* one `m1_02 …` evidence line per case per host with `host=os=… arch=…`, emitted through a direct unbuffered stdout write so harness capture cannot swallow it; 14 lines total (7 per host, `ac2_authored_inventory` included). `nf05=open-GAP` and `atomic_whole_tree_snapshot=not-claimed` are asserted in the target's own evidence line; the module doc and case comments state the loader's final name pass is a **bounded second look**, not a snapshot. Gates that cannot run on the EX host (no MSVC linker) are recorded **NOT RUN** in the submission, not as passes, and supplied by two-host CI. The Linux `scratch_parent()` **panics** if `SOLO_TEST_SOURCE_FS_ROOT` is unset rather than silently skipping — fail-loud.

*Independent observations:* the run I inspected contains zero `##[error]` annotations across 1,733,582 bytes of log, so no check is reported red-then-green or masked by `continue-on-error`. *Limitations:* the "unsupported-host refusal" dimension is addressed by the in-file host-gated tests rather than by this target; this target's own host handling is a hard panic, which is stricter. *Correction required:* none.

## 5. Mandatory AC5 disposition (formal statement)

**Disposition: AC5 is PARTIALLY SATISFIED. The payload-bytes clause is UNMET.**

- **What is accepted from AC5:** twin roots `publication-twin-a` / `publication-twin-b` are two distinct, explicitly supplied roots beneath an isolated private test-owned parent; each holds its own artefact; the candidate digest, manifest digest, inventory digest and Page bytes are distinct and independently re-derivable; each root reloads against its own identity; cross-root loads are refused in **both** directions as `corrupt-record` / `expected-inventory-digest`. These establish "distinct identities" and "no cross-root identity leakage" for four of the five C1 dimensions.
- **What is not satisfied:** the C1 clause "**distinct payload bytes**". No payload exists in either twin (`payloads=none[not-exercisable]`); the only media assertion is that `media()` is **empty** on both. An emptiness assertion is not a distinctness demonstration, and no admissible evidence attaches distinct payload bytes to these roots at `129b9df0…`.
- **Expressly rejected as substitutes:** an empty payload set; a `media()` emptiness assertion; distinct Page bytes; distinct inventory text; the accepted M1-09 NF-01 graphic-free fixture shape; unrelated media tests (`media_worker_host_smoke`, the V3/V4/SVG/AVIF gates); and two-host CI success. None of these constructs or proves the missing property.
- **Not weakened:** AC5 and the C1 payload clause stand exactly as authorised. This review has not redefined "payload" to mean Page bytes, has not dropped the clause, and has not converted it into a documentation note. The EX phrase "PASS with a recorded limitation" is recorded as a self-assessment and **declined** as an acceptance.
- **Consequence:** M1-02 is **not** accepted unconditionally and is **not** closure-eligible. The order carries a live residual obligation whose discharge route is §9, and no integration authority of any kind follows.

## 6. Adjudication of evidence-completeness defects E1 and E2

Both defects are **confirmed as published**. Both are **evidence-completeness** defects, not technical-correctness defects; the affected technical claims are independently corroborated below. Neither prevents acceptance of AC1–AC4 and AC6–AC8, and neither bears on the AC5 disposition (which fails on the technical evidence itself, not on evidence completeness).

### E1 — `evidence/run-50787908441.json` contains a `gh` field-selection error — **CONFIRMED, materiality: low**

*Verified defect:* the committed blob is 243 bytes and contains no run metadata at all:

```
Unknown JSON field: "runAttempt"
Available fields:
  attempt
  conclusion
  createdAt
  databaseId
  displayTitle
  event
  headBranch
  headSha
  jobs
  name
  number
  startedAt
  status
  updatedAt
  url
  workflowDatabaseId
  workflowName
```

*Independent corroboration of the affected claims:* the sibling `evidence/jobs-50787908441.json` is genuine and complete — three jobs: `156730542104` `verify (ubuntu-24.04)` `success` 73 steps, `156730542442` `verify (windows-2025)` `success` 73 steps, `156730544974` `avif-reference-oracle` `skipped`. The first green run is therefore evidenced by an authoritative artefact that is **not** defective, and the final candidate does not depend on that run at all (the operative run is `50789902223`, whose `run-*.json` and `jobs-*.json` are both genuine).

*Classification:* a broken extraction command was published as if it were the extraction's result. It is a truthfulness-of-record defect confined to one companion file about a **superseded** run.

*Required corrective evidence (non-blocking, for the next submission):* regenerate the run metadata for `50787908441` (for example `gh run view 50787908441 --json databaseId,headSha,attempt,status,conclusion,event,createdAt,url`) and replace or annotate the file, **without** deleting the original from history.

*Does it prevent acceptance?* **No** — it affects no acceptance criterion, and the technical facts it was meant to carry are corroborated by `jobs-50787908441.json`.

### E2 — `evidence/commands-transcript.txt` omits the final candidate commit/push and the final dispatch — **CONFIRMED, materiality: low**

*Verified defect:* the transcript ends at entry `43. pwsh … osv-query.ps1`, i.e. before the final commit. It records four `gh workflow run` lines (runs `50785250335`, `50785827594`, `50787370489`, `50787908441`) and its own RF-1 note says "the four `gh workflow run` lines are not identical repetitions". It therefore contains **no** record of the commit/`update-ref`/push for `129b9df017146f2df440db60f00698176a13ee17` and **no** record of the dispatch of run `50789902223`.

*Independent corroboration of the affected claims:* the final candidate and the final run are established without the transcript —
- the remote branch tip resolves to exactly `129b9df0…` (this review's own `git rev-parse`), with ancestry `8c2eea3f → e84b41d8 → 9505f692 → 0b04b982 → 129b9df0` verified from the base;
- `evidence/run-50789902223.json` reports `headSha 129b9df0…`, `attempt 1`, `status completed`, `conclusion success`;
- `evidence/jobs-50789902223.json` lists both verify jobs and their 73 steps each;
- `run-50789902223.log` references `129b9df0` eleven times and carries the six named framing test results and both library counts.

*Dispatch-count reconciliation (required by the dispatch).* **Five** CI runs exist, not four:

| Run | Head | Outcome | Cause |
|---|---|---|---|
| `50785250335` | `8c2eea3f` | failure (both hosts) | strict lint: `chunks_exact` constant size ×2; assertion on a constant |
| `50785827594` | `e84b41d8` | failure (both hosts) | test: `assets-refused: Package("port-refused-v3")` |
| `50787370489` | `9505f692` | failure (both hosts) | strict lint: empty line after doc comment |
| `50787908441` | `0b04b982` | **success** (both hosts) | first fully green run |
| `50789902223` | `129b9df0` | **success** (both hosts) | final exact candidate |

The EX report's §3 table and `evidence/superseded-runs.txt` both list **all five** correctly and disclose every failure with its cause. Two narrative sentences miscount: §12 item 7 says "Four CI runs were needed (one success, three recorded failures)" and the transcript's RF-1 note says "four `gh workflow run` lines". Those are internal counting errors contradicted by the report's own table and evidence bundle; they **understate** the run count but hide nothing. **Three failed runs, two successful runs; no run reported as a pass that did not pass; no superseded result presented as current.**

*Classification:* an incomplete verbatim transcript (the assignment required a complete transcript or an explicit statement of consolidated identical repetitions — the transcript does neither for the final commit and dispatch), plus a narrative counting error.

*Required corrective evidence (non-blocking, for the next submission):* append the final commit/push and dispatch invocations with exit codes, labelled explicitly as a **reconstruction** naming the contemporaneous sources; correct the two miscounts to five. **No historical command transcript is to be fabricated, and the original evidence must be preserved in history** rather than overwritten.

*Does it prevent acceptance?* **No** — the affected technical claims are corroborated by run/job JSON and the raw log, and no technical property depends on the missing lines.

## 7. Independent verification of the final exact-candidate run

Verified from `evidence/run-50789902223.json`, `evidence/jobs-50789902223.json` and `evidence/run-50789902223.log`.

| Item | Required | Observed |
|---|---|---|
| Head SHA | `129b9df017146f2df440db60f00698176a13ee17` | `129b9df0…` — **exact candidate head confirmed** |
| Attempt / status / conclusion | 1 / completed / success | `1` / `completed` / `success` |
| `verify (ubuntu-24.04)` | job `156737227053`, success, 73 steps | **matched**; **zero** non-success, non-skipped steps |
| `verify (windows-2025)` | job `156737227625`, success, 73 steps | **matched**; **zero** non-success, non-skipped steps |
| `avif-reference-oracle` | `156737229815`, skipped | **matched** (dispatch event; no AVIF evidence required) |
| Six new framing tests | pass on both hosts | six named tests `… ok` on Linux (11:25:55Z) and Windows (11:27:59Z); `test result: ok. 6 passed; 0 failed` on each |
| Adapter library suite | 182 Linux / 184 Windows | `ok. 182 passed; 0 failed` (Linux 11:25:46Z) and `ok. 184 passed; 0 failed` (Windows 11:27:40Z); the difference is host-gated in-file tests |
| `governed_v2_package` target | ran and passed | `Running tests/governed_v2_package.rs` (Linux 11:26:16Z) and `Running tests\governed_v2_package.rs` (Windows 11:28:41Z), inside the workspace test step |
| `##[error]` annotations | none | **0** across 1,733,582 bytes |
| Superseded-run disclosure | disclosed, not hidden | §6 table; `superseded-runs.txt`; no superseded result presented as current |
| Candidate-specific evidence | all conclusions attach to `129b9df0…` | the earlier green run `50787908441` ran at `0b04b98` and is treated only as history, never as the current result |

**Per-host gate outcomes (from `jobs-50789902223.json`, steps identified by exact name and by their run ordinal).**

| Gate | Ubuntu | Windows |
|---|---|---|
| Component security gate — cargo-deny 0.20.2 (Linux archive) | success (9) | skipped (9, host-inapplicable) |
| Component security gate — cargo-deny 0.20.2 (Windows archive) | skipped (10, host-inapplicable) | success (10) |
| Format check | success (15) | success (15) |
| Strict lint (warnings are errors) | success (16) | success (16) |
| Test (workspace, all targets, locked) | success (17) | success (17) |
| **Windows N102 isolation canaries (Windows only)** | skipped (56, host-inapplicable) | **success (56)** |
| **Windows N102 event-identity repeatability (Windows only, 12 runs)** | skipped (57, host-inapplicable) | **success (57)** |
| Architecture checker on the real checkout | success (58) | success (59) |
| Architecture refusal self-test | success (60) | success (61) |
| Test-failure tripwire (normal + injected) | success (62) | success (63) |
| Release build (workspace, locked) | success (64) | success (64) |
| Two clean release builds compared byte-for-byte | success (68) | skipped (host-inapplicable) |
| R03 snapshot-test filesystem cleanup | success (71) | skipped (host-inapplicable) |

Every host-inapplicable step is `skipped`, never reported as a pass; every applicable plan §1 gate that can run on a host ran on that host and succeeded.

**Honest local-compilation limitation.** The EX host has no MSVC linker; `cargo clippy`, `cargo test`, `cargo-deny` and `cargo build --release` were recorded **NOT RUN** locally and supplied by the two-host CI, which plan §1 designates as the command authority and which the M1-09 integration review accepted for the same host condition (IR-1). `cargo fmt --all -- --check` ran locally and passed. This is a disclosed limitation, not a substituted gate.

## 8. Mandatory N102 gate and the time-limited security snapshot

**N102 gate — preserved, and passing on its only applicable host.** Both steps are identified by **exact name** (`Windows N102 isolation canaries (Windows only)` and `Windows N102 event-identity repeatability (Windows only, 12 runs)`), never by ordinal; the ordinal observation (56/57 in the run's own numbering) is recorded as corroboration only. In `50789902223` both are `success` on `windows-2025` and `skipped` on `ubuntu-24.04` (host-inapplicable). The workflow blob `8933fb2f1e0363962b62d49339e501428059439a` is unchanged from the approved baseline, so neither step was edited, reordered, skipped by edit or weakened. All **seven** binding AC4 resume conditions in `.docs/execution-plan.md` §4.9 remain in force and unchanged (read in full: mandatory and fail-closed; the fault stays an open unproven risk and may not be called resolved on 0 failures of 4; any correction needs a separate authorised order; further reproduction needs a fresh bounded order; reopening triggers on any observed N102 failure or any change touching the media-worker isolation path; canary positions recorded downstream of the security gate; the gate authorises no remediation, integration or closure). **The N102 cause remains unresolved; a green run does not resolve it, and this report does not present it as resolved.**

**Security snapshot — verified, and time-limited.**

| Claim | Observation |
|---|---|
| `cargo-deny 0.20.2` via the verified-archive route (asset id pinned, SHA-256 checked before extraction, version asserted) | confirmed by the workflow step names and by both hosts' successful archive steps; Linux step 9, Windows step 10 |
| RustSec DB `6fe4086e32f60eab01f048dee05c271c9b681994`, fetched at run time, `yanked=deny`, `unmaintained=all`, `unsound=all`, `ignore=[]` | as recorded; no `--offline`, no frozen snapshot |
| OSV version-exact `querybatch`, **100** locked registry packages, query time `2026-12-21T11:17:34Z`, **raw 0**, **applicable 0** | independently parsed from `evidence/osv-query.json`: `raw_findings = 0`, `query_time_utc = 2026-12-21T11:17:34Z`, `locked_registry_packages = 100`, `results` = 0 entries and 0 entries carrying `vulns` |
| R2 hold | not triggered at this revision; no dependency change authorised or made, so nothing was remediated |

**This is not permanent security clearance.** It is a point-in-time snapshot at `129b9df0…` taken at 2026-12-21T11:17:34Z. F6 (`cargo-deny 0.20.2` against 0.22.3) remains live, F1–F6 remain undisposed, and every future code-bearing acceptance must re-prove A1 at its own revision and time. **This review performed no fresh advisory scan.**

## 9. Cause of run 50785827594 and feasibility of the corrective route

### 9.1 Assessed cause (independently checked, not taken on trust)

- `unify_candidate_v1` is `pub fn` in `crates/solo-adapters/src/governed_graphic_delivery.rs` and takes **`executable: &Path`** as a required argument, forwarding to `unify_candidate_over_ports_v1` with that path.
- The accepted media path inspects every declared graphic through `ConfinedGraphicInspectAdapterV4::new(executable)`. **Verified in-tree:** `media_worker_host_smoke.rs` binds `env!("CARGO_BIN_EXE_solo-cli")` (2 occurrences) and references `ConfinedGraphicInspectAdapterV4` 14 times; `governed_v2_package.rs` also binds `CARGO_BIN_EXE_solo-cli`.
- `CARGO_BIN_EXE_<name>` is set by cargo only for integration-test targets **of the package that defines the binary**, i.e. `crates/solo-cli/tests/*.rs`. A `crates/solo-adapters/tests/*.rs` target cannot obtain it.
- The candidate's `build_artefact` therefore passes the literal placeholder `Path::new("m1-02-no-avif-worker-not-invoked")`, sound **only** because the fixture declares no graphic. The graphic-bearing fixture at `e84b41d8` was refused with exactly `assets-refused: Package("port-refused-v3")`.

**Conclusion:** two independent facts coincide, both confirmed. The **confined-inspector executable requirement** explains the `port-refused-v3` refusal, and the **r17 write boundary** (new files under `crates/solo-adapters/tests/` only; `crates/solo-cli/tests/**` prohibited) is what prevents the payload-bearing fixture. Neither is a product defect and neither is an EX fault.

### 9.2 Feasibility of the MCA-proposed route — **FEASIBLE WITH CONDITIONS**

Evidence supporting feasibility:

- **Executable seam:** precedent exists in-tree and is exercised on both hosts by the unchanged suite (`media_worker_host_smoke.rs` succeeded on Windows inside this run). A new `crates/solo-cli/tests/*.rs` target receives `CARGO_BIN_EXE_solo-cli` on both `ubuntu-24.04` and `windows-2025`.
- **Approved fixtures already present — no corpus or dependency change needed:** `crates/solo-cli/tests/fixtures/avif/` (eight AVIFs plus goldens and licence) and `crates/solo-cli/tests/fixtures/foundation-donor-icons/icons/*.svg`. Two distinct graphic sources are available without touching `Cargo.toml`/`Cargo.lock` or the pinned corpora.
- **Production interfaces reachable:** `SiteManifestSourceV2`, `unify_candidate_v1`, `from_candidate` and `PublicationArtefactV1::{store, load, load_expected}` are public; `solo-cli` test targets already drive both `unify_candidate_v1` and `PublicationArtefactV1` (the `governed_v2_package` target asserts `artefact.media().len() == 1, "one graphic is one payload"`).
- **Fits the prohibition list:** no production change, no new dependency, no mock inspector (the real approved binary is used), no confinement bypass, no workflow modification, no architectural expansion.

Named conditions that must hold:

1. **A fresh EP-issued bounded corrective order** naming the exact new target path, because `crates/solo-cli/tests/**` is outside the M1-02-EX r1 write boundary. This is a **material write-boundary change** and cannot be executed under the existing order.
2. **An independent REV readiness disposition** of that order before any EX executes it.
3. The order must restate the prohibitions (no production delta, no new dependency, no mock substitution, no confinement bypass, no workflow/gate edit) and must not absorb the media-worker/NF-05 workstream beyond what the payload fixture strictly needs — NF-05 stays an open GAP and is not a gate of this order.
4. The order must define the payload artefacts as **distinct bytes** with **independently authored** expected identities and **exact expected payload inventories**, so the clause is discharged by construction rather than by a non-emptiness assertion alone.

### 9.3 Minimum technical specification (recommendation to EP; it confers no authority)

- **One** new uniquely named file, e.g. `crates/solo-cli/tests/publication_artefact_payload_framing.rs`. **Do not duplicate the 1,313-line target**; re-author only what the payload clause needs — a compact independent serializer plus the independent SHA-256 (a shared harness is prohibited by the current boundary, so the small algorithm may be copied).
- **Fixture:** two Entity roots whose single Page declares **one graphic each**, drawn from **two different** approved fixtures (e.g. two distinct donor SVG icons, or one SVG and one AVIF), producing **distinct payload bytes** and distinct content keys.
- **Execution:** `let executable = Path::new(env!("CARGO_BIN_EXE_solo-cli"));` then `unify_candidate_v1(&snapshot, &target, GraphicPackageLimitsV1::hard(), request, &entity, &platform, executable)`, `from_candidate`, then `store` at two explicit roots `publication-payload-a` / `publication-payload-b` beneath one private test-owned parent.
- **Assertions (minimum set):** (1) the two roots are distinct explicit arguments, neither created before the store; (2) each artefact's `media().len() == 1` **and** the two payload byte vectors are unequal; (3) each root reloads against its **own** independently authored inventory digest; (4) each independently authored inventory text contains exactly one `media` row with the expected key, MIME, length and independently computed digest; (5) `load_expected(root_a, digest_b)` and the converse both refuse `corrupt-record` / `expected-inventory-digest`; (6) each stored `media/` listing equals the inventory's named payload set exactly (no substitution, no fallback, no extra entry); (7) one evidence line per host recording both payload digests and lengths.
- **Verification set:** `cargo test -p solo-cli --test publication_artefact_payload_framing --locked`; the plan §1 standard gates; the unchanged free two-host `workflow_dispatch` at the corrective candidate; the N102 steps unedited and fail-closed; a fresh time-stamped security snapshot; honest NOT RUN records where the host cannot build.
- **Resume gate:** the corrective submission returns to independent REV as **attempt 2 of the same M1-02 objective** (attempt accounting continues and is not reset by renaming), and M1-02 closure stays barred until AC5's payload clause is discharged.

## 10. Decision

### Decision: **ACCEPT IN PART / ACCEPT WITH CONDITIONS**

*Rationale:* AC1, AC2, AC3, AC4, AC6, AC7 and AC8 are each satisfied on admissible, candidate-specific evidence attached to `129b9df017146f2df440db60f00698176a13ee17`. AC5 is **partially satisfied**: four of the five C1 identity dimensions plus the two-direction cross-root refusal are proven, and the **payload-bytes clause is unmet**. The authorised decision set provides "ACCEPT IN PART / ACCEPT WITH CONDITIONS" precisely for this state and forbids treating the unmet clause as accepted.

- **Accepted (established, not inferred):** the unchanged v4 framing and trusted digest boundary with zero production delta (AC1); the independently authored expectation, independently re-derived here, with positive and negative checks (AC2); the preferred/default caller root with its own identity and an observed exclusive create (AC3); the nondefault caller root with its own identity and no implicit fallback (AC4); the occupied/foreign-root refusal with names and bytes unchanged before and after and the distinct untrusted-parent and unsafe-root facts (AC6); the seven collision and mismatch refusals with no silent repair (AC7); honest per-host reporting, host-inapplicable skips, NOT RUN records, NF-05 untouched and no atomic-snapshot claim (AC8).
- **Accepted for what AC5 establishes:** distinct candidate, manifest and inventory digests and distinct Page bytes across two explicit twin roots; successful reload of each; cross-root refusal in both directions as `corrupt-record` / `expected-inventory-digest`.
- **Not satisfied:** AC5's payload-bytes clause (C1). No payload is constructed; the assertion is emptiness.
- **Residual obligation:** a bounded corrective constructing two payload-bearing artefacts with **distinct payload bytes** and independently authored expected identities, per §9.3. It requires a **fresh EP-issued order** (write-boundary change) and an **independent REV readiness disposition** before EX. §9's feasibility is an assessment, not authority.
- **Consequential statements:** M1-02 is **accepted in part only**; it is **not closed**, **not** closure-eligible, and carries **no integration authority**. Even after full acceptance, integration would need a separate EP authorisation naming the exact accepted candidate SHA and expected target tip. This is acceptance attempt 1; a corrective review would be attempt 2 on the same objective.
- **Not a blocker:** no material risk, security advisory, authority conflict or unsafe side effect was found that would require BLOCKED / ESCALATE. E1 and E2 are evidence-completeness defects of low materiality with named corrective evidence; they do not block this decision.

### AC1–AC8 disposition summary

| AC | Disposition | Basis |
|---|---|---|
| AC1 | **Satisfied** | zero production delta; nine named tests present; 182/184 green; `governed_v2_package` ran |
| AC2 | **Satisfied** (recorded limit) | independent serializer + independent SHA-256; digest `f81e291a…` re-derived from the authoritative blob; positive and negative asserted |
| AC3 | **Satisfied** | explicit `publication-default`; absent-before/present-after; own identity; exact payload-set comparison |
| AC4 | **Satisfied** | explicit `publication-custom`; own identity; both-direction cross-expectation refusal |
| AC5 | **Partially satisfied — payload clause UNMET** | four of five dimensions + both-direction refusal proven; no payload bytes constructed |
| AC6 | **Satisfied** | `foreign-record`/`root-exists`; names and bytes unchanged before/after incl. the parent list; distinct untrusted/unsafe facts; N2 honoured |
| AC7 | **Satisfied** | seven cases on independent clones; two with self-consistent trailers; no silent repair |
| AC8 | **Satisfied** | 14 per-host evidence lines; skips distinguished; NOT RUN honest; NF-05 open; no snapshot claim |

## 11. Governance obligations preserved

Verified as preserved and unchanged by this run:

- **NF-05** remains an **open GAP** — never a pass, never an M1-02 gate, never a claimed resolution. It appears 20 times in the execution plan with GAP status; the candidate's own evidence line carries `nf05=open-GAP`.
- **F1–F6** remain undisposed (8 references in the execution plan; F6 — `cargo-deny 0.20.2` against 0.22.3 — is explicitly live).
- **D-PIN-01 / S50** at `record_revision: 5` (`submitted-for-review`, actor `OWN`), read and untouched; no review of it was performed or implied here.
- **N102 unresolved risk and the seven binding AC4 resume conditions** in plan §4.9, carried unchanged and quoted in §8.
- **D-1 workspace-authority disposition**, **permanent-checkout reconciliation** and the **model-framework governance matter** remain Owner-routed and unapproved; this run created no clone, worktree or alternate root and did not repeat D-1.
- **Owner-reserved D-Target and release decisions** untouched; `main` remains a read-only comparator at `7b36b249`.
- **M1-02 readiness evidence and execution evidence were not retired:** `.docs/reports/S14/rev-m1-02-ready/`, `M1-02-REV-READY-01` r1, `HO-M1-02-REV-READY-01`, `.docs/reports/S14/ex-m1-02/`, `M1-02-EX` r1 and `HO-M1-02-EX` all remain live and reachable, to be retired only at lawful M1-02 closure.
- **No attempt-accounting reset:** this is review attempt 1 of the M1-02 objective; a corrective would be attempt 2 on the same objective under the same order identity, not a renamed fresh order.
- **No integration authority** was granted, implied or exercised.

## 12. Workspace, publication and hygiene

- **Workspace:** the one established permanent private project root (exact path only in the Owner return), operational alias `solo-rev-m1-02-review`. No clone, worktree, alternate root or branch move.
- **Product-read-only compliance:** the only repository write is this report slot. No product, test, fixture, manifest, lockfile, workflow, `deny.toml`, pin, plan, state, assignment or handoff was modified; no record was retired. The candidate, all evidence and every Actor's retained reports are unchanged.
- **Entry state preserved:** `HEAD b0541a2` on `seaop/communication`, the five pre-existing tracked `.docs` deletions (`.docs/assignments/D-PIN-01-MCA-01.md`, `.docs/execution-plan.md`, `.docs/handoffs/HO-D-PIN-01-MCA-01.md`, `.docs/project.md`, `.docs/state/streams/S50.yaml`), the untracked retained `.docs/reports/**` tree and the normal Git index are exactly as found. All pinned inputs were read from the object store, never from those stale working-tree copies.
- **Publication mechanics:** this report was authored in the persistent project and committed with a scoped `GIT_INDEX_FILE` under `.temp/rev-m1-02-review/` seeded from the parent commit `26d95505…`, so the commit carries **only** this path; the variable was cleared before the permanent index was inspected. Push is a normal non-forced fast-forward to `seaop/communication`. **The publication SHA is reported in the Owner return and is not predicted here.**
- **Metadata effects disclosed:** an entry-stage read-only `git fetch --all --prune --tags` updated remote-tracking refs (`refs/remotes/origin/*`) and rewrote `FETCH_HEAD`; it moved no local branch, `HEAD`, working tree or index, and deleted no object.
- **Scratch:** one run directory, `.temp/rev-m1-02-review/` (materialised pinned trees, the isolated index, three read-only Python verification scripts, derived comparison files). It is removed at exit and verified absent; nothing was installed, no child process was left running, and there is zero run-owned system-temp residue.

## 13. Limitations, not-run checks and observations for EP

1. **No build, test, lint, `cargo-deny`, advisory scan or CI dispatch was performed by this review** — prohibited by the assignment and recorded as **NOT RUN by REV**, not as pass. CI outcomes were read as supplied evidence and re-verified structurally (JSON parsing, log greps, digest re-derivation), not re-executed.
2. **Model and provider unobservable** (G09): no serving-model, tag, entitlement or credit attestation is made.
3. **AC2 independence limit** as stated in §4/AC2: established for the exercised inventory shape, not for record/payload rows.
4. **`root-unsafe`** was not re-created by the candidate target; it is covered by the unmodified in-file test, which is acceptable and disclosed by the candidate itself.
5. **E1 and E2** are confirmed and require corrective evidence in the next submission; both originals must be preserved in history.
6. **Note N1:** the stale `585dfc47` reference in the assignment stop conditions and handoff is recorded as a non-material documentation inconsistency; EP may wish to correct it in the next plan revision.
7. **The "four runs" miscount** appears in two narrative sentences of the submission; the factual table and evidence bundle contain all five. EP may wish to have it corrected in the corrective submission.
8. **Digest pins are fixture-specific** for this deterministic fixture; they are not a stability promise for other inputs.

## 14. Route

- **Return to EP.** EP arranges any bounded corrective order for the AC5 payload clause, together with its own **independent REV readiness disposition**, or routes a scope question to Owner/MCA if EP concludes AC5's payload clause should be re-scoped — which would itself require authority this review does not have and must not be presented as achieved.
- **No successor EX order is issued here.** This review issues no corrective order, no write-boundary amendment, no plan or state write, no retirement and no integration authority.
- **Decision record:** this report is the decision record; it is complete in itself and no duplicate artefact was created.












