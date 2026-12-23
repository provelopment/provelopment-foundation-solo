# Assignment N102-ETW-PREREQ-01-EX r2 — AUTHORISED / EXECUTABLE NOW — bounded operational ETW capture capability check with the corrected provider configuration (explicit informational level)

- **Role / class / milestone / stream:** EX / bounded **host-capability verification** (nothing compiled, nothing materialised, no diagnostic evidence) / readiness condition **C2** (operational ETW before T0) and **COND-D operational** / **S51**.
- **Subordinate assignment.** A **subordinate** assignment under the registered order `N102-DIAG-01`. It is **not** an additional work order, the **remaining-work register stays at 38**, and no candidate branch, base SHA or target ref is created.
- **Authority decision / status: AUTHORISED — EXECUTABLE NOW.** This revision **supersedes r1**, which is **consumed as a lawful pre-capture stop** and is **preserved unmodified in Git history**. It confers **no** diagnostic authority, **no** build authority and **no** workspace authority.
- **Operational start and attempt accounting (binding).** r1 was authorised **one** operational session-start and **spent none of it** (`0 of 1`: no session was started, no elevation was obtained, no stimulus was launched, nothing was decoded). **r2 carries exactly one operational session-start attempt.** This is **corrected authority after a pre-capture stop**, **not** an automatic retry of a failed capture: nothing was captured, so nothing is being retried. **The completed r1 evidence submission is not erased, not reclassified and not described as never having occurred**; it remains the authoritative record of the stop at `.docs/reports/S51/ex-n102-etw-prereq-01/execution-report.md`.
- **Required model capability / provider + tag / cloud authority / phase:** EX capability on the authorised Windows host; `MODEL RECOMENDED: deepseek-v4.1-flash`; single pass; **no paid processing**.

## 0. Why r2 exists — the r1 return, consumed

The r1 run returned **OPERATIONAL ETW CAPABILITY: NOT DEMONSTRATED**, and it **stopped before any capture act**. EP has verified from the published record that **no elevation occurred**, **no session start was attempted**, **no stimulus was launched**, **no trace was created**, **no decoding occurred**, **no diagnostic preparation occurred**, **no T0 was taken**, and **no build or repetition occurred**. **Six ETW criteria (ETW-2, ETW-3, ETW-4, ETW-5, ETW-6 and the capture limb they depend on) are NOT RUN, not failed and not passed**; three (ETW-1, ETW-7, ETW-8) are met; ETW-9 and ETW-10 are met for a report that contains no capture. **NOT RUN criteria remain NOT RUN. They are not converted into passes, and no partial credit is granted.**

**The distinction this order depends on, stated once and applied everywhere.** A **correctly observed precondition failure** is *not* an **operational host-capability failure**. The r1 stop is the first. Therefore: **no conclusion about actual ETW capture capability is supported by r1**, **no conclusion about elevation availability is supported** (the one elevation it needed was never requested), and **no N102 evidence of any kind exists**. Nothing in this order may be described as evidence that the host can or cannot capture ETW until r2 produces decoded lifecycle rows.

### 0.1 BLOCKER-1 — the discrepancy, and whose defect it was

**The facts, as observed read-only by r1 and re-read by EP from that published record.** Provider **`Microsoft-Windows-Kernel-Process`**, GUID **`{22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716}`**; keyword mask **`0x10`** (`WINEVENT_KEYWORD_PROCESS`); required events **1 — ProcessStart** and **2 — ProcessStop**; the provider declares **exactly one level, `0x04 win:Informational`** and no other; **both required events carry `level: 4`**; and the applicable ETW documentation defines `EnableLevel` as a **maximum** compared as `event level ≤ EnableLevel`, in the **range 1 to 255**. **The operative r1 command omitted the level entirely.**

**EP's determination.** *An explicit level is required, and it is `win:Informational`.* It is the **only** level this provider declares, it is the level the **required events are declared at**, it is what the tool's own worked example for this provider and keyword supplies, and it is the **minimum** parameter change that makes the operative configuration consistent with the event scope the acceptance criteria require. **The omission originated in EP's own r30 material** — plan §4.16.7 and §5 of this assignment — and **not in the EX execution**. The EX identified an under-specified configuration, refused to alter it unilaterally, refused to spend the single start attempt on a configuration it had positive documentary reason to doubt, and returned it. **That is the correct handling of an EP defect, and EP records it as its own.**

