# Execution report

**Work item:** the current wip-plan — the pinned UTS #39 confusable diagnostic and ambiguity boundary, plus the residual Unicode conformance coverage.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R26-UTS39-CONFUSABLE-BOUNDARY-AND-RESIDUAL-CONFORMANCE-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `6833094665e70ef55eff94929976e9fe7693aa04` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `52df7a258cd615aca4b36110f4cf6b04656a36dc` |
| Implementation | **`a976fb083fb25c728d3e1da2e606ac9da785b325`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The pinned UTS #39 data, and how its version is established

`crates/solo-adapters/tests/data/unicode18/confusables.txt` is the **unmodified** upstream file: 763,128 bytes, SHA-256 `6ed3ee967c9dfdf6677d563c9985182fbc50a2efb7d6059cd57b2e2ce18f5b92`, from `https://www.unicode.org/Public/security/latest/confusables.txt`, with its terms-of-use pointer and the release `ReadMe.txt` already beside it.

One provenance detail matters and is recorded rather than smoothed over: **UTS #39 has no versioned directory**. `Public/security/18.0.0/`, `17.0.0/` and `16.0.0/` all return HTTP 404; the data is republished in place under `security/latest`. The release is therefore established by the file's own `# Version: 18.0.0` header — which the suite asserts — and pinned by its digest. That is the strongest provenance this publication channel allows, and the report says so instead of implying a path that does not exist.

I re-hashed the **committed blob** rather than the working copy, and the `-text` attribute added in the previous increment kept it byte-identical through the Windows checkout: the first hosted run of this increment passed, with no repeat of the CRLF substitution.

## 3. The skeleton, and what it is not

`manifest_route_confusables.rs` implements UTS #39 §4 `skeleton(X) = NFD(toCaseFold(NFD(map(X))))`. The 6,712 non-identity mappings are a **generated, committed, versioned and hashed Rust constant** (`manifest_route_confusable_table_v1.rs`), so production lookup opens no file and reaches no network location; the vendored `confusables.txt` is read only by the test that re-derives the table entry by entry and fails on any difference.

A skeleton is a **diagnostic**. It is never a route key, a comparison key, a redirect target or an ownership claim, and `n138_09` proves that directly: two lookalike claims keep distinct owners, distinct exact keys, distinct folded keys and their own canonical spellings.

## 4. The ambiguity policy, stated rather than implied

The charter leaves a real choice here, so this is the choice and its reasoning:

| Pair on one origin, equal skeletons, different exact **and** folded paths | Action |
|---|---|
| a public claim impersonating a **reserved namespace** by skeleton (`/сontent/x`, Cyrillic es) | **refused** (`confusable-ambiguity`) |
| one **public** claim and one **unlisted** claim | **refused** — typing the public one reaches the unlisted shape, which is discovery of unlisted content |
| two **public** claims | **warned** — both stay claimed exactly as authored |
| two **unlisted** claims | **silent** — neither is publicly discoverable, and recording the pair could only spread unlisted material |

Exact and folded equality are **not** lookalike findings: the accepted collision matrix decides those first, including the sensitive/sensitive and unlisted/unlisted pairs that coexist and the public/unlisted pair it already refuses (`n138_07` pins all three, including that the public/unlisted pair still reports `route-collision`, not the new token).

Nothing else changed. Mixed-script text is not rejected as such — a single mixed-script claim is accepted, and two public lookalikes are accepted with a warning. Ownership, matching, canonical paths and the Site prefix contract are untouched, and the refusal carries **structural locations only**, never authored path text, so it cannot disclose the unlisted spelling it protects.

A refusal in this pass is **whole-candidate**: no partial ledger, no repaired path, no first-match winner, identical in either authored order (`n138_10`).

## 5. What the conformance suite measured

**UTS #39 (`tests/confusables.rs`, 10 cases, all passing):**

| Case | Evidence |
|---|---|
| `n138_01` | all 6,712 committed entries re-derived from the vendored file and compared one by one, plus ordering and version |
| `n138_02` | 18 algorithm goldens, and the data's own invariants over all 6,712 entries |
| `n138_03` | 3 reserved-namespace impersonations refused; the exact rule keeps its own token; a lookalike **below a locale** stays legal |
| `n138_04` | cross-visibility refusal, both authored orders, structural locations only |
| `n138_05` | both public claims kept, one warning, no canonical rewrite |
| `n138_06` | two unlisted lookalikes, zero diagnostics |
| `n138_07` | the accepted case/visibility matrix unchanged in all three of its branches |
| `n138_08` | disjoint origins silent; the same pair on one origin refused |
| `n138_09` | skeleton is not a key: distinct owners and keys, canonical spelling unchanged |
| `n138_10` | order-independent findings, identical ledger on repeat, whole-candidate refusal |

**Residual N137 (`tests/unicode_conformance.rs`, now 11 cases):**

| Case | Evidence |
|---|---|
| `n137_06` | **293,187** NFC identity checks — every assigned code point outside Part 1, with the 17,154 Part 1 sources exempted from the file's own header |
| `n137_07` | **308,735** fold-identity checks — every assigned scalar with no `C`/`F` entry |
| `n137_08` | **735** unassigned `Cn` gap starts plus noncharacters, all refused |
| `n137_09` | **308,757** lowercase-identity checks for scalars with no mapping |
| `n137_10` | **8** Final_Sigma contexts, including case-ignorable characters (Mn `U+0301`, Cf `U+00AD`, Lm `U+02B0`) before and after the sigma |
| `n137_11` | 7 composed-key goldens, and the structural claim that the key is exactly NFC of the folding — `ΣΊΣΥΦΟΣ` keys to `σίσυφοσ` while its canonical spelling is `σίσυφος` |

