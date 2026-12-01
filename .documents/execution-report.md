# Execution report

**Work item:** the current wip-plan — close the two remaining N135 regression defects without disturbing the accepted architecture.

```text
status=COMPLETE
bounded_outcome=N135-QUALIFIED-OWNERSHIP-AND-SINGLE-NUMERIC-HOST-CLASSIFIER-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `10d9756a7bfe8bdc07555c1513d6dca2e02d541a` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `108e2880a11698f3745420e2034d6a841cad18a7` |
| Technical: documentation synchronization | `2bbbd89` |
| Technical: both defect corrections | **`0b1c71667697f7d44f168ec0839f292acdfbc06f`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**. `main` carries documentation only, with no `crates/`, `Cargo.lock` or asset delta from this run.

## 2. Both defects and their corrections

### Defect 1 — Site identity was matched without the Facet

`manifest_site_snapshot.rs` matched a **Site identifier** in two places where the owner must be fully qualified:

* **Landing eligibility** compared `site_id` and `page_id` but never `facet_id`, so a binding whose landing Page was wholly unlisted in its own Facet passed because an identically named Site and Page in a *sibling* Facet had a public representation. A landing that can never be publicly selected was therefore accepted — the exact failure the rule exists to prevent.
* **Per-Site route-literal counts** were keyed by `site_id` alone, so two Sites with the same identifier under different Facets shared one count and each reported the merged total.

Both now use one `QualifiedSiteKeyV1` — the Facet **and** the Site — and the landing test compares the ledger entry's full `facet_id`/`site_id`/`page_id`. The tree counts already compared the pair; they now derive from the same key, so a third unqualified comparison cannot creep back in. The other integrated views were re-checked: `IntegratedSiteV1::owner`, `IntegratedSiteSnapshotV1::site` (which compares the whole `SiteBindingOwnerV2`) and the address index are all fully qualified and were already correct.

### Defect 2 — two disagreeing numeric-host classifications

`is_ipv4_number` applied its own rule (`0x` followed by **at least one** hex digit) while `ipv4_number_value` followed the standard and read a bare `0x`/`0X` as zero. So `0x`, `0X`, `example.0x`, `1.0x` and `0x0` were classified as *not* numeric and accepted as DNS names that a browser resolves to `0.0.0.0`.

The duplicate rule is **deleted**. `ends_in_a_number` now applies the standard's two steps with one implementation: the all-ASCII-digits branch, then delegation to `ipv4_number_value`. The digit branch cannot be dropped — it is what catches an octal-looking `08`, which is classified numeric yet fails to parse — and the value branch is what makes a bare hexadecimal prefix numeric. Classification and evaluation can no longer disagree.

## 3. Two-host verification

Technical run **`46615819076`** at `0b1c716`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142532500525` | success |
| `verify (windows-2025)` | `142532500146` | success |
| `avif-reference-oracle` | `142532500061` | success |

The N135 gate — still eleven cases with the same authentic-versus-mutated verifier — is **step 52 success on Ubuntu and step 54 success on Windows**. N134 stays step 51 / 53, the real-tree architecture step (58 / 59) is unchanged at `edges=198`, both `cargo-deny` gates (9 / 10), `Test (workspace, all targets, locked)` (17) on both hosts and the Ubuntu byte-for-byte reproducible release comparison (68) all passed. No CI step was added, no gate relaxed, and no new evidence mechanism introduced: the existing step's pinned tokens were corrected to the true values.

## 4. The regression assertions catch the defects

The new assertions were run against deliberately re-introduced defects before the fix was accepted; each fails:

| Re-introduced defect | Result |
|---|---|
| Landing eligibility ignores the Facet | `n135_11 … FAILED` |
| Per-Site literal counts keyed by the Site identifier alone | `n135_11 … FAILED` on the count equality |
| Bare `0x` excluded from the numeric classification | `n135_10 … FAILED` (the refused set was accepted) |

New assertions in the existing cases:

