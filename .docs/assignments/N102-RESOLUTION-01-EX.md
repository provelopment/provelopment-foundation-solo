# Assignment N102-RESOLUTION-01-EX r1 — NARROW READINESS COMMISSIONED — confirm and correct the underlying N102 probe failure (S51)

- **Role / class / milestone / stream:** EX / Standard **corrective engineering** of the N102 isolation canary's probe/test path (no intended product behaviour change) / N102 contained-defect resolution / **S51**.
- **Authority decision / status:** issued by **MCA** under the binding Owner directive of 23 December 2026 (`.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` r1), and under execution plan §4.9 **condition 3** (a production correction requires a separate authorised remediation order naming the change, exact revision and full verification set). Status: **ISSUED — ONE NARROW INDEPENDENT READINESS DISPOSITION REQUIRED.** If REV returns **ACCEPT**, EX may execute this revision without a further EP revision. If **ACCEPT WITH CONDITIONS**, EP discharges them on a later revision and EX executes that revision. If **REVISE**, EX does not act. Readiness is commissioned at `.docs/assignments/N102-RESOLUTION-01-REV-READY.md` r1.
- **Required model capability / provider + tag / cloud authority / phase:** EX capability on the authorised permanent local project root, including Rust 2024 / `rustc 1.99.1` and the pinned locked dependencies; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; zero additional expenditure; free GitHub-hosted CI only under G08 (public / no deployment).
- **Objective / purpose:** confirm or refute the probable cause; **correct the actual underlying defect** in the N102 probe path so the canary is deterministic; prove the correction with regression evidence; and pass the **unchanged** mandatory N102 gate at the exact candidate revision. The purpose is the underlying failure, **not** the ETW diagnostic tooling and not another reproduction experiment.

## 1. Pinned inputs and observed root-cause evidence

- Base revision **`cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`** (tree `6ba6d6b5447624e006340540ff59856074e23fe5`), tip of `solo-wo-118-avif-v4-r01`.
- `.docs/execution-plan.md` r36 §4.9 (AC4 gate, **unchanged**), §4.18 (publication control), §4.19 (recovery), and §4.26 when EP publishes it; `.docs/decisions/N102-RESOLUTION-01-OWNER-DIRECTIVE.md` r1.
- The failing canary: `crates/solo-cli/tests/media_worker_host_smoke.rs` `n102_01_extra_inheritable_handle_is_excluded`, call at line 3236 (blob `f1b488181f424a0225e0981d2c83df8224a753d7`). Observed refusal: `N102ProbeRefusalV1::Worker(ImageWorkerRunRefusalV1::WriteFailed)`, repetition 1 of the 12-run Windows N102 repeat.
- Parent path: `crates/solo-adapters/src/media_worker_host.rs` (blob `8ae034999843c5a910e2db42a611cd3449345171`), `#[cfg(windows)]` `run_confined_image_worker_platform_v1`: `worker.take_stdin()` → writer thread `stdin.write_all(&payload).is_ok()` (lines 4456–4472) → `if !written { return Err(WriteFailed) }` (lines 4527–4529).
- Child path: `crates/solo-adapters/src/graphic_image_inspection.rs` (blob `8d03aa1f2715069521d8afb6eefb04e4f3867c97`): `if mode.is_n102_probe() { … write answer … return 0 }` **before reading stdin** (lines 763–774). Probe tokens are exactly `probe-handle:`, `probe-environment:` and `probe-event:` (`ImageWorkerModeV1::from_token`).
- Payload: `N102_PROBE_SOURCE_V1: [u8; 1] = [0x00]` — never read by a probe mode.
- **Probable cause (MCA observation, to be confirmed or refuted):** the Windows runner unconditionally requires a successful one-byte stdin write, but a probe child answers and exits `0` without reading stdin. If the child closes its read end before the writer thread is scheduled, `write_all` fails with a broken pipe and the parent reports `WriteFailed`. `ChildExited` is checked before `WriteFailed`, so the observed refusal proves the child had already exited `0`. This is a userspace scheduling race in the probe I/O contract, not a handle-isolation, confinement or host failure. **EX must establish the actual cause; if it differs, correct the actual cause and report the evidence. Do not force this hypothesis.**

## 2. Required correction — minimum sufficient set

