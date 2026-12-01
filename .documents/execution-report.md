# Execution report

**Work item:** the current wip-plan — independent Unicode 18 conformance evidence for the nonpublishing route ledger, and the reserved-namespace matching gap.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R25-UNICODE18-CONFORMANCE-CORPUS-AND-RESERVED-NAMESPACE-FOLDING-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `c53de50dd19d8b9b78e4b0b172d85eb33c9d6c5f` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `130b7b2f897d89c7d1c7758eb4a3754b83d8828b` |
| Documentation synchronization | `7a19284` |
| Corpus and namespace correction | `c0d36ab9ee5831b43c47b5ec7e7ceb3d49b88259` |
| Host-invariant corpus fix | **`52df7a258cd615aca4b36110f4cf6b04656a36dc`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The vendored corpus, and how its version is verified independently

`crates/solo-adapters/tests/data/unicode18/` now holds five **unmodified** upstream files from `https://www.unicode.org/Public/18.0.0/ucd/`, with a `README.md` recording each URL, byte count, digest, licence and provenance:

| File | Bytes | SHA-256 |
|---|---|---|
| `NormalizationTest.txt` | 2 863 708 | `25a50d816764b04abfb4a646d3eb2b2a803284c3873d9a06757b94fe4513dde3` |
| `CaseFolding.txt` | 88 776 | `a004797658a457bec4dc11683e39f69249ea3b595b752dbea6721c4c9f587b0d` |
| `SpecialCasing.txt` | 17 422 | `8538dea57c184f1ef3783885ea79677b10f6efa06423717157e63712f14d1ad2` |
| `UnicodeData.txt` | 2 243 593 | `0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950` |
| `ReadMe.txt` | 729 | `b0ea442f29dee90584aacd3665a6e1ce87ffc917a4d31f34e1916d2d6f7f9205` |

Version is established independently of the production crates, and the suite asserts it: three files carry their own `-18.0.0.txt` header, and `UnicodeData.txt` carries **no version header at all**, so the release `ReadMe.txt` from the same directory — which states *"final data files for version 18.0.0"* — is vendored beside it for exactly that purpose. The five digests are the pin: a substituted, older or edited file cannot pass. I re-hashed the **committed blobs** (`git show HEAD:…`) rather than the working copies, and they match the upstream digests byte for byte, so a fresh clone verifies.

## 3. What the corpus actually proved

Expected values come from the files; the production derivation is the thing under test. Every count below is what was exercised, with zero failures:

| Case | Evidence |
|---|---|
| `n137_01` | 5 files, digests verified, Unicode `18.0.0`, production `UNICODE_DATA_VERSION_V1 = "18"` |
| `n137_02` | **20 171** normalization rows × 5 = **100 855** NFC assertions — the complete NFC conformance data |
| `n137_03` | **1 606** full default fold mappings (1 501 `C` + 105 `F`), **105** multi-scalar expansions, **32** cases where the simple `S` mapping differs and is correctly not used, both `T` Turkic entries correctly unapplied |
| `n137_04` | **310 341** lowercase checks: 104 unconditional `SpecialCasing` mappings, 1 480 simple `UnicodeData` mappings, 16 conditional entries excluded by construction, and `Final_Sigma` proven contextually (`Σ`→`σ`, `ΑΣ`→`ας`, `ΑΣΑ`→`ασα`, `ΑΣ.`→`ας.`) |
| `n137_05` | **310 341** route-character checks across **28** general categories: **161 522** allowed, **148 819** refused, exactly the nine-category rule |

Two substantive facts fell out of doing this properly. First, the NFC conformance invariant is *not* "`toNFC(c4) == c2`" — reading the vendored header shows it is `c2 == toNFC(c1) == toNFC(c2) == toNFC(c3)` and `c4 == toNFC(c4) == toNFC(c5)`, which is why compatibility composites such as `U+01C4` legitimately differ between `c2` and `c4`. My first draft asserted the wrong clause and failed on row 27; the file was right and I corrected the test, not the data. Second, `SpecialCasing` final-sigma behaviour is conditional and locale-free in the root mapping, and ICU4X 2.4.0's root lowercase agrees with it exactly.

Three new evidence accessors expose the production derivations so the corpus compares against them directly rather than through a copy: `pinned_exact_spelling_v1`, `pinned_fold_v1`, `pinned_lowercase_v1`, plus `pinned_allowed_route_scalar_v1`. They are the same code the validator runs, and none of them is an acceptance decision on its own.

## 4. The reserved-namespace gap

The regression the work order names was real: the reserved check compared the first final segment by **exact spelling**, so an insensitive entry `/Content/page` claimed the `content` namespace through case alone. The check now compares the whole first final segment on the pinned Unicode 18 **fold key** as well as by exact spelling, so `content`, `platform` and `contracts` are all protected against folding equivalents — `/Content/page`, `/CONTENT/page`, `/Platform/assets`, `/PLATFORM/assets`, `/Contracts/x` — while the legal siblings `/contents/page`, `/content-extra/page`, `/platforms`, `/platform-extra`, `/contract` and `/contracts-2026` remain claimable. It is whole-segment equality on a per-segment fold, never a prefix or substring match, so folding can never cross a `/` boundary.

The **Site prefix contract is unchanged**: a prefixed Site's first final segment is its own prefix, which the address index already validates against the same three names, so the ledger does not re-examine it and no new provider endpoint name was guessed. `n136_07` and `n136_09` both assert a prefixed Site still claims `/corporate/en-001/home`.

