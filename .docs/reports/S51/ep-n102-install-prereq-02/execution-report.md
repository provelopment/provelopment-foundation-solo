# Execution report — EP r27: installation prerequisite evidence independently verified and the installation order staged; REV C-1/C-2 applied to the Owner instrument (S51)

## 0. Outcome

**Five things were done, and nothing was executed.** (1) The **MCA installation prerequisite evidence supplement** was consumed and its ten required dispositions are answered individually in §4. (2) The Microsoft catalogue was **independently retrieved through a non-truncating client** and **both** product-line tables are recorded verbatim (§5) — this closes the retrieval gap that blocked G-1 at r26 and it **corrects three things** in the existing record (§6). (3) `N102-INSTALL-01-EX` was revised **r2 → r3** and **staged**: **Phase P (prerequisite evidence) is AUTHORISED and installs nothing**; **Phase I (installation) remains NOT AUTHORISED** (§7). (4) The **independent REV targeted re-review return** that landed after the dispatch's pinned context was consumed — disposition **DEFECTS REMAIN** — and **C-1 and C-2 were applied in place** to the Owner instrument, with **one bounded confirmation** commissioned rather than a third full re-review (§3, §8). (5) The plan (r27) and the S51 state (`record_revision 6`) were updated.

**Not done, deliberately:** no installer was downloaded, nothing was installed or elevated, no build, test, lint, scan, CI dispatch, diagnostic run or ETW session occurred, **no workspace act** was performed (no checkout, restore, stash, reset, clean, clone, worktree, export or reconciliation), no attempt moved, and the remaining-work register stays at **38**.

## 1. Run identity and authority

- **Role / assignment / stream:** EP / this run carries no separate assignment document — it discharges the **MCA installation prerequisite evidence supplement** relayed to EP for stream **S51**, order **N102-INSTALL-01-EX**, authority context `seaop/communication@d938a8e22279a84dd11d9c668c413f0789c49c8c`. **EP authority exercised:** plan/assignment/report authorship and stream-record maintenance only (`.seaop/roles/ep.md`, `.seaop/procedures/ep.md`, G03). **No code, test, workflow, contract or fixture write; no EX execution authority assumed.**
- **Model disclosure (honest):** dispatched `MODEL RECOMENDED: deepseek-v4.1-flash`. **The actual serving model and provider are not observable from inside this session**, so none is claimed. No paid processing, no provider switch, zero spend.
- **Workspace / scratch:** the one established permanent private project root. Run-owned scratch `.temp/solo-ep-n102-install-prereq-02/` (staging tree, retrieved pages, validation script). No system temp used.
- **Report slot:** `.docs/reports/S51/ep-n102-install-prereq-02/execution-report.md` — **this file**; verified absent at `dae87f3` and absent in the working tree before this run.

## 2. Dispatch validation and entry state (observed this session)

| Item | Verified |
|---|---|
| Repository / remote | `origin` = `https://github.com/provelopment/provelopment-foundation-solo.git` |
| Live tip at entry | `seaop/communication` = **`dae87f3fd4c30bce84acd05637bc11dd9d868743`**; `main` = **`7b36b2495cc4f4132caf25705f8d8be5d03d2611`** |
| Pinned dispatch context | `d938a8e22279a84dd11d9c668c413f0789c49c8c` — **present**, and an ancestor of the live tip |
| Descendant commits | **exactly one**: `dae87f3` = the REV targeted re-review return, **1 path, +224/−0** — inspected before any write; it *is* the return the supplement told EP to consume after |
| Local `HEAD` / branch | `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844` on `seaop/communication`, **0 ahead / 50 behind** at entry |
| Pre-existing local state | five tracked deletions and two untracked paths (`.docs/reports/`, `.docs/state/streams/S14.yaml`) — **preserved, untouched** |
| S51 state at tip | `record_revision 5`, `status blocked`, `actor REV`, `attempt 1` |
| Worktrees | **1** — no clone, no worktree created |

**Supersession check:** the dispatch is **not stale**. Its pinned context is an ancestor of the tip and the single intervening commit is the artefact the dispatch itself requires EP to consume. No dependency, scope or input changed in a way that invalidates the supplement.

