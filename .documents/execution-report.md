# Execution report

**Work item:** R101 — fixture-contract migration, canonical inventory authority and the production store guard, two-host verified.

```text
status=CANONICAL_INVENTORY_AUTHORITY_VERIFIED
start_revision=954a685
fixture_commit=ae52d4c
verified_head=4175fda
verified_run=47654911476
verify_ubuntu_24_04=success
verify_windows_2025=success
avif_reference_oracle=success
key_digest_equality=not_landed
windows_residuals=not_landed
acquisition_residuals=not_landed
merge=false
```

Run **`47654911476`** at **`4175fda`** is green on `verify (ubuntu-24.04)`, `verify (windows-2025)` and the oracle. Both pushes were gated on local verification first; no semicolon chain decided a push.

## 1. Fixtures first, production untouched (`ae52d4c`)

The valid artefact fixture no longer spells a content key that addresses other bytes. Its media entry, its record, that record emitted address and every lookup of them are derived from `sha256/<digest of the four-byte payload>.png` through `artefact_payload_key()` / `artefact_payload_url()`, and `KEY_A` now carries that same derived identity. With production behaviour **unchanged**, the focused artefact suite was green at 44 passed before any enforcement was added. Intentional negative subjects (wrong tail, wrong base, lookalike origin, wrong key suffix, reserved namespace, orphan payload) were left spelled as they were, with their original refusals.

## 2. Canonical inventory authority (`4175fda`)

- **Approved pin identity.** The pin is judged by the approved Platform binding constructor `ApprovedPlatformGraphicBindingV1::verified_parity` — a dotted numeric library version and a lower-case hexadecimal catalogue digest — not by a local length rule.
- **Authoritative owner parsing.** Owners are parsed by the domain's own validated constructors (`EntityIdV1::parse`, `FacetIdV1::parse`, `SiteIdV1::parse`, `PageIdV1::parse`, `LocaleKeyV1::from_already_canonical`) and re-rendered by `QualifiedOwnerV1::canonical_text()`, which must equal the stored spelling exactly. Only **level 4** is accepted at this boundary. The adapter-local proxy that allowed `level=04`, invalid Entity or locale spellings and levels 0–3 is retired.
- **Extension/MIME agreement.** A record's content-key extension must agree with its canonical delivered MIME through the approved `GraphicImageFormatV1` formats, and an approved graphic extension cannot be declared under a different MIME. Route grammar and record digests keep their existing checks.
- **Canonical framing.** The inventory body must end with a newline, carry no carriage return, and contain no blank, tab-leading or tab-trailing line; it is decided before a single record is parsed. Expected-digest precedence is untouched.
- **Production store guard, measured.** `r101_the_production_store_inventory_guard_refuses_before_creating_the_root` builds a bounded internal artefact (the fixture is deliberately not a valid artefact, and the test says so) whose serialized inventory is asserted to exceed the real `MAX_INVENTORY_BYTES_V1`, calls `store`, requires the exact `inventory-too-large` token and proves the destination root does not exist. The cap is not lowered and no media transform runs.

Executed locally before pushing: **45** artefact tests, **22** unsafe-boundary tests and workspace `clippy -D warnings` green; hosted Ubuntu and Windows both green afterwards.

## 3. Explicitly not delivered

1. **Key-embedded digest equality is not landed.** The valid fixture is ready for it, but the `KEY_A` family — roughly fifteen tests that each pass their own payload bytes and share one constant — needs a per-test honest key before the rule can be enforced without silently repairing negative inputs. That migration is the immediate next step, and it must not be done by a shared helper that rewrites keys for its callers.
2. **Canonical decimal spellings** (no padding, no surplus zero on index and byte counts) were written and then removed unused rather than half-wired; framing and identity are enforced, number spelling is not.
3. **Windows residuals** (typed token alignment and bounds, ACE/SID sub-authority bounds before pointer access including the diagnostic path, production raw SID dump removal, scoped `READ_CONTROL`, and `parent_security_authority` for persistent file creation) are **not implemented**. R98's accepted owner policy, private positive, direct and inherit-only negatives and two-host persistence are preserved untouched.
4. **Acquisition, representation and media obligations** did not advance.

No merge, activation, publication, deployment or release exists, and none was attempted.
