# Execution report

**Work item:** the current wip-plan — complete the UTS #39 visual-order diagnostic boundary.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R28-UAX9-THROUGH-L4-AND-REACHABLE-SPELLINGS-V1
supersedes=R27-UTS39-REV34-INTERNALSKELETON-CORRECTION-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `3e194231ef4ead7a21e241007f3b6be3c92e92ad` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `747a4c6` (documentation synchronized from `main`) |
| **Implementation** | **`0d54955ee2ad2e5c3565c7a3a12cfbfae620f71c`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. What this closes

The last report ended with an honest boundary: `internalSkeleton` implemented, `bidiSkeleton` not, and
`STANDARD_BIDI_SKELETON_IMPLEMENTED_V1 = false`. **That boundary is gone, and it is gone by proof rather
than by assertion.** `skeleton(X) = bidiSkeleton(LTR, X)` is now implemented in full — the UBA through
L2, then L3, then L4 — and both flags report `true`.

`skeleton` is now the *only* skeleton the ledger uses, and it is applied to every spelling a router
reaches, not just the authored one.

## 3. The UBA, and why it is written here rather than imported

No crate in the approved graph publishes a UAX #9 revision that states which Unicode release its tables
came from. Delegating would have meant one unverifiable version claim standing behind every route
decision, which is exactly what this work order forbade. So the property data is vendored from Unicode
18.0.0 — `DerivedBidiClass.txt`, `BidiMirroring.txt`, `BidiBrackets.txt` — pinned by SHA-256 like the
confusable data, and the two committed tables are re-derived from those files by the suite.

`manifest_route_bidi` implements rules P2/P3 (or protocol HL1), X1–X10, W1–W7, N0–N2, I1–I2, L1 and L2,
then L3 mark-moving and L4 mirroring. **No dependency was added; `edges` stays at 198.** Two generated
tables (3,100 class ranges tiling the whole code space, 438 mirroring pairs, 130 brackets) and one
module, with five new vendored files.

## 4. Conformance is measured

| Corpus | Cases | What is compared |
|---|---|---|
| `BidiCharacterTest.txt` | **91,707** | paragraph level, every resolved level, whole visual order |
| `BidiTest.txt` | **770,241** | every class permutation × every paragraph direction in its bitset |

Both corpora state they verify conformance *through rule L2 inclusively* and that L3 and L4 are out of
scope, so those two rules carry their own expectations plus **UTS #39 §4's published worked example** —
which is now a *positive* proof:

```text
S1 = A 1 < HEBREW SHIN HEBREW SIN DOT
S2 = GREEK ALPHA HEBREW SHIN HEBREW HOLAM HASER > 1
§4:  bidiSkeleton(LTR, S1) = bidiSkeleton(LTR, S2) = (A, l, <, SHIN, COMBINING DOT ABOVE)
ours: equal, and equal to "Al<ש·"
```

The previous report asserted that this pair was *not* detected. It is detected now, and the
`internalSkeleton` comparison is still asserted to fail on it, so the bidi step is demonstrably
load-bearing rather than merely present.

`n139_02` additionally proves the vendored class table equals the property crate's independent data for
**all 1,112,064 scalars**, so the Unicode-version question is answered by evidence instead of by a
version string.

## 5. Five defects the corpus found in my first implementation

Each is now a named regression; each was a real standards error, not a typo:

1. **X5a–X5c apply an active override to the isolate initiator's own type.** Without it, `/Content`-style
   tokens under an RLO resolve the isolate as a neutral. Found at case 12.
2. **sos and eos must use the levels exactly as X1–X9 assigned them.** My first version read the levels
   after other sequences had already mutated them, which silently changed `W7` and the neutral
   resolution. Found at case 81.
3. **N0 treats EN and AN as strong R** — both inside the pair *and* when searching backwards for
   established context. Found at case 36.
4. **A bracket is only a bracket while its type is still ON.** An override turns it into a strong
   character and BD16 does not pair those. Found at case 16.
5. **BD16 pairs across canonical equivalence**, which is why `U+2329` opens and `U+3009` closes. Found
   at case 225.

That is the value of the corpora: four of these five are invisible in hand-written tests and would have
produced silently wrong skeletons for ordinary internationalized input.

## 6. Reachable spellings, not just the authored one

The work order's own example — Cyrillic capital `С` in `/Сontent` — was a live gap. The authored spelling
looks like `/Content`, which is not the reserved name; the fold key the router compares looks like
`/content`, which is. The ledger now:

* tests reserved-namespace impersonation on the **authored and folded** first segment, so `Сontent` is
  refused through its insensitive spelling;
* buckets pair findings over **both** spellings of each claim, so a pair that only looks alike after
  folding is found at all;
* records `requires_visual_reordering()` on every finding: whether the two spellings differ under
  `internalSkeleton` and only become one shape through L2, L3 or L4.

Policy is unchanged: public/public warns, public/unlisted refuses, unlisted/unlisted is silent, and
exact/folded collisions keep precedence with their own tokens. A skeleton is still never a key.

## 7. Exhaustive checks the last report left open

Both are now done, and both derive their expectations from the vendored UCD rather than from the crate
under test:

* **Unassigned scalar rejection.** The assigned set is parsed from `UnicodeData.txt`, including its
  `First`/`Last` ranges. Every one of the **801,723** unassigned scalars is refused by the route grammar;
  all 310,341 assigned ones are accounted for.
* **Unmapped identity.** All 1,112,064 scalars are classified: **6,710** reachable mappings (2 short of
  the table — the two Hangul fillers are ignorable and are removed before their prototype could be used),
  **4,174** ignorables, **1,089,562** plain identities, and **11,618** reachable only through their
  decomposition. That last number is the measured size of the class that proves the first NFD must run
  before the mapping.

