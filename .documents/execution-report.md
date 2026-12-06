# Execution report

**Work item:** R95 — required root identities before transfer, and catalogue-model approval from the transferred bytes.

```text
status=ROOT_IDENTITY_REQUIRED_AND_CATALOGUE_MODEL_APPROVED
start_revision=2be144f
verified_head=73b8167
verified_run=47618368888
none_equals_none=closed
root_identity=required_at_open_before_any_transfer
entity_root_tokens=entity-root-identity-unprovable_opened-entity-root-mismatch
platform_root_token=platform-root-identity-unprovable
port_agreement=body_graphic_root_disagreement_refused
catalogue_model=approved_by_authoritative_parser_over_transferred_bytes
windows_trusted_parent=unchanged
semantic_inventory=unchanged
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47618368888`** at `73b8167`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `2be144f7392c0f9a2ea822a33d43cd00890fd127` (verified R94) |
| Canonical documentation synchronised from `main` | `a46e5fe` (branch commit `84a97a1`) |
| Required identities, catalogue approval, delegating ports | `7403ec2` (run `47617470489`, **failure**), then `73b8167` (**verified**) |

## 2. The `None == None` defect is closed

R94 compared `Option<PhysicalIdentityV1>`, so two incapable ports agreed. Now:

- **Identity is a precondition of the open.** `open_candidate_graphics_v1` asks both ports for their root identity
  **before** `transfer_catalogue_once_v1`, before any source read and before anything is retained, and refuses
  `entity-root-identity-unprovable` / `platform-root-identity-unprovable` when a port states none.
- **The opened value is non-optional**: `OpenedCandidateGraphicsV1` holds `PhysicalIdentityV1` values, not `Option`s, so
  no closure can compare two absences.
- **Close requires the same objects**, mapping a vanished closing identity to `…-root-mismatch … closing=None` rather
  than to agreement.
- **The body port and the graphic port must agree.** `unify_candidate_over_ports_v1` compares
  `SourceReadPort::root_evidence` with `GraphicAssetReadPort::root_evidence` over the same Entity port and refuses
  `entity-root-port-disagreement` when they differ, so a candidate cannot be assembled from one tree and measured
  against another.
- **Legitimate delegating ports forward evidence.** `ProxiedV1`, `UnionPortV1`, `EntityPortV1`, `PlatformPortV1`,
  `CountingEntityPortV1` and `ProbedPlatformPortV1` forward their held capability's identity; only the deliberately
  anonymous ports state none.

## 3. Catalogue-model approval, not model agreement

At the open, after the single transfer and before anything is derived from it, the library is approved three ways: the
transferred bytes must hash to `APPROVED_PLATFORM_CATALOGUE_SHA256_V1`, the selected version must be
`APPROVED_PLATFORM_LIBRARY_VERSION_V1`, and the **authoritative parser** must turn those same bytes into exactly the
supplied model (`catalogue-model-not-the-approved-parse` otherwise). Comparing two supplied models is no longer sufficient
evidence, and a candidate that declares **no** Platform reference is approved identically.

## 4. Executed evidence — assertions actually reached

Both new tests passed on both hosts in the verified run.

- **`r95_01`** — an Entity port that states no root is refused at the open with `entity-root-identity-unprovable`, and the
  counting Platform port records **0 catalogue transfers**, proving identity precedes transfer. A twin Entity root
  (identical content, another object) cannot close: `opened-entity-root-mismatch`. The stable control closes with
  non-empty evidence and one projected owner.
- **`r95_02`** — the same approved bytes with a substituted model (a second valid catalogue parsed from a modified
  document, asserted different) is refused with `catalogue-model-not-the-approved-parse`; a catalogue document replaced on
  disk is refused with `catalogue-is-not-the-approved-pin`; a catalogue document removed from the root is refused at the
  transfer, before any model is considered.

Preserved and green in the same run: R94's twin Platform root, version and digest refusals and its stable control; R93's
foreign root, repinned library, revised source and agreeing close; R92's exact `https://example.org/en-001/caf%C3%A9` and
alias **308** with the canonical `Location`; R90's delivery boundary; R89's pins; the R57/R58 movement and
retained-byte cases; the two-pass transaction and the single catalogue transfer.

## 5. The failure that proved the requirement bites

Run `47617470489` (`7403ec2`): `r95_01` and `r95_02` passed, while three accepted fixtures failed — `r58_01`/`r58_02` with
`entity-root-port-disagreement: body=Some(...) graphics=None` and `r60_02` with `platform-root-identity-unprovable`. The
requirement was correct and two delegating test ports were not forwarding; `73b8167` fixes exactly that, and only that.

## 6. Remaining limitations

1. Windows trusted-parent/ACL enforcement is still not implemented, and the enforceable trusted-capability boundary stays
   open. This is the second round in which it was requested and not delivered.
2. Semantic inventory validation is still unchanged: matching-anchor malformed declaration before payload,
   malformed-record versus expected-digest precedence, host-derived listing limits, symmetric pre-create/pre-transfer
   limits, bounded pre-create inventory-size refusal and the final bounded re-list.
3. Representation and media residuals were not extended this round: no new selected-locator, repeated-ID-after-reload,
   public/unlisted separation or media-provenance assertions were added.
4. Catalogue liveness is proven at the open only. Replacement, change and removal are refused when the library is
   transferred; a catalogue that moves between the two passes is still R57/R60 platform-changed evidence.
5. Transfer counters are asserted for the open path (zero transfers before a missing identity is refused); the close path
   still relies on R57 counters.
6. No merge, activation, publication, deployment or release exists, and none was attempted.
