# Execution report

**Work item:** the current wip-plan — correct the UTS #39 skeleton to revision 34 §4 and finish R26 acceptance.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R27-UTS39-REV34-INTERNALSKELETON-CORRECTION-V1
supersedes=R26-UTS39-CONFUSABLE-BOUNDARY-AND-RESIDUAL-CONFORMANCE-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `0d1cac6ef4859480c2ac5a2a1873d1ba879bc63f` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `a976fb083fb25c728d3e1da2e606ac9da785b325` |
| **Implementation** | **`f8d24e8048d3ee916d731d378959b6b8bf80233d`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. What was wrong, stated plainly

The previous revision implemented processing as **map → NFD → case-fold → NFD**. That is not `internalSkeleton`.
Three concrete defects, each now a regression test:

1. **The mapping ran before the first NFD.** §4 step 1 converts X to NFD *first*. `U+03AC` decomposes to
   `U+03B1 U+0301`, and `U+03B1` has a prototype, so the order is observable: the corrected algorithm yields
   `a U+0301`, while mapping first leaves the `α` untouched.
2. **`Default_Ignorable_Code_Point` characters were not removed.** §4 step 2 removes them, which is what makes
   `/conten<VS16>t` the same shape as `/content`. A variation selector is `Mn` and therefore **route-eligible**,
   so this was a live hole: the previous revision accepted that entry path. It is now refused as
   `confusable-ambiguity`, proven in `n138_03`.
3. **A case-folding step was added that the standard does not have.** §4 has no folding: `confusables.txt` maps
   uppercase characters to uppercase prototypes and lowercase to lowercase. Case-insensitivity on this pipeline is
   already provided by the accepted route **fold key**, which runs before the diagnostic — so the additional
   caseless transform was not needed, and it is gone rather than kept as a second, non-standard decision path.

## 3. The algorithm that is now implemented

`internal_skeleton_v1` is exactly §4's four steps and nothing else: **NFD → remove `Default_Ignorable_Code_Point`
→ concatenate prototypes → reapply NFD.** The pinned 6,712-entry table is unchanged and still re-derived from the
vendored file by the test.

The diagnostic uses the **standard** skeleton. `n138_02` shows why both transforms are needed and neither is
redundant: Latin `A` and Cyrillic `А` share a standard skeleton (`A`) but **not** a fold key, so only the skeleton
sees that pair; `A` and `a` share a fold key but not a skeleton, so only the fold key sees that one.

## 4. `bidiSkeleton`: not implemented, not claimed, and precisely bounded

§4 defines `bidiSkeleton(↔, X)` — the UBA up to and including L2 in isolation, then L3 mark-moving, then L4
mirroring — and `skeleton(X) = bidiSkeleton(LTR, X)`. **This increment does not implement it.**
`STANDARD_SKELETON_IMPLEMENTED_V1 = true`; `STANDARD_BIDI_SKELETON_IMPLEMENTED_V1 = false`.

What is claimed instead is exact and checkable. `ltr_bidi_inert_v1` reports whether a string carries any
character the LTR reordering, mark-moving or mirroring steps could touch — `R`, `AL`, `AN`, and every
embedding/override/isolate control. When it does not, every resolved level in an LTR paragraph is even, so L2
reverses nothing, L3 moves nothing, L4 mirrors nothing, `R = R' = R'' = X`, and therefore
`skeleton(X) = internalSkeleton(X)` **exactly**. Diagnostics carry that fact as `bidi_inert()`.

The limitation is proven with **the specification's own worked example** rather than with an opinion:

```text
S1 = A 1 < HEBREW SHIN HEBREW SIN DOT
S2 = GREEK ALPHA HEBREW SHIN HEBREW HOLAM HASER > 1
§4:  bidiSkeleton(LTR, S1) = bidiSkeleton(LTR, S2) = (A, l, <, SHIN, COMBINING DOT ABOVE)
```

These two sequences **are** LTR-confusable per §4. This implementation does not equate them. `n138_11` asserts
that non-detection explicitly and shows both missing steps one at a time: the reordering that would bring the
digits and brackets together, and the L4 mirroring of `>` to `<`. That is a **known false negative, deliberately
reported**, not a silent approximation.

