# Execution report

**Work item:** R68 — bind the stored artefact to an exact required inventory; land the index coordinate.

```text
status=INTEGRITY_HARDENED_COORDINATE_LANDED_CANDIDATE_DERIVATION_UNMET
start_revision=c4b73a4
verified_head=472a26a
verified_run=47338722548
required_identity=exact_owner_set_not_count
inventory_self_digest=verified_before_fields
duplicate_headers=refused
bounded_reads=inventory_page_payload_aggregate
exclusive_staging=occupied_root_refused
payload_file_names=injective
sha256=reused_solo_application_sha256_media_worker_bytes_v1
index_coordinate=route.path_coordinate_landed
artefact_unit_cases=7_passed
candidate_derived_construction=not_delivered
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47338722548`** at `472a26a`, all three jobs success.

## 1. Revisions, and what is actually present

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `c4b73a4` |
| Documentation synchronized from `main` | `170490f` |
| Integrity hardening + coordinate fix, **verified head** | **`472a26a`** |
| `main` before this report | `2458188` |

The index correction R67 reported but did not land **is present in the verified revision**:
`crates/solo-adapters/src/page_projection.rs`, inside `DeliveryIndexV1::of`, now compares
`route.path_coordinate(&suffix)` against the origin-scoped claims, replacing the emitted-URL-or-bare-suffix comparison.

## 2. The artefact is bound to an exact required inventory

`PublicationArtefactV1` carries the **required qualified owner inventory** and the **route base** it was emitted under.
`assemble` compares them as an exact set of owners, not a count: a required representation that did not render refuses
the artefact (`Incomplete`, naming the owner), and a rendered representation nobody required refuses it (`ForeignRecord`,
naming the owner). The inventory is persisted independently of the outputs and read back on load, so a reload can no
longer pass the stored count as the requirement.

Every record is checked against the payload it names for content identity, digest, length and **MIME**, and its emitted
path must sit under the stored route base and end with its content key. A payload no record delivers is refused
(`orphan:<key>`).

## 3. Inventory integrity

- The inventory writes **its own digest**; the reader verifies it before trusting any field, so a well-formed edit is
  refused as `CorruptRecord` rather than parsed.
- Duplicate `candidate`, `manifest`, `route` and `pin` headers are refused (`MalformedInventory`); unknown lines and
  field-count mismatches are refused.
- Reads are **bounded before allocation**: inventory bytes, page count, payload count, single-payload bytes and aggregate
  bytes; a symlinked payload is refused.
- Storage is **exclusive**: an occupied root is refused (`ForeignRecord`, `root-not-empty`) and unrelated files are left
  untouched.
- Payload file names are **injective** over position and content identity, replacing the lossy sanitiser under which two
  keys could collapse to one file.
- The digest is the accepted `solo_application::sha256_media_worker_bytes_v1`; the duplicate SHA-256 routine R67 added is
  removed, so the workspace keeps one cryptographic implementation.

**Executed locally: 7 artefact unit cases pass** — SHA-256 vectors, round-trip byte and metadata equality, corrupt
payload, missing and foreign payload, unknown profile (correctly re-signed) with a missing required identity, an
unrequired rendered Page, an orphan payload, an edited inventory, and an occupied root. The same suite runs in both
accepted CI jobs.

## 4. Unmet acceptance criteria — named plainly

1. **Candidate-derived construction is not delivered.** No constructor takes the accepted `UnifiedCandidateV1` with its
   matching snapshot and renders the required Pages itself; callers still supply rendered Page values, and the required
   owner list is derived outside the module. Consequently there is **no end-to-end store, candidate drop, authored-source
   deletion and reload** test, and **no nonpreferred-required-Page-invalid-body** refusal test. This is R68's primary
   shortfall and it is not claimed as done.
2. **Namespace work not done**: no private non-root collision test at the construction boundary, no reserved-grammar
   impossibility proof, no alias versus public/unlisted separation, and the N135-derived repeated Site/Page identifier
   fixture with distinct locators was not attempted. R66's refusal remains neither generalised nor explained.
3. **Not bound to a trusted expected digest** supplied by the caller: the self-digest detects edits, but nothing yet
   compares the stored inventory with an independently expected digest, so integrity is still not authenticity.
4. **Residuals unchanged**: `LegacyEnvelopeValue`/`LegacyAdd` separation, complete output provenance, independent
   candidate digest proof (preferred owner, R46 hidden-only change, nondefault output, twin roots), retained Platform
   catalogue/source/root and opened-to-close revision/root/pin binding, Entity namespace, body mutation and presence,
   catalogue same-byte replacement, foreign/absent root, `r58_01`/`r58_02` strengthening; typed public locations,
   separate pure CommonMark and admitted-GFM C1 oracles with actual output, direct Markdown media, unlisted direct
   delivery, JSON modules, background presentation, transport. Observation stays bounded and non-atomic over a quiescent
   source. No listener, activation, publication, deployment or merge exists.
