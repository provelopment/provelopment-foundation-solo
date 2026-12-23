# Assignment N102-ETW-PREREQ-01-EX r1 — AUTHORISED / EXECUTABLE NOW — bounded operational ETW capture capability check (NOT diagnostic preparation, NOT diagnostic evidence)

- **Role / class / milestone / stream:** EX / bounded **host-capability verification** (nothing compiled, nothing materialised, no diagnostic evidence) / readiness condition **C2** (operational ETW before T0) and **COND-D operational** / **S51**.
- **Subordinate assignment.** It is a **subordinate** assignment under the registered order `N102-DIAG-01`. It is **not** an additional work order, the **remaining-work register stays at 38**, and no candidate branch, base SHA or target ref is created.
- **Authority decision / status: AUTHORISED — EXECUTABLE NOW.** It may begin on receipt. It confers **no** diagnostic authority, **no** build authority and **no** workspace authority.
- **Required model capability / provider + tag / cloud authority / phase:** EX capability on the authorised Windows host; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; **no paid processing**.

## 1. Why this order exists, and what it is not

The independent capability-gate review returned **CG-7 NOT PASS** with condition **C2**: the diagnostic must not start its clock (T0) or consume build 1 until **operational ETW capture capability** is demonstrated, because run-owned artifacts are deleted at run end and a build taken before ETW is proven would strand the diagnostic. The review also recorded that the **privilege** is approved but the **mechanism is unverified**. Presence of `logman.exe` and `tracerpt.exe` is **not** evidence of capability — exactly as tool presence is not linking capability.

**This order therefore answers one question only:** *can this host, with the approved inbox mechanism, actually start a bounded kernel-process trace, capture a process start and stop with its exit status, decode it, and leave no residue?*

**It is not** diagnostic preparation: it does not start T0, it does not touch a subject and it is not charged to the frozen clock. **It is not** diagnostic evidence: it produces no N102 result, no repetition and no verification-gate credit, and its output must never be presented as a diagnostic outcome.

## 2. Authority basis (recorded so the Actor does not have to infer it)

- The Owner **approved bounded elevated inbox ETW capture** (C-5 partial return, r24) and **preserved** it (r25 item 7).
- The Owner **conditionally approved the permanent Windows machine as the intended diagnostic host, subject to verified native build and capture capability** (r25 item 6), and has now **retained** that conditional approval.
- **Verifying the capture limb of that retained condition is inside that authority**, not an extension of it. EP authorises this bounded verification under ordinary EP commissioning authority within the registered order. EP records, in plan section 4.16.6, that this reading is the **one point the Owner may correct**; if it is corrected, this order stops and nothing else is affected. **Do not ask the Owner for new permission; do not act outside this order's bounds either.**

## 3. Host, tools and scope — the complete permitted set

- **Host:** the one established permanent private project root (exact path only in the private Owner dispatch) and the **Owner-approved permanent Windows machine** (Windows 11 Pro, build **26300**, **AMD64**). Record the OS caption/build/architecture and the elevation state. **Host name is recorded privately only and is NOT published.** **Any host drift — a different machine, a different OS build, or a moved root — is a stop.**
- **Permitted tools — exactly two, by absolute path:** `C:\Windows\System32\logman.exe` and `C:\Windows\System32\tracerpt.exe`. **No third-party capture software. No instrumentation. No ETW library, wrapper, script package or download. No additional provider. No additional keyword.**
- **Provider and event scope — this and nothing else:** provider **`Microsoft-Windows-Kernel-Process`**, keyword mask **`0x10`** only, event IDs **1 (ProcessStart)** and **2 (ProcessStop)**. **Do not add any keyword that collects command lines**, and do not enable file, network, registry, image-load or handle auditing. **Do not expand the provider scope for any reason.**
- **Session identity:** exactly **one** session, named **`S51-ETWPREREQ-01-<run-id>`** where `<run-id>` is a unique run token. **`logman query -ets` must be recorded before start**, and the chosen name must **not** already exist. **No pre-existing trace residue of this run** may be present when the session starts.
- **Elevation boundary:** **one** elevation, used **only** to run `logman start` and `logman stop` for that one session. **The session must return to non-elevated** and you must record the elevation state before, during and after. **No persistent elevation. No new service. No scheduled task. No registry value. No `PATH` or `INCLUDE` change.** Kernel-process ETW requires administrator; that is the entire reason for the elevation.
- **Bounds:** session wall clock **≤ 90 seconds**; trace file **≤ 32 MB**, **circular** (`-f bincirc -max 32`). **If the session cannot start within 60 seconds, stop and report.**