Consequence for the approved policy: it is unchanged and still applies. The logical-order comparison can miss a
visual-reordering confusable for claims that carry RTL-script characters; that is stated in the module, exposed
through `bidi_inert()`, and the ledger stays **nonpublishing**. Legitimate RTL and multilingual claims are still
accepted, and no script is rejected for being mixed.

## 5. The diagnostic policy — unchanged, as approved

| Pair on one origin, equal skeletons, different exact **and** folded paths | Action |
|---|---|
| a public claim impersonating a **reserved namespace** by skeleton (Cyrillic `сontent`, or `conten<VS16>t`) | **refused** (`confusable-ambiguity`) |
| one **public** claim and one **unlisted** claim | **refused** — typing the public one reaches the unlisted shape |
| two **public** claims | **warned** — both stay claimed exactly as authored |
| two **unlisted** claims | **silent** |

Exact and folded equality keep precedence and their own tokens: `n138_07` pins the sensitive/sensitive and
unlisted/unlisted pairs as accepted and shows a public/unlisted case pair still refused as `route-collision`,
not as the new token. Refusals are whole-candidate, order-independent, and carry structural locations only.


## 6. Evidence

**UTS #39 (`tests/confusables.rs`, 12 cases):** the 6,712 entries re-derived and compared one by one; algorithm
goldens covering decomposition-before-mapping, ignorable removal including a route-eligible variation selector,
case preservation versus the fold key, and the `U+FDF2` ordering case; the reserved-namespace impersonation
including the variation-selector form; cross-visibility refusal in both authored orders; the public/public warning
with `bidi_inert()` true; unlisted/unlisted silence; the accepted visibility matrix; disjoint origins; "skeleton is
not a key"; determinism and whole-candidate refusal; the bidi boundary against the specification's worked example;
and the data properties over every entry.

**Residual conformance (`tests/unicode_conformance.rs`, now 12 cases):** 293,187 NFC identity checks outside
Part 1; 308,735 fold-identity checks; 735 unassigned `Cn` ranges plus noncharacters; 308,757 lowercase-identity
checks; 8 `Final_Sigma` contexts with case-ignorable characters; 7 composed-key goldens; and the new
**`n137_12`**, which checks `Default_Ignorable_Code_Point` against the vendored `DerivedCoreProperties.txt` for
**all 1,111,064 scalars** — 4,174 in the property over 27 ranges — independent of the property crate that
implements it. Its boundary assertions are the ones a plausible shortcut gets wrong: `U+FE0F` is ignorable
(`Mn`, not `Cf`) and `U+0600` is `Cf` but **not** ignorable.

**A derived fact the data supplies:** exactly **two** mapping sources are themselves
`Default_Ignorable_Code_Point` — `U+3164` and `U+FFA0`, the Hangul fillers — so their prototypes can never be
produced by §4's algorithm. `n138_12` proves that from the data, which is what makes the ordering of steps 2 and
3 a fact rather than a reading.

## 7. Every standard step is individually load-bearing

Unlike the previous revision — where each of the two normalization steps was individually redundant and this
report said so — each step of §4 now has its own kill:

| Defect re-introduced | Result |
|---|---|
| mapping moved before the first NFD | `n138_02 … FAILED` |
| step 2 (ignorables) removed | `n138_02 … FAILED`, `n138_03 … FAILED` |
| case folding added back | `n138_02 … FAILED` |
| trailing NFD removed | `n138_02 … FAILED` |

## 8. Two-host verification

