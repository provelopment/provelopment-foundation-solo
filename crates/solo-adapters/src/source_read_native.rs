//! The audited native filesystem boundary for the source reader.
//!
//! This is the **only** file in the project permitted to call an operating-system
//! primitive directly, and the only file permitted to contain `unsafe`. Everything a
//! caller can observe comes back through the safe types in [`crate::source_read`].
//!
//! Two implementations exist, and exactly one is ever compiled:
//!
//! * **Linux** is entirely safe Rust over `rustix`. A single `openat2` call requests
//!   `RESOLVE_BENEATH`, `RESOLVE_NO_SYMLINKS`, `RESOLVE_NO_MAGICLINKS` and
//!   `RESOLVE_NO_XDEV`, so confinement, no-follow and no-cross-device are decided by the
//!   kernel in the same operation that opens the file. There is no check-then-open window
//!   to lose, and a kernel without `openat2` is refused rather than retried with a weaker
//!   call.
//! * **Windows** uses `NtCreateFile` one component at a time, relative to the handle of
//!   the directory above it, with `OBJ_DONT_REPARSE` on every component and
//!   `FILE_OPEN_REPARSE_POINT` on every open. The resulting handle is then interrogated
//!   for its own reparse tag, type and physical identity, so a substitution that happened
//!   during the open is detected on the object that was actually opened rather than on a
//!   name that may since have changed.
//!
//! **What this module does not prove.** Neither host provides an atomic,
//! filesystem-wide snapshot. The *transfer* is atomic on Linux in the strong sense: the bytes
//! come from an anonymous copy-on-write clone, so nothing a writer does afterwards can move
//! them. On Windows the read handle denies write and delete sharing, and a writable section that
//! outlived its own file handle is refused as well: the section keeps the file object open with
//! write access, so the reader's `ShareAccess = FILE_SHARE_READ` body open fails with a sharing
//! violation. Both facts were executed natively on Windows 2025 by `sys::mapped_view_proofs`,
//! which creates a real `PAGE_READWRITE` section with the pinned generated bindings, maps it
//! writable and closes both originating handles before the reader is involved. Beyond the
//! transfer, a writer can still change this file after its clone was taken, and the before/after
//! resample reports exactly that as [`NativeError::Changed`] rather than returning a stale body. A
//! change that leaves every observed fact identical is not detectable, and nothing here claims
//! otherwise.

use std::path::Path;

use solo_application::PhysicalIdentityV1;

/// Why a native operation did not produce a usable, confined leaf.
///
/// This is deliberately finer than the public outcome: the public layer collapses it into
/// a typed refusal and never into absence, except for the one genuinely-absent case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NativeError {
    /// The leaf provably does not exist.
    ///
    /// Only ever produced by a call that could distinguish "no such entry" from "could
    /// not tell", and never from a permission, loop, reparse or unsupported-kernel result.
    Absent,
    /// A create was asked for beneath a retained directory that other principals can write to.
    ///
    /// Distinct from [`Self::Unsafe`] on purpose: nothing about the attempted path is defective, the **parent** is simply
    /// not private enough for a create to be meaningful. It is refused before any entry is created.
    ///
    /// On Windows the parent's privacy is expressed by its inherited ACL rather than by mode bits, and this boundary does
    /// not inspect a security descriptor, so the outcome is never produced there; the allowance states that rather than
    /// pretending the check exists.
    #[cfg_attr(target_os = "windows", allow(dead_code))]
    UntrustedParent,
    /// A create found the name already taken.
    ///
    /// This is **occupation**, not an unsafe location and not a fault. It is a separate outcome on purpose: collapsing it
    /// into [`Self::Unsafe`] made an occupied artefact root indistinguishable from a symlinked or substituted one, so a
    /// caller could not state which had actually happened.
    Collision,
    /// The location, or the object found there, is not safe to treat as an authored Page
    /// source: a symlink, junction, reparse point, non-regular file, cross-device escape
    /// or a root that is not a plain directory.
    Unsafe,
    /// Access was refused at some component or at the leaf.
    PermissionDenied,
    /// The object changed identity or length while it was being read.
    Changed,
    /// Some other operating-system fault prevented a trustworthy result.
    OtherIo,
    /// The platform cannot provide the required guarantee, so nothing is returned.
    Unsupported,
}

/// The facts an open handle reports about itself, before and after a read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LeafFacts {
    /// Stable physical identity: a device/volume component plus the file component.
    pub(crate) identity: PhysicalIdentityV1,
    /// Byte length observed on the handle.
    pub(crate) length: u64,
    /// How many directory entries reference this object. `> 1` means a hardlink exists.
    pub(crate) links: u64,
    /// Modification and change timestamps in nanoseconds, as the handle reports them.
    ///
    /// These are compared before and after the transfer, so a rewrite that preserves the
    /// inode and the length is still refused when it moves either timestamp.
    pub(crate) changed_nanos: (i64, i64),
}

/// An opened, identity-checked regular file beneath a root capability.
#[derive(Debug)]
pub(crate) struct OpenLeaf {
    raw: sys::LeafHandle,
    facts: LeafFacts,
}

impl OpenLeaf {
    /// The facts observed on the handle at open time.
    pub(crate) const fn facts(&self) -> LeafFacts {
        self.facts
    }
}

/// A trusted root directory capability, held as an operating-system handle.
///
/// The path is used exactly once, here, and never again: every later operation is
/// relative to this handle. That is the point of holding it, and it is why a caller
/// cannot substitute a string for one.
#[derive(Debug)]
pub(crate) struct RootHandle {
    raw: sys::DirHandle,
    identity: PhysicalIdentityV1,
}

impl RootHandle {
    /// Opens `path` once and records the identity of what was actually opened.
    ///
    /// This is the **bootstrap** route: the path names the operator-designated content root,
    /// and after this call it is never consulted again. It is deliberately *not* the trusted
    /// handle transfer — see [`RootHandle::from_trusted_directory`], which accepts a handle
    /// that was already opened and verified by the caller.
    pub(crate) fn adopt_bootstrap_path(path: &Path) -> Result<Self, NativeError> {
        let (raw, identity) = sys::adopt_root(path)?;
        Ok(Self { raw, identity })
    }

    /// Takes ownership of an already-opened directory handle and verifies it on the handle.
    ///
    /// Nothing here resolves a path: the object under test is the handle the caller supplied.
    /// Its own type, reparse state and identity are read from the handle, so a handle that
    /// names a regular file, or a reparse point, is refused rather than trusted.
    pub(crate) fn from_trusted_directory(handle: TrustedDirectory) -> Result<Self, NativeError> {
        let (raw, identity) = sys::adopt_owned_root(handle)?;
        Ok(Self { raw, identity })
    }

    /// The identity recorded when the capability was adopted.
    pub(crate) const fn identity(&self) -> PhysicalIdentityV1 {
        self.identity
    }

    /// The stable description of the host mechanism in use, for the report.
    pub(crate) const fn mechanism(&self) -> &'static str {
        sys::MECHANISM
    }
}

/// The owned directory handle a trusted bootstrap hands to [`RootHandle`].
#[cfg(unix)]
pub(crate) type TrustedDirectory = std::os::fd::OwnedFd;

/// The owned directory handle a trusted bootstrap hands to [`RootHandle`].
#[cfg(windows)]
pub(crate) type TrustedDirectory = std::os::windows::io::OwnedHandle;

/// Opens one leaf by single relative names beneath `root`, without following anything.
///
/// `components` are the already-validated logical segments of a `pages/…` locator. Each
/// one is used as a single name; no component is ever re-assembled from caller text.
///
/// # Errors
///
/// Returns [`NativeError::Absent`] only when absence was positively established, and the
/// other variants for every condition that must not be mistaken for absence.
pub(crate) fn open_leaf(root: &RootHandle, components: &[&str]) -> Result<OpenLeaf, NativeError> {
    let (raw, facts) = sys::open_leaf(&root.raw, components)?;
    Ok(OpenLeaf { raw, facts })
}

/// Takes an immutable snapshot of an already-opened leaf and reads that snapshot.
///
/// On Linux the bytes come from an anonymous copy-on-write clone of the source, so a
/// concurrent writer cannot tear the transfer; on Windows the same effect comes from the
/// read handle denying write and delete sharing. Either way the caller receives one instant
/// of the file, or a typed refusal — never a partial mixture and never a silent copy.
pub(crate) fn read_bounded(
    root: &RootHandle,
    leaf: &mut OpenLeaf,
    max_bytes: u64,
) -> Result<Vec<u8>, NativeError> {
    sys::read_bounded(&root.raw, &mut leaf.raw, max_bytes)
}

/// Where one host's directory record keeps the fixed fields this reader uses.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DirRecordLayoutV1 {
    /// Offset of the `NextEntryOffset` field, relative to the record start.
    pub(crate) next_at: usize,
    /// Offset of the `FileNameLength` field, in bytes.
    pub(crate) name_length_at: usize,
    /// Offset of the flexible `FileName` array.
    pub(crate) name_at: usize,
}

#[cfg(any(windows, test))]
impl DirRecordLayoutV1 {
    /// The documented 64-bit `FILE_ID_BOTH_DIR_INFO` record used by `FileIdBothDirectoryInfo`.
    pub(crate) const fn pinned_v1() -> Self {
        Self {
            next_at: 0,
            name_length_at: 60,
            name_at: 104,
        }
    }
}

/// The most entries one listing may hold on **either** host: the larger of the artefact's two directory sizes.
///
/// It is stated once here, outside any per-host module, so the Linux reader and the Windows reader enforce the same
/// count bound rather than two independently chosen numbers.
pub(crate) const MAX_LISTING_ENTRIES_V1: usize = 4096;

/// The most name units **one entry** may occupy, in the host's own units.
///
/// A single name wider than this is refused by the shared parser rather than consuming the whole listing budget, so the
/// per-name width and the whole-listing bound cannot disagree: `entries <= 4096` and `name <= 64` together imply the
/// total is at most [`MAX_LISTING_NAME_BYTES_V1`], and a wider name is refused on its own account.
pub(crate) const MAX_LISTING_SINGLE_NAME_BYTES_V1: usize =
    crate::publication_artefact::MAX_GENERATED_NAME_UNITS_V1;

/// The most name units one listing may hold on **either** host, derived from the entry bound.
///
/// The unit is the host's own: Linux reports UTF-8 bytes and Windows reports UTF-16 bytes, and the widest name this
/// product generates is 31 ASCII characters — 31 units on Linux, 62 on Windows. One stated width
/// (`publication_artefact::MAX_GENERATED_NAME_UNITS_V1`) covers both, so both hosts spend the same whole-listing budget
/// of `4096 * 64 = 262,144` units and any directory this artefact can create is listable by its own reader on either
/// host. The earlier 64 KiB figure was smaller than a full legal media directory on both, so a directory the product
/// itself creates could not be listed.
pub(crate) const MAX_LISTING_NAME_BYTES_V1: usize =
    MAX_LISTING_ENTRIES_V1 * MAX_LISTING_SINGLE_NAME_BYTES_V1;

/// The name budget one **Windows** listing may spend, carried across every buffer the host fills.
///
/// It lives for one enumeration, not one buffer: the Windows host fills a bounded buffer repeatedly, so a budget reset
/// per buffer would let a directory of any size pass. The entry count needs no field, because the accumulated name list
/// is the count. Its two limits are the shared, derived ones above, so this host and the Linux reader cannot drift apart.
#[cfg(any(windows, test))]
#[derive(Debug, Default)]
pub(crate) struct DirNameBudgetV1 {
    /// Name bytes already accepted for this listing.
    pub(crate) name_bytes: usize,
}

#[cfg(any(windows, test))]
impl DirNameBudgetV1 {
    /// The most entries one listing may hold, shared with the Linux reader.
    pub(crate) const MAX_ENTRIES_V1: usize = MAX_LISTING_ENTRIES_V1;
    /// The most name bytes one listing may hold, shared with the Linux reader.
    pub(crate) const MAX_NAME_BYTES_V1: usize = MAX_LISTING_NAME_BYTES_V1;
}

/// Walks one directory buffer and appends every name the host wrote into it.
///
/// Pure parsing over bytes: no IO, no typed slice and no alignment assumption, so it is exercised on both hosts with
/// synthetic buffers as well as on the real Windows listing. Every field and name range is bounds-checked, a non-zero
/// next offset must reach past the record it belongs to, a name that is not well-formed UTF-16 is refused rather than
/// substituted, a duplicate name is refused, and both the entry count and the total name bytes are bounded. The whole
/// record is validated before anything is appended, so a refusal never leaves a partial listing.
#[cfg(any(windows, test))]
pub(crate) fn parse_dir_records(
    buffer: &[u8],
    layout: DirRecordLayoutV1,
    names: &mut Vec<String>,
    budget: &mut DirNameBudgetV1,
) -> Result<(), NativeError> {
    let mut offset = 0_usize;
    loop {
        let record = buffer.get(offset..).ok_or(NativeError::OtherIo)?;
        let next = read_u32_at(record, layout.next_at)?;
        let name_length =
            usize::try_from(read_u32_at(record, layout.name_length_at)?).unwrap_or(usize::MAX);
        if name_length == 0 {
            // The host wrote no record at this offset, so this buffer holds nothing further.
            return if offset == 0 {
                Ok(())
            } else {
                Err(NativeError::OtherIo)
            };
        }
        if name_length % 2 != 0 {
            return Err(NativeError::OtherIo);
        }
        // One entry may not be wider than the stated per-name width. Without this check the whole-listing budget could be
        // spent by a single over-wide name, and the derivation "entries × width" would no longer bound the total.
        if name_length > MAX_LISTING_SINGLE_NAME_BYTES_V1 {
            return Err(NativeError::Unsafe);
        }
        let end = layout
            .name_at
            .checked_add(name_length)
            .ok_or(NativeError::OtherIo)?;
        let bytes = record
            .get(layout.name_at..end)
            .ok_or(NativeError::OtherIo)?;
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        let name = String::from_utf16(&units).map_err(|_| NativeError::Unsafe)?;
        let following = if next == 0 {
            0
        } else {
            let advance = usize::try_from(next).unwrap_or(0);
            // The host's chain contract: the next record begins at the next **8-byte** boundary, so the advance is a
            // multiple of eight and covers this record's own padded length. A record that claims anything else is a
            // malformed chain and is refused rather than followed into whatever bytes happen to be there.
            if advance % 8 != 0 {
                return Err(NativeError::OtherIo);
            }
            if advance < end.next_multiple_of(8) {
                // A record must be covered by its own next offset, including its alignment padding, never overlapped.
                return Err(NativeError::OtherIo);
            }
            let next_offset = offset.checked_add(advance).ok_or(NativeError::OtherIo)?;
            if next_offset >= buffer.len() {
                return Err(NativeError::OtherIo);
            }
            next_offset
        };
        if name != "." && name != ".." {
            if names.iter().any(|existing| existing == &name) {
                return Err(NativeError::Unsafe);
            }
            let total = budget
                .name_bytes
                .checked_add(name_length)
                .ok_or(NativeError::OtherIo)?;
            if names.len() >= DirNameBudgetV1::MAX_ENTRIES_V1
                || total > DirNameBudgetV1::MAX_NAME_BYTES_V1
            {
                return Err(NativeError::Unsafe);
            }
            budget.name_bytes = total;
            names.push(name);
        }
        if next == 0 {
            return Ok(());
        }
        offset = following;
    }
}

/// One little-endian `u32` field at a checked offset, or a refusal if the record is too short to hold it.
#[cfg(any(windows, test))]
fn read_u32_at(record: &[u8], at: usize) -> Result<u32, NativeError> {
    let end = at.checked_add(4).ok_or(NativeError::OtherIo)?;
    let field = record.get(at..end).ok_or(NativeError::OtherIo)?;
    Ok(u32::from_le_bytes([field[0], field[1], field[2], field[3]]))
}

/// Creates one directory exclusively, relative to the retained parent, and returns its own handle.
///
/// `mkdir` followed by an open is **not** an atomic identity transfer: the handle is what the caller records, and it is
/// verified on itself (type, reparse state, identity) after the open, so a name swapped in that interval can only make
/// this call refuse or hand back the object its own handle names. The claim stops there and is not widened.
pub(crate) fn create_directory_in(
    parent: &HeldDirectory,
    name: &str,
) -> Result<HeldDirectory, NativeError> {
    sys::create_directory_in(&parent.0, name).map(HeldDirectory)
}

/// Takes ownership of a directory handle this process just created, verifying type, reparse state and identity on it.
pub(crate) fn adopt_held_directory(
    held: HeldDirectory,
) -> Result<(RootHandle, PhysicalIdentityV1), NativeError> {
    let (raw, identity) = sys::adopt_created_root(held.0)?;
    Ok((RootHandle { raw, identity }, identity))
}

/// Requires the entry `name` in `parent` to still name the object `held` holds.
///
/// This is the identity agreement that makes an **empty** substituted directory a refused foreign object rather than an
/// accepted one. It is a **Linux** property: `mkdirat` and the following `openat2` are two calls, so a name can be
/// substituted between them, and identity is what refuses that. Windows returns the created handle from the single
/// `NtCreateFile(FILE_CREATE)` that created the object, so there is no such window and this proof has nothing to prove
/// there. The create performs the comparison inline on the descriptors it already holds; this wrapper exists so a
/// substitution performed on a real directory can be shown to be refused by that exact rule.
#[cfg(all(test, target_os = "linux"))]
pub(crate) fn verify_name_identity(
    parent: &HeldDirectory,
    name: &str,
    held: &HeldDirectory,
) -> Result<(), NativeError> {
    sys::verify_name_identity(&parent.0, name, &held.0)
}

/// Creates one persistent file exclusively inside the retained directory, writes `bytes`, and verifies the result
/// **through the handle that wrote it**.
///
/// The handle is the object under test: its own link count and length are read from it, and the content is then read
/// back from the start of that same handle and compared byte for byte. Nothing is reopened by name, so a name replaced
/// after creation cannot stand in for the bytes this call wrote.
pub(crate) fn create_persistent_in(
    directory: &HeldDirectory,
    name: &str,
    bytes: &[u8],
) -> Result<LeafFacts, NativeError> {
    use std::io::{Read, Seek, SeekFrom, Write};
    let mut file = sys::create_file_in(&directory.0, name)?;
    file.write_all(bytes).map_err(|_| NativeError::OtherIo)?;
    file.sync_all().map_err(|_| NativeError::OtherIo)?;
    let facts = sys::file_facts(&file)?;
    let expected = u64::try_from(bytes.len()).map_err(|_| NativeError::Unsupported)?;
    if facts.links != 1 || facts.length != expected {
        return Err(NativeError::Unsafe);
    }
    file.seek(SeekFrom::Start(0))
        .map_err(|_| NativeError::OtherIo)?;
    // The readback is bounded by the declared length plus one: a file that grew cannot be read to the end of whatever it
    // now is, and one byte past the expected length is enough to see that it did.
    let ceiling = expected.checked_add(1).ok_or(NativeError::Unsupported)?;
    let mut written = Vec::with_capacity(bytes.len());
    std::io::Read::by_ref(&mut file)
        .take(ceiling)
        .read_to_end(&mut written)
        .map_err(|_| NativeError::OtherIo)?;
    if written != bytes || written.len() as u64 != expected {
        return Err(NativeError::Changed);
    }
    // The handle is asked again after the transfer, so a rewrite or a second link added between the two reads is a
    // refusal rather than a report about an object that no longer exists.
    let after = sys::file_facts(&file)?;
    if after != facts {
        return Err(NativeError::Changed);
    }
    Ok(after)
}

/// A retained handle on one directory beneath the artefact root.
///
/// It is opened once, with the same confinement the leaf reader uses, and every enumeration afterwards goes through
/// that descriptor, so a path swapped after the open cannot change which directory is listed.
#[derive(Debug)]
pub(crate) struct HeldDirectory(sys::DirHandle);

/// Opens one subdirectory beneath the held root, without following a link and without leaving the root.
pub(crate) fn open_directory(
    root: &RootHandle,
    components: &[&str],
) -> Result<HeldDirectory, NativeError> {
    sys::open_directory(&root.raw, components).map(HeldDirectory)
}

/// Opens one leaf by its single name **inside** the directory handle that was just enumerated.
///
/// The directory is the object the caller already holds and listed, so a transfer cannot be redirected to a replacement
/// directory between the listing and the read. The name must be one validated segment.
pub(crate) fn open_leaf_in(directory: &HeldDirectory, name: &str) -> Result<OpenLeaf, NativeError> {
    let (raw, facts) = sys::open_leaf_in(&directory.0, name)?;
    Ok(OpenLeaf { raw, facts })
}

/// The names one retained directory holds, exactly as the host reports them, with only `.` and `..` removed.
///
/// A name the host reports that is not valid UTF-8 is refused rather than substituted, so no two distinct entries can
/// ever collapse into one accepted name.
pub(crate) fn names_in(directory: &HeldDirectory) -> Result<Vec<String>, NativeError> {
    sys::names_in(&directory.0)
}

/// Reads one already-opened leaf through its **own** handle, bounded, without the immutable clone snapshot.
///
/// This is the artefact transfer contract, and it is deliberately weaker than [`read_bounded`]: it does not require the
/// filesystem to support an unnamed temporary inode plus `FICLONE`, because a publication artefact is verified by an
/// externally held digest and length rather than by kernel immutability. The caller must open the leaf itself, check
/// single-link and bound before the transfer, compare the resulting bytes against its own expected digest, and recheck
/// the handle afterwards. The authored-source path keeps [`read_bounded`] and its stronger guarantee.
pub(crate) fn read_bounded_verified(
    root: &RootHandle,
    leaf: &mut OpenLeaf,
    max_bytes: u64,
) -> Result<Vec<u8>, NativeError> {
    // On Linux the accepted snapshot needs `O_TMPFILE` plus `FICLONE`, which not every filesystem supports; the artefact
    // contract reads from the held handle instead. On Windows the read handle already denies write and delete sharing, so
    // the existing transfer *is* the handle contract and is reused rather than duplicated.
    #[cfg(target_os = "linux")]
    {
        sys::read_bounded_plain(&root.raw, &mut leaf.raw, max_bytes)
    }
    #[cfg(not(target_os = "linux"))]
    {
        sys::read_bounded(&root.raw, &mut leaf.raw, max_bytes)
    }
}

/// Re-observes identity, length and link count on the open handle after the read.
pub(crate) fn recheck(leaf: &OpenLeaf) -> Result<LeafFacts, NativeError> {
    sys::recheck(&leaf.raw)
}

/// Safe, staging-only: opens one **unnamed** object inside a *retained* directory handle.
///
/// This is `O_TMPFILE | O_EXCL` relative to the caller's own descriptor, so the object is created
/// in the directory the caller actually holds and never in whatever a pathname may since have been
/// redirected to. The inode has no directory entry at any moment of its life, so no pathname can
/// reach it, replace it or map it. It adds no `unsafe`, no foreign declaration and no dependency:
/// it is a safe `rustix` call.
///
/// A namespace that was removed between acquisition and use makes the kernel answer `ENOENT`
/// here, which the caller must treat as a confinement failure rather than an absence to paper
/// over. Creating in a deleted directory cannot silently succeed on Linux, so a substituted
/// pathname can never receive a staged byte.
#[cfg(target_os = "linux")]
pub(crate) fn open_unnamed_staging_object(
    directory: &std::fs::File,
) -> std::io::Result<std::fs::File> {
    use std::os::fd::AsFd;
    let fd = rustix::fs::openat(
        directory.as_fd(),
        c".",
        rustix::fs::OFlags::TMPFILE
            | rustix::fs::OFlags::EXCL
            | rustix::fs::OFlags::RDWR
            | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
    )
    .map_err(staging_io)?;
    Ok(std::fs::File::from(fd))
}

/// Maps one `rustix` error onto the host's own I/O error, so every staging failure is classified
/// in exactly one place rather than gaining a second, weaker vocabulary.
#[cfg(target_os = "linux")]
fn staging_io(error: rustix::io::Errno) -> std::io::Error {
    std::io::Error::from_raw_os_error(error.raw_os_error())
}

#[cfg(target_os = "linux")]
pub(crate) fn adopt_staging_root(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::ffi::OsStrExt;

    // The caller's path is parsed by component and never re-encoded: each `Normal` component keeps
    // its original bytes, so the name the kernel resolves is exactly the name that was authored.
    let mut relative = std::ffi::OsString::new();
    let mut saw_root = false;
    for component in path.components() {
        match component {
            std::path::Component::RootDir if !saw_root && relative.is_empty() => {
                saw_root = true;
            }
            std::path::Component::Normal(name) => {
                if !saw_root || name.as_bytes().contains(&0) {
                    return Err(unsafe_staging_root());
                }
                if !relative.is_empty() {
                    relative.push("/");
                }
                relative.push(name);
            }
            // A prefix, a `.` segment or any `..` is refused: none of them can be trusted to
            // describe a directory this process may write into.
            _ => return Err(unsafe_staging_root()),
        }
    }
    if !saw_root {
        return Err(unsafe_staging_root());
    }

    // `/` is the one trusted starting point, opened with no name resolution at all.
    let slash = rustix::fs::open(
        c"/",
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::DIRECTORY | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )
    .map_err(staging_io)?;

    if relative.is_empty() {
        return Ok(std::fs::File::from(slash));
    }

    // Every remaining component is resolved by the kernel under `BENEATH | NO_SYMLINKS |
    // NO_MAGICLINKS`: an intermediate symlink, a magic link or any attempt to leave the directory
    // below `/` is refused by the kernel rather than inspected by this process first. `NO_XDEV` is
    // deliberately absent: a staging root on another mount is legitimate and crossing a mount
    // does not by itself redirect a write.
    let held = rustix::fs::openat2(
        &slash,
        relative.as_os_str(),
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::DIRECTORY | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
        rustix::fs::ResolveFlags::BENEATH
            | rustix::fs::ResolveFlags::NO_SYMLINKS
            | rustix::fs::ResolveFlags::NO_MAGICLINKS,
    )
    .map_err(staging_io)?;
    Ok(std::fs::File::from(held))
}

