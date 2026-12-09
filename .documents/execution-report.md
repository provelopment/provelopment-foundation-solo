# Execution report

**Work item:** R119 — the two-locale preference fork is authored and executed, and SVG geometry is asserted as named attributes.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=398260c — run 48287038962: ubuntu-24.04=success windows-2025=success avif-oracle=success
failed attempt=48285693138 at 2c22a71 — retained in §3: the second locale could not be sealed into a single-target candidate
start=d5f9c6d (accepted media precedence, escaped delivery, alias/entry/port); docs from main df88276
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Authored fixture: a real locale fork (`r119_06`)

I authored the two-locale manifest the outcome asked for rather than reporting its absence. One Home, two authored
representations (`en-001`, `fr-001`), one entry path, and three requests — all executed, locally and on both hosts:

- `GET /home` with `Accept-Language: fr-001` → **`TemporaryRedirect`** to `https://example.org/fr-001/home`;
- the same request with `en-001` → `https://example.org/en-001/home`;
- with **no** preference → the Site's own default locale, `https://example.org/en-001/home`;
- both forks carry `vary = [Accept-Language]`; the **served** representation carries none, and the forked and served
  `CacheIntentV1` values are asserted **different**.

So the fork is no longer "carried but never produced": the cache intent is produced by a real preference selecting between
two authored locales.

## 2. Authored assertion: SVG geometry as named HTML attributes

The Platform vector fixture (`icon-home.svg`, 24 × 24 by its own `width`, `height` and `viewBox`) is now asserted at record
level — `(width, height) == (24, 24)` read from the authored document — and in the delivered markup, which must contain
`<img src="…" alt="…" width="24" height="24">`. Intrinsic size therefore never depends on a stylesheet or on the client.

## 3. Failed attempt, retained

I first put the French representation inside the served-artefact fixture (`r119_05`). Both hosts refused it in run
`48285693138` with `the candidate must unify: seal-refused: source-not-selected: PREFLIGHT_SOURCE_SELECTION_REFUSED`. That
is a finding, not a defect: `unify_candidate_v1` seals the representations of **one target**, so a second locale is a
separate owner and cannot be folded into a single-target candidate. The fork was moved to the resolver-level fixture, where
the authority that decides it actually lives, and the artefact fixture was restored to one locale.

## 4. Still not delivered — with the concrete reason

1. **Typed slot-aware provenance is not authorable through the manifest.** No `"slot"` JSON key exists anywhere in
   `crates`; the v2 syntax cannot express a slot, and the plan forbids inventing manifest syntax. Typed slots
   (`GRAPHIC_PRIMARY_SLOT_V1`) live in the approval/inspection layer, so slot-bearing `sources()` evidence would need a
   new typed cascade/package fixture at that layer.
2. **Site-base alias without representation** — no binding-level alias is authorable: `siteBindings` carries `canonical`
   and `landing` only, and page-level aliases are already exercised (`r119_05`).
3. **Representation-redirect visibility refusal** — the boundary's refusal for a redirect to an unlisted target is
   unreachable through authored manifests: assembly already refuses an alias on a non-public representation (`r113_01`)
   and entry paths on a Page with no public representation (`r47_02`), so the configuration never reaches the boundary.
4. **No-canonical-claim** — the originating guard exists (`no-canonical-claim:{owner}` in the required inventory) but no
   authored state produces a sealed representation without a canonical claim; disagreement evidence remains `r115_03`,
   which is a selected-body refusal.
5. **Same-host disjoint non-root bindings**, independent public-intent records/bytes, and foreign-resolver binding of
   payload authority remain open.

No live listener, deployment, publication, activation or release exists, and none was attempted.
