# Execution report — REV M1-02 independent corrective readiness review (S14, readiness attempt 1)

## 1. Run identity, authority and scope

- **Role / class / milestone / stream / attempt:** REV, Standard **corrective readiness** review (not an outcome review of executed work), M1-02, stream S14, readiness-review attempt **1** of assignment revision `M1-02-REV-READY-02` r1. Mode `local-review+direct-docs`. It executes `.docs/assignments/M1-02-REV-READY-02.md` r1 **AUTHORISED** with `.docs/handoffs/HO-M1-02-REV-READY-02.md` and returns to EP.
- **Independence:** this session is distinct from the EP run that prepared the corrective order and from the EX that produced the reviewed candidate. No artefact under review was authored here. No self-review occurred.
- **Subject order under review (distinct from this assignment):** the M1-02 **corrective attempt 2** package — `.docs/assignments/M1-02-EX.md` **r2** (status **PENDING INDEPENDENT CORRECTIVE READINESS DISPOSITION — NOT AUTHORISED FOR EXECUTION**), the corrective block in `.docs/execution-plan.md` **r19** §4.2, and S14 `record_revision: 5`.
- **Consumed parent decision (binding input, not re-adjudicated):** `seaop/communication@b33810a566931cb9400cd42e8a498c09c0fae4d3:.docs/reports/S14/rev-m1-02-review/execution-report.md`, blob `84373e02783978b236247f902478ea2a3d6d9f3d` — **ACCEPT IN PART / ACCEPT WITH CONDITIONS**. AC1, AC2 (with its recorded exercised-shape limitation), AC3, AC4, AC6, AC7, AC8 satisfied; **AC5 partially satisfied with the payload-bytes clause UNMET**; E1 and E2 confirmed evidence-completeness defects of low materiality; corrective route **FEASIBLE WITH CONDITIONS**. That decision is preserved, not converted into unconditional acceptance, and no accepted criterion was reopened.
- **Model route (G09 disclosure):** `MODEL RECOMENDED: deepseek-v4.1-flash` per Owner direction. The model, provider, catalogue tag, entitlement and credits **actually serving this session are not observable from inside the run** and are **not** claimed. No catalogue check, provider fallback, provider switch, overage or paid processing was performed. The recommendation is not serving-model attestation.
- **Authorised writes:** this report slot only — `.docs/reports/S14/rev-m1-02-corrective-ready/execution-report.md` — plus the S14 state record at `record_revision: 6`, both published to `seaop/communication` by local Git with an isolated index. **No** build, `cargo fmt`/`clippy`/`test`, `cargo-deny`, advisory scan, architecture checker, tripwire, release build or CI dispatch; **no** product, test, fixture, manifest, lockfile, workflow, `deny.toml`, pin, plan, assignment or handoff write; **no** implementation of the correction, no new test target, no candidate branch or commit; no retirement; no acceptance, integration, deployment, release or `main` promotion.
- **Environment:** Microsoft Windows NT 10.0.26300.0; PowerShell 7.7.1; Git 2.56.0.windows.3; Python 3.13.17 (read-only manifest/inventory hashing in run-owned scratch; nothing installed). Date 2026-12-21.

## 2. Decision

**ACCEPT WITH CONDITIONS.**

The M1-02 corrective package is **ready for a separate EP corrective EX-authorisation decision** once the two binding conditions in §3 are discharged in an EP-published authorisation record. The package is the smallest lawful discharge of the residual AC5 payload-bytes obligation inside the exact one-file test-only boundary; its ancestry, branch route, write boundary, verification set, evidence-correction requirements, attempt accounting and preserved obligations are all correct and internally consistent.

**This decision is not empirical proof of the corrective property.** AC5's payload-bytes clause remains **UNMET** until an authorised EX demonstrates it and an independent review accepts it. No outcome here grants implementation, integration, closure, audit or release authority, and none authorises EX execution of its own force.

## 3. Binding conditions

Both conditions are to be discharged by **EP** by recording them in the corrective **authorisation** publication that re-issues `.docs/assignments/M1-02-EX.md` r2 as AUTHORISED. Neither condition is accepted work; neither may be discharged by the EX.

**C2-1 — The expected payload bytes must be independently sourced, not observed.** The order requires the expected payload bytes/length/digest to be independent of the derivation path under verification (AC5-P item 7) but does not name an admissible *source* for the bytes, while also permitting "an independently recorded fixed expectation with its derivation stated". That latitude is materially ambiguous on the clause M1-02 has already failed once, and would admit a golden captured from the artefact's own output. EP must record that the expected payload bytes are to be derived from the **repository-pinned approved fixture source bytes** through an **approved deterministic function upstream of the artefact under verification** — `solo_adapters::sanitize_svg_v1` is the identified feasible route (§7) — or an equally independent derivation, with the test computing the expected **length and digest with its own in-file SHA-256**; and that the confined inspector's observed output, `ArtefactMediaV1::output_sha256()`, `publication_artefact_sha256_v1`, `inventory()`, `inventory_sha256()` and `html_sha256()` must **not** be the source of any expectation.

