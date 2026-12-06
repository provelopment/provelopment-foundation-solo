# Execution report

**Work item:** R96 — Windows held-parent security authority attempted and reverted; semantic inventory not delivered.

```text
status=NO_PRODUCTION_ADVANCEMENT_LANDED
start_revision=73b8167
verified_head=73b8167
verified_run=47618368888
windows_attempt=3164a52_reverted
discriminating_windows_cases=not_executed
semantic_inventory=not_delivered
merge=false
```

The branch carries the verified R95 content again (`ecf7f7e`). The last verified run remains **`47618368888`** at
`73b8167`: `verify (ubuntu-24.04)`, `verify (windows-2025)` and `avif-reference-oracle` all success.

## 1. What was built, and why it was withdrawn

A real Windows held-parent security authority was implemented at `3164a52`. The descriptor of the **held parent handle**
is read with `GetSecurityInfo`; the owner must be this process's own token user; and no allow-ACE applying to the object
may grant a write-family right (write data, append, EA, attributes, delete, delete-child, write-DAC, write-owner, generic
write or all) to a principal other than the token user, LocalSystem or the built-in Administrators. The **inherit-only**
half of the same descriptor is judged too, so a parent whose descendants would inherit a foreign write grant is refused
**before** the create rather than after the child exists. An unreadable descriptor, an absent DACL or a null DACL all
refuse; nothing is assumed. Three native fixtures were written to build exactly the states they judge, through `icacls`.

Run **`47632688132`** at `3164a52` failed on **both** hosts: `publication_artefact::artefact_tests` refused with
`PublicationArtefactRefusalV1 { kind: Io, detail: "parent-untrusted" }`. The check reached the accepted **Linux** store
path instead of staying inside the Windows create, putting an accepted milestone at risk, so the change was **reverted**
at `ecf7f7e` rather than carried unverified. The implementation stays in branch history for a correctly scoped re-landing.

## 2. Not delivered

1. **Windows trusted-parent enforcement is not landed**, and no native Windows case was executed. Re-landing needs a
   Windows-only seam with its own unit evidence before any shared create path calls it.
2. **Semantic publication inventory validation is not delivered**: matching-anchor malformed declaration refusal,
   malformed-record versus expected-digest precedence and the bounded inventory-size refusal before root creation remain
   open. The round was consumed by the first obligation and its regression.
3. Bounded acquisition residuals and the remaining representation/media evidence were not advanced.

## 3. Preserved

R95 root identities and authoritative catalogue parsing, R94 physical identity interfaces, R93 guards, R92 route
evidence, R90/R89 delivery and pin evidence, native confinement, inventory bounds, resolver contracts and every security
gate are intact, because the branch head is the verified R95 content.

## 4. Assessment

No accepted production advancement landed this round. Both primary obligations were assigned; the first was implemented
and then withdrawn when it proved to reach an accepted Linux path, and the second was not started. The next round should
take the Windows authority alone, behind a Windows-only seam with unit evidence unreachable from the Linux create, and
then take the inventory validation.

No merge, activation, publication, deployment or release exists, and none was attempted.