## 3. Consumed REV return (independent, not adopted)

`seaop/communication@dae87f3:.docs/reports/S51/rev-n102-ctrl-recon-02-ready/execution-report.md` (assignment `N102-CTRL-RECON-01-REV-READY-02` r1): **DEFECTS REMAIN**; RP-1…RP-6 SATISFIED; **RP-7 NOT SATISFIED (C-1)**; RP-8 and RP-9 satisfied in substance (**C-2**); residual risks classified execution-only.

- **C-1 (blocking the Owner decision).** The instrument required the manifest to be **published before the first workspace act**, required EX publication through **local Git**, declared its permitted-operations list **exhaustive without any publication step**, guaranteed **"all refs unchanged"**, and made **"any change to a ref" a stop** — while a non-forced push necessarily advances `origin`'s `seaop/communication` and the local `refs/remotes/origin/seaop/communication`. A compliant run would have hit the declared stop through no fault of its own, and the publication's clock cost was unaccounted.
- **C-2 (execution clarity).** "deletion of any file other than the five named paths" literally forbade the run-owned scratch/target/containment cleanup that G05 and the instrument's own step (8) require; "final workspace act" needed defining.
- **Decision taken:** REV prescribed the correction in closed, numbered terms and stated that applying it reopens nothing in RC-1…RC-10, P-1…P-7 or E-1…E-8. EP therefore **applied it in place** (§8) and commissioned **one bounded confirmation** (`N102-CTRL-RECON-01-REV-CONFIRM-01` r1, RC-1…RC-8) rather than a third full re-review — proportionate to a prescribed, confined change.
- **Not done:** EP did **not** re-adjudicate the review, did not re-run it, and did not treat it as acceptance of anything. **Reconciliation remains Owner-reserved and NOT AUTHORISED.**

## 4. The supplement's ten required dispositions, answered one by one

**D-1 — Independently retrieve and record the authoritative catalogue rows using a non-truncating mechanism. DONE.** See §5. The r26 failure was a **50,000-character client limit**, not a page property: with a non-truncating client the same URL returned **HTTP 200** and the **whole body (211,870 characters)**. Both the 17.14 and 18.0 tables are on that one page. **Every row quoted in §5 is from that retrieval**, with the page title and timestamp; nothing was inferred from a naming convention.

**D-2 — Select the exact product line and official bootstrapper channel, evaluating the explicitly versioned 2022 route first. DONE.** The **Visual Studio 2022 (17.x)** line is selected, reached at **`https://aka.ms/vs/17/release/vs_buildtools.exe`**. Reason: the approved scope is **v143**, and in 17.x the **generic** `Microsoft.VisualStudio.Component.VC.Tools.x86.x64` **is** v143, whereas in 18.x that same generic id is *"MSVC Build Tools for x64/x86 (Latest)"* and v143 requires a **separate versioned** component; `rustc 1.99.1` also predates the 18.x line. **`https://aka.ms/vs/stable/vs_buildtools.exe` is superseded for this purpose** — the official page uses `stable` for *"the latest bootstrappers for Visual Studio 2026"* and shows `https://aka.ms/vs/stable.18.0/channel`, so the stable channel is the **18.0** line and would silently change the identifiers' meaning.

**D-3 — Preserve the minimum-component objective; omit `--includeRecommended` unless separately justified. DONE — and the omission needed a correction to stay safe.** `--includeRecommended` stays **omitted** (it would add CMake, vcpkg, AddressSanitizer and test-platform components outside the approval). But the catalogue shows the toolset **and** the SDK are **Recommended**, so **omitting the flag alone would install a host that still cannot compile a C++ target**. The order therefore names **both** ids explicitly with `--add`; that is still strictly smaller than the recommended set, so the objective is preserved *and* the toolset is actually delivered.