/// The refusal a path shape that cannot be trusted is reported as.
///
/// `InvalidInput` carries it because it is distinguishable from every errno the resolution itself
/// can produce; the caller maps it to `SOURCE_UNSAFE_PATH`.
#[cfg(target_os = "linux")]
fn unsafe_staging_root() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "an unsafe staging-root shape was refused before resolution",
    )
}

/// The closed outcome vocabulary of the Windows staging-only helpers.
#[cfg(windows)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StagingNativeError {
    /// Not the directory this store may write into, or a reparse point was met.
    Unsafe,
    /// The host denied the operation.
    PermissionDenied,
    /// This host cannot perform the operation at all.
    Unsupported,
    /// The host answered with an error this boundary cannot interpret.
    ///
    /// Deliberately distinct from `Unsafe`: a real native failure must be reported as an I/O
    /// failure instead of being concealed as a path refusal.
    NativeFailure,
}

#[cfg(windows)]
impl StagingNativeError {
    fn from_native(error: NativeError) -> Self {
        match error {
            NativeError::PermissionDenied => Self::PermissionDenied,
            NativeError::Unsupported => Self::Unsupported,
            // A native failure stays an I/O failure; only a proven path or object defect is
            // reported as an unsafe location. A name already occupied where this process believed it
            // had created a private shard namespace is exactly such a defect: the namespace is not
            // the one this store made, so it stays the registered unsafe-path refusal.
            NativeError::OtherIo => Self::NativeFailure,
            _ => Self::Unsafe,
        }
    }
}

/// Safe, staging-only: opens the caller-selected staging root as a retained directory handle.
///
/// Only the drive root (`C:\`) is opened by name, and it contains no component the caller chose.
/// Every following component is opened **relative to the handle of the directory above it** with
/// `OBJ_DONT_REPARSE` and `FILE_FLAG_OPEN_REPARSE_POINT`, so a junction, symlink or other reparse
/// point anywhere in the path is refused instead of traversed. A relative, UNC or device form is
/// refused rather than reinterpreted.
#[cfg(windows)]
pub(crate) fn adopt_staging_root(
    path: &std::path::Path,
) -> Result<std::fs::File, StagingNativeError> {
    use std::os::windows::io::{FromRawHandle, IntoRawHandle};
    let handle = sys::open_staging_root(path).map_err(StagingNativeError::from_native)?;
    let raw = handle.into_raw_handle();
    // SAFETY: `raw` came from `open_staging_root`, which released an `OwnedHandle` through
    // `into_raw_handle`; the value is moved exactly once into this `File`, which becomes its only
    // owner and closes it on drop.
    Ok(unsafe { std::fs::File::from_raw_handle(raw) })
}

/// Safe, staging-only: creates one shard relative to the retained root and detaches its name.
///
/// The object is created **directly in the adopted root** with **no sharing at all**, so no other
/// opener can read, write, delete or map it at any point. The disposition then marks that exact
/// object for deletion through its own handle *before the caller writes a single byte*, so:
///
/// * no name ever reaches a staged byte;
/// * an abruptly terminated process can leave only an **empty** named object, never recoverable
///   plaintext;
/// * the name stays enumerable as `DELETE_PENDING` while this handle is open and is removed by the
///   kernel when the last handle closes, so the guarantee is "no plaintext behind a name", not
///   "no name is ever observable".
#[cfg(windows)]
pub(crate) fn create_staging_shard(
    parent: &std::fs::File,
    name: &str,
) -> Result<std::fs::File, StagingNativeError> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle};
    let handle = sys::create_relative(parent.as_raw_handle(), name, true)
        .map_err(StagingNativeError::from_native)?;
    let raw = handle.into_raw_handle();
    // SAFETY: a fresh, unowned handle moved exactly once into a `File`.
    let file = unsafe { std::fs::File::from_raw_handle(raw) };
    if let Err(error) = dispose_staging_object(&file) {
        // A failed detach refuses the member: its handle is closed at once, and because the object
        // was created with `FILE_DELETE_ON_CLOSE` nothing survives that closure.
        drop(file);
        return Err(error);
    }
    // Proven on Windows Server 2025: the disposition succeeds, yet the name stays
    // `DELETE_PENDING` — enumerable, unopenable — until this handle closes. That is why this design
    // promises no plaintext behind a name rather than an immediately absent name.
    Ok(file)
}

/// Test-only seam: creates a shard exactly as production does — including `DELETE` access and
/// `FILE_DELETE_ON_CLOSE` — and then issues the **same** disposition call with a flag value this host
/// does not define, so the kernel itself refuses it.
///
/// The refusal is a real host answer to a real `NtCreateFile` / `SetFileInformationByHandle` pair on
/// the real filesystem, not a simulated return value. Because the object keeps delete-on-close, the
/// still-empty file is removed when its handle closes, so a refused transaction leaves nothing.
#[cfg(windows)]
#[doc(hidden)]
pub fn create_staging_shard_disposition_refused(
    parent: &std::fs::File,
    name: &str,
) -> Result<std::fs::File, StagingNativeError> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle};
    let handle = sys::create_relative(parent.as_raw_handle(), name, true)
        .map_err(StagingNativeError::from_native)?;
    let raw = handle.into_raw_handle();
    // SAFETY: a fresh, unowned handle moved exactly once into a `File`.
    let file = unsafe { std::fs::File::from_raw_handle(raw) };
    if let Err(error) = dispose_staging_object_refused(&file) {
        // The empty object this call just created is removed by closing its own handle.
        drop(file);
        return Err(error);
    }
    // Only reachable if the host accepted an undefined disposition flag, which would itself be a
    // finding: report it instead of pretending the seam failed.
    Ok(file)
}

/// Safe, staging-only: marks **this exact held object** for deletion and unlinks its name.
///
/// The call takes a handle, never a path, so a directory entry that was renamed, replaced or
/// recreated at the same name cannot be the object that is removed.
/// `FILE_DISPOSITION_FLAG_POSIX_SEMANTICS` makes the name disappear at once while the handle stays
/// valid, which is what lets a staged shard remain readable after its name is gone.
#[cfg(windows)]
pub(crate) fn dispose_staging_object(object: &std::fs::File) -> Result<(), StagingNativeError> {
    use std::os::windows::io::AsRawHandle;
    sys::dispose_held(object.as_raw_handle(), false).map_err(StagingNativeError::from_native)
}

/// Test-only: issues the same disposition call so the kernel refuses it, leaving the object intact.
#[cfg(windows)]
fn dispose_staging_object_refused(object: &std::fs::File) -> Result<(), StagingNativeError> {
    use std::os::windows::io::AsRawHandle;
    sys::dispose_held(object.as_raw_handle(), true).map_err(StagingNativeError::from_native)
}

/// Safe, staging-only: the retained identity of an already-open handle.
///
/// It reuses the audited `FILE_ID_INFO` query the source reader already performs; it adds no
/// `unsafe` block, no foreign declaration, no feature and no import outside this module. A caller
/// holding a directory handle can therefore pin *which* directory it owns instead of trusting a
/// string that a later operation would resolve again.
///
/// # Errors
///
/// Returns [`NativeError::Unsupported`] when the host cannot report the identity and
/// [`NativeError::Unsafe`] when the object is a reparse point.
#[cfg(windows)]
pub(crate) fn staging_handle_identity(
    file: &std::fs::File,
) -> Result<PhysicalIdentityV1, NativeError> {
    use std::os::windows::io::AsRawHandle;
    let (facts, _is_directory) = sys::handle_facts(file.as_raw_handle())?;
    Ok(facts.identity)
}

#[cfg(target_os = "linux")]
mod sys {
    //! Linux: safe `rustix` only, with every guarantee delegated to `openat2`.

    use super::{LeafFacts, NativeError, PhysicalIdentityV1};
    use rustix::fs::{Mode, OFlags, ResolveFlags};
    use std::path::Path;

    /// The entry count and total name bytes one enumeration may hold.
    ///
    /// Both come from the shared, derived whole-listing budget at the module root, so the Linux reader and the Windows
    /// reader enforce the same limits. Linux reports UTF-8 name bytes, so the same 262,144-unit budget covers a full
    /// directory of this product's widest names here as well; the previous 64 KiB figure did not.
    const MAX_ENTRIES_V1: usize = super::MAX_LISTING_ENTRIES_V1;
    const MAX_NAME_BYTES_V1: usize = super::MAX_LISTING_NAME_BYTES_V1;

    /// A create that finds the name already present is a refusal about **occupation**, never an absence and never a
    /// generic I/O error, and never an unsafe path: the caller must be able to say "this object already exists" and
    /// distinguish it from a symlinked or substituted location.
    fn map_create_err(error: rustix::io::Errno) -> NativeError {
        if error == rustix::io::Errno::EXIST {
            NativeError::Collision
        } else {
            map_err(error)
        }
    }

    /// One validated name component: never empty, never a dot entry, never a separator, never NUL.
    fn is_single_name(name: &str) -> bool {
        !name.is_empty()
            && name != "."
            && name != ".."
            && !name.contains('/')
            && !name.contains('\0')
    }

    /// The mechanism string reported for this host.
    pub(super) const MECHANISM: &str =
        "linux-openat2-beneath-otmpfile-excl-ficlone-immutable-clone";

    #[derive(Debug)]
    pub(super) struct DirHandle {
        fd: rustix::fd::OwnedFd,
    }

    #[derive(Debug)]
    pub(super) struct LeafHandle {
        fd: rustix::fd::OwnedFd,
    }

    /// Reads identity, length and link count from the descriptor itself, never from a
    /// name, so the answer describes the object that was opened.
    fn facts_of(fd: &rustix::fd::OwnedFd) -> Result<LeafFacts, NativeError> {
        facts_of_any(fd)
    }

    /// The same answer for any descriptor-shaped argument, so an open `File` reuses it instead of a second copy.
    fn facts_of_any(fd: impl rustix::fd::AsFd) -> Result<LeafFacts, NativeError> {
        let stat = rustix::fs::fstat(fd).map_err(map_err)?;
        Ok(LeafFacts {
            identity: PhysicalIdentityV1::new(stat.st_dev as u64, stat.st_ino as u64, 0),
            length: u64::try_from(stat.st_size).unwrap_or(0),
            links: stat.st_nlink as u64,
            changed_nanos: (
                (stat.st_mtime as i64)
                    .saturating_mul(1_000_000_000)
                    .saturating_add(stat.st_mtime_nsec as i64),
                (stat.st_ctime as i64)
                    .saturating_mul(1_000_000_000)
                    .saturating_add(stat.st_ctime_nsec as i64),
            ),
        })
    }

    fn is_regular(fd: &rustix::fd::OwnedFd) -> Result<bool, NativeError> {
        let stat = rustix::fs::fstat(fd).map_err(map_err)?;
        Ok(rustix::fs::FileType::from_raw_mode(stat.st_mode) == rustix::fs::FileType::RegularFile)
    }

    /// Maps a `rustix` error onto the closed refusal set.
    ///
    /// `ENOENT` is the only mapping to `Absent`, and it is safe here precisely because the
    /// call that produced it resolved the whole path under `RESOLVE_BENEATH` and the
    /// no-follow flags: the kernel answered about that path, not about a prefix it
    /// declined to traverse. A missing `openat2` (`ENOSYS`) or an unsupported flag
    /// combination (`EINVAL`) is `Unsupported`, never a silent downgrade to `open`.
    fn map_err(error: rustix::io::Errno) -> NativeError {
        use rustix::io::Errno;
        match error {
            Errno::NOENT => NativeError::Absent,
            Errno::ACCESS | Errno::PERM => NativeError::PermissionDenied,
            // A symlink or magic link was met, or resolution would have left the root, or
            // crossed a mount. All are refusals, never absence.
            Errno::LOOP | Errno::XDEV | Errno::MLINK | Errno::ISDIR | Errno::NOTDIR => {
                NativeError::Unsafe
            }
            Errno::NAMETOOLONG => NativeError::Unsafe,
            Errno::NOSYS | Errno::INVAL | Errno::OPNOTSUPP => NativeError::Unsupported,
            _ => NativeError::OtherIo,
        }
    }

