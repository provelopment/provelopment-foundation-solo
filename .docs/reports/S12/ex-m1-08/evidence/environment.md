# M1-08 evidence — environment, entry validation and route validation

Actor: EX. Stream S12. Assignment M1-08-EX r4 AUTHORISED. Attempt 1.
All facts below were observed by this run; none are inferred or copied forward.

## 1. Workspace

| Fact | Observed value |
|---|---|
| Public alias | `solo-ex-m1-08` (assignment, handoff, S12 record_revision 3) |
| Root used | `%USERPROFILE%\Documents\Provelopment\solo-ex-m1-08` (private root; exact path in the Owner return only) — alias `solo-ex-m1-08`, outside the permanent project root |
| Dispatched `LOCAL:` value | literal placeholder `<Owner-supplied isolated workspace root for alias solo-ex-m1-08>` (unsubstituted) |
| Creation method | fresh clone of `https://github.com/provelopment/provelopment-foundation-solo` (3.7 s), `core.autocrlf=false`, `core.longpaths=true` |
| Prior existence of an alias checkout | none (`solo-ex-m1-08` absent from the workspace parent before this run) |
| Permanent checkout | the project's permanent `00.foundation-solo` checkout — **read-only validation queries only; no file written, no checkout, no fetch** |

Deviation D-1 (disclosed, not silently applied): the Owner dispatch's `LOCAL:` field was an
unsubstituted placeholder, so no explicit authorised root could be validated. The alias
workspace was materialised at the canonical sibling path used by every other actor alias in
this project, outside the permanent project root, and validated for identity, branch, status,
exclusivity and report slot. Findings are independent of the root's name; logs are portable if
the Owner specifies a different root.

## 2. Communication pin and state

| Fact | Observed value |
|---|---|
| Dispatched `COMM` | `2cfb20a3ac8027a7483b82a2ddc9bc51db17feb8` |
| Live `origin/seaop/communication` at entry | `2cfb20a3ac8027a7483b82a2ddc9bc51db17feb8` (match) |
| S12 record | `record_revision: 3`, `status: authorised`, `actor: EX`, `workspace: solo-ex-m1-08`, `attempt: 1`, `base_sha: cbfc2ffe...` (match) |
| Assignment | `.docs/assignments/M1-08-EX.md` r4 **AUTHORISED** (match) |
| Handoff | `.docs/handoffs/HO-M1-08-EX.md` present (match) |
| Report slot at entry | `.docs/reports/S12/ex-m1-08/` absent at `2cfb20a`; created only by this EX under the allocated slot (as the assignment provides) |

## 3. SEAOP manifest integrity (`2cfb20a`)

* `.seaop/manifest.json` version `0.9-pilot`, **32 entries**.
* SHA-256 of each file's **on-disk bytes** computed with `Get-FileHash -Algorithm SHA256`:
  **32/32 match** the manifest, 0 mismatches.
* Inventory: 31 files under `.seaop/` (excluding `manifest.json`) + `AGENTS.md` = 32;
  **0 files on disk not in the manifest, 0 manifest entries missing**.
* Byte equality between committed blob and disk is guaranteed by a clean worktree
  (`git status --porcelain` = 0 lines) plus `.gitattributes` (`*.md/*.json/*.yaml/*.yml -> eol=lf`)
  and `core.autocrlf=false`.

## 4. Authorised technical revision

| Fact | Observed value |
|---|---|
| Branch | `solo-wo-118-avif-v4-r01` |
| Verification SHA | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` (dispatch, live tip and checked-out HEAD all equal) |
| Tree | `6ba6d6b5447624e006340540ff59856074e23fe5` (equals dispatch `BASE TREE`) |
| Single parent | `eb6b8b6aa9896c18bb31efcbf5e54005980c4897` |
| Worktree | clean (0 modified/untracked) at the diagnostic revision |
| Candidate `solo-wo-m1-08-r01` | **absent** locally and remotely (`git ls-remote` and GitHub branch list) |

No instrumentation was added, so no candidate branch was created and the base remains the
verification revision (AC5: not applicable, no delta).

## 5. Execution host (native route — blocked)

| Fact | Observed value |
|---|---|
| OS | Microsoft Windows 11 Pro, version `10.0.26300`, build `26300`, x64 |
| Free space at entry | 147.1 GB on `C:` |
| Concurrent load at entry | none (no `cargo`/`rustc`/`link` process running) |
| cargo | `cargo 1.99.1 (5f94df478 2026-08-27)` |
| rustc | `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, host `x86_64-pc-windows-msvc`, LLVM 23.1.1 |
| `rust-toolchain.toml` channel | `1.99.1` (exact match with installed toolchain) |
| rustup toolchains | only `1.99.1-x86_64-pc-windows-msvc` |