**D-4 — Resolve the circular G-2/G-3/G-5 authority sequence; establish lawful staged prerequisite-verification authority before download. DONE.** The cycle is broken by **staging** (§7): **Phase P** gathers authenticity and licence evidence without executing anything, **Phase I** (installation) requires that evidence **plus** the Owner's licence decision **plus** a separate EP authorisation. The basis: the Owner's conditions **(2)** and **(3)** *presuppose* a download and a readable licence, so a zero-cost, non-mutating, non-elevated evidence step must be lawful for the conditions ever to be satisfiable; condition **(5)** governs **execution**, not evidence gathering. **Phase P is issued as authorised; it downloads, hashes, reads and records — and stops.**

**D-5 — Establish the competent person's authority to accept the licence; do not infer EX legal acceptance authority. DONE — and a genuine gap was closed.** r2 had EX record *"your acceptance"*, which silently inferred legal authority it does not have. The order now splits **G-3a** (EX reads and records the published terms — *reading is not accepting*) from **G-3b** (the **Owner**, or a person the Owner names in writing, accepts; or issues a **bounded written delegation** naming the EULA and the action). **Absent G-3b, Phase I cannot run**, and EX must stop. This is the **one genuinely additional Owner decision** in this area, and it is separable and independently refusable.


**D-6 — Correct the stale `record_revision 4` reference. DONE.** `N102-INSTALL-01-EX` r2 pinned `.docs/state/streams/S51.yaml` **record_revision 4** and plan **r26**; r3 pins **record_revision 6** and plan **r27** (sections 4.11–4.13). `HO-N102-INSTALL-01-EX` was corrected to match. No other stale revision reference was found in the installation records.

**D-7 — Resolve capability check 7 against the refused source-export arrangement and the alternate-root prohibition; do not revive the refused arrangement. DONE.** Check 7 previously required *"a run-owned scratch copy of a subject"* — materially the refused export under another name. It is **redefined** to run `cargo metadata --no-deps --format-version 1 --locked --offline` against **this project's own** `Cargo.toml` with `CARGO_TARGET_DIR` in run scratch, with a **pre/post `status --porcelain` comparison**. No subject tree is copied, exported, cloned or materialised; **no `git archive`, no alternate root**. The check validates the project's own manifest, **not** the diagnostic subjects', and says so.

**D-8 — Distinguish non-building capability checks from actual compile-and-link proof. DONE.** The order now states explicitly that the eight checks establish **installation completeness and tool presence** and that **none of them invokes a compiler or a linker**; a **compile-and-link proof is a build**, belongs to the diagnostic authorisation, would consume one of the two frozen build slots, and is **excluded**. **Installation plus the checks does not discharge COND-B.** Recording this prevents the most likely downstream overclaim: reading `where link.exe` as proof that rustc can link.

**D-9 — Preserve the existing conditional Owner approvals; request additional authority only where genuinely required. DONE.** The order states twice that installation and elevation are **already conditionally approved at r25** and **must not be asked again**. Requests are confined to what is genuinely additional: **G-3b licence acceptance/delegation**; the **workspace route**; the **exceptional-recovery** decision; and — only if the Owner intends it — an explicit by-identity host re-determination, which EP otherwise reads as already conditionally granted once capability is evidenced.

**D-10 — Advance the installation assignment to the next lawful executable state where every applicable condition permits. DONE, and deliberately partial.** `N102-INSTALL-01-EX` moves from **PREPARED — NOT AUTHORISED** to **r3 STAGED**, with **Phase P AUTHORISED** (G-1, G-2, G-3a and host state — the things blocked purely by retrieval-path and authority design) and **Phase I still NOT AUTHORISED** (needs G-3b and G-5). The state record's `next_action` now names **two independent, serialisable executable acts** — the EX Phase P run and the REV bounded confirmation — instead of a stalled review. **Installation itself is not advanced past its lawful gate, and nothing was installed.**

## 5. Verified catalogue evidence (observed this session, non-truncating)

| Field | Value |
|---|---|
| URL | `https://learn.microsoft.com/en-us/visualstudio/install/workload-component-id-vs-build-tools?view=vs-2022` |
| Result | **HTTP 200**, body **211,870 characters**, **complete — no truncation** |
| Page title | *Visual Studio Build Tools workload and component IDs* |
| Retrieved | **2026-12-22** (this session) |
| Method | full-body fetch to run-owned scratch, then row extraction from the saved bytes; the `?view=vs-2026` fetch returned the same page, whose **second table** is the 18.0 line — so one retrieval covers both lines and the view parameter does not select between them |