**What EP deliberately does not claim.** **EP does not claim to know what an omitted level would have resolved to**, because that default is **not established** by the authorised records or the available documentation. **EP does not require any empirical test of the defective r1 command**, and none is authorised. **EP introduces no equivalence, no alternative provider, no additional keyword, no additional tool and no additional capture mechanism**: the correction is **one parameter token at which the already-authorised events are declared**.

## 1. The single question this order answers

*Can this host, with the approved inbox mechanism and the corrected configuration, actually start a bounded kernel-process trace, capture a process start and stop with its exit status, decode it, and leave no residue?*

**It is not** diagnostic preparation: it does not start T0, it does not touch a subject and it is not charged to the frozen clock. **It is not** diagnostic evidence: it produces no N102 result, no repetition and no verification-gate credit, and its output must never be presented as a diagnostic outcome.


## 2. Authority basis (recorded so the Actor does not have to infer it)

- The Owner **approved bounded elevated inbox ETW capture** (C-5 partial return, r24) and **preserved** it (r25 item 7).
- The Owner **conditionally approved the permanent Windows machine as the intended diagnostic host, subject to verified native build and capture capability** (r25 item 6), and has **retained** that conditional approval.
- **Verifying the capture limb of that retained condition is inside that authority**, not an extension of it. EP authorises this bounded verification under ordinary EP commissioning authority within the registered order. Plan section **4.16.6** records that this reading is the **one point the Owner may correct**; if it is corrected, this order stops and nothing else is affected.
- **Do not ask the Owner for new permission; do not act outside this order's bounds either.**

## 3. Host, tools and scope — the complete permitted set

- **Host:** the one established permanent private project root (exact path only in the private Owner dispatch) and the **Owner-approved permanent Windows machine** (Windows 11 Pro, build **26300**, **AMD64**). Record the OS caption/build/architecture and the elevation state. **Host name is recorded privately only and is NOT published.** **Any host drift — a different machine, a different OS build, or a moved root — is a stop.**
- **The two capture and decode tools — exactly two, by absolute path:** `C:\Windows\System32\logman.exe` and `C:\Windows\System32\tracerpt.exe`. **No third-party capture software. No instrumentation. No ETW library, wrapper, script package or download. No additional provider. No additional keyword.**
- **Read-only inspection, metadata and hashing tooling — permitted, and distinct from the capture tools (this resolves r1 deviation D-3).** `logman query -ets`, `logman query providers …`, `logman /?`, `wevtutil` **only** for provider/event metadata, `Get-FileHash`, `Get-Item`, `Get-CimInstance` for host identity, and `where.exe` are **permitted without restriction** because **none of them captures, records, replays or decodes any event**, and **none may be used as a capture substitute**. The r1 report disclosed their use honestly and correctly; **r2 makes the boundary explicit rather than leaving it to inference.** Everything that **starts, stops or decodes a trace** remains confined to the two tools above.
- **Provider, event and level scope — this and nothing else:** provider **`Microsoft-Windows-Kernel-Process`**, keyword mask **`0x10`** only, **explicit level `win:Informational`** (numeric equivalent `0x04`), event IDs **1 (ProcessStart)** and **2 (ProcessStop)**. **Do not add any keyword that collects command lines**, and do not enable file, network, registry, image-load or handle auditing. **Do not expand the provider scope for any reason.** **Use the token form `win:Informational` exactly as written** — not the numeric form and not an alias — so the operative command is verifiable by reading it.
- **Session identity:** exactly **one** session, named **`S51-ETWPREREQ-01-<run-id>`** where `<run-id>` is a unique run token. **The `S51-ETWPREREQ-01-` family prefix is fixed by the Owner-specified command shape and is NOT renamed by this revision**; uniqueness comes from `<run-id>`. **`logman query -ets` must be recorded before start**, and the chosen name must **not** already exist. **No pre-existing trace residue of this run** may be present when the session starts.
- **Elevation boundary:** **one** elevation, used **only** to run `logman start` and `logman stop` for that one session. **The session must return to non-elevated** and you must record the elevation state before, during and after. **No persistent elevation. No new service. No scheduled task. No registry value. No `PATH` or `INCLUDE` change.** Kernel-process ETW requires administrator; that is the entire reason for the elevation.
- **Bounds:** session wall clock **≤ 90 seconds**; trace file **≤ 32 MB**, **circular** (`-f bincirc -max 32`). **If the session cannot start within 60 seconds, stop and report.**

## 4. The permitted process-lifecycle stimulus — exactly one

**Exactly one** run-owned process lifecycle, and nothing else:

```
C:\Windows\System32\cmd.exe /c exit 7
```

