# Assignment M1-02-REV-REVIEW-01 r1 — M1-02 independent outcome review with explicit AC5 disposition (AUTHORISED)

- Role / class / milestone / stream / attempt: REV, Standard independent outcome review, M1-02, stream S14, review attempt 1. This assignment is an EP-issued formal issuer record under EP role authority (`.seaop/roles/ep.md`). It **is** the EP commission of the independent REV outcome review of the M1-02 EX submission. It grants no integration, deployment, release or `main`-promotion authority, and it is **not** the subject order under review.
- Authority decision / status: **AUTHORISED** by EP under EP role authority at `.docs/execution-plan.md` **r18**, published together with `.docs/handoffs/HO-M1-02-REV-REVIEW-01.md`, S14 `record_revision: 4` (`submitted-for-review`, actor REV, review attempt 1) and the EP run report `.docs/reports/S14/ep-m1-02-review-authorisation/execution-report.md`. Issued on the published EX submission at `seaop/communication@585dfc4732c3d4d49151580b8e17ee2d4ee189ad` (this assignment's parent commit), which is the live communication tip consumed by this commission.
- Required model capability / provider + tag / cloud authority / phase: `MODEL RECOMENDED: deepseek-v4.1-flash` (Owner direction 21 Dec 2026; §1 model routes: the version-qualified catalogue tag is not declared in dispatch records, and a `MODEL RECOMENDED` declaration does **not** attest the serving model, provider usage, entitlement or credits). Capability actually required: a reviewer able to read a 1,313-line Rust integration target and a 5,496-line production module, verify digests independently, parse JSON/CI artefacts, run read-only Git inspection, and publish a decision by local Git with exact-revision discipline. Single review phase. Disclose non-observability honestly under G09; no silent provider fallback, no overage, no invented qualification. **Independence:** the reviewing session must be distinct from the EX session that produced the candidate; do not review your own engineering work (`.seaop/roles/rev.md`).
- Mode / access / allowed writes: `local-only`, **product-read-only**. The candidate tree, the production module, the tests and every other branch are read-only to this run. Writes permitted: this run's own report slot `.docs/reports/S14/rev-m1-02-review/execution-report.md` on `seaop/communication` only. No plan, state, assignment, handoff or governance write; no product, test, fixture, manifest, lockfile, workflow, `deny.toml` or pin change; no record retirement; no integration, deployment, release or promotion; no build, test, lint, `cargo-deny`, advisory scan or CI dispatch by this run unless separately authorised by EP in writing.
- Objective: independently determine, against the **exact** candidate `solo-wo-m1-02-r01@129b9df017146f2df440db60f00698176a13ee17` (tree `52cf6fe3d327bd855bcdf71229146915bd79ea3c`) and the **published evidence only**, whether each of the authorised acceptance criteria AC1–AC8 is satisfied, and issue a decision that accepts only what the evidence supports. The review must **explicitly determine the disposition of the missing AC5 payload-independence evidence** (section "Mandatory AC5 disposition").

## Subject order under review (distinct from this receiving assignment)

- Subject order: M1-02 (`.docs/execution-plan.md` r17 §4.2), executed under `.docs/assignments/M1-02-EX.md` r1 AUTHORISED and `.docs/handoffs/HO-M1-02-EX.md`.
- Base (immutable for that order): `solo-wo-118-avif-v4-r01@cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`, tree `6ba6d6b5447624e006340540ff59856074e23fe5`.
- Candidate under review: branch `solo-wo-m1-02-r01` at commit `129b9df017146f2df440db60f00698176a13ee17`, tree `52cf6fe3d327bd855bcdf71229146915bd79ea3c`. Verified by EP at commission time: **5 commits ahead, 0 behind** the base; **exactly one added file**; **1,313 insertions, 0 deletions**; remote tip of the candidate branch equals that SHA.
- Production module `crates/solo-adapters/src/publication_artefact.rs`: blob `5748f8590bbe86350ca7d6e46da0558bb905b6ec` at the base **and** at the candidate — **zero production delta**, verified by EP.
- Candidate test blob: `4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3` (`crates/solo-adapters/tests/publication_artefact_framing.rs`). Workflow blob at the candidate: `8933fb2f1e0363962b62d49339e501428059439a`, identical to the base and to the approved baseline. `crates/solo-cli/tests/governed_v2_package.rs`: blob `0e112f42129f9772ebbd635a1f27662fa8a4bd48`, unchanged.
- Submission report: `585dfc4732c3d4d49151580b8e17ee2d4ee189ad:.docs/reports/S14/ex-m1-02/execution-report.md`, blob `6d267e4b39d4802f04fd38b91b9e74ba0abe9d65`. Twelve evidence companions under `.docs/reports/S14/ex-m1-02/evidence/` (verified present by EP): `attested-inventory-text.txt`, `commands-transcript.txt`, `diff-base-to-candidate.txt`, `jobs-50787908441.json`, `jobs-50789902223.json`, `m1-02-evidence-lines.txt`, `osv-query-meta.txt`, `osv-query.json`, `run-50787908441.json`, `run-50789902223.json`, `run-50789902223.log`, `superseded-runs.txt`.

## Acceptance criteria under review — AC1–AC8, reproduced verbatim and unmodified

The following set is the authorised acceptance criteria of `.docs/assignments/M1-02-EX.md` r1, with condition C1's definition integrated. **It is reproduced here without modification and must not be weakened, narrowed, reinterpreted to fit the delivered output, or retrospectively amended by this review.**

- **AC1 — Framing and trusted digest boundary unchanged.** The v4 profile constant, the `grants_serving_authority` value, the inventory format and the `load_expecting` trust order are unchanged against `cbfc2ffe…`, provable by a diff restricted to those regions; the **existing artefact/store tests are unmodified and green**, specifically the in-file module tests `round_trip_reloads_the_exact_bytes_and_metadata`, `sha256_matches_the_published_vectors`, `a_duplicate_header_or_a_stale_digest_is_refused`, `an_occupied_root_is_never_written_into`, `a_corrupt_payload_is_refused`, `a_missing_payload_and_a_foreign_payload_are_refused`, `a_second_store_into_the_same_root_is_refused`, `an_unexpected_entry_beside_the_artefact_is_refused_by_the_held_root` and `a_duplicate_qualified_owner_is_refused_even_with_distinct_urls`, plus the external target `crates/solo-cli/tests/governed_v2_package.rs`.
- **AC2 — Independent expected identity.** Author, inside the new test file, the expected inventory text and its digest by hand (no call into the production derivation path), record the exact digest and inventory text in the report, and prove both the positive (the hand-authored expectation accepts the stored artefact) and the negative (a one-character change to the authored expectation is refused).
- **AC3 — Preferred/default root.** Store and reload the artefact at the explicitly supplied `publication-default` root beneath an isolated test-owned parent, using its own hand-authored expected digest, asserting the exact reloaded bytes, digest, inventory and payload set.
- **AC4 — Nondefault root.** The same at the explicitly supplied `publication-custom` root with its own exact independent expected identity, proving no implicit fallback: a load that supplies an expectation belonging to the other root must refuse rather than succeed by discovery.
- **AC5 — Twin-root independence.** Two distinct roots each holding their own artefact with distinct identities; a cross-root load (`load_expected(root_a, digest_b)` and the converse) must refuse `corrupt-record` with detail `expected-inventory-digest`, proving no cross-root leakage.
- **AC6 — Occupied/foreign-root refusal.** An occupied root refuses as **`PublicationArtefactRefusalKindV1::ForeignRecord` / token `foreign-record` / detail `root-exists`**, with the pre-existing contents recorded unchanged before and after (names and bytes). `Io`/`root-unsafe` (unsafe path) and `Io`/`parent-untrusted` (non-private parent) stay distinct facts. No overwrite, no partial adoption, no entry created before refusal.
- **AC7 — Collision and mismatch refusals.** Duplicate identity → **`DuplicateRecord` / `duplicate-record`**; mismatched inventory (stored inventory against its own trailer, or against the caller's expectation) → **`CorruptRecord` / `corrupt-record`** with detail `inventory-sha256` or `expected-inventory-digest`; mismatched stored bytes or length → **`CorruptRecord` / `corrupt-record`**; a record the inventory does not name → **`ForeignRecord` / `foreign-record`**; a named record that is absent → **`MissingRecord` / `missing-record`**. No silent repair or substitution.
- **AC8 — Honest capability limits and two-host reporting.** Two-host outcomes reported per host, host-inapplicable checks recorded as explicit skips, unrunnable checks recorded as not run (never as pass), unsupported-host refusal recorded as such, NF-05 GAP untouched, and no atomic-snapshot claim anywhere in the report or in code comments.

### The binding C1 definition that attaches to AC3, AC4 and AC5

AC3, AC4 and AC5 are read with the discharged condition C1 (`.docs/assignments/M1-02-EX.md` r1, "C1 discharge"), which is part of the authorised criteria set and is **not** an EP or EX liberty to reinterpret:

1. **AC3 preferred/default root** = the explicit caller-selected path `publication-default` beneath an isolated test-owned parent, created and owned by the test run, uniquely named per test, removed at case end, containing no other artefact.
2. **AC4 nondefault root** = the explicit caller-selected path `publication-custom` beneath the **same** isolated test-owned parent, supplied as a *different explicit argument* to the same interfaces.
3. **AC5 twin roots** = **two further distinct, explicitly supplied roots** (for example `publication-twin-a` and `publication-twin-b`) beneath an isolated test-owned parent, each containing its own **independently identifiable** artefact — **distinct candidate digest, manifest digest, inventory digest, Page bytes and payload bytes** — with no cross-root identity leakage.
4. "Preferred/default" is a caller-side label only; **no** production default-root preference, path constant, search order, discovery rule, environment lookup, working-directory default, fallback or configuration authority exists or is added.
5. The existing `store(&self, root: &Path)`, `load(root: &Path)` and `load_expected(root: &Path, expected: &str)` signatures are the whole interface, unchanged.

Note the exact scope: AC5's own sentence names *distinct identities* and a *cross-root refusal*; the binding C1 clause that AC5 must also satisfy names **payload bytes** among the independent identity dimensions, and accepted technical contract 4 requires that each of the preferred/default, nondefault and twin-root configurations "adopt and reload their own artefact with exact independent expected identities; no implicit fallback between roots and no cross-root identity leakage". The payload dimension is therefore **inside** AC5 as authorised. It is not an optional extra and it cannot be discharged by proxy.

## Mandatory AC5 disposition — the governing question of this review

The EX submission states AC5 as **"PASS with a recorded limitation"** and, in its §12.1, records that "a reviewer may treat AC5's payload clause as unmet". The published evidence line is `payloads=none[not-exercisable]`, and the target asserts `artefact_a.media().is_empty() && artefact_b.media().is_empty()` with the comment that the payload dimension is "vacuous here".

**A recorded limitation is not a satisfied criterion.** The reviewer must decide the disposition explicitly and may not convert the EX phrase "PASS with a recorded limitation" into an unconditional acceptance. Specifically, determine and state one of:

1. **AC5 satisfied in full** — only if admissible evidence applicable to *this exact candidate and this authorised criterion* demonstrates distinct payload bytes across the two roots. The reviewer must name that evidence by exact path and revision.
2. **AC5 partially satisfied** — the identity dimensions that are demonstrated (distinct candidate digest, manifest digest, inventory digest and Page bytes; cross-root refusal in both directions as `corrupt-record` / `expected-inventory-digest`) are accepted for what they establish, and the **payload-bytes clause is recorded as unmet** with the consequent rework direction.
3. **AC5 not satisfied** — if the reviewer concludes the demonstrated dimensions are insufficient even for partial credit.

When deciding, apply these constraints:

- **Do not accept substitutes.** Unrelated media tests, an empty payload set, a `media()` emptiness assertion, distinct Page bytes, distinct inventory text, or a graphic-free fixture equal to the accepted M1-09 NF-01 shape are **not** distinct payload bytes. Distinct Page bytes are explicitly *not* a substitute for the payload clause.
- **Successful CI does not discharge the criterion.** Both hosts passing (including the six new framing tests and the 182/184 library tests) proves the executed assertions hold; it does not supply a payload dimension that was never constructed. A green run of a vacuous assertion is not evidence of the missing property.
- **Do not weaken AC5 retrospectively.** The criterion, and the C1 payload clause that attaches to it, stand exactly as authorised. Neither this assignment nor the review may redefine "payload" to mean Page bytes, nor drop the clause, nor convert it into a documentation note.
- **Record the consequence precisely.** If the clause is unmet, say what rework would satisfy it and what remains acceptable, and route the decision as set out under "Decision options and routing".

### Assessed cause of the documented failure

Run `50785827594` (head `e84b41d885e3f8b29020701ac1f31ecdfdd573b4`) failed on both hosts at "Test (workspace, all targets, locked)" with `the fixture candidate must unify: assets-refused: Package("port-refused-v3")`. Assess, on the evidence, whether the **confined inspector executable requirement** explains that failure, and whether the **current write boundary** prevents the required payload-bearing fixture. The relevant facts for that assessment are recorded below and must be checked rather than taken on trust:

- The accepted media path inspects every declared graphic through `ConfinedGraphicInspectAdapterV4::new(executable)`, so an artefact carrying a payload needs a real, runnable worker binary; a placeholder path is refused.
- The approved workspace instance of that binary is `CARGO_BIN_EXE_solo-cli`, which the build system sets for the **`solo-cli` package's own integration test targets**; precedent exists in `crates/solo-cli/tests/media_worker_host_smoke.rs` and `crates/solo-cli/tests/governed_v2_package.rs`.
- This order's permitted tests are new files under `crates/solo-adapters/tests/`, and its write boundary **prohibits** `crates/solo-cli/tests/**`. The media-worker / NF-05 workstream is expressly excluded from M1-02 scope.
- The candidate's `build_artefact` helper does pass an executable path to `unify_candidate_v1`, but uses the literal placeholder `m1-02-no-avif-worker-not-invoked`, which is only sound because the fixture declares no graphic.

### Assessed feasibility of the MCA-proposed remediation route — assess, do not implement

The proposed route is: **a separately authorised, uniquely named integration test under `crates/solo-cli/tests/`, using the existing approved confined inspector executable and existing production interfaces**, establishing two explicit distinct publication roots; distinct independently identifiable payload-bearing artefacts; distinct payload bytes and independently authored expected identities; successful reload of each root; cross-root expectation refusal in both directions; and no cross-root leakage, fallback or silent substitution.

Assess feasibility on evidence, without implementing it and without granting any write authority. Consider at minimum: whether `CARGO_BIN_EXE_solo-cli` genuinely resolves for a new `crates/solo-cli/tests/*.rs` target on both hosts; whether an already-approved graphic fixture set exists that can be reused without new dependencies or corpus changes; whether the production interfaces the current target uses (`SiteManifestSourceV2`, `unify_candidate_v1`, `from_candidate`, `PublicationArtefactV1`) are reachable from a `solo-cli` integration test; and whether the proposal stays inside "no production change, no new dependency, no mock inspector substitution, no confinement bypass, no workflow modification, no architectural expansion". Record whether the proposal is feasible as stated, feasible with named conditions, or infeasible, and why.

**Write-boundary consequence, which this review must state and must not act on:** a new test target under `crates/solo-cli/tests/` is outside the M1-02-EX r1 write boundary. Any such corrective therefore needs (a) a fresh EP-issued bounded corrective order that names the exact new target path and repeats or narrows the production-delta policy, and (b) an **independent REV readiness disposition** of that order before any EX executes it. This review grants neither. EP prepares the order; readiness is a separate independent act.

## Required inspection set

Inspect the exact candidate and the published evidence, not the report's prose alone:

1. **Candidate test source and the complete diff.** The whole of `crates/solo-adapters/tests/publication_artefact_framing.rs` at blob `4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3`, plus `git diff --name-status` and `--stat` for `cbfc2ffe…129b9df0…`. Confirm exactly one added path and no modification, deletion or rename.
2. **Independence of the authored inventory serializer and SHA-256 implementation.** Confirm `independent_body` / `independent_inventory` and `mod independent_sha256` exist, that no expectation is derived from `inventory()`, `inventory_sha256()`, `publication_artefact_sha256_v1` or `html_sha256()`, and that any production digest call present is a non-expectation cross-check only. State what the independence evidence **does not** establish.
3. **Exact expected inventory text and digest reproducibility.** Compare `evidence/attested-inventory-text.txt` byte-for-byte with the `ac2_authored_inventory` evidence line and with §10.1 of the submission; re-derive the digests yourself and confirm `f81e291ab56e088b920f5bb148f2e55909928626493d82cdac47b46f30a8c7a7` and `b1247b5fe73255e626556b5d8a39fa56cddfa4c03edc240643bf6193c31923e5` against both hosts' evidence lines.
4. **Positive and negative identity checks.** Confirm the authored expectation accepts the stored artefact, and that a one-character change to the authored expectation is refused as `corrupt-record` / `expected-inventory-digest` — asserted, not narrated.
5. **C1 preferred/default and nondefault root conventions.** Confirm `publication-default` and `publication-custom` are explicit caller arguments under one isolated test-owned parent, that the store's exclusive create (not the test) creates them, that no default/preference/discovery/fallback is added to the module, and that AC3 and AC4 are not satisfied by running one configuration twice.
6. **Twin-root identity independence.** Check each dimension AC5 and C1 require — candidate digest, manifest digest, inventory digest, Page bytes **and payload bytes** — and record which are demonstrated and which are not.
7. **Occupied-root before/after names and bytes.** Confirm the pre-existing contents (owner file, foreign `inventory.txt`, directory, nested file) and the parent's entry list were recorded before and after and compared equal, and that no entry was created before refusal.
8. **Exact refusal kinds and detail tokens.** Check each asserted pair against the module's implemented mapping — `ForeignRecord`/`foreign-record`/`root-exists`; `DuplicateRecord`/`duplicate-record`; `CorruptRecord`/`corrupt-record` with `inventory-sha256`, `expected-inventory-digest`, `page-0.html`; `ForeignRecord`/`foreign-record` with the unnamed entry; `MissingRecord`/`missing-record`; `Io`/`parent-untrusted`; `Io`/`adopt-parent`; `Io`/`root-unsafe`. Confirm reviewer note **N2** was honoured: the implemented kind is asserted and the stale `store` rustdoc was **not** edited.
9. **Preservation of the v4 framing and the trusted digest boundary.** Confirm `PUBLICATION_ARTEFACT_PROFILE_V1`, `PUBLICATION_ARTEFACT_GRANTS_SERVING_AUTHORITY = false`, the inventory layout and the `inventory-sha256` trailer, and the `load_expecting` comparison order are unchanged, and that reload remains an integrity check granting no authenticity, serving or activation authority.
10. **All applicable verification gates**, per "Verification evidence to confirm independently".
11. **Complete raw evidence and command transcripts**, including the two completeness defects recorded in the EP report, which must be adjudicated rather than ignored.
12. **Workspace containment and scratch cleanup**, and **fresh security evidence with its explicit time limitation**.

## Verification evidence to confirm independently

The final run claimed is **50789902223** (`https://github.com/provelopment/provelopment-foundation-solo/actions/runs/50789902223`), head `129b9df017146f2df440db60f00698176a13ee17`, attempt 1. Confirm, from the published `evidence/jobs-50789902223.json`, `evidence/run-50789902223.json` and `evidence/run-50789902223.log`:

- `verify (ubuntu-24.04)` job **156737227053**, `verify (windows-2025)` job **156737227625**, both `completed`/`success`, 73 steps each; `avif-reference-oracle` skipped (dispatch event; M1-02 needs no AVIF evidence).
- **Final two-host success** and **zero failing steps** across both verify jobs.
- **Six new framing tests** passed on both hosts (`test result: ok. 6 passed; 0 failed`), and the **existing 182 Linux / 184 Windows adapter library tests** passed with the host-gated difference explained rather than glossed; the **governed_v2_package** target ran inside the workspace test step and passed.
- Every **applicable plan §1 gate**: format check, strict lint (`-D warnings`), workspace/all-targets test, `cargo-deny 0.20.2` component security gate on the host that runs it (Linux step 9, Windows step 10, the other host-inapplicable and skipped), architecture checker on the real checkout and its refusal self-test, the test-failure tripwire normal and injected runs, the release build, and the byte-for-byte clean-build comparison.
- The **previous unsuccessful runs and their exact causes**: 50785250335 (strict lint: `chunks_exact` constant size ×2, assertion on a constant), 50785827594 (test: `assets-refused: Package("port-refused-v3")`), 50787370489 (strict lint: empty line after doc comment). Confirm they are disclosed, that none is hidden, and that no superseded result is presented as the current one.
- **Candidate-specific evidence, not evidence from a superseded revision.** Every conclusion must attach to `129b9df0…`; the earlier green run `50787908441` ran at `0b04b98` and cannot stand in for the final candidate.
- **Honest local-compilation limitations.** The EX host has no MSVC linker, so `cargo clippy`, `cargo test`, `cargo-deny` and `cargo build --release` were recorded **NOT RUN** locally and supplied by CI. Confirm this is disclosed as a limitation and that the CI route is the plan §1 command authority (M1-09 IR-1 precedent), not a substitute for a required local gate.
- **Host-inapplicable skips and NOT RUN records.** Linux N102 steps are `skipped` (host-inapplicable), the Windows-only cargo-deny, architecture, tripwire and clean-build steps are `skipped` on Linux and vice versa. Confirm none is reported as a pass.

**Mandatory N102 steps, preserved by exact name and unchanged:** "Windows N102 isolation canaries (Windows only)" and "Windows N102 event-identity repeatability (Windows only, 12 runs)". Confirm from the jobs evidence that both **ran successfully on Windows** (the only host they apply to), unedited and fail-closed. Plan §4.9 designates them "steps 56/57"; in the workflow they are the 55th and 56th `- name:` steps of the `verify` job, i.e. **step numbers 56 and 57** in the run's own numbering — identify them by exact name, not ordinal, and record the ordinal observation rather than relying on it. Confirm that **all seven binding AC4 N102 resume conditions remain unchanged** and that nothing in the reviewed order relaxed them, and that the N102 cause remains unresolved rather than resolved by a green run.

**Security snapshot to verify, and its limits:**

- `cargo-deny` **0.20.2** from the workflow's verified-archive route (pinned asset id, SHA-256 checked before extraction, version asserted).
- RustSec database commit **`6fe4086e32f60eab01f048dee05c271c9b681994`**, fetched at run time (no `--offline`, no frozen snapshot), with `yanked = "deny"`, `unmaintained = "all"`, `unsound = "all"`, `ignore = []`.
- OSV **version-exact** `querybatch` over **100** locked registry packages at **2026-12-21T11:17:34Z**, **raw findings 0** and **applicable findings 0** — a version-exact advisory-database query, **not** a repository code search (RF-2).
- R2 hold not triggered at this revision; **no dependency change** was authorised or made, so nothing was remediated.

**Do not treat this point-in-time evidence as permanent security clearance.** It is a snapshot at the candidate revision and time; F6 (`cargo-deny 0.20.2` against 0.22.3) remains live and F1–F6 remain undisposed.

## Governance obligations that must be preserved unchanged

Preserve, and confirm preserved: **NF-05 as an open GAP** (never a pass, never an M1-02 gate, never a claimed resolution); **F1–F6** undisposed; **D-PIN-01 / S50 at `record_revision: 5`** (`submitted-for-review`, actor `OWN`); the **N102 unresolved risk and its binding resume gate** in plan §4.9; the **D-1 workspace-authority disposition**; **permanent-checkout reconciliation**; the **model-framework governance matter**; and the **Owner-reserved D-Target and release decisions**. Do **not** retire the M1-02 readiness evidence (`.docs/reports/S14/rev-m1-02-ready/`, `M1-02-REV-READY-01` r1, `HO-M1-02-REV-READY-01`) or the M1-02 execution evidence (`.docs/reports/S14/ex-m1-02/`, `M1-02-EX` r1, `HO-M1-02-EX`): they are retained live until lawful closure. **Do not grant integration authority.**

## Decision options and routing

Issue exactly one outcome, stated explicitly and with its evidence:

- **ACCEPT (all of AC1–AC8 satisfied).** Only if every criterion, including AC5's payload-bytes clause, is satisfied on admissible evidence. If you accept, your decision may cover acceptance only; **integration remains unauthorised** and requires a separate EP integration authorisation naming the exact accepted candidate SHA and expected target tip.
- **ACCEPT IN PART / ACCEPT WITH CONDITIONS.** Appropriate where AC1–AC4 and AC6–AC8 are satisfied and AC5's payload clause is unmet. State exactly what is accepted, what is **not** satisfied, what the residual obligation is, and that the order cannot be closed until the residual is discharged. Do not describe the unmet clause as accepted.
- **REWORK REQUIRED.** State the failing criterion, the exact cause, the required corrected outcome, the proposed bounded route, the verification the rework must supply, and the resume gate. One initial plus two corrective attempts applies; escalate after the third failed review rather than resetting by renaming.
- **BLOCKED / ESCALATE.** For material risk, conflicting authority, a security advisory tripping the R2 hold, or an unsafe side effect. Preserve state, do not improvise recovery.

**Routing after the decision:** return to **EP**, which arranges any bounded corrective order and its separate independent readiness disposition, or, where the decision requires it, to **Owner** for reserved matters. This review issues no EX order, no plan or state write, no retirement and no integration authority.

## Stop, return and blocker conditions

- **Stop and return to EP** if the candidate or the pinned evidence is not retrievable at the exact SHAs named here, if the candidate branch has moved from `129b9df017146f2df440db60f00698176a13ee17`, if the live communication tip is no longer `585dfc4732c3d4d49151580b8e17ee2d4ee189ad` (or has advanced in a way that materially changes the subject order), or if a decision would require a write outside your own report slot.
- **Do not** modify any product file, test, fixture, manifest, lockfile, workflow, `deny.toml`, pin, plan, state, assignment or handoff; do not build, test, lint or dispatch CI; do not retire evidence; do not accept your own work; do not integrate, deploy, release or promote.
- Preserve the permanent checkout exactly as found, including its **five pre-existing tracked `.docs` deletions**, the untracked retained `.docs/reports/**` tree and other Actors' records, and the normal Git index.

## Workspace, report slot and publication

- **Workspace:** the one established permanent private project root (exact path only in the private Owner dispatch), operational alias **`solo-rev-m1-02-review`**. No new clone, worktree, alternate root or branch move; do not repeat `D-1` (the precedent is **not** approved).
- **Report slot:** `.docs/reports/S14/rev-m1-02-review/execution-report.md` — allocated and verified **absent** at the parent publication. Publish it by local Git to `seaop/communication`, built with a scoped `GIT_INDEX_FILE` under `.temp/rev-m1-02-review/`, cleared before inspecting the permanent index, and with no product file ever staged into the communication commit.
- Your report is the decision record. Complete the mandatory per-run execution report even for this product-read-only review; incorporate the decision in it rather than creating duplicate artefacts.
- **Required output:** the published decision report; the explicit AC5 disposition; the feasibility assessment of the proposed remediation route; and the return to EP (or Owner).

## Owner copy-paste dispatch (render privately AFTER readback; never commit the private root or predict the publication SHA)

ROLE: REV | ACTION: independent outcome review of the M1-02 EX submission with explicit AC5 disposition (M1-02-REV-REVIEW-01 r1) | STREAM: S14
REPO: https://github.com/provelopment/provelopment-foundation-solo | MODE: local-only, product-read-only | LOCAL: <owner-supplied permanent private project root; alias solo-rev-m1-02-review>
COMM: seaop/communication@<verified EP publication SHA> | CODE: candidate solo-wo-m1-02-r01@129b9df017146f2df440db60f00698176a13ee17 (tree 52cf6fe3d327bd855bcdf71229146915bd79ea3c); base cbfc2ffe1162bb8c079b7e5c1478e08b9f079975 (tree 6ba6d6b5447624e006340540ff59856074e23fe5); no integration, no promotion
READ: AGENTS.md; .seaop/roles/rev.md; .seaop/procedures/rev.md
SKILLS: .seaop/skills/git-github/SKILL.md; .seaop/skills/model-allocation/SKILL.md; .seaop/skills/review-assurance/SKILL.md; .seaop/skills/verification/SKILL.md
MODEL: MODEL RECOMENDED: deepseek-v4.1-flash (owner-directed declaration; serving model unobservable, disclose honestly; review session must be independent of EX)
ASSIGNMENT: .docs/assignments/M1-02-REV-REVIEW-01.md r1 | HANDOFF: .docs/handoffs/HO-M1-02-REV-REVIEW-01.md | REPORT: .docs/reports/S14/rev-m1-02-review/execution-report.md
Check the live tip, subject order and candidate tip per AGENTS.md before acting. Review AC1-AC8 against the exact candidate and published evidence; determine the AC5 payload-independence disposition explicitly, and do not accept distinct Page bytes, an empty payload set or successful CI as substitutes; assess the proposed crates/solo-cli/tests remediation route as feasible-or-not without implementing it; preserve NF-05, F1-F6, D-PIN-01/S50 r5 and the N102 gate; publish the local-Git decision report and verify remote availability. Product-read-only: no product, plan or state write, no build/test/CI dispatch, no integration, deployment, release or promotion.






- Evidence-only order: no integration step, no target advancement; `solo-wo-118-avif-v4-r01` remains at `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` and `main` remains a read-only comparator at `7b36b2495cc4f4132caf25705f8d8be5d03d2611`. Promotion is Owner-reserved (D-Target).