**C2-2 — A canonicalisation mismatch must stop the order, not relax the expectation.** The byte-for-byte correspondence between the confined inspector's retained payload and the independently derived canonical bytes is **source-supported but unproven** (§7). EP must record that at the corrective candidate the EX must establish that correspondence empirically and, if it does not hold byte-for-byte, **stop and return to EP** under the order's existing stop conditions — and must not substitute a golden captured from the artefact or the inspector output, must not weaken item 3 or item 7, and must not introduce a mock inspector or confinement bypass.

**Discharge:** both recorded in the authorisation publication and the re-issued assignment before EX begins; the authorisation publication SHA and path pinned in the EX handoff. Until then the package is not ready for execution.

## 4. Entry validation (observed)

All checks were performed against **Git objects**, never the stale working tree (the permanent checkout is at `b0541a2` on `seaop/communication` with five pre-existing tracked deletions and a stale untracked `S14.yaml` at `record_revision: 2`; it was not read as authority and not modified).

| Item | Required | Observed |
|---|---|---|
| Repository | `provelopment/provelopment-foundation-solo` | `origin` fetch/push URL matches |
| Permanent root | one established checkout | `C:/Users/Sean/Documents/Provelopment/00.foundation-solo`; `git worktree list` shows **one** entry |
| Live communication tip | `74638ed3fad1e69c0ca7b0fe576c2c07f3cf8a60` | `origin/seaop/communication` = `74638ed3…` — **match** (not the consumed parent `b33810a5…`) |
| Parent of the EP publication | single parent = consumed decision | `74638ed3^` = `b33810a566931cb9400cd42e8a498c09c0fae4d3` — **match** |
| Reviewed candidate | `129b9df017146f2df440db60f00698176a13ee17`, tree `52cf6fe3…` | exact; single parent `0b04b982…`; live `origin` tip of `solo-wo-m1-02-r01` |
| Integrated base | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`, tree `6ba6d6b5…` | exact; branch tip unchanged |
| `main` comparator | `7b36b2495cc4f4132caf25705f8d8be5d03d2611` | unchanged |
| Framework manifest | `0.9-pilot`, 32 declared entries, SHA-256 over raw Git bytes | **32/32 matches**, 0 mismatches; declared set equals the exact live inventory (32 = 31 `.seaop` files + `AGENTS.md`; `manifest.json` is the excluded container); no missing, no extra, no duplicates |
| Assignment blob | `994f928eba100167198b79ec55bf51b636643bce` | exact |
| Assignment (readiness) blob | `f86bf358e2f3511f1593cbbeaa7c5065405de712` | exact |
| Handoff blob | `26082861073c4b4709b328de0884c2d4b255c587` | exact |
| S14 state | `record_revision: 5`, `submitted-for-readiness`, actor `REV`, `attempt: 2`, workspace `solo-rev-m1-02-corrective-ready` | exact match |
| S50 state | `record_revision: 5` untouched | `submitted-for-review`, actor `OWN`, unchanged |
| Exclusivity | no competing corrective readiness order | `.docs/assignments/` at the tip holds `D-PIN-01-MCA-01`, `M1-02-EX`, `M1-02-REV-READY-01`, `M1-02-REV-READY-02`, `M1-02-REV-REVIEW-01`; no corrective order is superseded or duplicated |
| Report slot | allocated and absent | `.docs/reports/S14/rev-m1-02-corrective-ready/` **absent** at `74638ed3` (the tip tree carries `ep-m1-02-corrective-preparation/`, `ep-m1-02-authorisation/`, `ep-m1-02-review-authorisation/`, `ex-m1-02/`, `rev-m1-02-ready/`, `rev-m1-02-review/`) |

A manifest hash match proves neither authority nor readiness and is recorded as an integrity check only.


## 5. RC1–RC12 disposition matrix

Each finding is this reviewer's independent observation, not a restatement of the EP record.

| RC | Disposition | Observation and references | Limitation / condition |
|---|---|---|---|
| **RC1** Predecessor, base and candidate-ancestry integrity | **MET** | `b33810a5…` and report blob `84373e02…` resolve; `129b9df0…` (tree `52cf6fe3…`) resolves, single parent `0b04b982…`, is the live `origin` tip of `solo-wo-m1-02-r01`; `cbfc2ffe…` (tree `6ba6d6b5…`) is unchanged on `solo-wo-118-avif-v4-r01`; `main@7b36b249…` unchanged; `74638ed3^` = `b33810a5…`. `git rev-list --left-right --count cbfc2ffe...129b9df0` = **0 behind / 5 ahead**; `git diff --name-status` = `A crates/solo-adapters/tests/publication_artefact_framing.rs`; `--stat` = 1,313 insertions, 0 deletions. The corrective route is one commit parented exactly on `129b9df0…`, non-forced, no rewrite. Cumulative `cbfc2ffe..<corrective>` is therefore 2 added / 0 modified / 0 deleted. | None. The corrective commit does not exist; its SHA is correctly never predicted. |
| **RC2** Preservation of authorised AC1–AC8 and C1 | **MET** | The order reproduces AC1–AC8 and the binding C1 definition unamended (assignment lines 14–25). AC5 is explicitly read *with* C1 to include distinct payload bytes and states that the clause "is the residual obligation this corrective order discharges". The accepted portions are stated as neither reopened nor made conditional on the correction. | None. |
| **RC3** Corrective scope and authority exactness | **MET** | Status is `PENDING INDEPENDENT CORRECTIVE READINESS DISPOSITION — NOT AUTHORISED FOR EXECUTION`; EX authority arises only after (i) this disposition, (ii) discharge of any condition in an EP record, (iii) a **separate** EP re-issue as AUTHORISED with a matching handoff. The technical delta is exactly one named new file; production delta is a stated hard zero; the prohibited list covers fixtures, dependencies, manifest, lockfile, workflows, gates, corpora, crate roots, shared harness, mock inspector, confinement bypass and other orders' files, with an explicit route back to EP if the property cannot be demonstrated inside the boundary. | None. |
| **RC4** Approved inspector executable availability and fixture suitability | **MET with conditions C2-1/C2-2** | `env!("CARGO_BIN_EXE_solo-cli")` is used by three existing targets in `crates/solo-cli/tests/` (`cli_smoke.rs:13`, `governed_v2_package.rs:34`, `media_worker_host_smoke.rs:19`), proving the variable is bound for integration targets of the package defining the binary. The run-50785827594 cause is independently corroborated by the attempt-1 evidence `superseded-runs.txt`: "the graphic-bearing fixture needs the confined inspector worker executable, which a solo-adapters test target cannot supply (the approved instance is `CARGO_BIN_EXE_solo-cli`, available only to the solo-cli package)". The boundary change therefore **genuinely removes** the limitation rather than merely asserting it. Two concrete approved fixtures are identified in §6. | The fixtures are approved and usable, but through the inspector their **stored payload is transformed**, so they are not suitable as *inspector-output* expectations. See §6–§7 and C2-1. |
| **RC5** Independent expected derivation and test-only feasibility | **MET with condition C2-1** | The inventory grammar is fully public and hand-authorable (`profile`, `candidate`, `manifest`, `pin`, `required`, `page`, `record`, `media`, `inventory-sha256`; `publication_artefact.rs:1307–1354`), and all value constructors are public. However `PublicationArtefactV1::assemble` is **private** (`publication_artefact.rs:1134`), so an external target cannot synthesise a payload-bearing artefact: it must go through `unify_candidate_v1 → from_candidate`, i.e. the real pipeline. That is feasible here precisely because the target now lives in `solo-cli`. Independent derivation of the expected payload is feasible via the public pure `sanitize_svg_v1` (§7). No new dependency is needed; the reviewed target already contains an in-file FIPS 180-4 SHA-256 precedent (`publication_artefact_framing.rs:52–58`). | Feasible, but only with an independently sourced expectation. See §7 and C2-1. |

| **RC6** Exact permitted file boundary and preservation guarantees | **MET** | Exactly one new file `crates/solo-cli/tests/publication_artefact_payload_framing.rs`. `crates/solo-cli/Cargo.toml` declares only `[[bin]] solo-cli` and the explicit `[[test]] check-architecture` (`harness = false`), so the new file is auto-discovered and **no manifest or lockfile change is needed or permitted** — confirmed by inspection. Byte-identical targets verified at the candidate: framing test `4e3dd937…`, production `5748f859…`, workflow `8933fb2f…`, `governed_v2_package.rs` `0e112f42…`. E1/E2 corrections go in the **new** slot; the attempt-1 slot is preserved unchanged. | No prohibition found unobservable or ambiguous. |
| **RC7** Verification completeness and lawfulness | **MET** | Names the targeted `cargo test -p solo-cli --test publication_artefact_payload_framing --locked`; the `solo-adapters` framing regression; `--lib` and `governed_v2_package`; and the full §1 gate set (fmt check, strict clippy, workspace all-targets tests, pinned `cargo-deny 0.20.2` fail-closed, architecture checker plus `--self-test`, tripwire normal and injected, locked release build, reproducibility). Requires two-host evidence from the **unchanged** workflow at the exact corrective candidate, and states that run `50789902223` is historical for `129b9df0…` only. Both mandatory gates appear by exact name and fail closed: `Windows N102 isolation canaries (Windows only)` (`rust-verify.yml:2610`) and `Windows N102 event-identity repeatability (Windows only, 12 runs)` (`:2651`), each raising on failure and asserting that named cases actually executed. | None. |
| **RC8** Workspace execution feasibility | **MET** | The recorded method — isolated `GIT_INDEX_FILE` seeded by `read-tree`, `checkout-index -a -f --prefix=<run-owned .temp>/` materialisation, reading from Git objects, candidate construction purely by plumbing (`hash-object -w`, `read-tree`, `update-index --cacheinfo`, `write-tree`, `commit-tree`, `update-ref`), non-forced push — is the method attempt 1 actually used successfully, and it supports the one-file commit boundary, local `cargo fmt`, and CI for two-host evidence, without moving `HEAD`, branch, normal index, tracked deletions or untracked retained work. No clone, worktree or alternate root; D-1 is expressly not approved and is not repeated. | Local build capability is host-dependent; NOT RUN must be recorded honestly and the authorised two-host CI supplies the gate evidence (IR-1 precedent). No Owner decision is required. |
| **RC9** E1/E2 corrective evidence requirements | **MET** | E1 is confirmed: `evidence/run-50787908441.json` contains `Unknown JSON field: "runAttempt"` plus the available-fields list, not run metadata; the order requires genuine authoritative retrieval with the command and exit code recorded and head `0b04b982…` verified, original preserved. E2 is confirmed: `evidence/commands-transcript.txt` stops before the final candidate; the order requires a **clearly labelled historical reconstruction** with no invented command lines, timestamps or exit codes and known facts separated from unavailable contemporaneous evidence, original not rewritten. The corrected five-run table matches the attempt-1 `superseded-runs.txt` exactly (`50785250335`/`8c2eea3f`, `50785827594`/`e84b41d8`, `50787370489`/`9505f692`, `50787908441`/`0b04b982`, `50789902223`/`129b9df0`; three failures, two successes). Complete contemporaneous capture is required for attempt 2. | None. |
| **RC10** Attempt accounting and status terminology | **MET** | The technical objective continues as **corrective attempt 2 of 3** of the same M1-02 identity, with no rename and no counter reset; this readiness review is attempt **1** of `M1-02-REV-READY-02` r1 and is explicitly distinguished from the technical counter. `status: submitted-for-readiness`, `attempt: 2`, `record_revision` 5 → 6 (a single increment). No claim of acceptance, integration, closure or release. | None. |
| **RC11** Record consistency | **MET** | Plan r19 §4.1/§4.2/§4.3/§4.5/§4.7, order r2, this assignment, the handoff and S14 `record_revision: 5` agree on scope, boundary, refs, slot, alias and next action. The remaining-work register holds **37** orders (counted: D-PIN-01, M1-02…M1-07, J1, M2-01…M2-03, J2, M3-01…M3-04, J3, D-Video, M4-01…M4-04, J4, M5-01…M5-03, J5, D-Release, M6-01…M6-04, J6, M7-01…M7-04), with no row added or removed. The records distinguish the **consumed parent publication** `b33810a5…` from the **current authorised communication publication** `74638ed3…`, and neither assignment nor handoff predicts the next SHA. No invented ref, target tip or integrated SHA. | None. |
| **RC12** Preserved obligations and explicit stop conditions | **MET** | NF-05 remains an open GAP (never a pass, never an M1-02 gate); F1–F6 untouched; D-PIN-01 / S50 `record_revision 5` unchanged (verified `submitted-for-review`, actor `OWN`); the N102 cause remains unresolved with **all seven** binding AC4 resume conditions present and unchanged in §4.9; both mandatory N102 gates named exactly and fail-closed; D-1, the model-framing framework matter, permanent-checkout reconciliation and the Owner-reserved D-Target and release decisions untouched; attempt-1 readiness, execution and review evidence preserved and not retired. The order's stop conditions are explicit (scope breach, fixture/dependency/workflow need, branch or checkout need, drift, absent two-host route, unusable inspector or fixture, refusal-contract conflict, any out-of-boundary edit) and route to EP rather than to scope expansion. | None. |


## 6. RC4 detail — concrete approved fixture candidates

The approved graphic inventory available to a `crates/solo-cli/tests/*` target is the installed Platform library at `platform/assets/` (copied into scratch by the reviewed `PlatformFixture`) plus the test fixture trees. The installed catalogue `platform/assets/catalogue-1.0.0.json` hashes to **`ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7`**, which is *exactly* the reviewed target's `APPROVED_CATALOGUE_SHA256` constant (`publication_artefact_framing.rs:46–47`) — an independent cross-check that the copied library is the approved one. It declares **81** assets.

Two concrete candidates, both `image/svg+xml`, 24×24, MIT-licensed Tabler donor icons declared in that approved catalogue:

| Property | Candidate A | Candidate B |
|---|---|---|
| Repository path | `platform/assets/icons/icon-about.svg` (mirrored at `crates/solo-cli/tests/fixtures/foundation-donor-icons/icons/icon-about.svg`) | `platform/assets/icons/icon-home.svg` |
| Git blob (mirror, candidate tree) | `c407077e4f849eaf536908a9ee444c4aa4752af4` | declared source sha `cb742a3b1aa0007ec0c3f26f898e5833c6e67476e136b8eae3c52e2f2c751b5c` |
| Catalogue record | id `icons/icon-about.svg`, sha `bf4377dff0aaaddf1676a4bb7292f90f1102f19daaca7021331ba6a191317c1c` | id `icons/icon-home.svg`, sha `cb742a3b…`, same MIME and geometry |
| Acceptance precedent | Inspected and accepted in the `media_worker_host_smoke` 81-icon whole-library proof, pinned by an aggregate digest | Same proof |
| Media-inspection route | Platform library port → confined SVG inspector (`ConfinedGraphicInspectAdapterV4`, child `CARGO_BIN_EXE_solo-cli`) → retention | Same |
| Source bytes vs stored payload | **Non-identity**: the stored payload is the approved **retained output** (canonical SVG), never the authored source | Same |
| Transformation affecting output | Canonicalisation: strict re-parse, attribute allow-table, `svgtypes` re-emission, decimal geometry, `<text>`→outlines, LF termination (`graphic_svg_inspection.rs`) | Same |
| Suitable for an independently established stored-payload expectation? | **Yes, by derivation** — `sanitize_svg_v1(source)` yields the canonical bytes upstream of the artefact; the test's own SHA-256 supplies length and digest | Same |

**Why the inspector is necessary and the transformation is proven.** `PublicationArtefactV1`'s only external construction path is `from_candidate`, and its payload bytes are documented as "the **approved retained output**, never the authored source" (`governed_graphic_delivery.rs:100`; `page_projection.rs:691`). The whole-library proof asserts `assert_ne!(record.source_sha256(), record.canonical_sha256())` (`media_worker_host_smoke.rs:9455–9456`), so source bytes and stored payload bytes are demonstrably different for these fixtures. Any claim that different *source* files necessarily yield different *stored payload* bytes is therefore correctly rejected by the order's non-substitute list, and requiring inequality to be asserted on **bytes read back from `media/`** is the right test.

**Smallest approved pair with the clearest contract.** The two 24×24 icon SVGs above are the smallest candidates with (i) complete catalogue declarations, (ii) an existing multi-run acceptance precedent on both hosts, (iii) a single deterministic transformation into a non-empty payload, and (iv) byte-exact independent reproducibility through the pure sanitiser. They are preferred over the AVIF fixtures, whose retained output is plane-derived and whose per-asset output digests are not published as approved fixtures.


## 7. RC5 detail — independent expected-payload and inventory derivation feasibility

**Feasible, and specifically so.** The decisive fact is that `sanitize_svg_v1` is a **public pure function** re-exported from `solo-adapters` (`lib.rs:163–168`) returning `SvgSanitizedV1`, whose `canonical()` yields the canonical bytes and whose `canonical_digest()` is documented as "the **parent-recomputable** SHA-256 of exactly the canonical bytes". That is an explicit invitation to independent derivation: the value is reproducible outside the module.

The admissible route is therefore:

1. read the approved fixture's source bytes from the repository-pinned path;
2. apply `sanitize_svg_v1` to obtain the expected canonical payload bytes;
3. compute the expected **length** and **digest** with the target's own in-file FIPS 180-4 SHA-256 (precedent: `publication_artefact_framing.rs:52–58`) — **not** `canonical_digest()`, **not** `ArtefactMediaV1::output_sha256()`, **not** `publication_artefact_sha256_v1`;
4. author the expected inventory text by hand in the exact public grammar (`publication_artefact.rs:1307–1354`), including the `record` and `media` rows, and hash it with the same in-file SHA-256;
5. run the real pipeline (`unify_candidate_v1` with `CARGO_BIN_EXE_solo-cli` → `from_candidate`), store, and assert the **stored** `media/` bytes, lengths and digests equal the independently derived values, then reload and cross-refuse.

This is **not** circular with respect to the functions under verification. The artefact's inventory, inventory digest, HTML digest and output digest are never the source of any expectation; the expectation is produced upstream, from repository-pinned bytes, by an approved deterministic function, and hashed by a second implementation.

**Why the alternatives fail.** `PublicationArtefactV1::assemble` is private, so a payload-bearing artefact cannot be synthesised from `ArtefactMediaV1::new` in an external target. Reimplementing the canonicaliser in the test would duplicate a large production component and is excluded by the boundary discipline. Pinning a digest or byte string captured from the artefact's or inspector's own output would be the circular expectation RC5 forbids, and no *existing approved* per-fixture canonical reference exists — the installed catalogue pins **source** digests only, and the whole-library proof pins only an aggregate constant.

**Residual empirical risk (C2-2).** Byte-for-byte identity between the confined child's retained payload and `sanitize_svg_v1`'s canonical bytes is strongly implied (same algorithm, same allow-table, documented host-independence of the canonical output, and the accepted whole-library proof) but is **not empirically demonstrated by this review**, which ran no test. The EX must establish it at the corrective candidate; if it fails, the order must stop rather than relax the expectation.

## 8. AC5-P twelve-item coverage assessment

The order's twelve requirements are individually necessary and, taken together, sufficient, and none is substitutable by the accepted attempt-1 evidence. Assessment of each against the feasible route of §7:

| # | Requirement | Assessment |
|---|---|---|
| 1 | Own genuinely payload-bearing artefact per root (non-empty payload set) | Achievable: a declared Platform icon yields exactly one retained payload. Correctly excludes the attempt-1 graphic-free shape. |
| 2 | Exactly one expected graphic payload per artefact, or a justified shape | Achievable; the escape clause is properly bounded by a recorded justification. |
| 3 | Unequal **stored** payload bytes, asserted on bytes read back from `media/` | Achievable and correctly specified; two different icons produce different canonical bytes. This is the clause the review found unmet and it is stated at the right strength. |
| 4 | Distinct candidate, manifest and inventory identities | Achievable (distinct manifests per root, as in the accepted AC4 pair). |
| 5 | Distinct Page bytes | Achievable. |
| 6 | Independently authored inventory text and digest | Achievable via the hand-authored grammar plus in-file SHA-256. |
| 7 | Independently established payload bytes, length and digest | Achievable via §7; **must** be sourced upstream, not from the artefact's output (C2-1). |
| 8 | Exact expected `media` and `record` rows matching stored `media/` listings | Achievable; the grammar and `media_file_v1` naming make the listing predictable. Explicitly closes the attempt-1 gap where the `record`/`media` branches were unexercised. |
| 9 | Own-identity reload of each root, compared field by field | Achievable via `load_expected(root, own_digest)`. |
| 10 | Two-direction cross-root refusal as `corrupt-record` / `expected-inventory-digest` | Achievable; the accepted AC4/AC5 evidence already proves the token for the same mechanism. |
| 11 | No fallback, leakage, substitution, overwrite or silent repair | Achievable; pre-existing/sibling entries can be recorded before and after. |
| 12 | Separate Linux and Windows evidence, one line per case per host | Achievable through the unchanged two-host workflow. |

**Caller-selected roots.** `publication-payload-a` / `publication-payload-b` are described as *recommended labels* beneath one isolated, private, uniquely named test-owned parent. They are caller-side labels only and introduce **no** new production root preference, resolution, discovery, fallback or configuration authority — consistent with the binding C1 definition, which remains operative and unchanged.


## 9. Corrective boundary and ancestry — exact verification

- **Permitted new technical file (exactly one):** `crates/solo-cli/tests/publication_artefact_payload_framing.rs`. Auto-discovered: `crates/solo-cli/Cargo.toml` declares `[[bin]] solo-cli` and the single explicit `[[test]] check-architecture` (`harness = false`); no other test target is declared, so **no Cargo manifest modification is required or permitted**.
- **Byte-identical objects, verified at `129b9df0…`:** `crates/solo-adapters/tests/publication_artefact_framing.rs` = `4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3`; `crates/solo-adapters/src/publication_artefact.rs` = `5748f8590bbe86350ca7d6e46da0558bb905b6ec` (identical at base and candidate, so production delta is genuinely zero); `.github/workflows/rust-verify.yml` = `8933fb2f1e0363962b62d49339e501428059439a`; `crates/solo-cli/tests/governed_v2_package.rs` = `0e112f42129f9772ebbd635a1f27662fa8a4bd48`.
- **Ancestry:** `129b9df0…` has exactly one parent, `0b04b982a473869b7a1acd84a71ee4edfa6103fb`; the branch `solo-wo-m1-02-r01` equals its remote tip. The requested corrective is one new commit parented exactly on `129b9df0…`, pushed non-forced. Expected `git diff --name-status 129b9df0..<corrective>` = exactly `A crates/solo-cli/tests/publication_artefact_payload_framing.rs`; expected `git diff --name-status cbfc2ffe..<corrective>` = exactly two added files, zero modifications, zero deletions.
- **Prohibitions consistent with the accepted state:** no new branch, no history rewrite, no force or `--force-with-lease`, no rebase/reset/ref deletion, no `gc`/prune of reachable objects, no production change, no fixture change, no dependency change, no manifest or lockfile change, no mock inspector, no confinement bypass, no attempt-accounting reset.
- **Verification of the E1/E2 boundary:** corrections go to the **new** slot `.docs/reports/S14/ex-m1-02-corrective/`; the attempt-1 slot `.docs/reports/S14/ex-m1-02/` with its twelve evidence companions is preserved unchanged.

## 10. Verification and workspace feasibility

**Verification set — complete and lawful on its face.** The targeted `cargo test -p solo-cli --test publication_artefact_payload_framing --locked`; the `solo-adapters` framing regression; `-p solo-adapters --lib` and `governed_v2_package`; then the §1 gates (fmt check, strict clippy with `-D warnings`, workspace all-targets tests `--no-fail-fast`, pinned `cargo-deny 0.20.2` with `deny.toml` fail-closed and no ignores, architecture checker and `--self-test` refusal self-test, gate tripwire normal and `SOLO_CI_INJECT_TEST_FAILURE=1`, locked release build, reproducibility where claimed). Two-host evidence must come from the **unchanged** `workflow_dispatch` at the exact corrective candidate; the workflow blob is verified equal to `8933fb2f…`; run `50789902223` is correctly declared historical for `129b9df0…` only and cannot substitute.

**Dispatch lawfulness, permissions, trigger, cost and side effects.** The workflow is a free GitHub-hosted matrix (`ubuntu-24.04`, `windows-2025`) with `permissions: contents: read`, `persist-credentials: false`, `fail-fast: false`, a `timeout-minutes` bound, no secrets and no write-capable, deployment, environment or release step; the order forbids a PR-to-trigger, a baseline push, a paid or larger runner, and the `avif-reference-oracle` job. Both mandatory N102 gates are identified by **exact name** and are fail-closed. There is no paid or deployment effect.

**Workspace method.** The isolated-index and Git-plumbing method recorded in the order is the method attempt 1 used successfully: `read-tree` into a scoped `GIT_INDEX_FILE`, `checkout-index -a -f --prefix=<run-owned .temp>/` materialisation, all pinned reads from Git objects, candidate construction by `hash-object -w` / `read-tree` / `update-index --cacheinfo` / `write-tree` / `commit-tree` / `update-ref`, and a normal non-forced push. It supports the one-file commit boundary, local formatting, and CI-based two-host evidence, without moving the permanent checkout's `HEAD`, branch, normal index, tracked deletions or untracked retained work, and without a clone, worktree or alternate root. Local build capability may be limited; that is correctly handled by honest NOT RUN recording plus the authorised CI. **No additional Owner workspace decision is required**, and D-1 is not repeated or silently granted.


## 11. E1/E2 corrective evidence assessment

Both defects were re-verified here directly against the published bytes, and both corrective requirements are achievable without fabricating history.

- **E1 verified.** `.docs/reports/S14/ex-m1-02/evidence/run-50787908441.json` contains `Unknown JSON field: "runAttempt"` followed by the tool's available-field list (`attempt`, `conclusion`, `createdAt`, `databaseId`, `displayTitle`, `event`, `headBranch`, `headSha`, `jobs`, `name`, `number`, `startedAt`, `status`, `updatedAt`, `url`, `workflowDatabaseId`, `workflowName`) — a field-selection error, not run metadata, exactly as recorded. The required correction (genuine authoritative retrieval for run `50787908441`, verified against head `0b04b982a473869b7a1acd84a71ee4edfa6103fb`, with the retrieval command and exit code recorded verbatim, original preserved) is feasible and lawfully obtainable: the same field list gives an admissible explicit selection.
- **E2 verified.** The attempt-1 `commands-transcript.txt` stops before the final candidate; the run/head facts it omits are independently available from `superseded-runs.txt`, `run-50789902223.json`, `jobs-50789902223.json` and the raw log, all of which are committed. A clearly labelled historical reconstruction supported by those authoritative sources, naming what is a known fact and what contemporaneous evidence is unavailable, is therefore achievable with **no** invented command lines, timestamps or exit codes.
- **Five-run narrative verified.** `superseded-runs.txt` discloses five runs with exactly the heads and outcomes in the order's table: `50785250335`/`8c2eea3f` failure (strict lint), `50785827594`/`e84b41d8` failure (confined-inspector executable), `50787370489`/`9505f692` failure (strict lint), `50787908441`/`0b04b982` success (superseded candidate), `50789902223`/`129b9df0` success (reviewed candidate) — **three failures, two successes**. The order's demand that no superseded result be presented as current, and that no run be reported as a pass that did not pass, is correct and satisfied by that record.

## 12. Preserved obligations (verified unchanged)

- **NF-05** remains an **open GAP**: never a pass, never converted into an M1-02 gate, never claimed as resolved.
- **F1–F6** currency and support findings are undisposed and carried; no upgrade, pin change or D-DEP approval is authorised by this package.
- **D-PIN-01 / S50** at `record_revision: 5` (`submitted-for-review`, actor `OWN`) — read and left unchanged; independent review still not arranged.
- **N102** cause remains **unresolved**. All **seven** binding AC4 resume conditions in §4.9 are present and unchanged: the gate stays mandatory and fail-closed; the fault stays an open unproven risk; any correction needs a separate authorised remediation order; any further reproduction needs a fresh bounded order with its own budget and stop rule; reopening triggers apply; canary position downstream of the component security gate is recorded; and the gate authorises no remediation, integration, closure or technical order.
- **Both mandatory gates**, by exact name and fail-closed, remain `Windows N102 isolation canaries (Windows only)` and `Windows N102 event-identity repeatability (Windows only, 12 runs)`.
- **D-1** workspace authority, the model-framing framework update, permanent-checkout reconciliation, and the Owner-reserved **D-Target** and release decisions are untouched. No new workspace authority is granted or silently assumed here.
- **Attempt-1 readiness, execution and review evidence** is preserved and **not retired**; no G11 retirement, no premature closure, no renamed objective, no attempt reset.
- **Execution plan remains r19** with **37** registered remaining orders; no order row added or removed.


## 13. Changed paths and publication mechanics

Published together on `seaop/communication` as one **non-forced fast-forward commit** parented on `74638ed3fad1e69c0ca7b0fe576c2c07f3cf8a60` (the publication SHA is reported in the Owner return, never predicted here):

- `.docs/reports/S14/rev-m1-02-corrective-ready/execution-report.md` — **added** (this readiness decision).
- `.docs/state/streams/S14.yaml` — **replaced**, `record_revision: 5 → 6`, status `accepted` (readiness disposition recorded), actor `EP`, `attempt: 2`, `candidate_sha` retained at `129b9df0…` as the reviewed corrective starting point, workspace `solo-rev-m1-02-corrective-ready`.

No other path, ref, product file, test, fixture, manifest, lockfile, workflow, gate or pin was changed. No record was retired. No assignment, handoff or plan revision was written by this run.

**Mechanics.** The two intended paths were authored inside the materialised `74638ed3…` tree, hashed with `git hash-object -w --path=…`, and committed through a scoped `GIT_INDEX_FILE` under `.temp/rev-m1-02-corrective-ready/index/` seeded from `74638ed3…`, so only those two paths differ. `GIT_INDEX_FILE` was cleared and verified unset before the permanent index was inspected. The push is a normal, non-forced fast-forward.

## 14. Limitations and outstanding risks

- **Observed:** every pin, blob, tree, ancestry fact, manifest hash, fixture identity, catalogue digest, workflow gate name, evidence file content, register count and record field recorded above.
- **Not run, and not claimed:** any build, `cargo fmt`, `clippy`, `test`, `cargo-deny`, advisory/OSV scan, architecture checker, tripwire, release build or CI dispatch; any implementation of the correction; any creation of the test target, candidate commit or branch. No AC5-P property is demonstrated by this run.
- **Source-supported but not empirically proven:** that the confined inspector's retained payload is byte-identical to `sanitize_svg_v1`'s canonical output for the chosen fixtures (C2-2); that a declared Platform icon declaration integrates cleanly through `unify_candidate_v1` on both hosts under the new boundary (though the accepted 81-icon proof makes this highly probable); that the two chosen fixtures yield unequal stored payload bytes on both hosts. These are the EX's to establish, then an independent reviewer's.
- **Open risks unchanged:** NF-05 GAP; N102 unresolved; F1–F6; D-PIN-01 awaiting independent review; `main` a divergent read-only comparator; D-1, model-framing and permanent-checkout reconciliation Owner-routed; the AC5 payload-bytes clause **UNMET** until lawfully discharged.
- **Remote-inspection effects (disclosed):** establishing the live tips may have updated remote-tracking refs (`refs/remotes/origin/*`) and rewritten `.git/FETCH_HEAD`. No local branch, `HEAD`, working tree, normal index or object was moved or deleted; the permanent checkout still reports `seaop/communication` at `b0541a2` with its five pre-existing tracked deletions and its untracked retained work.

## 15. Workspace, hygiene and parity

- **Workspace:** the one established permanent private project root (exact path only in the Owner return), operational alias `solo-rev-m1-02-corrective-ready`. `git worktree list` shows **one** entry; no clone, worktree, sibling clone or alternate root was created; D-1 was not repeated.
- **Entry state preserved:** `HEAD b0541a2` on `seaop/communication`; the five pre-existing tracked `.docs` deletions; the untracked retained `.docs/reports/` tree and untracked stale `.docs/state/streams/S14.yaml`; and the normal Git index — all exactly as found. All pinned inputs were read from the **Git object store** and materialised for reading only; no stale working-tree copy was used as authority.
- **Scratch:** one run directory `.temp/rev-m1-02-corrective-ready/` (materialised `129b9df0` and `74638ed3` trees, one read-only manifest verifier, isolated indices). It is removed and verified absent at exit; nothing was installed, no child process left running, and there is zero run-owned system-temp residue.
- **Parity:** the published tree carries exactly the two intended documentation changes on top of `74638ed3…` and no product material. Technical checkout content was never mixed with communication material.

## 16. Route

**Next Actor: EP.** EP consumes this disposition and may then either (a) discharge C2-1 and C2-2 in an authorisation publication and re-issue `.docs/assignments/M1-02-EX.md` r2 as **AUTHORISED** with a fresh `.docs/handoffs/HO-M1-02-EX.md`, allocating alias `solo-ex-m1-02-corrective` and slot `.docs/reports/S14/ex-m1-02-corrective/`, at S14 `record_revision: 7`; or (b) correct the package if it disagrees with a condition; or (c) route a `STOP` to MCA/Owner if a scope, design, authority, security or workspace blocker is identified.

This decision permits **only** an EP corrective EX-authorisation decision. It grants no EX, implementation, integration, deployment, closure, audit or release authority, and it does not accept the corrective property. M1-02 closure remains barred until the payload clause is demonstrated and independently accepted.

