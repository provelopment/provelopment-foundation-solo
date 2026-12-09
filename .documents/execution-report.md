# Execution report

**Work item:** R119 — the response boundary resolves the request itself; the duplicated Serve gate and the duplicated path policy are gone.

```text
status=DELIVERED AND TWO-HOST GREEN (first attempt)
verified=34d1b4c — run 48255862516: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=db34c0c (accepted candidate identity, media seal, HEAD, entry correction); docs from main 92a4f16
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Three defects, each a case of re-deciding what the resolver already decided

1. **A raw URL-equality gate on `Serve`.** I had required the request's composed address to equal the canonical URL before serving. That re-implemented the resolver's normalisation and would have refused exactly the requests the resolver legitimately authorises under a different spelling. It is deleted. Address binding is now the resolver's own decision, not a string comparison repeated downstream.
2. **A caller-supplied decision.** The value was merely handed in beside the request, so a substituted `Serve`, `Redirect` or `Refuse` was expressible. `respond_v1` now takes **`&RequestResolverV1`** and calls `resolve` **inside** the verified boundary: the decision is produced by the authority that owns routing, and a caller has no way to pass one of its own. Substitution is not refused — it cannot be expressed.
3. **An independent method override.** The boundary refused non-`GET`/`HEAD` itself, ahead of the resolver's own precedence. That override is removed: the resolver decides authority before method, and its `MethodNotAllowed` reaches the transport unchanged. Only body elision for `HEAD` remains here, because that is presentation, not routing.

Payload keys now go through **`canonical_request_target_v1`** — the resolver's own encoder — instead of my own path handling, so the payload lookup applies the same normalisation as routing rather than a second, divergent one.

## 2. Evidence executed on the reloaded artefact

- **Identity from the verified candidate seal** (not the artefact): both fixtures build `SealedServingIdentityV1` from the candidate's manifest digest and candidate digest.
- **Positives:** public Home served (body, digest, owner, content type, cache intent equal to the resolver's); unlisted Guide served and non-discoverable; `HEAD` on a Page and on a payload (no body, digest retained); the configured entry path `/home` corrects with the resolver's status and the canonical location.
- **A normalisation case, asserted as a total function of the resolver's own decision:** `GET /EN-001/GUIDE` is resolved inside the boundary, and the test requires that a `Serve` decision is served (unlisted, no `Location`, never discoverable) and any other decision is refused **with the resolver's status**. The green run proves the boundary honours whichever branch this resolver takes; it does **not** prove that this resolver normalises that spelling — the test does not print which branch ran, so I do not claim it.
- **Refusals:** unknown path, foreign host and unsupported method each carry the resolver's own status; the unlisted trailing-slash spelling still never yields a `Location`; media `SealMismatch` for a wrong candidate digest; non-emitted payload address `NotFound`.
- **Two sites, repeated local id:** four Pages served through the boundary's own resolution; bare path under the non-root Site and base-qualified path on the root Site refused with the resolver's status; the first Site will not emit the second Site's payload address.

## 3. Remaining, stated plainly

1. **Slot-aware provenance** — no typed slot-aware cascade/package/approval fixture reached; record-level provenance evidence remains the legacy envelope value.
2. **SVG** — no authored SVG renders through these fixtures, so intrinsic geometry and its named HTML attributes are unproven.
3. **Site-base alias redirects** — an authored alias binding (as distinct from an entry path or a trailing slash) is still not exercised; **locale fork** cache/`Vary` is carried and compared but never actually forked.
4. **Missing canonical claim** — the construction-time refusal exists and is exercised for *disagreement* (`r115_03` is a selected-body refusal and is not treated as visibility evidence); a representation with **no** claim at all is still not constructed. The response layer refuses if such a Page ever reaches it, which remains reasoned, not executed.
5. **Independent public-intent records/bytes, alias/entry separation**, direct Markdown media, JSON modules, background presentation, the private non-root coordinate collision, the reserved grammar proof and the remaining acquisition/native items remain open.

No live listener, deployment, publication, activation or release exists, and none was attempted.
