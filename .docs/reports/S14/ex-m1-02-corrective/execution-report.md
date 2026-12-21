# Execution report — EX M1-02 corrective attempt 2: payload-bearing twin-root independence (S14)

<!-- role: EX | stream: S14 | attempt: 2 of 3 | alias: solo-ex-m1-02-corrective | mode: local-only, documentation-and-test-only -->

## 0. Outcome

**SUBMITTED.** The residual AC5 payload-bytes clause is now demonstrated **by construction and by
evidence that does not depend on the production derivation path it verifies**: two explicit
caller-selected roots each hold one artefact carrying exactly one approved SVG graphic payload,
inspected by the real confined `solo-cli` worker; the expected payload bytes were derived from the
pinned approved fixture sources through `sanitize_svg_v1` and digested with the target's own FIPS 180-4
implementation; the bytes actually stored under `media/` were compared byte-for-byte against that
derivation (C2-2 held on both hosts); the stored inventory, media and record rows equal the
independently authored expectations exactly; each root reloads against its own identity; and cross-root
loads refuse in both directions as `corrupt-record` / `expected-inventory-digest`. The E1 and E2
evidence defects are corrected in this slot with the attempt-1 originals preserved.

**One material qualification, stated plainly:** the unchanged two-host workflow is **green on Linux**
and **red on Windows at one mandatory gate** — `Windows N102 event-identity repeatability` failed on
repetition 1 with an intermittent native probe error in the *pre-existing, unmodified* N102 path, while
the same test passed twice earlier in the same run and the corrective target passed on that host.
N102 remains unresolved, the gate was not edited or skipped, and this report does not claim it as a
pass. Whether that unresolved risk blocks M1-02 acceptance is for independent review and EP, not for
this Actor.

This Actor does not accept, integrate, close, retire, deploy, release or promote `main`.


## 1. Run identity, authority and scope

- **Role / class:** EX, corrective implementation-and-evidence order.
- **Assignment / handoff:** `.docs/assignments/M1-02-EX.md` **r2 (AUTHORISED)**, blob
  `a273a53eacf4b99de75859185fb3b1fb59de566c`, with `.docs/handoffs/HO-M1-02-EX.md` **r3**, blob
  `e25c3624e91630fd2593d6b385c4c8b9ced93c9d`, issued in
  `seaop/communication@3c2f1daf3b172da364883ddfe90ed3afd3b9b142`.
- **Stream / order / attempt:** S14, M1-02, **technical corrective attempt 2 of 3** of the same order
  identity. No counter reset, no rename, no new order.
- **Stream record consumed:** `.docs/state/streams/S14.yaml` `record_revision: 7`, blob
  `a5a3840ad9f7d07b3300d1e1b701c1d1fb09f20e` — `status: authorised`, `actor: EX`, `attempt: 2`,
  `workspace: solo-ex-m1-02-corrective`.
- **Mode:** `local-only`; documentation-and-test-only; **exactly one** new technical file and zero
  production delta.
- **Model route (G09 disclosure):** the Owner direction is `MODEL RECOMENDED: deepseek-v4.1-flash`.
  The model, provider, catalogue tag, entitlement and credit state **actually serving this session
  are not observable from inside the run** and are **not** claimed. No catalogue query, provider
  fallback or switch, overage, paid processing or framework waiver was performed by this run. The
  recommendation is not serving-model attestation.
- **Environment:** Microsoft Windows NT 10.0.26300.0; PowerShell 7.7.1; Git 2.56.0.windows.3;
  cargo 1.99.1 (5f94df478 2026-08-27); rustc 1.99.1 (58cf8f9c3 2026-10-13);
  `1.99.1-x86_64-pc-windows-msvc` (the only installed toolchain, selected by `rust-toolchain.toml`);
  GitHub CLI 2.103.2 authenticated as `provelopment`. No toolchain was installed by this run.
- **Corrective basis consumed (preserved, not reopened):**
  `seaop/communication@b33810a566931cb9400cd42e8a498c09c0fae4d3:.docs/reports/S14/rev-m1-02-review/execution-report.md`,
  blob `84373e02783978b236247f902478ea2a3d6d9f3d` — **ACCEPT IN PART / ACCEPT WITH CONDITIONS**:
  AC1, AC2 (with its recorded exercised-shape limitation), AC3, AC4, AC6, AC7 and AC8 satisfied
  subject to their recorded limitations; **AC5 partially satisfied with the payload-bytes clause
  UNMET**; `E1` and `E2` confirmed evidence-completeness defects of low materiality.
- **Corrective readiness consumed:** `seaop/communication@aeb493da436b3d869b6126cd494e1aab90eb3c4f:.docs/reports/S14/rev-m1-02-corrective-ready/execution-report.md`,
  blob `56a4ea44cc0b7c26be7d71a1ac622387600c9221` — **ACCEPT WITH CONDITIONS**, RC1–RC12 assessed.
  Both conditions are discharged by binding authorisation wording in the assignment, which this run
  executes and does not reinterpret.

## 2. What this corrective order is, and is not

