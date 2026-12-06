# Execution report

**Work item:** R88 — close the remaining artifact boundary (trusted write parent, created-directory identity, Windows
intermediate reparse, symmetric pre-creation validation) and advance independent candidate-media evidence.

```text
status=TRUSTED_PARENT_CREATED_IDENTITY_AND_SYMMETRIC_VALIDATION_VERIFIED_MEDIA_EVIDENCE_ADVANCED
start_revision=7b8fcb9
verified_head=71f922a
verified_run=47533545403
write_parent=private_parent_required_before_any_create
created_identity=name_must_name_the_object_empty_substitute_is_foreign
windows_bootstrap=component_walk_intermediate_reparse_refused
cross_device=bootstrap_selects_filesystem_descendant_NO_XDEV_refused
inventory_limit=pre_creation_symmetric_with_loader
route_validation=authoritative_decode_encode_equality
framing_mime_digest=shared_by_assemble_store_load
linux_per_name_width=closed
windows_record_alignment=8_byte_advance_and_buffer_cleared
final_consistency=bounded_second_look_not_a_snapshot
candidate_media=independent_key_bytes_mime_length_digest_allocation_catalogue_deletion
n102_gate=six_cases_still_green_transient_not_reproduced
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47533545403`** at `71f922a`, all three jobs success, including both
Windows N102 gate steps.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `7b8fcb926b9df61241789907dbc8af38de922a4f` (verified R87) |
| `main` documentation synchronised at the start | `3c9e9d0` |
| Attempt 1 — lint: `E0308` ×2, `E0004` ×3 | `2447a81` — run `47530348041` |
| Attempt 2 — lint: `verify_name_identity` never used | `219357a` — run `47531126805` |
| Attempt 3 — lint: dead code, `UntrustedParent` never constructed | `3c48e40` — run `47531698423` |
| Attempt 4 — lint: `type_complexity`; then four test failures | `5443ed6` — run `47532314533` |
| Attempt 5 — two remaining test failures | `910107d` — run `47532944675` |
| R88 verified head | `71f922a` |
| Diff scope (six files) | +961 / −122 |

**Evidence limitation, stated first, unchanged from R86/R87.** This environment has the pinned
`1.99.1-x86_64-pc-windows-msvc` toolchain but **no linker**, so `cargo check`, `cargo build` and `cargo test` cannot run
here. `cargo fmt --all -- --check` (which needs no linker) is the only local gate and it passed. Every compile, every
kernel answer and every assertion below comes from the hosted workflow.

## 2. The trusted write parent and the created-directory identity

**A private parent is now required, and refused before anything is created.** `create_directory_in` `fstat`s the
retained parent and refuses with a new outcome, `NativeError::UntrustedParent`, when group or other **write** bits are set
— before `mkdirat`, so no entry exists to clean up. The trust model is stated once, in the code and here: with no group or
other write bit, only that directory's owner (or a privileged process) can create, rename or remove an entry inside it,
which removes the *other-user* substitution race from the create window. A **same-identity** concurrent actor — another
process as the same uid, or root — remains outside this model, which is why the identity agreement below exists and why
that residue is stated rather than implied.

**An empty substitute is still a foreign object.** The create now ends by requiring the name to still name **the object it
opened**: `(st_dev, st_ino)` of the name as the parent resolves it must equal the descriptor's own `fstat`. Emptiness was
what R87 proved; identity is what actually distinguishes our object from someone else's, and an attacker's *empty*
directory is refused exactly like a non-empty one. The check is not claimed to be atomic: `mkdirat` and the following
`openat2` remain two calls, and a substitution that lands *before* the open yields a handle to the substitute — which is
then the object the name names, is empty, is inside the retained parent, and is the only object every later write goes
through. No byte is ever written through a re-resolved path.

