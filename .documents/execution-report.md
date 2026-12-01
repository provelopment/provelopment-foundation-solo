# Execution report

**Work item:** the current wip-plan — the complete manifest-bound route-claim ledger, the numeric-host classification boundary, and the conformance-evidence position.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R24-COMPLETE-ROUTE-CLAIM-LEDGER-AND-NUMERIC-HOST-BOUNDARY-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `6abb6965a8e389ba8561b14cc5125d76304a1c9c` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `0b1c71667697f7d44f168ec0839f292acdfbc06f` |
| Technical: documentation synchronization | `94a24df` |
| Technical: ledger and numeric host | **`130b7b2f897d89c7d1c7758eb4a3754b83d8828b`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The complete route-claim ledger (R24.A)

New `crates/solo-adapters/src/manifest_route_ledger.rs`. `build_route_claim_ledger_v1` takes **one** `IntegratedSiteSnapshotV1` — no ledger, index, policy, claim set or boolean parameter — and derives every claim §6.2J.6 names:

| Claim kind | Source | Owner |
|---|---|---|
| `canonical-route` | one validated canonical literal | the representation |
| `public-alias-route` | one validated alias literal | the representation |
| `page-entry` | one validated locale-less `entryPaths` literal | the Page |
| `base-root` | the configured base entry | the Site |
| `base-alias-root` | every declared base alias | the Site |

Each claim carries its normalized origin, its final segments, the exact NFC path, the full-fold path and — for a public-insensitive claim only — the canonical public spelling. Every key comes from the accepted `pinned_fold_key_v1`, so the ledger instantiates no second Unicode profile, and the bound prefix is applied **exactly once** as `base.segments() ++ literal.segments()`; a repeated prefix is unrepresentable rather than checked.

**Collision rules now enforced, and only these.** Different origins never collide. On one origin:

* **identical final path** → refused, whatever the intents, because one path is one destination. This is what catches an alias equal to another Page's canonical path and an alias equal to its own canonical path.
* **caseless overlap** on the full-fold path → refused when an insensitive claim is present, and refused for any public/unlisted pair even when the public claim is sensitive. Two distinct sensitive spellings differing only in case are **accepted**, and two distinct exact unlisted spellings differing only in case are **accepted**, exactly as the charter permits.
* **reserved product namespaces** (`content`, `platform`, `contracts`) as the first final segment → refused.
* **another Site's base region** → refused when a claim equals or nests inside it.

There is no first-match priority, no longest-prefix rule and no order dependence. Claims are sorted by a structural key — origin, path, kind, intent, qualified owner — so a permuted manifest produces the *same* refusal naming the *same* two owners, which `n136_08` asserts directly. Any conflict refuses the whole candidate; nothing is repaired or partially returned. The ledger carries the source SHA-256, has no public constructor, and reports `false` for publication, public-route, HTTP, derived-output, release and deployment authority.

**Stated limit, not a claim.** The base-region rule is defence in depth: the accepted address index already refuses every equal, ancestor and descendant prefix on one origin, so through an accepted manifest no route claim can reach a foreign base region. `n136_07` proves that guarantee is real by showing the index refusing a root plus a nested prefix, and the module documents that the check is not load-bearing today rather than implying it is.

## 3. The numeric-host boundary (R24.B)

`ipv4_number_value` returned `None` when a lexically numeric hexadecimal or octal part exceeded `u32`, so `ends_in_a_number` classified `0x100000000` as a DNS name — a host every browser reads as numeric and then fails. Recognition and magnitude are now **separate facts of one parser**: `Ipv4NumberV1::{NotANumber, Overflow, Value}`. `Overflow` is numeric for classification and fatal for the parse, so the host is refused, never accepted as a name. The classification still delegates to that one parser plus the standard's all-digits branch, so `08` stays caught.

Refused: `0x100000000`, `0X100000000`, `example.0x100000000`, `4294967296`, `example.4294967296` and the full-width `０x１００００００００`. Still numeric-but-non-canonical, refused by the canonical-text rule rather than by a special case: `0xffffffff`, `4294967295`. No accepted host syntax was widened.

## 4. Two-host verification

