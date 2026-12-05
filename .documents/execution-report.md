# Execution report

**Work item:** R87 — actual native write/read confinement, symmetric artifact validation, and explicit remaining limitations.

```text
status=NATIVE_CONFINEMENT_AND_SYMMETRIC_VALIDATION_VERIFIED_MEDIA_EVIDENCE_NOT_ADVANCED
start_revision=f0d4704
verified_head=7b8fcb9
verified_run=47527240610
bootstrap=ancestor_safe_component_walk_linux_trusted_anchor
directory_identity=confined_create_verified_empty_no_atomicity_claim
collision=distinct_outcome_from_unsafe_path
symmetric_validation=one_declared_validator_for_assemble_store_load
name_sets=both_before_any_transfer
per_name_width=closed
native_negatives=10_linux_4_windows_executed
candidate_media_evidence=not_advanced
n102_gate=six_cases_still_green_transient_not_reproduced
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47527240610`** at `7b8fcb9`, all three jobs success
(`verify (ubuntu-24.04)`, `verify (windows-2025)`, `avif-reference-oracle`), including both Windows N102 gate steps.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `f0d470471d38cf46f88bbde62ad8460839dce12c` (verified R86) |
| `main` documentation synchronised at the start | `afcb476` |
| First attempt (clippy `E0277`/`E0308`/`E0004`) | `7f3b754` — run `47525685186` |
| Second attempt (two test failures) | `e877f5b` — run `47526290865` |
| R87 verified head | `7b8fcb9` |
| Diff scope | 4 files, +1153 / −241 |

**Evidence limitation, stated first, unchanged from R86.** This environment has the pinned
`1.99.1-x86_64-pc-windows-msvc` toolchain but **no linker**, so `cargo check`, `cargo build` and `cargo test` cannot run
here at all. `cargo fmt --all -- --check` (which needs no linker) is the only local gate, and it passed. Every compile,
every native execution and every assertion below comes from the hosted workflow; nothing here is a local result.

## 2. Native confinement — what is now enforced

**Ancestor-safe bootstrap (Linux).** `adopt_root` used to open the whole path with `O_NOFOLLOW` on the **final**
component only, so any ancestor could be a symlink and the kernel resolved the chain silently. It now walks the path one
component at a time: the anchor is `/` for an absolute path or the process working directory for a relative one, and each
component is opened relative to the previous descriptor with `O_NOFOLLOW | O_DIRECTORY`. No component of the chain can be
a symlink and every intermediate object must be a real directory. A `..` component, a repeated root and a non-UTF-8
component are refused rather than resolved.

**What it does not claim, and the report does not claim.** The walk is not atomic: a component could be renamed between
two steps, and the object reached is whatever the retained descriptor names at that moment. The enforced claim is the one
that matters afterwards — the final descriptor is the anchor for every later operation, no later operation resolves a
path, and no byte is read or written through a re-resolved ancestor.

**Directory identity boundary (Linux).** `create_directory_in` creates with `mkdirat`, opens from the retained parent with
`RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV` plus `O_NOFOLLOW | O_DIRECTORY`, and
then verifies **on the descriptor** that the directory is empty. Atomic `mkdir`/open is explicitly **not** claimed: a
substitution inside that window can only yield a different *empty* directory inside the same parent, reached without a
link, and the caller then uses that descriptor exclusively, so no byte is ever written into a location a path could later
redirect. Windows needed no change here: `NtCreateFile(FILE_CREATE)` returns the created handle directly, which the
accepted R81 evidence already covers.

**Collision is no longer conflated with an unsafe path.** A new closed outcome `NativeError::Collision` is produced by
every exclusive create that finds the name taken (`EEXIST` on Linux, `STATUS_OBJECT_NAME_COLLISION` on Windows). The
artefact store reports occupation as `ForeignRecord: root-exists` and a refused path as `Io: root-unsafe`, so the two
facts can no longer be mistaken for each other. The staging namespace keeps its accepted refusal — a name already
occupied where this process believed it had created a private shard namespace stays the registered unsafe-path refusal,
because there the occupation *is* evidence the namespace is not the one this store made.

