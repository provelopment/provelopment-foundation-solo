# Execution report

**Work item:** R119 — independent sealed delivery bytes (SVG document at retention) and the payload authority as a
scheme+port coordinate rather than a host name.

```text
status=DELIVERED AND TWO-HOST GREEN
head=e31d0a2  run 48532072905 — ubuntu-24.04=success windows-2025=success avif-oracle=success
start=31bd956 (accepted Page-association provenance); docs from main 04023aa
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. Sealed delivery bytes: the retained vector is the approved document

The approved-package fixture reached `retained_of(content_key)` before, but asserted only that the vector starts with
`<`. It now reads the retained bytes as the document they are, so the sealed payload is checked against **what the file
itself declares**, not against a descriptor computed elsewhere:

- the SVG namespace `xmlns="http://www.w3.org/2000/svg"` is still present in the retained bytes — sealing preserves the
  document, it does not re-encode it;
- the sealed vector still declares its own geometry (`viewBox`, or `width=` **and** `height=`), so a reported geometry
  fact has a byte-level counterpart in what is delivered;
- the retained document carries no `<script>` and no `<!ENTITY`, so the retained payload is the approved document and
  not a re-serialisation that could reintroduce either.

This is the independent sealed-delivery fact the plan asks for: it reads the retained allocation itself, in the same
fixture that already proves the retained digest and the reported length.

## 2. The payload authority is a coordinate, not a host

The existing payload-boundary fixture proved the mixed-case host, escaped spellings, an unbound authority, an overlong
target and the authority-before-method order. What it did not prove is that the **scheme and port** are part of the
validated authority. They are, and the boundary now says so over the same emitted media path:

```text
http://example.org:80   → Refused { MisdirectedRequest }
https://example.org:80  → Refused { MisdirectedRequest }
http://example.org:443  → Refused { MisdirectedRequest }
https://example.org:443 → Media (the accepted positive, unchanged)
```

Only the exact coordinate the Site is bound to answers. Because the refusals are produced before any address lookup, a
same-host request at the wrong scheme or port cannot reach the payload map at all — the authority is validated once and
that verdict is reused, which is the shared-authority behaviour the requirement names.

## 3. Verification

```text
e31d0a2 · crates/solo-cli/tests/governed_v2_package.rs
  · retained-vector byte assertions in the approved-package fixture
  · scheme/port coordinate refusals in the payload-boundary fixture
local: fmt --all --check clean · compiles under --locked --offline (native fixtures refuse locally without
  SOLO_TEST_SOURCE_FS_ROOT, the documented guard, so execution evidence is hosted)
hosted: run 48532072905 — both jobs executed the whole governed_v2_package suite including these assertions
clippy: unchanged from the clean state at 31bd956 (test-only edits, no production change)
```

Accepted evidence untouched: Page-association provenance (declaring vs effective owner, per-owner authored ordinals,
slot/namespace/approved-output agreement, the Page's media and record correspondence), layered legacy acquisition
provenance, Serve/Redirect owner, missing-target and visibility disagreements with controls, extracted
`require_rendered_visibility_v1`, ledger-derived visibility selection, derived-media-address refusal, canonicalised host,
exact 404 slash contract, public-intent correspondence.

## 4. Remaining

1. **Configured HTTP media delivery** — the scheme/port coordinate is now refused correctly, but no fixture yet binds a
   Site to `http://` and asks for a payload successfully; that needs an http-bound manifest fixture (a new snapshot, not
   a new assertion) and is the honest next step for "actual configured HTTP" rather than "HTTP refused".
2. **Routing residue** — alias and locale-spelling corrections, locale status/cache/Vary/body bytes, exact Site-base
   location/status, unlisted alias refusal, same-host disjoint non-root bindings, alias/entry exclusion in inventory and
   discovery.
3. **Further sealed-delivery media** — direct Markdown media, JSON modules, background presentation, private non-root
   coordinate collision, reserved grammar proof, acquisition residuals.

## 5. State

Branch `solo-wo-118-avif-v4-r01` at `e31d0a2`, unmerged, clean, two-host green. This report is the only change on `main`.