Record the **stimulus PID** and the **stimulus exit code** as your own observation at launch. **A deliberately non-zero exit code is required**: exit `0` cannot distinguish "exit status was captured" from "exit status defaulted to zero". **Do not add a second stimulus.** **Do not launch `solo-cli`, the test binary, any cargo or rustc process, or any product code.** If the stimulus cannot be launched, that is a **stop**, not a reason to substitute a different program.

## 5. Exact command shape, session start, stop and decode

The operative command **now carries the explicit level**. Adapt names and paths to your run, and **record every invocation verbatim with its timestamp and exit code**:

```
# 0. residue check BEFORE (record in full)
logman query -ets

# 1. start the one bounded session (elevated; this is the only elevated act besides stop)
logman start S51-ETWPREREQ-01-<run-id> -p Microsoft-Windows-Kernel-Process 0x10 win:Informational -o "<run-scratch>\etw\n102prereq.etl" -f bincirc -max 32 -ets

# 2. launch the single stimulus (record its PID and exit code)
C:\Windows\System32\cmd.exe /c exit 7

# 3. stop the session (elevated)
logman stop S51-ETWPREREQ-01-<run-id> -ets

# 4. residue check AFTER (record in full; the run's session must be ABSENT)
logman query -ets

# 5. decode to CSV and/or XML in run-owned scratch
tracerpt "<run-scratch>\etw\n102prereq.etl" -of CSV -o "<run-scratch>\etw\n102prereq.csv"
```

**One session-start attempt, and no retry — the r1 transient-retry ambiguity is REMOVED.** If `logman start` fails for **any** reason, **do not retry, do not re-issue it with a modification, and never try a different provider, keyword, level or tool.** Record the exact failure, run `logman stop` / `logman delete` if any session of your run name exists, verify residue is gone, and report **NOT DEMONSTRATED** with the failure text. **Elevation refused, declined or unavailable is a lawful NOT DEMONSTRATED outcome and a stop** — it is not to be worked around. **No automatic retry. No manual retry. No second attempt of any kind; a second attempt requires a fresh EP assignment.**


## 6. Required evidence — what must appear in your report

1. **Host and elevation:** OS caption/version/build/architecture (host name withheld), elevation state before, during and after, and the run token.
2. **Tool identity:** absolute paths of `logman.exe` and `tracerpt.exe` and their versions; and, separately, the read-only inspection tools you used, listed as inspection only.
3. **The operative configuration, quoted verbatim:** provider, keyword mask, **level token**, event IDs, output file, format and bound, exactly as invoked.
4. **Residue:** the **before** and **after** `logman query -ets` output in full.
5. **Session lifecycle:** the exact `logman start` and `logman stop` invocations, timestamps, and exit codes; the resulting session name; and the trace file's path and size.
6. **Stimulus:** the exact stimulus command, the **PID** you observed, and the **exit code** you observed.
7. **Decoded evidence:** the decoded rows showing **ProcessStart** for the stimulus image with that **PID**, and **ProcessStop** for the **same PID** with **`ExitStatus = 7`**. Quote the header row and those specific rows; **do not dump unrelated system activity**.
8. **Conversion:** the `tracerpt` exit code and the output path.
9. **Cleanup:** the `.etl` removal after conversion, the run scratch removal, and **absence verified**.
10. **Publication:** the changed-path inventory and the publication evidence required by §7.
11. **Verdict:** **OPERATIONAL ETW CAPABILITY: DEMONSTRATED** or **NOT DEMONSTRATED**, with the specific criterion that failed.

**A start event without a matching stop event and exit status is NOT a demonstration.** A trace file that exists but decodes to no matching rows is **NOT** a demonstration. A successful `logman start` exit code alone is **NOT** a demonstration. **Report honestly; a NOT DEMONSTRATED result is a useful and acceptable outcome and will not be penalised or retried automatically.**

## 7. Fail-closed publication procedure — BINDING on every Git command in this run

**This section exists because of r1 deviation D-5**, a destructive unauthorised reference effect on `refs/heads/seaop/communication` caused by an **empty commit variable entering a refspec** after `git hash-object` was called **without `-w`**. It is an **implementation safeguard under existing SEAOP controls**, not a framework modification, and it applies to **every** publication in this run.