Two facts came out of doing this properly, and both are now asserted rather than assumed. First, **every
mapping source in `confusables.txt` is NFC- and NFD-stable, but not every mapping target is canonically
ordered** — `U+FDF2` maps to a sequence that is out of order. That is exactly why the skeleton normalizes
after mapping, so the trailing step is load-bearing rather than decorative. Second, the two normalization
steps are each *individually* redundant on this data: removing either one alone leaves the suite green,
because whichever remains repairs the other's omission. Removing **both** fails immediately. I report that
rather than claiming two clean mutation kills I did not get.

## 6. The assertions are proven, not assumed

| Defect re-introduced | Result |
|---|---|
| Reserved-namespace impersonation pass disabled | `n138_03 … FAILED` |
| Cross-visibility refusal downgraded to a warning | `n138_04 … FAILED` |
| Confusable mapping ignored | `n138_02 … FAILED` |
| Case-folding step removed | `n138_02 … FAILED` |
| Both normalization steps removed | `n138_02 … FAILED` (expected `a\u{301}`, got the precomposed form) |
| One normalization step removed | **passes** — individually redundant, as disclosed above |


## 7. Two-host verification

Technical run **`46638592374`** at `a976fb0`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142611522485` | success |
| `verify (windows-2025)` | `142611522403` | success |
| `avif-reference-oracle` | `142611522496` | success |

Both hosts: format check 15, strict lint 16, workspace tests 17 (all 10 confusable cases and all 11 conformance cases run here), N134 gate 51 / 53, N135 gate 52 / 54, real-tree architecture 58 / 59, deny 9 / 10, Ubuntu byte-for-byte release comparison 68. The counts in §5 are the measured local figures under `--nocapture`; the hosted proof is that the identical assertions pass on both hosts, on the first attempt this time.

## 8. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` clean; `confusables` **10 passed**; `unicode_conformance` **11 passed**; `route_ledger` **9 passed**; `site_addressing` **11 passed**; `publication_manifest` **29 passed**; `check-architecture` **legal** at `packages=4 targets=43 files=91 edges=198` (two modules and one suite more; **edges unchanged**, so no new cross-crate direction); `cargo build --workspace --release --locked` success; `cargo-deny 0.20.2` advisories/bans/licenses/sources all ok; the Linux N135 gate step extracted from the workflow and run unmodified gave `authentic=accepted`, `mutation=rejected`, exit 0.

No dependency was added: the skeleton uses the existing `icu_normalizer`, `icu_casemap` and `std::fs` roots. No new log-verifier machinery: the boundary is a normal `cargo test` suite and a normal ledger refusal on both hosts.

One checker finding: `check-architecture` refuses `#[rustfmt::skip]` as an unresolved tool path, so the generated table carries no attribute and stays one entry per line under ordinary formatting.

## 9. Residual — explicitly still open

**IDNA / UTS #46 and the applicable WHATWG/WPT host corpus** remain the next separate active increment, as the work order states: `IdnaTestV2.txt` status mapping onto the accepted non-transitional STD3 host profile, and the upstream `urltestdata.json` host cases in place of the current `n135_10` set. Also still absent by design: request matching, locale negotiation, canonical-URL generation, rendering, publication, activation and deployment.

## 10. Changed paths

**Technical branch (`52df7a2..a976fb0`)** — added `crates/solo-adapters/src/manifest_route_confusables.rs`, `crates/solo-adapters/src/manifest_route_confusable_table_v1.rs` (generated), `crates/solo-adapters/tests/confusables.rs` and `crates/solo-adapters/tests/data/unicode18/confusables.txt`; edited `crates/solo-adapters/src/manifest_route_ledger.rs` (the new refusal kind, the diagnostic type and the pass), `crates/solo-adapters/src/manifest_unicode_route_literals.rs` (the NFD evidence accessor), `crates/solo-adapters/src/lib.rs` (re-exports), `crates/solo-adapters/tests/unicode_conformance.rs` (six cases), `crates/solo-adapters/tests/data/unicode18/README.md`.

`Cargo.toml`, `Cargo.lock`, `deny.toml` and the architecture allowlists are **unchanged**.

**`main`** — this report. Nothing else.

## 11. Outcome facts

```text
confusables_vendored=true
confusables_version=18.0.0
confusables_source_sha256=6ed3ee967c9dfdf6677d563c9985182fbc50a2efb7d6059cd57b2e2ce18f5b92
confusables_digest_verified_on_committed_blob=true
confusables_versioned_directory_upstream=false
skeleton_table_committed=true
skeleton_table_entries=6712
skeleton_table_rederived_by_test=true
skeleton_algorithm=nfd_casefold_nfd_map
skeleton_opaque_lookalike_list=false
production_reads_file_at_runtime=false
skeleton_is_route_key=false
reserved_impersonation_refused=true
cross_visibility_lookalike_refused=true
public_lookalike_warned=true
unlisted_lookalike_silent=true
mixed_script_blanket_refusal=false
ownership_unchanged=true
matching_unchanged=true
canonical_paths_unchanged=true
site_prefix_contract_unchanged=true
refusal_carries_locations_only=true
whole_candidate_refusal=true
nfc_identity_checks=293187
fold_identity_checks=308735
lowercase_identity_checks=308757
unassigned_checks=735
final_sigma_contexts=8
composed_key_goldens=7
confusable_cases=10
conformance_cases=11
corpus_failures=0
new_dependencies=0
new_log_verifier_machinery=false
architecture_edges=198
idna_corpus_run=false
whatwg_wpt_corpus_run=false
request_matching_implemented=false
locale_negotiation_implemented=false
canonical_url_generation_implemented=false
rendering_implemented=false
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

