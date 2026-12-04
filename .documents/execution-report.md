# Execution report

**Work item:** R57 — executed mixed-source acquisition counts, deterministic movement refusal through the production
coordinator, and the redundant catalogue transfers.

```text
status=PRIMARY_REQUIREMENT_MET_WITH_NAMED_SHORTFALL
start_revision=94a44b8
docs_synchronized=8403a03
counts_case_rejected_first_attempt=true
first_attempt_catalogue_transfers=3
final_catalogue_transfers=2
platform_source_transfers=2
entity_asset_transfers=2_each
body_transfers=declared_x2
body_probes=declared_x2
inspection_transfers=0
replaced_platform_source=refused
platform_same_byte_case=not_executed
platform_disappearance_case=not_executed
foreign_revision_settle=refused
r53_01_form=A_A_B
serving_authority=false
merge=false
```

Verified on Ubuntu and Windows: run **`47262335588`** at `0f26e56`, attempt 1, all three jobs success.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `94a44b8` |
| Documentation synchronized from `main` | `8403a03` |
| Shared first-pass catalogue transfer, `r57_01`/`r57_02`, `r53_01` A,A,B | `228cff4` — **CI failed** |
| Second-pass catalogue transfer shared, verified head | **`0f26e56`** |
| `main` before this report | `b5d598d` |

Branch `solo-wo-118-avif-v4-r01` stays unmerged; `main` carries documentation only.

## 2. The executed count caught a claim the code did not keep

`228cff4` ran the new count case and **failed** on Ubuntu and Windows with
`assertion left == right failed: exactly one live catalogue transfer per pass`: the union performed **three** live
catalogue transfers, not two. The pin's reader inside `read_pinned_platform_sources_v1` transferred the catalogue again
in the close, because the verifier was given the live root.

`0f26e56` makes the close transfer the catalogue **once** and hand the verifier a port that serves that transfer to the
pin's own reader, so the second pass shares one transfer exactly as the first does while the pin's source reads stay
live. The failing assertion then passes unchanged — the test was not weakened to fit the code.

## 3. Executed evidence at the verified head

`r57_01` drives `unify_candidate_over_ports_v1` with one Platform logo, two Entity graphics and the declared page
bodies, over instrumented Entity and Platform ports that count every call.

| Measure | Asserted and executed |
|---|---|
| catalogue transfers | **2** — one live transfer per pass |
| Platform source transfers | **2** — one per pass for the single requested asset |
| Entity asset transfers | **4** — two authored assets, twice each |
| body transfers | `declared × 2` — two complete passes |
| body probes | `declared × 2` — probes counted separately from transfers |
| inspection transfers | **0** — the inspection reads retained bytes only |
| retained Entity physical evidence | 2 observations on the candidate, beside the portable identity |
| replaced Platform source on pass 2 | **refused** after both Platform observations ran; the approved reader's digest check yields `platform-live-read-refused` |


## 4. Unmet acceptance criteria — named, not claimed

1. **No same-byte Platform distinct-object replacement.** The executed Platform movement case replaces the **bytes**;
   the same bytes under a new object (identity-only movement) is unexecuted, so `platform-changed` from identity alone
   has no executed evidence — the executed refusal comes from the approved digest check
   (`platform-live-read-refused`), a different token, which the plan permits as the precise typed cause.
2. **No Platform disappearance case**: a source that vanishes between the passes is unexecuted.
3. **No body mutation during another source's observation in this round**, and no body presence-change case.
4. **No executed zero-live-transfer assertion after the settle** — the count covers construction only, with no render or
   exact-path lookup included — and no post-deletion lookup.
5. **Retained Entity references are still not re-validated** for namespace or length/digest consistency per read; only
   the transfer bound is enforced. The retained Platform port enforces bound and identifier but not the grammar.
6. **Duplicate qualified obligations** resolving to one physical object are neither mapped to one checked evidence nor
   refused as inconsistent duplicates.
7. **Platform physical evidence lacks timestamps**: the confined Platform port exposes identity, length, links and
   fingerprint only, so the Platform comparison cannot meet the Entity field set without extending that accepted port.
8. **Unmet residuals unchanged:** qualified provenance (declaring versus effective owner, local index, exposure,
   origin/operation), canonical origin and full base-prefixed namespace checks with disjoint Facet and repeated Site/Page
   identifiers, qualified labels and the Site-label/decorative logo alt, the self-describing stored artefact, complete
   required Page render validation, typed public location values, separate pure-CommonMark and admitted-GFM oracles with
   application output, direct Markdown media, unlisted direct delivery, JSON modules, background presentation and
   transport. Observation remains bounded and non-atomic over a quiescent source, the store and both retained ports are
   candidate-scoped in memory, forgery tests remain structural, and no listener, activation, publication, deployment or
   merge exists.

`r57_02` observes one candidate once per revision and requires the settle to refuse **`changed: revision`**: two
revisions cannot settle into one acquisition. `r53_01` now exercises the real **A,A,B** adjacency with two distinct
valid references, asserting the ordered sequence, the shared allocation of the adjacent repeat, the distinct third path
and the exact ordered total. All accepted cases (`r46_01`, `r47_01…02`, `r48_01`, `r49_01`, `r51_01`, `r52_01…03`,
`r53_02`, `r54_01`, `r55_01`, `r42`–`r45`, `r40_01…05`, `n130_04`, `n147_06`, conformance, oracle) pass on both hosts.
Local gates: `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets --all-features --locked -- -D
warnings` **zero**.
