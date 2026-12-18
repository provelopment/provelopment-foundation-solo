# Foundation Solo — Execution Plan

**Owner:** EP. **Status:** authorised remaining-work execution plan after independent REV readiness acceptance (`395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md`; EP revision r6, M1-01-EP-02 r1, M1-01 closure and G11 retirement). Revision r3 closed the accepted M0-02 step under G11, replaced its downstream predecessor gates with that exact REV decision and recorded the first authorised EX order (M1-01, S11). Revision r4 implements the standing Owner operational verification direction (18 Dec 2026, `.docs/project.md`), records the held M1-01-EX attempt 1 checkpoint after EX submission `8857a0afc74c7fd3b758f20bf5bcba4efbef8787` and REV decision `70bd409b652c55a74b1ff9037bf24310f41ca93b`, revises the M1-01 R1 route and issues the EX continuation authority (`.docs/assignments/M1-01-EX.md` r2), routes the six baseline pin-authority gaps to MCA (D-PIN-01, S50) and issues the formal REV review assignment M1-01-REV-02 r1 (G1 addressed prospectively; no retroactive records). Revisions r1 to r3 (accepted trace, DAG, sequencing, scope and controls) are preserved in history; M1-08 and M1-09 remain unauthorised drafts. Revision r5 implements the accepted M1-01 closure obligations C1 to C3 of the binding REV decision `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md`: it pins the acceptance and execution evidence, removes the accepted M1-01 execution step and replaces every downstream predecessor reference with that exact evidence, keeps the six pin-authority gaps under D-PIN-01 (S50), carries the currency and support findings F1 to F6 as live obligations with accountable actors and deadline gates (§4.8), preserves the security time limits and the mandatory fresh A1 proof for every code-bearing acceptance, reconciles the administrative identifier and state-revision records, requires raw logs and verbatim command transcripts for future Actor-operated verification orders, records the disabled Dependabot alerts and the divergent `main` scheduled-workflow failures as planning risks without any repository-setting change, routes the currency evidence into the separate MCA decision, commissions independent REV closure confirmation (then under `.docs/assignments/M1-01-REV-03.md` r1, now retired under G11 and reachable at `ed001505b50d6dc06785361b5b80f695dc601028:.docs/assignments/M1-01-REV-03.md`) and prepares the next serial order M1-09 as a draft only. No technical execution, CI dispatch, product, dependency, workflow, integration, deployment or release authority follows. Revision r6 completes the M1-01 G11 retirement and S11 closure after the independent REV closure confirmation `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`: it pins that confirmation, retires the consumed M1-01 assignments, handoffs, report slots (including the stale-dispatch blocked-run report) and the S11 state while keeping every item reachable by exact SHA and path, closes S11, resolves REV notes N1 to N5 in the live plan, the D-PIN-01 dispatch records (r3) and the EX drafts (r3) without altering preserved reports, and leaves the six pin-authority gaps under D-PIN-01 (S50), the currency obligations F1 to F6 (§4.8), the security time limits, the fresh-A1 rule and the R2 advisory hold live. M1-09 and M1-08 remain unauthorised r3 drafts and no EX order is authorised. No implementation, integration, build, CI, provider, deployment or release authority follows from this plan; EX authority exists only in the issued EX assignment and dispatch. **Master:** [plan](plan.md); binding [architecture](architecture.md) and [project](project.md).

**Pins.** Approved development baseline `solo-wo-118-avif-v4-r01@9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (not a target promotion). Read-only comparators: `main@7b36b2495cc4f4132caf25705f8d8be5d03d2611`, historical `mig-05/integration-r1@f8000e0364f0cf62c18e81a8a32c2c3b9b978714`, Uno `0f615e3215df388f23aea536a7414efdad627f57`. Corrective planning parent `seaop/communication@69f085e317800263b8ac631c1c716deea15d9b2a`. Independent REV decision `923d6a882fe4f0499c25b5648e4bba7d48770e17:.docs/execution-report.md` (read and consumed; conditions R1 to R6 binding); initial EP submission `2e2d35e4ee334ccb21d8c2435376cbb557a25dc0` (preserved); independent MCA challenge evidence `65bbde25ea3ba971e01dc1d38454a8030ffcf422:.docs/execution-report.md` (read and consumed); first-pass evidence `6a8d4b28039ade84283bddd9b09ac20e44f9d129`; independent acceptance `16a628e5da1e595f4829737cb91f93bbba36a01c:.docs/reports/MIG-03A-rev.md`; accepted history `9a5a38be61f8f9e0bcf7045ee32babf52f00422e:.documents/plan/history/accepted.md`; binding technical charter (T31.0) `eca36d0a7da73d8aacce4b5b18682231daaf0971:.documents/Architecture/ARCHITECTURE.md`; architecture and Site-addressing contracts at `84b346aef8647a5c295834d36087c552bf49b36e`. Independent REV readiness acceptance `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md` (read and consumed; reviewer notes N1 to N3 carried; M0-02 closed under G11); accepted EP corrective submission `0422118a3e96e616532efcb0e12b3086176a22b9` (plan blob `8ca36edeb7cb5e56974bbf8577e9130a59610a9e`, the revision r3 changes); EP commissioning parent `seaop/communication@c9b46356e403a2ea2ca60be5dc043fa857b2dc05` (SOLO-EP-02 r1). M1-01 continuation evidence: immutable EX attempt 1 submission `8857a0afc74c7fd3b758f20bf5bcba4efbef8787:.docs/reports/S11/ex-m1-01/execution-report.md` (preserved); independent REV decision `70bd409b652c55a74b1ff9037bf24310f41ca93b:.docs/reports/S11/rev-m1-01/execution-report.md` (read and consumed; findings G1, P1, P2, O1, O2 carried); MCA commissioning publication `seaop/communication@65bca0f2711a5ac1ae9f82951520382018261808` (M1-01-EP-01 r1; standing operational verification direction recorded in `.docs/project.md`). M1-01 acceptance and closure evidence: EX continuation submission `b74c429d152ac5d24f2773a63585be600d2853c6:.docs/reports/S11/ex-m1-01/execution-report.md` (accepted, evidence-only, no candidate branch); binding independent REV decision `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (AC1 to AC8 accepted within the recorded evidence limits; closure obligations C1 to C3; currency and support findings F1 to F6); MCA closure commission `seaop/communication@8435b8344a396b3050a2222ff0bd34d8fc03b2c0` (M1-01-EP-02 r1; S11 record_revision 8); EP closure submission `ed001505b50d6dc06785361b5b80f695dc601028:.docs/execution-plan.md` (revision r5) with the closure report at `ed001505b50d6dc06785361b5b80f695dc601028:.docs/execution-report.md`; independent REV closure confirmation `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md` (C1 to C3 CONFIRMED; EP authorised for the G11 retirement of the consumed M1-01 records and the closing of S11 only); retirement of the consumed M1-01 records and the S11 state in this revision r6 (the retirement publication SHA is reported in the Owner return, not predicted here), every retired item staying reachable at the exact SHAs recorded in §4.5.

## 1. Planning basis, authority and execution controls

This plan reconciles the finalised MCA master plan and its 40 proposed remaining nodes against the pinned charter ledgers, the accepted history ledger and the actual baseline tree, lockfile and CLI dispatch. The approved technical baseline was inspected from the Git object store (the persistent local checkout is `seaop/communication`, not the technical branch); no product file was modified. The SEAOP manifest was verified 32/32 on disk with an exact inventory. Accepted work, including R119 `f936b1adbe62bb5fb223c43418327857b56cf73a` and the MIG-03A test-only increment `70624006f402aaab38773d6bfad72769fb3575bd`, is preserved and is not re-accepted, re-adjudicated or re-opened.

**Order classes and gates.** Every node has one unique ID and one stream. Classes: **Standard** (bounded engineering or evidence order, EX to REV), **Spike** (bounded diagnosis or evidence with no production change by default, EX to REV), **Decision** (MCA to Owner, or Owner to MCA), **Join** (independent combined verification by REV, with AUD where stated). A predecessor gate means independently accepted, integrated (for code-bearing work) and closed, or an exactly recorded competent/Owner decision. A join requires combined verification at one exact integrated revision, not isolated passes. `M0-02` is closed by the independent REV acceptance at `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md`. `M1-01` is accepted at `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md`, its completed step was removed from the register under G11 in revision r5, and its closure was independently confirmed at `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`; the consumed M1-01 records and the S11 state were retired under G11 in revision r6. No EX order is authorised. M1-09 and M1-08 are prepared as r3 drafts only and need independent readiness confirmation and a separate EX authorisation.

**No EX before readiness and authorisation.** A technical EX order may start only when (i) independent REV has confirmed its readiness and the R1 to R4 conditions written into it (or the plan readiness covering it), (ii) the authorised issuer has issued the EX assignment and dispatch recording the operational alias, exact base SHA, allocated candidate branch where applicable, target-ref policy and report slot, (iii) the receiving EX has validated the established permanent project root, repository, local status, exclusivity and slot at entry under the Owner standing workspace rule (`.docs/project.md`: one permanent private root supplied only in private dispatch; no repeated Owner allocation request, no alternate root, clone or worktree for concurrency), and (iv) the workspace and reporting slot are verified. Local Actor runs are scheduled serially in that single root; independently ready orders stay parallel in the DAG but do not create concurrent checkouts. EP assigns unique operational aliases, refs and report slots within normal assignment authority, and never invents branch existence, target tip or execution authority. A candidate branch name below is an allocated name, not a created branch. At revision r6 no EX order is authorised: M1-01 is accepted, closed under G11 and its closure independently confirmed at `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`, and M1-09 (r3 draft) and M1-08 (r3 draft) remain unauthorised drafts until independent REV confirms the order's readiness and the authorised issuer issues the EX assignment and dispatch.

**Integration.** Acceptance is not integration. Each accepted code-bearing order requires a separate integration authorisation naming the exact candidate SHA, expected target tip, scope and checks; EX integrates serially per target in the established project root and reports actual target readback; REV confirms the integrated evidence. Target drift stops promotion for reconciliation. Promotion to `main` remains Owner-reserved (D-Target). Each candidate branches from the current authorised integrated technical revision for that order (initially `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`). Evidence-only orders (no code delta, such as M1-01) have no integration step; their report is published to `seaop/communication` via local Git.

**Model routes.** Default workhorse for all actors is qualified Ollama Cloud `deepseek-v4.1-flash:1214-cloud`; every assignment confirms the current catalogue tag, client/tool support and credits, with no silent fallback or overage. Independent readiness, review and assurance run in a fresh session; high-risk joins, security and final acceptance use a different qualified family (`glm-5.4:cloud` or `kimi-k3.1-pro:cloud`) or, for critical AUD/M7, the hybrid Ollama-first plus selective ChatGPT/Gemini challenge under Owner authority.

**Compute (G08).** Class: public / no deployment. Standard free public GitHub-hosted CI may be used pragmatically by authorised technical orders (ubuntu, windows and the AVIF oracle; scheduled security recheck), with no per-run cost approval and no mandatory dual-local prerequisite. Prefer local-first checks where practical. No paid runner/service, external provider adoption, deployment, secret provisioning or release is authorised; any unknown cost or deployment effect blocks the affected trigger. No CI was dispatched by this EP planning run. **Standing operational verification direction (Owner, 18 Dec 2026, `.docs/project.md`):** routine host selection, free CI execution, Windows/Linux verification, oracle evidence and troubleshooting are Actor responsibilities, never Owner tasks; MCA/EP commission sufficient bounded authority under G08, EX executes and REV independently assesses. Free CI execution by an authorised EX includes `workflow_dispatch` of the unchanged `rust-verify` workflow on the exact named ref after validating ref, workflow behaviour, permissions, runner cost and side effects. No paid processing, deployment, release, dependency change or workflow/trigger edit is authorised by this rule. If existing routes cannot supply evidence, EP/MCA resolve capability or commission a separately reviewed bounded verification-infrastructure order; evidence is never waived and the Owner is not asked to operate tools.

