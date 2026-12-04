# Execution report

**Work item:** R58 — complete physical evidence, native movement and absence refusal, retained delivery after deletion.

```text
status=PRIMARY_LANDED_WITH_NAMED_SHORTFALL
start_revision=0f26e56
verified_head=ef08601
verified_run=47270475875
same_byte_platform_replacement=refused_platform-changed
platform_source_disappearance=refused_MissingSource
deleted_root_expectation=REFUTED_BY_EXECUTION
retained_delivery_after_deletion=verified_both_hosts
body_mutation_case=withdrawn_not_executed
twin_roots_case=not_executed
qualified_source_binding=not_implemented
platform_change_stamps=still_absent_from_confined_port
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 and Windows 2025: run **`47270475875`** at `ef08601`, all three jobs success
(`fmt`, clippy `-D warnings`, oracle).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `0f26e56` |
| Documentation synchronized from `main` | `1bb377d` |
| Retained-port consistency + probed refusal fixture | `21cf4ad` — CI failed |
| Per-case disposable roots | `773be8b` — CI failed |
| Body-mutation case withdrawn | `c323192` — CI failed (clippy) |
| Probe field removed | `f0b028f` — CI failed |
| Deleted-root probe recorded as refutation | `a431d0b` — CI failed |
| Stale duplicate block removed, **verified head** | **`ef08601`** |
| `main` before this report | `c96f71c` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. Executed physical evidence

**Retained ports now re-check themselves.** Every read from `RetainedEntityAssetsV1` requires the recorded length,
the owned bytes and the recorded fingerprint to agree, and refuses `ChangedDuringRead` otherwise. The retained
Platform catalogue is served only while its bytes, length and fingerprint still match its recorded evidence; a
retained Platform source is served only for a well-formed identifier under its bound with a self-consistent record.
A corrupt retained record can therefore never pose as the approved object.

**Real Platform movement is refused by the typed cause.** `r58_01` takes the installed home icon in a disposable
Platform root, renames the live object into a kept directory so the platform cannot reuse its identity, writes the
**identical bytes** to a fresh object at the original path, and the union refuses with exactly
`platform-changed: icons/icon-home.svg`. R57's byte-injection case is superseded: identity alone now refuses.

**Disappearance is refused.** Deleting the same source between the two complete passes refuses with
`platform-live-read-refused: PlatformAssetReadRefusalV1 { kind: MissingSource, position: Some(0) }`.

**Retained delivery after deletion is verified on both hosts** (`r58_02`): a candidate is built from one Platform logo,
two Entity graphics and one page body; then both Entity graphics, the page body and the Platform icon are deleted. The
page still renders **byte-identical HTML**, every retained identity, digest, bytes and MIME are unchanged, each exact
`https://example.org/_solo/media/…` emitted path still resolves, no authored name reaches a delivered path, and the
Entity transfer counters are unchanged — proving no live read after the settle.

## 3. An expectation refuted by execution

I expected an adopted root deleted behind the capability to refuse the observation as `root-unavailable`. It does not:
the observation **completes**, reporting the member as absent with nothing retained. Absence surfaces later, not at the
observation stage. The false assertion is removed and the finding recorded; the claim is not carried.

The body-mutation case was also withdrawn: the accepted order is assets-1, bodies-1, bodies-2, assets-2, so **no other
source's stage falls between the two complete body passes**, and a body cannot be moved after its first observation by
any caller. Asserting a refusal there would have manufactured one.

## 4. Unmet acceptance criteria — named, not claimed

1. **No twin-root case**: stable twins with equal portable candidate identity and distinct physical evidence are
   unexecuted.
2. **No body presence-change case**, and no catalogue-movement case.
3. **Platform change stamps still absent**: `PhysicalIdentityV1` carries container/object components only and the
   confined Platform port exposes no `changed_nanos`, so Platform evidence cannot meet the Entity field set without
   changing an accepted interface — deferred, not silently claimed.
4. **Exact qualified source binding not implemented**: a fully qualified obligation identity is still not matched to
   its exact checked physical source, and duplicate valid uses across owners are not yet proven to preserve one
   evidence.
5. **No zero-platform-transfer-after-settle assertion** (the counters prove the Entity half only).
6. **Unchanged residuals**: qualified provenance, canonical origin and base-prefixed namespace coordinate, disjoint
   Facets and repeated Site/Page identifiers, validated Site label or decorative logo alt, self-describing stored
   artefact, complete required Page render validation, typed public locations, C1 pure-CommonMark and admitted-GFM
   oracles with application output, direct Markdown media, unlisted direct delivery, JSON modules, background
   presentation and transport. Observation remains bounded and non-atomic over a quiescent source; forgery tests
   remain structural; no listener, activation, publication, deployment or merge exists.
