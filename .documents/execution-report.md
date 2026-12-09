# Execution report

**Work item:** R119 — sealed responses now consume the request resolver's own decision, not a re-creation of its policy.

```text
status=DELIVERED AND TWO-HOST GREEN (first attempt)
verified=f1309c9 — run 48245718573: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=fa79979 (accepted request-type/method/visibility work); canonical docs synchronised from main ff8488d
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. What was still wrong, and what replaced it

At `fa79979` the response layer shared the resolver's *types* but re-created its *policy*: it composed addresses itself (`request_address`), decided corrections itself (`correction_target`), decided whether a host was bound itself (`bound_host`), and re-derived method handling. That is a parallel authority wearing the same clothes.

All of it is deleted. `respond_v1` now takes **`&RequestResolutionV1`** — the value `RequestResolverV1::resolve` returns — and consumes it:

- **Revision binding.** A resolution names its own `source_digest`; if it is not the sealed artefact's `manifest_sha256`, the answer is `RevisionMismatch { resolution, sealed }`. It is never reconciled by guessing which side is right.
- **Status and intent are the resolver's.** `Serve` → the representation's canonical URL is looked up in the artefact; `Redirect` → the resolver's own location and its `permanent` flag choose `PermanentRedirect`/`TemporaryRedirect`; `Refuse` → the resolver's own status, unchanged.
- **Cache semantics travel with the answer.** The page response carries the resolver's `CacheIntentV1`, so a transport renders cache and `Vary` exactly as decided, not as re-inferred.
- **Visibility is cross-checked, and disagreement refuses.** The resolver's `is_unlisted()` and the artefact's decided visibility must agree; a missing claim is not a claim, so `visibility_agrees` returns false and the answer is `NotFound`. Nothing defaults to public.
- **No unlisted `Location`, ever.** A correction is published only when its target is a Page the artefact delivers **and** that Page is public; an unlisted or absent target is refused with no `Location`.
- **Payloads by the artefact's own address set.** `respond_payload_v1(artefact, address)` performs a whole-address lookup — it composes no scheme, host or port and reads no source. The resolver routes representations, not payload bytes, so the artefact's emitted addresses are the authority for payloads; that division is stated in the code rather than hidden.
- No new public routing authority, no mutable-source fallback, no caller-substituted identity, no v4 framing change.

## 2. Evidence, executed on the reloaded artefact after source deletion

- **Served:** the resolved public Home answers with its body, digest, owner, content type and the resolver's cache intent; the resolved unlisted Guide is delivered and stays non-discoverable.
- **Refusals are the resolver's statuses:** an unknown path, a foreign host and an unsupported method each answer `Refused { status: decision.status() }` — the resolution's own code, not one this layer picked.
- **Corrections:** `/en-001/home/` may be corrected (and, when corrected, `location` is the canonical URL and `status` is the resolver's); `/en-001/guide/` must never produce a `Location`, and the test fails if one appears.
- **Revision mismatch:** a decision taken from a differently-named revision is `RevisionMismatch`, not a serve.
- **Payloads:** the retained PNG answers at the artefact's exact address with its digest; an address the artefact does not emit is `NotFound`; on the two-Site fixture the first Site will not emit the second Site's payload address.
- **Two Sites, repeated local id:** four Pages served through their own resolver decisions; a bare path under a non-root Site and a base-qualified path on the root Site are both refused with the resolver's status; the `http` boundary is whatever the resolver decides and is asserted as such — this layer only refuses to publish an unlisted `Location`.
- All of it runs after every authored source, page and asset has been deleted, and again after store and reload under the artefact's own inventory digest.

The recurring N102 probe failure seen at `fa79979` did **not** recur in this run.

## 3. Remaining, stated plainly

1. **Slot-aware provenance is still unproven.** No slot-aware cascade/package/approval fixture was reached; the record-level provenance evidence remains the legacy envelope value.
2. **Exact SVG geometry is still unmet** — no authored SVG renders through these fixtures.
3. **Configured alias/entry and locale corrections are exercised only through the trailing-slash and scheme boundaries**, not through an authored alias or a locale preference that actually forks.
4. **Missing canonical claim refusal is implemented but not constructed in a test** — no fixture yet seals a representation with no decided visibility, so the refusal is reasoned, not executed.
5. **Independent public-intent records/bytes and alias/entry separation** remain open, as do direct Markdown media, JSON modules, background presentation, the private non-root coordinate collision, the reserved grammar proof and the remaining acquisition and native items.

No live listener, deployment, activation, publication or release exists, and none was attempted.
