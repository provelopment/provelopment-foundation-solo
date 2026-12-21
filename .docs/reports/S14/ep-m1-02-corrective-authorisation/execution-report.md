# Execution report — EP M1-02 corrective authorisation: C2-1 and C2-2 discharged, corrective EX authority issued (S14)

<!-- role: EP | stream: S14 | run alias: solo-ep-m1-02-corrective-authorise | mode: documentation-only, local-only -->

## 1. Run identity, authority and scope

- **Role / class:** EP, planning and authorisation run under EP role authority (`.seaop/roles/ep.md`, `.seaop/procedures/ep.md`). Not implementation, not verification of executed work, not acceptance, integration, closure, audit or release.
- **Assignment:** Owner dispatch `SEAOP OWNER DISPATCH — FOUNDATION SOLO`, role EP, action "consume independent corrective readiness disposition, discharge C2-1 and C2-2, and issue bounded M1-02 corrective EX authorisation", stream S14, technical attempt 2 of 3, mode `local-only`, documentation-only, communication pin `seaop/communication@aeb493da436b3d869b6126cd494e1aab90eb3c4f`. Workspace alias `solo-ep-m1-02-corrective-authorise`; report slot `.docs/reports/S14/ep-m1-02-corrective-authorisation/execution-report.md` (allocated and absent at entry).
- **Model route (G09 disclosure):** `MODEL RECOMENDED: deepseek-v4.1-flash` per Owner direction. The model, provider, catalogue tag, entitlement and credits **actually serving this session are not observable from inside the run** and are **not** claimed. No catalogue check, provider fallback, provider switch, overage or paid processing was performed. The recommendation is not serving-model attestation.
- **Environment:** Microsoft Windows NT 10.0.26300.0; PowerShell 7.7.1; Git 2.56.0.windows.3; Python 3.13.17 with PyYAML (read-only structural validation of the replaced stream record; nothing installed). Date 2026-12-21.

## 2. Outcome

**The independent ACCEPT WITH CONDITIONS readiness disposition was consumed, both binding conditions C2-1 and C2-2 were formally discharged by binding authorisation wording, the reviewed corrective package was re-issued as AUTHORISED without any material change to its scope, write boundary or acceptance criteria, and EX authority for M1-02 corrective attempt 2 was issued.**

No implementation of the correction was performed. No planning or readiness cycle was added. No acceptance, integration, closure, deployment, release or `main` promotion was granted. **AC5 remains partially satisfied with its payload-bytes clause UNMET**; the corrective property is unproven until an authorised EX demonstrates it and an independent review accepts it.
## 3. Consumed independent readiness decision

`seaop/communication@aeb493da436b3d869b6126cd494e1aab90eb3c4f:.docs/reports/S14/rev-m1-02-corrective-ready/execution-report.md`, blob **`56a4ea44cc0b7c26be7d71a1ac622387600c9221`** (41,513 bytes), readiness-review attempt 1 of `M1-02-REV-READY-02` r1, **ACCEPT WITH CONDITIONS**. RC1–RC12 were each independently assessed by that reviewer and are recorded here as assessed, not re-adjudicated:

| RC | Recorded disposition |
|---|---|
| RC1 | MET — ancestry, base and candidate integrity; corrective descends by normal fast-forward from `129b9df0…`; base `cbfc2ffe…` unchanged; expected cumulative delta two added, zero modified, zero deleted |
| RC2 | MET — AC1–AC8 and C1 preserved unamended; accepted portions not reopened |
| RC3 | MET — corrective scope and non-authorised status exact |
| RC4 | MET **with conditions C2-1/C2-2** — `CARGO_BIN_EXE_solo-cli` availability to a `crates/solo-cli/tests` target confirmed; the run-50785827594 `port-refused-v3` cause genuinely removed by the boundary change; two approved 24×24 catalogue fixtures identified |
| RC5 | MET **subject to C2-1** — independent expectation derivation feasible via the public pure `sanitize_svg_v1` over repository-pinned fixture bytes plus the test's own in-file SHA-256 |
| RC6 | MET — one-file boundary and the four byte-identical objects verified |
| RC7 | MET — verification set complete and lawful; both N102 gates by exact name and fail-closed; run `50789902223` historical for `129b9df0…` only |
| RC8 | MET — isolated-index and Git-plumbing method feasible with no clone, worktree or checkout move |
| RC9 | MET — E1 and E2 confirmed and correctable without inventing history; corrected five-run narrative |
| RC10 | MET — corrective attempt 2 of 3; readiness-review and technical-attempt counters kept distinct |
| RC11 | MET — records consistent at **37** orders with no invented refs |
| RC12 | MET — obligations preserved |