It is **only** the smallest lawful demonstration of AC5's payload-bytes clause plus the correction of
the two evidence-completeness defects. It is not a re-execution of M1-02, not a reopening of AC1–AC4 or
AC6–AC8, not a production or architecture change, not an NF-05 or N102 remediation. **Nothing accepted
in attempt 1 is reopened or weakened.** No acceptance, integration, closure, retirement, deployment,
release or `main` promotion follows from this submission.

## 3. Entry validation (observed at entry, from pinned Git objects)

| Item | Required | Observed |
|---|---|---|
| Repository | `provelopment/provelopment-foundation-solo` | `origin` fetch/push URL matches; `git rev-parse --show-toplevel` = the permanent project root |
| Worktrees | exactly one (no clone, no worktree) | `git worktree list` = one entry; `D-1` not repeated |
| Permanent checkout | unchanged | `HEAD b0541a2`; the five pre-existing tracked `.docs` deletions and the untracked `.docs/reports/` + `.docs/state/streams/S14.yaml` exactly as found |
| Live communication tip | `3c2f1daf…` | `git ls-remote` = `3c2f1daf3b172da364883ddfe90ed3afd3b9b142` — **match** |
| Corrective parent | `129b9df0…`, tree `52cf6fe3…`, single parent `0b04b982…` | exact (`git cat-file -p`) |
| Integrated base | `cbfc2ffe…`, tree `6ba6d6b5…` | exact, unchanged |
| `main` comparator | `7b36b2495cc4f4132caf25705f8d8be5d03d2611` | unchanged |
| Framework manifest | `0.9-pilot`, 32 declared entries, SHA-256 over raw Git bytes | **32/32 match, 0 mismatches**; `.seaop` inventory is 32 files (31 declared + `manifest.json`) |
| Assignment / handoff | r2 AUTHORISED / r3 | blobs `a273a53e…` / `e25c3624…` — exact |
| S14 / S50 state | rev 7 (authorised, EX, attempt 2) / rev 5 untouched | blobs `a5a3840a…` / `d1f900aa…` — exact; S50 still `submitted-for-review`, actor `OWN` |
| Report slot | allocated and absent | `.docs/reports/S14/ex-m1-02-corrective/execution-report.md` and `.../evidence` **absent** at `3c2f1daf` |
| Exclusivity | no competing M1-02 corrective order | `.docs/assignments/` holds `D-PIN-01-MCA-01`, `M1-02-EX`, `M1-02-REV-READY-01`, `M1-02-REV-READY-02`, `M1-02-REV-REVIEW-01`; none superseded or duplicated |

A manifest hash match proves neither authority nor readiness; it is recorded as an integrity check only.
All pinned inputs were read from the Git object store; the stale working tree was never used as authority.

## 4. The technical correction (exactly one new file, zero production delta)

**One added file:** `crates/solo-cli/tests/publication_artefact_payload_framing.rs`
— 1,028 lines, 43,112 bytes, LF only, Git blob `236c19f7fa35385a597a5604af5392beb9598ced`,
file SHA-256 `4108354bc6411a160a7daf4e5b04ed38d96a5d9cb0811019dad3aa52c76823b5`.
No other technical path differs: `git diff --name-status 129b9df0..1f33e5fc` = exactly
`A crates/solo-cli/tests/publication_artefact_payload_framing.rs`, and
`git diff --name-status cbfc2ffe..1f33e5fc` = exactly the two added test files (the reviewed
1,313-line target and this one), with **zero modified and zero deleted** paths.

The target has two cases:

- `m1_02_payload_independent_sha256_matches_the_published_vectors` holds the in-file FIPS 180-4
  implementation to the published NIST vectors (empty message, `abc`, the two-block message) before
  that implementation is used as an expectation source.
- `m1_02_ac5p_payload_bearing_twin_roots_are_independent` is the AC5-P case.

**Construction route (existing approved surfaces only).** A schema 2.0.0 manifest declares exactly one
`graphic.logo` property over an **approved Platform catalogue identifier**, inherited by the one
representation; the two root configurations differ in that identifier alone
(`icons/icon-about.svg` versus `icons/icon-home.svg`). Each candidate is built with the **real**
`env!("CARGO_BIN_EXE_solo-cli")` executable through `ConfinedGraphicInspectAdapterV4` (inside
`solo_adapters::unify_candidate_v1`) and assembled with the public `from_candidate`, then stored at the
two explicit caller-selected roots `publication-payload-a` and `publication-payload-b` beneath one
isolated, private, task-owned parent. No placeholder executable, no mock inspector, no confinement
bypass and no synthetic payload is used anywhere.

**C2-1 — the expectation route, implemented exactly.** `expected_payload`:

1. reads the repository-pinned approved fixture mirror under
   `crates/solo-cli/tests/fixtures/foundation-donor-icons/icons/` and verifies its bytes against the
   pinned source SHA-256 **with the file's own implementation** (fails closed on any mismatch);
2. canonicalises them through `solo_adapters::sanitize_svg_v1`;
3. takes `SvgSanitizedV1::canonical()` as the expected payload bytes and their length directly;
4. computes the expected digest with `independent_sha256::to_hex`;
5. derives the expected content identity `sha256/<digest>.svg` and the expected emitted path
   `https://example.org/_solo/media/sha256/<digest>.svg` from that digest.

