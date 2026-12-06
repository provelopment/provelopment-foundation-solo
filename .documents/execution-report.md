# Execution report

**Work item:** R97 — Windows parent authority corrected, Ubuntu verified, Windows still refusing; inventory not delivered.

```text
status=WINDOWS_ENFORCEMENT_IMPLEMENTED_NOT_ACCEPTED
start_revision=ecf7f7e
linux_failure_class=architecture_guard_refused_offset_of_macro
windows_failure_class=held_handle_missing_READ_CONTROL_then_legitimate_parent_refused
linux_verified_head=dfd2013
linux_verified_run=47643304746
windows_head=dfd2013
windows_run=47643304746
two_host_verification=NOT_ACHIEVED
semantic_inventory=not_delivered
merge=false
```

Run **`47643304746`** at `dfd2013`: `verify (ubuntu-24.04)` **success**, `avif-reference-oracle` success,
`verify (windows-2025)` **failure**. The last *two-host* verified head remains `73b8167` (run `47618368888`).

## 1. The R96 diagnosis was wrong and is corrected

I had claimed the Linux job failed because Windows ACL enforcement ran there and refused the store. That was false.

- **Linux failed the architecture guard.** The guard is a source/AST authority with an audited macro allowlist
  (`crates/solo-cli/tests/architecture_checks/source.rs`), and `std::mem::offset_of!` is not on it, so the change was
  refused as an unaudited macro. Nothing Windows-specific executed on Linux.
- **Windows failed because the held directory handles never requested `READ_CONTROL`.** `open_relative` asked for
  `FILE_READ_DATA | FILE_READ_ATTRIBUTES | SYNCHRONIZE`, which lists a directory but cannot read its descriptor, so
  `GetSecurityInfo` could not run and the decision failed closed — correctly, but for the wrong reason, and for every
  create including legitimate ones.

Both causes are now corrected rather than papered over with a dispatch seam: the Windows implementation stays exactly
where it was, inside the platform module.

## 2. What was corrected

- **No unaudited macro.** The SID offset is a documented constant (`ACE_HEADER` 4 bytes + access mask 4 bytes = 8, already
  four-byte aligned for the SID), and the architecture self-test passes with 29 cases.
- **Bounded, aligned descriptor parsing.** Every ACE is validated before its SID is touched: declared size at least 16
  bytes, a multiple of four, and no larger than the ACL's own `AclBytesInUse`. A malformed ACE is `None` — never agreement.
- **The authority is readable.** `READ_CONTROL` is requested with every relative open and on the created child, so the
  descriptor of the held parent *and* of the entry just created can both be judged.
- **Created descendants are safe.** `created_security_authority` judges the descriptor the new directory actually received
  before the caller is handed the handle.
- **Honest outcomes.** An unreadable authority is `Unsupported`, a foreign grant is `UntrustedParent`; neither is reported
  as policy when it is only an access failure.
- **Trusted principals extended correctly.** `CREATOR OWNER` and `OWNER RIGHTS` are trusted because they name the object's
  owner, which the audit already requires to be this process's own token user.

## 3. Executed evidence

**Ubuntu 24.04 (green, `dfd2013`)**: architecture guard self-test `self-check=passed cases=29`; `solo-adapters` lib
`artefact` tests 41 passed; the new Windows source typechecks for the Windows target with tests
(`cargo check --target x86_64-pc-windows-msvc -p solo-adapters --all-targets`, clean); workspace clippy with
`-D warnings` clean; locked formatting clean.

**Windows 2025 (red, `dfd2013`)**: `publication_artefact::artefact_tests` still refuse at `store`, so the parent-authority
audit continues to refuse a legitimate test parent. The `CREATOR OWNER`/`OWNER RIGHTS` extension was **not sufficient**,
and I did not isolate the remaining trustee or inheritance case before the round ended.

## 4. Not delivered

1. **Windows enforcement is not accepted.** It compiles, it is bounded and fail-closed, and its refusal is honest — but
   universal refusal is not security functionality, and the three discriminating cases (private positive, foreign write,
   inherit-only) have **never executed successfully on a Windows host**.
2. **Two-host verification is not achieved** for this head.
3. **Semantic publication inventory validation is not delivered**: matching-anchor malformed declaration refusal,
   malformed-record versus expected-digest precedence, and the bounded inventory-size refusal before root creation are all
   still open. The round was consumed by correcting the R96 misdiagnosis and by the Windows authority.
4. Bounded acquisition residuals and the remaining representation/media evidence were not advanced.

## 5. Exact next step

Read one store refusal's `NativeError` on the Windows host and dump the ACE list of the parent and of the created child
(trustee SID, mask, inherit flag) for that fixture. The remaining refusal is almost certainly a trustee the audit does not
trust — the runner profile's inherited `Authenticated Users` or `INTERACTIVE` write ACE is the prime candidate — and it must
be decided as *authority*, not by widening the trusted set: either the store's parent must be made private by construction
(as the R97 fixtures now do) or the audit must refuse and the product must say so. Only then take the inventory obligation.

No merge, activation, publication, deployment or release exists, and none was attempted.