**Parent outcome decision preserved (not reopened):** `seaop/communication@b33810a566931cb9400cd42e8a498c09c0fae4d3:.docs/reports/S14/rev-m1-02-review/execution-report.md`, blob `84373e02783978b236247f902478ea2a3d6d9f3d` — **ACCEPT IN PART / ACCEPT WITH CONDITIONS**: AC1, AC2 (with its recorded exercised-shape limitation), AC3, AC4, AC6, AC7 and AC8 satisfied subject to their recorded limitations; **AC5 partially satisfied, payload-bytes clause UNMET**; E1 and E2 confirmed low-materiality evidence-completeness defects; corrective route FEASIBLE WITH CONDITIONS. No acceptance of the payload clause, no integration and no closure follow.


## 4. C2-1 — discharged (exact binding wording, as incorporated in the assignment)

> **C2-1. The expected payload bytes must be independently sourced, never observed.** The expected canonical payload bytes for each root are **derived by the test** from the **repository-pinned approved fixture source bytes** by applying the approved deterministic upstream function `solo_adapters::sanitize_svg_v1(source: &[u8]) -> Result<SvgSanitizedV1, SvgRefusalV1>` and taking `SvgSanitizedV1::canonical()` as the expected payload byte sequence. `sanitize_svg_v1` is a public pure function re-exported from `solo-adapters` and is **upstream of the publication artefact/store framing derivation under verification**. The expected payload **length** is the length of exactly those derived bytes; the expected payload **digest** is computed by the test's **own in-file SHA-256** implementation (FIPS 180-4; in-file precedent at `crates/solo-adapters/tests/publication_artefact_framing.rs`). The test must **not** use `SvgSanitizedV1::canonical_digest()` or any production digest helper as the source of an expected value.

**Prohibited sources of any expected value** (binding): confined-inspector observed output; `ArtefactMediaV1::output_sha256()`; `publication_artefact_sha256_v1`; `inventory()`; `inventory_sha256()`; `html_sha256()`; observed stored media files; any observed inventory, artefact output or byte string captured as a golden. Production functions may be inspected or invoked **as the actual subject of assertions**, never as a circular source of expected framing identities. The upstream sanitiser is admissible **only** as the independently sourced payload-byte derivation route identified by REV; this discharge does **not** establish independent correctness of the sanitiser.

**Required sequence** (binding): (1) verify the pinned fixture source bytes against their pinned SHA-256; (2) derive expected canonical bytes through `sanitize_svg_v1`; (3) take the expected length directly from those bytes; (4) compute the expected SHA-256 with the test's own in-file implementation; (5) independently author the expected `media` and `record` inventory rows; (6) independently author the complete expected inventory text and trailer digest; (7) construct the actual artefacts through the approved confined inspector and the existing public production interfaces; (8) compare the **stored** payload bytes read back from `media/` against the independently derived expected canonical bytes.

### 4.1 Verified approved fixture identities (observed in this run)

All values below were verified against the pinned candidate `129b9df017146f2df440db60f00698176a13ee17` (tree `52cf6fe3d327bd855bcdf71229146915bd79ea3c`) by reading raw Git bytes and hashing them with SHA-256; no value was taken from the reviewer's prose without re-verification.