`expected_record_row`, `expected_media_row` and `expected_media_file` build the exact `record` and
`media` rows and the exact stored payload file name from those derived values.
`independent_inventory` authors the complete inventory text — profile, candidate, manifest,
`pin 1.0.0 <catalogue digest>`, the required owner, the Page row (owner, canonical URL, origin, empty
Site base, `public`, Page digest, Page length), the record row and the media row — and computes the
trailer digest over its own body with the file's own SHA-256.

**Prohibited expectation sources — not used anywhere in the file.** `SvgSanitizedV1::canonical_digest()`,
`ArtefactMediaV1::output_sha256()`, `publication_artefact_sha256_v1`, `inventory()`,
`inventory_sha256()` and `html_sha256()` are **never called**. No observed artefact output is captured
as a golden, and no expected value was adjusted to an observation. The only artefact accessors used are
the typed identity and fact accessors that are the *subjects* of assertions (`candidate_digest`,
`manifest_sha256`, `pages`, `records`, `media`, `owner`, `canonical_url`, `origin`, `site_base`,
`visibility`, `html`, `content_key`, `emitted_path`, `mime`, `output_bytes`, `bytes`), plus the
byte length of `html`.

**C2-2 — the fail-closed correspondence check, implemented exactly.** `assert_root_holds_exactly`
lists the stored `media/` directory, requires exactly one entry, and compares its bytes **byte-for-byte**
against `payload.canonical` with the message

> `C2-2: the payload retained through the confined inspector must be exactly the canonical bytes derived from the pinned fixture source`

It additionally requires the stored payload's *name* to be the expected content-derived name and its
length to be the derived canonical length. A mismatch fails the case; nothing in the file converts an
observed value into an expectation.

**Boundary discipline.** The file does not copy or edit the reviewed 1,313-line target, adds no shared
harness, and introduces no dependency: the independent serializer and the FIPS 180-4 implementation are
written in-file. No production, fixture, dependency, manifest, lockfile, workflow, gate, corpus,
crate-root or shared-harness change exists in either commit.

## 5. AC5-P — the twelve requirements, mapped to test code and evidence

| # | Requirement | Test code that establishes it |
|---|---|---|
| 1 | Each root contains a **genuinely payload-bearing** artefact | Both artefacts are built with the real confined inspector and stored successfully; `assert_root_holds_exactly` requires exactly one stored payload under `media/` with non-empty derived bytes, and `expected_payload` asserts `!canonical.is_empty()` |
| 2 | Exactly **one** expected graphic payload per artefact | The fixture declares exactly one `graphic.logo`; `independent_inventory` asserts `page.records().len() == 1` **and** `artefact.media().len() == 1` |
| 3 | The two **stored payload byte sequences are unequal**, asserted on bytes read back from `media/` | `assert_ne!(stored_media(&root_a), stored_media(&root_b))` reads both `media/` listings from disk; each root's bytes separately equal its own derived canonical bytes (C2-2), so unequal derived bytes plus per-root byte equality imply unequal stored bytes; the derived inequality is also asserted directly |
| 4 | Candidate, manifest and inventory identities are **distinct** | `assert_ne!` on `candidate_digest()`, on `manifest_sha256()`, and on the two independently computed inventory digests |
| 5 | Page bytes remain **distinct** | `assert_ne!(artefact_a.pages()[0].html(), artefact_b.pages()[0].html())` (the emitted payload paths, and therefore the rendered documents, differ) |
| 6 | Expected inventory text and digest are **independently authored** | `independent_inventory` composes every row by hand and digests its own body with `independent_sha256`; the whole stored `inventory.txt` must equal that text byte-for-byte |
| 7 | Expected **payload bytes, length and digest** are independently established (C2-1) | `expected_payload`: pinned-source verification with the file's own SHA-256 → `sanitize_svg_v1` → `canonical()` → length from those bytes → `independent_sha256`; the SHA-256 implementation is held to NIST vectors in its own case |
| 8 | Exact expected **`media` and `record` rows** match the stored media listings | `expected_media_row` / `expected_record_row` are embedded in the authored inventory that must equal the stored one; `expected_media_file` names the required stored file; the stored `media/` listing set must equal exactly that one name with exactly those bytes; the artefact's own record and media accessors are additionally asserted field by field |
| 9 | Each root **reloads against its own expectation** | `PublicationArtefactV1::load_expected(root, own_digest)` for both roots, then field-by-field comparison of candidate, manifest, Page bytes, payload content key, MIME, length and payload bytes |
| 10 | **Cross-root `load_expected` refuses in both directions** | `assert_refusal(…, CorruptRecord, "corrupt-record", "expected-inventory-digest")` for `load_expected(root_b, digest_a)` and `load_expected(root_a, digest_b)` |
| 11 | **No fallback, leakage, substitution, overwrite or silent repair** | Both roots are asserted absent before their store; each root's complete entry set must equal exactly `inventory.txt`, `media/<expected payload>`, `page-0.html`; after both refusals each root's entry set (names **and** bytes) must be identical to the pre-refusal snapshot; the two `media/` listings must remain distinct |
| 12 | **Separate Linux and Windows evidence** | One evidence line per case per host (`… host=os=linux …` / `… host=os=windows …`) carrying both payload digests and lengths, both inventory digests, the distinctness results and both refusal tokens; the report states per-host outcomes (section 9) |