Technical run **`46622475917`** at `130b7b2`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142555515794` | success |
| `verify (windows-2025)` | `142555515914` | success |
| `avif-reference-oracle` | `142555515915` | success |

On both hosts: `Test (workspace, all targets, locked)` step 17 success — which is where the eight new ledger cases run — plus the N135 gate (52 / 54), N134 (51 / 53), the real-tree architecture check (58 / 59) and the Ubuntu byte-for-byte reproducible release comparison (68). Both `cargo-deny` gates (9 / 10) passed. No CI step was added or relaxed: the only workflow change is the N135 numeric token moving from `22` to its true `30` in the three places it is asserted, including the mutation probe that forges it.

## 5. The assertions are proven, not assumed

Each new rule was disabled in turn and the corresponding case had to fail:

| Defect re-introduced | Result |
|---|---|
| `caseless_conflict` never conflicts | `n136_04_caseless_overlap_matrix … FAILED` |
| Identical final paths are not refused | `n136_03_canonical_route_collision_is_refused … FAILED` |
| Reserved namespaces are not checked | `n136_06_entry_collisions_and_reserved_namespaces … FAILED` |
| Overflow classified as a non-number again | `n135_10_browser_numeric_host_ambiguity … FAILED` |

The identical-path mutation exposed a genuine gap in the first draft: only the caseless pass caught `n136_03`, so the exact-path pass had no proof of its own. Two cases were added — a sensitive pair and an unlisted pair sharing one spelling — which only the exact rule refuses, and the mutation now fails as it must.

## 6. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` clean; `route_ledger` **8 passed / 0 failed**; `site_addressing` **11 passed / 0 failed**; `publication_manifest` **29 passed / 0 failed**; `check-architecture` **legal** at `packages=4 targets=41 files=87 edges=198` (files 85→87 and targets 40→41 for the new module and suite; **edges unchanged**, so no new cross-crate dependency direction); `cargo build --workspace --release --locked` success; `cargo-deny 0.20.2` advisories/bans/licenses/sources all ok; the Linux N135 gate step extracted from the workflow and run unmodified gave `authentic=accepted`, `mutation=rejected`, exit 0.

One real finding from the accepted checker: it forbids `region` as a path root because that token is on the dynamic-loading denylist. The local `region` variable was renamed rather than the denylist relaxed.


## 7. Conformance evidence — exact residual, not a claim

The corpora are **not** run in this increment, and the ledger stays nonpublishing. The upstream artifacts are already resolved and digest-pinned, so the next increment can begin without re-deriving anything:

| Artifact | Version | SHA-256 | Bytes |
|---|---|---|---|
| `NormalizationTest.txt` | `NormalizationTest-18.0.0.txt`, 2026-06-24 | `25a50d816764b04abfb4a646d3eb2b2a803284c3873d9a06757b94fe4513dde3` | 2 863 708 |
| `CaseFolding.txt` | `CaseFolding-18.0.0.txt`, 2026-02-03 | `a004797658a457bec4dc11683e39f69249ea3b595b752dbea6721c4c9f587b0d` | 88 776 |

Still to do, each a separate coherent increment: vendor those two files (about 2.9 MB) so the corpus runs hermetically instead of at test time from the network; run the full NFC conformance rows and the complete default-fold mapping including multi-scalar expansions against the file's own expectations, never the production helper's output; pin `IdnaTestV2.txt` and map its non-transitional STD3 status set onto the accepted host profile, distinguishing deliberate stricter policy from data errors; pin UTS #39 `confusables.txt` and build the versioned, hashed skeleton table plus the ambiguity refusals the charter requires. Until then the accepted N134 Unicode evidence remains a representative case set, the WHATWG/WPT host matrix is the `n135_10` case set rather than the upstream `urltestdata.json` corpus, and no conformance claim is made.

## 8. Changed paths

**Technical branch (`0b1c716..130b7b2`)** — created `crates/solo-adapters/src/manifest_route_ledger.rs` and `crates/solo-adapters/tests/route_ledger.rs`; edited `crates/solo-adapters/src/manifest_site_addressing.rs` (one three-state numeric parser), `crates/solo-adapters/src/lib.rs` (module and re-exports), `crates/solo-adapters/tests/site_addressing.rs` (eight numeric-host cases), `.github/workflows/rust-verify.yml` (one token corrected), `.documents/**`.

`Cargo.toml`, `Cargo.lock`, `deny.toml` and the architecture allowlists are **unchanged**: no dependency was added, and the accepted address validator, visibility bridge, route policy, literal preflight and integrated snapshot are untouched beyond the numeric rule.

**`main`** — this report. Nothing else.

## 9. Outcome facts

```text
route_ledger_implemented=true
route_claims=canonical,alias,page-entry,base-root,base-alias-root
prefix_applied_once=true
origin_scoped_collisions=true
exact_identical_path_refused=true
insensitive_overlap_refused=true
public_unlisted_caseless_overlap_refused=true
sensitive_case_pair_accepted=true
unlisted_case_pair_accepted=true
reserved_namespace_refused=true
base_region_conflict_enforced=true
base_region_reachable_via_accepted_index=false
first_match_priority=false
permutation_deterministic=true
source_digest_bound=true
ledger_has_public_constructor=false
numeric_recognition_separate_from_magnitude=true
numeric_overflow_refused=true
accepted_host_syntax_widened=false
new_dependencies=0
architecture_edges=198
n135_gate_tokens_corrected=true
n136_cases=8
normalization_corpus_run=false
case_folding_corpus_run=false
idna_corpus_run=false
uts39_confusable_policy_implemented=false
whatwg_wpt_corpus_run=false
request_matching_implemented=false
locale_negotiation_implemented=false
canonical_url_generation_implemented=false
http_delivery_implemented=false
publication_authority=false
public_route_authority=false
release_authority=false
deployment_authority=false
r04b_open=true
r04c_open=true
r04d_open=true
r03c_open=true
stage03_open=true
```