| Item | Verified value |
|---|---|
| Fixture A repository path | `platform/assets/icons/icon-about.svg` |
| Fixture A mirror (available to a `crates/solo-cli/tests` target) | `crates/solo-cli/tests/fixtures/foundation-donor-icons/icons/icon-about.svg` |
| Fixture A Git blob (identical at both paths) | `c407077e4f849eaf536908a9ee444c4aa4752af4` (439 bytes) |
| Fixture A source SHA-256 | `bf4377dff0aaaddf1676a4bb7292f90f1102f19daaca7021331ba6a191317c1c` — **matches the approved catalogue record** |
| Fixture B repository path | `platform/assets/icons/icon-home.svg` |
| Fixture B mirror | `crates/solo-cli/tests/fixtures/foundation-donor-icons/icons/icon-home.svg` |
| Fixture B Git blob (identical at both paths) | `3d738af7ff081cd372e408600ce025e464a37aac` (482 bytes) |
| Fixture B source SHA-256 | `cb742a3b1aa0007ec0c3f26f898e5833c6e67476e136b8eae3c52e2f2c751b5c` — **matches the approved catalogue record** |
| Approved catalogue | `platform/assets/catalogue-1.0.0.json`, blob `a02db1605bac6cf1b45214a07b452d58895d7742`, **SHA-256 `ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7`**, 81 declared assets |
| Catalogue membership | both ids declared: `icons/icon-about.svg` and `icons/icon-home.svg`, `mediaClass: image`, `mime: image/svg+xml`, `width: 24`, `height: 24`, MIT (`Paweł Kuna`, Tabler Icons v3.46.0 provenance) |
| Upstream function | `pub fn sanitize_svg_v1(source: &[u8]) -> Result<SvgSanitizedV1, SvgRefusalV1>` in `crates/solo-adapters/src/graphic_svg_inspection.rs`, re-exported from `crates/solo-adapters/src/lib.rs`; `SvgSanitizedV1::canonical()`, `canonical_len()`, `canonical_digest()` public |

No fixture pin was invented or substituted: the two paths, blob ids, source digests and catalogue digest all resolve exactly as recorded, and the catalogue digest equals the reviewed target's own `APPROVED_CATALOGUE_SHA256` constant, so the library the test will use is the approved one.


## 5. C2-2 — discharged (exact binding stop condition, as incorporated in the assignment)

> **C2-2. A canonicalisation mismatch must stop the order, not relax the expectation.** If the actual retained payload bytes produced through the confined inspector differ **byte-for-byte** from the independently derived expected canonical bytes, **EX must stop and return to EP** under the stop conditions of the order. The mismatch must **not** be resolved by: capturing the observed output as a golden; changing the expected values to match the observed output; weakening AC5-P item 3; weakening AC5-P item 7; substituting a mock inspector; bypassing confinement; modifying production code; modifying approved fixtures; or expanding the technical write boundary.

The inspector-versus-sanitiser correspondence is **source-supported but empirically unproven** at authorisation. EX must establish it on the exact corrective candidate and report the outcome explicitly, whether it holds or not. Failing to establish it is a **blocked** outcome, not a licence to reinterpret the requirement. **C2-2 is discharged through an explicit fail-closed execution condition, not through any claim that the correspondence already holds.**

## 6. Technical boundary, ancestry and preservation (unchanged)

- **Authorised new technical file (exactly one):** `crates/solo-cli/tests/publication_artefact_payload_framing.rs`. `crates/solo-cli/Cargo.toml` (blob `9debd55028723a683b9005cb6b813310301d808e`) declares only the `check-architecture` target explicitly, so the new file is auto-discovered and **no manifest or lockfile change is needed or permitted**.
- **Byte-identical objects verified at the candidate:** reviewed test `crates/solo-adapters/tests/publication_artefact_framing.rs` = `4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3`; production `crates/solo-adapters/src/publication_artefact.rs` = `5748f8590bbe86350ca7d6e46da0558bb905b6ec` (**identical at base `cbfc2ffe…` and candidate — zero production delta**); `.github/workflows/rust-verify.yml` = `8933fb2f1e0363962b62d49339e501428059439a`; `crates/solo-cli/tests/governed_v2_package.rs` = `0e112f42129f9772ebbd635a1f27662fa8a4bd48`.
- **Ancestry verified:** candidate `129b9df0…` resolves with tree `52cf6fe3…` and **exactly one parent** `0b04b982a473869b7a1acd84a71ee4edfa6103fb`; base `cbfc2ffe…` tree `6ba6d6b5…`; `git diff --name-status cbfc2ffe..129b9df0` = `A crates/solo-adapters/tests/publication_artefact_framing.rs`; `--shortstat` = 1 file changed, 1,313 insertions(+), 0 deletions. The expected corrective delta against `129b9df0…` is exactly one added path; against `cbfc2ffe…` two added, zero modified, zero deleted.
- **Branch route:** one new commit parented exactly on `129b9df0…` on the existing branch `solo-wo-m1-02-r01`, followed by a normal non-forced fast-forward push. **No** separate corrective branch, force-push, `--force-with-lease`, rebase, reset, ref rewrite, branch deletion/re-creation, `gc`/prune of reachable objects, or attempt-accounting reset. The corrective SHA must be established by actual commit creation and readback and is never predicted.
- **Preserved:** `governed_v2_package` target and every other technical file; no production delta; no fixture, dependency, Cargo manifest, lockfile, workflow, gate, corpus, shared-harness or crate-root change; no new production root preference, root resolution or discovery behaviour; no duplicate implementation of the existing 1,313-line framing target (smallest suitable test-only implementation required).

