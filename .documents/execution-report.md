# Execution report

**Work item:** R119 final reconciliation — cross-level target-effective legacy selection with validated private
exclusion, independently read source facts against the actual acquisition records, and truthful derived diagnostics.
The substantive integration at `32e773f` was already accepted and is not repeated here.

```text
status=DELIVERED AND TWO-HOST GREEN
head=814a687  run 48708789596 (#910) — ubuntu-24.04=success windows-2025=success avif-oracle=success, attempt 1, no
              rerun
base=32e773f (accepted integration, run #908); docs from main df374fb
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
changed=crates/solo-application/tests/graphic_asset_inventory.rs, crates/solo-cli/tests/governed_v2_package.rs,
        crates/solo-cli/tests/media_worker_host_smoke.rs. Test-only: no production behaviour changed, no schema or
        framing change, no new public provenance, no new gate.
```

## 1. Cross-level target-effective legacy selection (`r119_09`)

The accepted layered evidence enumerated *authored* obligations. What was missing was the **effective** selection the
nearest owner actually resolves, and the private exclusion that follows from it. Both now come from the accepted typed
cascade over the same existing layered parity fixture — no new constructor, no test-only seam.

- **Exact authored form, per obligation.** The layered and multi-value obligations each assert
  `MixedGraphicOriginV1::LegacyEnvelopeValue` and `MixedGraphicOperationV1::LegacyAdd` directly. The previous
  `operations[0] == operations[1]` equality is gone: two values agreeing with each other says nothing about what
  either of them is.
- **Target-effective slice.** `resolve_graphic_cascade_all_v1()` resolves the same candidate. For the nearest owner
  (`bali`/`home`/`en-001`) the background role's legacy slice is exactly `[bg/entity.png, bg/locale.png]` in the graph's
  own parent-first order, with each value's **declaring** owner (`entity`, then the representation itself), each owner's
  own ordinal (`0`, `0`) and each value's authored exposure (`internal`, `public`).
- **Declaring versus effective.** The record the slice belongs to is the nearest owner — the effective owner — while the
  inherited value's declaring owner is the Entity layer. One level up, the Entity layer's own record holds exactly the
  one value it authored, so declared and effective coincide there.
- **Plan correspondence.** The private acquisition plan's background obligations are asserted **equal** to that
  target-effective slice, position by position (reference, declaring owner, ordinal, exposure). The sources verified at
  acquisition are exactly the ones the nearest owner resolves.
- **Validated private exclusion.** The `internal` value is authored, planned and resolved — it is never omitted — and it
  is excluded from the role's public subset, which is exactly `[bg/locale.png]`. Exclusion is selection decided from the
  value's own typed exposure, the same rule the accepted package path applies when it stages only public values.

Executed evidence: `r119_09 slot_obligations=3 legacy_obligations=2 layered_effective=2 layered_public=1
layered_declaring_owners=2 mixed=refused`.

## 2. Independently read source facts against the acquisition records (`r74_01`)

The accepted vector evidence already derived the approved **output** from the approved file through `sanitize_svg_v1`
and matched it to the retained payload after the mandatory store and reload. The source side was the residue, and it was
proved by four assertions that compared a value with itself.

- The authored Platform source is now read from disk once — 482 bytes, `cb742a3b1aa0007ec0c3f26f898e5833c6e67476e136b8eae3c52e2f2c751b5c` —
  and compared with the candidate's **own** acquisition records for the approved identifier `icons/icon-home.svg`:
  every such record must carry that exact length and that exact digest. The records are a separate account taken when
  the whole plan was inspected, so this is a comparison of two independent observations, not a value checked against
  its own recomputation.
- The four self-comparing assertions are removed: the two that restated the source length and digest, and the two that
  restated the output length and digest from the same accessors that computed them. The meaningful comparisons remain:
  retained payload equal to the independently derived approved output, and delivered length and digest equal to it after
  reload.
- Measured on the executed run: `approved_source_bytes=482 approved_source_sha256=cb742a3b… approved_output_bytes=496
  approved_output_sha256=ce9ea48a… retained_bytes=496 approved_geometry=24x24`. Two acquisition records name that one
  approved source, one per declaring Facet, and both carry the source length and digest read here.

## 3. Truthful derived diagnostics (R47, N131, `r119_04`)

- **`r47_02`.** The printed `unlisted_refused=true` had no executed fact behind it. It is gone. The diagnostic now
  reports the reloaded artefact's own typed visibility for the Guide, whether that exact address appears in its own
  public discovery set — asserted false — and its discovery size. Executed:
  `r47_02 projections=2 public_records=1 unlisted_records=1 unlisted_visibility=unlisted unlisted_discoverable=false
  discovery=1`.
