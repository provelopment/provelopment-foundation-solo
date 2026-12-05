# Execution report

**Work item:** R80 — safe record parsing and transfers through the directory that was enumerated.

```text
status=PARSER_AND_SAME_HANDLE_READS_EXECUTED_BOTH_HOSTS
start_revision=fba3b13
verified_head=76f75d5
verified_run=47500718154
windows_buffer=u64_allocation_viewed_as_bytes
windows_record_parse=shared_pure_byte_parser_no_typed_slice
record_validation=whole_record_before_any_append
linux_leaf_open=nonblocking_so_a_fifo_cannot_hang_the_open
payload_transfer=retained_media_handle_not_the_path
page_transfer=retained_root_handle
persistent_creation_handle_relative=NO
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47500718154`** at `76f75d5`, all three jobs success, on the first
push of the round. Each new case prints `... ok` **twice**, once per host:

```text
test publication_artefact::artefact_tests::the_directory_parser_refuses_malformed_records ... ok
test publication_artefact::artefact_tests::a_payload_transfer_reads_through_the_retained_media_handle ... ok
test publication_artefact::artefact_tests::a_held_directory_enumerates_its_own_names ... ok
```

Focused local runs before pushing: `cargo test -p solo-adapters --lib artefact` — **25 passed**; `cargo fmt --check`
clean; clippy `-D warnings` clean.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `fba3b13` (verified R79) |
| Parser safety, same-handle transfers, tests | `76f75d5` (**verified**) |
| `main` before this report | `3a469a9` |

## 2. The Windows parser: bounds and alignment corrected

Two real defects, removed rather than documented:

- **Alignment.** The old code took `from_raw_parts::<u16>` over a `Vec<u8>`. A `Vec<u8>` guarantees alignment one, so
  that slice was an unjustified assumption. The buffer is now a `u64` allocation viewed as bytes, giving the host the
  alignment its records' 64-bit fields need, and no typed slice is ever formed over host output.
- **Bounds.** It copied a whole `FILE_ID_BOTH_DIR_INFO` after checking only the flexible name offset. The header is now
  read field by field through checked byte slices: `NextEntryOffset` and `FileNameLength` at offsets computed from the
  generated type, each read refusing a record too short to hold the field.

Parsing lives in `parse_dir_records`, a pure function over bytes with no IO and no alignment assumption, so it is
identical on both hosts. It enforces: even, non-zero name length; name range inside the record; a non-zero next offset
that reaches past its own record and stays in the buffer; UTF-16 decoded with `from_le_bytes` over `as_chunks::<2>()`;
an unpaired surrogate refused, never substituted; no duplicate name; at most 4 096 entries and 64 KiB of names; and —
the correction a test caught — **the whole record is validated before anything is appended**, so a refusal never leaves
a partial listing. A success answer that contributes nothing may not repeat more than twice, so the walk cannot stall.

The pinned layout is asserted against the generated struct in every debug build (`debug_assert_eq!`), so a drift between
the documented record and `windows-sys` is a gate failure rather than a silent misparse.

## 3. Transfers through the directory that was enumerated

`read_in` is the new artefact transfer: it opens one name **inside** the retained directory handle and reads that leaf,
with the same single-link, bound, recheck and changed-refusal stages as the root transfer. Linux gained `open_leaf_in`
(`openat2` beneath the retained descriptor) and `O_NONBLOCK` on leaf opens, so a FIFO is refused instead of blocking the
open before the type check can run; Windows gained `open_leaf_in` (relative open on the retained handle, reparse
refused). The media loop calls `held.read_in(&media_directory, &file, …)`, so a payload transfer cannot be redirected by
replacing the directory after it was listed.

The discriminating case executes exactly that: the enumerated directory is renamed aside and a replacement with
different bytes takes its name. Where the host keeps the handle valid across the rename, the transfer returns the
**original** bytes, and a name only the replacement holds is refused as `MissingRecord`. It passes on both hosts, so the
rename succeeded on both.


## 4. Unmet acceptance criteria

1. **Persistent creation is still not handle-relative.** Root, `media` and every file are created exclusively and
   verified through native handle facts, but creation still goes through `root.join(name)` with `create_new`. That is
   the remaining part of R80's third priority, staged behind the two that shipped. The primitives already exist in the
   audited boundary — Windows `create_relative(parent, name, grant_delete=false)` is an exclusive `FILE_CREATE` on a held
   parent; Linux needs `openat` with `O_CREAT|O_EXCL|O_NOFOLLOW` plus `mkdirat` — so the next round is wiring, not
   discovery, and it must also move root and `media` creation onto a retained parent.
2. **Ancestor-link, cross-device and Windows-reparse negatives are not executed.** Executed this round: the parser
   boundary set, the retained-directory replacement proof, extra and missing root names, extra and missing payload
   names, missing `media`, a linked payload and the two bound cases.
3. **Enumeration bounds are per listing, not per store**: 4 096 entries and 64 KiB of names per directory, unchanged by
   the retained-set checks that follow.
4. **Resolver-owned canonical addressing is still absent**; `split_origin_v1`, the independent representation inventory,
   the mixed-case strengthening, origin variety and N135_11 are unchanged.
5. **Unsupported required outputs still refuse** (unlisted, JSON) rather than render, and the legacy envelope,
   physical-mapping, retained catalogue, Entity namespace, body-mutation and `r58` residuals are unchanged.
6. No listener, activation, publication, deployment or merge exists.
