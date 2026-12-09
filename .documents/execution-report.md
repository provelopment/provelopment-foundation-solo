# Execution report

**Work item:** R119 — payload addresses are keyed through the routing decoder; the last duplicated policy is gone and the two negatives the plan requires are restored.

```text
status=DELIVERED AND TWO-HOST GREEN (first attempt)
verified=4653a26 — run 48260625391: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=34d1b4c (accepted structural Page binding); docs from main 02ad121
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The defect the MCA named, and what replaced it

`canonical_request_target_v1` is an **encoder**: it takes a decoded path. I had been handing it the request's **raw** target, which still carries the client's escapes, so any payload address with an escape was re-encoded into a different address (`%2F` → `%252F`) and could never match an emitted URL — a silent `NotFound` for a legitimate request, invisible to every fixture because they all use plain paths.

The payload path now goes through **`canonical_request_path_v1`**, added next to the encoder and built from the routing boundary's own readers: `decode_request_path` — the single decoding boundary, with its delimiter, dot-segment, control-character, double-escape, query/fragment and length validation — then `encode_path`. Nothing about what a request target *means* is decided anywhere but there. A target the routing boundary refuses is refused at the payload boundary with the same status, before any lookup, and the refusal is a real `BadRequest`, not a lookup miss.

Accepted Page architecture untouched: the boundary still resolves internally, keeps authority-before-method, and carries no caller-supplied decision.

## 2. Evidence executed on the reloaded artefact

- **Strict positive, no conditional:** `GET /EN-001/guide` is served as the unlisted Guide — `url == https://example.org/en-001/guide`, `discoverable == false`, no `Location`. The resolver normalises that spelling and the boundary honours it.
- **Separate strict refusal:** `GET /EN-001/GUIDE` refuses with the resolver's own status — the page segment is exact, so an upper-cased page path names no route. (Previously this was one tolerant either/or assertion; it is now two assertions, each unconditional.)
- **Foreign-revision negative restored:** a resolver built from a re-labelled revision cannot answer for this artefact — `respond_v1(&reloaded, &foreign_resolver, …)` is `SealMismatch`, because the decision it produces does not carry this candidate's manifest digest.
- **Payload validation:** `GET /%2Ffavicon.png` → `Refused { BadRequest }` from the shared decoding boundary (an escaped delimiter would change how the path splits).
- **Retained:** candidate-derived identity, media seal mismatch, exact-address payload lookup, `HEAD` on Page and payload, configured `/home` entry correction, unlisted delivery with no `Location`, two-Site repeated-id delivery and its refusals.

## 3. Still open — unchanged, and not claimed

1. **Public Site-base alias redirects** are still unexercised through the boundary: `aliased_route_manifest` exists in the fixtures and `r113_01` proves alias integration, but no test resolves an alias *request* and asserts `Redirect { status, location, cache }`.
2. **Locale fork** — `CacheIntentV1`/`Vary` is carried and compared, never produced by an actual fork.
3. **Slot-aware provenance** — no typed slot-aware cascade/package/approval fixture; slot identity is only ever `None` (legacy envelope), which is asserted but is not slot evidence.
4. **SVG geometry / named attributes** — no authored SVG renders through these fixtures.
5. **No-canonical-claim** — the originating refusal exists and disagreement is exercised (`r115_03` is a selected-body refusal and is still not counted as visibility evidence); a representation with no claim at all is not constructed.
6. Configured HTTP/HTTPS/non-default ports, genuine same-host disjoint non-root bindings, independent public-intent records/bytes, alias/entry separation, Markdown media, JSON modules and the older acquisition residuals remain open.

No live listener, deployment, publication, activation or release exists, and none was attempted.