- **`n131_01`.** The literal row, origin, isolation and authority claims are gone, but the gate's authentic tokens are
  kept, because they are the gate's, not mine: `default=` is now the effective state of the row whose Page default was
  omitted, `override=` the provenance that decided the two override rows, `unlisted_discoverable=` the discoverable
  intent of the unlisted entries, `sibling_isolated=` the comparison of the two same-named Pages' owners,
  `origin_page_default=`/`origin_override=` tallies over the ledger's own entries, and `publication=`/`route=` the
  type's own answers. Executed: `n131_evidence case=01 rows=4 default=public override=win row1=public/page-default
  row2=unlisted/representation-override row3=unlisted/page-default row4=public/representation-override
  sibling_isolated=true origin_page_default=2 origin_override=2 unlisted_discoverable=false publication=false
  route=false`.
- **`r119_04`.** Five literals became counts taken from the reloaded artefact: Site count from the distinct authorities
  its own Pages are addressed on, owners from its required set, payloads from its delivered media, addresses from its
  emitted URLs, discovery from its public set. Executed:
  `r119_04 sites=2 owners=4 payloads=1 addresses=2 discovery=2`. The literals it replaced were also **wrong**: they
  claimed `owners=3` where the same case asserts four distinct qualified owners, and `discovery=1` where it asserts two
  public addresses.


## 4. Verification

Hosted: run [48708789596](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48708789596)
(rust-verify #910, attempt **1**, no rerun) — `verify (ubuntu-24.04)` success 03:50:34Z → 03:57:49Z,
`verify (windows-2025)` success → 04:01:12Z, `avif-reference-oracle` success → 03:51:15Z. On that revision the format
check, strict lint, the whole locked workspace test on **both** hosts, every focused Linux gate including the
representation visibility preflight N131 gate, the architecture checker on the real checkout, the architecture refusal
self-test and the test-failure tripwire are all green.

Local execution, and why it is described in this much detail: this checkout's Windows host has neither an MSVC linker
nor a reflink-capable filesystem, and `source_read_native` requires `FICLONE` on the fixture root, so the native suite
cannot run there and no local claim on it is made. The suite was executed on a **reflink-capable XFS loopback
filesystem inside a privileged container** (`rust:1.99.1-bookworm`, the pinned toolchain) with a separate tmpfs as the
non-reflink root — the same two-filesystem arrangement the workflow constructs with btrfs and tmpfs:

```text
docker run -d --privileged -v <checkout>:/work -w /work rust:1.99.1-bookworm sleep infinity
mkfs.xfs -q -m reflink=1 /solo.img ; mount -o loop /solo.img /solo-store
mount -t tmpfs -o size=64m tmpfs /solo-unsupported
SOLO_TEST_SOURCE_FS_ROOT=/solo-store/content SOLO_TEST_UNSUPPORTED_FS_ROOT=/solo-unsupported

cargo fmt --all -- --check                                                  clean
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings   clean
cargo test --workspace --all-targets --locked --no-fail-fast               959 passed, exactly 2 failed
  both environment-only, unrelated to this change, green on the hosted runners:
    source_set_staging::the_mandatory_btrfs_fixture_stages_anonymous_objects — asserts FSTYPE == "btrfs"; this
      container kernel has no btrfs, so the supported root here is XFS-with-reflink
    source_set_staging::a_real_permission_denial_refuses_as_permission_denied — the container runs as root, so a mode
      change cannot deny
cargo test -p solo-application --test graphic_asset_inventory r119_09      1 passed (exact evidence above)
cargo test -p solo-cli --test governed_v2_package r74_01                    1 passed
cargo test -p solo-cli --test governed_v2_package r119_04                   1 passed
cargo test -p solo-cli --test governed_v2_package r47_02                    1 passed
cargo test -p solo-cli --test media_worker_host_smoke n131_ -- --nocapture --test-threads=1
                                                                            5 passed; the gate's authentic tokens
                                                                            `rows=4 default=public override=win`
                                                                            and `unlisted_discoverable=false` are
                                                                            present with derived values
cargo test -p solo-cli --test check-architecture        architecture=legal packages=4 targets=53 files=112 edges=222
cargo test -p solo-cli --test check-architecture -- --self-test   self-check=passed cases=29
SOLO_CI_INJECT_TEST_FAILURE=1 cargo test -p solo-cli --test ci_gate_tripwire   refused (as designed)
```

## 5. Failed attempts, stated plainly

- The first push of the diagnostics work, `7a3fb79`, was **red**: run
  [48707878329](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48707878329) (#909) failed
  `verify (ubuntu-24.04)` at step 46, the representation visibility preflight N131 gate — everything before it,
  including the whole locked workspace test on both hosts, had passed. Cause: the gate matches the authentic tokens
  `rows=4 default=public override=win` and `unlisted_discoverable=false` in the emitted log, and the rewritten `case=01`
  line no longer contained them. The gate is not unrelated to this assignment — it guards the very diagnostic being
  corrected — so it was **not** relaxed. It was repaired forward in `814a687` by keeping its tokens and deriving every
  value behind them.
- My first attempt at that repair used `let override = …`; `override` is a reserved keyword, so it did not compile. The
  local format check and build caught it before anything was pushed, and the binding became `override_verdict`. No
  broken revision reached the branch beyond `7a3fb79` itself.
- The local full run reproduced exactly the two documented environment-only `source_set_staging` failures and nothing
  else, on both the pre-repair and the final tree (959 passed each time).
- The `n121_01` PID-reuse intermittency observed earlier was **not** touched, did not recur in run 48708789596, and no
  unrelated gate was weakened in response to it.

## 6. Remaining

Nothing assigned to this outcome is outstanding: cross-level target-effective legacy selection with validated private
exclusion, independent source facts against the acquisition records, and the three derived diagnostics are all
delivered and verified. Deliberately not attempted and still absent: a second publication authority, a
`solo.publication-artefact.v4` framing change, schema amendment, mutable-source fallback, listener, activation,
deployment or release. `unlisted` remains a discovery decision and never privacy. The earlier delivery-plan entries
(private non-root coordinate collision, reserved grammar, physical mapping and no-overwrite, independent candidate
framing, retained catalogue/root/revision pins, acquisition causes and counters, native created-directory authority and
parser hygiene, typed public locations, CommonMark/admitted GFM C1 evidence) are unchanged by this run.

## 7. State

Branch `solo-wo-118-avif-v4-r01` at `814a687`, unmerged, clean, two-host green on attempt 1, on the accepted base
`32e773f`. This report is the only change on `main`.

