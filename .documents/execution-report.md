# Execution report

**Work item:** R119 consolidated milestone correction — the five findings of the three independent reviews (R1-01,
R2-01, R2-02, R2-E1, R3-01), closed on `solo-wo-118-avif-v4-r01` from `814a687`.

```text
status=DELIVERED AND TWO-HOST GREEN
head=5e9f03b  run 48752205031 (#912) — ubuntu-24.04=success windows-2025=success avif-oracle=success, attempt 1, no
              rerun
base=814a687 (the candidate the reviews inspected, run #910)
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
changed=5 production modules, 1 workflow, 5 test files — 11 files, +1044 −253
        .github/workflows/rust-verify.yml
        crates/solo-adapters/src/{lib,manifest_request_resolution,manifest_route_ledger,
                                   manifest_site_addressing,publication_artefact}.rs
        crates/solo-adapters/tests/{request_resolution,route_ledger,site_addressing}.rs
        crates/solo-cli/tests/{governed_v2_package,media_worker_host_smoke}.rs
        No schema, framing, profile, pin or public-provenance change. No new dependency, package, target or file.
```

Two commits on the branch: `54d1b72` is the five corrections; `5e9f03b` repairs a gate run I broke (section 6).

## 1. R1-01 — serving authority by construction, not by convention

`respond_v1` and `respond_payload_v1` no longer accept a bare artefact and a caller-built identity. Their first
parameter is `VerifiedServingArtefactV1`, whose fields are private and whose **only** constructor is
`VerifiedServingArtefactV1::verify(root, identity)`. That constructor:

1. calls `PublicationArtefactV1::load_expected(root, identity.inventory_sha256())` — a **pinned** reload, not
   `PublicationArtefactV1::load`, which merely checks a store against its own inventory;
2. requires the reloaded artefact's own `manifest_sha256`, `candidate_digest` and `inventory_sha256` to be exactly the
   three facts the caller held, refusing `CorruptRecord`/`expected-identity` otherwise.

`SealedServingIdentityV1` gained the inventory digest as its third fact, so "the publication I verified" now means the
manifest revision, the candidate and the seal a caller recorded out of band — not two of the three. The identity and the
artefact travel together inside the authority, so the boundary cannot be handed one without the other, and a resolver
built from another revision is still refused as `SealMismatch` before its verdict is consulted.

What the tests prove (`r1_01_serving_authority_is_minted_only_by_a_verified_reload`, and the migrated response suite):

- **In-memory cannot serve**, by type: `from_candidate` returns a `PublicationArtefactV1` and there is no conversion
  from it — or from any artefact — to `VerifiedServingArtefactV1`. Two fixtures that served from memory before
  (`r119_05`, `r119_06`) now store, reload and verify first; their old shape no longer compiles.
- **Unpinned load cannot serve**: `load` still returns an artefact (and is used that way in the test), and that value
  has no path to the authority.
- **Mismatched identities mint nothing**: candidate digest, manifest digest and inventory digest are each varied on
  their own; every attempt is `CorruptRecord` with `expected-identity` or `expected-inventory-digest`.
- **A corrupted store mints nothing**: one flipped byte in `page-0.html` is refused naming that file.
- **A pinned, matching reload serves the existing GET/HEAD cases**: the whole migrated response suite (Page GET/HEAD,
  payload GET/HEAD, redirects, refusals, the plain-HTTP Site, the two-Site fixtures, unlisted delivery) now answers only
  through the authority, and its assertions are unchanged.

Assembly, projection and in-memory inspection remain non-serving, and no listener, activation mechanism, deployment or
format change was introduced for this.

## 2. R2-01 — one path bound, applied where each coordinate is authored

The reviews found two different byte limits for one address space. There is now one: `MAX_REQUEST_TARGET_PATH_BYTES_V1 =
2_048`, owned by the address authority (`manifest_site_addressing`), with the resolver's `MAX_REQUEST_PATH_BYTES_V1`
defined **as** that value rather than as a second number. One measured predicate —
`path_is_reachable_v1`/`encoded_path_bytes_v1`, the **request-target** length after percent-encoding, not the byte count
of the decoded spelling — is applied by each authority that creates a coordinate:

| Coordinate | Authority | Refusal |
|---|---|---|
| canonical base and every migration alias, on their own | `validate_site_address_bindings_v1` | `base-unreachable` |
| every route, entry and base claim, on its own base **and** under each alias of that Site | `build_route_claim_ledger_v1` | `claim-unreachable` |
| every derived media address, once the real content key exists | `validate_declared_v1` (assembly, store and load) | `corrupt-record` naming the coordinate |

