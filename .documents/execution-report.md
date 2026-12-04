# Execution report

**Work item:** R71 — execute the candidate-derived artefact vertical slice.

```text
status=CANDIDATE_SLICE_EXECUTED_ON_BOTH_HOSTS_PARTIAL
start_revision=cefb1f3
verified_head=851e9ba
verified_run=47352213902
case_executed=r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted
case_result=ok_on_ubuntu_24_04_and_windows_2025
constructor_origin_defect=fixed_from_owning_claim_origin
identity=candidate.candidate_digest
load_expectation=external_inventory_digest_enforced
nonpreferred_refusal_case=not_written
pin=candidate_unreached_still_caller_supplied
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47352213902`** at `851e9ba`, all three jobs success. The log shows
`test r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted ... ok` **twice**, once per host.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `cefb1f3` |
| Documentation synchronized from `main` | R70 report `d1e5d03` |
| Vertical slice, **verified head** | **`851e9ba`** |
| `main` before this report | `d420b50` |

## 2. The executed case, and what it actually proves

`r71_01` runs the two-Site non-root fixture (`two_facet_base_manifest`: `https://example.org` and
`https://secondary.example.org/s`) through the real pipeline and the real constructor:

- `unify_candidate_v1` produces the candidate from an actual `Root` with two authored bodies and one authored PNG.
- `from_candidate(&candidate, &snapshot, …)` renders **both required Pages through the production renderer**.
- Asserted: artefact identity equals `candidate.candidate_digest()`; revision equals `snapshot.source_digest()`; two
  Pages and two required owners; the exact canonical URLs `https://example.org/en-001/home` **and**
  `https://secondary.example.org/s/en-001/home-secondary` (the non-root base survives); **one shared payload** for the
  single authored PNG across both Sites.
- The artefact is stored into a fresh disposable root, the expected **inventory digest is captured outside the store**,
  then the candidate, the snapshot and the artefact are dropped and **both authored bodies and the authored graphic are
  deleted from the Entity root**.
- `load_expected(root, expected)` reloads and reproduces the inventory digest, the candidate identity, each required
  Page's **exact bytes** and the shared payload's **exact bytes**.
- A foreign expectation is refused with the exact detail `expected-inventory-digest`.

Before it passed, the case failed twice — which is the evidence that it really executes: first the clippy gate, then
`Root::remove` deleting the graphic at the wrong path (`assets/favicon.png`). Both were fixed, not worked around.

## 3. Defects corrected

1. **The deterministic constructor defect is fixed.** `split_origin_v1` was being handed the localized canonical Page URL
   and returned `None` for every ordinary `/en-001/...` path, so final assembly failed with `no-required`. The artefact's
   recorded base now comes from the **ledger claim that owns each representation** (`claim.origin()`), and each record is
   still bound to **its own Page's origin**, so two Sites validate independently.
2. **Identity is the authoritative candidate digest.** `candidate.candidate_digest()` replaces the body-seal digest.
3. **The expectation is external.** `inventory_sha256()` exposes the inventory digest and `load_expected` refuses a store
   whose inventory is not the one held outside it, covering the self-consistent-tamper case.
4. Claim selection no longer requires a canonical path: a canonical claim is preferred and any claim owning the
   representation is accepted, so an unlisted or sensitive exact claim addresses a required Page instead of vanishing.

## 4. Unmet acceptance criteria

1. **The Platform pin is still supplied by the caller.** `UnifiedCandidateV1` carries `acquisition`, `seal`,
   `projections`, `default_owner`, `candidate_digest`, `physical` and `payload_store` — **no pin** — and
   `CheckedPlatformPinV1` (`library_version`, `catalogue_sha256`) is reached from another type. Deriving it from
   retention evidence needs one narrow accessor; the value is a parameter today and is **not** claimed as
   candidate-derived.
2. **The nonpreferred required invalid-body refusal case was not written**, so "any unsupported required output refuses
   the whole artefact" is implemented but unexecuted.
3. **Record URL checking is origin-prefix plus key-suffix**, not exact equality against the validated base and reserved
   suffix; a lookalike base under the same origin would not be caught yet.
4. **Confinement is not done**: payload and Page reads are guarded direct `std::fs` reads with `symlink_metadata`
   regular-file and size checks, not the workspace's held-root, no-follow, bounded-transfer primitives, and limits are
   compared after metadata rather than before allocation. The reload proof is scoped to a **trusted disposable root**.
5. **Per-Site visibility is not persisted**: the required inventory is the sealed owner set plus canonical URLs; ordered
   association metadata beyond delivery records is not yet carried.
6. **Namespace proofs outstanding**: private non-root full-coordinate collision, reserved-grammar exclusion,
   alias/public-unlisted separation, and the N135_11-derived repeated Site/Page identifier fixture.
7. **Residuals unchanged**: `LegacyEnvelopeValue`/`LegacyAdd`, slot/exposure/origin/operation/source-output provenance,
   exact physical mapping, independent candidate digest framing (preferred owner, R46 hidden, nondefault output, twin
   roots), retained Platform catalogue/source/root, opened-to-close revision/root/pin, Entity namespace, body mutation,
   catalogue replacement, foreign/absent root, `r58` causes/counters/lookup; typed locations, pure CommonMark and
   admitted-GFM C1 oracles with actual output, direct Markdown media, unlisted direct delivery, JSON modules, background
   presentation, transport. No listener, activation, publication, deployment or merge exists.

