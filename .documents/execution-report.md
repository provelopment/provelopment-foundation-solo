# Execution report

**Work item:** R115 — public/unlisted delivery, public-only discovery, and payload allocation identity.

```text
status=BLOCKED — reverted to the verified tree; no red head left behind
start_revision=5fe71cfefcb9ca06a8395675256a092a9f00347d (accepted, run 48036259139)
attempted_revisions=56155ba (run 48043483071: red), fab31bb (run 48044945269: red)
head=887b375 — tree byte-identical to 5fe71cf (`git diff --quiet 5fe71cf HEAD` → identical)
merge=false
```

## 1. What the proofs found (production defects, both located by executing them)

**Defect A — delivery refused every unlisted representation.** `prepare_from_seal_v1` and `prepare_provisional_page_delivery_v1` each returned an unlisted refusal. That contradicts the architecture contract: unlisted is a discovery decision, not privacy and not an access control, so an unlisted representation must stay directly deliverable at its own declared route. Both gates were removed and the refusal variants kept as public API with honest documentation (the `Unlisted` variant says it is no longer produced by that boundary). This made the delivery path correct and let an unlisted Page reach the renderer for the first time.

**Defect B — the approved package selects no media for an unlisted representation, while its effective graphics are non-empty.** With Defect A fixed, `project_candidate_page_v1` on the unlisted Guide refuses `PageProjectionRefusalV1 { kind: MediaIncomplete, detail: "cardinality" }` (`page_projection.rs:534`, the "an empty or partial set can never silently drop a graphic" invariant). The fixture is entity-level `graphic.favicon` and the Guide's approved package holds zero records, so the projection correctly refuses to drop an eligible graphic it was told to render. **This is the real blocker for end-to-end unlisted artefact delivery**: the selection/approval path, not the delivery path, is where an unlisted (entry-path-less) representation loses its media. Fixing it by relaxing the cardinality invariant was rejected as the wrong direction.

**Defect C — payload allocation was a copy** (`Arc::from(item.bytes().to_vec())` in `from_candidate`). Corrected to take the sealed candidate's own retained projected buffer through `shared_allocation`, with refusals `allocation:<key>` (no retained allocation) and `allocation-bytes:<key>` (retained buffer no longer describes the record's digest and length). **This was proven on both hosts by the new pointer-identity assertion.**

## 2. Executed evidence that passed on both hosts before the revert

Run `48043483071` (56155ba) and `48044945269` (fab31bb) failed **only** in `r47_02`, on both hosts. Everything else passed, including:

- `r114_01` — allocation identity by pointer while candidate and artefact are both alive (`std::ptr::eq` on the retained buffer), the shared candidate/artefact allocation proven rather than equal bytes/digests; exact emitted **path** (not a shared filename) in each Page's own HTML; the accepted competing-body isolation and exact rendered-byte reload preserved unchanged.
- `r115_03` — a **required, unlisted** representation whose only authored member is not a rendered body refuses the whole artefact exactly: `incomplete` / `render:<qualified owner>:<cause>`, naming the unlisted owner, not the public Page, and provably not the retired unlisted gate.
- `n147_*` (candidate_seal) and the page-delivery preparation suite, updated to the corrected contract: an unlisted representation is prepared and delivered, and gains no serving, publication or rendered-response authority.
- `page_delivery_preparation`, `publication_manifest`, `unsafe_boundary`, `check_architecture_fixtures` all green locally; hosted `--workspace --all-targets` green apart from `r47_02`.

## 3. What is therefore NOT delivered

- **Public/unlisted artefact delivery and public-only discovery are not verified end to end.** `PublicationArtefactV1::public_discovery()` was implemented (a view over the required delivery inventory filtered by persisted, validated visibility — it does not filter the inventory and does not grant serving authority), but its lifecycle proof cannot pass while Defect B stands, and I will not assert a located defect as expected behaviour to manufacture a green.
- Media provenance (authored role/slot/namespace/reference/declaring/effective owner/local order/source-output facts), exact SVG geometry, owner-to-Site emitted addressing for media, and the selected-locator assertion on the artefact Pages remain unmet.

## 4. Why the work was reverted

Two hosted attempts failed only in `r47_02`, and the second one isolated the lifecycle from graphics without resolving it. Rather than leave a red head or push a third unverified variant with no budget to diagnose it, both commits were reverted (`887b375`, tree identical to the accepted `5fe71cf`). The diagnosis above is what the next round needs: **fix media selection/approval for representations with no public entry, then re-apply the reverted increments** — they are correct and already passed everywhere except the one lifecycle that depends on it.

## 5. Preserved

R114's competing-body isolation and exact rendered-byte reload, R113's alias/locale/direct-resolution work, R112's native security mechanisms, and all accepted inventory, acquisition, representation and delivery authorities are untouched by the reverted tree. Local gates on the attempted revisions were clean (fmt, workspace clippy, Windows-target clippy for `solo-adapters` all targets and `solo-cli` tests); the five local `snapshot_proofs` reflink failures remain filesystem-only.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted.
