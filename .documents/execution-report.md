# Execution report

**Work item:** R78 — the artefact's bounds are enforced before transfer, and the store writes only into a fresh root.

```text
status=BOUNDS_AND_FRESH_ROOT_WRITES_EXECUTED_BOTH_HOSTS
start_revision=9d0944c
verified_head=e871dd3
verified_run=47490351041
parse_time_counts=required_owners_pages_records_media
declared_aggregate=checked_before_any_transfer
transfer_bound=declared_length_not_global_maximum
store_aggregate=checked_same_shape_as_loader
fresh_root=exclusive_unparented_create_then_verified_writes
written_files_verified=regular_single_link_declared_length
held_handle_enumeration=NOT_IMPLEMENTED
media_extra_detection=still_path_based_read_dir
resolver_canonical_addressing=NOT_IMPLEMENTED
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47490351041`** at `e871dd3`, all three jobs success. Both new refusal
cases print `... ok` on **both** hosts:

```text
test publication_artefact::artefact_tests::a_declared_count_beyond_the_bound_is_refused_before_any_transfer ... ok
test publication_artefact::artefact_tests::a_declared_total_beyond_the_bound_is_refused_before_any_payload_is_transferred ... ok
```

Focused local run before pushing: `cargo test -p solo-adapters --lib artefact` — **20 passed**; and
`cargo clippy --workspace --all-targets --all-features -D warnings` clean.

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `9d0944c` |
| Parse, transfer and store bounds; verified writes | `e871dd3` (**verified**) |
| `main` before this report | `7d0056c` (R77 report) |

## 2. Bounds now enforced, and where

| Bound | Constant | Enforced |
|---|---|---|
| Required owners | `MAX_REQUIRED_OWNERS_V1` = 4·1024 | while parsing, before the line is kept |
| Pages | `MAX_PAGES_V1` = 1024 | while parsing |
| Association records | `MAX_RECORDS_V1` = 16·1024 | while parsing, counted across all Pages |
| Media items | `MAX_MEDIA_V1` = 4096 | while parsing |
| One declared Page or payload | `MAX_PAYLOAD_BYTES_V1` = 64 MiB | while parsing, before any transfer |
| Declared total (inventory + Page + payload) | `MAX_ARTEFACT_BYTES_V1` = 512 MiB | `checked_add` after the inventory self-digest, **before** the first transfer |
| One transfer | that record's own *declared* length | the bound of each `held.read(...)` |

The transfer bound is now the record's declaration rather than the global maximum: a record declaring 4 bytes is never
read for 64 MiB. The store computes the same checked aggregate under the same shape, so a store that could not be
reloaded is refused at write time instead of becoming an unreadable artefact.

Both cases prove **precedence**, not merely the constant. The count case declares far too many owners while the root holds
one Page and no payload; the aggregate case declares nine maximum-size payloads that do not exist on disk. A transfer would
have answered `MissingRecord`, so `MalformedInventory: too-many-required-owners` and `Incomplete: artefact-too-large`
demonstrably arrive before any transfer.

## 3. Fresh-root confined writes

`store` no longer calls `create_dir_all`. An absent root is created by one unparented, exclusive `create_dir`; an existing
root must already be empty; `media` is created by one unparented exclusive `create_dir`; and every file is still created
with `create_new`, so no existing entry is adopted or overwritten. Each write is then verified with `symlink_metadata`: the
object must be a regular, single-link file of exactly the declared length (`verify_written`), the store-side counterpart of
the loader's fact comparison. This caught a real defect in the first attempt — `create_dir_all` had been silently creating
the artefact root, so removing it made nine existing cases fail with `create:NotFound` until the root's own exclusive
creation was added.

## 4. Unmet acceptance criteria

1. **Held-root directory enumeration is not implemented.** The loader still enumerates `media` with a path-based
   `std::fs::read_dir(root.join("media"))`, so an extra file beside the inventory, an unexpected `page-N`, or a missing
   `media` directory is still not detected from the held handle. This is R78's primary unmet item: the native module has
   no directory listing on either host, and adding one needs `rustix::fs::Dir` on Linux plus
   `GetFileInformationByHandleEx(FileIdBothDirectoryInfo)` inside the audited boundary. No local Windows toolchain was
   available to prove the second half, and a Windows-only weaker check was rejected rather than shipped.
2. **The fresh-root write is only partly handle-based.** Root, media directory and every file are created exclusively and
   verified, but creation and writes still go through a path beneath the caller's root rather than through
   created-then-retained handles; the native `TrustedDirectory`/`adopt_staging_root` adoption exists and is the intended
   route for the next round.
3. **No new write-boundary refusal cases were added** (occupied root beyond the existing case, file collision, ancestor
   link, foreign sentinel left untouched). Only the two bound cases are new.
4. **Resolver-owned canonical addressing is still absent**: `split_origin_v1` remains, the validated Site binding is not
   wired into an owner-to-resolution helper, and the required representation inventory is still not independently derived.
5. **Origin-variety, N135_11, mixed-case strengthening, catalogue deletion and independent catalogue SHA remain
   unwritten**, as do unsupported required outputs (unlisted, JSON), which still refuse rather than render.
6. All earlier residuals stand unchanged: legacy envelope, physical mapping, retained catalogue/source/root, opened-close
   revision, Entity namespace, body mutation, foreign root, `r58` causes and counters, pure/admitted Markdown oracles,
   typed public locations, transport. No listener, activation, publication, deployment or merge exists.
