# Execution report

**Work item:** R62 — ordered delivery provenance, complete owner serialization, candidate identity v4.

```text
status=PRIMARY_LANDED_AND_VERIFIED_WITH_NAMED_SHORTFALL
start_revision=5899ed9
verified_head=dbc1df9
verified_run=47300764989
owner_serialization=level+entity+facet+site+page+full_locale
describe_as_identity=false
candidate_digest=solo.unified-candidate.v4
digest_added=owner_canonical_text+payload_declaring_owner+position+output_length
both_projection_case=executed
shared_allocation_asserted=Arc::ptr_eq
windows_failure_cause=shared_platform_temp_tree
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47300764989`** at `dbc1df9`, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `5899ed9` |
| Documentation synchronized from `main` | `01ebcb3` |
| Canonical owner text + digest v4 + `r62_01` | `3745604` — CI failed (`r61_01` assertion) |
| `r61_01` reads the new coordinate | `73da49a` — Ubuntu green, Windows failed |
| Separate Platform roots per case, **verified head** | **`dbc1df9`** |
| `main` before this report | `aa2dedc` |

Branch stays unmerged; `main` carries documentation only.

## 2. One complete owner serialization

`QualifiedOwnerV1::canonical_text()` is the canonical form:
`level=<0..4>;entity=…;facet=…;site=…;page=…;locale=<full tag>`, `-` for an absent level. It carries the owner's own
**level** and the **full representation locale** — the exact defect R61 named, where the adapter rebuilt a partial
coordinate and dropped the locale. The adapter token now delegates to it, so there is one authoritative
representation, no parallel tuple and no debug text. `describe()` remains a diagnostic rendering and is no longer used
for identity: the candidate digest's owner section and the rendered Page identity both use `canonical_text()`.

## 3. Delivery provenance is framed in the authoritative identity (v4)

`solo.unified-candidate.v4`. Each payload section now frames the payload's own **declaring owner**
(`winning_owner` → canonical text), its authored **local position**, its exact **output length**, plus namespace, role,
slot, reference, content key and both digests; the owner section uses the canonical text. Ordered associations,
records, media, bodies (with exact lengths), Site paths and the catalogue pin were already framed.

## 4. Both disjoint Page projections, executed (`r62_01`)

Extends R61's two-disjoint-Facet fixture (`main` / `secondary`, each with its own Site, Page, route and body, each
declaring `favicon.png` at position 0) through the **projections**: two qualified projections with distinct canonical
owner texts (`level=`, `;locale=` asserted); each separately approved with exactly **one** payload, **one** ordered
association at `entry_position() == 0` naming the checked source; and both Pages holding **the same retained
allocation** via `shares_allocation_with` (`Arc::ptr_eq`), not two equal copies. **Passed on both hosts.**

Two failures are on the record rather than hidden:
1. `3745604` failed `r61_01`, which asserted the recorded owner began `entity:`. That was the shape of the partial
   coordinate this round replaced; the assertion now states the canonical shape it observed.
2. `73da49a` passed Ubuntu but failed Windows on both disjoint-Facet cases. Both ran `PlatformRoot::new("disjoint")`,
   so two concurrently running tests could create and inspect **one** temporary tree; each case now owns its own
   Platform and Entity root. No assertion was weakened.

## 5. Unmet acceptance criteria — named, not claimed

1. **Provenance is not yet carried into `DeliveryAssociationV1`, `DeliverySourceV1` or `ProjectedMediaV1` as owner
   text.** They still carry role, slot, namespace, reference and the origin local index. `ProjectedMediaV1::item`'s
   eleven-argument seam would need the declaring owner (payload) and effective owner (projection) threaded through;
   not done, so the association-level owner and the renderer's exact ordered effective-provenance comparison remain
   open (`LegacyEnvelopeValue` / `LegacyAdd` matching still unimplemented).
2. **No independent expected-framing fixture.** The digest sensitivity, preferred-owner independence, R46 hidden-only
   change, nondefault-output change and twin-root equal-digest/different-physical-evidence cases are unproven, and no
   test reconstructs the v4 framing independently of the production helper.
3. **No duplicate-negative and no foreign-evidence case** at the remaining callable seam.
4. **Repeated Site/Page identifiers across disjoint Facets with distinct origins/base locators** (the plan's
   N135-style fixture) were not attempted; the accepted fixture keeps distinct identifiers because the ledger refused
   the earlier repeated-route manifest. Locale-differing representation declarations also remain unproven.
5. **Retained physical evidence still incomplete**: body mutation after the first transfer, presence change, catalogue
   same-byte replacement, foreign/absent root; `r58_01` still lacks its exact cause assertion and `r58_02` its
   Platform counters and record-to-shared-byte digest/MIME agreement. Platform catalogue/source and held root are not
   yet retained on the final candidate, and the callable close is not bound to the exact opened revision/root/pin.
6. **Unchanged residuals**: canonical origin and base-prefixed namespace coordinate, alias versus public/unlisted
   separation, qualified labels and Site-label/decorative logo alt, self-describing stored artefact, complete required
   Page render validation, typed public locations, separate pure CommonMark and admitted-GFM oracles with actual
   output, direct Markdown media, unlisted direct delivery, JSON modules, background presentation, transport.
   Observation remains bounded and non-atomic over a quiescent source; no listener, activation, publication,
   deployment or merge exists.
