# OWNER DECISION — D-ETW-R4-01 — one further bounded operational ETW prerequisite session under `N102-ETW-PREREQ-02`

**Status: AWAITING OWNER DECISION — NOT ASKED BY SILENCE, NOT INFERRED, NOT EXECUTED.** This instrument asks **one** question. It grants **no** authority by its existence, **no** diagnostic authority, **no** permission to elevate and **no** capture allowance. **Nothing in the product programme waits on the answer**, and no product order is blocked by it.

## 1. Why you are being asked, stated plainly

The ETW prerequisite exists for one narrow purpose: to prove that this host can capture a process start and stop for a single stimulus, so that the N102 diagnostic has a trustworthy observation mechanism. It is a **verification prerequisite for a diagnostic investigation**, not product work.

It has now been attempted twice and has consumed **two** operational starts that you authorised:

- **r2** demonstrated the capability technically but its independent confirmation returned **`NOT CONFIRMED`** on evidence completeness (`EC-2`) and disclosure minimisation (`EC-7`).
- **r4** produced **both** authoritative elevated inventories and satisfied **`EC-7`**, but the **single stimulus was never launched** (`EC-4` NOT RUN) and provider-list coverage was incomplete (`EC-2` NOT PASS).

In both cases the **host and the authorised configuration worked**: the session started and stopped with exit 0, well inside both bounds. The failures were in the **harness that coordinates the run** — a fixed 120-second readiness window against an inventory that actually took about 151 seconds, no completion handshake, a start still issued after the run's own gate had already recorded failure, and a name extraction that never queried sessions whose names overflow the `logman` column.

**Those defects are now being fixed as engineering, with regression tests**, in the order `N102-ETW-PREREQ-02` (`.docs/assignments/N102-ETW-PREREQ-02-EX.md`). **No start is consumed by that work** and it needs nothing from you.

After the harness is accepted, one further session would be needed to produce the missing evidence. **That is the only thing this instrument asks about.**

## 2. The exact question

**Do you authorise ONE further bounded operational ETW prerequisite session, under the corrected harness, for the sole purpose of producing the mandated evidence — the complete authoritative elevated before/after session inventories, and a decoded `ProcessStart`/`ProcessStop` pair for a single stimulus with `ExitStatus 7` — with one start attempt and no retry?**

**Scope of the question, and nothing wider:** not diagnostic execution; not a build; not a subject; not T0; not a repetition; not the diagnostic clock; not a standing capture authority; not any change to the provider, keyword, level, tools or bounds; not any payment.

## 3. Exactly what would be authorised, if you answer APPROVE

- **One** session, **one** start attempt, **no retry** of any kind. A failed start is a stop and a report, not a second attempt.
- Provider **`Microsoft-Windows-Kernel-Process`**, keyword **`0x10`** only, explicit level **`win:Informational`**, events 1 and 2 only.
- **One** stimulus: `C:\Windows\System32\cmd.exe /c exit 7`. **One** stop. **One** decode.
- Session **≤ 90 seconds**; trace **≤ 32 MB** circular.
- **One** elevation, used only for start, stop and the two authoritative inventory reads, returning to non-elevated. No persistent elevation, service, scheduled task, registry or environment change.
- Both authoritative elevated inventories published **in full**, and **only** the stimulus lifecycle rows: no unrelated process identifier, no incidental executable name, no unrelated process pair, no command lines beyond the single stimulus, no user or account name, no host name, no private path.
- **No** compilation, **no** diagnostic attempt, **no** build, **no** repetition, **no** clock, **no** subject materialisation, **no** integration, **no** product change.
- **Zero additional expenditure.**

**Owner approval would not itself execute the session.** A separate EP authorisation on the corrected instrument is still required, and an independent REV confirmation follows the session.

## 4. What happens if you REFUSE

The ETW capability route **ends on current evidence**. `C2` remains unsatisfied, the N102 diagnostic does **not** execute, and `M1-02` stays held against integration while the mandatory Windows N102 gate remains unsatisfied and unweakened.

**Product delivery is unaffected.** `M1-03` and the M1/M2 product chain proceed regardless, because the N102 dependency has been removed from the M2 milestone. `M1-02` would then need a different, separately authorised route to closure, and EP would bring you a bounded proposal rather than repeat this request.

## 5. Decision template — select exactly one

```
OWNER DECISION — D-ETW-R4-01 (N102-ETW-PREREQ-02)

Decision — select exactly one:
[ ] APPROVE — one further bounded operational ETW prerequisite session under the
    corrected harness, exactly as specified in
    .docs/decisions/N102-ETW-PREREQ-02-OWNER-DECISION.md and plan section 4.25.3.
[ ] REFUSE — no further ETW session is authorised; the ETW capability route ends
    on current evidence.

Limits that apply if APPROVE: ONE session; ONE start attempt; NO retry; the provider,
keyword, level, events, single stimulus, session and trace bounds, single elevation,
full authoritative inventories and stimulus-only disclosure stated at section 3;
zero additional expenditure; NO diagnostic attempt, build, repetition, clock, subject
or T0. It does NOT authorise the diagnostic, any further session, any persistent
configuration change, integration, release or product change. A separate EP
authorisation is still required before execution, and an independent REV confirmation
afterwards.

Owner: ______________________________   Date: ____________________
```

## 6. No presumption

EP has **not** preselected an answer. Absence of a decision is recorded as **AWAITING OWNER DECISION**. No approval is inferred from silence, from the earlier `D-ETW-R3-01` approval, from S52 closure, or from the existence of this instrument. **The previous approvals authorised one session each and are fully consumed; they do not extend here.**

**Sequencing, so you are not asked to spend a start on an unfixed harness:** the corrected harness is built and independently reviewed **first**. The answer is acted on only once the harness is accepted and the corrected instrument carries its own EP authorisation. Answering now executes nothing.

**Model declaration (verbatim):** `MODEL RECOMENDED: deepseek-v4.1-flash`