| Line | Component ID (verbatim) | Name (verbatim) | Version | Dependency |
|---|---|---|---|---|
| 2022 (17.14) | `Microsoft.VisualStudio.Workload.VCTools` | *Desktop development with C++* | `17.14.36015.10` | workload |
| 2022 (17.14) | `Microsoft.VisualStudio.Component.VC.Tools.x86.x64` | `MSVC v143 - VS 2022 C++ x64/x86 build tools (Latest)` | `17.14.36015.10` | **Recommended** |
| 2022 (17.14) | `Microsoft.VisualStudio.Component.Windows11SDK.26100` | `Windows 11 SDK (10.0.26100.3916)` | `17.14.36101.25` | **Recommended** |
| 2026 (18.0) | `Microsoft.VisualStudio.Component.VC.Tools.x86.x64` | `MSVC Build Tools for x64/x86 (Latest)` — **not v143** | `18.0.11123.170` | **Recommended** |
| 2026 (18.0) | `Microsoft.VisualStudio.Component.VC.14.44.17.14.x86.x64` | `MSVC v143 - VS 2022 C++ x64/x86 build tools (v14.44-17.14)` | `18.0.11101.78` | **Recommended** |
| 2026 (18.0) | `Microsoft.VisualStudio.Component.Windows11SDK.26100` | `Windows 11 SDK (10.0.26100.6901)` | `18.0.11201.18` | **Recommended** |

**Workload Required set (17.14), quoted:** `Microsoft.Component.MSBuild`, `Microsoft.VisualStudio.Component.Roslyn.Compiler`, `…TextTemplating`, `…VC.CoreBuildTools`, `…VC.CoreIde`, `…VC.Redist.14.Latest`, `…Windows10SDK` (*Windows Universal C Runtime*), `Microsoft.VisualStudio.ComponentGroup.NativeDesktop.Core`. **Neither the v143 toolset nor the Windows 11 SDK is in it.** This is the fact that D-3 turns on.

**Bootstrapper evidence (same session, official parameters page, HTTP 200, 102,575 characters):** the Visual Studio 2022 bootstrapper table lists **"Visual Studio 2022 Build Tools → `vs_buildtools.exe`"**, and the page's 2022 links include **`https://aka.ms/vs/17/release/vs_buildtools.exe`**. The page introduces `stable` only for *"the latest bootstrappers for Visual Studio 2026"* and shows `https://aka.ms/vs/stable.18.0/channel`.


## 6. What the verified catalogue corrects in the existing record

1. **A latent installation defect (material).** r26 concluded that omitting `--includeRecommended` and *naming the toolset and SDK explicitly* was equivalent, and hedged with *"if the verified table shows the SDK is not Required, that single component is added by its verified id"*. The table shows **both** are Recommended — so the hedge understated the requirement, and a reader who installed the workload alone (or added only the SDK) would have produced a host **without the v143 toolset**. r3 makes **both** `--add` values mandatory and says why.
2. **A channel error (material).** r2 recorded `https://aka.ms/vs/stable/vs_buildtools.exe` as *the* verified endpoint. It is a documented endpoint — but for the **18.0** line, whose generic VC.Tools id is **not v143**. Had Phase I used it, the installed toolset would not have been the one the approval describes. r3 pins the **17.x** endpoint.
3. **A licence-authority error (material).** r2's G-3 required EX to record *"your acceptance"*. EX has no such authority (D-5). Corrected to G-3a/G-3b.

**Not corrected, because it is right:** the minimum-component intent, the reuse-not-reinstall rule for the Rust toolchain, the eight non-building checks as a *presence* check set, the exclusion of a compile-and-link proof, the frozen budget and attempt accounting, and the prohibition list. None of these was enlarged, relaxed or reinterpreted.

## 7. The staged authority and the gate matrix at r3

