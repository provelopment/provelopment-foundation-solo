# Execution report

**Work item:** R119 — answers bound to the caller's verified seal identity, served from the reloaded artefact, with the payload path moved under the same trusted request authority.

```text
status=DELIVERED AND TWO-HOST GREEN (first attempt)
verified=d833f28 — run 48249375222: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=f1309c9 (accepted resolver consumption); canonical docs synchronised from main 0010e90
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Response defects corrected

`f1309c9` consumed the resolver's decision, but four real defects remained, and the plan named each:

1. **A matching manifest was enough to authorise an artefact.** New `SealedServingIdentityV1` carries the manifest revision **and** the candidate digest a caller verified independently; `respond_v1` returns `SealMismatch` unless the resolution's `source_digest`, the artefact's manifest digest and the artefact's own candidate digest all equal it. A manifest digest alone can no longer make an artefact acceptable.
2. **`HEAD` had lost its body semantics.** Restored: `HEAD` resolves exactly like `GET` and carries no body, while the sealed body digest is still reported.
3. **The resolved owner was never cross-checked.** `Serve` now requires the resolution's qualified owner to be the artefact Page's owner, and its unlisted state to agree with the artefact's decided visibility; either mismatch — including a missing claim — is `NotFound`, not a served page.
4. **Payloads were served by a bare caller URL.** `respond_payload_v1` now takes the **`TrustedRequestV1`** and composes the lookup key from that request's own trusted scheme, host, effective port and path — no caller-supplied URL, no routing decision, no `Location`; the key is matched whole against the artefact's emitted address set, and `HEAD` carries no body there either.

Cache and `Vary` intent is now carried on both `Page` and `Redirect` answers, so a preference-dependent correction arrives with the intent the resolver decided.

## 2. What the tests actually execute

Every response assertion now runs on the **reloaded** artefact — `PublicationArtefactV1::load_expected` under the artefact's own inventory digest — after the authored pages, markdown and assets have been deleted from disk, which the previous rounds' response evidence did not do.

Executed, not merely reasoned:

- **Served from the reloaded artefact:** the resolved public Home (body bytes, digest, owner, content type, and cache intent equal to the decision's), and the resolved unlisted Guide (delivered, non-discoverable, own body).
- **`HEAD`:** resolves, carries no body, keeps the sealed digest.
- **Refusals carry the resolver's status:** unknown path, foreign host, and unsupported method each answer `Refused { status: decision.status() }`.
- **Corrections:** `/en-001/home/` may be corrected (status is the decision's, location is the canonical URL); `/en-001/guide/` must never yield a `Location`, and the test fails if one appears.
- **Payloads:** the retained PNG answers at the artefact's exact address through the trusted request with its digest; an address the artefact does not emit is `NotFound`.
- **`SealMismatch` twice:** once for the right manifest with the wrong candidate digest, once for a decision taken from a different revision.
- **Two sites, repeated local id, on the reloaded artefact:** four Pages served through their own decisions; bare path under the non-root Site and base-qualified path on the root Site both refused with the resolver's status; the first Site will not emit the second Site's payload address; the `http` boundary is asserted as whatever the resolver decides.

## 3. Remaining, stated plainly

1. **Slot-aware provenance is still unproven** — no slot-aware cascade/package/approval fixture was reached; record-level provenance evidence remains the legacy envelope value.
2. **Exact SVG geometry is unmet** — no authored SVG renders through these fixtures.
3. **Authored alias and locale-fork corrections are not exercised**; corrections are proven through the trailing-slash boundary and whatever the entry resolver decides, not through a configured alias or a preference that actually forks.
4. **Missing canonical claim refusal is implemented and reasoned, not constructed** — no fixture seals a representation with no decided visibility, so that branch has no executed test.
5. **Independent public-intent records/bytes and alias/entry separation** remain open, as do direct Markdown media, JSON modules, background presentation, the private non-root coordinate collision, the reserved grammar proof and the remaining acquisition and native items.

No live listener, deployment, activation, publication or release exists, and none was attempted.
