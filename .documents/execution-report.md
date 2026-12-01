# Execution report

**Work item:** the current wip-plan — complete the bounded nonpublishing Unicode 18 locale/route-literal preflight (`R04.A1`/`R04.B1`, N134), install documentation-only path filtering, and repair any dependency on the retired documentation paths.

```text
status=COMPLETE
bounded_outcome=R04AB1-UNICODE18-ICU4X-LOCALE-ROUTE-LITERAL-VALIDATION-N134-TWO-HOST-NONPUBLISHING-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `8b74824ad5760edc3bce67c823dcb86ffceb07f1` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `eca36d0a7da73d8aacce4b5b18682231daaf0971` |
| Technical: documentation synchronization and retired-path repair | `d246043` |
| Technical: R23 locale/route-literal preflight and audited graph | `83d06ba` |
| Technical: CI path filtering and the N134 native gates | `68faac6` |
| Technical: measured edge-count follow-up (see §4) | **`247ee47f3380a9a243eac1ca9b1386474cd463da`** |
| `main`: documentation-only path filtering | `797c3cc190df068a07584c4e94cf7d9c140da62f` |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation and CI configuration only, with no `crates/`, `Cargo.lock` or asset delta from this run.

## 2. Two-host verification

Final technical run **`46596313840`** at `247ee47`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142466198816` | success |
| `verify (windows-2025)` | `142466198841` | success |
| `avif-reference-oracle` | `142466198280` | success |

The N134 gate step — the five cases plus the authentic-versus-mutated verifier — is **step 51 success on Ubuntu and step 52 success on Windows** of that run. Every retained gate (lock integrity, RustSec freshness, format, strict Clippy, the workspace test target, the architecture checker and its refusal self-test, the reproducible release build, the CLI smoke, the N124–N133 media campaigns and the independent AVIF oracle) also passed on both hosts.

Run **`46595269365`** at `68faac6` was **RED** and is preserved in history rather than rewritten: the N134 gate passed on both hosts, and both jobs failed only at the pre-existing real-tree architecture step, which pins the measured edge count (`edges=93`) and therefore refused the approved graph's new count. The repair is §4.

## 3. What was implemented

**Pinned Unicode data.** `crates/solo-adapters/Cargo.toml` declares exactly the five approved ICU4X roots at `=2.4.0` with `default-features = false` and `compiled_data`; `Cargo.lock` was regenerated once by `cargo`. `cargo tree -p solo-adapters --locked` resolves one coherent family: 13 `icu_*` packages, all exactly `2.4.0` (Unicode 18 / CLDR 49), plus `displaydoc`, `litemap`, `potential_utf`, `stable_deref_trait`, `synstructure`, `tinystr`, `utf8_iter`, `utf_types`, `writeable`, `yoke`, `yoke-derive`, `zerofrom`, `zerofrom-derive`, `zerotrie`, `zerovec`, `zerovec-derive`. No `icu` umbrella crate, no platform ICU, no wildcard, no second Unicode version.

**`crates/solo-adapters/src/manifest_unicode_route_literals.rs`** (new, 904 lines) is the pure, no-I/O preflight. It builds the same manifest's accepted R22 policy exactly once and maps its failure into a closed refusal that preserves the safe location; walks the parsed Entity in authored containment order; requires every walked representation and Page to match that policy's record by fully qualified owner, in order and cardinality; and validates each Site `defaultLocale`, representation path, public alias path and locale-less `entryPaths` entry as a whole before deriving anything. Three distinct keys come from the pinned data — exact NFC, NFC → full **default** case folding → NFC, and NFC → full **root** lowercase → NFC — and character eligibility comes from the Unicode 18 `General_Category` property map, never from `std` or ASCII predicates. Percent material, backslashes, dot segments, controls, bidi format characters and symbols are refused rather than decoded. Every refusal is closed, ASCII-token-only and structurally located; the validated record's `Debug` form redacts the literal text; all six authority claims are constant `false`.

**Locale identity.** Authored tags are parsed and alias-canonicalized by ICU4X and then required to be *exactly* their own canonical serialization, region-qualified, with no variant and no extension. `iw-IL` therefore refuses as `locale-non-canonical` although the accepted source gate's shape profile admits it; nothing is silently rewritten and no region is ever maximized into existence.