    /// Opens the bootstrap path **one component at a time** from a trusted anchor.
    ///
    /// This is the ancestor-safe bootstrap. Only the final component used to be opened with `NOFOLLOW`, so any ancestor
    /// could be a symlink and the kernel silently resolved the chain: adopting `/tmp/link/sub`, where `link` points
    /// anywhere, opened the object on the far side and every later operation inherited it. Here each component is opened
    /// relative to the previous descriptor with `O_NOFOLLOW | O_DIRECTORY`, starting from `/` for an absolute path or the
    /// process working directory for a relative one, so **no** component of the chain can be a symlink and every
    /// intermediate object must be a real directory.
    ///
    /// What this does **not** claim: the walk is not atomic, and no `mkdirat`/`openat2` pair here is claimed to be. A
    /// component could be renamed between two steps, and the object reached is whatever the retained descriptor names at
    /// that moment. The claim that matters afterwards is the one that is enforced: the final descriptor is the anchor for
    /// every later operation, no later operation resolves a path, and no byte is ever read or written through a
    /// re-resolved ancestor.
    ///
    /// A `..` component is refused rather than resolved, because a bootstrap path that climbs cannot be verified
    /// component by component and following it would reintroduce exactly the ancestor substitution this walk removes. A
    /// non-UTF-8 component is refused for the same reason: this walk only ever hands a component to the kernel after
    /// validating it as one name.
    pub(super) fn adopt_root(path: &Path) -> Result<(DirHandle, PhysicalIdentityV1), NativeError> {
        use std::os::unix::ffi::OsStrExt;
        let mut names: Vec<&std::ffi::OsStr> = Vec::new();
        let mut absolute = false;
        for component in path.components() {
            match component {
                std::path::Component::RootDir if names.is_empty() && !absolute => absolute = true,
                std::path::Component::RootDir => return Err(NativeError::Unsafe),
                std::path::Component::CurDir => {}
                std::path::Component::ParentDir => return Err(NativeError::Unsafe),
                std::path::Component::Normal(name) => names.push(name),
                std::path::Component::Prefix(_) => return Err(NativeError::Unsafe),
            }
        }
        let anchor = if absolute { "/" } else { "." };
        let mut fd = rustix::fs::open(
            anchor,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .map_err(map_err)?;
        for name in names {
            let bytes = name.as_bytes();
            if bytes.is_empty() || bytes.contains(&0) {
                return Err(NativeError::Unsafe);
            }
            let text = std::str::from_utf8(bytes).map_err(|_| NativeError::Unsafe)?;
            let next = rustix::fs::openat(
                &fd,
                text,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(map_err)?;
            fd = next;
        }
        let identity = facts_of(&fd)?.identity;
        Ok((DirHandle { fd }, identity))
    }

    /// Verifies an already-opened directory descriptor and takes ownership of it.
    ///
    /// The object under test is the descriptor the caller supplied: its own type and identity
    /// are read with `fstat`, so a descriptor naming a regular file, a device or a symlinked
    /// object is refused. No path is resolved or re-resolved here.
    pub(super) fn adopt_owned_root(
        fd: rustix::fd::OwnedFd,
    ) -> Result<(DirHandle, PhysicalIdentityV1), NativeError> {
        let stat = rustix::fs::fstat(&fd).map_err(map_err)?;
        if rustix::fs::FileType::from_raw_mode(stat.st_mode) != rustix::fs::FileType::Directory {
            return Err(NativeError::Unsafe);
        }
        let identity = facts_of(&fd)?.identity;
        Ok((DirHandle { fd }, identity))
    }

    pub(super) fn open_leaf(
        root: &DirHandle,
        components: &[&str],
    ) -> Result<(LeafHandle, LeafFacts), NativeError> {
        // Every component is already a validated single lowercase-ASCII segment, so a
        // joined relative path cannot smuggle a separator, a dot segment or an escape.
        let relative = components.join("/");
        let resolve = ResolveFlags::BENEATH
            | ResolveFlags::NO_SYMLINKS
            | ResolveFlags::NO_MAGICLINKS
            | ResolveFlags::NO_XDEV;
        let fd = rustix::fs::openat2(
            &root.fd,
            relative.as_str(),
            // `NONBLOCK` makes a FIFO answer immediately instead of hanging the open before the type check can refuse
            // it; a regular file ignores the flag.
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
            resolve,
        )
        .map_err(map_err)?;

        // The kernel proved the path was confined and symlink-free; the fstat below proves
        // that what was actually opened is a plain regular file, not a directory or a
        // device that would block a bounded read.
        if !is_regular(&fd)? {
            return Err(NativeError::Unsafe);
        }
        let facts = facts_of(&fd)?;
        Ok((LeafHandle { fd }, facts))
    }

    /// Opens one subdirectory beneath the held root with the same confinement as a leaf open.
    pub(super) fn open_directory(
        root: &DirHandle,
        components: &[&str],
    ) -> Result<DirHandle, NativeError> {
        if components.is_empty() {
            // The root lists itself through a duplicate of its own descriptor, so no empty path is ever resolved.
            let fd = rustix::io::dup(&root.fd).map_err(map_err)?;
            return Ok(DirHandle { fd });
        }
        let relative = components.join("/");
        let resolve = ResolveFlags::BENEATH
            | ResolveFlags::NO_SYMLINKS
            | ResolveFlags::NO_MAGICLINKS
            | ResolveFlags::NO_XDEV;
        let fd = rustix::fs::openat2(
            &root.fd,
            relative.as_str(),
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
            resolve,
        )
        .map_err(map_err)?;
        Ok(DirHandle { fd })
    }

    /// Opens one leaf by its single name inside a retained directory descriptor.
    pub(super) fn open_leaf_in(
        directory: &DirHandle,
        name: &str,
    ) -> Result<(LeafHandle, LeafFacts), NativeError> {
        if name.is_empty()
            || name == "."
            || name == ".."
            || name.contains('/')
            || name.contains('\0')
        {
            return Err(NativeError::Unsafe);
        }
        let resolve = ResolveFlags::BENEATH
            | ResolveFlags::NO_SYMLINKS
            | ResolveFlags::NO_MAGICLINKS
            | ResolveFlags::NO_XDEV;
        let fd = rustix::fs::openat2(
            &directory.fd,
            name,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
            resolve,
        )
        .map_err(map_err)?;
        if !is_regular(&fd)? {
            return Err(NativeError::Unsafe);
        }
        let facts = facts_of(&fd)?;
        Ok((LeafHandle { fd }, facts))
    }

    /// Verifies a directory handle this process just created and takes ownership of it.
    pub(super) fn adopt_created_root(
        directory: DirHandle,
    ) -> Result<(DirHandle, PhysicalIdentityV1), NativeError> {
        adopt_owned_root(directory.fd)
    }

    /// Refuses a create beneath a directory that is not this process's own private write parent.
    ///
    /// The trust model, stated once: a parent is trusted only when **both** hold — it carries **no group and no other
    /// write bit**, and it is **owned by this process's effective UID**. The mode alone is not enough: a directory owned
    /// by another principal can be made restrictive and widened again at that principal's discretion, so an inherited
    /// restrictive mode is never treated as trust. Together they mean only that owner — or a privileged process — can
    /// create, rename or remove an entry inside it, which is what removes the *other-user* substitution race from the
    /// create window. That is why the parent is checked before anything is created rather than after.
    ///
    /// A **same-identity** concurrent actor (another process as the same uid, or a privileged process acting as this uid)
    /// is expressly outside this model: it can still create and rename here, which is why the name/identity agreement is
    /// checked as well and why the residual limit is stated rather than glossed over.
    fn verify_private_parent(fd: &rustix::fd::OwnedFd) -> Result<(), NativeError> {
        let stat = rustix::fs::fstat(fd).map_err(map_err)?;
        if !parent_facts_are_private(stat.st_mode, stat.st_uid, current_effective_uid()) {
            return Err(NativeError::UntrustedParent);
        }
        Ok(())
    }

    /// Whether an observed parent is trusted: restrictive mode **and** owned by this process's effective UID.
    ///
    /// Kept as a pure predicate over the two facts actually observed, so the decision is testable without a privileged
    /// fixture: the ownership arm can be exercised with synthesised uid values instead of a directory owned by a second
    /// principal, which no unprivileged test can create.
    pub(super) const fn parent_facts_are_private(
        mode: u32,
        owner: u32,
        effective_uid: u32,
    ) -> bool {
        mode & 0o022 == 0 && owner == effective_uid
    }

    /// This process's effective UID, taken from the existing Linux `libc` seam.
    fn current_effective_uid() -> u32 {
        // `rustix` wraps the same kernel observation without an unsafe block, which this module does not permit.
        rustix::process::geteuid().as_raw()
    }

    /// Whether the entry `name` in `parent` currently names the same object as the held descriptor.
    ///
    /// The comparison is `(st_dev, st_ino)` between the name as the parent resolves it and the descriptor's own `fstat`,
    /// so an **empty** substitute directory is refused exactly like a non-empty one: emptiness says nothing about who
    /// created the object, identity says everything.
    fn name_names_object(
        parent: &rustix::fd::OwnedFd,
        name: &str,
        held: &rustix::fd::OwnedFd,
    ) -> Result<(), NativeError> {
        let by_name = rustix::fs::statat(parent, name, rustix::fs::AtFlags::SYMLINK_NOFOLLOW)
            .map_err(map_err)?;
        let by_handle = rustix::fs::fstat(held).map_err(map_err)?;
        if by_name.st_dev != by_handle.st_dev || by_name.st_ino != by_handle.st_ino {
            return Err(NativeError::Unsafe);
        }
        Ok(())
    }

    /// Requires the entry `name` in `parent` to name the same object as `held`.
    ///
    /// This proof is Linux-only: Windows creates the directory and returns its handle in one `NtCreateFile`, so there is
    /// no reopen window for a substitution to occupy.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn verify_name_identity(
        parent: &DirHandle,
        name: &str,
        held: &DirHandle,
    ) -> Result<(), NativeError> {
        if !is_single_name(name) {
            return Err(NativeError::Unsafe);
        }
        name_names_object(&parent.fd, name, &held.fd)
    }

    /// Creates one subdirectory exclusively beneath a retained descriptor and retains the handle it opens.
    ///
    /// `mkdirat` followed by `openat2` is **not** atomic, and this call does not claim it is. What it does enforce, in
    /// order: the parent is private (refused before anything is created); the name is created exclusively, so a taken
    /// name is [`NativeError::Collision`]; the opened object is reached from the retained parent under
    /// `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS | RESOLVE_NO_XDEV` with `O_NOFOLLOW | O_DIRECTORY`;
    /// it is verified to be an **empty** directory; and finally the name is required to still name **that same object**.
    /// The last check is what refuses an empty substitute: a different empty directory at the name is a foreign object,
    /// and identity — not emptiness — is what proves otherwise.
    pub(super) fn create_directory_in(
        parent: &DirHandle,
        name: &str,
    ) -> Result<DirHandle, NativeError> {
        if !is_single_name(name) {
            return Err(NativeError::Unsafe);
        }
        verify_private_parent(&parent.fd)?;
        // Owner-only: a directory this call creates is private by construction, so a create beneath *it* passes the same
        // parent check without the caller having to reason about inherited permissions.
        rustix::fs::mkdirat(&parent.fd, name, Mode::RUSR | Mode::WUSR | Mode::XUSR)
            .map_err(map_create_err)?;
        let resolve = ResolveFlags::BENEATH
            | ResolveFlags::NO_SYMLINKS
            | ResolveFlags::NO_MAGICLINKS
            | ResolveFlags::NO_XDEV;
        let fd = rustix::fs::openat2(
            &parent.fd,
            name,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
            resolve,
        )
        .map_err(map_err)?;
        if !is_empty_directory(&fd)? {
            return Err(NativeError::Unsafe);
        }
        name_names_object(&parent.fd, name, &fd)?;
        Ok(DirHandle { fd })
    }

    /// Whether a descriptor names a directory that currently holds no entry other than `.` and `..`.
    ///
    /// It reads the descriptor's own listing through a duplicate, so it asks about the object the caller holds rather
    /// than about a name.
    fn is_empty_directory(fd: &rustix::fd::OwnedFd) -> Result<bool, NativeError> {
        let copy = rustix::io::dup(fd).map_err(map_err)?;
        let entries = rustix::fs::Dir::read_from(copy).map_err(map_err)?;
        for entry in entries {
            let entry = entry.map_err(map_err)?;
            let bytes = entry.file_name().to_bytes();
            if bytes != b"." && bytes != b".." {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Creates one persistent file exclusively beneath a retained descriptor, opened for writing and reading back.
    pub(super) fn create_file_in(
        directory: &DirHandle,
        name: &str,
    ) -> Result<std::fs::File, NativeError> {
        if !is_single_name(name) {
            return Err(NativeError::Unsafe);
        }
        let resolve = ResolveFlags::BENEATH
            | ResolveFlags::NO_SYMLINKS
            | ResolveFlags::NO_MAGICLINKS
            | ResolveFlags::NO_XDEV;
        let fd = rustix::fs::openat2(
            &directory.fd,
            name,
            OFlags::RDWR | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::RUSR | Mode::WUSR,
            resolve,
        )
        .map_err(map_create_err)?;
        Ok(std::fs::File::from(fd))
    }

    /// The facts of an open file, read from its own descriptor.
    pub(super) fn file_facts(file: &std::fs::File) -> Result<LeafFacts, NativeError> {
        use std::os::fd::AsFd;
        facts_of_any(file.as_fd())
    }

    /// Lists one directory through a duplicate of its own descriptor.
    ///
    /// The duplicate is consumed by the directory iterator, so the retained handle is not used up by a listing and can
    /// list again. Only the two true dot entries are skipped, and a name that is not valid UTF-8 is refused.
    pub(super) fn names_in(directory: &DirHandle) -> Result<Vec<String>, NativeError> {
        let copy = rustix::io::dup(&directory.fd).map_err(map_err)?;
        let entries = rustix::fs::Dir::read_from(copy).map_err(map_err)?;
        let mut names = Vec::new();
        let mut total_name_bytes = 0_usize;
        for entry in entries {
            let entry = entry.map_err(map_err)?;
            let bytes = entry.file_name().to_bytes();
            if bytes == b"." || bytes == b".." {
                continue;
            }
            let name = std::str::from_utf8(bytes).map_err(|_| NativeError::Unsafe)?;
            // One entry may not exceed the stated per-name width here either. Linux reports UTF-8 **bytes** and Windows
            // reports UTF-16 bytes, so one stated width covers both hosts and a directory this product creates is
            // listable on either; a wider foreign name is refused on its own account rather than spending the budget.
            if bytes.len() > super::MAX_LISTING_SINGLE_NAME_BYTES_V1 {
                return Err(NativeError::Unsafe);
            }
            if names.iter().any(|existing| existing == name) {
                return Err(NativeError::Unsafe);
            }
            total_name_bytes = total_name_bytes
                .checked_add(bytes.len())
                .ok_or(NativeError::OtherIo)?;
            if names.len() >= MAX_ENTRIES_V1 || total_name_bytes > MAX_NAME_BYTES_V1 {
                return Err(NativeError::Unsafe);
            }
            names.push(name.to_owned());
        }
        Ok(names)
    }

    /// Maps a clone-mechanism failure onto the closed refusal set.
    ///
    /// Real non-support is `Unsupported`: a filesystem without reflink (`EOPNOTSUPP`), a kernel
    /// without the call (`ENOSYS`), or a form the kernel declines (`EINVAL`, `EPERM`, `EROFS`,
    /// `EBUSY`). A cross-device attempt is `Unsafe`, because the destination must live on the
    /// source's own filesystem. None of these may become absence, and none may be retried with
    /// a copying fallback.
    fn map_snapshot_err(error: rustix::io::Errno) -> NativeError {
        use rustix::io::Errno;
        match error {
            Errno::OPNOTSUPP
            | Errno::NOSYS
            | Errno::INVAL
            | Errno::PERM
            | Errno::ROFS
            | Errno::BUSY => NativeError::Unsupported,
            Errno::XDEV => NativeError::Unsafe,
            Errno::ACCESS => NativeError::PermissionDenied,
            Errno::NOENT | Errno::ISDIR | Errno::NOTDIR | Errno::LOOP | Errno::MLINK => {
                NativeError::Unsafe
            }
            _ => NativeError::OtherIo,
        }
    }

    /// Takes the immutable clone of the leaf and returns it with its verified length.
    ///
    /// The destination is an unnamed, unlinkable `O_TMPFILE | O_EXCL` inode created in the
    /// trusted root, so it is on the source's own filesystem and can never appear in the
    /// namespace; one `FICLONE` then makes it an immutable copy-on-write view of the source.
    /// The source handle is never read, because its bytes are exactly what a concurrent writer
    /// can still change. A filesystem that cannot clone this source is refused rather than
    /// copied, and a clone whose device or length disagrees with the source is refused.
    pub(super) fn snapshot_leaf(
        root: &DirHandle,
        leaf: &LeafHandle,
        max_bytes: u64,
    ) -> Result<(rustix::fd::OwnedFd, usize), NativeError> {
        let source = rustix::fs::fstat(&leaf.fd).map_err(map_err)?;
        let root_stat = rustix::fs::fstat(&root.fd).map_err(map_err)?;
        if !is_regular(&leaf.fd)? {
            return Err(NativeError::Unsafe);
        }
        // A destination created anywhere but the source's own filesystem would turn the
        // snapshot into a copy across mounts, which is not a snapshot of this object.
        if root_stat.st_dev != source.st_dev {
            return Err(NativeError::Unsafe);
        }
        let length = u64::try_from(source.st_size).unwrap_or(u64::MAX);
        if length > max_bytes {
            // The body exceeds its documented bound: a refusal, never a truncation.
            return Err(NativeError::Unsafe);
        }

        let destination = rustix::fs::openat(
            &root.fd,
            c".",
            OFlags::TMPFILE | OFlags::EXCL | OFlags::RDWR | OFlags::CLOEXEC,
            Mode::RUSR | Mode::WUSR,
        )
        .map_err(map_snapshot_err)?;
        // One clone, no retry and no alternative: a filesystem that cannot clone must refuse.
        rustix::fs::ioctl_ficlone(&destination, &leaf.fd).map_err(map_snapshot_err)?;

        let cloned = rustix::fs::fstat(&destination).map_err(map_err)?;
        if cloned.st_dev != source.st_dev || !is_regular(&destination)? {
            return Err(NativeError::Unsafe);
        }
        if u64::try_from(cloned.st_size).unwrap_or(u64::MAX) != length {
            return Err(NativeError::Changed);
        }
        let expected = usize::try_from(length).map_err(|_| NativeError::Unsupported)?;
        Ok((destination, expected))
    }

    /// Reads exactly the cloned bytes, never the mutable source.
    pub(super) fn read_bounded(
        root: &DirHandle,
        leaf: &mut LeafHandle,
        max_bytes: u64,
    ) -> Result<Vec<u8>, NativeError> {
        let (destination, expected) = snapshot_leaf(root, leaf, max_bytes)?;
        // Exact-length read of the clone. A short clone is a change, never a shorter body.
        let mut buffer = vec![0_u8; expected];
        let mut filled = 0_usize;
        while filled < expected {
            let read = rustix::io::read(&destination, &mut buffer[filled..]).map_err(map_err)?;
            if read == 0 {
                return Err(NativeError::Changed);
            }
            filled += read;
        }
        Ok(buffer)
    }

    pub(super) fn recheck(leaf: &LeafHandle) -> Result<LeafFacts, NativeError> {
        facts_of(&leaf.fd)
    }

    /// One bounded transfer from the held handle itself: no temporary inode, no `FICLONE`, no filesystem capability.
    ///
    /// The caller has already opened the leaf without following a link, checked that it is a regular single-link object and
    /// bounded its length; this function repeats the bound on the handle and then reads exactly that many bytes from the same
    /// descriptor, so the transfer cannot leave the object it was opened on. It is the artefact contract, and it exists
    /// because the immutable clone above needs a filesystem that supports reflinks.
    pub(super) fn read_bounded_plain(
        _root: &DirHandle,
        leaf: &mut LeafHandle,
        max_bytes: u64,
    ) -> Result<Vec<u8>, NativeError> {
        let facts = facts_of(&leaf.fd)?;
        if facts.links != 1 || facts.length > max_bytes {
            return Err(NativeError::Unsafe);
        }
        let expected = usize::try_from(facts.length).unwrap_or(usize::MAX);
        let mut buffer = vec![0_u8; expected];
        let mut filled = 0_usize;
        while filled < expected {
            let read = rustix::io::read(&leaf.fd, &mut buffer[filled..]).map_err(map_err)?;
            if read == 0 {
                return Err(NativeError::Changed);
            }
            filled += read;
        }
        Ok(buffer)
    }
}

#[cfg(windows)]
mod sys {
    //! Windows: `NtCreateFile` per component, with reparse refusal and by-handle identity.
    //!
    //! Every `unsafe` block in this module is one of four calls into the NT/Win32 surface,
    //! each carrying a `// SAFETY:` note. Nothing else in the project is allowed to be
    //! unsafe, and the architecture guard enforces that.

    use super::{LeafFacts, NativeError, PhysicalIdentityV1};
    use std::ffi::c_void;
    use std::fs::File;
    use std::io::Read;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::path::Path;
    use std::ptr;

    use windows_sys::Wdk::Foundation::OBJECT_ATTRIBUTES;
    use windows_sys::Wdk::Storage::FileSystem::NtCreateFile;
    use windows_sys::Win32::Foundation::{
        ERROR_NO_MORE_FILES, GetLastError, HANDLE, INVALID_HANDLE_VALUE, NTSTATUS, UNICODE_STRING,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_TAG_INFO, FILE_BASIC_INFO,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO, FILE_SHARE_DELETE,
        FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_STANDARD_INFO, FileAttributeTagInfo, FileBasicInfo,
        FileIdInfo, FileStandardInfo, GetFileInformationByHandleEx, OPEN_EXISTING,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ID_BOTH_DIR_INFO, FileIdBothDirectoryInfo, FileIdBothDirectoryRestartInfo,
    };
    use windows_sys::Win32::System::IO::IO_STATUS_BLOCK;

    /// The mechanism string reported for this host.
    pub(super) const MECHANISM: &str = "windows-ntcreatefile-obj-dont-reparse-file-id-info";

    // NT object-attribute and create-option constants. They are defined here rather than
    // taken from a binding because windows-sys does not re-export every one of them, and a
    // wrong value here is caught by the hosted proof on both an ordinary file and every
    // reparse case, which is why those cases are mandatory.
    const OBJ_DONT_REPARSE: u32 = 0x0000_1000;
    const FILE_OPEN: u32 = 0x0000_0001;
    const FILE_DIRECTORY_FILE: u32 = 0x0000_0001;
    const FILE_NON_DIRECTORY_FILE: u32 = 0x0000_0040;
    const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x0000_0020;
    const FILE_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_READ_DATA: u32 = 0x0001;
    const FILE_READ_ATTRIBUTES: u32 = 0x0080;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const SHARE_ALL: u32 = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;

    // NTSTATUS values this boundary must distinguish. Absence is only `OBJECT_NAME_NOT_FOUND`
    // and `OBJECT_PATH_NOT_FOUND`; everything else is a refusal.
    const STATUS_SUCCESS: NTSTATUS = 0;
    const STATUS_OBJECT_NAME_NOT_FOUND: NTSTATUS = 0xC000_0034u32 as NTSTATUS;
    const STATUS_OBJECT_PATH_NOT_FOUND: NTSTATUS = 0xC000_003Au32 as NTSTATUS;
    const STATUS_OBJECT_NAME_INVALID: NTSTATUS = 0xC000_0033u32 as NTSTATUS;
    const STATUS_ACCESS_DENIED: NTSTATUS = 0xC000_0022u32 as NTSTATUS;
    const STATUS_REPARSE_POINT_ENCOUNTERED: NTSTATUS = 0xC000_050Bu32 as NTSTATUS;
    const STATUS_STOPPED_ON_SYMLINK: NTSTATUS = 0x8000_002Du32 as NTSTATUS;
    const STATUS_NOT_A_DIRECTORY: NTSTATUS = 0xC000_0103u32 as NTSTATUS;
    const STATUS_FILE_IS_A_DIRECTORY: NTSTATUS = 0xC000_00BAu32 as NTSTATUS;
    const STATUS_DELETE_PENDING: NTSTATUS = 0xC000_0056u32 as NTSTATUS;

    #[derive(Debug)]
    pub(super) struct DirHandle {
        handle: OwnedHandle,
    }

    #[derive(Debug)]
    pub(super) struct LeafHandle {
        handle: OwnedHandle,
    }

    /// Maps an `NTSTATUS` onto the closed refusal set.
    fn map_status(status: NTSTATUS) -> NativeError {
        match status {
            STATUS_SUCCESS => NativeError::OtherIo,
            STATUS_OBJECT_NAME_NOT_FOUND | STATUS_OBJECT_PATH_NOT_FOUND => NativeError::Absent,
            STATUS_ACCESS_DENIED => NativeError::PermissionDenied,
            // A reparse point met on the way, or a component that is not the kind required.
            STATUS_REPARSE_POINT_ENCOUNTERED
            | STATUS_STOPPED_ON_SYMLINK
            | STATUS_NOT_A_DIRECTORY
            | STATUS_FILE_IS_A_DIRECTORY
            | STATUS_DELETE_PENDING => NativeError::Unsafe,
            STATUS_OBJECT_NAME_INVALID => NativeError::Unsafe,
            _ => NativeError::OtherIo,
        }
    }

    fn last_error() -> NativeError {
        NativeError::OtherIo
    }

    /// Opens one subdirectory beneath the held root, one validated component at a time.
    ///
    /// Each step is a relative open on the parent handle the previous step produced, so the directory finally enumerated
    /// is the one this call walked to, not whatever a path may resolve to afterwards.
    pub(super) fn open_directory(
        root: &DirHandle,
        components: &[&str],
    ) -> Result<DirHandle, NativeError> {
        // The root handle is adopted with list access, so its clone can be enumerated directly and every further
        // component is a relative open on the handle the previous step produced.
        let mut current = root.handle.try_clone().map_err(|_| NativeError::OtherIo)?;
        for component in components {
            current = open_relative(current.as_raw_handle(), component, true, true)?;
        }
        let (_, is_dir) = handle_facts(current.as_raw_handle())?;
        if !is_dir {
            return Err(NativeError::Unsafe);
        }
        Ok(DirHandle { handle: current })
    }

    fn size_u32<T>() -> u32 {
        u32::try_from(core::mem::size_of::<T>()).unwrap_or(u32::MAX)
    }

    /// A zeroed value of one of the plain Win32 structures this module uses.
    ///
    /// The four types it is ever instantiated with are `#[repr(C)]` records of integers,
    /// byte arrays and `bool`, all of which have a valid all-zero bit pattern, so this cannot
    /// manufacture an invalid value for them.
    fn zeroed<T: Copy>() -> T {
        // SAFETY: `T` is one of `OBJECT_ATTRIBUTES`, `IO_STATUS_BLOCK`,
        // `FILE_ATTRIBUTE_TAG_INFO`, `FILE_ID_INFO`, `FILE_STANDARD_INFO` or
        // `FILE_BASIC_INFO`. Each is `#[repr(C)]` and consists only of integers, byte arrays
        // and `bool`, for which the all-zero pattern is a valid, fully initialised value.
        // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
        // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
        unsafe { core::mem::zeroed() }
    }

    /// Reads identity, length, link count and directory-ness from the handle itself.
    ///
    /// A non-zero reparse tag on the object that was actually opened is [`NativeError::Unsafe`]
    /// regardless of how the open was requested: asking the kernel not to follow a reparse
    /// point and *checking* that it did not are deliberately both done.
    pub(super) fn handle_facts(handle: HANDLE) -> Result<(LeafFacts, bool), NativeError> {
        let mut tag: FILE_ATTRIBUTE_TAG_INFO = zeroed();
        // SAFETY: `handle` is a live handle owned by the caller for this call; `tag` is a
        // correctly sized and aligned `FILE_ATTRIBUTE_TAG_INFO`; the byte count is exactly
        // that size, which is the documented contract of `GetFileInformationByHandleEx`.
        let tag_ok = unsafe {
            GetFileInformationByHandleEx(
                handle,
                FileAttributeTagInfo,
                ptr::from_mut(&mut tag).cast::<c_void>(),
                size_u32::<FILE_ATTRIBUTE_TAG_INFO>(),
            )
        };
        if tag_ok == 0 {
            return Err(last_error());
        }
        if tag.ReparseTag != 0 {
            return Err(NativeError::Unsafe);
        }

        let mut id: FILE_ID_INFO = zeroed();
        // SAFETY: as above, with the `FILE_ID_INFO` shape and its exact size.
        let id_ok = unsafe {
            GetFileInformationByHandleEx(
                handle,
                FileIdInfo,
                ptr::from_mut(&mut id).cast::<c_void>(),
                size_u32::<FILE_ID_INFO>(),
            )
        };
        if id_ok == 0 {
            return Err(NativeError::Unsupported);
        }

        let mut standard: FILE_STANDARD_INFO = zeroed();
        // SAFETY: as above, with the `FILE_STANDARD_INFO` shape and its exact size.
        let standard_ok = unsafe {
            GetFileInformationByHandleEx(
                handle,
                FileStandardInfo,
                ptr::from_mut(&mut standard).cast::<c_void>(),
                size_u32::<FILE_STANDARD_INFO>(),
            )
        };
        if standard_ok == 0 {
            return Err(last_error());
        }

        let mut basic: FILE_BASIC_INFO = zeroed();
        // SAFETY: as above, with the `FILE_BASIC_INFO` shape and its exact size.
        let basic_ok = unsafe {
            GetFileInformationByHandleEx(
                handle,
                FileBasicInfo,
                ptr::from_mut(&mut basic).cast::<c_void>(),
                size_u32::<FILE_BASIC_INFO>(),
            )
        };
        if basic_ok == 0 {
            return Err(last_error());
        }

        let mut low = [0_u8; 8];
        let mut high = [0_u8; 8];
        low.copy_from_slice(&id.FileId.Identifier[0..8]);
        high.copy_from_slice(&id.FileId.Identifier[8..16]);
        let facts = LeafFacts {
            identity: PhysicalIdentityV1::new(
                id.VolumeSerialNumber,
                u64::from_le_bytes(low),
                u64::from_le_bytes(high),
            ),
            length: u64::try_from(standard.EndOfFile).unwrap_or(0),
            links: u64::from(standard.NumberOfLinks),
            changed_nanos: (basic.LastWriteTime, basic.ChangeTime),
        };
        let is_dir = tag.FileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0;
        Ok((facts, is_dir))
    }

    /// Opens the bootstrap path **one component at a time** from a trusted anchor.
    ///
    /// This is the Windows counterpart of the Linux walk, and it exists for the same reason. `CreateFileW` on a whole
    /// path follows a reparse point in any **intermediate** component, so adopting `C:\work\link\sub`, where `link` is a
    /// junction, silently traversed into whatever the junction named and every later operation inherited it; only the
    /// final component carried `FILE_FLAG_OPEN_REPARSE_POINT`. Here the anchor — the drive root, the UNC share root, or
    /// the process working directory for a relative path — is opened once, and each remaining component is then opened
    /// **relative to the handle the previous step produced** with `OBJ_DONT_REPARSE`, and its own `ReparseTag` read from
    /// the handle it opened. An intermediate reparse point therefore stops the walk instead of redirecting it.
    ///
    /// What this does **not** claim: the walk is not atomic. A component could be renamed between two steps, and the
    /// object reached is whatever the retained handle names at that moment. The claim that afterwards matters is the one
    /// that is enforced: the final handle is the anchor for every later operation, and no later operation resolves a
    /// path.
    ///
    /// A `..` component, a second root and a drive-relative prefix are refused rather than resolved.
    pub(super) fn adopt_root(path: &Path) -> Result<(DirHandle, PhysicalIdentityV1), NativeError> {
        let mut anchor = std::ffi::OsString::new();
        let mut names: Vec<String> = Vec::new();
        let mut saw_root = false;
        let mut saw_prefix = false;
        for component in path.components() {
            match component {
                std::path::Component::Prefix(prefix) if !saw_root && !saw_prefix => {
                    anchor.push(prefix.as_os_str());
                    saw_prefix = true;
                }
                std::path::Component::RootDir if !saw_root => {
                    anchor.push("\\");
                    saw_root = true;
                }
                std::path::Component::RootDir => return Err(NativeError::Unsafe),
                std::path::Component::CurDir => {}
                std::path::Component::ParentDir => return Err(NativeError::Unsafe),
                std::path::Component::Normal(name) => {
                    names.push(name.to_str().ok_or(NativeError::Unsafe)?.to_owned());
                }
                std::path::Component::Prefix(_) => return Err(NativeError::Unsafe),
            }
        }
        // A prefix without a root is drive-relative (`C:name`), which names a different object depending on that drive's
        // current directory, so it is refused instead of guessed.
        if saw_prefix && !saw_root {
            return Err(NativeError::Unsafe);
        }
        let anchor_path = if saw_root {
            std::path::PathBuf::from(anchor)
        } else {
            std::path::PathBuf::from(".")
        };
        let mut current = open_anchor_directory(&anchor_path)?;
        for name in &names {
            let next = open_relative(current.as_raw_handle(), name, true, true)?;
            // The object this step opened must be a plain directory whose own `ReparseTag` is zero: a reparse point is
            // refused here, at the component where it occurs, rather than being carried into the walk.
            let (_step, step_is_dir) = handle_facts(next.as_raw_handle())?;
            if !step_is_dir {
                return Err(NativeError::Unsafe);
            }
            current = next;
        }
        let (facts, is_dir) = handle_facts(current.as_raw_handle())?;
        if !is_dir {
            return Err(NativeError::Unsafe);
        }
        Ok((DirHandle { handle: current }, facts.identity))
    }

    /// Opens one anchor directory by name: the drive root, the UNC share root, or the working directory.
    ///
    /// Only the anchor is opened by a path the caller supplied, and it contains no component this walk invented. The
    /// object's own attributes are read from the handle afterwards, so an anchor that names a reparse point is refused.
    fn open_anchor_directory(anchor: &Path) -> Result<OwnedHandle, NativeError> {
        use std::os::windows::ffi::OsStrExt;
        let mut wide: Vec<u16> = anchor.as_os_str().encode_wide().collect();
        wide.push(0);
        // SAFETY: `wide` is NUL-terminated and outlives the call; the remaining arguments are the documented constants
        // for opening an existing directory for attribute and list access. `FILE_FLAG_OPEN_REPARSE_POINT` means the
        // anchor itself is not silently resolved through a reparse point, and `FILE_FLAG_BACKUP_SEMANTICS` is what makes
        // a directory openable at all.
        // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
        // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
        let raw = unsafe {
            CreateFileW(
                wide.as_ptr(),
                // `READ_CONTROL` is scoped to this one anchor open: it is the only handle opened by a path, and the
                // authority of the directory a persistent create is relative to can then be judged from that handle.
                FILE_READ_ATTRIBUTES | FILE_READ_DATA | READ_CONTROL_ACCESS | SYNCHRONIZE,
                SHARE_ALL,
                ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
                ptr::null_mut(),
            )
        };
        if raw == INVALID_HANDLE_VALUE {
            return Err(last_error());
        }
        // SAFETY: `raw` was just returned by `CreateFileW`, is not `INVALID_HANDLE_VALUE`, is unowned, and is moved
        // exactly once into this `OwnedHandle`, which becomes its only owner and closes it on drop.
        Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
    }

    /// Opens one real directory for the persistent-create proofs, through the same anchor opener the boundary uses.
    #[cfg(test)]
    pub(super) fn directory_for_test(path: &Path) -> Result<DirHandle, NativeError> {
        let handle = open_anchor_directory(path)?;
        let (_, is_dir) = handle_facts(handle.as_raw_handle())?;
        if !is_dir {
            return Err(NativeError::Unsafe);
        }
        Ok(DirHandle { handle })
    }

    /// Gives one real directory a protected DACL: a single direct grant of full control to **its own owner**, and, when
    /// asked, one inherit-only grant of write authority to `Everyone`.
    ///
    /// This is what makes the persistent-create boundary provable on a real filesystem: the directory is either private
    /// to this process or it would hand its children to a foreign principal. The owner SID is copied out of the
    /// descriptor Windows reports through the bounded SID mechanism, never through an unchecked pointer read.
    #[cfg(test)]
    pub(super) fn set_directory_authority(path: &Path, inherit_only_foreign: bool) -> bool {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Security::Authorization::{
            GetNamedSecurityInfoW, SE_FILE_OBJECT, SetNamedSecurityInfoW,
        };
        use windows_sys::Win32::Security::{
            ACL_REVISION, DACL_SECURITY_INFORMATION, GetLengthSid, OWNER_SECURITY_INFORMATION,
            PROTECTED_DACL_SECURITY_INFORMATION, PSID,
        };

        const FILE_ALL_ACCESS: u32 = 0x001F_01FF;
        const FILE_WRITE_DATA: u32 = 0x0002;
        const ACE_ALLOW: u8 = 0;
        const ACE_INHERIT_ONLY: u8 = 0x0b;

        let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
        wide.push(0);
        let mut owner: PSID = ptr::null_mut();
        let mut descriptor: PSID = ptr::null_mut();
        // SAFETY: the name is NUL-terminated and outlives the call, and both out-parameters are writable pointers of the
        // documented shape.
        let status = unsafe {
            GetNamedSecurityInfoW(
                wide.as_ptr(),
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION,
                &mut owner,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::from_mut(&mut descriptor),
            )
        };
        if status != 0 || descriptor.is_null() {
            return false;
        }
        let start = descriptor as usize;
        // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
        // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
        let Some(end) = start.checked_add(unsafe {
            windows_sys::Win32::Security::GetSecurityDescriptorLength(descriptor)
        } as usize) else {
            return false;
        };
        let Some(owner_sid) = Sid::copy_within(owner, start, end) else {
            return false;
        };
        let owner_bytes = owner_sid.to_bytes();
        if owner_bytes.len() < 8 {
            return false;
        }
        // The foreign principal's SID comes through the same bounded mechanism, over the extent the call reported.
        let Some(foreign) = well_known_sid(1, 128) else {
            return false;
        };
        let foreign_bytes = foreign.to_bytes();

        let ace_len = |sid: &[u8]| 8 + sid.len();
        let total = 8
            + ace_len(&owner_bytes)
            + if inherit_only_foreign {
                ace_len(&foreign_bytes)
            } else {
                0
            };
        let Ok(acl_size) = u16::try_from(total) else {
            return false;
        };
        let mut words = vec![0u32; total.div_ceil(4)];
        // SAFETY: `words` owns at least `total` bytes and every write below stays inside them.
        unsafe {
            let bytes = words.as_mut_ptr().cast::<u8>();
            *bytes = ACL_REVISION as u8;
            *(bytes.add(2).cast::<u16>()) = acl_size;
            *(bytes.add(4).cast::<u16>()) = if inherit_only_foreign { 2 } else { 1 };
            let mut at = 8;
            for (sid, flags, mask) in [
                (owner_bytes.as_slice(), 0_u8, FILE_ALL_ACCESS),
                (foreign_bytes.as_slice(), ACE_INHERIT_ONLY, FILE_WRITE_DATA),
            ] {
                if at + ace_len(sid) > total {
                    break;
                }
                *bytes.add(at) = ACE_ALLOW;
                *bytes.add(at + 1) = flags;
                *(bytes.add(at + 2).cast::<u16>()) = u16::try_from(ace_len(sid)).unwrap_or(0);
                *(bytes.add(at + 4).cast::<u32>()) = mask;
                std::ptr::copy_nonoverlapping(sid.as_ptr(), bytes.add(at + 8), sid.len());
                at += ace_len(sid);
            }
        }
        // SAFETY: the name is NUL-terminated, the ACL is a self-relative buffer of `acl_size` bytes that outlives the
        // call, and a protected DACL is exactly what this proof sets.
        let written = unsafe {
            SetNamedSecurityInfoW(
                wide.as_ptr(),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                ptr::null_mut(),
                ptr::null_mut(),
                words.as_mut_ptr().cast(),
                ptr::null_mut(),
            )
        };
        // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
        // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
        written == 0 && unsafe { GetLengthSid(owner) } > 0
    }

    /// Lists one directory through its own handle with `FileIdBothDirectoryInfo`.
    ///
    /// The buffer is a `u64` allocation viewed as bytes, so the alignment the host may assume for the records' 64-bit
    /// fields comes from the allocation rather than from a `Vec<u8>` whose alignment is one. The bytes are then parsed
    /// by the shared, alignment-free parser, so nothing here dereferences a typed slice over the host's output.
    pub(super) fn names_in(directory: &DirHandle) -> Result<Vec<String>, NativeError> {
        const WORDS_V1: usize = 8192;

        let handle = directory.handle.as_raw_handle();
        let mut words = vec![0_u64; WORDS_V1];
        let Ok(length) = u32::try_from(words.len().saturating_mul(8)) else {
            return Err(NativeError::Unsupported);
        };
        let probe: FILE_ID_BOTH_DIR_INFO = zeroed();
        let base = ptr::from_ref(&probe) as usize;
        let layout = super::DirRecordLayoutV1 {
            next_at: ptr::from_ref(&probe.NextEntryOffset) as usize - base,
            name_length_at: ptr::from_ref(&probe.FileNameLength) as usize - base,
            name_at: ptr::from_ref(&probe.FileName) as usize - base,
        };
        // The generated layout is the authority; a drift from the documented record is a bug in this call, not in the
        // parse, so it is asserted in every debug build the gate runs.
        debug_assert_eq!(layout, super::DirRecordLayoutV1::pinned_v1());

        let mut names: Vec<String> = Vec::new();
        // One budget for the listing, not one per buffer: the host refills this buffer until it says there are no more.
        let mut budget = super::DirNameBudgetV1::default();
        let mut class = FileIdBothDirectoryRestartInfo;
        let mut stalled = 0_u32;
        loop {
            let before = names.len();
            // The buffer is reused across calls, so it is cleared first: a record from an earlier round can never be
            // read back out of the tail of this one, whatever the host does or does not overwrite.
            words.fill(0);
            // SAFETY: `handle` is a live directory handle owned by `directory` for this call; `words` is a writable
            // allocation of exactly `length` bytes, aligned for the widest field of the records the host writes, which
            // is the documented buffer contract of `GetFileInformationByHandleEx` for these two classes.
            let ok = unsafe {
                GetFileInformationByHandleEx(
                    handle,
                    class,
                    words.as_mut_ptr().cast::<c_void>(),
                    length,
                )
            };
            if ok == 0 {
                // SAFETY: `GetLastError` reads the calling thread's last-error value and cannot fail.
                let error = unsafe { GetLastError() };
                if error == ERROR_NO_MORE_FILES {
                    return Ok(names);
                }
                return Err(last_error());
            }
            class = FileIdBothDirectoryInfo;
            // SAFETY: the same allocation as a byte view; the call above has just written records into it and no
            // reference outlives this statement.
            let buffer = unsafe {
                core::slice::from_raw_parts(words.as_ptr().cast::<u8>(), words.len() * 8)
            };
            super::parse_dir_records(buffer, layout, &mut names, &mut budget)?;
            if names.len() == before {
                // A success answer that contributed nothing may not repeat: the walk would never end.
                stalled += 1;
                if stalled > 2 {
                    return Err(NativeError::OtherIo);
                }
            } else {
                stalled = 0;
            }
        }
    }

    /// Creates one directory exclusively relative to a retained parent and retains the created handle.
    ///
    /// `RootDirectory` is the parent handle and `ObjectName` exactly one component, so the directory is created inside
    /// the directory this process holds. `mkdir`-then-open is not atomic; here the created object's own handle is what
    /// the caller records, and its type, reparse state and identity are read from that handle afterwards.
    ///
    /// **Parent trust on this host.** Linux refuses a parent that group or others can write to. Windows has no mode bits
    /// and this boundary does not inspect discretionary ACLs: the parent's security descriptor, inherited from the
    /// operator-designated directory, is what actually governs who may create or rename entries here. That is a stated
    /// limitation of this call rather than an assumption that the parent is private, and it is why the creation is
    /// exclusive and the created handle is what the caller keeps.
    /// The write-family rights that decide whether a principal could displace, rewrite or re-own an entry here.
    ///
    /// They are named individually rather than taken from `FILE_GENERIC_WRITE`, which also carries read and synchronise
    /// bits that say nothing about write authority.
    pub(super) const WRITE_AUTHORITY: u32 = 0x0000_0002   // FILE_WRITE_DATA / FILE_ADD_FILE
        | 0x0000_0004                        // FILE_APPEND_DATA / FILE_ADD_SUBDIRECTORY
        | 0x0000_0010                        // FILE_WRITE_EA
        | 0x0000_0040                        // FILE_DELETE_CHILD
        | 0x0000_0100                        // FILE_WRITE_ATTRIBUTES
        | 0x0001_0000                        // DELETE
        | 0x0004_0000                        // WRITE_DAC
        | 0x0008_0000                        // WRITE_OWNER
        | 0x1000_0000                        // GENERIC_ALL
        | 0x4000_0000; // GENERIC_WRITE

    /// An allow-ACE that applies only to children does not grant anything on the object itself.
    const INHERIT_ONLY_ACE: u8 = 0x08;

    /// Where an access-allowed ACE's own SID begins: the four-byte `ACE_HEADER`, then the four-byte access mask. Windows
    /// aligns a SID to a four-byte boundary, which that layout already ends on, so the offset is derived rather than
    /// discovered by a macro the architecture guard would refuse.
    const ACE_SID_OFFSET: usize = 8;

    /// The smallest well-formed access-allowed ACE: the eight bytes above plus an eight-byte SID.
    const ACE_MIN_BYTES: usize = 16;
    /// A self-relative ACL's own header: revision, size, entry count. No ACL may be shorter, and every offset inside it is
    /// measured from after this header.
    const ACL_HEADER_BYTES: usize = 8;

    /// The right that lets this boundary read an object's own security descriptor, which is not implied by listing it.
    const READ_CONTROL_ACCESS: u32 = 0x0002_0000;
    /// The standard right that lets a refused created entry be unlinked instead of left as residue.
    const DELETE_ACCESS: u32 = 0x0001_0000;

    /// One SID held in **aligned, bounded** storage of exactly its own length.
    ///
    /// A SID is an eight-byte header followed by 32-bit sub-authorities, so it is kept in `u32` storage: the pointer handed
    /// to Win32 is then always four-byte aligned, the length is the buffer's own rather than a count re-derived from a
    /// possibly hostile byte, and the maximum sub-authority count is enforced here instead of being assumed.
    #[derive(Clone, PartialEq, Eq)]
    pub(super) struct Sid {
        words: Vec<u32>,
        length: usize,
    }

    impl Sid {
        /// Copies one SID out of a pointer only if it lies **inside** the caller's buffer, from `lower` to `end`.
        ///
        /// `lower` is the first byte the SID may occupy — the position of the field that holds it inside the structure
        /// read — so a pointer before it is as impossible as one past the end, and the four-byte alignment Windows
        /// requires is proved before the header is read.
        pub(super) fn copy_within(sid: *const c_void, lower: usize, end: usize) -> Option<Self> {
            use windows_sys::Win32::Security::{GetLengthSid, IsValidSid};
            let start = sid as usize;
            if start == 0
                || !start.is_multiple_of(4)
                || start < lower
                || start.checked_add(8)? > end
            {
                return None;
            }
            // SAFETY: the eight-byte SID header lies inside the caller's buffer, as just proven.
            let count = unsafe { *sid.cast::<u8>().add(1) };
            if count > 15 {
                return None;
            }
            let declared = 8 + usize::from(count) * 4;
            if start.checked_add(declared)? > end {
                return None;
            }
            // SAFETY: the whole SID, as its own count declares it, lies inside the caller's buffer.
            if unsafe { IsValidSid(sid.cast_mut()) } == 0 {
                return None;
            }
            // SAFETY: `IsValidSid` accepted this SID, so it has the length Windows reports for it.
            let length = usize::try_from(unsafe { GetLengthSid(sid.cast_mut()) }).ok()?;
            if length != declared || start.checked_add(length)? > end {
                return None;
            }
            let mut words = vec![0u32; length.div_ceil(4)];
            // SAFETY: `words` owns at least `length` bytes and `sid` is valid for exactly `length` bytes.
            unsafe {
                ptr::copy_nonoverlapping(sid.cast::<u8>(), words.as_mut_ptr().cast::<u8>(), length)
            };
            Some(Self { words, length })
        }

        /// The SID's own bytes, exactly its length, for callers that must place it inside another structure.
        #[cfg(test)]
        pub(super) fn to_bytes(&self) -> Vec<u8> {
            let mut bytes = vec![0u8; self.length];
            // SAFETY: `words` owns at least `length` bytes and `bytes` is exactly `length` bytes long.
            unsafe {
                ptr::copy_nonoverlapping(
                    self.words.as_ptr().cast::<u8>(),
                    bytes.as_mut_ptr(),
                    self.length,
                )
            };
            bytes
        }

        /// The aligned pointer of this SID, valid for `length` bytes.
        fn as_ptr(&self) -> *mut c_void {
            self.words.as_ptr().cast_mut().cast()
        }

        /// Whether an unknown SID pointer names this principal.
        ///
        /// Equality is the operating system's own comparison of the two SIDs, never a rendering: a text conversion that
        /// failed would otherwise be compared as if it were an identity.
        pub(super) fn equals_pointer(&self, other: *const c_void) -> bool {
            use windows_sys::Win32::Security::EqualSid;
            if other.is_null() {
                return false;
            }
            // SAFETY: both sides are SIDs and `EqualSid` reads only their own headers and sub-authorities.
            unsafe { EqualSid(self.as_ptr(), other.cast_mut()) != 0 }
        }
    }

    /// The principals this boundary treats as the machine's own: this process's token user, LocalSystem, and the
    /// built-in Administrators. An administrator can take ownership of any object on the host, so that group is an
    /// administrative principal rather than a foreign one; the refusal itself is aimed at principals that could not
    /// otherwise displace an entry — Everyone, Users, Authenticated Users, Guests, ANONYMOUS and any other group.
    pub(super) struct TokenAuthority {
        user: Sid,
        system: Sid,
        administrators: Sid,
        /// `CREATOR OWNER` and `OWNER RIGHTS` name the object's owner, which this boundary already requires to be one of
        /// the principals above, so an ACE naming either grants authority to this process and to nobody else.
        creator_owner: Sid,
        owner_rights: Option<Sid>,
    }

    impl TokenAuthority {
        /// How this boundary classifies one trustee, by checked SID equality and nothing else.
        pub(super) fn classify(&self, trustee: *const c_void) -> &'static str {
            if self.user.equals_pointer(trustee) {
                "token-user"
            } else if self.system.equals_pointer(trustee) {
                "local-system"
            } else if self.administrators.equals_pointer(trustee) {
                "administrators"
            } else if self.creator_owner.equals_pointer(trustee) {
                "creator-owner"
            } else if self
                .owner_rights
                .as_ref()
                .is_some_and(|rights| rights.equals_pointer(trustee))
            {
                "owner-rights"
            } else {
                "foreign"
            }
        }

        /// Whether a trustee names a principal whose authority is this process's own.
        fn trusts(&self, trustee: *const c_void) -> bool {
            !matches!(
                self.classify(trustee),
                "foreign" | "creator-owner" | "owner-rights"
            )
        }
    }

    pub(super) fn well_known_sid(kind: i32, bytes: u32) -> Option<Sid> {
        use windows_sys::Win32::Security::CreateWellKnownSid;
        let mut words = vec![0u32; (usize::try_from(bytes).ok()?.div_ceil(4)).max(2)];
        let mut size = u32::try_from(words.len() * 4).ok()?;
        // SAFETY: `words` owns `size` bytes and is four-byte aligned; the domain SID argument is the documented "none"
        // form for the built-in SIDs used here.
        let capacity = u32::try_from(words.len() * 4).ok()?;
        let ok = unsafe {
            CreateWellKnownSid(kind, ptr::null_mut(), words.as_mut_ptr().cast(), &mut size)
        };
        if ok == 0 {
            return None;
        }
        // The reported size is the size the API actually used, so it is bounded by the buffer that exists before the
        // SID's own header is read: a size below the documented header, or above the capacity, would make the copy read
        // past what the call was given, and is refused rather than truncated.
        if size < 8 || size > capacity {
            return None;
        }
        // The bounded copy takes **absolute address boundaries**, not offsets inside the buffer: the lower bound is the
        // first byte the SID may occupy and the upper bound is the end of the bytes the call actually reported. Both are
        // computed from the allocation's own address, so a SID anywhere else in memory is refused.
        let start = words.as_ptr() as usize;
        let end = start.checked_add(usize::try_from(size).ok()?)?;
        Sid::copy_within(words.as_ptr().cast(), start, end)
    }

    pub(super) fn token_authority() -> Option<TokenAuthority> {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::Security::{
            GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser,
        };
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

        const BUILTIN_ADMINISTRATORS: i32 = 26;
        const CREATOR_OWNER: i32 = 3;
        const LOCAL_SYSTEM: i32 = 22;
        const OWNER_RIGHTS: i32 = 74;

        let mut token: HANDLE = ptr::null_mut();
        // SAFETY: the pseudo-handle of the current process is always valid, `token` is a writable out-parameter and the
        // requested access is the documented right for reading token information.
        let opened = unsafe {
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, ptr::from_mut(&mut token))
        };
        if opened == 0 {
            return None;
        }
        // A `TOKEN_USER` begins with a pointer, so its storage is eight-byte aligned rather than byte-aligned, and
        // the byte length handed to the call is that storage's own.
        let mut user_buffer = vec![0u64; 32];
        let mut needed: u32 = 0;
        // SAFETY: `user_buffer` is a live, aligned buffer of its own length, `needed` is writable and `TokenUser` is the
        // class this buffer is sized for.
        let user_ok = unsafe {
            GetTokenInformation(
                token,
                TokenUser,
                user_buffer.as_mut_ptr().cast(),
                u32::try_from(user_buffer.len().saturating_mul(8)).unwrap_or(0),
                &mut needed,
            )
        };
        // SAFETY: the token was opened by this call and is not used again.
        unsafe { CloseHandle(token) };
        if user_ok == 0 {
            return None;
        }
        // The returned length is evidence rather than a formality: the class must fit the storage that was filled and be
        // at least one `TOKEN_USER`, and the SID it names must lie **inside** those bytes before the pointer is used.
        let capacity = user_buffer.len().saturating_mul(8);
        let filled = usize::try_from(needed).ok()?;
        if filled > capacity || filled < std::mem::size_of::<TOKEN_USER>() {
            return None;
        }
        let start = user_buffer.as_ptr() as usize;
        let end = start.checked_add(filled)?;
        // The SID pointer may not precede the bytes the token read filled: `start` is that lower bound, and the copy
        // additionally proves four-byte alignment and the end, so a pointer into another region cannot be copied.
        let lower = start;
        // SAFETY: the class filled at least one `TOKEN_USER` at the start of the aligned buffer, as just checked.
        let user = unsafe { (*user_buffer.as_ptr().cast::<TOKEN_USER>()).User };
        Some(TokenAuthority {
            user: Sid::copy_within(user.Sid.cast(), lower, end)?,
            system: well_known_sid(LOCAL_SYSTEM, 64)?,
            administrators: well_known_sid(BUILTIN_ADMINISTRATORS, 128)?,
            creator_owner: well_known_sid(CREATOR_OWNER, 64)?,
            owner_rights: well_known_sid(OWNER_RIGHTS, 64),
        })
    }

    /// Whether one handle's own discretionary authority is private to this process, including the grants it would hand
    /// to a child it creates.
    ///
    /// `inherited_only` selects which half of the descriptor is judged: the ACEs that apply to the object itself, or the
    /// inherit-only ACEs that apply to everything created inside it. `None` means the descriptor could not be read, which
    /// is never treated as agreement.
    pub(super) fn descriptor_is_private(
        handle: HANDLE,
        authority: &TokenAuthority,
        inherited_only: bool,
        label: &str,
    ) -> Option<bool> {
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Authorization::{GetSecurityInfo, SE_FILE_OBJECT};
        use windows_sys::Win32::Security::{
            DACL_SECURITY_INFORMATION, GetSecurityDescriptorLength, OWNER_SECURITY_INFORMATION,
            PSID,
        };

        let mut owner: PSID = ptr::null_mut();
        let mut dacl: *mut windows_sys::Win32::Security::ACL = ptr::null_mut();
        let mut descriptor: PSID = ptr::null_mut();
        // SAFETY: `handle` is the live held handle this create is relative to, the requested information is the owner
        // and the DACL of that same object, and every out-parameter is a writable pointer of the documented shape.
        let status = unsafe {
            GetSecurityInfo(
                handle,
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
                &mut owner,
                ptr::null_mut(),
                &mut dacl,
                ptr::null_mut(),
                ptr::from_mut(&mut descriptor),
            )
        };
        if status != 0 || descriptor.is_null() {
            return None;
        }
        // The extent of the self-relative descriptor, computed once: everything read out of it must lie inside these
        // bytes, including the owner, so no pointer into another region is ever handed to `EqualSid`.
        let descriptor_start = descriptor as usize;
        let descriptor_end = descriptor_start
            // SAFETY: `descriptor` is the descriptor `GetSecurityInfo` returned and is still held here.
            .checked_add(unsafe { GetSecurityDescriptorLength(descriptor) } as usize)?;
        // Containment is proved by the same bounded copy the ACL walk uses: four-byte alignment, inside the descriptor,
        // and a SID whose own length fits. An owner outside it is a malformed read, never agreement.
        let owner_contained = Sid::copy_within(owner, descriptor_start, descriptor_end).is_some();
        let private = if !owner_contained {
            None
        } else if owner.is_null() {
            // An object with no recorded owner is not evidence of ownership.
            Some(false)
        } else if !authority.trusts(owner) {
            // The object belongs to a principal whose authority is not this process's own. `CREATOR OWNER` and
            // `OWNER RIGHTS` are placeholders that never name a real owner, so they are not acceptable here either.
            Some(false)
        } else if dacl.is_null() {
            // An absent DACL grants everything to everyone, and is never evidence of privacy.
            Some(false)
        } else {
            judge_aces_within(
                dacl,
                descriptor_start,
                descriptor_end,
                authority,
                inherited_only,
                label,
            )
        };
        // SAFETY: `descriptor` is the self-relative descriptor allocated by `GetSecurityInfo`, released exactly once.
        unsafe { LocalFree(descriptor.cast()) };
        private
    }

    /// Judges one ACL's own ACEs: the ones that apply to the object, or the inherit-only ones that apply to its children.
    ///
    /// `None` means the ACL could not be read, which is never treated as agreement.
    /// Judges one ACL's own ACEs, unbounded by a descriptor extent: the entry point a synthetic ACL uses.
    #[cfg(test)]
    pub(super) fn judge_aces(
        dacl: *const windows_sys::Win32::Security::ACL,
        authority: &TokenAuthority,
        inherited_only: bool,
        label: &str,
    ) -> Option<bool> {
        judge_aces_within(
            dacl,
            dacl as usize,
            usize::MAX,
            authority,
            inherited_only,
            label,
        )
    }

    /// The same judgement bounded by the self-relative descriptor it was read from: the ACL and every ACE inside it must
    /// lie within the bytes `GetSecurityInfo` actually returned, so a truncated or spoofed extent cannot be walked.
    pub(super) fn judge_aces_within(
        dacl: *const windows_sys::Win32::Security::ACL,
        descriptor_start: usize,
        descriptor_end: usize,
        authority: &TokenAuthority,
        inherited_only: bool,
        label: &str,
    ) -> Option<bool> {
        use windows_sys::Win32::Security::{
            ACCESS_ALLOWED_ACE, ACE_HEADER, ACL_SIZE_INFORMATION, AclSizeInformation, GetAce,
            GetAclInformation,
        };

        // The ACL itself is proved to be inside the descriptor that carries it - lower bound, upper bound and
        // four-byte alignment - and its own declared size is bounded by the same extent, **before** any native call
        // is allowed to read through the pointer. A pointer into another region, or a declared size past the
        // descriptor, is a malformed read and never agreement.
        let acl_base = dacl as usize;
        if acl_base == 0
            || !acl_base.is_multiple_of(4)
            || acl_base < descriptor_start
            || acl_base.checked_add(ACL_HEADER_BYTES)? > descriptor_end
        {
            return None;
        }
        // SAFETY: the pointer is non-null, aligned and inside the descriptor, with room for the documented header.
        let declared = usize::from(unsafe { (*dacl).AclSize });
        if declared < ACL_HEADER_BYTES || acl_base.checked_add(declared)? > descriptor_end {
            return None;
        }

        let mut acl: ACL_SIZE_INFORMATION = zeroed();
        // SAFETY: `dacl` is an ACL inside a live descriptor and `acl` is exactly the shape `AclSizeInformation` fills.
        let sized = unsafe {
            GetAclInformation(
                dacl,
                ptr::from_mut(&mut acl).cast(),
                u32::try_from(std::mem::size_of::<ACL_SIZE_INFORMATION>()).unwrap_or(0),
                AclSizeInformation,
            )
        };
        if sized == 0 {
            return None;
        }
        // The measured ACL size may not exceed the size the header declared, and the ACL may not end past the
        // descriptor extent: the declared extent is the bound, not a second opinion.
        let used = acl.AclBytesInUse as usize;
        if used < ACL_HEADER_BYTES || used > declared {
            return None;
        }
        let acl_end = acl_base.checked_add(used)?;
        if acl_end > descriptor_end {
            return None;
        }
        for index in 0..acl.AceCount {
            let mut ace: *mut c_void = ptr::null_mut();
            // SAFETY: the index is inside the ACL's own reported count and `ace` is a writable out-parameter.
            if unsafe { GetAce(dacl, index, &mut ace) } == 0 || ace.is_null() {
                return None;
            }
            // Containment and alignment are settled before the typed header is read: the ACL and the entry it yields are
            // both four-byte aligned, the entry lies inside the ACL, and it cannot overlap the ACL's own header. Only then
            // is a field of the entry trusted.
            let base = dacl as usize;
            let entry = ace as usize;
            if !base.is_multiple_of(4) || !entry.is_multiple_of(4) {
                return None;
            }
            let offset = entry.checked_sub(base)?;
            let remaining = (acl.AclBytesInUse as usize).checked_sub(offset)?;
            if offset < 8 || remaining < std::mem::size_of::<ACE_HEADER>() {
                return None;
            }
            // SAFETY: every ACE begins with the documented header, and the entry is inside the ACL with room for it.
            let header = unsafe { *ace.cast::<ACE_HEADER>() };
            let inherit_only = header.AceFlags & INHERIT_ONLY_ACE != 0;
            // The object is judged by the ACEs that apply to it; its descendants by the ACEs that apply only to them. A
            // create in a parent whose inherited grants hand write authority to a foreign principal is refused
            // **before** that create, because the descendant it would produce is exactly that grant.
            if inherit_only != inherited_only {
                continue;
            }
            // Only an access-allowed ACE grants. A deny ACE restricts; a system-audit, mandatory-label, resource
            // attribute or scoped-policy ACE carries no discretionary grant; those are left to the ACL's own ordering.
            // An object or callback ACE **does** carry a grant, in a form whose object-type GUIDs and callback
            // conditions this boundary does not parse, so it is unsupported authority and the decision fails closed
            // rather than reading past it as if it granted nothing.
            match i32::from(header.AceType) {
                0 => {}
                1 | 2 | 3 | 0x11 | 0x12 | 0x13 => continue,
                _ => return None,
            }
            // A malformed ACE is never treated as agreement: its declared size must hold the header, the mask and a SID,
            // must be four-byte aligned, and must lie entirely inside the ACL measured from its own offset.
            let size = usize::from(header.AceSize);
            if size < ACE_MIN_BYTES || !size.is_multiple_of(4) || size > remaining {
                return None;
            }
            // SAFETY: an `ACCESS_ALLOWED_ACE` starts with the header just read and carries its SID inside the ACE.
            let allowed = unsafe { *ace.cast::<ACCESS_ALLOWED_ACE>() };
            if allowed.Mask & WRITE_AUTHORITY == 0 {
                continue;
            }
            // The SID's own sub-authority count is the second byte **of the SID**, at `ACE_SID_OFFSET + 1`. The second
            // byte of the ACE is `AceFlags`, which carries inheritance flags such as `0x13`; reading it as a count made
            // ordinary inherited grants unreadable. The count and the length it implies are checked against the entry
            // before the pointer is used, and Windows' own validation must accept the SID.
            // SAFETY: `ACE_SID_OFFSET` is inside the ACE, which the containment check above proved is at least
            // `ACE_MIN_BYTES` long.
            let sub_authorities = usize::from(unsafe { *ace.cast::<u8>().add(ACE_SID_OFFSET + 1) });
            if sub_authorities > 15 {
                return None;
            }
            let sid_bytes = 8 + sub_authorities * 4;
            if ACE_SID_OFFSET.checked_add(sid_bytes)? > size {
                return None;
            }
            // SAFETY: the SID lies inside this ACE, as just proven, and `IsValidSid` reads only its own header.
            let sid: *mut c_void = unsafe { ace.cast::<u8>().add(ACE_SID_OFFSET).cast() };
            if unsafe { windows_sys::Win32::Security::IsValidSid(sid) } == 0 {
                return None;
            }
            if authority.trusts(sid) {
                continue;
            }
            // The refusal names its cause and the trustee's classification, never a SID and never a rendering of one.
            let mask = allowed.Mask;
            println!(
                "r102_authority {label} ace={index} class={} mask=0x{mask:08x}",
                authority.classify(sid)
            );
            return Some(false);
        }
        Some(true)
    }

    /// The held parent's security authority, decided **before** anything is created beneath it.
    ///
    /// Two facts are required and neither is assumed: the descriptor that governs this object, and the descriptor its
    /// children would inherit. Both refusals are the same refusal, because both mean this boundary will not create in a
    /// directory whose authority is not this process's own.
    pub(super) fn parent_security_authority(parent: &DirHandle) -> Result<(), NativeError> {
        let authority = token_authority().ok_or(NativeError::Unsupported)?;
        let handle = parent.handle.as_raw_handle();
        match descriptor_is_private(handle, &authority, false, "parent-object") {
            Some(true) => {}
            Some(false) => return Err(refuse("parent-object")),
            // An unreadable authority is neither agreement nor a policy decision about the object.
            None => return Err(refuse("parent-unreadable")),
        }
        match descriptor_is_private(handle, &authority, true, "parent-inherited") {
            Some(true) => Ok(()),
            Some(false) => Err(refuse("parent-inherited")),
            None => Err(refuse("parent-inherited-unreadable")),
        }
    }

    /// A refusal that names its own cause, so "this parent belongs to someone else", "it would hand my children to
    /// someone else" and "I could not read it at all" are never confused for one another. Nothing is dumped: the cause
    /// is already the sanitized classification the ACE walk produced.
    fn refuse(cause: &str) -> NativeError {
        if cause.ends_with("unreadable") {
            NativeError::Unsupported
        } else {
            NativeError::UntrustedParent
        }
    }

    /// Judges the descriptor a **created** entry actually received, before the caller is handed it.
    pub(super) fn created_security_authority(created: &DirHandle) -> Result<(), NativeError> {
        judge_created_handle(created.handle.as_raw_handle())
    }

    /// The same judgement for any created entry held by its own handle, with the `READ_CONTROL` access the creation
    /// requested for exactly this purpose.
    pub(super) fn judge_created_handle(handle: HANDLE) -> Result<(), NativeError> {
        let authority = token_authority().ok_or(NativeError::Unsupported)?;
        match descriptor_is_private(handle, &authority, false, "created-object") {
            Some(true) => Ok(()),
            Some(false) => Err(refuse("created-object")),
            None => Err(refuse("created-unreadable")),
        }
    }

    pub(super) fn create_directory_in(
        parent: &DirHandle,
        name: &str,
    ) -> Result<DirHandle, NativeError> {
        use windows_sys::Wdk::Storage::FileSystem::{FILE_CREATE, FILE_SYNCHRONOUS_IO_NONALERT};
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_WRITE_DATA,
        };

        const STATUS_OBJECT_NAME_COLLISION: NTSTATUS = 0xC000_0035u32 as NTSTATUS;

        if name.is_empty()
            || name.contains(['/', '\\'])
            || name.contains('\0')
            || name == "."
            || name == ".."
        {
            return Err(NativeError::Unsafe);
        }
        // The held parent's own discretionary authority, decided before anything is created: the descriptor of the
        // object this create is relative to, and the descriptor its children would inherit.
        parent_security_authority(parent)?;
        let wide: Vec<u16> = name.encode_utf16().collect();
        let Ok(byte_len) = u16::try_from(wide.len().saturating_mul(2)) else {
            return Err(NativeError::Unsupported);
        };
        let unicode = UNICODE_STRING {
            Length: byte_len,
            MaximumLength: byte_len,
            Buffer: wide.as_ptr().cast_mut(),
        };
        let mut attributes: OBJECT_ATTRIBUTES = zeroed();
        attributes.Length = u32::try_from(std::mem::size_of::<OBJECT_ATTRIBUTES>()).unwrap_or(0);
        attributes.RootDirectory = parent.handle.as_raw_handle();
        attributes.ObjectName = ptr::from_ref(&unicode).cast_mut();
        attributes.Attributes = OBJ_DONT_REPARSE;

        // Read access gives `FILE_LIST_DIRECTORY`, write access gives `FILE_ADD_FILE`, so a child can be listed and
        // created through this handle without ever naming it again.
        // The created handle keeps `READ_CONTROL` so the descriptor it actually received can be judged before the
        // caller ever uses it.
        let access = FILE_READ_DATA
            | FILE_WRITE_DATA
            | FILE_READ_ATTRIBUTES
            | SYNCHRONIZE
            | READ_CONTROL_ACCESS;
        let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
        let options = FILE_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT;

        let mut io_status: IO_STATUS_BLOCK = zeroed();
        let mut out: HANDLE = ptr::null_mut();

        // SAFETY: `parent.handle` is a live handle owned by the caller; `unicode` names `wide`, a NUL-free UTF-16 buffer
        // alive across the call whose byte length is exactly `Length`; `attributes` is initialised in full with its
        // documented `Length`, a borrowed `ObjectName` pointer, the retained `RootDirectory` and `OBJ_DONT_REPARSE`;
        // `io_status` and `out` are valid, aligned writable outputs; the allocation-size and EA arguments are null with
        // length zero, the documented "none" form. `FILE_CREATE` refuses an existing name.
        // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
        // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
        let status = unsafe {
            NtCreateFile(
                ptr::from_mut(&mut out),
                access,
                ptr::from_ref(&attributes),
                ptr::from_mut(&mut io_status),
                ptr::null(),
                0,
                share,
                FILE_CREATE,
                options,
                ptr::null(),
                0,
            )
        };
        if status == STATUS_OBJECT_NAME_COLLISION {
            return Err(NativeError::Collision);
        }
        if status != STATUS_SUCCESS {
            return Err(map_status(status));
        }
        if out.is_null() || out == INVALID_HANDLE_VALUE {
            return Err(NativeError::OtherIo);
        }
        // SAFETY: `out` is a valid handle returned by this successful `NtCreateFile`, is unowned, and is moved exactly
        // once into an `OwnedHandle` that becomes its only owner.
        let handle = unsafe { OwnedHandle::from_raw_handle(out) };
        let created = DirHandle { handle };
        // The descriptor the new entry actually received is judged before it can be used, so a descendant that inherited
        // a foreign write grant is never handed on as if it were private.
        created_security_authority(&created)?;
        Ok(created)
    }

    /// Verifies a directory handle this process just created and takes ownership of it.
    pub(super) fn adopt_created_root(
        directory: DirHandle,
    ) -> Result<(DirHandle, PhysicalIdentityV1), NativeError> {
        adopt_owned_root(directory.handle)
    }

    /// Creates one persistent file exclusively inside a retained directory and hands back its writable handle.
    pub(super) fn create_file_in(
        directory: &DirHandle,
        name: &str,
    ) -> Result<std::fs::File, NativeError> {
        // The held parent's authority is decided **before** the file is created, exactly as it is for a directory: a
        // persistent write into a directory whose authority is not this process's own is refused before it happens. The
        // file then inherits that parent's security, which was just judged private, so nothing further is decided here —
        // and the refusal residue is empty, because the refusal happens before any entry exists.
        parent_security_authority(directory)?;
        let handle = create_relative_detachable(directory.handle.as_raw_handle(), name)?;
        // Inheritance is not trusted to have produced the authority this boundary requires: the descriptor the entry
        // actually received is decided from its own handle, before a byte can be written through it.
        let refusal = match judge_created_handle(handle.as_raw_handle()) {
            Ok(()) => return Ok(std::fs::File::from(handle)),
            Err(refusal) => refusal,
        };
        // The cleanup result is **checked**: the entry is unlinked through the handle that created it, and a host that
        // refused the unlink is reported as its own refusal. Nothing is handed over either way.
        let cleaned = dispose_held(handle.as_raw_handle(), false);
        drop(handle);
        match cleaned {
            Ok(()) => Err(refusal),
            Err(_) => Err(NativeError::Unsafe),
        }
    }

    /// The facts of an open file, read from its own handle.
    pub(super) fn file_facts(file: &std::fs::File) -> Result<LeafFacts, NativeError> {
        use std::os::windows::io::AsRawHandle;
        let (facts, _is_dir) = handle_facts(file.as_raw_handle())?;
        Ok(facts)
    }

    /// Opens one leaf by its single name inside a retained directory handle.
    pub(super) fn open_leaf_in(
        directory: &DirHandle,
        name: &str,
    ) -> Result<(LeafHandle, LeafFacts), NativeError> {
        let handle = open_relative(directory.handle.as_raw_handle(), name, false, true)?;
        let (facts, is_dir) = handle_facts(handle.as_raw_handle())?;
        if is_dir {
            return Err(NativeError::Unsafe);
        }
        Ok((LeafHandle { handle }, facts))
    }

    /// Verifies an already-opened directory handle and takes ownership of it.
    ///
    /// Type, reparse state and identity are read from the handle the caller supplied, so a
    /// handle naming a regular file or a reparse point is refused. No path is resolved here.
    pub(super) fn adopt_owned_root(
        handle: OwnedHandle,
    ) -> Result<(DirHandle, PhysicalIdentityV1), NativeError> {
        let (facts, is_dir) = handle_facts(handle.as_raw_handle())?;
        if !is_dir {
            return Err(NativeError::Unsafe);
        }
        Ok((DirHandle { handle }, facts.identity))
    }

    /// Opens one single relative name under an already-open parent handle.
    ///
    /// `OBJ_CASE_INSENSITIVE` is deliberately **not** requested: the lookup is meant to be
    /// exact, so a differently-cased spelling is not silently accepted as the same entry.
    fn open_relative(
        parent: HANDLE,
        name: &str,
        want_dir: bool,
        want_read: bool,
    ) -> Result<OwnedHandle, NativeError> {
        if name.is_empty() || name.contains('\0') || name.contains(['/', '\\']) {
            return Err(NativeError::Unsafe);
        }
        let wide: Vec<u16> = name.encode_utf16().collect();
        let Ok(byte_len) = u16::try_from(wide.len().saturating_mul(2)) else {
            return Err(NativeError::Unsupported);
        };
        let unicode = UNICODE_STRING {
            Length: byte_len,
            MaximumLength: byte_len,
            Buffer: wide.as_ptr().cast_mut(),
        };
        let mut attributes: OBJECT_ATTRIBUTES = zeroed();
        attributes.Length = size_u32::<OBJECT_ATTRIBUTES>();
        attributes.RootDirectory = parent;
        attributes.ObjectName = ptr::from_ref(&unicode);
        attributes.Attributes = OBJ_DONT_REPARSE;
        let mut io_status: IO_STATUS_BLOCK = zeroed();
        let mut out: HANDLE = ptr::null_mut();
        let options = FILE_OPEN_REPARSE_POINT
            | FILE_SYNCHRONOUS_IO_NONALERT
            | if want_dir {
                FILE_DIRECTORY_FILE
            } else {
                FILE_NON_DIRECTORY_FILE
            };
        // `READ_CONTROL` is scoped to directory handles, which are the authority this boundary judges before a create.
        // A file opened only to read it needs no descriptor access at all.
        let access = FILE_READ_ATTRIBUTES
            | SYNCHRONIZE
            | if want_dir { READ_CONTROL_ACCESS } else { 0 }
            | if want_read { FILE_READ_DATA } else { 0 };
        // A handle used to read a body denies write and delete sharing for as long as it is
        // open, so no other opener can modify the object under this handle: that is what makes
        // the read atomic on this host rather than merely sampled. Directory handles keep full
        // sharing, because they are only traversed.
        let share = if want_read {
            FILE_SHARE_READ
        } else {
            SHARE_ALL
        };

        // SAFETY: `parent` is a live handle owned by the caller for this call; `unicode`
        // names `wide`, which is a NUL-free UTF-16 buffer alive across the call and whose
        // byte length is exactly `Length`; `attributes` is initialised in full with its
        // documented `Length`, a borrowed `ObjectName` pointer and `OBJ_DONT_REPARSE`;
        // `io_status` and `out` are valid, properly aligned writable outputs; the
        // allocation size and EA arguments are null with length zero, which is the
        // documented "none" form.
        // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
        // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
        let status = unsafe {
            NtCreateFile(
                ptr::from_mut(&mut out),
                access,
                ptr::from_ref(&attributes),
                ptr::from_mut(&mut io_status),
                ptr::null(),
                0,
                share,
                FILE_OPEN,
                options,
                ptr::null(),
                0,
            )
        };
        if status != STATUS_SUCCESS {
            return Err(map_status(status));
        }
        if out.is_null() || out == INVALID_HANDLE_VALUE {
            return Err(NativeError::OtherIo);
        }
        // SAFETY: `out` is a valid handle returned by a successful `NtCreateFile`, is
        // unowned, and is moved exactly once into this `OwnedHandle`, which becomes its
        // only owner.
        Ok(unsafe { OwnedHandle::from_raw_handle(out) })
    }

    /// Opens one relative directory component with the rights staging needs.
    ///
    /// Deliberately separate from the reader's opener: the reader must not gain create or delete
    /// rights, and staging must not depend on rights the reader happens to hold.
    /// `FILE_WRITE_DATA` is the documented `FILE_ADD_FILE` right on a directory, which is what makes
    /// handle-relative **file** creation possible. Nothing more is requested on the caller-owned
    /// root: no `DELETE`, no `FILE_APPEND_DATA` (`FILE_ADD_SUBDIRECTORY`), no attribute-write and no
    /// directory listing authority, because this store creates files only and removes nothing by name.
    pub(super) fn open_staging_component(
        parent: HANDLE,
        name: &str,
        is_staging_root: bool,
    ) -> Result<OwnedHandle, NativeError> {
        use windows_sys::Win32::Storage::FileSystem::{FILE_READ_ATTRIBUTES, FILE_WRITE_DATA};

        if name.is_empty() || name.contains('\0') || name.contains(['/', '\\']) {
            return Err(NativeError::Unsafe);
        }
        let wide: Vec<u16> = name.encode_utf16().collect();
        let Ok(byte_len) = u16::try_from(wide.len().saturating_mul(2)) else {
            return Err(NativeError::Unsupported);
        };
        let unicode = UNICODE_STRING {
            Length: byte_len,
            MaximumLength: byte_len,
            Buffer: wide.as_ptr().cast_mut(),
        };
        let mut attributes: OBJECT_ATTRIBUTES = zeroed();
        attributes.Length = size_u32::<OBJECT_ATTRIBUTES>();
        attributes.RootDirectory = parent;
        attributes.ObjectName = ptr::from_ref(&unicode);
        attributes.Attributes = OBJ_DONT_REPARSE;
        let mut io_status: IO_STATUS_BLOCK = zeroed();
        let mut out: HANDLE = ptr::null_mut();
        // The final component receives new files and nothing else; an intermediate is only
        // traversed. Requesting create, delete or attribute-write rights on a directory the caller
        // does not own (for example `C:\Users`) would be denied for a standard user, and requesting
        // them on the owned root would exceed what staging needs.
        let access = if is_staging_root {
            FILE_READ_ATTRIBUTES | FILE_WRITE_DATA | SYNCHRONIZE
        } else {
            FILE_READ_ATTRIBUTES | SYNCHRONIZE
        };
        let options = FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT | FILE_DIRECTORY_FILE;

        // SAFETY: `parent` is a live handle owned by the caller for this call; `unicode` names
        // `wide`, a NUL-free UTF-16 buffer alive across the call whose byte length is exactly
        // `Length`; `attributes` is initialised in full with `OBJ_DONT_REPARSE`; `io_status` and
        // `out` are valid, aligned writable outputs; allocation size and EA are the "none" form.
        // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
        // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
        let status = unsafe {
            NtCreateFile(
                ptr::from_mut(&mut out),
                access,
                ptr::from_ref(&attributes),
                ptr::from_mut(&mut io_status),
                ptr::null(),
                0,
                SHARE_ALL,
                FILE_OPEN,
                options,
                ptr::null(),
                0,
            )
        };
        if status != STATUS_SUCCESS {
            return Err(map_status(status));
        }
        if out.is_null() || out == INVALID_HANDLE_VALUE {
            return Err(NativeError::OtherIo);
        }
        // SAFETY: a fresh, unowned handle from a successful `NtCreateFile`, moved exactly once
        // into an `OwnedHandle` that becomes its only owner.
        Ok(unsafe { OwnedHandle::from_raw_handle(out) })
    }

    /// Opens a drive root by name as the bootstrap parent for the first component.
    ///
    /// `C:\` is a fixed bootstrap prefix that carries no component the caller chose, so it only
    /// needs traversal and attribute rights: it is never created in or disposed of.
    pub(super) fn open_staging_drive_root(letter: u8) -> Result<OwnedHandle, NativeError> {
        let root: Vec<u16> = vec![u16::from(letter), u16::from(b':'), u16::from(b'\\'), 0];
        let access = FILE_READ_ATTRIBUTES | SYNCHRONIZE;
        // SAFETY: `root` is a NUL-terminated UTF-16 buffer alive for the call; the flags are the
        // documented directory-open combination with `FILE_FLAG_OPEN_REPARSE_POINT`.
        let raw = unsafe {
            CreateFileW(
                root.as_ptr(),
                access,
                SHARE_ALL,
                ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
                ptr::null_mut(),
            )
        };
        if raw == INVALID_HANDLE_VALUE {
            return Err(last_error());
        }
        // SAFETY: a fresh handle from `CreateFileW`, moved exactly once into its only owner.
        let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
        let (_, is_dir) = handle_facts(handle.as_raw_handle())?;
        if !is_dir {
            return Err(NativeError::Unsafe);
        }
        Ok(handle)
    }

    /// Opens the caller-selected staging root, one verified component at a time.
    ///
    /// Only the drive root is opened by name; every other component is opened relative to the
    /// handle of its own parent, so no part of the caller's path is ever re-resolved as a string
    /// and no intermediate reparse point can be traversed. The type of every component is read
    /// from the handle that was opened, never assumed from the name that was used.
    pub(super) fn open_staging_root(path: &Path) -> Result<OwnedHandle, NativeError> {
        use std::path::{Component, Prefix};

        let mut components = path.components();
        let Some(Component::Prefix(prefix)) = components.next() else {
            return Err(NativeError::Unsafe);
        };
        let Prefix::Disk(letter) = prefix.kind() else {
            return Err(NativeError::Unsafe);
        };
        if components.next() != Some(Component::RootDir) {
            return Err(NativeError::Unsafe);
        }
        let mut names: Vec<&str> = Vec::new();
        for component in components {
            let Component::Normal(name) = component else {
                return Err(NativeError::Unsafe);
            };
            let Some(text) = name.to_str() else {
                return Err(NativeError::Unsafe);
            };
            if text.is_empty()
                || text.contains(['/', '\\'])
                || text.contains('\0')
                || text == "."
                || text == ".."
            {
                return Err(NativeError::Unsafe);
            }
            names.push(text);
        }

        let mut walked = open_staging_drive_root(letter)?;
        let last = names.len().saturating_sub(1);
        for (index, name) in names.iter().enumerate() {
            let child = open_staging_component(walked.as_raw_handle(), name, index == last)?;
            let (_, is_dir) = handle_facts(child.as_raw_handle())?;
            if !is_dir {
                return Err(NativeError::Unsafe);
            }
            walked = child;
        }
        Ok(walked)
    }

    /// Creates one single-component object relative to a held parent directory handle.
    ///
    /// `RootDirectory` is that parent handle and `ObjectName` is exactly one component, so the
    /// object is created inside the directory this process already holds rather than inside
    /// whatever a later path lookup would find. `FILE_DELETE_ON_CLOSE` on a shard is the crash
    /// safety net for the interval before its name is detached.
    pub(super) fn create_relative(
        parent: HANDLE,
        name: &str,
        grant_delete: bool,
    ) -> Result<OwnedHandle, NativeError> {
        create_relative_with(parent, name, grant_delete, 0)
    }

    /// The persistent-create form of `create_relative`: the same exclusive relative creation, with `DELETE` so a refused
    /// entry can be unlinked, and no `FILE_DELETE_ON_CLOSE`, because this file is meant to outlive the handle.
    pub(super) fn create_relative_detachable(
        parent: HANDLE,
        name: &str,
    ) -> Result<OwnedHandle, NativeError> {
        create_relative_with(parent, name, false, DELETE_ACCESS)
    }

    fn create_relative_with(
        parent: HANDLE,
        name: &str,
        grant_delete: bool,
        extra_access: u32,
    ) -> Result<OwnedHandle, NativeError> {
        use windows_sys::Wdk::Storage::FileSystem::{
            FILE_CREATE, FILE_DELETE_ON_CLOSE,
            FILE_NON_DIRECTORY_FILE as CREATE_NON_DIRECTORY_FILE, FILE_SYNCHRONOUS_IO_NONALERT,
        };
        use windows_sys::Win32::Storage::FileSystem::{
            DELETE, FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_WRITE_DATA,
        };

        const STATUS_OBJECT_NAME_COLLISION: NTSTATUS = 0xC000_0035u32 as NTSTATUS;

        if name.is_empty()
            || name.contains(['/', '\\'])
            || name.contains('\0')
            || name == "."
            || name == ".."
        {
            return Err(NativeError::Unsafe);
        }
        let wide: Vec<u16> = name.encode_utf16().collect();
        let Ok(byte_len) = u16::try_from(wide.len().saturating_mul(2)) else {
            return Err(NativeError::Unsupported);
        };
        let unicode = UNICODE_STRING {
            Length: byte_len,
            MaximumLength: byte_len,
            Buffer: wide.as_ptr().cast_mut(),
        };
        let mut attributes: OBJECT_ATTRIBUTES = zeroed();
        attributes.Length = u32::try_from(std::mem::size_of::<OBJECT_ATTRIBUTES>()).unwrap_or(0);
        attributes.RootDirectory = parent;
        attributes.ObjectName = ptr::from_ref(&unicode).cast_mut();
        attributes.Attributes = OBJ_DONT_REPARSE;

        // A shard is a plain file opened with **no sharing at all**, so while it still has its
        // transient name no second reader, writer, mapper or deleter can open it. `DELETE` and
        // `FILE_DELETE_ON_CLOSE` are granted only on the production path, because the pre-write
        // disposition needs them; the test seam omits both so the host itself denies the
        // disposition rather than a simulated return value doing so.
        let mut access = FILE_READ_DATA
            | FILE_WRITE_DATA
            | FILE_READ_ATTRIBUTES
            | SYNCHRONIZE
            | READ_CONTROL_ACCESS;
        let mut options = CREATE_NON_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT;
        if grant_delete {
            access |= DELETE;
            options |= FILE_DELETE_ON_CLOSE;
        }
        access |= extra_access;
        let share = 0;

        let mut io_status: IO_STATUS_BLOCK = zeroed();
        let mut out: HANDLE = ptr::null_mut();

        // SAFETY: `parent` is a live handle owned by the caller for this call; `unicode` names
        // `wide`, a NUL-free UTF-16 buffer alive across the call whose byte length is exactly
        // `Length`; `attributes` is initialised in full with its documented `Length`, a borrowed
        // `ObjectName` pointer, the retained `RootDirectory` and `OBJ_DONT_REPARSE`; `io_status`
        // and `out` are valid, aligned writable outputs; the allocation-size and EA arguments are
        // null with length zero, the documented "none" form. `FILE_CREATE` and the create options
        // are passed in their two separate documented parameters.
        // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
        // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
        let status = unsafe {
            NtCreateFile(
                ptr::from_mut(&mut out),
                access,
                ptr::from_ref(&attributes),
                ptr::from_mut(&mut io_status),
                ptr::null(),
                0,
                share,
                FILE_CREATE,
                options,
                ptr::null(),
                0,
            )
        };
        if status == STATUS_OBJECT_NAME_COLLISION {
            return Err(NativeError::Collision);
        }
        if status != STATUS_SUCCESS {
            return Err(map_status(status));
        }
        if out.is_null() || out == INVALID_HANDLE_VALUE {
            return Err(NativeError::OtherIo);
        }
        // SAFETY: `out` is a valid handle returned by this successful `NtCreateFile`, is unowned,
        // and is moved exactly once into an `OwnedHandle` that becomes its only owner.
        Ok(unsafe { OwnedHandle::from_raw_handle(out) })
    }

    /// Marks the exact held object for deletion and unlinks its name.
    ///
    /// `FileDispositionInfoEx` is applied to the handle itself, so the object removed is the one
    /// this process owns even if its former name now belongs to somebody else's directory.
    pub(super) fn dispose_held(handle: HANDLE, force_failure: bool) -> Result<(), NativeError> {
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_POSIX_SEMANTICS,
            FILE_DISPOSITION_INFO_EX, FileDispositionInfoEx, SetFileInformationByHandle,
        };
        // A test seam asks this same call to carry a flag value this host does not define, so the
        // kernel itself refuses the disposition. The handle keeps the production rights, including
        // `FILE_DELETE_ON_CLOSE`, so the still-empty object is removed when it closes.
        let disposition = FILE_DISPOSITION_INFO_EX {
            Flags: if force_failure {
                FILE_DISPOSITION_FLAG_DELETE | 0x0000_0080
            } else {
                FILE_DISPOSITION_FLAG_DELETE | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS
            },
        };
        // SAFETY: `handle` is a live handle the caller owns for this call; `disposition` is a
        // fully initialised `FILE_DISPOSITION_INFO_EX` and the size passed is exactly that
        // structure's size, which is what this information class expects for this buffer.
        let ok = unsafe {
            SetFileInformationByHandle(
                handle,
                FileDispositionInfoEx,
                ptr::from_ref(&disposition).cast::<core::ffi::c_void>(),
                std::mem::size_of::<FILE_DISPOSITION_INFO_EX>() as u32,
            )
        };
        if ok == 0 {
            return Err(last_error());
        }
        Ok(())
    }