**Phase P (AUTHORISED, executes now):** (1) quote the catalogue rows for the resolved line through a non-truncating path; (2) download **only** `https://aka.ms/vs/17/release/vs_buildtools.exe` over HTTPS into run-owned scratch and record path, byte size, SHA-256, `Get-AuthenticodeSignature` Status + signer subject, and file version — **without executing the bootstrapper, not even with a query flag**; (3) retrieve the published licence text and record exact title, version/date, URL and timestamp (reading is not accepting); (4) record OS build, elevation state, free disk and the unchanged `rustc`/`cargo` versions; (5) **stop and return to EP**. Phase P performs **no** capability check, because they presuppose an installation.

**Phase I (NOT AUTHORISED):** runs only when **all four** hold and are evidenced — G-1 identifiers for the resolved line, G-2 Authenticode `Valid` with a Microsoft signer, **G-3b Owner licence decision**, and a **separate EP G-5 authorisation** naming the ids, command, install path, elevation authority and zero-spend ceiling.

| Gate | Closed by | Position at r3 |
|---|---|---|
| **G-1** catalogue identifiers | EX in Phase P (re-quoting) | **OPEN but executable** — the retrieval blocker is gone; EP has already recorded both lines |
| **G-2** authenticity | EX in Phase P | **OPEN but executable** — endpoint and channel pinned |
| **G-3a** licence text | EX in Phase P | **OPEN but executable** |
| **G-3b** licence acceptance | **Owner** | **OPEN — Owner act required** |
| **G-4** elevation | Owner (r25) | **SATISFIED IN AUTHORITY**; evidence at execution |
| **G-5** execution authorisation | EP, after G-1/G-2/G-3a + G-3b | **NOT ISSUED** |

**Why EP may authorise Phase P now.** It is an **assignment within the Owner's conditionally approved route**, not a new authority: it installs nothing, executes nothing, elevates nothing, mutates nothing outside run-owned scratch, costs nothing, and is freely withdrawable. Without it the Owner's own conditions (2) and (3) are **unsatisfiable by construction**, which cannot be what the r25 approval intended. **Recorded as the one interpretive point in this run:** if the Owner reads the approval as forbidding even a download for evidence, Phase P is withdrawn and nothing of substance is lost — no installation occurred and no state was mutated. **This is the only place EP has interpreted rather than applied the Owner's words, and it is flagged rather than buried.**


## 8. Application of REV C-1 and C-2 to the Owner instrument (r27 amendment)

Applied **in place** to `.docs/reports/S51/ep-n102-readiness-completion/execution-report.md`, under a new **r27 AMENDMENT** banner that names exactly what changed and states that nothing in RC-1…RC-10, P-1…P-7 or E-1…E-8 is reopened.

| REV element | What was done |
|---|---|
| **C-1.1** publication as an explicit step | **Phase B′** added before Phase C (sanitised extract published **before the first workspace act**), and the final report published **after** Phase E; both also added to the §8.1 exhaustive permitted list as steps **(2)** and **(10)**. Remote API/MCP publication stays prohibited. |
| **C-1.2** permitted reference effects | New **§6.4(2a)** declares them exhaustively: `origin`'s `refs/heads/seaop/communication` advances to each publication commit; local `refs/remotes/origin/seaop/communication` advances to exactly that value; `refs/heads/seaop/communication` does **not** move; no other ref, tag or worktree changes; any other change is a stop. |
| **C-1.3** conflicting guarantees replaced | §8.1's *"all refs unchanged"* is **gone**, replaced by *"no reference changed except the single disclosed publication effect"* plus a declared reference-effects paragraph; §6.4(7)'s *"Any change to a ref is a stop"* is now scoped to **branch / remote-tracking / tag** refs **with that one exception**. Both were *replaced*, not supplemented. |
| **C-1.4** post-publication expectation recorded | Manifest **item 7** now records the expected post-publication tracking-ref value (after Phase B′ and after the final report), and **verification compares against that expectation**, so a compliant run cannot fail through a publication it was required to make. |
| **C-1.5** cost and plan alignment | §6.8 gains both publication rows (estimated 10–30 s each, **inside** the clock, zero spend, no new authority); plan **§4.12 P-6** now reads *"no ref may move except the single disclosed publication effect of proposal §6.4(2a)"*; the local-finalisation/publication distinction is stated in §6.3 and §6.4(2a). |
| **C-2** prohibition/cleanup precision | §6.4(5) and §8.1 now prohibit *"deletion of any **working-tree** file other than the five named paths"*, with scratch, run-owned target and containment copies removed under the permitted cleanup step (numbered **(9)** in §8.1, referenced from §6.4(5)); **"final workspace act"** is defined in §6.4(6) as the final act changing tracked working-tree or index state, excluding the cleanup that follows verification. |

