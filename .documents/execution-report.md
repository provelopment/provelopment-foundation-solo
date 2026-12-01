# Execution report

**Work item:** the current wip-plan — establish the versioned manifest-bound concurrent Site addressing foundation, with safe canonical URL/IDNA validation and a global nonoverlapping binding index.

```text
status=COMPLETE
bounded_outcome=R04AB2-SITE-ADDRESSING-CONCURRENT-BINDINGS-IDNA-GLOBAL-INDEX-N135-TWO-HOST-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `cebaa2342eb357f478ba9abad2e5ec1856698917` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `247ee47f3380a9a243eac1ca9b1386474cd463da` |
| Technical: documentation synchronization | `ab9ec14` |
| Technical: Site address foundation and the N135 gate | `398d726` |
| Technical: line-ending-independent pin evidence (see §5) | **`92a58af1ed1af43af18d57b03d3ba535acd1769f`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only, with no `crates/`, `Cargo.lock` or asset delta from this run.

## 2. Two-host verification

Final technical run **`46605808188`** at `92a58af`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142498171111` | success |
| `verify (windows-2025)` | `142498171261` | success |
| `avif-reference-oracle` | `142498170662` | success |

The new N135 gate — the nine cases plus the authentic-versus-mutated verifier — is **step 52 success on Ubuntu and step 54 success on Windows**. N134 stays step 51 / 53 success. The real-tree architecture step (58 / 59) passed with the measured count re-pinned from `edges=191` to `edges=198`, and the refusal self-test still reports `cases=29` with 23 forbidden and 5 legal fixtures, so no rule was relaxed. The Ubuntu byte-for-byte reproducible release comparison (step 68) and both hosts' `cargo-deny 0.20.2` gates (step 9 / 10) passed.

## 3. What was implemented

**Versioned manifest transition.** `publication_manifest.rs` keeps `1.0.0` byte-for-byte and adds `2.0.0` as a second **versioned root shape of the same parser**: one shared byte preamble and strict `serde_json` reader (`read_declared_root`), one `DeclaredNode` model, one closed-key helper, one `build_entity` tree. Only the root address section differs — root `base` is replaced by `siteBindings` plus an optional `defaultSite`, and only `schemaVersion` moves to `2.0.0`; `propertyRegistryVersion` and `platformAssetLibraryVersion` stay `1.0.0`. A 1.0.0 manifest is never read as 2.0.0, `base` in a 2.0.0 document is an unknown key, and there is no second parser, second serving policy or second address authority.

The authored half proves exactly the closed shape and ownership: every binding names an authored Facet/Site, **every authored Site carries exactly one binding**, duplicates are found on a sorted owner list, `defaultSite` names an authored Site, and `landing` is a Page of *its own* Site. Refusals name owners (`siteBindings[facet=main,site=corporate]`), never array indices, so they read the same whatever order the array used. Aliases keep the accepted 0–8 budget.

**`manifest_site_addressing.rs`** (new, 1134 lines) is the one address authority and is pure: no file, socket, DNS lookup, provider, handle or global. It canonicalises every canonical base and every alias with the pinned `idna` UTS #46 implementation — `Uts46::to_ascii` with `AsciiDenyList::STD3`, `Hyphens::Check` and `DnsLength::Verify` — and builds **one global index**. Not one IDNA rule is transcribed by hand.

* **Origin identity** is the RFC 6454 origin: scheme, canonical host and effective port, with `:443`/`:80` collapsed into the scheme default and never rendered. Upper-case and full-width host spellings, U-label and A-label spellings, and a trailing slash all collapse into one value, which is why an alias that says the same thing as its canonical base is refused rather than accepted as migration cover.
* **Prefix grammar** is `[a-z][a-z0-9-]*`, 0–5 segments, no `.`/`..`, no percent escape, no empty segment; the first segment may not be a reserved product namespace. Prefix identity is compared through the same pinned NFC → full default case folding → NFC key the N134 route preflight uses (`pinned_fold_key_v1`), so the address boundary instantiates no second Unicode profile.
* **Collisions are whole-candidate and order-independent.** Claims are grouped by origin, then sorted by segment vector, owner and alias ordinal, and each is compared with its immediate predecessor. Descendants of a prefix are contiguous in that order, so every identical or ancestor/descendant pair is detected — including the origin root overlapping any prefix — and the refused pair does not depend on the authored order. Sibling disjoint prefixes are allowed and different origins may reuse any path.
* **Unsafe input is refused, never repaired**: credentials, query, fragment, backslash, control/space/bidi-format characters, percent escapes, dot segments, empty segments, bad ports, trailing-dot hosts, malformed IPv6 literals and non-`http(s)` schemes.