## 4. The permitted process-lifecycle stimulus — exactly one

**Exactly one** run-owned process lifecycle, and nothing else:

```
C:\Windows\System32\cmd.exe /c exit 7
```

Record the **stimulus PID** and the **stimulus exit code** as your own observation at launch. **A deliberately non-zero exit code is required**: exit `0` cannot distinguish "exit status was captured" from "exit status defaulted to zero". **Do not add a second stimulus.** **Do not launch `solo-cli`, the test binary, any cargo or rustc process, or any product code.** If the stimulus cannot be launched, that is a **stop**, not a reason to substitute a different program.

## 5. Exact command shape, session start, stop and decode

Adapt names and paths to your run, and **record every invocation verbatim with its timestamp and exit code**:

```
# 0. residue check BEFORE (record in full)
logman query -ets

# 1. start the one bounded session (elevated; this is the only elevated act besides stop)
logman start S51-ETWPREREQ-01-<run-id> -p Microsoft-Windows-Kernel-Process 0x10 -o "<run-scratch>\etw\n102prereq.etl" -f bincirc -max 32 -ets

# 2. launch the single stimulus (record its PID and exit code)
C:\Windows\System32\cmd.exe /c exit 7

# 3. stop the session (elevated)
logman stop S51-ETWPREREQ-01-<run-id> -ets

# 4. residue check AFTER (record in full; the run's session must be ABSENT)
logman query -ets

# 5. decode to CSV and/or XML in run-owned scratch
tracerpt "<run-scratch>\etw\n102prereq.etl" -of CSV -o "<run-scratch>\etw\n102prereq.csv"
```

**If `logman start` fails, do not retry blindly more than once for a transient error, and never with a different provider or keyword set.** Record the exact failure, run `logman stop`/`logman delete` if any session of your run name exists, verify residue is gone, and report **NOT DEMONSTRATED** with the failure text. **Elevation refused, declined or unavailable is a lawful NOT DEMONSTRATED outcome and a stop** — it is not to be worked around.

## 6. Required evidence — what must appear in your report

1. **Host and elevation:** OS caption/version/build/architecture (host name withheld), elevation state before, during and after, and the run token.
2. **Tool identity:** absolute paths of `logman.exe` and `tracerpt.exe` and their versions.
3. **Residue:** the **before** and **after** `logman query -ets` output in full.
4. **Session lifecycle:** the exact `logman start` and `logman stop` invocations, timestamps, and exit codes; the resulting session name; and the trace file's path and size.
5. **Stimulus:** the exact stimulus command, the **PID** you observed, and the **exit code** you observed.
6. **Decoded evidence:** the decoded rows showing **ProcessStart** for the stimulus image with that **PID**, and **ProcessStop** for the **same PID** with **`ExitStatus = 7`**. Quote the header row and those specific rows; **do not dump unrelated system activity**.
7. **Conversion:** the `tracerpt` exit code and the output path.
8. **Cleanup:** the `.etl` removal after conversion, the run scratch removal, and **absence verified**.
9. **Verdict:** **OPERATIONAL ETW CAPABILITY: DEMONSTRATED** or **NOT DEMONSTRATED**, with the specific criterion that failed.

**A start event without a matching stop event and exit status is NOT a demonstration.** A trace file that exists but decodes to no matching rows is **NOT** a demonstration. A successful `logman start` exit code alone is **NOT** a demonstration. **Report honestly; a NOT DEMONSTRATED result is a useful and acceptable outcome and will not be penalised or retried automatically.**

## 7. Prohibitions (binding)

**No compilation of any kind** — no `cargo build`, `cargo check`, `cargo test`, `cargo clippy`, `cargo fmt --check`, no `rustc` or linker invocation. **No N102 repetition; no subject materialisation; no `git archive`, clone, worktree, checkout switch, restore, stash, reset, clean or reconciliation; no diagnostic-preparation command; no T0.** **No diagnostic attempt consumption** (S51 diagnostic attempt 1 and M1-02 technical attempt 3 stay **unspent**). **No change to the frozen budget.** **No additional provider, keyword, tool or instrumentation.** **No system-temp sweep, no unrelated file touched, no recursive delete, no `git clean`.** **No paid component, service, subscription or runner — zero additional expenditure.** **No editing of any assignment, handoff, state, plan or other Actor's report.** **No typed-error-only substitute and no fallback of any kind** if capture fails.

## 8. Privacy and evidence minimisation (binding)

