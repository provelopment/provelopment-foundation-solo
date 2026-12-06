# Execution report

**Work item:** R99 — semantic publication inventory validation landed and **two-host verified**.

```text
status=SEMANTIC_INVENTORY_VERIFIED
start_revision=02437a8
verified_head=22a2c9b
verified_run=47649783209
verify_ubuntu_24_04=success
verify_windows_2025=success
avif_reference_oracle=success
windows_residuals=not_delivered
acquisition_residuals=not_delivered
representation_media_residuals=not_delivered
merge=false
```

Run **`47649783209`** at **`22a2c9b`** is green on every job. The R98 Windows authority, private positive, direct and inherit-only foreign-write negatives and two-host persistence are preserved untouched.

## 1. The stored identity is semantic, not merely frameable

`validate_identity_v1` was frameability-only: any tab-free text passed as a digest, a pin or an owner. It now judges each field by the contract this product already owns.

- **Digests.** Candidate, manifest and catalogue pins must be 64 lower-case hexadecimal characters. A spelling that cannot be the sha256 of anything is refused on its own account, before a file is created or transferred.
- **Library pin.** Carried exactly as approved: bounded, framable, never interpreted.
- **Required owners.** Each must be the canonical qualified owner form the domain renderer produces — `level=<0..4>` then `entity`, `facet`, `site`, `page`, `locale` in that order with `-` for absence — and the level must agree with which levels are present. That agreement is the invariant the owner constructors enforce, so an inventory can no longer claim a shape the domain could never produce.
- **No second grammar.** Content keys keep binding through the one content-key authority `page_projection::media_path` (`sha256/<lowerhex>[.ext]`), and MIME, record digests and emitted paths keep their existing bindings in `validate_declared_v1`. Nothing was re-implemented beside an existing authority.

Validation stays in one implementation used by assembly, by the store before creation and by the loader before transfer, so write and read cannot disagree.

## 2. Executed evidence (new tests, all green on both hosts)

| Case | Proof |
|---|---|
| `r99_a_malformed_declaration_is_refused_before_the_payload_is_transferred` | A crafted store holding **no payload at all** and one record with an upper-case digest is refused by naming that record (`sha256/…`), not a missing payload: the declaration is judged first |
| `r99_an_expected_digest_is_decided_before_a_malformed_record` | The same store with a wrong expectation is refused as `expected-inventory-digest`; re-expected, it reaches and names the malformed record. Precedence is proven in both directions |
| `r99_the_production_inventory_limit_is_refused_at_its_actual_value` | One byte over the **real** `MAX_INVENTORY_BYTES_V1` (1 MiB + 1) is refused by the bounded transfer. The cap was not lowered and no transform was spent producing the overrun |
| Updated fixtures | Every synthetic fixture that spelled identity as `candidate-digest`/`manifest-digest`/`catalogue-digest` now carries well-formed 64-hex contract facts. The stale-tail case now edits a payload digest, so its store stays inside the identity contract and still proves the expectation precedence |

Suite: `cargo test -p solo-adapters --lib artefact` → **44 passed** locally on Ubuntu; the same suite runs in the green Windows job.

## 3. Gates

`unsafe_boundary` ok; architecture self-test `cases=29`; workspace clippy `-D warnings` clean; `cargo check --target x86_64-pc-windows-msvc -p solo-adapters --all-targets` clean; locked formatting clean; hosted `verify (ubuntu-24.04)`, `verify (windows-2025)` and the oracle all success.

## 4. Explicitly not delivered this round

1. **Windows security residuals** (typed token `Vec<u8>` alignment and bounds, ACE offset/size and SID sub-authority length before pointer access in the production and diagnostic paths, removal of the production raw SID dump, scoped `READ_CONTROL`, and `parent_security_authority` for **persistent file** creation which still bypasses it). R98 was preserved rather than re-opened, as instructed, but these narrow items were not reached.
2. **Bounded acquisition residuals** (transferred catalogue facts with no refs, settled body root bound to the retained graphic root, inter-pass catalogue replacement/change/removal, exact `catalogue-unavailable` cause and counters) — not started.
3. **Representation and media residuals** (repeated-ID selected locators, public/unlisted and alias separation, exact authored media tuples, SVG geometry, owner-to-Site allocation identity) — not started.
4. **Store-side inventory-limit ordering** is structural — the check precedes any creation — but it cannot be exercised with a *valid* artefact, because the declared contract bounds already keep every valid inventory below the cap. The limit is therefore evidenced on the loader path at its actual value, and that limitation is stated rather than papered over.
5. **Owner form validation** is written against the documented canonical form of `QualifiedOwnerV1` because no composite parser exists in the domain; the field order, keys and level/absence agreement mirror the constructor invariant exactly, and a domain-side parser would be the better home for it next round.

No merge, activation, publication, deployment or release exists, and none was attempted.