**Windows reparse.** No code change was needed: `handle_facts` already refuses any opened object whose own `ReparseTag` is
non-zero, and the opener already passes `OBJ_DONT_REPARSE`. R87 adds the executed proof rather than the claim.

## 3. Symmetric artifact validation — one validator, three call sites

`validate_declared_v1` is now the **single** implementation of the artefact's cross-record invariants, and it runs in
three places with the same ordering, so the refusal a caller sees is the same whether it is writing, loading or
assembling:

- `assemble` — on a value that already holds bytes;
- `store` — **before a single file is created**, together with the per-page and per-payload byte bounds and the record
  count the loader enforces;
- `load_expecting` — on the parsed inventory, **before a single byte is transferred**.

It covers the required owner set (duplicates, missing, unrequired), duplicate owners and canonical URLs, duplicate and
orphan payloads, the media count, per-page duplicate content keys, the fixed digest spelling (64 lower-case hexadecimal
characters), the derived emitted URL, and record-to-payload MIME/length/digest agreement.

`exact_address_parts_v1` is the one address check, used by all three, and it now also enforces a canonical path grammar:
a dot segment, an encoded delimiter (`%2E`, `%2F`, `%5C`, `%00`), a trailing slash, a doubled slash, a query, a fragment, a
backslash or a control character is refused — on top of the R86 exact origin and base equality it already enforced.

**Both retained name sets are decided before any transfer.** The payload directory and its name set are now enumerated
next to the root name set, so a missing payload or an unexpected entry is refused without a single Page byte having been
read. Previously a bad media set was only discovered after every Page had been transferred.

**Per-name width closed.** `parse_dir_records` now refuses any single entry wider than
`MAX_LISTING_SINGLE_NAME_BYTES_V1`, and the whole-listing budget is derived as `entries × that width`, so the per-name
bound and the whole-list bound cannot disagree. `MAX_LISTING_NAME_BYTES_V1` and the accepted capacity, the derived
budget, the early expected digest and the six-case N102 gate are all preserved unchanged.

## 4. Executed evidence

Native, real filesystem, **Linux** (`source_read_native::confinement_proofs`), all `ok` in `47527240610`:

- `an_ancestor_symlink_is_refused_by_the_bootstrap_walk` — a symlinked ancestor is `Unsafe`, and the control adoption of
  the same leaf through real directories still succeeds, which is what makes the refusal attributable to the link.
- `an_absent_ancestor_is_absent_and_never_created`, `a_climbing_bootstrap_path_is_refused`,
  `a_regular_file_is_not_adoptable_as_a_root`.
- `a_created_directory_is_empty_and_a_second_create_is_a_collision` — the created handle lists empty, a taken name is
  `Collision`, a prefilled occupied directory is not written into and its foreign payload survives byte-identical.
- `a_second_create_of_one_payload_name_is_a_collision` — the first payload survives unchanged.
- `a_multi_component_or_dot_name_is_refused`, `a_fifo_is_refused_without_blocking` (real `mkfifo`),
  `a_symlinked_leaf_is_refused` (with the real name in the same directory still served as control),
  `a_hardlinked_payload_reports_two_links` (`links = 2` observed on the handle).

Native, real handles, **Windows** (`windows_confinement_proofs`), all `ok`: `a_regular_file_is_not_adoptable_as_a_root`,
`a_directory_is_not_a_leaf`, `a_reparse_point_root_is_refused` (a real directory symlink is refused while the real
directory is adoptable), `a_second_create_is_a_collision`.

Artefact level, both hosts, all `ok`:

- `a_payload_with_a_second_link_outside_the_store_is_refused` — the second link is created **outside** the store, so no
  name set changes and the refusal can only be the payload handle's own link count.
- `a_store_with_an_absent_parent_is_refused` — `Io`, detail begins `adopt-parent:`, and no component is created.
- `a_foreign_sentinel_is_never_removed_or_overwritten` — an unrelated file survives a successful store **and** a refused
  one, the refused store names `root-exists`, and the store it did write still loads.
