# Execution report

**Work item:** R73 — qualified Site inventory, exact media binding and canonical claim selection.

```text
status=QUALIFIED_INVENTORY_AND_EXACT_BINDING_EXECUTED_PARTIAL
start_revision=e4215ae
verified_head=66c458c
verified_run=47473692973
case_r71_01=ok_on_ubuntu_and_windows
case_r72_01=ok_on_ubuntu_and_windows
global_route_base=removed
site_base=persisted_per_page_in_inventory_v2
media_url_binding=exact_origin_plus_base_plus_site_tail_plus_key
claim_selection=canonical_route_only_ambiguity_refused
mixed_platform_source_deletion=attempted_reverted
resolver_owned_origin_helper=not_done
discriminating_negatives=not_written
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47473692973`** at `66c458c`, all three jobs success. Both retained
cases pass on each host:

```text
test r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted ... ok
test r72_01_a_nonpreferred_required_page_that_cannot_render_refuses_the_whole_artefact ... ok
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `e4215ae` |
| Qualified inventory + exact binding | `458fc83` |
| Unit fixtures follow the removed route base | `a1a2cc5` |
| **Verified head** | **`66c458c`** |
| `main` before this report | `78f88bd` |

## 2. What is now exact

**The global route base is gone.** `PublicationArtefactV1` no longer carries one artefact-wide `route_base`; the
inventory format is `solo.publication-artefact.v2`, and each Page line persists its **own qualified Site base** as a
fourth field. `from_candidate` derives that base from the ledger claim itself — every segment before the claim's own
locale segment — so an origin-root Site records `""` and a Site under one base segment records `"/s"`. The base is
never guessed from a URL string.

**Media binding is exact, not prefix-plus-suffix.** For every record the assembly now requires

```text
emitted_path == <Page origin> + <Page site_base> + <that Site's media tail> + "/" + content_key
```

by stripping the `/key` suffix and then the `origin + base` prefix and refusing anything that does not fit. A Page's
records must share one tail, and every Page of the same Site must share the same tail, so a lookalike base under the
same origin, a foreign origin, or a wrong suffix is refused instead of being accepted by a loose prefix match.

**Claim selection is canonical or nothing.** `from_candidate` no longer takes the first claim that owns the owner: it
selects claims of kind `CanonicalRoute` for that exact owner, refuses when there is none (`no-canonical-claim:…`) and
refuses when there are two (`ambiguous-canonical-claim:…`) rather than breaking the tie by preference.

An exact emitted-URL lookup was added beside the payload lookup, so a content identity resolves to the URL it is
actually delivered at rather than to a recomputed one.

R72's retention is preserved: the artefact still takes the checked pin from the candidate, and the nonpreferred
required-Page refusal still refuses the whole artefact.

## 3. What actually failed on the way here

1. Clippy gate: `assemble` lost an argument, so the three unit-test invocations and the now-obsolete
   `too_many_arguments` expectation had to follow. Caught by CI, fixed at `a1a2cc5`.
2. **A real defect in the mixed-source fixture.** Adding a Platform graphic and deleting its source made
   `r58_02_deleted_sources_still_render_and_resolve_from_retained_bytes` fail at the fixture's own `remove_source`:
   the Platform root is shared per test process, so deleting a catalogue source from one case removes it for its
   siblings. The addition was reverted at `66c458c` rather than weakening a passing case.

## 4. Unmet acceptance criteria

1. **Mixed Entity/Platform source deletion is not executed.** It was implemented, failed for the reason above, and
   reverted; the fixture again declares one authored Entity graphic, so only Entity bodies and the Entity graphic are
   deleted before reload.
2. **`split_origin_v1` still exists** as a local parser over the claim's validated origin. The authorized
   resolver-owned canonical-owner resolution helper was not added, so the origin is still split here rather than
   obtained from the resolver.
3. **The discriminating negatives are not written**: same-origin wrong base, lookalike origin, wrong suffix, canonical
   versus alias separation, and foreign owner with identical bytes. The refusal rules exist and run, but no case forces
   each one.
4. **Per-Page visibility is not persisted**, and the required inventory is still owner names only, not an independent
   owner + URL + visibility mapping.
5. **The canonical claim set is not cross-checked in reverse**: two canonical claims for one owner are refused, but a
   canonical claim for an owner no representation required is not detected.
6. **The trusted expectation is still compared after payload reads**, not against the canonical inventory body before
   any payload is read; the reads remain guarded direct `std::fs` rather than confined held-root bounded transfers.
7. Namespace proofs and the N135_11 repeated-identifier fixture remain outstanding; all earlier residuals
   (legacy envelope, provenance, physical mapping, independent candidate digest framing, retained
   catalogue/source/root, opened-to-close revisions, Entity namespace, body mutation, catalogue replacement,
   foreign/absent root, `r58` causes and counters) are unchanged. No listener, activation, publication, deployment or
   merge exists.
