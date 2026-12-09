# Execution report

**Work item:** R119 — the production request authority correction: sealed responses answer under `TrustedRequestV1`/`ResolutionStatusV1`, not a parallel URL policy.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=fa79979 — run 48240537030: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=08a0aed (accepted multi-Site evidence); canonical docs synchronised from main 46ff12b
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The correction, and why it was a real defect

The sealed-response boundary I added at `8667d65` carried its own request type (`SealedRequestV1`) and its own HTTPS-only address composition and redirect rule. That was a **parallel policy** beside the accepted one in `manifest_request_resolution.rs`: it assumed the scheme, dropped the effective port unless it was 443, knew nothing of the method, minted a bare `308` outside `ResolutionStatusV1`, and — worst — would have issued a `Location` for a **trailing-slash spelling of an unlisted Page**, publishing an address the artefact deliberately does not disclose.

It now answers on the accepted authority:

- **`respond_v1(&PublicationArtefactV1, &TrustedRequestV1)`** — the request arrives already trusted: its scheme, host spelling, effective port and method were proved by the adapter that terminated the connection. `SealedRequestV1` is gone; nothing here invents an authority.
- **The address is composed from the request's own facts** (`request_address`): `http` and `https` stay distinct, and a non-default port is never silently dropped — an address that differs from a Page's canonical URL in scheme or port simply is not that Page.
- **Every status is the authority's.** `Redirect` and `Refused` now carry `ResolutionStatusV1`; `200`-shaped Pages, `308` corrections, `404` refusals, `421` for an unbound host and `405` for a method this boundary does not answer all come from that closed set. `SealedResponseV1::NotFound` as a bare variant is gone.
- **Method semantics are honoured.** `GET` carries the sealed body, `HEAD` resolves identically and carries none while keeping the sealed digest, and anything else is refused **before any lookup happens**.
- **No `Location` for an unlisted Page.** A correction is offered only for a **public** Page, and only for the two corrections the authority itself makes: the same address without a trailing slash, and the same address over `https`. Asked of an unlisted Page, the same spelling is refused with no `Location` at all.
- **Fail-closed visibility.** `discoverable` is `public` and nothing else; a representation with no decided claim is delivered but never discoverable, and never corrected.
- **Bound to the exact sealed artefact.** The function still holds no capability, root or handle, so there is no mutable-source fallback, no caller-substituted identity and no new v4 framing — the inventory is untouched.

## 2. Evidence, on the reloaded artefact after source deletion

Extending the accepted fixtures rather than rebuilding them (`r47_02`, `r119_04`):

- **Positive:** public Home, unlisted Guide and both second-Site Pages answer as Pages with their own bodies under `GET`, and the payload answers at its exact emitted address with the authored bytes; `HEAD` answers with an empty body and the same digest.
- **Same-host, disjoint prefixes:** on `secondary.example.org` the base-qualified `/s/en-001/guide` answers while the bare `/en-001/guide` is refused; `example.org` will not answer the other Site's path or its media address.
- **Scheme boundary:** an `http` request for the public Home is corrected to `https` with `PermanentRedirect`; the same `http` request for the unlisted Guide is `Refused{NotFound}` and carries no `Location`.
- **Refusals:** a trailing slash on the public Home is `PermanentRedirect`; the same on the unlisted Guide is `Refused{NotFound}`; an unknown path on a bound host is `Refused{NotFound}`; a known path on an unbound host is `Refused{MisdirectedRequest}`; a method this boundary does not answer is `Refused{MethodNotAllowed}`.
- All of it runs after every authored source, page and asset has been deleted, and again after store and reload under the artefact's own inventory digest.

## 3. The Windows failure this run produced, and what it was

Run `48240537030` first reported `verify (windows-2025)` red — `ubuntu-24.04` and the oracle were green. The failing test was **not** this work: `n102::n102_06_observation_path_is_repeatable` at `media_worker_host_smoke.rs:3468`, `SOLO-N102-ENV-PARENT-V1 refused=probe:write-failed` on **attempt 2**, an environment-probe write in an unrelated suite. A re-run of the same commit without any code change came back **success on all three jobs**. I am recording it as a transient write failure in that probe, not as a pass I assumed: the same bytes were never touched by this change, and the run that certifies this work is the completed re-run of `fa79979`.

## 4. Remaining, stated plainly

1. **Slot-aware provenance is still unproven.** v2 manifest syntax cannot express a slot, and the typed slot-aware cascade/package fixtures were not reached this round; the record-level provenance evidence remains the legacy envelope value.
2. **Exact SVG geometry is still unmet** — no authored SVG is rendered through the artefact fixtures.
3. **Missing canonical claim refusal, independent public-intent records/bytes, and alias/entry separation** are unchanged.
4. Residuals unchanged: direct Markdown media, JSON modules, background presentation, private non-root coordinate collision, the reserved grammar proof, and the remaining acquisition and native items.

No live listener, deployment, activation, publication or release exists, and none was attempted.