## 8. Every new rule is load-bearing

| Defect re-introduced | Result |
|---|---|
| L2 reordering removed | `n139_03 … FAILED` |
| L3 mark-moving removed | `n139_05 … FAILED` |
| L4 mirroring removed | `n139_05 … FAILED` |
| sos/eos read from resolved levels | `n139_04 … FAILED` |
| isolate override dropped (X5a–c) | `n139_03 … FAILED` |
| N0 numbers not treated as strong | `n139_03 … FAILED` |
| bracket canonical equivalence dropped | `n139_03 … FAILED` |
| ledger's insensitive spelling not compared | `n138_13 … FAILED` |

## 9. Two-host verification

Technical run **`46655279662`** at `0d54955`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142669928989` | success |
| `verify (windows-2025)` | `142669928564` | success |
| `avif-reference-oracle` | `142669929045` | success |

Both hosts: format 15, strict lint 16, workspace tests 17 — which now run the UAX #9 corpora on each
host — N134 51/53, N135 52/54, real-tree architecture 58/59, deny 9/10, Ubuntu reproducible release 68.
**14.7 MB of new vendored conformance data passed on Windows first time**, under the existing `-text`
rule.

## 10. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -D
warnings` clean; `bidi_conformance` **7 passed**; `confusables` **13 passed**; `unicode_conformance`
**13 passed**; `route_ledger` **9 passed**; `site_addressing` **11 passed**; `publication_manifest`
**29 passed**; `check-architecture` **legal** `packages=4 targets=44 files=94 edges=198` (**edges
unchanged**); `cargo build --workspace --release --locked` success; `cargo-deny 0.20.2`
advisories/bans/licenses/sources ok; both Linux route gates extracted from the workflow and run
unmodified: N134 `authentic=accepted mutation=rejected`, N135 `authentic=accepted mutation=rejected`,
exit 0.


## 11. Changed paths

**`747a4c6..0d54955`** — added `crates/solo-adapters/src/manifest_route_bidi.rs`,
`crates/solo-adapters/src/manifest_route_bidi_table_v1.rs` (generated),
`crates/solo-adapters/tests/bidi_conformance.rs`, and five vendored files
(`DerivedBidiClass.txt`, `BidiMirroring.txt`, `BidiBrackets.txt`, `BidiTest.txt`,
`BidiCharacterTest.txt`); edited `manifest_route_confusables.rs` (both flags true, profile facts),
`manifest_route_ledger.rs` (full skeleton, reachable spellings, `requires_visual_reordering`),
`lib.rs` (re-exports), `tests/confusables.rs` (case 11 as positive proof, case 13),
`tests/unicode_conformance.rs` (`n137_14`), and the corpus `README.md`.

**`main`** — this report, plus the synchronized plan and acceptance documents. Nothing else.

## 12. What is still not done, stated plainly

* **P1 segmentation is out of scope by construction**: callers pass one paragraph, one line. A route
  token cannot contain a paragraph separator, so this is a property of the input, not an omission.
* **L3 and L4 have no official corpus.** They are proven from the rule text, from UTS #39 §4's published
  example, and by reverting them; that is weaker than the 861,948-case proof L2 has, and it is stated as
  such rather than counted with it.
* **IDNA / UTS #46** and the WHATWG/WPT host corpus remain the next separate increment.
* Still absent by design: request matching, locale negotiation, canonical-URL generation, rendering,
  publication, activation and deployment.

## 13. Outcome facts

```text
algorithm=uts39-rev34-skeleton
algorithm_parts=p2,p3,x1-x10,w1-w7,n0-n2,i1-i2,l1,l2,l3,l4
standard_skeleton_implemented=true
standard_bidi_skeleton_implemented=true
skeleton_profile=uts39-rev34-skeleton-unicode18-uax9-through-l4
bidi_profile=uax9-rev51-unicode18-through-l4
uax9_data_version=18.0.0
derived_bidi_class_sha256=d9e23222522551348ea1ccfbb4f62efbf98982afb95840f8959c08ed992c5607
bidi_mirroring_sha256=cd54810ebf52f0e61a730c8b9cb25975de6c85f6d788a559b416afd548923fd6
bidi_brackets_sha256=4b3b62e4a14b84ee752808c810c602534921c09a4a1bf78cfbee566d66c125b3
bidi_test_sha256=9af2f882a4ab50912e388f069a673b94eacd82fa6d07d20a3ff7f3c759e905aa
bidi_character_test_sha256=045b24d2c8ab066951bd32fe8c6b4de34647f72b5b1c7df0265f24ab53573e01
bidi_class_ranges=3100
bidi_mirroring_pairs=438
bidi_brackets=130
character_conformance_cases=91707
permutation_conformance_cases=770241
conformance_failures=0
class_cross_check_scalars=1112064
spec_example_detected=true
spec_example_internal_skeleton_detected=false
l3_l4_own_expectations=5
route_rtl_examples=3
depth_limit=125
overflow_terminates=true
unassigned_scalars_refused=801723
assigned_scalars=310341
reachable_mappings=6710
ignorable_scalars=4174
plain_identity_scalars=1089562
reachable_through_decomposition=11618
reserved_impersonation_refused=true
reserved_impersonation_via_insensitive_spelling_refused=true
insensitive_pair_lookalike_warned=true
visual_reordering_fact_exposed=true
public_lookalike_warned=true
cross_visibility_refused=true
unlisted_pair_silent=true
collision_precedence_preserved=true
skeleton_never_a_key=true
mixed_script_blanket_refusal=false
new_dependencies=0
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