## 7. AC5-P and E1/E2 — preserved without weakening

All twelve AC5-P requirements are re-issued unchanged in the authorised assignment: (1) one genuinely payload-bearing artefact per root; (2) exactly one expected graphic payload per artefact; (3) **unequal stored payload bytes asserted on bytes read back from the stored files**; (4) distinct candidate, manifest and inventory identities; (5) distinct Page bytes; (6) independently authored inventory text and digest; (7) independently established expected payload bytes, length and digest, now bound to the C2-1 route; (8) exact expected `media` and `record` rows matching stored `media/` listings; (9) own-identity reload for each root; (10) both-direction cross-root refusal as `corrupt-record` / `expected-inventory-digest`; (11) no fallback, leakage, substitution, overwrite or silent repair; (12) separate Linux and Windows evidence. Explicit caller-selected roots are fixed as `publication-payload-a` and `publication-payload-b`; the real `CARGO_BIN_EXE_solo-cli` executable and `ConfinedGraphicInspectAdapterV4` are required, using the existing public `unify_candidate_v1` → `from_candidate` construction route, with no private-interface access, mock inspector or confinement bypass. **AC1–AC8, C1 and AC5-P are not weakened, restated or replaced.**

**E1:** genuine authoritative metadata for historical run `50787908441` must be retrieved, with the actual retrieval command and exit code recorded, the head verified against `0b04b982…`, and the original erroneous evidence file preserved. **E2:** a clearly labelled **historical reconstruction** of the final attempt-1 candidate creation, push and dispatch of run `50789902223` must be supplied from authoritative Git and GitHub records, with no invented command lines, timestamps or exit codes and known facts distinguished from unavailable contemporaneous evidence. The corrected five-run narrative is re-stated exactly: `50785250335` failed; `50785827594` failed; `50787370489` failed; `50787908441` successful at the superseded candidate; `50789902223` successful at the reviewed candidate. Complete contemporaneous capture is required for corrective attempt 2, and all corrective evidence belongs in `.docs/reports/S14/ex-m1-02-corrective/` with every original attempt-1 record preserved.


## 8. Correction verification requirements (authorised, unchanged)

The authorised assignment requires, at the exact corrective candidate and recorded verbatim with command line, exit code, host and timestamp:

1. `cargo test -p solo-cli --test publication_artefact_payload_framing --locked`
2. `cargo test -p solo-adapters --test publication_artefact_framing --locked`
3. `cargo test -p solo-adapters --lib --locked`
4. `cargo test -p solo-cli --test governed_v2_package --locked`
5. The complete applicable plan §1 gate set: formatting (`cargo fmt --all -- --check`); strict clippy (`--workspace --all-targets --all-features --locked -- -D warnings`); workspace all-targets tests (`--locked --no-fail-fast`); pinned `cargo-deny 0.20.2` with `deny.toml` fail-closed and no ignores; the architecture checker and its `--self-test` refusal self-test; the gate tripwire in its normal and `SOLO_CI_INJECT_TEST_FAILURE=1` injected runs; the locked release build; the applicable reproducibility comparison.
6. Fresh **exact-candidate** Linux and Windows verification through the **unchanged** approved `rust-verify` workflow, after validating permissions, trigger, runner cost and side effects before dispatch. **No** workflow edit, no trigger edit, no baseline push, no paid runner and no PR-for-CI. Run `50789902223` remains historical evidence for the reviewed candidate `129b9df0…` only and verifies nothing about the corrective candidate.
7. Exact corrective-candidate raw logs, job IDs, host outcomes, applicable skips, and honest local **NOT RUN** records distinguished from passes.

## 9. Mandatory N102 gates and security controls (preserved)

Both mandatory N102 gates are required **by exact name**, unchanged and fail-closed (verified present in the workflow at the candidate and at the base blob `8933fb2f…`):

- `Windows N102 isolation canaries (Windows only)`
- `Windows N102 event-identity repeatability (Windows only, 12 runs)`