## 5. Two-host verification

Technical run **`46631579562`** at `52df7a2`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142587201335` | success |
| `verify (windows-2025)` | `142587201748` | success |
| `avif-reference-oracle` | `142587202083` | success |

Steps on both hosts: `Test (workspace, all targets, locked)` 17 (where all five conformance cases and all nine ledger cases run), N135 gate 52 / 54, N134 51 / 53, real-tree architecture 58 / 59, deny 9 / 10, Ubuntu byte-for-byte release comparison 68. The suite prints its counts only under `--nocapture`, so the table in §3 is the measured local figure; the hosted proof is that the identical assertions pass on both hosts.

**A real defect the first hosted run caught.** Run `46630248203` at `c0d36ab` passed Linux and the oracle but failed Windows step 17: every conformance case aborted with *"does not hash to its pinned Unicode 18.0.0 digest"*. The repository's `.gitattributes` sets `* text=auto`, and the Windows checkout converted the vendored data to CRLF, changing the bytes. Declaring `crates/solo-adapters/tests/data/unicode18/** -text` makes the corpus byte-identical on every host; the stored blobs were already LF and are unchanged. This is exactly the class of silent data substitution the digest pin exists to catch, and it caught it.

## 6. The assertions are proven, not assumed

| Defect re-introduced | Result |
|---|---|
| Reserved namespace compared by exact spelling only (the regression) | `n136_09_reserved_namespace_folding_and_siblings … FAILED` |
| Root lowercase substituted for full case folding | `n137_03_full_default_folding_every_mapping … FAILED` |
| Normalization replaced by a no-op (no NFC) | `n137_02_nfc_conformance_every_row … FAILED` |

The third mutation initially appeared to pass; inspection showed the substitution had not applied at all, because the working copy carried CRLF and the edit pattern did not match. Re-run with a line-ending-agnostic substitution, it fails as it must. A mutation that did not apply is not evidence, and reporting it as one would have been false.

## 7. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` clean; `unicode_conformance` **5 passed / 0 failed**; `route_ledger` **9 passed / 0 failed**; `site_addressing` **11 passed / 0 failed**; `publication_manifest` **29 passed / 0 failed**; `check-architecture` **legal** at `packages=4 targets=42 files=88 edges=198` (one new suite plus the accessor group; **edges unchanged**, so no new cross-crate direction); `cargo build --workspace --release --locked` success; `cargo-deny 0.20.2` advisories/bans/licenses/sources all ok; the Linux N135 gate step extracted from the workflow and run unmodified gave `authentic=accepted`, `mutation=rejected`, exit 0.

No dependency was added: the corpus uses `std::fs` and the existing `sha256_media_worker_bytes_v1`. No new log-verifier machinery was added; the corpus is a normal `cargo test` suite on both hosts. The N135 gate tokens and the accepted R24 collision matrix are untouched.

## 8. Residual — explicitly still open

A coherent **UTS #39 confusable** implementation (versioned, hashed skeleton table plus the ambiguity refusals and warnings §6.2J requires) and the **IDNA/WHATWG corpus** run remain the next active work, not waived by this increment: `IdnaTestV2.txt` status mapping onto the accepted non-transitional STD3 host profile, and the upstream `urltestdata.json` host cases in place of the current `n135_10` case set. Also still absent by design: request matching, locale negotiation, canonical-URL generation, rendering, publication, activation and deployment.


## 9. Changed paths

**Technical branch (`130b7b2..52df7a2`)** — added `crates/solo-adapters/tests/unicode_conformance.rs` and the five vendored Unicode files with their `README.md`; edited `crates/solo-adapters/src/manifest_unicode_route_literals.rs` (four evidence accessors), `crates/solo-adapters/src/manifest_route_ledger.rs` (fold-aware reserved check), `crates/solo-adapters/src/lib.rs` (re-exports), `crates/solo-adapters/tests/route_ledger.rs` (`n136_09`), `.gitattributes` (the corpus is `-text`), `.documents/**`.

`Cargo.toml`, `Cargo.lock`, `deny.toml` and the architecture allowlists are **unchanged**.

**`main`** — this report. Nothing else.

## 10. Outcome facts

```text
unicode_corpus_vendored=true
unicode_corpus_files=5
unicode_corpus_version=18.0.0
unicode_corpus_digests_pinned=true
unicode_corpus_digests_verified_on_committed_blobs=true
unicode_corpus_offline=true
unicode_corpus_host_invariant=true
nfc_rows=20171
nfc_checks=100855
fold_mappings=1606
fold_expansions=105
fold_simple_only_not_used=32
turkic_entries_unapplied=2
lowercase_checks=310341
lowercase_special=104
lowercase_simple=1480
lowercase_conditional_excluded=16
final_sigma_context_verified=true
route_scalar_checks=310341
route_scalars_allowed=161522
route_scalars_refused=148819
route_categories=28
corpus_failures=0
reserved_namespace_fold_check=true
reserved_folded_examples_refused=7
reserved_legal_siblings_accepted=6
site_prefix_contract_unchanged=true
new_provider_namespaces_guessed=false
windows_crlf_defect_caught=true
gitattributes_corpus_binary=true
new_dependencies=0
new_log_verifier_machinery=false
architecture_edges=198
uts39_confusable_implemented=false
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