The non-substitutes the order names are honoured: different fixture *names*, different *source* bytes,
an empty payload set, distinct Page bytes alone, and a green CI run are each **not** treated as proof of
item 3 — item 3 is established on the stored bytes, and item 7 on the derived bytes.


## 6. Fixture and catalogue verification (observed, re-verified in this run)

All values were read from the Git object store at `129b9df0` and hashed with the reporting script's own
SHA-256; nothing was taken from another record's prose without re-verification.

| Item | Verified value |
|---|---|
| Fixture A repository path | `platform/assets/icons/icon-about.svg` |
| Fixture A approved mirror | `crates/solo-cli/tests/fixtures/foundation-donor-icons/icons/icon-about.svg` |
| Fixture A Git blob (identical at both paths) | `c407077e4f849eaf536908a9ee444c4aa4752af4` (439 bytes) |
| Fixture A source SHA-256 | `bf4377dff0aaaddf1676a4bb7292f90f1102f19daaca7021331ba6a191317c1c` — equals the catalogue record |
| Fixture B repository path | `platform/assets/icons/icon-home.svg` |
| Fixture B approved mirror | `crates/solo-cli/tests/fixtures/foundation-donor-icons/icons/icon-home.svg` |
| Fixture B Git blob (identical at both paths) | `3d738af7ff081cd372e408600ce025e464a37aac` (482 bytes) |
| Fixture B source SHA-256 | `cb742a3b1aa0007ec0c3f26f898e5833c6e67476e136b8eae3c52e2f2c751b5c` — equals the catalogue record |
| Approved catalogue | `platform/assets/catalogue-1.0.0.json`, blob `a02db1605bac6cf1b45214a07b452d58895d7742`, SHA-256 `ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7`, **81 declared assets** |
| Catalogue membership | `icons/icon-about.svg` and `icons/icon-home.svg`, both `mediaClass: image`, `mime: image/svg+xml`, `width: 24`, `height: 24`, licence `MIT` (`Paweł Kuna`, Tabler Icons v3.46.0 provenance) |
| Upstream derivation function | `pub fn sanitize_svg_v1(&[u8]) -> Result<SvgSanitizedV1, SvgRefusalV1>` in `crates/solo-adapters/src/graphic_svg_inspection.rs`, re-exported from `crates/solo-adapters/src/lib.rs`; `SvgSanitizedV1::canonical()`, `canonical_len()`, `canonical_digest()` public |

No fixture pin was invented or substituted. The test itself re-verifies each mirror against its pinned
source digest before deriving from it and fails closed otherwise.

The catalogue digest also equals the constant the reviewed target carries
(`APPROVED_CATALOGUE_SHA256`), so the installed library the target copies is the approved one.

Evidence: `evidence/fixture-and-catalogue-pins.txt`.

## 7. Candidate construction and publication (one commit, non-forced)

- **Corrective candidate:** `solo-wo-m1-02-r01@1f33e5fc330a5cb8818425b3394a88c3036fbae3`
- **Tree:** `b1b2d12e9091e7c5dfc0ba97116cedd0c0ce4a2a`
- **Parent (exactly one):** `129b9df017146f2df440db60f00698176a13ee17`
- **Added blob:** `236c19f7fa35385a597a5604af5392beb9598ced`
  (`crates/solo-cli/tests/publication_artefact_payload_framing.rs`, 1,028 lines)
- **Diff against the corrective parent:** `A crates/solo-cli/tests/publication_artefact_payload_framing.rs`;
  `1 file changed, 1028 insertions(+)` — **exactly one added file, nothing modified or deleted**
- **Cumulative diff against the base `cbfc2ffe`:** `A` reviewed target, `A` payload target;
  `2 files changed, 2341 insertions(+)` — **two added files, zero modified, zero deleted**
- **Byte-identical objects at the corrective commit** (blob ids read from the object store, each
  unchanged from the candidate): reviewed test `4e3dd937…`, production module `5748f859…`,
  workflow `8933fb2f…`, `governed_v2_package.rs` `0e112f42…`, `crates/solo-cli/Cargo.toml`
  `9debd550…`, catalogue `a02db160…`, both fixtures at their pinned blobs
- **Push:** `git push origin refs/heads/solo-wo-m1-02-r01:refs/heads/solo-wo-m1-02-r01`, exit 0,
  `129b9df..1f33e5f` — a **normal non-forced fast-forward**. No force-push, `--force-with-lease`,
  rebase, reset, ref rewrite, separate branch or attempt reset was performed.
- **Remote readback** (`git ls-remote` + `git fetch` + object read): remote tip `1f33e5fc…`, tree
  `b1b2d12e…`, parent `129b9df0…`, new blob `236c19f7…` — all match. `seaop/communication` stayed at
  `3c2f1daf…`, the base at `cbfc2ffe…` and `main` at `7b36b249…` throughout.

**Exactly one corrective commit was created under this authority.** No second commit was made.

Evidence: `evidence/candidate-construction.txt`, `evidence/push-and-readback.txt`.


