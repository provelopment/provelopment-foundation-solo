# Execution report

**Work item:** R39 — execute the real v2 governed graphic package natively.

```text
status=PRIMARY_REQUIREMENT_NOT_MET
bounded_outcome=R39-NONFORGEABLE-DELIVERY-AND-NATIVE-V2-COMPOSITION-V1
native_package_execution_evidence=none
supersedes=R38-V2-CASCADE-INPUT-AND-OBLIGATION-PLAN-V1
```

**The primary acceptance unit did not land.** No v2 candidate produced retained media output on either host in this run.
This report does not claim otherwise, and §4 records exactly why.

## 1. Revisions

| Item | Exact revision |
|---|---|
| `origin/main` at run start | `582992d` |
| Technical start (`solo-wo-118-avif-v4-r01`) | `f7ea13b3c7060ca03d3095c47b31d658e702f061` |
| Documentation synchronized from `main` (retirements included) | `c929b7f` |
| **Implementation and verified head** | **`c4f53ef`** |
| `main`: this report | the commit that carries it |

The technical branch is **unmerged**; `main` carries documentation only.

## 2. What did land

### 2.1 Delivery evidence is now nonforgeable

`GovernedGraphicDeliveryV1` had public variant fields, so a caller could construct an "approved" payload, digest or
content key by hand — exactly what R39 forbade. Its state is now a private enum:

* only `prepare_governed_graphic_package_v1` can produce `Approved`, and only from a real
  `GraphicDeliveryPackageV1`;
* every accessor returns borrowed data (`owner`, `eligibility`, `payloads`, `retained`, `total_bytes`, `payload_of`,
  `retained_of`);
* each payload now carries the **inspected source digest** as well as the output digest, so full source and output
  identity travel with the retained bytes;
* an entry whose retained bytes are missing becomes a typed refusal, never a delivery with a hole in it.

Holding this type is now evidence that the accepted driver ran. It is no longer a claim.


### 2.2 The native v2 composition exists

`prepare_v2_graphic_package_from_roots_v1(snapshot, target, eligibility, limits, platform_request, entity_root,
platform_root, executable)`:

1. takes the exact Platform identifiers from **the declaration translation that already validated the candidate** —
   `translate_owner` now returns them alongside the validated declaration set, so there is one typed traversal and no
   second grammar;
2. acquires them through the accepted pinned reader `read_pinned_platform_sources_v1`;
3. builds the binding through `approved_platform_graphic_binding_v1` over that evidence — **never a synthetic table**;
4. builds the R38 input and plan;
5. runs `prepare_mixed_graphic_package_v1` with `ConfinedGraphicInspectAdapterV4` over the executable the caller names.

A candidate that declares no Platform graphic **refuses** (`candidate-declares-no-platform-source`) rather than
inventing a binding, because an approved binding is evidence of a real library read.

### 2.3 The repeated whole-graph resolution is gone

`v2_graphic_cascade_input_v1` no longer resolves the whole graph once per owner. One comparison of the validated owner
sequence against the complete inventory proves membership for the whole graph, which is what the shared resolver already
establishes.

## 3. Verification

Technical run **`46903142846`** at `c4f53ef`, attempt 1 — all three jobs success:

| Job | ID | Result |
|---|---|---|
| `verify (ubuntu-24.04)` | `143537946746` | success |
| `verify (windows-2025)` | `143537947031` | success |
| `avif-reference-oracle` | `143537946125` | success |

Local gates (WSL Ubuntu 26.04): `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets
--all-features --locked -D warnings` **zero** findings; `check-architecture` **legal**
`packages=4 targets=52 files=109 edges=222` — no new dependency, no new edge.

Suites: `governed_graphic_delivery` **4**, `property_bridge` **3**, `page_rendering` **5**, `publication_manifest`
**29**. These are the R38 input/plan cases; **none of them executes the package path.**

## 4. Why the native case did not land

The fixture belongs inside `crates/solo-cli/tests/media_worker_host_smoke.rs`, whose `mod n131` already provides
`PlatformRoot` (with `capability()`), `Catalogue` (with `request()`), the catalogue pin, `HOME_ID`, `BIN` and
`n116::{Root, png}` — precisely what the run needs. I wrote it there: a minimal schema 2.0.0 candidate with a public PNG
logo, a public PNG background and a public **Platform** favicon, plus malformed and missing-source refusals.

Every attempt to splice that block into the 13 208-line file landed inside an existing function body, because line
insertion into a file of that shape is not a safe edit, and the repeated repair attempts truncated two accepted tests.
On the third recovery attempt I restored the file to `HEAD` and stopped, rather than push a corrupted shared harness:
**a green tree with a reported gap is worth more than a red tree with a claim.**

The block was correct in content and was lost only to placement. The fix is not more judgement, it is a different
instrument: move the shared helpers (`Root`, `png`, `PlatformRoot`, `Catalogue`) into a small dedicated support module
and write the R39 case as its own test file against it. That is the first task of the next run, and it needs no new
evidence from the media stack.

## 5. Residual scope

1. **The R39 native case itself** — the only item that blocks this work order.
2. Renderer integration: approved delivery bound into candidate-bound Page composition; no raw `GraphicAssetReadPort`;
   direct Markdown images refused.
3. Typed public location values; secondary source-read evidence; C1 separate oracles; self-describing artefact; unlisted
   direct delivery; JSON modules; transport.

## 6. Outcome facts

```text
v2_cascade_input=built
delivery_evidence=nonforgeable
native_composition=exists
native_package_execution_evidence=none
retained_media_from_v2_candidate=unproven
arbitrary_image_bytes_refused=unproven
sealed_render_asset_port=raw
new_dependency_roots=0
architecture_edges=222
governed_media_delivery=not_executed
renderer_integration=not_started
http_listener=false
activation=false
publication_authority=false
merge=false
```
