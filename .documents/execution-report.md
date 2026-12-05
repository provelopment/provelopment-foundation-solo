# Execution report

**Work item:** R79 — the artefact store is enumerated through retained directory handles on both hosts.

```text
status=HELD_DIRECTORY_ENUMERATION_EXECUTED_BOTH_HOSTS
start_revision=e871dd3
verified_head=fba3b13
verified_run=47497556540
linux_enumeration=rustix_dir_on_duplicated_descriptor
windows_enumeration=fileidbothdirectoryinfo_on_relative_read_handle
loader_root_set=exact_inventory_media_page_N_before_any_transfer
loader_media_set=exact_from_retained_media_handle
path_read_dir=removed
store_verification=host_handle_facts_not_a_constant
windows_link_count=FILE_STANDARD_INFO_NumberOfLinks
persistent_writes_handle_relative=NO
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47497556540`** at `fba3b13`, all three jobs success. Each new case
prints `... ok` **twice**, once per host:

```text
test publication_artefact::artefact_tests::a_held_directory_enumerates_its_own_names ... ok
test publication_artefact::artefact_tests::an_unexpected_entry_beside_the_artefact_is_refused_by_the_held_root ... ok
test publication_artefact::artefact_tests::a_missing_media_directory_is_refused_by_the_held_root ... ok
test publication_artefact::artefact_tests::round_trip_reloads_the_exact_bytes_and_metadata ... ok
```

Focused local runs before pushing: `cargo test -p solo-adapters --lib artefact` — **23 passed**; `cargo fmt --check` and
clippy `-D warnings` clean.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `e871dd3` (verified R78) |
| Native enumeration, loader integration, handle-fact verification | `fba3b13` (**verified**) |
| `main` before this report | `e0a86d4` |

## 2. The native enumeration

| Host | Mechanism |
|---|---|
| Linux | `openat2` under `BENEATH`, `NO_SYMLINKS`, `NO_MAGICLINKS`, `NO_XDEV` with `DIRECTORY|NOFOLLOW`; the root lists itself through a duplicated descriptor and `rustix::fs::Dir` iterates the copy, so the retained handle can list again. |
| Windows | Each component is a relative `NtCreateFile` on the parent handle with `OBJ_DONT_REPARSE`; `GetFileInformationByHandleEx(FileIdBothDirectoryInfo)` walks the buffer record by record, checking `NextEntryOffset`, `FileNameLength` parity and bounds, decoding with `String::from_utf16`, and ending only on `ERROR_NO_MORE_FILES`. |

Only the two true dot entries are skipped. A non-UTF-8 Linux name, an unpaired UTF-16 surrogate, or a malformed record is
refused rather than substituted, so two distinct entries can never collapse into one accepted name. No new dependency, no
new `unsafe` outside the existing audited Windows boundary, and the authored-source immutable snapshot is untouched.

## 3. The loader now enumerates, not guesses

The `root.join(MEDIA_DIRECTORY_V1)` and `std::fs::read_dir` path are gone. After the inventory self-digest and declared
aggregate, the loader enumerates the **held root** and requires exactly `inventory.txt`, `media` and `page-0…N-1`: an extra
name is `ForeignRecord: <name>`, a missing one `MissingRecord: <name>`, both before any Page byte is read. It then opens
`media` relative to the held root, enumerates it, and requires exactly the payload names the inventory declares, again
before any payload transfer. This is a bounded enumeration, not an atomic directory snapshot, and is not claimed as one.


## 4. Five hosted Windows failures, each diagnosed and fixed

The hosted Windows job was the verification environment, and it earned that role: five consecutive runs failed there,
each with a distinct and real diagnostic.

| Hosted diagnostic | Cause and correction |
|---|---|
| `E0252 GetLastError / ERROR_NO_MORE_FILES defined multiple times` | rustfmt had already sorted them into the Foundation brace list; the standalone import was removed. |
| `enumerate:OtherIo` on every enumeration | the directory handles held no `FILE_LIST_DIRECTORY`; the relative open now requests read access. |
| `open-directory::Unsafe` | re-opening the root by the name `.` was refused, so that approach was abandoned rather than papered over. |
| `E0255 FILE_READ_DATA defined multiple times` | this native module already defines that constant for its relative opens; the import was withdrawn and the module constant is used. |
| `cargo fmt --check` on both hosts | the widened access mask left the windows-sys import list out of order; formatting applied. |

The final Windows root adoption asks for `FILE_READ_DATA` on our own root handle, which is what
`FileIdBothDirectoryInfo` needs; subdirectories remain relative read-opened handles with reparse refusal.

## 5. Unmet acceptance criteria

1. **Persistent writes are not yet handle-relative.** Root, `media` and every file are created exclusively and verified
   through native facts, but creation itself still uses `root.join(name)` with `create_new` rather than a create-new
   relative to a retained parent handle. That is the remaining half of the write boundary.
2. **Directory replacement, ancestor-link and cross-device negatives are not executed.** What is executed: extra and
   missing root names, extra and missing payload names, a missing `media` directory, a linked payload, an oversized
   declared payload and the two bound cases. A directory swapped for a link after adoption, an ancestor replacement and a
   hard-linked payload have no case yet.
3. **No new Windows-specific refusal fixture exists** — Windows reparse evidence still comes from the existing adoption
   checks plus the shared root-set and payload-set cases.
4. **Resolver-owned canonical addressing is still absent**; `split_origin_v1`, the independent representation inventory,
   the mixed-case strengthening, origin variety and N135_11 are all unchanged.
5. **Unsupported required outputs still refuse** (unlisted, JSON) rather than render, and the legacy envelope,
   physical-mapping, retained catalogue, Entity namespace, body-mutation and `r58` residuals are unchanged.
6. No listener, activation, publication, deployment or merge exists.

Store verification no longer uses a constant: `verify_written` opens each freshly written file through the held root and
compares the host's own facts — `st_nlink` on Linux, `FILE_STANDARD_INFO.NumberOfLinks` on Windows — plus the exact
declared length.