## 11. E1 and E2 corrections (published in this slot; the originals are preserved)

### E1 — genuine authoritative metadata for run `50787908441`

Retrieved with an explicit field selection, command and exit code recorded verbatim:

```
gh run view 50787908441 --repo provelopment/provelopment-foundation-solo \
  --json databaseId,headSha,attempt,status,conclusion,event,createdAt,updatedAt,url,workflowName
exit_code: 0
{"attempt":1,"conclusion":"success","createdAt":"2026-12-21T11:12:36Z","databaseId":50787908441,
 "event":"workflow_dispatch","headSha":"0b04b982a473869b7a1acd84a71ee4edfa6103fb",
 "status":"completed","updatedAt":"2026-12-21T11:22:07Z",
 "url":"https://github.com/provelopment/provelopment-foundation-solo/actions/runs/50787908441",
 "workflowName":"rust-verify"}
```

The recorded head equals `0b04b982a473869b7a1acd84a71ee4edfa6103fb`, so the metadata corresponds to that
run and to that head. Evidence: `evidence/e1-run-50787908441.txt`.

The original defective file is **preserved unchanged** at
`seaop/communication@585dfc4732c3d4d49151580b8e17ee2d4ee189ad:.docs/reports/S14/ex-m1-02/evidence/run-50787908441.json`
(243 bytes, containing `Unknown JSON field: "runAttempt"` and the field list). It is not edited or deleted.

### E2 — labelled historical reconstruction of the final attempt-1 candidate

Published as `evidence/e2-historical-reconstruction.md`, which is explicitly labelled a reconstruction
naming its contemporaneous sources, states which facts are established and which contemporaneous
evidence is unavailable, and invents no command line, timestamp or exit code. Its established records:

- commit `129b9df0…` — tree `52cf6fe3…`, single parent `0b04b982…`, committed `2026-12-21T19:23:56+08:00`
  (11:23:56Z), one file changed, `+10` lines;
- run `50789902223` — `workflow_dispatch`, head `129b9df0…`, created 11:24:06Z, completed 11:34:35Z,
  **success**;
- the ten-second window between the commit object and the run creation, which bounds the push.

Supporting captures: `evidence/e2-authoritative-git-records.txt`, `evidence/e2-run-50789902223.json`,
`evidence/e2-jobs-50789902223.json`, `evidence/e2-five-run-narrative.txt`.

### Corrected five-run narrative

| Run | Head | Outcome |
|---|---|---|
| `50785250335` | `8c2eea3f…` | failure (both hosts) — strict lint |
| `50785827594` | `e84b41d8…` | failure (both hosts) — `assets-refused: Package("port-refused-v3")` |
| `50787370489` | `9505f692…` | failure (both hosts) — strict lint |
| `50787908441` | `0b04b982…` | **success** (both hosts) — superseded candidate |
| `50789902223` | `129b9df0…` | **success** (both hosts) — the reviewed candidate |

Three failures, two successes; no superseded result is presented as current.

### Contemporaneous capture for this attempt

Every material command of this run was captured with its exit code into
`evidence/commands-transcript.txt` (and the raw per-phase files it references). Where a poll of the CI
run was repeated, the repetitions are explicitly consolidated and the consolidation is stated; raw
`gh` JSON for the final state is preserved. Nothing in this report describes a reconstructed command as
contemporaneously captured.


## 8. Verification results at the exact corrective candidate

### 8.1 Local disposition (honest RUN / NOT RUN)

RUN locally, no linker required: `cargo metadata --no-deps --format-version 1 --locked` (exit 0),
`cargo fmt --all -- --check` at the materialised candidate tree (**exit 0**, empty output — see
`evidence/local-fmt-check-raw.log`), `rustfmt --edition 2024 --check` on the new file (exit 0), a
`clippy::all` control probe proving the lint set was active, and an independent JSON parse of the
emitted fixture manifest.

NOT RUN locally, because native compilation is impossible on this host: `cargo check -p solo-cli
--tests --locked` fails with `error: linker \`link.exe\` not found` (the only installed toolchain is
`x86_64-pc-windows-msvc` and no MSVC linker or Visual Studio is present), and the failing units are
build scripts. Therefore the four targeted commands, strict clippy, the workspace test/build gates,
`cargo-deny`, the architecture checker and the tripwires could **not** be executed locally. Full
disposition and raw reason: `evidence/local-checks.txt`.

### 8.2 Two-host authoritative verification — the unchanged `rust-verify` workflow

Pre-dispatch validation (recorded in `evidence/ci-dispatch.txt`): workflow blob at the candidate
`8933fb2f1e0363962b62d49339e501428059439a` (**equal to the approved pin**); `workflow_dispatch`
present; push trigger limited to `main` and `solo-wo-118-avif-v4-r01` (so the candidate push started
nothing); `permissions: contents: read`; **no `secrets.*` reference**; `persist-credentials: false`;
`ubuntu-24.04` / `windows-2025` with `fail-fast: false`, `timeout-minutes: 45`; no `continue-on-error`
outside comments; no deployment, environment or release step; standard hosted runners only.

- **Run:** `50810943976`, **head `1f33e5fc330a5cb8818425b3394a88c3036fbae3`**, `workflow_dispatch`,
  created 2026-12-21T13:26:53Z.
