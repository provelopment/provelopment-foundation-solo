# Execution report

**Work item:** R112 — the demonstrated Windows cause, secure persistent creation, and representation evidence.

```text
status=TWO_HOST_GREEN
start_revision=1c653f387f38281d1dd4a4bb0d6b2f32ac0f59c0 (accepted, run 47999366785)
revision=5236404 (solo-wo-118-avif-v4-r01)
hosted_green=48026326632 verify(ubuntu-24.04)=success verify(windows-2025)=success avif-reference-oracle=success
narrow_increment_alone=d5bee4f run 48024893654 success (verified before persistent creation changed)
superseded_red=48025646460 (unsafe-boundary rationale count only; no behavioural failure; fixed in 5236404)
merge=false
```

## 1. The demonstrated cause, corrected and independently verified

The withdrawn implementation passed `Sid::copy_within(words.as_ptr().cast(), 0, size)`. That function reads its bounds as **absolute addresses**: the lower bound became address zero and the upper bound became a length, so the SID's own address was always above the end and the copy returned `None`. Every well-known SID therefore failed, token authority was built without its privileged and trusted principals, and each descriptor was judged foreign **before any file was created**. The access mask was not the cause, as the Owner's evidence established.

The bounds are now the allocation's own address and that address plus the size `CreateWellKnownSid` actually reported, the returned-size and capacity checks are unchanged, and the unbounded `Sid::copy_from` is retired.

Verified **alone, first**: `d5bee4f` carried only this change and run `48024893654` was **green on both hosts**, exercising the existing well-known SID, token-authority, synthetic-ACL and native controls before persistent creation was touched.

## 2. Secure Windows persistent creation (delivered)

- **Created-file authority before a writable handle escapes.** `create_file_in` judges the descriptor the new entry actually received, from its own handle, and only then returns it. Inheritance is not trusted to have produced the required authority.
- **Checked cleanup.** A refused entry is unlinked through the handle that created it and the result is **checked**: a refused unlink is surfaced as its own refusal (`NativeError::Unsafe`), never ignored, and no handle is handed over either way.
- **Staging preserved.** The persistent form is a separate entry point (`create_relative_detachable`) differing from `create_relative` only by one right, `DELETE`, applied through the shared creation body. Staging keeps its exact mask and `FILE_DELETE_ON_CLOSE` behaviour, which is why the accepted staging and store suites are unaffected.
- **Scoped anchor `READ_CONTROL`.** The one handle opened by a path now carries `READ_CONTROL`, so the authority of the directory a create is relative to can be judged from it.

Native evidence on a real filesystem, not synthetic ACLs:

- `r112_01` — a real directory made private by a protected DACL granting only its own owner (owner SID copied through the bounded mechanism) accepts a real file; the bytes written through the judged handle are the bytes on disk and the entry is kept.
- `r112_02` — a real directory carrying an inherit-only grant of write authority to `Everyone` refuses the create with `UntrustedParent` **before** any entry exists, and the directory listing is empty afterwards.
- `r112_03` — the cleanup result is checked: a refused unlink is reported and the entry stays; an allowed unlink removes it. Both are observed through the directory handle, because the created handle shares nothing at all and a path query would be refused for that reason.

Preserved: exclusive relative creation, owner/token bounds, accepted ACL containment and corrected fixtures, privileged exclusions, and the now-accepted same-byte catalogue replacement refusal (`r109_02`), not repeated.

## 3. Representation (advanced)

`r110_01` now also proves **post-reload body exclusion**: after the authored sources are deleted and the artefact reloads, the whole store is walked, every stored file is read, and no byte sequence in it reproduces the authored markdown body. The number of files actually examined is reported, so the check cannot pass vacuously.

## 4. Verification executed

Local: fmt clean; workspace clippy 0; **Windows-target** clippy 0 for `solo-adapters` all targets **and** `solo-cli` tests; `unsafe_boundary` 22 pass; architecture fixtures 35; adapters lib 166 with only the five documented `snapshot_proofs` reflink cases failing on this host; whole-path suites remain hosted-only (`r110_01` refuses locally at candidate unification for the known fixture-filesystem reason, before any assertion of this round runs).

Hosted at `5236404`: run `48026326632` — **all three jobs success**, including every accepted Windows suite alongside the three new native proofs.

## 5. Explicit remaining limitations

1. The created-descriptor refusal is defence in depth: it is exercised by the checked-cleanup proof (`r112_03`) rather than by a native fixture that forces a foreign descriptor onto a child of a private parent, which inheritance does not make reachable.
2. Alias/visibility residuals remain: an invalid-locale negative, repeated-ID selected locators, public/unlisted discovery and alias separation beyond `r47_02`, and the unsupported required-unlisted exact refusal.
3. Opening-side `catalogue-unavailable` counters and a dedicated closing model-mismatch case remain unseparated.
4. SAFETY rationales were added to every unsafe block in the native module, including pre-existing blocks that previously relied on a nearby note; the gate requires one per block and the additions are rationale text only.
5. Local-only limits unchanged: the five `snapshot_proofs` reflink cases and the hosted-only `cargo deny` gate.

No external financial-market acquisition, merge, activation, publication, deployment or release exists, and none was attempted. `5236404` is verified, not accepted.