**Windows refuses intermediate reparse traversal, not just a final one.** `CreateFileW` on a whole path follows a reparse
point in any *intermediate* component; only the final one carried `FILE_FLAG_OPEN_REPARSE_POINT`, so adopting
`…\link\inner` silently traversed the link. `adopt_root` is now the Windows counterpart of the Linux walk: the anchor
(drive root, UNC share root, or the working directory) is opened once, each remaining component is opened **relative to
the handle the previous step produced** with `OBJ_DONT_REPARSE`, and each object's own `ReparseTag` is read and refused.
A `..` component, a second root and a drive-relative prefix are refused rather than resolved.

**Bootstrap filesystem selection is distinguished from descendant escape.** The bootstrap walk deliberately does **not**
request `NO_XDEV`: choosing which filesystem the root is on is the caller's decision, made once, at the anchor. Every
*descendant* open and create still requests `RESOLVE_NO_XDEV`, so crossing a mount point inside the root is refused. That
distinction is now executed, not merely described (see §4).

## 3. Symmetric artifact validation, completed

**The inventory byte limit is now pre-creation.** `MAX_INVENTORY_BYTES_V1` was load-only, so a store could write an
inventory its own reader would refuse. `store` now builds the inventory text **once**, bounds its length before anything
is created, and writes exactly the bytes it judged.

**One identity validator, three call sites.** `validate_identity_v1` checks the four carried identity values and the
required owner list as *stored text* — each must be framable (no tab, line break or control), because a value carrying a
separator would reload as a different record and the store would then not describe itself. It runs from `assemble`, from
`store` before creation and from `load_expecting` before transfer.

**Framing, MIME and digest shapes are decided before any payload is touched.** The declared validator now refuses a
Page owner, URL, content key or emitted path that cannot be written into one inventory line, a Site base that carries a
control character, a MIME that is not a canonical token `type/subtype` (with an optional parameter tail), and any Page,
record or payload digest that is not 64 lower-case hexadecimal characters. `ArtefactMediaV1` digests were previously
unchecked.

**The artifact-local route scan is gone; the authority decides.** `exact_address_parts_v1` now takes the path portion of
the stored canonical URL through the **one** decoding boundary this product has
(`decode_canonical_path_v1`, the same call the request resolver makes) and re-encodes it with the one encoder
(`encode_canonical_path_v1`), requiring `encode(decode(path)) == path`. One equality refuses a malformed escape, invalid
UTF-8, a control character, an encoded delimiter, a backslash, a dot segment, double encoding, a lower-case or
unnecessary escape, a raw character the encoder would have escaped, a query and a fragment — each reported with the
resolver's own token (`dot-segment-forbidden`, `encoded-delimiter`, `ambiguous-encoded-escape`, `control-character`,
`malformed-percent-encoding`, `invalid-utf8`) plus `path-noncanonical` for a round-trip mismatch. An empty inner segment,
which round-trips unchanged, is still refused. The R86 exact origin and base equality and the R87 path negatives are
preserved; only their *spelling* moved to the authority's vocabulary.

**Both hosts now bound one name, and Windows validates the chain.** The Linux reader enforces the same per-name width the
Windows reader does, so one stated width covers both units and the derived whole-listing budget cannot be spent by one
over-wide entry. The Windows parser now requires `NextEntryOffset` to be a multiple of eight and to cover the record's own
padded length, and the reused buffer is zeroed before every call, so a record from an earlier round can never be read back
out of the tail of this one.

**A bounded final consistency pass, not a snapshot.** After the transfers, both retained name sets are enumerated once
more through their retained handles and must still be exactly the sets the inventory named. The report does not claim
this is an atomic view of the directory — an entry could be added between the check and the caller's next read — it is a
second, bounded look that catches a set which changed while the bytes were being read.

## 4. Executed evidence

**Native, real kernel answers, Linux** (`source_read_native::confinement_proofs`), all `ok` in `47533545403`:

- `an_untrusted_parent_is_refused_before_any_create` — a parent set to `0777` yields `UntrustedParent`, and the refused
  name does not exist afterwards; the same name is then created once the parent is `0700`, so the refusal is the parent.