- **Jobs:** `verify (ubuntu-24.04)` = **156808620667** (**success**),
  `verify (windows-2025)` = **156808621155** (**failure**, see 9),
  `avif-reference-oracle` = **156808623051** (`skipped` — push-conditioned, not required by M1-02).
- **Step census across both jobs:** **78 steps succeeded, 67 were `skipped` as host-inapplicable, and
  exactly one failed.**

| Gate | Linux | Windows |
|---|---|---|
| Checkout (pinned SHA, credentials not persisted) | success | success |
| Revisions / runner identity recorded | success | success |
| Pinned toolchain installed and asserted | success | success |
| Locked dependency fetch | success | success |
| Component security gate — `cargo-deny 0.20.2` | **success** | **success** |
| Workspace package-set gate | success | success |
| Format check | success | success |
| Strict lint (`-D warnings`) | **success** | **success** |
| **Test (workspace, all targets, locked)** | **success** | **success** |
| N108 / V2 / V3 / AVIF / N122 / N124–N130 / N131–N135 gates | success | success |
| `Windows N102 isolation canaries (Windows only)` | skipped (host-inapplicable) | **success** |
| `Windows N102 event-identity repeatability (Windows only, 12 runs)` | skipped (host-inapplicable) | **FAILURE** |
| Architecture checker on the real checkout | success | success |
| Architecture refusal self-test | success | success |
| Test-failure tripwire (normal + injected `SOLO_CI_INJECT_TEST_FAILURE=1`) | success | success |
| Release build (workspace, locked) | success | success |
| Release CLI smoke | success | success |
| Forbidden import / bypass refusal with restore | success | skipped (Ubuntu-only) |
| Two clean release builds compared byte-for-byte | success | skipped (Ubuntu-only) |
| Job summary / snapshot-filesystem cleanup | success | success |

Authoritative per-step machine-readable record: `evidence/ci-50810943976-step-outcomes.txt`.


### 8.3 The new target at the candidate — measured evidence

Both cases ran and passed inside the workspace test step on **both** hosts:

- Linux: `test m1_02_payload_independent_sha256_matches_the_published_vectors ... ok` (13:29:25.2238Z)
  and `test m1_02_ac5p_payload_bearing_twin_roots_are_independent ... ok` (13:29:25.3395Z).
- Windows: the same two cases `... ok` (13:30:11.6224Z and 13:30:12.1053Z).

Measured values, **identical on both hosts** (deterministic canonicalisation), from the emitted
`m1_02_payload` evidence lines:

| Quantity | Fixture A (`icons/icon-about.svg`) | Fixture B (`icons/icon-home.svg`) |
|---|---|---|
| Pinned source SHA-256 | `bf4377df…1c1c` (439 bytes) | `cb742a3b…1b5c` (482 bytes) |
| **Derived expected payload SHA-256** | `b3b9efe4c530cdb4624cd695a69157976cf9d9d165c55491f3a098d16eb65e4c` | `ce9ea48a3d7bc41673f969727c49eb5dd111d27451d27adab403faf3fa3362d5` |
| **Derived payload length** | **438** | **496** |
| Derived content key | `sha256/b3b9efe4….svg` | `sha256/ce9ea48a….svg` |
| Independently authored inventory digest | `021554e711d01dbfcb6a66e8bff44f82cd0eb61551bb992838e01dc22028d496` | `12d04bbe67362668b75b34400cf99cebacd688c9fe2f3a1d4ea2434d3b25f5c9` |

The evidence line `m1_02_payload ac5p …` reports, per host:
`payload_distinct=true candidate_distinct=true manifest_distinct=true page_distinct=true
inventory_distinct=true rows_exact=true media_exact=true reload_own=accepted
cross_a_to_b=corrupt-record/expected-inventory-digest
cross_b_to_a=corrupt-record/expected-inventory-digest leakage=none`.

**C2-2 correspondence established.** The stored payloads equal the independently derived canonical
bytes byte-for-byte, and their lengths differ from the source lengths (438 ≠ 439; 496 ≠ 482), so the
retained payload is demonstrably the canonical output and not the authored source. Raw:
`evidence/ci-50810943976-m1_02_payload-evidence-lines.txt`.

### 8.4 Command disposition for the four targeted commands

The four targeted invocations were **not run as separate commands** — neither locally (no linker) nor
by the workflow, which executes the workspace all-targets suite instead. Their coverage is therefore
provided by the workflow's `Test (workspace, all targets, locked)` step on both hosts, which builds and
runs every integration target in the workspace, including `publication_artefact_payload_framing`
(both cases `ok`, quoted above), `publication_artefact_framing`, the `solo-adapters` library tests and
`governed_v2_package`. This report does not claim separate execution of those commands.

Run `50789902223` remains historical evidence for `129b9df0` only and verifies nothing about this
candidate.

## 9. N102 gates and the AC4 resume conditions

Both gates are present by exact name in the unchanged workflow (blob `8933fb2f…`), unedited, unfiltered
and failure-propagating; the seven binding AC4 resume conditions remain in force and **the N102 cause
remains unresolved**.

