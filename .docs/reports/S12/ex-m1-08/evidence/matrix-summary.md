# M1-08 evidence — N102 repeat matrix at `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`

Actor EX, stream S12, attempt 1. Windows host: GitHub-hosted `windows-2025` runner (a fresh
runner per repetition). Route: unchanged `.github/workflows/rust-verify.yml` via
`workflow_dispatch` on ref `solo-wo-118-avif-v4-r01` (R1). Every dispatch checked out the exact
authorised tip `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975`.

## 1. Budget accounting (R4)

| Rep | Run ID | Dispatched (UTC) | Windows job | Canary step 56 window (UTC) | Step 56 span | Repeat step 57 window (UTC) | Step 57 span | Executions | Failures |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 50742898482 | 06:26:17 | 156582012300 | 06:33:38.576 → 06:33:39.375 | 0.80 s | 06:33:39.451 → 06:33:42.794 | 3.34 s | 18 | 0 |
| 2 | 50744340290 | 06:36:55 | 156586587313 | 06:43:24.244 → 06:43:24.917 | 0.67 s | 06:43:25.000 → 06:43:27.867 | 2.87 s | 18 | 0 |
| 3 | 50745230143 | 06:43:29 | 156589402967 | 06:48:15.971 → 06:48:16.431 | 0.46 s | 06:48:16.487 → 06:48:18.510 | 2.02 s | 18 | 0 |
| 4 | 50746222068 | 06:50:41 | 156592511108 | 06:56:54.375 → 06:56:55.071 | 0.70 s | 06:56:55.132 → 06:56:57.741 | 2.61 s | 18 | 0 |

* Matrix repetitions executed: **4 of 4** (the ceiling).
* Canary executions: **72** (4 × (6 + 12)), each a distinct process invocation.
* Observed failures: **0**.
* Canary wall-clock time: **13.47 s** total (4.14 + 3.54 + 2.48 + 3.31) of the 60-minute cap.
* Every run's Windows job conclusion: `success`; steps 56 and 57 `success` in all four runs.
* Repetitions were dispatched sequentially; each repetition's canaries finished before the next
  dispatch was issued (no concurrent matrix on any host). The GitHub-hosted runners are not this
  Actor's host, so the host-load rule is satisfied; this Actor's own host was idle throughout
  (no `cargo`/`rustc`/`link` process).

Stop-rule outcome: **budget exhausted with zero reproductions** (R4 item 2). The reproduction
condition (R4 item 1) was never met, and no host/environment block affected the dispatched route.

## 2. Per-repetition pass lines (identical shape in all four runs)

```
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 76 filtered out; finished in 0.1…
N102 gate: six required canaries executed and passed.
N102 repeat 1/12 passed … N102 repeat 12/12 passed
N102 event-identity repeatability: 12/12 consecutive native Windows runs passed.
```

## 3. Process identities differ per repetition (event identity is the invariant)

| Rep | `n102_01 child_pid` | `n102_02 pid` | `n102_04 concurrent_probe_pid` |
|---|---|---|---|
| 1 | 932 | 1596 | 4904 |
| 2 | 4304 | 4084 | 3548 |
| 3 | 3896 | 2736 | 1384 |
| 4 | 6644 | 1840 | 7608 |

Within repetition 4, the twelve `n102_01` repeats used twelve distinct child processes
(5100, 4424, 6512, 6616, 7788, 8588, 7564, 2220, 2736, 8628, 6152, 6120) and every one reported the
same identity facts — the property the canary exists to assert.

## 4. Six canaries, verbatim evidence lines (repetition 4; ANSI stripped)

```
test n102::n102_01_extra_inheritable_handle_is_excluded ... n102_01 extra_event_signaled=false control_event_signaled=false local_witness=true parent_positive_control=true child_pid=6644
test n102::n102_02_parent_environment_is_excluded ... n102_02 parent_canary_excluded=true system_root_present=true line=SOLO-N102-ENV-PARENT-V1 canary_present=0 system_root_present=1 pid=1840 status=0
test n102::n102_03_native_failures_refuse_and_cleanup ... n102_03 injected_steps_reached=11 cleanup_observed=[(1, false), (2, false), (3, false), (4, false), (5, false), (6, false), (7, false), (8, false), (9, true), (10, true), (11, true)]
test n102::n102_04_a_concurrent_worker_is_unaffected_by_a_fault ... n102_04 concurrent_probe_pid=7608 unaffected=true
test n102::n102_05_each_refusal_branch_names_itself ... n102_05 branch=refused=token single_line=true
test n102::n102_06_observation_path_is_repeatable ... n102_06 repeats=3 refusals=0 distinct_lines=3
```

Raw per-run logs (verbatim, including timestamps and the harness's own lines):
`run-50742898482-windows-n102-raw.log.txt`, `run-50744340290-windows-n102-raw.log.txt`,
`run-50745230143-windows-n102-raw.log.txt`, `run-50746222068-windows-n102-raw.log.txt`
(225 lines each: 68 lines from step 56 and 146 from step 57 plus the enclosing step output).

## 5. Corroboration at the same revision (pre-existing, not run by this Actor)

Two earlier runs on the same `cbfc2ffe…` tip also show steps 56/57 `success`:
push run `50484920046` and dispatch run `50423296616`. Combined with this order's four
repetitions, the retained record shows **six green matrix repetitions at this exact revision**.

## 6. What the matrix does and does not establish

* It establishes that at `cbfc2ffe…`, on four independent `windows-2025` images, the six canaries
  and 12 consecutive event-identity repeats pass, with the canary evidence lines present and the
  identity facts invariant across 12 distinct process identities per repetition.
* It does **not** establish a cause for the intermittent historical failures. With 0 failing
  repetitions out of 4, the 95 % upper confidence bound on a per-repetition failure probability is
  ≈ 53 %, so the data are compatible with a fault rarer than roughly one run in two and cannot
  discriminate a rare environment-dependent fault from a resolved or fixed one. No deterministic
  explanation is claimed.
