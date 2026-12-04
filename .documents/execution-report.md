# Execution report

**Work item:** R67 — first concrete stored publication artefact; index coordinate correction.

```text
status=PRIMARY_PARTIAL_VERIFIED_WITH_NAMED_SHORTFALL
start_revision=2fd3ef9
verified_head=c4b73a4
verified_run=47334390450
artefact_profile=solo.publication-artefact.v1
artefact_scope=inventory+pages+payloads,store+load
required_page_validation=enforced_at_assemble
corruption_missing_foreign_refusals=executed_locally
artefact_unit_cases=5_passed
sha256=local_fips_180_4_matches_published_vectors
index_coordinate=route.path_coordinate
repeated_identifier_fixture=not_attempted
candidate_sourced_artefact_build=not_executed
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47334390450`** at `c4b73a4`, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `2fd3ef9` |
| Documentation synchronized from `main` | `0b5f862` |
| Artefact module + index coordinate fix, **verified head** | **`c4b73a4`** |
| `main` before this report | `d60f72f` |

Branch stays unmerged; `main` carries documentation only.

## 2. The stored publication artefact exists

`crates/solo-adapters/src/publication_artefact.rs` defines `solo.publication-artefact.v1`: a versioned, self-describing
inventory of the candidate identity, the checked manifest digest, the platform pin, **every required qualified Page**
with its exact rendered bytes, digest and length, the ordered records each Page delivers (content key, emitted path,
MIME, length, digest), and **each retained payload once** with its MIME, length and digest.

- `assemble` refuses (`Incomplete`) when the number of rendered Pages differs from the required count — graphic
  approval alone is not a published Page — and refuses duplicate page URLs, duplicate content identities, a record
  naming no stored payload, and a payload whose digest or length disagrees with its own bytes (`CorruptRecord`).
- `store` writes the inventory, one document per Page and one file per content identity.
- `load` parses the inventory strictly and verifies each stored document's and payload's **length and digest**,
  refusing `UnsupportedProfile`, `MalformedInventory`, `MissingRecord`, `CorruptRecord` and `ForeignRecord`; a payload
  present but unlisted is never adopted. Verified integrity only — `grants_serving_authority()` is `false`.

The digest is FIPS 180-4 SHA-256 computed inside the workspace (no new dependency) and matches the published `""`/`"abc"`
vectors in a unit test.

**Executed locally: 5 artefact unit cases pass** — SHA-256 vectors, store/reload byte-and-metadata equality, corrupt
payload refused, missing and foreign payload refused, unknown profile refused and a missing required Page refused. The
same suite runs in the accepted CI job on both hosts.

## 3. The index constructor compares one coordinate

`DeliveryIndexV1::of` no longer compares a claimed path with the emitted absolute URL or the bare suffix. It derives
`route.path_coordinate(&suffix)` — the Site's own base plus the suffix — and compares that, the same coordinate the
renderer checks, against the origin-scoped ledger claims.

## 4. Unmet acceptance criteria — named, not claimed

1. **The artefact was not yet built from a live accepted candidate.** No test assembles it from `UnifiedCandidateV1`
   and real rendered Pages, so "every required Page actually rendered" is enforced by count but not yet demonstrated
   end to end, nor is reload **after deleting the disposable authored sources** demonstrated.
2. **Repeated-identifier rendering was not attempted this round.** The R66 refusal is not generalised here; the plan's
   diagnosis (the earlier fixture used the same Markdown locator for both Pages) is neither confirmed nor refuted,
   because no N135-derived fixture with distinct locators was built.
3. **No private-boundary refusal test for a legal-but-colliding non-root path**, and the reserved-namespace grammar
   impossibility proof plus alias versus public/unlisted separation remain outstanding.
4. **Provenance and physical evidence unchanged**: `locate_legacy_inspection` still separates `LegacyEnvelopeValue`
   from `LegacyAdd` only by the absent-slot rule; no independent digest-framing fixture, preferred-owner invariance,
   R46 hidden-only change, nondefault output or twin-root proof; retained body mutation/presence, catalogue same-byte
   replacement, foreign/absent root, `r58_01`/`r58_02` strengthening, Platform evidence and revision/root/pin binding.
5. **Unchanged residuals**: complete required Page render validation, typed public locations, separate pure CommonMark
   and admitted-GFM oracles with actual output, direct Markdown media, unlisted direct delivery, JSON modules,
   background presentation, transport. Observation stays bounded and non-atomic over a quiescent source; no listener,
   activation, publication, deployment or merge exists.