- `Windows N102 isolation canaries (Windows only)` — step 56 — **PASSED**:
  `N102 gate: six required canaries executed and passed.`
- `Windows N102 event-identity repeatability (Windows only, 12 runs)` — step 57 — **FAILED on
  repetition 1**:

  ```
  N102 event-identity stress failed on repetition 1
  thread 'n102::n102_01_extra_inheritable_handle_is_excluded' (2804) panicked at
    crates\solo-cli\tests\media_worker_host_smoke.rs:3237:14:
  bounded event probe answer from the real child: Worker(WriteFailed)
  ```

This is the recorded unresolved N102 intermittency, **not** a corrective defect: the same test passed
in the same run at 13:29:56Z (step 17) and at 13:31:38Z (step 56), and failed one invocation later; the
test file's blob `f1b48818…` is identical at the base, the reviewed candidate and this corrective
commit, and no file in that path was changed by this order. The corrective target itself passed on this
host in step 17.

**Disposition:** the Windows job is red on this one gate. That is reported as observed, is **not**
claimed as a pass, and does not relax any condition. Whether the corrective objective is nevertheless
accepted is for independent review, not for this Actor.

Evidence: `evidence/ci-50810943976-n102-gates.txt`.

## 10. A1 security snapshot and R2 disposition (candidate-specific)

- **Scanner:** `cargo-deny 0.20.2`, official release archive SHA-256-verified by the workflow
  (`9f12ed4c…` Linux musl; `975a2214…` Windows MSVC), `deny.toml` unchanged, all four classes,
  fail-closed and no ignores.
- **RustSec database:** commit `6fe4086e32f60eab01f048dee05c271c9b681994`
  (database date 2026-12-20T23:22:42+01:00).
- **Query time:** fetched 2026-12-21T**13:27:14Z** (Linux) and 2026-12-21T**13:27:25Z** (Windows), with
  the scan immediately after each fetch.
- **Raw findings:** `advisories ok: 0 errors, 0 warnings, 0 notes` on both hosts; `bans ok`,
  `licenses ok` (102 informational licence notes on Windows), `sources ok` — **0 errors**.
- **Applicable findings after affected-range triage:** **0**.
- **Negative control (Ubuntu only):** the disposable `RUSTSEC-2026-0009` probe correctly produced
  `advisories FAILED: 1 errors` in a throwaway manifest that never touched the workspace lockfile —
  proof the scanner is live and fail-closed, not a finding about this candidate.
- **R2 disposition:** **no applicable advisory, no R2 hold, no dependency remediation.** The clearance
  binds only to this revision at these fetch times.

Evidence: `evidence/ci-50810943976-security-snapshot.txt`.


## 12. Evidence inventory (published beside this report)

| File | Content |
|---|---|
| `entry-validation.txt` | Repository identity, single worktree, permanent `HEAD`/status, live tips, the pinned object ids of the assignment, handoff, both stream records, the plan and the consumed decisions, and report-slot absence |
| `fixture-and-catalogue-pins.txt` | Blob ids of all ten pinned objects at candidate, corrective and base; SHA-256 of the two fixture sources and the catalogue; catalogue membership and records |
| `candidate-construction.txt` | Scoped-index read-tree, blob write, `update-index`, `write-tree`, `commit-tree`, `update-ref`, the commit object, and both diffs (parent and base) |
| `push-and-readback.txt` | The non-forced push output, `ls-remote` before/after, the fetch, and the remote tree/blob readback |
| `local-checks.txt` | Local RUN/NOT-RUN disposition with the observed `link.exe` reason |
| `local-fmt-check-raw.log` | Raw `cargo fmt --all -- --check` output (empty = clean) |
| `ci-dispatch.txt` | Pre-dispatch workflow validation and the `gh workflow run` command, exit code and run id |
| `ci-run-50810943976.json` | Raw run metadata (head, event, timestamps, conclusion, URL) |
| `ci-jobs-50810943976.json` | Raw jobs/steps JSON for both hosts and the skipped oracle |
| `ci-50810943976-step-outcomes.txt` | Machine-readable per-step outcome list (78 success, 67 host-inapplicable skips, 1 failure) |
| `ci-run-50810943976-raw.log` | Complete raw job log (1,668,559 bytes) |
| `ci-50810943976-m1_02_payload-evidence-lines.txt` | The `m1_02_payload` evidence lines from both hosts (vectors, derived expectations, AC5-P line) |
| `ci-50810943976-n102-gates.txt` | Both N102 gates' per-host outcome, with the exact failure text and the intermittency proof |
| `ci-50810943976-security-snapshot.txt` | A1 snapshot: scanner, archive digests, RustSec revision, query times, findings, negative control, R2 disposition |
| `e1-run-50787908441.txt` | E1: command, exit 0, raw metadata for the historical run |
| `e2-authoritative-git-records.txt` | E2: commit/tree/parent/timestamps/stat for `129b9df0` and its ancestry |
| `e2-run-50789902223.json` | E2: authoritative run metadata for the final attempt-1 run |
| `e2-jobs-50789902223.json` | E2: authoritative jobs metadata for that run |
| `e2-five-run-narrative.txt` | E2: the five runs' ids, heads, events, timestamps and conclusions |
| `e2-historical-reconstruction.md` | E2: the labelled reconstruction, established facts, unavailable facts, corrected narrative |
| `commands-transcript.txt` | This run's material commands with observed exit codes, and the consolidation statement for repeated polls |
| `workspace-and-temp-inventory.txt` | `.temp` inventory (all run-owned), scratch file/byte counts, and the unchanged permanent-checkout state |


