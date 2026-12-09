# Execution report

**Work item:** R119 — a Page authored in two locales seals in **one** candidate, and a Site-base alias corrects without a representation.

```text
status=DELIVERED AND TWO-HOST GREEN
verified=e893486 — run 48298699577: ubuntu-24.04=success windows-2025=success avif-oracle=success
correction=the claim published at 249b47f ("single-target means single-locale") is withdrawn; see §1
start=398260c (accepted resolver-level locale fork, bounded SVG geometry); docs from main 50947d1
branch=solo-wo-118-avif-v4-r01 (unmerged); no merge, deployment, activation, listener or release
```

## 1. The published diagnosis was wrong, and the correction is the finding

At `2c22a71` both hosts refused `r119_05` with `seal-refused: source-not-selected:
PREFLIGHT_SOURCE_SELECTION_REFUSED`, and I reported the cause as "the candidate seals only one target, so a second locale
is a separate owner". That was wrong twice over, and both errors are now settled by executed evidence:

- **The fixture never authored a second locale.** `git show 2c22a71:crates/solo-cli/tests/governed_v2_package.rs`
  shows `pages` still declaring one representation of `home`. The fixture template is a `format!` string, so its braces
  appear as `{{`/`}}`; the edit I applied searched for the single-brace form, matched nothing, and nothing asserted that
  the replacement happened. Only the extra `pages/home.fr-001.md` file reached the root: an **undeclared** body, not a
  second locale.
- **The whole-candidate contract is every representation, not one.** `seal_whole_candidate_v1` derives its work from
  `representation_owners(snapshot)` and iterates all of them (`candidate_seal.rs:775–781`), and
  `observe_whole_entity_v1` observes `declared_source_members(snapshot)` — every declared member, every locale
  (`entity_acquisition.rs:517–532`). Nothing in the contract is locale-scoped.

I did not reproduce the original token, so I state no cause for it beyond what is proven: it is **not** a multi-locale
restriction, and the fixture that produced it contained one undeclared file and one locale.

## 2. Executed: the seal is every representation (`n147_07`, local, in-memory port)

`crates/solo-adapters/tests/candidate_seal.rs::n147_07` authors a Home in `en-001` and `fr-001` beside three other
Pages and seals it through one port. Executed locally: `cargo test -p solo-adapters --test candidate_seal` →
**8 passed** (`n147_07` included). Asserted: five sealed representations for four Pages; both Home locales present **in
authored order**; distinct qualified owners; each locale selecting its **own** declared member with its own digest; the
same evidence resealing to the same seal digest.

One pre-existing case, `n147_05`, refuses locally by design (`SOLO_TEST_SOURCE_FS_ROOT must name the R03 snapshot
fixture filesystem`); it is an environment requirement, not a regression, and it runs green on both hosts.

## 3. Executed on both hosts: two locales through the real acquisition and the reloaded boundary (`r119_07`)

`crates/solo-cli/tests/governed_v2_package.rs::r119_07` — one manifest, a Home in `en-001` and `fr-001`, a Guide, and a
Site-base alias; all authored sources deleted before any answer is asserted:

- the unified candidate seals **three** representations from **one** acquisition; the French and English Home are
  distinct owners with distinct chosen digests, and each sealed digest is a body that acquisition retained;
- `GET /en-001/home` and `GET /fr-001/home` each serve their **own** authored bytes on the reloaded artefact;
- `GET /home` with `Accept-Language: fr-001` corrects to `https://example.org:8443/fr-001/home` **through the boundary**,
  with `vary = [Accept-Language]` — the accepted fork now survives to the served answer, not only the resolver.

## 4. Production defect fixed: a Site-base correction was unusable

`respond_v1` required a **stored Page** at every `Redirect` `Location`. A Site-base alias corrects the address to the
**base**, where no Page exists, so every base alias came back `NotFound` — the contract was unservable. The arm now:

- relays a correction that names **no** representation and no stored Page (the resolver's own base answer, no policy added);
- still requires a stored, public, **agreeing** representation for a representation-bearing correction, and still refuses a
  representation-bearing correction whose address stores nothing.

`r119_07` proves both halves: the alias `https://www.example.org:8443/` resolves to `PermanentRedirect` on the canonical
base and the boundary relays exactly that location; the representation-bearing entry correction is still agreement-checked.
## 5. Verification actually run

```text
cargo fmt --all --check                                  FMT_OK
cargo clippy --workspace --all-targets -- -D warnings     exit 0
cargo clippy -p solo-adapters --all-targets --target x86_64-pc-windows-msvc -D warnings   exit 0
cargo clippy -p solo-cli --tests --target x86_64-pc-windows-msvc -D warnings              exit 0
cargo test -p solo-adapters --test candidate_seal         8 passed, 1 environment-refused (n147_05)
run 48298699577 @ e893486                                  ubuntu-24.04=success windows-2025=success avif-oracle=success
```

Whole-path suites still cannot run locally (`catalogue-unavailable: Unsupported` reading the Platform catalogue); they
run hosted, which is where `r119_07` was executed.

## 6. Still not delivered — with the concrete reason

1. **Typed slot-aware provenance** — no `"slot"` JSON key exists in `crates` and the plan forbids inventing v2 syntax;
   slot-bearing `sources()` evidence needs a new typed cascade/package fixture at the approval layer, where
   `GRAPHIC_PRIMARY_SLOT_V1` lives. Not attempted this round.
2. **Representation-redirect visibility disagreement** — still unreachable through authored manifests: assembly already
   refuses an alias on a non-public representation (`r113_01`) and entry paths on a Page with no public representation
   (`r47_02`).
3. **No-canonical-claim** — the guard exists (`no-canonical-claim:{owner}`) but no authored state produces a sealed
   representation without a canonical claim; `r115_03` remains selected-body refusal, not visibility evidence.
4. **Same-host disjoint non-root bindings**, **independent public-intent records/bytes**, and **payload authority bound by
   a foreign resolver** — the base-region relay above is the first step of the first of these; the other two remain.
5. Long-standing residuals: direct Markdown media, JSON modules, background presentation, private non-root coordinate
   collision, reserved grammar proof, acquisition/native residuals.

## 7. State

Branch `solo-wo-118-avif-v4-r01` at `e893486`, unmerged, two-host green. This report is the only change on `main`.