All **seven** binding AC4 resume conditions in plan §4.9 remain in force and unchanged. **N102 remains unresolved**; the fault may not be described as resolved, fixed or closed, and the gate may not be edited, skipped, reordered or weakened.

Fresh candidate-specific **A1** security evidence is required during corrective execution, recording the exact scanner version, the RustSec database revision, the exact advisory query time, the raw advisory findings, the applicable findings after affected-range triage and the **R2 disposition**. **EX must stop on an applicable R2 hold.** No dependency remediation is authorised. **NF-05 remains an open GAP, never a pass.**

## 10. Workspace authority (preserved)

The established permanent private project root is used, with the independently reviewed isolated-index and Git-plumbing method preserved. **No** new clone, worktree, alternate root or permanent checkout move; the normal index, existing branches, the five pre-existing tracked documentation deletions and unrelated retained work are preserved. Run-owned scratch belongs under the authorised `.temp` alias. Where local build capability is absent, honest **NOT RUN** records plus the approved two-host CI route are required; no toolchain installation, workspace expansion or destructive reconciliation without separate authority. The independent readiness reviewer's finding that no additional Owner workspace decision is necessary for this corrective route is recorded, and it is **not** treated as general resolution of **D-1**.


## 11. EX authority issued

- **Assignment:** `.docs/assignments/M1-02-EX.md` **r2 — AUTHORISED** (re-issued in this publication; the r2 text prepared but not authorised at `74638ed3…`, blob `994f928eba100167198b79ec55bf51b636643bce`, is superseded by this authorised revision). The §"Discharge of C2-1 and C2-2" section is binding and forms part of the order; AC5-P item 7 was tightened to the C2-1 route and the two approved fixtures were pinned in place of the former "recommended" fixture pair.
- **Handoff:** `.docs/handoffs/HO-M1-02-EX.md` **r3** — EP → EX, carrying executable authority for exactly the assignment's scope, boundary, ancestry, evidence and verification obligations, with the private Owner dispatch rendered.
- **Receiving Actor / alias / slot:** EX; `solo-ex-m1-02-corrective`; report `.docs/reports/S14/ex-m1-02-corrective/execution-report.md` with evidence companions under `.docs/reports/S14/ex-m1-02-corrective/evidence/` (allocated, absent at the parent `aeb493d`).
- **Technical attempt:** **2 of 3** of the same M1-02 objective; no counter reset and no rename.
- **Pinned readiness publication:** `seaop/communication@aeb493da436b3d869b6126cd494e1aab90eb3c4f:.docs/reports/S14/rev-m1-02-corrective-ready/execution-report.md` (blob `56a4ea44…`), with the consumed parent decision `b33810a5…` (blob `84373e02…`) preserved.
- **State:** `.docs/state/streams/S14.yaml` replaced at **`record_revision: 7`** — `status: authorised`, `actor: EX`, `attempt: 2`, `candidate_sha: 129b9df017146f2df440db60f00698176a13ee17` (**the reviewed corrective starting point, not a completed corrective candidate**), `workspace: solo-ex-m1-02-corrective`. Schema-validated against `.seaop/schemas/stream.schema.json` (required keys, enums, patterns, integer bounds, `additionalProperties: false`, unique predecessors — all satisfied).
- **Execution plan:** advanced to **r20** (status, §4.1 register status line and M1-02 row, §4.2 corrective bullets plus the new condition-discharge/authorisation bullet, §4.3 and §4.4 serial-order and ready-set statements, §4.5 aliases/report slots/state, §4.7 M1-02 risk bullet). **The remaining-work register remains at 37 orders; no order was added or retired.**
- **No further readiness review is required solely to discharge C2-1 and C2-2 exactly as directed.** A material change to scope, write boundary or acceptance criteria would require a fresh independent readiness disposition.

## 12. Preserved outstanding governance obligations

