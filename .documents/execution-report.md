# Execution report

**Work item:** R77 — the artefact is read through its held root, with a bounded handle transfer.

```text
status=HELD_ROOT_CONFINED_ARTEFACT_READING_EXECUTED_BOTH_HOSTS
start_revision=85e5722
verified_head=9d0944c
verified_run=47483730482
reader=held_root_adopted_open_leaf_bounded_handle_transfer_recheck
native_contract=read_bounded_verified_distinct_from_source_snapshot
source_reader=unchanged
loader_transfers=inventory_page_payload_all_through_held_root
stage_diagnostics=adopt_open_facts_transfer_recheck_changed
counts_enforced_during_parse=no
aggregate_bound=no
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47483730482`** at `9d0944c`, all three jobs success. The relevant
lines appear `... ok` **twice**, once per host:

```text
test publication_artefact::artefact_tests::an_ordinary_file_is_read_through_the_held_root ... ok
test publication_artefact::artefact_tests::a_linked_payload_is_refused_by_the_held_root ... ok
test r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted ... ok
test r74_01_mixed_entity_and_platform_sources_are_deleted_and_the_artefact_still_reloads ... ok
```

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `85e5722` |
| Held-root reader, native artefact contract, loader wiring | `9d0944c` (**verified**) |
| `main` before this report | `694a57f` |

## 2. The failed stage is now identified, and it is not adoption

R76 withdrew a held-root reader after it refused the inventory leaf. That refusal was produced by my own wrapper, which
mapped every native outcome to `CorruptRecord:inventory.txt` — the diagnostic you asked me to stop losing. What the
native module actually does on Linux is `snapshot_leaf`: an unnamed `O_TMPFILE | O_EXCL` inode plus one `ioctl_ficlone`
to make an immutable copy-on-write view, and only then a read of the clone. On an artefact root whose filesystem does not
support reflinks, the **snapshot** stage is what cannot succeed; adoption, open and facts are not.

I did not capture the exact errno from the withdrawn attempt, so the stage is identified by execution rather than by a
retained trace: the minimal native case now proves that adoption, open, facts, transfer and recheck all succeed for an
ordinary file on the artefact root, and the artefact round trip that previously failed now passes on both hosts. The
snapshot requirement is therefore the blocker; the precise `Errno` is not claimed.

## 3. The authorized narrow native contract

```
read_bounded_verified(root, leaf, max)            crate-level, artefact only
  linux   → sys::read_bounded_plain(root, leaf, max)
  windows → sys::read_bounded(root, leaf, max)     (its read handle already denies write/delete sharing)
```

`read_bounded_plain` re-reads the facts on the held descriptor, refuses a link count other than one or a length beyond the
bound (`NativeError::Unsafe`), allocates exactly the observed length and reads that many bytes from the same descriptor,
treating a short read as `NativeError::Changed`. It needs no temporary inode, no reflink and no new `unsafe`; it lives
inside the existing audited native module.

The **authored-source** reader is untouched and keeps its immutable snapshot: `read_bounded` still requires `O_TMPFILE`
plus `FICLONE`, so nothing about source guarantees was weakened to make this work.

## 4. What the loader now does

The root is adopted once, and the inventory, every Page document and every payload are transferred through that held
handle; there is no `Path::join` on a store path, no `symlink_metadata`-then-read pair, and no `std::fs::read` left in the

## 5. Unmet acceptance criteria

1. **Counts are not enforced during parse.** The payload and Page counts are bounded by constants, but nothing refuses a
   store whose inventory declares more records than the bound while parsing.
2. **No aggregate bound.** Per-file declared length is compared to the transferred length, but declared bytes are not
   summed with checked arithmetic before allocation.
3. **Extra entries are detected only inside the media directory.** An unexpected file in the artefact root or beside the
   Page documents is not refused.
4. **Bootstrap trust is limited to what the accepted adoption actually guarantees.** The reader assumes the caller's
   artefact root is the trusted disposable root it was given; no hostile-bootstrap safety is claimed beyond the native
   adoption it reuses.
5. **The precise native `Errno` of the R76 snapshot failure was not captured**; the stage is identified by the passing
   minimal case rather than by a retained trace. A future run should capture it, for the record, on a filesystem without
   reflink support.
6. **Resolver-owned canonical addressing is still not done.** `split_origin_v1` remains the local origin splitting, and
   the resolver's validated Site binding is not yet wired into a canonical owner-to-resolution helper.
7. **The required representation inventory is still not independently derived** (owner+URL+visibility), and the mixed
   case is still not strengthened with catalogue deletion, geometry, shared-allocation counting or independent catalogue
   SHA.
8. **Origin-variety cases and the N135_11 fixture remain unwritten**, and unsupported required outputs (unlisted, JSON)
   still refuse rather than render.
9. All earlier residuals are unchanged: legacy envelope, provenance, physical mapping, independent candidate digest
   framing, retained catalogue/source/root, opened-to-close revisions, Entity namespace, body mutation, catalogue
   replacement, foreign or absent root, `r58` causes and counters. No listener, activation, publication, deployment or
   merge exists.

load path. Each stage names itself in the refusal, keeping the native error:
`adopt-artefact-root:…`, `open:<file>:…`, `facts:<file>:links=…:length=…`, `transfer:<file>:…`, `recheck:<file>:…`,
`changed:<file>`. A link, an absent object, an oversize object and a rewrite during transfer are therefore distinguishable
rather than one corruption.
