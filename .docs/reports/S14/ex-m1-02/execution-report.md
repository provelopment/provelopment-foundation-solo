# Execution report — EX M1-02 physical mapping/no-overwrite and independent candidate framing (S14, attempt 1)

## 1. Run identity, authority and scope

- **Role / class / milestone / stream / attempt:** EX, Standard implementation+evidence order, M1-02, stream S14, execution attempt 1. Mode `local-only`. This run executes `.docs/assignments/M1-02-EX.md` r1 **AUTHORISED** with `.docs/handoffs/HO-M1-02-EX.md`; it grants no integration, deployment, release or `main`-promotion authority and no self-acceptance.
- **Authority consumed:** EP authorisation at `seaop/communication@c21094e0c32cb30b29e8775ea5e5206eda87271a` (the live communication tip at entry, equal to the dispatch pin), issued on the independent REV readiness decision ACCEPT WITH CONDITIONS at `24349e730f7c47a251e69f5f22a8b39019985063:.docs/reports/S14/rev-m1-02-ready/execution-report.md` whose sole condition **C1** is discharged in the assignment. S14 `record_revision: 3` (`authorised`, actor EX, attempt 1, `candidate_sha: null`) was read from the pinned publication and is **not** written by this run.
- **Base (immutable for this order):** `solo-wo-118-avif-v4-r01@cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`, tree `6ba6d6b5447624e006340540ff59856074e23fe5`. Verified at entry: the base resolves with that exact tree, single parent `eb6b8b6aa9896c18bb31efcbf5e54005980c4897`, and equals the live remote tip of `solo-wo-118-avif-v4-r01`. No target drift.
- **Candidate:** `solo-wo-m1-02-r01`, allocated and **absent** locally and on `origin` at entry, created by this run only from the base. Final tip and tree in §7. No force-push, no history rewrite, no integration, no advancement of `solo-wo-118-avif-v4-r01` (still `cbfc2ffe`), `seaop/communication` (still `c21094e0`) or `main` (still `7b36b249`).
- **Model route:** `MODEL RECOMENDED: deepseek-v4.1-flash` (Owner direction). The model, provider, exact catalogue tag, entitlement and credits actually serving this session are **not observable from inside the run** and are not claimed; no catalogue check, provider fallback or provider switch was performed and no paid processing was incurred (G09; `.seaop/skills/model-allocation/SKILL.md`). Every observation below derives from Git objects, the local filesystem, the pinned toolchain and the unchanged free `rust-verify` workflow.
- **Host:** Microsoft Windows NT 10.0.26300.0; PowerShell 7.7.1; .NET 11.0.1; git 2.56.0.windows.3; `cargo 1.99.1 (5f94df478 2026-08-27)`, `rustc 1.99.1 (58cf8f9c3 2026-10-13)` from the pinned `rust-toolchain.toml` channel `1.99.1`; `gh 2.103.2` for the authorised free-CI dispatch only.
- **Framework integrity at entry:** `.seaop/manifest.json` at `c21094e0` declares version `0.9-pilot` and 32 entries; SHA-256 over the **raw Git blob bytes** of every declared path gives **32/32 matches, 0 mismatches**. A match proves integrity, not authority or readiness.

### What this run did not do

