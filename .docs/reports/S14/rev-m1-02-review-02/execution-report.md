# Execution report — REV M1-02 corrective outcome review attempt 2 (S14)

<!-- role: REV | stream: S14 | review attempt: 2 of the M1-02 objective | alias: solo-rev-m1-02-review-02 | mode: local-only, product-read-only -->

## 0. Decision (one outcome, issued explicitly)

**ACCEPT IN PART / ACCEPT WITH CONDITIONS.**

- **Technical acceptance criteria: SATISFIED IN SUBSTANCE.** AC1, AC2 (with its recorded exercised-shape limitation, now materially extended), AC3, AC4, AC6 and AC7 are preserved byte-for-byte from the attempt-1 reviewed candidate; **AC5 is now SATISFIED with its payload-bytes clause DISCHARGED**; all **twelve** AC5-P items are independently satisfied; **C2-1** is implemented exactly as authorised and **C2-2** held byte-for-byte on both hosts. **AC8 is satisfied in the deliverable and in the underlying evidence, but NOT as presented**: the submission's §8.2 gate table reports `success` in the Windows column for steps the authoritative census records as `skipped`. That is a correctable evidence-presentation defect, not a code defect.
- **Complete verification-gate satisfaction: NOT SATISFIED.** The mandatory fail-closed gate `Windows N102 event-identity repeatability (Windows only, 12 runs)` **FAILED** at the corrective candidate (step 57, repetition 1, `Worker(WriteFailed)`), and the Windows job aborted so its downstream mandatory steps never ran. The four targeted Cargo commands the order names individually were **not** separately invoked. A1 is complete against the order's six required elements but shallower than attempt 1 (no version-exact advisory query).
- **Overall order acceptance: NOT ACCEPTED.** No unconditional acceptance, no closure, no retirement, no integration, no release, no `main` promotion.
- **Integration readiness: NOT READY. Integration is NOT permitted.**

The conditions are enumerated in §12, each with its competent Actor and exact resume condition. **M1-02 technical attempt 3 is NOT consumed by this decision.**

## 1. Run identity, authority and entry validation

- **Role / class:** REV; independent corrective **outcome** review attempt 2 of executed corrective work, M1-02.
- **Receiving assignment / handoff:** `.docs/assignments/M1-02-REV-REVIEW-02.md` **r1 AUTHORISED**, blob `03c76c7b235119006ec13b181464c00550c0989c`; `.docs/handoffs/HO-M1-02-REV-REVIEW-02.md` r1, blob `0c3ff0a9252caef4b2b549b443e0ead08efb1dc7`. Received role matches the assignment; the assignment is the **commission of this review**, not the subject order.
- **Subject order under review:** M1-02, executed under `.docs/assignments/M1-02-EX.md` **r2 AUTHORISED** (blob `a273a53eacf4b99de75859185fb3b1fb59de566c`) with `.docs/handoffs/HO-M1-02-EX.md` **r3** (blob `e25c3624e91630fd2593d6b385c4c8b9ced93c9d`). Technical attempt 2 of 3.
- **Mode:** `local-only`, **product-read-only**. No product, test, fixture, manifest, lockfile, workflow, `deny.toml`, pin, plan, state, assignment, handoff or governance write was made. No build, test, lint, `cargo-deny`, advisory scan, N102 reproduction or CI dispatch was performed.
- **Model route (G09 disclosure).** The dispatch declares `MODEL RECOMENDED: deepseek-v4.1-flash` (Owner direction 21 Dec 2026). The model, provider, catalogue tag, entitlement and credit state **actually serving this session are not observable from inside this run and are not claimed**. No catalogue query, provider fallback or switch, overage, paid processing or framework waiver was performed. The recommendation is not serving-model attestation.
- **Environment:** Microsoft Windows NT 10.0.26300.0; PowerShell 7.7.1; Git 2.56.0.windows.3. Single review phase.
- **Independence:** this session is distinct from the EX session that produced the candidate and from the EP session that prepared the commission. No work reviewed here is my own engineering.


### 1.1 Entry validation (observed)

| Item | Required | Observed |
|---|---|---|
| Repository | `provelopment/provelopment-foundation-solo` | `origin` fetch/push URL matches; one worktree only |
| Live communication tip | `083f346ebe37ba2c279b8df7e6c800aee8aa90d4` | `origin/seaop/communication` = `083f346e…`; direct child of `d635cb33…` |
| Corrective candidate / parent / tree | `1f33e5fc…` / `129b9df0…` / `b1b2d12e…` | exact; `origin/solo-wo-m1-02-r01` = `1f33e5fc…`; **single parent** confirmed |
| Consumed EX submission | `d635cb33a2ca7fd76678b4c374960666babd1df7` | exact; parent `3c2f1daf…`; tree `1baf25d4…` |
| Integrated base / comparator | `cbfc2ffe…` (tree `6ba6d6b5…`) / `7b36b249…` | both unchanged |
| Framework manifest | `0.9-pilot`, 32 entries, SHA-256 over raw bytes | **32/32 match, 0 mismatches**; inventory = 31 `.seaop` files + `AGENTS.md`; framework byte-identical between stale `HEAD b0541a2` and live tip, so disk bytes = live-tip Git bytes |
| S14 state | `record_revision: 8`, `submitted-for-review`, actor REV, attempt 2 | exact (blob `4837c2342a5212a48d4619a51c98753008e49eb5`) |
| S50 state | `record_revision: 5`, `submitted-for-review`, actor OWN | exact (blob `d1f900aa25ace5e16d2bd0c45d3e852c669ec12c`), read-only, unchanged |
| Report slot | allocated and absent | **absent** at `083f346e` (and at `d635cb33`) — no conflict |
| Exclusivity | one active M1-02 commission | exactly one (`M1-02-REV-REVIEW-02`); all other M1-02 assignments are consumed history |
| Permanent checkout | preserved as found | `HEAD b0541a2`, branch `seaop/communication` at `b0541a2`, behind 35, five tracked `.docs` deletions, untracked `.docs/reports/` + stale untracked `.docs/state/streams/S14.yaml`, normal index intact |

A manifest match proves neither authority nor readiness; it is recorded as an integrity check only. All pinned material was read from the Git object store; the stale working tree was never used as authority, and the stale local `S14.yaml` (`record_revision: 2`) was never treated as operational authority.

### 1.2 The named `next_action` live-tip discrepancy — reconciled, materiality LOW

`.docs/state/streams/S14.yaml` r8 `next_action` says the receiving REV "validates … live communication tip `d635cb33a2ca7fd76678b4c374960666babd1df7`", while the record itself is published in `083f346ebe…`. Reconciliation against the actual publication ancestry:

- `083f346e` is a **direct child** of `d635cb33` and adds **exactly five** commission paths (the review assignment, the review handoff, the EP commission report, `.docs/execution-plan.md` and `.docs/state/streams/S14.yaml`): 412 insertions, 103 deletions, nothing else.
- The assignment (line 4) says it was "Issued on the published EX submission at `d635cb33…`, the live communication tip **consumed** by this commission"; the handoff (line 5) pins its own SHA as "reported in the EP Owner return and never predicted here; parent `d635cb33…`". Both are consistent with `d635cb33` being the consumed tip and `083f346e` being the commission publication.
- So the `next_action` prose names the tip that existed when EP decided, while the record is published one commit later: a **self-referential one-commit lag inherent in authoring a record that names the tip it will be published on** — not missing ancestry, not a changed scope, gate or input, not a stale revision.

**Determination:** no material authority conflict. `d635cb33` was the **consumed** submission tip and is preserved as the EX submission under review; `083f346e` is the **current live tip** and is what I validated and published onto. I did **not** treat the historical consumed SHA as the live tip, and I did **not** edit S14. Recorded as a low-materiality documentation discrepancy for EP to phrase as "the tip consumed by this commission" in future records.

### 1.3 Non-material observation (outside REV authority, routed to EP)


## 2. Independent verification of the publication and the technical boundary

Everything below was re-derived from raw Git bytes in this session. I did **not** rely on EP's or EX's statements.

### 2.1 Submission publication

| Property | Required | Independently observed |
|---|---|---|
| Submission commit | `d635cb33a2ca7fd76678b4c374960666babd1df7` | exact; parent `3c2f1daf3b172da364883ddfe90ed3afd3b9b142`; tree `1baf25d433290f58d98c10256a1e650252e84721` |
| Delta against parent | 24 added paths, 0 modified, 0 deleted | `git diff --name-status 3c2f1daf d635cb33` = **exactly 24 `A` entries**, zero `M`, zero `D` |
| Report blob | `8b78e4c8c360fc89a171436389f3ac0a364ad76c` | exact (547 lines) |
| Evidence companions | 23 | **23** present under `.../evidence/` |
| Attempt-1 slot preserved | not edited or deleted | 13 paths under `.docs/reports/S14/ex-m1-02/` still present at the live tip |

### 2.2 Corrective candidate — exactly one added file, zero production delta

| Property | Required | Independently observed |
|---|---|---|
| Diff vs corrective parent | `A crates/solo-cli/tests/publication_artefact_payload_framing.rs` only | exact; `1 file changed, 1028 insertions(+)` |
| Cumulative diff vs base `cbfc2ffe` | 2 added, 2,341 insertions, 0 modified, 0 deleted | exact; the two added files are the reviewed target and the payload target |
| New file blob | `236c19f7fa35385a597a5604af5392beb9598ced` | exact |
| New file size / lines | 43,112 bytes / 1,028 lines | exact (43,112 bytes; **1,028** LF lines, **0** CR) |
| New file SHA-256 (raw bytes) | `4108354bc6411a160a7daf4e5b04ed38d96a5d9cb0811019dad3aa52c76823b5` | **computed independently: matches** |