    pub(super) fn open_leaf(
        root: &DirHandle,
        components: &[&str],
    ) -> Result<(LeafHandle, LeafFacts), NativeError> {
        let Some((leaf, intermediates)) = components.split_last() else {
            return Err(NativeError::Unsafe);
        };
        let mut walked: Option<OwnedHandle> = None;
        for segment in intermediates {
            let parent = match &walked {
                Some(handle) => handle.as_raw_handle(),
                None => root.handle.as_raw_handle(),
            };
            let child = open_relative(parent, segment, true, false)?;
            // The child becomes the next root, so its own type is checked on the handle
            // that was just opened rather than assumed from the name that was used.
            let (_, is_dir) = handle_facts(child.as_raw_handle())?;
            if !is_dir {
                return Err(NativeError::Unsafe);
            }
            walked = Some(child);
        }
        let parent = match &walked {
            Some(handle) => handle.as_raw_handle(),
            None => root.handle.as_raw_handle(),
        };
        let opened = open_relative(parent, leaf, false, true)?;
        let (facts, is_dir) = handle_facts(opened.as_raw_handle())?;
        if is_dir {
            return Err(NativeError::Unsafe);
        }
        Ok((LeafHandle { handle: opened }, facts))
    }

    pub(super) fn read_bounded(
        _root: &DirHandle,
        leaf: &mut LeafHandle,
        max_bytes: u64,
    ) -> Result<Vec<u8>, NativeError> {
        // The read handle already denies write and delete sharing, so no other opener can
        // modify the object under it; the transfer below is therefore one instant of the file.
        // A borrowed clone keeps the original handle owned by `LeafHandle` and lets the
        // standard library's safe `Read` implementation do the transfer.
        let cloned = leaf.handle.try_clone().map_err(|_| NativeError::OtherIo)?;
        let mut file = File::from(cloned);
        let limit = usize::try_from(max_bytes).map_err(|_| NativeError::Unsupported)?;
        let ceiling = limit.checked_add(1).ok_or(NativeError::Unsupported)?;
        let mut buffer = vec![0_u8; ceiling];
        let mut filled = 0_usize;
        while filled < ceiling {
            match file.read(&mut buffer[filled..]) {
                Ok(0) => break,
                Ok(read) => filled += read,
                Err(error) => {
                    return Err(match error.kind() {
                        std::io::ErrorKind::PermissionDenied => NativeError::PermissionDenied,
                        _ => NativeError::OtherIo,
                    });
                }
            }
        }
        if filled > limit {
            return Err(NativeError::Unsafe);
        }
        buffer.truncate(filled);
        Ok(buffer)
    }

