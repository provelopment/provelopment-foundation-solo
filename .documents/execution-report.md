# Execution report

**Work item:** R60 — correct the qualified obligation coordinate, compare artwork stamps, executed acceptance.

```text
status=PRIMARY_DEFECTS_CORRECTED_AND_EXECUTED
start_revision=a014201
verified_head=7c6db23
verified_run=47282713633_attempt2
duplicate_key=owner+namespace+reference+role+slot+exposure+local_position
declaring_owner_recorded=true
canonical_identity_fields=9
artwork_loop_compares=identity+length+links+stamps+fingerprint+digest
stamp_only_change=refused_platform-changed
false_duplicate_case=executed_two_roles_one_source
first_attempt_fixture_obligation_count=1
disjoint_owner_case=not_executed
duplicate_negative_case=not_executed
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 and Windows 2025: run **`47282713633`** at `7c6db23`, attempt 2, all three jobs success.
Attempt 1 was green on Ubuntu and failed on Windows **only** in `n102::n102_04` (media-worker fault-injection smoke,
unrelated to this change); the failed job was re-run and passed.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `a014201` |
| Documentation synchronized from `main` | `ccf8479` |
| Complete coordinate + artwork stamps + `r60_01`/`r60_02` | `3c9d74f` — CI failed (`r60_01` fixture) |
| Fixture corrected, `r60_02` restored, **verified head** | **`7c6db23`** |
| `main` before this report | `ddbabcb` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The false duplicate is corrected

R59's key was `(namespace, reference, local_index)`, which refused legitimate distinct obligations. The coordinate is
now the **whole typed obligation**: declaring owner, namespace, exact reference, role identity, authored slot, exposure
and the obligation's own local position — `QualifiedCoordinateV1`. Only an exact repeat of every component is refused
as `duplicate-qualified-obligation`. `AcquiredAssetV1` records the declaring owner beside the position and answers it
through `declaring_owner()`, and the portable canonical identity line carries both, so the recorded evidence names the
declaration that produced it rather than a position alone.

## 3. The artwork comparison now compares stamps

`verify_platform_observation_v1`'s per-artwork loop compared identity, length, fingerprint and SHA-256 only. It now
compares **links and `changed_nanos`** as well, so a Platform artwork that moves without changing a byte is refused.
That is the one mutation no byte comparison can see, and it is executed: `r60_02` rewrites the installed home icon
**in place** with its own identical bytes — same identity, bytes, length, fingerprint and digest, only the stamps move —
and asserts the exact refusal `assets-refused: PlatformRead("platform-changed: icons/icon-home.svg")`, after a stable
control run in the same test that unifies. **Passed on Ubuntu and Windows.**

## 4. The false-duplicate regression is executed

`r60_01` authors two typed obligations — `favicon` and `logo` — over the **one identical** `favicon.png`, each at its
own list's first position, reads them through `candidate.acquisition().assets()`, and asserts two obligations, both
`local_index() == Some(0)`, both naming `favicon.png`, one SHA-256, **distinct roles**, a recorded declaring owner and

## 5. Unmet acceptance criteria — named, not claimed

1. **No disjoint-owner case**: two Facets or Sites with repeated local IDs each declaring one source is unexecuted; the
   executed case varies role identity within one owner.
2. **No negative duplicate case**: an exact repeat of the full coordinate is refused in code but not exercised by a
   fixture.
3. **The owner coordinate is diagnostic, not yet canonical across the pipeline**: the declaring owner is recorded in
   evidence and folded into `source_identity`, but effective and declaring owner are not carried into package media,
   ordered delivery associations, or the renderer's exact ordered comparison (`LegacyEnvelopeValue` / `LegacyAdd`
   matching is still unimplemented).
4. **`unified_candidate_digest_v1` still omits `local_index` and the owner**, so a hidden-only provenance change stays
   invisible in the candidate identity; only `source_identity` distinguishes it.
5. **Unexecuted physical proof**: body mutation after the first body read, body presence change, catalogue same-byte
   replacement, foreign root and absent root, and twin roots with equal portable digest and different physical
   evidence.
6. **`r58_01` still asserts presence rather than the exact underlying cause string**; `r58_02` still lacks Platform
   counters and record-to-shared-byte digest/MIME agreement.
7. **Retained Entity namespace refusal and exact revision/root/pin binding on the callable close** remain open, as does
   verifying the parsed catalogue model against the approved bytes in the no-reference case.
8. **Unchanged residuals**: canonical origin and base-prefixed namespace coordinate, disjoint Facets and repeated
   Site/Page identifiers, alias versus public/unlisted separation, validated Site label and decorative logo alt,
   self-describing stored artefact, complete required Page render validation, typed public locations, separate pure
   CommonMark and admitted-GFM oracles with actual output, direct Markdown media, unlisted direct delivery, JSON
   modules, background presentation and transport. Observation remains bounded and non-atomic over a quiescent source;
   no listener, activation, publication, deployment or merge exists.

exactly **one** retained payload. That is the shape R59 refused. **Passed on both hosts.** The first attempt failed
honestly: `two_page_manifest` declares the graphic once and the second page inherits it, so the executed count was **1**
(`assertion left == right failed: one obligation per declaring owner`); the fixture was corrected, not the assertion.