A base is measured on its own account, so an alias no request can name is refused even when its canonical counterpart is
short; a claim is measured under **every** base of its own Site, so a long alias cannot accept a route it could never
answer; and the media suffix — which is derived, not authored — is measured where the key is known. Nothing is refused
"merely at artefact assembly": the two authored classes are refused by the authorities that accept them.

Proved at the boundary in both directions, with no change to the 2,048 limit and no change to root/non-root ownership,
collision, normalization or any existing request refusal:

- `r2_01_a_base_no_request_can_name_is_refused_where_it_is_authored` — 2,047 bytes accepted, **2,048 accepted**,
  2,049 refused as `base-unreachable` with the binding's structural location and no path in it; the same below/at/above
  ladder for an alias, including a long alias under a short canonical base.
- `r2_01_a_claim_must_be_reachable_under_every_base_of_its_own_site` — the same manifest is accepted with the canonical
  base alone, accepted while the alias coordinate lands exactly on 2,048 bytes, and refused as `claim-unreachable` when
  the alias is one byte longer, naming the authored route.
- `r2_01_a_media_coordinate_no_request_can_name_is_refused` — a base inside the bound with a payload emitted one byte
  over it is refused naming the emitted coordinate; one byte shorter, the same fixture is a delivery.

**Behaviour change, stated plainly:** a manifest that was accepted before can now be refused if one of its coordinates
exceeds 2,048 request-target bytes. That configuration could never have been requested — every such request is already
refused `path-too-long` before decoding — so this converts a silent, unresolvable publication into an authored refusal.
No existing fixture is affected.

## 3. R2-02 — an entry that states its quality twice states none

An `Accept-Language` entry carrying more than one `q` parameter is now dropped whole. Taking the last value, the first,
or the largest would each be a reading the grammar does not have: `q=0;q=0.9` in particular could promote a tag the client
first refused. Parameter names are compared case-insensitively and in any order, so `Q`/`q` and whitespace variants are
the same duplicate. Everything else is untouched: other entries keep their own weights and authored order, `q=0` still
means "not acceptable", a repeated *tag* is still two well-formed entries, malformed values still drop only their entry,
and the bounds, Site-local fallback and cache/`Vary` behaviour are unchanged.

`r2_02_a_duplicate_quality_parameter_drops_the_entry_and_keeps_the_ladder` pins nine spellings (last-wins, first-wins,
zero-then-positive, positive-then-zero, identical values, mixed case in both orders, whitespace) to the Site default,
with positive controls for a single stated quality, for a surviving sibling entry, and for a repeated tag. Under the old
last-wins code, `fr;q=0.5;q=0.9`, `fr;q=0.9;q=0.5`, `fr;q=0;q=0.9`, the identical-value spelling and the three mixed-case
and whitespace spellings selected `fr`; every one of them now answers the Site default, and `fr;q=0.9;q=0` — already the
default by the other route — still does.

## 4. R2-E1 — the whole media address, derived independently

The same-host non-root reload fixture (`r119_10`) no longer reads the payload's key out of the reloaded artefact. It now
derives the expected key from the fixture PNG bytes and the approved key grammar —
`sha256/<digest of those bytes>.<extension the delivered MIME requires>` — and the two expected addresses from that key,
the two Site bases and the reserved media prefix. The artefact is then compared with an expectation that never touched
it, so a publication that moved its whole key/address set consistently can no longer agree with itself.

The exact-byte, MIME, digest, response and prefix assertions are kept, and one is added: the delivered record must name
*that* key, not merely some key. The unassigned-prefix case is now asked with the **valid** expected key at `/south` and
is refused at the typed boundary as `NotFound` — previously it asked about `x.png`, which no publication could carry, so
the refusal proved little.

## 5. R3-01 — the gate's expectation is bound to the case that produces it

N131 Case 01 already computed whether any unlisted ledger entry was discoverable, but printed the result without
asserting it, while cases 02 and 05 printed `unlisted_discoverable=false` as literals — and both gates looked for that
token anywhere in the five-case log. A log in which only Case 01 said `true` would still have been accepted.

- Case 01 now asserts its own derived verdict, and the two provenance tallies it prints, before printing them. Cases 02
  and 05 print the value they assert rather than a literal.
- Both gate implementations require `unlisted_discoverable=false` **on the single Case 01 evidence line**, and both
  mutation probes now alter only that line, failing loudly if the mutation changed nothing. The five-case count, test
  names, status line, digest and negative controls are unchanged; nothing was relaxed.

Verified against the real logs, not by inspection:

```text
Linux  check_n131 authentic log        -> accepted
Linux  check_n131 case-01-only mutated -> rejected   (and `cmp` confirms the mutation applied)
Linux  check_n131 missing case 05      -> rejected
Windows Test-N131 authentic log        -> True
Windows Test-N131 case-01-only mutated -> False
old whole-log token check, same mutated log -> accepted   (the gap this closes)
```