## 13. Workspace preservation and hygiene

- **Workspace:** the one established permanent private project root, alias `solo-ex-m1-02-corrective`.
  No clone, no worktree, no alternate root, no sibling clone; **`D-1` was not repeated**.
- **Preserved, exactly as found:** `HEAD b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844` on
  `seaop/communication`; the normal Git index; the **five pre-existing tracked `.docs` deletions**; the
  untracked `.docs/reports/` tree; the stale untracked `.docs/state/streams/S14.yaml`; and every
  pre-existing local branch, including the unrelated `solo-wo-*` branches.
- **Pinned reads:** every pinned input was read from the Git object store; the stale working tree was
  never treated as operational authority. `GIT_INDEX_FILE` was scoped to the run directory and cleared
  before the normal index was inspected.
- **Scratch:** one run-owned directory `.temp/solo-ex-m1-02-corrective/` (materialised `3c2f1daf` and
  `129b9df0` trees, the candidate build tree, the isolated index, logs and the evidence staging area;
  714 files, 46,054,502 bytes) plus two run-owned helper scripts (`mf.py`, `vfy.py`) in `.temp/`. No
  other `.temp` content existed at entry. `TEMP`/`TMP`/`TMPDIR` were redirected into the run directory
  for every child process.
- **Cleanup:** the run-owned scratch is removed **after this report is published** and its publication
  verified; the post-publication verification of `.temp` residue, run-owned system-temp residue and the
  permanent checkout status is recorded in the Owner return, which is the only artefact that may attest
  checks performed later.
- **Remote-inspection effects (disclosed):** `git fetch` of the candidate branch updated `FETCH_HEAD`
  and `refs/remotes/origin/solo-wo-m1-02-r01`. No local branch other than `solo-wo-m1-02-r01` was moved,
  and no working-tree file changed.

## 14. Deviations, limitations and unresolved risks

1. **No local execution of the compile-dependent gates.** This host has no MSVC linker, so strict
   clippy, the four targeted commands, the workspace test/build gates, `cargo-deny`, the architecture
   checker and the tripwires were **not run locally**. They are evidenced by the two-host workflow at
   the exact candidate. Only `cargo fmt --all -- --check` (exit 0) and the metadata/format/JSON checks
   ran locally.
2. **The four targeted commands were not invoked as separate commands** anywhere; the workspace
   all-targets step supplies their coverage. This is recorded rather than glossed.
3. **The Windows job is red on `Windows N102 event-identity repeatability`.** The failure is
   intermittent in the pre-existing N102 event-probe path (the same test passed twice in the same run
   seconds earlier; the test file is byte-identical to the base). N102 remains unresolved, the gate was
   not edited, and this submission does not claim that gate as a pass.
4. **The two expected payload lengths (438 and 496 bytes) first became visible in the CI run** because
   they are the *output* of the binding C2-1 derivation, not an input: the test computes them from the
   pinned sources at run time on each host, and both hosts produced identical values. No expectation
   was taken from an observation, and none was adjusted to one.
5. **Model/route non-observability (G09):** the serving model, provider, catalogue tag, entitlement and
   credits are not observable from inside this run and are not claimed.
6. **Preserved obligations, not disposed here:** NF-05 open GAP; F1–F6 (including F2 `comrak` and F6
   `cargo-deny 0.20.2` vs `0.22.3`); D-PIN-01 / S50 `record_revision: 5`; the N102 unresolved risk and
   all seven binding AC4 resume conditions (plan §4.9); the `D-1` workspace-authority disposition;
   permanent-checkout reconciliation; the model-framework governance matter; the Owner-reserved
   D-Target and release decisions. No record was retired (no G11 retirement), and no plan, state,
   assignment or handoff file was modified by this run.

## 15. Route

**Return to EP** for commissioning of independent **REV outcome review attempt 2** on the same M1-02
objective. The reviewer should confirm, on this exact candidate:

- the C2-1 expectation route (pinned source → `sanitize_svg_v1` → `canonical()` → own SHA-256) and the
  absence of any production derivation call from the expectation path;
- the C2-2 byte-for-byte correspondence now established on both hosts (stored payload = derived
  canonical bytes; lengths 438/496 differ from source lengths 439/482);
- all twelve AC5-P requirements, including both cross-root refusals and the untouched-root checks;
- the AC1–AC8 and C1 preservation (no production, fixture, dependency, workflow or gate change; the
  reviewed target byte-identical at `4e3dd937…`);
- the E1/E2 corrections and the corrected five-run narrative;
- the two-host verification result **including the Windows N102 red**, and the R2 disposition;
- and, as a governance matter, whether the N102 unresolved risk — now actually observed at this
  candidate — is acceptable for M1-02 acceptance or must first be dispositioned.

**No acceptance, integration, closure, retirement, deployment, release or `main` promotion follows from
this submission.**


