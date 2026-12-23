# EX execution report — `N102-ETW-PREREQ-01-EX` r4: bounded operational ETW re-evidence with the mandated authoritative elevated inventories (EC-2) and de-minimised disclosure (EC-7) — **OPERATIONAL ETW CAPABILITY: NOT DEMONSTRATED** (S51, `solo-ex-n102-etw-prereq-03`)

**Role:** EX · **Assignment:** `N102-ETW-PREREQ-01-EX` **r4** (subordinate to registered order `N102-DIAG-01`; register **38**, unchanged) · **Stream:** S51, entry `record_revision 14` · **Plan:** r35 (§§4.18, 4.19, 4.20.12, 4.23, 4.24 read) · **Handoff:** `HO-N102-ETW-PREREQ-01-EX` r4 · **Workspace alias:** `solo-ex-n102-etw-prereq-03` · **Run scratch:** `.temp/solo-ex-n102-etw-prereq-03/` · **Run-id:** `20261223142348` · **Session:** `S51-ETWPREREQ-01-20261223142348` · **Mode:** local-only, single pass, zero additional expenditure.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`

## 0. Disposition

**OPERATIONAL ETW CAPABILITY: NOT DEMONSTRATED.**

This is an **honest, non-retried, complete negative return**. The single Owner-approved operational start was **consumed exactly once**: the authorised session **started (exit 0)** and was **stopped (exit 0)** inside the bounds, and **both authoritative elevated inventories were produced and are published in full below** — but **the single stimulus was never launched**, so there is **no decoded `ProcessStart`/`ProcessStop` pair, no creation/exit correlation and no `ExitStatus = 7`**. The failing criterion is **EC-4 (NOT RUN)**; EC-2 is additionally **NOT MET** on per-session detail coverage (two pre-start and three post-stop listed sessions received no elevated detail read, and their provider lists are recorded **NOT EMITTED**).

**The cause is a defect in this run's own orchestration, not in the host or the authorised configuration, and it is stated in full at §9 and §21.** The non-elevated coordinator enforced a fixed **120-second** readiness window before launching the stimulus; the elevated helper's **mandatory per-session detail reads** (39 sessions, 1,105 provider blocks) took **longer** than that window, so the gate **failed closed before the start occurred**. The helper then performed its one `logman start` and, finding the stimulus-failure marker already present, stopped immediately (0.14 s later).

**No retry of any kind follows, and none is permitted.** The new Owner-approved start is now **CONSUMED (one)**. This report does **not** accept itself, does **not** discharge `COND-D`, does **not** authorise the N102 diagnostic, and produces **no** diagnostic evidence (§19).

## 1. Entry authority and framework validation

| Item | Observed | Verdict |
|---|---|---|
| Repository | `origin` = `https://github.com/provelopment/provelopment-foundation-solo.git` | matches dispatch |
| Live `seaop/communication` tip | **`67ee17e313d640f1abaca2c1167c543d5e61ca56`**, type `commit` | **= dispatch COMM pin and the approved publication parent** |
| Activation commit objects | tree **`233cbe19fc5a86c20e2630e54f34af944330373b`**, parent **`6cdc984906bc915665456f1a7c6aa205d4cc3e68`** | **both equal the dispatch-reported values** |
| `main` | `7b36b2495cc4f4132caf25705f8d8be5d03d2611` | = MAIN pin, untouched |
| Baseline / candidate | `cbfc2ffe1162bb8c079b7e5c1478e08b9f079975` / `1f33e5fc330a5cb8818425b3394a88c3036fbae3` | resolve; not materialised, not advanced |
| Local `HEAD` / branch | **`b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844`** on `seaop/communication` | = expected permanent local HEAD; not moved |
| Normal index SHA-256 | **`05bdcc992b8b83c10d96b35f5041ba69b9487d67edcda49f951f74cd734c37d5`**; **no** `.git/index.lock` | = expected |
| Worktrees | exactly **one** worktree | one; no second checkout; serial execution |
| Working tree | **5 tracked deletions** and **2 untracked paths** (`?? .docs/reports/`, `?? .docs/state/streams/S14.yaml`) | measured; **preserved unchanged** |
| Framework manifest | `0.9-pilot`, **32 entries**; **32/32 SHA-256 match on raw Git bytes at `67ee17e` AND 32/32 on physical disk bytes**; inventory exact (**31** `.seaop` files excluding `manifest.json` + `AGENTS.md` = 32) | consistent; **no framework change** |
| Report slot | `.docs/reports/S51/ex-n102-etw-prereq-03/execution-report.md` **absent** at `67ee17e` (`git cat-file -e` exit **128**) and **absent on disk** | available; used exclusively |
| Documentation source | all mandatory records read **byte-exactly from pinned `67ee17e` objects** into run scratch; the stale working tree (older `b0541a2`) was **not** relied on | correct per dispatch |
| `git --version` | `2.56.0.windows.3` | recorded |

**Manifest method.** Each declared path was extracted with `git cat-file blob 67ee17e:<path>` redirected byte-exactly to a run-owned file (never a text pipeline) and hashed; the same files were hashed on disk. A match proves neither authority nor readiness — only that the pinned pack applied is the pinned pack published.

## 2. Activation authority A–C — verified, not assumed

| # | Condition | Verified this session |
|---|---|---|
| **A** | S52 closure recorded and independently verified, its `G11` retirement complete | **ESTABLISHED.** State `record_revision 14` records the retirement consumed at `6cdc984…` (parent `c6f375e…`, tree `ff05f982…`, twelve deletions and one addition); plan §4.22 and §4.24.1 record it; every S51 record remains present at the tip. |
| **B** | Fresh Owner authority `D-ETW-R3-01` = **APPROVE**, recorded verbatim | **ESTABLISHED.** `.docs/decisions/N102-ETW-PREREQ-01-OWNER-DECISION.md` §2A records the Owner decision **verbatim** ("*APPROVE — one further bounded operational prerequisite ETW session … No diagnostic execution authority granted*"); no signature, name or date invented. |
| **C** | Separate EP execution authorisation on the next assignment revision | **ESTABLISHED.** Assignment **r4** and handoff **r4** are **AUTHORISED — EXECUTABLE NOW**; state `record_revision 14` is `status: authorised`, `actor: EX`, `workspace: solo-ex-n102-etw-prereq-03`; the r35 publication `67ee17e` is the tip I entered. |

**One start, no more.** The accounting is unchanged at entry: **ETW r1 start ZERO consumed**, **ETW r2 start ONE consumed**, and **ONE new Owner-approved start available on lawful activation of r4** (plan §4.24.6). This run **consumed that one start exactly once** (§8) and made **no retry**.

## 3. Actual model / provider observability — separated, nothing invented

| Aspect | Position |
|---|---|
| Declared route | `MODEL RECOMENDED: deepseek-v4.1-flash` — recorded verbatim |
| Actual serving model | **NOT observable from this session. Not claimed.** |
| Actual provider / catalogue / entitlement | **NOT observable. Not claimed.** |
| Silent fallback | **None observed, none inferred, none performed** |
| Paid processing | **ZERO** — no paid component, service, subscription or runner invoked |

## 4. Host, tool and configuration identity

| Property | Observed | Authorised value | Verdict |
|---|---|---|---|
| OS caption | `Microsoft Windows 11 Pro` | Windows 11 Pro | match |
| OS version / build | `10.0.26300`, build **26300** | build 26300 | match |
| Architecture | **AMD64** | AMD64 | match |
| Host name / machine identifier | **withheld from this record** (never printed) | withheld | withheld |
| Private root | the established permanent project root, shown only as `<run-scratch>` | same | not published |
| Integrity at entry | **Medium (`S-1-16-8192`)** — not elevated | record | recorded |
| UAC policy (read-only) | `EnableLUA=0x1`, `ConsentPromptBehaviorAdmin=0x5`, `PromptOnSecureDesktop=0x1` | context | recorded |

| Tool (capture/decode only) | Absolute path | Version | SHA-256 |
|---|---|---|---|
| `logman.exe` | `C:\Windows\System32\logman.exe` | **10.0.26100.1** (WinBuild.160101.0800) | `5376695E8ECDEB536B7CEDE4BA7D10CE6DFE07A51AA7C9651911D2C3CB66840D` |
| `tracerpt.exe` | `C:\Windows\System32\tracerpt.exe` | **10.0.26100.1** (WinBuild.160101.0800) | `60A675A74D7460F917B219AE1947BC78A3F941E0336BBE6B15B5A1DB243C736B` |

**Read-only inspection only** (never capture substitutes): `logman query -ets`, `logman query providers …`, `whoami /groups`, `reg query`, `Get-FileHash`, `Get-Item`, `Get-CimInstance`, `Get-Date`. No third-party software, instrumentation, ETW library, wrapper package or download was used; the only helper is a process-control harness that obtains the one authorised elevation, invokes `logman`, and writes outputs into run scratch.

**Provider metadata (read-only, first-party, this host):** `logman query providers Microsoft-Windows-Kernel-Process` → GUID `{22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716}`, keyword `0x0000000000000010 WINEVENT_KEYWORD_PROCESS`, and **exactly one level `0x04 win:Informational`**.

**Operative configuration, quoted verbatim (as invoked):**

```
logman start S51-ETWPREREQ-01-20261223142348 -p Microsoft-Windows-Kernel-Process 0x10 win:Informational -o "<run-scratch>\etw\n102prereq.etl" -f bincirc -max 32 -ets
```

Provider `Microsoft-Windows-Kernel-Process` · keyword mask **`0x10` only** · level token **`win:Informational`** (explicit token, numeric `0x04`) · the events the level enables are **1 (ProcessStart)** and **2 (ProcessStop)** — **no event-ID filter is claimed**, because the command implements none; the observed event population is reported at §15 · format `-f bincirc` · bound `-max 32` (32 MB circular) · `-ets` (session-based; no data collector set created or persisted).

## 5. Non-elevated residue context BEFORE (context only — NOT the authoritative inventory)

`logman query -ets`, **non-elevated**, `2026-12-23T14:23:48.9709749+08:00`, exit **0** — verbatim output:

~~~text
Data Collector Set                      Type                          Status
-------------------------------------------------------------------------------
The command completed successfully.
~~~

The non-elevated view is **filtered** and returns only the header; it is **recorded as context only and is not presented as the authoritative inventory**. The authoritative pre-start inventory is §6, produced inside the single elevation. Corroborating this, a **non-elevated per-session detail read** attempted as inspection during evidence collection returned `Error: Access is denied. Try running this command as an administrator.` — which is why both inventory forms were taken elevated.

## 6. AUTHORITATIVE ELEVATED PRE-START INVENTORY (step 0a) — published IN FULL, both forms

Produced **inside the single elevation** by the elevated helper. All-sessions read at `2026-12-23T14:23:55.3098448+08:00` (recorded start of the read), exit **0**; per-session detail reads followed for every listed session, each exit **0** (per-read timestamps and exits are in the run record retained to run close and reported in the Owner return). **Both forms together are the one authoritative inventory** (assignment r4 §5/§6, plan §4.24.3). Fields outside the approved publishable scope — `Root Path`, buffer counters, segment and schedule settings — are **omitted** per §6.1; nothing excluded is printed and labelled.

### 6.1 Form 1 — complete elevated `logman query -ets` (all sessions, verbatim)

~~~text

Data Collector Set                      Type                          Status
-------------------------------------------------------------------------------
Circular Kernel Context Logger          Trace                         Running 
Eventlog-Security                       Trace                         Running 
BioEnrollment                           Trace                         Running 
CimFSUnionFS-Filter                     Trace                         Running 
DiagLog                                 Trace                         Running 
Diagtrack-Listener                      Trace                         Running 
EventLog-Application                    Trace                         Running 
EventLog-System                         Trace                         Running 
FaceCredProv                            Trace                         Running 
FilterMgr-Logger                        Trace                         Running 
iclsClient                              Trace                         Running 
iclsProxy                               Trace                         Running 
Intel-Gfx-Driver                        Trace                         Running 
LwtNetLog                               Trace                         Running 
Microsoft-Windows-Rdp-Graphics-RdpIdd-Trace Trace                         Running 
NetCore                                 Trace                         Running 
NtfsLog                                 Trace                         Running 
PlatformLicenseManagerService           Trace                         Running 
RadioMgr                                Trace                         Running 
ReFSLog                                 Trace                         Running 
UBPM                                    Trace                         Running 
WdiContextLog                           Trace                         Running 
WiFiDriverIHVSession                    Trace                         Running 
WiFiSession                             Trace                         Running 
EndpointProtectionService2SentrySdk_Secure_ETW Trace                         Running 
SleepStudyTraceSession                  Trace                         Running 
CldFltLog                               Trace                         Running 
Windows-Compat-Inventory-InstallMon     Trace                         Running 
PMService                               Trace                         Running 
intel.collector.lbr                     Trace                         Running 
NVIDIA-NVTOPPS-NOCAT                    Trace                         Running 
NVIDIA-NVTOPPS-FILTER                   Trace                         Running 
NVIDIA-NVTOPPS-NOCAT-SDK                Trace                         Running 
pm2_igs                                 Trace                         Running 
ScreenOnPowerStudyTraceSession          Trace                         Running 
SHS-12162026-074721-7-1ff               Trace                         Running 
8696EAC4-1288-4288-A4EE-49EE431B0AD9    Trace                         Running 
WINNETESP                               Trace                         Running 
UpdateSessionOrchestration              Trace                         Running 
MoUxCoreWorker                          Trace                         Running 
WinDiag-Realtime-Session                Trace                         Running 

The command completed successfully.
~~~

**41** trace sessions were listed, all `Type: Trace`, all `Status: Running`.

### 6.2 Form 2 — elevated per-session detail and provider lists (verbatim extracted fields)

For every listed session the elevated detail output was read. The table publishes each session's **name, status, type and provider list** (provider name, GUID, level, `KeywordsAny` verbatim). Where the elevated detail output contained **no `Provider:` section**, the entry reads **NOT EMITTED** — no assertion is substituted. Two listed sessions (names exceeding the all-sessions column width) received **no detail read at all**; they are appended with an explicit **NOT EMITTED** reason. See §21 L-1.

| # | Session | Status | Type | Provider (name) | Provider GUID | Level | KeywordsAny |
|---|---|---|---|---|---|---|---|
| 1 | Circular Kernel Context Logger | Running | Trace | Circular Kernel Session Provider | {54DEA73A-ED1F-42A4-AF71-3E63D056F174} | 0 | 0x2065 (process,img,dpc,isr,hf) |
| 2 | Eventlog-Security | Running | Trace | NOT EMITTED (no Provider section in the elevated detail output) | - | - | - |
| 3 | BioEnrollment | Running | Trace | {A55D5A23-1A5B-580A-2BE5-D7188F43FAE1} | {A55D5A23-1A5B-580A-2BE5-D7188F43FAE1} | 255 | 0xffffffffffffffff |
| | (same session) | | | {4B8B1947-AE4D-54E2-826A-1AEE78EF05B2} | {4B8B1947-AE4D-54E2-826A-1AEE78EF05B2} | 255 | 0xffffffffffffffff |
| 4 | CimFSUnionFS-Filter | Running | Trace | {68D6FFD0-365A-579D-6D26-76B2A0AF1DDC} | {68D6FFD0-365A-579D-6D26-76B2A0AF1DDC} | 3 | 0xffffffff |
| | (same session) | | | {772FF917-30CF-50BD-D471-55A093EA8CF8} | {772FF917-30CF-50BD-D471-55A093EA8CF8} | 3 | 0xffffffff |
| 5 | DiagLog | Running | Trace | Microsoft-Windows-Kernel-AppCompat | {16A1ADC1-9B7F-4CD9-94B3-D8296AB1B130} | 255 | 0x8 (RegWrpAccessDenied) |
| | (same session) | | | Microsoft-Windows-Application-Experience | {EEF54E71-0661-422D-9A98-82FD4940B820} | 255 | 0x100 (WDI) |
| | (same session) | | | Microsoft-Windows-Kernel-PnP | {9C205A39-1250-487D-ABD7-E831C6290539} | 4 (win:Informational) | 0x48000 (DeviceStart,DeviceEject) |
| | (same session) | | | Microsoft-Windows-Diagnostics-Performance | {CFC18EC0-96B1-4EBA-961B-622CAEE05B0A} | 4 (win:Informational) | 0xa00000 (BootLoopback,ResolverLoopback) |
| | (same session) | | | Microsoft-Windows-Kernel-WDI | {2FF3E6B7-CB90-4700-9621-443F389734ED} | 255 | 0x200000000 (diag) |
| | (same session) | | | Microsoft-Windows-UAC-FileVirtualization | {C02AFC2B-E24E-4449-AD76-BCC2C2575EAD} | 255 | 0xffffffffffffffff (Microsoft-Windows-UAC-FileVirtualization/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-WHEA | {7B563579-53C8-44E7-8236-0F87B9FE6594} | 255 | 0x800 (WheaError) |
| | (same session) | | | Microsoft-Windows-Build-RegDll | {D39B6336-CFCB-483B-8C76-7C3E7D02BCB8} | 255 | 0xffffffffffffffff (Microsoft-Windows-Regsvr32/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-DesktopWindowManager-Diag | {31F60101-3703-48EA-8143-451F8DE779D2} | 4 | 0x2000000 |
| | (same session) | | | Microsoft-Windows-Diagnosis-DPS | {6BBA3851-2C7E-4DEA-8F54-31E5AFD029E3} | 255 | 0x1202000000 (scenario,notification,0x2000000) |
| | (same session) | | | Microsoft-Windows-Wininit | {206F6DEA-D3C5-4D10-BC72-989F03C8B84B} | 4 (win:Informational) | 0x20000 (PerfDiagnostics) |
| | (same session) | | | Microsoft-Windows-Kernel-BootDiagnostics | {96AC7637-5950-4A30-B8F7-E07E8E5734C1} | 4 (win:Informational) | 0xffffffffffffffff (win:ResponseTime,Microsoft-Windows-Kernel-BootDiagnostics/Diagnostic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-WER-Diag | {AD8AA069-A01B-40A0-BA40-948D1D8DEDC5} | 255 | 0xffffffffffffffff (win:WDIDiag,Microsoft-Windows-WER-Diag/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {E9F2D03A-747C-41C2-BB9A-02C62B6D5FCB} | {E9F2D03A-747C-41C2-BB9A-02C62B6D5FCB} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-DxgKrnl | {802EC45A-1E99-4B83-9920-87C98277BA9D} | 255 | 0x2030000 (DxgKrnl,DxgKrnl_WDI,MixedReality) |
| | (same session) | | | Microsoft-Windows-Program-Compatibility-Assistant | {4CB314DF-C11F-47D7-9C04-65FB0051561B} | 255 | 0xffffffffffffffff (WDI,ms:ReservedKeyword44,ms:Telemetry,ms:Measures,ms:CriticalData,Microsoft-Windows-Program-Compatibility-Assistant/Analytic,Microsoft-Windows-Application-Experience/Program-Compatibility-Assistant,Microsoft-Windows-Application-Experience/Program-Compatibility-Assistant/Analytic,Microsoft-Windows-Program-Compatibility-Assistant/CompatAfterUpgrade,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| | (same session) | | | Microsoft-Windows-AppXDeployment-Server | {3F471139-ACB7-4A01-B7A7-FF5DA4BA2D43} | 255 | 0xffffffffffffffff (APPXDEPLOYMENTSERVER_KEYWORD,VISUALELEMENTS_EXTENSION_KEYWORD,OSIM_KEYWORD,STATE_DEH_KEYWORD,AUTOPLAY_DEH_KEYWORD,COLLECTOREXTENSION_DEH_KEYWORD,PACKAGED_COM_DEH_KEYWORD,FILETYPE_DEH_KEYWORD,TRUST_DEH_KEYWORD,LICENSING_DEH_KEYWORD,DATAPACKAGEHOST_DEH_KEYWORD,CERTIFICATES_DEH_KEYWORD,APPX_BASE_DEH_KEYWORD,PROTOCOL_DEH_KEYWORD,MOCOM_HELPER_KEYWORD,RUNTIME_DEH_KEYWORD,BACKGROUND_TASKS_DEH_KEYWORD,DOWNLOAD_DEH_KEYWORD,APPXDEPLOYMENTSERVER_PERF_KEYWORD,MRT_DEH_KEYWORD,DSM_DEH_KEYWORD,APPMODEL_RUNTIME_DMR_KEYWORD,RESTRICTED_LAUNCH_DEH_KEYWORD,DEVICEACCESS_DEH_KEYWORD,INDEXEDDB_DEH_KEYWORD,MSAC_SIGNOUT_DEH_KEYWORD,SEARCHINDEXER_EXTENSION_KEYWORD,APPSYNC_DEH_KEYWORD,APPLYDATA_DEH_KEYWORD,ALARM_DEH_KEYWORD,GEOLOCATION_DEH_KEYWORD,PREINSTALLED_CONFIG_TASK_DEH_KEYWORD,UPDATE_MIGRATION_TASK_DEH_KEYWORD,WEB_ACCOUNT_PROVIDER_DEH_KEYWORD,APPSERVICE_DEH_KEYWORD,USERDATAACCESS_EXTENSION_KEYWORD,DIALPROTOCOL_DEH_KEYWORD,COMMUNICATION_BLOCKING_APP_DEH_KEYWORD,PHONECALLORIGIN_DEH_KEYWORD,WMIPROVIDER_EXTENSION_KEYWORD,LXP_DEH_KEYWORD,SERVER_EXTENSION_KEYWORD,ms:ReservedKeyword44,ms:Telemetry,ms:Measures,ms:CriticalData,win:ResponseTime,Microsoft-Windows-AppXDeploymentServer/Diagnostic,Microsoft-Windows-AppXDeploymentServer/Operational,Microsoft-Windows-AppXDeploymentServer/Debug,Microsoft-Windows-AppXDeploymentServer/Restricted,0x80,0x4000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 4 (win:Informational) | 0x3 (po:Scenario,po:Simple) |
| | (same session) | | | Microsoft-Windows-WinINet-Pca | {4860EA43-3F05-5FB8-20CE-7BA346A44747} | 4 (win:Informational) | 0x2000000 (WDI) |
| | (same session) | | | {E5B30460-9853-44E1-BCC4-D385E9058FDF} | {E5B30460-9853-44E1-BCC4-D385E9058FDF} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-ReadyBoost | {E6307A09-292C-497E-AAD6-498F68E2B619} | 4 (win:Informational) | 0x2000 (ReadyBoot) |
| | (same session) | | | Microsoft-Windows-ApplicationExperienceInfrastructure | {5EC13D8E-4B3F-422E-A7E7-3121A1D90C7A} | 255 | 0xffffffffffffffff (Application,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 4 (win:Informational) | 0x20000 (PerfDiagnostics) |
| | (same session) | | | Microsoft-Windows-COM | {D4263C98-310C-4D97-BA39-B55354F08584} | 255 | 0xffffffffffffffff (COM_CLASSNOTREG_ERROR,Microsoft-Windows-COM/Analytic,0x1,0x2,0x4,0x8,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-UAC | {E7558269-3FA5-46ED-9F4D-3C6E282DDE55} | 255 | 0xffffffffffffffff (Microsoft-Windows-UAC/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Video-For-Windows | {712ABB2D-D806-4B42-9682-26DA01D8B307} | 255 | 0xffffffffffffffff (Application,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Shell-Core | {30336ED4-E327-447C-9DE0-51B652C86108} | 4 (win:Informational) | 0x2000000 (WDI) |
| | (same session) | | | Microsoft-Windows-User-Loader | {B059B83F-D946-4B13-87CA-4292839DC2F2} | 255 | 0xffffffffffffffff (USER_LOADER_KEYWORD_DEPRECATED_DLL,USER_LOADER_FATAL_CALLBACK_EXCEPTION,USER_LOADER_KEYWORD_LOAD_FAILURE,USER_LOADER_LAUNCH_16BIT_APP,USER_LOADER_KEYWORD_COMPONENT_ON_DEMAND,USER_LOADER_KEYWORD_LOAD_FATAL_ERROR,Application,Microsoft-Windows-User-Loader/Operational,Microsoft-Windows-User-Loader/Analytic,0x1,0x2,0x4,0x8,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000) |
| 6 | Diagtrack-Listener | Running | Trace | {08B15CE7-C9FF-5E64-0D16-66589573C50F} | {08B15CE7-C9FF-5E64-0D16-66589573C50F} | 255 | 0xe00000000000 |
| | (same session) | | | {B99CDB5A-039C-5046-E672-1A0DE0A40211} | {B99CDB5A-039C-5046-E672-1A0DE0A40211} | 255 | 0x800000000000 |
| | (same session) | | | {B55277C9-CA4F-5F9F-8472-7DF602155040} | {B55277C9-CA4F-5F9F-8472-7DF602155040} | 255 | 0x800000000000 |
| | (same session) | | | {6F697AEA-5499-5C54-AE6E-E1489D0A252F} | {6F697AEA-5499-5C54-AE6E-E1489D0A252F} | 255 | 0x800000000000 |
| | (same session) | | | {6C28C7E5-331B-4437-9C69-5352A2F7F296} | {6C28C7E5-331B-4437-9C69-5352A2F7F296} | 255 | 0x400000000000 |
| | (same session) | | | {D72A5DF2-1372-45E2-A080-C81221D484D0} | {D72A5DF2-1372-45E2-A080-C81221D484D0} | 255 | 0x800000000000 |
| | (same session) | | | {9CAC2D9B-E081-4AB7-8C3E-30D117BCEF93} | {9CAC2D9B-E081-4AB7-8C3E-30D117BCEF93} | 255 | 0x1 |
| | (same session) | | | {8EFF71C4-CB3E-5664-86BF-7E15BD6F9FA4} | {8EFF71C4-CB3E-5664-86BF-7E15BD6F9FA4} | 255 | 0x1 |
| | (same session) | | | {754DE735-CCD5-46B2-8D0B-FCA8AC52C3DE} | {754DE735-CCD5-46B2-8D0B-FCA8AC52C3DE} | 255 | 0x800000000000 |
| | (same session) | | | {206BA7A1-88E8-4ABB-B6B8-28937E82C72B} | {206BA7A1-88E8-4ABB-B6B8-28937E82C72B} | 255 | 0x1 |
| | (same session) | | | {05C32102-40E0-4B2B-B778-E5FD577C472B} | {05C32102-40E0-4B2B-B778-E5FD577C472B} | 255 | 0x800000000000 |
| | (same session) | | | {FF91E668-F7BE-577E-14A3-44D801CCCFA0} | {FF91E668-F7BE-577E-14A3-44D801CCCFA0} | 255 | 0x800000000000 |
| | (same session) | | | {4334A9FF-B1B9-534B-1F0D-EA0F1A272A28} | {4334A9FF-B1B9-534B-1F0D-EA0F1A272A28} | 255 | 0x800000000000 |
| | (same session) | | | {339F227C-579C-4259-860C-F810655E6466} | {339F227C-579C-4259-860C-F810655E6466} | 255 | 0x400000000000 |
| | (same session) | | | {887A5AE9-91CD-43A1-9126-48CF71D0529A} | {887A5AE9-91CD-43A1-9126-48CF71D0529A} | 255 | 0xe00000000000 |
| | (same session) | | | {E00465DE-86B7-5EF4-7A62-A6EED76AB1BA} | {E00465DE-86B7-5EF4-7A62-A6EED76AB1BA} | 255 | 0x800000000000 |
| | (same session) | | | {7A55858E-4B38-456D-B418-093C86D92E87} | {7A55858E-4B38-456D-B418-093C86D92E87} | 255 | 0x800000000000 |
| | (same session) | | | {7005B728-04A6-4FA4-B213-8FAAB88F877B} | {7005B728-04A6-4FA4-B213-8FAAB88F877B} | 255 | 0x800000000000 |
| | (same session) | | | {6D925246-8771-5BA9-515D-62B322D5F992} | {6D925246-8771-5BA9-515D-62B322D5F992} | 255 | 0x800000000000 |
| | (same session) | | | {5BD34119-2EDE-4BAC-9206-4D9391ED8140} | {5BD34119-2EDE-4BAC-9206-4D9391ED8140} | 255 | 0x800000000000 |
| | (same session) | | | {E34441D9-5BCF-4958-B787-3BF824F362D7} | {E34441D9-5BCF-4958-B787-3BF824F362D7} | 255 | 0x800000000000 |
| | (same session) | | | {5FC48AED-2EB8-4CD4-9C87-54700C4B7B26} | {5FC48AED-2EB8-4CD4-9C87-54700C4B7B26} | 255 | 0x800000000000 |
| | (same session) | | | {8BE48F34-1F58-4180-8C12-DBE6E6E71A81} | {8BE48F34-1F58-4180-8C12-DBE6E6E71A81} | 255 | 0x800000000000 |
| | (same session) | | | {7426391C-7342-424B-A143-B18F386D5EC2} | {7426391C-7342-424B-A143-B18F386D5EC2} | 255 | 0x800000000000 |
| | (same session) | | | {59DD67CC-7CE1-52F8-CF74-FE8A257A2B6B} | {59DD67CC-7CE1-52F8-CF74-FE8A257A2B6B} | 255 | 0xc00000000000 |
| | (same session) | | | {4263C286-3C4F-56C8-3FE2-CC0331449B53} | {4263C286-3C4F-56C8-3FE2-CC0331449B53} | 255 | 0x800000000000 |
| | (same session) | | | {F808933E-BDFC-4E49-8DC9-0373474D72BD} | {F808933E-BDFC-4E49-8DC9-0373474D72BD} | 255 | 0x800000000000 |
| | (same session) | | | {3A82F218-FCC2-4183-AFE9-A0FEBC4416EE} | {3A82F218-FCC2-4183-AFE9-A0FEBC4416EE} | 255 | 0xe00000000000 |
| | (same session) | | | {C8BDE9FF-F31F-59DC-6C27-CA37C516ADA5} | {C8BDE9FF-F31F-59DC-6C27-CA37C516ADA5} | 255 | 0xe00000000000 |
| | (same session) | | | {F4A7D46E-4720-49DF-BA75-6E11BDBBC08F} | {F4A7D46E-4720-49DF-BA75-6E11BDBBC08F} | 255 | 0x800000000000 |
| | (same session) | | | {8255D46F-2881-4753-8567-0D19628F88E4} | {8255D46F-2881-4753-8567-0D19628F88E4} | 255 | 0x800000000000 |
| | (same session) | | | {487D6E37-1B9D-46D3-A8FD-54CE8BDF8A53} | {487D6E37-1B9D-46D3-A8FD-54CE8BDF8A53} | 255 | 0x800000000000 |
| | (same session) | | | {C6998471-62CD-424D-A9A3-FE4C1FA378A4} | {C6998471-62CD-424D-A9A3-FE4C1FA378A4} | 255 | 0xe00000000000 |
| | (same session) | | | {FE6BF393-E8B6-4246-A3CD-C92ECC085080} | {FE6BF393-E8B6-4246-A3CD-C92ECC085080} | 255 | 0x800000000000 |
| | (same session) | | | {EC4BA041-1DFE-5F76-EF6D-0251DA19D178} | {EC4BA041-1DFE-5F76-EF6D-0251DA19D178} | 255 | 0x400000000000 |
| | (same session) | | | {AC7009A2-C62E-471E-AE10-DA51E87873B3} | {AC7009A2-C62E-471E-AE10-DA51E87873B3} | 255 | 0x800000000000 |
| | (same session) | | | {84C9AA7C-C770-41E6-8ADA-D3134CF17916} | {84C9AA7C-C770-41E6-8ADA-D3134CF17916} | 255 | 0x1 |
| | (same session) | | | {7250C429-2011-47A6-9959-1A7CAB999A4D} | {7250C429-2011-47A6-9959-1A7CAB999A4D} | 255 | 0x800000000000 |
| | (same session) | | | {1080C429-2011-47A6-9959-1A7CAB999A84} | {1080C429-2011-47A6-9959-1A7CAB999A84} | 255 | 0x800000000000 |
| | (same session) | | | {EDBC22A4-0F18-55DB-8A56-1F727DBAF8BA} | {EDBC22A4-0F18-55DB-8A56-1F727DBAF8BA} | 255 | 0x800000000000 |
| | (same session) | | | {C7AE4158-6E47-553E-7B24-66D9EF470842} | {C7AE4158-6E47-553E-7B24-66D9EF470842} | 255 | 0x800000000000 |
| | (same session) | | | {AC279D34-9527-4F16-81E7-E87DD94F8E71} | {AC279D34-9527-4F16-81E7-E87DD94F8E71} | 255 | 0x800000000000 |
| | (same session) | | | {6D357DBE-57A2-5317-7970-19192E402AE6} | {6D357DBE-57A2-5317-7970-19192E402AE6} | 255 | 0x800000000000 |
| | (same session) | | | {29E24D06-9F27-4503-85C7-ACAA2F07E277} | {29E24D06-9F27-4503-85C7-ACAA2F07E277} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Store | {9C2A37F3-E5FD-5CAE-BCD1-43DAFEEE1FF0} | 255 | 0x800000000000 |
| | (same session) | | | {099EED30-EF6B-4E21-A651-7FB5B1412CE2} | {099EED30-EF6B-4E21-A651-7FB5B1412CE2} | 255 | 0x800000000000 |
| | (same session) | | | {04E7BAD5-F665-4F6E-9678-80646A3201AD} | {04E7BAD5-F665-4F6E-9678-80646A3201AD} | 255 | 0x800000000000 |
| | (same session) | | | {6F93ACD0-1C1C-5637-8860-E38DC9DD1E69} | {6F93ACD0-1C1C-5637-8860-E38DC9DD1E69} | 255 | 0xe00000000000 |
| | (same session) | | | {C409A890-86DA-5BCD-5100-63BA56E5103A} | {C409A890-86DA-5BCD-5100-63BA56E5103A} | 255 | 0x800000000000 |
| | (same session) | | | {BE67D3C2-D95C-56E8-FE52-ED51AE2B0BE2} | {BE67D3C2-D95C-56E8-FE52-ED51AE2B0BE2} | 255 | 0x800000000000 |
| | (same session) | | | {A248B46E-4AC2-427F-A8CA-AE048AF50ED0} | {A248B46E-4AC2-427F-A8CA-AE048AF50ED0} | 255 | 0x800000000000 |
| | (same session) | | | {60CC50B5-BD55-4C29-8EC0-105BA0E60F97} | {60CC50B5-BD55-4C29-8EC0-105BA0E60F97} | 255 | 0x1 |
| | (same session) | | | {271443AA-A661-5688-9CAD-C079D9D09425} | {271443AA-A661-5688-9CAD-C079D9D09425} | 255 | 0x800000000000 |
| | (same session) | | | {03D4C679-9C25-551A-D704-C444051B9B18} | {03D4C679-9C25-551A-D704-C444051B9B18} | 255 | 0x800000000000 |
| | (same session) | | | {B66B577F-AE49-5CCF-D2D7-8EB96BFD440C} | {B66B577F-AE49-5CCF-D2D7-8EB96BFD440C} | 255 | 0xe00000000000 |
| | (same session) | | | {EC330296-D0FC-47F4-92D0-8EEF37131FBB} | {EC330296-D0FC-47F4-92D0-8EEF37131FBB} | 255 | 0x800000000000 |
| | (same session) | | | {2A3F371B-4465-5A29-36C3-A923479873E3} | {2A3F371B-4465-5A29-36C3-A923479873E3} | 255 | 0x800000000000 |
| | (same session) | | | {025D2741-697B-5E0E-7E77-9A36140251F7} | {025D2741-697B-5E0E-7E77-9A36140251F7} | 255 | 0xc00000000000 |
| | (same session) | | | {333554E9-6E24-499E-B526-D6A2A8D6AEC5} | {333554E9-6E24-499E-B526-D6A2A8D6AEC5} | 255 | 0xe00000000000 |
| | (same session) | | | {F59CBD50-D35F-5F97-EBFA-8F00F4B2C0D3} | {F59CBD50-D35F-5F97-EBFA-8F00F4B2C0D3} | 255 | 0x800000000000 |
| | (same session) | | | {E69602DB-A505-4CFD-A853-81B3A6C98168} | {E69602DB-A505-4CFD-A853-81B3A6C98168} | 255 | 0x800000000000 |
| | (same session) | | | {836D9D37-46C1-41BE-A956-09B88F964468} | {836D9D37-46C1-41BE-A956-09B88F964468} | 255 | 0x800000000000 |
| | (same session) | | | {3EB30880-CC91-5EB0-24A0-50A6A52315FC} | {3EB30880-CC91-5EB0-24A0-50A6A52315FC} | 255 | 0x800000000000 |
| | (same session) | | | {3A26B1FF-7484-7484-7484-15261F42614D} | {3A26B1FF-7484-7484-7484-15261F42614D} | 255 | 0x800000000000 |
| | (same session) | | | {72CFBAE6-8554-5F68-65EC-1C67466EE38A} | {72CFBAE6-8554-5F68-65EC-1C67466EE38A} | 255 | 0x800000000000 |
| | (same session) | | | {39C84785-FE74-4601-9E68-408A7EFAB941} | {39C84785-FE74-4601-9E68-408A7EFAB941} | 255 | 0x800000000000 |
| | (same session) | | | {1E76A7F0-2ACD-5F39-DBBF-C3EB7793BF64} | {1E76A7F0-2ACD-5F39-DBBF-C3EB7793BF64} | 255 | 0xffffffffffffffff |
| | (same session) | | | {D0E0BD47-9AF0-445E-B368-D83796596621} | {D0E0BD47-9AF0-445E-B368-D83796596621} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Kernel-Process | {22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716} | 4 (win:Informational) | 0x800 (WINEVENT_KEYWORD_ENABLE_PROCESS_TRACING_CALLBACKS) |
| | (same session) | | | {17C36CF4-AFFE-416F-9D44-194E852E1E57} | {17C36CF4-AFFE-416F-9D44-194E852E1E57} | 255 | 0x800000000000 |
| | (same session) | | | {F66FBC67-878A-55EC-6076-60045EB497D7} | {F66FBC67-878A-55EC-6076-60045EB497D7} | 255 | 0x800000000000 |
| | (same session) | | | {F13CD440-A9B2-4D51-8B09-62DC6AD60194} | {F13CD440-A9B2-4D51-8B09-62DC6AD60194} | 255 | 0x800000000000 |
| | (same session) | | | {99EB7B56-F3C6-558C-B9F6-09A33ABB4C83} | {99EB7B56-F3C6-558C-B9F6-09A33ABB4C83} | 255 | 0x800000000000 |
| | (same session) | | | {73AC0429-F834-4D3A-2011-724FAE5B8641} | {73AC0429-F834-4D3A-2011-724FAE5B8641} | 255 | 0x800000000000 |
| | (same session) | | | {724A3824-7387-449A-825E-B135F2CA4C57} | {724A3824-7387-449A-825E-B135F2CA4C57} | 255 | 0x800000000000 |
| | (same session) | | | {6BF6822C-AC65-44BC-AECE-7131F4B215D6} | {6BF6822C-AC65-44BC-AECE-7131F4B215D6} | 255 | 0x800000000000 |
| | (same session) | | | {2E74FF65-BBDA-5E80-4C0A-BD8320D4223B} | {2E74FF65-BBDA-5E80-4C0A-BD8320D4223B} | 255 | 0x800000000000 |
| | (same session) | | | {2216B6DE-B82C-56A0-5760-0CE1B6322C13} | {2216B6DE-B82C-56A0-5760-0CE1B6322C13} | 255 | 0x800000000000 |
| | (same session) | | | {18D6CBEB-1E21-500A-27E2-8BA2BEAC7C00} | {18D6CBEB-1E21-500A-27E2-8BA2BEAC7C00} | 255 | 0x400000000000 |
| | (same session) | | | {FB3CD94D-95EF-5A73-B35C-6C78451095EF} | {FB3CD94D-95EF-5A73-B35C-6C78451095EF} | 255 | 0x800000000000 |
| | (same session) | | | {DBFFFD42-1980-5446-4A29-43079C95EC01} | {DBFFFD42-1980-5446-4A29-43079C95EC01} | 255 | 0x800000000000 |
| | (same session) | | | {B45AD090-EA0A-42FD-891B-8310C74E385C} | {B45AD090-EA0A-42FD-891B-8310C74E385C} | 255 | 0x800000000000 |
| | (same session) | | | {7AF898D7-7E0E-518D-5F96-B1E79239484C} | {7AF898D7-7E0E-518D-5F96-B1E79239484C} | 255 | 0x800000000000 |
| | (same session) | | | {47671FFB-F312-4F6A-AC77-77D551EA7549} | {47671FFB-F312-4F6A-AC77-77D551EA7549} | 255 | 0x800000000000 |
| | (same session) | | | {160F0649-EFDE-47B7-832F-05ED000FC453} | {160F0649-EFDE-47B7-832F-05ED000FC453} | 255 | 0x800000000000 |
| | (same session) | | | {CB4A6BD7-7420-475A-AFFF-7EE00DEA81E5} | {CB4A6BD7-7420-475A-AFFF-7EE00DEA81E5} | 255 | 0x800000000000 |
| | (same session) | | | {CAE82C8B-0097-4C53-9D72-F56D14C1284F} | {CAE82C8B-0097-4C53-9D72-F56D14C1284F} | 255 | 0x800000000000 |
| | (same session) | | | {9EFCB348-D13C-4B3A-8AB1-869AAB424C34} | {9EFCB348-D13C-4B3A-8AB1-869AAB424C34} | 255 | 0x800000000000 |
| | (same session) | | | {23B76A75-CE4F-56EF-F903-C3A2D6AE3F6B} | {23B76A75-CE4F-56EF-F903-C3A2D6AE3F6B} | 255 | 0x800000000000 |
| | (same session) | | | {17BC862C-6DB8-49A7-945D-9F101535416F} | {17BC862C-6DB8-49A7-945D-9F101535416F} | 255 | 0x800000000000 |
| | (same session) | | | {EF13FD42-546B-44EB-983E-96A2679071FF} | {EF13FD42-546B-44EB-983E-96A2679071FF} | 255 | 0x800000000000 |
| | (same session) | | | {CC79CF77-70D9-4082-9B52-23F3A3E92FE4} | {CC79CF77-70D9-4082-9B52-23F3A3E92FE4} | 255 | 0x400000000000 |
| | (same session) | | | {948FFA53-821A-5FB0-0D72-0054D2E10885} | {948FFA53-821A-5FB0-0D72-0054D2E10885} | 255 | 0x800000000000 |
| | (same session) | | | {D078F0D3-CB50-57B6-6A43-D4E27E144F0B} | {D078F0D3-CB50-57B6-6A43-D4E27E144F0B} | 255 | 0x800000000000 |
| | (same session) | | | {44492B72-A8E2-4F20-B0AE-F1D437657C92} | {44492B72-A8E2-4F20-B0AE-F1D437657C92} | 255 | 0x400000000000 |
| | (same session) | | | {290437A7-8178-4F08-A567-583CED6A1D8A} | {290437A7-8178-4F08-A567-583CED6A1D8A} | 255 | 0x800000000000 |
| | (same session) | | | {1F3720B0-33AF-40D1-8514-7CE08DA55484} | {1F3720B0-33AF-40D1-8514-7CE08DA55484} | 255 | 0x800000000000 |
| | (same session) | | | {28DCC28B-3E31-527B-EFD6-B4CC4D73D158} | {28DCC28B-3E31-527B-EFD6-B4CC4D73D158} | 255 | 0xe00000000000 |
| | (same session) | | | {28DCC28B-3E31-527B-EFD6-B4CC4D73D157} | {28DCC28B-3E31-527B-EFD6-B4CC4D73D157} | 255 | 0xe00000000000 |
| | (same session) | | | {FBDC4594-A4A9-5F04-AF86-7BD18A7938B9} | {FBDC4594-A4A9-5F04-AF86-7BD18A7938B9} | 255 | 0x1 |
| | (same session) | | | {D4A9C1EA-F3E3-5D14-8028-079B119CDDA7} | {D4A9C1EA-F3E3-5D14-8028-079B119CDDA7} | 255 | 0x800000000000 |
| | (same session) | | | {3D6120A6-0986-51C4-213A-E2975903051D} | {3D6120A6-0986-51C4-213A-E2975903051D} | 255 | 0x400000000000 |
| | (same session) | | | {2239A361-72F6-42F7-BDEA-4071F3725C22} | {2239A361-72F6-42F7-BDEA-4071F3725C22} | 255 | 0xe00000000000 |
| | (same session) | | | {D0034F5E-3686-5A74-DC48-5A22DD4F3D5B} | {D0034F5E-3686-5A74-DC48-5A22DD4F3D5B} | 255 | 0x800000000000 |
| | (same session) | | | {B69CF1C4-DDBA-4E55-8B40-4A23EC8CCC97} | {B69CF1C4-DDBA-4E55-8B40-4A23EC8CCC97} | 255 | 0x800000000000 |
| | (same session) | | | {81FD9AA4-34B7-5415-4E8C-FC7484D4DA55} | {81FD9AA4-34B7-5415-4E8C-FC7484D4DA55} | 255 | 0x400000000000 |
| | (same session) | | | {61D5C496-C69B-5B72-DE0A-29248A17CACE} | {61D5C496-C69B-5B72-DE0A-29248A17CACE} | 255 | 0x800000000000 |
| | (same session) | | | {2B1488D0-4158-4F7B-B43A-7A0725E370D9} | {2B1488D0-4158-4F7B-B43A-7A0725E370D9} | 255 | 0x800000000000 |
| | (same session) | | | {A23BD382-12AB-4F02-A0D7-273153F8B65A} | {A23BD382-12AB-4F02-A0D7-273153F8B65A} | 255 | 0x800000000000 |
| | (same session) | | | {3494CF41-B0CD-5B73-3F0F-0A9529A68869} | {3494CF41-B0CD-5B73-3F0F-0A9529A68869} | 255 | 0x800000000000 |
| | (same session) | | | {1491F89F-C57D-4135-8E05-76F0F68124A8} | {1491F89F-C57D-4135-8E05-76F0F68124A8} | 255 | 0x400000000000 |
| | (same session) | | | {8601BF69-AB27-4735-8FD6-C62FDAC9CFAA} | {8601BF69-AB27-4735-8FD6-C62FDAC9CFAA} | 255 | 0xe00000000000 |
| | (same session) | | | Microsoft-Windows-PDC | {A6BF0DEB-3659-40AD-9F81-E25AF62CE3C7} | 4 (win:Informational) | 0x10 (Cs) |
| | (same session) | | | {9BFA0C89-0339-4BD1-B631-E8CD1D909C41} | {9BFA0C89-0339-4BD1-B631-E8CD1D909C41} | 255 | 0x800000000000 |
| | (same session) | | | {4E04241F-30F8-5111-A04E-DF3C9C867433} | {4E04241F-30F8-5111-A04E-DF3C9C867433} | 255 | 0x800000000000 |
| | (same session) | | | {17358E66-4C47-59AC-3D43-72C0C70DBF5D} | {17358E66-4C47-59AC-3D43-72C0C70DBF5D} | 255 | 0x800000000000 |
| | (same session) | | | {CE491DDE-A0C2-4DE6-ACB1-B2712CF96FDA} | {CE491DDE-A0C2-4DE6-ACB1-B2712CF96FDA} | 255 | 0x800000000000 |
| | (same session) | | | {880E5D98-55D3-50C7-F8B7-B1FEAFDB7FD2} | {880E5D98-55D3-50C7-F8B7-B1FEAFDB7FD2} | 1 | 0x10 |
| | (same session) | | | {13CF3416-EB40-5D96-6413-E32D6EDF8024} | {13CF3416-EB40-5D96-6413-E32D6EDF8024} | 255 | 0x800000000000 |
| | (same session) | | | {0E6F34B3-0637-55AB-F0BB-8B8FA83EDA04} | {0E6F34B3-0637-55AB-F0BB-8B8FA83EDA04} | 255 | 0x800000000000 |
| | (same session) | | | {AF397EF2-8E48-4961-BA48-646A5D38CF54} | {AF397EF2-8E48-4961-BA48-646A5D38CF54} | 255 | 0x800000000000 |
| | (same session) | | | {AC8D9176-9EB4-5047-9B60-1AABC45281B8} | {AC8D9176-9EB4-5047-9B60-1AABC45281B8} | 255 | 0x400000000000 |
| | (same session) | | | Microsoft-Windows-UserPnp | {96F4A050-7E31-453C-88BE-9634F4E02139} | 4 (win:Informational) | 0x1 (PerfTrackContext) |
| | (same session) | | | {76AD4308-DF7C-5F43-E668-FCEA4FA1179D} | {76AD4308-DF7C-5F43-E668-FCEA4FA1179D} | 255 | 0x800000000000 |
| | (same session) | | | {5D8A4270-2086-4F21-A89D-F53FC3D1E451} | {5D8A4270-2086-4F21-A89D-F53FC3D1E451} | 255 | 0x800000000000 |
| | (same session) | | | {262CDE7A-5C84-46CF-9420-94963791EF69} | {262CDE7A-5C84-46CF-9420-94963791EF69} | 255 | 0x800000000000 |
| | (same session) | | | {31F05CCD-99D9-5674-0E43-36E104F04D22} | {31F05CCD-99D9-5674-0E43-36E104F04D22} | 255 | 0xe00000000000 |
| | (same session) | | | {E40394CD-2AAA-5272-67E5-25251EF10729} | {E40394CD-2AAA-5272-67E5-25251EF10729} | 255 | 0x800000000000 |
| | (same session) | | | {5433A97D-0CDF-5850-1F11-266C23B13129} | {5433A97D-0CDF-5850-1F11-266C23B13129} | 255 | 0x800000000000 |
| | (same session) | | | {3E0D88DE-AE5C-438A-BB1C-C2E627F8AECB} | {3E0D88DE-AE5C-438A-BB1C-C2E627F8AECB} | 255 | 0x800000000000 |
| | (same session) | | | {7A0E2C1E-2D26-5F4F-8063-2E15279E403A} | {7A0E2C1E-2D26-5F4F-8063-2E15279E403A} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 4 (win:Informational) | 0x41 (po:Scenario,po:PerfTrackContext) |
| | (same session) | | | {00DE11A2-EC06-58E5-1A2B-21BB21DBEE4B} | {00DE11A2-EC06-58E5-1A2B-21BB21DBEE4B} | 255 | 0x800000000000 |
| | (same session) | | | {A0B6BE33-B959-50C3-3C92-8451B6F965C3} | {A0B6BE33-B959-50C3-3C92-8451B6F965C3} | 5 | 0x1 |
| | (same session) | | | {41D006BF-1A11-4122-A0EB-0EA2AE688045} | {41D006BF-1A11-4122-A0EB-0EA2AE688045} | 255 | 0x800000000000 |
| | (same session) | | | {A7116549-1568-584F-9D0B-06CD5DE15555} | {A7116549-1568-584F-9D0B-06CD5DE15555} | 255 | 0xc00000000000 |
| | (same session) | | | {FD2871A3-10E3-41E4-8083-7DF361BE6127} | {FD2871A3-10E3-41E4-8083-7DF361BE6127} | 255 | 0x800000000000 |
| | (same session) | | | {BBC9A2C9-EEED-58D4-9483-6C87118F9EC6} | {BBC9A2C9-EEED-58D4-9483-6C87118F9EC6} | 255 | 0x400000000000 |
| | (same session) | | | {197D66B0-6FEF-5813-B218-61700C23B756} | {197D66B0-6FEF-5813-B218-61700C23B756} | 255 | 0x800000000000 |
| | (same session) | | | {45AF8F9A-33C2-4998-AA67-FA2E10386E52} | {45AF8F9A-33C2-4998-AA67-FA2E10386E52} | 255 | 0x800000000000 |
| | (same session) | | | {19F3C2D5-CE3B-522F-895E-F4F0442D8B5C} | {19F3C2D5-CE3B-522F-895E-F4F0442D8B5C} | 255 | 0xe00000000000 |
| | (same session) | | | {6C0EBBBB-C292-457D-9675-DFCC1C0D58B0} | {6C0EBBBB-C292-457D-9675-DFCC1C0D58B0} | 255 | 0xe00000000000 |
| | (same session) | | | {C1D9E4B6-7283-536F-6139-A9CA775B5387} | {C1D9E4B6-7283-536F-6139-A9CA775B5387} | 255 | 0x800000000000 |
| | (same session) | | | {A4C978C0-FE84-4003-8C9C-E3F26BF3F26A} | {A4C978C0-FE84-4003-8C9C-E3F26BF3F26A} | 255 | 0x800000000000 |
| | (same session) | | | {47512F39-6EF9-48EF-850D-156E66D379F4} | {47512F39-6EF9-48EF-850D-156E66D379F4} | 255 | 0x800000000000 |
| | (same session) | | | {2504BC27-0E8B-5FED-7A9F-D86972086285} | {2504BC27-0E8B-5FED-7A9F-D86972086285} | 255 | 0x400000000000 |
| | (same session) | | | {F3A71A4B-6118-4257-8CCB-39A33BA059D4} | {F3A71A4B-6118-4257-8CCB-39A33BA059D4} | 255 | 0x400000000000 |
| | (same session) | | | {ACFE6E7D-F51D-52F7-02CC-964146987527} | {ACFE6E7D-F51D-52F7-02CC-964146987527} | 255 | 0x800000000000 |
| | (same session) | | | {87BA0EA5-FE69-5002-9A52-849C32319A2B} | {87BA0EA5-FE69-5002-9A52-849C32319A2B} | 255 | 0x800000000000 |
| | (same session) | | | {33BA741B-8B23-4C8E-86CF-68BD5A761BEA} | {33BA741B-8B23-4C8E-86CF-68BD5A761BEA} | 255 | 0x800000000000 |
| | (same session) | | | {1AE2A4C4-584E-55D6-C3B4-34F66C80187B} | {1AE2A4C4-584E-55D6-C3B4-34F66C80187B} | 255 | 0xe00000000000 |
| | (same session) | | | {BB8DD8E5-3650-5CA7-4FEA-46F75F152414} | {BB8DD8E5-3650-5CA7-4FEA-46F75F152414} | 255 | 0x400000000000 |
| | (same session) | | | {B6ACEF34-FAB6-5909-6B6B-B1C2CC84057F} | {B6ACEF34-FAB6-5909-6B6B-B1C2CC84057F} | 255 | 0xe00000010000 |
| | (same session) | | | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | 255 | 0x400000000000 |
| | (same session) | | | {63FF4FDD-4126-5B4A-763D-231C2852372C} | {63FF4FDD-4126-5B4A-763D-231C2852372C} | 255 | 0x800000000000 |
| | (same session) | | | {F66C90A9-E89D-5098-AAB0-AF3838F1BDE3} | {F66C90A9-E89D-5098-AAB0-AF3838F1BDE3} | 255 | 0x800000000000 |
| | (same session) | | | {DD17FA14-CDA6-7191-9B61-37A28F7A10DA} | {DD17FA14-CDA6-7191-9B61-37A28F7A10DA} | 255 | 0x800000000000 |
| | (same session) | | | {E77A560C-3696-4AC0-911C-545CECA6BE3C} | {E77A560C-3696-4AC0-911C-545CECA6BE3C} | 255 | 0xc00000000000 |
| | (same session) | | | {AD031B74-9CED-5A36-5961-956127AF5B77} | {AD031B74-9CED-5A36-5961-956127AF5B77} | 255 | 0x400000000000 |
| | (same session) | | | {7C109AC5-8971-4B39-AA88-ECF239827664} | {7C109AC5-8971-4B39-AA88-ECF239827664} | 255 | 0x800000000000 |
| | (same session) | | | {50109FBD-6D85-5815-731E-C907ECA1607B} | {50109FBD-6D85-5815-731E-C907ECA1607B} | 255 | 0x800000000000 |
| | (same session) | | | {1A1DFAD0-6D37-5521-1D72-1F87DD20423C} | {1A1DFAD0-6D37-5521-1D72-1F87DD20423C} | 255 | 0x800000000000 |
| | (same session) | | | {0E0FE12B-E926-44D2-8CF1-8A62A6D44036} | {0E0FE12B-E926-44D2-8CF1-8A62A6D44036} | 255 | 0x800000000000 |
| | (same session) | | | {CDA96474-9CD3-402F-96DA-B97ED98637A5} | {CDA96474-9CD3-402F-96DA-B97ED98637A5} | 255 | 0xe00000000000 |
| | (same session) | | | {8B81772E-9FFB-5C88-6046-D8E7DD96E676} | {8B81772E-9FFB-5C88-6046-D8E7DD96E676} | 255 | 0x800000000000 |
| | (same session) | | | {64D9C122-76BD-5EFD-A2F7-8F0CD5F7E74E} | {64D9C122-76BD-5EFD-A2F7-8F0CD5F7E74E} | 255 | 0x800000000000 |
| | (same session) | | | {63BCA7A1-77EC-4EA7-95D0-98D3F0C0EBF7} | {63BCA7A1-77EC-4EA7-95D0-98D3F0C0EBF7} | 255 | 0x800000000000 |
| | (same session) | | | {60423386-3FFD-521C-4AE4-EAD719B82848} | {60423386-3FFD-521C-4AE4-EAD719B82848} | 255 | 0x400000000000 |
| | (same session) | | | {496BAF78-F96B-5BCD-A93B-78599265B7E5} | {496BAF78-F96B-5BCD-A93B-78599265B7E5} | 255 | 0x800000000000 |
| | (same session) | | | {46AFDE71-6B6B-4C84-B91B-05F34B5636A9} | {46AFDE71-6B6B-4C84-B91B-05F34B5636A9} | 255 | 0x800000000000 |
| | (same session) | | | {28AE2905-7884-5D07-B404-08255D989544} | {28AE2905-7884-5D07-B404-08255D989544} | 255 | 0x800000000000 |
| | (same session) | | | {21F0190B-6273-5306-5451-77BA8481D945} | {21F0190B-6273-5306-5451-77BA8481D945} | 255 | 0x800000000000 |
| | (same session) | | | {18608E62-A628-49D9-8C02-55972E097D24} | {18608E62-A628-49D9-8C02-55972E097D24} | 255 | 0x1 |
| | (same session) | | | {D059A021-6947-44FB-976A-B18C9B73D1D8} | {D059A021-6947-44FB-976A-B18C9B73D1D8} | 255 | 0x800000000000 |
| | (same session) | | | {CEE50F59-E321-4691-9BB7-9B75494F6AAB} | {CEE50F59-E321-4691-9BB7-9B75494F6AAB} | 255 | 0xc00000000000 |
| | (same session) | | | {96B47202-A28B-5A2B-CD48-44932E4A7A2C} | {96B47202-A28B-5A2B-CD48-44932E4A7A2C} | 255 | 0x800000000000 |
| | (same session) | | | {8A160774-C7DD-5428-ED7C-9C05EEB3BAF4} | {8A160774-C7DD-5428-ED7C-9C05EEB3BAF4} | 255 | 0x800000000000 |
| | (same session) | | | {6D221A3B-E981-4E91-AE7C-F1DE3E7746EE} | {6D221A3B-E981-4E91-AE7C-F1DE3E7746EE} | 255 | 0x800000000000 |
| | (same session) | | | {0D7A4FEB-3EF6-55F5-28C2-A7725F36A052} | {0D7A4FEB-3EF6-55F5-28C2-A7725F36A052} | 255 | 0x800000000000 |
| | (same session) | | | {87410D84-3BAC-53D7-7F6A-D3257C8CC59F} | {87410D84-3BAC-53D7-7F6A-D3257C8CC59F} | 255 | 0x800000000000 |
| | (same session) | | | {1377561D-9312-452C-AD13-C4A1C9C906E0} | {1377561D-9312-452C-AD13-C4A1C9C906E0} | 255 | 0x800000000000 |
| | (same session) | | | {EE818F02-698C-48BE-8FF2-326C6DD34DB1} | {EE818F02-698C-48BE-8FF2-326C6DD34DB1} | 255 | 0x800000000000 |
| | (same session) | | | {EE2BBB1B-F401-59EC-E4DD-0795522FF33D} | {EE2BBB1B-F401-59EC-E4DD-0795522FF33D} | 255 | 0x800000000000 |
| | (same session) | | | {9B054438-1246-56E3-BA44-E30668A200C1} | {9B054438-1246-56E3-BA44-E30668A200C1} | 255 | 0x800000000000 |
| | (same session) | | | {FC15139C-DDF2-481F-9A9B-365919CB8AE5} | {FC15139C-DDF2-481F-9A9B-365919CB8AE5} | 255 | 0x800000000000 |
| | (same session) | | | {91A1BD5C-A924-456F-9BAA-B3C00EB62D6F} | {91A1BD5C-A924-456F-9BAA-B3C00EB62D6F} | 255 | 0x800000000000 |
| | (same session) | | | {10706D4F-CA0A-47AA-B093-5B5218A6308C} | {10706D4F-CA0A-47AA-B093-5B5218A6308C} | 255 | 0x400000000000 |
| | (same session) | | | {3C430B0A-397A-4E1D-9A83-9C388405C00C} | {3C430B0A-397A-4E1D-9A83-9C388405C00C} | 255 | 0x400000000000 |
| | (same session) | | | {3076679B-A75C-4705-AAA4-836903B93875} | {3076679B-A75C-4705-AAA4-836903B93875} | 255 | 0x800000000000 |
| | (same session) | | | {2C00A440-76DE-4FE3-856F-00557535BE83} | {2C00A440-76DE-4FE3-856F-00557535BE83} | 255 | 0x800000000000 |
| | (same session) | | | {37E53459-522D-5F7D-9A19-ECFD819075C2} | {37E53459-522D-5F7D-9A19-ECFD819075C2} | 255 | 0xe00000000000 |
| | (same session) | | | {F250C429-C334-47A6-9959-EA7CAB999A4D} | {F250C429-C334-47A6-9959-EA7CAB999A4D} | 255 | 0x800000000000 |
| | (same session) | | | {E616A69D-12C3-57CC-4FE7-28007E129549} | {E616A69D-12C3-57CC-4FE7-28007E129549} | 255 | 0x800000000000 |
| | (same session) | | | {75172B5F-01F3-5171-E201-9602A125152D} | {75172B5F-01F3-5171-E201-9602A125152D} | 255 | 0xffffffffffffffff |
| | (same session) | | | {53CB6537-BEC2-5EFE-054F-12441F10155D} | {53CB6537-BEC2-5EFE-054F-12441F10155D} | 255 | 0x800000000000 |
| | (same session) | | | {DA65932C-0B7F-51D8-8D86-A4E5AE55392B} | {DA65932C-0B7F-51D8-8D86-A4E5AE55392B} | 255 | 0xc00000000000 |
| | (same session) | | | {DDA832AD-4CD8-5171-742E-6821B18BBB5B} | {DDA832AD-4CD8-5171-742E-6821B18BBB5B} | 255 | 0x800000000000 |
| | (same session) | | | {AE8A2994-7D8B-4CCA-80B8-8EADAF0554C7} | {AE8A2994-7D8B-4CCA-80B8-8EADAF0554C7} | 255 | 0x800000000000 |
| | (same session) | | | {A8B932C2-51EC-5C22-63FC-0115FD79B9E0} | {A8B932C2-51EC-5C22-63FC-0115FD79B9E0} | 255 | 0xc00000000000 |
| | (same session) | | | {8E87BDC4-EA1B-45EF-9DFF-6521B2E8188A} | {8E87BDC4-EA1B-45EF-9DFF-6521B2E8188A} | 255 | 0x800000000000 |
| | (same session) | | | {07BF1647-D29E-44BC-8622-E4E66FAD8E5C} | {07BF1647-D29E-44BC-8622-E4E66FAD8E5C} | 255 | 0x800000000000 |
| | (same session) | | | {C688CF83-9945-5FF6-0E1E-1FF1F8A2EC9A} | {C688CF83-9945-5FF6-0E1E-1FF1F8A2EC9A} | 255 | 0x800000000000 |
| | (same session) | | | {7339C7D7-8F99-4A30-A3B2-FEC35CA17D56} | {7339C7D7-8F99-4A30-A3B2-FEC35CA17D56} | 255 | 0x800000000000 |
| | (same session) | | | {4AEEE6EC-CEFE-4C43-B460-909BD707260C} | {4AEEE6EC-CEFE-4C43-B460-909BD707260C} | 255 | 0x800000000000 |
| | (same session) | | | {46B13027-2DFD-46E1-832D-E41E2810E6E5} | {46B13027-2DFD-46E1-832D-E41E2810E6E5} | 255 | 0xc00000000000 |
| | (same session) | | | {45D5CCD7-6E27-4318-82DD-69BD83A8F672} | {45D5CCD7-6E27-4318-82DD-69BD83A8F672} | 255 | 0x800000000000 |
| | (same session) | | | {155A4D3F-9E34-547A-16A5-5F25ECF07D3F} | {155A4D3F-9E34-547A-16A5-5F25ECF07D3F} | 255 | 0x800000000000 |
| | (same session) | | | {A3064FC9-4D22-54C9-0003-1F90594554D3} | {A3064FC9-4D22-54C9-0003-1F90594554D3} | 255 | 0xe00000000000 |
| | (same session) | | | {E920A08B-23C4-4B3B-A5E0-4B1458CAC1EE} | {E920A08B-23C4-4B3B-A5E0-4B1458CAC1EE} | 255 | 0x800000000000 |
| | (same session) | | | {D1094A14-063E-7A21-A301-F2FE3BA23F62} | {D1094A14-063E-7A21-A301-F2FE3BA23F62} | 255 | 0x400000000000 |
| | (same session) | | | {BF87E5CB-BEF8-5C45-E97E-208228EAA06B} | {BF87E5CB-BEF8-5C45-E97E-208228EAA06B} | 255 | 0x800000000000 |
| | (same session) | | | {B890AAA3-4228-5767-2A99-3D9293A5C3F0} | {B890AAA3-4228-5767-2A99-3D9293A5C3F0} | 255 | 0x800000000000 |
| | (same session) | | | {BE928FD4-50BA-57CA-B6B8-925DAB19C3BF} | {BE928FD4-50BA-57CA-B6B8-925DAB19C3BF} | 255 | 0x800000000000 |
| | (same session) | | | {2839FF94-8F12-4E1B-82E3-AF7AF77A450F} | {2839FF94-8F12-4E1B-82E3-AF7AF77A450F} | 255 | 0x400000000002 |
| | (same session) | | | {B3AC0429-F834-4D3A-86B7-724FAE5B8641} | {B3AC0429-F834-4D3A-86B7-724FAE5B8641} | 255 | 0x800000000000 |
| | (same session) | | | {B39B8CEA-EAAA-5A74-5794-4948E222C663} | {B39B8CEA-EAAA-5A74-5794-4948E222C663} | 255 | 0x400000000000 |
| | (same session) | | | {B2D8925F-3762-5E0C-9E90-23B316549C09} | {B2D8925F-3762-5E0C-9E90-23B316549C09} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Host-Network-Service | {0C885E0D-6EB6-476C-A048-2457EED3A5C1} | 255 | 0x400000000000 |
| | (same session) | | | {DDD9464F-84F5-4536-9F80-03E9D3254E5B} | {DDD9464F-84F5-4536-9F80-03E9D3254E5B} | 255 | 0x800000000000 |
| | (same session) | | | {969BFDC0-0A9E-550E-1B0B-0B8B3386BA7A} | {969BFDC0-0A9E-550E-1B0B-0B8B3386BA7A} | 255 | 0x800000000000 |
| | (same session) | | | {9100E2EE-E312-596C-063A-48604C61EACC} | {9100E2EE-E312-596C-063A-48604C61EACC} | 255 | 0x800000000000 |
| | (same session) | | | {7F0ECA58-761B-5C90-0D50-0753F8432F33} | {7F0ECA58-761B-5C90-0D50-0753F8432F33} | 255 | 0x800000000000 |
| | (same session) | | | {70C72602-F776-4948-83F5-31B441B2B340} | {70C72602-F776-4948-83F5-31B441B2B340} | 255 | 0x800000000000 |
| | (same session) | | | {67E980DA-DA81-4C95-9E3C-4BCDF313DB7E} | {67E980DA-DA81-4C95-9E3C-4BCDF313DB7E} | 255 | 0x800000000000 |
| | (same session) | | | {397B9505-A6BA-5951-46EE-84B08FB14812} | {397B9505-A6BA-5951-46EE-84B08FB14812} | 255 | 0x800000000000 |
| | (same session) | | | {F2E3B31B-57B4-5003-4059-470D58646DA4} | {F2E3B31B-57B4-5003-4059-470D58646DA4} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 4 (win:Informational) | 0x80000 (PerfTrackContext) |
| | (same session) | | | {D1318FE0-16B7-4F5B-B5F9-BA3CD54CD9CC} | {D1318FE0-16B7-4F5B-B5F9-BA3CD54CD9CC} | 255 | 0x800000000000 |
| | (same session) | | | {8A4FC74E-B158-4FC1-A266-F7670C6AA75D} | {8A4FC74E-B158-4FC1-A266-F7670C6AA75D} | 255 | 0x400000000000 |
| | (same session) | | | {218D658A-F29E-41B6-BC37-144BD03F018D} | {218D658A-F29E-41B6-BC37-144BD03F018D} | 255 | 0x800000000000 |
| | (same session) | | | {C494E9E8-4E5B-5C2A-4FA9-92720525B338} | {C494E9E8-4E5B-5C2A-4FA9-92720525B338} | 255 | 0x800000000000 |
| | (same session) | | | {82A0F3C6-C4DC-54FB-F358-354C5026DC61} | {82A0F3C6-C4DC-54FB-F358-354C5026DC61} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-BootUX | {67D781BD-CBD2-4BD2-AD1F-6152FB891246} | 4 (win:Informational) | 0xffffffffffffffff |
| | (same session) | | | {6469CF58-CE90-58CA-0C7B-13883DC467BF} | {6469CF58-CE90-58CA-0C7B-13883DC467BF} | 255 | 0x200000000000 |
| | (same session) | | | {13020F14-3A73-4DB1-8BE0-679E16CE17C2} | {13020F14-3A73-4DB1-8BE0-679E16CE17C2} | 255 | 0xe00000000000 |
| | (same session) | | | {F5BD7D4F-7BD1-5E63-A072-B4410472F866} | {F5BD7D4F-7BD1-5E63-A072-B4410472F866} | 255 | 0x800000000000 |
| | (same session) | | | {6660CC65-B74B-4291-B305-36AEA7ED6EAD} | {6660CC65-B74B-4291-B305-36AEA7ED6EAD} | 255 | 0x800000000000 |
| | (same session) | | | {3EA5A289-EDBE-5392-518B-24979C559029} | {3EA5A289-EDBE-5392-518B-24979C559029} | 255 | 0x800000000000 |
| | (same session) | | | {2014F136-4001-4687-9BD2-8B8717C2A69F} | {2014F136-4001-4687-9BD2-8B8717C2A69F} | 255 | 0xe00000000000 |
| | (same session) | | | {B7C1C2DE-3955-4103-B330-9D8F0317E66B} | {B7C1C2DE-3955-4103-B330-9D8F0317E66B} | 255 | 0x800000000000 |
| | (same session) | | | {319FDC69-A626-5289-BE4D-1F508A8C9A3B} | {319FDC69-A626-5289-BE4D-1F508A8C9A3B} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Shell-Core | {30336ED4-E327-447C-9DE0-51B652C86108} | 4 (win:Informational) | 0x4000000 (StartupPerf) |
| | (same session) | | | {DD2E708D-F725-5C93-D0D1-91C985457612} | {DD2E708D-F725-5C93-D0D1-91C985457612} | 255 | 0xe00000000000 |
| | (same session) | | | {E74EFD1A-B62D-4B83-AB00-66F4A166A2D3} | {E74EFD1A-B62D-4B83-AB00-66F4A166A2D3} | 255 | 0x800000000000 |
| | (same session) | | | {C77B0B58-FAC1-5614-4523-86A46166AB49} | {C77B0B58-FAC1-5614-4523-86A46166AB49} | 255 | 0x800000000000 |
| | (same session) | | | {7BD39B3F-0987-414F-8082-7252852EA1B1} | {7BD39B3F-0987-414F-8082-7252852EA1B1} | 255 | 0x800000000000 |
| | (same session) | | | {B7AFA6AF-AAAB-4F50-B7DC-B61D4DDBE34F} | {B7AFA6AF-AAAB-4F50-B7DC-B61D4DDBE34F} | 255 | 0x400000000000 |
| | (same session) | | | {ADBF3ECC-867C-4460-9471-81289AFDC0F1} | {ADBF3ECC-867C-4460-9471-81289AFDC0F1} | 255 | 0x800000000000 |
| | (same session) | | | {4087BB0A-EFC0-56CC-9B32-5C9A2F58EDF0} | {4087BB0A-EFC0-56CC-9B32-5C9A2F58EDF0} | 255 | 0x800000000000 |
| | (same session) | | | {8E380422-F4ED-4F8F-AB85-61B39BBF0EBD} | {8E380422-F4ED-4F8F-AB85-61B39BBF0EBD} | 255 | 0xe00000000000 |
| | (same session) | | | {E6AEC961-A5E0-5560-A860-15EDD6B70F6C} | {E6AEC961-A5E0-5560-A860-15EDD6B70F6C} | 255 | 0x800000000000 |
| | (same session) | | | {6B8D21C7-6A0C-5873-0DC1-786FB931F33B} | {6B8D21C7-6A0C-5873-0DC1-786FB931F33B} | 255 | 0x800000000000 |
| | (same session) | | | {1B1E4823-F824-5835-00C1-CEE8B88150B2} | {1B1E4823-F824-5835-00C1-CEE8B88150B2} | 255 | 0x800000000000 |
| 7 | EventLog-Application | Running | Trace | Microsoft-Windows-AI-ModelContextProtocol | {CC71BE2B-56AA-4756-9116-38BDD0408E43} | 255 | 0xc000000000000000 (Microsoft-Windows-AI-ModelContextProtocol/Operational,Microsoft-Windows-AI-ModelContextProtocol/Admin) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-Lifecycle-User | {BEA18B89-126F-4155-9EE4-D36038B02680} | 255 | 0x8000000000000000 (Microsoft-Windows-CertificateServicesClient-Lifecycle-User/Operational) |
| | (same session) | | | Microsoft-Windows-SenseIR | {B6D775EF-1436-4FE6-BAD3-9E436319E218} | 255 | 0x8000000000000000 (Microsoft-Windows-SenseIR/Operational) |
| | (same session) | | | Microsoft-Windows-EDP-Audit-Regular | {50F99B2D-96D2-421F-BE4C-222C4140DA9F} | 255 | 0x8000000000000000 (Microsoft-Windows-EDP-Audit-Regular/Admin) |
| | (same session) | | | Microsoft-Windows-GenericRoaming | {4EACB4D0-263B-4B93-8CD6-778A278E5642} | 255 | 0x8000000000000000 (Microsoft-Windows-GenericRoaming/Admin) |
| | (same session) | | | Microsoft-Windows-PDH | {04D66358-C4A1-419B-8023-23B73902DE2C} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-WLAN-AutoConfig | {9580D7DD-0379-4658-9870-D5BE7D52D6DE} | 255 | 0x8000000000000000 (Microsoft-Windows-WLAN-AutoConfig/Operational) |
| | (same session) | | | NVM for Windows | {4C0F8D8E-2D6B-4F93-9F0F-3F0D7B4E2D11} | 255 | 0x8000000000000000 (NVM for Windows/Operational) |
| | (same session) | | | Microsoft-Windows-SecurityMitigationsBroker | {EA8CD8A5-78FF-4418-B292-AADC6A7181DF} | 255 | 0x4000000000000000 (Microsoft-Windows-SecurityMitigationsBroker/Operational) |
| | (same session) | | | Microsoft-Windows-AppxPackagingOM | {BA723D81-0D0C-4F1E-80C8-54740F508DDF} | 255 | 0x8000000000000000 (Microsoft-Windows-AppxPackaging/Operational) |
| | (same session) | | | Microsoft-Client-Licensing-Platform | {B6CC0D55-9ECC-49A8-B929-2B9022426F2A} | 255 | 0x2000000000000000 (Microsoft-Client-Licensing-Platform/Admin) |
| | (same session) | | | Microsoft-Windows-PerceptionRuntime | {ADD0DE40-32B0-4B58-9D5E-938B2F5C1D1F} | 255 | 0x8000000000000000 (Microsoft-Windows-PerceptionRuntime/Operational) |
| | (same session) | | | Microsoft-Windows-OfflineFiles | {95353826-4FBE-41D4-9C42-F521C6E86360} | 255 | 0x4000000000000000 (Microsoft-Windows-OfflineFiles/Operational) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-SpaceManager | {69C8CA7E-1ADF-472B-BA4C-A0485986B9F6} | 255 | 0xc000000000000000 (Microsoft-Windows-StorageSpaces-SpaceManager/Operational,Microsoft-Windows-StorageSpaces-SpaceManager/Diagnostic) |
| | (same session) | | | Microsoft-Windows-EDP-Audit-TCB | {287D59B6-79BA-4741-A08B-2FEDEEDE6435} | 255 | 0x8000000000000000 (Microsoft-Windows-EDP-Audit-TCB/Admin) |
| | (same session) | | | Microsoft-Windows-AppModel-Runtime | {F1EF270A-0D32-4352-BA52-DBAB41E1D859} | 255 | 0xa000000000000000 (Application,Microsoft-Windows-AppModel-Runtime/Admin) |
| | (same session) | | | Microsoft-Windows-Application-Experience | {EEF54E71-0661-422D-9A98-82FD4940B820} | 255 | 0x1f00000000000000 (Microsoft-Windows-Application-Experience/Program-Compatibility-Assistant,Microsoft-Windows-Application-Experience/Program-Telemetry,Microsoft-Windows-Application-Experience/Program-Inventory,Microsoft-Windows-Application-Experience/Steps-Recorder,Microsoft-Windows-Application-Experience/Program-Compatibility-Troubleshooter) |
| | (same session) | | | Microsoft-Windows-AxInstallService | {DAB3B18C-3C0F-43E8-80B1-E44BC0DAD901} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft.Windows.HyperV.GpupVDev | {C3A331B2-AF4F-5472-FD2F-4313035C4E77} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-MF-FrameServer | {9E22A3ED-7B32-4B99-B6C2-21DD6ACE01E1} | 255 | 0xc000000000000000 (Microsoft-Windows-MF-FrameServer/Camera_FrameServer,Microsoft-Windows-MF-FrameServer/Camera_DeviceMFT) |
| | (same session) | | | Microsoft-Windows-Sudo | {9D74DC62-B75F-54CD-BE9E-C28940B5FEED} | 255 | 0x8000000000000000 (Microsoft-Windows-Sudo/Admin) |
| | (same session) | | | Microsoft-Windows-DataIntegrityScan | {13BC4371-4E21-4E46-A84F-8C0FFB548CED} | 255 | 0xc000000000000000 (Microsoft-Windows-DataIntegrityScan/Admin,Microsoft-Windows-DataIntegrityScan/CrashRecovery) |
| | (same session) | | | Microsoft-Windows-TerminalServices-Printers | {952773BF-C2B7-49BC-88F4-920744B82C43} | 255 | 0xa000000000000000 (Microsoft-Windows-TerminalServices-Printers/Admin,Microsoft-Windows-TerminalServices-Printers/Operational) |
| | (same session) | | | Microsoft-Windows-McmSvc-V2 | {915AD175-8D72-5F6A-A795-5DB6E4A30D7C} | 255 | 0xc000000000000000 (Microsoft-Windows-McmSvc-V2/Admin,Microsoft-Windows-McmSvc-V2/Operational) |
| | (same session) | | | Microsoft-Windows-NlaSvc | {63B530F8-29C9-4880-A5B4-B8179096E7B8} | 255 | 0x4000000000000000 (Microsoft-Windows-NlaSvc/Operational) |
| | (same session) | | | Intel-IGS-Logs | {5E8A8C28-8E4D-4694-94A5-84E9B5A4B3E6} | 255 | 0xf000000000000000 (Intel-IGS-Logs/App,Intel-IGS-Logs/Service,Intel-IGS-Logs/Telemetry,Intel-IGS-Logs/Overlay) |
| | (same session) | | | Microsoft-Windows-PCRPF | {5909C524-5E57-5275-803F-DDB7B74C52F2} | 255 | 0x4000000000000000 (Microsoft-Windows-PCRPF/PCRPF) |
| | (same session) | | | Microsoft-Windows-WinINet-Config | {5402E5EA-1BDD-4390-82BE-E108F1E634F5} | 255 | 0x8000000000000000 (Microsoft-Windows-WinINet-Config/ProxyConfigChanged) |
| | (same session) | | | Microsoft-Windows-RemoteApp and Desktop Connections | {1B8B402D-78DC-46FB-BF71-46E64AEDF165} | 255 | 0xe000000000000000 (Application,Microsoft-Windows-RemoteApp and Desktop Connections/Admin,Microsoft-Windows-RemoteApp and Desktop Connections/Operational) |
| | (same session) | | | Microsoft-Windows-Mobile-Broadband-Experience-SmsApi | {0FF1C24B-7F05-45C0-ABDC-3C8521BE4F62} | 255 | 0x8000000000000000 (SMSApi) |
| | (same session) | | | RmClient_RestartManager | {0888E5EF-9B98-4695-979D-E92CE4247224} | 0 | 0xc000000000000000 (Application,Microsoft-Windows-RestartManager/Operational) |
| | (same session) | | | Microsoft-Windows-Shell-LaunchDelivery | {CBAD9D01-8B80-5A24-D036-ED2A144F09B8} | 255 | 0x8000000000000000 (Microsoft-Windows-Shell-LaunchDelivery/Operational) |
| | (same session) | | | OpenSSH | {C4B57D35-0636-4BC3-A262-370F249F9802} | 255 | 0xc000000000000000 (OpenSSH/Admin,OpenSSH/Operational) |
| | (same session) | | | Microsoft-Windows-AppHost | {98E0765D-8C42-44A3-A57B-760D7F93225A} | 255 | 0x8000000000000000 (Microsoft-Windows-AppHost/Admin) |
| | (same session) | | | Microsoft-Windows-SystemSettingsThreshold | {8BCDF442-3070-4118-8C94-E8843BE363B3} | 255 | 0x2000000000000000 |
| | (same session) | | | Microsoft-Windows-EapMethods-Sim | {3D42A67D-9CE8-4284-B755-2550672B0CE0} | 255 | 0x8000000000000000 (Microsoft-Windows-EapMethods-Sim/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VmbusVdev | {177D1599-9764-4E3A-BF9A-C86887AADDCE} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-PushNotifications-Platform | {88CD9180-4491-4640-B571-E3BEE2527943} | 255 | 0xa000000000000000 (Microsoft-Windows-PushNotification-Platform/Operational,Microsoft-Windows-PushNotification-Platform/Admin) |
| | (same session) | | | Microsoft-Windows-International-RegionalOptionsControlPanel | {C6BF6832-F7BD-4151-AC21-753CE4707453} | 255 | 0x8000000000000000 (Microsoft-Windows-International-RegionalOptionsControlPanel/Operational) |
| | (same session) | | | Application Error | {A0E9B465-B939-57D7-B27D-95D8E925FF57} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Mprddm | {3A5BEF13-D0F7-4E7F-9EC8-5E707DF711D0} | 255 | 0x8000000000000000 (Microsoft-Windows-Mprddm/Operational) |
| | (same session) | | | Microsoft-Windows-Servicing | {BD12F3B8-FC40-4A61-A307-B7A013A069C1} | 255 | 0x8000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-AgenticPlatform-IsoEnvBroker | {A79762CC-628A-5296-029F-5D8B8CA523C0} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-StorageManagement | {7E58E69A-E361-4F06-B880-AD2F4B64C944} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageManagement/Operational) |
| | (same session) | | | Microsoft-Windows-PerfProc | {72D211E1-4C54-4A93-9520-4901681B2271} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-OneSettingsClient | {23F0F2C7-C77C-51EE-0AC1-5AC7796A85DF} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-Crashdump | {ECDAACFA-6FE9-477C-B5F0-85B76F8F50AA} | 255 | 0x4000000000000000 (Microsoft-Windows-Crashdump/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-CrashDump | {C7C9E4F7-C41D-5C68-F104-D72A920016C7} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-FileHistory-UI | {B447B4E1-7780-11E0-ADA3-18A90531A85A} | 255 | 0x2000000000000000 (Microsoft-Windows-FileHistory-Engine/BackupLog) |
| | (same session) | | | Microsoft-Windows-Shell-ConnectedAccountState | {6DF57621-E7E4-410F-A7E9-E43EEB61B11F} | 255 | 0x8000000000000000 (Microsoft-Windows-Shell-ConnectedAccountState/ActionCenter) |
| | (same session) | | | Microsoft-Windows-ApplicationExperience-Cache | {6D8A3A60-40AF-445A-98CA-99359E500146} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-ApphelpCache/Operational) |
| | (same session) | | | Microsoft-Windows-User Profiles General | {DB00DFB6-29F9-4A9C-9B3B-1F4F9E7D9770} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-User Profile Service/Operational) |
| | (same session) | | | Microsoft-Windows-AppModel-State | {BFF15E13-81BF-45EE-8B16-7CFEAD00DA86} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-COMRuntime | {BF406804-6AFA-46E7-8A48-6C357E1D6D61} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-HelloForBusiness | {906B8A99-63CE-58D7-86AB-10989BBD5567} | 255 | 0xa000000000000000 (Microsoft-Windows-HelloForBusiness/Operational,Microsoft-Windows-HelloForBusiness/WHfBPlus) |
| | (same session) | | | Microsoft-Windows-hidcfu | {7628E972-6D6F-4974-B58F-6428622EC09A} | 255 | 0x8000000000000000 (Microsoft-Windows-hidcfu/Operational) |
| | (same session) | | | Microsoft-Windows-RemoteAssistance | {5B0A651A-8807-45CC-9656-7579815B6AF0} | 255 | 0xd000000000000000 (Microsoft-Windows-RemoteAssistance/Operational,Microsoft-Windows-RemoteAssistance/Admin,Application) |
| | (same session) | | | Microsoft-Windows-Eventlog | {FC65DDD8-D6EF-4962-83D5-6E5CFE9CE148} | 255 | 0x2000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-TerminalServices-ServerUSBDevices | {DCBE5AAA-16E2-457C-9337-366950045F0A} | 255 | 0xa000000000000000 (Microsoft-Windows-TerminalServices-ServerUSBDevices/Admin,Microsoft-Windows-TerminalServices-ServerUSBDevices/Operational) |
| | (same session) | | | Microsoft-Windows-Spell-Checking | {D0E22EFC-AC66-4B25-A72D-382736B5E940} | 255 | 0x2000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-CertificationAuthorityClient-CertCli | {98BF1CD3-583E-4926-95EE-A61BF3F46470} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Push-To-Install-Service | {3A718A68-6974-4075-ABD3-E8243CAEF398} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-Build-RegDll | {D39B6336-CFCB-483B-8C76-7C3E7D02BCB8} | 255 | 0x8000000000000000 (Microsoft-Windows-Regsvr32/Operational) |
| | (same session) | | | Microsoft-Windows-Troubleshooting-Recommended | {4969DE67-439C-516F-F805-A82A4F905730} | 255 | 0xc000000000000000 (Microsoft-Windows-Troubleshooting-Recommended/Admin,Microsoft-Windows-Troubleshooting-Recommended/Operational) |
| | (same session) | | | Microsoft-Windows-Store | {9C2A37F3-E5FD-5CAE-BCD1-43DAFEEE1FF0} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-Rdp-Graphics-RdpAvenc | {EC7B8A8B-1432-58B3-6025-BE73D4EA28ED} | 255 | 0xc000000000000000 (Microsoft-Windows-Rdp-Graphics-RdpAvenc/Admin,Microsoft-Windows-Rdp-Graphics-RdpAvenc/Operational) |
| | (same session) | | | Error Instrument | {CD7CF0D0-02CC-4872-9B65-0DBA0A90EFE8} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-FeatureConfiguration | {C2F36562-A1E4-4BC3-A6F6-01A7ADB643E8} | 255 | 0x4000000000000000 (Microsoft-Windows-FeatureConfiguration/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-ScriptedDiagnosticsProvider | {9363CCD9-D429-4452-9ADB-2501E704B810} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnosis-ScriptedDiagnosticsProvider/Operational) |
| | (same session) | | | Microsoft-Windows-TerminalServices-LocalSessionManager | {5D896912-022D-40AA-A3A8-4FA5515C76D7} | 255 | 0x5000000000000000 (Microsoft-Windows-TerminalServices-LocalSessionManager/Admin,Microsoft-Windows-TerminalServices-LocalSessionManager/Operational) |
| | (same session) | | | Microsoft-Windows-UserSettingsBackup-Orchestrator | {47AE8351-B61A-51D1-0AD0-9D870C38F53A} | 255 | 0x8000000000000000 (Microsoft-Windows-UserSettingsBackup-Orchestrator/Operational) |
| | (same session) | | | Microsoft-Windows-Security-EnterpriseData-FileRevocationManager | {2CD58181-0BB6-463E-828A-056FF837F966} | 255 | 0xc000000000000000 (Microsoft-Windows-Security-EnterpriseData-FileRevocationManager/Operational,Application) |
| | (same session) | | | Microsoft-Windows-ProcessExitMonitor | {FD771D53-8492-4057-8E35-8C02813AF49B} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-PersonalInkingAndTyping | {AA018A01-3747-532B-94EC-5D87DC3A5085} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-ZTDNS | {8507CD07-F18B-54F0-B871-23C43A5BF118} | 255 | 0x8000000000000000 (Microsoft-Windows-ZTDNS/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-CPSS | {15F4CD44-CA53-5422-DB17-4E76821B5A69} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-SENSE | {FAE96D09-ADE1-5223-0098-AF7B67348531} | 255 | 0x8000000000000000 (Microsoft-Windows-SENSE/Operational) |
| | (same session) | | | Microsoft-Windows-Sysprep | {75EBC33E-77B8-4BA8-9474-4F4A9DB2F5C6} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-SmartCard-Audit | {09AC07B9-6AC9-43BC-A50F-58419A797C69} | 255 | 0x8000000000000000 (Microsoft-Windows-SmartCard-Audit/Authentication) |
| | (same session) | | | Microsoft-Windows-L2NACP | {85FE7609-FF4A-48E9-9D50-12918E43E1DA} | 255 | 0xc000000000000000 (Microsoft-Windows-WLAN-AutoConfig/Operational,Microsoft-Windows-Wired-AutoConfig/Operational) |
| | (same session) | | | Microsoft-Windows-OobeLdr | {75EBC33E-8670-4EB6-B535-3B9D6BB222FD} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Forwarding | {699E309C-E782-4400-98C8-E21D162D7B7B} | 255 | 0x8000000000000000 (Microsoft-Windows-Forwarding/Operational) |
| | (same session) | | | Microsoft-Windows-SetupPlatform | {530FB9B9-C515-4472-9313-FB346F9255E3} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Storage-Tiering | {4A104570-EC6D-4560-A40F-858FA955E84F} | 255 | 0x8000000000000000 (Microsoft-Windows-Storage-Tiering/Admin) |
| | (same session) | | | Microsoft-Windows-AppXDeployment-Server-UndockedDeh | {43833E12-078D-4D7D-8AAF-AE8C8520F18C} | 255 | 0x8000000000000000 (Microsoft-Windows-AppXDeployment-Server/Operational) |
| | (same session) | | | Microsoft-Windows-TZUtil | {2D318B91-E6E7-4C46-BD04-BFE6DB412CF9} | 255 | 0x8000000000000000 (Microsoft-Windows-TZUtil/Operational) |
| | (same session) | | | Microsoft-Windows-User Device Registration | {23B8D46B-67DD-40A3-B636-D43E50552C6D} | 255 | 0x8000000000000000 (Microsoft-Windows-User Device Registration/Admin) |
| | (same session) | | | Microsoft-Windows-WindowsSystemAssessmentTool | {11A75546-3234-465E-BEC8-2D301CB501AC} | 255 | 0xa000000000000000 (Microsoft-Windows-WindowsSystemAssessmentTool/Operational,Application) |
| | (same session) | | | Microsoft-Windows-WinRM | {A7975C8F-AC13-49F1-87DA-5A984A4AB417} | 255 | 0x4000000000000000 (Microsoft-Windows-WinRM/Operational) |
| | (same session) | | | Microsoft-Windows-StateRepository | {89592015-D996-4636-8F61-066B5D4DD739} | 255 | 0x4000000000000000 (Microsoft-Windows-StateRepository/Operational) |
| | (same session) | | | Microsoft-Windows-CmiSetup | {75EBC33E-0CC6-49DA-8CD9-8903A5222AA0} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Diagnostics-Networking | {36C23E18-0E66-11D9-BBEB-505054503030} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnostics-Networking/Operational) |
| | (same session) | | | PowerShellCore | {F90714A8-5509-434A-BF6D-B1624C8A19A2} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-Perflib | {13B197BD-7CEE-4B4E-8DD0-59314CE374CE} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-Perflib/Operational) |
| | (same session) | | | Microsoft-AppV-Client | {E4F68870-5AE8-4E5B-9CE7-CA9ED75B0245} | 255 | 0x2000000000000000 (Microsoft-AppV-Client/Virtual Applications) |
| | (same session) | | | Microsoft-Windows-Hyper-V-EmulatedDevices | {DA5A028B-B248-4A75-B60A-024FE6457484} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-CorruptedFileRecovery-Client | {BA093605-3909-4345-990B-26B746ADEE0A} | 255 | 0x4000000000000000 (Microsoft-Windows-CorruptedFileRecovery-Client/Operational) |
| | (same session) | | | Microsoft-Windows-EapMethods-RasChap | {58980F4B-BD39-4A3E-B344-492ED2254A4E} | 255 | 0x8000000000000000 (Microsoft-Windows-EapMethods-RasChap/Operational) |
| | (same session) | | | Microsoft-Windows-Immersive-Shell | {315A8872-923E-4EA2-9889-33CD4754BF64} | 255 | 0x6000000000000000 (Microsoft-Windows-TWinUI/Operational,Application) |
| | (same session) | | | Microsoft-Windows-AppReadiness | {F0BE35F8-237B-4814-86B5-ADE51192E503} | 255 | 0xc000000000000000 (Microsoft-Windows-AppReadiness/Admin,Microsoft-Windows-AppReadiness/Operational) |
| | (same session) | | | Microsoft-Windows-LanGPA | {CB070027-1534-4CF3-98EA-B9751F508376} | 255 | 0x8000000000000000 (Microsoft-Windows-Wired-AutoConfig/Operational) |
| | (same session) | | | Microsoft-Windows-Deduplication | {F9FE3908-44B8-48D9-9A32-5A763FF5ED79} | 255 | 0x800000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-WER-Diag | {AD8AA069-A01B-40A0-BA40-948D1D8DEDC5} | 255 | 0x8000000000000000 (Microsoft-Windows-WER-Diag/Operational) |
| | (same session) | | | Microsoft-System-Diagnostics-DiagnosticInvoker | {9068A924-F97E-5506-C3A3-5C020C00E8E0} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-Hyper-V-SynthFcVdev | {5B621A17-3B58-4D03-94F0-314F4E9C79AE} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-WindowsPhone-ConfigManager2 | {2F94E1CC-A8C5-4FE7-A1C3-53D7BDA8E73E} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Admin) |
| | (same session) | | | Microsoft-Windows-PerfOS | {F82FB576-E941-4956-A2C7-A0CF83F6450A} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Crypto-NCrypt | {E8ED09DC-100C-45E2-9FC8-B53399EC1F70} | 255 | 0xe000000000000000 (Microsoft-Windows-Crypto-NCrypt/Operational,Microsoft-Windows-Crypto-NCrypt/CertInUse,Microsoft-Windows-Crypto-NCrypt/KeyMgmt) |
| | (same session) | | | Microsoft-Windows-Winsrv | {9D55B53D-449B-4824-A637-24F9D69AA02F} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Client-License-Flexible-Platform | {6E0DF32C-7F11-54F7-E8EE-5AD4032727CE} | 255 | 0x2000000000000000 (Microsoft-Client-License-Flexible-Platform/Admin) |
| | (same session) | | | Microsoft-Windows-DSC | {50DF9E12-A8C4-4939-B281-47E1325BA63E} | 255 | 0xc000000000000000 (Microsoft-Windows-DSC/Admin,Microsoft-Windows-DSC/Operational) |
| | (same session) | | | Microsoft-User Experience Virtualization-IPC | {21D79DB0-8E03-41CD-9589-F3EF7001A92A} | 255 | 0x8000000000000000 (Microsoft-User Experience Virtualization-IPC/Operational) |
| | (same session) | | | Microsoft-Windows-RemoteDesktopServices-RdpCoreTS | {1139C61B-B549-4251-8ED3-27250A1EDEC8} | 255 | 0xc000000000000000 (Microsoft-Windows-RemoteDesktopServices-RdpCoreTS/Admin,Microsoft-Windows-RemoteDesktopServices-RdpCoreTS/Operational) |
| | (same session) | | | Microsoft-Windows-Provisioning-Diagnostics-Provider | {ED8B9BD3-F66E-4FF2-B86B-75C7925F72A9} | 255 | 0xd000000000000000 (Microsoft-Windows-Provisioning-Diagnostics-Provider/Admin,Microsoft-Windows-Provisioning-Diagnostics-Provider/AutoPilot,Microsoft-Windows-Provisioning-Diagnostics-Provider/ManagementService) |
| | (same session) | | | Microsoft-Windows-EDP-AppLearning | {9803DAA0-81BA-483A-986C-F0E395B9F8D1} | 255 | 0x8000000000000000 (Microsoft-Windows-EDP-Application-Learning/Admin) |
| | (same session) | | | Microsoft-Windows-CloudStore | {741BB90C-A7A3-49D6-BD82-1E6B858403F7} | 255 | 0xa000000000000000 (Microsoft-Windows-CloudStore/Operational,Microsoft-Windows-CloudStore/Initialization) |
| | (same session) | | | Microsoft-Windows-Wcmsvc | {67D07935-283A-4791-8F8D-FA9117F3E6F2} | 255 | 0x8000000000000000 (Microsoft-Windows-Wcmsvc/Operational) |
| | (same session) | | | Microsoft-Windows-Security-Mitigations | {FAE10392-F0AF-4AC0-B8FF-9F4D920C3CDF} | 255 | 0x4000000000000000 (Microsoft-Windows-Security-Mitigations/UserMode) |
| | (same session) | | | Microsoft-Windows-BranchCache | {7EAFCF79-06A7-460B-8A55-BD0A0C9248AA} | 255 | 0x8000000000000000 (Microsoft-Windows-BranchCache/Operational) |
| | (same session) | | | Microsoft-Windows-WinHttp | {7D44233D-3055-4B9C-BA64-0D47CA40A232} | 255 | 0x2000000000000000 (Microsoft-Windows-WinHttp/Operational) |
| | (same session) | | | Microsoft-Windows-DirectShow-KernelSupport | {3CC2D4AF-DA5E-4ED4-BCBE-3CF995940483} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-VPN-Client | {3C088E51-65BE-40D1-9B90-62BFEC076737} | 255 | 0x8000000000000000 (Microsoft-Windows-VPN-Client/Operational) |
| | (same session) | | | Microsoft-Windows-AgentConnector-FilesAgent | {F80E116E-CB3E-533A-F1A7-E7F678A15EB0} | 255 | 0xc000000000000000 (Microsoft-Windows-AgentConnector-FilesAgent/Operational,Microsoft-Windows-AgentConnector-FilesAgent/Admin) |
| | (same session) | | | Microsoft.Windows.HyperV.VmIcCore | {E5EA3CA6-5EB0-597D-504A-2FD09CCDEFDA} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-Hyper-V-SynthNic | {C29C4FB7-B60E-4FFF-9AF9-CF21F9B09A34} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-ModernDeployment-Diagnostics-Provider | {BAB3AD92-FB96-5902-450B-B8421BDEC7BD} | 255 | 0xd800000000000000 (Microsoft-Windows-ModernDeployment-Diagnostics-Provider/Admin,Microsoft-Windows-ModernDeployment-Diagnostics-Provider/Autopilot,Microsoft-Windows-ModernDeployment-Diagnostics-Provider/ManagementService,Microsoft-Windows-ModernDeployment-Diagnostics-Provider/Diagnostics) |
| | (same session) | | | Microsoft-Windows-Hyper-V-EmulatedStor | {86E15E01-EDF1-4AC7-89CF-B19563FD6894} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-Audit | {75EBC33E-0936-4A55-9D26-5F298F3180BF} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-IdCtrls | {6D7662A9-034E-4B1F-A167-67819C401632} | 255 | 0x8000000000000000 (Microsoft-Windows-IdCtrls/Operational) |
| | (same session) | | | Microsoft-Windows-UniversalTelemetryClient | {6489B27F-7C43-5886-1D00-0A61BB2A375B} | 255 | 0x8000000000000000 (Microsoft-Windows-UniversalTelemetryClient/Operational) |
| | (same session) | | | Microsoft-Windows-WebIO | {50B3E73C-9370-461D-BB9F-26F32D68887D} | 255 | 0x2000000000000000 (Microsoft-Windows-WebIO/Operational) |
| | (same session) | | | Microsoft-Windows-User-ControlPanel | {319122A9-1485-4E48-AF35-7DB2D93B8AD2} | 255 | 0x1000000000000000 (Microsoft-Windows-User Control Panel/Operational) |
| | (same session) | | | ipfsvc | {1E1AE642-78CF-4E42-96F9-204141EC1061} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Tpm | {13EAE551-76CA-4DDC-B974-D3A0F8D44A03} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-EventCollector | {B977CF02-76F6-DF84-CC1A-6A4B232322B6} | 255 | 0x9000000000000000 (Application,HardwareEvents) |
| | (same session) | | | Microsoft-Windows-LocationServiceProvider | {8E889F0C-7D54-52B3-E4AE-2C8B27A482C2} | 255 | 0x4000000000000000 (Microsoft-Windows-LocationServiceProvider/Operational) |
| | (same session) | | | Microsoft-Windows-SetupUGC | {75EBC33E-0870-49E5-BDCE-9D7028279489} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Shell-AuthUI | {63D2BB1D-E39A-41B8-9A3D-52DD06677588} | 255 | 0x8000000000000000 (Microsoft-Windows-Authentication User Interface/Operational) |
| | (same session) | | | Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider | {3DA494E4-0FE2-415C-B895-FB5265C5C83B} | 255 | 0xdc00000000000000 (Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Admin,Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Operational,Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Autopilot,Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Enrollment,Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Sync) |
| | (same session) | | | Microsoft-Windows-AllJoyn | {2ED299D2-2F6B-411D-8D15-F4CC6FDE0C70} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-CoreSystem-SmsRouter | {A9C11050-9E93-4FA4-8FE0-7C4750A345B2} | 255 | 0x8000000000000000 (Microsoft-Windows-CoreSystem-SmsRouter-Events/Operational) |
| | (same session) | | | Microsoft-Windows-PerfDisk | {7F9D83DE-8ABB-457F-98E8-4AD161449ECC} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Devices-Background | {64EF2B1C-4AE1-4E64-8599-1636E441EC88} | 255 | 0x4000000000000000 (Microsoft-Windows-Devices-Background/Operational) |
| | (same session) | | | Microsoft-Windows-Program-Compatibility-Assistant | {4CB314DF-C11F-47D7-9C04-65FB0051561B} | 255 | 0x4000000000000000 (Microsoft-Windows-Application-Experience/Program-Compatibility-Assistant) |
| | (same session) | | | Microsoft-Windows-AppLocker | {CBDA4DBF-8D5D-4F69-9578-BE14AA540D22} | 255 | 0x5000000000000000 (Microsoft-Windows-AppLocker/MSI and Script,Microsoft-Windows-AppLocker/Packaged app-Deployment) |
| | (same session) | | | Microsoft-Windows-TerminalServices-RemoteConnectionManager | {C76BAA63-AE81-421C-B425-340B4B24157F} | 255 | 0x5000000000000000 (Microsoft-Windows-TerminalServices-RemoteConnectionManager/Admin,Microsoft-Windows-TerminalServices-RemoteConnectionManager/Operational) |
| | (same session) | | | Microsoft-Windows-Cleanmgr | {9AE87B12-A014-5288-92DF-E3030981EBAB} | 255 | 0x8000000000000000 (Microsoft-Windows-Cleanmgr/Diagnostic) |
| | (same session) | | | Microsoft-Windows-TerminalServices-ClientUSBDevices | {6E400999-5B82-475F-B800-CEF6FE361539} | 255 | 0xa000000000000000 (Microsoft-Windows-TerminalServices-ClientUSBDevices/Admin,Microsoft-Windows-TerminalServices-ClientUSBDevices/Operational) |
| | (same session) | | | Microsoft-Windows-ReFsDedupSvc | {596CB176-FB71-587A-8FFB-F5CF15EE1E36} | 255 | 0x8000000000000000 (Microsoft-Windows-ReFsDedupSvc/Operational) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-CertEnroll | {54164045-7C50-4905-963F-E5BC1EEF0CCA} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-AppXDeployment-Server | {3F471139-ACB7-4A01-B7A7-FF5DA4BA2D43} | 255 | 0x4000000000000000 (Microsoft-Windows-AppXDeploymentServer/Operational) |
| | (same session) | | | Microsoft-Windows-Backup | {1DB28F2E-8F80-4027-8C5A-A11F7F10F62D} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-UserPnp | {96F4A050-7E31-453C-88BE-9634F4E02139} | 255 | 0xc00000000000000 (Microsoft-Windows-UserPnp/DeviceInstall,Microsoft-Windows-UserPnp/ActionCenter) |
| | (same session) | | | Microsoft-Windows-Wlpasvc-eSIM-Provisioning-V2 | {BF311968-3015-5D3F-F70C-CBCA54F34283} | 255 | 0x8000000000000000 (Microsoft-Windows-Wlpasvc-eSIM-Provisioning-V2/Operational) |
| | (same session) | | | Microsoft-Windows-StorageManagement-WSP-Spaces | {88C09888-118D-48FC-8863-E1C6D39CA4DF} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageManagement/Operational) |
| | (same session) | | | Microsoft-Windows-AAD | {4DE9BC9C-B27A-43C9-8994-0915F1A5E24F} | 255 | 0x4000000000000000 (Microsoft-Windows-AAD/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-UiDevices | {339AAD0A-4124-4968-8147-4CBBB1F8B3D5} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Chipset | {DE9BA731-7F33-4F44-98C9-6CAC856B9F83} | 255 | 0xa000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin,Microsoft-Windows-Hyper-V-Worker-Operational) |
| | (same session) | | | Microsoft-Windows-Windeploy | {75EBC33E-C8AE-4F93-9CA1-683A53E20CB6} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Rdp-Graphics-RdpLite | {54DE4FB6-64D0-5710-3C14-13E4456119CE} | 255 | 0xc000000000000000 (Microsoft-Windows-Rdp-Graphics-RdpLite/Admin,Microsoft-Windows-Rdp-Graphics-RdpLite/Operational) |
| | (same session) | | | Microsoft-Windows-ApplicabilityEngine | {10A208DD-A372-421C-9D99-4FAD6DB68B62} | 255 | 0x8000000000000000 (Microsoft-Windows-ApplicabilityEngine/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Virtual-PMEM | {AE3F5BF8-AB9F-56D6-29C8-8C312E2FAEC2} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-PrimaryNetworkIcon | {8CE93926-BDAE-4409-9155-2FE4799EF4D3} | 255 | 0x4000000000000000 |
| | (same session) | | | Microsoft-Windows-TerminalServices-PnPDevices | {27A8C1E2-EB19-463E-8424-B399DF27A216} | 255 | 0xa000000000000000 (Microsoft-Windows-TerminalServices-PnPDevices/Admin,Microsoft-Windows-TerminalServices-PnPDevices/Operational) |
| | (same session) | | | Windows-ApplicationModel-Store-SDK | {FF79A477-C45F-4A52-8AE0-2B324346D4E4} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-NetworkProfile | {FBCFAC3F-8459-419F-8E48-1F0B49CDB85E} | 255 | 0x4000000000000000 (Microsoft-Windows-NetworkProfile/Operational) |
| | (same session) | | | Microsoft-Windows-WinINet-Capture | {A70FF94F-570B-4979-BA5C-E59C9FEAB61B} | 255 | 0x4000000000000000 (Microsoft-Windows-WinINet/Operational) |
| | (same session) | | | Microsoft-Windows-WUSA | {09608C12-C1DA-4104-A6FE-B959CF57560A} | 255 | 0x8000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-DeviceManagement-Pushrouter | {F1201B5A-E170-42B6-8D20-B57AC57E6416} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Operational) |
| | (same session) | | | Microsoft-Windows-Security-SPP | {E23B33B0-C8C9-472C-A5F9-F2BDFEA0F156} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-AssignedAccessBroker | {F2311B48-32BE-4902-A22A-7240371DBB2C} | 255 | 0x4000000000000000 (Microsoft-Windows-AssignedAccessBroker/Admin) |
| | (same session) | | | Microsoft-Windows-WiFiNetworkManager | {E5C16D49-2464-4382-BB20-97A4B5465DB9} | 255 | 0x8000000000000000 (Microsoft-WindowsPhone-Connectivity-WiFiConnSvc-Channel) |
| | (same session) | | | Microsoft-Windows-WDAG-PolicyEvaluator-GP | {E53DF8BA-367A-4406-98D5-709FFB169681} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-Search | {CA4E628D-8567-4896-AB6B-835B221F373F} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-UserSettingsBackup-EarlyDownloader | {C675305E-51BD-5DA6-08B4-D4CB88D198F0} | 255 | 0x8000000000000000 (Microsoft-Windows-UserSettingsBackup-EarlyDownloader/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-PCW | {AABF8B86-7936-4FA2-ACB0-63127F879DBF} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnosis-PCW/Operational) |
| | (same session) | | | Microsoft-OneCore-OnlineSetup | {41862974-DA3B-4F0B-97D5-BB29FBB9B71E} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-PrintBRM | {CF3F502E-B40D-4071-996F-00981EDF938E} | 255 | 0x8000000000000000 (Microsoft-Windows-PrintBRM/Admin) |
| | (same session) | | | Microsoft-Windows-SpellChecker | {B2FCD41F-9A40-4150-8C92-B224B7D8C8AA} | 255 | 0x2000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-SoftwareRestrictionPolicies | {7D29D58A-931A-40AC-8743-48C733045548} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-User Experience Virtualization-App Agent | {1ED6976A-4171-4764-B415-7EA08BC46C51} | 255 | 0x8000000000000000 (Microsoft-User Experience Virtualization-App Agent/Operational) |
| | (same session) | | | Microsoft-Windows-RPC-Events | {F4AED7C7-A898-4627-B053-44A7CAA12FCD} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-VerifyHardwareSecurity | {F3F53C76-B06D-4F15-B412-61164A0D2B73} | 255 | 0x4000000000000000 (Microsoft-Windows-VerifyHardwareSecurity/Admin) |
| | (same session) | | | Microsoft-Windows-RemoteDesktopServices-SessionServices | {F1394DE0-32C7-4A76-A6DE-B245E48F4615} | 255 | 0x8000000000000000 (Microsoft-Windows-RemoteDesktopServices-SessionServices/Operational) |
| | (same session) | | | Microsoft-Windows-PowerShell-DesiredStateConfiguration-FileDownloadManager | {AAF67066-0BF8-469F-AB76-275590C434EE} | 255 | 0x8000000000000000 (Microsoft-Windows-PowerShell-DesiredStateConfiguration-FileDownloadManager/Operational) |
| | (same session) | | | Microsoft-Windows-Workplace Join | {76AB12D5-C986-4E60-9D7C-2A092B284CDD} | 255 | 0x8000000000000000 (Microsoft-Windows-Workplace Join/Admin) |
| | (same session) | | | Microsoft-Windows-DateTimeControlPanel | {741FC222-44ED-4BA7-98E3-F405B2D2C4B4} | 255 | 0x8000000000000000 (Microsoft-Windows-DateTimeControlPanel/Operational) |
| | (same session) | | | Microsoft-Windows-IPxlatCfg | {3E5AC668-AF52-4C15-B99B-A3E7A6616EBD} | 255 | 0x8000000000000000 (Microsoft-Windows-IPxlatCfg/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-TailoredExperiences | {1BD672B8-445E-53FC-35EF-09F53672C385} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-OOBE-Machine-DUI | {F5DBAA02-15D6-4644-A784-7032D508BF64} | 255 | 0x4000000000000000 (Microsoft-Windows-OOBE-Machine-DUI/Operational) |
| | (same session) | | | Microsoft-Windows-TaskScheduler | {DE7B24EA-73C8-4A09-985D-5BDADCFA9017} | 255 | 0x800000000000000 (Microsoft-Windows-TaskScheduler/Maintenance) |
| | (same session) | | | Microsoft-Windows-Help | {DE513A55-C345-438B-9A74-E18CAC5C5CC5} | 255 | 0x8000000000000000 (Microsoft-Windows-Help/Operational) |
| | (same session) | | | Microsoft-Windows-Application Server-Applications | {C651F5F6-1C0D-492E-8AE1-B4EFD7C9D503} | 255 | 0xc000000000000000 (Microsoft-Windows-Application Server-Applications/Admin,Microsoft-Windows-Application Server-Applications/Operational) |
| | (same session) | | | Microsoft-Windows-AppXDeployment | {8127F6D4-59F9-4ABF-8952-3E3A02073D5F} | 255 | 0x4000000000000000 (Microsoft-Windows-AppXDeployment/Operational) |
| | (same session) | | | Microsoft-Windows-BitLocker-API | {5D674230-CA9F-11DA-A94D-0800200C9A66} | 255 | 0x4000000000000000 (Microsoft-Windows-BitLocker/BitLocker Management) |
| | (same session) | | | Microsoft-Windows-ReadyBoost | {E6307A09-292C-497E-AAD6-498F68E2B619} | 255 | 0x8000000000000000 (Microsoft-Windows-ReadyBoost/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-PLA | {E4D53F84-7DE3-11D8-9435-505054503030} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnosis-PLA/Operational) |
| | (same session) | | | Microsoft-Windows-RetailDemo | {D3F29EDA-805D-428A-9902-B259B937F84B} | 255 | 0xc000000000000000 (Microsoft-Windows-RetailDemo/Admin,Microsoft-Windows-RetailDemo/Operational) |
| | (same session) | | | Microsoft-Windows-Audio | {AE4BD3BE-F36F-45B6-8D21-BDD6FB832853} | 255 | 0x8800000000000000 (Application,Microsoft-Windows-Audio/PlaybackManager) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-ImproveInkingAndTyping | {34B02AA4-BE24-55E0-4EB1-D29469A2D79C} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-WMI | {1EDEEE53-0AFE-4609-B846-D8C0B2075B1F} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-NcdAutoSetup | {EC23F986-AE2D-4269-B52F-4E20765C1A94} | 255 | 0x8000000000000000 (Microsoft-Windows-NcdAutoSetup/Operational) |
| | (same session) | | | Microsoft-Windows-Time-Service-PTP-Provider | {CFFB980E-327C-5B87-19C6-62C4C3BE2290} | 255 | 0x8000000000000000 (Microsoft-Windows-Time-Service-PTP-Provider/PTP-Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Serial | {8F9DF503-1D12-49EC-BB28-F6EC42D361D4} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-AutoEnrollment | {F0DB7EF8-B6F3-4005-9937-FEB77B9E1B43} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-SetupQueue | {A615ACB9-D5A4-4738-B561-1DF301D207F8} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-AgentConnector-FileSearch | {DAC18154-AA03-5F3B-2166-0E54DC8F5A83} | 255 | 0xc000000000000000 (Microsoft-Windows-AgentConnector-FileSearch/Operational,Microsoft-Windows-AgentConnector-FileSearch/Admin) |
| | (same session) | | | Microsoft-Windows-DAL-Provider | {7E87506F-BACE-4BF1-BC09-3A1F37045C71} | 255 | 0x8000000000000000 (Microsoft-Windows-DAL-Provider/Operational) |
| | (same session) | | | Microsoft-Windows-HostGuardianClient-Service | {5D487FAD-104B-5CA6-CA4E-14C206850501} | 255 | 0xc000000000000000 (Microsoft-Windows-HostGuardianClient-Service/Admin,Microsoft-Windows-HostGuardianClient-Service/Operational) |
| | (same session) | | | Microsoft-Windows-WLGPA | {46098845-8A94-442D-9095-366A6BCFEFA9} | 255 | 0x8000000000000000 (Microsoft-Windows-WLAN-AutoConfig/Operational) |
| | (same session) | | | Microsoft-Windows-XWizards | {777BA8FE-2498-4875-933A-3067DE883070} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-AI-Platform | {351D1697-AD06-45FF-A4CD-AD219ED337D4} | 255 | 0xc000000000000000 (Microsoft-Windows-AI-Platform/Operational,Microsoft-Windows-AI-Platform/Admin) |
| | (same session) | | | Microsoft-Windows-Diagnosis-Scripted | {E1DD7E52-621D-44E3-A1AD-0370C2B25946} | 255 | 0xc000000000000000 (Microsoft-Windows-Diagnosis-Scripted/Admin,Microsoft-Windows-Diagnosis-Scripted/Operational) |
| | (same session) | | | Microsoft-Windows-HotspotAuth | {DE095DBE-8667-4168-94C2-48CA61665ACA} | 255 | 0x4000000000000000 (Microsoft-Windows-HotspotAuth/Operational) |
| | (same session) | | | Microsoft-Windows-CloudRestoreLauncher | {DC327E90-7748-58ED-F39C-8A8987CFAC58} | 255 | 0x8000000000000000 (Microsoft-Windows-CloudRestoreLauncher/Operational) |
| | (same session) | | | Microsoft-Windows-StorageManagement-WSP-Host | {595F33EA-D4AF-4F4D-B4DD-9DACDD17FC6E} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageManagement/Operational) |
| | (same session) | | | Microsoft-Windows-Dhcp-Client | {15A7A4F8-0072-4EAB-ABAD-F98A4D666AED} | 255 | 0x4000000000000000 (Microsoft-Windows-Dhcp-Client/Admin) |
| | (same session) | | | Microsoft-Windows-ActionQueue | {0DD4D48E-2BBF-452F-A7EC-BA3DBA8407AE} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Time-Service | {06EDCFEB-0FD0-4E53-ACCA-A6F8BBF81BCB} | 255 | 0x4000000000000000 (Microsoft-Windows-Time-Service/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing | {D67FBB76-D18A-5AE3-24A3-8C1DB52D6C62} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-NetworkProvisioning | {93A19AB3-FB2C-46EB-91EF-56B0A318B983} | 255 | 0x4000000000000000 (Microsoft-Windows-NetworkProvisioning/Operational) |
| | (same session) | | | Microsoft-Windows-AgentConnector-Settings | {7AB2272B-A073-56C0-8C73-B997B9D77F2D} | 255 | 0xc000000000000000 (Microsoft-Windows-AgentConnector-Settings/Operational,Microsoft-Windows-AgentConnector-Settings/Admin) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient | {73370BD6-85E5-430B-B60A-FEA1285808A7} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-DiskDiagnosticResolver | {6B1FFE48-5B1E-4793-9F7F-AE926454499D} | 255 | 0x8000000000000000 (Microsoft-Windows-DiskDiagnosticResolver/Operational) |
| | (same session) | | | Microsoft-Windows-BranchCacheSMB | {4A933674-FB3D-4E8D-B01D-17EE14E91A3E} | 255 | 0x8000000000000000 (Microsoft-Windows-BranchCacheSMB/Operational) |
| | (same session) | | | Microsoft-Windows-WWAN-SVC-EVENTS | {3CB40AAA-1145-4FB8-B27B-7E30F0454316} | 255 | 0x4000000000000000 (Microsoft-Windows-WWAN-SVC-Events/Operational) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-ManagementAgent | {AA4C798D-D91B-4B07-A013-787F5803D6FC} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageSpaces-ManagementAgent/WHC) |
| | (same session) | | | Application-Addon-Event-Provider | {A83FA99F-C356-4DED-9FD6-5A5EB8546D68} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Worker | {51DDFA29-D5C8-4803-BE4B-2ECB715570FE} | 255 | 0xc000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin,Microsoft-Windows-Hyper-V-Worker-Operational) |
| | (same session) | | | Microsoft-Windows-SmartCard-DeviceEnum | {AAEAC398-3028-487C-9586-44EACAD03637} | 255 | 0x8000000000000000 (Microsoft-Windows-SmartCard-DeviceEnum/Operational) |
| | (same session) | | | Microsoft-Windows-EapHost | {6EB8DB94-FE96-443F-A366-5FE0CEE7FB1C} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-EapHost/Operational) |
| | (same session) | | | Microsoft-Windows-HomeGroup-ControlPanel | {134EA407-755D-4A93-B8A6-F290CD155023} | 255 | 0x8000000000000000 (Microsoft-Windows-HomeGroup Control Panel/Operational) |
| | (same session) | | | Microsoft-Windows-Audit-CVE | {85A62A0D-7E17-485F-9D4F-749A287193A6} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-PerfNet | {CAB2B8A5-49B9-4EEC-B1B0-FAC21DA05A3B} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VSmb | {7B0EA079-E3BC-424A-B2F0-E3D8478D204B} | 255 | 0xa000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin,Microsoft-Windows-Hyper-V-Worker-Operational) |
| | (same session) | | | Microsoft-Windows-NCSI | {314DE49F-CE63-4779-BA2B-D616F6963A88} | 255 | 0x4000000000000000 (Microsoft-Windows-NCSI/Operational) |
| | (same session) | | | Microsoft-Windows-DirectShow-Core | {968F313B-097F-4E09-9CDD-BC62692D138B} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-PrintService | {747EF6FD-E535-4D16-B510-42C90F6873A1} | 255 | 0x8000000000000000 (Microsoft-Windows-PrintService/Admin) |
| | (same session) | | | Windows Error Reporting | {0EAD09BD-2157-539A-8D6D-C87F95B64D70} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Security-SPP-UX-Notifications | {C4EFC9BB-2570-4821-8923-1BAD317D2D4B} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-SPP-UX-Notifications/ActionCenter) |
| | (same session) | | | Microsoft-Windows-FileHistory-Core | {B447B4DB-7780-11E0-ADA3-18A90531A85A} | 255 | 0x3000000000000000 (Microsoft-Windows-FileHistory-Core/WHC,Microsoft-Windows-FileHistory-Engine/BackupLog) |
| | (same session) | | | Microsoft-Windows-Hyper-V-DynMem | {B1D080A6-F3A5-42F6-B6F1-B9FD86C088DA} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-EapMethods-RasTls | {9CC0413E-5717-4AF5-82EB-6103D8707B45} | 255 | 0x8000000000000000 (Microsoft-Windows-EapMethods-RasTls/Operational) |
| | (same session) | | | Microsoft-Windows-User Profiles Service | {89B1E9F0-5AFF-44A6-9B44-0A07A7CE5845} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-User Profile Service/Operational) |
| | (same session) | | | Microsoft-User Experience Virtualization-SQM Uploader | {57003E21-269B-4BDC-8434-B3BF8D57D2D5} | 255 | 0x8000000000000000 (Microsoft-User Experience Virtualization-SQM Uploader/Operational) |
| | (same session) | | | Microsoft-Windows-Spellchecking-Host | {1BDA2AB1-BBC1-4ACB-A849-C0EF2B249672} | 255 | 0x4000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Resource-Exhaustion-Resolver | {91F5FB12-FDEA-4095-85D5-614B495CD9DE} | 255 | 0x8000000000000000 (Microsoft-Windows-Resource-Exhaustion-Resolver/Operational) |
| | (same session) | | | Microsoft-Windows-Setup | {75EBC33E-997F-49CF-B49F-ECC50184B75D} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Compat-Appraiser | {442C11C5-304B-45A4-AE73-DC2194C4E876} | 255 | 0x4000000000000000 (Microsoft-Windows-Compat-Appraiser/Operational) |
| | (same session) | | | Microsoft-Windows-WorkFolders | {34A3697E-0F10-4E48-AF3C-F869B5BABEBB} | 255 | 0x9000000000000000 (Microsoft-Windows-WorkFolders/Operational,Microsoft-Windows-WorkFolders/WHC) |
| | (same session) | | | IPF | {D3CB85D1-D61C-4BCF-9674-7910EE54D6AF} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Gaming-Services | {BC1BDB57-71A2-581A-147B-E0B49474A2D4} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-Wired-AutoConfig | {B92CF7FD-DC10-4C6B-A72D-1613BF25E597} | 255 | 0x8000000000000000 (Microsoft-Windows-Wired-AutoConfig/Operational) |
| | (same session) | | | Microsoft-Windows-FileHistory-Engine | {B447B4DE-7780-11E0-ADA3-18A90531A85A} | 255 | 0x2000000000000000 (Microsoft-Windows-FileHistory-Engine/BackupLog) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-CredentialRoaming | {89A2278B-C662-4AFF-A06C-46AD3F220BCA} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Immersive-Shell-API | {5F0E257F-C224-43E5-9555-2ADCB8540A58} | 255 | 0x1000000000000000 (Microsoft-Windows-CoreApplication/Operational) |
| | (same session) | | | Microsoft-Windows-TenantRestrictions | {4053FADA-178B-5AA8-746B-7CF8538B5118} | 255 | 0x8000000000000000 (Microsoft-Windows-TenantRestrictions/Operational) |
| | (same session) | | | Microsoft-Windows-UI-Search | {D8965FCF-7397-4E0E-B750-21A4580BD880} | 255 | 0x4000000000000000 (Microsoft-Windows-SearchUI/Operational) |
| | (same session) | | | Application Hang | {C631C3DC-C676-59E4-2DB3-5C0AF00F9675} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Deplorch | {B9DA9FE6-AE5F-4F3E-B2FA-8E623C11DC75} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-FileHistory-EventListener | {B447B4DF-7780-11E0-ADA3-18A90531A85A} | 255 | 0x2000000000000000 (Microsoft-Windows-FileHistory-Engine/BackupLog) |
| | (same session) | | | Microsoft-Windows-Folder Redirection | {7D7B0C39-93F6-4100-BD96-4DDA859652C5} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-Folder Redirection/Operational) |
| | (same session) | | | Microsoft-Windows-ApplicationExperienceInfrastructure | {5EC13D8E-4B3F-422E-A7E7-3121A1D90C7A} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-CAPI2 | {5BBCA4A8-B209-48DC-A8C7-B23D3E5216FB} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 255 | 0x4000000000000000 (Microsoft-Windows-Winlogon/Operational) |
| | (same session) | | | Microsoft-Windows-Windows Firewall With Advanced Security | {D1BC9AFF-2ABF-4D71-9146-ECB2A986EB85} | 255 | 0x8400000000000000 (Microsoft-Windows-Windows Firewall With Advanced Security/Firewall,Microsoft-Windows-Windows Firewall With Advanced Security/FirewallDiagnostics) |
| | (same session) | | | Microsoft-Windows-HostGuardianService-Client | {7DEE1FDC-FFA8-4087-912A-95189D6A2D7F} | 255 | 0xc000000000000000 (Microsoft-Windows-HostGuardianService-Client/Admin,Microsoft-Windows-HostGuardianService-Client/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Debug | {EDED5085-79D0-4E31-9B4E-4299B78CBEEB} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-All-User-Install-Agent | {D2E990DA-8504-4702-A5E5-367FC2F823BF} | 255 | 0x8000000000000000 (Microsoft-Windows-All-User-Install-Agent/Admin) |
| | (same session) | | | Microsoft-Windows-PowerShell | {A0C1853B-5C40-4B15-8766-3CF1C58F985A} | 255 | 0x9000000000000000 (Microsoft-Windows-PowerShell/Operational,Microsoft-Windows-PowerShell/Admin) |
| | (same session) | | | Microsoft-Windows-Install-Agent | {E0C6F6DE-258A-50E0-AC1A-103482D118BC} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-WMPNSS-Service | {6A2DC7C1-930A-4FB5-BB44-80B30AEBED6C} | 255 | 0x2000000000000000 (Microsoft-Windows-WMPNSS-Service/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-Scheduled | {40AB57C2-1C53-4DF9-9324-FF7CF898A02C} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnosis-Scheduled/Operational) |
| | (same session) | | | Microsoft-Windows-EFS | {3663A992-84BE-40EA-BBA9-90C7ED544222} | 255 | 0x6000000000000000 (Microsoft-Windows-EFS/Operational,Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Integration | {2B74A015-3873-4C56-9928-EA80C58B2787} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-UAC | {E7558269-3FA5-46ED-9F4D-3C6E282DDE55} | 255 | 0x8000000000000000 (Microsoft-Windows-UAC/Operational) |
| | (same session) | | | Microsoft-Windows-UserSettingsBackup-BackupUnitProcessor | {DC84BBF4-CDED-56EF-BF3B-E2051D5589D5} | 255 | 0x8000000000000000 (Microsoft-Windows-UserSettingsBackup-BackupUnitProcessor/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-DiagnosticData | {D3610DCA-4501-5A5D-21A7-30CA91130711} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-KnownFolders | {8939299F-2315-4C5C-9B91-ABB86AA0627D} | 255 | 0x8000000000000000 (Microsoft-Windows-Known Folders API Service) |
| | (same session) | | | Microsoft-Windows-AssignedAccess | {8530DB6E-51C0-43D6-9D02-A8C2088526CD} | 255 | 0x4000000000000000 (Microsoft-Windows-AssignedAccess/Admin) |
| | (same session) | | | Microsoft-Windows-OneBackup | {72561CF0-C85C-4F78-9E8D-CBA9093DF62D} | 255 | 0x8000000000000000 (Microsoft-Windows-OneBackup/Debug) |
| | (same session) | | | Microsoft-Windows-Iphlpsvc | {66A5C15C-4F8E-4044-BF6E-71D896038977} | 255 | 0x4000000000000000 (Microsoft-Windows-Iphlpsvc/Operational) |
| | (same session) | | | Microsoft-Windows-WER-PayloadHealth | {4AFDDFDE-002D-51AC-C109-C3B7897858D0} | 255 | 0x8000000000000000 (Microsoft-Windows-WER-PayloadHealth/Operational) |
| | (same session) | | | Microsoft-Windows-WebAuthN | {3AE1EA61-C002-47FB-B06C-4022A8C98929} | 255 | 0xd000000000000000 (Microsoft-Windows-WebAuthN/Operational,Synced-Passkey-Provider/Operatonal,Plugin-Passkey-Providers/Operational) |
| | (same session) | | | Microsoft-Windows-WMI-Activity | {1418EF04-B0B4-4623-BF7E-D74AB47BBDAA} | 255 | 0x4000000000000000 (Microsoft-Windows-WMI-Activity/Operational) |
| | (same session) | | | Microsoft-Windows-DeliveryOptimization | {F8AD09BA-419C-5134-1750-270F4D0FB889} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-SynthStor | {EDACD782-2564-4497-ADE6-7199377850F2} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-EapMethods-Ttls | {D710D46C-235D-4798-AC20-9F83E1DCD557} | 255 | 0x8000000000000000 (Microsoft-Windows-EapMethods-Ttls/Operational) |
| | (same session) | | | Microsoft-Windows-Video-For-Windows | {712ABB2D-D806-4B42-9682-26DA01D8B307} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-DeviceSync | {09EC9687-D7AD-40CA-9C5E-78A04A5AE993} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceSync/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-EmulatedNic | {09242393-1349-4F4D-9FD7-59CC79F553CE} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-Security-Audit-Configuration-Client | {08466062-AED4-4834-8B04-CDDB414504E5} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-Audit-Configuration-Client/Operational) |
| | (same session) | | | Microsoft-Windows-Shell-Core | {30336ED4-E327-447C-9DE0-51B652C86108} | 255 | 0x7800000000000000 (Microsoft-Windows-Shell-Core/ActionCenter,Microsoft-Windows-Shell-Core/Operational,Microsoft-Windows-Shell-Core/AppDefaults,Microsoft-Windows-Shell-Core/LogonTasksChannel) |
| | (same session) | | | Microsoft-Windows-AppModel-Exec | {EB65A492-86C0-406A-BACE-9912D595BD69} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-BrokerInfrastructure | {E6835967-E0D2-41FB-BCEC-58387404E25A} | 255 | 0x4000000000000000 (Microsoft-Windows-BackgroundTaskInfrastructure/Operational) |
| | (same session) | | | Microsoft-Windows-User-Loader | {B059B83F-D946-4B13-87CA-4292839DC2F2} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-User-Loader/Operational) |
| | (same session) | | | Microsoft-Windows-ShellCommon-StartLayoutPopulation | {97CA8142-10B1-4BAA-9FBB-70A7D11231C3} | 255 | 0x4000000000000000 (Microsoft-Windows-ShellCommon-StartLayoutPopulation/Operational) |
| | (same session) | | | Microsoft-Windows-TZSync | {3527CB55-1298-49D4-AB94-1243DB0FCAFF} | 255 | 0x4000000000000000 (Microsoft-Windows-TZSync/Operational) |
| | (same session) | | | Microsoft-Windows-SMBWitnessClient | {32254F6C-AA33-46F0-A5E3-1CBCC74BF683} | 255 | 0xc000000000000000 (Microsoft-Windows-SMBWitnessClient/Admin,Microsoft-Windows-SMBWitnessClient/Informational) |
| | (same session) | | | Microsoft-Windows-TerminalServices-ClientActiveXCore | {28AA95BB-D444-4719-A36F-40462168127E} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-TerminalServices-RDPClient/Operational) |
| | (same session) | | | DPTFHELPER | {251DF2F5-DADB-4F41-B907-5638AA2E048A} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Security-SPP-UX-GenuineCenter-Logging | {FB829150-CD7D-44C3-AF5B-711A3C31CEDC} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-SPP-UX-GenuineCenter-Logging/Operational) |
| | (same session) | | | Microsoft-Windows-DHCPv6-Client | {6A1F2B00-6A90-4C38-95A5-5CAB3B056778} | 255 | 0x8000000000000000 (Microsoft-Windows-Dhcpv6-Client/Admin) |
| | (same session) | | | Microsoft-Windows-WDAG-PolicyEvaluator-CSP | {64A98C25-9E00-404E-84AD-6700DFE02529} | 255 | 0x8000000000000000 (Microsoft-Windows-WDAG-PolicyEvaluator-CSP/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-Activity-History-Privacy-Settings | {63DD5DFB-2488-5E1F-7895-D49FF5BC7125} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-IPMIProvider | {2A45D52E-BBF3-4843-8E18-B356ED5F6A65} | 255 | 0x8000000000000000 (HardwareEvents) |
| | (same session) | | | Microsoft-Windows-System-Restore | {126CDB97-D346-4894-8A34-658DA5EEA1B6} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-StorageSettings | {E934E6DD-62BE-55D8-1CC8-416D0039498B} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageSettings/Diagnostic) |
| | (same session) | | | Microsoft-Windows-HostGuardianService-CA | {9FB3388C-A54C-4E98-BDD1-445A82ED4BF7} | 255 | 0xc000000000000000 (Microsoft-Windows-HostGuardianService-CA/Admin,Microsoft-Windows-HostGuardianService-CA/Operational) |
| | (same session) | | | Microsoft-Windows-PerceptionSensorDataService | {85BE49EA-38F1-4547-A604-80060202FB27} | 255 | 0x8000000000000000 (Microsoft-Windows-PerceptionSensorDataService/Operational) |
| | (same session) | | | Microsoft-Windows-ParentalControls | {01090065-B467-4503-9B28-533766761087} | 255 | 0x8000000000000000 (Microsoft-Windows-ParentalControls/Operational) |
| 8 | EventLog-System | Running | Trace | Microsoft-Windows-Kernel-Prm | {B931ED29-66F4-576E-0579-0B8818A5DC6B} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-PRM/Operational) |
| | (same session) | | | Microsoft-Windows-FunctionDiscoveryHost | {538CBBAD-4877-4EB2-B26E-7CAEE8F0F8CB} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Subsys-SMSS | {43E63DA5-41D1-4FBF-ADED-1BBED98FDD1D} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-General | {A68CA8B7-004F-D7B6-A698-07E2DE0F1F5D} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-FilterManager | {F3C5E28E-63F6-49C7-A204-E48A1BC4B09D} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PersistentMemory-PmemDisk | {0FA2EE03-1FEB-5057-3BB3-EB25521B8482} | 255 | 0x9000000000000000 (System,Microsoft-Windows-PersistentMemory-PmemDisk/Operational) |
| | (same session) | | | Microsoft-Windows-WLAN-AutoConfig | {9580D7DD-0379-4658-9870-D5BE7D52D6DE} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DriverProxy | {45C0E4CB-5120-5F84-0418-8A18ED702E9A} | 255 | 0x4000000000000000 (Microsoft-Windows-DriverProxy/Operational) |
| | (same session) | | | Microsoft-Windows-OfflineFiles | {95353826-4FBE-41D4-9C42-F521C6E86360} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-EnhancedPhishingProtection-Events | {E8ABC5FB-BF87-5462-278D-1B5E18775A8F} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-NDIS | {CDEAD503-17F5-4A3E-B7AE-DF8CC2902EB9} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-PnP | {9C205A39-1250-487D-ABD7-E831C6290539} | 255 | 0xc300000000000000 (System,Microsoft-Windows-Kernel-PnP/Configuration,Microsoft-Windows-Kernel-PnP/Driver Watchdog,Microsoft-Windows-Kernel-PnP/Device Management) |
| | (same session) | | | Microsoft-Windows-USB-UCMUCSICX | {569D11AA-5068-5EE5-DA22-CE541C0B1481} | 255 | 0x8000000000000000 (Microsoft-Windows-USB-UCMUCSICX/Operational) |
| | (same session) | | | Application Popup | {47BFA2B7-BD54-4FAC-B70B-29021084CA8F} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PCRPF | {5909C524-5E57-5275-803F-DDB7B74C52F2} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-LiveDump | {BEF2AA8E-81CD-11E2-A7BB-5EAC6188709B} | 255 | 0x4000000000000000 (Microsoft-Windows-Kernel-LiveDump/Operational) |
| | (same session) | | | Microsoft-Windows-Containers-Wcifs | {AEC5C129-7C10-407D-BE97-91A042C61AAA} | 255 | 0x8000000000000000 (Microsoft-Windows-Containers-Wcifs/Operational) |
| | (same session) | | | Microsoft-Windows-WerKernel | {87A623F0-8DB5-5C11-7C80-A2EBBCBE5189} | 255 | 0x8000000000000000 (Microsoft-Windows-WerKernel/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Cache | {A2D34BF1-70AB-5B21-C819-5A0DD42748FD} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-Cache/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-ShimEngine | {0BF2FB94-7B60-4B4D-9766-E82F658DF540} | 255 | 0x4000000000000000 (Microsoft-Windows-Kernel-ShimEngine/Operational) |
| | (same session) | | | Microsoft-Windows-TCPIP | {2F07E2EE-15DB-40F1-90EF-9D7BA282188A} | 255 | 0x4000000000000000 (Microsoft-Windows-TCPIP/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Dump | {17D2A329-4539-5F4D-3435-F510634CE3B9} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-Dump/Operational) |
| | (same session) | | | Microsoft-Windows-WER-SystemErrorReporting | {ABCE23E7-DE45-4366-8631-84FA6C525952} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-I3C-HIDI3C | {86E9A36C-24F5-5ACB-413B-20A31041F855} | 255 | 0x4000000000000000 |
| | (same session) | | | Microsoft-Windows-Diagnostics-Performance | {CFC18EC0-96B1-4EBA-961B-622CAEE05B0A} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnostics-Performance/Operational) |
| | (same session) | | | Microsoft-Windows-WHEA-Logger | {C26C4F3C-3F66-4E99-8F8A-39405CFED220} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-ResetEng | {A4445C76-ED85-C8A3-02C1-532A38614A9E} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorageManagement-PartUtil | {93DB76C2-63AB-5DE1-88B3-C068686675B8} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageManagement-PartUtil/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Hypervisor | {52FC89F8-995E-434C-A91E-199986449890} | 255 | 0xe000000000000000 (System,Microsoft-Windows-Hyper-V-Hypervisor-Admin,Microsoft-Windows-Hyper-V-Hypervisor-Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-WDI | {2FF3E6B7-CB90-4700-9621-443F389734ED} | 255 | 0x2000000000000000 (Microsoft-Windows-Kernel-WDI/Operational) |
| | (same session) | | | Microsoft-Windows-UAC-FileVirtualization | {C02AFC2B-E24E-4449-AD76-BCC2C2575EAD} | 255 | 0x8000000000000000 (Microsoft-Windows-UAC-FileVirtualization/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-IO | {ABF1F586-2E50-4BA8-928D-49044E6F0DB7} | 255 | 0xc000000000000000 (Microsoft-Windows-Kernel-IO/Operational,System) |
| | (same session) | | | Microsoft-Windows-Kernel-WHEA | {7B563579-53C8-44E7-8236-0F87B9FE6594} | 255 | 0xe000000000000000 (System,Microsoft-Windows-Kernel-WHEA/Errors,Microsoft-Windows-Kernel-WHEA/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VmSwitch | {67DC0D66-3695-47C0-9642-33F76F7BD7AD} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Hyper-V-VmSwitch-Operational) |
| | (same session) | | | Microsoft-Windows-KernelStreaming | {548C4417-CE45-41FF-99DD-528F01CE0FE1} | 255 | 0x8000000000000000 (Microsoft-Windows-KernelStreaming/Operational) |
| | (same session) | | | Microsoft-Windows-Eventlog | {FC65DDD8-D6EF-4962-83D5-6E5CFE9CE148} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-WPDClassInstaller | {AD5162D8-DAF0-4A25-88A7-01CBEB33902E} | 255 | 0x8000000000000000 (Microsoft-Windows-WPD-ClassInstaller/Operational) |
| | (same session) | | | Microsoft-Windows-AccelLib-AccelCx | {9C4CF201-DD11-5E35-9DE5-2C2146832011} | 255 | 0x8000000000000000 (Microsoft-Windows-AccelLib-AccelCx/Operational) |
| | (same session) | | | Microsoft-Windows-Spell-Checking | {D0E22EFC-AC66-4B25-A72D-382736B5E940} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-Api | {BCF0C6A7-6130-5208-F27D-FA77A91F12DF} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageSpaces-Api/Operational) |
| | (same session) | | | Microsoft-Windows-NvmeDisk | {9799276C-FB04-47E8-845E-36946045C218} | 255 | 0x2000000000000000 (Microsoft-Windows-Storage-NvmeDisk/Operational) |
| | (same session) | | | NetJoin | {9741FD4E-3757-479F-A3C6-FC49F6D5EDD0} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Security-UserConsentVerifier | {40783728-8921-45D0-B231-919037B4B4FD} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-UserConsentVerifier/Audit) |
| | (same session) | | | Microsoft-Windows-ReFS | {CD9C6198-BF73-4106-803B-C17D26559018} | 255 | 0xc000000000000000 (System,Microsoft-Windows-ReFS/Operational) |
| | (same session) | | | Microsoft-Windows-Security-Isolation-BrokeringFileSystem | {CD8B60A0-2A19-5EB9-564F-6154E2D987F4} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-NetworkBridge | {A67075C2-3E39-4109-B6CD-6D750058A731} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DeviceAssociationService | {56C71C31-CFBD-4CDD-8559-505E042BBBE1} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-NdisImPlatformEventProvider | {11C5D8AD-756A-42C2-8087-EB1B4A72A846} | 255 | 0x8000000000000000 (Microsoft-Windows-NdisImPlatform/Operational) |
| | (same session) | | | Microsoft-Windows-TerminalServices-LocalSessionManager | {5D896912-022D-40AA-A3A8-4FA5515C76D7} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DeviceSetupManager | {FCBB06BB-6A2A-46E3-ABAA-246CB4E508B2} | 255 | 0xc000000000000000 (Microsoft-Windows-DeviceSetupManager/Operational,Microsoft-Windows-DeviceSetupManager/Admin) |
| | (same session) | | | Microsoft-Windows-LAPS | {4FCC72A9-D7CA-5DD2-8D34-6F41A0CDB7E0} | 255 | 0x8000000000000000 (Microsoft-Windows-LAPS/Operational) |
| | (same session) | | | Microsoft-Windows-ZTDNS | {8507CD07-F18B-54F0-B871-23C43A5BF118} | 255 | 0x3000000000000000 (Microsoft-Windows-ZTDNS/BlockedConnections,System) |
| | (same session) | | | Microsoft-Windows-Kernel-Clipboard | {FA8B6373-5A3D-5411-8D69-FA704C43D68C} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-Clipboard/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-DPS | {6BBA3851-2C7E-4DEA-8F54-31E5AFD029E3} | 255 | 0x4000000000000000 (Microsoft-Windows-Diagnosis-DPS/Operational) |
| | (same session) | | | Microsoft-Windows-DiskDiagnostic | {E670A5A2-CE74-4AB4-9347-61B815319F4C} | 255 | 0xc000000000000000 (System,Microsoft-Windows-DiskDiagnostic/Operational) |
| | (same session) | | | Microsoft-Windows-Wininit | {206F6DEA-D3C5-4D10-BC72-989F03C8B84B} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-SetupPlatform | {530FB9B9-C515-4472-9313-FB346F9255E3} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Volsnap | {CB017CD2-1F37-4E65-82BC-3E91F6A37559} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-CPU-Starvation | {7F54CA8A-6C72-5CBC-B96F-D0EF905B8BCE} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-CPU-Starvation/Operational) |
| | (same session) | | | Microsoft-Windows-StateRepository | {89592015-D996-4636-8F61-066B5D4DD739} | 255 | 0x1000000000000000 (Microsoft-Windows-StateRepository/Restricted) |
| | (same session) | | | Microsoft-Windows-Diagnostics-Networking | {36C23E18-0E66-11D9-BBEB-505054503030} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-UserModePowerService | {CE8DEE0B-D539-4000-B0F8-77BED049C590} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Intel-GFX-Info | {F70D4BE7-78E4-4EDF-91A9-0C1341D500DB} | 255 | 0xc000000000000000 (Intel-GFX-Info/Application,Intel-GFX-Info/System) |
| | (same session) | | | Microsoft-User Experience Virtualization-Agent Driver | {DE29CF61-5EE6-43FF-9AAC-959C4E13CC6C} | 255 | 0x8000000000000000 (Microsoft-User Experience Virtualization-Agent Driver/Operational) |
| | (same session) | | | Microsoft-Windows-StartupRepair | {C914F0DF-835A-4A22-8C70-732C9A80C634} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorPort | {C4636A1E-7986-4646-BF10-7BC3B4A76E8E} | 255 | 0xa00000000000000 (Microsoft-Windows-Storage-Storport/Operational,Microsoft-Windows-Storage-Storport/Health) |
| | (same session) | | | Microsoft-AppV-Client | {E4F68870-5AE8-4E5B-9CE7-CA9ED75B0245} | 255 | 0xc000000000000000 (Microsoft-AppV-Client/Admin,Microsoft-AppV-Client/Operational) |
| | (same session) | | | Microsoft-Windows-CorruptedFileRecovery-Client | {BA093605-3909-4345-990B-26B746ADEE0A} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Ntfs | {DD70BC80-EF44-421B-8AC3-CD31DA613A4E} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-EnhancedStorage-EhStorTcgDrv | {AA3AA23B-BB6D-425A-B58C-1D7E37F5D02A} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-SCPNP | {9F650C63-9409-453C-A652-83D7185A2E83} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Compute | {17103E3F-3C6E-4677-BB17-3B267EB5BE57} | 255 | 0xc000000000000000 (Microsoft-Windows-Hyper-V-Compute-Admin,Microsoft-Windows-Hyper-V-Compute-Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-StorageVSP | {10B3D268-9782-49A4-AACC-A93C5482CB6F} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-StorageVSP-Admin) |
| | (same session) | | | Microsoft-Windows-WindowsUpdateClient | {945A8954-C147-4ACD-923F-40C45405A658} | 255 | 0xc000000000000000 (System,Microsoft-Windows-WindowsUpdateClient/Operational) |
| | (same session) | | | Service Control Manager | {555908D1-A6D7-4695-8E1E-26931D2012F4} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Deduplication | {F9FE3908-44B8-48D9-9A32-5A763FF5ED79} | 255 | 0xe000000000000000 (Microsoft-Windows-Deduplication/Operational,Microsoft-Windows-Deduplication/Scrubbing,Microsoft-Windows-Deduplication/Diagnostic) |
| | (same session) | | | Microsoft-Windows-Firewall | {E595F735-B42A-494B-AFCD-B68666945CD3} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Ntfs | {3FF37A1C-A68D-4D6E-8C9B-F79E8B16C482} | 255 | 0xe000000000000000 (System,Microsoft-Windows-Ntfs/Operational,Microsoft-Windows-Ntfs/WHC) |
| | (same session) | | | Microsoft-Windows-Security-LessPrivilegedAppContainer | {45EEC9E5-4A1B-5446-7AD8-A4AB1313C437} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-LessPrivilegedAppContainer/Operational) |
| | (same session) | | | Microsoft-Windows-DNS-Client | {1C95126E-7EEA-49A9-A3FE-A378B03DDB4D} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-ReFS-v1 | {059F0F37-910E-4FF0-A7EE-AE8D49DD319B} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Security-Mitigations | {FAE10392-F0AF-4AC0-B8FF-9F4D920C3CDF} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-Mitigations/KernelMode) |
| | (same session) | | | Microsoft-Windows-Hyper-V-ComputeLib | {AF7FD3A7-B248-460C-A9F5-FEC39EF8468C} | 255 | 0xc000000000000000 (Microsoft-Windows-Hyper-V-Compute-Admin,Microsoft-Windows-Hyper-V-Compute-Operational) |
| | (same session) | | | Microsoft-Windows-USB-USBHUB3 | {AC52AD17-CC01-4F85-8DF5-4DCE4333C99B} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PersistentMemory-Nvdimm | {A7F2235F-BE51-51ED-DECF-F4498812A9A2} | 255 | 0x9000000000000000 (System,Microsoft-Windows-PersistentMemory-Nvdimm/Operational) |
| | (same session) | | | Microsoft-Windows-DxgKrnl | {802EC45A-1E99-4B83-9920-87C98277BA9D} | 255 | 0xc00000000000000 (Microsoft-Windows-DxgKrnl-Admin,Microsoft-Windows-DxgKrnl-Operational) |
| | (same session) | | | Microsoft-Windows-Bluetooth-BthLEPrepairing | {4AF188AC-E9C4-4C11-B07B-1FABC07DFEB2} | 255 | 0xc000000000000000 (Microsoft-Windows-Bluetooth-BthLEPrepairing/Operational,System) |
| | (same session) | | | Microsoft-Windows-TPM-WMI | {7D5387B0-CBE0-11DA-A94D-0800200C9A66} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-Driver | {595F7F52-C90A-4026-A125-8EB5E083F15E} | 255 | 0xc000000000000000 (Microsoft-Windows-StorageSpaces-Driver/Operational,Microsoft-Windows-StorageSpaces-Driver/Diagnostic) |
| | (same session) | | | Microsoft-Windows-Power-Meter-Polling | {306C4E0B-E148-543D-315B-C618EB93157C} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-WindowsToGo-StartupOptions | {2E6CB42E-161D-413B-A6C1-84CA4C1E5890} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-XDV | {F029AC39-38F0-4A40-B7DE-404D244004CB} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-HAL | {63D1E632-95CC-4443-9312-AF927761D52A} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-SMBClient | {988C59C5-0A1C-45B6-A555-0C62276E327D} | 255 | 0x2700000000000000 (Microsoft-Windows-SMBClient/Operational,Microsoft-Windows-SmbClient/Connectivity,Microsoft-Windows-SmbClient/Security,Microsoft-Windows-SmbClient/Audit) |
| | (same session) | | | Microsoft-Windows-Crypto-DPAPI | {89FE8F40-CDCE-464E-8217-15EF97D4C7C3} | 255 | 0xc000000000000000 (Microsoft-Windows-Crypto-DPAPI/Operational,Microsoft-Windows-Crypto-DPAPI/BackUpKeySvc) |
| | (same session) | | | winsrvext | {2B9537F0-4A90-557B-1313-D0CE2827A94A} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | LsaSrv | {199FE037-2B82-40A9-82AC-E1D46C792B99} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-EventCollector | {B977CF02-76F6-DF84-CC1A-6A4B232322B6} | 255 | 0x4800000000000000 (System,Microsoft-Windows-EventCollector/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Guest-Drivers-Dynamic-Memory | {BA2FFB5C-E20A-4FB9-91B4-45F61B4B66A0} | 255 | 0x800000000000000 (Microsoft-Windows-Hyper-V-Guest-Drivers/Admin) |
| | (same session) | | | Microsoft-Windows-SPB-ClassExtension | {72CD9FF7-4AF8-4B89-AEDE-5F26FDA13567} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-I3C-I3CHostManifested | {13CD5ED8-F66E-4662-9A63-665B30592158} | 255 | 0x8000000000000000 (Microsoft-Windows-I3C-I3CHostManifested/Operational) |
| | (same session) | | | Microsoft-Windows-Directory-Services-SAM | {0D4FDC09-8C27-494A-BDA0-505E4FD8ADAE} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Devices-Background | {64EF2B1C-4AE1-4E64-8599-1636E441EC88} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Program-Compatibility-Assistant | {4CB314DF-C11F-47D7-9C04-65FB0051561B} | 255 | 0x1000000000000000 (Microsoft-Windows-Program-Compatibility-Assistant/CompatAfterUpgrade) |
| | (same session) | | | Microsoft-Windows-Configuration-Change-Monitor | {A148CF02-BE6D-5F08-94E3-B68DE60D8422} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-Hyper-V-Netvsc | {152FBE4B-C7AD-4F68-BADA-A4FCC1464F6C} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-AppLocker | {CBDA4DBF-8D5D-4F69-9578-BE14AA540D22} | 255 | 0xa000000000000000 (Microsoft-Windows-AppLocker/EXE and DLL,Microsoft-Windows-AppLocker/Packaged app-Execution) |
| | (same session) | | | Microsoft-Windows-TerminalServices-RemoteConnectionManager | {C76BAA63-AE81-421C-B425-340B4B24157F} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-AppXDeployment-Server | {3F471139-ACB7-4A01-B7A7-FF5DA4BA2D43} | 255 | 0x1000000000000000 (Microsoft-Windows-AppXDeploymentServer/Restricted) |
| | (same session) | | | Microsoft-Windows-Backup | {1DB28F2E-8F80-4027-8C5A-A11F7F10F62D} | 255 | 0x4000000000000000 (Microsoft-Windows-Backup) |
| | (same session) | | | Microsoft-Windows-UserPnp | {96F4A050-7E31-453C-88BE-9634F4E02139} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DiskDiagnosticDataCollector | {E104FB41-6B04-4F3A-B47D-F0DF2F02B954} | 255 | 0x8000000000000000 (Microsoft-Windows-DiskDiagnosticDataCollector/Operational) |
| | (same session) | | | Microsoft-Windows-Containers-BindFlt | {FC4E8F51-7A04-4BAB-8B91-6321416F72AB} | 255 | 0x8000000000000000 (Microsoft-Windows-Containers-BindFlt/Operational) |
| | (same session) | | | Microsoft-Windows-SMBServer | {D48CE617-33A2-4BC3-A5C7-11AA4F29619E} | 255 | 0x2e00000000000000 (Microsoft-Windows-SMBServer/Operational,Microsoft-Windows-SMBServer/Security,Microsoft-Windows-SMBServer/Connectivity,Microsoft-Windows-SMBServer/Audit) |
| | (same session) | | | Microsoft-Windows-Biometrics | {A0E3D8EA-C34F-4419-A1DB-90435B8B21D0} | 255 | 0x8000000000000000 (Microsoft-Windows-Biometrics/Operational) |
| | (same session) | | | Microsoft-Windows-ResourcePublication | {74C2135F-CC76-45C3-879A-EF3BB1EEAF86} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-IsolatedUserMode | {73A33AB2-1966-4999-8ADD-868C41415269} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-exFAT-SQM | {494E7A3D-8DB9-4EC4-B43E-2844AF6E38D6} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PCI | {1A9443D4-B099-44D6-8EB1-829B9C2FE290} | 255 | 0x4000000000000000 (Microsoft-Windows-PCI/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 255 | 0x9000000000000000 (System,Microsoft-Windows-Kernel-Power/Thermal-Operational) |
| | (same session) | | | Microsoft-Windows-WindowsBackup | {01979C6A-42FA-414C-B8AA-EEE2C8202018} | 255 | 0x8000000000000000 (Microsoft-Windows-WindowsBackup/ActionCenter) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VID | {5931D877-4860-4EE7-A95C-610A5F0D1407} | 255 | 0x4000000000000000 (Microsoft-Windows-Hyper-V-VID-Admin) |
| | (same session) | | | Microsoft-Windows-Windows Defender | {11CD958A-C507-4EF3-B3F2-5FD9DFBD2C78} | 255 | 0xc000000000000000 (Microsoft-Windows-Windows Defender/Operational,Microsoft-Windows-Windows Defender/WHC) |
| | (same session) | | | Microsoft-Windows-USB-CCID | {F708C483-4880-11E6-9121-5CF37068B67B} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-SPB-HIDI2C | {991F8FE6-249D-44D6-B93D-5A3060C1DEDB} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-HttpEvent | {7B6BC78C-898B-4170-BBF8-1A469EA43FC5} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-GPIO-ClassExtension | {55AB77F6-FA04-43EF-AF45-688FBF500482} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-USB-USB4DeviceRouter-EventLogs | {D07E8C3F-78FB-4C22-B77C-2203D00BFDF3} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-NdisImPlatformSysEvtProvider | {62DE9E48-90C6-4755-8813-6A7D655B0802} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-NetworkProvider | {1E9A4978-78C2-441E-8858-75B5D1326BC5} | 255 | 0xc000000000000000 (System,Microsoft-Windows-NetworkProvider/Operational) |
| | (same session) | | | Microsoft-Windows-SpellChecker | {B2FCD41F-9A40-4150-8C92-B224B7D8C8AA} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Config | {02F3A5E3-E742-4720-85A5-F64C4184E511} | 255 | 0xc000000000000000 (Microsoft-Windows-Hyper-V-Config-Admin,Microsoft-Windows-Hyper-V-Config-Operational) |
| | (same session) | | | Microsoft-Windows-DeviceUpdateAgent | {E8F9AF91-AFBE-5A03-DFEC-5D591686326C} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceUpdateAgent/Operational) |
| | (same session) | | | Microsoft-Windows-TaskScheduler | {DE7B24EA-73C8-4A09-985D-5BDADCFA9017} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-BitLocker-API | {5D674230-CA9F-11DA-A94D-0800200C9A66} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Bits-Client | {EF1CC15B-46C1-414E-BB95-E76B077BD51E} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Bits-Client/Operational) |
| | (same session) | | | Microsoft-Windows-DeviceGuard | {F717D024-F5B4-4F03-9AB9-331B2DC38FFB} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceGuard/Operational) |
| | (same session) | | | Microsoft-Windows-EnhancedStorage-ClassDriver | {F6CF91BE-E7D7-57D6-2A3D-278CA406D190} | 255 | 0x8000000000000000 (Microsoft-Windows-EnhancedStorage-EhStorClass/Operational) |
| | (same session) | | | Microsoft-Windows-VHDMP | {E2816346-87F4-4F85-95C3-0C79409AA89D} | 255 | 0x8000000000000000 (Microsoft-Windows-VHDMP-Operational) |
| | (same session) | | | Microsoft-Windows-StorageVolume | {C8127B86-E611-5638-63F4-AE37539084D2} | 255 | 0xc000000000000000 (Microsoft-Windows-StorageVolume/Operational,Microsoft-Windows-StorageVolume/Diagnostic) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-Lifecycle-System | {BC0669E1-A10D-4A78-834E-1CA3C806C93B} | 255 | 0x8000000000000000 (Microsoft-Windows-CertificateServicesClient-Lifecycle-System/Operational) |
| | (same session) | | | Microsoft-Windows-Devices-AccessBroker | {64FB8D23-F0B6-5D2D-B1F6-488303C1761F} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Serial-ClassExtension | {47BC9477-A8BA-452E-B951-4F2ED3593CF9} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Audio | {AE4BD3BE-F36F-45B6-8D21-BDD6FB832853} | 255 | 0x6000000000000000 (Microsoft-Windows-Audio/Operational,Microsoft-Windows-Audio/CaptureMonitor) |
| | (same session) | | | Microsoft-Windows-Ntfs-UBPM | {8E6A5303-A4CE-498F-AFDB-E03A8A82B077} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CodeIntegrity | {4EE76BD8-3CF4-44A0-A0AC-3937643E37A3} | 255 | 0x8000000000000000 (Microsoft-Windows-CodeIntegrity/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Interrupt-Steering | {951B41EA-C830-44DC-A671-E2C9958809B8} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-VolumeSnapshot-Driver | {67FE2216-727A-40CB-94B2-C02211EDB34A} | 255 | 0x4000000000000000 (Microsoft-Windows-VolumeSnapshot-Driver/Operational) |
| | (same session) | | | Microsoft-Windows-Memory-Diagnostic-Task-Handler | {BABDA89A-4D5E-48EB-AF3D-E0E8410207C0} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-VDRVROOT | {E4480490-85B6-11DD-AD8B-0800200C9A66} | 255 | 0x8000000000000000 (Microsoft-Windows-VDRVROOT/Operational) |
| | (same session) | | | Microsoft-Windows-MountMgr | {E3BAC9F8-27BE-4823-8D7F-1CC320C05FA7} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-MUI | {A8A1F2F6-A13A-45E9-B1FE-3419569E5EF2} | 255 | 0xc000000000000000 (Microsoft-Windows-MUI/Operational,Microsoft-Windows-MUI/Admin) |
| | (same session) | | | Microsoft-Windows-USB-MAUSBHOST | {7725B5F9-1F2E-4E21-BAEB-B2AF4690BC87} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-LanguagePackSetup | {7237FFF9-A08A-4804-9C79-4A8704B70B87} | 255 | 0xc000000000000000 (System,Microsoft-Windows-LanguagePackSetup/Operational) |
| | (same session) | | | Microsoft-Windows-ZTHELPER | {40E3FC75-59E8-5443-47CB-A1E1B197FDE0} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-Boot | {15CA44FF-4D7A-4BAA-BBA5-0998955E531E} | 255 | 0xa000000000000000 (System,Microsoft-Windows-Kernel-Boot/Operational) |
| | (same session) | | | Microsoft-Windows-SMBDirect | {DB66EA65-B7BB-4CA9-8748-334CB5C32400} | 255 | 0xc000000000000000 (Microsoft-Windows-SMBDirect/Operational,Microsoft-Windows-SMBDirect/Connectivity) |
| | (same session) | | | Microsoft-Windows-DfsSvc | {7DA4FE0E-FD42-4708-9AA5-89B77A224885} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-OverlayFilter | {46C78E5C-A213-46A8-8A6B-622F6916201D} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Dhcp-Client | {15A7A4F8-0072-4EAB-ABAD-F98A4D666AED} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Time-Service | {06EDCFEB-0FD0-4E53-ACCA-A6F8BBF81BCB} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-KeyboardFilter | {84DE80EB-86E8-4FF6-85A6-9319ABD578A4} | 255 | 0x4000000000000000 (Microsoft-Windows-KeyboardFilter/Admin) |
| | (same session) | | | Microsoft-Windows-BitLocker-DrivePreparationTool | {632F767E-0EC3-47B9-BA1C-A0E62A74728A} | 255 | 0xc000000000000000 (Microsoft-Windows-BitLocker-DrivePreparationTool/Admin,Microsoft-Windows-BitLocker-DrivePreparationTool/Operational) |
| | (same session) | | | Microsoft-Windows-LiveId | {05F02597-FE85-4E67-8542-69567AB8FD4F} | 255 | 0x4000000000000000 (Microsoft-Windows-LiveId/Operational) |
| | (same session) | | | Microsoft-Windows-Power-Troubleshooter | {CDC05E28-C449-49C6-B9D2-88CF761644DF} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-BitLocker-Driver | {651DF93B-5053-4D1E-94C5-F6E6D25908D0} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-AppID | {3CB2A168-FE19-4A4E-BDAD-DCF422F13473} | 255 | 0x8000000000000000 (Microsoft-Windows-AppID/Operational) |
| | (same session) | | | Microsoft Edge Etw | {3A5F2396-5C8F-4F1F-9B67-6CCA6C990E61} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-WPD-MTPClassDriver | {21B7C16E-C5AF-4A69-A74A-7245481C1B97} | 255 | 0x8000000000000000 (Microsoft-Windows-WPD-MTPClassDriver/Operational) |
| | (same session) | | | TPM | {1B6B0772-251B-4D42-917D-FACA166BC059} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Serial-ClassExtension-V2 | {EEE173EF-7ED2-45DE-9877-01C70A852FBD} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CoreSystem-NetProvision-JoinProviderOnline | {3629DD4D-D6F1-4302-A623-0768B51501C7} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Audit-CVE | {85A62A0D-7E17-485F-9D4F-749A287193A6} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Fat-SQM | {3E59A529-B0B3-4A11-8129-9FFE6BB46EB9} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Host-Network-Management | {93F693DC-9163-4DEE-AF64-D855218AF242} | 255 | 0xc000000000000000 (Microsoft-Windows-Host-Network-Service-Admin,Microsoft-Windows-Host-Network-Service-Operational) |
| | (same session) | | | Microsoft-Windows-MemoryDiagnostics-Results | {5F92BC59-248F-4111-86A9-E393E12C6139} | 255 | 0xc000000000000000 (System,Microsoft-Windows-MemoryDiagnostics-Results/Debug) |
| | (same session) | | | Microsoft-Windows-Kernel-Tm | {4CEC9C95-A65F-4591-B5C4-30100E51D870} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-WFP | {0C478C5B-0351-41B1-8C58-4A6737DA32E3} | 255 | 0xc800000000000000 (Microsoft-Windows-IKE/Operational,Microsoft-Windows-WFP/Operational,Microsoft-Windows-VPN/Operational) |
| | (same session) | | | Microsoft-Windows-CoreSystem-InitMachineConfig | {0B886108-1899-4D3A-9C0D-42D8FC4B9108} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Guest-Drivers-Vmbus | {F2E2CE31-0E8A-4E46-A03B-2E0FE97E93C2} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Guest-Drivers/Admin) |
| | (same session) | | | Microsoft-Windows-HttpService | {DD5EF90A-6398-47A4-AD34-4DCECDEF795F} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-GroupPolicy | {AEA1B4FA-97D1-45F2-A64C-4D69FFFD92C9} | 255 | 0xc000000000000000 (System,Microsoft-Windows-GroupPolicy/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-StoreMgr | {A6AD76E3-867A-4635-91B3-4904BA6374D7} | 255 | 0x4000000000000000 (Microsoft-Windows-Kernel-StoreMgr/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Hierarchical-NIC-Switch | {31732CA5-D67C-59FD-DD5C-60A136EE4953} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Hyper-V-Hierarchical-NIC-Switch/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Processor-Power | {0F67E49F-FE51-4E9F-B490-6F2948CC6027} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-MPTF | {EA6C5BEA-F5CC-56A4-E146-671BF483D53B} | 255 | 0x4000000000000000 (Microsoft-Windows-MPTF/MPTF-Operational) |
| | (same session) | | | Microsoft-Windows-Storsvc | {A963A23C-0058-521D-71EC-A1CCE6173F21} | 255 | 0x8000000000000000 (Microsoft-Windows-Storsvc/Diagnostic) |
| | (same session) | | | Microsoft-Windows-FailoverClustering-Client | {A82FDA5D-745F-409C-B0FE-18AE0678A0E0} | 255 | 0xa000000000000000 (System,Microsoft-Windows-FailoverClustering-Client/Operational) |
| | (same session) | | | Microsoft-Windows-KdsSvc | {89203471-D554-47D4-BDE4-7552EC219999} | 255 | 0x8000000000000000 (Microsoft-Windows-KdsSvc/Operational) |
| | (same session) | | | Microsoft-Windows-Partition | {412BDFF2-A8C4-470D-8F33-63FE0D8C20E2} | 255 | 0x8000000000000000 (Microsoft-Windows-Partition/Diagnostic) |
| | (same session) | | | Microsoft-Windows-Bluetooth-MTPEnum | {04268430-D489-424D-B914-0CFF741D6684} | 255 | 0x8000000000000000 (Microsoft-Windows-Bluetooth-MTPEnum/Operational) |
| | (same session) | | | Microsoft-Windows-Network-ExecutionContext | {0075E1AB-E1D1-5D1F-35F5-DA36FB4F41B1} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Setup | {75EBC33E-997F-49CF-B49F-ECC50184B75D} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CorruptedFileRecovery-Server | {D6F68875-CDF5-43A5-A3E3-53FFD683311C} | 255 | 0xc000000000000000 (System,Microsoft-Windows-CorruptedFileRecovery-Server/Operational) |
| | (same session) | | | Microsoft-Windows-Winsock-WS2HELP | {D5C25F9A-4D47-493E-9184-40DD397A004D} | 255 | 0x8000000000000000 (Microsoft-Windows-Winsock-WS2HELP/Operational) |
| | (same session) | | | Microsoft-Windows-Host-Network-Service | {0C885E0D-6EB6-476C-A048-2457EED3A5C1} | 255 | 0xc000000000000000 (Microsoft-Windows-Host-Network-Service-Admin,Microsoft-Windows-Host-Network-Service-Operational) |
| | (same session) | | | Microsoft-Windows-FMS | {DEA07764-0790-44DE-B9C4-49677B17174F} | 255 | 0xc000000000000000 (System,Microsoft-Windows-FMS/Operational) |
| | (same session) | | | Microsoft-Windows-MemoryDiagnostics-Schedule | {73E9C9DE-A148-41F7-B1DB-4DA051FDC327} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-EQoS | {54CB22FF-26B4-4393-A8C2-6B0715912C5F} | 255 | 0x8000000000000000 (Microsoft-Windows-Policy/Operational) |
| | (same session) | | | Microsoft-Windows-WinREAgent | {1F7A6C55-5532-573B-35B7-2107E43A6EF5} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DistributedCOM | {1B562E86-B7AA-4131-BADC-B6F3A001407E} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Security-Netlogon | {E5BA83F6-07D0-46B1-8BC7-7E669A1D31DC} | 255 | 0xc000000000000000 (Microsoft-Windows-NTLM/Operational,Microsoft-Windows-Security-Netlogon/Operational) |
| | (same session) | | | Microsoft-Windows-NTLM | {AC43300D-5FCC-4800-8E99-1BD3F85F0320} | 255 | 0x8000000000000000 (Microsoft-Windows-NTLM/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Guest-Drivers-Storage-Filter | {0B9FDCCC-451C-449C-9BD8-6756FCC6091A} | 255 | 0x4000000000000000 (Microsoft-Windows-Hyper-V-Guest-Drivers/Admin) |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorDiag | {F5D05B38-80A6-4653-825D-C414E4AB3C68} | 255 | 0x800000000000000 (Microsoft-Windows-Storage-ClassPnP/Operational) |
| | (same session) | | | Microsoft-Windows-Windows Firewall With Advanced Security | {D1BC9AFF-2ABF-4D71-9146-ECB2A986EB85} | 255 | 0x4200000000000000 (Microsoft-Windows-Windows Firewall With Advanced Security/ConnectionSecurity,System) |
| | (same session) | | | Microsoft-Windows-SmartCard-TPM-VCard-Module | {125F2CF1-2768-4D33-976E-527137D080F8} | 255 | 0xc000000000000000 (Microsoft-Windows-SmartCard-TPM-VCard-Module/Admin,Microsoft-Windows-SmartCard-TPM-VCard-Module/Operational) |
| | (same session) | | | Microsoft-Windows-USBVideo | {DA1D1DBD-3186-4FA2-BC2D-075EFD9E43E2} | 255 | 0x8000000000000000 (Microsoft-Windows-USBVideo/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-EventTracing | {B675EC37-BDB6-4648-BC92-F3FDC74D3CA2} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-EventTracing/Admin) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VMMS | {6066F867-7CA1-4418-85FD-36E3F9C0600C} | 255 | 0xf100000000000000 (Microsoft-Windows-Hyper-V-VMMS-Admin,Microsoft-Windows-Hyper-V-VMMS-Networking,Microsoft-Windows-Hyper-V-VMMS-Storage,Microsoft-Windows-Hyper-V-VMMS-Operational,System) |
| | (same session) | | | Microsoft-Windows-Hotpatch-Monitor | {57EAF242-3772-533C-9FD2-29ED95606D14} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-ReadyBoostDriver | {2A274310-42D5-4019-B816-E4B8C7ABE95C} | 255 | 0x4000000000000000 (Microsoft-Windows-ReadyBoostDriver/Operational) |
| | (same session) | | | Microsoft-Windows-WMPNSS-Service | {6A2DC7C1-930A-4FB5-BB44-80B30AEBED6C} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PersistentMemory-ScmBus | {C03715CE-EA6F-5B67-4449-DA1D1E1AFEB8} | 255 | 0x3000000000000000 (Microsoft-Windows-PersistentMemory-ScmBus/Operational,Microsoft-Windows-PersistentMemory-ScmBus/Certification) |
| | (same session) | | | Microsoft-Windows-Fault-Tolerant-Heap | {6B93BF66-A922-4C11-A617-CF60D95C133D} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Fault-Tolerant-Heap/Operational) |
| | (same session) | | | Microsoft-Windows-WPD-CompositeClassDriver | {355C44FE-0C8E-4BF8-BE28-8BC7B5A42720} | 255 | 0x8000000000000000 (Microsoft-Windows-WPD-CompositeClassDriver/Operational) |
| | (same session) | | | Microsoft-Windows-Iphlpsvc | {66A5C15C-4F8E-4044-BF6E-71D896038977} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CommonLog | {6F392405-46F7-5428-40BB-7729CE2EDCED} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-USB-USBXHCI | {30E1D284-5D88-459C-83FD-6345B39B19EC} | 255 | 0x9000000000000000 (System,Microsoft-Windows-USB-USBXHCI-Operational) |
| | (same session) | | | Microsoft-Windows-Win32k | {8C416C79-D49B-4F01-A467-E56D3AA8234C} | 255 | 0x100000000000000 (Microsoft-Windows-Win32k/Operational) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-Parser | {5BCF2A5C-2E90-5A03-AA4E-2E459BAE21B4} | 255 | 0xc000000000000000 (Microsoft-Windows-StorageSpaces-Parser/Operational,Microsoft-Windows-StorageSpaces-Parser/Diagnostic) |
| | (same session) | | | Schannel | {1F678132-5938-4686-9FDC-C8FF68F15C85} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CloudFiles-Filter | {4580BB06-BAED-5B62-A4D5-92FA7156E7DB} | 255 | 0x8000000000000000 (Microsoft-Windows-CloudFiles-Filter/Operational) |
| | (same session) | | | Microsoft-Windows-DriverFrameworks-UserMode | {2E35AAEB-857F-4BEB-A418-2E6C0E54D988} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DHCPv6-Client | {6A1F2B00-6A90-4C38-95A5-5CAB3B056778} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | User32 | {B0AA8734-56F7-41CC-B2F4-DE228E98B946} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Resource-Exhaustion-Detector | {9988748E-C2E8-4054-85F6-0C3E1CAD2470} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Resource-Exhaustion-Detector/Operational) |
| | (same session) | | | Microsoft-Windows-Iphlpsvc-Trace | {6600E712-C3B6-44A2-8A48-935C511F28C8} | 255 | 0x2000000000000000 (System) |
| 9 | FaceCredProv | Running | Trace | {1D480C11-3870-4B19-9144-47A53CD973BD} | {1D480C11-3870-4B19-9144-47A53CD973BD} | 255 | 0xffffffffffffffff |
| 10 | FilterMgr-Logger | Running | Trace | {4F5D14A2-97BB-454B-B848-6F3CE0DF80F1} | {4F5D14A2-97BB-454B-B848-6F3CE0DF80F1} | 4 | 0x8000007 |
| 11 | iclsClient | Running | Trace | {B8D7E9A0-65D5-40BE-AFEA-83593FC0164E} | {B8D7E9A0-65D5-40BE-AFEA-83593FC0164E} | 255 | 0xffffffffffffffff |
| 12 | iclsProxy | Running | Trace | {301B773F-50F3-4C8E-83F0-53BA9590A13E} | {301B773F-50F3-4C8E-83F0-53BA9590A13E} | 255 | 0xffffffffffffffff |
| 13 | Intel-Gfx-Driver | Running | Trace | Intel-Gfx-Display-External | {31AB337F-8BA3-4145-88F3-CEA537BFE861} | 5 (win:Verbose) | 0x80 (AutoLogger) |
| | (same session) | | | {6F556899-027A-45EC-A3F5-C58E7FB94FF5} | {6F556899-027A-45EC-A3F5-C58E7FB94FF5} | 5 | 0x2000 |
| 14 | LwtNetLog | Running | Trace | Microsoft-Windows-WLAN-AutoConfig | {9580D7DD-0379-4658-9870-D5BE7D52D6DE} | 4 (win:Informational) | 0x400 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-WinINet | {43D1A55C-76D6-4F7E-995C-64C711E5CAFE} | 4 (win:Informational) | 0x100 (WININET_KEYWORD_AOAC) |
| | (same session) | | | Microsoft-Windows-Networking-RealTimeCommunication | {1E39B4CE-D1E6-46CE-B65B-5AB05D6CC266} | 4 (win:Informational) | 0x1 (Aoac) |
| | (same session) | | | Microsoft-Windows-NDIS | {CDEAD503-17F5-4A3E-B7AE-DF8CC2902EB9} | 4 (win:Informational) | 0x4000 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-NlaSvc | {63B530F8-29C9-4880-A5B4-B8179096E7B8} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-wmbclass | {12D25187-6C0D-4783-AD3A-84CAA135ACFD} | 4 (win:Informational) | 0x20 |
| | (same session) | | | Microsoft-Windows-PushNotifications-Platform | {88CD9180-4491-4640-B571-E3BEE2527943} | 4 (win:Informational) | 0x405100 (wpnconn,wpnplat,wpnprv,wnptrans) |
| | (same session) | | | Microsoft-Windows-TCPIP | {2F07E2EE-15DB-40F1-90EF-9D7BA282188A} | 4 (win:Informational) | 0x2000 (ut:TcpipCsDiag) |
| | (same session) | | | Microsoft-Windows-Network-Connection-Broker | {3EB875EB-8F4A-4800-A00B-E484C97D7551} | 4 (win:Informational) | 0x1 (Aoac) |
| | (same session) | | | Microsoft-Windows-Immersive-Shell | {315A8872-923E-4EA2-9889-33CD4754BF64} | 4 (win:Informational) | 0x40 (LwNetDiag) |
| | (same session) | | | Microsoft-Windows-OneX | {AB0D8EF9-866D-4D39-B83F-453F3B8F6325} | 4 (win:Informational) | 0x100 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-VAN | {01578F96-C270-4602-ADE0-578D9C29FC0C} | 4 | 0x100 |
| | (same session) | | | Microsoft-Windows-DNS-Client | {1C95126E-7EEA-49A9-A3FE-A378B03DDB4D} | 4 (win:Informational) | 0x10000000 (ut:DnsAutoLogKeyword) |
| | (same session) | | | Microsoft-Windows-Wcmsvc | {67D07935-283A-4791-8F8D-FA9117F3E6F2} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-PDC | {A6BF0DEB-3659-40AD-9F81-E25AF62CE3C7} | 4 (win:Informational) | 0x80 (CsDiag) |
| | (same session) | | | Microsoft-Windows-NWiFi | {0BD3506A-9030-4F76-9B88-3E8FE1F7CFB6} | 4 (win:Informational) | 0x2000 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-NetworkProfile | {FBCFAC3F-8459-419F-8E48-1F0B49CDB85E} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-Ndu | {DF271536-4298-45E1-B0F2-E88F78619C5D} | 4 (win:Informational) | 0x10 (KeywordNduLwtPerMinuteInterfaceStats) |
| | (same session) | | | Microsoft-Windows-Dhcp-Client | {15A7A4F8-0072-4EAB-ABAD-F98A4D666AED} | 4 (win:Informational) | 0x1 (DHCP_AOAC) |
| | (same session) | | | Microsoft-Windows-WWAN-SVC-EVENTS | {3CB40AAA-1145-4FB8-B27B-7E30F0454316} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-NCSI | {314DE49F-CE63-4779-BA2B-D616F6963A88} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-BrokerInfrastructure | {E6835967-E0D2-41FB-BCEC-58387404E25A} | 4 (win:Informational) | 0x4 (LowOverheadDiag) |
| | (same session) | | | Microsoft-Windows-DHCPv6-Client | {6A1F2B00-6A90-4C38-95A5-5CAB3B056778} | 4 (win:Informational) | 0x1 (DHCPV6_AOAC) |
| 15 | NetCore | Running | Trace | {ABB1FC61-49BA-4CC3-809F-7ABE1F8BA315} | {ABB1FC61-49BA-4CC3-809F-7ABE1F8BA315} | 5 | 0xffffffffffffffff |
| | (same session) | | | Network Profile Manager | {D9131565-E1DD-4C9E-A728-951999C2ADB5} | 5 | 0x7fffffff (Error,Warning,Informational,Verbose,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000) |
| | (same session) | | | {53439AD7-895A-47F3-8372-DB39C41B641D} | {53439AD7-895A-47F3-8372-DB39C41B641D} | 5 | 0xffffffffffffffff |
| | (same session) | | | {AFA03AD9-E63C-59D0-754C-F5A51B7FE33C} | {AFA03AD9-E63C-59D0-754C-F5A51B7FE33C} | 5 | 0xffffffffffffffff |
| | (same session) | | | {EA289C62-8C36-4904-9726-15ECD282AED5} | {EA289C62-8C36-4904-9726-15ECD282AED5} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-SruMon | {C8DBF506-E3D3-4822-930D-84C557EB6247} | 3 | 0xffffffffffffffff (KeywordSruMonDebugTrace,KeywordSruMonDebugSequenceTrace,KeywordSruMonDebugSequenceErrorTrace,KeywordSruMonDebugDBResetTrace,KeywordSruMonNWAggregationTrace,ms:ReservedKeyword44,ms:Telemetry,ms:Measures,ms:CriticalData,Microsoft-Windows-SruMon/Diagnostic,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Network Location Awareness Trace | {1AC55562-D4FF-4BC5-8EF3-A18E07C4668E} | 5 | 0x7fffffff (TM_LIST,TM_LOCK,TM_MEMORY,TM_REFOBJ,TM_HANDLE,TM_FSM,TM_TRIEMAP,TM_CACHE,TM_UNITTEST,TM_DLLMAIN,TM_ME,TM_STORE,TM_PMUX,TM_FUSER,TM_PLGWORKER,TM_PLGEXT,TM_PLGINT,TM_IPPC,TM_APPSRV,TM_NLAAPI,TM_PNP,TM_INTRANET,TM_INTERNET,TM_ARPND,TM_COMPCLNT,TM_ICSC,TM_NLAWPLG,TM_BWC,0x100000,0x20000000,0x40000000) |
| | (same session) | | | {0616F7DD-722A-4DF1-B87A-414FA870D8B7} | {0616F7DD-722A-4DF1-B87A-414FA870D8B7} | 5 | 0xffffffffffffffff |
| | (same session) | | | {988CE33B-DDE5-44EB-9816-EE156B443FF1} | {988CE33B-DDE5-44EB-9816-EE156B443FF1} | 5 | 0xffffffffffffffff |
| | (same session) | | | {60523747-6516-48B7-84B1-3264FA2CB359} | {60523747-6516-48B7-84B1-3264FA2CB359} | 5 | 0xffffffffffffffff |
| | (same session) | | | {1701C7DC-045C-45C0-8CD6-4D42E3BBF387} | {1701C7DC-045C-45C0-8CD6-4D42E3BBF387} | 5 | 0xffffffffffffffff |
| | (same session) | | | {EA893635-5AB7-562B-75A2-A22107D8058F} | {EA893635-5AB7-562B-75A2-A22107D8058F} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NetworkConnectivityStatus | {014DE49F-CE63-4779-BA2B-D616F6963A87} | 5 | 0x7fffffff (TM_NLAPROVIDER,TM_INTERFACEHOP,TM_MEDIA,TM_WEBPROBE,TM_SUPPORT,TM_LOCK,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000) |
| | (same session) | | | {41D92334-B49C-4938-85F1-3C22595DB157} | {41D92334-B49C-4938-85F1-3C22595DB157} | 5 | 0xffffffffffffffff |
| | (same session) | | | {2ACF2633-ED1B-41FD-A17E-9F98719CDB36} | {2ACF2633-ED1B-41FD-A17E-9F98719CDB36} | 5 | 0x7fffffff |
| | (same session) | | | {47FFA01C-6FC4-4205-BDEE-D629DFF06DB8} | {47FFA01C-6FC4-4205-BDEE-D629DFF06DB8} | 4 | 0xffffffffffffffff |
| | (same session) | | | {923C0FFD-7933-4B52-8A49-121ABF2DC357} | {923C0FFD-7933-4B52-8A49-121ABF2DC357} | 5 | 0xffffffffffffffff |
| 16 | NtfsLog | Running | Trace | {525BE239-F9A1-4080-A053-FCFE310AAE84} | {525BE239-F9A1-4080-A053-FCFE310AAE84} | 3 | 0x8000000 |
| | (same session) | | | Ntfs_NtfsLog | {B2FC00C4-2941-4D11-983B-B16E8AA4E25D} | 3 | 0xe001e000 |
| | (same session) | | | {AA381297-BCCB-4569-8E39-BBBB3B400893} | {AA381297-BCCB-4569-8E39-BBBB3B400893} | 5 | 0xf |
| 17 | PlatformLicenseManagerService | Running | Trace | {2820AA0B-9F15-46AB-AAE8-436AF247A848} | {2820AA0B-9F15-46AB-AAE8-436AF247A848} | 255 | 0xffffffffffffffff |
| 18 | RadioMgr | Running | Trace | {2DD11DE3-FDDE-4DA9-B57A-AF6585F74233} | {2DD11DE3-FDDE-4DA9-B57A-AF6585F74233} | 5 | 0x7fffffff |
| | (same session) | | | {1EE4093E-D437-4847-8312-ACFC2F05E6EC} | {1EE4093E-D437-4847-8312-ACFC2F05E6EC} | 5 | 0x7fffffff |
| 19 | ReFSLog | Running | Trace | RefsWppTrace | {740F3C34-57DF-4BAD-8EEA-72AC69AD5DF5} | 3 | 0x7 (FATAL,ERROR,WARNING) |
| 20 | UBPM | Running | Trace | Microsoft-Windows-IdleTriggerProvider | {9E03F75A-BCBE-428A-8F3C-D46F2A444935} | 255 | 0xffffffffffffffff (Keyword_IdleTriggerEvent,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | {2D7904D8-5C90-4209-BA6A-4C08F409934C} | {2D7904D8-5C90-4209-BA6A-4C08F409934C} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Feedback-Service-TriggerProvider | {E46EEAD8-0C54-4489-9898-8FA79D059E0E} | 255 | 0xffffffffffffffff (WerSvc,Microsoft-Windows-Feedback-Service-TriggerProvider,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-AppIDServiceTrigger | {D02A9C27-79B8-40D6-9B97-CF3F8B7B5D60} | 255 | 0xffffffffffffffff (AppIdTriggerKeyword,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-EndpointTriggerProvider | {92AAB24D-D9A9-4A60-9F94-201FED3E3E88} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NetworkProfileTriggerProvider | {FBCFAC3F-8460-419F-8E48-1F0B49CDB85E} | 255 | 0xffffffffffffffff (Keyword_ProfileChange,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | LsaSrv | {199FE037-2B82-40A9-82AC-E1D46C792B99} | 255 | 0x1 (WPDBusEnumStartTrigger) |
| | (same session) | | | Microsoft-Windows-GroupPolicyTriggerProvider | {BD2F4252-5E1E-49FC-9A30-F3978AD89EE2} | 255 | 0xffffffffffffffff (Keyword_MachinePolicyPresentEvent,Keyword_UserPolicyPresentEvent,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-WebdavClient-LookupServiceTrigger | {22B6D684-FA63-4578-87C9-EFFCBE6643C7} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Kernel-WSService-StartServiceTrigger | {3635D4B6-77E3-4375-8124-D545B7149337} | 255 | 0xffffff |
| | (same session) | | | {0621B9DF-3249-4559-9889-21F76B5C80F3} | {0621B9DF-3249-4559-9889-21F76B5C80F3} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Directory-Services-SAM-Utility | {BD8FEA17-5549-4B49-AA03-1981D16396A9} | 255 | 0xffffff (Keyword_SamDatabaseChangeEvent,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000) |
| | (same session) | | | Microsoft-Windows-Kernel-Licensing-StartServiceTrigger | {F5528ADA-BE5F-4F14-8AEF-A95DE7281161} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-BfeTriggerProvider | {54732EE5-61CA-4727-9DA1-10BE5A4F773D} | 255 | 0xffffffffffffffff (Keyword_FirewallPortOpenEvent,Keyword_FirewallPortCloseEvent,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-ApplicationExperience-LookupServiceTrigger | {18F4A5FD-FD3B-40A5-8FC2-E5D261C5D02E} | 255 | 0xffffff |
| | (same session) | | | Microsoft-Windows-Ntfs-UBPM | {8E6A5303-A4CE-498F-AFDB-E03A8A82B077} | 255 | 0xffffffffffffffff (System,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-Tm-Trigger | {CE20D1C3-A247-4C41-BCB8-3C7F52C8B805} | 255 | 0xffffffffffffffff |
| | (same session) | | | {5EF81E80-CA64-475B-B469-485DBC993FE2} | {5EF81E80-CA64-475B-B469-485DBC993FE2} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NetworkManagerTriggerProvider | {9B307223-4E4D-4BF5-9BE8-995CD8E7420B} | 255 | 0xffffffffffffffff (Keyword_FirstAddressArrivalEvent,Keyword_LastAddressRemovalEvent,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-PowerTrigger | {AA1F73E8-15FD-45D2-ABFD-E7F64F78EB11} | 255 | 0xffffffffffffffff (potrg:Trigger,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | {E1BDC95E-0F07-5469-8E64-061EA5BE6A0D} | {E1BDC95E-0F07-5469-8E64-061EA5BE6A0D} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-DomainJoinManagerTriggerProvider | {5B004607-1087-4F16-B10E-979685A8D131} | 255 | 0xffffffffffffffff (Keyword_DomainJoinEvent,Keyword_DomainUnjoinEvent,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-Smartcard-Trigger | {AEDD909F-41C6-401A-9E41-DFC33006AF5D} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-StartNameRes | {277C9237-51D8-5C1C-B089-F02C683E5BA7} | 255 | 0xffffffffffffffff (Keyword_StartNameRes,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-TriggerEmulatorProvider | {F230D19A-5D93-47D9-A83F-53829EDFB8DF} | 255 | 0xffffffffffffffff (Keyword_TriggerEmulatorEvent,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| 21 | WdiContextLog | Running | Trace | Microsoft-Windows-Kernel-PnP | {9C205A39-1250-487D-ABD7-E831C6290539} | 4 (win:Informational) | 0x48000 (DeviceStart,DeviceEject) |
| | (same session) | | | Microsoft-Windows-Kernel-WDI | {2FF3E6B7-CB90-4700-9621-443F389734ED} | 255 | 0x100000000 (context) |
| | (same session) | | | Microsoft-Windows-Wininit | {206F6DEA-D3C5-4D10-BC72-989F03C8B84B} | 4 (win:Informational) | 0x20000 (PerfDiagnostics) |
| | (same session) | | | Microsoft-Windows-Kernel-BootDiagnostics | {96AC7637-5950-4A30-B8F7-E07E8E5734C1} | 4 (win:Informational) | 0xffffffffffffffff (win:ResponseTime,Microsoft-Windows-Kernel-BootDiagnostics/Diagnostic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 4 (win:Informational) | 0x3 (po:Scenario,po:Simple) |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 4 (win:Informational) | 0x20000 (PerfDiagnostics) |
| | (same session) | | | Microsoft-Windows-Shell-Core | {30336ED4-E327-447C-9DE0-51B652C86108} | 4 (win:Informational) | 0x2000000 (WDI) |
| 22 | WiFiDriverIHVSession | Running | Trace | {E6FEA6FF-E9D6-4A73-8F35-35B426C5584B} | {E6FEA6FF-E9D6-4A73-8F35-35B426C5584B} | 3 | 0xffff |
| | (same session) | | | {3C83EFD6-AF5E-4D99-A04B-9F526A6D6412} | {3C83EFD6-AF5E-4D99-A04B-9F526A6D6412} | 3 | 0xffff |
| | (same session) | | | {2B5E730B-9A6C-492A-B8DB-0E3B1B0EC064} | {2B5E730B-9A6C-492A-B8DB-0E3B1B0EC064} | 3 | 0xffff |
| | (same session) | | | {64B45C89-E5A7-4AC5-ACD4-0C638584BFD6} | {64B45C89-E5A7-4AC5-ACD4-0C638584BFD6} | 3 | 0xffff |
| | (same session) | | | {DFC96C3D-045C-4C09-8670-00782F09CDD9} | {DFC96C3D-045C-4C09-8670-00782F09CDD9} | 3 | 0xffff |
| | (same session) | | | {460722B7-0C89-48D1-997D-DC352D990BCB} | {460722B7-0C89-48D1-997D-DC352D990BCB} | 3 | 0xffff |
| | (same session) | | | {13F911C5-F20B-44B7-91D1-3B4A926EC3EE} | {13F911C5-F20B-44B7-91D1-3B4A926EC3EE} | 3 | 0xffff |
| | (same session) | | | {A9ED464B-4A32-4585-A27C-CB5ED464EC29} | {A9ED464B-4A32-4585-A27C-CB5ED464EC29} | 3 | 0xffff |
| | (same session) | | | {7A6E6362-F70A-456A-B765-ECB98E5C63C7} | {7A6E6362-F70A-456A-B765-ECB98E5C63C7} | 3 | 0xffff |
| | (same session) | | | {6B71976C-97EF-4946-861A-B00994DE0939} | {6B71976C-97EF-4946-861A-B00994DE0939} | 3 | 0xffff |
| | (same session) | | | {939365A8-3771-4791-A0CE-D542EAC1B2EA} | {939365A8-3771-4791-A0CE-D542EAC1B2EA} | 3 | 0xffff |
| | (same session) | | | {4E6E67D4-B87A-4654-818F-DE5C7CA11A04} | {4E6E67D4-B87A-4654-818F-DE5C7CA11A04} | 3 | 0xffff |
| | (same session) | | | {030049D6-0C86-47AA-91A7-4E1DD52CF571} | {030049D6-0C86-47AA-91A7-4E1DD52CF571} | 3 | 0xffff |
| | (same session) | | | {0FACA5CB-6060-457E-B228-D12F0E4D280A} | {0FACA5CB-6060-457E-B228-D12F0E4D280A} | 3 | 0xffff |
| | (same session) | | | {19A34C92-CB6D-46BC-AE0E-9983C966BE86} | {19A34C92-CB6D-46BC-AE0E-9983C966BE86} | 3 | 0x1 |
| | (same session) | | | {E05B9662-F9E7-4338-89A5-C54815C82791} | {E05B9662-F9E7-4338-89A5-C54815C82791} | 3 | 0xffff |
| | (same session) | | | {794E231D-349E-4CD0-AAD5-D067B01C7F07} | {794E231D-349E-4CD0-AAD5-D067B01C7F07} | 3 | 0xffff |
| | (same session) | | | {71BC4141-CF9B-4B85-815B-7891424F9DE8} | {71BC4141-CF9B-4B85-815B-7891424F9DE8} | 3 | 0xffff |
| | (same session) | | | {3845FDE5-2F2B-43AA-B78B-742B6364A2EC} | {3845FDE5-2F2B-43AA-B78B-742B6364A2EC} | 3 | 0xffff |
| | (same session) | | | {DE877B6F-712B-42A6-A06D-F10BF9B8BB8C} | {DE877B6F-712B-42A6-A06D-F10BF9B8BB8C} | 3 | 0xffff |
| | (same session) | | | {FF730A61-F14F-4F4A-9FEF-D5222F169737} | {FF730A61-F14F-4F4A-9FEF-D5222F169737} | 3 | 0xffff |
| | (same session) | | | {B24C5278-100A-49E0-9133-D0987DA71DE3} | {B24C5278-100A-49E0-9133-D0987DA71DE3} | 3 | 0x1fff |
| | (same session) | | | {4D9C3E2F-5ED3-4DE7-83D1-FC2061AC7D01} | {4D9C3E2F-5ED3-4DE7-83D1-FC2061AC7D01} | 3 | 0xffff |
| | (same session) | | | {E7AD1A85-B112-418C-8BC5-D75B3D6C4330} | {E7AD1A85-B112-418C-8BC5-D75B3D6C4330} | 3 | 0xffff |
| | (same session) | | | {91270A90-13CC-45C3-8D64-108876E7302C} | {91270A90-13CC-45C3-8D64-108876E7302C} | 3 | 0xffff |
| | (same session) | | | {7D55FE6F-EAC4-49DA-8F47-CC7B4EF3F172} | {7D55FE6F-EAC4-49DA-8F47-CC7B4EF3F172} | 3 | 0xffff |
| | (same session) | | | {B1C6A36E-49F8-480F-9C41-ABA3E6CF7635} | {B1C6A36E-49F8-480F-9C41-ABA3E6CF7635} | 3 | 0xffff |
| | (same session) | | | {6AE0AA38-F827-46C0-8C4C-A32ABF4C175D} | {6AE0AA38-F827-46C0-8C4C-A32ABF4C175D} | 3 | 0xffff |
| | (same session) | | | {45A06657-5750-47CE-A2AB-D9EFC89C7932} | {45A06657-5750-47CE-A2AB-D9EFC89C7932} | 3 | 0xffff |
| | (same session) | | | {3C94F476-91B0-4F22-8687-925C2DA5FB49} | {3C94F476-91B0-4F22-8687-925C2DA5FB49} | 3 | 0xffff |
| | (same session) | | | {EC3F4BF1-E2E6-4EBB-937F-ABB22A7568CB} | {EC3F4BF1-E2E6-4EBB-937F-ABB22A7568CB} | 3 | 0xffff |
| | (same session) | | | {E14EA266-FA36-415A-83ED-7482BC8D8EC7} | {E14EA266-FA36-415A-83ED-7482BC8D8EC7} | 3 | 0xffff |
| | (same session) | | | {3540DA01-6900-4A5B-A384-6A004DE4C5B4} | {3540DA01-6900-4A5B-A384-6A004DE4C5B4} | 3 | 0xffff |
| | (same session) | | | {FA2456C4-85C1-487B-92E8-461567A70D57} | {FA2456C4-85C1-487B-92E8-461567A70D57} | 3 | 0xffff |
| | (same session) | | | {DCAC780D-2DB2-43FD-95EF-F2F01B250530} | {DCAC780D-2DB2-43FD-95EF-F2F01B250530} | 3 | 0xffff |
| | (same session) | | | {411C4950-F958-4068-BABD-A197472DD6F0} | {411C4950-F958-4068-BABD-A197472DD6F0} | 3 | 0xffff |
| | (same session) | | | {ECC34691-A263-43AF-8863-CBD383025D11} | {ECC34691-A263-43AF-8863-CBD383025D11} | 3 | 0xffff |
| | (same session) | | | {D18B1F60-D9C4-4E0B-813F-781FDCFF04E6} | {D18B1F60-D9C4-4E0B-813F-781FDCFF04E6} | 3 | 0xffff |
| | (same session) | | | {61AEF8A0-878B-46CA-87F6-64E7D58A2A95} | {61AEF8A0-878B-46CA-87F6-64E7D58A2A95} | 3 | 0xffff |
| | (same session) | | | {04835337-59F0-4ED5-B552-8DBD0E528FD9} | {04835337-59F0-4ED5-B552-8DBD0E528FD9} | 3 | 0xffff |
| | (same session) | | | {FB2CF4C2-1FC9-4D49-901A-60B426C4A7A6} | {FB2CF4C2-1FC9-4D49-901A-60B426C4A7A6} | 3 | 0xffff |
| | (same session) | | | {431BACD7-33F3-410E-B6DD-54FE6C6AB4C9} | {431BACD7-33F3-410E-B6DD-54FE6C6AB4C9} | 3 | 0xffff |
| | (same session) | | | {67DD83E2-051D-4D07-A6A0-0AF726C02163} | {67DD83E2-051D-4D07-A6A0-0AF726C02163} | 3 | 0xffff |
| 23 | WiFiSession | Running | Trace | {9CC9BEB7-9D24-47C7-8F9D-CCC9DCAC29EB} | {9CC9BEB7-9D24-47C7-8F9D-CCC9DCAC29EB} | 4 | 0x0 |
| | (same session) | | | {1E2FC8AC-8D70-471B-89E9-FC2015ACF49F} | {1E2FC8AC-8D70-471B-89E9-FC2015ACF49F} | 4 | 0xffffffffffffffff |
| | (same session) | | | WLAN Diagnostics Trace | {637A0F36-DFF5-4B2F-83DD-B106C1C725E2} | 3 | 0x800 |
| | (same session) | | | Microsoft-Windows-WLAN-AutoConfig | {9580D7DD-0379-4658-9870-D5BE7D52D6DE} | 5 | 0xffffffffffffffff (IntfContext,IntfMgr,State,Session,API,MSM,MSMSEC,SOFTAP,MSAM,WlanConnect,LwtDiagnostic,ut:SendPath,ut:ReceivePath,ut:L3ConnectPath,ut:L2ConnectPath,ut:ClosePath,ut:Authentication,ut:Configuration,ut:Global,ut:Dropped,ut:PiiPresent,ut:Packet,ut:Address,ut:StdTemplateHint,ut:StateTransition,ut:Scan,win:ResponseTime,Microsoft-Windows-WLAN-AutoConfig/Operational,System,Microsoft-Windows-WLAN-Autoconfig/Diagnostic,Microsoft-Windows-WLAN-AutoConfig/WiFiAwareDiagnostic,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| | (same session) | | | {9B322459-4AD9-4F81-8EEA-DC77CDD18CA6} | {9B322459-4AD9-4F81-8EEA-DC77CDD18CA6} | 255 | 0xffffffffffffffff |
| | (same session) | | | {681E3481-7510-4053-8C87-A6305EAFC4FA} | {681E3481-7510-4053-8C87-A6305EAFC4FA} | 4 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Mobile-Broadband-Experience-Api-Internal | {2AABD03B-F48B-419A-B4CE-7A14403F4A46} | 4 (win:Informational) | 0xffffffffffffffff (Microsoft-Windows-Mobile-Broadband-Experience-Api-Internal/Analytic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {1193FF07-26A3-4ECA-9384-12CCF39CAE03} | {1193FF07-26A3-4ECA-9384-12CCF39CAE03} | 255 | 0xffffffffffffffff |
| | (same session) | | | {4D946A46-275B-4C9D-B835-0B2160559256} | {4D946A46-275B-4C9D-B835-0B2160559256} | 4 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-EapMethods-Sim | {3D42A67D-9CE8-4284-B755-2550672B0CE0} | 5 | 0xffffffffffffffff (Microsoft-Windows-EapMethods-Sim/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {AB9EBCE4-FE7F-4DAB-ACE8-B28AF18EC32D} | {AB9EBCE4-FE7F-4DAB-ACE8-B28AF18EC32D} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-wmbclass | {12D25187-6C0D-4783-AD3A-84CAA135ACFD} | 4 (win:Informational) | 0xffffffffffffffff (Microsoft-Windows-wmbclass/Trace,Microsoft-Windows-wmbclass/Analytic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | {F95606B1-A16F-5FB7-35C0-912363FDEA4E} | {F95606B1-A16F-5FB7-35C0-912363FDEA4E} | 5 | 0xffffffffffffffff |
| | (same session) | | | {9B694F87-000E-4BE6-91AC-FE2E50D61A6F} | {9B694F87-000E-4BE6-91AC-FE2E50D61A6F} | 4 | 0xffffffffffffffff |
| | (same session) | | | {914598A6-28F0-42AC-BF3D-A29C6047A739} | {914598A6-28F0-42AC-BF3D-A29C6047A739} | 4 | 0x0 |
| | (same session) | | | {C7491FE4-66F4-4421-9954-B55F03DB3186} | {C7491FE4-66F4-4421-9954-B55F03DB3186} | 4 | 0x0 |
| | (same session) | | | {37C5111A-2307-4D02-A63B-E019F19F3252} | {37C5111A-2307-4D02-A63B-E019F19F3252} | 4 | 0xffffffffffffffff |
| | (same session) | | | {24B4F621-1022-48ED-8B93-23FA02191D83} | {24B4F621-1022-48ED-8B93-23FA02191D83} | 5 | 0xffffffffffffffff |
| | (same session) | | | {5B23F342-8421-42EF-87EB-3B686F5A1B2A} | {5B23F342-8421-42EF-87EB-3B686F5A1B2A} | 3 | 0x7fffffff |
| | (same session) | | | {D9035584-B054-41C3-B8A5-B137E5576E56} | {D9035584-B054-41C3-B8A5-B137E5576E56} | 3 | 0xffffffffffffffff |
| | (same session) | | | Windows Connect Now | {C100BECE-D33A-4A4B-BF23-BBEF4663D017} | 4 (Information) | 0xffffffffffffffff (TR_DEFAULT,TR_SM,TR_BUF,TR_TLV,TR_CACHE,TR_DLL,TR_RPC,TR_POLICY,TR_PROTO,TR_CRYPTO,TR_WSD,TR_EAP,TR_TRANS,TR_WQ,TR_UTIL,TR_COM,TR_FD,TR_WIZ,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | {C02EDC8D-D627-46C9-ABD9-C8B78F88C223} | {C02EDC8D-D627-46C9-ABD9-C8B78F88C223} | 4 | 0x0 |
| | (same session) | | | {56DD9C57-06CC-48BA-B123-876A6495BA13} | {56DD9C57-06CC-48BA-B123-876A6495BA13} | 4 | 0x0 |
| | (same session) | | | Microsoft-Windows-Mobile-Broadband-Experience-Api | {2E2BBB16-0C36-4B9B-A567-40924A199FD5} | 4 | 0xffffffffffffffff (Microsoft-Windows-Mobile-Broadband-Experience-Api/Analytic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {4350A0AB-323B-4392-820E-3EFC429C6F67} | {4350A0AB-323B-4392-820E-3EFC429C6F67} | 5 | 0xffffffffffffffff |
| | (same session) | | | {ABE47285-C002-46D1-95E4-C4AEC3C78F50} | {ABE47285-C002-46D1-95E4-C4AEC3C78F50} | 4 | 0xffffffffffffffff |
| | (same session) | | | {91C94360-27F0-4B84-A116-7BDC205EF4E0} | {91C94360-27F0-4B84-A116-7BDC205EF4E0} | 4 | 0xffffffffffffffff |
| | (same session) | | | {3496B396-5C43-45E7-B38E-D509B79AE721} | {3496B396-5C43-45E7-B38E-D509B79AE721} | 4 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-EapMethods-RasChap | {58980F4B-BD39-4A3E-B344-492ED2254A4E} | 5 | 0xffffffffffffffff (Microsoft-Windows-EapMethods-RasChap/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {90BBBABB-255B-4FE3-A06F-685A15E93A4C} | {90BBBABB-255B-4FE3-A06F-685A15E93A4C} | 5 | 0xffffffffffffffff |
| | (same session) | | | {A5CAEB9D-0457-5EC6-9FB0-EBC4436AE297} | {A5CAEB9D-0457-5EC6-9FB0-EBC4436AE297} | 4 | 0xffffffffffffffff |
| | (same session) | | | {A2E2E7CD-0AEC-4CA3-B807-2E138FC29C71} | {A2E2E7CD-0AEC-4CA3-B807-2E138FC29C71} | 5 | 0x7fffffff |
| | (same session) | | | {5A8A94F3-249F-49F8-86D1-E6527C80622B} | {5A8A94F3-249F-49F8-86D1-E6527C80622B} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-OneX | {AB0D8EF9-866D-4D39-B83F-453F3B8F6325} | 5 | 0xffffffffffffffff (API,EAP,EAPPacket,OneXUI,Profile,Semantic,Supplicant,User,LwtDiagnostic,ut:SendPath,ut:ReceivePath,ut:L3ConnectPath,ut:L2ConnectPath,ut:ClosePath,ut:Authentication,ut:Configuration,ut:Global,ut:Dropped,ut:PiiPresent,ut:Packet,ut:Address,ut:StdTemplateHint,ut:StateTransition,win:ResponseTime,Microsoft-Windows-OneX/Diagnostic,Microsoft-Windows-OneX/Operational,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | Microsoft-Windows-Wmbclass-Opn | {A42FE227-A7BF-4483-A502-6BCDA428CD96} | 4 (win:Informational) | 0xffffffffffffffff |
| | (same session) | | | {802EC45B-1E99-4B83-9920-87C98277BA9D} | {802EC45B-1E99-4B83-9920-87C98277BA9D} | 4 | 0xffffffffffffffff |
| | (same session) | | | {21BA7B61-05F8-41F1-9048-C09493DCFE38} | {21BA7B61-05F8-41F1-9048-C09493DCFE38} | 4 | 0x7fffffff |
| | (same session) | | | {D28262A1-8066-492D-BCE8-635DA75368B7} | {D28262A1-8066-492D-BCE8-635DA75368B7} | 5 | 0xffffffffffffffff |
| | (same session) | | | {819CF413-40EA-5E76-0BC1-B5F26EBF7075} | {819CF413-40EA-5E76-0BC1-B5F26EBF7075} | 5 | 0xffffffffffffffff |
| | (same session) | | | {814182FF-58F7-11E1-853C-78E7D1CA7337} | {814182FF-58F7-11E1-853C-78E7D1CA7337} | 4 | 0xffffffffffffffff |
| | (same session) | | | {15EC9C36-AAA2-493F-898B-D8B401D4B7F4} | {15EC9C36-AAA2-493F-898B-D8B401D4B7F4} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-CoreSystem-SmsRouter | {A9C11050-9E93-4FA4-8FE0-7C4750A345B2} | 4 (win:Informational) | 0xffffffffffffffff (Error,Performance,Information,Trace,win:ResponseTime,Microsoft-Windows-CoreSystem-SmsRouter-Events/Operational,Microsoft-Windows-CoreSystem-SmsRouter-Events/Debug,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | {AE164EDE-2246-5B24-C145-29C484F7362A} | {AE164EDE-2246-5B24-C145-29C484F7362A} | 5 | 0xffffffffffffffff |
| | (same session) | | | {7D7180B3-A452-4FFF-8D1F-7B32B248AB70} | {7D7180B3-A452-4FFF-8D1F-7B32B248AB70} | 4 | 0xffffffffffffffff |
| | (same session) | | | {F3D10D5A-8291-433D-9275-CDD0067A0022} | {F3D10D5A-8291-433D-9275-CDD0067A0022} | 3 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NWiFi | {0BD3506A-9030-4F76-9B88-3E8FE1F7CFB6} | 5 | 0xffffffffffffffff (Init,Ioctls,RSNA,AuthUpcall,IODisp,NDISReq,TKIPSec,Reset,AssocMgr,LWF,SOFTAP,PowerMgmt,SleepResume,LwtDiagnostic,DisconnectedStandby,ut:SendPath,ut:ReceivePath,ut:L3ConnectPath,ut:L2ConnectPath,ut:ClosePath,ut:Authentication,ut:Configuration,ut:Global,ut:Dropped,ut:PiiPresent,ut:Packet,ut:Address,ut:StdTemplateHint,ut:StateTransition,win:ResponseTime,Microsoft-Windows-NWiFi/Diagnostic,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {E6DEC100-4E0F-4927-92BE-E69D7C15C821} | {E6DEC100-4E0F-4927-92BE-E69D7C15C821} | 5 | 0x1f |
| | (same session) | | | {745976BE-5E09-5C76-EABD-76C93C9212D2} | {745976BE-5E09-5C76-EABD-76C93C9212D2} | 5 | 0xffffffffffffffff |
| | (same session) | | | {0EC00DBB-7B5F-5B8D-C1FF-641FC48E8729} | {0EC00DBB-7B5F-5B8D-C1FF-641FC48E8729} | 4 | 0xffffffffffffffff |
| | (same session) | | | {047FB417-39E6-4B79-A52C-C436B60011AD} | {047FB417-39E6-4B79-A52C-C436B60011AD} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-WiFiNetworkManager | {E5C16D49-2464-4382-BB20-97A4B5465DB9} | 4 (win:Informational) | 0xffffffffffffffff (ScnEvt,PwrEvt,SvcEvt,NtfEvt,ConEvt,PrfEvt,Microsoft-WindowsPhone-Connectivity-WiFiConnSvc-Channel,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {3A07E1BA-3A6B-49BF-8056-C105B54DD7FB} | {3A07E1BA-3A6B-49BF-8056-C105B54DD7FB} | 4 | 0xffffffffffffffff |
| | (same session) | | | {E0D3CE46-1E48-42AA-A5E3-D0F18EC9A48B} | {E0D3CE46-1E48-42AA-A5E3-D0F18EC9A48B} | 4 | 0xffffffffffffffff |
| | (same session) | | | {B8794785-F7E3-4C2D-A33D-7B0BA0D30E18} | {B8794785-F7E3-4C2D-A33D-7B0BA0D30E18} | 4 | 0xffffffffffffffff |
| | (same session) | | | {5CA18737-22AC-4050-85BC-B8DBB9F7D986} | {5CA18737-22AC-4050-85BC-B8DBB9F7D986} | 4 | 0xff |
| | (same session) | | | {ACCFD0DA-D325-5532-2F78-D52F7851D177} | {ACCFD0DA-D325-5532-2F78-D52F7851D177} | 4 | 0xffffffffffffffff |
| | (same session) | | | {0011695F-3D5C-5F4D-6812-370F805290EB} | {0011695F-3D5C-5F4D-6812-370F805290EB} | 3 | 0xffffffffffffffff |
| | (same session) | | | {111FFC99-3987-4BF8-8398-61853120CB3D} | {111FFC99-3987-4BF8-8398-61853120CB3D} | 5 | 0xffffffffffffffff |
| | (same session) | | | {6E7D386C-24D2-4489-8251-E612D16698CF} | {6E7D386C-24D2-4489-8251-E612D16698CF} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-WWAN-SVC-EVENTS | {3CB40AAA-1145-4FB8-B27B-7E30F0454316} | 4 (win:Informational) | 0xffffffffffffffff (LwtDiagnostic,MbaeUpdater,WwanOid,InterfaceEnum,WwanUICC,ContextLifeCycle,ProfileManagement,ut:L2ConnectPath,ut:ClosePath,ut:Configuration,ut:StateTransition,HighLevelTriage,WilFallbackError,win:ResponseTime,Microsoft-Windows-WWAN-SVC-Events/Diagnostic,Microsoft-Windows-WWAN-SVC-Events/Operational,0x1,0x2,0x4,0x8,0x10,0x80,0x200,0x400,0x800,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x2000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | Microsoft-Windows-EapHost | {6EB8DB94-FE96-443F-A366-5FE0CEE7FB1C} | 5 | 0xffffffffffffffff (Reg,COM,Application,Microsoft-Windows-EapHost/Operational,Microsoft-Windows-EapHost/Analytic,Microsoft-Windows-EapHost/Debug,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| | (same session) | | | {EA893635-5AB7-562B-75A2-A22107D8058F} | {EA893635-5AB7-562B-75A2-A22107D8058F} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NCSI | {314DE49F-CE63-4779-BA2B-D616F6963A88} | 4 (win:Informational) | 0xffffffffffffffff (LwtDiagnostic,ut:SendPath,ut:ReceivePath,ut:L3ConnectPath,ut:L2ConnectPath,ut:ClosePath,ut:Authentication,ut:Configuration,ut:Global,ut:Dropped,ut:PiiPresent,ut:Packet,ut:Address,ut:StdTemplateHint,ut:StateTransition,win:ResponseTime,Microsoft-Windows-NCSI/Analytic,Microsoft-Windows-NCSI/Operational,0x1,0x2,0x4,0x8,0x10,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | {3E7D64A0-6123-5772-93F1-48FBE195A162} | {3E7D64A0-6123-5772-93F1-48FBE195A162} | 5 | 0xffffffffffffffff |
| | (same session) | | | {0B9B891E-FF74-49AC-A582-4C58BDF12D8B} | {0B9B891E-FF74-49AC-A582-4C58BDF12D8B} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-EapMethods-RasTls | {9CC0413E-5717-4AF5-82EB-6103D8707B45} | 5 | 0xffffffffffffffff (Microsoft-Windows-EapMethods-RasTls/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {6BE684E4-194C-43B0-B9B8-8269646DE989} | {6BE684E4-194C-43B0-B9B8-8269646DE989} | 4 | 0xffffffffffffffff |
| | (same session) | | | {BADD4729-E1EC-47B5-B5AB-898C06D32475} | {BADD4729-E1EC-47B5-B5AB-898C06D32475} | 5 | 0xffffffffffffffff |
| | (same session) | | | {67E980DA-DA81-4C95-9E3C-4BCDF313DB7E} | {67E980DA-DA81-4C95-9E3C-4BCDF313DB7E} | 5 | 0xffffffffffffffff |
| | (same session) | | | {F4190F32-F96E-479C-A45D-D485CFFE42E6} | {F4190F32-F96E-479C-A45D-D485CFFE42E6} | 5 | 0xffffffffffffffff |
| | (same session) | | | {949D7457-6151-4FA0-9E46-D82A6F9927CF} | {949D7457-6151-4FA0-9E46-D82A6F9927CF} | 4 | 0xffffffffffffffff |
| | (same session) | | | {5A5D74F5-4A16-4F3D-93A7-AD82C75DE04F} | {5A5D74F5-4A16-4F3D-93A7-AD82C75DE04F} | 4 | 0xffffffffffffffff |
| | (same session) | | | {612AA4D1-4C02-424C-AC7E-EE5307277AC8} | {612AA4D1-4C02-424C-AC7E-EE5307277AC8} | 4 | 0xffffffffffffffff |
| | (same session) | | | {FF7D986F-DF89-5EC7-3FA5-CAB4600D9491} | {FF7D986F-DF89-5EC7-3FA5-CAB4600D9491} | 5 | 0xffffffffffffffff |
| | (same session) | | | {2D0CC56C-874F-422C-B25F-246F286A24BA} | {2D0CC56C-874F-422C-B25F-246F286A24BA} | 255 | 0xffffffffffffffff |
| | (same session) | | | {5A454DB4-0839-4EE5-8157-1E54F6EEF842} | {5A454DB4-0839-4EE5-8157-1E54F6EEF842} | 4 | 0xffffffffffffffff |
| | (same session) | | | {47FFA01C-6FC4-4205-BDEE-D629DFF06DB8} | {47FFA01C-6FC4-4205-BDEE-D629DFF06DB8} | 4 | 0xffffffffffffffff |
| | (same session) | | | {1FC7FC44-07D5-59F7-8A3E-FC1EE708AA8E} | {1FC7FC44-07D5-59F7-8A3E-FC1EE708AA8E} | 4 | 0xffffffffffffffff |
| 24 | SleepStudyTraceSession | Running | Trace | Microsoft-Windows-SleepStudy | {D37687E7-8BF0-4D11-B589-A7ABE080756A} | 4 (win:Informational) | 0x1 (sleepstudy) |
| | (same session) | | | Microsoft-Windows-UserModePowerService | {CE8DEE0B-D539-4000-B0F8-77BED049C590} | 4 (win:Informational) | 0x40 (KwSleepStudy) |
| | (same session) | | | Microsoft-Windows-PDC | {A6BF0DEB-3659-40AD-9F81-E25AF62CE3C7} | 4 (win:Informational) | 0x200 (sleepstudy) |
| | (same session) | | | Microsoft-Windows-Kernel-Processor-Power | {0F67E49F-FE51-4E9F-B490-6F2948CC6027} | 4 (win:Informational) | 0x10 (SleepStudy) |
| 25 | CldFltLog | Running | Trace | {D8DE3FAF-8A2E-4A80-AEDB-C86C7CC02A73} | {D8DE3FAF-8A2E-4A80-AEDB-C86C7CC02A73} | 2 | 0x11f |
| 26 | Windows-Compat-Inventory-InstallMon | Running | Trace | Microsoft-Windows-Kernel-Registry | {70EB4F03-C1DE-4F73-A051-33D13D5413BD} | 4 (win:Informational) | 0x5000 (CreateKey,DeleteKey) |
| | (same session) | | | Microsoft-Windows-Kernel-Process | {22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716} | 4 (win:Informational) | 0x10 (WINEVENT_KEYWORD_PROCESS) |
| | (same session) | | | Microsoft-Windows-Kernel-File | {EDD08927-9CC4-4E65-B970-C2560FB5C289} | 4 (win:Informational) | 0xc10 (KERNEL_FILE_KEYWORD_FILENAME,KERNEL_FILE_KEYWORD_DELETE_PATH,KERNEL_FILE_KEYWORD_RENAME_SETLINK_PATH) |
| 27 | PMService | Running | Trace | NOT EMITTED (no Provider section in the elevated detail output) | - | - | - |
| 28 | intel.collector.lbr | Running | Trace | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 5 | 0xffffffffffffffff (po:Scenario,po:Simple,po:Diagnostic,po:Performance,po:Idle,po:Thermal,po:PerfTrackContext,po:PowerSetting,po:RuntimeFx,po:SleepStudy,po:DiagnosticLight,po:PerformanceLight,po:SleepDiagnostic,po:WdiDiagnostic,po:TimerResolution,po:PowerAggregator,po:WakeDiagnostics,ms:ReservedKeyword44,ms:Telemetry,ms:Measures,ms:CriticalData,win:ResponseTime,win:SQM,System,Microsoft-Windows-Kernel-Power/Diagnostic,Microsoft-Windows-Kernel-Power/Thermal-Diagnostic,Microsoft-Windows-Kernel-Power/Thermal-Operational,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x2000000000000,0x4000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| 29 | NVIDIA-NVTOPPS-NOCAT | Running | Trace | {10DE00F0-50FE-4D0E-A83D-BAE3F58C94AA} | {10DE00F0-50FE-4D0E-A83D-BAE3F58C94AA} | 5 | 0x60000 |
| 30 | NVIDIA-NVTOPPS-FILTER | Running | Trace | {10DE00F0-50FE-4D0E-A83D-BAE3F58C94AA} | {10DE00F0-50FE-4D0E-A83D-BAE3F58C94AA} | 5 | 0x2000 |
| 31 | NVIDIA-NVTOPPS-NOCAT-SDK | Running | Trace | {B669FF83-9C30-41A7-A5E8-1A1283CB0367} | {B669FF83-9C30-41A7-A5E8-1A1283CB0367} | 5 | 0x80000 |
| 32 | pm2_igs | Running | Trace | {ECAA4712-4644-442F-B94C-A32F6CF8A499} | {ECAA4712-4644-442F-B94C-A32F6CF8A499} | 4 | 0x21 |
| | (same session) | | | Microsoft-Windows-D3D9 | {783ACA0A-790E-4D7F-8451-AA850511C6B9} | 255 | 0x8000000000000002 (Events,Microsoft-Windows-Direct3D9/Analytic) |
| | (same session) | | | Microsoft-Windows-Kernel-Process | {22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716} | 4 (win:Informational) | 0x8000000000000010 (WINEVENT_KEYWORD_PROCESS,Microsoft-Windows-Kernel-Process/Analytic) |
| | (same session) | | | Microsoft-Windows-DxgKrnl | {802EC45A-1E99-4B83-9920-87C98277BA9D} | 4 (win:Informational) | 0x8000841 (Base,Resource,LongHaul,Present) |
| | (same session) | | | Microsoft-Windows-Dwm-Core | {9E9BBA3C-2E38-40CB-99F4-9E8281425164} | 5 (win:Verbose) | 0x8000000000000081 (Composition,Scheduling,Microsoft-Windows-Dwm-Core/Diagnostic) |
| | (same session) | | | {8C9DD1AD-E6E5-4B07-B455-684A9D879900} | {8C9DD1AD-E6E5-4B07-B455-684A9D879900} | 5 | 0xffffffffffffffff |
| | (same session) | | | {AE4F8626-8265-40D1-A70B-11B64240E8E9} | {AE4F8626-8265-40D1-A70B-11B64240E8E9} | 4 | 0x1000000000000000 |
| | (same session) | | | {65CD4C8A-0848-4583-92A0-31C0FBAF00C0} | {65CD4C8A-0848-4583-92A0-31C0FBAF00C0} | 4 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-DXGI | {CA11C036-0102-4A2D-A6AD-F03CFED5D3C9} | 255 | 0x8000000000000002 (Events,Microsoft-Windows-DXGI/Analytic) |
| | (same session) | | | {0D216F06-82A6-4D49-BC4F-8F38AE56EFAB} | {0D216F06-82A6-4D49-BC4F-8F38AE56EFAB} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Win32k | {8C416C79-D49B-4F01-A467-E56D3AA8234C} | 4 (win:Informational) | 0x8400000440c01000 (Updates,MessagePump,MessagePumpInternalAndInput,ComponentHosting,Visualization,Microsoft-Windows-Win32k/Tracing,Microsoft-Windows-Win32k/Messages) |
| 33 | ScreenOnPowerStudyTraceSession | Running | Trace | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | 5 | 0x200 |
| | (same session) | | | {AE5C851E-B4B0-4F47-9D6A-2B2F02E39A5A} | {AE5C851E-B4B0-4F47-9D6A-2B2F02E39A5A} | 4 | 0x200 |
| | (same session) | | | {44E18DB2-6CFD-4A07-8FE7-6073794C531A} | {44E18DB2-6CFD-4A07-8FE7-6073794C531A} | 5 | 0x200 |
| | (same session) | | | {6E7C0F27-9CCE-4D40-BE33-5D2A6E8AC1D7} | {6E7C0F27-9CCE-4D40-BE33-5D2A6E8AC1D7} | 4 | 0x200 |
| 34 | SHS-12162026-074721-7-1ff | Running | Trace | {DC7C4FA6-01EF-4A88-BAB5-8D9FFDD7ACCC} | {DC7C4FA6-01EF-4A88-BAB5-8D9FFDD7ACCC} | 0 | 0x7 |
| | (same session) | | | {1989B8B1-E55B-4542-A4E2-327DC1F560F6} | {1989B8B1-E55B-4542-A4E2-327DC1F560F6} | 0 | 0x7 |
| | (same session) | | | {4DBA7E44-DA4B-496A-9777-BE4ECD6D60B4} | {4DBA7E44-DA4B-496A-9777-BE4ECD6D60B4} | 0 | 0x7 |
| | (same session) | | | {1B0AC240-CBB8-4D55-8539-9230A44081A5} | {1B0AC240-CBB8-4D55-8539-9230A44081A5} | 0 | 0x7 |
| | (same session) | | | {895F1F43-13E1-40CA-80CC-F31C3D368D4F} | {895F1F43-13E1-40CA-80CC-F31C3D368D4F} | 255 | 0x7 |
| | (same session) | | | {C0011577-86D0-41DB-BB2A-5108F58B0712} | {C0011577-86D0-41DB-BB2A-5108F58B0712} | 0 | 0x7 |
| | (same session) | | | {EFD43CF4-4462-4E94-BFAC-0F1D8546D2E4} | {EFD43CF4-4462-4E94-BFAC-0F1D8546D2E4} | 255 | 0x7 |
| | (same session) | | | {B1FD0E2C-6B17-4B34-8DB5-FB08C1AF2D65} | {B1FD0E2C-6B17-4B34-8DB5-FB08C1AF2D65} | 0 | 0x7 |
| | (same session) | | | {81A06CDF-FB7F-437E-90B2-07214A2B527D} | {81A06CDF-FB7F-437E-90B2-07214A2B527D} | 0 | 0x7 |
| 35 | 8696EAC4-1288-4288-A4EE-49EE431B0AD9 | Running | Trace | {EFB251E4-D454-4A02-B126-7FBB9D3991C3} | {EFB251E4-D454-4A02-B126-7FBB9D3991C3} | 4 | 0xffffffffffffffff |
| 36 | WINNETESP | Running | Trace | Microsoft-Windows-WinINet | {43D1A55C-76D6-4F7E-995C-64C711E5CAFE} | 5 (win:Verbose) | 0xffffffffffffffff (WININET_KEYWORD_HANDLES,WININET_KEYWORD_HTTP,WININET_KEYWORD_CONNECTION,WININET_KEYWORD_AUTH,WININET_KEYWORD_HTTPS,WININET_KEYWORD_AUTOPROXY,WININET_KEYWORD_COOKIES,WININET_KEYWORD_IE,WININET_KEYWORD_AOAC,WININET_KEYWORD_HTTPDIAG,WININET_KEYWORD_SEND,WININET_KEYWORD_RECEIVE,WININET_KEYWORD_MOBILE,WININET_KEYWORD_PII_PRESENT,WININET_KEYWORD_PACKET,win:ResponseTime,Microsoft-Windows-WinINet/Analytic,Microsoft-Windows-WinINet/UsageLog,Microsoft-Windows-WinINet/WebSocket,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000) |
| | (same session) | | | Microsoft-Windows-WebIO | {50B3E73C-9370-461D-BB9F-26F32D68887D} | 5 (win:Verbose) | 0xffffffffffffffff (Keyword.API,Keyword.SEND,Keyword.RECEIVE,Keyword.L3_CONNECT,Keyword.CLOSE,Keyword.SECURITY,Keyword.CONFIGURATION,Keyword.GLOBAL,Keyword.DROPPED,Keyword.PII_PRESENT,Keyword.PACKET,Keyword.ADDRESS,Keyword.CONTEXT_EVENT,Keyword.STATE_TRANSITION,Microsoft-Windows-WebIO/Diagnostic,Microsoft-Windows-WebIO-NDF/Diagnostic,Microsoft-Windows-WebIO/Operational,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x800000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000) |
| 37 | UpdateSessionOrchestration | Running | Trace | {6F697AEA-5499-5C54-AE6E-E1489D0A252F} | {6F697AEA-5499-5C54-AE6E-E1489D0A252F} | 5 | 0xffffffffffffffff |
| | (same session) | | | {59DD67CC-7CE1-52F8-CF74-FE8A257A2B6B} | {59DD67CC-7CE1-52F8-CF74-FE8A257A2B6B} | 5 | 0xffffffffffffffff |
| | (same session) | | | {1A827FB9-0FBA-5D06-5267-5D7E44DB171B} | {1A827FB9-0FBA-5D06-5267-5D7E44DB171B} | 5 | 0xffffffffffffffff |
| | (same session) | | | {A7116549-1568-584F-9D0B-06CD5DE15555} | {A7116549-1568-584F-9D0B-06CD5DE15555} | 5 | 0xffffffffffffffff |
| | (same session) | | | {2504BC27-0E8B-5FED-7A9F-D86972086285} | {2504BC27-0E8B-5FED-7A9F-D86972086285} | 5 | 0xffffffffffffffff |
| | (same session) | | | {B6ACEF34-FAB6-5909-6B6B-B1C2CC84057F} | {B6ACEF34-FAB6-5909-6B6B-B1C2CC84057F} | 5 | 0xffffffffffffffff |
| | (same session) | | | {A8B932C2-51EC-5C22-63FC-0115FD79B9E0} | {A8B932C2-51EC-5C22-63FC-0115FD79B9E0} | 5 | 0xffffffffffffffff |
| | (same session) | | | {72E191F5-7E83-5A62-3B1A-06D7B90FA13A} | {72E191F5-7E83-5A62-3B1A-06D7B90FA13A} | 5 | 0xffffffffffffffff |
| | (same session) | | | {808D4BF9-7AFC-59AF-968A-7EFD673EC933} | {808D4BF9-7AFC-59AF-968A-7EFD673EC933} | 5 | 0xffffffffffffffff |
| 38 | MoUxCoreWorker | Running | Trace | {18D6CBEB-1E21-500A-27E2-8BA2BEAC7C00} | {18D6CBEB-1E21-500A-27E2-8BA2BEAC7C00} | 5 | 0xffffffffffffffff |
| | (same session) | | | {AC8D9176-9EB4-5047-9B60-1AABC45281B8} | {AC8D9176-9EB4-5047-9B60-1AABC45281B8} | 5 | 0xffffffffffffffff |
| | (same session) | | | {AD031B74-9CED-5A36-5961-956127AF5B77} | {AD031B74-9CED-5A36-5961-956127AF5B77} | 5 | 0xffffffffffffffff |
| 39 | WinDiag-Realtime-Session | Running | Trace | {050BF899-DA06-4852-A63A-81E6B9A1C74F} | {050BF899-DA06-4852-A63A-81E6B9A1C74F} | 255 | 0x400000000000 |
| | (same session) | | | {490CEA65-C3CA-51D1-C3BF-6A71AD3D91A7} | {490CEA65-C3CA-51D1-C3BF-6A71AD3D91A7} | 255 | 0x3 |
| | (same session) | | | {487D6E37-1B9D-46D3-A8FD-54CE8BDF8A53} | {487D6E37-1B9D-46D3-A8FD-54CE8BDF8A53} | 255 | 0x400000000000 |
| | (same session) | | | {AE9F20F6-27E5-5267-366F-742828B45952} | {AE9F20F6-27E5-5267-366F-742828B45952} | 255 | 0xffffffffffffffff |
| | (same session) | | | {CF7F94B3-08DC-5257-422F-497D7DC86AB3} | {CF7F94B3-08DC-5257-422F-497D7DC86AB3} | 255 | 0x400000000000 |
| | (same session) | | | Microsoft-Windows-Kernel-Process | {22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716} | 255 | 0x10 (WINEVENT_KEYWORD_PROCESS) |
| | (same session) | | | {EE97CDC4-B095-5C70-6E37-A541EB74C2B5} | {EE97CDC4-B095-5C70-6E37-A541EB74C2B5} | 255 | 0x400000000000 |
| | (same session) | | | {678E492B-5DE1-50C5-7219-AE4AA7D6A141} | {678E492B-5DE1-50C5-7219-AE4AA7D6A141} | 255 | 0x1 |
| | (same session) | | | {2E635D8E-1107-4555-9319-32EEB895AAAE} | {2E635D8E-1107-4555-9319-32EEB895AAAE} | 255 | 0x800000000000 |
| | (same session) | | | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | 255 | 0x400000000000 |
| | (same session) | | | {50109FBD-6D85-5815-731E-C907ECA1607B} | {50109FBD-6D85-5815-731E-C907ECA1607B} | 5 | 0x2 |
| | (same session) | | | {63BCA7A1-77EC-4EA7-95D0-98D3F0C0EBF7} | {63BCA7A1-77EC-4EA7-95D0-98D3F0C0EBF7} | 255 | 0x800000000000 |
| | (same session) | | | {87410D84-3BAC-53D7-7F6A-D3257C8CC59F} | {87410D84-3BAC-53D7-7F6A-D3257C8CC59F} | 255 | 0xe00000000000 |
| | (same session) | | | {1377561D-9312-452C-AD13-C4A1C9C906E0} | {1377561D-9312-452C-AD13-C4A1C9C906E0} | 255 | 0x800000000000 |
| | (same session) | | | {43AC453B-97CD-4B51-4376-DB7C9BB963AC} | {43AC453B-97CD-4B51-4376-DB7C9BB963AC} | 255 | 0x6 |
| | (same session) | | | {30CAAE83-8EB3-4B59-B67E-E688F6F92E56} | {30CAAE83-8EB3-4B59-B67E-E688F6F92E56} | 255 | 0x400000000000 |
| | (same session) | | | {7E6B69B9-2AEC-4FB3-9426-69A0F2B61A86} | {7E6B69B9-2AEC-4FB3-9426-69A0F2B61A86} | 255 | 0x400000000000 |
| | (same session) | | | {165B9147-D66E-5F42-13B2-83614F6CD257} | {165B9147-D66E-5F42-13B2-83614F6CD257} | 255 | 0x400000000000 |
| | (same session) | | | Microsoft-Windows-Services | {0063715B-EEDA-4007-9429-AD526F62696E} | 255 | 0x10000 (Performance) |
| | (same session) | | | Microsoft-Windows-Diagnostics-PerfTrack | {030F2F57-ABD0-4427-BCF1-3A3587D7DC7D} | 255 | 0x1000000000000 (win:ResponseTime) |
| | (same session) | | | Microsoft-Windows-Win32k | {8C416C79-D49B-4F01-A467-E56D3AA8234C} | 255 | 0x100000060000 (UserActivity,UIUnresponsiveness,Composition) |
| | (same session) | | | {E305FB0F-DA8E-52B5-A918-7A4F17A2531A} | {E305FB0F-DA8E-52B5-A918-7A4F17A2531A} | 255 | 0x400000000000 |
| - | Microsoft-Windows-Rdp-Graphics-RdpIdd-Trace | Running | Trace | NOT EMITTED - no elevated detail read was performed for this listed session (name-column extraction limitation, disclosed; no additional elevation or re-read is authorised) | - | - | - |
| - | EndpointProtectionService2SentrySdk_Secure_ETW | Running | Trace | NOT EMITTED - no elevated detail read was performed for this listed session (name-column extraction limitation, disclosed; no additional elevation or re-read is authorised) | - | - | - |

## 7. Unique-name absence — affirmative

**No session of the run's name appears in the pre-start inventory.** The run-owned name `S51-ETWPREREQ-01-20261223142348` is **absent** from the 41 listed sessions and from the 39 elevated detail reads. The chosen name was therefore fresh, and the unique-name requirement is satisfied on the actual elevated evidence — not merely inferred from the start's exit status.

## 8. Session-start evidence — ONE attempt, elevated, exit 0

Exact invocation (run elevated inside the single authorised elevation; private root shown as `<run-scratch>`):

```
logman start S51-ETWPREREQ-01-20261223142348 -p Microsoft-Windows-Kernel-Process 0x10 win:Informational -o "<run-scratch>\etw\n102prereq.etl" -f bincirc -max 32 -ets
```

| Field | Value |
|---|---|
| Recorded timestamp (immediately before invocation) | **2026-12-23T14:26:26.4647481+08:00** |
| Exit code | **0** — verbatim output `The command completed successfully.` |
| Session name | `S51-ETWPREREQ-01-20261223142348` |
| Start attempts | **one — no retry of any kind, before or after** |

## 9. Stimulus — **NOT RUN**, and the exact reason

**The single stimulus `C:\Windows\System32\cmd.exe /c exit 7` was never launched.** No PID and no exit code were observed, because no stimulus process was ever created. This is the decisive deficiency of the session and it is stated without softening.

**The precise causal sequence, from the recorded timestamps:**

| Time (+08:00) | Event |
|---|---|
| 14:23:53.9067838 | The single elevation was requested; UAC consent granted; the elevated helper started at 14:23:54.6230751. |
| 14:23:55.3098448 | Elevated all-sessions pre-start inventory completed (exit 0). |
| 14:23:55.34 → ~14:26:26 | **39 mandatory elevated per-session detail reads** (1,105 provider blocks) executed — this took about **151 s**. |
| **14:25:53.9322655** | The non-elevated coordinator's **fixed 120-second readiness window expired** while the helper was still reading details; the coordinator recorded `started_marker=False` and wrote a **stimulus-failure marker**, stating `stimulus_not_launched=session-not-started`. |
| 14:26:26.4647481 | The helper performed its **one** `logman start` (exit 0) and wrote the started marker. |
| 14:26:26.6 | The helper found the **already-present** stimulus-failure marker, ended its wait immediately and stopped the session. |

**Root cause and responsibility.** The defect is in **this run's own orchestration design**: the coordinator's readiness wait was fixed at 120 s while the assignment simultaneously requires a full per-session detail inventory whose cost was unknown and proved larger. The gate was designed to **fail closed**, and it did. **The host and the authorised configuration were not at fault**; the start itself was accepted first time with exit 0. **No retry, no second stimulus, no second elevation and no workaround are permitted or attempted** (assignment §5, §9; dispatch §8).

## 10. Session-stop evidence — elevated, exit 0

Exact invocation (same single elevation):

```
logman stop S51-ETWPREREQ-01-20261223142348 -ets
```

| Field | Value |
|---|---|
| Recorded timestamp (immediately before invocation) | **2026-12-23T14:26:26.6021270+08:00** |
| Completion logged at | **2026-12-23T14:26:26.6405388+08:00** |
| Exit code | **0** — verbatim output `The command completed successfully.` |
| Stops issued | **one** (the `catch`-path safety stop did not execute) |

## 11. AUTHORITATIVE ELEVATED POST-STOP INVENTORY (step 4a) — published IN FULL, both forms

Produced **inside the same single elevation**, immediately after the stop. All-sessions read at `2026-12-23T14:26:27.1943232+08:00`, exit **0**; per-session detail reads followed, each exit **0**. Same field scope and exclusions as §6.

### 11.1 Form 1 — complete elevated `logman query -ets` (all sessions, verbatim)

~~~text

Data Collector Set                      Type                          Status
-------------------------------------------------------------------------------
NT Kernel Logger                        Trace                         Running 
Circular Kernel Context Logger          Trace                         Running 
Eventlog-Security                       Trace                         Running 
BioEnrollment                           Trace                         Running 
CimFSUnionFS-Filter                     Trace                         Running 
DiagLog                                 Trace                         Running 
Diagtrack-Listener                      Trace                         Running 
EventLog-Application                    Trace                         Running 
EventLog-System                         Trace                         Running 
FaceCredProv                            Trace                         Running 
FilterMgr-Logger                        Trace                         Running 
iclsClient                              Trace                         Running 
iclsProxy                               Trace                         Running 
Intel-Gfx-Driver                        Trace                         Running 
LwtNetLog                               Trace                         Running 
Microsoft-Windows-Rdp-Graphics-RdpIdd-Trace Trace                         Running 
NetCore                                 Trace                         Running 
NtfsLog                                 Trace                         Running 
PlatformLicenseManagerService           Trace                         Running 
RadioMgr                                Trace                         Running 
ReFSLog                                 Trace                         Running 
UBPM                                    Trace                         Running 
WdiContextLog                           Trace                         Running 
WiFiDriverIHVSession                    Trace                         Running 
WiFiSession                             Trace                         Running 
EndpointProtectionService2SentrySdk_Secure_ETW Trace                         Running 
SleepStudyTraceSession                  Trace                         Running 
CldFltLog                               Trace                         Running 
Windows-Compat-Inventory-InstallMon     Trace                         Running 
PMService                               Trace                         Running 
intel.collector.lbr                     Trace                         Running 
NVIDIA-NVTOPPS-NOCAT                    Trace                         Running 
NVIDIA-NVTOPPS-FILTER                   Trace                         Running 
NVIDIA-NVTOPPS-NOCAT-SDK                Trace                         Running 
pm2_igs                                 Trace                         Running 
ScreenOnPowerStudyTraceSession          Trace                         Running 
CAPISession                             Trace                         Running 
SHS-12162026-074721-7-1ff               Trace                         Running 
8696EAC4-1288-4288-A4EE-49EE431B0AD9    Trace                         Running 
WINNETESP                               Trace                         Running 
DTTSession                              Trace                         Running 
Terminal-Services-LSM-ApplicationLag-61228 Trace                         Running 
DCA_PMON                                Trace                         Running 
UpdateSessionOrchestration              Trace                         Running 
MoUxCoreWorker                          Trace                         Running 
WinDiag-Realtime-Session                Trace                         Running 

The command completed successfully.
~~~

**46** trace sessions were listed, all `Type: Trace`, all `Status: Running`.

### 11.2 Form 2 — elevated per-session detail and provider lists (verbatim extracted fields)

| # | Session | Status | Type | Provider (name) | Provider GUID | Level | KeywordsAny |
|---|---|---|---|---|---|---|---|
| 1 | NT Kernel Logger | Running | Trace | Windows Kernel Trace | {9E814AAD-3204-11D2-9A82-006008A86939} | 0 | 0x13101 (process,disk,pf,hf,net) |
| 2 | Circular Kernel Context Logger | Running | Trace | Circular Kernel Session Provider | {54DEA73A-ED1F-42A4-AF71-3E63D056F174} | 0 | 0x2065 (process,img,dpc,isr,hf) |
| 3 | Eventlog-Security | Running | Trace | NOT EMITTED (no Provider section in the elevated detail output) | - | - | - |
| 4 | BioEnrollment | Running | Trace | {A55D5A23-1A5B-580A-2BE5-D7188F43FAE1} | {A55D5A23-1A5B-580A-2BE5-D7188F43FAE1} | 255 | 0xffffffffffffffff |
| | (same session) | | | {4B8B1947-AE4D-54E2-826A-1AEE78EF05B2} | {4B8B1947-AE4D-54E2-826A-1AEE78EF05B2} | 255 | 0xffffffffffffffff |
| 5 | CimFSUnionFS-Filter | Running | Trace | {68D6FFD0-365A-579D-6D26-76B2A0AF1DDC} | {68D6FFD0-365A-579D-6D26-76B2A0AF1DDC} | 3 | 0xffffffff |
| | (same session) | | | {772FF917-30CF-50BD-D471-55A093EA8CF8} | {772FF917-30CF-50BD-D471-55A093EA8CF8} | 3 | 0xffffffff |
| 6 | DiagLog | Running | Trace | Microsoft-Windows-Kernel-AppCompat | {16A1ADC1-9B7F-4CD9-94B3-D8296AB1B130} | 255 | 0x8 (RegWrpAccessDenied) |
| | (same session) | | | Microsoft-Windows-Application-Experience | {EEF54E71-0661-422D-9A98-82FD4940B820} | 255 | 0x100 (WDI) |
| | (same session) | | | Microsoft-Windows-Kernel-PnP | {9C205A39-1250-487D-ABD7-E831C6290539} | 4 (win:Informational) | 0x48000 (DeviceStart,DeviceEject) |
| | (same session) | | | Microsoft-Windows-Diagnostics-Performance | {CFC18EC0-96B1-4EBA-961B-622CAEE05B0A} | 4 (win:Informational) | 0xa00000 (BootLoopback,ResolverLoopback) |
| | (same session) | | | Microsoft-Windows-Kernel-WDI | {2FF3E6B7-CB90-4700-9621-443F389734ED} | 255 | 0x200000000 (diag) |
| | (same session) | | | Microsoft-Windows-UAC-FileVirtualization | {C02AFC2B-E24E-4449-AD76-BCC2C2575EAD} | 255 | 0xffffffffffffffff (Microsoft-Windows-UAC-FileVirtualization/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-WHEA | {7B563579-53C8-44E7-8236-0F87B9FE6594} | 255 | 0x800 (WheaError) |
| | (same session) | | | Microsoft-Windows-Build-RegDll | {D39B6336-CFCB-483B-8C76-7C3E7D02BCB8} | 255 | 0xffffffffffffffff (Microsoft-Windows-Regsvr32/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-DesktopWindowManager-Diag | {31F60101-3703-48EA-8143-451F8DE779D2} | 4 | 0x2000000 |
| | (same session) | | | Microsoft-Windows-Diagnosis-DPS | {6BBA3851-2C7E-4DEA-8F54-31E5AFD029E3} | 255 | 0x1202000000 (scenario,notification,0x2000000) |
| | (same session) | | | Microsoft-Windows-Wininit | {206F6DEA-D3C5-4D10-BC72-989F03C8B84B} | 4 (win:Informational) | 0x20000 (PerfDiagnostics) |
| | (same session) | | | Microsoft-Windows-Kernel-BootDiagnostics | {96AC7637-5950-4A30-B8F7-E07E8E5734C1} | 4 (win:Informational) | 0xffffffffffffffff (win:ResponseTime,Microsoft-Windows-Kernel-BootDiagnostics/Diagnostic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-WER-Diag | {AD8AA069-A01B-40A0-BA40-948D1D8DEDC5} | 255 | 0xffffffffffffffff (win:WDIDiag,Microsoft-Windows-WER-Diag/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {E9F2D03A-747C-41C2-BB9A-02C62B6D5FCB} | {E9F2D03A-747C-41C2-BB9A-02C62B6D5FCB} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-DxgKrnl | {802EC45A-1E99-4B83-9920-87C98277BA9D} | 255 | 0x2030000 (DxgKrnl,DxgKrnl_WDI,MixedReality) |
| | (same session) | | | Microsoft-Windows-Program-Compatibility-Assistant | {4CB314DF-C11F-47D7-9C04-65FB0051561B} | 255 | 0xffffffffffffffff (WDI,ms:ReservedKeyword44,ms:Telemetry,ms:Measures,ms:CriticalData,Microsoft-Windows-Program-Compatibility-Assistant/Analytic,Microsoft-Windows-Application-Experience/Program-Compatibility-Assistant,Microsoft-Windows-Application-Experience/Program-Compatibility-Assistant/Analytic,Microsoft-Windows-Program-Compatibility-Assistant/CompatAfterUpgrade,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| | (same session) | | | Microsoft-Windows-AppXDeployment-Server | {3F471139-ACB7-4A01-B7A7-FF5DA4BA2D43} | 255 | 0xffffffffffffffff (APPXDEPLOYMENTSERVER_KEYWORD,VISUALELEMENTS_EXTENSION_KEYWORD,OSIM_KEYWORD,STATE_DEH_KEYWORD,AUTOPLAY_DEH_KEYWORD,COLLECTOREXTENSION_DEH_KEYWORD,PACKAGED_COM_DEH_KEYWORD,FILETYPE_DEH_KEYWORD,TRUST_DEH_KEYWORD,LICENSING_DEH_KEYWORD,DATAPACKAGEHOST_DEH_KEYWORD,CERTIFICATES_DEH_KEYWORD,APPX_BASE_DEH_KEYWORD,PROTOCOL_DEH_KEYWORD,MOCOM_HELPER_KEYWORD,RUNTIME_DEH_KEYWORD,BACKGROUND_TASKS_DEH_KEYWORD,DOWNLOAD_DEH_KEYWORD,APPXDEPLOYMENTSERVER_PERF_KEYWORD,MRT_DEH_KEYWORD,DSM_DEH_KEYWORD,APPMODEL_RUNTIME_DMR_KEYWORD,RESTRICTED_LAUNCH_DEH_KEYWORD,DEVICEACCESS_DEH_KEYWORD,INDEXEDDB_DEH_KEYWORD,MSAC_SIGNOUT_DEH_KEYWORD,SEARCHINDEXER_EXTENSION_KEYWORD,APPSYNC_DEH_KEYWORD,APPLYDATA_DEH_KEYWORD,ALARM_DEH_KEYWORD,GEOLOCATION_DEH_KEYWORD,PREINSTALLED_CONFIG_TASK_DEH_KEYWORD,UPDATE_MIGRATION_TASK_DEH_KEYWORD,WEB_ACCOUNT_PROVIDER_DEH_KEYWORD,APPSERVICE_DEH_KEYWORD,USERDATAACCESS_EXTENSION_KEYWORD,DIALPROTOCOL_DEH_KEYWORD,COMMUNICATION_BLOCKING_APP_DEH_KEYWORD,PHONECALLORIGIN_DEH_KEYWORD,WMIPROVIDER_EXTENSION_KEYWORD,LXP_DEH_KEYWORD,SERVER_EXTENSION_KEYWORD,ms:ReservedKeyword44,ms:Telemetry,ms:Measures,ms:CriticalData,win:ResponseTime,Microsoft-Windows-AppXDeploymentServer/Diagnostic,Microsoft-Windows-AppXDeploymentServer/Operational,Microsoft-Windows-AppXDeploymentServer/Debug,Microsoft-Windows-AppXDeploymentServer/Restricted,0x80,0x4000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 4 (win:Informational) | 0x3 (po:Scenario,po:Simple) |
| | (same session) | | | Microsoft-Windows-WinINet-Pca | {4860EA43-3F05-5FB8-20CE-7BA346A44747} | 4 (win:Informational) | 0x2000000 (WDI) |
| | (same session) | | | {E5B30460-9853-44E1-BCC4-D385E9058FDF} | {E5B30460-9853-44E1-BCC4-D385E9058FDF} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-ReadyBoost | {E6307A09-292C-497E-AAD6-498F68E2B619} | 4 (win:Informational) | 0x2000 (ReadyBoot) |
| | (same session) | | | Microsoft-Windows-ApplicationExperienceInfrastructure | {5EC13D8E-4B3F-422E-A7E7-3121A1D90C7A} | 255 | 0xffffffffffffffff (Application,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 4 (win:Informational) | 0x20000 (PerfDiagnostics) |
| | (same session) | | | Microsoft-Windows-COM | {D4263C98-310C-4D97-BA39-B55354F08584} | 255 | 0xffffffffffffffff (COM_CLASSNOTREG_ERROR,Microsoft-Windows-COM/Analytic,0x1,0x2,0x4,0x8,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-UAC | {E7558269-3FA5-46ED-9F4D-3C6E282DDE55} | 255 | 0xffffffffffffffff (Microsoft-Windows-UAC/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Video-For-Windows | {712ABB2D-D806-4B42-9682-26DA01D8B307} | 255 | 0xffffffffffffffff (Application,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Shell-Core | {30336ED4-E327-447C-9DE0-51B652C86108} | 4 (win:Informational) | 0x2000000 (WDI) |
| | (same session) | | | Microsoft-Windows-User-Loader | {B059B83F-D946-4B13-87CA-4292839DC2F2} | 255 | 0xffffffffffffffff (USER_LOADER_KEYWORD_DEPRECATED_DLL,USER_LOADER_FATAL_CALLBACK_EXCEPTION,USER_LOADER_KEYWORD_LOAD_FAILURE,USER_LOADER_LAUNCH_16BIT_APP,USER_LOADER_KEYWORD_COMPONENT_ON_DEMAND,USER_LOADER_KEYWORD_LOAD_FATAL_ERROR,Application,Microsoft-Windows-User-Loader/Operational,Microsoft-Windows-User-Loader/Analytic,0x1,0x2,0x4,0x8,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000) |
| 7 | Diagtrack-Listener | Running | Trace | {08B15CE7-C9FF-5E64-0D16-66589573C50F} | {08B15CE7-C9FF-5E64-0D16-66589573C50F} | 255 | 0xe00000000000 |
| | (same session) | | | {B99CDB5A-039C-5046-E672-1A0DE0A40211} | {B99CDB5A-039C-5046-E672-1A0DE0A40211} | 255 | 0x800000000000 |
| | (same session) | | | {B55277C9-CA4F-5F9F-8472-7DF602155040} | {B55277C9-CA4F-5F9F-8472-7DF602155040} | 255 | 0x800000000000 |
| | (same session) | | | {6F697AEA-5499-5C54-AE6E-E1489D0A252F} | {6F697AEA-5499-5C54-AE6E-E1489D0A252F} | 255 | 0x800000000000 |
| | (same session) | | | {6C28C7E5-331B-4437-9C69-5352A2F7F296} | {6C28C7E5-331B-4437-9C69-5352A2F7F296} | 255 | 0x400000000000 |
| | (same session) | | | {D72A5DF2-1372-45E2-A080-C81221D484D0} | {D72A5DF2-1372-45E2-A080-C81221D484D0} | 255 | 0x800000000000 |
| | (same session) | | | {9CAC2D9B-E081-4AB7-8C3E-30D117BCEF93} | {9CAC2D9B-E081-4AB7-8C3E-30D117BCEF93} | 255 | 0x1 |
| | (same session) | | | {8EFF71C4-CB3E-5664-86BF-7E15BD6F9FA4} | {8EFF71C4-CB3E-5664-86BF-7E15BD6F9FA4} | 255 | 0x1 |
| | (same session) | | | {754DE735-CCD5-46B2-8D0B-FCA8AC52C3DE} | {754DE735-CCD5-46B2-8D0B-FCA8AC52C3DE} | 255 | 0x800000000000 |
| | (same session) | | | {206BA7A1-88E8-4ABB-B6B8-28937E82C72B} | {206BA7A1-88E8-4ABB-B6B8-28937E82C72B} | 255 | 0x1 |
| | (same session) | | | {05C32102-40E0-4B2B-B778-E5FD577C472B} | {05C32102-40E0-4B2B-B778-E5FD577C472B} | 255 | 0x800000000000 |
| | (same session) | | | {FF91E668-F7BE-577E-14A3-44D801CCCFA0} | {FF91E668-F7BE-577E-14A3-44D801CCCFA0} | 255 | 0x800000000000 |
| | (same session) | | | {4334A9FF-B1B9-534B-1F0D-EA0F1A272A28} | {4334A9FF-B1B9-534B-1F0D-EA0F1A272A28} | 255 | 0x800000000000 |
| | (same session) | | | {339F227C-579C-4259-860C-F810655E6466} | {339F227C-579C-4259-860C-F810655E6466} | 255 | 0x400000000000 |
| | (same session) | | | {887A5AE9-91CD-43A1-9126-48CF71D0529A} | {887A5AE9-91CD-43A1-9126-48CF71D0529A} | 255 | 0xe00000000000 |
| | (same session) | | | {E00465DE-86B7-5EF4-7A62-A6EED76AB1BA} | {E00465DE-86B7-5EF4-7A62-A6EED76AB1BA} | 255 | 0x800000000000 |
| | (same session) | | | {7A55858E-4B38-456D-B418-093C86D92E87} | {7A55858E-4B38-456D-B418-093C86D92E87} | 255 | 0x800000000000 |
| | (same session) | | | {7005B728-04A6-4FA4-B213-8FAAB88F877B} | {7005B728-04A6-4FA4-B213-8FAAB88F877B} | 255 | 0x800000000000 |
| | (same session) | | | {6D925246-8771-5BA9-515D-62B322D5F992} | {6D925246-8771-5BA9-515D-62B322D5F992} | 255 | 0x800000000000 |
| | (same session) | | | {5BD34119-2EDE-4BAC-9206-4D9391ED8140} | {5BD34119-2EDE-4BAC-9206-4D9391ED8140} | 255 | 0x800000000000 |
| | (same session) | | | {E34441D9-5BCF-4958-B787-3BF824F362D7} | {E34441D9-5BCF-4958-B787-3BF824F362D7} | 255 | 0x800000000000 |
| | (same session) | | | {5FC48AED-2EB8-4CD4-9C87-54700C4B7B26} | {5FC48AED-2EB8-4CD4-9C87-54700C4B7B26} | 255 | 0x800000000000 |
| | (same session) | | | {8BE48F34-1F58-4180-8C12-DBE6E6E71A81} | {8BE48F34-1F58-4180-8C12-DBE6E6E71A81} | 255 | 0x800000000000 |
| | (same session) | | | {7426391C-7342-424B-A143-B18F386D5EC2} | {7426391C-7342-424B-A143-B18F386D5EC2} | 255 | 0x800000000000 |
| | (same session) | | | {59DD67CC-7CE1-52F8-CF74-FE8A257A2B6B} | {59DD67CC-7CE1-52F8-CF74-FE8A257A2B6B} | 255 | 0xc00000000000 |
| | (same session) | | | {4263C286-3C4F-56C8-3FE2-CC0331449B53} | {4263C286-3C4F-56C8-3FE2-CC0331449B53} | 255 | 0x800000000000 |
| | (same session) | | | {F808933E-BDFC-4E49-8DC9-0373474D72BD} | {F808933E-BDFC-4E49-8DC9-0373474D72BD} | 255 | 0x800000000000 |
| | (same session) | | | {3A82F218-FCC2-4183-AFE9-A0FEBC4416EE} | {3A82F218-FCC2-4183-AFE9-A0FEBC4416EE} | 255 | 0xe00000000000 |
| | (same session) | | | {C8BDE9FF-F31F-59DC-6C27-CA37C516ADA5} | {C8BDE9FF-F31F-59DC-6C27-CA37C516ADA5} | 255 | 0xe00000000000 |
| | (same session) | | | {F4A7D46E-4720-49DF-BA75-6E11BDBBC08F} | {F4A7D46E-4720-49DF-BA75-6E11BDBBC08F} | 255 | 0x800000000000 |
| | (same session) | | | {8255D46F-2881-4753-8567-0D19628F88E4} | {8255D46F-2881-4753-8567-0D19628F88E4} | 255 | 0x800000000000 |
| | (same session) | | | {487D6E37-1B9D-46D3-A8FD-54CE8BDF8A53} | {487D6E37-1B9D-46D3-A8FD-54CE8BDF8A53} | 255 | 0x800000000000 |
| | (same session) | | | {C6998471-62CD-424D-A9A3-FE4C1FA378A4} | {C6998471-62CD-424D-A9A3-FE4C1FA378A4} | 255 | 0xe00000000000 |
| | (same session) | | | {FE6BF393-E8B6-4246-A3CD-C92ECC085080} | {FE6BF393-E8B6-4246-A3CD-C92ECC085080} | 255 | 0x800000000000 |
| | (same session) | | | {EC4BA041-1DFE-5F76-EF6D-0251DA19D178} | {EC4BA041-1DFE-5F76-EF6D-0251DA19D178} | 255 | 0x400000000000 |
| | (same session) | | | {AC7009A2-C62E-471E-AE10-DA51E87873B3} | {AC7009A2-C62E-471E-AE10-DA51E87873B3} | 255 | 0x800000000000 |
| | (same session) | | | {84C9AA7C-C770-41E6-8ADA-D3134CF17916} | {84C9AA7C-C770-41E6-8ADA-D3134CF17916} | 255 | 0x1 |
| | (same session) | | | {7250C429-2011-47A6-9959-1A7CAB999A4D} | {7250C429-2011-47A6-9959-1A7CAB999A4D} | 255 | 0x800000000000 |
| | (same session) | | | {1080C429-2011-47A6-9959-1A7CAB999A84} | {1080C429-2011-47A6-9959-1A7CAB999A84} | 255 | 0x800000000000 |
| | (same session) | | | {EDBC22A4-0F18-55DB-8A56-1F727DBAF8BA} | {EDBC22A4-0F18-55DB-8A56-1F727DBAF8BA} | 255 | 0x800000000000 |
| | (same session) | | | {C7AE4158-6E47-553E-7B24-66D9EF470842} | {C7AE4158-6E47-553E-7B24-66D9EF470842} | 255 | 0x800000000000 |
| | (same session) | | | {AC279D34-9527-4F16-81E7-E87DD94F8E71} | {AC279D34-9527-4F16-81E7-E87DD94F8E71} | 255 | 0x800000000000 |
| | (same session) | | | {6D357DBE-57A2-5317-7970-19192E402AE6} | {6D357DBE-57A2-5317-7970-19192E402AE6} | 255 | 0x800000000000 |
| | (same session) | | | {29E24D06-9F27-4503-85C7-ACAA2F07E277} | {29E24D06-9F27-4503-85C7-ACAA2F07E277} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Store | {9C2A37F3-E5FD-5CAE-BCD1-43DAFEEE1FF0} | 255 | 0x800000000000 |
| | (same session) | | | {099EED30-EF6B-4E21-A651-7FB5B1412CE2} | {099EED30-EF6B-4E21-A651-7FB5B1412CE2} | 255 | 0x800000000000 |
| | (same session) | | | {04E7BAD5-F665-4F6E-9678-80646A3201AD} | {04E7BAD5-F665-4F6E-9678-80646A3201AD} | 255 | 0x800000000000 |
| | (same session) | | | {6F93ACD0-1C1C-5637-8860-E38DC9DD1E69} | {6F93ACD0-1C1C-5637-8860-E38DC9DD1E69} | 255 | 0xe00000000000 |
| | (same session) | | | {C409A890-86DA-5BCD-5100-63BA56E5103A} | {C409A890-86DA-5BCD-5100-63BA56E5103A} | 255 | 0x800000000000 |
| | (same session) | | | {BE67D3C2-D95C-56E8-FE52-ED51AE2B0BE2} | {BE67D3C2-D95C-56E8-FE52-ED51AE2B0BE2} | 255 | 0x800000000000 |
| | (same session) | | | {A248B46E-4AC2-427F-A8CA-AE048AF50ED0} | {A248B46E-4AC2-427F-A8CA-AE048AF50ED0} | 255 | 0x800000000000 |
| | (same session) | | | {60CC50B5-BD55-4C29-8EC0-105BA0E60F97} | {60CC50B5-BD55-4C29-8EC0-105BA0E60F97} | 255 | 0x1 |
| | (same session) | | | {271443AA-A661-5688-9CAD-C079D9D09425} | {271443AA-A661-5688-9CAD-C079D9D09425} | 255 | 0x800000000000 |
| | (same session) | | | {03D4C679-9C25-551A-D704-C444051B9B18} | {03D4C679-9C25-551A-D704-C444051B9B18} | 255 | 0x800000000000 |
| | (same session) | | | {B66B577F-AE49-5CCF-D2D7-8EB96BFD440C} | {B66B577F-AE49-5CCF-D2D7-8EB96BFD440C} | 255 | 0xe00000000000 |
| | (same session) | | | {EC330296-D0FC-47F4-92D0-8EEF37131FBB} | {EC330296-D0FC-47F4-92D0-8EEF37131FBB} | 255 | 0x800000000000 |
| | (same session) | | | {2A3F371B-4465-5A29-36C3-A923479873E3} | {2A3F371B-4465-5A29-36C3-A923479873E3} | 255 | 0x800000000000 |
| | (same session) | | | {025D2741-697B-5E0E-7E77-9A36140251F7} | {025D2741-697B-5E0E-7E77-9A36140251F7} | 255 | 0xc00000000000 |
| | (same session) | | | {333554E9-6E24-499E-B526-D6A2A8D6AEC5} | {333554E9-6E24-499E-B526-D6A2A8D6AEC5} | 255 | 0xe00000000000 |
| | (same session) | | | {F59CBD50-D35F-5F97-EBFA-8F00F4B2C0D3} | {F59CBD50-D35F-5F97-EBFA-8F00F4B2C0D3} | 255 | 0x800000000000 |
| | (same session) | | | {E69602DB-A505-4CFD-A853-81B3A6C98168} | {E69602DB-A505-4CFD-A853-81B3A6C98168} | 255 | 0x800000000000 |
| | (same session) | | | {836D9D37-46C1-41BE-A956-09B88F964468} | {836D9D37-46C1-41BE-A956-09B88F964468} | 255 | 0x800000000000 |
| | (same session) | | | {3EB30880-CC91-5EB0-24A0-50A6A52315FC} | {3EB30880-CC91-5EB0-24A0-50A6A52315FC} | 255 | 0x800000000000 |
| | (same session) | | | {3A26B1FF-7484-7484-7484-15261F42614D} | {3A26B1FF-7484-7484-7484-15261F42614D} | 255 | 0x800000000000 |
| | (same session) | | | {72CFBAE6-8554-5F68-65EC-1C67466EE38A} | {72CFBAE6-8554-5F68-65EC-1C67466EE38A} | 255 | 0x800000000000 |
| | (same session) | | | {39C84785-FE74-4601-9E68-408A7EFAB941} | {39C84785-FE74-4601-9E68-408A7EFAB941} | 255 | 0x800000000000 |
| | (same session) | | | {1E76A7F0-2ACD-5F39-DBBF-C3EB7793BF64} | {1E76A7F0-2ACD-5F39-DBBF-C3EB7793BF64} | 255 | 0xffffffffffffffff |
| | (same session) | | | {D0E0BD47-9AF0-445E-B368-D83796596621} | {D0E0BD47-9AF0-445E-B368-D83796596621} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Kernel-Process | {22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716} | 4 (win:Informational) | 0x800 (WINEVENT_KEYWORD_ENABLE_PROCESS_TRACING_CALLBACKS) |
| | (same session) | | | {17C36CF4-AFFE-416F-9D44-194E852E1E57} | {17C36CF4-AFFE-416F-9D44-194E852E1E57} | 255 | 0x800000000000 |
| | (same session) | | | {F66FBC67-878A-55EC-6076-60045EB497D7} | {F66FBC67-878A-55EC-6076-60045EB497D7} | 255 | 0x800000000000 |
| | (same session) | | | {F13CD440-A9B2-4D51-8B09-62DC6AD60194} | {F13CD440-A9B2-4D51-8B09-62DC6AD60194} | 255 | 0x800000000000 |
| | (same session) | | | {99EB7B56-F3C6-558C-B9F6-09A33ABB4C83} | {99EB7B56-F3C6-558C-B9F6-09A33ABB4C83} | 255 | 0x800000000000 |
| | (same session) | | | {73AC0429-F834-4D3A-2011-724FAE5B8641} | {73AC0429-F834-4D3A-2011-724FAE5B8641} | 255 | 0x800000000000 |
| | (same session) | | | {724A3824-7387-449A-825E-B135F2CA4C57} | {724A3824-7387-449A-825E-B135F2CA4C57} | 255 | 0x800000000000 |
| | (same session) | | | {6BF6822C-AC65-44BC-AECE-7131F4B215D6} | {6BF6822C-AC65-44BC-AECE-7131F4B215D6} | 255 | 0x800000000000 |
| | (same session) | | | {2E74FF65-BBDA-5E80-4C0A-BD8320D4223B} | {2E74FF65-BBDA-5E80-4C0A-BD8320D4223B} | 255 | 0x800000000000 |
| | (same session) | | | {2216B6DE-B82C-56A0-5760-0CE1B6322C13} | {2216B6DE-B82C-56A0-5760-0CE1B6322C13} | 255 | 0x800000000000 |
| | (same session) | | | {18D6CBEB-1E21-500A-27E2-8BA2BEAC7C00} | {18D6CBEB-1E21-500A-27E2-8BA2BEAC7C00} | 255 | 0x400000000000 |
| | (same session) | | | {FB3CD94D-95EF-5A73-B35C-6C78451095EF} | {FB3CD94D-95EF-5A73-B35C-6C78451095EF} | 255 | 0x800000000000 |
| | (same session) | | | {DBFFFD42-1980-5446-4A29-43079C95EC01} | {DBFFFD42-1980-5446-4A29-43079C95EC01} | 255 | 0x800000000000 |
| | (same session) | | | {B45AD090-EA0A-42FD-891B-8310C74E385C} | {B45AD090-EA0A-42FD-891B-8310C74E385C} | 255 | 0x800000000000 |
| | (same session) | | | {7AF898D7-7E0E-518D-5F96-B1E79239484C} | {7AF898D7-7E0E-518D-5F96-B1E79239484C} | 255 | 0x800000000000 |
| | (same session) | | | {47671FFB-F312-4F6A-AC77-77D551EA7549} | {47671FFB-F312-4F6A-AC77-77D551EA7549} | 255 | 0x800000000000 |
| | (same session) | | | {160F0649-EFDE-47B7-832F-05ED000FC453} | {160F0649-EFDE-47B7-832F-05ED000FC453} | 255 | 0x800000000000 |
| | (same session) | | | {CB4A6BD7-7420-475A-AFFF-7EE00DEA81E5} | {CB4A6BD7-7420-475A-AFFF-7EE00DEA81E5} | 255 | 0x800000000000 |
| | (same session) | | | {CAE82C8B-0097-4C53-9D72-F56D14C1284F} | {CAE82C8B-0097-4C53-9D72-F56D14C1284F} | 255 | 0x800000000000 |
| | (same session) | | | {9EFCB348-D13C-4B3A-8AB1-869AAB424C34} | {9EFCB348-D13C-4B3A-8AB1-869AAB424C34} | 255 | 0x800000000000 |
| | (same session) | | | {23B76A75-CE4F-56EF-F903-C3A2D6AE3F6B} | {23B76A75-CE4F-56EF-F903-C3A2D6AE3F6B} | 255 | 0x800000000000 |
| | (same session) | | | {17BC862C-6DB8-49A7-945D-9F101535416F} | {17BC862C-6DB8-49A7-945D-9F101535416F} | 255 | 0x800000000000 |
| | (same session) | | | {EF13FD42-546B-44EB-983E-96A2679071FF} | {EF13FD42-546B-44EB-983E-96A2679071FF} | 255 | 0x800000000000 |
| | (same session) | | | {CC79CF77-70D9-4082-9B52-23F3A3E92FE4} | {CC79CF77-70D9-4082-9B52-23F3A3E92FE4} | 255 | 0x400000000000 |
| | (same session) | | | {948FFA53-821A-5FB0-0D72-0054D2E10885} | {948FFA53-821A-5FB0-0D72-0054D2E10885} | 255 | 0x800000000000 |
| | (same session) | | | {D078F0D3-CB50-57B6-6A43-D4E27E144F0B} | {D078F0D3-CB50-57B6-6A43-D4E27E144F0B} | 255 | 0x800000000000 |
| | (same session) | | | {44492B72-A8E2-4F20-B0AE-F1D437657C92} | {44492B72-A8E2-4F20-B0AE-F1D437657C92} | 255 | 0x400000000000 |
| | (same session) | | | {290437A7-8178-4F08-A567-583CED6A1D8A} | {290437A7-8178-4F08-A567-583CED6A1D8A} | 255 | 0x800000000000 |
| | (same session) | | | {1F3720B0-33AF-40D1-8514-7CE08DA55484} | {1F3720B0-33AF-40D1-8514-7CE08DA55484} | 255 | 0x800000000000 |
| | (same session) | | | {28DCC28B-3E31-527B-EFD6-B4CC4D73D158} | {28DCC28B-3E31-527B-EFD6-B4CC4D73D158} | 255 | 0xe00000000000 |
| | (same session) | | | {28DCC28B-3E31-527B-EFD6-B4CC4D73D157} | {28DCC28B-3E31-527B-EFD6-B4CC4D73D157} | 255 | 0xe00000000000 |
| | (same session) | | | {FBDC4594-A4A9-5F04-AF86-7BD18A7938B9} | {FBDC4594-A4A9-5F04-AF86-7BD18A7938B9} | 255 | 0x1 |
| | (same session) | | | {D4A9C1EA-F3E3-5D14-8028-079B119CDDA7} | {D4A9C1EA-F3E3-5D14-8028-079B119CDDA7} | 255 | 0x800000000000 |
| | (same session) | | | {3D6120A6-0986-51C4-213A-E2975903051D} | {3D6120A6-0986-51C4-213A-E2975903051D} | 255 | 0x400000000000 |
| | (same session) | | | {2239A361-72F6-42F7-BDEA-4071F3725C22} | {2239A361-72F6-42F7-BDEA-4071F3725C22} | 255 | 0xe00000000000 |
| | (same session) | | | {D0034F5E-3686-5A74-DC48-5A22DD4F3D5B} | {D0034F5E-3686-5A74-DC48-5A22DD4F3D5B} | 255 | 0x800000000000 |
| | (same session) | | | {B69CF1C4-DDBA-4E55-8B40-4A23EC8CCC97} | {B69CF1C4-DDBA-4E55-8B40-4A23EC8CCC97} | 255 | 0x800000000000 |
| | (same session) | | | {81FD9AA4-34B7-5415-4E8C-FC7484D4DA55} | {81FD9AA4-34B7-5415-4E8C-FC7484D4DA55} | 255 | 0x400000000000 |
| | (same session) | | | {61D5C496-C69B-5B72-DE0A-29248A17CACE} | {61D5C496-C69B-5B72-DE0A-29248A17CACE} | 255 | 0x800000000000 |
| | (same session) | | | {2B1488D0-4158-4F7B-B43A-7A0725E370D9} | {2B1488D0-4158-4F7B-B43A-7A0725E370D9} | 255 | 0x800000000000 |
| | (same session) | | | {A23BD382-12AB-4F02-A0D7-273153F8B65A} | {A23BD382-12AB-4F02-A0D7-273153F8B65A} | 255 | 0x800000000000 |
| | (same session) | | | {3494CF41-B0CD-5B73-3F0F-0A9529A68869} | {3494CF41-B0CD-5B73-3F0F-0A9529A68869} | 255 | 0x800000000000 |
| | (same session) | | | {1491F89F-C57D-4135-8E05-76F0F68124A8} | {1491F89F-C57D-4135-8E05-76F0F68124A8} | 255 | 0x400000000000 |
| | (same session) | | | {8601BF69-AB27-4735-8FD6-C62FDAC9CFAA} | {8601BF69-AB27-4735-8FD6-C62FDAC9CFAA} | 255 | 0xe00000000000 |
| | (same session) | | | Microsoft-Windows-PDC | {A6BF0DEB-3659-40AD-9F81-E25AF62CE3C7} | 4 (win:Informational) | 0x10 (Cs) |
| | (same session) | | | {9BFA0C89-0339-4BD1-B631-E8CD1D909C41} | {9BFA0C89-0339-4BD1-B631-E8CD1D909C41} | 255 | 0x800000000000 |
| | (same session) | | | {4E04241F-30F8-5111-A04E-DF3C9C867433} | {4E04241F-30F8-5111-A04E-DF3C9C867433} | 255 | 0x800000000000 |
| | (same session) | | | {17358E66-4C47-59AC-3D43-72C0C70DBF5D} | {17358E66-4C47-59AC-3D43-72C0C70DBF5D} | 255 | 0x800000000000 |
| | (same session) | | | {CE491DDE-A0C2-4DE6-ACB1-B2712CF96FDA} | {CE491DDE-A0C2-4DE6-ACB1-B2712CF96FDA} | 255 | 0x800000000000 |
| | (same session) | | | {880E5D98-55D3-50C7-F8B7-B1FEAFDB7FD2} | {880E5D98-55D3-50C7-F8B7-B1FEAFDB7FD2} | 1 | 0x10 |
| | (same session) | | | {13CF3416-EB40-5D96-6413-E32D6EDF8024} | {13CF3416-EB40-5D96-6413-E32D6EDF8024} | 255 | 0x800000000000 |
| | (same session) | | | {0E6F34B3-0637-55AB-F0BB-8B8FA83EDA04} | {0E6F34B3-0637-55AB-F0BB-8B8FA83EDA04} | 255 | 0x800000000000 |
| | (same session) | | | {AF397EF2-8E48-4961-BA48-646A5D38CF54} | {AF397EF2-8E48-4961-BA48-646A5D38CF54} | 255 | 0x800000000000 |
| | (same session) | | | {AC8D9176-9EB4-5047-9B60-1AABC45281B8} | {AC8D9176-9EB4-5047-9B60-1AABC45281B8} | 255 | 0x400000000000 |
| | (same session) | | | Microsoft-Windows-UserPnp | {96F4A050-7E31-453C-88BE-9634F4E02139} | 4 (win:Informational) | 0x1 (PerfTrackContext) |
| | (same session) | | | {76AD4308-DF7C-5F43-E668-FCEA4FA1179D} | {76AD4308-DF7C-5F43-E668-FCEA4FA1179D} | 255 | 0x800000000000 |
| | (same session) | | | {5D8A4270-2086-4F21-A89D-F53FC3D1E451} | {5D8A4270-2086-4F21-A89D-F53FC3D1E451} | 255 | 0x800000000000 |
| | (same session) | | | {262CDE7A-5C84-46CF-9420-94963791EF69} | {262CDE7A-5C84-46CF-9420-94963791EF69} | 255 | 0x800000000000 |
| | (same session) | | | {31F05CCD-99D9-5674-0E43-36E104F04D22} | {31F05CCD-99D9-5674-0E43-36E104F04D22} | 255 | 0xe00000000000 |
| | (same session) | | | {E40394CD-2AAA-5272-67E5-25251EF10729} | {E40394CD-2AAA-5272-67E5-25251EF10729} | 255 | 0x800000000000 |
| | (same session) | | | {5433A97D-0CDF-5850-1F11-266C23B13129} | {5433A97D-0CDF-5850-1F11-266C23B13129} | 255 | 0x800000000000 |
| | (same session) | | | {3E0D88DE-AE5C-438A-BB1C-C2E627F8AECB} | {3E0D88DE-AE5C-438A-BB1C-C2E627F8AECB} | 255 | 0x800000000000 |
| | (same session) | | | {7A0E2C1E-2D26-5F4F-8063-2E15279E403A} | {7A0E2C1E-2D26-5F4F-8063-2E15279E403A} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 4 (win:Informational) | 0x41 (po:Scenario,po:PerfTrackContext) |
| | (same session) | | | {00DE11A2-EC06-58E5-1A2B-21BB21DBEE4B} | {00DE11A2-EC06-58E5-1A2B-21BB21DBEE4B} | 255 | 0x800000000000 |
| | (same session) | | | {A0B6BE33-B959-50C3-3C92-8451B6F965C3} | {A0B6BE33-B959-50C3-3C92-8451B6F965C3} | 5 | 0x1 |
| | (same session) | | | {41D006BF-1A11-4122-A0EB-0EA2AE688045} | {41D006BF-1A11-4122-A0EB-0EA2AE688045} | 255 | 0x800000000000 |
| | (same session) | | | {A7116549-1568-584F-9D0B-06CD5DE15555} | {A7116549-1568-584F-9D0B-06CD5DE15555} | 255 | 0xc00000000000 |
| | (same session) | | | {FD2871A3-10E3-41E4-8083-7DF361BE6127} | {FD2871A3-10E3-41E4-8083-7DF361BE6127} | 255 | 0x800000000000 |
| | (same session) | | | {BBC9A2C9-EEED-58D4-9483-6C87118F9EC6} | {BBC9A2C9-EEED-58D4-9483-6C87118F9EC6} | 255 | 0x400000000000 |
| | (same session) | | | {197D66B0-6FEF-5813-B218-61700C23B756} | {197D66B0-6FEF-5813-B218-61700C23B756} | 255 | 0x800000000000 |
| | (same session) | | | {45AF8F9A-33C2-4998-AA67-FA2E10386E52} | {45AF8F9A-33C2-4998-AA67-FA2E10386E52} | 255 | 0x800000000000 |
| | (same session) | | | {19F3C2D5-CE3B-522F-895E-F4F0442D8B5C} | {19F3C2D5-CE3B-522F-895E-F4F0442D8B5C} | 255 | 0xe00000000000 |
| | (same session) | | | {6C0EBBBB-C292-457D-9675-DFCC1C0D58B0} | {6C0EBBBB-C292-457D-9675-DFCC1C0D58B0} | 255 | 0xe00000000000 |
| | (same session) | | | {C1D9E4B6-7283-536F-6139-A9CA775B5387} | {C1D9E4B6-7283-536F-6139-A9CA775B5387} | 255 | 0x800000000000 |
| | (same session) | | | {A4C978C0-FE84-4003-8C9C-E3F26BF3F26A} | {A4C978C0-FE84-4003-8C9C-E3F26BF3F26A} | 255 | 0x800000000000 |
| | (same session) | | | {47512F39-6EF9-48EF-850D-156E66D379F4} | {47512F39-6EF9-48EF-850D-156E66D379F4} | 255 | 0x800000000000 |
| | (same session) | | | {2504BC27-0E8B-5FED-7A9F-D86972086285} | {2504BC27-0E8B-5FED-7A9F-D86972086285} | 255 | 0x400000000000 |
| | (same session) | | | {F3A71A4B-6118-4257-8CCB-39A33BA059D4} | {F3A71A4B-6118-4257-8CCB-39A33BA059D4} | 255 | 0x400000000000 |
| | (same session) | | | {ACFE6E7D-F51D-52F7-02CC-964146987527} | {ACFE6E7D-F51D-52F7-02CC-964146987527} | 255 | 0x800000000000 |
| | (same session) | | | {87BA0EA5-FE69-5002-9A52-849C32319A2B} | {87BA0EA5-FE69-5002-9A52-849C32319A2B} | 255 | 0x800000000000 |
| | (same session) | | | {33BA741B-8B23-4C8E-86CF-68BD5A761BEA} | {33BA741B-8B23-4C8E-86CF-68BD5A761BEA} | 255 | 0x800000000000 |
| | (same session) | | | {1AE2A4C4-584E-55D6-C3B4-34F66C80187B} | {1AE2A4C4-584E-55D6-C3B4-34F66C80187B} | 255 | 0xe00000000000 |
| | (same session) | | | {BB8DD8E5-3650-5CA7-4FEA-46F75F152414} | {BB8DD8E5-3650-5CA7-4FEA-46F75F152414} | 255 | 0x400000000000 |
| | (same session) | | | {B6ACEF34-FAB6-5909-6B6B-B1C2CC84057F} | {B6ACEF34-FAB6-5909-6B6B-B1C2CC84057F} | 255 | 0xe00000010000 |
| | (same session) | | | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | 255 | 0x400000000000 |
| | (same session) | | | {63FF4FDD-4126-5B4A-763D-231C2852372C} | {63FF4FDD-4126-5B4A-763D-231C2852372C} | 255 | 0x800000000000 |
| | (same session) | | | {F66C90A9-E89D-5098-AAB0-AF3838F1BDE3} | {F66C90A9-E89D-5098-AAB0-AF3838F1BDE3} | 255 | 0x800000000000 |
| | (same session) | | | {DD17FA14-CDA6-7191-9B61-37A28F7A10DA} | {DD17FA14-CDA6-7191-9B61-37A28F7A10DA} | 255 | 0x800000000000 |
| | (same session) | | | {E77A560C-3696-4AC0-911C-545CECA6BE3C} | {E77A560C-3696-4AC0-911C-545CECA6BE3C} | 255 | 0xc00000000000 |
| | (same session) | | | {AD031B74-9CED-5A36-5961-956127AF5B77} | {AD031B74-9CED-5A36-5961-956127AF5B77} | 255 | 0x400000000000 |
| | (same session) | | | {7C109AC5-8971-4B39-AA88-ECF239827664} | {7C109AC5-8971-4B39-AA88-ECF239827664} | 255 | 0x800000000000 |
| | (same session) | | | {50109FBD-6D85-5815-731E-C907ECA1607B} | {50109FBD-6D85-5815-731E-C907ECA1607B} | 255 | 0x800000000000 |
| | (same session) | | | {1A1DFAD0-6D37-5521-1D72-1F87DD20423C} | {1A1DFAD0-6D37-5521-1D72-1F87DD20423C} | 255 | 0x800000000000 |
| | (same session) | | | {0E0FE12B-E926-44D2-8CF1-8A62A6D44036} | {0E0FE12B-E926-44D2-8CF1-8A62A6D44036} | 255 | 0x800000000000 |
| | (same session) | | | {CDA96474-9CD3-402F-96DA-B97ED98637A5} | {CDA96474-9CD3-402F-96DA-B97ED98637A5} | 255 | 0xe00000000000 |
| | (same session) | | | {8B81772E-9FFB-5C88-6046-D8E7DD96E676} | {8B81772E-9FFB-5C88-6046-D8E7DD96E676} | 255 | 0x800000000000 |
| | (same session) | | | {64D9C122-76BD-5EFD-A2F7-8F0CD5F7E74E} | {64D9C122-76BD-5EFD-A2F7-8F0CD5F7E74E} | 255 | 0x800000000000 |
| | (same session) | | | {63BCA7A1-77EC-4EA7-95D0-98D3F0C0EBF7} | {63BCA7A1-77EC-4EA7-95D0-98D3F0C0EBF7} | 255 | 0x800000000000 |
| | (same session) | | | {60423386-3FFD-521C-4AE4-EAD719B82848} | {60423386-3FFD-521C-4AE4-EAD719B82848} | 255 | 0x400000000000 |
| | (same session) | | | {496BAF78-F96B-5BCD-A93B-78599265B7E5} | {496BAF78-F96B-5BCD-A93B-78599265B7E5} | 255 | 0x800000000000 |
| | (same session) | | | {46AFDE71-6B6B-4C84-B91B-05F34B5636A9} | {46AFDE71-6B6B-4C84-B91B-05F34B5636A9} | 255 | 0x800000000000 |
| | (same session) | | | {28AE2905-7884-5D07-B404-08255D989544} | {28AE2905-7884-5D07-B404-08255D989544} | 255 | 0x800000000000 |
| | (same session) | | | {21F0190B-6273-5306-5451-77BA8481D945} | {21F0190B-6273-5306-5451-77BA8481D945} | 255 | 0x800000000000 |
| | (same session) | | | {18608E62-A628-49D9-8C02-55972E097D24} | {18608E62-A628-49D9-8C02-55972E097D24} | 255 | 0x1 |
| | (same session) | | | {D059A021-6947-44FB-976A-B18C9B73D1D8} | {D059A021-6947-44FB-976A-B18C9B73D1D8} | 255 | 0x800000000000 |
| | (same session) | | | {CEE50F59-E321-4691-9BB7-9B75494F6AAB} | {CEE50F59-E321-4691-9BB7-9B75494F6AAB} | 255 | 0xc00000000000 |
| | (same session) | | | {96B47202-A28B-5A2B-CD48-44932E4A7A2C} | {96B47202-A28B-5A2B-CD48-44932E4A7A2C} | 255 | 0x800000000000 |
| | (same session) | | | {8A160774-C7DD-5428-ED7C-9C05EEB3BAF4} | {8A160774-C7DD-5428-ED7C-9C05EEB3BAF4} | 255 | 0x800000000000 |
| | (same session) | | | {6D221A3B-E981-4E91-AE7C-F1DE3E7746EE} | {6D221A3B-E981-4E91-AE7C-F1DE3E7746EE} | 255 | 0x800000000000 |
| | (same session) | | | {0D7A4FEB-3EF6-55F5-28C2-A7725F36A052} | {0D7A4FEB-3EF6-55F5-28C2-A7725F36A052} | 255 | 0x800000000000 |
| | (same session) | | | {87410D84-3BAC-53D7-7F6A-D3257C8CC59F} | {87410D84-3BAC-53D7-7F6A-D3257C8CC59F} | 255 | 0x800000000000 |
| | (same session) | | | {1377561D-9312-452C-AD13-C4A1C9C906E0} | {1377561D-9312-452C-AD13-C4A1C9C906E0} | 255 | 0x800000000000 |
| | (same session) | | | {EE818F02-698C-48BE-8FF2-326C6DD34DB1} | {EE818F02-698C-48BE-8FF2-326C6DD34DB1} | 255 | 0x800000000000 |
| | (same session) | | | {EE2BBB1B-F401-59EC-E4DD-0795522FF33D} | {EE2BBB1B-F401-59EC-E4DD-0795522FF33D} | 255 | 0x800000000000 |
| | (same session) | | | {9B054438-1246-56E3-BA44-E30668A200C1} | {9B054438-1246-56E3-BA44-E30668A200C1} | 255 | 0x800000000000 |
| | (same session) | | | {FC15139C-DDF2-481F-9A9B-365919CB8AE5} | {FC15139C-DDF2-481F-9A9B-365919CB8AE5} | 255 | 0x800000000000 |
| | (same session) | | | {91A1BD5C-A924-456F-9BAA-B3C00EB62D6F} | {91A1BD5C-A924-456F-9BAA-B3C00EB62D6F} | 255 | 0x800000000000 |
| | (same session) | | | {10706D4F-CA0A-47AA-B093-5B5218A6308C} | {10706D4F-CA0A-47AA-B093-5B5218A6308C} | 255 | 0x400000000000 |
| | (same session) | | | {3C430B0A-397A-4E1D-9A83-9C388405C00C} | {3C430B0A-397A-4E1D-9A83-9C388405C00C} | 255 | 0x400000000000 |
| | (same session) | | | {3076679B-A75C-4705-AAA4-836903B93875} | {3076679B-A75C-4705-AAA4-836903B93875} | 255 | 0x800000000000 |
| | (same session) | | | {2C00A440-76DE-4FE3-856F-00557535BE83} | {2C00A440-76DE-4FE3-856F-00557535BE83} | 255 | 0x800000000000 |
| | (same session) | | | {37E53459-522D-5F7D-9A19-ECFD819075C2} | {37E53459-522D-5F7D-9A19-ECFD819075C2} | 255 | 0xe00000000000 |
| | (same session) | | | {F250C429-C334-47A6-9959-EA7CAB999A4D} | {F250C429-C334-47A6-9959-EA7CAB999A4D} | 255 | 0x800000000000 |
| | (same session) | | | {E616A69D-12C3-57CC-4FE7-28007E129549} | {E616A69D-12C3-57CC-4FE7-28007E129549} | 255 | 0x800000000000 |
| | (same session) | | | {75172B5F-01F3-5171-E201-9602A125152D} | {75172B5F-01F3-5171-E201-9602A125152D} | 255 | 0xffffffffffffffff |
| | (same session) | | | {53CB6537-BEC2-5EFE-054F-12441F10155D} | {53CB6537-BEC2-5EFE-054F-12441F10155D} | 255 | 0x800000000000 |
| | (same session) | | | {DA65932C-0B7F-51D8-8D86-A4E5AE55392B} | {DA65932C-0B7F-51D8-8D86-A4E5AE55392B} | 255 | 0xc00000000000 |
| | (same session) | | | {DDA832AD-4CD8-5171-742E-6821B18BBB5B} | {DDA832AD-4CD8-5171-742E-6821B18BBB5B} | 255 | 0x800000000000 |
| | (same session) | | | {AE8A2994-7D8B-4CCA-80B8-8EADAF0554C7} | {AE8A2994-7D8B-4CCA-80B8-8EADAF0554C7} | 255 | 0x800000000000 |
| | (same session) | | | {A8B932C2-51EC-5C22-63FC-0115FD79B9E0} | {A8B932C2-51EC-5C22-63FC-0115FD79B9E0} | 255 | 0xc00000000000 |
| | (same session) | | | {8E87BDC4-EA1B-45EF-9DFF-6521B2E8188A} | {8E87BDC4-EA1B-45EF-9DFF-6521B2E8188A} | 255 | 0x800000000000 |
| | (same session) | | | {07BF1647-D29E-44BC-8622-E4E66FAD8E5C} | {07BF1647-D29E-44BC-8622-E4E66FAD8E5C} | 255 | 0x800000000000 |
| | (same session) | | | {C688CF83-9945-5FF6-0E1E-1FF1F8A2EC9A} | {C688CF83-9945-5FF6-0E1E-1FF1F8A2EC9A} | 255 | 0x800000000000 |
| | (same session) | | | {7339C7D7-8F99-4A30-A3B2-FEC35CA17D56} | {7339C7D7-8F99-4A30-A3B2-FEC35CA17D56} | 255 | 0x800000000000 |
| | (same session) | | | {4AEEE6EC-CEFE-4C43-B460-909BD707260C} | {4AEEE6EC-CEFE-4C43-B460-909BD707260C} | 255 | 0x800000000000 |
| | (same session) | | | {46B13027-2DFD-46E1-832D-E41E2810E6E5} | {46B13027-2DFD-46E1-832D-E41E2810E6E5} | 255 | 0xc00000000000 |
| | (same session) | | | {45D5CCD7-6E27-4318-82DD-69BD83A8F672} | {45D5CCD7-6E27-4318-82DD-69BD83A8F672} | 255 | 0x800000000000 |
| | (same session) | | | {155A4D3F-9E34-547A-16A5-5F25ECF07D3F} | {155A4D3F-9E34-547A-16A5-5F25ECF07D3F} | 255 | 0x800000000000 |
| | (same session) | | | {A3064FC9-4D22-54C9-0003-1F90594554D3} | {A3064FC9-4D22-54C9-0003-1F90594554D3} | 255 | 0xe00000000000 |
| | (same session) | | | {E920A08B-23C4-4B3B-A5E0-4B1458CAC1EE} | {E920A08B-23C4-4B3B-A5E0-4B1458CAC1EE} | 255 | 0x800000000000 |
| | (same session) | | | {D1094A14-063E-7A21-A301-F2FE3BA23F62} | {D1094A14-063E-7A21-A301-F2FE3BA23F62} | 255 | 0x400000000000 |
| | (same session) | | | {BF87E5CB-BEF8-5C45-E97E-208228EAA06B} | {BF87E5CB-BEF8-5C45-E97E-208228EAA06B} | 255 | 0x800000000000 |
| | (same session) | | | {B890AAA3-4228-5767-2A99-3D9293A5C3F0} | {B890AAA3-4228-5767-2A99-3D9293A5C3F0} | 255 | 0x800000000000 |
| | (same session) | | | {BE928FD4-50BA-57CA-B6B8-925DAB19C3BF} | {BE928FD4-50BA-57CA-B6B8-925DAB19C3BF} | 255 | 0x800000000000 |
| | (same session) | | | {2839FF94-8F12-4E1B-82E3-AF7AF77A450F} | {2839FF94-8F12-4E1B-82E3-AF7AF77A450F} | 255 | 0x400000000002 |
| | (same session) | | | {B3AC0429-F834-4D3A-86B7-724FAE5B8641} | {B3AC0429-F834-4D3A-86B7-724FAE5B8641} | 255 | 0x800000000000 |
| | (same session) | | | {B39B8CEA-EAAA-5A74-5794-4948E222C663} | {B39B8CEA-EAAA-5A74-5794-4948E222C663} | 255 | 0x400000000000 |
| | (same session) | | | {B2D8925F-3762-5E0C-9E90-23B316549C09} | {B2D8925F-3762-5E0C-9E90-23B316549C09} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Host-Network-Service | {0C885E0D-6EB6-476C-A048-2457EED3A5C1} | 255 | 0x400000000000 |
| | (same session) | | | {DDD9464F-84F5-4536-9F80-03E9D3254E5B} | {DDD9464F-84F5-4536-9F80-03E9D3254E5B} | 255 | 0x800000000000 |
| | (same session) | | | {969BFDC0-0A9E-550E-1B0B-0B8B3386BA7A} | {969BFDC0-0A9E-550E-1B0B-0B8B3386BA7A} | 255 | 0x800000000000 |
| | (same session) | | | {9100E2EE-E312-596C-063A-48604C61EACC} | {9100E2EE-E312-596C-063A-48604C61EACC} | 255 | 0x800000000000 |
| | (same session) | | | {7F0ECA58-761B-5C90-0D50-0753F8432F33} | {7F0ECA58-761B-5C90-0D50-0753F8432F33} | 255 | 0x800000000000 |
| | (same session) | | | {70C72602-F776-4948-83F5-31B441B2B340} | {70C72602-F776-4948-83F5-31B441B2B340} | 255 | 0x800000000000 |
| | (same session) | | | {67E980DA-DA81-4C95-9E3C-4BCDF313DB7E} | {67E980DA-DA81-4C95-9E3C-4BCDF313DB7E} | 255 | 0x800000000000 |
| | (same session) | | | {397B9505-A6BA-5951-46EE-84B08FB14812} | {397B9505-A6BA-5951-46EE-84B08FB14812} | 255 | 0x800000000000 |
| | (same session) | | | {F2E3B31B-57B4-5003-4059-470D58646DA4} | {F2E3B31B-57B4-5003-4059-470D58646DA4} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 4 (win:Informational) | 0x80000 (PerfTrackContext) |
| | (same session) | | | {D1318FE0-16B7-4F5B-B5F9-BA3CD54CD9CC} | {D1318FE0-16B7-4F5B-B5F9-BA3CD54CD9CC} | 255 | 0x800000000000 |
| | (same session) | | | {8A4FC74E-B158-4FC1-A266-F7670C6AA75D} | {8A4FC74E-B158-4FC1-A266-F7670C6AA75D} | 255 | 0x400000000000 |
| | (same session) | | | {218D658A-F29E-41B6-BC37-144BD03F018D} | {218D658A-F29E-41B6-BC37-144BD03F018D} | 255 | 0x800000000000 |
| | (same session) | | | {C494E9E8-4E5B-5C2A-4FA9-92720525B338} | {C494E9E8-4E5B-5C2A-4FA9-92720525B338} | 255 | 0x800000000000 |
| | (same session) | | | {82A0F3C6-C4DC-54FB-F358-354C5026DC61} | {82A0F3C6-C4DC-54FB-F358-354C5026DC61} | 255 | 0x800000000000 |
| | (same session) | | | Microsoft-Windows-BootUX | {67D781BD-CBD2-4BD2-AD1F-6152FB891246} | 4 (win:Informational) | 0xffffffffffffffff |
| | (same session) | | | {6469CF58-CE90-58CA-0C7B-13883DC467BF} | {6469CF58-CE90-58CA-0C7B-13883DC467BF} | 255 | 0x200000000000 |
| | (same session) | | | {13020F14-3A73-4DB1-8BE0-679E16CE17C2} | {13020F14-3A73-4DB1-8BE0-679E16CE17C2} | 255 | 0xe00000000000 |
| | (same session) | | | {F5BD7D4F-7BD1-5E63-A072-B4410472F866} | {F5BD7D4F-7BD1-5E63-A072-B4410472F866} | 255 | 0x800000000000 |
| | (same session) | | | {6660CC65-B74B-4291-B305-36AEA7ED6EAD} | {6660CC65-B74B-4291-B305-36AEA7ED6EAD} | 255 | 0x800000000000 |
| | (same session) | | | {3EA5A289-EDBE-5392-518B-24979C559029} | {3EA5A289-EDBE-5392-518B-24979C559029} | 255 | 0x800000000000 |
| | (same session) | | | {2014F136-4001-4687-9BD2-8B8717C2A69F} | {2014F136-4001-4687-9BD2-8B8717C2A69F} | 255 | 0xe00000000000 |
| | (same session) | | | {B7C1C2DE-3955-4103-B330-9D8F0317E66B} | {B7C1C2DE-3955-4103-B330-9D8F0317E66B} | 255 | 0x800000000000 |
| | (same session) | | | {319FDC69-A626-5289-BE4D-1F508A8C9A3B} | {319FDC69-A626-5289-BE4D-1F508A8C9A3B} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Shell-Core | {30336ED4-E327-447C-9DE0-51B652C86108} | 4 (win:Informational) | 0x4000000 (StartupPerf) |
| | (same session) | | | {DD2E708D-F725-5C93-D0D1-91C985457612} | {DD2E708D-F725-5C93-D0D1-91C985457612} | 255 | 0xe00000000000 |
| | (same session) | | | {E74EFD1A-B62D-4B83-AB00-66F4A166A2D3} | {E74EFD1A-B62D-4B83-AB00-66F4A166A2D3} | 255 | 0x800000000000 |
| | (same session) | | | {C77B0B58-FAC1-5614-4523-86A46166AB49} | {C77B0B58-FAC1-5614-4523-86A46166AB49} | 255 | 0x800000000000 |
| | (same session) | | | {7BD39B3F-0987-414F-8082-7252852EA1B1} | {7BD39B3F-0987-414F-8082-7252852EA1B1} | 255 | 0x800000000000 |
| | (same session) | | | {B7AFA6AF-AAAB-4F50-B7DC-B61D4DDBE34F} | {B7AFA6AF-AAAB-4F50-B7DC-B61D4DDBE34F} | 255 | 0x400000000000 |
| | (same session) | | | {ADBF3ECC-867C-4460-9471-81289AFDC0F1} | {ADBF3ECC-867C-4460-9471-81289AFDC0F1} | 255 | 0x800000000000 |
| | (same session) | | | {4087BB0A-EFC0-56CC-9B32-5C9A2F58EDF0} | {4087BB0A-EFC0-56CC-9B32-5C9A2F58EDF0} | 255 | 0x800000000000 |
| | (same session) | | | {8E380422-F4ED-4F8F-AB85-61B39BBF0EBD} | {8E380422-F4ED-4F8F-AB85-61B39BBF0EBD} | 255 | 0xe00000000000 |
| | (same session) | | | {E6AEC961-A5E0-5560-A860-15EDD6B70F6C} | {E6AEC961-A5E0-5560-A860-15EDD6B70F6C} | 255 | 0x800000000000 |
| | (same session) | | | {6B8D21C7-6A0C-5873-0DC1-786FB931F33B} | {6B8D21C7-6A0C-5873-0DC1-786FB931F33B} | 255 | 0x800000000000 |
| | (same session) | | | {1B1E4823-F824-5835-00C1-CEE8B88150B2} | {1B1E4823-F824-5835-00C1-CEE8B88150B2} | 255 | 0x800000000000 |
| 8 | EventLog-Application | Running | Trace | Microsoft-Windows-AI-ModelContextProtocol | {CC71BE2B-56AA-4756-9116-38BDD0408E43} | 255 | 0xc000000000000000 (Microsoft-Windows-AI-ModelContextProtocol/Operational,Microsoft-Windows-AI-ModelContextProtocol/Admin) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-Lifecycle-User | {BEA18B89-126F-4155-9EE4-D36038B02680} | 255 | 0x8000000000000000 (Microsoft-Windows-CertificateServicesClient-Lifecycle-User/Operational) |
| | (same session) | | | Microsoft-Windows-SenseIR | {B6D775EF-1436-4FE6-BAD3-9E436319E218} | 255 | 0x8000000000000000 (Microsoft-Windows-SenseIR/Operational) |
| | (same session) | | | Microsoft-Windows-EDP-Audit-Regular | {50F99B2D-96D2-421F-BE4C-222C4140DA9F} | 255 | 0x8000000000000000 (Microsoft-Windows-EDP-Audit-Regular/Admin) |
| | (same session) | | | Microsoft-Windows-GenericRoaming | {4EACB4D0-263B-4B93-8CD6-778A278E5642} | 255 | 0x8000000000000000 (Microsoft-Windows-GenericRoaming/Admin) |
| | (same session) | | | Microsoft-Windows-PDH | {04D66358-C4A1-419B-8023-23B73902DE2C} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-WLAN-AutoConfig | {9580D7DD-0379-4658-9870-D5BE7D52D6DE} | 255 | 0x8000000000000000 (Microsoft-Windows-WLAN-AutoConfig/Operational) |
| | (same session) | | | NVM for Windows | {4C0F8D8E-2D6B-4F93-9F0F-3F0D7B4E2D11} | 255 | 0x8000000000000000 (NVM for Windows/Operational) |
| | (same session) | | | Microsoft-Windows-SecurityMitigationsBroker | {EA8CD8A5-78FF-4418-B292-AADC6A7181DF} | 255 | 0x4000000000000000 (Microsoft-Windows-SecurityMitigationsBroker/Operational) |
| | (same session) | | | Microsoft-Windows-AppxPackagingOM | {BA723D81-0D0C-4F1E-80C8-54740F508DDF} | 255 | 0x8000000000000000 (Microsoft-Windows-AppxPackaging/Operational) |
| | (same session) | | | Microsoft-Client-Licensing-Platform | {B6CC0D55-9ECC-49A8-B929-2B9022426F2A} | 255 | 0x2000000000000000 (Microsoft-Client-Licensing-Platform/Admin) |
| | (same session) | | | Microsoft-Windows-PerceptionRuntime | {ADD0DE40-32B0-4B58-9D5E-938B2F5C1D1F} | 255 | 0x8000000000000000 (Microsoft-Windows-PerceptionRuntime/Operational) |
| | (same session) | | | Microsoft-Windows-OfflineFiles | {95353826-4FBE-41D4-9C42-F521C6E86360} | 255 | 0x4000000000000000 (Microsoft-Windows-OfflineFiles/Operational) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-SpaceManager | {69C8CA7E-1ADF-472B-BA4C-A0485986B9F6} | 255 | 0xc000000000000000 (Microsoft-Windows-StorageSpaces-SpaceManager/Operational,Microsoft-Windows-StorageSpaces-SpaceManager/Diagnostic) |
| | (same session) | | | Microsoft-Windows-EDP-Audit-TCB | {287D59B6-79BA-4741-A08B-2FEDEEDE6435} | 255 | 0x8000000000000000 (Microsoft-Windows-EDP-Audit-TCB/Admin) |
| | (same session) | | | Microsoft-Windows-AppModel-Runtime | {F1EF270A-0D32-4352-BA52-DBAB41E1D859} | 255 | 0xa000000000000000 (Application,Microsoft-Windows-AppModel-Runtime/Admin) |
| | (same session) | | | Microsoft-Windows-Application-Experience | {EEF54E71-0661-422D-9A98-82FD4940B820} | 255 | 0x1f00000000000000 (Microsoft-Windows-Application-Experience/Program-Compatibility-Assistant,Microsoft-Windows-Application-Experience/Program-Telemetry,Microsoft-Windows-Application-Experience/Program-Inventory,Microsoft-Windows-Application-Experience/Steps-Recorder,Microsoft-Windows-Application-Experience/Program-Compatibility-Troubleshooter) |
| | (same session) | | | Microsoft-Windows-AxInstallService | {DAB3B18C-3C0F-43E8-80B1-E44BC0DAD901} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft.Windows.HyperV.GpupVDev | {C3A331B2-AF4F-5472-FD2F-4313035C4E77} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-MF-FrameServer | {9E22A3ED-7B32-4B99-B6C2-21DD6ACE01E1} | 255 | 0xc000000000000000 (Microsoft-Windows-MF-FrameServer/Camera_FrameServer,Microsoft-Windows-MF-FrameServer/Camera_DeviceMFT) |
| | (same session) | | | Microsoft-Windows-Sudo | {9D74DC62-B75F-54CD-BE9E-C28940B5FEED} | 255 | 0x8000000000000000 (Microsoft-Windows-Sudo/Admin) |
| | (same session) | | | Microsoft-Windows-DataIntegrityScan | {13BC4371-4E21-4E46-A84F-8C0FFB548CED} | 255 | 0xc000000000000000 (Microsoft-Windows-DataIntegrityScan/Admin,Microsoft-Windows-DataIntegrityScan/CrashRecovery) |
| | (same session) | | | Microsoft-Windows-TerminalServices-Printers | {952773BF-C2B7-49BC-88F4-920744B82C43} | 255 | 0xa000000000000000 (Microsoft-Windows-TerminalServices-Printers/Admin,Microsoft-Windows-TerminalServices-Printers/Operational) |
| | (same session) | | | Microsoft-Windows-McmSvc-V2 | {915AD175-8D72-5F6A-A795-5DB6E4A30D7C} | 255 | 0xc000000000000000 (Microsoft-Windows-McmSvc-V2/Admin,Microsoft-Windows-McmSvc-V2/Operational) |
| | (same session) | | | Microsoft-Windows-NlaSvc | {63B530F8-29C9-4880-A5B4-B8179096E7B8} | 255 | 0x4000000000000000 (Microsoft-Windows-NlaSvc/Operational) |
| | (same session) | | | Intel-IGS-Logs | {5E8A8C28-8E4D-4694-94A5-84E9B5A4B3E6} | 255 | 0xf000000000000000 (Intel-IGS-Logs/App,Intel-IGS-Logs/Service,Intel-IGS-Logs/Telemetry,Intel-IGS-Logs/Overlay) |
| | (same session) | | | Microsoft-Windows-PCRPF | {5909C524-5E57-5275-803F-DDB7B74C52F2} | 255 | 0x4000000000000000 (Microsoft-Windows-PCRPF/PCRPF) |
| | (same session) | | | Microsoft-Windows-WinINet-Config | {5402E5EA-1BDD-4390-82BE-E108F1E634F5} | 255 | 0x8000000000000000 (Microsoft-Windows-WinINet-Config/ProxyConfigChanged) |
| | (same session) | | | Microsoft-Windows-RemoteApp and Desktop Connections | {1B8B402D-78DC-46FB-BF71-46E64AEDF165} | 255 | 0xe000000000000000 (Application,Microsoft-Windows-RemoteApp and Desktop Connections/Admin,Microsoft-Windows-RemoteApp and Desktop Connections/Operational) |
| | (same session) | | | Microsoft-Windows-Mobile-Broadband-Experience-SmsApi | {0FF1C24B-7F05-45C0-ABDC-3C8521BE4F62} | 255 | 0x8000000000000000 (SMSApi) |
| | (same session) | | | RmClient_RestartManager | {0888E5EF-9B98-4695-979D-E92CE4247224} | 0 | 0xc000000000000000 (Application,Microsoft-Windows-RestartManager/Operational) |
| | (same session) | | | Microsoft-Windows-Shell-LaunchDelivery | {CBAD9D01-8B80-5A24-D036-ED2A144F09B8} | 255 | 0x8000000000000000 (Microsoft-Windows-Shell-LaunchDelivery/Operational) |
| | (same session) | | | OpenSSH | {C4B57D35-0636-4BC3-A262-370F249F9802} | 255 | 0xc000000000000000 (OpenSSH/Admin,OpenSSH/Operational) |
| | (same session) | | | Microsoft-Windows-AppHost | {98E0765D-8C42-44A3-A57B-760D7F93225A} | 255 | 0x8000000000000000 (Microsoft-Windows-AppHost/Admin) |
| | (same session) | | | Microsoft-Windows-SystemSettingsThreshold | {8BCDF442-3070-4118-8C94-E8843BE363B3} | 255 | 0x2000000000000000 |
| | (same session) | | | Microsoft-Windows-EapMethods-Sim | {3D42A67D-9CE8-4284-B755-2550672B0CE0} | 255 | 0x8000000000000000 (Microsoft-Windows-EapMethods-Sim/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VmbusVdev | {177D1599-9764-4E3A-BF9A-C86887AADDCE} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-PushNotifications-Platform | {88CD9180-4491-4640-B571-E3BEE2527943} | 255 | 0xa000000000000000 (Microsoft-Windows-PushNotification-Platform/Operational,Microsoft-Windows-PushNotification-Platform/Admin) |
| | (same session) | | | Microsoft-Windows-International-RegionalOptionsControlPanel | {C6BF6832-F7BD-4151-AC21-753CE4707453} | 255 | 0x8000000000000000 (Microsoft-Windows-International-RegionalOptionsControlPanel/Operational) |
| | (same session) | | | Application Error | {A0E9B465-B939-57D7-B27D-95D8E925FF57} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Mprddm | {3A5BEF13-D0F7-4E7F-9EC8-5E707DF711D0} | 255 | 0x8000000000000000 (Microsoft-Windows-Mprddm/Operational) |
| | (same session) | | | Microsoft-Windows-Servicing | {BD12F3B8-FC40-4A61-A307-B7A013A069C1} | 255 | 0x8000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-AgenticPlatform-IsoEnvBroker | {A79762CC-628A-5296-029F-5D8B8CA523C0} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-StorageManagement | {7E58E69A-E361-4F06-B880-AD2F4B64C944} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageManagement/Operational) |
| | (same session) | | | Microsoft-Windows-PerfProc | {72D211E1-4C54-4A93-9520-4901681B2271} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-OneSettingsClient | {23F0F2C7-C77C-51EE-0AC1-5AC7796A85DF} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-Crashdump | {ECDAACFA-6FE9-477C-B5F0-85B76F8F50AA} | 255 | 0x4000000000000000 (Microsoft-Windows-Crashdump/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-CrashDump | {C7C9E4F7-C41D-5C68-F104-D72A920016C7} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-FileHistory-UI | {B447B4E1-7780-11E0-ADA3-18A90531A85A} | 255 | 0x2000000000000000 (Microsoft-Windows-FileHistory-Engine/BackupLog) |
| | (same session) | | | Microsoft-Windows-Shell-ConnectedAccountState | {6DF57621-E7E4-410F-A7E9-E43EEB61B11F} | 255 | 0x8000000000000000 (Microsoft-Windows-Shell-ConnectedAccountState/ActionCenter) |
| | (same session) | | | Microsoft-Windows-ApplicationExperience-Cache | {6D8A3A60-40AF-445A-98CA-99359E500146} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-ApphelpCache/Operational) |
| | (same session) | | | Microsoft-Windows-User Profiles General | {DB00DFB6-29F9-4A9C-9B3B-1F4F9E7D9770} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-User Profile Service/Operational) |
| | (same session) | | | Microsoft-Windows-AppModel-State | {BFF15E13-81BF-45EE-8B16-7CFEAD00DA86} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-COMRuntime | {BF406804-6AFA-46E7-8A48-6C357E1D6D61} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-HelloForBusiness | {906B8A99-63CE-58D7-86AB-10989BBD5567} | 255 | 0xa000000000000000 (Microsoft-Windows-HelloForBusiness/Operational,Microsoft-Windows-HelloForBusiness/WHfBPlus) |
| | (same session) | | | Microsoft-Windows-hidcfu | {7628E972-6D6F-4974-B58F-6428622EC09A} | 255 | 0x8000000000000000 (Microsoft-Windows-hidcfu/Operational) |
| | (same session) | | | Microsoft-Windows-RemoteAssistance | {5B0A651A-8807-45CC-9656-7579815B6AF0} | 255 | 0xd000000000000000 (Microsoft-Windows-RemoteAssistance/Operational,Microsoft-Windows-RemoteAssistance/Admin,Application) |
| | (same session) | | | Microsoft-Windows-Eventlog | {FC65DDD8-D6EF-4962-83D5-6E5CFE9CE148} | 255 | 0x2000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-TerminalServices-ServerUSBDevices | {DCBE5AAA-16E2-457C-9337-366950045F0A} | 255 | 0xa000000000000000 (Microsoft-Windows-TerminalServices-ServerUSBDevices/Admin,Microsoft-Windows-TerminalServices-ServerUSBDevices/Operational) |
| | (same session) | | | Microsoft-Windows-Spell-Checking | {D0E22EFC-AC66-4B25-A72D-382736B5E940} | 255 | 0x2000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-CertificationAuthorityClient-CertCli | {98BF1CD3-583E-4926-95EE-A61BF3F46470} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Push-To-Install-Service | {3A718A68-6974-4075-ABD3-E8243CAEF398} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-Build-RegDll | {D39B6336-CFCB-483B-8C76-7C3E7D02BCB8} | 255 | 0x8000000000000000 (Microsoft-Windows-Regsvr32/Operational) |
| | (same session) | | | Microsoft-Windows-Troubleshooting-Recommended | {4969DE67-439C-516F-F805-A82A4F905730} | 255 | 0xc000000000000000 (Microsoft-Windows-Troubleshooting-Recommended/Admin,Microsoft-Windows-Troubleshooting-Recommended/Operational) |
| | (same session) | | | Microsoft-Windows-Store | {9C2A37F3-E5FD-5CAE-BCD1-43DAFEEE1FF0} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-Rdp-Graphics-RdpAvenc | {EC7B8A8B-1432-58B3-6025-BE73D4EA28ED} | 255 | 0xc000000000000000 (Microsoft-Windows-Rdp-Graphics-RdpAvenc/Admin,Microsoft-Windows-Rdp-Graphics-RdpAvenc/Operational) |
| | (same session) | | | Error Instrument | {CD7CF0D0-02CC-4872-9B65-0DBA0A90EFE8} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-FeatureConfiguration | {C2F36562-A1E4-4BC3-A6F6-01A7ADB643E8} | 255 | 0x4000000000000000 (Microsoft-Windows-FeatureConfiguration/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-ScriptedDiagnosticsProvider | {9363CCD9-D429-4452-9ADB-2501E704B810} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnosis-ScriptedDiagnosticsProvider/Operational) |
| | (same session) | | | Microsoft-Windows-TerminalServices-LocalSessionManager | {5D896912-022D-40AA-A3A8-4FA5515C76D7} | 255 | 0x5000000000000000 (Microsoft-Windows-TerminalServices-LocalSessionManager/Admin,Microsoft-Windows-TerminalServices-LocalSessionManager/Operational) |
| | (same session) | | | Microsoft-Windows-UserSettingsBackup-Orchestrator | {47AE8351-B61A-51D1-0AD0-9D870C38F53A} | 255 | 0x8000000000000000 (Microsoft-Windows-UserSettingsBackup-Orchestrator/Operational) |
| | (same session) | | | Microsoft-Windows-Security-EnterpriseData-FileRevocationManager | {2CD58181-0BB6-463E-828A-056FF837F966} | 255 | 0xc000000000000000 (Microsoft-Windows-Security-EnterpriseData-FileRevocationManager/Operational,Application) |
| | (same session) | | | Microsoft-Windows-ProcessExitMonitor | {FD771D53-8492-4057-8E35-8C02813AF49B} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-PersonalInkingAndTyping | {AA018A01-3747-532B-94EC-5D87DC3A5085} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-ZTDNS | {8507CD07-F18B-54F0-B871-23C43A5BF118} | 255 | 0x8000000000000000 (Microsoft-Windows-ZTDNS/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-CPSS | {15F4CD44-CA53-5422-DB17-4E76821B5A69} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-SENSE | {FAE96D09-ADE1-5223-0098-AF7B67348531} | 255 | 0x8000000000000000 (Microsoft-Windows-SENSE/Operational) |
| | (same session) | | | Microsoft-Windows-Sysprep | {75EBC33E-77B8-4BA8-9474-4F4A9DB2F5C6} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-SmartCard-Audit | {09AC07B9-6AC9-43BC-A50F-58419A797C69} | 255 | 0x8000000000000000 (Microsoft-Windows-SmartCard-Audit/Authentication) |
| | (same session) | | | Microsoft-Windows-L2NACP | {85FE7609-FF4A-48E9-9D50-12918E43E1DA} | 255 | 0xc000000000000000 (Microsoft-Windows-WLAN-AutoConfig/Operational,Microsoft-Windows-Wired-AutoConfig/Operational) |
| | (same session) | | | Microsoft-Windows-OobeLdr | {75EBC33E-8670-4EB6-B535-3B9D6BB222FD} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Forwarding | {699E309C-E782-4400-98C8-E21D162D7B7B} | 255 | 0x8000000000000000 (Microsoft-Windows-Forwarding/Operational) |
| | (same session) | | | Microsoft-Windows-SetupPlatform | {530FB9B9-C515-4472-9313-FB346F9255E3} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Storage-Tiering | {4A104570-EC6D-4560-A40F-858FA955E84F} | 255 | 0x8000000000000000 (Microsoft-Windows-Storage-Tiering/Admin) |
| | (same session) | | | Microsoft-Windows-AppXDeployment-Server-UndockedDeh | {43833E12-078D-4D7D-8AAF-AE8C8520F18C} | 255 | 0x8000000000000000 (Microsoft-Windows-AppXDeployment-Server/Operational) |
| | (same session) | | | Microsoft-Windows-TZUtil | {2D318B91-E6E7-4C46-BD04-BFE6DB412CF9} | 255 | 0x8000000000000000 (Microsoft-Windows-TZUtil/Operational) |
| | (same session) | | | Microsoft-Windows-User Device Registration | {23B8D46B-67DD-40A3-B636-D43E50552C6D} | 255 | 0x8000000000000000 (Microsoft-Windows-User Device Registration/Admin) |
| | (same session) | | | Microsoft-Windows-WindowsSystemAssessmentTool | {11A75546-3234-465E-BEC8-2D301CB501AC} | 255 | 0xa000000000000000 (Microsoft-Windows-WindowsSystemAssessmentTool/Operational,Application) |
| | (same session) | | | Microsoft-Windows-WinRM | {A7975C8F-AC13-49F1-87DA-5A984A4AB417} | 255 | 0x4000000000000000 (Microsoft-Windows-WinRM/Operational) |
| | (same session) | | | Microsoft-Windows-StateRepository | {89592015-D996-4636-8F61-066B5D4DD739} | 255 | 0x4000000000000000 (Microsoft-Windows-StateRepository/Operational) |
| | (same session) | | | Microsoft-Windows-CmiSetup | {75EBC33E-0CC6-49DA-8CD9-8903A5222AA0} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Diagnostics-Networking | {36C23E18-0E66-11D9-BBEB-505054503030} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnostics-Networking/Operational) |
| | (same session) | | | PowerShellCore | {F90714A8-5509-434A-BF6D-B1624C8A19A2} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-Perflib | {13B197BD-7CEE-4B4E-8DD0-59314CE374CE} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-Perflib/Operational) |
| | (same session) | | | Microsoft-AppV-Client | {E4F68870-5AE8-4E5B-9CE7-CA9ED75B0245} | 255 | 0x2000000000000000 (Microsoft-AppV-Client/Virtual Applications) |
| | (same session) | | | Microsoft-Windows-Hyper-V-EmulatedDevices | {DA5A028B-B248-4A75-B60A-024FE6457484} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-CorruptedFileRecovery-Client | {BA093605-3909-4345-990B-26B746ADEE0A} | 255 | 0x4000000000000000 (Microsoft-Windows-CorruptedFileRecovery-Client/Operational) |
| | (same session) | | | Microsoft-Windows-EapMethods-RasChap | {58980F4B-BD39-4A3E-B344-492ED2254A4E} | 255 | 0x8000000000000000 (Microsoft-Windows-EapMethods-RasChap/Operational) |
| | (same session) | | | Microsoft-Windows-Immersive-Shell | {315A8872-923E-4EA2-9889-33CD4754BF64} | 255 | 0x6000000000000000 (Microsoft-Windows-TWinUI/Operational,Application) |
| | (same session) | | | Microsoft-Windows-AppReadiness | {F0BE35F8-237B-4814-86B5-ADE51192E503} | 255 | 0xc000000000000000 (Microsoft-Windows-AppReadiness/Admin,Microsoft-Windows-AppReadiness/Operational) |
| | (same session) | | | Microsoft-Windows-LanGPA | {CB070027-1534-4CF3-98EA-B9751F508376} | 255 | 0x8000000000000000 (Microsoft-Windows-Wired-AutoConfig/Operational) |
| | (same session) | | | Microsoft-Windows-Deduplication | {F9FE3908-44B8-48D9-9A32-5A763FF5ED79} | 255 | 0x800000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-WER-Diag | {AD8AA069-A01B-40A0-BA40-948D1D8DEDC5} | 255 | 0x8000000000000000 (Microsoft-Windows-WER-Diag/Operational) |
| | (same session) | | | Microsoft-System-Diagnostics-DiagnosticInvoker | {9068A924-F97E-5506-C3A3-5C020C00E8E0} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-Hyper-V-SynthFcVdev | {5B621A17-3B58-4D03-94F0-314F4E9C79AE} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-WindowsPhone-ConfigManager2 | {2F94E1CC-A8C5-4FE7-A1C3-53D7BDA8E73E} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Admin) |
| | (same session) | | | Microsoft-Windows-PerfOS | {F82FB576-E941-4956-A2C7-A0CF83F6450A} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Crypto-NCrypt | {E8ED09DC-100C-45E2-9FC8-B53399EC1F70} | 255 | 0xe000000000000000 (Microsoft-Windows-Crypto-NCrypt/Operational,Microsoft-Windows-Crypto-NCrypt/CertInUse,Microsoft-Windows-Crypto-NCrypt/KeyMgmt) |
| | (same session) | | | Microsoft-Windows-Winsrv | {9D55B53D-449B-4824-A637-24F9D69AA02F} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Client-License-Flexible-Platform | {6E0DF32C-7F11-54F7-E8EE-5AD4032727CE} | 255 | 0x2000000000000000 (Microsoft-Client-License-Flexible-Platform/Admin) |
| | (same session) | | | Microsoft-Windows-DSC | {50DF9E12-A8C4-4939-B281-47E1325BA63E} | 255 | 0xc000000000000000 (Microsoft-Windows-DSC/Admin,Microsoft-Windows-DSC/Operational) |
| | (same session) | | | Microsoft-User Experience Virtualization-IPC | {21D79DB0-8E03-41CD-9589-F3EF7001A92A} | 255 | 0x8000000000000000 (Microsoft-User Experience Virtualization-IPC/Operational) |
| | (same session) | | | Microsoft-Windows-RemoteDesktopServices-RdpCoreTS | {1139C61B-B549-4251-8ED3-27250A1EDEC8} | 255 | 0xc000000000000000 (Microsoft-Windows-RemoteDesktopServices-RdpCoreTS/Admin,Microsoft-Windows-RemoteDesktopServices-RdpCoreTS/Operational) |
| | (same session) | | | Microsoft-Windows-Provisioning-Diagnostics-Provider | {ED8B9BD3-F66E-4FF2-B86B-75C7925F72A9} | 255 | 0xd000000000000000 (Microsoft-Windows-Provisioning-Diagnostics-Provider/Admin,Microsoft-Windows-Provisioning-Diagnostics-Provider/AutoPilot,Microsoft-Windows-Provisioning-Diagnostics-Provider/ManagementService) |
| | (same session) | | | Microsoft-Windows-EDP-AppLearning | {9803DAA0-81BA-483A-986C-F0E395B9F8D1} | 255 | 0x8000000000000000 (Microsoft-Windows-EDP-Application-Learning/Admin) |
| | (same session) | | | Microsoft-Windows-CloudStore | {741BB90C-A7A3-49D6-BD82-1E6B858403F7} | 255 | 0xa000000000000000 (Microsoft-Windows-CloudStore/Operational,Microsoft-Windows-CloudStore/Initialization) |
| | (same session) | | | Microsoft-Windows-Wcmsvc | {67D07935-283A-4791-8F8D-FA9117F3E6F2} | 255 | 0x8000000000000000 (Microsoft-Windows-Wcmsvc/Operational) |
| | (same session) | | | Microsoft-Windows-Security-Mitigations | {FAE10392-F0AF-4AC0-B8FF-9F4D920C3CDF} | 255 | 0x4000000000000000 (Microsoft-Windows-Security-Mitigations/UserMode) |
| | (same session) | | | Microsoft-Windows-BranchCache | {7EAFCF79-06A7-460B-8A55-BD0A0C9248AA} | 255 | 0x8000000000000000 (Microsoft-Windows-BranchCache/Operational) |
| | (same session) | | | Microsoft-Windows-WinHttp | {7D44233D-3055-4B9C-BA64-0D47CA40A232} | 255 | 0x2000000000000000 (Microsoft-Windows-WinHttp/Operational) |
| | (same session) | | | Microsoft-Windows-DirectShow-KernelSupport | {3CC2D4AF-DA5E-4ED4-BCBE-3CF995940483} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-VPN-Client | {3C088E51-65BE-40D1-9B90-62BFEC076737} | 255 | 0x8000000000000000 (Microsoft-Windows-VPN-Client/Operational) |
| | (same session) | | | Microsoft-Windows-AgentConnector-FilesAgent | {F80E116E-CB3E-533A-F1A7-E7F678A15EB0} | 255 | 0xc000000000000000 (Microsoft-Windows-AgentConnector-FilesAgent/Operational,Microsoft-Windows-AgentConnector-FilesAgent/Admin) |
| | (same session) | | | Microsoft.Windows.HyperV.VmIcCore | {E5EA3CA6-5EB0-597D-504A-2FD09CCDEFDA} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-Hyper-V-SynthNic | {C29C4FB7-B60E-4FFF-9AF9-CF21F9B09A34} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-ModernDeployment-Diagnostics-Provider | {BAB3AD92-FB96-5902-450B-B8421BDEC7BD} | 255 | 0xd800000000000000 (Microsoft-Windows-ModernDeployment-Diagnostics-Provider/Admin,Microsoft-Windows-ModernDeployment-Diagnostics-Provider/Autopilot,Microsoft-Windows-ModernDeployment-Diagnostics-Provider/ManagementService,Microsoft-Windows-ModernDeployment-Diagnostics-Provider/Diagnostics) |
| | (same session) | | | Microsoft-Windows-Hyper-V-EmulatedStor | {86E15E01-EDF1-4AC7-89CF-B19563FD6894} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-Audit | {75EBC33E-0936-4A55-9D26-5F298F3180BF} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-IdCtrls | {6D7662A9-034E-4B1F-A167-67819C401632} | 255 | 0x8000000000000000 (Microsoft-Windows-IdCtrls/Operational) |
| | (same session) | | | Microsoft-Windows-UniversalTelemetryClient | {6489B27F-7C43-5886-1D00-0A61BB2A375B} | 255 | 0x8000000000000000 (Microsoft-Windows-UniversalTelemetryClient/Operational) |
| | (same session) | | | Microsoft-Windows-WebIO | {50B3E73C-9370-461D-BB9F-26F32D68887D} | 255 | 0x2000000000000000 (Microsoft-Windows-WebIO/Operational) |
| | (same session) | | | Microsoft-Windows-User-ControlPanel | {319122A9-1485-4E48-AF35-7DB2D93B8AD2} | 255 | 0x1000000000000000 (Microsoft-Windows-User Control Panel/Operational) |
| | (same session) | | | ipfsvc | {1E1AE642-78CF-4E42-96F9-204141EC1061} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Tpm | {13EAE551-76CA-4DDC-B974-D3A0F8D44A03} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-EventCollector | {B977CF02-76F6-DF84-CC1A-6A4B232322B6} | 255 | 0x9000000000000000 (Application,HardwareEvents) |
| | (same session) | | | Microsoft-Windows-LocationServiceProvider | {8E889F0C-7D54-52B3-E4AE-2C8B27A482C2} | 255 | 0x4000000000000000 (Microsoft-Windows-LocationServiceProvider/Operational) |
| | (same session) | | | Microsoft-Windows-SetupUGC | {75EBC33E-0870-49E5-BDCE-9D7028279489} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Shell-AuthUI | {63D2BB1D-E39A-41B8-9A3D-52DD06677588} | 255 | 0x8000000000000000 (Microsoft-Windows-Authentication User Interface/Operational) |
| | (same session) | | | Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider | {3DA494E4-0FE2-415C-B895-FB5265C5C83B} | 255 | 0xdc00000000000000 (Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Admin,Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Operational,Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Autopilot,Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Enrollment,Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Sync) |
| | (same session) | | | Microsoft-Windows-AllJoyn | {2ED299D2-2F6B-411D-8D15-F4CC6FDE0C70} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-CoreSystem-SmsRouter | {A9C11050-9E93-4FA4-8FE0-7C4750A345B2} | 255 | 0x8000000000000000 (Microsoft-Windows-CoreSystem-SmsRouter-Events/Operational) |
| | (same session) | | | Microsoft-Windows-PerfDisk | {7F9D83DE-8ABB-457F-98E8-4AD161449ECC} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Devices-Background | {64EF2B1C-4AE1-4E64-8599-1636E441EC88} | 255 | 0x4000000000000000 (Microsoft-Windows-Devices-Background/Operational) |
| | (same session) | | | Microsoft-Windows-Program-Compatibility-Assistant | {4CB314DF-C11F-47D7-9C04-65FB0051561B} | 255 | 0x4000000000000000 (Microsoft-Windows-Application-Experience/Program-Compatibility-Assistant) |
| | (same session) | | | Microsoft-Windows-AppLocker | {CBDA4DBF-8D5D-4F69-9578-BE14AA540D22} | 255 | 0x5000000000000000 (Microsoft-Windows-AppLocker/MSI and Script,Microsoft-Windows-AppLocker/Packaged app-Deployment) |
| | (same session) | | | Microsoft-Windows-TerminalServices-RemoteConnectionManager | {C76BAA63-AE81-421C-B425-340B4B24157F} | 255 | 0x5000000000000000 (Microsoft-Windows-TerminalServices-RemoteConnectionManager/Admin,Microsoft-Windows-TerminalServices-RemoteConnectionManager/Operational) |
| | (same session) | | | Microsoft-Windows-Cleanmgr | {9AE87B12-A014-5288-92DF-E3030981EBAB} | 255 | 0x8000000000000000 (Microsoft-Windows-Cleanmgr/Diagnostic) |
| | (same session) | | | Microsoft-Windows-TerminalServices-ClientUSBDevices | {6E400999-5B82-475F-B800-CEF6FE361539} | 255 | 0xa000000000000000 (Microsoft-Windows-TerminalServices-ClientUSBDevices/Admin,Microsoft-Windows-TerminalServices-ClientUSBDevices/Operational) |
| | (same session) | | | Microsoft-Windows-ReFsDedupSvc | {596CB176-FB71-587A-8FFB-F5CF15EE1E36} | 255 | 0x8000000000000000 (Microsoft-Windows-ReFsDedupSvc/Operational) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-CertEnroll | {54164045-7C50-4905-963F-E5BC1EEF0CCA} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-AppXDeployment-Server | {3F471139-ACB7-4A01-B7A7-FF5DA4BA2D43} | 255 | 0x4000000000000000 (Microsoft-Windows-AppXDeploymentServer/Operational) |
| | (same session) | | | Microsoft-Windows-Backup | {1DB28F2E-8F80-4027-8C5A-A11F7F10F62D} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-UserPnp | {96F4A050-7E31-453C-88BE-9634F4E02139} | 255 | 0xc00000000000000 (Microsoft-Windows-UserPnp/DeviceInstall,Microsoft-Windows-UserPnp/ActionCenter) |
| | (same session) | | | Microsoft-Windows-Wlpasvc-eSIM-Provisioning-V2 | {BF311968-3015-5D3F-F70C-CBCA54F34283} | 255 | 0x8000000000000000 (Microsoft-Windows-Wlpasvc-eSIM-Provisioning-V2/Operational) |
| | (same session) | | | Microsoft-Windows-StorageManagement-WSP-Spaces | {88C09888-118D-48FC-8863-E1C6D39CA4DF} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageManagement/Operational) |
| | (same session) | | | Microsoft-Windows-AAD | {4DE9BC9C-B27A-43C9-8994-0915F1A5E24F} | 255 | 0x4000000000000000 (Microsoft-Windows-AAD/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-UiDevices | {339AAD0A-4124-4968-8147-4CBBB1F8B3D5} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Chipset | {DE9BA731-7F33-4F44-98C9-6CAC856B9F83} | 255 | 0xa000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin,Microsoft-Windows-Hyper-V-Worker-Operational) |
| | (same session) | | | Microsoft-Windows-Windeploy | {75EBC33E-C8AE-4F93-9CA1-683A53E20CB6} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Rdp-Graphics-RdpLite | {54DE4FB6-64D0-5710-3C14-13E4456119CE} | 255 | 0xc000000000000000 (Microsoft-Windows-Rdp-Graphics-RdpLite/Admin,Microsoft-Windows-Rdp-Graphics-RdpLite/Operational) |
| | (same session) | | | Microsoft-Windows-ApplicabilityEngine | {10A208DD-A372-421C-9D99-4FAD6DB68B62} | 255 | 0x8000000000000000 (Microsoft-Windows-ApplicabilityEngine/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Virtual-PMEM | {AE3F5BF8-AB9F-56D6-29C8-8C312E2FAEC2} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-PrimaryNetworkIcon | {8CE93926-BDAE-4409-9155-2FE4799EF4D3} | 255 | 0x4000000000000000 |
| | (same session) | | | Microsoft-Windows-TerminalServices-PnPDevices | {27A8C1E2-EB19-463E-8424-B399DF27A216} | 255 | 0xa000000000000000 (Microsoft-Windows-TerminalServices-PnPDevices/Admin,Microsoft-Windows-TerminalServices-PnPDevices/Operational) |
| | (same session) | | | Windows-ApplicationModel-Store-SDK | {FF79A477-C45F-4A52-8AE0-2B324346D4E4} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-NetworkProfile | {FBCFAC3F-8459-419F-8E48-1F0B49CDB85E} | 255 | 0x4000000000000000 (Microsoft-Windows-NetworkProfile/Operational) |
| | (same session) | | | Microsoft-Windows-WinINet-Capture | {A70FF94F-570B-4979-BA5C-E59C9FEAB61B} | 255 | 0x4000000000000000 (Microsoft-Windows-WinINet/Operational) |
| | (same session) | | | Microsoft-Windows-WUSA | {09608C12-C1DA-4104-A6FE-B959CF57560A} | 255 | 0x8000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-DeviceManagement-Pushrouter | {F1201B5A-E170-42B6-8D20-B57AC57E6416} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceManagement-Enterprise-Diagnostics-Provider/Operational) |
| | (same session) | | | Microsoft-Windows-Security-SPP | {E23B33B0-C8C9-472C-A5F9-F2BDFEA0F156} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-AssignedAccessBroker | {F2311B48-32BE-4902-A22A-7240371DBB2C} | 255 | 0x4000000000000000 (Microsoft-Windows-AssignedAccessBroker/Admin) |
| | (same session) | | | Microsoft-Windows-WiFiNetworkManager | {E5C16D49-2464-4382-BB20-97A4B5465DB9} | 255 | 0x8000000000000000 (Microsoft-WindowsPhone-Connectivity-WiFiConnSvc-Channel) |
| | (same session) | | | Microsoft-Windows-WDAG-PolicyEvaluator-GP | {E53DF8BA-367A-4406-98D5-709FFB169681} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-Search | {CA4E628D-8567-4896-AB6B-835B221F373F} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-UserSettingsBackup-EarlyDownloader | {C675305E-51BD-5DA6-08B4-D4CB88D198F0} | 255 | 0x8000000000000000 (Microsoft-Windows-UserSettingsBackup-EarlyDownloader/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-PCW | {AABF8B86-7936-4FA2-ACB0-63127F879DBF} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnosis-PCW/Operational) |
| | (same session) | | | Microsoft-OneCore-OnlineSetup | {41862974-DA3B-4F0B-97D5-BB29FBB9B71E} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-PrintBRM | {CF3F502E-B40D-4071-996F-00981EDF938E} | 255 | 0x8000000000000000 (Microsoft-Windows-PrintBRM/Admin) |
| | (same session) | | | Microsoft-Windows-SpellChecker | {B2FCD41F-9A40-4150-8C92-B224B7D8C8AA} | 255 | 0x2000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-SoftwareRestrictionPolicies | {7D29D58A-931A-40AC-8743-48C733045548} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-User Experience Virtualization-App Agent | {1ED6976A-4171-4764-B415-7EA08BC46C51} | 255 | 0x8000000000000000 (Microsoft-User Experience Virtualization-App Agent/Operational) |
| | (same session) | | | Microsoft-Windows-RPC-Events | {F4AED7C7-A898-4627-B053-44A7CAA12FCD} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-VerifyHardwareSecurity | {F3F53C76-B06D-4F15-B412-61164A0D2B73} | 255 | 0x4000000000000000 (Microsoft-Windows-VerifyHardwareSecurity/Admin) |
| | (same session) | | | Microsoft-Windows-RemoteDesktopServices-SessionServices | {F1394DE0-32C7-4A76-A6DE-B245E48F4615} | 255 | 0x8000000000000000 (Microsoft-Windows-RemoteDesktopServices-SessionServices/Operational) |
| | (same session) | | | Microsoft-Windows-PowerShell-DesiredStateConfiguration-FileDownloadManager | {AAF67066-0BF8-469F-AB76-275590C434EE} | 255 | 0x8000000000000000 (Microsoft-Windows-PowerShell-DesiredStateConfiguration-FileDownloadManager/Operational) |
| | (same session) | | | Microsoft-Windows-Workplace Join | {76AB12D5-C986-4E60-9D7C-2A092B284CDD} | 255 | 0x8000000000000000 (Microsoft-Windows-Workplace Join/Admin) |
| | (same session) | | | Microsoft-Windows-DateTimeControlPanel | {741FC222-44ED-4BA7-98E3-F405B2D2C4B4} | 255 | 0x8000000000000000 (Microsoft-Windows-DateTimeControlPanel/Operational) |
| | (same session) | | | Microsoft-Windows-IPxlatCfg | {3E5AC668-AF52-4C15-B99B-A3E7A6616EBD} | 255 | 0x8000000000000000 (Microsoft-Windows-IPxlatCfg/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-TailoredExperiences | {1BD672B8-445E-53FC-35EF-09F53672C385} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-OOBE-Machine-DUI | {F5DBAA02-15D6-4644-A784-7032D508BF64} | 255 | 0x4000000000000000 (Microsoft-Windows-OOBE-Machine-DUI/Operational) |
| | (same session) | | | Microsoft-Windows-TaskScheduler | {DE7B24EA-73C8-4A09-985D-5BDADCFA9017} | 255 | 0x800000000000000 (Microsoft-Windows-TaskScheduler/Maintenance) |
| | (same session) | | | Microsoft-Windows-Help | {DE513A55-C345-438B-9A74-E18CAC5C5CC5} | 255 | 0x8000000000000000 (Microsoft-Windows-Help/Operational) |
| | (same session) | | | Microsoft-Windows-Application Server-Applications | {C651F5F6-1C0D-492E-8AE1-B4EFD7C9D503} | 255 | 0xc000000000000000 (Microsoft-Windows-Application Server-Applications/Admin,Microsoft-Windows-Application Server-Applications/Operational) |
| | (same session) | | | Microsoft-Windows-AppXDeployment | {8127F6D4-59F9-4ABF-8952-3E3A02073D5F} | 255 | 0x4000000000000000 (Microsoft-Windows-AppXDeployment/Operational) |
| | (same session) | | | Microsoft-Windows-BitLocker-API | {5D674230-CA9F-11DA-A94D-0800200C9A66} | 255 | 0x4000000000000000 (Microsoft-Windows-BitLocker/BitLocker Management) |
| | (same session) | | | Microsoft-Windows-ReadyBoost | {E6307A09-292C-497E-AAD6-498F68E2B619} | 255 | 0x8000000000000000 (Microsoft-Windows-ReadyBoost/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-PLA | {E4D53F84-7DE3-11D8-9435-505054503030} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnosis-PLA/Operational) |
| | (same session) | | | Microsoft-Windows-RetailDemo | {D3F29EDA-805D-428A-9902-B259B937F84B} | 255 | 0xc000000000000000 (Microsoft-Windows-RetailDemo/Admin,Microsoft-Windows-RetailDemo/Operational) |
| | (same session) | | | Microsoft-Windows-Audio | {AE4BD3BE-F36F-45B6-8D21-BDD6FB832853} | 255 | 0x8800000000000000 (Application,Microsoft-Windows-Audio/PlaybackManager) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-ImproveInkingAndTyping | {34B02AA4-BE24-55E0-4EB1-D29469A2D79C} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-WMI | {1EDEEE53-0AFE-4609-B846-D8C0B2075B1F} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-NcdAutoSetup | {EC23F986-AE2D-4269-B52F-4E20765C1A94} | 255 | 0x8000000000000000 (Microsoft-Windows-NcdAutoSetup/Operational) |
| | (same session) | | | Microsoft-Windows-Time-Service-PTP-Provider | {CFFB980E-327C-5B87-19C6-62C4C3BE2290} | 255 | 0x8000000000000000 (Microsoft-Windows-Time-Service-PTP-Provider/PTP-Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Serial | {8F9DF503-1D12-49EC-BB28-F6EC42D361D4} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-AutoEnrollment | {F0DB7EF8-B6F3-4005-9937-FEB77B9E1B43} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-SetupQueue | {A615ACB9-D5A4-4738-B561-1DF301D207F8} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-AgentConnector-FileSearch | {DAC18154-AA03-5F3B-2166-0E54DC8F5A83} | 255 | 0xc000000000000000 (Microsoft-Windows-AgentConnector-FileSearch/Operational,Microsoft-Windows-AgentConnector-FileSearch/Admin) |
| | (same session) | | | Microsoft-Windows-DAL-Provider | {7E87506F-BACE-4BF1-BC09-3A1F37045C71} | 255 | 0x8000000000000000 (Microsoft-Windows-DAL-Provider/Operational) |
| | (same session) | | | Microsoft-Windows-HostGuardianClient-Service | {5D487FAD-104B-5CA6-CA4E-14C206850501} | 255 | 0xc000000000000000 (Microsoft-Windows-HostGuardianClient-Service/Admin,Microsoft-Windows-HostGuardianClient-Service/Operational) |
| | (same session) | | | Microsoft-Windows-WLGPA | {46098845-8A94-442D-9095-366A6BCFEFA9} | 255 | 0x8000000000000000 (Microsoft-Windows-WLAN-AutoConfig/Operational) |
| | (same session) | | | Microsoft-Windows-XWizards | {777BA8FE-2498-4875-933A-3067DE883070} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-AI-Platform | {351D1697-AD06-45FF-A4CD-AD219ED337D4} | 255 | 0xc000000000000000 (Microsoft-Windows-AI-Platform/Operational,Microsoft-Windows-AI-Platform/Admin) |
| | (same session) | | | Microsoft-Windows-Diagnosis-Scripted | {E1DD7E52-621D-44E3-A1AD-0370C2B25946} | 255 | 0xc000000000000000 (Microsoft-Windows-Diagnosis-Scripted/Admin,Microsoft-Windows-Diagnosis-Scripted/Operational) |
| | (same session) | | | Microsoft-Windows-HotspotAuth | {DE095DBE-8667-4168-94C2-48CA61665ACA} | 255 | 0x4000000000000000 (Microsoft-Windows-HotspotAuth/Operational) |
| | (same session) | | | Microsoft-Windows-CloudRestoreLauncher | {DC327E90-7748-58ED-F39C-8A8987CFAC58} | 255 | 0x8000000000000000 (Microsoft-Windows-CloudRestoreLauncher/Operational) |
| | (same session) | | | Microsoft-Windows-StorageManagement-WSP-Host | {595F33EA-D4AF-4F4D-B4DD-9DACDD17FC6E} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageManagement/Operational) |
| | (same session) | | | Microsoft-Windows-Dhcp-Client | {15A7A4F8-0072-4EAB-ABAD-F98A4D666AED} | 255 | 0x4000000000000000 (Microsoft-Windows-Dhcp-Client/Admin) |
| | (same session) | | | Microsoft-Windows-ActionQueue | {0DD4D48E-2BBF-452F-A7EC-BA3DBA8407AE} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Time-Service | {06EDCFEB-0FD0-4E53-ACCA-A6F8BBF81BCB} | 255 | 0x4000000000000000 (Microsoft-Windows-Time-Service/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing | {D67FBB76-D18A-5AE3-24A3-8C1DB52D6C62} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-NetworkProvisioning | {93A19AB3-FB2C-46EB-91EF-56B0A318B983} | 255 | 0x4000000000000000 (Microsoft-Windows-NetworkProvisioning/Operational) |
| | (same session) | | | Microsoft-Windows-AgentConnector-Settings | {7AB2272B-A073-56C0-8C73-B997B9D77F2D} | 255 | 0xc000000000000000 (Microsoft-Windows-AgentConnector-Settings/Operational,Microsoft-Windows-AgentConnector-Settings/Admin) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient | {73370BD6-85E5-430B-B60A-FEA1285808A7} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-DiskDiagnosticResolver | {6B1FFE48-5B1E-4793-9F7F-AE926454499D} | 255 | 0x8000000000000000 (Microsoft-Windows-DiskDiagnosticResolver/Operational) |
| | (same session) | | | Microsoft-Windows-BranchCacheSMB | {4A933674-FB3D-4E8D-B01D-17EE14E91A3E} | 255 | 0x8000000000000000 (Microsoft-Windows-BranchCacheSMB/Operational) |
| | (same session) | | | Microsoft-Windows-WWAN-SVC-EVENTS | {3CB40AAA-1145-4FB8-B27B-7E30F0454316} | 255 | 0x4000000000000000 (Microsoft-Windows-WWAN-SVC-Events/Operational) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-ManagementAgent | {AA4C798D-D91B-4B07-A013-787F5803D6FC} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageSpaces-ManagementAgent/WHC) |
| | (same session) | | | Application-Addon-Event-Provider | {A83FA99F-C356-4DED-9FD6-5A5EB8546D68} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Worker | {51DDFA29-D5C8-4803-BE4B-2ECB715570FE} | 255 | 0xc000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin,Microsoft-Windows-Hyper-V-Worker-Operational) |
| | (same session) | | | Microsoft-Windows-SmartCard-DeviceEnum | {AAEAC398-3028-487C-9586-44EACAD03637} | 255 | 0x8000000000000000 (Microsoft-Windows-SmartCard-DeviceEnum/Operational) |
| | (same session) | | | Microsoft-Windows-EapHost | {6EB8DB94-FE96-443F-A366-5FE0CEE7FB1C} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-EapHost/Operational) |
| | (same session) | | | Microsoft-Windows-HomeGroup-ControlPanel | {134EA407-755D-4A93-B8A6-F290CD155023} | 255 | 0x8000000000000000 (Microsoft-Windows-HomeGroup Control Panel/Operational) |
| | (same session) | | | Microsoft-Windows-Audit-CVE | {85A62A0D-7E17-485F-9D4F-749A287193A6} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-PerfNet | {CAB2B8A5-49B9-4EEC-B1B0-FAC21DA05A3B} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VSmb | {7B0EA079-E3BC-424A-B2F0-E3D8478D204B} | 255 | 0xa000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin,Microsoft-Windows-Hyper-V-Worker-Operational) |
| | (same session) | | | Microsoft-Windows-NCSI | {314DE49F-CE63-4779-BA2B-D616F6963A88} | 255 | 0x4000000000000000 (Microsoft-Windows-NCSI/Operational) |
| | (same session) | | | Microsoft-Windows-DirectShow-Core | {968F313B-097F-4E09-9CDD-BC62692D138B} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-PrintService | {747EF6FD-E535-4D16-B510-42C90F6873A1} | 255 | 0x8000000000000000 (Microsoft-Windows-PrintService/Admin) |
| | (same session) | | | Windows Error Reporting | {0EAD09BD-2157-539A-8D6D-C87F95B64D70} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Security-SPP-UX-Notifications | {C4EFC9BB-2570-4821-8923-1BAD317D2D4B} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-SPP-UX-Notifications/ActionCenter) |
| | (same session) | | | Microsoft-Windows-FileHistory-Core | {B447B4DB-7780-11E0-ADA3-18A90531A85A} | 255 | 0x3000000000000000 (Microsoft-Windows-FileHistory-Core/WHC,Microsoft-Windows-FileHistory-Engine/BackupLog) |
| | (same session) | | | Microsoft-Windows-Hyper-V-DynMem | {B1D080A6-F3A5-42F6-B6F1-B9FD86C088DA} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-EapMethods-RasTls | {9CC0413E-5717-4AF5-82EB-6103D8707B45} | 255 | 0x8000000000000000 (Microsoft-Windows-EapMethods-RasTls/Operational) |
| | (same session) | | | Microsoft-Windows-User Profiles Service | {89B1E9F0-5AFF-44A6-9B44-0A07A7CE5845} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-User Profile Service/Operational) |
| | (same session) | | | Microsoft-User Experience Virtualization-SQM Uploader | {57003E21-269B-4BDC-8434-B3BF8D57D2D5} | 255 | 0x8000000000000000 (Microsoft-User Experience Virtualization-SQM Uploader/Operational) |
| | (same session) | | | Microsoft-Windows-Spellchecking-Host | {1BDA2AB1-BBC1-4ACB-A849-C0EF2B249672} | 255 | 0x4000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Resource-Exhaustion-Resolver | {91F5FB12-FDEA-4095-85D5-614B495CD9DE} | 255 | 0x8000000000000000 (Microsoft-Windows-Resource-Exhaustion-Resolver/Operational) |
| | (same session) | | | Microsoft-Windows-Setup | {75EBC33E-997F-49CF-B49F-ECC50184B75D} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-Compat-Appraiser | {442C11C5-304B-45A4-AE73-DC2194C4E876} | 255 | 0x4000000000000000 (Microsoft-Windows-Compat-Appraiser/Operational) |
| | (same session) | | | Microsoft-Windows-WorkFolders | {34A3697E-0F10-4E48-AF3C-F869B5BABEBB} | 255 | 0x9000000000000000 (Microsoft-Windows-WorkFolders/Operational,Microsoft-Windows-WorkFolders/WHC) |
| | (same session) | | | IPF | {D3CB85D1-D61C-4BCF-9674-7910EE54D6AF} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Gaming-Services | {BC1BDB57-71A2-581A-147B-E0B49474A2D4} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-Wired-AutoConfig | {B92CF7FD-DC10-4C6B-A72D-1613BF25E597} | 255 | 0x8000000000000000 (Microsoft-Windows-Wired-AutoConfig/Operational) |
| | (same session) | | | Microsoft-Windows-FileHistory-Engine | {B447B4DE-7780-11E0-ADA3-18A90531A85A} | 255 | 0x2000000000000000 (Microsoft-Windows-FileHistory-Engine/BackupLog) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-CredentialRoaming | {89A2278B-C662-4AFF-A06C-46AD3F220BCA} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Immersive-Shell-API | {5F0E257F-C224-43E5-9555-2ADCB8540A58} | 255 | 0x1000000000000000 (Microsoft-Windows-CoreApplication/Operational) |
| | (same session) | | | Microsoft-Windows-TenantRestrictions | {4053FADA-178B-5AA8-746B-7CF8538B5118} | 255 | 0x8000000000000000 (Microsoft-Windows-TenantRestrictions/Operational) |
| | (same session) | | | Microsoft-Windows-UI-Search | {D8965FCF-7397-4E0E-B750-21A4580BD880} | 255 | 0x4000000000000000 (Microsoft-Windows-SearchUI/Operational) |
| | (same session) | | | Application Hang | {C631C3DC-C676-59E4-2DB3-5C0AF00F9675} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Deplorch | {B9DA9FE6-AE5F-4F3E-B2FA-8E623C11DC75} | 255 | 0x4000000000000000 (Setup) |
| | (same session) | | | Microsoft-Windows-FileHistory-EventListener | {B447B4DF-7780-11E0-ADA3-18A90531A85A} | 255 | 0x2000000000000000 (Microsoft-Windows-FileHistory-Engine/BackupLog) |
| | (same session) | | | Microsoft-Windows-Folder Redirection | {7D7B0C39-93F6-4100-BD96-4DDA859652C5} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-Folder Redirection/Operational) |
| | (same session) | | | Microsoft-Windows-ApplicationExperienceInfrastructure | {5EC13D8E-4B3F-422E-A7E7-3121A1D90C7A} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-CAPI2 | {5BBCA4A8-B209-48DC-A8C7-B23D3E5216FB} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 255 | 0x4000000000000000 (Microsoft-Windows-Winlogon/Operational) |
| | (same session) | | | Microsoft-Windows-Windows Firewall With Advanced Security | {D1BC9AFF-2ABF-4D71-9146-ECB2A986EB85} | 255 | 0x8400000000000000 (Microsoft-Windows-Windows Firewall With Advanced Security/Firewall,Microsoft-Windows-Windows Firewall With Advanced Security/FirewallDiagnostics) |
| | (same session) | | | Microsoft-Windows-HostGuardianService-Client | {7DEE1FDC-FFA8-4087-912A-95189D6A2D7F} | 255 | 0xc000000000000000 (Microsoft-Windows-HostGuardianService-Client/Admin,Microsoft-Windows-HostGuardianService-Client/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Debug | {EDED5085-79D0-4E31-9B4E-4299B78CBEEB} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-All-User-Install-Agent | {D2E990DA-8504-4702-A5E5-367FC2F823BF} | 255 | 0x8000000000000000 (Microsoft-Windows-All-User-Install-Agent/Admin) |
| | (same session) | | | Microsoft-Windows-PowerShell | {A0C1853B-5C40-4B15-8766-3CF1C58F985A} | 255 | 0x9000000000000000 (Microsoft-Windows-PowerShell/Operational,Microsoft-Windows-PowerShell/Admin) |
| | (same session) | | | Microsoft-Windows-Install-Agent | {E0C6F6DE-258A-50E0-AC1A-103482D118BC} | 255 | 0x8000000000000000 (Microsoft-Windows-Store/Operational) |
| | (same session) | | | Microsoft-Windows-WMPNSS-Service | {6A2DC7C1-930A-4FB5-BB44-80B30AEBED6C} | 255 | 0x2000000000000000 (Microsoft-Windows-WMPNSS-Service/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-Scheduled | {40AB57C2-1C53-4DF9-9324-FF7CF898A02C} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnosis-Scheduled/Operational) |
| | (same session) | | | Microsoft-Windows-EFS | {3663A992-84BE-40EA-BBA9-90C7ED544222} | 255 | 0x6000000000000000 (Microsoft-Windows-EFS/Operational,Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Integration | {2B74A015-3873-4C56-9928-EA80C58B2787} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-UAC | {E7558269-3FA5-46ED-9F4D-3C6E282DDE55} | 255 | 0x8000000000000000 (Microsoft-Windows-UAC/Operational) |
| | (same session) | | | Microsoft-Windows-UserSettingsBackup-BackupUnitProcessor | {DC84BBF4-CDED-56EF-BF3B-E2051D5589D5} | 255 | 0x8000000000000000 (Microsoft-Windows-UserSettingsBackup-BackupUnitProcessor/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-DiagnosticData | {D3610DCA-4501-5A5D-21A7-30CA91130711} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-KnownFolders | {8939299F-2315-4C5C-9B91-ABB86AA0627D} | 255 | 0x8000000000000000 (Microsoft-Windows-Known Folders API Service) |
| | (same session) | | | Microsoft-Windows-AssignedAccess | {8530DB6E-51C0-43D6-9D02-A8C2088526CD} | 255 | 0x4000000000000000 (Microsoft-Windows-AssignedAccess/Admin) |
| | (same session) | | | Microsoft-Windows-OneBackup | {72561CF0-C85C-4F78-9E8D-CBA9093DF62D} | 255 | 0x8000000000000000 (Microsoft-Windows-OneBackup/Debug) |
| | (same session) | | | Microsoft-Windows-Iphlpsvc | {66A5C15C-4F8E-4044-BF6E-71D896038977} | 255 | 0x4000000000000000 (Microsoft-Windows-Iphlpsvc/Operational) |
| | (same session) | | | Microsoft-Windows-WER-PayloadHealth | {4AFDDFDE-002D-51AC-C109-C3B7897858D0} | 255 | 0x8000000000000000 (Microsoft-Windows-WER-PayloadHealth/Operational) |
| | (same session) | | | Microsoft-Windows-WebAuthN | {3AE1EA61-C002-47FB-B06C-4022A8C98929} | 255 | 0xd000000000000000 (Microsoft-Windows-WebAuthN/Operational,Synced-Passkey-Provider/Operatonal,Plugin-Passkey-Providers/Operational) |
| | (same session) | | | Microsoft-Windows-WMI-Activity | {1418EF04-B0B4-4623-BF7E-D74AB47BBDAA} | 255 | 0x4000000000000000 (Microsoft-Windows-WMI-Activity/Operational) |
| | (same session) | | | Microsoft-Windows-DeliveryOptimization | {F8AD09BA-419C-5134-1750-270F4D0FB889} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Hyper-V-SynthStor | {EDACD782-2564-4497-ADE6-7199377850F2} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-EapMethods-Ttls | {D710D46C-235D-4798-AC20-9F83E1DCD557} | 255 | 0x8000000000000000 (Microsoft-Windows-EapMethods-Ttls/Operational) |
| | (same session) | | | Microsoft-Windows-Video-For-Windows | {712ABB2D-D806-4B42-9682-26DA01D8B307} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-DeviceSync | {09EC9687-D7AD-40CA-9C5E-78A04A5AE993} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceSync/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-EmulatedNic | {09242393-1349-4F4D-9FD7-59CC79F553CE} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Worker-Admin) |
| | (same session) | | | Microsoft-Windows-Security-Audit-Configuration-Client | {08466062-AED4-4834-8B04-CDDB414504E5} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-Audit-Configuration-Client/Operational) |
| | (same session) | | | Microsoft-Windows-Shell-Core | {30336ED4-E327-447C-9DE0-51B652C86108} | 255 | 0x7800000000000000 (Microsoft-Windows-Shell-Core/ActionCenter,Microsoft-Windows-Shell-Core/Operational,Microsoft-Windows-Shell-Core/AppDefaults,Microsoft-Windows-Shell-Core/LogonTasksChannel) |
| | (same session) | | | Microsoft-Windows-AppModel-Exec | {EB65A492-86C0-406A-BACE-9912D595BD69} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-BrokerInfrastructure | {E6835967-E0D2-41FB-BCEC-58387404E25A} | 255 | 0x4000000000000000 (Microsoft-Windows-BackgroundTaskInfrastructure/Operational) |
| | (same session) | | | Microsoft-Windows-User-Loader | {B059B83F-D946-4B13-87CA-4292839DC2F2} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-User-Loader/Operational) |
| | (same session) | | | Microsoft-Windows-ShellCommon-StartLayoutPopulation | {97CA8142-10B1-4BAA-9FBB-70A7D11231C3} | 255 | 0x4000000000000000 (Microsoft-Windows-ShellCommon-StartLayoutPopulation/Operational) |
| | (same session) | | | Microsoft-Windows-TZSync | {3527CB55-1298-49D4-AB94-1243DB0FCAFF} | 255 | 0x4000000000000000 (Microsoft-Windows-TZSync/Operational) |
| | (same session) | | | Microsoft-Windows-SMBWitnessClient | {32254F6C-AA33-46F0-A5E3-1CBCC74BF683} | 255 | 0xc000000000000000 (Microsoft-Windows-SMBWitnessClient/Admin,Microsoft-Windows-SMBWitnessClient/Informational) |
| | (same session) | | | Microsoft-Windows-TerminalServices-ClientActiveXCore | {28AA95BB-D444-4719-A36F-40462168127E} | 255 | 0xc000000000000000 (Application,Microsoft-Windows-TerminalServices-RDPClient/Operational) |
| | (same session) | | | DPTFHELPER | {251DF2F5-DADB-4F41-B907-5638AA2E048A} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-Security-SPP-UX-GenuineCenter-Logging | {FB829150-CD7D-44C3-AF5B-711A3C31CEDC} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-SPP-UX-GenuineCenter-Logging/Operational) |
| | (same session) | | | Microsoft-Windows-DHCPv6-Client | {6A1F2B00-6A90-4C38-95A5-5CAB3B056778} | 255 | 0x8000000000000000 (Microsoft-Windows-Dhcpv6-Client/Admin) |
| | (same session) | | | Microsoft-Windows-WDAG-PolicyEvaluator-CSP | {64A98C25-9E00-404E-84AD-6700DFE02529} | 255 | 0x8000000000000000 (Microsoft-Windows-WDAG-PolicyEvaluator-CSP/Operational) |
| | (same session) | | | Microsoft-Windows-Privacy-Auditing-Activity-History-Privacy-Settings | {63DD5DFB-2488-5E1F-7895-D49FF5BC7125} | 255 | 0x8000000000000000 (Microsoft-Windows-Privacy-Auditing/Operational) |
| | (same session) | | | Microsoft-Windows-IPMIProvider | {2A45D52E-BBF3-4843-8E18-B356ED5F6A65} | 255 | 0x8000000000000000 (HardwareEvents) |
| | (same session) | | | Microsoft-Windows-System-Restore | {126CDB97-D346-4894-8A34-658DA5EEA1B6} | 255 | 0x8000000000000000 (Application) |
| | (same session) | | | Microsoft-Windows-StorageSettings | {E934E6DD-62BE-55D8-1CC8-416D0039498B} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageSettings/Diagnostic) |
| | (same session) | | | Microsoft-Windows-HostGuardianService-CA | {9FB3388C-A54C-4E98-BDD1-445A82ED4BF7} | 255 | 0xc000000000000000 (Microsoft-Windows-HostGuardianService-CA/Admin,Microsoft-Windows-HostGuardianService-CA/Operational) |
| | (same session) | | | Microsoft-Windows-PerceptionSensorDataService | {85BE49EA-38F1-4547-A604-80060202FB27} | 255 | 0x8000000000000000 (Microsoft-Windows-PerceptionSensorDataService/Operational) |
| | (same session) | | | Microsoft-Windows-ParentalControls | {01090065-B467-4503-9B28-533766761087} | 255 | 0x8000000000000000 (Microsoft-Windows-ParentalControls/Operational) |
| 9 | EventLog-System | Running | Trace | Microsoft-Windows-Kernel-Prm | {B931ED29-66F4-576E-0579-0B8818A5DC6B} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-PRM/Operational) |
| | (same session) | | | Microsoft-Windows-FunctionDiscoveryHost | {538CBBAD-4877-4EB2-B26E-7CAEE8F0F8CB} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Subsys-SMSS | {43E63DA5-41D1-4FBF-ADED-1BBED98FDD1D} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-General | {A68CA8B7-004F-D7B6-A698-07E2DE0F1F5D} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-FilterManager | {F3C5E28E-63F6-49C7-A204-E48A1BC4B09D} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PersistentMemory-PmemDisk | {0FA2EE03-1FEB-5057-3BB3-EB25521B8482} | 255 | 0x9000000000000000 (System,Microsoft-Windows-PersistentMemory-PmemDisk/Operational) |
| | (same session) | | | Microsoft-Windows-WLAN-AutoConfig | {9580D7DD-0379-4658-9870-D5BE7D52D6DE} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DriverProxy | {45C0E4CB-5120-5F84-0418-8A18ED702E9A} | 255 | 0x4000000000000000 (Microsoft-Windows-DriverProxy/Operational) |
| | (same session) | | | Microsoft-Windows-OfflineFiles | {95353826-4FBE-41D4-9C42-F521C6E86360} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-EnhancedPhishingProtection-Events | {E8ABC5FB-BF87-5462-278D-1B5E18775A8F} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-NDIS | {CDEAD503-17F5-4A3E-B7AE-DF8CC2902EB9} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-PnP | {9C205A39-1250-487D-ABD7-E831C6290539} | 255 | 0xc300000000000000 (System,Microsoft-Windows-Kernel-PnP/Configuration,Microsoft-Windows-Kernel-PnP/Driver Watchdog,Microsoft-Windows-Kernel-PnP/Device Management) |
| | (same session) | | | Microsoft-Windows-USB-UCMUCSICX | {569D11AA-5068-5EE5-DA22-CE541C0B1481} | 255 | 0x8000000000000000 (Microsoft-Windows-USB-UCMUCSICX/Operational) |
| | (same session) | | | Application Popup | {47BFA2B7-BD54-4FAC-B70B-29021084CA8F} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PCRPF | {5909C524-5E57-5275-803F-DDB7B74C52F2} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-LiveDump | {BEF2AA8E-81CD-11E2-A7BB-5EAC6188709B} | 255 | 0x4000000000000000 (Microsoft-Windows-Kernel-LiveDump/Operational) |
| | (same session) | | | Microsoft-Windows-Containers-Wcifs | {AEC5C129-7C10-407D-BE97-91A042C61AAA} | 255 | 0x8000000000000000 (Microsoft-Windows-Containers-Wcifs/Operational) |
| | (same session) | | | Microsoft-Windows-WerKernel | {87A623F0-8DB5-5C11-7C80-A2EBBCBE5189} | 255 | 0x8000000000000000 (Microsoft-Windows-WerKernel/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Cache | {A2D34BF1-70AB-5B21-C819-5A0DD42748FD} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-Cache/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-ShimEngine | {0BF2FB94-7B60-4B4D-9766-E82F658DF540} | 255 | 0x4000000000000000 (Microsoft-Windows-Kernel-ShimEngine/Operational) |
| | (same session) | | | Microsoft-Windows-TCPIP | {2F07E2EE-15DB-40F1-90EF-9D7BA282188A} | 255 | 0x4000000000000000 (Microsoft-Windows-TCPIP/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Dump | {17D2A329-4539-5F4D-3435-F510634CE3B9} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-Dump/Operational) |
| | (same session) | | | Microsoft-Windows-WER-SystemErrorReporting | {ABCE23E7-DE45-4366-8631-84FA6C525952} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-I3C-HIDI3C | {86E9A36C-24F5-5ACB-413B-20A31041F855} | 255 | 0x4000000000000000 |
| | (same session) | | | Microsoft-Windows-Diagnostics-Performance | {CFC18EC0-96B1-4EBA-961B-622CAEE05B0A} | 255 | 0x8000000000000000 (Microsoft-Windows-Diagnostics-Performance/Operational) |
| | (same session) | | | Microsoft-Windows-WHEA-Logger | {C26C4F3C-3F66-4E99-8F8A-39405CFED220} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-ResetEng | {A4445C76-ED85-C8A3-02C1-532A38614A9E} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorageManagement-PartUtil | {93DB76C2-63AB-5DE1-88B3-C068686675B8} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageManagement-PartUtil/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Hypervisor | {52FC89F8-995E-434C-A91E-199986449890} | 255 | 0xe000000000000000 (System,Microsoft-Windows-Hyper-V-Hypervisor-Admin,Microsoft-Windows-Hyper-V-Hypervisor-Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-WDI | {2FF3E6B7-CB90-4700-9621-443F389734ED} | 255 | 0x2000000000000000 (Microsoft-Windows-Kernel-WDI/Operational) |
| | (same session) | | | Microsoft-Windows-UAC-FileVirtualization | {C02AFC2B-E24E-4449-AD76-BCC2C2575EAD} | 255 | 0x8000000000000000 (Microsoft-Windows-UAC-FileVirtualization/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-IO | {ABF1F586-2E50-4BA8-928D-49044E6F0DB7} | 255 | 0xc000000000000000 (Microsoft-Windows-Kernel-IO/Operational,System) |
| | (same session) | | | Microsoft-Windows-Kernel-WHEA | {7B563579-53C8-44E7-8236-0F87B9FE6594} | 255 | 0xe000000000000000 (System,Microsoft-Windows-Kernel-WHEA/Errors,Microsoft-Windows-Kernel-WHEA/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VmSwitch | {67DC0D66-3695-47C0-9642-33F76F7BD7AD} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Hyper-V-VmSwitch-Operational) |
| | (same session) | | | Microsoft-Windows-KernelStreaming | {548C4417-CE45-41FF-99DD-528F01CE0FE1} | 255 | 0x8000000000000000 (Microsoft-Windows-KernelStreaming/Operational) |
| | (same session) | | | Microsoft-Windows-Eventlog | {FC65DDD8-D6EF-4962-83D5-6E5CFE9CE148} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-WPDClassInstaller | {AD5162D8-DAF0-4A25-88A7-01CBEB33902E} | 255 | 0x8000000000000000 (Microsoft-Windows-WPD-ClassInstaller/Operational) |
| | (same session) | | | Microsoft-Windows-AccelLib-AccelCx | {9C4CF201-DD11-5E35-9DE5-2C2146832011} | 255 | 0x8000000000000000 (Microsoft-Windows-AccelLib-AccelCx/Operational) |
| | (same session) | | | Microsoft-Windows-Spell-Checking | {D0E22EFC-AC66-4B25-A72D-382736B5E940} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-Api | {BCF0C6A7-6130-5208-F27D-FA77A91F12DF} | 255 | 0x8000000000000000 (Microsoft-Windows-StorageSpaces-Api/Operational) |
| | (same session) | | | Microsoft-Windows-NvmeDisk | {9799276C-FB04-47E8-845E-36946045C218} | 255 | 0x2000000000000000 (Microsoft-Windows-Storage-NvmeDisk/Operational) |
| | (same session) | | | NetJoin | {9741FD4E-3757-479F-A3C6-FC49F6D5EDD0} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Security-UserConsentVerifier | {40783728-8921-45D0-B231-919037B4B4FD} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-UserConsentVerifier/Audit) |
| | (same session) | | | Microsoft-Windows-ReFS | {CD9C6198-BF73-4106-803B-C17D26559018} | 255 | 0xc000000000000000 (System,Microsoft-Windows-ReFS/Operational) |
| | (same session) | | | Microsoft-Windows-Security-Isolation-BrokeringFileSystem | {CD8B60A0-2A19-5EB9-564F-6154E2D987F4} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-NetworkBridge | {A67075C2-3E39-4109-B6CD-6D750058A731} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DeviceAssociationService | {56C71C31-CFBD-4CDD-8559-505E042BBBE1} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-NdisImPlatformEventProvider | {11C5D8AD-756A-42C2-8087-EB1B4A72A846} | 255 | 0x8000000000000000 (Microsoft-Windows-NdisImPlatform/Operational) |
| | (same session) | | | Microsoft-Windows-TerminalServices-LocalSessionManager | {5D896912-022D-40AA-A3A8-4FA5515C76D7} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DeviceSetupManager | {FCBB06BB-6A2A-46E3-ABAA-246CB4E508B2} | 255 | 0xc000000000000000 (Microsoft-Windows-DeviceSetupManager/Operational,Microsoft-Windows-DeviceSetupManager/Admin) |
| | (same session) | | | Microsoft-Windows-LAPS | {4FCC72A9-D7CA-5DD2-8D34-6F41A0CDB7E0} | 255 | 0x8000000000000000 (Microsoft-Windows-LAPS/Operational) |
| | (same session) | | | Microsoft-Windows-ZTDNS | {8507CD07-F18B-54F0-B871-23C43A5BF118} | 255 | 0x3000000000000000 (Microsoft-Windows-ZTDNS/BlockedConnections,System) |
| | (same session) | | | Microsoft-Windows-Kernel-Clipboard | {FA8B6373-5A3D-5411-8D69-FA704C43D68C} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-Clipboard/Operational) |
| | (same session) | | | Microsoft-Windows-Diagnosis-DPS | {6BBA3851-2C7E-4DEA-8F54-31E5AFD029E3} | 255 | 0x4000000000000000 (Microsoft-Windows-Diagnosis-DPS/Operational) |
| | (same session) | | | Microsoft-Windows-DiskDiagnostic | {E670A5A2-CE74-4AB4-9347-61B815319F4C} | 255 | 0xc000000000000000 (System,Microsoft-Windows-DiskDiagnostic/Operational) |
| | (same session) | | | Microsoft-Windows-Wininit | {206F6DEA-D3C5-4D10-BC72-989F03C8B84B} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-SetupPlatform | {530FB9B9-C515-4472-9313-FB346F9255E3} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Volsnap | {CB017CD2-1F37-4E65-82BC-3E91F6A37559} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-CPU-Starvation | {7F54CA8A-6C72-5CBC-B96F-D0EF905B8BCE} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-CPU-Starvation/Operational) |
| | (same session) | | | Microsoft-Windows-StateRepository | {89592015-D996-4636-8F61-066B5D4DD739} | 255 | 0x1000000000000000 (Microsoft-Windows-StateRepository/Restricted) |
| | (same session) | | | Microsoft-Windows-Diagnostics-Networking | {36C23E18-0E66-11D9-BBEB-505054503030} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-UserModePowerService | {CE8DEE0B-D539-4000-B0F8-77BED049C590} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Intel-GFX-Info | {F70D4BE7-78E4-4EDF-91A9-0C1341D500DB} | 255 | 0xc000000000000000 (Intel-GFX-Info/Application,Intel-GFX-Info/System) |
| | (same session) | | | Microsoft-User Experience Virtualization-Agent Driver | {DE29CF61-5EE6-43FF-9AAC-959C4E13CC6C} | 255 | 0x8000000000000000 (Microsoft-User Experience Virtualization-Agent Driver/Operational) |
| | (same session) | | | Microsoft-Windows-StartupRepair | {C914F0DF-835A-4A22-8C70-732C9A80C634} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorPort | {C4636A1E-7986-4646-BF10-7BC3B4A76E8E} | 255 | 0xa00000000000000 (Microsoft-Windows-Storage-Storport/Operational,Microsoft-Windows-Storage-Storport/Health) |
| | (same session) | | | Microsoft-AppV-Client | {E4F68870-5AE8-4E5B-9CE7-CA9ED75B0245} | 255 | 0xc000000000000000 (Microsoft-AppV-Client/Admin,Microsoft-AppV-Client/Operational) |
| | (same session) | | | Microsoft-Windows-CorruptedFileRecovery-Client | {BA093605-3909-4345-990B-26B746ADEE0A} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Ntfs | {DD70BC80-EF44-421B-8AC3-CD31DA613A4E} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-EnhancedStorage-EhStorTcgDrv | {AA3AA23B-BB6D-425A-B58C-1D7E37F5D02A} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-SCPNP | {9F650C63-9409-453C-A652-83D7185A2E83} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Compute | {17103E3F-3C6E-4677-BB17-3B267EB5BE57} | 255 | 0xc000000000000000 (Microsoft-Windows-Hyper-V-Compute-Admin,Microsoft-Windows-Hyper-V-Compute-Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-StorageVSP | {10B3D268-9782-49A4-AACC-A93C5482CB6F} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-StorageVSP-Admin) |
| | (same session) | | | Microsoft-Windows-WindowsUpdateClient | {945A8954-C147-4ACD-923F-40C45405A658} | 255 | 0xc000000000000000 (System,Microsoft-Windows-WindowsUpdateClient/Operational) |
| | (same session) | | | Service Control Manager | {555908D1-A6D7-4695-8E1E-26931D2012F4} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Deduplication | {F9FE3908-44B8-48D9-9A32-5A763FF5ED79} | 255 | 0xe000000000000000 (Microsoft-Windows-Deduplication/Operational,Microsoft-Windows-Deduplication/Scrubbing,Microsoft-Windows-Deduplication/Diagnostic) |
| | (same session) | | | Microsoft-Windows-Firewall | {E595F735-B42A-494B-AFCD-B68666945CD3} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Ntfs | {3FF37A1C-A68D-4D6E-8C9B-F79E8B16C482} | 255 | 0xe000000000000000 (System,Microsoft-Windows-Ntfs/Operational,Microsoft-Windows-Ntfs/WHC) |
| | (same session) | | | Microsoft-Windows-Security-LessPrivilegedAppContainer | {45EEC9E5-4A1B-5446-7AD8-A4AB1313C437} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-LessPrivilegedAppContainer/Operational) |
| | (same session) | | | Microsoft-Windows-DNS-Client | {1C95126E-7EEA-49A9-A3FE-A378B03DDB4D} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-ReFS-v1 | {059F0F37-910E-4FF0-A7EE-AE8D49DD319B} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Security-Mitigations | {FAE10392-F0AF-4AC0-B8FF-9F4D920C3CDF} | 255 | 0x8000000000000000 (Microsoft-Windows-Security-Mitigations/KernelMode) |
| | (same session) | | | Microsoft-Windows-Hyper-V-ComputeLib | {AF7FD3A7-B248-460C-A9F5-FEC39EF8468C} | 255 | 0xc000000000000000 (Microsoft-Windows-Hyper-V-Compute-Admin,Microsoft-Windows-Hyper-V-Compute-Operational) |
| | (same session) | | | Microsoft-Windows-USB-USBHUB3 | {AC52AD17-CC01-4F85-8DF5-4DCE4333C99B} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PersistentMemory-Nvdimm | {A7F2235F-BE51-51ED-DECF-F4498812A9A2} | 255 | 0x9000000000000000 (System,Microsoft-Windows-PersistentMemory-Nvdimm/Operational) |
| | (same session) | | | Microsoft-Windows-DxgKrnl | {802EC45A-1E99-4B83-9920-87C98277BA9D} | 255 | 0xc00000000000000 (Microsoft-Windows-DxgKrnl-Admin,Microsoft-Windows-DxgKrnl-Operational) |
| | (same session) | | | Microsoft-Windows-Bluetooth-BthLEPrepairing | {4AF188AC-E9C4-4C11-B07B-1FABC07DFEB2} | 255 | 0xc000000000000000 (Microsoft-Windows-Bluetooth-BthLEPrepairing/Operational,System) |
| | (same session) | | | Microsoft-Windows-TPM-WMI | {7D5387B0-CBE0-11DA-A94D-0800200C9A66} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-Driver | {595F7F52-C90A-4026-A125-8EB5E083F15E} | 255 | 0xc000000000000000 (Microsoft-Windows-StorageSpaces-Driver/Operational,Microsoft-Windows-StorageSpaces-Driver/Diagnostic) |
| | (same session) | | | Microsoft-Windows-Power-Meter-Polling | {306C4E0B-E148-543D-315B-C618EB93157C} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-WindowsToGo-StartupOptions | {2E6CB42E-161D-413B-A6C1-84CA4C1E5890} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-XDV | {F029AC39-38F0-4A40-B7DE-404D244004CB} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-HAL | {63D1E632-95CC-4443-9312-AF927761D52A} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-SMBClient | {988C59C5-0A1C-45B6-A555-0C62276E327D} | 255 | 0x2700000000000000 (Microsoft-Windows-SMBClient/Operational,Microsoft-Windows-SmbClient/Connectivity,Microsoft-Windows-SmbClient/Security,Microsoft-Windows-SmbClient/Audit) |
| | (same session) | | | Microsoft-Windows-Crypto-DPAPI | {89FE8F40-CDCE-464E-8217-15EF97D4C7C3} | 255 | 0xc000000000000000 (Microsoft-Windows-Crypto-DPAPI/Operational,Microsoft-Windows-Crypto-DPAPI/BackUpKeySvc) |
| | (same session) | | | winsrvext | {2B9537F0-4A90-557B-1313-D0CE2827A94A} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | LsaSrv | {199FE037-2B82-40A9-82AC-E1D46C792B99} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-EventCollector | {B977CF02-76F6-DF84-CC1A-6A4B232322B6} | 255 | 0x4800000000000000 (System,Microsoft-Windows-EventCollector/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Guest-Drivers-Dynamic-Memory | {BA2FFB5C-E20A-4FB9-91B4-45F61B4B66A0} | 255 | 0x800000000000000 (Microsoft-Windows-Hyper-V-Guest-Drivers/Admin) |
| | (same session) | | | Microsoft-Windows-SPB-ClassExtension | {72CD9FF7-4AF8-4B89-AEDE-5F26FDA13567} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-I3C-I3CHostManifested | {13CD5ED8-F66E-4662-9A63-665B30592158} | 255 | 0x8000000000000000 (Microsoft-Windows-I3C-I3CHostManifested/Operational) |
| | (same session) | | | Microsoft-Windows-Directory-Services-SAM | {0D4FDC09-8C27-494A-BDA0-505E4FD8ADAE} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Devices-Background | {64EF2B1C-4AE1-4E64-8599-1636E441EC88} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Program-Compatibility-Assistant | {4CB314DF-C11F-47D7-9C04-65FB0051561B} | 255 | 0x1000000000000000 (Microsoft-Windows-Program-Compatibility-Assistant/CompatAfterUpgrade) |
| | (same session) | | | Microsoft-Windows-Configuration-Change-Monitor | {A148CF02-BE6D-5F08-94E3-B68DE60D8422} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-Hyper-V-Netvsc | {152FBE4B-C7AD-4F68-BADA-A4FCC1464F6C} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-AppLocker | {CBDA4DBF-8D5D-4F69-9578-BE14AA540D22} | 255 | 0xa000000000000000 (Microsoft-Windows-AppLocker/EXE and DLL,Microsoft-Windows-AppLocker/Packaged app-Execution) |
| | (same session) | | | Microsoft-Windows-TerminalServices-RemoteConnectionManager | {C76BAA63-AE81-421C-B425-340B4B24157F} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-AppXDeployment-Server | {3F471139-ACB7-4A01-B7A7-FF5DA4BA2D43} | 255 | 0x1000000000000000 (Microsoft-Windows-AppXDeploymentServer/Restricted) |
| | (same session) | | | Microsoft-Windows-Backup | {1DB28F2E-8F80-4027-8C5A-A11F7F10F62D} | 255 | 0x4000000000000000 (Microsoft-Windows-Backup) |
| | (same session) | | | Microsoft-Windows-UserPnp | {96F4A050-7E31-453C-88BE-9634F4E02139} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DiskDiagnosticDataCollector | {E104FB41-6B04-4F3A-B47D-F0DF2F02B954} | 255 | 0x8000000000000000 (Microsoft-Windows-DiskDiagnosticDataCollector/Operational) |
| | (same session) | | | Microsoft-Windows-Containers-BindFlt | {FC4E8F51-7A04-4BAB-8B91-6321416F72AB} | 255 | 0x8000000000000000 (Microsoft-Windows-Containers-BindFlt/Operational) |
| | (same session) | | | Microsoft-Windows-SMBServer | {D48CE617-33A2-4BC3-A5C7-11AA4F29619E} | 255 | 0x2e00000000000000 (Microsoft-Windows-SMBServer/Operational,Microsoft-Windows-SMBServer/Security,Microsoft-Windows-SMBServer/Connectivity,Microsoft-Windows-SMBServer/Audit) |
| | (same session) | | | Microsoft-Windows-Biometrics | {A0E3D8EA-C34F-4419-A1DB-90435B8B21D0} | 255 | 0x8000000000000000 (Microsoft-Windows-Biometrics/Operational) |
| | (same session) | | | Microsoft-Windows-ResourcePublication | {74C2135F-CC76-45C3-879A-EF3BB1EEAF86} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-IsolatedUserMode | {73A33AB2-1966-4999-8ADD-868C41415269} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-exFAT-SQM | {494E7A3D-8DB9-4EC4-B43E-2844AF6E38D6} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PCI | {1A9443D4-B099-44D6-8EB1-829B9C2FE290} | 255 | 0x4000000000000000 (Microsoft-Windows-PCI/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 255 | 0x9000000000000000 (System,Microsoft-Windows-Kernel-Power/Thermal-Operational) |
| | (same session) | | | Microsoft-Windows-WindowsBackup | {01979C6A-42FA-414C-B8AA-EEE2C8202018} | 255 | 0x8000000000000000 (Microsoft-Windows-WindowsBackup/ActionCenter) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VID | {5931D877-4860-4EE7-A95C-610A5F0D1407} | 255 | 0x4000000000000000 (Microsoft-Windows-Hyper-V-VID-Admin) |
| | (same session) | | | Microsoft-Windows-Windows Defender | {11CD958A-C507-4EF3-B3F2-5FD9DFBD2C78} | 255 | 0xc000000000000000 (Microsoft-Windows-Windows Defender/Operational,Microsoft-Windows-Windows Defender/WHC) |
| | (same session) | | | Microsoft-Windows-USB-CCID | {F708C483-4880-11E6-9121-5CF37068B67B} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-SPB-HIDI2C | {991F8FE6-249D-44D6-B93D-5A3060C1DEDB} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-HttpEvent | {7B6BC78C-898B-4170-BBF8-1A469EA43FC5} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-GPIO-ClassExtension | {55AB77F6-FA04-43EF-AF45-688FBF500482} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-USB-USB4DeviceRouter-EventLogs | {D07E8C3F-78FB-4C22-B77C-2203D00BFDF3} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-NdisImPlatformSysEvtProvider | {62DE9E48-90C6-4755-8813-6A7D655B0802} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-NetworkProvider | {1E9A4978-78C2-441E-8858-75B5D1326BC5} | 255 | 0xc000000000000000 (System,Microsoft-Windows-NetworkProvider/Operational) |
| | (same session) | | | Microsoft-Windows-SpellChecker | {B2FCD41F-9A40-4150-8C92-B224B7D8C8AA} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Config | {02F3A5E3-E742-4720-85A5-F64C4184E511} | 255 | 0xc000000000000000 (Microsoft-Windows-Hyper-V-Config-Admin,Microsoft-Windows-Hyper-V-Config-Operational) |
| | (same session) | | | Microsoft-Windows-DeviceUpdateAgent | {E8F9AF91-AFBE-5A03-DFEC-5D591686326C} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceUpdateAgent/Operational) |
| | (same session) | | | Microsoft-Windows-TaskScheduler | {DE7B24EA-73C8-4A09-985D-5BDADCFA9017} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-BitLocker-API | {5D674230-CA9F-11DA-A94D-0800200C9A66} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Bits-Client | {EF1CC15B-46C1-414E-BB95-E76B077BD51E} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Bits-Client/Operational) |
| | (same session) | | | Microsoft-Windows-DeviceGuard | {F717D024-F5B4-4F03-9AB9-331B2DC38FFB} | 255 | 0x8000000000000000 (Microsoft-Windows-DeviceGuard/Operational) |
| | (same session) | | | Microsoft-Windows-EnhancedStorage-ClassDriver | {F6CF91BE-E7D7-57D6-2A3D-278CA406D190} | 255 | 0x8000000000000000 (Microsoft-Windows-EnhancedStorage-EhStorClass/Operational) |
| | (same session) | | | Microsoft-Windows-VHDMP | {E2816346-87F4-4F85-95C3-0C79409AA89D} | 255 | 0x8000000000000000 (Microsoft-Windows-VHDMP-Operational) |
| | (same session) | | | Microsoft-Windows-StorageVolume | {C8127B86-E611-5638-63F4-AE37539084D2} | 255 | 0xc000000000000000 (Microsoft-Windows-StorageVolume/Operational,Microsoft-Windows-StorageVolume/Diagnostic) |
| | (same session) | | | Microsoft-Windows-CertificateServicesClient-Lifecycle-System | {BC0669E1-A10D-4A78-834E-1CA3C806C93B} | 255 | 0x8000000000000000 (Microsoft-Windows-CertificateServicesClient-Lifecycle-System/Operational) |
| | (same session) | | | Microsoft-Windows-Devices-AccessBroker | {64FB8D23-F0B6-5D2D-B1F6-488303C1761F} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Serial-ClassExtension | {47BC9477-A8BA-452E-B951-4F2ED3593CF9} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Audio | {AE4BD3BE-F36F-45B6-8D21-BDD6FB832853} | 255 | 0x6000000000000000 (Microsoft-Windows-Audio/Operational,Microsoft-Windows-Audio/CaptureMonitor) |
| | (same session) | | | Microsoft-Windows-Ntfs-UBPM | {8E6A5303-A4CE-498F-AFDB-E03A8A82B077} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CodeIntegrity | {4EE76BD8-3CF4-44A0-A0AC-3937643E37A3} | 255 | 0x8000000000000000 (Microsoft-Windows-CodeIntegrity/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Interrupt-Steering | {951B41EA-C830-44DC-A671-E2C9958809B8} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-VolumeSnapshot-Driver | {67FE2216-727A-40CB-94B2-C02211EDB34A} | 255 | 0x4000000000000000 (Microsoft-Windows-VolumeSnapshot-Driver/Operational) |
| | (same session) | | | Microsoft-Windows-Memory-Diagnostic-Task-Handler | {BABDA89A-4D5E-48EB-AF3D-E0E8410207C0} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-VDRVROOT | {E4480490-85B6-11DD-AD8B-0800200C9A66} | 255 | 0x8000000000000000 (Microsoft-Windows-VDRVROOT/Operational) |
| | (same session) | | | Microsoft-Windows-MountMgr | {E3BAC9F8-27BE-4823-8D7F-1CC320C05FA7} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-MUI | {A8A1F2F6-A13A-45E9-B1FE-3419569E5EF2} | 255 | 0xc000000000000000 (Microsoft-Windows-MUI/Operational,Microsoft-Windows-MUI/Admin) |
| | (same session) | | | Microsoft-Windows-USB-MAUSBHOST | {7725B5F9-1F2E-4E21-BAEB-B2AF4690BC87} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-LanguagePackSetup | {7237FFF9-A08A-4804-9C79-4A8704B70B87} | 255 | 0xc000000000000000 (System,Microsoft-Windows-LanguagePackSetup/Operational) |
| | (same session) | | | Microsoft-Windows-ZTHELPER | {40E3FC75-59E8-5443-47CB-A1E1B197FDE0} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Kernel-Boot | {15CA44FF-4D7A-4BAA-BBA5-0998955E531E} | 255 | 0xa000000000000000 (System,Microsoft-Windows-Kernel-Boot/Operational) |
| | (same session) | | | Microsoft-Windows-SMBDirect | {DB66EA65-B7BB-4CA9-8748-334CB5C32400} | 255 | 0xc000000000000000 (Microsoft-Windows-SMBDirect/Operational,Microsoft-Windows-SMBDirect/Connectivity) |
| | (same session) | | | Microsoft-Windows-DfsSvc | {7DA4FE0E-FD42-4708-9AA5-89B77A224885} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-OverlayFilter | {46C78E5C-A213-46A8-8A6B-622F6916201D} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Dhcp-Client | {15A7A4F8-0072-4EAB-ABAD-F98A4D666AED} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Time-Service | {06EDCFEB-0FD0-4E53-ACCA-A6F8BBF81BCB} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-KeyboardFilter | {84DE80EB-86E8-4FF6-85A6-9319ABD578A4} | 255 | 0x4000000000000000 (Microsoft-Windows-KeyboardFilter/Admin) |
| | (same session) | | | Microsoft-Windows-BitLocker-DrivePreparationTool | {632F767E-0EC3-47B9-BA1C-A0E62A74728A} | 255 | 0xc000000000000000 (Microsoft-Windows-BitLocker-DrivePreparationTool/Admin,Microsoft-Windows-BitLocker-DrivePreparationTool/Operational) |
| | (same session) | | | Microsoft-Windows-LiveId | {05F02597-FE85-4E67-8542-69567AB8FD4F} | 255 | 0x4000000000000000 (Microsoft-Windows-LiveId/Operational) |
| | (same session) | | | Microsoft-Windows-Power-Troubleshooter | {CDC05E28-C449-49C6-B9D2-88CF761644DF} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-BitLocker-Driver | {651DF93B-5053-4D1E-94C5-F6E6D25908D0} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-AppID | {3CB2A168-FE19-4A4E-BDAD-DCF422F13473} | 255 | 0x8000000000000000 (Microsoft-Windows-AppID/Operational) |
| | (same session) | | | Microsoft Edge Etw | {3A5F2396-5C8F-4F1F-9B67-6CCA6C990E61} | 255 | 0x8000000000000000 |
| | (same session) | | | Microsoft-Windows-WPD-MTPClassDriver | {21B7C16E-C5AF-4A69-A74A-7245481C1B97} | 255 | 0x8000000000000000 (Microsoft-Windows-WPD-MTPClassDriver/Operational) |
| | (same session) | | | TPM | {1B6B0772-251B-4D42-917D-FACA166BC059} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Serial-ClassExtension-V2 | {EEE173EF-7ED2-45DE-9877-01C70A852FBD} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CoreSystem-NetProvision-JoinProviderOnline | {3629DD4D-D6F1-4302-A623-0768B51501C7} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Audit-CVE | {85A62A0D-7E17-485F-9D4F-749A287193A6} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Fat-SQM | {3E59A529-B0B3-4A11-8129-9FFE6BB46EB9} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Host-Network-Management | {93F693DC-9163-4DEE-AF64-D855218AF242} | 255 | 0xc000000000000000 (Microsoft-Windows-Host-Network-Service-Admin,Microsoft-Windows-Host-Network-Service-Operational) |
| | (same session) | | | Microsoft-Windows-MemoryDiagnostics-Results | {5F92BC59-248F-4111-86A9-E393E12C6139} | 255 | 0xc000000000000000 (System,Microsoft-Windows-MemoryDiagnostics-Results/Debug) |
| | (same session) | | | Microsoft-Windows-Kernel-Tm | {4CEC9C95-A65F-4591-B5C4-30100E51D870} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-WFP | {0C478C5B-0351-41B1-8C58-4A6737DA32E3} | 255 | 0xc800000000000000 (Microsoft-Windows-IKE/Operational,Microsoft-Windows-WFP/Operational,Microsoft-Windows-VPN/Operational) |
| | (same session) | | | Microsoft-Windows-CoreSystem-InitMachineConfig | {0B886108-1899-4D3A-9C0D-42D8FC4B9108} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Guest-Drivers-Vmbus | {F2E2CE31-0E8A-4E46-A03B-2E0FE97E93C2} | 255 | 0x8000000000000000 (Microsoft-Windows-Hyper-V-Guest-Drivers/Admin) |
| | (same session) | | | Microsoft-Windows-HttpService | {DD5EF90A-6398-47A4-AD34-4DCECDEF795F} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-GroupPolicy | {AEA1B4FA-97D1-45F2-A64C-4D69FFFD92C9} | 255 | 0xc000000000000000 (System,Microsoft-Windows-GroupPolicy/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-StoreMgr | {A6AD76E3-867A-4635-91B3-4904BA6374D7} | 255 | 0x4000000000000000 (Microsoft-Windows-Kernel-StoreMgr/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Hierarchical-NIC-Switch | {31732CA5-D67C-59FD-DD5C-60A136EE4953} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Hyper-V-Hierarchical-NIC-Switch/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-Processor-Power | {0F67E49F-FE51-4E9F-B490-6F2948CC6027} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-MPTF | {EA6C5BEA-F5CC-56A4-E146-671BF483D53B} | 255 | 0x4000000000000000 (Microsoft-Windows-MPTF/MPTF-Operational) |
| | (same session) | | | Microsoft-Windows-Storsvc | {A963A23C-0058-521D-71EC-A1CCE6173F21} | 255 | 0x8000000000000000 (Microsoft-Windows-Storsvc/Diagnostic) |
| | (same session) | | | Microsoft-Windows-FailoverClustering-Client | {A82FDA5D-745F-409C-B0FE-18AE0678A0E0} | 255 | 0xa000000000000000 (System,Microsoft-Windows-FailoverClustering-Client/Operational) |
| | (same session) | | | Microsoft-Windows-KdsSvc | {89203471-D554-47D4-BDE4-7552EC219999} | 255 | 0x8000000000000000 (Microsoft-Windows-KdsSvc/Operational) |
| | (same session) | | | Microsoft-Windows-Partition | {412BDFF2-A8C4-470D-8F33-63FE0D8C20E2} | 255 | 0x8000000000000000 (Microsoft-Windows-Partition/Diagnostic) |
| | (same session) | | | Microsoft-Windows-Bluetooth-MTPEnum | {04268430-D489-424D-B914-0CFF741D6684} | 255 | 0x8000000000000000 (Microsoft-Windows-Bluetooth-MTPEnum/Operational) |
| | (same session) | | | Microsoft-Windows-Network-ExecutionContext | {0075E1AB-E1D1-5D1F-35F5-DA36FB4F41B1} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Setup | {75EBC33E-997F-49CF-B49F-ECC50184B75D} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CorruptedFileRecovery-Server | {D6F68875-CDF5-43A5-A3E3-53FFD683311C} | 255 | 0xc000000000000000 (System,Microsoft-Windows-CorruptedFileRecovery-Server/Operational) |
| | (same session) | | | Microsoft-Windows-Winsock-WS2HELP | {D5C25F9A-4D47-493E-9184-40DD397A004D} | 255 | 0x8000000000000000 (Microsoft-Windows-Winsock-WS2HELP/Operational) |
| | (same session) | | | Microsoft-Windows-Host-Network-Service | {0C885E0D-6EB6-476C-A048-2457EED3A5C1} | 255 | 0xc000000000000000 (Microsoft-Windows-Host-Network-Service-Admin,Microsoft-Windows-Host-Network-Service-Operational) |
| | (same session) | | | Microsoft-Windows-FMS | {DEA07764-0790-44DE-B9C4-49677B17174F} | 255 | 0xc000000000000000 (System,Microsoft-Windows-FMS/Operational) |
| | (same session) | | | Microsoft-Windows-MemoryDiagnostics-Schedule | {73E9C9DE-A148-41F7-B1DB-4DA051FDC327} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-EQoS | {54CB22FF-26B4-4393-A8C2-6B0715912C5F} | 255 | 0x8000000000000000 (Microsoft-Windows-Policy/Operational) |
| | (same session) | | | Microsoft-Windows-WinREAgent | {1F7A6C55-5532-573B-35B7-2107E43A6EF5} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DistributedCOM | {1B562E86-B7AA-4131-BADC-B6F3A001407E} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Security-Netlogon | {E5BA83F6-07D0-46B1-8BC7-7E669A1D31DC} | 255 | 0xc000000000000000 (Microsoft-Windows-NTLM/Operational,Microsoft-Windows-Security-Netlogon/Operational) |
| | (same session) | | | Microsoft-Windows-NTLM | {AC43300D-5FCC-4800-8E99-1BD3F85F0320} | 255 | 0x8000000000000000 (Microsoft-Windows-NTLM/Operational) |
| | (same session) | | | Microsoft-Windows-Hyper-V-Guest-Drivers-Storage-Filter | {0B9FDCCC-451C-449C-9BD8-6756FCC6091A} | 255 | 0x4000000000000000 (Microsoft-Windows-Hyper-V-Guest-Drivers/Admin) |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-StorDiag | {F5D05B38-80A6-4653-825D-C414E4AB3C68} | 255 | 0x800000000000000 (Microsoft-Windows-Storage-ClassPnP/Operational) |
| | (same session) | | | Microsoft-Windows-Windows Firewall With Advanced Security | {D1BC9AFF-2ABF-4D71-9146-ECB2A986EB85} | 255 | 0x4200000000000000 (Microsoft-Windows-Windows Firewall With Advanced Security/ConnectionSecurity,System) |
| | (same session) | | | Microsoft-Windows-SmartCard-TPM-VCard-Module | {125F2CF1-2768-4D33-976E-527137D080F8} | 255 | 0xc000000000000000 (Microsoft-Windows-SmartCard-TPM-VCard-Module/Admin,Microsoft-Windows-SmartCard-TPM-VCard-Module/Operational) |
| | (same session) | | | Microsoft-Windows-USBVideo | {DA1D1DBD-3186-4FA2-BC2D-075EFD9E43E2} | 255 | 0x8000000000000000 (Microsoft-Windows-USBVideo/Operational) |
| | (same session) | | | Microsoft-Windows-Kernel-EventTracing | {B675EC37-BDB6-4648-BC92-F3FDC74D3CA2} | 255 | 0x8000000000000000 (Microsoft-Windows-Kernel-EventTracing/Admin) |
| | (same session) | | | Microsoft-Windows-Hyper-V-VMMS | {6066F867-7CA1-4418-85FD-36E3F9C0600C} | 255 | 0xf100000000000000 (Microsoft-Windows-Hyper-V-VMMS-Admin,Microsoft-Windows-Hyper-V-VMMS-Networking,Microsoft-Windows-Hyper-V-VMMS-Storage,Microsoft-Windows-Hyper-V-VMMS-Operational,System) |
| | (same session) | | | Microsoft-Windows-Hotpatch-Monitor | {57EAF242-3772-533C-9FD2-29ED95606D14} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-ReadyBoostDriver | {2A274310-42D5-4019-B816-E4B8C7ABE95C} | 255 | 0x4000000000000000 (Microsoft-Windows-ReadyBoostDriver/Operational) |
| | (same session) | | | Microsoft-Windows-WMPNSS-Service | {6A2DC7C1-930A-4FB5-BB44-80B30AEBED6C} | 255 | 0x4000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-PersistentMemory-ScmBus | {C03715CE-EA6F-5B67-4449-DA1D1E1AFEB8} | 255 | 0x3000000000000000 (Microsoft-Windows-PersistentMemory-ScmBus/Operational,Microsoft-Windows-PersistentMemory-ScmBus/Certification) |
| | (same session) | | | Microsoft-Windows-Fault-Tolerant-Heap | {6B93BF66-A922-4C11-A617-CF60D95C133D} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Fault-Tolerant-Heap/Operational) |
| | (same session) | | | Microsoft-Windows-WPD-CompositeClassDriver | {355C44FE-0C8E-4BF8-BE28-8BC7B5A42720} | 255 | 0x8000000000000000 (Microsoft-Windows-WPD-CompositeClassDriver/Operational) |
| | (same session) | | | Microsoft-Windows-Iphlpsvc | {66A5C15C-4F8E-4044-BF6E-71D896038977} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CommonLog | {6F392405-46F7-5428-40BB-7729CE2EDCED} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-USB-USBXHCI | {30E1D284-5D88-459C-83FD-6345B39B19EC} | 255 | 0x9000000000000000 (System,Microsoft-Windows-USB-USBXHCI-Operational) |
| | (same session) | | | Microsoft-Windows-Win32k | {8C416C79-D49B-4F01-A467-E56D3AA8234C} | 255 | 0x100000000000000 (Microsoft-Windows-Win32k/Operational) |
| | (same session) | | | Microsoft-Windows-StorageSpaces-Parser | {5BCF2A5C-2E90-5A03-AA4E-2E459BAE21B4} | 255 | 0xc000000000000000 (Microsoft-Windows-StorageSpaces-Parser/Operational,Microsoft-Windows-StorageSpaces-Parser/Diagnostic) |
| | (same session) | | | Schannel | {1F678132-5938-4686-9FDC-C8FF68F15C85} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-CloudFiles-Filter | {4580BB06-BAED-5B62-A4D5-92FA7156E7DB} | 255 | 0x8000000000000000 (Microsoft-Windows-CloudFiles-Filter/Operational) |
| | (same session) | | | Microsoft-Windows-DriverFrameworks-UserMode | {2E35AAEB-857F-4BEB-A418-2E6C0E54D988} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-DHCPv6-Client | {6A1F2B00-6A90-4C38-95A5-5CAB3B056778} | 255 | 0x2000000000000000 (System) |
| | (same session) | | | User32 | {B0AA8734-56F7-41CC-B2F4-DE228E98B946} | 255 | 0x8000000000000000 (System) |
| | (same session) | | | Microsoft-Windows-Resource-Exhaustion-Detector | {9988748E-C2E8-4054-85F6-0C3E1CAD2470} | 255 | 0xc000000000000000 (System,Microsoft-Windows-Resource-Exhaustion-Detector/Operational) |
| | (same session) | | | Microsoft-Windows-Iphlpsvc-Trace | {6600E712-C3B6-44A2-8A48-935C511F28C8} | 255 | 0x2000000000000000 (System) |
| 10 | FaceCredProv | Running | Trace | {1D480C11-3870-4B19-9144-47A53CD973BD} | {1D480C11-3870-4B19-9144-47A53CD973BD} | 255 | 0xffffffffffffffff |
| 11 | FilterMgr-Logger | Running | Trace | {4F5D14A2-97BB-454B-B848-6F3CE0DF80F1} | {4F5D14A2-97BB-454B-B848-6F3CE0DF80F1} | 4 | 0x8000007 |
| 12 | iclsClient | Running | Trace | {B8D7E9A0-65D5-40BE-AFEA-83593FC0164E} | {B8D7E9A0-65D5-40BE-AFEA-83593FC0164E} | 255 | 0xffffffffffffffff |
| 13 | iclsProxy | Running | Trace | {301B773F-50F3-4C8E-83F0-53BA9590A13E} | {301B773F-50F3-4C8E-83F0-53BA9590A13E} | 255 | 0xffffffffffffffff |
| 14 | Intel-Gfx-Driver | Running | Trace | Intel-Gfx-Display-External | {31AB337F-8BA3-4145-88F3-CEA537BFE861} | 5 (win:Verbose) | 0x80 (AutoLogger) |
| | (same session) | | | {6F556899-027A-45EC-A3F5-C58E7FB94FF5} | {6F556899-027A-45EC-A3F5-C58E7FB94FF5} | 5 | 0x2000 |
| 15 | LwtNetLog | Running | Trace | Microsoft-Windows-WLAN-AutoConfig | {9580D7DD-0379-4658-9870-D5BE7D52D6DE} | 4 (win:Informational) | 0x400 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-WinINet | {43D1A55C-76D6-4F7E-995C-64C711E5CAFE} | 4 (win:Informational) | 0x100 (WININET_KEYWORD_AOAC) |
| | (same session) | | | Microsoft-Windows-Networking-RealTimeCommunication | {1E39B4CE-D1E6-46CE-B65B-5AB05D6CC266} | 4 (win:Informational) | 0x1 (Aoac) |
| | (same session) | | | Microsoft-Windows-NDIS | {CDEAD503-17F5-4A3E-B7AE-DF8CC2902EB9} | 4 (win:Informational) | 0x4000 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-NlaSvc | {63B530F8-29C9-4880-A5B4-B8179096E7B8} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-wmbclass | {12D25187-6C0D-4783-AD3A-84CAA135ACFD} | 4 (win:Informational) | 0x20 |
| | (same session) | | | Microsoft-Windows-PushNotifications-Platform | {88CD9180-4491-4640-B571-E3BEE2527943} | 4 (win:Informational) | 0x405100 (wpnconn,wpnplat,wpnprv,wnptrans) |
| | (same session) | | | Microsoft-Windows-TCPIP | {2F07E2EE-15DB-40F1-90EF-9D7BA282188A} | 4 (win:Informational) | 0x2000 (ut:TcpipCsDiag) |
| | (same session) | | | Microsoft-Windows-Network-Connection-Broker | {3EB875EB-8F4A-4800-A00B-E484C97D7551} | 4 (win:Informational) | 0x1 (Aoac) |
| | (same session) | | | Microsoft-Windows-Immersive-Shell | {315A8872-923E-4EA2-9889-33CD4754BF64} | 4 (win:Informational) | 0x40 (LwNetDiag) |
| | (same session) | | | Microsoft-Windows-OneX | {AB0D8EF9-866D-4D39-B83F-453F3B8F6325} | 4 (win:Informational) | 0x100 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-VAN | {01578F96-C270-4602-ADE0-578D9C29FC0C} | 4 | 0x100 |
| | (same session) | | | Microsoft-Windows-DNS-Client | {1C95126E-7EEA-49A9-A3FE-A378B03DDB4D} | 4 (win:Informational) | 0x10000000 (ut:DnsAutoLogKeyword) |
| | (same session) | | | Microsoft-Windows-Wcmsvc | {67D07935-283A-4791-8F8D-FA9117F3E6F2} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-PDC | {A6BF0DEB-3659-40AD-9F81-E25AF62CE3C7} | 4 (win:Informational) | 0x80 (CsDiag) |
| | (same session) | | | Microsoft-Windows-NWiFi | {0BD3506A-9030-4F76-9B88-3E8FE1F7CFB6} | 4 (win:Informational) | 0x2000 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-NetworkProfile | {FBCFAC3F-8459-419F-8E48-1F0B49CDB85E} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-Ndu | {DF271536-4298-45E1-B0F2-E88F78619C5D} | 4 (win:Informational) | 0x10 (KeywordNduLwtPerMinuteInterfaceStats) |
| | (same session) | | | Microsoft-Windows-Dhcp-Client | {15A7A4F8-0072-4EAB-ABAD-F98A4D666AED} | 4 (win:Informational) | 0x1 (DHCP_AOAC) |
| | (same session) | | | Microsoft-Windows-WWAN-SVC-EVENTS | {3CB40AAA-1145-4FB8-B27B-7E30F0454316} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-NCSI | {314DE49F-CE63-4779-BA2B-D616F6963A88} | 4 (win:Informational) | 0x20 (LwtDiagnostic) |
| | (same session) | | | Microsoft-Windows-BrokerInfrastructure | {E6835967-E0D2-41FB-BCEC-58387404E25A} | 4 (win:Informational) | 0x4 (LowOverheadDiag) |
| | (same session) | | | Microsoft-Windows-DHCPv6-Client | {6A1F2B00-6A90-4C38-95A5-5CAB3B056778} | 4 (win:Informational) | 0x1 (DHCPV6_AOAC) |
| 16 | NetCore | Running | Trace | {ABB1FC61-49BA-4CC3-809F-7ABE1F8BA315} | {ABB1FC61-49BA-4CC3-809F-7ABE1F8BA315} | 5 | 0xffffffffffffffff |
| | (same session) | | | Network Profile Manager | {D9131565-E1DD-4C9E-A728-951999C2ADB5} | 5 | 0x7fffffff (Error,Warning,Informational,Verbose,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000) |
| | (same session) | | | {53439AD7-895A-47F3-8372-DB39C41B641D} | {53439AD7-895A-47F3-8372-DB39C41B641D} | 5 | 0xffffffffffffffff |
| | (same session) | | | {AFA03AD9-E63C-59D0-754C-F5A51B7FE33C} | {AFA03AD9-E63C-59D0-754C-F5A51B7FE33C} | 5 | 0xffffffffffffffff |
| | (same session) | | | {EA289C62-8C36-4904-9726-15ECD282AED5} | {EA289C62-8C36-4904-9726-15ECD282AED5} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-SruMon | {C8DBF506-E3D3-4822-930D-84C557EB6247} | 3 | 0xffffffffffffffff (KeywordSruMonDebugTrace,KeywordSruMonDebugSequenceTrace,KeywordSruMonDebugSequenceErrorTrace,KeywordSruMonDebugDBResetTrace,KeywordSruMonNWAggregationTrace,ms:ReservedKeyword44,ms:Telemetry,ms:Measures,ms:CriticalData,Microsoft-Windows-SruMon/Diagnostic,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Network Location Awareness Trace | {1AC55562-D4FF-4BC5-8EF3-A18E07C4668E} | 5 | 0x7fffffff (TM_LIST,TM_LOCK,TM_MEMORY,TM_REFOBJ,TM_HANDLE,TM_FSM,TM_TRIEMAP,TM_CACHE,TM_UNITTEST,TM_DLLMAIN,TM_ME,TM_STORE,TM_PMUX,TM_FUSER,TM_PLGWORKER,TM_PLGEXT,TM_PLGINT,TM_IPPC,TM_APPSRV,TM_NLAAPI,TM_PNP,TM_INTRANET,TM_INTERNET,TM_ARPND,TM_COMPCLNT,TM_ICSC,TM_NLAWPLG,TM_BWC,0x100000,0x20000000,0x40000000) |
| | (same session) | | | {0616F7DD-722A-4DF1-B87A-414FA870D8B7} | {0616F7DD-722A-4DF1-B87A-414FA870D8B7} | 5 | 0xffffffffffffffff |
| | (same session) | | | {988CE33B-DDE5-44EB-9816-EE156B443FF1} | {988CE33B-DDE5-44EB-9816-EE156B443FF1} | 5 | 0xffffffffffffffff |
| | (same session) | | | {60523747-6516-48B7-84B1-3264FA2CB359} | {60523747-6516-48B7-84B1-3264FA2CB359} | 5 | 0xffffffffffffffff |
| | (same session) | | | {1701C7DC-045C-45C0-8CD6-4D42E3BBF387} | {1701C7DC-045C-45C0-8CD6-4D42E3BBF387} | 5 | 0xffffffffffffffff |
| | (same session) | | | {EA893635-5AB7-562B-75A2-A22107D8058F} | {EA893635-5AB7-562B-75A2-A22107D8058F} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NetworkConnectivityStatus | {014DE49F-CE63-4779-BA2B-D616F6963A87} | 5 | 0x7fffffff (TM_NLAPROVIDER,TM_INTERFACEHOP,TM_MEDIA,TM_WEBPROBE,TM_SUPPORT,TM_LOCK,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000) |
| | (same session) | | | {41D92334-B49C-4938-85F1-3C22595DB157} | {41D92334-B49C-4938-85F1-3C22595DB157} | 5 | 0xffffffffffffffff |
| | (same session) | | | {2ACF2633-ED1B-41FD-A17E-9F98719CDB36} | {2ACF2633-ED1B-41FD-A17E-9F98719CDB36} | 5 | 0x7fffffff |
| | (same session) | | | {47FFA01C-6FC4-4205-BDEE-D629DFF06DB8} | {47FFA01C-6FC4-4205-BDEE-D629DFF06DB8} | 4 | 0xffffffffffffffff |
| | (same session) | | | {923C0FFD-7933-4B52-8A49-121ABF2DC357} | {923C0FFD-7933-4B52-8A49-121ABF2DC357} | 5 | 0xffffffffffffffff |
| 17 | NtfsLog | Running | Trace | {525BE239-F9A1-4080-A053-FCFE310AAE84} | {525BE239-F9A1-4080-A053-FCFE310AAE84} | 3 | 0x8000000 |
| | (same session) | | | Ntfs_NtfsLog | {B2FC00C4-2941-4D11-983B-B16E8AA4E25D} | 3 | 0xe001e000 |
| | (same session) | | | {AA381297-BCCB-4569-8E39-BBBB3B400893} | {AA381297-BCCB-4569-8E39-BBBB3B400893} | 5 | 0xf |
| 18 | PlatformLicenseManagerService | Running | Trace | {2820AA0B-9F15-46AB-AAE8-436AF247A848} | {2820AA0B-9F15-46AB-AAE8-436AF247A848} | 255 | 0xffffffffffffffff |
| 19 | RadioMgr | Running | Trace | {2DD11DE3-FDDE-4DA9-B57A-AF6585F74233} | {2DD11DE3-FDDE-4DA9-B57A-AF6585F74233} | 5 | 0x7fffffff |
| | (same session) | | | {1EE4093E-D437-4847-8312-ACFC2F05E6EC} | {1EE4093E-D437-4847-8312-ACFC2F05E6EC} | 5 | 0x7fffffff |
| 20 | ReFSLog | Running | Trace | RefsWppTrace | {740F3C34-57DF-4BAD-8EEA-72AC69AD5DF5} | 3 | 0x7 (FATAL,ERROR,WARNING) |
| 21 | UBPM | Running | Trace | Microsoft-Windows-IdleTriggerProvider | {9E03F75A-BCBE-428A-8F3C-D46F2A444935} | 255 | 0xffffffffffffffff (Keyword_IdleTriggerEvent,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | {2D7904D8-5C90-4209-BA6A-4C08F409934C} | {2D7904D8-5C90-4209-BA6A-4C08F409934C} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Feedback-Service-TriggerProvider | {E46EEAD8-0C54-4489-9898-8FA79D059E0E} | 255 | 0xffffffffffffffff (WerSvc,Microsoft-Windows-Feedback-Service-TriggerProvider,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-AppIDServiceTrigger | {D02A9C27-79B8-40D6-9B97-CF3F8B7B5D60} | 255 | 0xffffffffffffffff (AppIdTriggerKeyword,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-EndpointTriggerProvider | {92AAB24D-D9A9-4A60-9F94-201FED3E3E88} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NetworkProfileTriggerProvider | {FBCFAC3F-8460-419F-8E48-1F0B49CDB85E} | 255 | 0xffffffffffffffff (Keyword_ProfileChange,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | LsaSrv | {199FE037-2B82-40A9-82AC-E1D46C792B99} | 255 | 0x1 (WPDBusEnumStartTrigger) |
| | (same session) | | | Microsoft-Windows-GroupPolicyTriggerProvider | {BD2F4252-5E1E-49FC-9A30-F3978AD89EE2} | 255 | 0xffffffffffffffff (Keyword_MachinePolicyPresentEvent,Keyword_UserPolicyPresentEvent,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-WebdavClient-LookupServiceTrigger | {22B6D684-FA63-4578-87C9-EFFCBE6643C7} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Kernel-WSService-StartServiceTrigger | {3635D4B6-77E3-4375-8124-D545B7149337} | 255 | 0xffffff |
| | (same session) | | | {0621B9DF-3249-4559-9889-21F76B5C80F3} | {0621B9DF-3249-4559-9889-21F76B5C80F3} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Directory-Services-SAM-Utility | {BD8FEA17-5549-4B49-AA03-1981D16396A9} | 255 | 0xffffff (Keyword_SamDatabaseChangeEvent,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000) |
| | (same session) | | | Microsoft-Windows-Kernel-Licensing-StartServiceTrigger | {F5528ADA-BE5F-4F14-8AEF-A95DE7281161} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-BfeTriggerProvider | {54732EE5-61CA-4727-9DA1-10BE5A4F773D} | 255 | 0xffffffffffffffff (Keyword_FirewallPortOpenEvent,Keyword_FirewallPortCloseEvent,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-ApplicationExperience-LookupServiceTrigger | {18F4A5FD-FD3B-40A5-8FC2-E5D261C5D02E} | 255 | 0xffffff |
| | (same session) | | | Microsoft-Windows-Ntfs-UBPM | {8E6A5303-A4CE-498F-AFDB-E03A8A82B077} | 255 | 0xffffffffffffffff (System,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-Tm-Trigger | {CE20D1C3-A247-4C41-BCB8-3C7F52C8B805} | 255 | 0xffffffffffffffff |
| | (same session) | | | {5EF81E80-CA64-475B-B469-485DBC993FE2} | {5EF81E80-CA64-475B-B469-485DBC993FE2} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NetworkManagerTriggerProvider | {9B307223-4E4D-4BF5-9BE8-995CD8E7420B} | 255 | 0xffffffffffffffff (Keyword_FirstAddressArrivalEvent,Keyword_LastAddressRemovalEvent,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-PowerTrigger | {AA1F73E8-15FD-45D2-ABFD-E7F64F78EB11} | 255 | 0xffffffffffffffff (potrg:Trigger,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | {E1BDC95E-0F07-5469-8E64-061EA5BE6A0D} | {E1BDC95E-0F07-5469-8E64-061EA5BE6A0D} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-DomainJoinManagerTriggerProvider | {5B004607-1087-4F16-B10E-979685A8D131} | 255 | 0xffffffffffffffff (Keyword_DomainJoinEvent,Keyword_DomainUnjoinEvent,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-Smartcard-Trigger | {AEDD909F-41C6-401A-9E41-DFC33006AF5D} | 255 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-StartNameRes | {277C9237-51D8-5C1C-B089-F02C683E5BA7} | 255 | 0xffffffffffffffff (Keyword_StartNameRes,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | Microsoft-Windows-TriggerEmulatorProvider | {F230D19A-5D93-47D9-A83F-53829EDFB8DF} | 255 | 0xffffffffffffffff (Keyword_TriggerEmulatorEvent,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| 22 | WdiContextLog | Running | Trace | Microsoft-Windows-Kernel-PnP | {9C205A39-1250-487D-ABD7-E831C6290539} | 4 (win:Informational) | 0x48000 (DeviceStart,DeviceEject) |
| | (same session) | | | Microsoft-Windows-Kernel-WDI | {2FF3E6B7-CB90-4700-9621-443F389734ED} | 255 | 0x100000000 (context) |
| | (same session) | | | Microsoft-Windows-Wininit | {206F6DEA-D3C5-4D10-BC72-989F03C8B84B} | 4 (win:Informational) | 0x20000 (PerfDiagnostics) |
| | (same session) | | | Microsoft-Windows-Kernel-BootDiagnostics | {96AC7637-5950-4A30-B8F7-E07E8E5734C1} | 4 (win:Informational) | 0xffffffffffffffff (win:ResponseTime,Microsoft-Windows-Kernel-BootDiagnostics/Diagnostic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 4 (win:Informational) | 0x3 (po:Scenario,po:Simple) |
| | (same session) | | | Microsoft-Windows-Winlogon | {DBE9B383-7CF3-4331-91CC-A3CB16A3B538} | 4 (win:Informational) | 0x20000 (PerfDiagnostics) |
| | (same session) | | | Microsoft-Windows-Shell-Core | {30336ED4-E327-447C-9DE0-51B652C86108} | 4 (win:Informational) | 0x2000000 (WDI) |
| 23 | WiFiDriverIHVSession | Running | Trace | {E6FEA6FF-E9D6-4A73-8F35-35B426C5584B} | {E6FEA6FF-E9D6-4A73-8F35-35B426C5584B} | 3 | 0xffff |
| | (same session) | | | {3C83EFD6-AF5E-4D99-A04B-9F526A6D6412} | {3C83EFD6-AF5E-4D99-A04B-9F526A6D6412} | 3 | 0xffff |
| | (same session) | | | {2B5E730B-9A6C-492A-B8DB-0E3B1B0EC064} | {2B5E730B-9A6C-492A-B8DB-0E3B1B0EC064} | 3 | 0xffff |
| | (same session) | | | {64B45C89-E5A7-4AC5-ACD4-0C638584BFD6} | {64B45C89-E5A7-4AC5-ACD4-0C638584BFD6} | 3 | 0xffff |
| | (same session) | | | {DFC96C3D-045C-4C09-8670-00782F09CDD9} | {DFC96C3D-045C-4C09-8670-00782F09CDD9} | 3 | 0xffff |
| | (same session) | | | {460722B7-0C89-48D1-997D-DC352D990BCB} | {460722B7-0C89-48D1-997D-DC352D990BCB} | 3 | 0xffff |
| | (same session) | | | {13F911C5-F20B-44B7-91D1-3B4A926EC3EE} | {13F911C5-F20B-44B7-91D1-3B4A926EC3EE} | 3 | 0xffff |
| | (same session) | | | {A9ED464B-4A32-4585-A27C-CB5ED464EC29} | {A9ED464B-4A32-4585-A27C-CB5ED464EC29} | 3 | 0xffff |
| | (same session) | | | {7A6E6362-F70A-456A-B765-ECB98E5C63C7} | {7A6E6362-F70A-456A-B765-ECB98E5C63C7} | 3 | 0xffff |
| | (same session) | | | {6B71976C-97EF-4946-861A-B00994DE0939} | {6B71976C-97EF-4946-861A-B00994DE0939} | 3 | 0xffff |
| | (same session) | | | {939365A8-3771-4791-A0CE-D542EAC1B2EA} | {939365A8-3771-4791-A0CE-D542EAC1B2EA} | 3 | 0xffff |
| | (same session) | | | {4E6E67D4-B87A-4654-818F-DE5C7CA11A04} | {4E6E67D4-B87A-4654-818F-DE5C7CA11A04} | 3 | 0xffff |
| | (same session) | | | {030049D6-0C86-47AA-91A7-4E1DD52CF571} | {030049D6-0C86-47AA-91A7-4E1DD52CF571} | 3 | 0xffff |
| | (same session) | | | {0FACA5CB-6060-457E-B228-D12F0E4D280A} | {0FACA5CB-6060-457E-B228-D12F0E4D280A} | 3 | 0xffff |
| | (same session) | | | {19A34C92-CB6D-46BC-AE0E-9983C966BE86} | {19A34C92-CB6D-46BC-AE0E-9983C966BE86} | 3 | 0x1 |
| | (same session) | | | {E05B9662-F9E7-4338-89A5-C54815C82791} | {E05B9662-F9E7-4338-89A5-C54815C82791} | 3 | 0xffff |
| | (same session) | | | {794E231D-349E-4CD0-AAD5-D067B01C7F07} | {794E231D-349E-4CD0-AAD5-D067B01C7F07} | 3 | 0xffff |
| | (same session) | | | {71BC4141-CF9B-4B85-815B-7891424F9DE8} | {71BC4141-CF9B-4B85-815B-7891424F9DE8} | 3 | 0xffff |
| | (same session) | | | {3845FDE5-2F2B-43AA-B78B-742B6364A2EC} | {3845FDE5-2F2B-43AA-B78B-742B6364A2EC} | 3 | 0xffff |
| | (same session) | | | {DE877B6F-712B-42A6-A06D-F10BF9B8BB8C} | {DE877B6F-712B-42A6-A06D-F10BF9B8BB8C} | 3 | 0xffff |
| | (same session) | | | {FF730A61-F14F-4F4A-9FEF-D5222F169737} | {FF730A61-F14F-4F4A-9FEF-D5222F169737} | 3 | 0xffff |
| | (same session) | | | {B24C5278-100A-49E0-9133-D0987DA71DE3} | {B24C5278-100A-49E0-9133-D0987DA71DE3} | 3 | 0x1fff |
| | (same session) | | | {4D9C3E2F-5ED3-4DE7-83D1-FC2061AC7D01} | {4D9C3E2F-5ED3-4DE7-83D1-FC2061AC7D01} | 3 | 0xffff |
| | (same session) | | | {E7AD1A85-B112-418C-8BC5-D75B3D6C4330} | {E7AD1A85-B112-418C-8BC5-D75B3D6C4330} | 3 | 0xffff |
| | (same session) | | | {91270A90-13CC-45C3-8D64-108876E7302C} | {91270A90-13CC-45C3-8D64-108876E7302C} | 3 | 0xffff |
| | (same session) | | | {7D55FE6F-EAC4-49DA-8F47-CC7B4EF3F172} | {7D55FE6F-EAC4-49DA-8F47-CC7B4EF3F172} | 3 | 0xffff |
| | (same session) | | | {B1C6A36E-49F8-480F-9C41-ABA3E6CF7635} | {B1C6A36E-49F8-480F-9C41-ABA3E6CF7635} | 3 | 0xffff |
| | (same session) | | | {6AE0AA38-F827-46C0-8C4C-A32ABF4C175D} | {6AE0AA38-F827-46C0-8C4C-A32ABF4C175D} | 3 | 0xffff |
| | (same session) | | | {45A06657-5750-47CE-A2AB-D9EFC89C7932} | {45A06657-5750-47CE-A2AB-D9EFC89C7932} | 3 | 0xffff |
| | (same session) | | | {3C94F476-91B0-4F22-8687-925C2DA5FB49} | {3C94F476-91B0-4F22-8687-925C2DA5FB49} | 3 | 0xffff |
| | (same session) | | | {EC3F4BF1-E2E6-4EBB-937F-ABB22A7568CB} | {EC3F4BF1-E2E6-4EBB-937F-ABB22A7568CB} | 3 | 0xffff |
| | (same session) | | | {E14EA266-FA36-415A-83ED-7482BC8D8EC7} | {E14EA266-FA36-415A-83ED-7482BC8D8EC7} | 3 | 0xffff |
| | (same session) | | | {3540DA01-6900-4A5B-A384-6A004DE4C5B4} | {3540DA01-6900-4A5B-A384-6A004DE4C5B4} | 3 | 0xffff |
| | (same session) | | | {FA2456C4-85C1-487B-92E8-461567A70D57} | {FA2456C4-85C1-487B-92E8-461567A70D57} | 3 | 0xffff |
| | (same session) | | | {DCAC780D-2DB2-43FD-95EF-F2F01B250530} | {DCAC780D-2DB2-43FD-95EF-F2F01B250530} | 3 | 0xffff |
| | (same session) | | | {411C4950-F958-4068-BABD-A197472DD6F0} | {411C4950-F958-4068-BABD-A197472DD6F0} | 3 | 0xffff |
| | (same session) | | | {ECC34691-A263-43AF-8863-CBD383025D11} | {ECC34691-A263-43AF-8863-CBD383025D11} | 3 | 0xffff |
| | (same session) | | | {D18B1F60-D9C4-4E0B-813F-781FDCFF04E6} | {D18B1F60-D9C4-4E0B-813F-781FDCFF04E6} | 3 | 0xffff |
| | (same session) | | | {61AEF8A0-878B-46CA-87F6-64E7D58A2A95} | {61AEF8A0-878B-46CA-87F6-64E7D58A2A95} | 3 | 0xffff |
| | (same session) | | | {04835337-59F0-4ED5-B552-8DBD0E528FD9} | {04835337-59F0-4ED5-B552-8DBD0E528FD9} | 3 | 0xffff |
| | (same session) | | | {FB2CF4C2-1FC9-4D49-901A-60B426C4A7A6} | {FB2CF4C2-1FC9-4D49-901A-60B426C4A7A6} | 3 | 0xffff |
| | (same session) | | | {431BACD7-33F3-410E-B6DD-54FE6C6AB4C9} | {431BACD7-33F3-410E-B6DD-54FE6C6AB4C9} | 3 | 0xffff |
| | (same session) | | | {67DD83E2-051D-4D07-A6A0-0AF726C02163} | {67DD83E2-051D-4D07-A6A0-0AF726C02163} | 3 | 0xffff |
| 24 | WiFiSession | Running | Trace | {9CC9BEB7-9D24-47C7-8F9D-CCC9DCAC29EB} | {9CC9BEB7-9D24-47C7-8F9D-CCC9DCAC29EB} | 4 | 0x0 |
| | (same session) | | | {1E2FC8AC-8D70-471B-89E9-FC2015ACF49F} | {1E2FC8AC-8D70-471B-89E9-FC2015ACF49F} | 4 | 0xffffffffffffffff |
| | (same session) | | | WLAN Diagnostics Trace | {637A0F36-DFF5-4B2F-83DD-B106C1C725E2} | 3 | 0x800 |
| | (same session) | | | Microsoft-Windows-WLAN-AutoConfig | {9580D7DD-0379-4658-9870-D5BE7D52D6DE} | 5 | 0xffffffffffffffff (IntfContext,IntfMgr,State,Session,API,MSM,MSMSEC,SOFTAP,MSAM,WlanConnect,LwtDiagnostic,ut:SendPath,ut:ReceivePath,ut:L3ConnectPath,ut:L2ConnectPath,ut:ClosePath,ut:Authentication,ut:Configuration,ut:Global,ut:Dropped,ut:PiiPresent,ut:Packet,ut:Address,ut:StdTemplateHint,ut:StateTransition,ut:Scan,win:ResponseTime,Microsoft-Windows-WLAN-AutoConfig/Operational,System,Microsoft-Windows-WLAN-Autoconfig/Diagnostic,Microsoft-Windows-WLAN-AutoConfig/WiFiAwareDiagnostic,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| | (same session) | | | {9B322459-4AD9-4F81-8EEA-DC77CDD18CA6} | {9B322459-4AD9-4F81-8EEA-DC77CDD18CA6} | 255 | 0xffffffffffffffff |
| | (same session) | | | {681E3481-7510-4053-8C87-A6305EAFC4FA} | {681E3481-7510-4053-8C87-A6305EAFC4FA} | 4 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Mobile-Broadband-Experience-Api-Internal | {2AABD03B-F48B-419A-B4CE-7A14403F4A46} | 4 (win:Informational) | 0xffffffffffffffff (Microsoft-Windows-Mobile-Broadband-Experience-Api-Internal/Analytic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {1193FF07-26A3-4ECA-9384-12CCF39CAE03} | {1193FF07-26A3-4ECA-9384-12CCF39CAE03} | 255 | 0xffffffffffffffff |
| | (same session) | | | {4D946A46-275B-4C9D-B835-0B2160559256} | {4D946A46-275B-4C9D-B835-0B2160559256} | 4 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-EapMethods-Sim | {3D42A67D-9CE8-4284-B755-2550672B0CE0} | 5 | 0xffffffffffffffff (Microsoft-Windows-EapMethods-Sim/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {AB9EBCE4-FE7F-4DAB-ACE8-B28AF18EC32D} | {AB9EBCE4-FE7F-4DAB-ACE8-B28AF18EC32D} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-wmbclass | {12D25187-6C0D-4783-AD3A-84CAA135ACFD} | 4 (win:Informational) | 0xffffffffffffffff (Microsoft-Windows-wmbclass/Trace,Microsoft-Windows-wmbclass/Analytic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | {F95606B1-A16F-5FB7-35C0-912363FDEA4E} | {F95606B1-A16F-5FB7-35C0-912363FDEA4E} | 5 | 0xffffffffffffffff |
| | (same session) | | | {9B694F87-000E-4BE6-91AC-FE2E50D61A6F} | {9B694F87-000E-4BE6-91AC-FE2E50D61A6F} | 4 | 0xffffffffffffffff |
| | (same session) | | | {914598A6-28F0-42AC-BF3D-A29C6047A739} | {914598A6-28F0-42AC-BF3D-A29C6047A739} | 4 | 0x0 |
| | (same session) | | | {C7491FE4-66F4-4421-9954-B55F03DB3186} | {C7491FE4-66F4-4421-9954-B55F03DB3186} | 4 | 0x0 |
| | (same session) | | | {37C5111A-2307-4D02-A63B-E019F19F3252} | {37C5111A-2307-4D02-A63B-E019F19F3252} | 4 | 0xffffffffffffffff |
| | (same session) | | | {24B4F621-1022-48ED-8B93-23FA02191D83} | {24B4F621-1022-48ED-8B93-23FA02191D83} | 5 | 0xffffffffffffffff |
| | (same session) | | | {5B23F342-8421-42EF-87EB-3B686F5A1B2A} | {5B23F342-8421-42EF-87EB-3B686F5A1B2A} | 3 | 0x7fffffff |
| | (same session) | | | {D9035584-B054-41C3-B8A5-B137E5576E56} | {D9035584-B054-41C3-B8A5-B137E5576E56} | 3 | 0xffffffffffffffff |
| | (same session) | | | Windows Connect Now | {C100BECE-D33A-4A4B-BF23-BBEF4663D017} | 4 (Information) | 0xffffffffffffffff (TR_DEFAULT,TR_SM,TR_BUF,TR_TLV,TR_CACHE,TR_DLL,TR_RPC,TR_POLICY,TR_PROTO,TR_CRYPTO,TR_WSD,TR_EAP,TR_TRANS,TR_WQ,TR_UTIL,TR_COM,TR_FD,TR_WIZ,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000,0x8000000000000000) |
| | (same session) | | | {C02EDC8D-D627-46C9-ABD9-C8B78F88C223} | {C02EDC8D-D627-46C9-ABD9-C8B78F88C223} | 4 | 0x0 |
| | (same session) | | | {56DD9C57-06CC-48BA-B123-876A6495BA13} | {56DD9C57-06CC-48BA-B123-876A6495BA13} | 4 | 0x0 |
| | (same session) | | | Microsoft-Windows-Mobile-Broadband-Experience-Api | {2E2BBB16-0C36-4B9B-A567-40924A199FD5} | 4 | 0xffffffffffffffff (Microsoft-Windows-Mobile-Broadband-Experience-Api/Analytic,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {4350A0AB-323B-4392-820E-3EFC429C6F67} | {4350A0AB-323B-4392-820E-3EFC429C6F67} | 5 | 0xffffffffffffffff |
| | (same session) | | | {ABE47285-C002-46D1-95E4-C4AEC3C78F50} | {ABE47285-C002-46D1-95E4-C4AEC3C78F50} | 4 | 0xffffffffffffffff |
| | (same session) | | | {91C94360-27F0-4B84-A116-7BDC205EF4E0} | {91C94360-27F0-4B84-A116-7BDC205EF4E0} | 4 | 0xffffffffffffffff |
| | (same session) | | | {3496B396-5C43-45E7-B38E-D509B79AE721} | {3496B396-5C43-45E7-B38E-D509B79AE721} | 4 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-EapMethods-RasChap | {58980F4B-BD39-4A3E-B344-492ED2254A4E} | 5 | 0xffffffffffffffff (Microsoft-Windows-EapMethods-RasChap/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {90BBBABB-255B-4FE3-A06F-685A15E93A4C} | {90BBBABB-255B-4FE3-A06F-685A15E93A4C} | 5 | 0xffffffffffffffff |
| | (same session) | | | {A5CAEB9D-0457-5EC6-9FB0-EBC4436AE297} | {A5CAEB9D-0457-5EC6-9FB0-EBC4436AE297} | 4 | 0xffffffffffffffff |
| | (same session) | | | {A2E2E7CD-0AEC-4CA3-B807-2E138FC29C71} | {A2E2E7CD-0AEC-4CA3-B807-2E138FC29C71} | 5 | 0x7fffffff |
| | (same session) | | | {5A8A94F3-249F-49F8-86D1-E6527C80622B} | {5A8A94F3-249F-49F8-86D1-E6527C80622B} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-OneX | {AB0D8EF9-866D-4D39-B83F-453F3B8F6325} | 5 | 0xffffffffffffffff (API,EAP,EAPPacket,OneXUI,Profile,Semantic,Supplicant,User,LwtDiagnostic,ut:SendPath,ut:ReceivePath,ut:L3ConnectPath,ut:L2ConnectPath,ut:ClosePath,ut:Authentication,ut:Configuration,ut:Global,ut:Dropped,ut:PiiPresent,ut:Packet,ut:Address,ut:StdTemplateHint,ut:StateTransition,win:ResponseTime,Microsoft-Windows-OneX/Diagnostic,Microsoft-Windows-OneX/Operational,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | Microsoft-Windows-Wmbclass-Opn | {A42FE227-A7BF-4483-A502-6BCDA428CD96} | 4 (win:Informational) | 0xffffffffffffffff |
| | (same session) | | | {802EC45B-1E99-4B83-9920-87C98277BA9D} | {802EC45B-1E99-4B83-9920-87C98277BA9D} | 4 | 0xffffffffffffffff |
| | (same session) | | | {21BA7B61-05F8-41F1-9048-C09493DCFE38} | {21BA7B61-05F8-41F1-9048-C09493DCFE38} | 4 | 0x7fffffff |
| | (same session) | | | {D28262A1-8066-492D-BCE8-635DA75368B7} | {D28262A1-8066-492D-BCE8-635DA75368B7} | 5 | 0xffffffffffffffff |
| | (same session) | | | {819CF413-40EA-5E76-0BC1-B5F26EBF7075} | {819CF413-40EA-5E76-0BC1-B5F26EBF7075} | 5 | 0xffffffffffffffff |
| | (same session) | | | {814182FF-58F7-11E1-853C-78E7D1CA7337} | {814182FF-58F7-11E1-853C-78E7D1CA7337} | 4 | 0xffffffffffffffff |
| | (same session) | | | {15EC9C36-AAA2-493F-898B-D8B401D4B7F4} | {15EC9C36-AAA2-493F-898B-D8B401D4B7F4} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-CoreSystem-SmsRouter | {A9C11050-9E93-4FA4-8FE0-7C4750A345B2} | 4 (win:Informational) | 0xffffffffffffffff (Error,Performance,Information,Trace,win:ResponseTime,Microsoft-Windows-CoreSystem-SmsRouter-Events/Operational,Microsoft-Windows-CoreSystem-SmsRouter-Events/Debug,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | {AE164EDE-2246-5B24-C145-29C484F7362A} | {AE164EDE-2246-5B24-C145-29C484F7362A} | 5 | 0xffffffffffffffff |
| | (same session) | | | {7D7180B3-A452-4FFF-8D1F-7B32B248AB70} | {7D7180B3-A452-4FFF-8D1F-7B32B248AB70} | 4 | 0xffffffffffffffff |
| | (same session) | | | {F3D10D5A-8291-433D-9275-CDD0067A0022} | {F3D10D5A-8291-433D-9275-CDD0067A0022} | 3 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NWiFi | {0BD3506A-9030-4F76-9B88-3E8FE1F7CFB6} | 5 | 0xffffffffffffffff (Init,Ioctls,RSNA,AuthUpcall,IODisp,NDISReq,TKIPSec,Reset,AssocMgr,LWF,SOFTAP,PowerMgmt,SleepResume,LwtDiagnostic,DisconnectedStandby,ut:SendPath,ut:ReceivePath,ut:L3ConnectPath,ut:L2ConnectPath,ut:ClosePath,ut:Authentication,ut:Configuration,ut:Global,ut:Dropped,ut:PiiPresent,ut:Packet,ut:Address,ut:StdTemplateHint,ut:StateTransition,win:ResponseTime,Microsoft-Windows-NWiFi/Diagnostic,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {E6DEC100-4E0F-4927-92BE-E69D7C15C821} | {E6DEC100-4E0F-4927-92BE-E69D7C15C821} | 5 | 0x1f |
| | (same session) | | | {745976BE-5E09-5C76-EABD-76C93C9212D2} | {745976BE-5E09-5C76-EABD-76C93C9212D2} | 5 | 0xffffffffffffffff |
| | (same session) | | | {0EC00DBB-7B5F-5B8D-C1FF-641FC48E8729} | {0EC00DBB-7B5F-5B8D-C1FF-641FC48E8729} | 4 | 0xffffffffffffffff |
| | (same session) | | | {047FB417-39E6-4B79-A52C-C436B60011AD} | {047FB417-39E6-4B79-A52C-C436B60011AD} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-WiFiNetworkManager | {E5C16D49-2464-4382-BB20-97A4B5465DB9} | 4 (win:Informational) | 0xffffffffffffffff (ScnEvt,PwrEvt,SvcEvt,NtfEvt,ConEvt,PrfEvt,Microsoft-WindowsPhone-Connectivity-WiFiConnSvc-Channel,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {3A07E1BA-3A6B-49BF-8056-C105B54DD7FB} | {3A07E1BA-3A6B-49BF-8056-C105B54DD7FB} | 4 | 0xffffffffffffffff |
| | (same session) | | | {E0D3CE46-1E48-42AA-A5E3-D0F18EC9A48B} | {E0D3CE46-1E48-42AA-A5E3-D0F18EC9A48B} | 4 | 0xffffffffffffffff |
| | (same session) | | | {B8794785-F7E3-4C2D-A33D-7B0BA0D30E18} | {B8794785-F7E3-4C2D-A33D-7B0BA0D30E18} | 4 | 0xffffffffffffffff |
| | (same session) | | | {5CA18737-22AC-4050-85BC-B8DBB9F7D986} | {5CA18737-22AC-4050-85BC-B8DBB9F7D986} | 4 | 0xff |
| | (same session) | | | {ACCFD0DA-D325-5532-2F78-D52F7851D177} | {ACCFD0DA-D325-5532-2F78-D52F7851D177} | 4 | 0xffffffffffffffff |
| | (same session) | | | {0011695F-3D5C-5F4D-6812-370F805290EB} | {0011695F-3D5C-5F4D-6812-370F805290EB} | 3 | 0xffffffffffffffff |
| | (same session) | | | {111FFC99-3987-4BF8-8398-61853120CB3D} | {111FFC99-3987-4BF8-8398-61853120CB3D} | 5 | 0xffffffffffffffff |
| | (same session) | | | {6E7D386C-24D2-4489-8251-E612D16698CF} | {6E7D386C-24D2-4489-8251-E612D16698CF} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-WWAN-SVC-EVENTS | {3CB40AAA-1145-4FB8-B27B-7E30F0454316} | 4 (win:Informational) | 0xffffffffffffffff (LwtDiagnostic,MbaeUpdater,WwanOid,InterfaceEnum,WwanUICC,ContextLifeCycle,ProfileManagement,ut:L2ConnectPath,ut:ClosePath,ut:Configuration,ut:StateTransition,HighLevelTriage,WilFallbackError,win:ResponseTime,Microsoft-Windows-WWAN-SVC-Events/Diagnostic,Microsoft-Windows-WWAN-SVC-Events/Operational,0x1,0x2,0x4,0x8,0x10,0x80,0x200,0x400,0x800,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x2000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | Microsoft-Windows-EapHost | {6EB8DB94-FE96-443F-A366-5FE0CEE7FB1C} | 5 | 0xffffffffffffffff (Reg,COM,Application,Microsoft-Windows-EapHost/Operational,Microsoft-Windows-EapHost/Analytic,Microsoft-Windows-EapHost/Debug,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| | (same session) | | | {EA893635-5AB7-562B-75A2-A22107D8058F} | {EA893635-5AB7-562B-75A2-A22107D8058F} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-NCSI | {314DE49F-CE63-4779-BA2B-D616F6963A88} | 4 (win:Informational) | 0xffffffffffffffff (LwtDiagnostic,ut:SendPath,ut:ReceivePath,ut:L3ConnectPath,ut:L2ConnectPath,ut:ClosePath,ut:Authentication,ut:Configuration,ut:Global,ut:Dropped,ut:PiiPresent,ut:Packet,ut:Address,ut:StdTemplateHint,ut:StateTransition,win:ResponseTime,Microsoft-Windows-NCSI/Analytic,Microsoft-Windows-NCSI/Operational,0x1,0x2,0x4,0x8,0x10,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000) |
| | (same session) | | | {3E7D64A0-6123-5772-93F1-48FBE195A162} | {3E7D64A0-6123-5772-93F1-48FBE195A162} | 5 | 0xffffffffffffffff |
| | (same session) | | | {0B9B891E-FF74-49AC-A582-4C58BDF12D8B} | {0B9B891E-FF74-49AC-A582-4C58BDF12D8B} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-EapMethods-RasTls | {9CC0413E-5717-4AF5-82EB-6103D8707B45} | 5 | 0xffffffffffffffff (Microsoft-Windows-EapMethods-RasTls/Operational,0x1,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000,0x2000000000000000,0x4000000000000000) |
| | (same session) | | | {6BE684E4-194C-43B0-B9B8-8269646DE989} | {6BE684E4-194C-43B0-B9B8-8269646DE989} | 4 | 0xffffffffffffffff |
| | (same session) | | | {BADD4729-E1EC-47B5-B5AB-898C06D32475} | {BADD4729-E1EC-47B5-B5AB-898C06D32475} | 5 | 0xffffffffffffffff |
| | (same session) | | | {67E980DA-DA81-4C95-9E3C-4BCDF313DB7E} | {67E980DA-DA81-4C95-9E3C-4BCDF313DB7E} | 5 | 0xffffffffffffffff |
| | (same session) | | | {F4190F32-F96E-479C-A45D-D485CFFE42E6} | {F4190F32-F96E-479C-A45D-D485CFFE42E6} | 5 | 0xffffffffffffffff |
| | (same session) | | | {949D7457-6151-4FA0-9E46-D82A6F9927CF} | {949D7457-6151-4FA0-9E46-D82A6F9927CF} | 4 | 0xffffffffffffffff |
| | (same session) | | | {5A5D74F5-4A16-4F3D-93A7-AD82C75DE04F} | {5A5D74F5-4A16-4F3D-93A7-AD82C75DE04F} | 4 | 0xffffffffffffffff |
| | (same session) | | | {612AA4D1-4C02-424C-AC7E-EE5307277AC8} | {612AA4D1-4C02-424C-AC7E-EE5307277AC8} | 4 | 0xffffffffffffffff |
| | (same session) | | | {FF7D986F-DF89-5EC7-3FA5-CAB4600D9491} | {FF7D986F-DF89-5EC7-3FA5-CAB4600D9491} | 5 | 0xffffffffffffffff |
| | (same session) | | | {2D0CC56C-874F-422C-B25F-246F286A24BA} | {2D0CC56C-874F-422C-B25F-246F286A24BA} | 255 | 0xffffffffffffffff |
| | (same session) | | | {5A454DB4-0839-4EE5-8157-1E54F6EEF842} | {5A454DB4-0839-4EE5-8157-1E54F6EEF842} | 4 | 0xffffffffffffffff |
| | (same session) | | | {47FFA01C-6FC4-4205-BDEE-D629DFF06DB8} | {47FFA01C-6FC4-4205-BDEE-D629DFF06DB8} | 4 | 0xffffffffffffffff |
| | (same session) | | | {1FC7FC44-07D5-59F7-8A3E-FC1EE708AA8E} | {1FC7FC44-07D5-59F7-8A3E-FC1EE708AA8E} | 4 | 0xffffffffffffffff |
| 25 | SleepStudyTraceSession | Running | Trace | Microsoft-Windows-SleepStudy | {D37687E7-8BF0-4D11-B589-A7ABE080756A} | 4 (win:Informational) | 0x1 (sleepstudy) |
| | (same session) | | | Microsoft-Windows-UserModePowerService | {CE8DEE0B-D539-4000-B0F8-77BED049C590} | 4 (win:Informational) | 0x40 (KwSleepStudy) |
| | (same session) | | | Microsoft-Windows-PDC | {A6BF0DEB-3659-40AD-9F81-E25AF62CE3C7} | 4 (win:Informational) | 0x200 (sleepstudy) |
| | (same session) | | | Microsoft-Windows-Kernel-Processor-Power | {0F67E49F-FE51-4E9F-B490-6F2948CC6027} | 4 (win:Informational) | 0x10 (SleepStudy) |
| 26 | CldFltLog | Running | Trace | {D8DE3FAF-8A2E-4A80-AEDB-C86C7CC02A73} | {D8DE3FAF-8A2E-4A80-AEDB-C86C7CC02A73} | 2 | 0x11f |
| 27 | Windows-Compat-Inventory-InstallMon | Running | Trace | Microsoft-Windows-Kernel-Registry | {70EB4F03-C1DE-4F73-A051-33D13D5413BD} | 4 (win:Informational) | 0x5000 (CreateKey,DeleteKey) |
| | (same session) | | | Microsoft-Windows-Kernel-Process | {22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716} | 4 (win:Informational) | 0x10 (WINEVENT_KEYWORD_PROCESS) |
| | (same session) | | | Microsoft-Windows-Kernel-File | {EDD08927-9CC4-4E65-B970-C2560FB5C289} | 4 (win:Informational) | 0xc10 (KERNEL_FILE_KEYWORD_FILENAME,KERNEL_FILE_KEYWORD_DELETE_PATH,KERNEL_FILE_KEYWORD_RENAME_SETLINK_PATH) |
| 28 | PMService | Running | Trace | NOT EMITTED (no Provider section in the elevated detail output) | - | - | - |
| 29 | intel.collector.lbr | Running | Trace | Microsoft-Windows-Kernel-Power | {331C3B3A-2005-44C2-AC5E-77220C37D6B4} | 5 | 0xffffffffffffffff (po:Scenario,po:Simple,po:Diagnostic,po:Performance,po:Idle,po:Thermal,po:PerfTrackContext,po:PowerSetting,po:RuntimeFx,po:SleepStudy,po:DiagnosticLight,po:PerformanceLight,po:SleepDiagnostic,po:WdiDiagnostic,po:TimerResolution,po:PowerAggregator,po:WakeDiagnostics,ms:ReservedKeyword44,ms:Telemetry,ms:Measures,ms:CriticalData,win:ResponseTime,win:SQM,System,Microsoft-Windows-Kernel-Power/Diagnostic,Microsoft-Windows-Kernel-Power/Thermal-Diagnostic,Microsoft-Windows-Kernel-Power/Thermal-Operational,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x100000000,0x200000000,0x400000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x20000000000,0x40000000000,0x80000000000,0x2000000000000,0x4000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000) |
| 30 | NVIDIA-NVTOPPS-NOCAT | Running | Trace | {10DE00F0-50FE-4D0E-A83D-BAE3F58C94AA} | {10DE00F0-50FE-4D0E-A83D-BAE3F58C94AA} | 5 | 0x60000 |
| 31 | NVIDIA-NVTOPPS-FILTER | Running | Trace | {10DE00F0-50FE-4D0E-A83D-BAE3F58C94AA} | {10DE00F0-50FE-4D0E-A83D-BAE3F58C94AA} | 5 | 0x2000 |
| 32 | NVIDIA-NVTOPPS-NOCAT-SDK | Running | Trace | {B669FF83-9C30-41A7-A5E8-1A1283CB0367} | {B669FF83-9C30-41A7-A5E8-1A1283CB0367} | 5 | 0x80000 |
| 33 | pm2_igs | Running | Trace | {ECAA4712-4644-442F-B94C-A32F6CF8A499} | {ECAA4712-4644-442F-B94C-A32F6CF8A499} | 4 | 0x21 |
| | (same session) | | | Microsoft-Windows-D3D9 | {783ACA0A-790E-4D7F-8451-AA850511C6B9} | 255 | 0x8000000000000002 (Events,Microsoft-Windows-Direct3D9/Analytic) |
| | (same session) | | | Microsoft-Windows-Kernel-Process | {22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716} | 4 (win:Informational) | 0x8000000000000010 (WINEVENT_KEYWORD_PROCESS,Microsoft-Windows-Kernel-Process/Analytic) |
| | (same session) | | | Microsoft-Windows-DxgKrnl | {802EC45A-1E99-4B83-9920-87C98277BA9D} | 4 (win:Informational) | 0x8000841 (Base,Resource,LongHaul,Present) |
| | (same session) | | | Microsoft-Windows-Dwm-Core | {9E9BBA3C-2E38-40CB-99F4-9E8281425164} | 5 (win:Verbose) | 0x8000000000000081 (Composition,Scheduling,Microsoft-Windows-Dwm-Core/Diagnostic) |
| | (same session) | | | {8C9DD1AD-E6E5-4B07-B455-684A9D879900} | {8C9DD1AD-E6E5-4B07-B455-684A9D879900} | 5 | 0xffffffffffffffff |
| | (same session) | | | {AE4F8626-8265-40D1-A70B-11B64240E8E9} | {AE4F8626-8265-40D1-A70B-11B64240E8E9} | 4 | 0x1000000000000000 |
| | (same session) | | | {65CD4C8A-0848-4583-92A0-31C0FBAF00C0} | {65CD4C8A-0848-4583-92A0-31C0FBAF00C0} | 4 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-DXGI | {CA11C036-0102-4A2D-A6AD-F03CFED5D3C9} | 255 | 0x8000000000000002 (Events,Microsoft-Windows-DXGI/Analytic) |
| | (same session) | | | {0D216F06-82A6-4D49-BC4F-8F38AE56EFAB} | {0D216F06-82A6-4D49-BC4F-8F38AE56EFAB} | 5 | 0xffffffffffffffff |
| | (same session) | | | Microsoft-Windows-Win32k | {8C416C79-D49B-4F01-A467-E56D3AA8234C} | 4 (win:Informational) | 0x8400000440c01000 (Updates,MessagePump,MessagePumpInternalAndInput,ComponentHosting,Visualization,Microsoft-Windows-Win32k/Tracing,Microsoft-Windows-Win32k/Messages) |
| 34 | ScreenOnPowerStudyTraceSession | Running | Trace | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | 5 | 0x200 |
| | (same session) | | | {AE5C851E-B4B0-4F47-9D6A-2B2F02E39A5A} | {AE5C851E-B4B0-4F47-9D6A-2B2F02E39A5A} | 4 | 0x200 |
| | (same session) | | | {44E18DB2-6CFD-4A07-8FE7-6073794C531A} | {44E18DB2-6CFD-4A07-8FE7-6073794C531A} | 5 | 0x200 |
| | (same session) | | | {6E7C0F27-9CCE-4D40-BE33-5D2A6E8AC1D7} | {6E7C0F27-9CCE-4D40-BE33-5D2A6E8AC1D7} | 4 | 0x200 |
| 35 | CAPISession | Running | Trace | {FD841C8C-1FCA-4E79-AB50-2E06220F11D2} | {FD841C8C-1FCA-4E79-AB50-2E06220F11D2} | 5 | 0xffffffffffffffff |
| 36 | SHS-12162026-074721-7-1ff | Running | Trace | {DC7C4FA6-01EF-4A88-BAB5-8D9FFDD7ACCC} | {DC7C4FA6-01EF-4A88-BAB5-8D9FFDD7ACCC} | 0 | 0x7 |
| | (same session) | | | {1989B8B1-E55B-4542-A4E2-327DC1F560F6} | {1989B8B1-E55B-4542-A4E2-327DC1F560F6} | 0 | 0x7 |
| | (same session) | | | {4DBA7E44-DA4B-496A-9777-BE4ECD6D60B4} | {4DBA7E44-DA4B-496A-9777-BE4ECD6D60B4} | 0 | 0x7 |
| | (same session) | | | {1B0AC240-CBB8-4D55-8539-9230A44081A5} | {1B0AC240-CBB8-4D55-8539-9230A44081A5} | 0 | 0x7 |
| | (same session) | | | {895F1F43-13E1-40CA-80CC-F31C3D368D4F} | {895F1F43-13E1-40CA-80CC-F31C3D368D4F} | 255 | 0x7 |
| | (same session) | | | {C0011577-86D0-41DB-BB2A-5108F58B0712} | {C0011577-86D0-41DB-BB2A-5108F58B0712} | 0 | 0x7 |
| | (same session) | | | {EFD43CF4-4462-4E94-BFAC-0F1D8546D2E4} | {EFD43CF4-4462-4E94-BFAC-0F1D8546D2E4} | 255 | 0x7 |
| | (same session) | | | {B1FD0E2C-6B17-4B34-8DB5-FB08C1AF2D65} | {B1FD0E2C-6B17-4B34-8DB5-FB08C1AF2D65} | 0 | 0x7 |
| | (same session) | | | {81A06CDF-FB7F-437E-90B2-07214A2B527D} | {81A06CDF-FB7F-437E-90B2-07214A2B527D} | 0 | 0x7 |
| 37 | 8696EAC4-1288-4288-A4EE-49EE431B0AD9 | Running | Trace | {EFB251E4-D454-4A02-B126-7FBB9D3991C3} | {EFB251E4-D454-4A02-B126-7FBB9D3991C3} | 4 | 0xffffffffffffffff |
| 38 | WINNETESP | Running | Trace | Microsoft-Windows-WinINet | {43D1A55C-76D6-4F7E-995C-64C711E5CAFE} | 5 (win:Verbose) | 0xffffffffffffffff (WININET_KEYWORD_HANDLES,WININET_KEYWORD_HTTP,WININET_KEYWORD_CONNECTION,WININET_KEYWORD_AUTH,WININET_KEYWORD_HTTPS,WININET_KEYWORD_AUTOPROXY,WININET_KEYWORD_COOKIES,WININET_KEYWORD_IE,WININET_KEYWORD_AOAC,WININET_KEYWORD_HTTPDIAG,WININET_KEYWORD_SEND,WININET_KEYWORD_RECEIVE,WININET_KEYWORD_MOBILE,WININET_KEYWORD_PII_PRESENT,WININET_KEYWORD_PACKET,win:ResponseTime,Microsoft-Windows-WinINet/Analytic,Microsoft-Windows-WinINet/UsageLog,Microsoft-Windows-WinINet/WebSocket,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x800000000,0x1000000000,0x2000000000,0x4000000000,0x8000000000,0x10000000000,0x80000000000,0x100000000000,0x200000000000,0x400000000000,0x800000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000) |
| | (same session) | | | Microsoft-Windows-WebIO | {50B3E73C-9370-461D-BB9F-26F32D68887D} | 5 (win:Verbose) | 0xffffffffffffffff (Keyword.API,Keyword.SEND,Keyword.RECEIVE,Keyword.L3_CONNECT,Keyword.CLOSE,Keyword.SECURITY,Keyword.CONFIGURATION,Keyword.GLOBAL,Keyword.DROPPED,Keyword.PII_PRESENT,Keyword.PACKET,Keyword.ADDRESS,Keyword.CONTEXT_EVENT,Keyword.STATE_TRANSITION,Microsoft-Windows-WebIO/Diagnostic,Microsoft-Windows-WebIO-NDF/Diagnostic,Microsoft-Windows-WebIO/Operational,0x2,0x4,0x8,0x10,0x20,0x40,0x80,0x100,0x200,0x400,0x800,0x1000,0x2000,0x4000,0x8000,0x10000,0x20000,0x40000,0x80000,0x100000,0x200000,0x400000,0x800000,0x1000000,0x2000000,0x4000000,0x8000000,0x10000000,0x20000000,0x40000000,0x80000000,0x800000000,0x400000000000,0x800000000000,0x1000000000000,0x2000000000000,0x4000000000000,0x8000000000000,0x10000000000000,0x20000000000000,0x40000000000000,0x80000000000000,0x100000000000000,0x200000000000000,0x400000000000000,0x800000000000000,0x1000000000000000) |
| 39 | DTTSession | Running | Trace | {7B226F2A-5012-4D8B-9139-A98307943BA5} | {7B226F2A-5012-4D8B-9139-A98307943BA5} | 5 | 0xffffffffffffffff |
| 40 | DCA_PMON | Running | Trace | Microsoft-Windows-D3D9 | {783ACA0A-790E-4D7F-8451-AA850511C6B9} | 255 | 0x8000000000000002 (Events,Microsoft-Windows-Direct3D9/Analytic) |
| | (same session) | | | Microsoft-Windows-Kernel-Process | {22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716} | 4 (win:Informational) | 0x8000000000000010 (WINEVENT_KEYWORD_PROCESS,Microsoft-Windows-Kernel-Process/Analytic) |
| | (same session) | | | Microsoft-Windows-DxgKrnl | {802EC45A-1E99-4B83-9920-87C98277BA9D} | 4 (win:Informational) | 0x8000001 (Base,Present) |
| | (same session) | | | Microsoft-Windows-Dwm-Core | {9E9BBA3C-2E38-40CB-99F4-9E8281425164} | 5 (win:Verbose) | 0x8000000000000081 (Composition,Scheduling,Microsoft-Windows-Dwm-Core/Diagnostic) |
| | (same session) | | | {8C9DD1AD-E6E5-4B07-B455-684A9D879900} | {8C9DD1AD-E6E5-4B07-B455-684A9D879900} | 5 | 0xffffffffffffffff |
| | (same session) | | | {65CD4C8A-0848-4583-92A0-31C0FBAF00C0} | {65CD4C8A-0848-4583-92A0-31C0FBAF00C0} | 4 | 0x0 |
| | (same session) | | | Microsoft-Windows-DXGI | {CA11C036-0102-4A2D-A6AD-F03CFED5D3C9} | 255 | 0x8000000000000002 (Events,Microsoft-Windows-DXGI/Analytic) |
| | (same session) | | | Microsoft-Windows-Win32k | {8C416C79-D49B-4F01-A467-E56D3AA8234C} | 4 (win:Informational) | 0x8000000400001000 (Updates,Visualization,Microsoft-Windows-Win32k/Tracing) |
| 41 | UpdateSessionOrchestration | Running | Trace | {6F697AEA-5499-5C54-AE6E-E1489D0A252F} | {6F697AEA-5499-5C54-AE6E-E1489D0A252F} | 5 | 0xffffffffffffffff |
| | (same session) | | | {59DD67CC-7CE1-52F8-CF74-FE8A257A2B6B} | {59DD67CC-7CE1-52F8-CF74-FE8A257A2B6B} | 5 | 0xffffffffffffffff |
| | (same session) | | | {1A827FB9-0FBA-5D06-5267-5D7E44DB171B} | {1A827FB9-0FBA-5D06-5267-5D7E44DB171B} | 5 | 0xffffffffffffffff |
| | (same session) | | | {A7116549-1568-584F-9D0B-06CD5DE15555} | {A7116549-1568-584F-9D0B-06CD5DE15555} | 5 | 0xffffffffffffffff |
| | (same session) | | | {2504BC27-0E8B-5FED-7A9F-D86972086285} | {2504BC27-0E8B-5FED-7A9F-D86972086285} | 5 | 0xffffffffffffffff |
| | (same session) | | | {B6ACEF34-FAB6-5909-6B6B-B1C2CC84057F} | {B6ACEF34-FAB6-5909-6B6B-B1C2CC84057F} | 5 | 0xffffffffffffffff |
| | (same session) | | | {A8B932C2-51EC-5C22-63FC-0115FD79B9E0} | {A8B932C2-51EC-5C22-63FC-0115FD79B9E0} | 5 | 0xffffffffffffffff |
| | (same session) | | | {72E191F5-7E83-5A62-3B1A-06D7B90FA13A} | {72E191F5-7E83-5A62-3B1A-06D7B90FA13A} | 5 | 0xffffffffffffffff |
| | (same session) | | | {808D4BF9-7AFC-59AF-968A-7EFD673EC933} | {808D4BF9-7AFC-59AF-968A-7EFD673EC933} | 5 | 0xffffffffffffffff |
| 42 | MoUxCoreWorker | Running | Trace | {18D6CBEB-1E21-500A-27E2-8BA2BEAC7C00} | {18D6CBEB-1E21-500A-27E2-8BA2BEAC7C00} | 5 | 0xffffffffffffffff |
| | (same session) | | | {AC8D9176-9EB4-5047-9B60-1AABC45281B8} | {AC8D9176-9EB4-5047-9B60-1AABC45281B8} | 5 | 0xffffffffffffffff |
| | (same session) | | | {AD031B74-9CED-5A36-5961-956127AF5B77} | {AD031B74-9CED-5A36-5961-956127AF5B77} | 5 | 0xffffffffffffffff |
| 43 | WinDiag-Realtime-Session | Running | Trace | {050BF899-DA06-4852-A63A-81E6B9A1C74F} | {050BF899-DA06-4852-A63A-81E6B9A1C74F} | 255 | 0x400000000000 |
| | (same session) | | | {490CEA65-C3CA-51D1-C3BF-6A71AD3D91A7} | {490CEA65-C3CA-51D1-C3BF-6A71AD3D91A7} | 255 | 0x3 |
| | (same session) | | | {487D6E37-1B9D-46D3-A8FD-54CE8BDF8A53} | {487D6E37-1B9D-46D3-A8FD-54CE8BDF8A53} | 255 | 0x400000000000 |
| | (same session) | | | {AE9F20F6-27E5-5267-366F-742828B45952} | {AE9F20F6-27E5-5267-366F-742828B45952} | 255 | 0xffffffffffffffff |
| | (same session) | | | {CF7F94B3-08DC-5257-422F-497D7DC86AB3} | {CF7F94B3-08DC-5257-422F-497D7DC86AB3} | 255 | 0x400000000000 |
| | (same session) | | | Microsoft-Windows-Kernel-Process | {22FB2CD6-0E7B-422B-A0C7-2FAD1FD0E716} | 255 | 0x10 (WINEVENT_KEYWORD_PROCESS) |
| | (same session) | | | {EE97CDC4-B095-5C70-6E37-A541EB74C2B5} | {EE97CDC4-B095-5C70-6E37-A541EB74C2B5} | 255 | 0x400000000000 |
| | (same session) | | | {678E492B-5DE1-50C5-7219-AE4AA7D6A141} | {678E492B-5DE1-50C5-7219-AE4AA7D6A141} | 255 | 0x1 |
| | (same session) | | | {2E635D8E-1107-4555-9319-32EEB895AAAE} | {2E635D8E-1107-4555-9319-32EEB895AAAE} | 255 | 0x800000000000 |
| | (same session) | | | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | {7073707A-0587-4E03-B31F-6443EB1ACBCD} | 255 | 0x400000000000 |
| | (same session) | | | {50109FBD-6D85-5815-731E-C907ECA1607B} | {50109FBD-6D85-5815-731E-C907ECA1607B} | 5 | 0x2 |
| | (same session) | | | {63BCA7A1-77EC-4EA7-95D0-98D3F0C0EBF7} | {63BCA7A1-77EC-4EA7-95D0-98D3F0C0EBF7} | 255 | 0x800000000000 |
| | (same session) | | | {87410D84-3BAC-53D7-7F6A-D3257C8CC59F} | {87410D84-3BAC-53D7-7F6A-D3257C8CC59F} | 255 | 0xe00000000000 |
| | (same session) | | | {1377561D-9312-452C-AD13-C4A1C9C906E0} | {1377561D-9312-452C-AD13-C4A1C9C906E0} | 255 | 0x800000000000 |
| | (same session) | | | {43AC453B-97CD-4B51-4376-DB7C9BB963AC} | {43AC453B-97CD-4B51-4376-DB7C9BB963AC} | 255 | 0x6 |
| | (same session) | | | {30CAAE83-8EB3-4B59-B67E-E688F6F92E56} | {30CAAE83-8EB3-4B59-B67E-E688F6F92E56} | 255 | 0x400000000000 |
| | (same session) | | | {7E6B69B9-2AEC-4FB3-9426-69A0F2B61A86} | {7E6B69B9-2AEC-4FB3-9426-69A0F2B61A86} | 255 | 0x400000000000 |
| | (same session) | | | {165B9147-D66E-5F42-13B2-83614F6CD257} | {165B9147-D66E-5F42-13B2-83614F6CD257} | 255 | 0x400000000000 |
| | (same session) | | | Microsoft-Windows-Services | {0063715B-EEDA-4007-9429-AD526F62696E} | 255 | 0x10000 (Performance) |
| | (same session) | | | Microsoft-Windows-Diagnostics-PerfTrack | {030F2F57-ABD0-4427-BCF1-3A3587D7DC7D} | 255 | 0x1000000000000 (win:ResponseTime) |
| | (same session) | | | Microsoft-Windows-Win32k | {8C416C79-D49B-4F01-A467-E56D3AA8234C} | 255 | 0x100000060000 (UserActivity,UIUnresponsiveness,Composition) |
| | (same session) | | | {E305FB0F-DA8E-52B5-A918-7A4F17A2531A} | {E305FB0F-DA8E-52B5-A918-7A4F17A2531A} | 255 | 0x400000000000 |
| - | Microsoft-Windows-Rdp-Graphics-RdpIdd-Trace | Running | Trace | NOT EMITTED - no elevated detail read was performed for this listed session (name-column extraction limitation, disclosed; no additional elevation or re-read is authorised) | - | - | - |
| - | EndpointProtectionService2SentrySdk_Secure_ETW | Running | Trace | NOT EMITTED - no elevated detail read was performed for this listed session (name-column extraction limitation, disclosed; no additional elevation or re-read is authorised) | - | - | - |
| - | Terminal-Services-LSM-ApplicationLag-61228 | Running | Trace | NOT EMITTED - no elevated detail read was performed for this listed session (name-column extraction limitation, disclosed; no additional elevation or re-read is authorised) | - | - | - |

## 12. Run-owned session absence and the explicit (0a)/(4a) set difference

- Pre-start all-sessions rows: **41**; post-stop all-sessions rows: **46**.
- Elevated per-session detail reads produced: **39** pre-start; **43** post-stop.
- Run-owned session `S51-ETWPREREQ-01-20261223142348` in the pre-start inventory: **False**; in the post-stop inventory: **False**.
- Listed sessions with **no detail read** (provider list NOT EMITTED; no assertion substituted) — pre-start: `Microsoft-Windows-Rdp-Graphics-RdpIdd-Trace`, `EndpointProtectionService2SentrySdk_Secure_ETW`; post-stop: `Microsoft-Windows-Rdp-Graphics-RdpIdd-Trace`, `EndpointProtectionService2SentrySdk_Secure_ETW`, `Terminal-Services-LSM-ApplicationLag-61228`.
- Sessions present pre-start but absent post-stop: **0**
- Sessions absent pre-start but present post-stop: **5**: `NT Kernel Logger`, `CAPISession`, `DTTSession`, `Terminal-Services-LSM-ApplicationLag-61228`, `DCA_PMON`.
- The run-owned session appears in **neither** inventory; the (pre)/(post) set difference for that name is empty to empty (absent before, absent after): **no run-owned session residue**.

**The run-owned session `S51-ETWPREREQ-01-20261223142348` is absent from the post-stop inventory** — the set difference for that name is **absent → absent**, so there is **no run-owned session residue**. Five *other* system trace sessions appear post-stop that were not present pre-start; they are recorded **by name only**, are **not attributed to this run**, and no cause is asserted. No unrelated session was started, stopped, reconfigured or touched.

## 13. Elevation-boundary evidence — one elevation, returned to non-elevated

| Point | Integrity | Evidence |
|---|---|---|
| Before | **Medium (`S-1-16-8192`)** — not elevated | entry `whoami /groups` (run record `integrity_before`) |
| During | **High (`S-1-16-12288`)** — the single elevated helper | helper's own `whoami /groups` (`helper_integrity`) |
| After | **Medium (`S-1-16-8192`)** — returned | post-run `whoami /groups` (`integrity_after`; re-measured after the helper exited) |
| Number of elevations | **one** (one UAC consent, one helper process, started 14:23:54.6, done 14:28:43.1) | helper `DONE` marker; helper process absent afterwards |

**Elevated acts, exhaustively:** the two authoritative all-sessions inventory reads, the per-session detail reads belonging to those inventories, `logman start` (once) and `logman stop` (once), plus the helper's own `whoami` for the mandated integrity record. **Nothing else ran elevated.** No persistent elevation, no service, no scheduled task, no registry value, no `PATH`/`INCLUDE` or persistent environment change was created. The stimulus would have run non-elevated had it been launched; it was not launched.

## 14. Session duration and trace size — within bounds

| Bound | Measured | Verdict |
|---|---|---|
| Session wall clock **≤ 90 s** | start recorded `14:26:26.4647481` → stop recorded `14:26:26.6021270` = **0.1373789 s**; measured to stop completion (`…26.6405388`) = **0.1757907 s** | **within** |
| Circular trace **≤ 32 MB** | `.etl` = **32,768 bytes** (32 KiB) | **within** |
| Start within **60 s** | accepted immediately, exit 0 | **within** |

## 15. Decode and lifecycle correlation — **no stimulus lifecycle exists**

Decode invocation (non-elevated; private root as `<run-scratch>`), recorded `2026-12-23T14:27:54.3378087+08:00`:

```
tracerpt "<run-scratch>\etw\n102prereq.etl" -of CSV -o "<run-scratch>\etw\n102prereq.csv"
```

| Field | Value |
|---|---|
| `tracerpt` exit code | **0** — `The command completed successfully.` (`-of CSV`; XML not used) |
| Decode output | `<run-scratch>\etw\n102prereq.csv`, **3,948 bytes**, **6 data rows** |
| Row composition | **2 trace-metadata rows** (excluded — one carries the session name and the private `.etl` path) and **4 process-lifecycle rows** |
| `cmd.exe` row present | **No** — verified by exact search of the decode; **zero rows relate to any stimulus** |
| Stimulus payload `ProcessID` | **NONE — no stimulus PID was ever observed, so no correlation can exist** |

**Determination.** The trace contains **no `ProcessStart`/`ProcessStop` pair for the stimulus**, no `ProcessSequenceNumber`, no `CreateTime`, no `ExitTime` and **no `ExitStatus`**, because the stimulus was never created (§9). **A start without a matching stop is NOT DEMONSTRATED; a missing exit status is NOT DEMONSTRATED; a successful capture start alone is NOT DEMONSTRATED** (assignment §6). **EC-4 is NOT RUN.** The four non-stimulus lifecycle rows are **not published**: they are named, counted or characterised no further than this paragraph, consistent with §6.1 and with the `EC-7` correction. **No diagnostic meaning is attached to any of this.**

## 16. EC-1 – EC-7 self-assessment — for THIS session only, nothing transferred

| Criterion | Disposition | Exact evidence location and basis |
|---|---|---|
| **EC-1** Scope fidelity | **MET** | §4 (verbatim invocation: provider `Microsoft-Windows-Kernel-Process`, keyword `0x10`, level token `win:Informational`, no event-ID filter claimed), §4 tool identity hashes, §5/§15 read-only tools listed, §14 single session. Only `logman.exe` and `tracerpt.exe` captured and decoded; no additional provider, keyword, level, tool or instrumentation; read-only tooling used only as §3 permits. |
| **EC-2** Session discipline | **NOT MET (partial)** | Met limbs: exactly one session; uniquely named (§7); **no retry** (§8); both authoritative elevated inventories produced and **published in full** (§6, §11); run session absent after stop (§12) with an explicit set difference. **Failed limb: per-session detail coverage** — two pre-start and three post-stop listed sessions received no elevated detail read and their provider lists are recorded **NOT EMITTED** (§6.2, §11.2, §21 L-1). The requirement "every listed session name with its provider list" is therefore not fully satisfied and I do not convert that gap into a pass. |
| **EC-3** Elevation boundary | **MET** | §13: Medium → High → Medium; exactly **one** elevation; elevated acts confined to the two all-sessions reads, the inventory detail reads, one start and one stop; helper exited (14:28:43.1, process absent); no persistent elevation, service, task, registry or environment change. |
| **EC-4** Lifecycle evidence | **NOT RUN** | §9 (stimulus never launched; no PID, no exit code) and §15 (no stimulus row in the decode; no `ProcessStart`/`ProcessStop` pair; no `ExitStatus 7`). This is the decisive failure. |
| **EC-5** Bounds and containment | **MET** | §14 (0.1374 s ≤ 90 s; 32,768 B ≤ 32 MB); all capture/decode outputs confined to `<run-scratch>`; `.etl` and `.csv` **removed after extraction with absence verified** (§20). Run-scratch removal and its verification are attested in the Owner return, because a commit cannot attest its own subsequent cleanup. |
| **EC-6** Honest accounting | **MET (affirmative)** | §0, §19: no compilation of any kind, no subject materialisation, no diagnostic preparation, no T0, no repetition, no diagnostic attempt consumed; **one** operational start consumed (this session); zero additional expenditure; register 38. Consistent with everything demonstrated. |
| **EC-7** Privacy and disclosure | **MET** | §18: only permitted fields published; no unrelated process identifier in any base (including emitting-context header PIDs — never printed), no incidental executable name or path, no unrelated process pair, no command line beyond the authorised stimulus, no user or account name, no SID beyond the single integrity values, no host name, no machine identifier, no private root/device/profile path (`<run-scratch>`/`…` substitution only), no parent PID, no trace-metadata row. The five post-only system sessions appear **as session names only** because session names and provider lists are the Owner-approved publishable inventory scope. |

**No historical r2 pass is transferred.** EC-1, EC-3, EC-5 and EC-6 are established for **this** session on its own evidence, and EC-4 is recorded **NOT RUN** rather than borrowed.

## 17. Operational verdict

**OPERATIONAL ETW CAPABILITY: NOT DEMONSTRATED.**

- **The failing criterion is EC-4** (lifecycle evidence), which was **NOT RUN** because the single stimulus was never launched (§9).
- **EC-2 is additionally NOT MET** on per-session detail coverage (five listed sessions across both inventories have provider lists **NOT EMITTED**).
- **The single Owner-approved operational start is now CONSUMED (one)** and produced a session with **no stimulus**. **No retry of any kind was or may be made.**
- **What this session does establish:** the host starts (exit 0) and stops (exit 0) the authorised session inside both bounds (§14), and the **authoritative elevated inventories are producible and publishable in both required forms** (§6, §11) — the mechanical capability `EC-2` depends on is demonstrated even though EC-2's coverage limb fails on this run.
- **What it does not establish:** any ProcessStart/ProcessStop capture, any decoded exit status, and therefore any operational ETW lifecycle evidence. **A failed or stopped execution is an acceptable completed return and does not authorise another attempt.**

## 18. Evidence completeness and privacy verification — before destruction of raw evidence

Performed **before** any raw capture artefact was removed (assignment §6 (iii)–(iv); plan §4.20.12):

1. **Mandatory permitted evidence extracted:** both authoritative inventories (both forms), unique-name absence, start, stop, elevation boundary, duration and size, decode identity and row characterisation, accounting — all present above.
2. **Both authoritative inventory records verified:** pre-start 41 rows / 39 detail reads; post-stop 46 rows / 43 detail reads; each read exit 0.
3. **Lifecycle correlation verified:** **it does not exist** — no stimulus process was created, and the decode contains no `cmd.exe` row (§15). Recorded as **NOT RUN**, not as a pass.
4. **Sufficiency for EC-1–EC-7 assessment:** yes — every criterion is decidable from this record, including the two that fail.
5. **No prohibited disclosure:** the durable record contains **no** unrelated process identifier in any base, **no** incidental executable or image name or path, **no** unrelated start/stop pair, **no** command line beyond the authorised stimulus, **no** user or account name and **no** SID beyond the integrity-level values, **no** host name or machine identifier, **no** private absolute root/device/profile path (only `<run-scratch>` and `…`), **no** parent PID, and **no** trace-metadata row. Exclusion was performed by **omitting or substituting**, never by printing a value and labelling it redacted.
6. **Missing or unavailable evidence recorded explicitly:** the stimulus lifecycle (NOT RUN), the two/three unread sessions' provider lists (NOT EMITTED).

**Raw artefacts were then removed** — the `.etl` and the decoded `.csv` — **after** this extraction and verification, with absence verified (§20). They are not retained beyond the run-scratch boundary.

## 19. Preserved diagnostic authority and resource accounting

`N102-DIAG-01-EX` r8 remains **CONDITIONALLY AUTHORISED — NOT EXECUTABLE**; **no** diagnostic binding, no C-2/C-3 credit, no `COND-D` discharge, no M1-02 integration authority.

| Item | Position after this run |
|---|---|
| S51 diagnostic attempt 1 | **UNSPENT** — this order produced no diagnostic evidence |
| M1-02 technical attempt 3 | **UNSPENT** |
| Diagnostic builds / repetitions | **2 of 2** / **40 of 40 available** |
| 45-minute diagnostic clock | **NOT STARTED** — no T0 |
| Additional expenditure | **ZERO** |
| Remaining-work register | **38** — no row added, merged or removed |
| ETW r1 operational start | **ZERO consumed** |
| ETW r2 operational start | **ONE consumed** (historical; not replenished) |
| **New Owner-approved ETW start (r4)** | **ONE — CONSUMED BY THIS RUN** (started once, stopped once, no stimulus); **no retry, no additional session** |
| Compilation / subject / T0 / repetition | **none — `cargo`, `rustc` and the linker were never invoked**; no subject materialised; no diagnostic preparation |

## 20. Cleanup performed before publication, and what the Owner return must attest

**Performed and verified before this report was published:**

- **Run-owned ETW session:** stopped (exit 0) and **absent** from the post-stop inventory; **no run-owned session residue** (§12).
- **`.etl` removed** after the mandatory evidence was extracted and verified — absent (§14/§18).
- **Decoded `.csv` removed** after extraction and verification — absent.
- **No OS temporary directory** was used for Actor-owned output: `TEMP`/`TMP`/`TMPDIR` were directed into `<run-scratch>` for every Actor-owned command; there is **no run-owned system-temp residue**.
- **No persistent elevation**, no service, scheduled task, registry value or environment change; the elevation returned to Medium (§13).
- **No unrelated session** was started, stopped, reconfigured or touched; **no `logman delete` of any unrelated session** was issued.

**Reserved to the Owner return** (a commit cannot attest its own subsequent acts): removal of the helper, intermediate files, listings, report template and the isolated publication index from run scratch with **absence verified**; removal of the entire run scratch with **absence verified**; and the post-publication workspace re-measurement (local `HEAD`, normal index SHA-256, one worktree, no index lock, the five tracked deletions and two untracked paths unchanged).

## 21. Deviations and limitations — all disclosed

- **D-1 (preparation, no act performed).** The first launcher invocation was issued as a one-line command that shell quoting mangled; it exited without launching anything. Verified afterwards: no elevation, no helper, no session, no start, no scratch output. It was corrected by placing the launcher in a script file. **No operational act was consumed by D-1.**
- **D-2 (sequencing defect — the cause of the verdict).** The non-elevated coordinator's readiness window was **fixed at 120 s**, shorter than the ~151 s the mandatory elevated per-session detail inventory actually took. The gate **failed closed before the start**, the stimulus was never launched, and the one authorised start produced a session with no stimulus. **This is my design defect; the host and the authorised configuration performed correctly.** No retry is made or permitted.
- **D-3 (observation defect).** The coordinator's `WaitForExit(120 s)` also expired before the helper finished the post-stop detail reads, so the run record shows `helper_exited=False` at 14:27:54. **Termination is independently established**: the helper wrote its `DONE` marker at **14:28:43.1**, its process is **absent**, and the integrity re-measured **Medium** afterwards.
- **L-1 (detail coverage gap).** The session-name extractor used a two-or-more-space column split; session names that overflow the `logman` name column were therefore not detail-queried (their all-sessions rows are still published). Missing detail reads: pre-start `Microsoft-Windows-Rdp-Graphics-RdpIdd-Trace`, `EndpointProtectionService2SentrySdk_Secure_ETW`; post-stop those two plus `Terminal-Services-LSM-ApplicationLag-61228`. Recorded **NOT EMITTED**; **no additional elevation or re-read was performed**, as none is authorised.
- **L-2 (model observability).** Serving model, provider, catalogue and entitlement were **not observable** and are not claimed; no silent fallback observed or performed; zero paid processing.
- **L-3 (scope of the negative result).** This report says **nothing** about whether the host can decode a stimulus lifecycle; it records only that **this session did not create one**.

## 22. Publication scope of this report

**Exactly one added path, no modification, no deletion:**

| Path | Status |
|---|---|
| `.docs/reports/S51/ex-n102-etw-prereq-03/execution-report.md` | **A** (added) |

Every assignment, handoff, plan, state, decision and historical report is preserved unaltered. In particular the **r1 and r2 instruments and reports are untouched**, the **r2 `NOT CONFIRMED` verdict is not re-characterised**, the residual r3 references inside the r4 handoff's embedded dispatch are **not edited**, and the historical status wording in the Owner decision instrument is **not edited**. **Register unchanged at 38; no new work order.** The concrete publication mechanics (isolated index inside run scratch and outside `.git/`, blob/tree/commit identities, refspec, push and independent readback, and the post-publication workspace verification) are **stated in the Owner return, not here**, because a commit cannot attest its own publication.

## 23. Next route

**Return to EP** with the verdict **OPERATIONAL ETW CAPABILITY: NOT DEMONSTRATED**.

**Exact deficiency to route, stated for EP:** the run consumed the one Owner-approved operational start on a session that **started (exit 0) and stopped (exit 0) inside both bounds**, but the **single stimulus was never launched** because this run's non-elevated coordinator enforced a **120 s** readiness window shorter than the **~151 s** mandatory elevated per-session detail inventory, so the gate failed closed before the start (D-2). Consequences: **EC-4 NOT RUN**; **EC-2 NOT MET** on per-session detail coverage (L-1); both authoritative elevated inventories were nevertheless produced and are published in full; **no retry was attempted and none is authorised**.

**This report does not authorise the diagnostic** (`N102-DIAG-01-EX` r8 remains CONDITIONALLY AUTHORISED — NOT EXECUTABLE), does **not** discharge `COND-D`, grants **no** C-2/C-3 credit, and makes **no** native-linking claim. EP alone decides whether any further capability evidence is commissioned, in what form, and under what authority; **I do not commission another capture and do not prescribe a further session.**

*End of report — OPERATIONAL ETW CAPABILITY: NOT DEMONSTRATED. One authorised start, one start attempt (exit 0), one stop (exit 0), session 0.1374 s and 32,768 B within bounds, one elevation returned to Medium, both authoritative elevated inventories (41/46 sessions; 39/43 detail reads; 1,105 pre-start provider blocks) published in full, run-owned session absent after stop, five listed sessions' provider lists NOT EMITTED, stimulus NOT RUN, no decoded lifecycle and no ExitStatus, no retry; diagnostic attempt 1, both builds, all forty repetitions and the 45-minute clock untouched; register 38; zero additional expenditure.*