No production change (the module is byte-identical to the base, see §6). No edit to any other module, test, crate root, shared harness, fixture, corpus, `Cargo.toml`/`Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `.github/workflows/**` or governance record. No dependency change, workflow or trigger edit, paid runner/service, deployment, release or `main` promotion. No native-primitive change (`source_read_native.rs` untouched). No record retirement, no plan or state write, no self-acceptance.

## 2. Execution environment: how the exact technical base and candidate source were contained

The permanent private project root holds the **governance** tree: `HEAD b0541a2` on `seaop/communication`, with the five pre-existing tracked `.docs` deletions and other Actors' untracked retained reports. The technical tree at `cbfc2ffe` is **not** checked out there (`crates/` is absent on disk; `git ls-tree cbfc2ffe` shows it in the object store only). A cargo build therefore cannot run in place, and checking the base out into that working tree would have destroyed unrelated work.

The lawful containment used — no clone, no `git worktree`, no alternate project root, no destructive checkout:

1. an isolated index `GIT_INDEX_FILE=.temp/ex-m1-02/materialise.index` seeded by `git read-tree cbfc2ffe…` (reads objects only);
2. `git -c core.autocrlf=false -c core.eol=lf checkout-index -a -f --prefix=.temp/ex-m1-02/work/`, materialising the exact base tree into run-owned scratch;
3. byte-exactness proven by `git hash-object --no-filters` against `git rev-parse cbfc2ffe:<path>` for a sample including the production module, `lib.rs`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, the M1-09 test and `AGENTS.md`: **7/7 identical**;
4. the new test file authored inside that scratch tree, with `cargo fmt` and `cargo metadata` run there and `CARGO_TARGET_DIR` plus `TEMP`/`TMP`/`TMPDIR` redirected into `.temp/ex-m1-02/`;
5. the candidate commit built **only** through Git plumbing (`git hash-object -w`, `read-tree`, `update-index --cacheinfo`, `write-tree`, `commit-tree`, `update-ref`) against a second isolated index `.temp/ex-m1-02/candidate.index`, so no working-tree or index operation touched the permanent checkout.

The permanent checkout's `HEAD`, branch, normal index, tracked deletions and untracked retained reports were untouched throughout; re-verified in §11.

**Local toolchain limit (recorded, not worked around).** This host has **no MSVC linker**: `cargo test -p solo-adapters --lib --locked --no-run` fails with ``error: linker `link.exe` not found``; no Visual Studio or LLVM installation is present and no build-script executables are cached. Compilation, clippy, the test targets, `cargo-deny` (also absent as a binary) and the release build therefore **cannot** run locally. They are recorded as **NOT RUN** on this host and supplied by the unchanged two-host `rust-verify` workflow at the exact candidate revision, which plan §1 designates as the command authority for the standard code-bearing gates and which the M1-09 integration review already accepted for this same host condition (IR-1). The one gate that needs no linker, `cargo fmt --all -- --check`, **was** run locally and passed at the final source (§8).

## 3. Candidate history and the three corrections

Every commit is a normal non-forced fast-forward on `solo-wo-m1-02-r01`; no commit was rewritten and no superseded run is hidden.

| Candidate | Tree | Run | Outcome and cause |
|---|---|---|---|
| `8c2eea3f1e541d8bfd5603db8862797fb0cb696a` | `5af81cff26d2bf78a235add7c0b5300fe5f71957` | 50785250335 | **failed** at "Strict lint (warnings are errors)" on both hosts: three clippy diagnostics in the new target (`chunks_exact` with a constant chunk size ×2; assertion on a constant) |
| `e84b41d885e3f8b29020701ac1f31ecdfdd573b4` | `34e26dc7d197f8dd8c84e2618a516c0e1b0b315d` | 50785827594 | **failed** at "Test (workspace, all targets, locked)" on both hosts: `the fixture candidate must unify: assets-refused: Package("port-refused-v3")` — the graphic-bearing fixture needs the confined inspector worker executable, which a `solo-adapters` test target cannot supply |
| `9505f692c784d783b6c3dee39858bb182f4a14cc` | `65c3d0d76a62cde9d8db0dcbe93393dc502335c2` | 50787370489 | **failed** at "Strict lint (warnings are errors)" on both hosts: one clippy diagnostic, an unattached doc comment left by the fixture change |
| `0b04b982a473869b7a1acd84a71ee4edfa6103fb` | `a89da36df8ce5502c0843967eb14a13e651ad823` | 50787908441 | **succeeded** on both hosts (first fully green run) |
| `129b9df017146f2df440db60f00698176a13ee17` | `52cf6fe3d327bd855bcdf71229146915bd79ea3c` | 50789902223 | **succeeded** on both hosts — the final candidate; adds one evidence line carrying the authored inventory text verbatim |

**Why the fixtures declare no graphic.** The accepted media path inspects every declared graphic through `ConfinedGraphicInspectAdapterV4::new(executable)`, so a payload-bearing artefact needs that worker to be a real running binary. Its approved workspace instance is `CARGO_BIN_EXE_solo-cli`, which exists only for the `solo-cli` package's own test targets; this order's permitted tests live under `crates/solo-adapters/tests/`, and the media-worker/NF-05 workstream is expressly out of scope. A placeholder path is refused, which run 50785827594 recorded. The fixtures therefore declare one Page and **no** graphic — exactly the accepted M1-09 NF-01 fixture shape — and the payload dimension is recorded in §9 as not exercisable rather than simulated.


## 4. What the new target establishes, and how the expectation is authored

One new integration target, `crates/solo-adapters/tests/publication_artefact_framing.rs` (1,313 lines), auto-discovered by cargo, with no crate-root edit and no shared harness. Six cases, each on its own uniquely named task-owned scratch tree, each printing one `m1_02 …` evidence line to the raw process stdout so the outcome reaches the job log.

**The expectation is authored, not derived.** The target contains its own canonical inventory serializer (`independent_body`, `independent_inventory`) and its **own SHA-256 implementation** (`mod independent_sha256`, FIPS 180-4). It never calls `inventory()`, `inventory_sha256()`, `publication_artefact_sha256_v1` or `html_sha256()` to build an expectation. Every digest it asserts is computed by that second implementation; the values it names come from the artefact's typed public accessors (`candidate_digest`, `manifest_sha256`, `pin_library`, `pin_catalogue`, `required_owners`, `pages`, `page.html`, `records`, `media`). Before use, the same algorithm and constants were validated offline against a Python twin checked with `hashlib` on three probes — the empty message, `abc` (both NIST vectors) and a 112-byte multi-block input — with three identical results.

**Caller-root configurations (C1).** `publication-default` and `publication-custom` are supplied as explicit path arguments beneath one isolated test-owned private parent; the twins are `publication-twin-a` and `publication-twin-b`. Nothing creates them ahead of the store: the store's exclusive create does, so "absent before, present after" is observed. No default, preference, discovery, resolution or fallback behaviour is added to the module and none is assumed by the test.

**The six cases**

1. `m1_02_ac2_ac3_default_root_accepts_an_independently_authored_identity` — AC2 positive and negative with AC3: the stored `inventory.txt` bytes are compared with the authored text, the authored digest is checked against the stored **body** (not the whole text) and the stored trailer is checked as the canonical trailer of that body; `load_expected(root, authored_digest)` accepts and the reload is compared field by field (candidate, manifest, pin, required owners, page owner/URL/origin/site-base/visibility/bytes); one character changed in the authored digest is refused.
2. `m1_02_ac4_nondefault_root_has_its_own_identity_and_no_fallback` — AC4: two artefacts with distinct manifests, candidates and inventories at `publication-default` and `publication-custom` under the same parent; each reloads against its own identity; each root refuses the other's expectation.
3. `m1_02_ac5_twin_roots_are_independent` — AC5: twin roots with distinct candidate, manifest and inventory digests and distinct Page bytes; cross-root loads refused in both directions.
4. `m1_02_ac6_occupied_and_foreign_roots_are_refused_without_writing` — AC6: an occupied root holding an owner file, a foreign `inventory.txt`, a directory and a nested file is refused, with the entry names and bytes and the parent's entry list recorded before and after; an untrusted parent stays a distinct fact; a root under an absent parent is refused as an adoption failure.
5. `m1_02_ac7_collision_and_mismatch_refusals` — AC7: seven tamper cases, each on its own byte-for-byte copy of one pristine store.
6. `m1_02_ac1_ac8_framing_constants_and_honest_capability_limits` — AC1/AC8: the profile and grants values against independent literals, the store layout names, all eight refusal tokens, no serving authority on the artefact or on a reload, and the honest host/`not-claimed` record.

## 5. Write boundary: base-to-candidate diff

```
git diff --stat     cbfc2ffe..solo-wo-m1-02-r01
 .../tests/publication_artefact_framing.rs | 1313 ++++++++++++++++++++++++++
 1 file changed, 1313 insertions(+)
git diff --name-status cbfc2ffe..solo-wo-m1-02-r01
A       crates/solo-adapters/tests/publication_artefact_framing.rs
```

Exactly one added path, no modification, no deletion, no rename. The production module is absent from the diff.

## 6. Production-delta decision: none, and why that is the correct outcome

`crates/solo-adapters/src/publication_artefact.rs` is **byte-identical** to the base: blob `5748f8590bbe86350ca7d6e46da0558bb905b6ec` at `cbfc2ffe` and at the candidate tip. The assignment's production-delta policy prefers a test-only candidate where the existing implementation already satisfies the contracts; this run found that it does, so no delta was manufactured. Concretely, the module already provides everything AC1–AC8 need and the new target exercises them without a production edit:

- `PUBLICATION_ARTEFACT_PROFILE_V1 = "solo.publication-artefact.v4"` and `PUBLICATION_ARTEFACT_GRANTS_SERVING_AUTHORITY = false`, both unchanged;
- the inventory layout, the `inventory-sha256` trailer, the digest algorithm and the trusted comparison order in `load_expecting` (store self-digest → caller expectation → canonical framing → declared validation → name sets → transfers → bounded second look), all unchanged;
- the eight refusal kinds with their stable tokens, and the store's `NativeError::Collision → ForeignRecord/"root-exists"`, `Unsafe → Io/"root-unsafe"`, `UntrustedParent → Io/"parent-untrusted"` mapping, all unchanged;
- the nine in-file artefact/store unit tests named in AC1, unmodified.

Reviewer note **N2** is honoured: the `store` rustdoc still understates an occupied-root refusal as `Io`, while the implemented and unit-tested result is `ForeignRecord/"root-exists"`. This target asserts the **implemented** kind and token (as the accepted test pins them) and neither changes the runtime kind nor edits that doc comment or the enum prose. Correcting stale prose remains a separate bounded documentation change outside M1-02.


## 7. Final candidate identity and remote readback

```
candidate branch   refs/heads/solo-wo-m1-02-r01
candidate commit   129b9df017146f2df440db60f00698176a13ee17
candidate tree     52cf6fe3d327bd855bcdf71229146915bd79ea3c
base commit        cbfc2ffe1162bb8c079b7e5c1478e08b9f079975
base tree          6ba6d6b5447624e006340540ff59856074e23fe5
commit chain       cbfc2ffe -> 8c2eea3f -> e84b41d8 -> 9505f692 -> 0b04b982 -> 129b9df0 (five commits, all non-forced fast-forwards)
test blob          4e3dd9373d4c0640ab3da2a65bcd03cfba8e1fe3  crates/solo-adapters/tests/publication_artefact_framing.rs
```

Remote readback after the final push (`git ls-remote --heads origin`): `129b9df0…  refs/heads/solo-wo-m1-02-r01`; `c21094e0…  refs/heads/seaop/communication` (unchanged); `cbfc2ffe…  refs/heads/solo-wo-118-avif-v4-r01` (unchanged); `7b36b249…  refs/heads/main` (unchanged).

## 8. Verification

### 8.1 Local (this host)

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` at the final candidate source | **PASS**, exit 0, no output |
| framework manifest, 32 declared entries, raw Git blob bytes | **PASS**, 32/32 SHA-256 matches, manifest `0.9-pilot` |
| materialised base tree vs Git objects (7 sampled paths) | **PASS**, 7/7 byte-identical |
| independent SHA-256 algorithm vs `hashlib` on 3 probes | **PASS**, 3/3 identical |
| `cargo test -p solo-adapters --lib --locked --no-run` | **NOT RUN** — `linker link.exe not found`; no MSVC/LLVM on this host |
| `cargo clippy`, `cargo test`, `cargo-deny`, `cargo build --release` locally | **NOT RUN** — same linker limitation; no `cargo-deny` binary |
| OSV advisory query over the locked graph (100 registry packages) | **PASS**, 0 raw findings, query time `2026-12-21T11:17:34Z` |

The local gate set is therefore limited by the host, exactly as recorded for M1-09 (IR-1). No gate was weakened or simulated in its place.

### 8.2 Two-host free CI at the exact candidate revision

Workflow validation **before** dispatch, at the candidate revision:

- `.github/workflows/rust-verify.yml` blob = `8933fb2f1e0363962b62d49339e501428059439a`, identical to the approved baseline;
- `on: workflow_dispatch` (no inputs) present; `push.branches: [main, solo-wo-118-avif-v4-r01]` only, so the candidate-branch push triggered **no** workflow;
- `permissions: contents: read`; no secrets; no write-capable, deployment, environment or release step; `persist-credentials: false`; pinned checkout action;
- `ubuntu-24.04` / `windows-2025` matrix, `fail-fast: false`, `timeout-minutes: 45`, no `continue-on-error`, no `|| true`, standard free hosted runners only;
- the event-conditioned `avif-reference-oracle` job does not run on a dispatch (and M1-02 needs no AVIF evidence).

Dispatch: `workflow_dispatch` with `ref = solo-wo-m1-02-r01`; the returned `headSha` equalled the candidate SHA on every run, including the final one (§8.3).

### 8.3 Final run

| Item | Value |
|---|---|
| run | **50789902223** (`https://github.com/provelopment/provelopment-foundation-solo/actions/runs/50789902223`) |
| head SHA | `129b9df017146f2df440db60f00698176a13ee17` (equal to the candidate tip) |
| run attempt | 1 |
| `verify (ubuntu-24.04)` | **success**, job `156737227053`, 73 steps |
| `verify (windows-2025)` | **success**, job `156737227625`, 73 steps |
| `avif-reference-oracle` | **skipped** (dispatch event; not required by this order) |

Per-host gate outcomes in that run (step numbers are the workflow's own; the run was created 2026-12-21T11:24:06Z by dispatch at 11:24:04Z and completed 11:34:35Z):

| Gate | Ubuntu | Windows |
|---|---|---|
| Format check | success (15) | success (15) |
| Strict lint (warnings are errors) | success (16) | success (16) |
| Test (workspace, all targets, locked) | success (17) | success (17) |
| Component security gate — cargo-deny 0.20.2 | success (9) | success (10) |
| Architecture checker on the real checkout | success (58) | success (59) |
| Architecture refusal self-test | success (60) | success (61) |
| Test-failure tripwire (normal + injected) | success (62) | success (63) |
| Release build (workspace, locked) | success (64) | success (64) |
| **Windows N102 isolation canaries (Windows only)** | skipped (56, host-inapplicable) | **success (56)** |
| **Windows N102 event-identity repeatability (Windows only, 12 runs)** | skipped (57, host-inapplicable) | **success (57)** |

The two N102 steps ran unedited and failure-propagating on the only host they apply to; the skip on Linux is host-inapplicable, not a pass. Both remain in force; nothing in this order relaxed the seven binding AC4 N102 resume conditions.

### 8.4 What the target itself reported

`tests/publication_artefact_framing.rs` ran on both hosts and returned `test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` (Linux 0.19 s, Windows 0.65 s in the preceding run; identical in the final run). The in-file artefact/store suite in the same run returned `test result: ok. 182 passed; 0 failed` (Linux) and `… 184 passed; 0 failed` (Windows) — the difference is host-gated unit tests, and it includes every AC1-named test. `crates/solo-cli` `governed_v2_package` ran inside the same workspace test step and passed.


## 9. Fresh A1 security and currency evidence at the candidate revision and time

Re-proved at the exact candidate revision and at verification time; nothing is deferred to M6.

- **Scanner:** `cargo-deny 0.20.2`, obtained through the workflow's own verified-archive route (pinned asset id, SHA-256 checked before extraction, version asserted, archive member names checked for escape).
  - Linux: archive sha256 `9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f`, run at 2026-12-21T11:12:55Z.
  - Windows: archive sha256 `975a22143262fd27476d19ee00c7af67978426e40e1dee94eed6bbade1cf87dc`, run at 2026-12-21T11:13:17Z.
- **RustSec database:** commit `6fe4086e32f60eab01f048dee05c271c9b681994`, fetched at run time (no `--offline`, no frozen or stale snapshot) with `yanked = "deny"`, `unmaintained = "all"`, `unsound = "all"`, `ignore = []`, `multiple-versions = "deny"`, `wildcards = "deny"`, `unknown-registry = "deny"`, `unknown-git = "deny"`.
- **Gate outcome:** `component security gate passed … advisories, bans, licenses and sources all ok on the unchanged locked graph` on **both** hosts. The workflow's adjacent negative probe (`RUSTSEC-2026-0009` / `time@0.3.46`) confirmed on Ubuntu that a known advisory is refused rather than ignored.
- **Independent advisory query:** OSV `querybatch` over **100** locked registry packages at their exact locked versions at **2026-12-21T11:17:34Z**: **raw advisory records = 0**, and therefore **applicable-after-triage = 0** (a version-exact query returns only advisories whose affected ranges include that version, so no further range triage was possible or needed). This is a version-exact advisory-database query, not a repository code search (RF-2). The raw response is saved as evidence.
- **R2 hold:** not triggered — no applicable critical or high advisory is known or found at this candidate revision. No dependency change was authorised or made, so nothing was remediated.
- **Currency obligations carried unchanged:** F1–F6 remain undisposed (F6 records that `cargo-deny 0.20.2` is itself two minor versions behind 0.22.3; this run used the pinned version and records the fact rather than changing tooling). This statement is a **time-limited snapshot at the candidate revision on 2026-12-21**, not a standing clearance.


## 10. AC1–AC8 evidence matrix

The identifiers below are the `m1_02 …` lines the target printed to the raw job log on **both** hosts; the digests were byte-identical across hosts, which is also a determinism observation.

| AC | What was required | What was executed and observed | Result |
|---|---|---|---|
| AC1 | v4 profile constant, `grants_serving_authority = false`, inventory layout/trailer, digest algorithm and trusted comparison order unchanged; existing artefact/store tests unmodified and green | Production module byte-identical to the base (blob `5748f859…` both sides); the target asserts the profile and grants values against its own literals and `MEDIA_DIRECTORY_V1 == "media"`, `INVENTORY_DIGEST_FIELD_V1 == "inventory-sha256"`; the nine named in-file tests plus the rest of the suite ran unmodified — 182 passed (Linux) / 184 (Windows) — and `governed_v2_package` passed in the same step | **PASS** |
| AC2 | expected inventory text and digest authored independently; positive accepted; one-character change refused | The authored text is produced by the target's own serializer and hashed by its own SHA-256 (validated against `hashlib`); the stored `inventory.txt` bytes were compared with it, the authored digest against the stored **body**, and the stored trailer against the authored body; `load_expected(root, authored)` accepted; a one-character change was refused `corrupt-record` / `expected-inventory-digest`. Digest `f81e291ab56e088b920f5bb148f2e55909928626493d82cdac47b46f30a8c7a7`; text in §10.1 | **PASS** |
| AC3 | preferred/default caller root `publication-default`, own expectation, exact bytes/digest/inventory/payload set | `m1_02 ac2_ac3 … root=publication-default pages=1 payloads=0 inventory_sha256=f81e291a… positive=accepted negative=corrupt-record/expected-inventory-digest`; the root was absent before the store and present after; the reload was compared field by field with the assembled artefact and its inventory re-derived independently | **PASS** |
| AC4 | nondefault caller root `publication-custom`, own expectation, no implicit fallback | `m1_02 ac4 … default_inventory_sha256=f81e291a… custom_inventory_sha256=b1247b5f… own_identity=accepted cross_expectation=corrupt-record/expected-inventory-digest`; distinct manifest, candidate and inventory digests; each root refused the other's expectation in both directions | **PASS** |
| AC5 | twin roots with distinct identities; cross-root loads refused `corrupt-record` / `expected-inventory-digest` | `m1_02 ac5 … twin_a_inventory_sha256=f81e291a… twin_b_inventory_sha256=b1247b5f… distinct_candidate=true distinct_manifest=true distinct_pages=true payloads=none[not-exercisable] cross_root=corrupt-record/expected-inventory-digest` — distinct candidate, manifest and inventory digests and distinct Page bytes; **payload bytes not exercised**, see §12 | **PASS with a recorded limitation** |
| AC6 | occupied/foreign root refused as `ForeignRecord` / `foreign-record` / `root-exists`, contents unchanged before and after; unsafe-root and untrusted-parent stay distinct | `m1_02 ac6 … occupied=foreign-record/root-exists occupied_contents=unchanged untrusted=io/parent-untrusted absent=io/adopt-parent unsafe=io/root-unsafe[preserved,covered-by-in-file-test]`; the occupied root held an owner file, a foreign `inventory.txt`, a directory and a nested file whose names and bytes and the parent's entry list were recorded before and after and compared equal — no overwrite, no partial adoption, no entry created | **PASS** |
| AC7 | duplicate-record, inventory-sha256, expected-inventory-digest, byte and length mismatch, foreign entry, missing record; no silent repair | `m1_02 ac7 … duplicate=duplicate-record inventory=corrupt-record/inventory-sha256 expectation=corrupt-record/expected-inventory-digest bytes=corrupt-record/page-0.html length=corrupt-record/page-0.html foreign=foreign-record/stray.bin missing=missing-record/page-0.html payloads=none`; seven cases on seven independent clones; the collision and stale-digest cases carried a **correct** trailer, so only a semantic check could refuse them; a repeat load refused identically and the pristine store still matched the authored artefact | **PASS** |
| AC8 | honest per-host reporting, host-inapplicable skips, no atomic-snapshot claim, NF-05 untouched | `m1_02 ac1_ac8 … profile=solo.publication-artefact.v4 grants_serving_authority=false reload_is_integrity_only=true nf05=open-GAP atomic_whole_tree_snapshot=not-claimed`; both hosts reported separately, the host-inapplicable steps are visible as `skipped`, nothing that did not run is reported as a pass, and neither the code nor this report claims an atomic whole-tree snapshot | **PASS** |


### 10.1 The exact independently authored inventory text and digests

Printed verbatim by the target on **both** hosts (newlines shown here as line breaks; the evidence line carries them escaped as `\n`). It is the text the target authored and compared byte-for-byte with the store's own `inventory.txt`, and the body whose SHA-256 it computed with its own implementation:

```
profile	solo.publication-artefact.v4
candidate	17413202da9082780f9e42db8b82ab5a3bfa8cd9f72333cfaeb53e26df24849f
manifest	c04faa499af49408c6c3743114113520cd2624116964a20de39a71235be96e0f
pin	1.0.0	ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7
required	level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001
page	0	level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001	https://example.org/en-001/home	https://example.org		public	85f63ebab34e9a2b391ef7f78c46b5c381cfc463d3fcfb35a99e0732d93905c2	324
inventory-sha256	f81e291ab56e088b920f5bb148f2e55909928626493d82cdac47b46f30a8c7a7
```

Field-by-field digest record for the default caller configuration (`publication-default`, fixture `Acme` / `https://example.org`):

| Value | Digest or value | Computed by |
|---|---|---|
| profile | `solo.publication-artefact.v4` | independent literal in the target |
| candidate digest | `17413202da9082780f9e42db8b82ab5a3bfa8cd9f72333cfaeb53e26df24849f` | read from the artefact's public accessor |
| manifest digest | `c04faa499af49408c6c3743114113520cd2624116964a20de39a71235be96e0f` | read from the public accessor |
| pin | library `1.0.0`, catalogue `ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7` | read from the public accessors; the catalogue digest equals the approved binding |
| required owner | `level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001` | read from the public accessor |
| Page 0 HTML digest | `85f63ebab34e9a2b391ef7f78c46b5c381cfc463d3fcfb35a99e0732d93905c2` over 324 bytes | **this target's own SHA-256 over `page.html()`** |
| payload entries | none (`payloads=0`) | fixture declares no graphic (§3) |
| **inventory body digest** | **`f81e291ab56e088b920f5bb148f2e55909928626493d82cdac47b46f30a8c7a7`** | **this target's own SHA-256 over the authored body** |

The nondefault configuration (`publication-custom`, fixture `Acme Twin` / `https://twin.example.org`, different Markdown body) authored body digest `b1247b5fe73255e626556b5d8a39fa56cddfa4c03edc240643bf6193c31923e5`. Both digests were **identical on Linux and Windows and identical across the two successful runs** (50787908441 and 50789902223), so the recorded pins are stable for this deterministic fixture.


## 11. Refusal contracts observed

No refusal kind, token or detail was changed, and none was asserted from prose where the implemented behaviour differs (N2).

| Kind | Token | Detail observed | Where |
|---|---|---|---|
| `ForeignRecord` | `foreign-record` | `root-exists` | occupied root, AC6 (store refused by the exclusive create itself) |
| `DuplicateRecord` | `duplicate-record` | the duplicated required owner | identity collision, AC7 case 1, with a self-consistent trailer |
| `CorruptRecord` | `corrupt-record` | `inventory-sha256` | stored inventory no longer matches its own trailer, AC7 case 2 |
| `CorruptRecord` | `corrupt-record` | `expected-inventory-digest` | wrong expectation, AC2 negative, AC4 (both directions), AC5 (both directions), AC7 case 3 |
| `CorruptRecord` | `corrupt-record` | `page-0.html` | stored Page bytes changed at constant length (AC7 case 4) and truncated (AC7 case 5) |
| `ForeignRecord` | `foreign-record` | `stray.bin` | entry in the payload directory the inventory does not name, AC7 case 6 |
| `MissingRecord` | `missing-record` | `page-0.html` | record the inventory names is absent, AC7 case 7 |
| `Io` | `io` | `parent-untrusted` | parent writable by group/others, AC6 |
| `Io` | `io` | `adopt-parent:<native detail>` | root beneath an absent parent, AC6 |
| `Io` | `io` | `root-unsafe` | preserved in the module and covered by the unmodified in-file test `a_root_beneath_a_symlinked_parent_is_refused_as_unsafe`; not re-created here (needs a host-level link or mount) |
| all eight | `unsupported-profile`, `incomplete`, `missing-record`, `corrupt-record`, `foreign-record`, `duplicate-record`, `malformed-inventory`, `io` | — | asserted as the documented stable spellings, AC1/AC8 |

## 12. Limitations, risks and things this submission does not claim

1. **The payload dimension of the twin-root definition is not exercised.** Both twins hold a graphic-free artefact (`payloads=none`), because a payload-bearing artefact needs the confined inspector worker executable that only `solo-cli`'s own test targets can supply and that the media-worker/NF-05 workstream owns. The identity dimensions that *are* exercised — candidate, manifest, inventory digests and Page bytes — are distinct, and cross-root loads are refused in both directions. This is recorded as a limitation of this order, not as a pass, and a reviewer may treat AC5's payload clause as unmet.
2. **`root-unsafe` is not re-created by this target.** It stays a distinct `Io` fact in the module and is covered by the unmodified in-file test; creating the host-level condition is out of scope here.
3. **No local compilation on this host.** Compilation, clippy, the tests, `cargo-deny` and the release build are supplied by the two-host CI at the exact candidate revision (plan §1 command authority; M1-09 IR-1 precedent). Only formatting, manifest integrity, tree fidelity and the advisory query were run locally.
4. **Model and provider are unobservable** (G09). No serving-model, tag, entitlement or credit attestation is made.
5. **NF-05 remains an open GAP** and the N102 fault remains an unproven risk with its mandatory gate intact; nothing here relaxes or resolves either, and no atomic whole-tree snapshot is claimed anywhere.
6. **The unit-test count differs by host** (182 Linux / 184 Windows) because some in-file tests are host-gated; both runs are green.
7. **Four CI runs were needed** (one success, three recorded failures). The failures are disclosed with their causes in §3; none is hidden, and no run was reported as a pass that did not pass.
8. **The recorded digests are pins for this deterministic fixture**, not a stability promise for other inputs.



## 13. Workspace, index, refs and scratch (state at publication time)

- **Workspace:** the one established permanent private project root (exact path only in the Owner return), alias `solo-ex-m1-02`. `git worktree list` shows **one** entry — no clone, no second worktree, no alternate project root was created, and the `D-1` precedent was not repeated.
- **Checkout preserved exactly as found:** `HEAD b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844` on `seaop/communication`; `git status` still reports exactly the five pre-existing tracked `.docs` deletions and the two untracked paths (`.docs/reports/`, `.docs/state/streams/S14.yaml`), unchanged in content. The **normal Git index was never written**: `git diff --cached --stat` is empty. Every read of pinned material came from Git objects, never from those stale working-tree copies.
- **Branches:** the only ref this run created or moved is `refs/heads/solo-wo-m1-02-r01` = `129b9df0…`. `seaop/communication` (local `b0541a2` / remote `c21094e0`), `solo-wo-118-avif-v4-r01` (`cbfc2ffe`) and `main` (`7b36b249`) are unchanged; no force-push, no reset, no clean, no stash, no restore sweep.
- **Remote-tracking refs (disclosed):** the five non-forced pushes updated the local remote-tracking ref `refs/remotes/origin/solo-wo-m1-02-r01`, which now equals `129b9df0…` = the remote branch. `FETCH_HEAD` was **not** written by this run (its mtime is `2026-12-21T10:37:54Z`, before the run began); no fetch was performed.
- **Scratch:** one run-owned directory, `.temp/ex-m1-02/` (≈44.7 MB at peak: the materialised base tree, the isolated indices, the redirected `CARGO_TARGET_DIR`, the inputs and the evidence). All child processes had `TEMP`/`TMP`/`TMPDIR` redirected into it, and no `*m1-02*` entry exists in the system temp directory. It is removed at exit and `.temp/` is verified empty; nothing of it is durable, and everything needed is published in this report and its evidence files. No other Actor's scratch, work or retained report was touched.
- **Indices:** two isolated index files under `.temp/ex-m1-02/` (`materialise.index`, `candidate.index`) were used through a scoped `GIT_INDEX_FILE`, cleared before any inspection of the normal index; the same scoped pattern is used to build this report's communication commit, and product files are never staged into it.

## 14. Route and what an independent review would need to check

- **Submission:** this published report plus the pushed candidate `solo-wo-m1-02-r01@129b9df017146f2df440db60f00698176a13ee17` (tree `52cf6fe3d327bd855bcdf71229146915bd79ea3c`). A pushed candidate without this report would not be a submission; both now exist.
- **Next actor: EP**, to arrange an **independent REV** outcome review under a fresh assignment. This run does not accept, close, integrate or promote anything.
- **Specific points a reviewer should test rather than trust:** that the expectation is genuinely independent (grep the target for `inventory()`/`inventory_sha256()`/`publication_artefact_sha256_v1`/`html_sha256()` — none appear in an expectation path; the only production digest call is the catalogue cross-check `sha256_media_worker_bytes_v1`); that the write boundary held (`git diff --name-status cbfc2ffe..129b9df0` is exactly one `A` line); that the digests in §10.1 are reproducible from the target on both hosts; and the limitations in §12 — in particular that AC5's payload clause is **not** exercised and that no local compile was possible on this host.
- **No integration authority follows** from this assignment or from any acceptance of this submission. `solo-wo-118-avif-v4-r01` must not be advanced, and `main` remains Owner-reserved (D-Target).

## 15. Evidence inventory published with this report

| File (under `.docs/reports/S14/ex-m1-02/evidence/`) | What it carries |
|---|---|
| `attested-inventory-text.txt` | the exact authored inventory text for the default caller configuration, with real tabs and newlines; its body hashes to `f81e291a…` under Python `hashlib` as well as under the target's own SHA-256 and the store's production digest |
| `m1-02-evidence-lines.txt` | every `m1_02 …` evidence line from the final run, both hosts, verbatim |
| `run-50789902223.log` | the final run's raw job log exactly as `gh run view --log` returned it — unmodified, ANSI colour escapes retained, 1.7 MB |
| `run-50789902223.json`, `jobs-50789902223.json` | final run metadata and the full per-job/per-step outcome list |
| `run-50787908441.json`, `jobs-50787908441.json` | the first green run's metadata and step list |
| `superseded-runs.txt` | the three superseded runs with the exact failing step and diagnostic |
| `diff-base-to-candidate.txt` | `git diff --stat` / `--name-status` of base..candidate, both trees, the production module blob at both ends, and the test blob |
| `commands-transcript.txt` | the verbatim command transcript of this run with exit codes |
| `osv-query-meta.txt`, `osv-query.json` | the advisory query: endpoint, method, exact query time, package count, raw and applicable counts |

Everything durable is here and in Git history; nothing depends on the run's scratch directory, which is removed at exit.