- `an_empty_substituted_directory_is_refused_by_the_identity_check` — the name agrees with the created object, then the
  object is renamed aside and a **fresh empty** directory takes the name; the test first proves the substitute really is
  empty and then gets `Unsafe` from the same check the create performs.
- `a_cross_device_descendant_is_refused_while_the_bootstrap_crosses_filesystems` — adopting `/` and then `/proc` succeeds
  (the bootstrap selects a filesystem), `open_directory(root, ["proc"])` is refused (`RESOLVE_NO_XDEV`), and a
  same-filesystem sibling opens normally as the control.

**Native, real handles, Windows** (`windows_confinement_proofs`), all `ok`:
`an_intermediate_reparse_point_is_refused_by_the_bootstrap_walk` — a real directory symlink in an *intermediate* position
is refused while the same leaf through real directories is adoptable, which is exactly the case a single `CreateFileW`
could not pass.

**Artefact level, both hosts, all `ok`:**

- `a_store_beneath_a_world_writable_parent_is_refused` (Unix) — `Io`/`parent-untrusted`, the root does not exist
  afterwards, and the same store succeeds and reloads once the parent is private.
- `a_non_canonical_canonical_path_is_refused` — eleven refusals through the authority (`..`, `.`, `%2E%2E`, `%2F`,
  a lower-case escape, a raw `café`, `%252F`, `%01`, a query, a fragment, an empty inner segment) **plus the control**:
  `https://example.org/en-001/caf%C3%A9` is accepted and carried verbatim, so the rules refuse spellings rather than
  non-ASCII routes.
- `a_record_with_a_malformed_digest_is_refused`, `an_over_wide_name_and_a_cumulative_listing_excess_are_refused` (now
  with host-shaped 8-byte-padded records), and the R87 artefacts `a_root_beneath_a_symlinked_parent_is_refused_as_unsafe`,
  `a_store_with_an_absent_parent_is_refused`, `a_foreign_sentinel_is_never_removed_or_overwritten`,
  `a_payload_with_a_second_link_outside_the_store_is_refused`.

**The R87 native proofs are preserved and still execute**: `an_ancestor_symlink_is_refused_by_the_bootstrap_walk`,
`an_absent_ancestor_is_absent_and_never_created`, `a_climbing_bootstrap_path_is_refused`,
`a_regular_file_is_not_adoptable_as_a_root`, `a_created_directory_is_empty_and_a_second_create_is_a_collision`,
`a_multi_component_or_dot_name_is_refused`, `a_second_create_of_one_payload_name_is_a_collision`,
`a_fifo_is_refused_without_blocking`, `a_symlinked_leaf_is_refused`, `a_hardlinked_payload_reports_two_links`, and the
Windows `a_regular_file_is_not_adoptable_as_a_root`, `a_directory_is_not_a_leaf`, `a_reparse_point_root_is_refused`,
`a_second_create_is_a_collision`.

## 5. Candidate media and representation evidence — advanced

`r88_01_mixed_payloads_are_independently_verified_and_survive_catalogue_deletion` runs a **mixed Entity and Platform**
publication through unify → project → store → reload, and asserts, for the first time in this suite:

- **An independently derived payload count**: the number of distinct content keys counted from the emitted *records*,
  compared with the payload table, and required to be the two authored graphics.
- **Per payload**, all decided independently of the artefact: the **candidate's own one shared allocation**
  (`candidate.shared_allocation(key)`) whose bytes are the artefact's bytes; the digest recomputed from those bytes; the
  length recomputed from those bytes; and the MIME **each source actually encoded** — `image/png` for the authored
  favicon (identified by its bytes), `image/svg+xml` for the catalogue's logo. The first run of this test failed on a
  hard-coded `image/png` expectation and the fixture taught the real value; the assertion now derives it.
- **Both emitted URLs and the HTML references**: every emitted URL of every payload must appear in the rendered HTML of
  some Page, before the reload and again after it, and `payload_at_url` must resolve that exact URL to that payload.
