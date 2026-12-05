# Execution report

**Work item:** R76 — exclusive artefact storage, executed filesystem refusals, and an honest attempt at confined IO.

```text
status=EXCLUSIVE_STORAGE_AND_FS_REFUSALS_EXECUTED_CONFINEMENT_WITHDRAWN
start_revision=ba78a36
withdrawn_confined_reader=ee769e9
verified_head=85e5722
verified_run=47481050716
store=create_new_exclusive
second_store=same_root_refused
oversize_payload=executed_refusal
linked_payload=executed_refusal_on_unix
confined_bounded_io=not_delivered
resolver_owned_addressing=not_done
serving_authority=false
merge=false
```

Verified on Ubuntu 24.04 **and** Windows 2025: run **`47481050716`** at `85e5722`, all three jobs success. The artefact
suite runs **17 cases** on both hosts, including every earlier case (`r71_01`, `r72_01`, `r74_01` and the thirteen
artefact unit cases).

## 1. Revisions

| Item | Exact revision |
|---|---|
| Technical start (`solo-wo-118-avif-v4-r01`) | `ba78a36` |
| Exclusive storage + filesystem negatives, confined reader still wired | `ee769e9` (clippy-red, superseded) |
| Dead confined reader removed, gate green | **`85e5722`** (verified) |
| `main` before this report | `d1c56c9` |

## 2. What is delivered and executed

**Every artefact file is created exclusively.** Pages, payloads and the inventory are written with
`OpenOptions::create_new(true)`, so an existing entry is refused instead of overwritten, and there is no
check-then-overwrite anywhere in the store path. The occupied-root refusal that already existed is kept.

Three new filesystem cases execute against real files:

| Case | What it does | Result |
|---|---|---|
| `a_payload_longer_than_its_declared_length_is_refused` | grows a stored payload by five bytes | typed `CorruptRecord` |
| `a_linked_payload_is_refused_by_the_held_root` (unix) | replaces a payload with a symlink to a file of identical bytes | typed `MissingRecord`/`CorruptRecord`, never the linked bytes |
| `a_second_store_into_the_same_root_is_refused` | stores the same artefact twice into one root | typed `ForeignRecord` |

## 3. The confined read path was built, and withdrawn

I implemented the held-root reader on the crate's existing native confinement — `RootHandle::adopt_bootstrap_path`,
`open_leaf`, `read_bounded` and `recheck`, with a single-link and per-file bound check on the opened handle and a full
`LeafFacts` comparison after the transfer — and wired the inventory, each Page and each payload through it, replacing the
`metadata`-then-`read` pattern entirely.

It did not verify. On a temporary artefact root the native confinement refused the **inventory leaf** itself
(`CorruptRecord`, detail `inventory.txt`), and the four round-trip and refusal cases that read a store failed with it.
Since I could not establish in this run why the adopted handle rejected an ordinary single-link regular file, the choice
was to bypass the confinement, to ship a path I had not seen work, or to withdraw it. I withdrew it: the wiring was
reverted, the now-unused type was removed rather than left dead, and the loader keeps its guarded direct reads. **No part
of this report claims confined IO.**


## 4. Unmet acceptance criteria

1. **Confined bounded artefact IO is not delivered.** The held-root read path exists in the crate and was attempted as
   described above; it is not in use, and the loader still performs guarded direct reads. A future run must first
   establish why the adopted handle refused the inventory leaf, on a root the native mechanism accepts, before wiring it
   again.
2. **No aggregate bound and no parse-time count enforcement.** Per-file declared sizes are compared to transferred
   lengths, and the payload and Page counts are bounded by constants, but nothing sums declared bytes before allocation
   and no count is enforced while parsing.
3. **Extra entries are only detected inside the media directory.** An unexpected file in the artefact root or beside the
   Page documents is not refused.
4. **Resolver-owned canonical addressing is still not done.** `split_origin_v1` remains the local origin splitting, and
   the resolver's validated Site binding was not wired into a canonical owner-to-resolution helper.
5. **The required representation inventory is still not independent**: owners plus per-Page URL, base and visibility,
   not a separately derived owner+URL+visibility set checked against rendered output.
6. **The mixed case is not yet strengthened** with catalogue deletion, geometry, shared-allocation counting or
   independent catalogue SHA, and the origin-variety cases (HTTP scheme, nondefault port, IPv6, Unicode canonical path,
   case sensitivity, alias versus canonical) and the N135_11 repeated-identifier fixture remain unwritten.
7. **Unsupported required outputs still refuse rather than render** (unlisted, JSON) — accepted behaviour, still not
   support.
8. All earlier residuals are unchanged: legacy envelope, provenance, physical mapping, independent candidate digest
   framing, retained catalogue/source/root, opened-to-close revisions, Entity namespace, body mutation, catalogue
   replacement, foreign or absent root, `r58` causes and counters. No listener, activation, publication, deployment or
   merge exists.

That distinction matters for the record: metadata prechecks are still prechecks, and the accepted load path remains
guarded `std::fs` reads with a `symlink_metadata` type and size check. Integrity is proven; confinement is not.