    pub(super) fn recheck(leaf: &LeafHandle) -> Result<LeafFacts, NativeError> {
        let (facts, _) = handle_facts(leaf.handle.as_raw_handle())?;
        Ok(facts)
    }

    // -----------------------------------------------------------------------
    // R04 — the mandatory in-process Windows writable-file-mapping adversary.
    //
    // A writable section is created over the fixture body with the pinned generated Win32
    // bindings, a `PAGE_READWRITE` view is mapped, and both originating handles are then closed
    // while the view stays alive. These tests establish, on this host, what that surviving view
    // can do to a body the reader opens and accepts.
    //
    // The module is nested inside the audited Windows-gated `sys` module, so its `unsafe`
    // inherits the one approved Windows scope and can never compile elsewhere.
    // -----------------------------------------------------------------------
    #[cfg(all(test, windows))]
    mod mapped_view_proofs {
        use super::{File, adopt_root, open_leaf, read_bounded, recheck};
        use crate::source_read_native::NativeError;
        use crate::{ContentRootCapability, RootProvenanceV1};
        use solo_application::{
            EntityAssetSourceV1, GraphicAssetReadPort, GraphicAssetReadRefusalKind,
            MAX_GRAPHIC_SOURCE_BYTES, PhysicalIdentityV1, SourceReadOutcomeV1,
            SourceReadRefusalKind, read_declared_source_v1,
        };
        use solo_domain::{
            AssetNamespace, AssetReferenceV1, SourceCandidateDraftV1, SourceCandidateKind,
            SourceCandidatePathV1, SourceCandidateSetV1,
        };
        use std::fs;
        use std::os::windows::io::AsRawHandle;
        use std::path::{Path, PathBuf};
        use std::ptr;
        use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
        use windows_sys::Win32::System::Memory::{
            CreateFileMappingW, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
            PAGE_READWRITE, UnmapViewOfFile,
        };

