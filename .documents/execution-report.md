# Execution report

**Work item:** the current wip-plan — close the two N135 acceptance issues before the route ledger: browser-origin ambiguity in the host validator, and one immutable parsed snapshot binding the address, ownership, visibility and route-literal passes.

```text
status=COMPLETE
bounded_outcome=N135-BROWSER-NUMERIC-HOST-REFUSAL-ONE-SOURCE-DIGEST-BOUND-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `84fdb0683e789e778f87c7916465950c883ad1bd` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `92a58af1ed1af43af18d57b03d3ba535acd1769f` |
| Technical: documentation synchronization | `2879d20` |
| Technical: both corrections and the extended gate | **`108e2880a11698f3745420e2034d6a841cad18a7`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**. `main` carries documentation only, with no `crates/`, `Cargo.lock` or asset delta from this run.

## 2. Two-host verification

Technical run **`46611774097`** at `108e288`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142518560454` | success |
| `verify (windows-2025)` | `142518560310` | success |
| `avif-reference-oracle` | `142518559978` | success |

The extended N135 gate — eleven cases plus the authentic-versus-mutated verifier — is **step 52 success on Ubuntu and step 54 success on Windows**. N134 stays step 51 / 53, the real-tree architecture step (58 / 59) passed unchanged at `edges=198`, both `cargo-deny` gates (9 / 10) and the Ubuntu byte-for-byte reproducible release comparison (68) passed. No security, architecture or existing gate was relaxed, and no new CI step was added: the existing N135 step was extended in place.

## 3. Correction 1 — a browser must reach the origin this boundary validated

The canonical ASCII host is exactly the string a browser hands to its IPv4 parser, so that parser now runs on it: the WHATWG URL Standard's **"ends in a number"** test and **IPv4 parser** are applied to the normalised UTS #46 output, and a host a browser reads as an address is accepted **only** when it already spells that address in canonical dotted-decimal form.

* **Refused now** (`numeric-host-ambiguous`): `127.1`, `1.2.3`, `2130706433`, `0x7f000001`, `0x7f.0.0.1`, `0177.0.0.1`, `1.2.3.04`, `1.2.3.256`, `999.1.1.1`, `1.2.3.4.5`, `example.999`, `123` — and the full-width spellings `１２７.１` and `０x７f.0.0.1`, which prove the check runs on the **normalised** output rather than only on authored text. Previously `127.1` and `999.1.1.1` were accepted as independent DNS origins, so two validated origins could collapse in ordinary browser navigation; now there is exactly one spelling per address.
* **Preserved**: canonical dotted-decimal IPv4 (`192.0.2.10`, `0.0.0.0`, `1.2.3.4`, `255.255.255.255`), bracketed IPv6 (still parsed by `std` and re-rendered compressed), and every genuine non-numeric DNS name (`example.org`, `1a.example`, `a1b2.example`, `xn--bcher-kva.example`, `1.2.3.4.example`).

The rule is a faithful transcription of the specified algorithm — radix selection by spelling (`0x` hex, leading `0` octal, else decimal), the per-part octet bound, the widening of fewer than four parts into the trailing octets, and a hard failure for overflow, empty parts, more than four parts or a non-numeric part. A failed parse fails the whole host rather than falling back to a name, exactly as a browser fails the whole URL, so no un-visitable origin can be validated. No dependency was added: `idna` still canonicalises, and the address classification stays in-project.

## 4. Correction 2 — one immutable parsed source, bound by digest

`manifest_site_snapshot.rs` (new) owns the exact supplied bytes, their checked SHA-256 (reusing the accepted `sha256_media_worker_bytes_v1`, no new dependency) and the one candidate parsed from them:

* `SiteManifestSourceV2::adopt` hashes **and** parses once; a parse refusal yields no source at all, so a digest can never exist for bytes that were refused.
* `SiteManifestSourceV2::integrate` derives the **address index**, the **ownership graph and R20 visibility ledger** and the **N134 route literals** from that one candidate, plus per-Site views.
* `IntegratedSiteSnapshotV1` has **no public constructor** and no setter, so a caller-supplied index, ledger, page set or digest cannot be combined with it: "separately supplied unrelated indexes" is unrepresentable, not merely refused.
* Revision identity is the **source digest**, never the Entity identifier. The integration checks that the route literals carry the source digest before returning, `ensure_same_source` refuses any other revision, and two revisions of `acme` are provably distinct.

**No second implementation.** The accepted R21/R22/N134 bodies were refactored onto one shape-neutral `ManifestSourceFactsV1` view (entity, ledger, counts, digest, and the 1.0.0-only root landing). The 1.0.0 public entry points — `parse_manifest_visibility_snapshot_v1`, `build_manifest_route_visibility_policy_v1`, `validate_manifest_unicode_route_literals_v1` — keep their signatures and results and now delegate to the same bodies, so a 2.0.0 source is validated by the *same* graph, ledger, policy and Unicode algorithms. A 2.0.0 manifest has no root landing (`global_landing: None` is the true v2 fact, not an omission); each binding's landing is validated by the address index and, additionally, a landing Page with no public representation is refused as `landing-not-eligible` instead of becoming a silent not-found entry.