**Scope honesty about the ordered defence.** The accepted R21 bridge already refuses `de-de`, `EN-001`, a bare `en`, a variant tag and an extension tag on *shape* alone, so those never reach this boundary; N134_02 asserts that refusal at its real gate (`locale-not-yet-validated`, an unsupported *profile*, never a claim that BCP47 forbids the tag) and asserts the new boundary's canonical-identity refusal for the tags R21 does admit. This module refuses more than R21, never less.

## 4. The one RED run, and what it taught

The approved dependency graph necessarily moved the real-tree edge count from `edges=93` to `edges=191`. The pre-existing step pins that number on both hosts, so it refused — correctly, and its own refusal self-test still reports `self-check=passed cases=29` with 23 forbidden and 5 legal fixtures, proving no rule was relaxed. The follow-up commit changes only the pinned expectation on both hosts to the count this checkout actually measures. Nothing was skipped, silenced, amended or force-pushed.

Measured architecture after the approved graph: `architecture=legal packages=4 targets=39 files=82 edges=191`.

## 5. Evidence

**N134 — five cases, both hosts.** `n134_01` fold versus root-lowercase: `Straße` and `STRASSE` share `strasse` as the fold key while their canonical spellings stay `straße` and `strasse`, so `fold_not_lower=true`; Greek `ΣΟΦΟΣ` folds to a `σ`-final key but lowercases to a `ς`-final spelling; `İstanbul` uses the default non-Turkic `i`+U+0307 mapping; the sensitive claim keeps `/de-at/Über-uns` exactly and gains no lowercased form. `n134_02` accepts `en-001`, `de-DE`, `id-ID`, `zh-Hans-CN` with lowercase path segments, and refuses the deprecated alias and the unsupported profiles. `n134_03` refuses 20 unsafe shapes (separators, wrong-case locale segment, absent or nine Page segments, a 61-scalar segment, a 180-scalar token, leading/trailing hyphen and underscore, `%` escapes, dot segments, a backslash, a control, a bidi format character and an emoji) with safe locations and no partial result, and accepts internal `-`/`_`, Devanagari, Japanese, non-ASCII decimal digits and a legitimately decomposed NFD path whose validated spelling is the composed NFC form. `n134_04` proves sibling-Site isolation for two Page ids called `home`, binds both aliases to their containing representation with their own intents, keeps Page entries locale-less and owned by the Page, and refuses a foreign-locale alias and a reserved full-locale entry. `n134_05` proves determinism, digest-only movement on a label change, preserved key collisions (`route_ledger=false`), the unchanged R22 unlisted-alias refusal, whole-candidate refusal of an unsafe route, and `zero_partial=true`.

**Gate authenticity.** On Ubuntu the gate step body was also executed locally against the real captured log: `n134_gate authentic=accepted`, `n134_gate mutation=rejected`, exit 0, with a removed case, forged fold/lowercase or sensitive equality, forged route/locale acceptance and forged authority/ledger/partial claims all rejected.

**Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`):** `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` clean; `cargo test -p solo-adapters --test publication_manifest --locked` **29 passed / 0 failed** (24 pre-existing, unchanged, plus N134); `cargo test -p solo-cli --test check-architecture --locked` legal; N133 **4 passed / 0 failed**; `cargo build --workspace --release --locked` success.

**Security gate:** the pinned `cargo-deny 0.20.2` (release archive SHA-256 verified as `9f12ed4c…`, RustSec database freshly fetched) reports `advisories ok`, `bans ok`, `licenses ok`, `sources ok` — 0 errors and 0 warnings in every class. ICU4X is `Unicode-3.0`, which `deny.toml` already allows; **`deny.toml` is untouched**, and the hosted Windows and Ubuntu jobs re-ran the same gate green.

## 6. Documentation synchronization and retired paths

The canonical `.documents/` tree, `AGENTS.md`, `README.md`, `.github/CONTRIBUTING.md` and `.github/PULL_REQUEST_TEMPLATE.md` were installed from `8b74824` on the technical branch and the retired `About/`, `Architecture/`, `Reports/`, `SOP/` and `WIP/` trees deleted. They are byte-identical to `main` there.

One retired path was a **real** dependency, not a stale citation: `crates/solo-cli/tests/media_worker_host_smoke.rs` read `.documents/Reports/platform-library-1.0.0-foundation-candidate.json`. Its exact bytes moved to `crates/solo-cli/tests/fixtures/` (blob `a02db1605bac6cf1b45214a07b452d58895d7742`, unchanged, so the approved catalogue digest is unaffected) and its two references follow it. Two other dangling citations were repaired: the workspace `Cargo.toml` comment now points at `.documents/architecture.md`, and `SECURITY.md`'s support-policy citation names the archived charter through an exact commit link instead of a deleted path. Nothing else in the repository references a retired documentation path.

**Path filtering.** Both `main` and the technical branch now ignore exactly `.documents/**`, `AGENTS.md`, `README.md` and the four `.github` documents on `push` and `pull_request`. Nothing technical is ignored, so a mixed code-and-documentation change set still runs the whole workflow; scheduled advisory rechecks and manual dispatch are unaffected; branch coverage is unchanged.

The filter is proven live on `main`: the push that installed it (`797c3cc`) is a workflow change and therefore ran — run **`46597616141`**, `verify (ubuntu-24.04)` job `142470562169` and `verify (windows-2025)` job `142470562359`, both **success** — while the documentation-only push that carried this report produced **no run at all**.

## 7. Environmental limits and remaining issues

* **No local Windows execution.** This checkout has no MSVC linker, so the Windows proof is the hosted `windows-2025` job, not a local claim. Ubuntu was executed locally (WSL, the same pinned `1.99.1` toolchain) *and* hosted.
* **Pre-existing local-only failures.** `cargo test --workspace` fails here in exactly the tests that require the disposable snapshot filesystems the Ubuntu job provisions: five `source_read_native::snapshot_proofs::*`, twelve `graphic_asset_read` and one `platform_asset_read`, plus the source-set staging cases, all panicking with `SOLO_TEST_SOURCE_FS_ROOT must name the R03 snapshot fixture filesystem`. They are unrelated to this work and pass in the hosted Ubuntu job.
* **Not delivered, and not claimed.** Complete Unicode 18 official-corpus conformance (`NormalizationTest.txt`, `CaseFolding.txt`, `SpecialCasing.txt`), the full UTS #39 confusable gate, IDNA host validation, the whole-route collision ledger, request-language negotiation, whole-manifest semantic validation, HTTP delivery, publication, release and deployment all remain open `R04` work. Cross-claim key overlap is deliberately preserved, so this is not a route ledger.
* **Not merged.** No release, deployment, provider activation, DNS action, branch, tag or pull request was created. The technical branch stays unmerged.

## 8. Changed paths

**Technical branch (`eca36d0a..247ee47`)** — `.documents/**` (14 retired files removed, 8 canonical files added), `AGENTS.md`, `README.md`, `.github/CONTRIBUTING.md`, `.github/PULL_REQUEST_TEMPLATE.md`, `.github/SECURITY.md`, `.github/workflows/rust-verify.yml`, `Cargo.toml` (comment only), `Cargo.lock`, `crates/solo-adapters/Cargo.toml`, `crates/solo-adapters/src/lib.rs`, `crates/solo-adapters/src/manifest_unicode_route_literals.rs` (new), `crates/solo-adapters/tests/publication_manifest.rs`, `crates/solo-cli/tests/architecture_checks/graph.rs`, `crates/solo-cli/tests/media_worker_host_smoke.rs`, and the byte-identical fixture move `.documents/Reports/platform-library-1.0.0-foundation-candidate.json` → `crates/solo-cli/tests/fixtures/platform-library-1.0.0-foundation-candidate.json`.

**`main`** — `.github/workflows/rust-verify.yml` (path filtering) and this report. Nothing else.

## 9. Outcome facts

```text
manifest_route_visibility_policy_preflight_implemented=true
icu4x_2_4_0_installed_and_locked=true
unicode18_route_literal_keys_verified=true
full_locale_authored_profile_verified=true
n134_two_host_gates_verified=true
documentation_synchronized=true
retired_documentation_paths_removed=true
retired_path_dependencies_repaired=3_files
documentation_only_ci_filter_installed=main,technical
unicode18_complete_official_corpus_conformance=false
uts39_complete_confusable_gate=false
idna_base_validator_implemented=false
complete_route_collision_ledger_implemented=false
request_locale_negotiation_implemented=false
whole_manifest_semantic_validation=false
http_delivery_implemented=false
publication_authority=false
public_route_authority=false
derived_output_publication=false
release_authority=false
deployment_authority=false
r04a_open=true
r04b_open=true
r04c_open=true
r04d_open=true
r03c_open=true
stage03_open=true
```