Technical run **`46643560031`** at `f8d24e8`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142628745247` | success |
| `verify (windows-2025)` | `142628746851` | success |
| `avif-reference-oracle` | `142628745593` | success |

Both hosts: format check 15, strict lint 16, workspace tests 17 (all 12 confusable cases and all 12 conformance
cases run on each), N134 gate 51 / 53, N135 gate 52 / 54, real-tree architecture 58 / 59, deny 9 / 10, Ubuntu
byte-for-byte release comparison 68. The 1.16 MB vendored `DerivedCoreProperties.txt` passed on Windows first
time, under the existing `-text` rule.

**Correction to the previous report:** for run `46638592374` the oracle job ID is **`142611521896`**. The previous
report printed `142611522496`; the two `verify` IDs in it were correct. Thank you for catching that.


## 9. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
clean; `confusables` **12 passed**; `unicode_conformance` **12 passed**; `route_ledger` **9 passed**;
`site_addressing` **11 passed**; `publication_manifest` **29 passed**; `check-architecture` **legal**
`packages=4 targets=43 files=91 edges=198` (**edges unchanged**); `cargo build --workspace --release --locked`
success; `cargo-deny 0.20.2` advisories/bans/licenses/sources ok; the Linux N135 gate step extracted from the
workflow and run unmodified gave `authentic=accepted`, `mutation=rejected`, exit 0.

No dependency added; `Cargo.toml`, `Cargo.lock`, `deny.toml` and the architecture allowlists are unchanged. No new
gate machinery: one vendored data file, one test case, normal CI on both hosts.

## 10. Residual — explicitly still open

**`bidiSkeleton`** (UBA up to L2, L3, L4 mirroring) is the named next increment if visual-order confusability is
needed; it requires its own conformance corpus. **IDNA / UTS #46** and the WHATWG/WPT host corpus remain active
but unassigned until this correction is accepted. Still absent by design: request matching, locale negotiation,
canonical-URL generation, rendering, publication, activation and deployment.

## 11. Changed paths

**`a976fb0..f8d24e8`** — added `crates/solo-adapters/tests/data/unicode18/DerivedCoreProperties.txt`; rewrote
`crates/solo-adapters/src/manifest_route_confusables.rs`; edited
`crates/solo-adapters/src/manifest_route_ledger.rs` (`bidi_inert()` on the diagnostic, the standard skeleton and
inertness in the pass), `crates/solo-adapters/src/manifest_unicode_route_literals.rs` (the `Default_Ignorable`
evidence accessor), `crates/solo-adapters/src/lib.rs` (re-exports), `crates/solo-adapters/tests/confusables.rs`
(cases 02, 03, 11, 12 and the profile facts), `crates/solo-adapters/tests/unicode_conformance.rs` (`n137_12`,
sixth corpus file), `crates/solo-adapters/tests/data/unicode18/README.md` (the new file and why it is vendored).

**`main`** — this report. Nothing else.

## 12. Outcome facts

```text
algorithm=uts39-rev34-internalskeleton
algorithm_steps=nfd,remove_default_ignorable,map_prototypes,nfd
first_nfd_before_mapping=true
default_ignorable_removed=true
case_folding_in_skeleton=false
caseless_transform_added=false
standard_skeleton_implemented=true
standard_bidi_skeleton_implemented=false
bidi_limitation_reported=true
bidi_limitation_proven_from_spec_example=true
bidi_inert_fact_exposed=true
profile=uts39-rev34-internalskeleton-unicode18
confusables_version=18.0.0
confusables_source_sha256=6ed3ee967c9dfdf6677d563c9985182fbc50a2efb7d6059cd57b2e2ce18f5b92
derived_core_properties_sha256=09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9
skeleton_table_entries=6712
skeleton_table_rederived_by_test=true
skeleton_idempotent_over_all_entries=true
ignorable_mapping_sources=2
default_ignorable_checks=1111064
default_ignorable_in_property=4174
nfc_identity_checks=293187
fold_identity_checks=308735
lowercase_identity_checks=308757
unassigned_checks=735
final_sigma_contexts=8
composed_key_goldens=7
confusable_cases=12
conformance_cases=12
reserved_impersonation_refused=true
reserved_impersonation_via_variation_selector_refused=true
cross_visibility_lookalike_refused=true
public_lookalike_warned=true
unlisted_lookalike_silent=true
collision_precedence_preserved=true
ownership_unchanged=true
matching_unchanged=true
canonical_paths_unchanged=true
mixed_script_blanket_refusal=false
new_dependencies=0
architecture_edges=198
corpus_failures=0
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