* `n135_11` — identical Site **and** Page identifiers under two Facets, one public and one wholly unlisted: the unlisted landing is refused as `landing-not-eligible` (location `facet=regional,site=corporate`) even though its same-named sibling is public; with both public the manifest integrates and the two Sites report **independent** counts (1 vs 2 Pages, 1 vs 2 literals, 3 in total, never 3 each).
* `n135_10` — refused: `0x`, `0X`, `example.0x`, `1.0x`, `0x0`, `08`, `example.08` and the full-width `０x`; accepted: canonical IPv4 unchanged, and `0x.example` / `0123.example` prove a numeric-looking **leading** label is still a name because only the last label decides.

## 5. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` clean; `publication_manifest` **29 passed / 0 failed** (v1 evidence and N134 unchanged); `site_addressing` **11 passed / 0 failed**; `check-architecture` legal at `packages=4 targets=40 files=85 edges=198`; `cargo build --workspace --release --locked` success; `cargo-deny 0.20.2` `advisories ok`, `bans ok`, `licenses ok`, `sources ok`; the Linux gate step extracted from the workflow executed unmodified against the real log — `authentic=accepted`, `mutation=rejected`, exit 0.


## 6. Limits and remaining issues

* **No local Windows execution** — this checkout has no MSVC linker, so the Windows proof is the hosted `windows-2025` job; Ubuntu was executed locally as well as hosted.
* **Pre-existing local-only failures** — `cargo test --workspace` still fails here only in the suites that need the disposable snapshot filesystems the Ubuntu job provisions, every one at the documented `SOLO_TEST_SOURCE_FS_ROOT` precondition; they pass in the hosted Ubuntu job.
* **Unchanged scope limits** — the IDNA/UTS #46 evidence remains the accepted base-host case set, not the full `IdnaTestV2.txt` corpus, and the WHATWG IPv4 behaviour is proven by the representative matrix in `n135_10`, not a corpus run. The complete route ledger, request resolution and redirects, canonical URLs, request-locale negotiation, whole-manifest semantic validation and HTTP delivery remain open `R04` work, and a configured prefix is still validated against other prefixes rather than against Page routes. All of this is reported, not implied.
* **Not merged** — no release, deployment, provider activation, DNS action, branch, tag or pull request was created.

## 7. Changed paths

**Technical branch (`108e288..0b1c716`)** — `.documents/**` (updated wip-plan, delivery plan, report), `crates/solo-adapters/src/manifest_site_addressing.rs` (single numeric-host classifier), `crates/solo-adapters/src/manifest_site_snapshot.rs` (qualified Site key for landing eligibility and counts), `crates/solo-adapters/tests/site_addressing.rs`, `.github/workflows/rust-verify.yml` (pinned token values corrected to their true numbers).

`Cargo.toml`, `Cargo.lock`, `deny.toml`, the architecture allowlists and the public API surface are **unchanged**: no dependency was added, no type or signature moved, and the accepted v2 digest-bound snapshot, address validator and migration are untouched beyond the two corrected rules.

**`main`** — this report. Nothing else.

## 8. Outcome facts

```text
qualified_site_identity=true
landing_eligibility_facet_qualified=true
per_site_counts_facet_qualified=true
sibling_facet_public_landing_does_not_transfer=true
single_numeric_host_classifier=true
bare_hex_prefix_numeric=true
octal_looking_spelling_refused=true
leading_numeric_label_still_a_name=true
regression_assertions_proven_against_defects=true
n135_eleven_cases_two_host_verified=true
n134_preserved=true
architecture_edges=198
dependencies_added=0
public_api_unchanged=true
uts46_full_corpus_conformance=false
whatwg_ipv4_corpus_conformance=false
route_ledger_implemented=false
request_resolution_implemented=false
prefix_versus_page_route_collision_checked=false
request_locale_negotiation_implemented=false
http_delivery_implemented=false
publication_authority=false
public_route_authority=false
release_authority=false
deployment_authority=false
r04a_open=true
r04b_open=true
r04c_open=true
r04d_open=true
r03c_open=true
stage03_open=true
```