1. **Make the parent's stdin transfer mode-aware.** Introduce **one** closed predicate in `media_worker_host.rs` (for example `n102_worker_mode_expects_stdin_v1(mode_token: Option<&str>) -> bool`) that returns `false` **exactly** for tokens beginning `probe-handle:`, `probe-environment:` or `probe-event:`, and `true` for `None` and every source-consuming mode token. In **both** the `#[cfg(windows)]` and `#[cfg(target_os = "linux")]` arms of `run_confined_image_worker_platform_v1`:
   - when the predicate is `false`: take the parent's stdin write end and **drop it without writing**; record the transfer as satisfied because no source is expected. No `WriteFailed` may be reachable on this branch.
   - when the predicate is `true`: retain the existing writer thread, the `write_all` result and the mandatory `WriteFailed` refusal **unchanged**.
2. **Do not weaken the security behaviour.** Do not alter the child's probe behaviour, the `PROC_THREAD_ATTRIBUTE_HANDLE_LIST`/attribute list, the job limits, the minimal environment, the six canaries, the 12-run repeat, the isolation assertions or the parent-side positive control. The canary must still create the extra inheritable event, the non-inheritable control and the positive control exactly as now.
3. **Keep the change closed.** No new public API, no caller-supplied executable/limit/output destination, no new probe mode, no new dependency, no manifest/lockfile/workflow change. If, and only if, the confirmed cause requires a child-side change, add the exact file to the write scope in your report and justify why the parent-side correction is insufficient; do not broaden silently.

### Illustrative shape (documentation snippet — EX owns the actual implementation)

```rust
/// True only for the modes that consume the source payload.
fn n102_worker_mode_expects_stdin_v1(mode_token: Option<&str>) -> bool {
    let Some(token) = mode_token else {
        return true; // production decode consumes the source
    };
    const PROBES: [&str; 3] = [
        crate::graphic_image_inspection::IMAGE_WORKER_MODE_PROBE_HANDLE_V1,
        crate::graphic_image_inspection::IMAGE_WORKER_MODE_PROBE_ENVIRONMENT_V1,
        crate::graphic_image_inspection::IMAGE_WORKER_MODE_PROBE_EVENT_V1,
    ];
    !PROBES
        .iter()
        .any(|probe| token.strip_prefix(probe).is_some_and(|rest| rest.starts_with(':')))
}

// In both platform arms: a probe child never reads stdin, so no write is expected.
let expects_stdin = n102_worker_mode_expects_stdin_v1(mode_token);
let writer = if expects_stdin {
    let payload = source.to_vec();
    Some(std::thread::spawn(move || stdin.write_all(&payload).is_ok()))
} else {
    drop(stdin); // close the parent write end; the probe reads nothing
    None
};
// ...
let written = match writer {
    Some(handle) => handle.join().unwrap_or(false),
    None => true, // no source was expected on this branch
};
```

The snippet is illustrative only. It does not by itself implement the correction, does not replace the required tests, and does not authorise any write beyond the scope in §6. EX must verify it against the actual signatures and keep the mandatory `WriteFailed` refusal on the `expects_stdin == true` branch.

## 3. Regression tests — required and observable

The tests must fail against the defective behaviour and pass against the correction. They are part of the correction, not optional evidence.

- **RT-1 — classifier exhaustiveness.** A unit test in `media_worker_host.rs` asserts the predicate is `false` for representative `probe-handle:<n>:<n>`, `probe-environment:<name>` and `probe-event:<n>:<n>` tokens, and `true` for `None` and for every non-probe token the closed mode parser accepts (decode, wrong-source, wrong-output, short-output, trailing, refuse, hang, GIF, SVG, AVIF). It must fail if any probe token is classified as source-consuming.
- **RT-2 — the defective path is removed.** A Windows-gated repeated-probe test (for example 64 iterations, bounded) calls `run_n102_event_probe_v1` and asserts that **no** result is `Err(N102ProbeRefusalV1::Worker(ImageWorkerRunRefusalV1::WriteFailed))`, and that every successful result preserves the existing answer contract. It must fail against the pre-correction code at least once under the recorded conditions, or the report must state honestly that the race could not be forced and give the structural proof (the writer is not created on the probe branch).
- **RT-3 — source modes are not weakened.** A test or a compile-time/structural assertion proves the predicate is `true` for every source-consuming mode and that the mandatory `written` check is retained on that branch; an existing decode test must still pass. If a deterministic failed-source-write control cannot be induced with the existing closed modes without adding a mode, record that limitation explicitly rather than inventing a mode.
- **RT-4 — no canary weakening.** Show that `n102_01_extra_inheritable_handle_is_excluded` is unchanged in its assertions (a diff showing only test additions, or blob equality for the existing test function), and that its three isolation assertions still execute and pass on Windows.

## 4. Verification and evidence