### 2.3 Preservation of the pinned objects (byte identity at base / reviewed / corrective)

Verified by resolving each path's blob id at `cbfc2ffe`, `129b9df0` and `1f33e5fc`:

| Path | Blob | State |
|---|---|---|
| `crates/solo-adapters/src/publication_artefact.rs` | `5748f8590bbe86350ca7d6e46da0558bb905b6ec` | identical at all three ⇒ **zero production delta** |
| `.github/workflows/rust-verify.yml` | `8933fb2f1e0363962b62d49339e501428059439a` | identical at all three |
| `crates/solo-cli/tests/governed_v2_package.rs` | `0e112f42129f9772ebbd635a1f27662fa8a4bd48` | identical at all three |
| `crates/solo-cli/Cargo.toml` | `9debd55028723a683b9005cb6b813310301d808e` | identical at all three |
| `platform/assets/catalogue-1.0.0.json` | `a02db1605bac6cf1b45214a07b452d58895d7742` | identical at all three |
| `platform/assets/icons/icon-about.svg` | `c407077e4f849eaf536908a9ee444c4aa4752af4` | identical at all three |
| `platform/assets/icons/icon-home.svg` | `3d738af7ff081cd372e408600ce025e464a37aac` | identical at all three |
| `crates/solo-cli/tests/media_worker_host_smoke.rs` (N102) | `f1b488181f424a0225e0981d2c83df8224a753d7` | identical at all three |
| `Cargo.lock` | `77f2164531b3234d73ea5f7759e8600a60f66068` | identical at all three |
| `crates/solo-adapters/tests/publication_artefact_framing.rs` (reviewed target) | `4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3` | identical at `129b9df0` and `1f33e5fc`; **absent at `cbfc2ffe`** (it is one of the two added files) — see §2.4 |

### 2.4 One precision correction to the inherited wording

The assignment and the S14 record describe the reviewed target as "byte-identical at base, reviewed candidate and corrective candidate". That is **not literally true**: the reviewed target does not exist at `cbfc2ffe`, because it is one of the two files the M1-02 order adds. The operative and correct statement is that it is **byte-identical between the attempt-1 candidate `129b9df0` and the corrective candidate `1f33e5fc`** (blob `4e3dd937…`), and thereby unmodified by the corrective commit. The distinction changes nothing about preservation — the corrective commit touched exactly one new file — but the inherited phrasing is imprecise and is recorded rather than repeated.

### 2.5 Fixture, catalogue and source-digest pins (re-derived from raw bytes)

| Item | Independently observed |
|---|---|
| `icon-about.svg` | 439 bytes; SHA-256 `bf4377dff0aaaddf1676a4bb7292f90f1102f19daaca7021331ba6a191317c1c`; blob `c407077e…` — **matches the pin** |
| `icon-home.svg` | 482 bytes; SHA-256 `cb742a3b1aa0007ec0c3f26f898e5833c6e67476e136b8eae3c52e2f2c751b5c`; blob `3d738af7…` — **matches the pin** |
| Catalogue | 65,397 bytes; SHA-256 `ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7`; **81 assets** |
| Catalogue membership | `icons/icon-about.svg` and `icons/icon-home.svg` both `mediaClass: image`, `mime: image/svg+xml`, 24×24, MIT (Paweł Kuna / Tabler Icons v3.46.0 provenance) |


## 3. AC1–AC8 — preservation and adjudication