**Verification of my own edit (mechanical, not self-acceptance):** the amended file is LF-only (no CR); the removed phrases *"all refs unchanged"*, *"deletion of any file other than"*, *"Any change to a \*\*ref\*\* is a stop"* and *"Permitted operations and nothing else"* **no longer occur**; the added anchors `6.4(2a)`, *post-publication expectation* and *working-tree file* **do**. A grep is not acceptance: **the bounded confirmation commissioned at §9 is what decides whether the application is faithful**, and EP does not certify its own amendment.

## 9. Changed paths and publication mechanics

**Eight paths** on `seaop/communication`, parented on the live tip **`dae87f3fd4c30bce84acd05637bc11dd9d868743`**:

| Path | Change |
|---|---|
| `.docs/assignments/N102-INSTALL-01-EX.md` | **modified** — r2 → **r3** (staged authority; verified catalogue rows for both lines; classification, channel and licence corrections; check 7 redefined; capability/proof distinction; `record_revision 6`) |
| `.docs/handoffs/HO-N102-INSTALL-01-EX.md` | **modified** — r2 → **r3** (matching; Phase P dispatch issuable, Phase I dispatch explicitly not) |
| `.docs/assignments/N102-CTRL-RECON-01-REV-CONFIRM-01.md` | **added** — r1, AUTHORISED (bounded confirmation, RC-1…RC-8) |
| `.docs/handoffs/HO-N102-CTRL-RECON-01-REV-CONFIRM-01.md` | **added** — r1, issuable |
| `.docs/reports/S51/ep-n102-readiness-completion/execution-report.md` | **modified** — r27 amendment banner + C-1/C-2 applied in §6.3, §6.4, §6.8, §8.1 |
| `.docs/state/streams/S51.yaml` | **modified** — rewrite at **`revision 6` / `record_revision 6`**; REV return consumed; `actor EX`; workspace `solo-ex-n102-install-01-prereq`; `next_action` = two serialised executable acts |
| `.docs/execution-plan.md` | **modified** — **r26 → r27** (new current-status paragraph; §4.12 P-6 aligned; new **§4.13**) |
| `.docs/reports/S51/ep-n102-install-prereq-02/execution-report.md` | **added** — this report (new slot) |

*(Eight paths in total: **five modified** — plan, state, installation assignment, installation handoff, proposal instrument — and **three added** — the confirmation assignment, its handoff, and this report.)*