- `a_root_beneath_a_symlinked_parent_is_refused_as_unsafe` (Unix) — refused at the bootstrap stage, not as occupation, and
  nothing is created through the link.
- `a_non_canonical_canonical_path_is_refused` — six cases: `..`, `.`, `%2E%2E`, `%2F`, a query and a fragment, each with its
  own token.
- `a_record_with_a_malformed_digest_is_refused`,
  `an_over_wide_name_and_a_cumulative_listing_excess_are_refused` — an over-wide name is refused, the stated width is
  accepted, and two distinct buffers whose **sum** exceeds the entry bound are refused while a per-buffer budget would
  have accepted both.

`cargo fmt --check` (local), `cargo clippy --workspace --all-targets --all-features -- -D warnings`, the full
`cargo test --workspace --all-targets --locked` step, the architecture checker and every prior N-gate passed on both
hosts. Two iterations failed and were repaired forward, not by weakening an assertion: a missing `Debug` derive plus two
tuple destructures and two now-non-exhaustive Windows matches, then a cumulative-listing case that tripped the
duplicate-name refusal instead of the bound and a staging-namespace expectation I had disturbed.

## 5. N102 — gate preserved, transient still unresolved

The six-case Windows gate and the bounded per-branch diagnostics are unchanged and still green: `n102_01`–`n102_04`,
`n102_05` (one accurate line per refusal branch), `n102_06` (three repeatable observations, `refusals=0`), and the
12-run event-identity repeatability step. The underlying transient was **not** reproduced in any of the three runs of
this work item, so nothing new was learned about it and no retry, weakening or speculative fault machinery was added. The
`current-exe` and `probe` branches remain unforced by the existing tests, as the plan anticipated.

## 6. Unmet acceptance criteria

1. **Remaining candidate media and representation evidence was not advanced at all.** After the primary native boundary
   work there was no budget left in this run, so nothing was added for: an actual Unicode route (as opposed to the IDNA
   host R86 proved), a sensitive spelling, an alias, a revision mismatch, distinct selected locators and body markers for
   repeated ids, independently expected key/bytes/MIME/length/digest/geometry/allocation/count/pin, ordered associations
   and source metadata, `candidate.shared_allocation`, or mixed catalogue deletion. R86's diversity fixtures remain the
   newest evidence in that area.
2. **Cross-device is not proved.** `RESOLVE_NO_XDEV` is requested on every confined open and create, but constructing a
   mount-point negative unprivileged on the runner is not possible here, so there is no executed cross-device case. That
   is a documented limitation, not a silent skip.
3. **The substitution window is narrowed, not removed.** `mkdirat` followed by `openat2` remains non-atomic; the enforced
   claim is that the retained handle names an empty directory reached without a link, and that every later write uses that
   handle. The same applies to the bootstrap walk: a component renamed mid-walk is not detected, but is also never
   consulted again.
4. **Store-side symmetry is defence in depth, not an independently reachable path.** `store` applies the same declared
   validation before creating anything, but a value that would fail it cannot normally be constructed through the public
   API either, so the pre-creation pass is exercised only indirectly. No test claims otherwise.
5. **Unchanged and still open:** the private non-root coordinate collision, the reserved-grammar proof, alias and
   public-unlisted separation, `LegacyEnvelopeValue`/`LegacyAdd`, slot/exposure/origin/operation/source-output
   provenance, exact physical mapping and no-overwrite, independent candidate framing for preferred-owner/R46
   hidden/nondefault/twin roots, the retained Platform catalogue/source/root and opened-close revision/root/pin, exact
   approved parsed catalogue and no-refs, Entity namespace, body mutation and presence, catalogue replacement,
   foreign/absent root, the r58 exact causes and Platform counters, typed public locations, the separate pure
   CommonMark/admitted GFM C1 oracles, direct Markdown media, unlisted direct delivery, JSON modules, background
   presentation and transport.
6. The inventory remains profile `v4`; nothing is deployed, so no migration was written.
7. No merge, activation, publication, deployment or release exists, and none was attempted. The technical branch
   `solo-wo-118-avif-v4-r01` remains unmerged at `7b8fcb9`.