**Explicit migration.** `migrate_v1_single_site_address_v1` turns one 1.0.0 `base` into one binding, preserving the canonical base, every alias in authored order and the landing Page, and inventing **no** `defaultSite`. It refuses what it cannot represent rather than approximating it: more than one authored Site (one legacy base cannot address several, and guessing an allocation is forbidden), a locale-bearing landing (2.0.0 landings are Site-local Page IDs, so dropping the locale would silently change the preferred representation), a foreign Entity and an undeclared Page. The migrated set is a proposal: `validate` runs the same authoritative pass, which is how a legacy `base` that only passed the 1.0.0 shape test is refused after migrating.

**Dependencies.** Exactly the two roots the archived charter §6A.7 selects by version: `idna =1.1.0` and `idna_adapter =1.2.2`, no default features plus `alloc`/`compiled_data`, so the UTS #46 tables come from the same tracked, locked, in-process ICU4X 2.4.0 Unicode 18 / CLDR 49 data the route preflight already uses. The adapter's `icu_normalizer`/`icu_properties` 2.2+ requirement resolves onto the 2.4.0 family already locked: **no second ICU4X version, no second Unicode version, no native library, no I/O**. `Cargo.lock` grew by exactly 23 lines (two packages and their edges); `smallvec` stayed at its existing single version; `deny.toml` is untouched. The two audited architecture allowlists grew by those two roots (15 → 17 direct, 82 → 84 closure).


## 4. Evidence

**N135 — nine cases, both hosts.** `n135_01` bare and prefixed origins, `:443`/`:80` collapse, trailing-slash normalization and a preserved non-default port. `n135_02` three concurrent Sites over two origins, sibling prefixes on one host, one Site ID reused under two Facets, and the parser's missing/duplicate/foreign-owner refusals. `n135_03` explicit default, absent default and an unbound default refused at both layers. `n135_04` three aliases over four origins, same-manifest binding lookup, the eight-alias budget and an authored-exact duplicate alias. `n135_05` a 23-entry unsafe table — scheme, missing host, credentials, query, fragment, double slash, dot segments, percent escapes, wrong-case prefix, reserved namespace, space, six segments, port 0 / 70000 / empty, trailing dot, broken IPv6, STD3 underscore, bidi and control characters, backslash — each with its own closed refusal and no echoed authored text, plus a legal prefixed origin accepted so the table is not vacuous. `n135_06` normalized duplicates, root and deeper nesting, `/a` versus `/a-b` siblings, three distinct-origin reuse cases, an alias shadowing another Site's canonical base, and IDNA A-label/U-label duplication. `n135_07` non-transitional IDNA (`bücher` → `xn--bcher-kva.example`, `faß` → `xn--fa-hia.de`, `例え` → `xn--r8jz45g.example`), IPv6 compression and IPv4 literals, declaration-order independence with a stable refused pair, determinism, the locked pins, and six constant-`false` authority claims. `n135_08`/`n135_09` the migration's preserved identity and address, and its four refusals plus the post-migration refusal of an unsafe legacy base.

**Gate authenticity.** On Ubuntu the gate step body was executed locally against the real captured log: `n135_gate authentic=accepted`, `n135_gate mutation=rejected`, exit 0 — a removed case, forged collision acceptance and forged authority/partial claims were all rejected.

**Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`):** `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` clean; `cargo test -p solo-adapters --test publication_manifest --locked` **29 passed / 0 failed** (the 24 v1 cases and the five N134 cases, unchanged); `cargo test -p solo-adapters --test site_addressing --locked` **9 passed / 0 failed**; `check-architecture` legal at `packages=4 targets=40 files=84 edges=198`; `check_architecture_fixtures` 35 passed; the CI tripwire 1 passed; `cargo build --workspace --release --locked` success.

**Security gate:** the pinned `cargo-deny 0.20.2` reports `advisories ok`, `bans ok`, `licenses ok`, `sources ok` — 0 errors and 0 warnings in every class — and the hosted jobs re-ran the same gate green on both hosts.

## 5. The one RED run, and what it taught

Run **`46604105504`** at `398d726` was **RED** and is preserved in history rather than rewritten: Ubuntu and the AVIF oracle passed, Windows failed at the workspace test step on **one** case — `n135_07`, `the lock must pin idna 1.1.0`. The cause was a defect in my own evidence, not in the product: the test read `Cargo.lock` and matched `name = "idna"` followed by a newline, and a Windows working copy terminates that file with CRLF while the tracked blob is LF. The repair compares content rather than a host's line terminator, and adds two stronger assertions: that the adapter pulled no second `icu_normalizer` or `icu_properties`, so `multiple-versions = "deny"` still sees a single ICU4X family. The fix was proven under a deliberately all-CRLF working copy (`crlf_lines=826`, case ok, then restored) before it was pushed. Nothing was skipped, silenced, amended or force-pushed.


## 6. Environmental limits and remaining issues

* **No local Windows execution.** This checkout has no MSVC linker, so the Windows proof is the hosted `windows-2025` job, not a local claim. Ubuntu was executed locally (WSL, the same pinned `1.99.1` toolchain) as well as hosted.
* **Pre-existing local-only failures.** `cargo test --workspace` fails here in 113 cases across exactly the seven suites that require the disposable snapshot filesystems the Ubuntu job provisions (`snapshot_proofs`, `graphic_asset_read`, `platform_asset_read`, `r02c_seed`, `source_read`, `source_set_candidate`, `media_worker_host_smoke`), every one of them the documented `SOLO_TEST_SOURCE_FS_ROOT` precondition and none of them in the parser, address, N134/N135, architecture or tripwire targets. They pass in the hosted Ubuntu job.
* **Not delivered, and not claimed.** The complete route ledger — which scopes every Page, locale, entry and alias claim to its bound Site, applies the prefix once and checks the final address space against reserved product endpoints — request resolution and redirects, canonical-URL and metadata generation, locale negotiation, whole-manifest semantic validation, HTTP delivery, publication, release and deployment all remain open `R04` work. A configured prefix is validated against other prefixes, not yet against Page routes. A 1.0.0 manifest is not silently accepted as 2.0.0; the transition stays explicit.
* **One documentation nit left alone.** `main`'s `.github/SECURITY.md` still cites the retired `.documents/Architecture/ARCHITECTURE.md` path, which this branch repaired with an exact archived-charter commit link. Repairing it on `main` is outside this run's authorized write and is reported rather than done; it is a one-line change whenever the Owner wants it.
* **Not merged.** No release, deployment, provider activation, DNS action, branch, tag or pull request was created. The technical branch stays unmerged.

## 7. Changed paths

**Technical branch (`247ee47..92a58af`)** — `.documents/**` (the Site addressing contract, updated wip-plan, architecture, delivery plan, accepted ledger and report), `AGENTS.md`, `.github/workflows/rust-verify.yml` (two N135 steps, re-pinned edge count), `Cargo.lock` (+23 lines), `crates/solo-adapters/Cargo.toml`, `crates/solo-adapters/src/lib.rs`, `crates/solo-adapters/src/manifest_site_addressing.rs` (new), `crates/solo-adapters/src/manifest_unicode_route_literals.rs` (the shared fold key), `crates/solo-adapters/src/publication_manifest.rs` (the 2.0.0 shape), `crates/solo-adapters/tests/site_addressing.rs` (new), `crates/solo-cli/tests/architecture_checks/graph.rs`.

**`main`** — this report. Nothing else.

## 8. Outcome facts

```text
site_address_bindings_2_0_0_implemented=true
single_strict_parser_versioned=true
global_nonoverlapping_address_index_verified=true
idna_1_1_0_pinned_and_locked=true
idna_adapter_1_2_2_pinned_and_locked=true
uts46_conformance_evidence=accepted_base_host_cases
explicit_v1_to_v2_migration_implemented=true
migration_refuses_unrepresentable_legacy_address=true
n135_nine_cases_two_host_verified=true
n134_preserved=true
architecture_allowlists_updated_by=2_roots
route_ledger_implemented=false
request_resolution_implemented=false
prefix_versus_page_route_collision_checked=false
request_locale_negotiation_implemented=false
whole_manifest_semantic_validation=false
http_delivery_implemented=false
publication_authority=false
public_route_authority=false
derived_output_publication=false
redirect_authority=false
release_authority=false
deployment_authority=false
r04a_open=true
r04b_open=true
r04c_open=true
r04d_open=true
r03c_open=true
stage03_open=true
```