A kernel-process provider is **system-wide**: it will record unrelated process activity during the window. Therefore: **minimise the window** (≤ 90 s), **bound the file** (≤ 32 MB circular), and **publish only the rows needed to prove the stimulus's start and stop** — its PID, its image name and its exit status. **Do not publish** unrelated image paths, command lines, user or account names, other PIDs, the host name, or private absolute paths beyond the authorised alias form. The full trace lives only in run-owned scratch and is **deleted at the end of the run**; the durable record is the decoded rows quoted in the report.

## 9. Stop conditions (binding)

Stop and return to EP on: **host drift**; **elevation unavailable or refused**; **`logman start` failure** after the single permitted transient retry; **any residue that cannot be cleared** (a session of your run name that will not stop or delete); **any need to change provider, keyword, tool or instrumentation** to obtain a result; **any requirement to compile anything**; **any requirement to touch a subject, a git object's working state, or the product tree**; **trace file exceeding the bound**; **session exceeding the bound**; **containment failure**; and **any discovery that the run would consume an attempt, a build, a repetition or clock time**. **A stop is a complete and acceptable outcome.** **No workaround, no substitution, no second stimulus, no re-run "to be sure".**

## 10. Accounting (binding)

| Item | Position |
|---|---|
| S51 diagnostic attempt 1 | **UNSPENT** — this order produces no diagnostic evidence |
| M1-02 technical attempt 3 | **UNSPENT** — untouched |
| Diagnostic builds (of 2) | **0 consumed** — no build of any kind |
| Repetitions (of 40) | **0 consumed** |
| 45-minute diagnostic clock | **NOT STARTED** — T0 remains the first *diagnostic* preparation command |
| Additional expenditure | **ZERO** |
| Register | **38**, unchanged |

## 11. Acceptance criteria (observable IDs)

- **ETW-1** the host, OS build and elevation state are recorded and match the authorised host; the host name is withheld from the published record.
- **ETW-2** only `logman.exe` and `tracerpt.exe` were used, and only provider `Microsoft-Windows-Kernel-Process` with keyword `0x10` and event IDs 1 and 2 — no additional provider, keyword, tool or instrumentation.
- **ETW-3** exactly one session, uniquely named, with **no** pre-existing residue before start and **no** residue after stop.
- **ETW-4** elevation was used only for start/stop, and the session returned to non-elevated; no persistent elevation, service, task, registry or environment change was made.
- **ETW-5** exactly **one** stimulus was launched, its PID and exit code recorded, and the decoded trace shows **ProcessStart** for that PID and **ProcessStop** for the **same PID** with **`ExitStatus = 7`**.
- **ETW-6** the session ran within the 90-second and 32 MB bounds, and the decode completed with its exit code recorded.
- **ETW-7** no compilation, no subject materialisation, no diagnostic preparation, no T0, no repetition, no attempt and no clock were consumed — stated explicitly and affirmatively.
- **ETW-8** run-owned scratch was removed with **absence verified**, the `.etl` was removed after conversion, and **no OS-temp sweep or unrelated file change** occurred.
- **ETW-9** the report is published by **local Git** with an isolated `GIT_INDEX_FILE`, states its exact changed paths, and the remote readback is reported in the Owner return.
- **ETW-10** privacy and evidence minimisation were observed: only stimulus rows published, no command lines, no unrelated activity, no host name.

## 12. Output, route and containment

- **Alias:** `solo-ex-n102-etw-prereq-01`. **Report slot:** `.docs/reports/S51/ex-n102-etw-prereq-01/execution-report.md` — **verified absent at issue; use only this slot and overwrite nothing.** **Run scratch:** `.temp/solo-ep-n102-etw-prereq-01/`, removed before your Owner return with absence verified. **No operating-system temporary directory for run-owned output**; set `TEMP`/`TMP`/`TMPDIR` inside the run directory where supported.
- **Publication:** **local Git only**, non-forced, with an **isolated `GIT_INDEX_FILE`** outside `.git/index`, and an explicit changed-path inventory. **Unset `GIT_INDEX_FILE` before any normal status check.** **No direct API or MCP publication.**
- **Preserve** local `HEAD` (`b0541a2…`), the local branch, the **normal index**, the single worktree, and every unrelated tracked, untracked and ignored file — including the untracked `.docs/reports/` tree and `.docs/state/streams/S14.yaml` present on disk. **Do not check out, restore, stash, reset, clean, clone or reconcile anything.**
- **Return route:** to **EP** with the verdict. **EP will then commission the one bounded independent confirmation** of this return (`N102-ETW-PREREQ-01-REV-CONFIRM` r1). **The diagnostic does not bind on your return alone**, and **your report must not state or imply that the diagnostic is authorised.**

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`