## 5. Evidence

**N135 — eleven cases, both hosts.** The nine accepted cases are unchanged; two were added:

* `n135_10_browser_numeric_host_ambiguity` — 14 ambiguous numeric spellings refused (including two normalized full-width forms), four canonical IPv4 literals and six legitimate non-numeric DNS names or bracketed IPv6 accepted, and `127.0.0.1` beside `127.1` proves the ambiguous twin is refused before any index comparison.
* `n135_11_one_source_binds_address_visibility_and_route_literals` — digest, byte length and Entity from one adopted source; route literals carrying that same digest; two Sites with the **same** local route string on disjoint prefixes each keeping their own literal (v2 Site isolation, no cross-Site merge); the same Entity at a different revision with a different digest and `ensure_same_source` refusing it as `mixed-snapshot`; an unsafe claim refusing the whole snapshot as `unsafe-character`; an unselectable landing refused as `landing-not-eligible`; the 1.0.0 snapshot, policy, route literals and explicit migration still building from v1 bytes; and six constant-`false` authority claims.

**Gate authenticity.** The Linux gate step body was extracted from the workflow and executed unmodified against the real captured log: `n135_gate authentic=accepted`, `n135_gate mutation=rejected`, exit 0. Four altered copies were rejected — a removed case, forged collision acceptance, forged authority/partial claims, and forged numeric or mixed-snapshot acceptance.

**Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`):** `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` clean; `publication_manifest` **29 passed / 0 failed** (24 v1 cases plus five N134, unchanged); `site_addressing` **11 passed / 0 failed**; `check-architecture` legal at `packages=4 targets=40 files=85 edges=198`; `cargo build --workspace --release --locked` success; `cargo-deny 0.20.2` `advisories ok`, `bans ok`, `licenses ok`, `sources ok`.

## 6. Limits and remaining issues

* **No local Windows execution** — this checkout has no MSVC linker, so the Windows proof is the hosted `windows-2025` job. Ubuntu was executed locally as well as hosted.
* **Pre-existing local-only failures** — `cargo test --workspace` still fails here only in the suites that require the disposable snapshot filesystems the Ubuntu job provisions, every one at the documented `SOLO_TEST_SOURCE_FS_ROOT` precondition; they pass in the hosted Ubuntu job.
* **Not delivered, not claimed** — the complete route ledger, request resolution and redirects, canonical-URL and metadata generation, request-locale negotiation, whole-manifest semantic validation, HTTP delivery, publication, release and deployment all remain open `R04` work. A configured prefix is validated against other prefixes, not yet against Page routes. **The IDNA/UTS #46 evidence remains the accepted base-host case set**, not the full `IdnaTestV2.txt` corpus; and the WHATWG IPv4 behaviour is proven by the representative matrix in `n135_10`, not by a corpus conformance run. Both are separate, unproven work and are reported rather than implied.
* **Not merged** — no release, deployment, provider activation, DNS action, branch, tag or pull request was created.

## 7. Changed paths

**Technical branch (`92a58af..108e288`)** — `.documents/**` (updated wip-plan, Site addressing contract, delivery plan, report), `.github/SECURITY.md`, `.github/workflows/rust-verify.yml` (N135 step extended to eleven cases and four mutations on both hosts), `crates/solo-adapters/src/lib.rs`, `crates/solo-adapters/src/manifest_site_addressing.rs` (browser numeric host refusal), `crates/solo-adapters/src/manifest_site_snapshot.rs` (new), `crates/solo-adapters/src/manifest_visibility_bridge.rs` (shared parts + facts view), `crates/solo-adapters/src/manifest_route_visibility_policy.rs`, `crates/solo-adapters/src/manifest_unicode_route_literals.rs`, `crates/solo-adapters/tests/site_addressing.rs`.

`Cargo.toml`, `Cargo.lock`, `deny.toml` and the architecture allowlists are **unchanged** by this run: no dependency was added.

**`main`** — this report. Nothing else.

## 8. Outcome facts

```text
browser_numeric_host_ambiguity_closed=true
canonical_ipv4_ipv6_and_dns_preserved=true
normalised_output_checked=true
one_immutable_parsed_source=true
source_digest_revision_identity=true
address_visibility_route_literals_same_source=true
separately_supplied_indexes_unrepresentable=true
v1_entry_points_and_migration_preserved=true
n135_eleven_cases_two_host_verified=true
n134_preserved=true
dependencies_added=0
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

