# Execution report

**Work item:** R85 — independent required representation inventory, carried origin, and evidence for the remaining gaps.

```text
status=REQUIRED_INVENTORY_AND_CARRIED_ORIGIN_VERIFIED_DIVERSITY_AND_CONFINEMENT_OPEN
start_revision=86d0962
verified_head=be217b6
verified_run=47515130138
required_inventory=derived_before_rendering_from_seal_and_ledger
renderer_address=checked_against_inventory_never_adopted
page_origin=carried_typed_fact_persisted_and_validated
assemble_url_derived_origin=removed
persisted_profile=solo.publication-artefact.v4
n102_flake=diagnosed_not_fixed
diversity_renders=none_added
native_confinement=none_added
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47515130138`** at `be217b6`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `86d0962dcbe2c52861a4903371d9d8368b83c03b` (verified R84) |
| R85 code (inventory, carried origin, N102 instrumentation) | `be217b6` (**verified**) |
| Head after reverting unrelated line-ending churn and restoring `main` documentation | `0d259fa` (no technical change) |
| `main` documentation synchronised at the start | `121532f` |

## 2. The required inventory is now derived before anything renders

`from_candidate` used to discover requirements *while* rendering and to take the rendered URL as the address. It now
builds the complete inventory first:

- every sealed representation owner, matched to **exactly one** canonical-route claim in the same-revision ledger
  (`no-canonical-claim` and `ambiguous-canonical-claim` refusals unchanged);
- the exact canonical URL the owner must answer, derived as `origin` (the typed base's `origin_key()`) plus the ledger
  path — the path already carries the base prefix exactly once, so the prefix is never applied twice;
- the origin and the validated Site base as separate carried facts, and a stable token `required:<owner>|<url>` that any
  refusal names;
- both directions of the set, plus a new refusal when two required representations would answer **one** address
  (`DuplicateRecord` carrying the token), because the artefact is a set of locators and not a list of Pages.

The renderer is then **checked against** that inventory: a Page whose `facts().canonical_url()` differs from the required
address — another scheme, another port, another base, another path — refuses the whole artefact (`address:<token>:<url>`)
instead of being stored under a borrowed owner.

## 3. The origin is carried, persisted and validated — not re-derived

- `ArtefactPageV1` carries an `origin` bound by `with_origin` from the inventory entry, i.e. from the typed base.
- The inventory persists it as a ninth page field under `solo.publication-artefact.v4`.
- `assemble` reads `page.origin()` and validates it against the canonical URL (`scheme://authority`, no trailing slash,
  a real prefix of the address). The R84 HTTP reconstruction is gone from assembly *and* from the reload path: a stored
  `http` Page on a non-default port reloads with its own scheme and port because they were stored, not inferred.
- One narrow helper, `origin_of_canonical_url_v1`, remains, and its role is stated: it binds a Page built **without** a
  typed origin (the unit fixtures); a projected Page always carries the typed value, and an address stating no authority
  yields `""`, which assembly refuses rather than accepting.


## 4. Executed evidence (local host)

- `cargo test -p solo-adapters --lib artefact` — **25 passed, 0 failed**, including the store/reload roundtrip,
  duplicate-owner, lookalike-origin, wrong-base, wrong-tail, corrupt-payload, occupied-root and missing-payload cases.
- `cargo test -p solo-adapters --lib` — 119 passed, 5 failed; the five failures are `source_read_native::snapshot_proofs`
  (reflink proof cases that require the verified fixture filesystem and are executed by hosted CI).
- `cargo fmt --check` and `cargo clippy -p solo-adapters --all-targets -- -D warnings` clean.

## 5. N102 isolation canary: diagnosed, instrumented, **not fixed**

`media_worker_host_smoke::n102::n102_02_parent_environment_is_excluded` failed once on Windows with exit `63`
(`left: Some(63)`) and printed no bounded line. Reading `run_internal_n102_environment_parent_v1`, exit `63` has exactly
five causes: the token argument is missing or non-UTF8; the argument arity/name grammar is violated; **the canary variable
is absent from the helper itself**; `current_exe()` fails; or the production worker probe
(`run_n102_environment_probe_v1` → `run_confined_image_worker_mode_v1`) refuses. It is *not* a canary leak (that is `61`)
and *not* a missing system variable (that is `62`), so the property the case exists to prove was never contradicted — the
helper refused to observe at all.

The available evidence narrows the cause to the last two (self re-execution or the confined worker run) and cannot
distinguish them, because the refusal path printed nothing. That is corrected: each `63` now prints
`<prefix> refused=<token|arity|canary|current-exe|probe>` before exiting, so the next occurrence names its own step
instead of being an opaque code. The underlying transient is **not** eliminated, and the successful re-run in R84 is not
treated as a fix.

## 6. Unmet acceptance criteria

1. **No addressing diversity was rendered.** IPv6, Unicode, sensitive spelling, alias and N135_11 repeated local IDs are
   authored by no fixture, so they remain unproven by projection. The accepted R84 `http` + port 8080 roundtrip is
   preserved unchanged; nothing new was executed for diversity.
2. **No new negative case for a mismatched revision**, and none for wrong expected facts beyond the address refusal
   added here.
3. **No new independent candidate facts**: key/bytes/MIME/length/digest/geometry/allocation/count/pin, both URLs per
   payload, both HTML references after reload, `payload_at_url`/`route.emitted` beyond the existing media assertions,
   ordered associations/source metadata, `candidate.shared_allocation` and mixed catalogue deletion are unchanged.
4. **Unsupported required unlisted/JSON refusal, private non-root coordinate collision, the reserved-grammar proof and
   alias/public-unlisted separation** are unchanged.
5. **Native confinement is unchanged**: trusted ancestor-safe bootstrap/private parent, Linux `mkdirat`/`openat2`
   identity, the collision-versus-unsafe-path distinction, and the empty-root, absent-parent, outside-root ancestor-link,
   hardlink, FIFO, cross-device and Windows reparse negatives are all still open. No foreign object was cleaned up.
6. **Artifact safety limits are unchanged**: listing limits are not derived from the hosts' legal maximum generated
   filenames; per-file/count/aggregate/record limits are not yet symmetric before creation and before transfer; the final
   bounded consistency pass, record advance/alignment and buffer clearing, expected-digest precedence and the strict
   framing grammar remain open.
7. The inventory format changed to `v4`, so an artefact stored under `v3` no longer loads. Nothing is deployed, so no
   migration was written; this is stated rather than hidden.
8. No merge, activation, publication, deployment or release exists, and none was attempted.