## 6. Failed attempts, stated plainly

- The **first hosted run of this correction, `48750722390` (#911), was red**: `verify (ubuntu-24.04)` failed at step 52,
  the N135 gate. Cause: that gate runs the whole `site_addressing` target while asserting exactly `ok. 11 passed` and
  exactly eleven `n135_` lines, so adding one case to that file — a case about reachability, not about addresses —
  broke a gate with nothing to say about it. The gate itself was right; my run was wrong. `5e9f03b` filters the run with
  `n135_`, exactly as the N133 and N134 gates beside it already do, and changes **no** assertion: the same eleven names,
  eleven evidence lines and exact tokens are still required, and the Windows job passes with the same filter. The
  failure is kept here rather than rewritten: the earlier attempt was not green.
- The Windows half of that gate is skipped on Linux and vice versa, so the repair is proved by the same run's other
  host (step 54 on Windows = success) rather than by a rerun.
- Local execution, and why it is described this carefully: this Windows host still has no MSVC linker, so the suite was
  run on the pinned toolchain (`rust:1.99.1-bookworm`) in a **privileged container** with a real `btrfs` mount as the
  supported source root and a separate `tmpfs` as the non-reflink root — the two-filesystem arrangement the workflow
  constructs; `btrfs-progs` was installed inside that disposable container to build it, which touches no repository or
  CI dependency. Result: `965 passed, 1 failed`. The one failure is
  `a_real_permission_denial_refuses_as_permission_denied`: the container runs as root, so a mode change cannot deny, and
  that case is green on both hosted runners. The btrfs staging case that failed in the previous run's environment passed
  here, because the fixture root really is btrfs.
- Nothing else was red locally: `cargo fmt --all --check` clean, `cargo clippy --workspace --all-targets
  --all-features --locked -- -D warnings` clean, `architecture=legal packages=4 targets=53 files=112 edges=222`,
  `self-check=passed cases=29`.

## 7. Verification

Hosted: run [48752205031](https://github.com/provelopment/provelopment-foundation-solo/actions/runs/48752205031)
(rust-verify #912, attempt **1**, no rerun) at `5e9f03b` — `verify (ubuntu-24.04)` success, `verify (windows-2025)`
success, `avif-reference-oracle` success. On that revision: format check, strict lint, the whole locked workspace test on
**both** hosts, every focused Linux gate including the representation visibility preflight N131 gate (Linux step 46 and
Windows step 45, both success) and the concurrent Site addressing N135 gate (Linux step 52, Windows step 54), the
architecture checker on the real checkout on both hosts, the architecture refusal self-test on both hosts, and the
test-failure tripwire are green.

Local, in the container described above:

```text
cargo fmt --all -- --check                                                  clean
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings   clean
cargo test --workspace --all-targets --locked --no-fail-fast               965 passed, 1 failed (root-only case above)
cargo test -p solo-adapters --test site_addressing --locked n135_ --      11 passed, 1 filtered out
cargo test -p solo-adapters --lib r1_01                                    1 passed
cargo test -p solo-adapters --lib r2_01                                    1 passed
cargo test -p solo-adapters --test site_addressing r2_01                   1 passed
cargo test -p solo-adapters --test route_ledger r2_01                      1 passed
cargo test -p solo-adapters --test request_resolution r2_02                1 passed
cargo test -p solo-cli --test governed_v2_package                          73 passed
cargo test -p solo-cli --test media_worker_host_smoke n131_ --             5 passed, authentic tokens intact
```

The gate logic above was executed against the logs that run produced; the container log was also copied to the Windows
host and fed to the workflow's own `Test-N131` function, which returned `True` for the authentic log and `False` for the
Case-01-only mutation.

## 8. Remaining

Nothing assigned to this correction is outstanding. Not attempted, and still absent: a second publication authority, a
`solo.publication-artefact.v4` framing change, a schema amendment, a mutable-source fallback, a listener, activation,
deployment or release. `unlisted` remains a discovery decision and never privacy. The delivery-plan backlog — crawler
robots, sitemap and alternates, remaining publication-engine work, install/upgrade/rollback and release — is unchanged by
this run and is not commissioned here.

Residual evidence limits, so they are not mistaken for proof: the "in-memory artefact cannot answer" property is enforced
by the type and the absence of a constructor rather than by a runtime assertion; the media-coordinate refusal is
reachable through assembly when the manifest authority has not already refused the same address; and the hosted Windows
gates are proved by that host's job steps, not by a local Windows run, since this checkout cannot link.

## 9. State

Branch `solo-wo-118-avif-v4-r01` at `5e9f03b`, unmerged, clean, two-host green on attempt 1, on the reviewed candidate
`814a687`. This report is the only change on `main`.