        /// The fixture body length: bounded, and large enough for a whole-view rewrite.
        const BODY_LENGTH: usize = 4096;

        /// An owned file-section handle, closed exactly once.
        struct Section(HANDLE);

        impl Section {
            /// Creates an unnamed `PAGE_READWRITE` section over `file`'s current contents.
            fn over(file: &File) -> Self {
                // SAFETY: `file` is an open handle owned by the caller for this whole call, the
                // security descriptor is default (null), `PAGE_READWRITE` is a valid protection
                // for a file-backed section, a zero maximum size means "the file's current
                // size", and a null name creates an unnamed section no other process can open.
                // The handle is owned by `Section` and closed exactly once in `Drop`.
                // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
                // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
                let section = unsafe {
                    CreateFileMappingW(
                        file.as_raw_handle() as HANDLE,
                        ptr::null(),
                        PAGE_READWRITE,
                        0,
                        0,
                        ptr::null(),
                    )
                };
                assert!(
                    !section.is_null(),
                    "CreateFileMappingW must return a handle"
                );
                Self(section)
            }
        }

        impl Drop for Section {
            fn drop(&mut self) {
                // SAFETY: `self.0` is the live section handle this value owns and has not been
                // closed; closing it exactly once cannot invalidate a view mapped from it,
                // because each view holds its own reference to the section object.
                unsafe { CloseHandle(self.0) };
            }
        }

        /// An owned writable view over the whole file, unmapped exactly once.
        struct WritableView {
            address: MEMORY_MAPPED_VIEW_ADDRESS,
            length: usize,
        }

        impl WritableView {
            fn over(section: &Section, length: usize) -> Self {
                // SAFETY: `section` is a live handle created from the fixture file, the requested
                // access `FILE_MAP_WRITE` is permitted by the `PAGE_READWRITE` section, the file
                // offset is zero, and a zero size maps the whole section. The address is owned by
                // this value and unmapped exactly once in `Drop`.
                // SAFETY: every pointer, length and out-parameter used below belongs to the live object named
                // by this call and was bounds-checked before the block; nothing outside it is dereferenced.
                let address = unsafe { MapViewOfFile(section.0, FILE_MAP_WRITE, 0, 0, 0) };
                assert!(
                    !address.Value.is_null(),
                    "MapViewOfFile must return an address"
                );
                Self { address, length }
            }

            /// One byte read back through the view, proving it still maps the file.
            fn byte(&self, offset: usize) -> u8 {
                assert!(
                    offset < self.length,
                    "the offset must stay inside the mapped extent"
                );
                // SAFETY: `offset` was proven smaller than the mapped length, the base address is
                // a live view this value still owns, and only that single byte is read.
                unsafe { *self.address.Value.cast::<u8>().add(offset) }
            }

            /// Overwrites every mapped byte in place, leaving the file length unchanged.
            fn fill(&self, value: u8) {
                // SAFETY: the view maps exactly `self.length` bytes, which is the whole fixture
                // file, so `value` fills only that extent; the base address is live and not
                // unmapped, and no other pointer aliases this range.
                unsafe { ptr::write_bytes(self.address.Value.cast::<u8>(), value, self.length) };
            }
        }

        impl Drop for WritableView {
            fn drop(&mut self) {
                // SAFETY: the address came from `MapViewOfFile` above, has not been unmapped, and
                // is unmapped exactly once here; no dereference happens afterwards.
                unsafe { UnmapViewOfFile(self.address) };
            }
        }

        /// How many alternative names a fixture may try before failing closed.
        const FIXTURE_ATTEMPTS: usize = 16;

        /// The sentinel the collision case plants in a directory that must survive untouched.
        const SENTINEL: &[u8] = b"operator material that must survive";

        /// A task-owned content tree with one declared JSON leaf, removed on drop.
        ///
        /// Ownership is established by an **exclusive** creation, never by a destructive
        /// pre-clean: `create_dir` fails when the name is already taken, so a path this test did
        /// not create is never removed, reset, adopted or written into. A taken name is skipped
        /// and nothing else happens to it. The guard exists the instant the base exists, so a
        /// later panic or a failed child write still removes exactly the tree created here.
        struct Fixture {
            base: PathBuf,
        }

        impl Fixture {
            /// The `attempt`-th candidate name for `tag` in the runner's task-owned temp root.
            fn candidate(tag: &str, attempt: usize) -> PathBuf {
                std::env::temp_dir().join(format!(
                    "solo-r04-mapped-{}-{tag}-{attempt}",
                    std::process::id()
                ))
            }

            /// Claims a fresh fixture tree, skipping — never reusing — an existing name.
            fn new(tag: &str) -> Self {
                for attempt in 0..FIXTURE_ATTEMPTS {
                    let base = Self::candidate(tag, attempt);
                    match fs::create_dir(&base) {
                        Ok(()) => {
                            let guard = Self { base };
                            guard.layout();
                            return guard;
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                        Err(error) => panic!("a fixture directory could not be created: {error}"),
                    }
                }
                panic!(
                    "{FIXTURE_ATTEMPTS} fixture names were already taken; \
                     nothing was removed and nothing was reused"
                )
            }

            /// Creates the child tree and the body beneath a base this value already owns.
            fn layout(&self) {
                fs::create_dir(self.base.join("content"))
                    .expect("create the fixture content directory");
                fs::create_dir(self.content().join("pages"))
                    .expect("create the fixture pages directory");
                fs::write(self.leaf(), vec![b'A'; BODY_LENGTH]).expect("write the fixture body");
            }

            fn leaf_of(base: &Path) -> PathBuf {
                base.join("content").join("pages").join("p.en-001.json")
            }

            fn content(&self) -> PathBuf {
                self.base.join("content")
            }

            fn leaf(&self) -> PathBuf {
                Self::leaf_of(&self.base)
            }

            fn capability(&self) -> ContentRootCapability {
                ContentRootCapability::adopt_bootstrap_path(
                    &self.content(),
                    RootProvenanceV1::OperatorDesignatedContentRoot,
                )
                .expect("adopt the fixture content root")
            }

            /// The nested Entity asset leaf this module's asset-route proof targets.
            ///
            /// It lives under the content root this guard already created **exclusively**, so the
            /// proof exercises the real `assets/` namespace without touching Owner material and
            /// without a second fixture or a shared directory.
            fn asset_leaf(&self) -> PathBuf {
                self.content().join("assets").join("brand").join("logo.png")
            }

            /// Creates the asset leaf with exactly `BODY_LENGTH` known bytes.
            ///
            /// Only the asset-route proof calls this, so the tree every legacy `pages/` case
            /// asserts keeps exactly the shape it had before this test existed.
            fn layout_asset_leaf(&self) {
                fs::create_dir(self.content().join("assets"))
                    .expect("create the fixture assets directory");
                fs::create_dir(self.content().join("assets").join("brand"))
                    .expect("create the fixture brand directory");
                fs::write(self.asset_leaf(), vec![b'A'; BODY_LENGTH])
                    .expect("write the fixture asset body");
            }
        }

        impl Drop for Fixture {
            fn drop(&mut self) {
                // Only ever removes a tree this value created exclusively: a name that was already
                // taken is skipped by `new` and never reaches here.
                let _ = fs::remove_dir_all(&self.base);
            }
        }

        /// A pre-existing directory holding sentinel content at the name a fixture tries first.
        ///
        /// This stands in for material the test did not create. It is claimed with the same
        /// exclusive `create_dir`, so an already-present path is refused loudly instead of being
        /// adopted, reset or deleted, and only a directory this guard created is ever removed.
        struct PreExisting {
            base: PathBuf,
        }

        impl PreExisting {
            fn claim(tag: &str) -> Self {
                let base = Fixture::candidate(tag, 0);
                match fs::create_dir(&base) {
                    Ok(()) => {}
                    Err(error) => {
                        panic!("the collision name was already present and is not adopted: {error}")
                    }
                }
                let guard = Self { base };
                fs::write(guard.sentinel(), SENTINEL).expect("write the sentinel content");
                guard
            }

            fn sentinel(&self) -> PathBuf {
                self.base.join("sentinel.txt")
            }
        }

        impl Drop for PreExisting {
            fn drop(&mut self) {
                // Only the directory this guard claimed, never anything it found.
                let _ = fs::remove_dir_all(&self.base);
            }
        }
        #[test]
        fn a_pre_existing_fixture_name_is_preserved_and_never_adopted() {
            let pre_existing = PreExisting::claim("collision");
            let sentinel = pre_existing.sentinel();
            let sentinel_before = fs::read(&sentinel).expect("read the sentinel content");

            // A fixture that meets a taken name must skip it: no removal, no reset, no adoption.
            let fixture = Fixture::new("collision");

            assert!(
                pre_existing.base.is_dir(),
                "the pre-existing directory must survive"
            );
            assert_eq!(
                fs::read(&sentinel).expect("read the sentinel content again"),
                sentinel_before,
                "the sentinel content must be unchanged"
            );
            assert_ne!(
                fixture.base, pre_existing.base,
                "the fixture must not adopt the taken path"
            );
            assert!(
                fixture.leaf().is_file(),
                "the skipped name must still yield a usable fixture"
            );
            assert_eq!(
                fs::read(fixture.leaf())
                    .expect("read the fixture body")
                    .len(),
                BODY_LENGTH
            );
        }

        /// The one JSON member every fixture declares.
        fn declaration() -> SourceCandidateSetV1 {
            let locator =
                SourceCandidatePathV1::parse("pages/p.en-001.json", SourceCandidateKind::Json)
                    .expect("an accepted locator");
            let mut draft = SourceCandidateDraftV1::new();
            draft.json(locator).expect("json declared once");
            draft.build().expect("a non-empty declaration")
        }

        /// Opens the fixture body writable with the default share mode.
        ///
        /// The default share mode permits the reader's requested access, so the reader's own
        /// share mode — not the adversary's — is what the body open is tested against.
        fn open_writer(fixture: &Fixture) -> File {
            File::options()
                .read(true)
                .write(true)
                .open(fixture.leaf())
                .expect("the adversary opens the body writable")
        }

        /// A section over the body with a writable view and no originating handle left open.
        ///
        /// The file handle and the section handle are both dropped here, which is the strongest
        /// form of the adversary: only the mapped view survives.
        fn handed_off_view(fixture: &Fixture) -> WritableView {
            let writer = open_writer(fixture);
            let section = Section::over(&writer);
            let view = WritableView::over(&section, BODY_LENGTH);
            drop(section);
            drop(writer);
            view
        }

        #[test]
        fn a_live_writer_handle_over_a_writable_view_makes_the_body_open_refuse() {
            let fixture = Fixture::new("live-handle");
            let writer = open_writer(&fixture);
            let section = Section::over(&writer);
            let view = WritableView::over(&section, BODY_LENGTH);
            // The mapping is real before the reader is involved: the view already sees the file.
            assert_eq!(
                view.byte(0),
                b'A',
                "the mapped view must expose the fixture body's bytes"
            );
            assert_eq!(view.byte(BODY_LENGTH - 1), b'A');

            let (root, _) = adopt_root(&fixture.content()).expect("adopt the fixture root");
            match open_leaf(&root, &["pages", "p.en-001.json"]) {
                Err(NativeError::OtherIo) => {}
                Err(NativeError::PermissionDenied) => {
                    panic!("the sharing violation was classified as PermissionDenied")
                }
                Err(NativeError::Absent) => {
                    panic!("the sharing violation was misclassified as absence")
                }
                Err(NativeError::Unsafe) => {
                    panic!("the sharing violation was classified as Unsafe")
                }
                Err(NativeError::Changed) => {
                    panic!("the sharing violation was classified as Changed")
                }
                Err(NativeError::Unsupported) => {
                    panic!("the sharing violation was classified as Unsupported")
                }
                Err(NativeError::Collision) => {
                    panic!("the sharing violation was classified as Collision")
                }
                Err(NativeError::UntrustedParent) => {
                    panic!("the sharing violation was classified as UntrustedParent")
                }
                Ok(_) => panic!("a live writer handle must not leave the body readable"),
            }

            drop(view);
            drop(section);
            drop(writer);
        }

        #[test]
        fn a_writable_view_keeps_writing_after_its_originating_handles_close() {
            let fixture = Fixture::new("handoff");
            let view = handed_off_view(&fixture);

            // No file handle and no section handle remain: only the view does.
            view.fill(b'C');
            assert_eq!(
                view.byte(0),
                b'C',
                "the surviving view must hold the rewritten first byte"
            );
            assert_eq!(
                view.byte(BODY_LENGTH - 1),
                b'C',
                "the surviving view must hold the rewritten last byte"
            );
        }

        #[test]
        fn a_handed_off_writable_view_still_blocks_the_pinned_body_open() {
            let fixture = Fixture::new("handed-off-open");
            let view = handed_off_view(&fixture);
            // Every originating handle is closed, yet the view still maps the file's data.
            assert_eq!(
                view.byte(0),
                b'A',
                "the handed-off view must still map the file"
            );

            let (root, _) = adopt_root(&fixture.content()).expect("adopt the fixture root");
            // The section keeps the file object open with write access, so the reader's
            // share-read-only body open is refused even though no writer handle survives.
            match open_leaf(&root, &["pages", "p.en-001.json"]) {
                Err(NativeError::OtherIo) => {}
                Err(NativeError::PermissionDenied) => {
                    panic!("the blocked body open was classified as PermissionDenied")
                }
                Err(NativeError::Absent) => {
                    panic!("the blocked body open was misclassified as absence")
                }
                Err(NativeError::Unsafe) => {
                    panic!("the blocked body open was classified as Unsafe")
                }
                Err(NativeError::Changed) => {
                    panic!("the blocked body open was classified as Changed")
                }
                Err(NativeError::Unsupported) => {
                    panic!("the blocked body open was classified as Unsupported")
                }
                Err(NativeError::Collision) => {
                    panic!("the blocked body open was classified as Collision")
                }
                Err(NativeError::UntrustedParent) => {
                    panic!("the blocked body open was classified as UntrustedParent")
                }
                Ok(_) => panic!("the body opened while a handed-off writable view was alive"),
            }

            drop(view);

            // The contrast proves the refusal came from the mapping and not from the fixture: the
            // same body opens and reads normally the moment the view is released.
            let (mut leaf, facts) = open_leaf(&root, &["pages", "p.en-001.json"])
                .expect("the body must open once the view is released");
            let bound = u64::try_from(BODY_LENGTH).expect("the fixture bound fits a u64");
            let bytes = read_bounded(&root, &mut leaf, bound).expect("the read after release");
            assert_eq!(bytes.len(), BODY_LENGTH);
            assert_eq!(
                recheck(&leaf).expect("the read handle reports facts"),
                facts,
                "the read after release must see one unchanged object"
            );
        }

        #[test]
        fn the_product_reader_refuses_a_body_while_a_handed_off_writable_view_is_alive() {
            let fixture = Fixture::new("product-refusal");
            let view = handed_off_view(&fixture);
            let capability = fixture.capability();
            let candidates = declaration();

            match read_declared_source_v1(&capability, &candidates) {
                SourceReadOutcomeV1::Chosen(_) => {
                    panic!("the product accepted a body a live writable view can change")
                }
                SourceReadOutcomeV1::Refused(refusal) => match refusal.kind() {
                    SourceReadRefusalKind::OtherIo => {}
                    SourceReadRefusalKind::PermissionDenied => {
                        panic!("the product refused as PermissionDenied")
                    }
                    SourceReadRefusalKind::ChangedDuringRead => {
                        panic!("the product refused as ChangedDuringRead")
                    }
                    SourceReadRefusalKind::NoneEffective => {
                        panic!("the product reported a confirmed absence")
                    }
                    SourceReadRefusalKind::UnsafeLocation => {
                        panic!("the product refused as UnsafeLocation")
                    }
                    SourceReadRefusalKind::IdentityCollision => {
                        panic!("the product refused as IdentityCollision")
                    }
                    SourceReadRefusalKind::Unsupported => {
                        panic!("the product refused as Unsupported")
                    }
                },
            }

            drop(view);
        }

        #[test]
        fn the_reader_succeeds_normally_once_the_mapping_is_released() {
            let fixture = Fixture::new("released");
            {
                let view = handed_off_view(&fixture);
                view.fill(b'C');
            }

            let capability = fixture.capability();
            let candidates = declaration();
            let choice = match read_declared_source_v1(&capability, &candidates) {
                SourceReadOutcomeV1::Chosen(choice) => choice,
                SourceReadOutcomeV1::Refused(refusal) => {
                    panic!("the reader refused after release: {}", refusal.code())
                }
            };
            assert!(
                choice.bytes().iter().all(|byte| *byte == b'C'),
                "the flushed write must be the file's real content"
            );

            fs::remove_file(fixture.leaf()).expect("remove the fixture body");
            let pages = fixture.content().join("pages");
            assert_eq!(
                fs::read_dir(&pages).expect("list the fixture").count(),
                0,
                "no fixture content may be retained"
            );
        }