Preserved unchanged and not disposed by this run: **NF-05 open GAP**; **F1–F6**; **D-PIN-01 / S50 `record_revision: 5`** (`submitted-for-review`, actor `OWN`, MCA submission `3b390bc088caea4e3f4879d10af942d30dee9598`); the **N102 unresolved risk** and all seven binding AC4 resume conditions (§4.9); the **D-1** workspace-authority disposition (explicitly **not** approved and **not** resolved by the readiness reviewer's finding); **permanent-checkout reconciliation**; the **model-framework governance matter**; the **Owner-reserved D-Target** and release decisions; and all original M1-02 readiness, execution and review evidence. **No premature G11 retirement. No integration, closure or release authority.**

## 13. Entry validation observed (evidence)

| Item | Required | Observed |
|---|---|---|
| Repository | `provelopment/provelopment-foundation-solo` | `origin` fetch/push URL matches |
| Permanent root | one established checkout | `C:/Users/Sean/Documents/Provelopment/00.foundation-solo`; `git worktree list` shows **one** entry |
| Live communication tip | `aeb493da436b3d869b6126cd494e1aab90eb3c4f` | `git ls-remote` = `aeb493da…` — **match** to the dispatch pin |
| Parent of the consumed decision | single parent = the r19 preparation publication | `aeb493d^` = `74638ed3fad1e69c0ca7b0fe576c2c07f3cf8a60` — match; tree `55bdb248…` |
| Reviewed candidate | `129b9df0…`, tree `52cf6fe3…` | exact; single parent `0b04b982…`; live `origin` tip of `solo-wo-m1-02-r01` |
| Integrated base | `cbfc2ffe…`, tree `6ba6d6b5…` | exact; live tip unchanged |
| `main` comparator | `7b36b2495cc4f4132caf25705f8d8be5d03d2611` | unchanged |
| Framework manifest | `0.9-pilot`, 32 declared entries, SHA-256 over raw Git bytes | **32/32 matches**, 0 mismatches; live `.seaop` inventory is 32 files (31 declared + `manifest.json`); declared set equals the exact inventory — no missing, no extra, no duplicates |
| Readiness report blob | `56a4ea44cc0b7c26be7d71a1ac622387600c9221` | exact (41,513 bytes) |
| Assignment blob (prepared r2) | `994f928eba100167198b79ec55bf51b636643bce` | exact (29,712 bytes) |
| Handoff blob (r2, no authority) | `09c759a2e41442ec70a0443721b393d6f0dc623b` | exact (5,090 bytes) |
| Plan blob (r19) | `44895e480d76546653e447d6ef6a27bb0e667563` | exact (192,090 bytes) |
| S14 state | `record_revision: 6`, `accepted`, actor `EP`, `attempt: 2` | exact (blob `ce5737454502e67c5f21f9b311c8584803a7d62b`) |
| S50 state | `record_revision: 5` untouched | `submitted-for-review`, actor `OWN` — unchanged |
| Exclusivity | no competing M1-02 corrective order | `.docs/assignments/` holds `D-PIN-01-MCA-01`, `M1-02-EX`, `M1-02-REV-READY-01`, `M1-02-REV-READY-02`, `M1-02-REV-REVIEW-01`; none superseded or duplicated |
| Report slot | allocated and absent | `.docs/reports/S14/ep-m1-02-corrective-authorisation/` and `.docs/reports/S14/ex-m1-02-corrective/` both **absent** at `aeb493d` |

A manifest hash match proves neither authority nor readiness and is recorded as an integrity check only.


## 14. Changed paths and publication mechanics

Published together on `seaop/communication` as one **non-forced fast-forward commit** parented on `aeb493da436b3d869b6126cd494e1aab90eb3c4f` (the publication SHA is reported in the Owner return and never predicted here):

- `.docs/assignments/M1-02-EX.md` — **replaced**: r2 re-issued as **AUTHORISED**, with the binding §"Discharge of C2-1 and C2-2", the verified fixture/catalogue pins, AC5-P item 7 tightened to the C2-1 route, the AC5-P fixture pair pinned, the report/alias/state line completed, and the Owner dispatch issued.
- `.docs/handoffs/HO-M1-02-EX.md` — **replaced**, r2 → **r3**: executable EX authority, the consumed readiness and parent decisions pinned, the private Owner dispatch rendered.
- `.docs/state/streams/S14.yaml` — **replaced**, `record_revision: 6 → 7` (`authorised`, actor `EX`, `attempt: 2`, `candidate_sha` `129b9df0…` as the corrective starting point, workspace `solo-ex-m1-02-corrective`).
- `.docs/execution-plan.md` — **replaced**, r19 → **r20** (status paragraph plus r19 relabelled historical; §1 order-classes note; §4.1 status line and M1-02 register row; §4.2 corrective bullets relabelled and the condition-discharge/authorisation bullet added; §4.3, §4.4, §4.5 and §4.7 updated). Register unchanged at **37** orders.
- `.docs/reports/S14/ep-m1-02-corrective-authorisation/execution-report.md` — **added** (this report).

No other path, ref, product file, test, fixture, manifest, lockfile, workflow, gate, corpus or pin was changed. No record was retired. No assignment, order or state other than those listed was altered.

**Mechanics.** The five intended paths were authored inside the materialised `aeb493d` tree, hashed with `git hash-object -w --path=…`, and committed through a scoped `GIT_INDEX_FILE` under `.temp/solo-ep-m1-02-corrective-authorise/` seeded from `aeb493d…`, so only those paths differ. `GIT_INDEX_FILE` was cleared and verified unset before the permanent index was inspected. The push is a normal, non-forced fast-forward; remote readback of the resulting SHA and paths is recorded in the Owner return.

## 15. Limitations and not-run checks

- **Observed directly:** every pin, blob, tree, ancestry fact, manifest hash, fixture identity, catalogue digest, workflow gate name, report-slot absence and state-field value recorded above; the YAML parse and schema conformance of the replaced S14 record.
- **Not run, and not claimed:** any build, `cargo fmt`, `clippy`, `test`, `cargo-deny`, advisory/OSV scan, architecture checker, tripwire, release build, CI dispatch or oracle run; any implementation of the correction; any creation of the test target, corrective commit or branch. **No AC5-P property is demonstrated by this run.**
- **Source-supported but not empirically proven:** that the confined inspector's retained payload is byte-identical to `sanitize_svg_v1`'s canonical output for the pinned fixtures (C2-2); that the two fixtures yield unequal stored payload bytes on both hosts; that the payload-bearing inventory shape can be expected exactly. These are the EX's to establish, then an independent reviewer's.
- **Honest limitation:** both discharges are **authorisation wording**, not verification. Neither asserts independent correctness of the approved sanitiser, and neither converts the parent partial acceptance into unconditional acceptance.
- **Remote-inspection effects (disclosed):** establishing the live tips (`git ls-remote`) updated no local ref; if any later read fetches, remote-tracking refs (`refs/remotes/origin/*`) and `.git/FETCH_HEAD` may change. No local branch, `HEAD`, working tree, normal index or object was moved or deleted.

## 16. Workspace, hygiene and parity

- **Workspace:** the one established permanent private project root (exact path only in the Owner return), alias `solo-ep-m1-02-corrective-authorise`. `git worktree list` shows one entry; no clone, worktree or alternate root was created; **D-1 was not repeated**.
- **Entry state preserved:** `HEAD b0541a2` on `seaop/communication`; the five pre-existing tracked `.docs` deletions; the untracked retained `.docs/reports/` tree and untracked `.docs/state/streams/S14.yaml`; the normal Git index — all exactly as found. All pinned inputs were read from the **Git object store**; no stale working-tree copy was used as authority.
- **Scratch:** one run directory `.temp/solo-ep-m1-02-corrective-authorise/` (materialised `aeb493d`, `129b9df0` and `cbfc2ffe` trees, isolated indices, one read-only YAML/schema validator, hash probes). It is removed and verified absent at exit; nothing was installed, no child process left running, and there is zero run-owned system-temp residue.
- **Parity:** the published tree carries exactly the five intended documentation changes on top of `aeb493d…` and no product material; technical checkout content was never mixed with communication material.

## 17. Route

**Next Actor: EX** — under `.docs/assignments/M1-02-EX.md` r2 **AUTHORISED**, `.docs/handoffs/HO-M1-02-EX.md` r3, alias `solo-ex-m1-02-corrective`, report slot `.docs/reports/S14/ex-m1-02-corrective/execution-report.md`, S14 `record_revision: 7`. EX executes the twelve AC5-P requirements on the two pinned fixtures, derives the expected payload bytes through `sanitize_svg_v1` with its own in-file SHA-256 (C2-1), stops and returns to EP on any byte-for-byte mismatch (C2-2), supplies the E1/E2 corrections, runs the authorised verification set including the unchanged two-host `rust-verify` dispatch with both N102 gates fail-closed, publishes through local Git and hands back to EP for independent REV **review attempt 2**.

**No acceptance, integration, closure, deployment, release or `main` promotion follows from this authorisation or from any EX submission under it.** On a `REVISE`-level disagreement with either discharge, EP must correct the package and return it to REV for a fresh readiness disposition rather than proceed.