- **Exit codes are checked immediately.** Every Git command that produces an object ID or affects publication must have its exit code checked **before** its output is used. **A failed command TERMINATES the publication sequence.** **No stale, empty or unvalidated variable may ever be used.**
- **For each intended blob:** write it with **`git hash-object -w --no-filters`**; verify the returned object ID is **non-empty and exactly the repository's object-format length** (40 hex characters for SHA-1); verify with `git cat-file -e` that the object **exists**; verify with `git cat-file -t` that it is a **blob**; and verify its **content identity** against the authored file.
- **For the isolated index:** verify its **absolute path** and that it is **separate from `.git/index`**; **seed it from the exact approved communication parent** (never from `HEAD` when they differ); verify **every intended index entry**; and verify the **exact staged change inventory** with an explicit path list.
- **For the tree and commit:** validate their object IDs (non-empty, 40 hex); verify existence **and object type**; verify the **exact commit parent**; verify the **exact tree and changed-path inventory**; and verify **ancestry and normal fast-forward eligibility** from the approved parent.
- **Immediately before push:** re-read the remote communication ref and require that it **exists and still matches the approved parent**; require a **validated, existing commit object** as the refspec source; require the **exact destination `refs/heads/seaop/communication`**; and **inspect the final resolved refspec before execution**. **Reject — as a stop — an empty source, a deletion refspec, a wildcard, a force prefix, `--mirror`, an all-refs push, or any additional destination.**
- **Normal non-forced publication only.** After publication, **verify the actual remote ref and the report content by readback**, verify the **expected reference effects and no others**, and **unset `GIT_INDEX_FILE` before any normal status check**.
- **On any failure or uncertain remote state: STOP and INSPECT.** **Do not blindly retry.** **Do not recreate a missing remote branch without explicit recovery authority.** **Do not test these safeguards destructively.**
- **Report the procedure's actual application** — object IDs, index seed, staged inventory, resolved refspec and readback — in the report's publication section.

## 8. Prohibitions (binding)

**No compilation of any kind** — no `cargo build`, `cargo check`, `cargo test`, `cargo clippy`, `cargo fmt --check`, no `rustc` or linker invocation. **No N102 repetition; no subject materialisation; no `git archive`, clone, worktree, checkout switch, restore, stash, reset, clean or reconciliation; no diagnostic-preparation command; no T0.** **No diagnostic attempt consumption** (S51 diagnostic attempt 1 and M1-02 technical attempt 3 stay **unspent**). **No change to the frozen budget.** **No additional provider, keyword, level, tool or instrumentation.** **No system-temp sweep, no unrelated file touched, no recursive delete, no `git clean`.** **No paid component, service, subscription or runner — zero additional expenditure.** **No editing of any assignment, handoff, state, plan or other Actor's report.** **No typed-error-only substitute and no fallback of any kind** if capture fails. **No reference creation, movement or deletion other than the single declared publication to `refs/heads/seaop/communication`**, and **no recovery act of any kind without explicit recovery authority.**

## 9. Privacy and evidence minimisation (binding)

A kernel-process provider is **system-wide**: it will record unrelated process activity during the window. Therefore: **minimise the window** (≤ 90 s), **bound the file** (≤ 32 MB circular), and **publish only the rows needed to prove the stimulus's start and stop** — its PID, its image name and its exit status. **Do not publish** unrelated image paths, command lines, user or account names, other PIDs, the host name, or private absolute paths beyond the authorised alias form. The full trace lives only in run-owned scratch and is **deleted at the end of the run**; the durable record is the decoded rows quoted in the report.

## 10. Stop conditions (binding)

Stop and return to EP on: **host drift**; **elevation unavailable or refused**; **any `logman start` failure** (there is **no** retry of any kind); **any residue that cannot be cleared** (a session of your run name that will not stop or delete); **any need to change provider, keyword, level, tool or instrumentation** to obtain a result; **any requirement to compile anything**; **any requirement to touch a subject, a git object's working state, or the product tree**; **trace file exceeding the bound**; **session exceeding the bound**; **containment failure**; **any publication failure or uncertain remote state** (§7); **any unauthorised reference effect**; and **any discovery that the run would consume an attempt, a build, a repetition or clock time**. **A stop is a complete and acceptable outcome.** **No workaround, no substitution, no second stimulus, no re-run "to be sure".**

## 11. Accounting (binding)

| Item | Position |
|---|---|
| Operational session starts consumed by r1 | **ZERO** (0 of 1) |
| Operational session starts authorised for r2 | **ONE**, and no retry |
| This order's relation to r1 | **corrected authority after a pre-capture stop — NOT a retry of a failed capture** |
| S51 diagnostic attempt 1 | **UNSPENT** — this order produces no diagnostic evidence |
| M1-02 technical attempt 3 | **UNSPENT** — untouched |
| Diagnostic builds (of 2) | **0 consumed** — no build of any kind |
| Repetitions (of 40) | **0 consumed** |
| 45-minute diagnostic clock | **NOT STARTED** — T0 remains the first *diagnostic* preparation command |
| Additional expenditure | **ZERO** |
| Register | **38**, unchanged |