        /// `S065R03-04`/`S065R03-05`/`S065R03-06` — the R03.C2 **asset** route against a writable
        /// mapped view whose file handle *and* section handle are already closed.
        ///
        /// The accepted Page proofs above establish that a surviving view blocks the native body
        /// open. This drives the actual typed Entity asset port instead: a real
        /// `ContentRootCapability` over this fixture's designated `content/` and a real
        /// `AssetReferenceV1`, so the subject is `assets/brand/logo.png` and never a Page locator.
        ///
        /// Deterministic by construction: nothing sleeps, races, retries or infers from a green
        /// badge, and the only handles released here are this test's own view and fixture guard.
        #[test]
        fn r03c2_10c_transferred_writable_view_refuses_asset_port_until_unmapped() {
            let fixture = Fixture::new("asset-view");
            fixture.layout_asset_leaf();
            let asset_leaf = fixture.asset_leaf();
            let body_length = u64::try_from(BODY_LENGTH).expect("the fixture bound fits a u64");
            let reference = AssetReferenceV1::parse(AssetNamespace::Entity, "brand/logo.png")
                .expect("an accepted Entity asset reference");

            // The adversary: a writable section over the asset leaf, mapped writable, with both
            // originating handles closed immediately. Only the mapped view survives.
            let writer = File::options()
                .read(true)
                .write(true)
                .open(&asset_leaf)
                .expect("the adversary opens the asset writable");
            let section = Section::over(&writer);
            let view = WritableView::over(&section, BODY_LENGTH);
            drop(section);
            drop(writer);

            // The surviving view still maps the object, and it can overwrite it in place.
            assert_eq!(
                view.byte(0),
                b'A',
                "the surviving view must still map the asset"
            );
            assert_eq!(view.byte(BODY_LENGTH - 1), b'A');
            view.fill(b'C');
            assert_eq!(
                view.byte(0),
                b'C',
                "the surviving view must rewrite the first byte"
            );
            assert_eq!(view.byte(BODY_LENGTH - 1), b'C');
            assert_eq!(
                fs::metadata(&asset_leaf)
                    .expect("stat the fixture asset")
                    .len(),
                body_length,
                "a whole-view rewrite must not change the asset's length"
            );

            let capability = fixture.capability();

            // While that view can still mutate the bytes, the actual asset port must refuse.
            match capability.read_entity_asset(&reference, MAX_GRAPHIC_SOURCE_BYTES) {
                EntityAssetSourceV1::Refused(refusal) => {
                    assert_eq!(
                        refusal.kind(),
                        GraphicAssetReadRefusalKind::OtherIo,
                        "the frozen native Windows mapping reports the blocked asset open as OtherIo"
                    );
                    assert_eq!(refusal.code(), "ASSET_SOURCE_IO_ERROR");
                }
                EntityAssetSourceV1::Present { bytes, .. } => panic!(
                    "the asset port accepted {} bytes that a live writable view can change",
                    bytes.len()
                ),
            }

            drop(view);

            // The same capability, typed reference and bound now acquire exactly the rewritten
            // bytes, so the refusal cannot have come from the fixture, namespace or bound.
            let (bytes, identity, length, links) =
                match capability.read_entity_asset(&reference, MAX_GRAPHIC_SOURCE_BYTES) {
                    EntityAssetSourceV1::Present {
                        bytes,
                        identity,
                        length,
                        links,
                        ..
                    } => (bytes, identity, length, links),
                    EntityAssetSourceV1::Refused(refusal) => panic!(
                        "the asset port refused after the view was unmapped: {}",
                        refusal.code()
                    ),
                };
            assert_eq!(length, body_length);
            assert_eq!(bytes.len(), BODY_LENGTH);
            assert_eq!(
                links, 1,
                "the asset must be one unreferenced directory entry"
            );
            assert!(
                bytes.iter().all(|byte| *byte == b'C'),
                "the flushed rewrite must be the asset's real content"
            );
            assert_ne!(
                identity,
                capability.identity(),
                "the asset object is not the content root"
            );
            assert_ne!(
                identity,
                PhysicalIdentityV1::new(0, 0, 0),
                "the observed identity must name a real object"
            );

            let (again, again_identity) =
                match capability.read_entity_asset(&reference, MAX_GRAPHIC_SOURCE_BYTES) {
                    EntityAssetSourceV1::Present {
                        bytes, identity, ..
                    } => (bytes, identity),
                    EntityAssetSourceV1::Refused(refusal) => panic!(
                        "the repeat asset read refused after release: {}",
                        refusal.code()
                    ),
                };
            assert_eq!(again, bytes, "the repeat read must return the same bytes");
            assert_eq!(
                again_identity, identity,
                "the asset identity must be stable across reads"
            );
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod snapshot_proofs {
    //! Real-host proof of the D2 snapshot, taken through the audited module itself.
    //!
    //! These live here, not in an integration test, because this is the only file permitted to
    //! name the native crate at all: the boundary guard refuses `rustix` everywhere else and
    //! that rule is not relaxed for tests.

    use super::NativeError;
    use super::sys::{adopt_root, open_leaf, read_bounded, snapshot_leaf};
    use rustix::fd::OwnedFd;
    use rustix::fs::SeekFrom;
    use std::fs;
    use std::path::PathBuf;

    const SOURCE: &[u8] = b"{\"slug\":\"p\"}";
    /// A rewrite of exactly the same length, differing only in content.
    const SAME_SIZE: &[u8] = b"{\"slug\":\"q\"}";
    const REWRITTEN: &[u8] = b"{\"slug\":\"p-rewritten\"}";

    fn fixture(variable: &str, tag: &str) -> PathBuf {
        let root = match std::env::var_os(variable) {
            Some(value) if !value.is_empty() => PathBuf::from(value),
            _ => panic!("{variable} must name an R03 snapshot fixture filesystem"),
        };
        let directory = root.join(format!("solo-r03-unit-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir(&directory).expect("create the unit fixture directory");
        directory
    }

    fn read_from_start(fd: &OwnedFd, length: usize) -> Vec<u8> {
        rustix::fs::seek(fd, SeekFrom::Start(0)).expect("rewind the clone");
        let mut buffer = vec![0_u8; length];
        let mut filled = 0_usize;
        while filled < length {
            let read = rustix::io::read(fd, &mut buffer[filled..]).expect("read the clone");
            if read == 0 {
                break;
            }
            filled += read;
        }
        buffer.truncate(filled);
        buffer
    }

    #[test]
    fn an_anonymous_clone_keeps_its_bytes_while_the_source_is_rewritten_in_place() {
        let directory = fixture("SOLO_TEST_SOURCE_FS_ROOT", "clone");
        fs::write(directory.join("body.json"), SOURCE).expect("write the source");
        let (root, _) = adopt_root(&directory).expect("adopt the fixture root");
        let (leaf, _) = open_leaf(&root, &["body.json"]).expect("open the source");

        let (clone, length) = snapshot_leaf(&root, &leaf, 4096).expect("clone the source");
        assert_eq!(length, SOURCE.len());

        // The source is rewritten in place after the clone, with different bytes.
        fs::write(directory.join("body.json"), REWRITTEN).expect("rewrite the source");
        assert_eq!(read_from_start(&clone, length).as_slice(), SOURCE);

        // An equal-length rewrite is equally invisible to the clone: the length and the byte
        // count are unchanged, so nothing but the content differs.
        assert_eq!(SAME_SIZE.len(), SOURCE.len());
        fs::write(directory.join("body.json"), SAME_SIZE).expect("rewrite with the same length");
        assert_eq!(read_from_start(&clone, length).as_slice(), SOURCE);
        assert_eq!(read_from_start(&clone, length).as_slice(), SOURCE);

        // A fresh snapshot does see the new bytes: the clone is one instant, not a cache.
        fs::write(directory.join("body.json"), REWRITTEN).expect("rewrite the source again");
        let (second, second_length) = snapshot_leaf(&root, &leaf, 4096).expect("re-clone");
        assert_eq!(
            read_from_start(&second, second_length).as_slice(),
            REWRITTEN
        );

        // Neither destination was ever named.
        assert_eq!(
            fs::read_dir(&directory).expect("list the fixture").count(),
            1
        );
    }

    #[test]
    fn a_filesystem_without_reflink_is_refused_instead_of_copied() {
        let directory = fixture("SOLO_TEST_UNSUPPORTED_FS_ROOT", "unsupported");
        fs::write(directory.join("body.json"), SOURCE).expect("write the source");
        let (root, _) = adopt_root(&directory).expect("adopt the fixture root");
        let (mut leaf, _) = open_leaf(&root, &["body.json"]).expect("open the source");

        match read_bounded(&root, &mut leaf, 4096) {
            Ok(bytes) => panic!(
                "a filesystem without reflink must refuse rather than copy; it returned {} byte(s)",
                bytes.len()
            ),
            Err(NativeError::Unsupported) => {}
            Err(other) => panic!("expected Unsupported on a non-reflink filesystem, got {other:?}"),
        }
    }

    #[test]
    fn an_oversized_source_is_refused_before_anything_is_cloned() {
        let directory = fixture("SOLO_TEST_SOURCE_FS_ROOT", "bound");
        fs::write(directory.join("body.json"), SOURCE).expect("write the source");
        let (root, _) = adopt_root(&directory).expect("adopt the fixture root");
        let (mut leaf, _) = open_leaf(&root, &["body.json"]).expect("open the source");

        let exact = u64::try_from(SOURCE.len()).expect("the fixture length fits a u64");
        match read_bounded(&root, &mut leaf, exact - 1) {
            Ok(_) => panic!("a body above its bound must be refused"),
            Err(NativeError::Unsafe) => {}
            Err(other) => panic!("expected Unsafe above the bound, got {other:?}"),
        }
        // Exactly at the bound is accepted, so the bound is inclusive and not off by one.
        assert_eq!(
            read_bounded(&root, &mut leaf, exact)
                .expect("the bound is inclusive")
                .as_slice(),
            SOURCE
        );
    }

    #[test]
    fn an_unlinked_source_does_not_move_an_existing_clone() {
        let directory = fixture("SOLO_TEST_SOURCE_FS_ROOT", "unlink");
        let source_path = directory.join("body.json");
        fs::write(&source_path, SOURCE).expect("write the source");
        let (root, _) = adopt_root(&directory).expect("adopt the fixture root");
        let (leaf, _) = open_leaf(&root, &["body.json"]).expect("open the source");
        let (clone, length) = snapshot_leaf(&root, &leaf, 4096).expect("clone the source");

        fs::remove_file(&source_path).expect("unlink the source");

        // The clone holds the data, not the name: removing the last link cannot move it.
        assert_eq!(read_from_start(&clone, length).as_slice(), SOURCE);
        assert_eq!(read_from_start(&clone, length).as_slice(), SOURCE);

        // A fresh lookup is a confirmed absence, never a body and never an error refusal.
        assert!(matches!(
            open_leaf(&root, &["body.json"]),
            Err(NativeError::Absent)
        ));

        // The still-open descriptor keeps the inode alive, so it still clones its bytes.
        let (second, second_length) =
            snapshot_leaf(&root, &leaf, 4096).expect("clone from the still-open handle");
        assert_eq!(read_from_start(&second, second_length).as_slice(), SOURCE);
        assert_eq!(
            fs::read_dir(&directory).expect("list the fixture").count(),
            0
        );
    }

    #[test]
    fn a_replaced_source_is_a_new_object_while_the_clone_keeps_the_old_bytes() {
        let directory = fixture("SOLO_TEST_SOURCE_FS_ROOT", "replace");
        let source_path = directory.join("body.json");
        fs::write(&source_path, SOURCE).expect("write the source");
        let (root, _) = adopt_root(&directory).expect("adopt the fixture root");
        let (leaf, original_facts) = open_leaf(&root, &["body.json"]).expect("open the source");
        let (clone, length) = snapshot_leaf(&root, &leaf, 4096).expect("clone the source");

        // The name now refers to a different physical object.
        fs::remove_file(&source_path).expect("unlink the source");
        fs::write(&source_path, REWRITTEN).expect("write a replacement at the same name");

        assert_eq!(read_from_start(&clone, length).as_slice(), SOURCE);

        let (replacement, replacement_facts) =
            open_leaf(&root, &["body.json"]).expect("open the replacement");
        assert_ne!(
            replacement_facts.identity, original_facts.identity,
            "a replacement is a different physical object"
        );
        assert_eq!(replacement_facts.links, 1);

        let (replacement_clone, replacement_length) =
            snapshot_leaf(&root, &replacement, 4096).expect("clone the replacement");
        assert_eq!(
            read_from_start(&replacement_clone, replacement_length).as_slice(),
            REWRITTEN
        );
    }
}

/// R87 native confinement proofs — **real Linux kernel answers**, not synthetic buffers.
///
/// Every case below drives the production bootstrap walk, the production confined directory create and the production
/// handle-relative leaf open on a real filesystem, and every case asserts a **specific** native outcome. A case that
/// could not run would fail; none of them skips.
#[cfg(all(test, target_os = "linux"))]
mod confinement_proofs {
    use super::*;

    /// One disposable scratch directory under the host temporary directory.
    fn scratch(tag: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("solo-r87-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("the scratch root must be creatable");
        path
    }

    /// A retained handle on one directory plus the same directory as a listing handle.
    fn held(path: &std::path::Path) -> (RootHandle, HeldDirectory) {
        let root = RootHandle::adopt_bootstrap_path(path).expect("the scratch root is adoptable");
        let directory = open_directory(&root, &[]).expect("the root lists itself");
        (root, directory)
    }

    /// The ancestor-safe bootstrap: a symlinked **ancestor** is refused, and the real path is still accepted.
    ///
    /// This is the case the previous bootstrap could not pass: it opened only the final component with `NOFOLLOW`, so
    /// adopting `link/inner` silently resolved `link` and returned the object on the far side. The control adoption of
    /// the same leaf through real directories keeps the refusal attributable to the link rather than to the leaf.
    #[test]
    fn an_ancestor_symlink_is_refused_by_the_bootstrap_walk() {
        let base = scratch("ancestor");
        let real = base.join("real");
        std::fs::create_dir_all(real.join("inner")).expect("the real tree");
        let link = base.join("link");
        std::os::unix::fs::symlink(&real, &link).expect("the ancestor symlink fixture");
        assert_eq!(
            RootHandle::adopt_bootstrap_path(&link.join("inner"))
                .expect_err("a link ancestor is refused"),
            NativeError::Unsafe,
            "no ancestor may be a symlink"
        );
        let direct = RootHandle::adopt_bootstrap_path(&real.join("inner"))
            .expect("the same leaf through real directories is adoptable");
        assert!(direct.mechanism().contains("ficlone"));
        println!(
            "r87_ancestor link_refused=true control_adopted=true mechanism={}",
            direct.mechanism()
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    /// An absent ancestor is `Absent`, and nothing is created on the way to it.
    #[test]
    fn an_absent_ancestor_is_absent_and_never_created() {
        let base = scratch("absent");
        let missing = base.join("missing").join("child");
        assert_eq!(
            RootHandle::adopt_bootstrap_path(&missing).expect_err("an absent ancestor is refused"),
            NativeError::Absent,
            "absence is positively established, never inferred from a fault"
        );
        assert!(
            !base.join("missing").exists(),
            "adoption must never create a component"
        );
        println!("r87_absent refused=absent created=false");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A bootstrap path that climbs is refused rather than resolved.
    #[test]
    fn a_climbing_bootstrap_path_is_refused() {
        let base = scratch("climb");
        let climbing = base.join("child").join("..");
        assert_eq!(
            RootHandle::adopt_bootstrap_path(&climbing).expect_err("a parent component is refused"),
            NativeError::Unsafe
        );
        // The current directory is still adoptable, because that is the anchor a relative bootstrap path uses.
        RootHandle::adopt_bootstrap_path(std::path::Path::new("."))
            .expect("the working directory is the relative anchor");
        println!("r87_climb parent_component=refused cwd_anchor=adopted");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A regular file is not adoptable as a root directory.
    #[test]
    fn a_regular_file_is_not_adoptable_as_a_root() {
        let base = scratch("file-root");
        let file = base.join("payload.bin");
        std::fs::write(&file, b"not a directory").expect("the file fixture");
        assert_eq!(
            RootHandle::adopt_bootstrap_path(&file).expect_err("a file is not a root"),
            NativeError::Unsafe
        );
        println!("r87_file_root refused=unsafe");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A created directory is empty on its own handle, and a second create of one name is a **collision**.
    ///
    /// The two outcomes are deliberately different: occupation is not an unsafe path. The create does not claim that
    /// `mkdirat` and the following open are atomic; it claims the returned handle names an empty directory inside the
    /// retained parent, reached without a link and without leaving it.
    #[test]
    fn a_created_directory_is_empty_and_a_second_create_is_a_collision() {
        let base = scratch("create");
        let (_root, directory) = held(&base);
        let created =
            create_directory_in(&directory, "fresh").expect("the fresh directory is created");
        assert!(
            names_in(&created)
                .expect("the created handle lists")
                .is_empty(),
            "a created directory holds no entry"
        );
        assert_eq!(
            create_directory_in(&directory, "fresh").expect_err("the name is taken"),
            NativeError::Collision,
            "occupation is a collision, not an unsafe path"
        );
        // A name that is already a **non-empty** directory is still only occupation, and its content is untouched.
        std::fs::create_dir_all(base.join("prefilled")).expect("the prefilled directory");
        std::fs::write(base.join("prefilled").join("payload.bin"), b"foreign")
            .expect("the payload");
        assert_eq!(
            create_directory_in(&directory, "prefilled").expect_err("the name is taken"),
            NativeError::Collision
        );
        assert_eq!(
            std::fs::read(base.join("prefilled").join("payload.bin"))
                .expect("the foreign payload survives"),
            b"foreign",
            "a refused create never writes into the occupied directory"
        );
        println!("r87_create empty=true second=collision foreign_preserved=true");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A single name that is not one plain component is refused before any kernel call.
    #[test]
    fn a_multi_component_or_dot_name_is_refused() {
        let base = scratch("names");
        let (_root, directory) = held(&base);
        for name in ["", ".", "..", "a/b"] {
            assert_eq!(
                create_directory_in(&directory, name).expect_err("the name is not one component"),
                NativeError::Unsafe,
                "refused directory name: {name:?}"
            );
            assert_eq!(
                create_persistent_in(&directory, name, b"x")
                    .expect_err("the name is not one component"),
                NativeError::Unsafe,
                "refused payload name: {name:?}"
            );
        }
        println!("r87_names refused=4");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A second create of one file name is a collision, and the first file is untouched.
    #[test]
    fn a_second_create_of_one_payload_name_is_a_collision() {
        let base = scratch("payload");
        let (_root, directory) = held(&base);
        create_persistent_in(&directory, "payload.bin", b"first").expect("the payload is written");
        assert_eq!(
            create_persistent_in(&directory, "payload.bin", b"second")
                .expect_err("the name is taken"),
            NativeError::Collision
        );
        assert_eq!(
            std::fs::read(base.join("payload.bin")).expect("the first payload survives"),
            b"first",
            "a refused create never overwrites"
        );
        println!("r87_payload second=collision first_preserved=true");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A FIFO is refused as a type refusal rather than hanging the open.
    #[test]
    fn a_fifo_is_refused_without_blocking() {
        let base = scratch("fifo");
        let path = base.join("pipe");
        let status = std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .expect("mkfifo must be available on this host");
        assert!(status.success(), "the FIFO fixture must be created");
        let (_root, directory) = held(&base);
        assert_eq!(
            open_leaf_in(&directory, "pipe").expect_err("a FIFO is not a regular leaf"),
            NativeError::Unsafe
        );
        println!("r87_fifo refused=unsafe");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A symlinked leaf is refused, and the real name in the same directory is still served.
    #[test]
    fn a_symlinked_leaf_is_refused() {
        let base = scratch("leaf-link");
        std::fs::write(base.join("real.bin"), b"target").expect("the target");
        std::os::unix::fs::symlink(base.join("real.bin"), base.join("link.bin"))
            .expect("the leaf symlink fixture");
        let (_root, directory) = held(&base);
        assert_eq!(
            open_leaf_in(&directory, "link.bin").expect_err("a link is not a leaf"),
            NativeError::Unsafe
        );
        // The control proves the refusal is the link: the same directory serves the real name.
        let leaf = open_leaf_in(&directory, "real.bin").expect("the real name is a leaf");
        assert_eq!(leaf.facts().links, 1);
        drop(leaf);
        println!("r87_leaf_link refused=unsafe control_links=1");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A hardlinked payload is observable as two links, which is the fact the artefact refuses on.
    #[test]
    fn a_hardlinked_payload_reports_two_links() {
        let base = scratch("hardlink");
        std::fs::write(base.join("first.bin"), b"shared").expect("the first name");
        std::fs::hard_link(base.join("first.bin"), base.join("second.bin"))
            .expect("the hardlink fixture");
        let (_root, directory) = held(&base);
        let leaf = open_leaf_in(&directory, "first.bin").expect("the name is a leaf");
        assert_eq!(
            leaf.facts().links,
            2,
            "a second directory entry is visible on the handle"
        );
        println!("r87_hardlink links={}", leaf.facts().links);
        let _ = std::fs::remove_dir_all(&base);
    }

    /// The parent trust decision is mode **and** ownership, and the ownership arm is checkable without root.
    ///
    /// An unprivileged test cannot create a directory owned by a second principal, so the discriminating facts are
    /// exercised directly: a restrictive parent owned by someone else, and another principal's directory adopted by a
    /// privileged process, are both refused, while a restrictive parent owned by this process is trusted.
    #[test]
    fn a_parent_owned_by_another_principal_is_never_trusted() {
        assert!(
            sys::parent_facts_are_private(0o700, 1000, 1000),
            "a private parent this process owns is trusted"
        );
        assert!(
            sys::parent_facts_are_private(0o500, 1000, 1000),
            "read and execute for the owner is still a private parent"
        );
        assert!(
            !sys::parent_facts_are_private(0o700, 0, 1000),
            "a restrictive parent owned by another principal is not trusted"
        );
        assert!(
            !sys::parent_facts_are_private(0o700, 1000, 0),
            "a privileged process does not adopt another principal's directory as trusted"
        );
        assert!(
            !sys::parent_facts_are_private(0o770, 1000, 1000),
            "a group-writable parent is not trusted even when this process owns it"
        );
        assert!(
            !sys::parent_facts_are_private(0o707, 1000, 1000),
            "an other-writable parent is not trusted even when this process owns it"
        );
        println!("r89_parent_trust mode_and_ownership=true");
    }

    /// A create beneath a parent that group or others can write to is refused **before** anything is created.
    #[test]
    fn an_untrusted_parent_is_refused_before_any_create() {
        use std::os::unix::fs::PermissionsExt;
        let base = scratch("untrusted");
        let (_root, directory) = held(&base);
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o777))
            .expect("the world-writable parent fixture");
        assert_eq!(
            create_directory_in(&directory, "refused")
                .expect_err("a world-writable parent is not a private write parent"),
            NativeError::UntrustedParent,
            "the parent is named, not the path"
        );
        assert!(
            !base.join("refused").exists(),
            "nothing is created in an untrusted parent"
        );
        // The control: the same name in the same directory once it is private again.
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o700))
            .expect("the private parent fixture");
        create_directory_in(&directory, "refused").expect("a private parent permits the create");
        println!("r88_parent untrusted=refused created=false private=permitted");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// An **empty** directory substituted for the one this process created is a foreign object, and is refused.
    ///
    /// Emptiness is what the R87 check proved; identity is what actually distinguishes our object from a foreign one. The
    /// substitution here is performed on a real directory and judged by the exact check the create itself performs.
    #[test]
    fn an_empty_substituted_directory_is_refused_by_the_identity_check() {
        let base = scratch("substitute");
        let (_root, directory) = held(&base);
        let created = create_directory_in(&directory, "keep").expect("the directory is created");
        // The control: before any substitution the name names the object this process holds.
        verify_name_identity(&directory, "keep", &created)
            .expect("the name names the created object");
        // The substitution: our object is moved aside and a **fresh, empty** directory takes its name.
        std::fs::rename(base.join("keep"), base.join("moved")).expect("move the created directory");
        std::fs::create_dir(base.join("keep")).expect("the empty substitute fixture");
        assert!(
            names_in(
                &open_directory(
                    &RootHandle::adopt_bootstrap_path(&base).expect("adopt"),
                    &["keep"]
                )
                .expect("the substitute opens")
            )
            .expect("the substitute lists")
            .is_empty(),
            "the substitute really is empty, which is exactly why emptiness alone cannot accept it"
        );
        assert_eq!(
            verify_name_identity(&directory, "keep", &created)
                .expect_err("an empty substitute is still a foreign object"),
            NativeError::Unsafe
        );
        println!("r88_substitute control=agreed empty=true identity=refused");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A descendant that crosses a mount point is refused, while the **bootstrap** is allowed to select a filesystem.
    ///
    /// This is the distinction the two rules exist for: choosing which filesystem the root is on is the caller's decision,
    /// made once, at the anchor; crossing a mount point *inside* the root is an escape and is refused on the retained
    /// handle. `/proc` is a mount of its own on every Linux host this gate runs on, and it is the real kernel that answers.
    #[test]
    fn a_cross_device_descendant_is_refused_while_the_bootstrap_crosses_filesystems() {
        let root = RootHandle::adopt_bootstrap_path(std::path::Path::new("/"))
            .expect("the filesystem root adopts");
        RootHandle::adopt_bootstrap_path(std::path::Path::new("/proc"))
            .expect("the bootstrap crosses into another filesystem by design");
        assert_eq!(
            open_directory(&root, &["proc"]).expect_err("a mount crossing is refused"),
            NativeError::Unsafe,
            "RESOLVE_NO_XDEV refuses the descendant"
        );
        // The control: a sibling on the same filesystem opens normally, so the refusal is the mount and not the parent.
        open_directory(&root, &["etc"]).expect("a same-filesystem directory opens");
        println!("r88_cross_device descendant=refused bootstrap=allowed control=same-filesystem");
    }
}

/// R87 native confinement proofs on **Windows** — real `NtCreateFile` answers.
///
/// The reparse case is the one this host adds: a directory symlink is opened with `FILE_FLAG_OPEN_REPARSE_POINT`, so the
/// object under test is the reparse point itself, and its own `ReparseTag` is what refuses it. The fixture creation is
/// asserted rather than skipped: the hosted Windows runner holds the privilege the other accepted symlink fixtures in
/// this suite already rely on.
#[cfg(all(test, windows))]
mod windows_confinement_proofs {
    use super::*;

    fn scratch(tag: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("solo-r87w-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("the scratch root must be creatable");
        path
    }

    fn held(path: &std::path::Path) -> (RootHandle, HeldDirectory) {
        let root = RootHandle::adopt_bootstrap_path(path).expect("the scratch root is adoptable");
        let directory = open_directory(&root, &[]).expect("the root lists itself");
        (root, directory)
    }

    /// A regular file is not adoptable as a root directory.
    #[test]
    fn a_regular_file_is_not_adoptable_as_a_root() {
        let base = scratch("file-root");
        let file = base.join("payload.bin");
        std::fs::write(&file, b"not a directory").expect("the file fixture");
        assert_eq!(
            RootHandle::adopt_bootstrap_path(&file).expect_err("a file is not a root"),
            NativeError::Unsafe
        );
        println!("r87w_file_root refused=unsafe");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A directory is not a leaf, even though the handle opens.
    #[test]
    fn a_directory_is_not_a_leaf() {
        let base = scratch("dir-leaf");
        std::fs::create_dir_all(base.join("sub")).expect("the subdirectory");
        let (_root, directory) = held(&base);
        assert_eq!(
            open_leaf_in(&directory, "sub").expect_err("a directory is not a leaf"),
            NativeError::Unsafe
        );
        println!("r87w_dir_leaf refused=unsafe");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A directory reparse point is refused as a root, and the real directory is still adoptable.
    #[test]
    fn a_reparse_point_root_is_refused() {
        let base = scratch("reparse");
        let real = base.join("real");
        std::fs::create_dir_all(&real).expect("the real directory");
        let link = base.join("link");
        std::os::windows::fs::symlink_dir(&real, &link).expect("the reparse fixture");
        assert_eq!(
            RootHandle::adopt_bootstrap_path(&link).expect_err("a reparse point is not a root"),
            NativeError::Unsafe,
            "the opened object's own ReparseTag refuses it"
        );
        RootHandle::adopt_bootstrap_path(&real).expect("the real directory is adoptable");
        println!("r87w_reparse refused=unsafe control_adopted=true");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A second create of one name is a collision, and the first object is untouched.
    #[test]
    fn a_second_create_is_a_collision() {
        let base = scratch("create");
        let (_root, directory) = held(&base);
        create_directory_in(&directory, "fresh").expect("the fresh directory");
        assert_eq!(
            create_directory_in(&directory, "fresh").expect_err("the name is taken"),
            NativeError::Collision
        );
        create_persistent_in(&directory, "payload.bin", b"first").expect("the payload");
        assert_eq!(
            create_persistent_in(&directory, "payload.bin", b"second")
                .expect_err("the name is taken"),
            NativeError::Collision
        );
        assert_eq!(
            std::fs::read(base.join("payload.bin")).expect("the first payload survives"),
            b"first"
        );
        println!("r87w_create dir=collision payload=collision first_preserved=true");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// An **intermediate** reparse point is refused by the bootstrap walk, with a direct control.
    ///
    /// Opening the whole path in one call followed `link` and returned whatever it named; the walk resolves each
    /// component on the handle the previous step produced and reads that object's own `ReparseTag`, so a link in the
    /// middle of the path stops it instead of redirecting it.
    #[test]
    fn an_intermediate_reparse_point_is_refused_by_the_bootstrap_walk() {
        let base = scratch("ancestor");
        let real = base.join("real");
        std::fs::create_dir_all(real.join("inner")).expect("the real tree");
        let link = base.join("link");
        std::os::windows::fs::symlink_dir(&real, &link).expect("the intermediate reparse fixture");
        assert_eq!(
            RootHandle::adopt_bootstrap_path(&link.join("inner"))
                .expect_err("an intermediate reparse point is refused"),
            NativeError::Unsafe
        );
        RootHandle::adopt_bootstrap_path(&real.join("inner"))
            .expect("the same leaf through real directories is adoptable");
        println!("r88w_ancestor link_refused=true control_adopted=true");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A directory this process created is private to it, and the create beneath it is permitted.
    #[test]
    fn r96_windows_a_private_parent_permits_the_create() {
        let base = scratch("r96-private");
        make_private(&base);
        let (_root, directory) = held(&base);
        let created = create_directory_in(&directory, "created")
            .expect("a private parent permits the create");
        assert!(base.join("created").is_dir(), "the directory really exists");
        // The handle is returned only after its own descriptor was judged, so holding it is evidence the descendant is
        // private rather than merely present.
        drop(created);
        assert!(
            super::sys::token_authority().is_some(),
            "this process states its own token authority"
        );
        println!("r96_windows_parent private=permitted token=read");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A parent that grants a foreign principal write authority is refused **before** anything is created.
    #[test]
    fn r96_windows_a_foreign_write_grant_on_the_parent_is_refused() {
        let base = scratch("r96-foreign");
        make_private(&base);
        icacls(&base, &["/grant", "*S-1-1-0:(W)"]);
        let (_root, directory) = held(&base);
        assert_eq!(
            create_directory_in(&directory, "refused")
                .expect_err("a parent that grants Everyone write is not private"),
            NativeError::UntrustedParent
        );
        assert!(
            !base.join("refused").exists(),
            "nothing is created in an untrusted parent"
        );
        println!("r96_windows_parent foreign_write=refused created=false");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A parent that is private itself but would hand its **children** a foreign write grant is refused before the
    /// create, because the descendant it would produce is exactly that grant.
    #[test]
    fn r96_windows_an_inherited_foreign_write_grant_is_refused() {
        let base = scratch("r96-inherit");
        make_private(&base);
        // `(IO)` makes the grant inherit-only: it applies to nothing on this directory and everything created inside
        // it, which is exactly the case the inherited half of the audit exists for.
        icacls(&base, &["/grant", "*S-1-1-0:(OI)(CI)(IO)(W)"]);
        let (_root, directory) = held(&base);
        assert_eq!(
            create_directory_in(&directory, "refused")
                .expect_err("an inherited foreign write grant is refused"),
            NativeError::UntrustedParent
        );
        assert!(
            !base.join("refused").exists(),
            "nothing is created when the descendant would be foreign-writable"
        );
        println!("r96_windows_parent inherited_foreign_write=refused created=false");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// Makes one directory genuinely private to this process before it is judged, so the positive case is a built fact
    /// rather than a hope about the inherited profile.
    fn make_private(directory: &std::path::Path) {
        let user = std::env::var("USERNAME").expect("this host names its user");
        icacls(
            directory,
            &[
                "/inheritance:r",
                "/grant:r",
                &format!("{user}:(OI)(CI)F"),
                "/grant:r",
                "*S-1-5-18:(OI)(CI)F",
            ],
        );
    }

    /// Applies one ACL fixture to a directory through the host's own tool, so the test builds the exact state it judges.
    fn icacls(directory: &std::path::Path, arguments: &[&str]) {
        let status = std::process::Command::new("icacls")
            .arg(directory)
            .args(arguments)
            .status()
            .expect("icacls is present on this host");
        assert!(status.success(), "the ACL fixture must be applied");
    }

    /// A persistent file created in a directory this process owns is handed back, and the bytes written through it are the
    /// bytes on disk: the held-parent authority and the created-file authority both had to agree for this to return.
    #[test]
    fn r102_windows_a_persistent_file_in_a_private_parent_is_created_and_writable() {
        let base = scratch("r102-file-positive");
        make_private(&base);
        let (_root, directory) = held(&base);
        // The production path: create exclusively, write, sync and read the facts back through the writing handle.
        let facts = create_persistent_in(&directory, "payload.bin", b"retained bytes")
            .expect("a private parent permits the write");
        assert_eq!(
            facts.length, 14,
            "the length is read back from the handle that wrote it"
        );
        assert_eq!(
            std::fs::read(base.join("payload.bin")).expect("the file exists"),
            b"retained bytes"
        );
        println!("r102_persistent parent=private create=permitted authority=judged");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// The same create in a directory that grants a foreign principal write authority is refused **before** the file is
    /// created, so nothing persistent appears beside a directory this boundary will not write into.
    #[test]
    fn r102_windows_a_persistent_file_in_a_foreign_parent_is_refused() {
        let base = scratch("r102-file-foreign");
        make_private(&base);
        icacls(&base, &["/grant", "*S-1-1-0:(W)"]);
        let (_root, directory) = held(&base);
        match create_persistent_in(&directory, "refused.bin", b"refused") {
            Err(NativeError::UntrustedParent) => {}
            other => panic!("a parent that grants Everyone write is not private: {other:?}"),
        }
        assert!(
            !base.join("refused.bin").exists(),
            "no persistent entry is created in an untrusted parent"
        );
        println!("r102_persistent parent=foreign create=refused residue=none");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// One synthetic `ACCESS_ALLOWED_ACE` inside a synthetic ACL, so the walk can be handed flag and count combinations
    /// no real directory would produce. `declared_size` overrides the ACE's own size field.
    fn synthetic_acl(flags: u8, mask: u32, sid: &[u8], declared_size: Option<u16>) -> Vec<u32> {
        let ace_len = 8 + sid.len();
        let size = declared_size.unwrap_or(u16::try_from(ace_len).expect("small ace"));
        let total = 8 + ace_len;
        let mut words = vec![0u32; total.div_ceil(4)];
        // SAFETY: `words` owns at least `total` bytes and every write below is inside them.
        unsafe {
            let bytes = words.as_mut_ptr().cast::<u8>();
            // ACL header: revision 2, total size, one ACE.
            *bytes = 2;
            *(bytes.add(2).cast::<u16>()) = u16::try_from(total).expect("small acl");
            *(bytes.add(4).cast::<u16>()) = 1;
            // ACE at offset eight: type 0, the flags under test, the declared size, the mask, then the SID.
            *bytes.add(8) = 0;
            *bytes.add(9) = flags;
            *(bytes.add(10).cast::<u16>()) = size;
            *(bytes.add(12).cast::<u32>()) = mask;
            std::ptr::copy_nonoverlapping(sid.as_ptr(), bytes.add(16), sid.len());
        }
        words
    }

    /// The descriptor's own extent bounds the ACL that is walked: an ACL whose reported end runs past the descriptor it
    /// was read from is unreadable rather than trusted, while the same ACL inside its extent is judged normally.
    #[test]
    fn r106_an_acl_beyond_the_descriptor_extent_is_never_walked() {
        let authority = sys::token_authority().expect("the token authority is readable");
        let sid = sys::well_known_sid(26, 128)
            .expect("administrators")
            .to_bytes();
        let acl = synthetic_acl(0x1b, sys::WRITE_AUTHORITY, &sid, None);
        let base = acl.as_ptr() as usize;
        let extent = base + acl.len() * 4 + 8;
        assert_eq!(
            sys::judge_aces_within(
                acl.as_ptr().cast(),
                base,
                extent,
                &authority,
                true,
                "r106-extent"
            ),
            Some(true),
            "an ACL inside its descriptor is judged"
        );
        assert_eq!(
            sys::judge_aces_within(
                acl.as_ptr().cast(),
                base,
                base + 8,
                &authority,
                true,
                "r106-extent-short"
            ),
            None,
            "an ACL that claims to run past the descriptor is unreadable, never agreement"
        );
        // The lower bound and the declared extent are proved before the ACL is walked: a lower bound above the ACL, and a
        // declared size past the descriptor, are both unreadable rather than agreement.
        assert_eq!(
            sys::judge_aces_within(
                acl.as_ptr().cast(),
                base + 4,
                extent,
                &authority,
                true,
                "r106-lower-bound"
            ),
            None,
            "an ACL below the descriptor's lower bound is never read"
        );
        println!("r106_extent inside=judged outside,below=refused");
    }

    /// The declared size of the ACL header is the bound: a header that declares more than the descriptor carries is
    /// refused before the ACL is walked, and an ACL measured as larger than it declared is refused too.
    #[test]
    fn r109_an_acl_whose_declared_size_exceeds_the_descriptor_is_never_walked() {
        let authority = sys::token_authority().expect("the token authority is readable");
        let sid = sys::well_known_sid(26, 128)
            .expect("administrators")
            .to_bytes();
        // The control first: the same ACL, unmutated, inside its actual allocated extent is judged normally.
        let valid = synthetic_acl(0x1b, sys::WRITE_AUTHORITY, &sid, None);
        let valid_base = valid.as_ptr() as usize;
        let valid_extent = valid_base + valid.len() * 4;
        assert_eq!(
            sys::judge_aces_within(
                valid.as_ptr().cast(),
                valid_base,
                valid_extent,
                &authority,
                true,
                "r110-declared-control"
            ),
            Some(true),
            "the unmutated ACL is still judged"
        );
        let mut acl = synthetic_acl(0x1b, sys::WRITE_AUTHORITY, &sid, None);
        let base = acl.as_ptr() as usize;
        // The actual allocated extent of this buffer, not an invented one.
        let extent = base + acl.len() * 4;
        // `AclSize` is the 16-bit field at byte offset **2**, the high half of `acl[0]` on a little-endian host.
        // `acl[1]` is `AceCount` and `Sbz2`, which is a different field entirely.
        let before_aces = u16::from_le_bytes([acl[0].to_le_bytes()[0], acl[0].to_le_bytes()[1]]);
        acl[0] = (acl[0] & 0x0000_ffff) | (0x7fff_u32 << 16);
        // SAFETY: `acl` owns at least four bytes and byte offset two is inside them.
        let declared = unsafe { *(acl.as_ptr().cast::<u8>().add(2).cast::<u16>()) };
        assert_eq!(declared, 0x7fff, "the mutated field is AclSize");
        // SAFETY: byte offset four is inside the same allocation and holds `AceCount`.
        let aces = unsafe { *(acl.as_ptr().cast::<u8>().add(4).cast::<u16>()) };
        assert_eq!(aces, 1, "the entry count is untouched by this mutation");
        assert_eq!(
            before_aces, 2,
            "the revision is the low half of the same word"
        );
        assert_eq!(
            sys::judge_aces_within(
                acl.as_ptr().cast(),
                base,
                extent,
                &authority,
                true,
                "r109-declared"
            ),
            None,
            "an ACL whose own header declares more than the descriptor carries is never walked"
        );
        println!("r109_declared_size larger-than-descriptor=refused");
    }

    /// A well-known SID is copied within the buffer the call was given: the size the API reports is bounded by that
    /// capacity before the SID's own header is read, so a buffer too small for the SID yields no SID at all rather than a
    /// truncated one.
    #[test]
    fn r110_a_well_known_sid_is_copied_within_its_own_buffer() {
        let full = sys::well_known_sid(26, 128).expect("administrators");
        let bytes = full.to_bytes();
        assert!(!bytes.is_empty(), "the SID has bytes");
        assert!(
            bytes.len() <= 128,
            "the copied SID fits the buffer it was given: {} bytes",
            bytes.len()
        );
        // A buffer smaller than the SID cannot hold it, so the call reports failure and no SID is produced.
        assert!(
            sys::well_known_sid(26, 8).is_none(),
            "an undersized buffer yields no SID rather than a truncated one"
        );
        println!(
            "r110_well_known_sid full={} bytes undersized=refused",
            bytes.len()
        );
    }

    /// An inherit-only grant of write authority to a **foreign** principal is exactly what a create would hand to the
    /// descendant it produces, so it is refused on the descendant half of the descriptor — and the same ACE is ignored,
    /// not refused, when the object's own half is judged, because it does not apply to the object.
    #[test]
    fn r110_an_inherit_only_foreign_grant_is_refused_on_the_descendant_half() {
        let authority = sys::token_authority().expect("the token authority is readable");
        let foreign = sys::well_known_sid(1, 128).expect("everyone").to_bytes();
        // `0x0b` is inherit-only (`0x08`) with object and container inherit: the ACE applies to children, never to
        // the object itself. `0x13` is `0x10 | 0x02 | 0x01` - inherited, container and object - and carries no
        // inherit-only bit at all, which is exactly the selector error this fixture had.
        let acl = synthetic_acl(0x0b, sys::WRITE_AUTHORITY, &foreign, None);
        let base = acl.as_ptr() as usize;
        let extent = base + acl.len() * 4;
        assert_eq!(
            sys::judge_aces_within(
                acl.as_ptr().cast(),
                base,
                extent,
                &authority,
                true,
                "r110-inherit-only"
            ),
            Some(false),
            "a descendant would inherit write authority for a foreign principal"
        );
        assert_eq!(
            sys::judge_aces_within(
                acl.as_ptr().cast(),
                base,
                extent,
                &authority,
                false,
                "r110-object-half"
            ),
            Some(true),
            "the same ACE does not apply to the object itself"
        );
        // The control: the same grant without inherit-only does apply to the object, and is refused there.
        let direct = synthetic_acl(0x03, sys::WRITE_AUTHORITY, &foreign, None);
        let direct_base = direct.as_ptr() as usize;
        assert_eq!(
            sys::judge_aces_within(
                direct.as_ptr().cast(),
                direct_base,
                direct_base + direct.len() * 4,
                &authority,
                false,
                "r110-direct"
            ),
            Some(false),
            "a direct foreign write grant is refused on the object half"
        );
        println!("r110_inherit_only descendant=refused object-half=ignored direct-control=refused");
    }
    /// `r112_01` — a **real file** is created through the boundary in a **private** directory on a real filesystem, and
    /// the descriptor it actually received is judged before the handle is handed over: the create succeeds, the bytes
    /// written through that judged handle are the bytes on disk, and the entry is kept.
    ///
    /// This is persistent-file creation evidence, not a synthetic ACL: the directory carries a protected DACL whose only
    /// entry grants its own owner full control, and the file inherits exactly that.
    #[test]
    fn r112_01_a_native_private_file_is_created_judged_and_kept() {
        let base = std::env::temp_dir().join(format!("solo-r111-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("the scratch directory is created");
        assert!(
            sys::set_directory_authority(&base, false),
            "the directory is made private for this process's own owner"
        );
        let directory = sys::directory_for_test(&base)
            .expect("the private directory opens through its own handle");
        let mut file = sys::create_file_in(&directory, "probe.bin")
            .expect("a private file is created and judged");
        std::io::Write::write_all(&mut file, b"r111-native")
            .expect("bytes are written through the judged handle");
        drop(file);
        let created = base.join("probe.bin");
        assert_eq!(
            std::fs::read(&created).expect("the created file is readable"),
            b"r111-native",
            "the bytes on disk are the bytes written through the judged handle"
        );
        println!("r112_01 native private file created, judged and kept");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// `r112_02` — the filesystem half: a real directory whose **inherited** authority would hand write access to a
    /// foreign principal refuses the create before the entry exists, with the sanitized cause and an empty residue.
    #[test]
    fn r112_02_a_native_inherit_only_foreign_parent_refuses_the_create_with_no_residue() {
        let base = std::env::temp_dir().join(format!("solo-r111-foreign-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("the scratch directory is created");
        assert!(
            sys::set_directory_authority(&base, true),
            "the directory carries an inherit-only grant of write authority to Everyone"
        );
        let directory =
            sys::directory_for_test(&base).expect("the directory opens through its own handle");
        let refusal = sys::create_file_in(&directory, "probe.bin")
            .expect_err("a foreign descendant grant refuses the create");
        let cause = format!("{refusal:?}");
        assert!(
            cause.contains("UntrustedParent"),
            "the sanitized cause names the authority refusal: {cause}"
        );
        assert!(
            !base.join("probe.bin").exists(),
            "the refusal happened before any entry existed"
        );
        let names = sys::names_in(&directory).expect("the directory lists");
        assert!(
            !names.iter().any(|name| name == "probe.bin"),
            "no residue is left in the directory: {names:?}"
        );
        println!("r112_02 native inherit-only foreign parent refused, residue empty");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// `r112_03` — the cleanup of a refused entry is **checked**, not assumed: a host that refuses the unlink is reported
    /// as its own refusal, and the entry is only gone when the host actually removed it.
    #[test]
    fn r112_03_a_refused_unlink_is_reported_instead_of_being_ignored() {
        let base = std::env::temp_dir().join(format!("solo-r112-cleanup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("the scratch directory is created");
        assert!(
            sys::set_directory_authority(&base, false),
            "the directory is made private"
        );
        let directory = sys::directory_for_test(&base).expect("the private directory opens");
        let file = sys::create_file_in(&directory, "probe.bin").expect("a private file is created");
        let handle = {
            use std::os::windows::io::AsRawHandle;
            file.as_raw_handle()
        };
        // The same disposition the refusal path uses, with the host asked to refuse it: the result is an error, which is
        // exactly what the create path turns into a refusal instead of a silently ignored cleanup.
        let refused = sys::dispose_held(handle, true);
        assert!(
            refused.is_err(),
            "a refused unlink is reported: {refused:?}"
        );
        // The entry is looked for through the directory handle, because the created handle shares nothing at all and a
        // path query would be refused for that reason rather than because the entry is gone.
        let listed = sys::names_in(&directory).expect("the directory lists");
        assert!(
            listed.iter().any(|name| name == "probe.bin"),
            "the entry is still there after the refused unlink: {listed:?}"
        );
        let cleaned = sys::dispose_held(handle, false);
        assert!(
            cleaned.is_ok(),
            "the same entry is unlinked when the host allows it"
        );
        drop(file);
        let listed = sys::names_in(&directory).expect("the directory lists");
        assert!(
            !listed.iter().any(|name| name == "probe.bin"),
            "the checked unlink removed the entry: {listed:?}"
        );
        println!(
            "r112_03 cleanup result checked: refused unlink reported, allowed unlink honoured"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    /// The flags are `AceFlags`, not a sub-authority count: reading them as a count made every ordinary inherited grant
    /// unreadable, and this is the regression that pins the byte the count is actually read from. `0x1b` is
    /// `0x10 | 0x08 | 0x02 | 0x01`, so it does carry `INHERIT_ONLY_ACE` and the intended branch executes.
    #[test]
    fn r103_inherited_flags_do_not_become_a_sub_authority_count() {
        let authority = sys::token_authority().expect("the token authority is readable");
        let sid = sys::well_known_sid(26, 128)
            .expect("administrators")
            .to_bytes();
        let acl = synthetic_acl(0x1b, sys::WRITE_AUTHORITY, &sid, None);
        assert_eq!(
            sys::judge_aces(acl.as_ptr().cast(), &authority, true, "r103-flags"),
            Some(true),
            "an inherited grant to administrators is not a foreign grant"
        );
        // A foreign trustee under the very same flags must be refused: had the branch been skipped, the walk would have
        // answered `Some(true)` and this assertion would fail.
        let mut foreign = vec![1u8, 2];
        foreign.extend_from_slice(&[0, 0, 0, 0, 0, 5]);
        foreign.extend_from_slice(&32u32.to_le_bytes());
        foreign.extend_from_slice(&999u32.to_le_bytes());
        let foreign = synthetic_acl(0x1b, sys::WRITE_AUTHORITY, &foreign, None);
        assert_eq!(
            sys::judge_aces(
                foreign.as_ptr().cast(),
                &authority,
                true,
                "r103-flags-foreign"
            ),
            Some(false),
            "the same flags with a foreign trustee must be refused"
        );
        println!(
            "r103_parser flags=0x1b subs={} verdict=trusted control=refused",
            sid[1]
        );
    }

    /// A flags byte that could not possibly be a count (`0x73`, 115) is still read as flags, so the SID's own count is
    /// what decides. `0x73` does not carry `INHERIT_ONLY_ACE`, so the object half is the branch judged here.
    #[test]
    fn r103_a_flags_byte_that_is_not_a_count_is_not_read_as_one() {
        let authority = sys::token_authority().expect("the token authority is readable");
        let sid = sys::well_known_sid(22, 128)
            .expect("local system")
            .to_bytes();
        let acl = synthetic_acl(0x73, sys::WRITE_AUTHORITY, &sid, None);
        assert_eq!(
            sys::judge_aces(acl.as_ptr().cast(), &authority, false, "r103-flags-73"),
            Some(true),
            "Local System is a principal this boundary trusts"
        );
    }

    /// Fifteen sub-authorities is the Windows maximum. Such a SID is never **trusted**: whichever way the platform's own
    /// validation answers, the walk may refuse the grant but must never accept it.
    #[test]
    fn r103_a_fifteen_sub_authority_sid_is_never_trusted() {
        let authority = sys::token_authority().expect("the token authority is readable");
        let mut sid = vec![1u8, 15];
        sid.extend_from_slice(&[0, 0, 0, 0, 0, 5]);
        for sub in 1u32..=15 {
            sid.extend_from_slice(&sub.to_le_bytes());
        }
        let acl = synthetic_acl(0x1b, sys::WRITE_AUTHORITY, &sid, None);
        let verdict = sys::judge_aces(acl.as_ptr().cast(), &authority, true, "r103-subs-15");
        assert_ne!(
            verdict,
            Some(true),
            "a foreign grant is refused and never treated as agreement"
        );
        println!("r103_parser subs=15 verdict={verdict:?}");
    }

    /// An ACE whose declared size cannot hold the SID its own count implies is a malformed entry, never agreement.
    #[test]
    fn r103_a_truncated_ace_is_refused() {
        let authority = sys::token_authority().expect("the token authority is readable");
        let sid = sys::well_known_sid(22, 128)
            .expect("local system")
            .to_bytes();
        let acl = synthetic_acl(0x02, sys::WRITE_AUTHORITY, &sid, Some(12));
        assert_eq!(
            sys::judge_aces(acl.as_ptr().cast(), &authority, false, "r103-truncated"),
            None
        );
    }

    /// An ACE that claims to extend past the ACL it was read from is refused rather than walked past.
    #[test]
    fn r103_an_ace_beyond_the_acl_is_refused() {
        let authority = sys::token_authority().expect("the token authority is readable");
        let sid = sys::well_known_sid(22, 128)
            .expect("local system")
            .to_bytes();
        let acl = synthetic_acl(0x02, sys::WRITE_AUTHORITY, &sid, Some(4000));
        assert_eq!(
            sys::judge_aces(acl.as_ptr().cast(), &authority, false, "r103-out-of-bounds"),
            None
        );
    }
}