**Deliberately not changed:** `N102-DIAG-01-EX` r3 and its handoff (still accurate and still the operative prepared records); `N102-CTRL-RECON-01-REV-READY-02` and its handoff (historical, preserved); the two earlier REV reports (preserved, **not rewritten**); `S14.yaml` and `S50.yaml` (no lawful need; `S50`'s recorded discrepancy stays as recorded); every historical report, product, test, workflow, contract and fixture path; the r26 report's **sections 1–5 and 10–17** (only the banner and the four amended locations changed).

**Publication mechanics.** Local Git only, **no direct API publication**: an isolated `GIT_INDEX_FILE` seeded from `dae87f3`, per-path blob hashing with `git hash-object -w` and `git update-index --add --cacheinfo`, a tree and commit built **on parent `dae87f3`**, and a **non-forced** push to `refs/heads/seaop/communication`. **No local ref, branch, index or working-tree file was moved.** The publication SHA and the remote readback are stated in the Owner return — **a file cannot attest its own publication**, so none is predicted here.


## 10. Workspace preservation and hygiene

- **Permanent workspace untouched.** `HEAD` stayed `b0541a2ae7d2a792bbd0a949d392f1a6b5ec6844` on `seaop/communication`; **no checkout, no `git restore`, no stash/reset/clean/rm/clone/worktree/export, no reconciliation**, no index refresh (every status read used `--no-optional-locks`). The five pre-existing deletions and the two untracked paths were **not touched**; `target/` was not written.
- **Every write was a read of pinned bytes first.** The five carried-over files were extracted with `git show dae87f3:<path>` and **verified byte-identical to their blob ids** (`git hash-object -t blob` matched `git rev-parse dae87f3:<path>` for all five) before any edit — so the amendment is provably applied to the published text, not to a stale local copy.
- **All authoring happened in run-owned scratch** (`.temp/solo-ep-n102-install-prereq-02/stage/`), so **the permanent working tree gained no file**. Files are UTF-8 without BOM and **LF-only** (verified: no `CR` in the amended proposal; the same convention was used for every new file).
- **Scratch removal** is performed before return with absence verification; **no system temp was used** and no unrelated file was touched.

## 11. Limitations, stated plainly

- **Observed this session:** the live tip and pins, the descendant-commit delta, local `HEAD`/branch/status, every catalogue row and version in §5, the bootstrapper-table rows and the `stable`/17.x link set, the byte-identity of the five staged copies, the LF-only property, the removal of the superseded phrases, and the `S51.yaml` parse + schema check (16 keys, 11 unique predecessors, 0 errors).
- **Supplied, not re-observed:** the r24 host facts (OS build `10.0.26300`; no `link.exe`/`cl.exe`/Visual Studio/`vswhere`/Windows Kits; toolchain installed but off PATH; elevation state) and the existence of the distinct Build Tools EULA in Microsoft's licence directory (verified at r25). **I did not re-inspect the host and did not open the licence directory.**
- **Not established, and no value claimed:** the bootstrapper's actual bytes, signature, hash or file version (**no download occurred**); the EULA's exact title/version; the installer's download size, install footprint or duration; whether Windows builds and links; whether ETW supplies the lifecycle evidence COND-D needs; and the **measured** cost of the ignored-tree inventory.
- **Not run:** no installer download or execution, no installation, no elevation, no build, test, lint, clippy, `fmt`, advisory scan, CI dispatch, N102 reproduction, ETW session, capability check, reconciliation, checkout switch, `git restore`, stash, reset, clean, clone or worktree.
- **Model observability:** not observable; nothing invented.
- **Scope discipline:** I did not redesign the installation route beyond what the verified evidence required, and I did not re-adjudicate any review.

## 12. Next route and Owner return

**Two executable local acts, independent, to be serialised in the one permanent root:**
1. **EX / `N102-INSTALL-01-EX` r3 — Phase P** (`.docs/handoffs/HO-N102-INSTALL-01-EX.md` r3, alias `solo-ex-n102-install-01-prereq`, slot `.docs/reports/S51/ex-n102-install-01-prereq/execution-report.md`, verified absent).
2. **REV / `N102-CTRL-RECON-01-REV-CONFIRM-01` r1** (its handoff, alias `solo-rev-n102-ctrl-recon-confirm-01`, slot `.docs/reports/S51/rev-n102-ctrl-recon-confirm-01/execution-report.md`, verified absent).

**Owner decisions genuinely outstanding — four, and no more:** (a) the **workspace route** A/B/C (route A becomes presentable only after the bounded confirmation returns `CONFIRMED`); (b) the **exceptional recovery-only** decision, separable and independently refusable; (c) **G-3b licence acceptance or a bounded written delegation**; (d) **only if the Owner intends it**, an explicit by-identity host re-determination. **No repeat approval is requested for installation or elevation.**

**Preserved unchanged:** the frozen budget and cut-offs; the approved elevated inbox ETW capture with no typed-error-only substitute; all seven binding AC4 conditions; `COND-A/C/D/F` as before, **COND-B blocked**, **COND-E blocked**; `N102-DIAG-01` **PREPARED — NOT AUTHORISED**; **S51 diagnostic attempt 1 unspent**; **M1-02 technical attempt 3 unspent** and its integration hold in force; the register at **38**; **D-Target and release Owner-reserved**.

**Publication:** local Git only, non-forced, parented on `dae87f3`; the resulting SHA and remote readback are reported in the Owner return accompanying this publication and are **not** predicted here.