**Verification environment.** Rust 2024 and the pinned `rustc 1.99.1` toolchain from `rust-toolchain.toml`; locked dependencies. The command authority for the standard code-bearing gates is the pinned `rust-verify` workflow definition `.github/workflows/rust-verify.yml` at the candidate revision (baseline blob `8933fb2f1e0363962b62d49339e501428059439a`; communication blob `76a9c0fa41f75d66551be64b4ce4b07eb2bf8b1a`), applied at the exact revision and recorded with OS, commands and exit codes: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`; `cargo test --workspace --all-targets --locked --no-fail-fast`; pinned `cargo-deny 0.20.2` with `deny.toml` (`--config deny.toml --locked --all-features check` over advisories, bans, licenses and sources, fail-closed, no ignores, current RustSec data); the real-checkout architecture checker `cargo test --locked -p solo-cli --test check-architecture` and its refusal self-test `cargo test --locked -p solo-cli --test check-architecture -- --self-test`; the CI gate tripwire normal and `SOLO_CI_INJECT_TEST_FAILURE=1` injected runs; `cargo build --workspace --release --locked`; two-host and AVIF-oracle evidence; the six N102 Windows isolation canaries and the 12-run `n102_01` event-identity repeat; deterministic rebuild comparison where claimed. Order-specific commands and evidence are named per order. Every code-bearing acceptance re-proves current A1 security and component currency (no deferral to M6): no untriaged material warning, and no known malicious or applicable critical/high vulnerability. **A1 time limits (r5, REV closure obligation C3).** The accepted M1-01 security statement holds only for the scans of 18 December 2026 — `cargo-deny 0.20.2` on both hosts at 08:47 to 08:48 UTC against RustSec database commit `79da0be5562ad9d0ef2455b2ec0144c376375db4`, the EX OSV query at 04:16 UTC and the independent REV OSV query at 11:49 UTC — and grants no clearance after 11:49 UTC. Every later code-bearing acceptance re-proves A1 at its own exact revision and time. If a later authorised scan finds an applicable critical or high advisory, or an untriaged material warning, the R2 advisory hold applies to every dependent code-bearing order until a separately authorised remediation order closes. **Evidence recording standard (r5, REV notes N1 and N2).** Every future Actor-operated verification order persists the raw log and the verbatim command transcript of each Actor-operated execution (container, native host or dispatched workflow) as durable retrievable evidence pinned by an exact SHA or durable path in the report — a reference to a workflow script alone is not sufficient; scratch copies are removed under G05 only after the durable record exists. An advisory result is stated as the raw query count and the count still applicable after affected-range triage, with the query time, never as a bare zero. Host results are reported per host as steps succeeded and steps skipped as host-inapplicable, with no aggregate "non-success zero" wording.

**Operational verification routes (standing, 18 Dec 2026; validated in M1-01 and in force for every authorised Actor-operated verification order).** (1) *Free CI `verify` route:* an authorised EX may execute the existing unchanged `rust-verify` workflow by `workflow_dispatch` on `solo-wo-118-avif-v4-r01` at the exact approved baseline `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (workflow blob `8933fb2f1e0363962b62d49339e501428059439a`), after validating the ref tip, workflow permissions and behaviour, runner cost and side effects and recording that validation: `permissions: contents: read`, no secrets, no write-capable, deployment, environment or release step, pinned checkout action, no `continue-on-error`, standard free public GitHub-hosted `ubuntu-24.04` and `windows-2025` runners only (job timeout 45 minutes), no paid/larger runner. The dispatch runs the two-host `verify` job at the exact head SHA (Windows MSVC target including the five privilege-dependent tests and the 12-run N102 repeat, and the complete Linux verification including Ubuntu-only steps). The event-conditioned `avif-reference-oracle` job is not run by `workflow_dispatch` (its condition requires a `push` to the baseline branch); no baseline push, workflow or trigger edit, PR-for-CI or paid processing is authorised. (2) *AVIF oracle route:* the pinned independent oracle must be executed natively by EX at the exact baseline revision in an Actor-operated clean Ubuntu 24.04 Linux environment with the exact pinned reference toolchain from `crates/solo-cli/tests/fixtures/avif/reference-goldens.json` (`state: pinned`): `libavif-bin=1.0.4-1ubuntu3`, `libdav1d=1.4.1-1build1`, `python3-pil=10.2.0-1ubuntu1.5`, Python 3.12.3 and `avifdec` sha256 `845c02f6194140824189018c87d4fff400655070615466f6610f3904ba4cc096`, following the baseline workflow oracle measurement sequence (`avifdec --codec dav1d` Y4M planes, Pillow RGBA, mutation checks and the associated-alpha referee) and verifying the results against the pinned goldens. The recorded evidence includes host/OS/kernel and environment identity (for example a clean container image digest or native host), package versions, tool digests, commands, exit codes, actual results and cleanup. If the exact pins or measurements cannot be obtained, EX stops and routes to EP/MCA for a separately reviewed bounded verification-infrastructure order; no tool substitution, golden/oracle edit or evidence waiver. (3) *Owner role:* the Owner is not responsible for operating CI, providing verification hosts, running tests or collecting oracle evidence. (4) *Evidence retention (r5, REV note N2):* every authorised Actor-operated verification order persists the raw log and the verbatim command transcript of each Actor-operated execution (package installation, the oracle script sequence, or the dispatched run's job logs) as durable retrievable evidence, pinned by an exact SHA or durable path in the report; a record that refers only to the pinned workflow scripts is no longer sufficient.

**Advisory hold (REV R2).** An unremediated applicable critical or high advisory, or an untriaged material warning, found at M1-01 holds the authorisation of every dependent code-bearing order until a separately authorised remediation order closes. The hold applies to all dependent code-bearing orders, not only to J1.

**Write-scope discipline.** Each EX order writes only its listed modules and new, uniquely named test files, in one candidate branch. Shared harness files are not edited by parallel orders; where an order must touch another module, it is listed as a join/dependent step or routed back to EP. **Crate roots (REV R5b):** every `crates/*/src/lib.rs` (and the binary module declarations in `crates/solo-cli/src/main.rs`) is a shared file. Every order that adds a module file must declare it there, and only one module-adding order may be open at a time; module-adding orders are therefore serialised in the order register (§4.1) and §4.3, and each performs its own crate-root registration edit only after its serialisation predecessor is accepted, integrated and closed. Parallel sets that add no module files (evidence-only orders, decision gates and joins) remain parallel. Inward-only crate boundaries, `#![forbid(unsafe_code)]` in inner crates, the single registry/render authority, the single generated contract/schema/registry authority, and the 22-module closed catalogue remain binding. Any new material dependency requires the applicable conditional D-DEP approval (§4.6) before the manifest changes.

**Allocations.** The Owner standing workspace rule applies (`.docs/project.md`, 17 Dec 2026): Foundation Solo has one established permanent private project root, supplied only in private dispatch, authorised for every local Actor across assignments, roles, streams and sessions. EP assigns unique operational aliases, candidate refs and report slots within ordinary assignment authority; receiving Actors validate the actual root, repository, status, exclusivity and assignment at entry. Local Actor runs are scheduled serially in that root; no additional clone, worktree or alternate root is created to manufacture concurrency, and the private root never appears in repository records. Report slots follow `.docs/reports/<stream>/<role>-<order>/execution-report.md` for per-stream runs, with the canonical `.docs/execution-report.md` for a single non-overlapping local run such as the S10 closure. Stream state lives in `.docs/state/streams/<stream>.yaml`; `record_revision` increments once per replacement; a submission records the candidate SHA once known (never predicted inside the same commit).

**Burn-down and change control (G11).** Delete a completed order only after independent closure; repair still-needed dependency rows to reachable exact SHA, path and gate; retire consumed assignments, reports, handoffs and states after verified evidence. No completed checklist or live archive. Scope or architecture change routes to MCA; reserved decisions route to Owner; EP re-plans decomposition on recorded resolution.

## 2. Accepted evidence and observed baseline state

### 2.1 Preserved accepted evidence (not re-opened)

| Evidence | Pin | Scope preserved |
|---|---|---|
| R119 acceptance | `f936b1adbe62bb5fb223c43418327857b56cf73a` | Last independently accepted R119 state; preserved unchanged. |
| Accepting REV report | `16a628e5da1e595f4829737cb91f93bbba36a01c:.docs/reports/MIG-03A-rev.md` | Independent acceptance of the bounded test-only MIG-03A increment (private provenance; non-root reserved-coordinate collision). |
| MIG-03A increment | `70624006f402aaab38773d6bfad72769fb3575bd` (branch `solo-wo-118-avif-v4-r01`, unmerged) | Accepted test-only evidence; not a release or promotion. |
| Approved development baseline | `solo-wo-118-avif-v4-r01@9a5a38be61f8f9e0bcf7045ee32babf52f00422e` | Owner-selected development baseline (candidate parent `70624006...`); baseline selection is not promotion, integration or implementation authority. |
| Accepted history ledger | `9a5a38be61f8f9e0bcf7045ee32babf52f00422e:.documents/plan/history/accepted.md` | 126-entry accepted ledger through R119, with stated bounded scopes and limitations; read as evidence, not re-adjudicated. |
| Prior accepted roadmap | `fa7a4188de69e052dc1cb8f3fab289306226e0bf:.documents/WIP/plan-roadmap.md` | Technical obligations only; legacy workflow is not operational authority. |
| A1 technical criteria | `fa7a4188de69e052dc1cb8f3fab289306226e0bf:.documents/SOP/sop-architect.md` §7B | Permanent engineering-quality acceptance criteria. |
| M1-01 acceptance (evidence-only) | `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` | Independent REV decision M1-01-REV-02 r1 on the EX continuation submission: ACCEPT at verification revision `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` within the recorded evidence limits; AC1 to AC7 met, AC8 compliance confirmed, G1 remedied prospectively; no product, pin, workflow, baseline, integration or release change; closure obligations C1 to C3 carried in r5. Evidence-only, no candidate branch. |
| M1-01 EX continuation evidence | `b74c429d152ac5d24f2773a63585be600d2853c6:.docs/reports/S11/ex-m1-01/execution-report.md` | Two-host `verify` run `50259965990` (`workflow_dispatch`, head `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`; `verify (ubuntu-24.04)` job `155015906548` and `verify (windows-2025)` job `155015906144`; 52 test targets, 971 passed Linux and 972 Windows, 0 failed, 0 ignored); pinned AVIF oracle values equal to the pinned goldens; `cargo-deny 0.20.2` at RustSec DB `79da0be5562ad9d0ef2455b2ec0144c376375db4` (08:47 to 08:48 UTC); REV OSV check 2026-12-18T11:49Z with 0 applicable advisories after affected-range triage; currency evidence for twelve components (findings F1 to F6). Time-limited security statement. |
| M1-01 preserved attempt-1 evidence | `8857a0afc74c7fd3b758f20bf5bcba4efbef8787:.docs/reports/S11/ex-m1-01/execution-report.md` and `70bd409b652c55a74b1ff9037bf24310f41ca93b:.docs/reports/S11/rev-m1-01/execution-report.md` | Attempt 1 held (not failed) with findings G1, P1, P2, O1, O2; preserved unchanged and not reopened. |

### 2.2 Observed baseline implementation at `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`

Observed directly from the baseline tree, `Cargo.lock` and `crates/solo-cli/src/main.rs` (Git object store; no build or test run):

- **Workspace:** four inward-only crates (`solo-domain`, `solo-application`, `solo-adapters`, `solo-cli`), Rust 2024, `rustc 1.99.1`, 104 locked packages. Locked relevant pins include `serde =1.0.230`, `serde_json =1.0.157`, `image =0.25.10`, `gif =0.14.2`, `quick-xml =0.42.0`, `svgtypes =0.16.1`, `oxideav-avif =0.0.18`, the ICU4X 2.4.0 family, `idna =1.1.0`, `idna_adapter =1.2.2`, `comrak =0.56.0`, `rustix =1.1.6` (Linux), `windows-sys =0.61.2` (Windows), `syn =3.0.9` (dev/check). **Absent:** `axum`, `tokio`, `maud`, `jsonschema`, `schemars`, `proptest`, any Node/browser test toolchain, `contracts/`, `browser/`, authored `content/`.
- **CLI:** public path is the bootstrap preflight only, plus reserved internal probes (media-host limit probe, confined image/AVIF/GIF workers, N102 environment parent). Exit codes 0/2/1 (probe-specific statuses are internal). No `validate`, `seal`, `activate`, `preview`, `serve` or export command exists yet.
- **solo-adapters implemented seams** (line-count observed): `publication_artefact` (stored v4 artefact/store/reload, typed response), `publication_manifest` (strict duplicate-aware v1/v2 manifest parser), `manifest_site_addressing` / `manifest_site_snapshot` / `manifest_route_ledger` / `manifest_route_visibility_policy` / `manifest_visibility_bridge`, `manifest_request_resolution` (pure transport-neutral resolver), `manifest_property_bridge`, `property_resolution`, `source_body_preflight` (strict bounded inert JSON root and Markdown preflight), `markdown_profile` (Comrak AST safe renderer), `source_read` / `source_read_native` (confined Linux `openat2` / Windows `NtCreateFile`), `source_set_candidate` / `source_set_staging`, `candidate_seal`, `entity_acquisition` (two-pass retained observation), `platform_asset_catalogue` / `platform_asset_read`, `governed_graphic_delivery`, `graphic_image_inspection` / `graphic_gif_inspection` / `graphic_svg_inspection` / `graphic_avif_inspection`, `media_worker_host` / `media_worker_host_native` / `media_worker_protocol`, `page_projection` / `page_delivery_preparation` (minimal Markdown/qualified Page projection; JSON rendering explicitly refused), `manifest_unicode_route_literals`, `manifest_route_bidi*`, `manifest_route_confusable*`.
- **solo-application implemented seams:** bootstrap preflight, source read port/use case, property resolution, platform asset catalogue/read, platform graphic baseline, graphic asset inventory/read, graphic delivery preparation, graphic image inspection, graphic visibility preflight, media worker.
- **Tests and fixtures:** 30+ integration test targets (including `governed_v2_package.rs`, `media_worker_host_smoke.rs`, `host_conformance.rs`, `site_addressing.rs`, `request_resolution.rs`, `route_ledger.rs`, `markdown_conformance.rs`, `unicode_conformance.rs`, `bidi_conformance.rs`, `confusables.rs`, `publication_manifest.rs`) and pinned corpora under `crates/solo-adapters/tests/data/` (Unicode 18, IDNA, CommonMark 0.31.2, admitted GFM 0.29, confusables). Existing workflow `rust-verify` (push on `main` and `solo-wo-118-avif-v4-r01`; PR to `main`; nightly schedule; dispatch) enforces format, strict clippy, workspace tests, pinned cargo-deny, architecture checker and refusal self-test, media/AVIF/GIF/SVG gates, N102 canaries, release build and reproducible-rebuild comparison.

### 2.3 Remaining product surface (bounded to what is absent)

Not implemented at the baseline: the public `validate`/`seal`/`activate`/`preview`/`export` product commands and authored starter path; the complete JSON body/node/props/presentation grammar, 22-module registry, generated closed schemas and complete Draft 2020-12 validator; any renderer for the 22 modules (Maud/HTML pre-render, browser enhancement wire and TS controllers); design tokens, responsive shell, navigation, preferences, dictionaries, RTL and starter presentation; public discovery outputs (canonical/alternate/sitemap/robots/hreflang/x-default/structured data/social previews); contact form, delivery port, replay/rate protection and integrations; portable installation, activation/upgrade/rollback/recovery and Uno migration; browser/accessibility/performance/security assurance artefacts, documentation, release manifest/SBOM and release. `page_projection` refuses JSON bodies; no Axum/Tokio/Maud or schema-engine package is in the lockfile; the store is not atomic across the whole filesystem tree; no static-host conformance or provider deployment exists or is claimed.

## 3. Requirement and evidence trace

### 3.1 Canonical requirement sources

- **R00.A–R00.C / R00.D (product, addressing, properties, publication):** `.documents/Architecture/ARCHITECTURE.md` (T31.0, `eca36d0a...`) §1–§5, §6.2A–§6.2N (`O01–O12`, `P01–P14`), §6.3 (`V01–V28`), §6.4 (`D01–D12`), §6.5 (requirement matrix and remaining obligations). Current amendments: `.documents/architecture.md` and `.documents/site-addressing.md` at `84b346aef8647a5c295834d36087c552bf49b36e` (Site contract supersedes the earlier single-base grammar).
- **R00.E (toolchain and executable proof):** same charter §6A.1–§6A.16 (`E01–E10`, `C1–C4`).
- **R00.F (contact and integrations):** same charter §6B.1–§6B.12 (`F01–F17`; documentary contract accepted and administratively closed; implementation belongs to M4-03/M4-04).
- **R00.G (lifecycle, release, nonfunctional):** same charter §6C.1–§6C.9 (`RG01–RG11`, `D1–D5`, §6C.8).
- **A1 engineering criteria:** `fa7a4188...:.documents/SOP/sop-architect.md` §7B (technical portion only).
- **Legacy remaining-work ledger:** `9a5a38be...:.documents/plan/delivery-plan.md` (R03–R13 residual summary) and `fa7a4188...:.documents/plan/delivery-plan.md`, `.../plan-roadmap.md`, `.../About/FOUNDATION-SOLO.md` (technical detail, not workflow).
- **Approved architecture amendments and active plans:** `.docs/project.md`, `.docs/architecture.md`, `.docs/plan.md`, this Execution Plan.

No parallel requirements ledger is created. The charter literals remain the single source; this plan maps them to accountable remaining orders.

### 3.2 Legacy plan reconciliation (no requirement dropped)

| Legacy row | Subject | Remaining owner order(s) |
|---|---|---|
| P01 | Planning and readiness | Closed: independent REV readiness acceptance `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md` (no remaining owner order) |
| P02 | Physical mapping/no-overwrite; independent candidate framing | M1-02 |
| P03 | Platform catalogue/source/root; revision/root/pin; exact approved catalogue/no refs | M1-03 |
| P04 | Entity namespace/body mutation/presence; acquisition cause/counters/lookup; native descendants/residue | M1-04, M1-09 |
| P05 | Parser hygiene; typed public locations; pure CommonMark/admitted GFM C1 | M1-05, M3-01 |
| P06 | Governed media/graphic delivery and public projection | M1-06 |
| P07 | Strict JSON/Markdown selection, schema assistance, diagnostics, safe links, preview | M2-01, M3-01, M3-04 |
| P08 | 22 modules, trusted extension lifecycle, Uno 17-family benchmark | M3-01, M3-02, M4-02, M4-03, M4-04, J4 |
| P09 | Tokens/shell/branding/navigation/theme/dictionaries/RTL/accessibility/starter | M3-03 |
| P10 | Discovery/SEO/canonical/alternate/sitemap/robots/structured data/social previews | M1-07, M4-01 |
| P11 | Owned media, derivatives, captions, consent-gated video, galleries | M4-02, M4-04 |
| P12 | Public facts, safe links/mailto, SIMPLE contact, replay protection, optional providers | M4-03 |
| P13 | Portable install, activation, upgrade/rollback/recovery, Uno migration | M5-01, M5-02, M5-03 |
| P14 | Docs and browser/a11y/performance/security/licensing/distribution evidence | M6-01, M6-02, M6-03, M6-04, J6 |
| P15 | Independent acceptance and release decision | M7-01, M7-02, M7-03, M7-04 |
| New | Baseline re-proof, address space, N102, host matrix, early vertical slice, decision gates, joins | M1-07, M1-08, M1-09, M2-01..03, D-Video, D-Release, J1–J6 |

### 3.3 `D01–D12` decision trace

| Decision | Governing cases | Accepted at baseline (not re-opened) | Remaining owner order(s) |
|---|---|---|---|
| D01 sole manifest authority; encoding/version refusal | P01, P12 | Strict v1/v2 manifest parser and tests (`publication_manifest`) | M1-02, M2-01, M3-01, M5-01 |
| D02 nested EFS, IDs, qualified references | V01–V03, P02 | Entity/EFS identity and graph seams (`solo-domain`, manifest) | M1-04, M3-01 |
| D03 two explicit candidates, JSON-first, invalid refuses | V04–V06, P03, P04 | Source selection, candidate/staging, inert body preflight | M1-05, M3-01, M3-04 |
| D04 JSON/Markdown authoring responsibilities | V07, P08 | Markdown safe renderer and raw-HTML refusal | M1-05, M3-01, M3-02 |
| D05 mainstream Markdown + versioned JSON modules | V08, V09, V27, P08, P09 | Markdown profile, corpora present (bounded C1) | M1-05, M3-01, M3-02, M3-03, M4-02, M4-03, M4-04 |
| D06 visibility authority and unlisted scope | V10, P10, P11 | Representation visibility ledger and bridge/policy | M1-07, M2-02, M4-01 |
| D07 base, Site locale, entry and representation routes | V11–V15, P10 | Site addressing, snapshot, route ledger, pure resolver | M1-07, M2-02, M3-03, M4-01 |
| D08 governed property registry and exposure | V16, V17, P05 | Property registry/resolution (domain + adapter) | M1-04, M1-06, M3-01 |
| D09 structured location facts and `extend` | V18, V19, P06 | Property/location validation partial; private provenance accepted | M1-04, M1-06, M4-01 |
| D10 graphic roles and typed asset sources | V20, V21, P07 | governed_graphic_delivery, platform assets, inspection | M1-03, M1-06, M4-02 |
| D11 safe locators, links and resource separation | V22, V23, P07, P11 | Source confinement, Markdown link/raw-HTML gates, route bidi/confusables | M1-05, M3-02, M4-01, M4-03 |
| D12 validation, compatibility and migration | V24–V26, P12 | Four-crate inward architecture and checker | M3-01, M3-02, M5-01, M5-02, M5-03 |

### 3.4 `O01–O12` physical-profile gate trace

| Gate | Normative anchor | Verifying cases | Remaining owner order(s) |
|---|---|---|---|
| O01 files, schema identities, encoding, resource limits | §6.2A | P01, P12 | M1-02, M2-01, M3-01, M5-01 |
| O02 manifest grammar, EFS identity, publication and source declarations | §6.2B | P02, P13 | M1-04, M3-01 |
| O03 portable sources, asset paths, snapshots, collision safety | §6.2C | P04, P07 | M1-03, M1-04, M1-05 |
| O04 versioned Markdown, HTML policy, headings, anchors, author links | §6.2D | P08 | M1-05, M3-02 |
| O05 JSON body grammar, module envelopes, installed catalogue | §6.2E | P09, P13 | M3-01, M3-02, M4-02, M4-03, M4-04 |
| O06 module trust, installation, contract pinning, upgrade | §6.2F | P09, P12 | M3-01, M3-02, M5-01 |
| O07 governed property catalogue, envelopes, exposure, provenance | §6.2G | P05 | M1-04, M1-06, M3-01 |
| O08 location facts, identity, `add`/`extend`, safe geometry | §6.2H | P06 | M1-04, M1-06, M4-01 |
| O09 graphic roles, asset source grammar, formats, platform library | §6.2I | P07 | M1-03, M1-06, M4-02 |
| O10 base addresses, routes, locale, Unicode, links, discovery | §6.2J | P10, P11 | M1-05, M1-07, M2-02, M4-01 |
| O11 validation ordering, compatibility, diagnostics, snapshots, migration | §6.2K | P12 | M2-01, M3-01, M3-04, M5-01, M5-02 |
| O12 traceability and R00.D specification completeness | §6.2L | P14 | M6-03, J6 |

### 3.5 `P01–P14` physical-profile ledger trace

| Case | Remaining owner order(s) and evidence state |
|---|---|
| P01 | M2-01, M3-01 (strict parser accepted; CLI/complete v2 binding pending) |
| P02 | M1-04, M3-01 |
| P03 | M1-05, M3-01 (JSON-first selection accepted) |
| P04 | M1-04, M1-09 (collision tests accepted; native evidence matrix pending) |
| P05 | M1-06, M3-01 (property resolution accepted; governed public projection pending) |
| P06 | M1-04, M1-06, M4-01 |
| P07 | M1-03, M1-06, M4-02 (inspection/platform baseline accepted) |
| P08 | M1-05, M3-02 |
| P09 | M3-01 (all 22 contracts/defaults/schema), M3-02 (17 core), M4-02 (4 media), M4-03 (contact), M4-04 (consent-gated external variant after D-Video), J4 |
| P10 | M1-05, M1-07, M2-02 |
| P11 | M1-07, M4-01, M4-03 |
| P12 | M1-02, M2-02, M3-01, M5-01 |
| P13 | M2-01, M3-03, M4-01, J4, M5-03 |
| P14 | M6-03, J6 |

### 3.6 `V01–V28` conceptual contract-case trace

Accepted history already covers part of V01–V03, V04–V06, V16–V17, V20–V22, V23 (Markdown link gate) and V25–V26 (architecture checker) at bounded scope; the row states the remaining accountable order(s). Cases remain documentary specifications until executed at an authorised code-bearing revision.

| Case | Remaining owner order(s) |
|---|---|
| V01–V02 (one Entity; scoped IDs) | M1-04 |
| V03 (full-locale identity, bare-language refusal) | M1-04, M1-07, M3-03 |
| V04–V06 (candidate declarations, JSON-first, no duplicate claims) | M1-05 (JSON grammar), M3-01; accepted selection preserved |
| V07–V08 (common semantics; safe Markdown subset) | M1-05, M3-02 |
| V09 (module compatibility, unknown inputs, excluded forms) | M3-01, M3-02, M4-02, M4-03, M4-04 |
| V10 (visibility matrix, unlisted noindex/discovery) | M1-07, M2-02, M4-01 |
| V11 (base composition/prefix once, alias not identity) | M1-07, M2-02 |
| V12–V13 (locale selection, entry, no cross-Site fallback) | M1-07, M2-02, M3-03 |
| V14–V15 (route case, NFC/decoding, collisions) | M1-05, M1-07 |
| V16–V17 (property semantics, provenance, suppression, no leak) | M3-01 (presentation props); M1-06 (public projection); accepted property core |
| V18–V19 (location `add`/`extend`, no routing authority) | M1-04, M1-06, M4-01 |
| V20–V21 (graphic collision/namespace, direct media refs) | M1-06, M4-02 |
| V22–V23 (safe paths, link schemes, base prefix once) | M1-05, M3-02, M4-03 |
| V24 (unknown schema/module refusal, compatibility) | M3-01, M5-02 |
| V25 (whole-graph all-or-nothing publication) | M2-02, M5-01 |
| V26 (strict hexagon and validated ports) | accepted architecture checker; M3-02 wire, M4-03 delivery port |
| V27 (seven Owner design-reference associations retained) | M3-03, M6-04 |
| V28 (consistency with R00.A–C and Product Definition) | M6-03, M7-01 |

### 3.7 `E01–E10` and `C1–C4` toolchain and proof trace

| Item | Remaining owner order(s) / proof timing |
|---|---|
| E01 architectural shape, package/version plan, supply chain | D-DEP-01..05 (conditional package approvals) and M6-01 (integrated A1 supply-chain assurance, which re-proves A1 at its own revision and time — the accepted M1-01 evidence at `708c7f36...` is time-limited to 18 Dec 2026 and is not carried forward as clearance); accepted R01.A foundation and C3 skeleton |
| E02 / C3 package boundaries, owned ports, composition root | accepted architecture checker and inward skeletons; port completion across M2-01..03, M3-01/02, M4-03, M5-01; browser wire M3-02, J3/J4; integrated C3 re-verification at M6-01 (J6 combined) |
| E03 / E04 / C1 strict parse, Draft 2020-12, semantic validation | M1-05 (inert preflight/JSON structure), M3-01 (complete JSON Schema/registry/closed props), J3/J4 |
| E05 / C1 Unicode 18, locale, URL/IDNA, route oracle | M1-05 (residual C1 corpus/URL/UTS #39 proofs), M1-07 (route oracle); accepted corpora preserved |
| E06 / C2 confinement, bounded media, sealed artefact | accepted source/media confinement; residuals M1-02/03/04/06, M2-01..03, M4-02 |
| E07 / C1 Markdown profile and safe rendering | M1-05 (C1), M3-02 (module prose rendering) |
| E08 / C4 22 modules rendering and behaviour | M3-01 (contracts), M3-02 (17 core), M4-02 (4 media), M4-03 (contact), M4-04 (approved external variant), J4 (complete ledger) |
| E09 / C1–C4 test architecture, coverage, honest status | every order; closure: C1 M1-05 + M3-01 + J3/J4; C2 M2-02/03 + J2 + M5-01/M5-03 + J5; C3 M3-02 + J3/J4; C4 J4 + J6; M6-03 traceability |
| E10 command contracts, generated truth, CI | M2-01 (validate/seal), M2-02 (activate/preview), M3-04 (diagnostics/preview equivalence), M5-01 (lifecycle commands), M6-04 (documentation) |
| C1 | NOT PASS until M1-05 and M3-01 evidence at an authorised exact revision; final closure J4 |
| C2 | Applicable slice J2 (local loopback preview); full supported-mode matrix and honest unsupported refusals at M2-03, M5-01/M5-03, J5; no provider claim without actual proof |
| C3 | Skeleton accepted; browser wire/TS parity at M3-02, J3/J4 (alias/re-export/dynamic negative fixtures); integrated C3 architecture verification at M6-01 (J6 combined) |
| C4 | M3-01 contracts, M3-02/M4-02/M4-03/M4-04 renderers, complete 22-module positive/negative/deliberate-guard-removal ledger at J4, re-verified at J6 |

### 3.8 `F01–F17` contact and integration proof trace (all currently NOT RUN)

All rows are owned by M4-03, with shared contract/validation and architecture ownership as noted; none may be reported PASS before exact-revision evidence.

| Case | Owner order(s) |
|---|---|
| F01 closed wire envelope | M4-03 |
| F02 normalization/limits | M4-03 |
| F03 media type and 16 KiB ceilings | M4-03 |
| F04 module registration/minimal props/refusals | M3-01 (contract/validator), M4-03 (renderer) |
| F05 two-node refusal, no alternate enablement | M3-01, M4-03 |
| F06 localized label/notice/feedback constraints | M3-01, M4-03 |
| F07 notice link rules | M4-03 |
| F08 outcome ownership | M4-03 |
| F09 `accepted_for_delivery` only from a real adapter | M4-03 |
| F10 private recipient isolation | M4-03, M1-06 |
| F11 unavailable/not_configured truthfulness | M4-03 |
| F12 rate policy and forged-header resistance | M4-03 |
| F13 token replay/expiry/atomic dedup | M4-03 |
| F14 retention/no content persistence | M4-03 |
| F15 booking/maps links, analytics off | M4-03 |
| F16 accessibility and native no-JS POST | M4-03, M6-02 |
| F17 inward-only dependency proof | accepted checker + M4-03 regression + M6-01 |

### 3.9 `RG01–RG11` R00.G requirement trace

| Requirement | Remaining owner order(s) |
|---|---|
| RG01 guided install/preview/update/upgrade/recovery | M5-01, M5-03, M6-04 |
| RG02 immutable SemVer release, compatibility and provenance | M6-04, M7-03, M7-04 |
| RG03 portable Installation and verified delivery/mode capability | M2-03, M5-01, M5-03 |
| RG04 supported versions and 90-day previous-series window | D-Release (facts), M6-04 |
| RG05 security response targets and private disclosure | D-Release (facts), M6-01, M6-04 |
| RG06 WCAG 2.2 AA, AAA aspiration, module accessibility | M3-02, M3-03, M4-02, M4-03, M6-02 |
| RG07 Web Vitals and 200 KiB minimal starter budget | M3-03 (starter budget), M6-02 (lab/field honesty) |
| RG08 traceability, evidence integrity, independent acceptance | M6-03, J6, M7-01 |
| RG09 extensibility, core preservation, refusal of unknown additions | M3-02 (extension lifecycle), J4, M6-01 |
| RG10 verified attribution, licence/NOTICE, SBOM/inventory | D-Release (facts/tooling), M6-04, M7-03 |
| RG11 prior-seal retention and authored content recovery | M5-01, M5-03 |

### 3.10 The twenty-two registered `1.0.0` modules

| Modules | Contract/schema | Renderer/behaviour | Complete C4 ledger |
|---|---|---|---|
| `layout.stack`, `layout.grid`, `layout.bento`, `layout.layers`, `content.heading`, `content.prose`, `content.actions`, `content.hero`, `design.watermark`, `design.motion`, `interaction.tabs`, `interaction.accordion`, `interaction.modal`, `content.stats`, `content.testimonials`, `content.pricing`, `content.timeline` (17 non-media/non-contact) | M3-01 | M3-02 | J4 |
| `media.image`, `media.video`, `media.gallery`, `media.carousel` (4 owned-media) | M3-01 | M4-02 | J4 |
| `interaction.contact` (1 SIMPLE contact) | M3-01 (contract), M4-03 (F-contract behaviour) | M4-03 | J4 |
| External video variant inside `media.video` (not a new module ID; no registry change before approval) | D-Video, then M4-04 | M4-04 | J4 after approval |

`J4` completes the module-to-port/validator/positive/negative/deliberate-guard-removal ledger (§6A.12–14); no order may claim all 22 rendered or C4 complete before J4.

### 3.11 `R03–R13` legacy outcome trace

R03 residuals → M1-02, M1-03, M1-04, M1-05, M1-06, M1-09; R04.A–C → M1-05, M1-07, J1; R04.D → M2-01, M2-02, M2-03, J2; R05 → M3-01, M3-04; R06 → M3-02, M3-03, J4; R07 → M1-07, M4-01, M4-02, M4-04; R08–R09 → M4-03; R10 → M5-01, M5-02, M5-03, J5; R11 → M6-01, M6-02, M6-03; R12 → M6-04, J6, M7-01; R13 → M7-02, M7-03, M7-04. R00.D → the D/O/V/P tables above; R00.E → the E/C table; R00.F → the F table and M4-03/M4-04; R00.G → the RG table and M5/M6/M7.

### 3.12 Completeness statement

Every legacy P01–P15 row, every `D01–D12`, `O01–O12`, `V01–V28`, `P01–P14`, `E01–E10`, `C1–C4`, `F01–F17`, `RG01–RG11`, every one of the 22 module IDs and every R03–R13 residual has exactly one accountable remaining owner or an explicitly recorded accepted state. No requirement is duplicated as a second authority, and no accepted work is reopened. Documented refusals and negative cases are part of each order's acceptance, not optional extras.

## 4. Remaining work-order DAG (39 remaining orders, streams S12–S50; closed M0-02 and M1-01 steps removed under G11)

### 4.1 Order register

`Pred` lists the exact predecessor gates; the closed M0-02 and M1-01 steps are removed under G11 and replaced by their exact reachable acceptance decisions. `Status` is the current position at revision r6: M1-01 is accepted at `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` and its closure is confirmed at `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`; the consumed M1-01 records and the S11 state are retired under G11 (§4.5); D-PIN-01 (S50) is the authorised MCA decision at record_revision 3 with the currency findings routed as input and no disposition recorded; **no EX order is authorised**; M1-09 (r3 draft) and M1-08 (r3 draft) remain unauthorised drafts; the planned serial order is M1-09 then M1-08, subject to separate readiness confirmation, advisory holds and prerequisites.

| Order | Stream | Class / route | Pred | Status |
|---|---|---|---|---|
| D-PIN-01 Baseline pin-authority gap disposition (rustix, gif, quick-xml, svgtypes, oxideav-avif vs libdav1d, libc) | S50 | Decision / MCA→EP | REV decision `70bd409b652c55a74b1ff9037bf24310f41ca93b:.docs/reports/S11/rev-m1-01/execution-report.md`; accepted M1-01 currency findings F1 to F6 routed as input `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` | **authorised** (D-PIN-01-MCA-01 r3 at r6, r2 preserved at `ed001505b50d6dc06785361b5b80f695dc601028:.docs/assignments/D-PIN-01-MCA-01.md`; the earlier r1 is cited as `M1-01-MCA-01` in preserved records; S50 record_revision 3); no dependency or pin change authorised |
| M1-09 Native filesystem/host evidence matrix | S13 | Standard evidence / EX→REV | M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (M1-01 closed) | ready; draft r3 prepared at r6 (R1, R3 embedded; §1 evidence recording standard; closure confirmation pinned), **unauthorised** — needs readiness confirmation and a separate EX authorisation |
| M1-08 N102 Windows isolation-canary investigation | S12 | Spike / EX→REV | M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (M1-01 closed) | ready; draft r3 prepared at r6 (R1, R4 embedded; closure confirmation pinned), **unauthorised**; next serial order after M1-09 |
| M1-02 Physical mapping/no-overwrite, independent candidate framing | S14 | Standard / EX→REV | M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md`; M1-09 accepted, integrated and closed | pending |
| M1-03 Platform catalogue/source/root, revision/root/pin | S15 | Standard / EX→REV | M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` | pending |
| M1-04 Entity namespace/body/acquisition/native descendants | S16 | Standard / EX→REV | M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md`; M1-09 accepted, integrated and closed | pending |
| M1-05 Parser hygiene, typed public locations, Markdown, C1 residuals | S17 | Standard / EX→REV | M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md`; F2 disposition recorded (§4.8) | pending |
| M1-07 Site address-space, pure resolver/inventory evidence | S18 | Standard / EX→REV | M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` | pending |
| M1-06 Governed media/graphic delivery and public projection | S19 | Standard / EX→REV | M1-02, M1-03, M1-04, M1-05; F4 disposition or explicit re-affirmation recorded (§4.8) | pending |
| J1 Publication authority residual closure | S20 | Join / REV | M1-02..M1-09 (M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b` inherited) | pending |
| M2-01 Real CLI validate/seal path and minimal starter | S21 | Standard / EX→REV | J1; D-DEP-01 if Maud used | pending |
| M2-02 Trusted local identity, activate --artifact --expect, loopback preview | S22 | Standard / EX→REV | M2-01; D-DEP-02; D-DEP-04 | pending |
| M2-03 Static exact-route artifact/export capability and honesty | S23 | Standard / EX→REV | M2-01, M2-02 (crate-root serialisation) | pending |
| J2 Combined first usable local product slice | S24 | Join / REV | M2-02, M2-03 | pending |
| M3-01 Typed JSON grammar, 22 contracts, registry/validation, manifest v2 | S25 | Standard / EX→REV | J2; D-DEP-03 | pending |
| M3-02 17 non-media/non-contact module rendering and enhancement | S26 | Standard / EX→REV | M3-01; D-DEP-04 | pending |
| M3-03 Design system, shell, navigation, preferences, locale/RTL, starter | S27 | Standard / EX→REV | J2, M3-01, M3-02 (crate-root serialisation) | pending |
| M3-04 Safe author diagnostics, schema assistance, guided preview | S28 | Standard / EX→REV | M3-01, M3-03 | pending |
| J3 Combined authoring, core modules, generated contracts, presentation | S29 | Join / REV | M3-02, M3-03, M3-04 | pending |
| D-Video External-video grammar/version/privacy contract | S30 | Decision / MCA→Owner | REV decision `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md` | advanceable now (independent decision; no M1 prerequisite) |
| M4-01 Public-only discovery/SEO/public facts/typed locations | S31 | Standard / EX→REV | J3, M5-02 (crate-root serialisation) | pending |
| M4-02 Owned media module rendering (4 modules) | S32 | Standard / EX→REV | J3, M4-01 (crate-root serialisation); D-DEP-05 | pending |
| M4-04 Approved external-video grammar and consent-gated presentation | S33 | Standard / EX→REV | M4-03 (inherits M4-02), D-Video | pending |
| M4-03 interaction.contact form, delivery port, links, analytics off | S34 | Standard / EX→REV | J3, M4-02 (crate-root serialisation) | pending |
| J4 All 22 modules combined, complete C4 ledger | S35 | Join / REV | M4-01, M4-02, M4-03, M4-04 | pending |
| M5-01 Portable release payload, activation, upgrade/rollback/recovery | S36 | Standard / EX→REV | J2, M3-04 (crate-root serialisation) | pending |
| M5-02 Explicit Uno-to-Solo migration | S37 | Standard / EX→REV | J3, M5-01 (crate-root serialisation) | pending |
| M5-03 Clean-room lifecycle/transfer/migration drill | S38 | Standard / EX→REV | M5-01, M5-02, J4 | pending |
| J5 Lifecycle/portability/migration closure | S39 | Join / REV | M5-03 | pending |
| D-Release Factual release prerequisites and tooling designation | S40 | Decision / Owner→MCA | REV decision `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md` | advanceable now (independent decision; no M1 prerequisite) |
| M6-01 Integrated A1 security and supply-chain assurance | S41 | Standard / EX→REV | J5; F1 archived-`svgtypes` disposition recorded no later than this authorisation (§4.8) | pending |
| M6-02 Integrated WCAG 2.2 AA, browser and performance assurance | S42 | Standard / EX→REV | J5 | pending |
| M6-03 Resilience, stress and exact traceability | S43 | Standard / EX→REV | J5 | pending |
| M6-04 First-adopter documentation and distribution composition | S44 | Standard / EX→REV | J5, D-Release | pending |
| J6 Integrated exact-candidate assurance and artifact readiness | S45 | Join / REV→AUD | M6-01..M6-04 | pending |
| M7-01 Independent exact-candidate and artifact acceptance | S46 | Standard acceptance / REV→AUD | J6 | pending |
| M7-02 Owner release authorisation | S47 | Reserved decision / Owner | M7-01 | pending |
| M7-03 Publish exactly authorised immutable release | S48 | Standard release / EX→REV | M7-02 | pending |
| M7-04 Independent retrieval/install verification, Owner closure, G11 | S49 | Verification+closure / REV→AUD/Owner | M7-03 | pending |

### 4.2 Bounded order definitions

Common controls for every EX order below: the single established permanent project root applies to every local Actor under the Owner standing workspace rule; EP allocates a unique operational alias, candidate ref and report slot per order, and EX validates the actual root, status, exclusivity and slot at entry (no repeated Owner workspace request; no additional clone or worktree; serial local schedule). The report slot is `.docs/reports/<stream>/ex-<order>/execution-report.md`; the allocated candidate branch name is `solo-wo-<order>-r<attempt>` (created only on authorisation; evidence-only orders with no code delta record this explicitly); the base is the current authorised integrated technical revision (initially `9a5a38be61f8f9e0bcf7045ee32babf52f00422e`); the target ref, expected tip and integration scope are recorded only in the separate integration authorisation after acceptance. Every code-bearing order runs the standard gates in §1 at its exact candidate revision and records evidence; no order may edit another order's write scope. Crate roots (`crates/*/src/lib.rs`; binary module declarations in `crates/solo-cli/src/main.rs`) are shared: an order that adds module files edits its crate root only as the sole module-adding order at that point, after its serialisation predecessor in the §4.3 chain is closed. Model route for every EX order is the default Ollama Cloud workhorse unless stated; REV review is independent (different family for high-risk orders).

#### D-PIN-01 — Baseline pin-authority gap disposition (S50, Decision, MCA→EP)
- **Pred:** REV decision `70bd409b652c55a74b1ff9037bf24310f41ca93b:.docs/reports/S11/rev-m1-01/execution-report.md` (AC3 enumeration and six stated gaps) and EX submission `8857a0afc74c7fd3b758f20bf5bcba4efbef8787:.docs/reports/S11/ex-m1-01/execution-report.md`; **authorised** by EP under M1-01-EP-01 r1 (assignment `.docs/assignments/D-PIN-01-MCA-01.md` r1 AUTHORISED; handoff `.docs/handoffs/HO-D-PIN-01-MCA-01.md`; S50 record_revision 1). **Re-commissioned at r5 under M1-01-EP-02 r1** with the accepted currency findings F1 to F6 as input (`.docs/assignments/D-PIN-01-MCA-01.md` r2 AUTHORISED; handoff `.docs/handoffs/HO-D-PIN-01-MCA-01.md` r2; S50 record_revision 2), F1 (`svgtypes` archived upstream) and F4 (`oxideav-avif` currency in the AVIF inspection path) flagged as the priority items. **Identifier reconciliation (r5):** the identifier `M1-01-MCA-01` used in earlier records (plan r4, S11 record_revision 5, the S50 record_revision 1 gate and the EX report) denotes this same order; `D-PIN-01-MCA-01` is the single identifier from r5 onward and the historical records are preserved unaltered. **Revised to r3 at r6:** the residual r1 references in the r2 dispatch text are corrected and the inputs updated to plan r6 and the exact retired-evidence SHAs, with scope, alias, S50 authority, actor and attempt unchanged (`.docs/assignments/D-PIN-01-MCA-01.md` r3 AUTHORISED; handoff `.docs/handoffs/HO-D-PIN-01-MCA-01.md` r3; S50 record_revision 3). The decision remains MCA's alone: EP routes evidence and records no disposition, and no dependency or pin change is authorised.
- **Scope:** bounded disposition of the six pin-authority gaps recorded at the approved baseline: `rustix =1.1.6` (commit `65656f111b4d8ef8012fc3d394a316193a54ad59`, no accepted-history version-change entry), `gif =0.14.2`, `quick-xml =0.42.0`, `svgtypes =0.16.1`, `oxideav-avif =0.0.18` versus the charter §6A.2 native `libdav1d` decoder row, and `libc =0.2.191`. For each gap MCA records whether existing accepted-history/charter authority supports the baseline pin or whether a bounded charter/ledger amendment or a separately authorised dependency remediation order is required; any proposed dependency change routes to the Owner-reserved D-DEP/Owner decision with fresh A1 evidence and is not authorised here. Do not reopen accepted work or change pins.
- **Write:** MCA decision record and S50 state only (direct-docs, GitHub-only; no local project inspection or edits, no technical execution). **Accept:** a recorded disposition for each of the six gaps with exact evidence, explicit authority or stated absence, route for any further decision, and confirmation that no manifest, lockfile, workflow or product change was made.

#### M1-08 — N102 Windows isolation-canary investigation (S12, Spike, EX→REV)
- **Pred:** independent REV readiness acceptance `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md` and accepted M1-01 evidence `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (M1-01 removed under G11 in r5); **not authorised** — the serial order after M1-09; an EX authorisation may be issued only after independent REV confirms this order's readiness and the authorised issuer issues the EX assignment and dispatch, and only after M1-09 closes; the M1-01 closure was independently confirmed at `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`. Draft `.docs/assignments/M1-08-EX.md` r3 (DRAFT — NOT AUTHORISED) carries the R1 route text per the standing Owner direction, the §1 evidence recording standard, the pinned closure confirmation and the corrected receiving-role line (REV note N5). **Base:** `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (diagnostic). **Operational allocation:** EX alias `solo-ex-m1-08`; stream S12; report slot `.docs/reports/S12/ex-m1-08/execution-report.md` (published on `seaop/communication` via local Git fast-forward); candidate branch `solo-wo-m1-08-r01` (created from the baseline only if pre-agreed test-only instrumentation is added; otherwise no code delta and the baseline is the verification revision); target-ref policy: no integration without separate authorisation; a Spike grants no implementation.
- **Scope:** bounded reproduction and instrumentation of the intermittent Windows N102 isolation-canary failure; run the documented repeat matrix; identify cause or explicit limits. No gate weakening, skipping or deterministic claim without evidence. Any production correction needs a separately authorised remediation order.
- **Write:** report/evidence only; **default no instrumentation**. Pre-agreed test-only instrumentation is limited to new, uniquely named test files under `crates/solo-cli/tests/` using the existing media-worker probe seam and `--nocapture` logging; no edit to `media_worker_host_smoke.rs`, no production source change, no gate or workflow change. Any other instrumentation needs prior EP/REV agreement.
- **R4 bounds (binding):** the documented repeat matrix is the six N102 canaries (`n102_01` to `n102_06`) once plus the 12 consecutive `n102_01` event-identity repeats; the investigation budget is at most four matrix repetitions (4 × (6 + 12) = 72 canary executions) or 60 minutes of canary execution time, whichever is reached first. **Stop rule:** stop at the first of — the failure reproduced at least three times with a consistent observable cause or bounded classification; budget exhausted; or a host/environment block; record every run count, timing and log (redacted) and escalate on unresolved cause rather than forcing a pass. **Host-load rule:** the repeat matrix must not run concurrently with another full workspace build and test load on the same host; if any concurrent host load occurs it must be recorded as an environmental factor with timestamps and commands.
- **Accept:** six canaries and the bounded repeat matrix at the exact revision with actual failures/successes and counts; cause or documented limits; budget and stop-rule evidence; if unresolved, REV/MCA disposition with evidence and resume gate; mandatory gate unchanged.
- **R1 evidence route where applicable:** any host/oracle result obtained through CI follows the standing R1 operational verification routes in §1 — an authorised EX may execute the unchanged free workflow by `workflow_dispatch` on the exact named ref after validating permissions, behaviour, runner cost and side effects, and use Actor-operated native hosts for oracle/host evidence; no workflow or trigger edit, baseline push or paid processing; record run IDs and job IDs with the exact SHA; if no route exists, stop and route to EP/MCA for a separately reviewed bounded verification-infrastructure order; the Owner is not responsible for operating tools.
- **Verify:** N102 Windows canary tests at the exact revision with counts, commands and logs recorded (redacted); standard gates only if test-only instrumentation is added.
- **Risks:** root cause may remain unresolved; the R4 budget/stop rule and escalation apply rather than forcing a pass; a Spike grants no implementation or promotion.

#### M1-09 — Native filesystem/host evidence matrix (S13, Standard evidence, EX→REV)
- **Pred:** independent REV readiness acceptance `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md` and accepted M1-01 evidence `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (M1-01 removed under G11 in r5); **not authorised** — the next serial EX order: the M1-01 closure was independently confirmed at `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`; an EX authorisation may be issued only after independent REV confirms this order's readiness and the authorised issuer issues the EX assignment and dispatch. Draft `.docs/assignments/M1-09-EX.md` r3 (DRAFT — NOT AUTHORISED) prepared at r6. **Base:** `9a5a38be61f8f9e0bcf7045ee32babf52f00422e` (evidence order). **Operational allocation:** EX alias `solo-ex-m1-09`; stream S13; report slot `.docs/reports/S13/ex-m1-09/execution-report.md` (published on `seaop/communication` via local Git fast-forward); candidate branch `solo-wo-m1-09-r01` from the baseline for new test files only; target-ref policy: integration only after separate authorisation; no production source change.
- **Scope:** map every mandatory native behaviour to actual host evidence: successful store adoption/reload versus asserted refusal (never conflated), Linux no-follow and `/proc`-descendant confinement, Windows reparse-point and native-handle behaviour, reflink/Btrfs only if claimed; record unsupported hosts and bounded negative cases. Evidence feeds M1-02, M1-04 and M5 orders.
- **Write:** report/evidence only; **R3 correction:** `crates/solo-adapters/tests/host_conformance.rs` is the pinned IDNA/WHATWG host-name conformance harness and is excluded from scope — do not edit it. Evidence is added only through new, uniquely named test files under `crates/solo-adapters/tests/`; no production source, existing harness or crate-root change.
- **Accept:** each mandatory native behaviour maps to an actual host and result or an explicit evidence gap; no claim from WSL/shared mount or host skips alone; asserted refusal is not counted as reload success.
- **R1 evidence route:** Linux and AVIF-oracle host results follow the standing R1 operational verification routes in §1 — an authorised EX may execute the unchanged free workflow by `workflow_dispatch` on the exact named ref after validating permissions, behaviour, runner cost and side effects, and use Actor-operated native Linux hosts/environments for host/oracle evidence; no workflow or trigger edit, baseline push or paid processing; record run IDs and job IDs with the exact SHA. If no lawful route is available, stop and route to EP/MCA for a separately reviewed bounded verification-infrastructure order; no evidence waiver and no Owner-operated tools.
- **Evidence recording (r5, binding):** persist the raw log and the verbatim command transcript of every Actor-operated execution (native host runs, package or toolchain installation, any dispatched workflow job logs) as durable retrievable evidence pinned by an exact SHA or durable path in the report (§1 recording standard); state advisory results as the raw query count and the count still applicable after affected-range triage with the query time; report steps per host as succeeded and skipped-as-host-inapplicable.
- **Verify:** host-specific commands on native Linux and Windows filesystems; record OS, filesystem and exact revision; standard gates at the candidate revision when new test files are added.
- **Risks:** capable hosts may be unavailable; gaps must be reported and remediated only under authorised orders; R1 route availability.

#### M1-02 — Physical mapping/no-overwrite and independent candidate framing (S14, Standard, EX→REV)
- **Pred:** M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (M1-01 closed); M1-09 accepted, integrated (as applicable) and closed.
- **Scope:** residual physical mapping/no-overwrite and independent candidate framing (preferred, nondefault and twin roots) on the existing immutable v4 artefact/store; retain the v4 framing and trusted digest boundary; establish independent expected identities; add collision and mismatch refusals.
- **Write:** `crates/solo-adapters/src/publication_artefact.rs`; new tests e.g. `crates/solo-adapters/tests/publication_artefact_framing.rs`; no edit to other orders' modules or shared harness files.
- **Accept:** actual store/reload on capable hosts with exact independent expected identities; preferred/nondefault/twin-root positives; occupied-root, collision and mismatch refusals; existing artefact/store tests plus delta cases; unsupported-host refusal recorded honestly.
- **Verify:** targeted `cargo test -p solo-adapters --test <name> --locked` plus standard gates and two-host CI.
- **Risks:** host capability limits from M1-09; keep assertions truthful.

#### M1-03 — Platform catalogue/source/root and revision/root/pin (S15, Standard, EX→REV)
- **Pred:** M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (M1-01 closed).
- **Scope:** residual Platform catalogue/source/root retention and opening/closing revision/root/pin; exact approved catalogue/no refs; preserve opt-in catalogue and zero automatic defaults.
- **Write:** `crates/solo-adapters/src/platform_asset_catalogue.rs`, `platform_asset_read.rs`; `crates/solo-application/src/platform_asset_catalogue.rs`, `platform_asset_read.rs`, `platform_graphic_baseline.rs`; tests `crates/solo-adapters/tests/platform_asset_catalogue.rs`, `platform_asset_read.rs`, `crates/solo-application/tests/platform_asset_*.rs`, new files. Do not edit `governed_graphic_delivery.rs` (M1-06 owns it).
- **Accept:** positive retained checked bytes and identity; substituted root/revision/catalogue, missing/extra/empty refs refusal and controls; actual governed-package plus platform_asset tests; no synthetic slot or second reader; opt-in/no defaults preserved.
- **Verify:** targeted tests plus standard gates and two-host CI.
- **Risks:** shared consumer in governed graphic delivery; interface changes need M1-06 coordination.

#### M1-04 — Entity namespace, body mutation/presence, acquisition causes/counters/lookup, native descendants/residue (S16, Standard, EX→REV)
- **Pred:** M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (M1-01 closed); M1-09 accepted, integrated and closed.
- **Scope:** residual Entity namespace, body mutation/presence, acquisition exact cause/counters/lookup, created-directory descendants and residue; preserve held-root/two-pass retained bytes and quiescent operator semantics; explicitly no atomic tree snapshot claim.
- **Write:** `crates/solo-adapters/src/entity_acquisition.rs`, `source_set_staging.rs`, `source_set_candidate.rs`, `candidate_seal.rs`; tests `crates/solo-adapters/tests/candidate_seal.rs`, `source_set_candidate.rs`, `source_set_staging.rs`, `source_read.rs`, plus new uniquely named files. Do not edit `source_body_preflight.rs` (M1-05 owns it).
- **Accept:** exact candidate/member evidence and mutation/absence controls; native no-follow, escape, directory creation, refusal and cleanup evidence per M1-09; no atomic-snapshot claim; candidate_seal/entity_acquisition/source_set tests pass.
- **Verify:** targeted tests plus standard gates and two-host CI.
- **Risks:** native path differences; M1-09 gaps may require bounded follow-up.

#### M1-05 — Parser hygiene, typed public locations, Markdown profile, residual C1 Unicode/URL/UTS #39/corpus proofs (S17, Standard, EX→REV)
- **Pred:** M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (M1-01 closed).
- **Scope:** bounded parser hygiene; typed public location projection; safe Markdown profile; residual C1 Unicode/URL/UTS #39/corpus proofs. Use the accepted parser/typed location grammar (no second authority); trace outstanding C1 subcases against accepted history; official immutable corpora digests and licences; positive/negative sensitivity; no masked refusal; safe typed public facts with no location-derived addressing. Full JSON schema/Draft 2020-12 C1 is M3-01.
- **Write:** `crates/solo-adapters/src/source_body_preflight.rs`, `markdown_profile.rs`, `manifest_unicode_route_literals.rs`, `manifest_route_bidi.rs`, `manifest_route_bidi_table_v1.rs`, `manifest_route_confusable_table_v1.rs`, `manifest_route_confusables.rs`; tests `source_body_preflight.rs`, `markdown_conformance.rs`, `unicode_conformance.rs`, `bidi_conformance.rs`, `confusables.rs`, plus new files; no corpus change without corpus-digest authorisation.
- **Accept:** traced C1 subcases with corpus digests/licences; positives and negatives; safe Markdown profile and typed public location facts without address authority; no masked refusal; no full JSON-schema claim.
- **Verify:** targeted conformance tests plus standard gates and two-host CI.
- **Risks:** scope boundary with M3-01; defer complete Draft 2020-12 proof there.

#### M1-07 — Residual Site address-space and pure resolver/inventory evidence (S18, Standard, EX→REV)
- **Pred:** M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` (M1-01 closed).
- **Scope:** residual Site address-space and pure resolver/inventory evidence: same-host disjoint non-root, alias and locale spelling; exact status/Location/cache/Vary/body specifications; alias/entry exclusion; unlisted canonical-only reachability; latest Site contract supersedes single-base; library-seam controls for every binding and independent Site-local authority; unknown-host refusal; 2048 encoded-path limit; duplicate `q` entry handling. Explicitly no HTTP bytes or discovery outputs at M1.
- **Write:** `crates/solo-adapters/src/manifest_site_addressing.rs`, `manifest_site_snapshot.rs`, `manifest_request_resolution.rs`, `manifest_route_ledger.rs`, `manifest_route_visibility_policy.rs`, `manifest_visibility_bridge.rs`; tests `site_addressing.rs`, `request_resolution.rs`, `route_ledger.rs`, plus new files.
- **Accept:** all listed binding and refusal cases at the library seam; no unlisted exposure; no fabricated HTTP/listener claim.
- **Verify:** targeted tests plus standard gates and two-host CI.
- **Risks:** do not drift into HTTP delivery (M2-02) or discovery output (M4-01).

#### M1-06 — Remaining governed media/graphic delivery and public projection (S19, Standard, EX→REV)
- **Pred:** M1-02, M1-03, M1-04, M1-05 accepted, integrated and closed.
- **Scope:** remaining governed media/graphic delivery and public projection; sealed-boundary `r42_01` exact geometry and public-safe minimal output; preserve accepted owner/locator/order and non-root collision increment; reuse accepted MIG-03A proofs; include observation O1 of the acceptance report at `16a628e5da1e595f4829737cb91f93bbba36a01c:.docs/reports/MIG-03A-rev.md` — the untested duplicate-collision guard at `page_projection.rs:597-606` — in the residual collision test scope; no v4 expansion.
- **Write:** `crates/solo-adapters/src/governed_graphic_delivery.rs`, `page_projection.rs`, `page_delivery_preparation.rs`; related `crates/solo-application/src/graphic_*.rs` as needed; tests `governed_graphic_delivery.rs`, `page_delivery_preparation.rs`, `page_rendering.rs`, plus new files.
- **Accept:** independently authored expected source/output geometry; approved association/bytes/MIME/digest correspondence after pinned reload; no private fact/locator/provenance in publicly retrievable output; `r42_01` geometry expectations at the sealed boundary; actual guarded-package tests; a direct test of the duplicate-collision refusal guard at `page_projection.rs:597-606` (observation O1), including its refusal kind/token; no v4 expansion.
- **Verify:** targeted tests plus standard gates, two-host and AVIF-oracle CI.
- **Risks:** large module; bound to residual scope and cite accepted proofs instead of repeating them.

#### J1 — Combined publication authority residual closure (S20, Join, REV)
- **Pred:** M1-02, M1-03, M1-04, M1-05, M1-06, M1-07, M1-08, M1-09 each accepted, integrated and closed; M1-01 evidence inherited (`708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md`).
- **Scope / accept:** independent combined verification on one authorised integrated revision: actual two-host/AVIF/security gates and mandatory host-specific proof; no open material authority or mandatory test failure; HTTP and full-module obligations explicitly allocated to later milestones. If any mandatory gate fails, J1 does not close; EP proposes bounded remediation and routes to MCA/Owner as needed.
- **Write:** none; REV report and state only. Route: ACCEPT / REVISE / STOP.

#### M2-01 — Real CLI validate/seal path and usable minimal Markdown starter (S21, Standard, EX→REV)
- **Pred:** J1 accepted and closed; D-DEP-01 Owner approval before any Maud dependency addition (if the conditional Maud outer adapter is used).
- **Scope:** real `validate`/`seal` product path and a minimal authored Markdown starter through the existing acquisition, the whole validated supported profile, pre-render (conditional Maud outer adapter) and an immutable sealed artefact. No fixture-only bypass and no write to authored source. Invalid JSON-first input refuses; unsupported input is refused truthfully; conformance is explicitly incomplete until the full JSON/module gate.
- **Write:** `crates/solo-cli/src/main.rs`; new command modules under `crates/solo-cli/src/`; new use cases under `crates/solo-application/src/`; new CLI adapter modules under `crates/solo-adapters/src/`; crate-root/module registration edits (`crates/solo-application/src/lib.rs`, `crates/solo-adapters/src/lib.rs` and the binary module declarations in `crates/solo-cli/src/main.rs`; sole module-adding order at this point); `examples/starter/` starter content; tests `crates/solo-cli/tests/cli_smoke.rs` + new files; `Cargo.toml`/`Cargo.lock` only for the approved D-DEP-01 pin.
- **Accept:** run the real binary on valid, invalid and unsupported authored content; nonzero safe diagnostic and no publication on failure; repeatable sealed identity; exact expected pinned reload; §6A.15 command semantics preserved; no second validation authority.
- **Verify:** run actual binary (release build) on both hosts; CLI smoke tests plus standard gates and two-host CI; sealed digest readback.
- **Risks:** new dependency approval latency; avoid conflating the early supported profile with full validator acceptance.

#### M2-02 — Trusted local expected-identity source, `activate --artifact --expect`, loopback preview (S22, Standard, EX→REV)
- **Pred:** M2-01 accepted, integrated and closed; D-DEP-02 Owner approval (axum 0.8.9, tokio 1.53.2); D-DEP-04 Owner approval (browser toolchain for the starter browser smoke: Node.js 26.13.0 LTS, TypeScript =7.0.2, Vite =8.3.6, npm lockfile v3 / `npm ci`, @playwright/test =1.64.1, @axe-core/playwright =4.14.0).
- **Scope:** trusted local expected-identity source; `activate --artifact --expect` CAS pointer; `preview --artifact --bind` loopback using real Axum/Tokio outer adapters under the approved pins; one snapshot per response; no header-derived trust; process-local only where a durable host guarantee is unproven. No mutable-source serving.
- **Write:** new command modules under `crates/solo-cli/src/` and new HTTP adapter modules under `crates/solo-adapters/src/` with their crate-root/module registration edits (sole module-adding order at this point); tests under `crates/solo-cli/tests/` and `crates/solo-adapters/tests/` (new files); `Cargo.toml`/`Cargo.lock` only for approved D-DEP-02 pins; `package.json`/`package-lock.json` only for approved D-DEP-04 pins.
- **Accept:** real production-mode local HTTP RequestCase/ResponseSpec matrix (§6A.9): 302/308/400/404/405/421/5xx, full prefixed paths, alias/locale/visibility/case/cache/Vary and exact bytes; no header-derived trust; CAS mismatch, torn, missing, corrupt, concurrent snapshot, restart and refusal injection; browser starter smoke; C2 applicable slice only, not all delivery modes.
- **Verify:** real HTTP tests on both hosts; browser smoke via approved toolchain; standard gates and two-host CI; record exact OS/browser versions.
- **Risks:** transport dependency approval; must not make an always-on process mandatory for static delivery.

#### M2-03 — Static exact-route artifact/export capability and capability honesty (S23, Standard, EX→REV)
- **Pred:** M2-01, M2-02 accepted, integrated and closed (crate-root serialisation: both add module files to the same crate roots).
- **Scope:** static exact-route artefact/export capability from the same validated pre-rendered bytes; determine actual local host capability and failure/refusal; no provider operation. A green Axum run or exported files is not static-host proof; provider-specific conformance only under separate authority.
- **Write:** new export path under `crates/solo-cli/src/` and new adapter export module under `crates/solo-adapters/src/`, with crate-root/module registration edits (sole module-adding order at this point); new tests.
- **Accept:** deterministic artefact identity/bytes; local real delivery checks for each supported static capability; prove exact-route requirements where claimed, otherwise explicit unsupported/refusal and request-aware alternative.
- **Verify:** determinism/rebuild comparison; local delivery checks; standard gates and two-host CI.
- **Risks:** avoid overclaiming static host conformance.

#### J2 — Combined first usable local product slice (S24, Join, REV)
- **Pred:** M2-02, M2-03 accepted, integrated and closed (M2-01 inherited).
- **Scope / accept:** independent verification that an operator can validate, seal, activate and preview the supported authored starter; invalid/unsupported data refuses; prior active state stays intact; source is not read at serve time; exact binary/installation and HTTP/browser evidence; no provider deployment. Outstanding C1 schema, C3 wire, C4 and unsupported delivery claims remain explicitly UNVERIFIED.
- **Write:** none; REV report and state only. Route: ACCEPT / REVISE / STOP.

#### M3-01 — Typed JSON grammar, 22 native contracts, single registry/validation boundary, schema generation, manifest v2 binding (S25, Standard, EX→REV)
- **Pred:** J2 accepted and closed; D-DEP-03 Owner approval (jsonschema 0.60.2, schemars 1.2.3 build/dev, proptest 1.12.0 dev).
- **Scope:** typed JSON body/node/props/presentation; exact 22 native contracts; one registry/validation/render boundary shared with safe Markdown; strict JSON-first with no scan/fallback on present-invalid JSON; deterministic generated schema/registry; safe link/selection authority; full manifest v2 binding; unsupported renderer refuses; native video unchanged; external variant excluded until D-Video.
- **Write:** new contract/registry/validation modules under `crates/solo-domain/src/` and/or `crates/solo-adapters/src/` with their crate-root registration edits (sole module-adding order at this point); generated `contracts/` schemas/registry (single generated authority); tests new files; `Cargo.toml`/`Cargo.lock` only for approved D-DEP-03 pins. Do not edit module renderers (M3-02/M4) or crate roots concurrently with another module-adding order.
- **Accept:** C1 duplicate-aware parse; JSON Schema Draft 2020-12 with asserted formats over official pinned corpora (no remote/file resolution; unknown keywords fail as specified); semantic/closed-prop positives and negatives per module; check-contracts schema/registry parity; diagnostics; unsupported renderer refuses; unknown ID/version/prop refusal (`MODULE_UNAVAILABLE`, `MODULE_INVALID_PROPS`); no untrusted `Value` materialisation before key checks; no automatic graphic fallback.
- **Verify:** corpus/schema-parity tests plus standard gates and two-host CI; deterministic regeneration check.
- **Risks:** large contract surface; one authority only; generated artefacts must be reproducible.

#### M3-02 — Rendering and progressive enhancement for the 17 non-media/non-contact modules (S26, Standard, EX→REV)
- **Pred:** M3-01 accepted, integrated and closed; D-DEP-04 Owner approval (browser toolchain: Node.js 26.13.0 LTS, TypeScript =7.0.2, Vite =8.3.6, npm lockfile v3 / `npm ci`, @playwright/test =1.64.1, @axe-core/playwright =4.14.0; `ts-rs =12.0.1` dev-only browser-wire generator).
- **Scope:** implement layout/content/design/non-contact interaction rendering and progressive enhancement for the 17 modules; generated `BrowserEnhancementV1` Rust→TS type/runtime guards; trusted product-distributed extension lifecycle; no separate renderer registry. Only the five enhancement modules (`tabs`, `accordion`, `modal`, `carousel`, `motion`) emit a browser payload; the other 12 emit none. Media/contact final proof is M4.
- **Write:** new renderer modules under `crates/solo-adapters/src/` with crate-root registration edits (sole module-adding order at this point); `page_projection.rs` integration seam (predecessor closed); new `browser/` and `browser/generated/` TS/wire files; generation scripts as authorised; `Cargo.toml`/`Cargo.lock` only for approved D-DEP-04 pins including `ts-rs =12.0.1`; new tests under `crates/solo-adapters/tests/` and browser tests.
- **Accept:** per-module Charter defaults/motion/layers/carousel semantics; semantic HTML/no-JS/reduced-motion/keyboard/manual browser evidence; C3 alias/re-export/dynamic negative architecture and wire parity; unknown version inert/refused; representative reviewed registered extension with no core diff; no runtime plugin.
- **Verify:** DOM golden tests, real cross-browser tests (Chromium/Firefox/WebKit), `@axe-core/playwright` supplementary, manual keyboard/AT record; standard gates, architecture checker, two-host CI.
- **Risks:** browser toolchain approval; renderer must consume validated public-projected values only.

#### M3-03 — Responsive design system, shell, navigation, preferences, dictionaries/RTL, starter content (S27, Standard, EX→REV)
- **Pred:** J2, M3-01 and M3-02 accepted, integrated and closed (crate-root serialisation: M3-01 and M3-03 both add modules; M3-02 precedes to keep one module-adding order open at a time); coordinate shared interface with M3-02 at readiness.
- **Scope:** tokens/presets; shell/branding/header/footer/navigation; theme/width preferences; full dictionaries/RTL and same-Page locale selection; starter content; public Site-local navigation with no guessed default/foreign/unlisted and no crawler preference side effects. Reuse one registry/render authority; no second renderer.
- **Write:** new presentation modules under `crates/solo-adapters/src/` with crate-root registration edits (sole module-adding order at this point; disjoint from M3-02 files); new CSS/token assets; `examples/starter/` content and assets; new tests and browser tests. Shared-interface changes with M3-02 go through EP/re-review.
- **Accept:** navigation/accessibility/keyboard/AT/reflow/zoom/reduced-motion/no-JS and responsive browser proof; measured starter budget ≤200 KiB compressed initial CSS+JS; preference POST without crawler side effects; no second authority.
- **Verify:** browser tests across engines; budget measurement; standard gates and two-host CI.
- **Risks:** write-scope coordination with M3-02; keep files disjoint or serialise via readiness.

#### M3-04 — Actionable safe author diagnostics, schema/editor assistance, guided local refresh/preview (S28, Standard, EX→REV)
- **Pred:** M3-01, M3-03 accepted, integrated and closed.
- **Scope:** actionable diagnostics; schema/editor assistance; deterministic source selection; guided local refresh/preview across the supported authoring profile; safe bounded path/field errors with no private path/token leakage; absent versus invalid JSON cases; preview/published byte equivalence on a matching seal; no automatic activation.
- **Write:** `crates/solo-cli/src/` diagnostics and command modules; new diagnostics modules under `crates/solo-adapters/src/`; crate-root/module registration edits (sole module-adding order at this point); schema assistance generated from M3-01 contracts (not a second authority); new tests.
- **Accept:** safe bounded errors with no private leakage; absent vs invalid JSON cases; preview/published equivalence on matching seal; no automatic activation.
- **Verify:** CLI and diagnostics tests plus standard gates and two-host CI.
- **Risks:** diagnostic leakage; keep generated assistance subordinate to the contracts.

#### J3 — Combined authoring, core modules, generated contracts and presentation (S29, Join, REV)
- **Pred:** M3-02, M3-03, M3-04 accepted, integrated and closed (M3-01 inherited).
- **Scope / accept:** independent combined verification on one exact integrated revision: JSON/Markdown authority and representative real browser evidence accepted; the 17 core modules and all 22 native schema contracts independently evidenced as applicable; media/contact renderers and complete C4 explicitly still open; stable interfaces for independent M4 work; no claim of complete product.
- **Write:** none; REV report and state only. Route: ACCEPT / REVISE / STOP.

#### D-Video — External-video grammar, version and privacy contract (S30, Decision, MCA→Owner)
- **Pred:** independent REV readiness acceptance `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md`; advanceable now, independent of M1–M3 technical work.
- **Scope:** resolve the current architecture's consent-gated external-video intent against the closed native-only charter §6.2E.2: propose explicit closed provider identifiers and URL construction, consent/privacy behaviour, bounds, no pre-consent network request, accessibility, and version/compatibility/refusal contract; compare Uno only as a read-only reference at `0f615e32...`.
- **Accept:** Owner-approved exact contract recorded before any external variant change; native media and all other domains do not depend on this decision; no arbitrary embed, remote fetch, runtime plugin or guessed field.
- **Write:** MCA decision documentation only; no code. Route: MCA proposal → Owner decision; unresolved design returns to MCA.

#### M4-01 — Public-only discovery, SEO, public facts and typed locations (S31, Standard, EX→REV)
- **Pred:** J3 and M5-02 accepted, integrated and closed (crate-root serialisation: M5-02 adds modules before this order).
- **Scope:** public-only discovery/SEO/title/description/canonical/alternates/sitemap/robots/hreflang/x-default/structured data/social previews and governed public facts/typed locations; respect Site-local resolved addresses and visibility.
- **Write:** new discovery modules under `crates/solo-adapters/src/` with crate-root registration edits (sole module-adding order at this point); `page_projection.rs` integration (predecessor closed); new tests; generated discovery fixtures only as test data.
- **Accept:** real crawler/browser output per public/unlisted/alias/entry/unknown class; no fictitious translations or geography; no private metadata; exact unlisted `noindex` and only canonical reachability; validated against current Charter literals (no invented blanket `nofollow`).
- **Verify:** discovery tests plus crawler/browser evidence; standard gates and two-host CI.
- **Risks:** do not overclaim provider/static-host discovery; respect visibility.

#### M4-02 — Owned media module rendering: `media.image`, `media.video`, `media.gallery`, `media.carousel` (S32, Standard, EX→REV)
- **Pred:** J3 and M4-01 accepted, integrated and closed (crate-root serialisation); D-DEP-05 Owner approval (FFmpeg 9.0.2 `ffprobe` and per-OS `libdav1d` only if used/claimed).
- **Scope:** owned media rendering; responsive derivatives; exact geometry; validated owned poster/captions; safe SVG; bounded native video inspection with the approved toolchain; keyboard/reduced-motion/explicit playback; no external variant dependency; no layout shift lacking dimensions; exact carousel timings/refusals/accessibility; FFmpeg/ffprobe provenance, limits and licence where used.
- **Write:** new media renderer modules under `crates/solo-adapters/src/` with crate-root registration edits (sole module-adding order at this point); `governed_graphic_delivery.rs`, `graphic_*_inspection.rs`, `media_worker_host*.rs` (all predecessors closed); new tests and browser tests; `Cargo.toml`/`Cargo.lock` only for approved D-DEP-05 pins.
- **Accept:** confinement; authored caption locale; dimensions; exact carousel timings/refusals and accessibility; real binary/browser positive and negative cases; no external variant dependency; no `autoplay=true` native video.
- **Verify:** media/AVIF/GIF/SVG gates plus browser tests; standard gates and two-host CI.
- **Risks:** native toolchain approval and confinement constraints; keep provider OFF.

#### M4-04 — Approved external-video grammar and consent-gated presentation (S33, Standard, EX→REV)
- **Pred:** M4-03 accepted, integrated and closed (inherits M4-02; crate-root and shared generated-contract serialisation); D-Video Owner-approved exact contract.
- **Scope:** implement only the approved external-video grammar/version and consent-gated presentation; unified registry/schema/generator; no pre-consent network request.
- **Write:** media module files, contract/registry entries and generated schemas for the approved variant (sole module-adding and shared-generated-file writer at this point); new tests and browser tests. No change beyond the approved contract.
- **Accept:** network interception proves zero provider requests before explicit consent and only allowlisted constructed destinations after consent; mixed/unknown/incompatible variants refused; accessibility and native-behaviour regressions pass; provider OFF/fault proof.
- **Verify:** browser network-interception tests; standard gates and two-host CI.
- **Risks:** must not begin before D-Video; strict scope to the approved contract only.

#### M4-03 — `interaction.contact` simple form, delivery port, replay/rate/CSRF, outcomes, links, analytics OFF (S34, Standard, EX→REV)
- **Pred:** J3 and M4-02 accepted, integrated and closed (crate-root serialisation).
- **Scope:** render `interaction.contact`; safe `mailto:`/action and governed public/private contact split; §6B SIMPLE form with native UTF-8 form POST; atomic expiring attempt-token replay protection, rate limits, CSRF/origin checks and retention; replaceable delivery port; the fixed seven feedback outcomes; safe booking/maps/directions links; analytics OFF.
- **Write:** new contact use-case modules under `crates/solo-application/src/`; new form/delivery/limit modules and the `interaction.contact` renderer module under `crates/solo-adapters/src/`; crate-root registration edits (sole module-adding order at this point); tests covering F01–F17 plus browser tests; consumes M3-01 contracts (no second schema authority); no real provider setup.
- **Accept:** F01–F17-derived tests; exact closed fields/bounds/rates and 24-hour non-content dedup; truthful delivery with a test/local adapter only unless separate provider adoption; no false delivered/retry; browser/no-JS and refusal/fault behaviour; private recipient never public; no advanced forms, default analytics or real provider setup.
- **Verify:** F-matrix tests, native no-JS POST browser tests, standard gates, architecture checker, two-host CI.
- **Risks:** provider adoption is Owner-reserved; keep test/local adapter only; reject a sixth enhancement kind.

#### J4 — All 22 modules and website functionality combined at one exact revision (S35, Join, REV)
- **Pred:** M4-01, M4-02, M4-03, M4-04 accepted, integrated and closed.
- **Scope / accept:** all 22 registered modules and website functionality combined at one exact revision; finish C1/C3/C4 remaining evidence and full validate/seal/preview semantics; complete module-to-port/validator/positive/negative ledger (§6A.12–14) with deliberate guard-removal failures; all renderer/interaction/manual browser states; source selection; public-only discovery; media/contact privacy; provider OFF; unified registry/wire/schema; extension and replaceable-adapter proof; the Uno 17-family functional parity benchmark against the read-only comparator `0f615e3215df388f23aea536a7414efdad627f57` (functional comparison only, no port or new requirement). No final C2 provider claim without its actual proof.
- **Write:** none; REV report and state only (any fix is a new remediation order). Route: ACCEPT / REVISE / STOP; involve AUD only if required.

#### M5-01 — Portable immutable release payload, establishment, compatibility tuple, transfer, upgrade/rollback/recovery, local activation capability (S36, Standard, EX→REV)
- **Pred:** J2 and M3-04 accepted, integrated and closed (crate-root serialisation: M5-01 adds modules and does not overlap the M3 module-adding chain).
- **Scope:** extend the M2 CAS (no second authority); portable immutable release payload, establishment, exact compatibility tuple, transfer, upgrade/rollback/recovery, durable local activation capability, current/previous-seal retention; no core edits or secrets carried; Windows/Linux evidence; RG01–03 and RG11.
- **Write:** new lifecycle modules under `crates/solo-cli/src/` and/or `crates/solo-adapters/src/` with crate-root registration edits (sole module-adding order at this point); new lifecycle tests; no secrets; no duplicate activation authority.
- **Accept:** clean-room establish/update/upgrade/recover; tamper/mismatch/CAS/failure injection; independently verified product/installation/publication/runtime identities; rollback preserves authored content/config; no unauthorised cleanup; actual two-host evidence.
- **Verify:** two-host lifecycle tests; determinism; standard gates and two-host CI.
- **Risks:** coordinate with the M2-02 CAS contract; no second activation authority.

#### M5-02 — Explicit Uno-to-Solo migration (S37, Standard, EX→REV)
- **Pred:** J3 and M5-01 accepted, integrated and closed (crate-root serialisation).
- **Scope:** explicit out-of-runtime migration; current qualified EFS and Site binding contract; versioned v1 single-Site deterministic transition and multi-Site authored mapping; loss/refusal report; no implicit migration.
- **Write:** new migration modules under `crates/solo-adapters/src/` and/or `crates/solo-cli/src/` with crate-root registration edits (sole module-adding order at this point); new tests; no Uno runtime dependency or write.
- **Accept:** inspect pinned Uno implementation/fixtures at `0f615e32...` read-only; round-trip eligible content with identity/address preservation; unrepresentable features or ambiguous mappings refused/reported rather than guessed; no Uno writes or dependency.
- **Verify:** migration tests plus standard gates and two-host CI.
- **Risks:** Uno is a comparator only; do not import Uno code or schema as authority.

#### M5-03 — Final clean-room lifecycle/transfer and migration drill against the exact candidate artefact (S38, Standard, EX→REV)
- **Pred:** M5-01, M5-02 and J4 accepted, integrated and closed.
- **Scope:** both hosts: establish, author, validate/seal, preview, activate, update, migrate, upgrade, rollback, restore and fail-closed host capability; prior active state and authored content retained; record artefact/digests, commands and OS results; no deployment.
- **Write:** drill harness/tests only if needed (new files); any product fix requires a new authorised remediation order; evidence/report.
- **Accept:** complete drill evidence on both hosts combined with M4 capabilities; actual command/OS results recorded.
- **Verify:** clean-room drill on exact candidate artefact; two-host.
- **Risks:** depends on complete M4 capability; keep environment reproducible.

#### J5 — Combined lifecycle, portability and migration closure (S39, Join, REV)
- **Pred:** M5-03 accepted, integrated and closed.
- **Scope / accept:** independent RG01–03/RG11 positive/refusal and supported-mode matrix on the exact integrated candidate; no lost identity, authored state or unsupported guarantee; supported delivery modes stated honestly; no provider deployment claim.
- **Write:** none; REV report and state only. Route: ACCEPT / REVISE / STOP.

#### D-Release — Factual release prerequisites and tooling designation (S40, Decision, Owner→MCA)
- **Pred:** independent REV readiness acceptance `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md`; advanceable now. §6C.3/§6C.7 policy (support window, response targets, security process) is already settled and is implemented, not reopened.
- **Scope:** record the factual release prerequisites: designated Security Maintainer, actual private intake/contact, business-day calendar and timezone; approved SBOM/component-inventory tooling; verified attribution/provenance and actual NOTICE obligations for the real composition.
- **Accept:** recorded factual designation and authorised tool scope; support latest stable series plus previous for 90 calendar days; response targets 5/10/2 business days and 14 calendar day updates, no universal fix SLA; actual per-release composition checked at M6; no release permission.
- **Write:** MCA/Owner decision records only; no code. Route: Owner decision → MCA records; unresolved facts return to Owner.

#### M6-01 — Integrated A1 security, attack-surface, architecture and supply-chain assurance (S41, Standard, EX→REV)
- **Pred:** J5 accepted and closed; the accepted M1-01 evidence `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` is inherited transitively through J5; the F1 archived-`svgtypes` disposition is recorded no later than this authorisation (§4.8).
- **Scope:** integrated A1 security/attack-surface, **integrated C3 architecture verification** and supply-chain assurance; whole-workspace architecture checker and refusal self-test, inward-only dependency graph, alias/re-export/dynamic negative fixtures and generated browser-wire parity at the integrated revision; exact current component/advisory/currency audit including browser/tooling; reproducible locks; remediation only under separately authorised scope (D-DEP for dependency changes).
- **Write:** evidence/report first; new tests or remediation only under separate authorised order; no suppression.
- **Accept:** no known malicious or applicable critical/high or unresolved release-blocking finding; other risk only with documented competent/Owner disposition per A1; current cargo-deny/npm audit, adversarial tests, safe diagnostics, no suppression; integrated C3 architecture verification recorded at the exact revision; independent reviewer inspects actual evidence.
- **Verify:** cargo-deny, npm audit (if browser tooling), adversarial tests, standard gates including architecture checker and refusal self-test, both hosts; record current advisory date.
- **Risks:** new advisories may require Owner-approved dependency updates; never waive critical/high exploitable findings.

#### M6-02 — Integrated WCAG 2.2 AA, browser and performance assurance (S42, Standard, EX→REV)
- **Pred:** J5 accepted and closed.
- **Scope:** all 22 modules and flows; Chromium/Firefox/WebKit; manual/AT/keyboard/zoom/reflow/motion/no-JS; pinned lab profiles; p75 thresholds where measurable; minimal starter ≤200 KiB compressed initial CSS+JS; no analytics by default.
- **Write:** evidence/report and new test files only; remediation under separate authorised order.
- **Accept:** RG06/RG07: LCP ≤2.5 s, INP ≤200 ms, CLS ≤0.10 at p75 for mobile and desktop where trustworthy field data exist; absent field data recorded honestly as not yet measurable; pinned reproducible lab profile; actual versioned evidence, no unrun claim.
- **Verify:** Playwright cross-browser + axe supplementary + manual/AT evidence; lab performance runs; budget measurement.
- **Risks:** field data may be absent; manual AT effort is material; schedule early.

#### M6-03 — Resilience, stress and exact traceability (S43, Standard, EX→REV)
- **Pred:** J5 accepted and closed.
- **Scope:** multi-Site/disjoint prefixes/full locale; concurrency and cold start; activation/failure; exact requirement/test mapping and injected missing/orphan/duplicate/stale/refusal checks; RG08/RG09; full D/O/V/P/E/C/F/RG/module ledgers mapped to source/fixture/gate/exact revision; A1 reproducibility, warning/skip inventory and security/refusal sensitivity; no parallel requirements ledger.
- **Write:** new test files and generated traceability evidence; remediation under separate authorised order.
- **Accept:** complete ledger mapping to exact source/fixture/gate; injected negative checks fail when the mapping breaks; reproducibility/warning/skip inventory recorded.
- **Verify:** stress/concurrency tests; traceability checks; standard gates and two-host CI.
- **Risks:** avoid a second requirements authority; use charter literals.

#### M6-04 — First-adopter documentation and verified distribution composition (S44, Standard, EX→REV)
- **Pred:** J5 accepted and closed; D-Release recorded facts/tooling.
- **Scope:** install/author/customise/preview/publish/upgrade/recovery/security/support documentation; verified distribution composition; immutable versioned artefact manifest, provenance, notices, SBOM and platform digests; actual commands only; no public release yet.
- **Write:** documentation (`README.md`, release/support/security documentation), artefact manifest/provenance/notices/SBOM files, documentation tests; no invented commands or contacts.
- **Accept:** RG02/RG04/RG05/RG10: support-date boundaries, factual maintainer policy, verified attribution/licence/NOTICE where required, machine-readable inventory, reproducible candidate distribution, tamper refusal, docs parity; no public release.
- **Verify:** documentation command checks; artefact manifest verification; reproducible build comparison; standard gates.
- **Risks:** invented contacts/notices prohibited; depends on D-Release facts.

#### J6 — Integrated exact-candidate assurance and artefact readiness (S45, Join, REV→AUD)
- **Pred:** M6-01, M6-02, M6-03, M6-04 accepted, integrated and closed.
- **Scope / accept:** independent combined verification on the exact candidate: all applicable C1–C4 and A1/RG obligations evidenced; review all required delivery modes with no silent downgrade; candidate/artefact identity; current security; no material critical/major unresolved; warnings/skips disposition; actual complete product. Required AUD independent scope with Ollama-first plus selective premium challenge under G09.
- **Write:** none; REV/AUD report and state only. Route: ACCEPT / REVISE / STOP.

#### M7-01 — Independent exact-candidate and artefact product acceptance (S46, Standard acceptance, REV→AUD)
- **Pred:** J6 accepted and closed.
- **Scope:** independent exact-candidate and artefact product acceptance under delegated authority; not self-approval and not the Owner release decision; ACCEPT/REVISE/STOP on actual implementation and all mandatory gates, limitations and reproducibility; independent audit confirms product requirements, not approval alone.
- **Write:** none; REV/AUD report and state only.
- **Accept:** ACCEPT/REVISE/STOP with exact evidence; no release if required evidence is unresolved.

#### M7-02 — Owner release authorisation (S47, Reserved decision, Owner)
- **Pred:** M7-01 ACCEPT.
- **Scope:** separately authorise exact version/artefact release and destination; expenditure only if expressly allowed; no deployment implied.
- **Accept:** Owner records accepted artefact identity, exact revision, release scope and reserved action; no release on planning or acceptance alone.
- **Write:** Owner/MCA decision records only. Route: Owner decision.

#### M7-03 — Publish only the separately authorised exact verified immutable product release (S48, Standard release, EX→REV)
- **Pred:** M7-02 recorded Owner authority.
- **Scope:** publish only separately authorised exact verified immutable product release and required notices/provenance/checksums/SBOM; no deployment.
- **Write:** authorised release artefacts and notes only; no source change unless separately authorised.
- **Accept:** actual remote release identity/artefact digests/readback match Owner authority; normal Git/authorised release route; no unapproved paid service.
- **Verify:** digest/readback verification; post-publication evidence recorded by REV.

#### M7-04 — Independent post-publication retrieval, verification, Owner closure and G11 retirement (S49, Verification+closure, REV→AUD/Owner)
- **Pred:** M7-03 accepted and read back.
- **Scope:** independent post-publication retrieval, digest/provenance/licence verification and actual clean install/behaviour; correct discrepancies only under new authority; Owner product-project closure and G11 retirement when accepted.
- **Accept:** retrieved artefact matches accepted bytes and verified installation evidence; exact supported hosts and limits; closure decision; zero active project records remotely and locally only after Owner approval; canonical empty report slot removed at final closure.
- **Write:** none; REV/AUD report and state; retirement only under verified evidence and Owner approval.

### 4.3 DAG, concurrency and integration order

Topological order (logical gates plus crate-root serialisation): M1-01 is accepted, closed and retired (closure confirmed at `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`); the ready set is M1-09 and M1-08 (predecessor gate satisfied by the M1-01 acceptance `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md`; evidence/Spike orders that add no module files; planned serial execution order M1-09 then M1-08, each after readiness confirmation and separate EX authority); then M1-02, M1-03, M1-04, M1-05, M1-07 in parallel (M1-02/M1-04 also need M1-09; these edit existing module files and add new test files only, no crate-root change); then M1-06; then J1; then M2-01; then M2-02; then M2-03 (crate-root serialisation); then J2; then the module-adding chain M3-01 → M3-02 → M3-03 → M3-04 (M3-01 and M3-03 both add modules; M3-04 needs M3-01 and M3-03); M5-01 follows M3-04; then J3; then M5-02 (crate-root serialisation); then M4-01 → M4-02 → M4-03 → M4-04 (crate-root and shared generated-contract serialisation; M4-04 also needs D-Video); then J4; M5-03 joins M5-01, M5-02 and J4; then J5. D-Video, D-Release and D-PIN-01 are decision gates that may be advanced early (D-PIN-01 is authorised). M6-01..M6-04 may run in parallel after J5 with separate evidence and isolated remediation scopes (no module files); J6 follows; M7-01..M7-04 are sequential.

The module-adding orders form one serial chain — M2-01 → M2-02 → M2-03; M3-01 → M3-02 → M3-03 → M3-04 → M5-01 → M5-02 → M4-01 → M4-02 → M4-03 → M4-04 — so only one order edits `crates/*/src/lib.rs` (or the binary module declarations in `crates/solo-cli/src/main.rs`) at a time. Parallel sets that remain are evidence-only, decision or join runs and add no module files. Concurrency is permitted only with the disjoint write scopes above; local Actor runs execute serially on the single permanent project root under the Owner standing workspace rule, so "parallel" in the DAG means independent and freely orderable, not simultaneous local checkouts. Shared-file edits are serialised by owner: M1-06 owns `page_projection.rs`/`governed_graphic_delivery.rs` until its closure; M3-02 may edit renderer files afterwards; parallel orders add new test files, not edits to shared harnesses; the crate roots are shared files under the serialisation above. Integration is serial per target and authorised separately after each acceptance; joins verify the combined integrated revision. Any DAG opportunity is not permission: readiness confirmation, recorded assignment and separate EX authority are still required.

### 4.4 Initial ready set and early decisions

With M0-02 closed by the REV decision `395fb7fe262f6f016e249d51317df788f2d050a5:.docs/execution-report.md` and M1-01 accepted at `708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md` with its closure independently confirmed at `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`, the ready technical orders are **M1-09** (native filesystem/host evidence matrix) and **M1-08** (bounded N102 Windows investigation). The planned serial order is M1-09, then M1-08, subject to actual outcomes, advisory holds and prerequisites; M1-09 shortens the critical path because M1-02 and M1-04 wait on M1-09 while only J1 waits on M1-08. **No EX order is authorised**: M1-09 (draft r3) and M1-08 (draft r3) are unauthorised drafts needing their own readiness confirmation and a separate serial EX authorisation; under the Owner standing workspace rule local Actor runs are serial in the single permanent project root, so they are not simultaneous concurrent checkouts. **D-Video** (MCA→Owner) and **D-Release** (Owner→MCA) may be advanced as separate decisions because they are decisions, not technical execution; **D-PIN-01** (MCA→EP, S50 record_revision 3) is authorised as a bounded decision on the six baseline pin-authority gaps, with the accepted currency findings F1 to F6 as input. No other technical order is ready until its predecessor gate closes.

### 4.5 Workspaces, branches, report slots and state

- **Workspace (Owner standing rule, 17 Dec 2026):** Foundation Solo has one established permanent private project root, supplied only in private dispatch and already Owner-authorised for every local Actor; no repeated Owner allocation request, alternate root, additional clone or worktree. EP assigns unique operational aliases; receiving Actors validate the actual root, repository, status, exclusivity and current assignment at entry. Active allocated aliases: `solo-ep-s11` (EP, M1-01 closure and the r6 retirement run), `solo-mca-pin-auth-01` (MCA D-PIN-01, r3 at r6), and for the pending orders `solo-ex-m1-08`, `solo-ex-m1-09`. The aliases of closed runs (`solo-ep-s10`, `solo-rev-s10`, `solo-rev-s11`, `solo-rev-s11-closure`, `solo-ex-m1-01`) are recorded only in reachable Git history with the retired records. Later order aliases follow `solo-ex-<order>` and are assigned at EX authorisation. Local Actor runs are serial; genuine DAG independence is preserved in the order register and §4.3.
- **Candidate branches:** allocated names `solo-wo-<order>-r<attempt>` (initial ready orders: `solo-wo-m1-08-r01` and `solo-wo-m1-09-r01` for new test files; the closed M1-01 created no candidate branch because it was evidence-only; the name `solo-wo-m1-01-r01` was reserved only for an issuer-authorised documented artefact commit and was never created); created only when the corresponding EX authorisation is issued and used; retries increment `-r02`, `-r03`. Never assume branch existence before creation.
- **Integration targets:** recorded per integration authorisation with expected tip and scope; promotion to `main` is Owner-reserved (D-Target). No target promotion is implied by any order. Evidence-only orders have no integration step; their report/evidence is published to `seaop/communication`.
- **Report slots:** per-order slots `.docs/reports/<stream>/ex-<order>/execution-report.md` for EX orders (allocated: `.docs/reports/S12/ex-m1-08/execution-report.md`, `.docs/reports/S13/ex-m1-09/execution-report.md`); MCA direct report slot `.docs/reports/S50/mca-pin-auth-01/execution-report.md` (D-PIN-01); canonical `.docs/execution-report.md` for a single non-overlapping local run. The S11 slots were retired under G11 at r6 and stay reachable only at exact SHAs: `.docs/reports/S11/ex-m1-01/execution-report.md` at `b74c429d152ac5d24f2773a63585be600d2853c6` (attempt-1 text preserved at `8857a0afc74c7fd3b758f20bf5bcba4efbef8787`), `.docs/reports/S11/rev-m1-01/execution-report.md` at `70bd409b652c55a74b1ff9037bf24310f41ca93b`, `.docs/reports/S11/rev-m1-01-r2/execution-report.md` at `708c7f369d432cb333fca0a96d76e671f489af4b`, `.docs/reports/S11/rev-m1-01-closure/execution-report.md` at `59ccf556798519129788c7e9b3e23b125b15d364`, and `.docs/reports/S11/ep-m1-01-replay/execution-report.md` at `b9410d92c57170fb89588612d998ea94963b8e33`; the EP closure report stays reachable at `ed001505b50d6dc06785361b5b80f695dc601028:.docs/execution-report.md` (the earlier report at `174d010563d90bf2457c43008ce0f2b124ff0cfc:.docs/execution-report.md`), and the r6 retirement report at the r6 publication recorded in the Owner return. Consumed slots are retired after verified evidence; no live archive.
- **State records:** `.docs/state/streams/<stream>.yaml` per active stream (S10 retired on M0-02 closure; S11 retired on M1-01 closure confirmation, its state file removed under G11 at r6 and last reachable at `59ccf556798519129788c7e9b3e23b125b15d364:.docs/state/streams/S11.yaml`; S50 active at record_revision 3 for D-PIN-01; S12–S13 instantiated when each EX order is separately authorised; S14–S49 at their authorisations), validating against `.seaop/schemas/stream.schema.json`; candidate SHA recorded on submission once known; expected target tip and integrated SHA recorded in the linked assignment/report, not invented schema keys. **State-field convention (REV note A3, r5):** the `workspace` field records the operational alias of the Actor holding the current record phase (S50 record_revision 3 `solo-mca-pin-auth-01`), and the receiving Actor's own alias is stated in its assignment and handoff; the earlier convention that kept the subject EX alias through later phases is superseded.

### 4.6 Conditional dependency decision gates (D-DEP)

Any material new dependency requires separate Owner-approved scope with fresh A1 security/currency evidence, licence review and a recovery path before a manifest or lockfile changes. Proposed batches use the exact charter §6A.2/§6A.5 pins (REV R5a correction):

| Gate | Trigger order | Proposed scope (subject to Owner approval) |
|---|---|---|
| D-DEP-01 | M2-01 | `maud =0.27.0` as the conditional HTML outer adapter only, if used. |
| D-DEP-02 | M2-02 | `axum =0.8.9`, `tokio =1.53.2` in outer adapter/CLI only, optional transport. |
| D-DEP-03 | M3-01 | `jsonschema =0.60.2` (`default-features = false`, `arbitrary-precision` if required, no `resolve-http`/`resolve-file`), `schemars =1.2.3` (build/dev), `proptest =1.12.0` (dev). |
| D-DEP-04 | M2-02 (browser smoke), M3-02 | Browser toolchain and safe wire types: Node.js `26.13.0` LTS pinned, TypeScript `=7.0.2`, Vite `=8.3.6`, npm lockfile v3 and `npm ci`, `@playwright/test =1.64.1` (Chromium/Firefox/WebKit), `@axe-core/playwright =4.14.0`, and `ts-rs =12.0.1` (dev-only `BrowserEnhancementV1` wire-type generator required by charter §6A.2/§6A.5 for M3-02). |
| D-DEP-05 | M4-02 | `ffprobe` from FFmpeg 9.0.2 (LGPL-compatible build) and per-OS native AVIF decoder (`libdav1d`) only if used/claimed. |

No pnpm pin exists in the charter; the charter requires npm lockfile v3 and `npm ci`. Any proposal to use a different toolchain or pin than the exact charter §6A.2 literals is routed to MCA as a charter amendment, not to the Owner as a substituted pin. D-Target (exact target and any `main` promotion) and external provider adoption/deployment/paid effects remain separate Owner decisions. D-PIN-01 (S50) is a pin-authority disposition decision, not a D-DEP approval, and authorises no dependency or pin change. No gate above is approved by this plan.

### 4.7 Risks and open points

- Baseline advisory/security state was proven at M1-01 only for 18 December 2026: two-host `cargo-deny 0.20.2` at 08:47 to 08:48 UTC against RustSec database commit `79da0be5562ad9d0ef2455b2ec0144c376375db4`, the EX OSV query at 04:16 UTC and the independent REV OSV query at 11:49 UTC (0 applicable advisories after affected-range triage). No clearance after 11:49 UTC is claimed, and every later code-bearing acceptance re-proves A1 at its own exact revision and time. Any later authorised scan finding an applicable critical or high advisory or an untriaged material warning triggers the R2 advisory hold on every dependent code-bearing order until a separately authorised remediation order closes (not limited to J1). The scheduled check on old `main` failed, which is a `main` fact and not baseline evidence.
- Baseline pin authority: `rustix =1.1.6` (commit `65656f1`, RUSTSEC-2026-0486) has no accepted-history ledger entry; M1-01 enumerates every charter §6A.2 deviation — including the unnamed baseline pins `gif =0.14.2`, `quick-xml =0.42.0`, `svgtypes =0.16.1`, `oxideav-avif =0.0.18` and the `oxideav-avif` versus native `libdav1d` charter-row difference (REV note N2) — and records authority or a pin-authority gap. On 18 Dec 2026 EP routed the six gaps (`rustix`, `gif`, `quick-xml`, `svgtypes`, `oxideav-avif`/`libdav1d`, `libc`) to MCA under D-PIN-01 (S50) for bounded disposition; no dependency change is authorised.
- N102 is unresolved; the mandatory gate is not weakened and the investigation is bounded by the R4 numeric repeat budget and stop rule (four matrix repetitions or 60 minutes of canary execution) and serial host-load scheduling.
- Operational verification routes (revised 18 Dec 2026 under the standing Owner direction): the `rust-verify` push filter does not include new candidate branches and the event-conditioned `avif-reference-oracle` job runs only on a push to `solo-wo-118-avif-v4-r01`. Authorised Actor-operated routes are the unchanged `workflow_dispatch` of `verify` on the exact named baseline ref (two-host Windows MSVC/Linux evidence) and a native pinned oracle run by EX in an Actor-operated clean Ubuntu 24.04 environment with the exact pinned toolchain. No baseline push, workflow/trigger edit or paid processing is authorised; if a route cannot supply evidence, EP/MCA resolve capability or commission a separately reviewed bounded verification-infrastructure order; no evidence waiver and no Owner tool operation.
- Module-adding orders are serialised through crate-root registration (`crates/*/src/lib.rs`), which lengthens the notional critical path but matches the serial local execution rule; no concurrency is lost locally.
- Native host evidence (successful store adoption/reload, Windows reparse, Linux confinement) may expose capability gaps requiring bounded remediation orders.
- New dependencies (Maud, Axum/Tokio, schema engine, browser/Node toolchain, FFmpeg/libdav1d) require D-DEP Owner approvals and may add schedule, licence and security work; browser and media toolchains are the largest external-surface additions.
- Static-host exact-route conformance may not be achievable for every host; refusal and request-aware alternatives must be stated honestly; no mandatory always-on process.
- D-Video and D-Release are early decisions with lead time; D-Video gates only M4-04; D-Release facts gate M6-04.
- Uno migration must inspect the pinned comparator only; Uno implementation and grammar are not Solo authority.
- Manual accessibility/AT and cross-browser evidence is labour-intensive; start in M3-02/M4-02/M4-03 and integrate at M6-02.
- Write-scope overlap between M3-02 and M3-03 is resolved by the crate-root serialisation (M3-03 follows M3-01 and M3-02); source files remain disjoint.
- Provider selection, deployment, paid services and release remain reserved; no order may incur them.
- **Dependabot alerts disabled (REV note A4, retained as a live planning risk).** The repository alerts endpoint returns 404, so alerting is disabled and advisory detection rests on the scheduled and separately authorised scans. Enabling alerts is a repository-setting decision outside M1-01; no repository setting is changed by this plan.
- **Divergent `main` scheduled-workflow failures (REV note A5, retained as a live planning risk).** Scheduled `rust-verify` runs on `main` keep failing (latest observed run `50277733404` at 10:37:33 UTC on `main@7b36b2495cc4f4132caf25705f8d8be5d03d2611`). `main` is a read-only comparator, not the verification baseline: 275 differing blob paths, and the GitHub merge-base comparison reports the candidate ahead 406 and behind 379 file entries. This is not M1-01 evidence, and no promotion to `main`, workflow edit or setting change is authorised (D-Target remains Owner-reserved).
- **Currency and support findings F1 to F6 (accepted M1-01 evidence, live work with deadline gates in §4.8).** Highest significance is F1: the `svgtypes` upstream repository `linebender/svgtypes` is archived (`archived: true`, last push 2026-11-13) and pin 0.16.1 is one patch behind the pre-archive release 0.16.2, while the crate re-parses untrusted SVG attributes in `graphic_svg_inspection.rs`; that is a maintenance and supply-chain continuity risk, not a present vulnerability, and needs a bounded disposition no later than M6-01. F2 (`comrak` 0.56.0 against 1.4.0) crosses a major version and needs a behaviour review against the pinned CommonMark and GFM corpora. F4 (`oxideav-avif` 0.0.18 against 0.0.20) is also the charter decoder gap under D-PIN-01 and deserves early attention in the AVIF inspection path. F3 (`windows-sys` 0.61.2 against 0.101.0) has low direct security weight and a high upgrade cost; F5 (patch lags `syn`, `svgtypes`, `icu_locale`) is routine; F6 (`rustc` 1.99.1 against 1.100.1, `cargo-deny` 0.20.2 against 0.22.3) is tooling currency. No upgrade, pin change or D-DEP approval is authorised by this plan.
- **Evidence recording and reporting precision (REV notes N1 and N2).** Future Actor-operated verification orders persist raw logs and verbatim command transcripts (§1); a reference-only oracle record is no longer sufficient. Security statements report the raw-query and applicable-after-triage advisory counts with the query time, and host step outcomes are reported per host with host-inapplicable skips distinguished.
- Integration target drift or a correction touching another stream requires re-review before promotion.

### 4.8 Live currency, support and pin-authority obligations (r5, from accepted M1-01 evidence)

These are live obligations carried from the accepted M1-01 currency and support evidence (`708c7f369d432cb333fca0a96d76e671f489af4b:.docs/reports/S11/rev-m1-01-r2/execution-report.md`, findings F1 to F6). They are remaining work, not a completed register: each has an accountable Actor and a deadline gate, none is disposed, and **no upgrade, pin change, manifest or lockfile edit, or D-DEP approval is authorised by this plan**. Any remedy that changes a dependency requires a separate order and the applicable Owner decision, with fresh A1 evidence at its own exact revision and time (§1). The six baseline pin-authority gaps are not duplicated here: they remain the separate MCA decision D-PIN-01 (S50), which receives F1 and F4 as priority input (`.docs/assignments/D-PIN-01-MCA-01.md` r3; S50 record_revision 3); the obligations were independently confirmed at `59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`.

| ID | Live obligation (accepted evidence) | Accountable Actor | Deadline gate | Authority status |
|---|---|---|---|---|
| F1 | Archived upstream `linebender/svgtypes` (`archived: true`, last push 2026-11-13); pin 0.16.1 is one patch behind the pre-archive release 0.16.2; the crate re-parses untrusted SVG attributes in `graphic_svg_inspection.rs`. Bounded disposition: retain the pin with recorded rationale, move to 0.16.2, move to a maintained fork or replacement, or vendor. | MCA disposition (priority input to D-PIN-01, S50); Owner for any dependency change; EX only under a separately authorised order | Recorded **no later than the authorisation of M6-01** integrated A1 supply-chain assurance (J6 inherits it); no SVG-inspection code-bearing order may extend reliance on the pin without that disposition | Not disposed; no change authorised |
| F2 | `comrak` 0.56.0 against 1.4.0 — a major version behind in the security-sensitive Markdown parser position (no advisory applies to 0.56.0). Disposition: retain with rationale, or commission an upgrade order with a behaviour review against the pinned CommonMark and GFM corpora and fresh A1 evidence. | MCA disposition; Owner for the dependency change; EX under a separately authorised order | Disposition recorded **before M1-05 is authorised** (M1-05 works on the Markdown profile this parser implements, so a later major upgrade would invalidate its evidence); at the latest before M6-01 | Not disposed; no change authorised |
| F3 | `windows-sys` 0.61.2 against 0.101.0 — large breaking-series gap, low direct security weight, high upgrade cost. | MCA and the M6-01 supply-chain assessment; Owner for any change | Disposition recorded with the M6-01 evidence; no earlier order required | Not disposed; no change authorised |
| F4 | `oxideav-avif` 0.0.18 against 0.0.20 — two pre-1.0 releases behind in five weeks; parses untrusted AVIF input in `graphic_avif_inspection.rs`; also the charter decoder gap under D-PIN-01, so it deserves early attention. | MCA D-PIN-01 assessment (priority input routed at r5); Owner for any dependency change | Disposition or explicit MCA re-affirmation of continued use recorded **before M1-06 is authorised**, and at the latest before M6-01 | Not disposed; no change authorised |
| F5 | Patch-level lags `syn`, `svgtypes`, `icu_locale` — routine. | M6-01 A1 and currency evidence; EX under a separately authorised order if changed | Recorded in the M6-01 currency evidence; no separate order | Not disposed; no change authorised |
| F6 | Toolchain pins: `rustc` 1.99.1 against 1.100.1 (one stable release behind) and `cargo-deny` 0.20.2 against 0.22.3 (two minor versions behind; a scanner that is behind may lack newer detection behaviour). | EP tooling planning with M6-01; Owner for any toolchain change | Scanner currency recorded with every authorised A1 evidence and assessed at M6-01; no toolchain change without separate authority | Not disposed; no change authorised |

These obligations were independently confirmed at the closure confirmation (`59ccf556798519129788c7e9b3e23b125b15d364:.docs/reports/S11/rev-m1-01-closure/execution-report.md`) and are tracked only as remaining work: none is disposed, no change is authorised, and an obligation leaves this table when its disposition or remedy is recorded, accepted and verified.
