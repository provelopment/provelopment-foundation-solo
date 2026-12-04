# Execution report

**Work item:** R69 — candidate-derived artefact construction and native reload evidence.

```text
status=PRIMARY_UNMET_ONE_GUARD_FIXED_BLOCKER_IDENTIFIED
start_revision=472a26a
verified_head=4e7821b
verified_run=47342851239
no_follow_guard=implemented_executed
candidate_derived_constructor=attempted_withdrawn
end_to_end_reload_evidence=none
artefact_unit_cases=7_passed
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47342851239`** at `4e7821b`, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `472a26a` |
| Documentation synchronized from `main` | `d12449c` |
| No-follow guard fix, **verified head** | **`4e7821b`** |
| `main` before this report | `c2db6c7` |

## 2. What was implemented and actually executed

**The ineffective link check is fixed.** The reader called `std::fs::metadata`, which follows links, so its
`is_symlink()` test could never fire. Payloads and Page documents are now inspected with `std::fs::symlink_metadata`,
the entry itself must be a regular file, and its declared length is bounded before any read. A link into an
unrelated tree is now refused as `CorruptRecord` instead of being followed and read as if it were a stored payload.

Executed evidence: workspace builds, `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, and
**7 artefact unit cases pass** on both CI hosts. No new test was added for the link case itself, so this guard is
implemented and compiled but only exercised indirectly — that distinction is deliberate below.

## 3. The primary requirement is not met, and here is the exact blocker

Candidate-derived construction was **attempted and withdrawn**. A `from_candidate` constructor was written that would
have enumerated the required representations from the accepted candidate's seal, rendered each through
`project_candidate_page_v1`, and refused the whole artefact on any non-`200` or render failure. It does not compile
because **the sealed representation type cannot enumerate itself**:

- `RepresentationSealV1` exposes `declared_locale`, `declared_route`, `declared_members`, `chosen_locator`,
  `chosen_sha256`, `chosen_bytes` and `confirmed_absent_count` — **no canonical URL and no qualified owner**.
- The canonical-URL accessor at `candidate_seal.rs:462` belongs to a different sealed type, not to the representation.
- Enumerating instead from `IntegratedSiteSnapshotV1` needs a per-Site representation accessor that is likewise absent;
  only Site-level counts are exposed.

So a candidate-driven required inventory needs a **new accessor on the seal or the snapshot**. That is an interface
addition to accepted types, not a fix inside the artefact module, and I did not make it unilaterally. Rather than ship a
constructor that compiles against a guessed API, or claim integration I could not verify, the code was withdrawn and the
branch carries only what I could prove.

Consequences, stated plainly:

1. **No end-to-end store, candidate drop, authored-source deletion and reload test exists.** This is the third round in
   which the primary item is unmet.
2. **No nonpreferred-required-Page-invalid-body refusal test exists.**
3. **The artefact still cannot be built from a candidate at all** — only from caller-supplied rendered Page values with
   an exact required-URL set. The assembly seam is checked and set-exact, but it is not candidate-derived.
4. **Multi-Site routes are unproven** beyond the single `route_base` shape check; per-Site origin/base binding of each
   record was part of the withdrawn constructor.
5. **Not bound to a trusted expected digest** held outside the store; integrity remains distinguishable from
   authenticity but is not yet established against an independent expectation.

## 4. Other remaining criteria

Namespace work still outstanding: no private non-root collision test at the construction boundary, no reserved-grammar
impossibility proof, no alias versus public/unlisted separation, and the N135-derived repeated Site/Page identifier
fixture with distinct locators was not attempted. Resolved earlier and preserved: the construction coordinate
correction (`route.path_coordinate` in `DeliveryIndexV1::of`), the single accepted SHA-256, exact required-owner set
validation, inventory self-digest, duplicate-header refusal, exclusive staging, injective payload names and the bounded
count/byte limits.

**Residuals unchanged**: `LegacyEnvelopeValue`/`LegacyAdd` separation, complete output provenance, independent candidate
digest proof (preferred owner, R46 hidden-only change, nondefault output, twin roots), retained Platform
catalogue/source/root and opened-to-close revision/root/pin binding, Entity namespace, body mutation and presence,
catalogue same-byte replacement, foreign/absent root, `r58_01`/`r58_02` strengthening; typed public locations, separate
pure CommonMark and admitted-GFM C1 oracles with actual output, direct Markdown media, unlisted direct delivery, JSON
modules, background presentation, transport. Observation stays bounded and non-atomic over a quiescent source. No
listener, activation, publication, deployment or merge exists.

## 5. Recommendation to the MCA

Authorise one interface addition — a `canonical_url()` and qualified-owner accessor on the sealed representation, or an
enumerable representation list on the integrated snapshot — and the constructor and its end-to-end reload test become
straightforward. Without it, every further round either repeats this blocker or produces another standalone hardening
iteration, which is explicitly not what R69 asked for.