Run and report the actual output, binding every result to the candidate SHA: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`; the targeted `media_worker_host`/N102 tests; `cargo test --workspace --all-targets --locked --no-fail-fast`; pinned `cargo-deny 0.20.2` with `deny.toml`; the architecture checker and its self-test; and `cargo build --workspace --release --locked`. Run the **unchanged** `rust-verify` workflow by `workflow_dispatch` on the candidate ref (free public GitHub-hosted `ubuntu-24.04` and `windows-2025`, no secrets, no write/deployment/release step) and report the exact run and job IDs, including the Windows N102 canaries and the 12-run repeat. If the local host lacks the MSVC linker, state that and rely on the free CI Windows evidence — do **not** install tooling and do **not** use a paid runner. Separate observed, supplied, pending and not-run evidence; never record a partial gate as PASS.

## 5. Acceptance criteria (observable)

- **AC-1** The probable cause is confirmed or refuted on evidence and the actual cause is stated; if refuted, the actual cause is corrected.
- **AC-2** The three probe modes cannot reach `WriteFailed`; the defective writer path is removed for them.
- **AC-3** Every source-consuming mode retains the mandatory successful-write requirement and the `WriteFailed` refusal.
- **AC-4** The canary `n102_01_extra_inheritable_handle_is_excluded` passes on Windows with its isolation assertions unchanged and executing.
- **AC-5** The unchanged Windows N102 canaries and the 12-run repeat pass at the candidate revision in the free CI evidence; no suppression, skip, reorder, `continue-on-error` or retry-until-pass exists.
- **AC-6** RT-1 to RT-4 pass and their negative/control limbs are reported honestly.
- **AC-7** The full verification set in §4 is run and reported, with exact IDs and host results.
- **AC-8** The diff is confined to the write scope; no product, manifest, lockfile, workflow, dependency or crate-root change; no integration or promotion.


## 6. Write scope, base, target and workspace

- **Writes permitted:** `crates/solo-adapters/src/media_worker_host.rs` (predicate, the two platform arms, and unit tests) and **one new** integration test file `crates/solo-cli/tests/n102_resolution.rs`. A child-side file may be added **only** under §2.3 with the justification recorded. No `Cargo.toml`, `Cargo.lock`, `.github/**`, `graphic_image_inspection.rs` (unless justified), manifest, fixture, workflow or documentation change by EX except its own report and the S51 state field assigned to it.
- **Base:** `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`. **Candidate branch:** `solo-wo-n102-resolution-01-r01`, created from the base. **No target integration**; `solo-wo-118-avif-v4-r01` is not advanced by this order and `main` is Owner-reserved. Any later integration needs its own authorisation.
- **Workspace alias:** `solo-ex-n102-resolution-01` (exact root only in the private Owner dispatch); run scratch `.temp/solo-ex-n102-resolution-01/`; **report slot** `.docs/reports/S51/ex-n102-resolution-01/execution-report.md` (new, exclusive). Do not write the superseded ETW slots.

## 7. Exclusions and stop rules

- **No ETW session, elevation, `logman`, capture, decode or diagnostic clock. No diagnostic attempt, no `T0`, no subject materialisation, no reproduction experiment.** This is a corrective order, not the superseded diagnostic.
- **No test suppression, skip, reorder, `continue-on-error`, retry-until-pass, weakened assertion or fixture-only pass.** If the corrected candidate still fails the N102 gate, **stop and report** the exact failing criterion and evidence; do not retry until green and do not widen the change. EP classifies any further reproduction under §4.9 condition 4.
- **No integration, promotion, release, deployment, paid processing or Owner-reserved act.**
- **No historical rewrite.** Do not edit the r4 ETW report, its confirmation, the M1-02 candidate or any published verdict.
- **Publication** applies §4.18 in full and §4.19 on any failure or uncertain remote state.
- **Blocker:** stop and return to EP/MCA with the exact failing criterion, evidence and options; do not self-accept and do not claim resolution.

## 8. Required outputs and route

Candidate branch with the exact commit SHA; the confined diff; the actual test and CI output; the RT-1 to RT-4 results; `.docs/reports/S51/ex-n102-resolution-01/execution-report.md` published by local Git; the S51 state update; and the return naming the candidate SHA, checks run, results and any blocker or limitation.

**Success** → EP consumes the submission without self-accepting, commissions the independent REV outcome review, and only then records resolution and restores the M1-02 integration path through its separate authorisation. **Rework** → EP increments the attempt and states the corrected criterion. **Blocker** → stop and return.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`

