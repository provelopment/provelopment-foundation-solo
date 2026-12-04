# Execution report

**Work item:** R59 — Platform physical evidence correction, authored-position binding, exact duplicate refusal.

```text
status=PARTIAL_LANDED_AND_VERIFIED_WITH_NAMED_SHORTFALL
start_revision=ef08601
verified_head=a014201
verified_run=47275953271
platform_change_stamps=carried_through_port_evidence_observation_retained_and_comparison
platform_links=actual_not_asserted
authored_local_index=bound_into_evidence_and_identity
duplicate_qualified_obligation=refused
body_mutation_case=appended_then_withdrawn_unexecuted
two_position_fixture=unexecuted
declaring_owner_coordinate=not_recorded
twin_roots=not_executed
catalogue_same_byte_case=not_executed
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 and Windows 2025: run **`47275953271`** at `a014201`, all three jobs success
(`fmt`, clippy `-D warnings`, oracle, every accepted suite).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `ef08601` |
| Documentation synchronized from `main` | `0b38ace` |
| Platform stamps + authored-position binding, **verified head** | **`a014201`** |
| `main` before this report | `ab2aeae` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The authorized narrow correction, landed

The confined Platform port result now carries the `changed_nanos` the native handle actually reported, exactly as
the Entity half already did, and it is threaded without inventing anything new:

- `PlatformCatalogueSourceV1::Present` and `PlatformAssetSourceV1::Present` carry `changed_nanos`, filled by the
  adapter from the same confined document it already reads.
- `PlatformAssetSourceEvidenceV1` keeps the stamps and the **actual** link count — the observation no longer asserts
  `links: 1` — and answers both.
- `ObservedPlatformSourceV1`, `ObservedPlatformSourcesV1`, `TransferredCatalogueV1`, the single-transfer wrapper,
  `RetainedPlatformAssetsV1` and `RetainedPlatformSourceV1` all carry and serve the stamps, so the retained port hands
  the inspection the same evidence the observation recorded.
- The second complete Platform pass now compares stamps as well as bytes, identity, length, links, fingerprint and
  digest, and the catalogue comparison covers its stamps too.

The pin's approved checks, the two live catalogue transfers, the single-transfer sharing and every accepted refusal are
unchanged: the whole workspace builds with `-D warnings` and every accepted suite passes on both hosts.

## 3. Authored-position binding and duplicate refusal

`AcquiredAssetV1` now records the obligation's authored `local_index` beside namespace, reference, role, slot,
exposure, logical path, length and digest, and folds it into the canonical identity line with the same
named-and-counted framing as the rest. Evidence construction refuses `duplicate-qualified-obligation: <reference>`
when two inspections claim the same exact `(namespace, reference, local position)` coordinate, so one obligation's
record can never silently stand in for another's; distinct obligations over one shared source remain distinct records
with one retained payload.

## 4. What was appended and then withdrawn

I wrote the two cases this round most needed — a body mutated by the Entity proxy **after** its first transfer was
answered, and one file authored under two obligations — and could not make that fixture compile inside the run: the
second snapshot shadowed the `snapshot` helper and the candidate exposes no acquisition accessor to read the recorded
positions from a test. Rather than weaken the assertions or ship an unbuildable test, both were removed before the
verified commit. They are therefore **unexecuted**, and nothing in this report claims them.

## 5. Unmet acceptance criteria — named, not claimed

1. **No executed case for the new stamps**: the Platform `changed_nanos` path compiles and every accepted suite
   passes, but no test yet asserts that a stamp-only change is refused, or that the retained Platform port serves the
   same stamps it observed.
2. **Declaring-owner coordinate not recorded**: evidence carries the authored local position, not the declaring
   owner's identity, so the full qualified coordinate (declaring versus effective owner) is still absent from the
   package, media and ordered associations.
3. **Duplicate refusal has no executed fixture**: the refusal is implemented and exercised only by compilation and
   the accepted suites.
4. **Unexecuted**: body mutation between the passes, two obligations over one shared source, twin roots with equal
   portable digest and different physical evidence, catalogue same-byte replacement, body presence change.
5. **`r58_01` still asserts presence, not the precise string**: the exact `platform-changed` and `MissingSource`
   causes were printed in the logs but the test asserts `expect_err` only; the plan's request for exact underlying
   assertions remains open.
6. **`r58_02` still lacks Platform counters** and record-to-bytes agreement for the Platform half.
7. **Unchanged residuals**: canonical origin and base-prefixed namespace coordinate, disjoint Facets and repeated
   Site/Page identifiers, validated Site label and decorative logo alt, self-describing stored artefact, complete
   required Page render validation, typed public locations, C1 pure-CommonMark and admitted-GFM oracles with
   application output, direct Markdown media, unlisted direct delivery, JSON modules, background presentation and
   transport. Observation remains bounded and non-atomic over a quiescent source; no listener, activation,
   publication, deployment or merge exists.
