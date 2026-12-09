# Execution report

**Work item:** R119 — request/decision binding, media bound to the verified seal, and a configured entry correction proven as a positive.

```text
status=DELIVERED AND TWO-HOST GREEN (first attempt)
verified=db34c0c — run 48252211333: ubuntu-24.04=success windows-2025=success avif-oracle=success
start=d833f28 (accepted response corrections); canonical docs synchronised from main be31135
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Authority binding completed

Two gaps remained after `d833f28`, and both were real:

1. **The request and its resolution were only handed in together, never bound.** `respond_v1` now refuses unless the address this request actually named is the canonical address of the representation the decision serves. A `Serve` decision taken for `/en-001/home` can no longer answer a request for `/en-001/guide`: the pair is refused, not reconciled. The check sits beside the existing qualified-owner and visibility agreement, so all three identities — address, owner, visibility — must hold before a Page is served.
2. **A payload answer was not bound to the verified candidate.** `respond_payload_v1` now takes `&SealedServingIdentityV1` and checks it **before** the method, mirroring the Page path's authority-before-method ordering, and returns `SealMismatch` when either the manifest revision or the candidate digest differs. An artefact with the right manifest and the wrong candidate can no longer serve bytes.

`HEAD` body semantics remain on both paths (Page and payload), and corrections still carry the resolver's cache and `Vary` intent.

## 2. Evidence actually executed (reloaded artefact, sources deleted)

- **Identity now taken from the verified candidate seal**, not from the artefact under test: both fixtures build `SealedServingIdentityV1` from the unified candidate's `manifest_sha256()` and `candidate_digest()`, so a self-consistent artefact cannot certify itself.
- **Bound positives on the reloaded artefact:** public Home (body, digest, owner, content type, cache intent), unlisted Guide (delivered, non-discoverable), `HEAD` on both a Page and a payload (no body, sealed digest retained).
- **Request/decision mismatch refused:** a `Serve` decision for the Home handed a request for the Guide is `Refused { NotFound }`.
- **Media identity refused:** the payload path returns `SealMismatch` for the right manifest with a wrong candidate digest; a non-emitted payload address is `NotFound`.
- **Configured entry correction, asserted as a positive (not an optional refusal):** `GET /home` — the authored public entry path — answers `Redirect` with the resolver's own status and `location` exactly the canonical URL.
- **Corrections and refusals unchanged:** public trailing slash correctable, unlisted trailing slash never carries a `Location`, and unknown path / foreign host / unsupported method carry the resolver's own statuses.
- **Two sites, repeated local id:** four Pages served through their own decisions; bare path under the non-root Site and base-qualified path on the root Site refused; cross-Site payload address refused with the verified identity.

## 3. Correction to my own record

The previous report listed "a missing canonical claim is not proven to refuse" as if the refusal did not exist. It does: the artefact refuses at construction when the resolver's proved visibility differs from the ledger's decided claim (`visibility:<proved>:<declared>`), and that refusal is what R117 fixed and `r115_03` exercises. What is still missing is a fixture that seals a representation with **no** claim at all, plus the response-layer branch that refuses if such a Page ever reaches it — reasoned and implemented, not constructed.

## 4. Remaining, stated plainly

1. **Slot-aware provenance** — no typed slot-aware cascade/package/approval fixture reached; record-level provenance evidence is still the legacy envelope value.
2. **Exact SVG geometry and named HTML attributes for an SVG payload** — no authored SVG renders through these fixtures.
3. **Site-base alias corrections** — an authored alias binding (as opposed to an entry path or a trailing slash) is not exercised; only the configured entry path is.
4. **Locale-fork cache/`Vary`** — the `Vary` intent is carried and compared, but no fixture makes a locale preference actually fork.
5. **Independent public-intent records/bytes and alias/entry separation** remain open, as do direct Markdown media, JSON modules, background presentation, the private non-root coordinate collision, the reserved grammar proof and the remaining acquisition and native items.

No live listener, deployment, publication, activation or release exists, and none was attempted.