The parent decision (`b33810a5…`, blob `84373e02…`) is binding and is **not reopened**. The criteria were satisfied at attempt 1; my task is to confirm preservation at the corrective candidate and to adjudicate AC5 against the complete corrective evidence. I reopened nothing without a material evidenced reason. The only criterion on which I record a **new** defect is AC8, and for an evidenced reason that did not exist at attempt 1 (a red Windows job that the submission's table reported as green).

| Criterion | Disposition | Exact basis |
|---|---|---|
| **AC1** Framing and trusted digest boundary unchanged | **SATISFIED — PRESERVED** | `crates/solo-adapters/src/publication_artefact.rs` is blob `5748f859…` at base, reviewed candidate and corrective candidate ⇒ the v4 profile constant, `grants_serving_authority`, inventory format and `load_expecting` trust order are unchanged by construction. The nine named artefact/store tests (`round_trip_reloads_the_exact_bytes_and_metadata`, `sha256_matches_the_published_vectors`, `a_duplicate_header_or_a_stale_digest_is_refused`, `an_occupied_root_is_never_written_into`, `a_corrupt_payload_is_refused`, `a_missing_payload_and_a_foreign_payload_are_refused`, `a_second_store_into_the_same_root_is_refused`, `an_unexpected_entry_beside_the_artefact_is_refused_by_the_held_root`, `a_duplicate_qualified_owner_is_refused_even_with_distinct_urls`) all live in that module's test section (`git grep` confirms) and are therefore unmodified; `governed_v2_package.rs` is `0e112f42…` unchanged; the workflow is `8933fb2f…` unchanged |
| **AC2** Independent expected identity | **SATISFIED — PRESERVED, and materially extended** | Reviewed target blob `4e3dd937…` unchanged (its hand-authored inventory and positive/negative proof intact). The recorded limitation ("independence established only for the exercised graphic-free shape") is **now superseded**: the new target independently authors a **payload-bearing** inventory for two roots and proves both the positive (own-identity reload accepted) and the negative (both cross-root loads refused) |
| **AC3** Preferred/default root | **SATISFIED — PRESERVED** | Reviewed target contains `publication-default` (6 occurrences); unchanged blob |
| **AC4** Nondefault root | **SATISFIED — PRESERVED** | Reviewed target contains `publication-custom` (2 occurrences); unchanged blob; no implicit fallback |
| **AC5** Twin-root independence incl. payload bytes | **SATISFIED — PAYLOAD CLAUSE NOW DISCHARGED** | All twelve AC5-P items independently satisfied (§4). Two explicit caller-selected roots, distinct identities, distinct Page bytes, **unequal stored payload bytes read back from `media/`**, own-identity reload, both-direction cross-root refusal `corrupt-record`/`expected-inventory-digest`, no leakage |
| **AC6** Occupied/foreign-root refusal | **SATISFIED — PRESERVED** | Reviewed target contains `foreign-record` (6), `root-exists` (3), `parent-untrusted` (3); unchanged blob; pre-existing bytes unchanged |
| **AC7** Collision and mismatch refusals | **SATISFIED — PRESERVED** | Reviewed target contains `corrupt-record` (14), `duplicate-record` (4), `missing-record` (3), `expected-inventory-digest` (10), `inventory-sha256`; unchanged blob |
| **AC8** Honest capability limits and two-host reporting | **SATISFIED IN THE DELIVERABLE AND UNDERLYING EVIDENCE; NOT SATISFIED AS PRESENTED — correctable** | The test artefact states host limits instead of implying them, claims no atomic snapshot, and leaves NF-05 untouched; per-host evidence lines exist for both cases on both hosts (§9). **But** the submission's §8.2 gate table reports `success` in the **Windows** column for the architecture checker, the refusal self-test, the tripwire, the release build and the release CLI smoke, while the authoritative census records those Windows steps as `skipped`. AC8 requires unrunnable checks never to be reported as a pass. This is an evidence-presentation defect, not a code defect, and is correctable without touching the candidate |

**C1 preserved unchanged:** the roots are explicit caller configurations of the location-agnostic `store(root)` / `load_expected(root, expected)` interfaces; "preferred/default" is a caller-side label only, with **no** production default-root preference, path constant, search order, discovery rule, environment lookup, working-directory default, fallback or configuration authority; and AC5's independent identity dimensions include payload bytes. The production module being byte-identical at all three revisions is the strongest available evidence for the negative half of C1.

**NF-05 remains an OPEN GAP** — never a pass, never an M1-02 gate, never claimed as resolved here.


## 4. The twelve AC5-P requirements — individual adjudication

All references are to `crates/solo-cli/tests/publication_artefact_payload_framing.rs` at blob `236c19f7…` (1,028 lines). Evidence lines are from `evidence/ci-50810943976-m1_02_payload-evidence-lines.txt`, confirmed present verbatim in the committed raw log at lines 2087–2091 (Linux) and 6920–6924 (Windows). I traced expectation and observation separately in every item.

| # | Requirement | Test code (function, lines, assertion) | Evidence / hosts | Disposition |
|---|---|---|---|---|
| **1** | Genuinely payload-bearing artefact per root | `build_artefact` 471–516 builds through the **real** `env!("CARGO_BIN_EXE_solo-cli")` confined inspector (511) + `unify_candidate_v1` (504) + `from_candidate` (514); `expected_payload` asserts `!canonical.is_empty()` (561–564); `assert_root_holds_exactly` requires exactly one stored payload (753–754) | `payload_a_len=438`, `payload_b_len=496` on both hosts | **SATISFIED** |
| **2** | Exactly one expected graphic payload per artefact | `manifest_text` declares exactly one `graphic.logo` (439–446); `independent_inventory` asserts `page.records().len()==1` (643–647) **and** `artefact.media().len()==1` (648–652) | Both artefacts, both hosts | **SATISFIED** |
| **3** | Unequal stored payload bytes, asserted on bytes read from disk | `stored_media` (701–714) reads `root/media/`; `assert_ne!(stored_media(&root_a), stored_media(&root_b))` (1008–1012) compares **names and bytes read from disk**; corroborated by `media[0].1 == payload.canonical` per root (755–758) plus `assert_ne!(payload_a.canonical, payload_b.canonical)` (849–852) | `payload_distinct=true`; digests `b3b9efe4…` vs `ce9ea48a…` on both hosts | **SATISFIED** — asserted on **stored** bytes, not on source names/bytes |
| **4** | Distinct candidate, manifest and inventory identities | `assert_ne!` on `manifest_sha256()` (885–889), `candidate_digest()` (890–894), and the two independently computed inventory digests (930–934) | `candidate_distinct=true manifest_distinct=true inventory_distinct=true`; `inventory_a=021554e7…`, `inventory_b=12d04bbe…` | **SATISFIED** |
| **5** | Distinct Page bytes | `assert_ne!(artefact_a.pages()[0].html(), artefact_b.pages()[0].html())` (895–899) | `page_distinct=true` on both hosts | **SATISFIED** |
| **6** | Independently authored inventory text and digest | `independent_inventory` (616–698) composes every row by hand (657–691) and digests **its own body** with `independent_sha256::to_hex` (692); the stored file must equal it byte-for-byte (726–730) and the trailer digest is re-derived from the stored body (735–744) | `rows_exact=true media_exact=true`; both inventory digests reproduced identically on both hosts | **SATISFIED** — with the recorded limitation in §4.1 |
| **7** | Expected payload bytes, length and digest independently established (C2-1) | `expected_payload` (536–574): reads the pinned mirror, `assert_eq!(independent_sha256::to_hex(&source), pinned_source_sha256)` **fails closed** (549–553), `sanitize_svg_v1(&source)` (554), `canonical().to_vec()` (560), length from those bytes (565), digest `independent_sha256::to_hex(&canonical)` (566), content key from the digest (567). The in-file SHA-256 is held to the NIST vectors in its own case (812–833) | `a_payload_sha256=b3b9efe4…`/438, `b_payload_sha256=ce9ea48a…`/496, identical on both hosts; **0 occurrences** of any observed value in the source | **SATISFIED** |
| **8** | Exact expected `media` and `record` rows match the stored `media/` listings | `expected_record_row` (585–594) and `expected_media_row` (597–602) are embedded in the authored inventory; `expected_media_file` (605–608) names the required stored file; the stored `media/` listing must be exactly that one name with those bytes (753–768); `directory_entries(root)` must equal exactly `inventory.txt` + `media/<expected>` + `page-0.html` (772–786) | `rows_exact=true media_exact=true` | **SATISFIED** |
| **9** | Own-identity reload of each root | `load_expected(&root_a, &digest_a)` and `load_expected(&root_b, &digest_b)`, then field-by-field comparison of candidate, manifest, Page bytes, payload content key, MIME, length and bytes | `reload_own=accepted` on both hosts | **SATISFIED** |
| **10** | Both-direction cross-root refusal as `CorruptRecord` / `corrupt-record` / `expected-inventory-digest` | `assert_refusal(&load_refusal(&root_b, &digest_a), CorruptRecord, "corrupt-record", "expected-inventory-digest")` (987–992) and the converse `(&root_a, &digest_b)` (993–999); kind, token and detail each asserted (799–808) | `cross_a_to_b` and `cross_b_to_a` both `corrupt-record/expected-inventory-digest` | **SATISFIED** |
| **11** | No fallback, leakage, substitution, overwrite or silent repair | Both roots asserted absent before the store; each root's complete entry set must equal exactly the three expected entries (772–786); `before_a`/`before_b` snapshots (984–985) must be unchanged after both refusals (1000–1006); the two `media/` listings must remain distinct (1008–1012) | `leakage=none` on both hosts | **SATISFIED** |
| **12** | Separate Linux and Windows evidence, one line per case per host | `emit_evidence` writes directly to raw stdout (413–418); each case emits its own `m1_02_payload` line carrying `host=os=…` | Linux `sha256_vectors` 13:29:25.2238Z / `ac5p` 13:29:25.3386Z; Windows `sha256_vectors` 13:30:11.6224Z / `ac5p` 13:30:12.0662Z; **both cases explicitly `… ok` on both hosts** (Linux 13:29:25.2238Z and 13:29:25.3395Z; Windows 13:30:11.6224Z and **13:30:12.1053Z**) | **SATISFIED** |

### 4.1 Recorded limitation on item 6 (does not defeat the item)

The Page row of the authored inventory takes its Page digest and Page length from `page.html()` — the artefact's **own** Page bytes, digested with this file's own SHA-256 (656, 684, 686). It does not use the prohibited `html_sha256()` helper, and the Page bytes are independently asserted to equal the stored `page-0.html` (745–750) and to be distinct between the roots (895–899). But strictly, that one field is **artefact-derived rather than independently derived**, because no independent Page-byte derivation exists inside the authorised boundary. The payload, media, record, content-key, emitted-path, pin and owner rows **are** fully independent. I record this as a scoped limitation, consistent with the exercised-shape limitation attempt 1 accepted; it does not weaken items 3, 6 or 7, which are the clauses in dispute.

### 4.2 Non-substitutes — confirmed rejected as proof

Different fixture *names*, different *source* bytes, an empty payload set, a `media()` emptiness assertion, distinct Page bytes alone, distinct inventory text alone, the accepted M1-09 graphic-free shape, unrelated media tests and a green CI run are each **not** relied on for item 3. Item 3 is established on the bytes read back from each root's stored `media/` directory; item 7 on the derived bytes.

### 4.3 Maintainability and duplication of the 1,313-line reviewed target

The new file is 1,028 lines (43,112 bytes); the reviewed target is 1,313 lines (55,680 bytes). Duplication is confined to **scaffolding** — task-owned scratch trees, a Platform-copy fixture, a recursive directory snapshot, an evidence emitter and a refusal asserter — plus one from-scratch FIPS 180-4 implementation (~95 lines) that has no precedent in the workspace. It does **not** duplicate the reviewed target's case body: the `publication-default`/`publication-custom` roots and the AC6/AC7 occupied-root, duplicate-record, corrupt-record and missing-record negatives remain solely in the reviewed target, unmodified. The two files also live in **different crates** (`solo-cli/tests` vs `solo-adapters/tests`), so a shared harness module is impossible without the crate-root/shared-harness change the order prohibits. **The duplication is justified by the authorised write boundary, not gratuitous**, and the net size is 22% smaller than the target it extends. Scope compliance: exactly one new file, zero production/fixture/dependency/workflow/gate delta — confirmed in §2.2.


## 5. C2-1 and C2-2 — adjudication

### 5.1 C2-1: the expectation route is derived, never observed — **SATISFIED**

Traced end to end in the candidate source:

1. **Pinned source bytes are re-verified before derivation, failing closed.** `expected_payload` (536–574) reads the mirror at `crates/solo-cli/tests/fixtures/foundation-donor-icons/icons/<leaf>`, then `assert_eq!(independent_sha256::to_hex(&source), pinned_source_sha256)` (549–553) with no recovery path, and `sanitize_svg_v1` is only called at (554), i.e. **after** the assertion. The pinned digests are the constants at (67–68) and (72–73). Independently I confirmed both mirrors hash to `bf4377df…1c1c` (439 B) and `cb742a3b…1b5c` (482 B).
2. **Derivation is the authorised function pair.** `solo_adapters::sanitize_svg_v1` (554) → `SvgSanitizedV1::canonical()` (560). The expected **length** is `canonical.len()` (565), and the expected **digest** is `independent_sha256::to_hex(&canonical)` (566) — the file's **own** implementation, not a production helper.
3. **The in-file SHA-256 is itself held to the published NIST vectors.** A separate case (812–833) asserts the empty message, `abc` and a two-block message against the published digests before that implementation is trusted as an expectation source.
4. **No production or observed source supplies an expectation.** `SvgSanitizedV1::canonical_digest()`, `ArtefactMediaV1::output_sha256()`, `publication_artefact_sha256_v1`, `inventory()`, `inventory_sha256()` and `html_sha256()` appear **only in doc comments** (lines 21–22 and 614) and are never called. The five observed values — `b3b9efe4…`, `ce9ea48a…`, `021554e7…`, `12d04bbe…`, `438`, `496` — occur **zero** times anywhere in the source.
5. **The expectation rows, file name and inventory text are derived by the test's own code.** `expected_record_row` (585–594), `expected_media_row` (597–602), `expected_media_file` (605–608) and `independent_inventory` (616–698) all build from `ExpectedPayload` fields only.

The absence of hard-coded observed values is **supporting** evidence, not sufficient proof; the sufficient proof is the traced data flow above, in which every expectation value originates from the pinned source bytes through the approved derivation.

**What C2-1 does NOT establish — stated explicitly:** the authorised upstream sanitiser route establishes that the expectation is *derived by an independent path from the artefact under test*; it does **not** establish the independent *correctness* of `sanitize_svg_v1` itself. The sanitiser is admissible here only as the approved deterministic derivation route the corrective authorisation names, and its own correctness is outside this order.

### 5.2 C2-2: byte-for-byte correspondence, failing closed — **SATISFIED, HELD ON BOTH HOSTS**

The retained bytes are read back from disk and compared byte-for-byte against the derived canonical bytes:

- `stored_media` (701–714) `fs::read`s every file under `root/media/`.
- `assert_root_holds_exactly` requires exactly one entry (753–754) and asserts `media[0].1 == payload.canonical` (755–758) with the message *"C2-2: the payload retained through the confined inspector must be exactly the canonical bytes derived from the pinned fixture source"*, plus the derived file name (759–763) and derived length (764–768).
- A mismatch fails the case: there is no branch that assigns an observation to an expectation, no golden capture, no mock inspector and no confinement bypass anywhere in the file.

On the execution evidence the correspondence **held on both hosts**: both cases are explicitly `… ok` on Linux (13:29:25.2238Z, 13:29:25.3395Z) and Windows (13:30:11.6224Z, 13:30:12.1053Z), and the emitted values are identical across hosts. I confirm the reported quantities exactly:

| Quantity | Payload A (`icons/icon-about.svg`) | Payload B (`icons/icon-home.svg`) |
|---|---|---|
| Pinned source SHA-256 / length | `bf4377dff0aaaddf1676a4bb7292f90f1102f19daaca7021331ba6a191317c1c` / **439** | `cb742a3b1aa0007ec0c3f26f898e5833c6e67476e136b8eae3c52e2f2c751b5c` / **482** |
| Derived canonical length | **438** | **496** |
| Derived canonical SHA-256 | `b3b9efe4c530cdb4624cd695a69157976cf9d9d165c55491f3a098d16eb65e4c` | `ce9ea48a3d7bc41673f969727c49eb5dd111d27451d27adab403faf3fa3362d5` |
| Independently authored inventory SHA-256 | `021554e711d01dbfcb6a66e8bff44f82cd0eb61551bb992838e01dc22028d496` | `12d04bbe67362668b75b34400cf99cebacd688c9fe2f3a1d4ea2434d3b25f5c9` |

Neither length equalities (438 ≠ 439, 496 ≠ 482) nor length *inequalities* are treated as proof of byte equality: the byte equality is the `assert_eq!` on the bytes themselves, and the canonical-versus-source length difference is recorded only as corroboration that the retained payload is the canonical output rather than the authored source.

I did **not** execute the sanitiser or the tests under this authority. This adjudication rests on independent source inspection, raw Git-byte verification and the published execution evidence.


## 6. E1 and E2 — disposition

Both defects were confirmed at attempt 1 and were never reasons to withhold AC1–AC4 or AC6–AC8. The corrective order required their correction in the new slot with the attempt-1 originals preserved.

### 6.1 E1 — **DISCHARGED**

`evidence/e1-run-50787908441.txt` records the exact retrieval and its observed exit status:

```
gh run view 50787908441 --repo provelopment/provelopment-foundation-solo \
  --json databaseId,headSha,attempt,status,conclusion,event,createdAt,updatedAt,url,workflowName
exit_code: 0
{"attempt":1,"conclusion":"success","createdAt":"2026-12-21T11:12:36Z","databaseId":50787908441,
 "event":"workflow_dispatch","headSha":"0b04b982a473869b7a1acd84a71ee4edfa6103fb",
 "status":"completed","updatedAt":"2026-12-21T11:22:07Z", ... "workflowName":"rust-verify"}
```

The `headSha` equals `0b04b982a473869b7a1acd84a71ee4edfa6103fb`, `attempt` is 1, `status completed`, `conclusion success`, `event workflow_dispatch` — exactly the required metadata for that run. This is a **genuine authoritative retrieval with the command, field selection and exit code recorded**, not an assertion.

The defective original is **preserved unchanged**: `seaop/communication@585dfc47…:.docs/reports/S14/ex-m1-02/evidence/run-50787908441.json`, blob `46bd92e8a5ae8ffe1493f0e723621df6bfa9cad1`, **243 bytes**, containing `Unknown JSON field: "runAttempt"` followed by the available-field list — verified by reading the blob in this session. It was neither edited nor deleted. **E1 is discharged.**

### 6.2 E2 — **DISCHARGED**, with one recorded presentation residue

`evidence/e2-historical-reconstruction.md` is **explicitly labelled a reconstruction** ("This document is a reconstruction. It is not a contemporaneous transcript."), names its contemporaneous sources, and separates established fact (§"What is established") from unavailable contemporaneous evidence (§"What is unavailable (and is not invented)"): the exact commit/update-ref/push command lines, their stdout and exit codes, and the exact `gh workflow run` invocation are **deliberately left unstated** rather than invented. That is the correct handling.

I independently confirmed every git fact the reconstruction rests on:

| Claim | Independently verified |
|---|---|
| `129b9df0` tree `52cf6fe3…` | `52cf6fe3d327bd855bcdf71229146915bd79ea3c` |
| single parent `0b04b982…` | `0b04b982a473869b7a1acd84a71ee4edfa6103fb` (and no second parent) |
| authored/committed `2026-12-21T19:23:56+08:00` | both author and committer `2026-12-21T19:23:56+08:00` |
| one file changed, `+10` lines | `crates/solo-adapters/tests/publication_artefact_framing.rs`, 1 file changed, 10 insertions |
| five-run ancestry | `cbfc2ffe → 8c2eea3f → e84b41d8 → 9505f692 → 0b04b982 → 129b9df0 → 1f33e5fc`, **each a single-parent commit** (verified object by object) |

**Corrected five-run narrative confirmed:** `50785250335`/`8c2eea3f` failure, `50785827594`/`e84b41d8` failure, `50787370489`/`9505f692` failure, `50787908441`/`0b04b982` **success at a superseded candidate**, `50789902223`/`129b9df0` **success at the reviewed candidate** — **three failures and two successes**, with no superseded result presented as current, and the divergent-`main` scheduled run `50795262688` correctly excluded from the M1-02 narrative.

**Recorded residue (low materiality, presentation only):** in `e2-historical-reconstruction.md` the sentence "The reconstruction stops at the" is truncated mid-clause, and its continuation survives only as an orphaned fragment ` records.` at the very end of the file. Nothing is substantively hidden — the "unavailable" list already states the boundary — and no command, timestamp or exit code is invented. It is the same class of defect as O2 and should be corrected together with it. **E2 is discharged as to substance.**

### 6.3 Attempt-2 transcript completeness

`evidence/commands-transcript.txt` records 45 entries. My observations:

- **(i) Coverage is real, not asserted.** Candidate construction (entries 22–30: scoped `GIT_INDEX_FILE`, `read-tree`, `hash-object -w`, `update-index --cacheinfo`, `write-tree`, `commit-tree`, `update-ref` with old-value check, both diffs, eight blob re-resolutions, `GIT_INDEX_FILE` cleared, status restored), push and remote readback (31–34), CI dispatch and observation (35–40), E1/E2 retrieval (41–44) and publication (45) are each recorded with exit codes. This is contemporaneous capture of the operations that produced `1f33e5fc`, not a reconstruction.
- **(ii) Entry 21 is split.** Entry 21 (line 53) ends mid-sentence — `Run-owned artefacts created by the probe (libl2.rmeta, libl3.rmeta in the repository root) were` — and its continuation, `removed; git status --porcelain then matched the entry state exactly.`, appears **after entry 45** at the end of the file. I record this as a **presentation defect, not a material evidence omission**: the substantive operations are all present, and the continuation is in the document.
- **(iii) Entry 45 cannot attest its own publication**, correctly flagged by EP. Publication is verified here from the remote instead: the EX slot and its 23 companions are present at `d635cb33` and the report blob is `8b78e4c8…` — confirmed in §2.1.
- **(iv) Repeated CI polls are consolidated and the consolidation is stated** (entry 38: "polled repeatedly … the final snapshot and per-step outcomes are preserved"), which satisfies the RF-1 prospective finding.

One further honesty signal worth recording positively: entries 8–9 disclose that a first manifest verification method was found to mangle UTF-8, was **discarded as invalid**, and was replaced by a byte-exact method. Self-reported method failure is the opposite of concealment.


## 7. EP observations O1–O6 — independent adjudication

Each observation is given the six required elements. I re-derived each from authoritative metadata and raw bytes rather than accepting EP's reading.

### O1 — Windows gate-table overstatement — **CONFIRMED; materiality MODERATE**

- **Independently verified fact.** The authoritative step census (`ci-jobs-50810943976.json`, independently reparsed: **78 success, 67 skipped, 1 failure**) and the EX's own `ci-50810943976-step-outcomes.txt` both record, in job `156808621155` (`windows-2025`): step 59 *Architecture checker (Windows)* = **skipped**, 61 *Architecture refusal self-test (Windows)* = **skipped**, 63 *Test-failure tripwire (Windows)* = **skipped**, 64 *Release build (workspace, locked)* = **skipped**, 66 *Release CLI smoke (Windows)* = **skipped**, 70 *Job summary (Windows)* = **skipped**. The submission's §8.2 table nonetheless reports **`success`** in the Windows column for the architecture checker, the refusal self-test, the tripwire, the release build and the release CLI smoke.
- **Materiality.** Moderate. The **census governs** and the table overstates. The contradiction is internal to the submission: its own census file lists those steps as skipped while its own summary table lists them as success.
- **Effect on technical acceptance.** None on AC1–AC7 or on any AC5-P item — the technical demonstration is carried by Windows step 17 and the Linux job, both green.
- **Effect on verification completeness.** Material and adverse: the table **masks a real gap** — the Windows-side architecture checker, refusal self-test, tripwires, release build and release CLI smoke did not run at this candidate at all. It also breaches AC8's rule that unrunnable checks are never reported as a pass.
- **Required corrective action.** Correct §8.2 to the authoritative census (those six Windows rows become `skipped`/not run) and state the consequence plainly. Evidence-only; no code change.
- **Competent Actor.** EX under a fresh authorised order (C-1, §12); EP to require it in the next commission.

### O2 — Interrupted transcript entry 21 — **CONFIRMED as a PRESENTATION DEFECT, not a material evidence omission**

- **Independently verified fact.** Entry 21 ends mid-sentence at line 53 and its continuation appears after entry 45 at the file's end (§6.3(ii)). Actual candidate construction, push, dispatch, security-evidence retrieval and publication are all separately and fully recorded (entries 22–45).
- **Materiality.** Low. Nothing is hidden; the continuation exists in the same document; the operations it describes are independently confirmed by the verified object graph.
- **Effect on technical acceptance.** None.
- **Effect on verification completeness.** None on substance; a readability/verbatim-integrity blemish.
- **Required corrective action.** Reflow entries 21/45 so entry 21 is whole, preserving meaning; record that it was a presentation split, not a lost command. This is a **new attempt-2 defect**, distinct from the historical E2 correction (which concerned attempt 1's missing tail).
- **Competent Actor.** EX, with C-1.


### O3 — Missing version-exact advisory query — **CONFIRMED ABSENT; NOT a required element; A1 COMPLETE as required**

- **Independently verified fact.** The A1 evidence contains the configured `cargo-deny 0.20.2` run on both hosts (scanner, archive digests, RustSec `6fe4086e…`, fetch times, 0 raw findings, 0 applicable, negative control, no R2). There is **no** version-exact OSV-style `querybatch` over the locked registry packages, which attempt 1 additionally carried.
- **Materiality.** Low-to-moderate: reduced *depth* of advisory coverage, not a missing contract element.
- **Effect on technical acceptance.** None.
- **Effect on verification completeness.** None against the **actual authorised** obligation: order item 7 names exactly six elements and all six are present; the EP authorisation (report line 110) and the corrective-readiness decision both require those six and **not** an OSV query; plan §1's command authority is the pinned workflow, whose security gate is `cargo-deny 0.20.2` with current RustSec data. The OSV query in plan §1 appears in the **historical M1-01 A1 time-limit statement** describing what that accepted statement covered, not as a standing per-order requirement. I therefore do **not** infer incompleteness, and I do **not** infer an applicable R2 finding from a query that was never run.
- **Required corrective action.** None mandatory. Optional strengthening: a version-exact advisory query at the candidate lock (`Cargo.lock` blob `77f21645…`) to restore attempt-1 depth. Recorded as a residual for EP to weigh, not a condition.
- **Competent Actor.** EP (decide whether to require depth parity); EX if commissioned.

### O4 — Four targeted Cargo commands not separately invoked — **CONFIRMED; requirement NOT SATISFIED AS SPECIFIED**

- **Independently verified fact.** Order items 1–3 name four commands (`publication_artefact_payload_framing`, `publication_artefact_framing`, `--lib`, `governed_v2_package`) and require them to be "Run, and **record verbatim** (command line, exit code, host, timestamp)". None was separately invoked — not locally (no `link.exe`) and not by the workflow, which runs `Test (workspace, all targets, locked)`. No verbatim per-command records for those four exist.
- **Materiality.** Moderate, and it is a **contract** failure rather than a coverage failure.
- **Effect on technical acceptance.** None: the behavioural coverage **was** executed, because the workspace all-targets step compiles and runs every integration target and lib test on both hosts — which is why both new cases are `… ok` on both hosts and Windows step 17 is green.
- **Effect on verification completeness.** The authorised contract lists items 1–3 **and** item 4 (the workspace all-targets gate) as **separate** requirements; the workspace suite is an **additional authorised gate, not an authorised substitute** for items 1–3. Items 1–3 are therefore **not satisfied at all as specified**. I say that plainly and do **not** retrospectively amend the contract to make the route fit.
- **Required corrective action.** Run the four commands individually on a build-capable host and record command, exit code, host and timestamp at the exact candidate (C-2).
- **Competent Actor.** EX under a fresh authorised order; EP decides whether to authorise a bounded evidence-only invocation or to amend the contract prospectively (an amendment must not retroactively cover this attempt).

### O5 — Expected values first visible in CI — **CONFIRMED NOT CIRCULAR; no defect**

- **Independently verified fact.** The two derived lengths (438/496) and digests appear only at run time; the source contains **zero** occurrences of any observed value; the derivation runs per host and produced identical values on both.
- **Materiality.** None.
- **Effect on technical acceptance.** Positive: first visibility in CI is the natural consequence of *deriving* rather than *capturing*, and identical cross-host values are evidence of determinism.
- **Effect on verification completeness.** None. First visibility in CI is **not** itself evidence of circular derivation, and the traced data flow (§5.1) positively excludes circularity here.
- **Required corrective action.** None.
- **Competent Actor.** n/a.

### O6 — Downstream mandatory Windows gates not executed — **CONFIRMED; materiality MATERIAL to verification completeness only**

- **Independently verified fact.** Because the Windows job aborted at step 57, Windows steps 58–71 are `skipped`: architecture checker (59), architecture refusal self-test (61), test-failure tripwire normal/injected (63), release build (64), release CLI smoke (66), job summary (70), and the post-job/cleanup steps. These are **mandatory plan §1 gates** whose Windows-side execution did not occur. They are **not** host-inapplicable skips — they ran on Linux and were skipped on Windows only because of the abort.
- **Materiality.** Material to verification completeness; nil to technical acceptance.
- **Effect on technical acceptance.** None.
- **Effect on verification completeness.** Substantial: even setting N102 aside, the **two-host** gate set is incomplete on Windows at this candidate. Recording these as passed (O1) compounds it.
- **Required corrective action.** None beyond a fresh authorised verification that actually reaches those steps on Windows; nothing may be reordered or weakened to reach them (C-3/C-4).
- **Competent Actor.** EP (route); EX under authorisation.


## 8. Complete two-host verification reconciliation — run `50810943976`

Run `50810943976`, `workflow_dispatch`, head `1f33e5fc330a5cb8818425b3394a88c3036fbae3`, created `2026-12-21T13:26:53Z`, `conclusion failure`. Independently reparsed from `ci-jobs-50810943976.json`: **78 success / 67 skipped / 1 failure** across all three jobs.

| Job | Id | Expected | Independently observed |
|---|---|---|---|
| `verify (ubuntu-24.04)` | `156808620667` | success | **success** — all Linux-applicable steps green; Windows-only steps `skipped` |
| `verify (windows-2025)` | `156808621155` | — | **failure at step 57**; steps 58–71 `skipped` |
| `avif-reference-oracle` | `156808623051` | skipped | **skipped** (push-conditioned; not required by M1-02) |

### 8.1 The two new cases — verified separately on each host

| Case | Linux | Windows |
|---|---|---|
| `m1_02_payload_independent_sha256_matches_the_published_vectors` | **`… ok`** (13:29:25.2238Z) | **`… ok`** (13:30:11.6224Z) |
| `m1_02_ac5p_payload_bearing_twin_roots_are_independent` | **`… ok`** (13:29:25.3395Z) | **`… ok`** (13:30:12.1053Z) |

Both ran inside `Test (workspace, all targets, locked)`: Linux step 17 = success, Windows step 17 = success. **Both new cases therefore passed on both hosts.**

### 8.2 Windows step 56 / 57 and the downstream abort — reconciled

- **Step 56** `Windows N102 isolation canaries (Windows only)` = **success** (`N102 gate: six required canaries executed and passed.`).
- **Step 57** `Windows N102 event-identity repeatability (Windows only, 12 runs)` = **FAILURE on repetition 1**.
- **Steps 59, 61, 63, 64, 66, 70** = **`skipped`** (census-verified): architecture checker, architecture refusal self-test, test-failure tripwire, release build, release CLI smoke, job summary. **The submission's §8.2 `success` entries for these Windows rows are wrong; the census governs.**

These are **mandatory** gates, not reporting steps: the architecture checker (`-p solo-cli --test check-architecture`), its `--self-test`, the normal and `SOLO_CI_INJECT_TEST_FAILURE=1` tripwires and `cargo build --workspace --release --locked` are named in plan §1 and in order item 4. Step 70 (job summary) and the post-job cleanup steps are reporting/cleanup and are correctly non-substantive. Host-inapplicable skips (Linux skips of Windows-named steps and vice versa, and the dispatch-skipped oracle) are correctly recorded as skips and are **not** counted as passes anywhere in this decision.

### 8.3 The four targeted Cargo commands

**Not separately invoked** — neither locally (no `link.exe`; `cargo check -p solo-cli --tests --locked` exit 101, `error: linker link.exe not found`) nor by the workflow, which executes the workspace all-targets suite. Their behavioural coverage was supplied by order item 4's `Test (workspace, all targets, locked)`; but items 1–3 and item 4 are **distinct requirements** in the authorised order, so items 1–3 are **not satisfied as specified** (O4). I do not record them as executed and I do not amend the contract.

### 8.4 Local checks actually performed (disclosed, not a pass for what was not run)

**RUN locally** (no linker needed): `cargo metadata --no-deps --format-version 1 --locked` (exit 0); `cargo fmt --all -- --check` at the materialised candidate tree (exit 0, empty raw log); `rustfmt --edition 2024 --check` on the new file (exit 0, after one formatting write that produced the committed bytes); a `clippy::all` control probe proving the lint set was live; and an independent JSON parse of the emitted fixture manifest. **NOT RUN locally**: `cargo check/test`, strict clippy over the workspace, the four targeted commands, `cargo-deny`, the architecture checker and self-test, the tripwires and the release build — all compilation-dependent, all blocked by the missing MSVC linker. Recorded as **NOT RUN, never as a pass**.

### 8.5 Superseded and unrelated runs

Run `50789902223` is historical for `129b9df0…` only and **verifies nothing** about `1f33e5fc…`. Run `50795262688` is a divergent-`main` scheduled failure and verifies nothing about any M1-02 candidate. Neither is used as evidence for this submission.


## 9. N102 — recurrence classification and evidence limitations

### 9.1 Exact gate and reported failure (independently verified)

- **Gate (exact name):** `Windows N102 event-identity repeatability (Windows only, 12 runs)`, **step 57** of Windows job `156808621155`, runner `windows-2025`.
- **Failure:** repetition **1** of 12:
  ```
  N102 event-identity stress failed on repetition 1
  thread 'n102::n102_01_extra_inheritable_handle_is_excluded' (2804) panicked at
    crates\solo-cli\tests\media_worker_host_smoke.rs:3237:14:
  bounded event probe answer from the real child: Worker(WriteFailed)
  ```
- **Test identity verified:** `fn n102_01_extra_inheritable_handle_is_excluded()` begins at **line 3218** of `media_worker_host_smoke.rs` (blob `f1b48818…`, 13,738 lines), and **line 3237** is exactly `.expect("bounded event probe answer from the real child");` — read directly from the blob.
- **Unchanged identities:** that file's blob is `f1b488181f424a0225e0981d2c83df8224a753d7` at `cbfc2ffe`, `129b9df0` and `1f33e5fc`; the workflow is `8933fb2f…` at all three; the media-worker production path is not in the corrective delta (§2.3). Nothing in the isolation/probe path changed.

### 9.2 What the evidence establishes, and what it does not

**Establishes:** (i) the mandatory fail-closed gate **failed** at this candidate; (ii) the **same case passed twice earlier in the same run** — step 17 at `13:29:56.714Z` (`… ok`) and step 56 at `13:31:38.266Z` (`extra_event_signaled=false control_event_signaled=false local_witness=true parent_positive_control=true child_pid=7824`); (iii) the failure came **0.53 s** after the step-56 success, at `13:31:38.795Z`; (iv) the six isolation canaries passed at step 56; (v) the corrective target itself passed on that host inside step 17; (vi) the intermittency signature is real — three invocations of the same unchanged case within ~102 s produced pass, pass, fail.

**Does not establish:** (a) any root cause — `Worker(WriteFailed)` is a typed *symptom* at the probe boundary, not a diagnosis; (b) **causal independence** from the new corrective test — although no file in the media-worker isolation/probe path changed, the new test **does** exercise the confined inspector (a separate process), so an interaction cannot be excluded on source-blob identity alone; (c) host-load or concurrency state — no such instrumentation accompanies the run, and the N102 step runs sequentially after the workspace test step in the same job; (d) that any green repetition would resolve the fault.

### 9.3 The seven binding AC4 conditions (§4.9, read verbatim, unchanged)

1. **Mandatory, fail-closed on every verification of the media-worker path** — **BINDING AND EXERCISED.** No gate was edited, skipped, reordered or weakened; the gate ran and failed. The verification fails on that gate.
2. **The fault remains an open, unproven risk; never described as resolved** — **BINDING.** I do not describe it as resolved, fixed or closed. M1-08's 0 failures in 4 repetitions cannot distinguish a rare environment-dependent fault from a resolved one.
3. **Any production correction requires a separate authorised remediation order** — **BINDING.** None authorised, proposed as authorised, or implied.
4. **Any further reproduction requires a fresh authorised bounded order with its own budget, stop rule and host-load record** — **BINDING.** No reproduction, rerun or opportunistic retry is authorised or performed. If a future bounded order yields **≥3 consistent observable failures or a deterministic cause**, it **must** classify the cause and route correction; if it does not reproduce, the documented-limits conclusion applies and **no resolution may be claimed**.
5. **Reopening triggers: an observed N102 failure in CI on the baseline line, or any change touching the media-worker isolation/probe path** — **neither limb literally satisfied.** The failure occurred on the **corrective candidate** `1f33e5fc`, not the unchanged baseline `cbfc2ffe`; and no file touching the media-worker isolation/probe path changed (the order added one test file in `solo-cli/tests`). That literal reading **does not soften anything**: condition 1 is absolute and independent of the triggers, and the mandatory gate failed during verification of the media-worker path. The risk is **re-examined and remains unresolved**.
6. **Future matrix orders record the canaries' position downstream of the component security gate, native evidence only from a build-capable host** — **BINDING.** Here the canaries (56/57) sit **after** the component security gate (step 10 on Windows), which is correct; the security gate was green, so it did not mask the canaries.
7. **No remediation, no integration, no closure by REV, no technical order** — **BINDING.** I authorise none.

### 9.4 Classification

**Unresolved intermittency in the pre-existing N102 event-probe path, observed once at a candidate that does not modify that path, on a mandatory fail-closed Windows-only gate.** It is **not** an M1-02 technical defect, **not** a proven regression, **not** a resolved risk, and **not** a waiverable gate. The G11 closure of M1-08 closed a bounded **investigation**, never a fault resolution, and that closure is not erased by this recurrence.

**Consequence:** the order is **HELD AGAINST INTEGRATION**; no acceptance, closure, retirement or promotion follows this submission while the gate is red.


## 10. A1 security evidence — completeness and R2 disposition

| Element | Independently observed |
|---|---|
| Scanner and provenance | `cargo-deny 0.20.2`; workflow-verified archives Linux `9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f`, Windows `975a22143262fd27476d19ee00c7af67978426e40e1dee94eed6bbade1cf87dc` |
| RustSec database revision | `6fe4086e32f60eab01f048dee05c271c9b681994` (commit date 2026-12-20T23:22:42+01:00) |
| Query time | fetched `2026-12-21T13:27:14Z` (Linux), `13:27:25Z` (Windows); scans immediately after |
| Scope | all four classes (`advisories`, `bans`, `licenses`, `sources`), `deny.toml` unchanged, fail-closed, no ignores, on the unchanged locked graph; both hosts (Linux step 9 success, Windows step 10 success) |
| Raw findings | Linux `advisories ok 0/0/0`, `bans ok`, `licenses ok 0/0/0`, `sources ok`; Windows `advisories ok 0/0/0`, `bans ok`, `licenses ok 0/0/102 notes` (informational licence inventory, not findings), `sources ok` — **0 errors, 0 warnings** |
| Applicable findings after triage | **0** |
| Negative control | `RUSTSEC-2026-0009` throwaway-manifest probe (Ubuntu step 11) correctly produced `advisories FAILED: 1 errors` — scanner proven live and fail-closed; **not** a finding about this candidate |
| R2 disposition | **No R2 hold.** No dependency remediation performed or authorised; clearance binds only to this revision at these fetch times |

**Completeness determination.** Order item 7 names exactly six elements — scanner, RustSec revision, exact advisory query time, raw findings, applicable findings after triage, R2 disposition — and **all six are present and independently verified**. Plan §1's command authority is the pinned workflow, whose security gate is `cargo-deny 0.20.2` with current RustSec data. **A1 is complete as required.**

**Recorded residual (not a deficiency):** the version-exact OSV-style query attempt 1 additionally carried is **absent** (O3). I do not invent a zero raw-findings result for a query that was not executed, and I do not infer an applicable R2 finding from missing evidence. F1–F6 — including F6 (`cargo-deny 0.20.2` against 0.22.3) — remain undisposed, and this snapshot is time-bound, not a standing clearance.

## 11. The four separate findings

### Finding 1 — Technical acceptance-criterion satisfaction: **SATISFIED IN SUBSTANCE, with one presentation condition**

- **AC1–AC4, AC6, AC7:** preserved byte-for-byte (§3).
- **AC5:** **satisfied — payload-bytes clause DISCHARGED.** All twelve AC5-P items independently satisfied (§4); C2-1 and C2-2 satisfied (§5).
- **AC8:** satisfied in the deliverable and underlying evidence; **not satisfied as presented** because §8.2 reports skipped Windows mandatory steps as `success` (O1). This is an evidence-presentation defect correctable without touching the candidate.
- **Net:** the corrective objective — the only thing this order was issued to do — is **achieved**. The technical criteria are met; the AC8 reporting limb and the four un-invoked targeted commands must be corrected (C-1, C-2).
- No unconditional order acceptance and no integration readiness follow from this finding.

### Finding 2 — Complete verification-gate satisfaction: **NOT SATISFIED**

Four independent grounds:

1. **Mandatory gate failed:** `Windows N102 event-identity repeatability (Windows only, 12 runs)` failed on repetition 1 (§9).
2. **Consequential Windows incompleteness:** steps 59/61/63/64/66/70 did not run at this candidate (§8.2, O6) — the Windows-side architecture checker, refusal self-test, tripwires, release build and release CLI smoke are missing, and the §8.2 table conceals this (O1).
3. **Four targeted commands not invoked:** order items 1–3 were not executed as specified; the workspace suite (item 4) supplied coverage but is not an authorised substitute (O4).
4. **A1 depth:** complete as required, but shallower than attempt 1 (no version-exact advisory query) — a residual, not a breach (O3).

### Finding 3 — Overall order acceptance: **ACCEPT IN PART / ACCEPT WITH CONDITIONS**

- **Accepted:** the AC5 payload-bytes clause is discharged; AC1–AC4, AC6, AC7 are preserved; all twelve AC5-P items are satisfied; C2-1 and C2-2 are satisfied; E1 and E2 are discharged in substance.
- **Not accepted:** the order as a whole. The verification gate set is not satisfied, so M1-02 cannot be accepted, closed, retired or integrated at this candidate. **No unconditional acceptance.**
- **Conditions:** C-1 … C-5 (§12), each with its competent Actor and resume condition.

### Finding 4 — Integration readiness: **NOT READY — integration is NOT permitted**

The mandatory N102 gate is unsatisfied. Under AC4 condition 1 and condition 7 this decision authorises **no** integration, no target advance, no deployment, no release and no `main` promotion. `solo-wo-118-avif-v4-r01` remains at `cbfc2ffe…` and is unchanged.


## 12. The conditions and their competent Actors

| # | Condition | Competent Actor | Exact resume condition |
|---|---|---|---|
| **C-1** | Correct the submission's §8.2 Windows column to the authoritative census (59/61/63/64/66/70 = `skipped`/not run, with the consequence stated), and reflow the `commands-transcript.txt` entry 21/45 split and the E2 orphaned sentence. Evidence-only; no code change. | **EX**, under a fresh authorised order | Corrected evidence published and independently checked against the census |
| **C-2** | Run the four targeted Cargo commands individually at the exact candidate on a build-capable host, recording command, exit code, host and timestamp verbatim; or EP formally decides (prospectively only) how items 1–3 are to be satisfied. | **EX** (execution) / **EP** (contract decision) | Either the four verbatim records exist at `1f33e5fc…`, or an EP amendment is recorded that does not retroactively validate this attempt |
| **C-3** | Bring the Windows host to a state where the post-N102 mandatory steps actually execute — i.e. resolve the N102 block, not route around it. No reorder, skip, weaken or `continue-on-error`. | **EP** (route) / **EX** (execution) | A fresh authorised verification reaches steps 59/61/63/64/66 on Windows with the gate set intact |
| **C-4** | Register and commission the bounded N102 diagnostic order (§13) with its own budget, stop rule, host-load record and independent readiness. | **EP** (registration + commission) / **REV** (readiness) | N102-DIAG-01 readiness disposition recorded; execution separate |
| **C-5** | Authorise the diagnostic workspace/host and any compute, and confirm no target/release decision is implied. | **Owner** (reserved) | Recorded Owner authorisation for the bounded diagnostic host; D-Target and release remain reserved |

**Remaining blocker (stated expressly):** the unsatisfied mandatory N102 gate, plus the evidence-only defects C-1 and C-2. **Overall order acceptance is withheld** until the mandatory gate is satisfied on a lawfully verified candidate and the evidence defects are corrected.

## 13. The proposed separate N102 diagnostic route — assessed

EP proposes **`N102-DIAG-01`** (stream **S51**, class Spike/EX→REV, **proposed, unregistered, unauthorised**). My assessment of the three options:

- **A. A separately governed bounded diagnostic investigation — SUPPORTED. This is the minimum necessary route.** The evidence establishes an observed intermittent failure on an unchanged path, with a genuine pass/pass/fail signature inside one run, no deterministic cause, and no host-load data. That is precisely the situation AC4 condition 4 and condition 5 exist to handle, and it is the **least** intrusive lawful step.
- **B. A sufficiently evidenced corrective remediation proposal — NOT SUPPORTED.** There is no cause to remediate: `Worker(WriteFailed)` is a symptom, there is one failure (not ≥3), and no deterministic cause has emerged. Condition 4 forbids classification-then-correction until such evidence exists, and condition 3 requires any production change to be a **separate** authorised remediation order. Proposing a fix now would be speculation.
- **C. Further evidence preparation before either route — NOT REQUIRED as a separate step.** The single observed failure is already a lawful trigger for a fresh authorised bounded order; "preparing more evidence" would itself be an unauthorised reproduction.

**Minimum necessary scope if A is taken (C-5, C-4):**

- **Baseline/candidate comparison:** compare `n102_01_extra_inheritable_handle_is_excluded` at the unchanged baseline `cbfc2ffe…` against the corrective candidate `1f33e5fc…`, since the only candidate delta is a new test that exercises the confined inspector.
- **Host capability:** one explicitly authorised **Windows** host able to build and link natively (the `windows-2025` runner or an Actor-operated equivalent), recorded by identity.
- **Failure capture:** child-process lifecycle (spawn/exit codes, `child_pid`), the typed probe error, the `n102_01` identity line, and an ANSI-stripped raw-log companion.
- **Host-load controls:** a recorded host-load state and **no concurrent full-workspace build** on the same host.
- **Bounded repetition and wall-clock:** an explicit repetition count and wall-clock budget recorded **before** execution (M1-08 used 4 repetitions / 72 canary executions / 13.47 s; a diagnostic should be bounded but large enough to expose a rare fault).
- **Stop conditions:** stop on the first unauthorised condition, host drift or budget exhaustion; **≥3 consistent failures or a deterministic cause ⇒ classify the cause and route correction**; non-reproduction ⇒ documented-limits conclusion, **never** resolution.
- **Security-gate masking risk:** keep the canaries downstream of the component security gate, and ensure a security-gate change or a red security gate cannot mask them; supply native evidence only from a build-capable host (condition 6).
- **Independent readiness:** REV validates the order, budget and stop rule **before** any EX execution, and independently assesses the outcome.
- **Owner-reserved decisions:** workspace allocation and compute for the diagnostic host, and any target/release decision — all reserved.

**Does a separate order preserve the M1-02 achievement without consuming its final corrective attempt? YES.** The M1-02 technical objective is met (§11 Finding 1); the blocker is an environmental/intermittency risk on an unchanged path. Routing it through a diagnostic order keeps **M1-02 technical attempt 3 unspent**, which is the correct accounting (§15).

I do **not** register, authorise or execute N102-DIAG-01, and I grant no production remediation authority. Architecture/scope decisions return to MCA; reserved decisions to the Owner.


## 14. Exact remaining work and resume route

Classified precisely:

- **Technical deficiencies attributable to M1-02: NONE.** The payload-bytes clause — the whole point of this corrective order — is discharged, and every other criterion is preserved. Nothing in the candidate or the production module needs to change.
- **Evidence-only deficiencies:** (a) §8.2 Windows column overstatement (O1); (b) the four targeted commands not recorded verbatim (O4); (c) the transcript entry-21 split and the E2 orphaned fragment (O2, §6.2). All correctable without touching `1f33e5fc…`.
- **Missing mandatory verification:** the N102 event-identity repeatability gate (Windows) failed; and the Windows architecture checker, refusal self-test, tripwires, release build and release CLI smoke did not run at this candidate.
- **N102 diagnostic/remediation requirements:** a fresh authorised bounded diagnostic order (C-4) is the minimum next step; any production correction would need a separate authorised remediation order (condition 3).
- **Required MCA decisions:** none for the payload clause. MCA is engaged only if the diagnostic reveals an architecture/scope consequence.
- **Required Owner decisions:** authorise the bounded diagnostic workspace/host and any compute (C-5); D-Target and release remain reserved and untouched.

**Recommended competent next Actor: EP.** EP consumes this decision, decides the route (register and ready `N102-DIAG-01`; commission a bounded EX order for C-1/C-2 evidence corrections), and keeps M1-02 held against integration. **Prerequisites:** a recorded REV readiness disposition for the diagnostic order; a recorded EP decision on items 1–3; and the mandatory gate satisfied on a lawfully verified candidate before any acceptance or integration is considered.

## 15. Technical attempt accounting — recommendation

- Reviewed attempt: **M1-02 technical attempt 2 of 3**.
- **Recommendation: do NOT consume M1-02 technical attempt 3.** Reasons: the technical objective is achieved; the failure is a mandatory-gate failure on an **unchanged** path, not an M1-02 acceptance defect; AC4 condition 4 forbids an opportunistic rerun; and consuming the final attempt on an environmental intermittency would exhaust the order's remedy budget for the wrong cause. Attempt 3 should remain available if a future **lawfully authorised** re-verification reveals an M1-02-specific defect. This decision neither consumes nor resets any attempt, and it does not rename or renumber the objective.

## 16. Preserved obligations (confirmed preserved, none retired)

- **NF-05** — remains an **open GAP**: never a pass, never an M1-02 gate, never claimed resolved.
- **F1–F6** — undisposed; F6 (`cargo-deny 0.20.2` against 0.22.3) live.
- **D-PIN-01 / S50 `record_revision: 5`** — `submitted-for-review`, actor OWN, unchanged.
- **The N102 unresolved risk and all seven binding AC4 conditions** (§4.9) — unchanged and in force.
- **D-1** workspace-authority disposition — unresolved, Owner-routed.
- **Permanent-checkout reconciliation** — open, Owner-routed.
- **Model-framework governance matter** (`.seaop/skills/model-allocation/SKILL.md` and `.docs/project.md` line 17) — open, Owner/framework.
- **Owner-reserved D-Target and release decisions** — untouched.
- **All original and corrective M1-02 evidence** (attempt-1 slot 13 paths, corrective slot 24 paths, readiness and corrective-readiness decisions) — **not retired**.
- **Historical M1-08 acceptance and closure pins** — preserved; the closure of a bounded investigation is not erased by this recurrence.

**No G11 retirement was performed. No order was deleted. The register remains at 37 orders.**

## 17. Workspace, preservation and hygiene

- **Workspace:** the one established permanent private project root, alias `solo-rev-m1-02-review-02`. No clone, worktree, alternate root or sibling clone; `D-1` not repeated.
- **Preserved exactly as found (entry state):** `HEAD b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844` on `seaop/communication` (branch ref still `b0541a2…`, **behind 35 at entry**); the normal Git index (SHA-256 `05bdcc992b8b83c10d96b35f5041ba69b9487d67edcda49f951f74cd734c37d5`, 17,113 bytes, captured before publication and **re-verified byte-identical after**); the **five pre-existing tracked `.docs` deletions** (`D-PIN-01-MCA-01.md`, `execution-plan.md`, `HO-D-PIN-01-MCA-01.md`, `project.md`, `S50.yaml`); the untracked `.docs/reports/` tree; the stale untracked `.docs/state/streams/S14.yaml` (local `record_revision: 2`, never used as authority); and every pre-existing local branch. **After this run's own publication the branch reports "behind 36"** — the remote advanced by exactly the one commit published here; no tracked content, index entry or branch ref changed.
- **Pinned reads:** everything from the Git object store; the stale worktree never used as authority.
- **Scratch:** one run-owned directory `.temp/rev-m1-02-review-02/` (extracted governance records, blobs, the isolated index and the authored report). It is removed after publication and readback; the post-publication residue check and the re-verified checkout state appear in the Owner return, which is the only artefact that may attest checks performed later.
- **Remote-inspection effects (disclosed):** `git fetch origin --prune` updated `.git/FETCH_HEAD` and the remote-tracking refs, including `origin/seaop/communication` (to `083f346e`) and `origin/solo-wo-m1-02-r01` (to `1f33e5fc`). The publication pushed the new commit **by SHA**, so no local branch was advanced and no working-tree file changed.


## 18. Publication record and next route

- **Changed path (the only one):** `.docs/reports/S14/rev-m1-02-review-02/execution-report.md` (this report), added on `seaop/communication` as a **normal non-forced fast-forward** on the live tip `083f346ebe37ba2c279b8df7e6c800aee8aa90d4`. The commit is built through a scoped `GIT_INDEX_FILE` under `.temp/rev-m1-02-review-02/` seeded from `083f346e`, so the tree differs from its parent by **exactly one added path** with zero modifications and zero deletions; **no product file is ever staged** into the communication commit.
- **The publication SHA is reported in the Owner return, not predicted here.** This report cannot attest its own publication; the remote readback (commit object, parent, changed-file inventory, blob/path availability) is recorded in the Owner return after the push.
- **GIT_INDEX_FILE** was cleared and verified unset before the permanent index was inspected, and the permanent index was re-hashed afterwards to confirm it is unchanged.
- **No other write:** no product, test, fixture, manifest, lockfile, workflow, `deny.toml`, pin, plan, state, assignment, handoff, framework or other governance file was modified. No retirement.

### 18.1 Executable next-Actor prompt (Owner copy-paste, rendered privately)

```
ROLE: EP
ACTION: Consume the independent REV M1-02 corrective outcome review attempt 2 decision (ACCEPT IN PART / ACCEPT WITH CONDITIONS; technical criteria satisfied, AC5 payload clause DISCHARGED; verification gates NOT satisfied; N102 mandatory gate FAILED; integration NOT ready) and issue the exact lawful route: register and ready the bounded N102 diagnostic order, and commission the bounded evidence-only corrections, without consuming M1-02 technical attempt 3.
STREAM: S14
REPO: https://github.com/provelopment/provelopment-foundation-solo
MODE: local-only, documentation-only
LOCAL: <owner-supplied permanent private project root; alias solo-ep-m1-02-post-review>
COMM: seaop/communication@<this REV publication SHA, from the Owner return>
CODE: reviewed candidate solo-wo-m1-02-r01@1f33e5fc330a5cb8818425b3394a88c3036fbae3 (tree b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a); base cbfc2ffe1162bb8c079b7e5c1478e08b9f079975 (tree 6ba6d6b5447624e006340540ff59856074e23fe5); main 7b36b2495cc4f4132caf25705f8d8be5d03d2611 read-only; NO integration, NO promotion
READ: AGENTS.md; .seaop/roles/ep.md; .seaop/procedures/ep.md
SKILLS: .seaop/skills/git-github/SKILL.md; .seaop/skills/model-allocation/SKILL.md; .seaop/skills/project-planning/SKILL.md
MODEL: MODEL RECOMENDED: deepseek-v4.1-flash (owner-directed declaration; serving model unobservable; disclose honestly)
DECISION INPUT: .docs/reports/S14/rev-m1-02-review-02/execution-report.md at the REV publication SHA above
TASKS:
 1. Record the REV decision; keep M1-02 HELD AGAINST INTEGRATION. Do NOT accept, close, retire, integrate, deploy, release or promote main.
 2. Register N102-DIAG-01 (proposed stream S51, class Spike, EX->REV) as a bounded diagnostic order with an explicit authorised Windows host, candidate-and-baseline comparison (cbfc2ffe vs 1f33e5fc), bounded repetition count, wall-clock budget, recorded host-load state, failure-capture requirements, stop conditions, no concurrent full-workspace build, security-gate masking avoidance, and the rule that >=3 consistent failures or a deterministic cause must classify and route correction while non-reproduction is NOT resolution. Advance the register count only on authorised registration (37 -> 38).
 3. Commission independent REV readiness for N102-DIAG-01 before any EX execution.
 4. Commission a bounded EX order for the evidence-only corrections C-1 (correct the section 8.2 Windows column to the authoritative census; reflow transcript entry 21/45 and the E2 fragment) and C-2 (run the four targeted Cargo commands individually at 1f33e5fc with verbatim command/exit-code/host/timestamp records, or record an EP decision that applies prospectively only).
 5. Preserve: NF-05 open GAP; F1-F6; D-PIN-01 / S50 record_revision 5; the N102 unresolved risk and all seven binding AC4 conditions; D-1; permanent-checkout reconciliation; the model-framework governance matter; Owner-reserved D-Target and release; all original and corrective M1-02 evidence and the M1-08 closure pins. No G11 retirement.
 6. Do NOT consume or reset M1-02 technical attempt 3. Route reserved decisions to the Owner and any architecture/scope question to MCA.
OUTPUT: published execution report, updated execution-plan revision and stream state, exact assignment/handoff for the next Actor, and a clean Owner return with the verified publication SHA.
```

### 18.2 Post-publication verification (recorded after the push)

Recorded here because, per G11 and the Owner direction, only a post-publication act may attest a publication:

- **Remote tip:** `git ls-remote origin refs/heads/seaop/communication` = `802687aa7cae0229e8323a73c49c778857a2f97d`; `origin/seaop/communication` resolves to the same after `git fetch`.
- **Commit object:** tree `45d01e3fc452ae24da6ba5790c06f6c982c1e584`, **single parent** `083f346ebe37ba2c279b8df7e6c800aee8aa90d4`.
- **Changed-file inventory vs the previous tip:** exactly one entry, `A .docs/reports/S14/rev-m1-02-review-02/execution-report.md`; **0 modified, 0 deleted**.
- **Committed object readback:** the report path resolves in the pushed commit to blob `812cb5491d57279824154fd48f69b11c16d04827`.
- **Push outcome:** `083f346..802687a` — a normal non-forced fast-forward, exit 0.
- **Permanent checkout re-verified after publication:** `HEAD` still `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844`; local branch ref `seaop/communication` still `b0541a2…`; `.git/index` still SHA-256 `05bdcc99…`, 17,113 bytes (byte-identical to the pre-publication capture); and `git status --porcelain` still shows exactly the five pre-existing tracked `.docs` deletions and the two pre-existing untracked entries. No tracked file, index entry, branch or worktree file changed.

**Disclosed handling defect (no effect, corrected).** After building the commit I briefly assigned `GIT_INDEX_FILE` an **empty string** instead of unsetting it. Under an empty value a `git status` invocation used a non-existent index and therefore reported a spurious full-tree staged-deletion/untracked set. I recognised it immediately, removed the variable, and re-ran `git status`, which returned the true entry state. The real `.git/index` hash was identical throughout, so this was a **display artefact of my own environment variable, not any change to the repository, index, refs or worktree**. It is recorded because an unexplained status anomaly must never be left unremarked, and because the requirement to clear `GIT_INDEX_FILE` before inspecting the normal index is exactly the control that catches this.


## 19. Limitations of this review (stated plainly)

- This was a **product-read-only, local-only** review. I inspected source, raw Git bytes and published CI evidence; I did **not** build, test, lint, scan, reproduce N102 or dispatch CI.
- The technical adjudication rests on independent source inspection plus the two-host execution evidence at the exact candidate. It does not substitute for the failed mandatory gate: technical success is **not** verification success.
- The A1 determination is bounded to this revision and these fetch times and is not a standing clearance.
- The serving model, provider, catalogue tag, entitlement and credits are not observable and are not claimed (G09).
- I did not execute the sanitiser or the tests, so I make no claim about `sanitize_svg_v1`'s own correctness; I only verify that the expectation is derived by an independent path from the artefact under test.

`S50.yaml` carries both `revision: 3` and `record_revision: 5`. The schema requires both fields as integers, so the file is schema-valid, but the two values diverge. It is pre-existing, unrelated to M1-02, and not mine to edit. Recorded for EP/MCA as a state-record consistency item only; it has **no** effect on this review.