Native build attempt (`cargo test -p solo-cli --test media_worker_host_smoke --locked --no-run`,
25 s, PID 34392): **failed**; 10 build scripts failed with the single root cause

```
error: linker `link.exe` not found
  |
  = note: program not found
```

Environment facts establishing that this is a hard block, not a fixable PATH issue:

* no Visual Studio / Build Tools (`vswhere.exe` absent; no `link.exe` under either Visual Studio root);
* no Windows SDK (`C:\Program Files (x86)\Windows Kits\10` and `C:\Program Files\Windows Kits\10` absent);
* no `gcc`;
* `rust-lld.exe` exists in the toolchain, but COFF linking still requires the MSVC CRT and the
  Windows SDK import libraries (`kernel32.lib`, `libcmt.lib`, …), which are absent.

Consequence: **no Rust target can be linked on this host**, so the N102 Windows canaries cannot be
executed natively. Installing an SDK/Build Tools is a host-provisioning change requiring Owner
authority and elevation; it was not attempted.

## 6. Authorised verification route validation (`workflow_dispatch`, R1)

`.github/workflows/rust-verify.yml` at `cbfc2ff` (blob `8933fb2f…`), validated before dispatch:

| Requirement | Observed |
|---|---|
| `workflow_dispatch` trigger | present, **no inputs** |
| Permissions | `permissions: contents: read` (job level also `contents: read`) |
| Secrets | none referenced |
| Write-capable / deployment / release / publish steps | none (the only `release` references are downloads of the pinned `cargo-deny` archive) |
| Matrix | `verify (ubuntu-24.04)`, `verify (windows-2025)`; `fail-fast: false`; `timeout-minutes: 45`; shell `bash`/`pwsh` |
| N102 steps | step 56 `Windows N102 isolation canaries (Windows only)`, step 57 `Windows N102 event-identity repeatability (Windows only, 12 runs)` — Windows only |
| One dispatch = | exactly one documented matrix repetition (6 canaries + 12 `n102_01` repeats = 18 canary executions) |
| `avif-reference-oracle` job | `if: … && github.event_name == 'push'` → **skipped** on every dispatch (observed) |
| Runner cost | standard free public GitHub-hosted runners; G08 class public/no deployment; no paid processing |
| Side effects | read-only token, no deployment, no release, no ref move, no merge |

Exact command issued (once per repetition), from the alias workspace:

```
gh workflow run rust-verify.yml --ref solo-wo-118-avif-v4-r01
```

Note on ordering (route risk, material to this order): the N102 steps are steps **56/57**, i.e.
downstream of the component security gate (step 10) and the whole-workspace test step. A failure at
any earlier step skips the canaries by design (fail-closed). The workflow may not be edited under
this order.

## 7. Adjacent, out-of-scope observation (recorded, not attributed to N102)

Two nightly `schedule` runs on `main@7b36b249` failed on 2026-12-19 (`50474406868`) and 2026-12-20
(`50611937320`). In both, the failing step was `Component security gate — cargo-deny 0.20.2`
(Linux **and** Windows) with `RUSTSEC-2026-0659` plus `error[yanked] … serde / serde_core`. Because
the N102 steps run after that gate, both nightly runs show steps 56/57 as `skipped` — they produced
**no N102 data**. Recorded as an unrelated gate condition affecting the route, not as N102 evidence.
The base lockfile pins `serde 1.0.230` / `serde_core 1.0.230`; on this run the Windows gate passed
(step 10 `success`), so the condition is not deterministic per revision and is left as an open
adjacent risk for the higher actors, outside M1-08 scope.

