# Execution report

**Work item:** R119 — payload authority is the resolver's own preflight, and redirects correct through the verified boundary (alias, entry separation, configured port).

```text
status=DELIVERED AND TWO-HOST GREEN (second attempt)
verified=d5f9c6d — run 48281120206: ubuntu-24.04=success windows-2025=success avif-oracle=success
failed attempt=48279185018 at b2558e2 — retained below; the defect was in the new evidence, not the boundary
start=4653a26 (accepted shared segment decoding); docs from main 0ee188a
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Payload authority is now the resolver's preflight, not a copy of it

`respond_payload_v1` no longer decides anything about authority or method. It asks the resolver and reads
`RequestResolutionV1::refusal()`: a malformed or unbound authority (host canonicalisation, scheme, effective port, port
zero), an unsupported method, an overlong target, an unseparated `?`/`#`, and every segment-decoder refusal now reach the
payload with the status routing would give them, ahead of any lookup. This deleted the boundary's own `Other →
MethodNotAllowed` rule and its own notion of what a request target means.

The one distinction the boundary keeps is not policy but a fact about payloads: route-level verdicts (`NoRoute` and its
siblings) all stand for not-found, and a payload address is deliberately not a route, so those verdicts leave the address
to the artefact's emitted set. Nothing else is filtered.

## 2. Redirects through the verified boundary — `r119_05`

A new test authors a Site whose configured origin is a **non-default port** and whose Home carries a same-locale **public
alias**, then deletes every authored source before asserting:

- the canonical route is **served** at `https://example.org:8443/en-001/home`;
- the alias `/en-001/reach-us` is the resolver's **`PermanentRedirect`** to that exact URL, and the boundary's `Redirect`
  carries the resolver's own `CacheIntentV1` — asserted equal to the decision's, not to a transport default;
- the entry `/home` is a **`TemporaryRedirect`** to the same URL, and the two statuses are asserted **different**, which is
  alias/entry separation as an executed fact rather than a comment;
- the same path at port 443, and the same port on `http`, are **`MisdirectedRequest`** — the port and scheme are part of the
  authority a binding claims;
- an alias-shaped path nobody authored is **`NotFound`**, so an alias never becomes a wildcard.

The boundary's representation-bearing redirect agreement (decided visibility agreeing with the selected representation, and
never redirecting to an unlisted Page) was already implemented; the public alias and entry corrections now exercise it for
public targets. The **refusal** half — a redirect whose target is unlisted — is still reasoned, not constructed.

## 3. Retained failed attempt

Run `48279185018` failed on the first version of the escaped-address evidence: I compared the served media URL with the
request's *path* instead of the emitted *address*. The boundary was right; the assertion was wrong. Fixed in `d5f9c6d` and
green on both hosts. Recorded because it is the only failure this outcome produced and it should not be mistaken for a
behavioural change.

## 4. Evidence executed on reloaded artefacts

Escaped spelling of an emitted payload address serves that address; unknown authority `MisdirectedRequest`; overlong target
`BadRequest`; escaped delimiter `BadRequest`; wrong authority combined with an unsupported method reports the **authority**
(wrong-authority-before-method) for payloads exactly as for Pages; media seal mismatch; exact-address lookup; `HEAD` both
ways; candidate-derived identity; unlisted locale-case Serve without `Location`; upper-cased page segment refused; foreign
revision resolver refused; configured entry correction; two-Site repeated-id delivery and refusals.

## 5. Not delivered — blockers stated as blockers

1. **Actual locale fork** — no fixture forks: the authored manifests declare one locale, so `Vary`/`CacheIntentV1` is
   carried and compared but never produced by a preference that selects between two authored locales. Needs a two-locale
   manifest with an entry that resolves differently per `Accept-Language`; I did not author one this round.
2. **Slot-aware provenance** — no typed slot-aware cascade/package/approval fixture; slot identity is still only `None`
   (legacy envelope).
3. **SVG geometry and named HTML attributes** — no authored SVG renders through these fixtures.
4. **No-canonical-claim** — the originating refusal exists; a representation with no claim at all is not constructed, and
   disagreement is exercised only through `r115_03`, which is a selected-body refusal.
5. **Genuine same-host disjoint non-root bindings**, independent public-intent records/bytes, Markdown media, JSON modules
   and the older acquisition residuals remain open.

No live listener, deployment, publication, activation or release exists, and none was attempted.