**The r1 submission is not erased and not re-characterised.** Its report remains published and reachable at `.docs/reports/S51/ex-n102-etw-prereq-01/execution-report.md`; **r2 must not overwrite, amend or re-publish it**, and its two publication commits are preserved as history.


## 12. Acceptance criteria (observable IDs) — ETW-1 to ETW-10, carried from r1 with one precision

- **ETW-1** the host, OS build and elevation state are recorded and match the authorised host; the host name is withheld from the published record.
- **ETW-2** only `logman.exe` and `tracerpt.exe` performed capture and decode, and only provider `Microsoft-Windows-Kernel-Process` with keyword `0x10`, **the explicit level `win:Informational`** and event IDs 1 and 2 were used — no additional provider, keyword, level, tool or instrumentation; read-only inspection tooling was used only as §3 permits.
- **ETW-3** exactly one session, uniquely named, with **no** pre-existing residue before start and **no** residue after stop.
- **ETW-4** elevation was used only for start/stop, and the session returned to non-elevated; no persistent elevation, service, task, registry or environment change was made.
- **ETW-5** exactly **one** stimulus was launched, its PID and exit code recorded, and the decoded trace shows **ProcessStart** for that PID and **ProcessStop** for the **same PID** with **`ExitStatus = 7`**.
- **ETW-6** the session ran within the 90-second and 32 MB bounds, and the decode completed with its exit code recorded.
- **ETW-7** no compilation, no subject materialisation, no diagnostic preparation, no T0, no repetition, no attempt and no clock were consumed — stated explicitly and affirmatively.
- **ETW-8** run-owned scratch was removed with **absence verified**, the `.etl` was removed after conversion, and **no OS-temp sweep or unrelated file change** occurred.
- **ETW-9** the report is published by **local Git** with an isolated `GIT_INDEX_FILE`, **under the §7 fail-closed procedure**, states its exact changed paths, and the remote readback is reported in the Owner return.
- **ETW-10** privacy and evidence minimisation were observed: only stimulus rows published, no command lines, no unrelated activity, no host name.

**No criterion is weakened, and no new criterion is added:** the only change in this list is the **explicit level** now named inside ETW-2, which is the same fact the criterion always required.

## 13. Output, route and containment

- **Alias:** `solo-ex-n102-etw-prereq-02`. **Report slot:** `.docs/reports/S51/ex-n102-etw-prereq-02/execution-report.md` — **verified absent at issue; a NEW slot for the r2 return. Use only this slot. Do NOT write to, amend or overwrite the r1 slot** `.docs/reports/S51/ex-n102-etw-prereq-01/execution-report.md`, which remains the authoritative record of the stop.
- **Run scratch:** `.temp/solo-ex-n102-etw-prereq-02/` — **the prefix now matches the executing role, which corrects r1 deviation D-2** — removed before your Owner return with absence verified. **No operating-system temporary directory for run-owned output**; set `TEMP`/`TMP`/`TMPDIR` inside the run directory where supported.
- **Publication:** **local Git only**, non-forced, with an **isolated `GIT_INDEX_FILE`** outside `.git/index`, an explicit changed-path inventory, and **the §7 fail-closed procedure applied to every Git command**. **Unset `GIT_INDEX_FILE` before any normal status check.** **No direct API or MCP publication.**
- **Preserve** local `HEAD` (`b0541a2…`), the local branch, the **normal index**, the single worktree, and every unrelated tracked, untracked and ignored file — including the untracked `.docs/reports/` tree and `.docs/state/streams/S14.yaml` present on disk. **Do not check out, restore, stash, reset, clean, clone or reconcile anything.**
- **Return route:** to **EP** with the verdict. **EP then makes the already-commissioned confirmation (`N102-ETW-PREREQ-01-REV-CONFIRM` r2) executable.** **The diagnostic does not bind on your return alone**, and **your report must not state or imply that the diagnostic is authorised.**
- **The publication incident D-5 is NOT part of this order.** It is a separate governance incident under independent assessment (`.docs/assignments/N102-PUBINC-01-AUD-01.md`). **Do not investigate it, do not attempt to corroborate or dispute it, and do not alter anything because of it** — beyond complying with §7, which is binding on its own terms.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`

