# Execution report

**Work item:** the current wip-plan — host conformance and the last Unicode diagnostic integration gaps.

```text
status=COMPLETE_BOUNDED
bounded_outcome=R29-IDNA-WPT-CONFORMANCE-AND-BOUNDED-DIAGNOSTIC-SPELLINGS-V1
supersedes=R28-UAX9-THROUGH-L4-AND-REACHABLE-SPELLINGS-V1
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `f19316ca234c72144a53b27bb50eb2cbfa3e38f6` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `bdbc914` (documentation synchronized from `main`) |
| **Implementation** | **`6554b0c4f79dacdbd197785e2b32ed45c045a474`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. The three assigned outcomes

| Assigned | State |
|---|---|
| Vendor and run the official IDNA/UTS #46 and WHATWG host corpora against the production validator | **done** — 6,394 + 87 cases, zero discrepancies |
| Correct `comparison_spellings`, bound the diagnostic forms, prove canonical-only and exact-only cases | **done** — the accepted fold key stays the collision key |
| Strengthen L3/L4 evidence and repair any genuine discrepancy | **done** — one real L3 defect found and fixed |

## 3. Host validation now has official conformance evidence

`canonicalize_host_v1` exposes the function every authored base already reaches, so the corpora exercise
the **production** validator, not a copy of it. Two corpora are vendored under
`crates/solo-adapters/tests/data/idna/`, digest-pinned and `-text` protected exactly like the UCD corpus:

| File | Version | Bytes | SHA-256 |
|---|---|---|---|
| `IdnaTestV2.txt` | Unicode **18.0.0** (header asserted) | 776 565 | `0236b75c…518c1fde` |
| `toascii.json` | Web Platform Tests, `url/resources` | 9 101 | `644eba9d…d80470f` |

**`IdnaTestV2.txt`, non-transitional `toAsciiN`, every row:**

| Outcome | Count |
|---|---|
| accepted with exactly the expected A-label | **558** |
| expected error, refused | **5 836** |
| expected success, refused | **0** |
| discrepant | **0** |
| not exercisable | **2** — unpaired surrogates, which no Rust `&str` can hold |

The two unusable rows are *recorded with their own status* (`[V7]`, `[V7, A3]`), and the suite asserts
those statuses require a refusal, so the corpus's intent is honoured rather than waved through: no caller
can even express such a string to this API.

The column rules are the file's own, and they are asserted on rows whose meaning is unambiguous before
the corpus is trusted as a whole: blank `toUnicode` is the source, blank `toAsciiN` is `toUnicode`, blank
status is `[]`, blank `toAsciiNStatus` is `toUnicodeStatus`, and `""` is the empty string. Escapes are
`\uXXXX` and `\x{XXXX}`. `Xn` codes are `toUnicode`-only, so they do not by themselves make `toASCII`
fail — asserted directly, because misreading that rule would have turned real successes into false
discrepancies.

**`toascii.json`, the URL Standard's *domain to ASCII*, every case:**

| Outcome | Count |
|---|---|
| accepted | 38 |
| expected failure, refused | 19 |
| refused for the DNS-length check | 9 |
| refused for the hyphen checks | 14 |
| refused where **UTS #46 itself** refuses | 7 |
| discrepant | **0** |

The two files specify **different algorithms**, and that is reported rather than smoothed over. The URL
Standard is deliberately more permissive than UTS #46 on hyphens, empty labels, DNS length and some
validation errors, while this profile enables UTS #46's `STD3`, hyphen and DNS-length checks. So every
refusal is *attributed*, not assumed: the suite re-runs the same pinned implementation with exactly one
rule relaxed, and a refusal is only called a declared Solo rule when relaxing that rule produces the
corpus's expected form. The seven remaining cases are `xn--` A-labels the URL Standard passes through
untouched but UTS #46 validates and rejects — `xn--a`, `xn--a.xn--zca`, `xn--ls8h=`, `xn--1ug.example`,
`xn--a-yoc`, `xn--zn7c.com`, `xn--0.com`. Refusing them is the stricter direction, and it is named.

The three `urlStandardOnly` cases are the file's own tagging, counted rather than excluded.

## 4. Diagnostic spellings are bounded, not enumerated

`comparison_spellings` compared the **fold expansion** of every claim. Folding expands — `ß` becomes `ss`,
a word-final `Σ` becomes `ς` — so a fold key is a string no authored spelling of the route can be:
`/STRAßE` is reachable as `/straße`, not as `/strasse`. That invented a reachable spelling for every
claim, including the case-sensitive ones, and on a cross-visibility pair it could refuse a legitimate
pair that no user could confuse.

It now contributes the **canonical** (root-lowercase) path, and only for claims the router compares
insensitively. A case-sensitive claim is reachable by its exact spelling alone. The accepted fold key
keeps its job as the *collision* key; it is no longer evidence of a spelling anyone can type.

Proven in both directions:

* a lookalike that only the canonical spelling produces is found — `/STRAßE` against `/strаße` (Cyrillic
  `а`) matches on `/straße`, and the diagnostic reports that skeleton, not the `/strasse` one;
* a fold-only match on a case-sensitive claim produces **no** finding, and therefore **no** false
  cross-visibility refusal.

Two honest notes. The reserved-namespace check stays deliberately conservative, as accepted: it is a
detection rule that refuses on suspicion, not a claim about reachability, and it is unchanged. And the
`is_exact_only()` gate is *redundant with today's data* — an exact-only literal already carries no
canonical path — so the mutation that removes the gate still passes. That is reported as it is rather
than presented as a proof it is not.

## 5. L3 was wrong, and the new evidence found it

Reviewing L3 against the rule text alongside the new cluster cases found a genuine defect. The
implementation lifted the **base** over its marks. For a single mark that is indistinguishable from a
full reversal — which is all the published §4 example contains — but for two marks of **equal combining
class** it leaves them in the wrong order. Canonical reordering cannot repair that, because NFD does not
reorder marks that share a combining class, so the error would survive into the skeleton.

The rule is now a reversal of the whole cluster, which restores logical order. Evidence, all derived from
the pinned mapping rather than from magic strings:

* multiple marks with **different** combining classes keep their order (the weak half — NFD would repair
  it anyway);
* multiple marks with the **same** combining class keep their order, with the suite first *proving* the
  class equality by showing canonical reordering cannot separate `U+0591` and `U+0596` in either order;
* adjacent clusters keep each mark with its own base;
* a leading mark whose base is already first needs no change;
* an orphaned mark run with no base at its level is left alone rather than attached to another run;
* a route-eligible **spacing mark** (`U+093F`, category `Mc`, class `L`) is **not** moved at the same odd
  level at which an `NSM` is — only `NSM` takes its direction from a base.

All 861,948 official L2 cases and the published §4 example are unchanged by the repair.

Right-to-left routes are now proven through the **ledger** with tokens the grammar accepts. Hebrew vav and
Arabic alef both map to `l`, so `/paypaו` is a real route confusable with `/paypal`: warned as
public/public, both claims kept, and refused across visibility — not only the angle-bracket example the
route grammar refuses. A right-to-left route with no Latin twin is accepted with no finding, which is what
keeps the pass from blanket-refusing internationalized content.


## 6. Every change is shown load-bearing

| Defect re-introduced | Result |
|---|---|
| L3 lifts the base over its marks instead of reversing the cluster | `n139_08 … FAILED` |
| L3's `NSM` class test removed, so any class can be a mark | `n139_08 … FAILED` |
| ledger compares the fold expansion again | `n138_14 … FAILED` |
| browser numeric rule dropped, so `127.1` becomes a DNS name | `n140_04 … FAILED` |
| UTS #46 `STD3` relaxed | `n140_02 … FAILED` |
| trailing-dot refusal removed | `n140_04 … FAILED` |
| ledger's `is_exact_only()` gate removed | passes — the gate is redundant with today's data |

## 7. Two-host verification

Technical run **`46664402738`** at `6554b0c`, attempt 1 — **all three jobs success**:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `142702267655` | success |
| `verify (windows-2025)` | `142702267997` | success |
| `avif-reference-oracle` | `142702267531` | success |

Both hosts: format 15, strict lint 16, workspace tests 17 — now carrying the 776 KB IDNA corpus and the
WPT JSON on each host — N134 51/53, N135 52/54, real-tree architecture 58/59, deny 9, Ubuntu reproducible
release 68. The new corpus passed on Windows first time under the `-text` rule.

## 8. Local gates (WSL Ubuntu 26.04, pinned `rustc 1.99.1`)

`cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -D
warnings` clean; `host_conformance` **5 passed**; `bidi_conformance` **8 passed**; `confusables` **15
passed**; `unicode_conformance` **13 passed**; `route_ledger` **9 passed**; `site_addressing` **11
passed**; `publication_manifest` **29 passed**; `check-architecture` **legal** `packages=4 targets=46
files=96 edges=198` (**edges unchanged**, no new dependency); release build success; `cargo-deny 0.20.2`
advisories/bans/licenses/sources ok; both Linux route gates extracted from the workflow and run
unmodified: N134 and N135 `authentic=accepted mutation=rejected`, exit 0.

## 9. Changed paths

**`bdbc914..6554b0c`** — added `crates/solo-adapters/tests/host_conformance.rs`,
`crates/solo-adapters/tests/data/idna/{IdnaTestV2.txt,toascii.json,README.md}`; edited
`manifest_site_addressing.rs` (the `canonicalize_host_v1` entry point), `manifest_route_ledger.rs`
(bounded spellings), `manifest_route_bidi.rs` (L3 cluster reversal), `lib.rs`, `.gitattributes` (the
`-text` rule for the new corpus), and the two conformance suites. **`main`** — this report.

## 10. What is still not done, stated plainly

* **`urltestdata.json` is not used.** It exercises the whole URL parser — scheme, credentials, path,
  query — which this boundary does not implement and this work order does not ask for. `toascii.json` is
  the WPT file for the host conversion itself, so it is the applicable one.
* **L3 and L4 still have no official corpus.** They are proven from the rule text, from §4's published
  example and by reverting them; that is weaker than L2's 861,948-case proof, and the report keeps them
  separate.
* **The seven URL-Standard cases are a profile difference, not a Solo rule.** They are named
  individually above so a reviewer can disagree with the classification by name.
* Still absent by design: request matching, locale negotiation, canonical-URL generation, rendering,
  publication, activation and deployment.

## 11. Outcome facts

```text
idna_corpus_version=18.0.0
idna_corpus_bytes=776565
idna_corpus_sha256=0236b75c5b20dfd857b3b5cf75509887959d6ab00d6c7bda9b7dc3df518c1fde
wpt_toascii_bytes=9101
wpt_toascii_sha256=644eba9d5b593df8095cfa307222f3014542ff9cc02d555f8e5660059d80470f
idna_rows_usable=6394
idna_rows_not_representable=2
idna_accepted=558
idna_refused_expected=5836
idna_refused_declared=0
idna_refused_profile=0
idna_discrepant=0
wpt_cases=87
wpt_accepted=38
wpt_refused_expected=19
wpt_refused_declared_dns_length=9
wpt_refused_declared_hyphen_checks=14
wpt_refused_profile_tr46=7
wpt_url_standard_only=3
wpt_discrepant=0
host_identity_cases=7
numeric_hosts_refused=12
ipv6_literal_cases=6
default_port_pairs=4
collision_cases=9
diagnostic_spellings=exact,canonical
diagnostic_spellings_for_exact_only_claims=exact
fold_expansion_used_as_spelling=false
canonical_only_lookalike_found=true
fold_only_false_finding_removed=true
reserved_namespace_policy=unchanged-conservative
l3_cluster_reversal=true
l3_moves_only_nsm=true
l3_equal_class_marks_preserved=true
rtl_route_claims_through_ledger=3
l2_conformance_cases=861948
l2_conformance_failures=0
new_dependencies=0
architecture_edges=198
urltestdata_used=false
l3_l4_official_corpus=false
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

