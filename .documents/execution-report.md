# Execution report

**Work item:** R81 — exclusive handle-relative persistent creation, verified on the handle that wrote it.

```text
status=PERSISTENT_CREATION_HANDLE_RELATIVE_BOTH_HOSTS
start_revision=76f75d5
verified_head=2a29660
verified_run=47504385699
parent_adoption=adopt_bootstrap_path_once
root_creation=exclusive_relative_to_retained_parent
media_creation=exclusive_relative_to_retained_root
file_creation=create_new_relative_to_retained_directory
write_verification=original_write_handle_links_length_readback
output_path_joins=none
existing_root=refused_before_any_write
windows_name_budget=cumulative_per_listing
replacement_proof=rival_directory_always_executes
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47504385699`** at `2a29660`, all three jobs success. Each of the
four decisive cases prints `... ok` **twice**, once per host:

```text
test publication_artefact::artefact_tests::an_occupied_root_is_never_written_into ... ok
test publication_artefact::artefact_tests::a_second_store_into_the_same_root_is_refused ... ok
test publication_artefact::artefact_tests::a_payload_transfer_reads_through_the_retained_media_handle ... ok
test publication_artefact::artefact_tests::the_directory_parser_refuses_malformed_records ... ok
```

Focused local runs before pushing: `cargo test -p solo-adapters --lib artefact` — **25 passed**; `cargo fmt --check`
clean; clippy `-D warnings` clean. (`cargo test -p solo-adapters` also runs five snapshot proofs that require
`SOLO_TEST_SOURCE_FS_ROOT`; they refuse locally without that fixture and are unrelated to this round.)

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `76f75d5` (verified R80) |
| Retained-handle creation, write-handle verification, evidence fixes | `2a29660` (**verified**) |
| `main` before this report | `40d45f7` |

## 2. The write boundary is now handle-relative throughout

`store` no longer writes a single byte through a path. It adopts the **parent** of the requested root once
(`adopt_bootstrap_path`), opens that parent as a retained directory handle, creates the artefact root **exclusively
relative to it**, adopts the returned directory handle (type, reparse state and identity read from that handle), then
creates `media` relative to the retained root and writes every page, payload and the inventory with an exclusive
create-new **relative to the retained directory that holds it**. No `create_dir_all`, no `root.join`, no
check-then-create, and an unrelated file beside the root is never touched.

Each write is verified **on the handle that wrote it** — the object under test is that handle, not a name:

1. write all declared bytes to the create-new handle and `sync_all`;
2. read link count and length from the handle's own facts, refusing anything but exactly one link and the declared length;
3. seek to the start of that same handle, read the bytes back and compare them with what was written.

Nothing is reopened by name, so a name swapped after creation cannot stand in for the bytes this store wrote. The
previous path-based `write_new` and `verify_written` are deleted rather than left as an alternate route.

An existing root — empty or occupied — is now refused by the exclusive create itself, with detail `root-exists`; the
occupied-root case still proves the foreign sentinel inside it is untouched, and `a_second_store_into_the_same_root_is_refused`
still refuses.

## 3. The three R80 evidence defects, closed

- **Replacement test could pass by doing nothing.** A host may deny renaming a directory it holds open, and the old case
  returned early on that denial. It is replaced by a rival proof that always executes: a second directory under the same
  retained root receives a payload of the **same name** with different bytes. The enumerated handle must still return the
  original bytes, the rival handle must return its own different bytes (so the assertion genuinely discriminates), and a
  rival-only name must be `MissingRecord` through the enumerated handle. No branch of this case can skip an assertion.
- **Enumeration count test never reached the limit.** Its records all carried the same name, so the duplicate rule fired
  first. The names are now distinct and fixed-width (`n0000`…), the total stays under the name-byte budget, the case
  asserts the refusal **and** that the listing stopped at exactly 4 096 entries.
- **Windows name-byte budget reset per buffer.** The budget is now `DirNameBudgetV1`, created once per listing and
  carried across every buffer the host fills, so a directory of any size cannot pass by refilling. The entry count needs
  no separate field: the accumulated name list is the count.

## 4. Unmet acceptance criteria

1. **`mkdir` then open is not an atomic identity transfer on either host.** The created object's own handle is what is
   recorded and verified afterwards, and the boundary is documented rather than widened: a name substituted in the
   interval can only make the store refuse or hand back the object its own handle names. No stronger claim is made.
2. **Ancestor-link, cross-device, hard-linked and Windows-reparse negatives are still unexecuted.** Executed this round:
   an occupied root, a second store into the same root, a foreign sentinel inside an occupied root, the rival-directory
   transfer proof, the parser boundary set, the entry-bound case, and the retained-handle enumeration set from R79/R80.
3. **Directory replacement by rename is not claimed.** Windows denies renaming a directory that is held open, so the
   proof above uses two live directories instead of a swap; the denial is reported, not worked around.
4. **Resolver-owned canonical addressing is still absent**; `split_origin_v1`, the independent representation inventory,
   the mixed-case strengthening, origin variety and N135_11 are unchanged.
5. **Unsupported required outputs still refuse** (unlisted, JSON) rather than render, and the legacy envelope,
   physical-mapping, retained catalogue, Entity namespace, body-mutation and `r58` residuals are unchanged.
6. No listener, activation, publication, deployment or merge exists, and none was attempted.
