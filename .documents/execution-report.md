# Execution report

**Work item:** R98 — the Windows parent authority is established from held-descriptor evidence and **two-host verified**.

```text
status=WINDOWS_PARENT_AUTHORITY_VERIFIED
start_revision=dfd2013
verified_head=02437a8
verified_run=47647349540
verify_ubuntu_24_04=success
verify_windows_2025=success
avif_reference_oracle=success
architecture_guard=pass
semantic_inventory=not_delivered
merge=false
```

Run **`47647349540`** at **`02437a8`** is green on every job: `verify (ubuntu-24.04)`, `verify (windows-2025)` and
`avif-reference-oracle`. This is the first two-host green since the R95 baseline `73b8167`, and it restores every Windows
persistence milestone that has been red since R96.

## 1. The exact refusal, established from the descriptor itself

The refusal now names itself. One held-descriptor dump from run `47645265215` (`eb3767d`, Windows) is the whole finding:

```text
r98_authority parent-object status=0 owner=S-1-5-32-544 user=S-1-5-21-...-500 owner_is_user=false dacl_present=true
r98_authority parent-object ace=0 type=0 flags=0x13 size=20 aligned=true mask=0x001f01ff trustee=S-1-5-18 class=local-system
r98_authority parent-object ace=1 type=0 flags=0x13 size=24 aligned=true mask=0x001f01ff trustee=S-1-5-32-544 class=administrators
r98_authority parent-object ace=2 type=0 flags=0x13 size=36 aligned=true mask=0x001f01ff trustee=S-1-5-21-...-500 class=token-user
```

`GetSecurityInfo` **succeeded** (`status=0`), so the refusal was never an authority-read failure — the `READ_CONTROL`
correction from R97 worked. Every ACE is type 0 (access-allowed), four-byte aligned, sanely sized, inherited (`0x13`), full
control, and every trustee classifies as the process's own. **Nothing foreign is granted.** The single failing fact was
that the object's owner is `S-1-5-32-544` (BUILTIN\Administrators) rather than the user SID.

## 2. What was corrected, from that evidence and nothing else

- **Ownership by the authority this process actually holds.** Ownership is accepted for the principals the trustee audit
  already classifies as the process's own — the token user, `LocalSystem` and `Administrators` — and refused for a foreign
  owner and for the placeholder `CREATOR OWNER`/`OWNER RIGHTS` SIDs, which never name a real owner. No *trustee* was added:
  the trusted set is unchanged, and the classification that already judged trustees now judges the owner too.
- **A refusal names its cause.** `parent-object`, `parent-inherited`, `parent-unreadable`, `created-object` and
  `created-unreadable` are distinct, so a parent refusal is never confused with a created-descendant refusal, and an
  unreadable authority reports `Unsupported` instead of posing as a policy decision.
- **Unsupported ACEs fail closed.** Object and callback ACE types (5–12) do carry grants, in a form whose object-type GUIDs
  and callback conditions this boundary does not parse, so they are now `Unsupported` rather than silently skipped. Deny,
  audit, alarm, mandatory-label, resource-attribute and scoped-policy ACEs carry no discretionary grant and remain left to
  the ACL's own ordering.
- **Checked, aligned, bounded parsing.** One `SAFETY` rationale per unsafe block — the unsafe-boundary guard counts them,
  and it was failing on Ubuntu for exactly that reason, which is why `63f648b` was red on both hosts. Every ACE is validated
  for a minimum size of 16 bytes, four-byte alignment and containment in `AclBytesInUse` before its SID is read, and the
  SID offset is a derived constant.
- **Security-read access and enforceable descendant authority.** `READ_CONTROL` is requested with every relative open and
  on the created child, so both descriptors can be judged; the descriptor a new directory actually received is judged
  before the caller is handed it, which makes the descendant rule enforceable rather than advisory.

## 3. The fixtures now discriminate

The private fixture builds the state it judges: inheritance removed, full control for the token user and `LocalSystem`
only. The foreign negative grants `Everyone:(W)`; the inheritance negative grants `Everyone:(OI)(CI)(IO)(W)` — genuinely
inherit-only, so it changes nothing on the directory itself and everything to a child created inside it, which is exactly
the case the inherited half exists for. Both negatives assert refusal **and** that nothing was created. All three execute
green on Windows in `47647349540`, alongside the whole `publication_artefact` store suite that had been red since R96.

Two fixture defects were found and fixed on the way: `icacls /setowner` is refused on the hosted runner, and a trimmed
argument list had dropped the `/grant:r` switches so every fixture was rejected before it applied anything.

## 4. Executed evidence

| Gate | Result |
|---|---|
| `verify (ubuntu-24.04)` @ `02437a8` | success — architecture guard, unsafe-boundary guard, locked fmt, clippy `-D warnings`, full suite |
| `verify (windows-2025)` @ `02437a8` | success — including the three discriminating ACL cases and the artefact store suite |
| `avif-reference-oracle` @ `02437a8` | success |
| `cargo test -p solo-cli --test unsafe_boundary` (local) | 22 passed |
| `cargo test -p solo-cli --test check-architecture -- --self-test` (local) | `self-check=passed cases=29` |
| `cargo test -p solo-adapters --lib artefact` (local, Linux) | 41 passed |
| `cargo check --target x86_64-pc-windows-msvc -p solo-adapters --all-targets` (local) | clean, no warnings |

The branch carries `dfd2013` → `eb3767d` (evidence) → `63f648b` (owner rule, ACE fail-closed) → `5d54f35` (guard rationale)
→ `02437a8` (fixture switches). Nothing was reverted, and no accepted milestone was weakened.

## 5. Explicit remaining limitations

1. **Semantic publication-inventory validation is not delivered.** Still open: refusal of a malformed declaration sharing
   the matching anchor **before** the payload is read, malformed-record versus expected-digest precedence, and a bounded
   inventory-size refusal **before** root creation. This round was consumed by establishing and correcting the Windows
   authority, as instructed.
2. **Ownership accepts the Administrators group.** Evidence-based, and it does not widen the trusted trustee set — but on a
   host where the object's owner is Administrators and the DACL is compliant, the object is treated as private. An
   administrator can take ownership regardless, so this is a documented decision rather than a hidden one.
3. **The descriptor dump prints only on refusal.** A green run therefore emits no `r98_authority` lines; the evidence in
   §1 comes from the red run that produced the finding, not from the green run that followed.
4. **Local-only limits unchanged:** `cargo test -p solo-cli --test governed_v2_package` cannot run locally
   (`catalogue-unavailable`), so governed evidence is CI-only, and `cargo test -p solo-adapters --lib` locally fails the five
   reflink `snapshot_proofs` that pass on the hosted runners.

## 6. Next

Take the inventory obligation from the canonical WIP plan: the matching-anchor malformed declaration refused before the
payload, malformed-record versus expected-digest precedence, and the bounded inventory-size refusal before root creation —
each with a discriminating negative, verified on both hosts. The bounded acquisition residuals and the remaining
representation/media evidence stay behind that.

No merge, activation, publication, deployment or release exists, and none was attempted.