- **Real catalogue deletion**: the disposable copy of the installed catalogue is asserted to exist, then removed
  (`catalogue-1.0.0.json`) together with the Entity bodies, the Entity graphic and the Platform icon, and the reload must
  still reproduce exact Page bytes, exact payload bytes, MIME, length and digest. The reload therefore cannot be passing
  because a source survived.

Accepted R84/R86 roundtrips (non-https, IPv6 and IDNA origins, repeated local ids under disjoint bases) and R71/R74
mixed-source deletion remain in place and green.

## 6. N102 — gate preserved, transient still unresolved

The six-case Windows gate and the bounded per-branch diagnostics are unchanged and green: `n102_01`–`n102_04`,
`n102_05` (one accurate line per refusal branch), `n102_06` (`repeats=3 refusals=0`, three distinct lines) and the 12-run
event-identity repeatability step. The underlying transient did **not** recur in any of the six runs of this work item, so
nothing new was learned about it and no retry, weakening or speculative fault machinery was added.

## 7. Unmet acceptance criteria and explicit limitations

1. **The pre-creation inventory byte limit is enforced but not independently reachable by a bounded fixture.** Reaching
   `MAX_INVENTORY_BYTES_V1` (1 MiB) needs roughly 3,900 record lines, and every record must reference a declared payload
   whose count is capped at `MAX_MEDIA_V1 = 4096` while the declared validation is quadratic over pages × media × records.
   The check therefore closes a real write/read asymmetry — a store can no longer write an inventory its loader refuses —
   but no test in this round exercises the refusal itself. That is stated instead of simulated with a lowered limit.
2. **Windows parent trust is not inspected.** Mode bits do not exist there and this boundary does not read a security
   descriptor, so the parent's inherited ACL governs privacy and `UntrustedParent` is never produced on that host. The
   variant carries an explicit, explained `allow(dead_code)` on Windows rather than a pretence that the check exists.
3. **The substitution window is narrowed, not removed.** `mkdirat` + `openat2` remain two calls; the enforced claims are
   that the parent is private to other users, that the opened object is empty, inside the parent and link-free, and that
   the name still names that object. A same-uid concurrent actor can still rename inside a private parent.
4. **The bounded final consistency pass is a second look, not a snapshot**, and both it and the identity agreement
   compare *current* state — neither is an atomic view of a directory.
5. **Windows identity agreement is a proof-free zone by construction**: the created handle comes back from the same
   `NtCreateFile` that created the object, so there is no reopen window; the Linux-only proof says so rather than
   pretending the same test applies on both hosts.
6. **Not attempted in this round** (unchanged and still open): the private non-root coordinate collision, the
   reserved-grammar proof, alias/public-unlisted separation, `LegacyEnvelopeValue`/`LegacyAdd`, slot/exposure/origin/
   operation/source-output provenance, exact physical mapping and no-overwrite, independent candidate framing for
   preferred-owner/R46 hidden/nondefault/twin roots, the retained Platform catalogue/source/root and opened-close
   revision/root/pin, the exact approved parsed catalogue and no-refs, Entity namespace, body mutation and presence,
   catalogue replacement, foreign/absent root, the r58 exact causes and Platform counters, typed public locations, the
   separate pure CommonMark/admitted GFM C1 oracles, direct Markdown media, unlisted direct delivery, JSON modules,
   background presentation and transport. The representation items the plan also named — a *sensitive spelling*, an
   *alias*, a *revision mismatch*, *distinct selected locators/body markers for repeated ids* and *cross-body exclusion*,
   and the *unsupported required unlisted/JSON* refusals — were **not** added this round; R86's diversity fixtures remain
   the newest evidence there, and `r88_01` advances the media/association half of that list only.
7. The inventory remains profile `v4`; nothing is deployed, so no migration was written.
8. No merge, activation, publication, deployment or release exists, and none was attempted. The technical branch
   `solo-wo-118-avif-v4-r01` remains unmerged at `71f922a`.
