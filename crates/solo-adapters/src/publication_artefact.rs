//! The first concrete stored publication artefact.
//!
//! This is a **versioned, self-describing inventory** of the publication outputs one accepted candidate produced:
//! qualified Page documents and the exact media payloads they reference. It is derived only from values the accepted
//! pipeline already produced — the candidate identity, the platform pin, the rendered Pages and the retained payload
//! bytes — so it is not a second publication engine and it grants no serving authority.
//!
//! Verification on load is an **integrity** check, not an authenticity or activation claim: it proves the stored bytes
//! are the bytes the inventory names, and says nothing about whether anything may be served, released or deployed.

use core::fmt::Write as _;
use std::path::Path;

/// The artefact profile this build writes and the only one it reads.
pub const PUBLICATION_ARTEFACT_PROFILE_V1: &str = "solo.publication-artefact.v1";

/// Whether holding a stored artefact authorizes serving. Always `false`.
pub const PUBLICATION_ARTEFACT_GRANTS_SERVING_AUTHORITY: bool = false;

/// Why an artefact could not be assembled, stored or verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicationArtefactRefusalKindV1 {
    /// The inventory names a profile this build does not read.
    UnsupportedProfile,
    /// A required output is missing from the artefact.
    Incomplete,
    /// A stored payload or Page the inventory names does not exist.
    MissingRecord,
    /// A stored payload or Page does not match the bytes the inventory names.
    CorruptRecord,
    /// A stored payload exists that the inventory does not name.
    ForeignRecord,
    /// Two entries claim one identity.
    DuplicateRecord,
    /// The inventory's own framing is malformed.
    MalformedInventory,
    /// The filesystem refused a read or write.
    Io,
}

impl PublicationArtefactRefusalKindV1 {
    /// The stable token of this kind.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::UnsupportedProfile => "unsupported-profile",
            Self::Incomplete => "incomplete",
            Self::MissingRecord => "missing-record",
            Self::CorruptRecord => "corrupt-record",
            Self::ForeignRecord => "foreign-record",
            Self::DuplicateRecord => "duplicate-record",
            Self::MalformedInventory => "malformed-inventory",
            Self::Io => "io",
        }
    }
}

/// One refused artefact operation, with the exact detail the caller needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicationArtefactRefusalV1 {
    kind: PublicationArtefactRefusalKindV1,
    detail: String,
}

impl PublicationArtefactRefusalV1 {
    fn of(kind: PublicationArtefactRefusalKindV1, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }

    /// The refused condition.
    #[must_use]
    pub const fn kind(&self) -> PublicationArtefactRefusalKindV1 {
        self.kind
    }

    /// The exact token of this refusal.
    #[must_use]
    pub const fn token(&self) -> &'static str {
        self.kind.token()
    }

    /// The exact detail: a name, a path or a digest.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

/// The SHA-256 of a byte sequence, lower-case hexadecimal.
///
/// The artefact verifies its stored bytes with the same digest the accepted pipeline reports, and the workspace has no
/// external hashing dependency, so the digest is computed here over exactly these bytes.
#[must_use]
pub fn publication_artefact_sha256_v1(bytes: &[u8]) -> String {
    let digest = sha256_bytes_v1(bytes);
    let mut text = String::with_capacity(64);
    for byte in digest {
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// SHA-256 (FIPS 180-4) over one byte sequence.
fn sha256_bytes_v1(bytes: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let bit_length = u64::try_from(bytes.len())
        .unwrap_or(u64::MAX)
        .wrapping_mul(8);
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_length.to_be_bytes());
    let mut schedule = [0u32; 64];
    for chunk in message.as_chunks::<64>().0 {
        for (index, word) in schedule.iter_mut().take(16).enumerate() {
            *word = u32::from_be_bytes([
                chunk[index * 4],
                chunk[index * 4 + 1],
                chunk[index * 4 + 2],
                chunk[index * 4 + 3],
            ]);
        }
        for index in 16..64 {
            let s0 = schedule[index - 15].rotate_right(7)
                ^ schedule[index - 15].rotate_right(18)
                ^ (schedule[index - 15] >> 3);
            let s1 = schedule[index - 2].rotate_right(17)
                ^ schedule[index - 2].rotate_right(19)
                ^ (schedule[index - 2] >> 10);
            schedule[index] = schedule[index - 16]
                .wrapping_add(s0)
                .wrapping_add(schedule[index - 7])
                .wrapping_add(s1);
        }
        let mut a = state[0];
        let mut b = state[1];
        let mut c = state[2];
        let mut d = state[3];
        let mut e = state[4];
        let mut f = state[5];
        let mut g = state[6];
        let mut h = state[7];
        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(choose)
                .wrapping_add(K[index])
                .wrapping_add(schedule[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(majority);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }
    let mut digest = [0u8; 32];
    for (index, word) in state.iter().enumerate() {
        digest[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
}

/// One ordered delivered record as the artefact stores it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtefactRecordV1 {
    content_key: String,
    emitted_path: String,
    mime: String,
    output_bytes: u64,
    output_sha256: String,
}

impl ArtefactRecordV1 {
    /// One record from values the approved delivery already produced.
    #[must_use]
    pub fn new(
        content_key: impl Into<String>,
        emitted_path: impl Into<String>,
        mime: impl Into<String>,
        output_bytes: u64,
        output_sha256: impl Into<String>,
    ) -> Self {
        Self {
            content_key: content_key.into(),
            emitted_path: emitted_path.into(),
            mime: mime.into(),
            output_bytes,
            output_sha256: output_sha256.into(),
        }
    }

    /// The content identity this record is delivered as.
    #[must_use]
    pub fn content_key(&self) -> &str {
        &self.content_key
    }

    /// The base-prefixed path this record is emitted under.
    #[must_use]
    pub fn emitted_path(&self) -> &str {
        &self.emitted_path
    }

    /// The canonical MIME of the stored payload.
    #[must_use]
    pub fn mime(&self) -> &str {
        &self.mime
    }

    /// The exact stored payload length.
    #[must_use]
    pub const fn output_bytes(&self) -> u64 {
        self.output_bytes
    }

    /// The exact digest of the stored payload.
    #[must_use]
    pub fn output_sha256(&self) -> &str {
        &self.output_sha256
    }
}

/// One required Page document as the artefact stores it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtefactPageV1 {
    owner: String,
    canonical_url: String,
    html: std::sync::Arc<[u8]>,
    records: Vec<ArtefactRecordV1>,
}

impl ArtefactPageV1 {
    /// One Page from the qualified owner, canonical URL, exact rendered HTML and ordered records.
    #[must_use]
    pub fn new(
        owner: impl Into<String>,
        canonical_url: impl Into<String>,
        html: impl Into<std::sync::Arc<[u8]>>,
        records: Vec<ArtefactRecordV1>,
    ) -> Self {
        Self {
            owner: owner.into(),
            canonical_url: canonical_url.into(),
            html: html.into(),
            records,
        }
    }

    /// The complete canonical owner text of the Page that was rendered.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The canonical URL this Page answers.
    #[must_use]
    pub fn canonical_url(&self) -> &str {
        &self.canonical_url
    }

    /// The exact rendered HTML bytes.
    #[must_use]
    pub fn html(&self) -> &[u8] {
        &self.html
    }

    /// The exact digest of the rendered HTML.
    #[must_use]
    pub fn html_sha256(&self) -> String {
        publication_artefact_sha256_v1(&self.html)
    }

    /// The ordered records this Page delivers.
    #[must_use]
    pub fn records(&self) -> &[ArtefactRecordV1] {
        &self.records
    }
}

/// One retained payload the artefact stores once, however many Pages reference it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtefactMediaV1 {
    content_key: String,
    mime: String,
    bytes: std::sync::Arc<[u8]>,
}

impl ArtefactMediaV1 {
    /// One payload from the approved retained bytes.
    #[must_use]
    pub fn new(
        content_key: impl Into<String>,
        mime: impl Into<String>,
        bytes: impl Into<std::sync::Arc<[u8]>>,
    ) -> Self {
        Self {
            content_key: content_key.into(),
            mime: mime.into(),
            bytes: bytes.into(),
        }
    }

    /// The content identity of the payload.
    #[must_use]
    pub fn content_key(&self) -> &str {
        &self.content_key
    }

    /// The canonical MIME of the payload.
    #[must_use]
    pub fn mime(&self) -> &str {
        &self.mime
    }

    /// The exact retained bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The exact digest of the retained bytes.
    #[must_use]
    pub fn output_sha256(&self) -> String {
        publication_artefact_sha256_v1(&self.bytes)
    }

    /// The exact retained length.
    #[must_use]
    pub fn output_bytes(&self) -> u64 {
        u64::try_from(self.bytes.len()).unwrap_or(u64::MAX)
    }
}

/// The complete stored publication artefact of one accepted candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicationArtefactV1 {
    candidate_digest: String,
    manifest_sha256: String,
    pin_library: String,
    pin_catalogue: String,
    pages: Vec<ArtefactPageV1>,
    media: Vec<ArtefactMediaV1>,
}

impl PublicationArtefactV1 {
    /// Assembles the artefact from the accepted candidate's own identity and exact outputs.
    ///
    /// `required_pages` is the number of representations the checked snapshot requires to be published. A Page that
    /// did not render is never silently omitted: the artefact is refused as `Incomplete`, because graphic approval
    /// alone is not a published Page.
    ///
    /// # Errors
    ///
    /// Returns the first refusal: a missing required Page, a duplicate identity, a record naming no stored payload, or
    /// a payload whose digest and length disagree with its own bytes.
    pub fn assemble(
        candidate_digest: impl Into<String>,
        manifest_sha256: impl Into<String>,
        pin_library: impl Into<String>,
        pin_catalogue: impl Into<String>,
        required_pages: usize,
        pages: Vec<ArtefactPageV1>,
        media: Vec<ArtefactMediaV1>,
    ) -> Result<Self, PublicationArtefactRefusalV1> {
        use PublicationArtefactRefusalKindV1 as Kind;
        if pages.len() != required_pages {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                format!("required-pages:{required_pages},rendered:{}", pages.len()),
            ));
        }
        for (position, page) in pages.iter().enumerate() {
            if pages[..position]
                .iter()
                .any(|earlier| earlier.canonical_url() == page.canonical_url())
            {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::DuplicateRecord,
                    page.canonical_url(),
                ));
            }
        }
        for (position, item) in media.iter().enumerate() {
            if media[..position]
                .iter()
                .any(|earlier| earlier.content_key() == item.content_key())
            {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::DuplicateRecord,
                    item.content_key(),
                ));
            }
        }
        for page in &pages {
            for record in page.records() {
                let Some(item) = media
                    .iter()
                    .find(|item| item.content_key() == record.content_key())
                else {
                    return Err(PublicationArtefactRefusalV1::of(
                        Kind::Incomplete,
                        record.content_key(),
                    ));
                };
                if item.output_sha256() != record.output_sha256()
                    || item.output_bytes() != record.output_bytes()
                {
                    return Err(PublicationArtefactRefusalV1::of(
                        Kind::CorruptRecord,
                        record.content_key(),
                    ));
                }
            }
        }
        Ok(Self {
            candidate_digest: candidate_digest.into(),
            manifest_sha256: manifest_sha256.into(),
            pin_library: pin_library.into(),
            pin_catalogue: pin_catalogue.into(),
            pages,
            media,
        })
    }

    /// The authoritative identity of the candidate this artefact was built from.
    #[must_use]
    pub fn candidate_digest(&self) -> &str {
        &self.candidate_digest
    }

    /// The exact checked manifest digest the candidate was read from.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// The pinned platform library version.
    #[must_use]
    pub fn pin_library(&self) -> &str {
        &self.pin_library
    }

    /// The pinned platform catalogue digest.
    #[must_use]
    pub fn pin_catalogue(&self) -> &str {
        &self.pin_catalogue
    }

    /// The required Page outputs, in the order they were assembled.
    #[must_use]
    pub fn pages(&self) -> &[ArtefactPageV1] {
        &self.pages
    }

    /// The stored payloads, one per content identity.
    #[must_use]
    pub fn media(&self) -> &[ArtefactMediaV1] {
        &self.media
    }

    /// One Page by its canonical URL.
    #[must_use]
    pub fn page(&self, canonical_url: &str) -> Option<&ArtefactPageV1> {
        self.pages
            .iter()
            .find(|page| page.canonical_url() == canonical_url)
    }

    /// One payload by its content identity.
    #[must_use]
    pub fn media_for(&self, content_key: &str) -> Option<&ArtefactMediaV1> {
        self.media
            .iter()
            .find(|item| item.content_key() == content_key)
    }

    /// Whether holding this artefact authorizes serving. Always `false`.
    #[must_use]
    pub const fn grants_serving_authority(&self) -> bool {
        PUBLICATION_ARTEFACT_GRANTS_SERVING_AUTHORITY
    }

    /// The complete inventory text this artefact stores beside its bytes.
    #[must_use]
    pub fn inventory(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}");
        let _ = writeln!(text, "candidate\t{}", self.candidate_digest);
        let _ = writeln!(text, "manifest\t{}", self.manifest_sha256);
        let _ = writeln!(text, "pin\t{}\t{}", self.pin_library, self.pin_catalogue);
        for (index, page) in self.pages.iter().enumerate() {
            let _ = writeln!(
                text,
                "page\t{index}\t{}\t{}\t{}\t{}",
                page.owner(),
                page.canonical_url(),
                page.html_sha256(),
                page.html().len()
            );
            for record in page.records() {
                let _ = writeln!(
                    text,
                    "record\t{index}\t{}\t{}\t{}\t{}\t{}",
                    record.content_key(),
                    record.emitted_path(),
                    record.mime(),
                    record.output_bytes(),
                    record.output_sha256()
                );
            }
        }
        for item in &self.media {
            let _ = writeln!(
                text,
                "media\t{}\t{}\t{}\t{}",
                item.content_key(),
                item.mime(),
                item.output_bytes(),
                item.output_sha256()
            );
        }
        text
    }

    /// Stores this artefact, its Page documents and its payloads under `root`.
    ///
    /// # Errors
    ///
    /// Returns an `Io` refusal naming the failing operation.
    pub fn store(&self, root: &Path) -> Result<(), PublicationArtefactRefusalV1> {
        use PublicationArtefactRefusalKindV1 as Kind;
        let media_root = root.join(MEDIA_DIRECTORY_V1);
        std::fs::create_dir_all(&media_root).map_err(|error| {
            PublicationArtefactRefusalV1::of(Kind::Io, format!("create:{:?}", error.kind()))
        })?;
        for (index, page) in self.pages.iter().enumerate() {
            std::fs::write(root.join(page_file_v1(index)), page.html()).map_err(|error| {
                PublicationArtefactRefusalV1::of(Kind::Io, format!("page:{:?}", error.kind()))
            })?;
        }
        for item in &self.media {
            std::fs::write(
                media_root.join(media_file_v1(item.content_key())),
                item.bytes(),
            )
            .map_err(|error| {
                PublicationArtefactRefusalV1::of(Kind::Io, format!("media:{:?}", error.kind()))
            })?;
        }
        std::fs::write(root.join(INVENTORY_FILE_V1), self.inventory()).map_err(|error| {
            PublicationArtefactRefusalV1::of(Kind::Io, format!("inventory:{:?}", error.kind()))
        })?;
        Ok(())
    }

    /// Reloads a stored artefact, verifying every stored byte against the inventory that names it.
    ///
    /// This is an **integrity** check over stored bytes. It grants no authenticity, serving or activation authority.
    ///
    /// # Errors
    ///
    /// `UnsupportedProfile`, `MalformedInventory`, `MissingRecord`, `CorruptRecord` or `ForeignRecord`.
    pub fn load(root: &Path) -> Result<Self, PublicationArtefactRefusalV1> {
        use PublicationArtefactRefusalKindV1 as Kind;
        let malformed = |detail: &str| {
            PublicationArtefactRefusalV1::of(Kind::MalformedInventory, detail.to_owned())
        };
        let text = std::fs::read_to_string(root.join(INVENTORY_FILE_V1)).map_err(|_| {
            PublicationArtefactRefusalV1::of(Kind::MissingRecord, INVENTORY_FILE_V1)
        })?;
        struct PageMeta {
            owner: String,
            url: String,
            digest: String,
            bytes: u64,
            records: Vec<ArtefactRecordV1>,
        }
        let mut candidate_digest = None;
        let mut manifest = None;
        let mut pin_library = None;
        let mut pin_catalogue = None;
        let mut pages: Vec<PageMeta> = Vec::new();
        let mut media_meta: Vec<(String, String, u64, String)> = Vec::new();
        let mut saw_profile = false;
        for line in text.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.first().copied() {
                Some("profile") if fields.len() == 2 => {
                    if fields[1] != PUBLICATION_ARTEFACT_PROFILE_V1 {
                        return Err(PublicationArtefactRefusalV1::of(
                            Kind::UnsupportedProfile,
                            fields[1],
                        ));
                    }
                    saw_profile = true;
                }
                Some("candidate") if fields.len() == 2 => {
                    candidate_digest = Some(fields[1].to_owned());
                }
                Some("manifest") if fields.len() == 2 => {
                    manifest = Some(fields[1].to_owned());
                }
                Some("pin") if fields.len() == 3 => {
                    pin_library = Some(fields[1].to_owned());
                    pin_catalogue = Some(fields[2].to_owned());
                }
                Some("page") if fields.len() == 6 => {
                    if fields[1].parse::<usize>().ok() != Some(pages.len()) {
                        return Err(malformed(line));
                    }
                    pages.push(PageMeta {
                        owner: fields[2].to_owned(),
                        url: fields[3].to_owned(),
                        digest: fields[4].to_owned(),
                        bytes: fields[5].parse().map_err(|_| malformed(line))?,
                        records: Vec::new(),
                    });
                }
                Some("record") if fields.len() == 7 => {
                    let index: usize = fields[1].parse().map_err(|_| malformed(line))?;
                    let page = pages.get_mut(index).ok_or_else(|| malformed(line))?;
                    page.records.push(ArtefactRecordV1::new(
                        fields[2],
                        fields[3],
                        fields[4],
                        fields[5].parse().map_err(|_| malformed(line))?,
                        fields[6],
                    ));
                }
                Some("media") if fields.len() == 5 => {
                    media_meta.push((
                        fields[1].to_owned(),
                        fields[2].to_owned(),
                        fields[3].parse().map_err(|_| malformed(line))?,
                        fields[4].to_owned(),
                    ));
                }
                _ => return Err(malformed(line)),
            }
        }
        if !saw_profile {
            return Err(malformed("profile"));
        }
        let (Some(candidate_digest), Some(manifest), Some(pin_library), Some(pin_catalogue)) =
            (candidate_digest, manifest, pin_library, pin_catalogue)
        else {
            return Err(malformed("identity"));
        };
        let mut page_values: Vec<ArtefactPageV1> = Vec::with_capacity(pages.len());
        for (index, meta) in pages.into_iter().enumerate() {
            let file = page_file_v1(index);
            let bytes = std::fs::read(root.join(&file))
                .map_err(|_| PublicationArtefactRefusalV1::of(Kind::MissingRecord, file.clone()))?;
            if u64::try_from(bytes.len()).unwrap_or(u64::MAX) != meta.bytes
                || publication_artefact_sha256_v1(&bytes) != meta.digest
            {
                return Err(PublicationArtefactRefusalV1::of(Kind::CorruptRecord, file));
            }
            page_values.push(ArtefactPageV1::new(
                meta.owner,
                meta.url,
                bytes,
                meta.records,
            ));
        }
        let media_root = root.join(MEDIA_DIRECTORY_V1);
        let mut media_values: Vec<ArtefactMediaV1> = Vec::with_capacity(media_meta.len());
        let mut expected: Vec<String> = Vec::with_capacity(media_meta.len());
        for (key, mime, bytes_len, digest) in media_meta {
            let file = media_file_v1(&key);
            let bytes = std::fs::read(media_root.join(&file))
                .map_err(|_| PublicationArtefactRefusalV1::of(Kind::MissingRecord, file.clone()))?;
            if u64::try_from(bytes.len()).unwrap_or(u64::MAX) != bytes_len
                || publication_artefact_sha256_v1(&bytes) != digest
            {
                return Err(PublicationArtefactRefusalV1::of(Kind::CorruptRecord, file));
            }
            expected.push(file);
            media_values.push(ArtefactMediaV1::new(key, mime, bytes));
        }
        // A payload present in the store but absent from the inventory is a foreign record, never adopted.
        for entry in std::fs::read_dir(&media_root).map_err(|_| {
            PublicationArtefactRefusalV1::of(Kind::MissingRecord, MEDIA_DIRECTORY_V1)
        })? {
            let entry = entry.map_err(|error| {
                PublicationArtefactRefusalV1::of(Kind::Io, format!("readdir:{:?}", error.kind()))
            })?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !expected.contains(&name) {
                return Err(PublicationArtefactRefusalV1::of(Kind::ForeignRecord, name));
            }
        }
        Self::assemble(
            candidate_digest,
            manifest,
            pin_library,
            pin_catalogue,
            page_values.len(),
            page_values,
            media_values,
        )
    }
}

/// The inventory file one stored artefact carries.
pub const INVENTORY_FILE_V1: &str = "inventory.txt";

/// The directory one stored artefact keeps its payloads in.
pub const MEDIA_DIRECTORY_V1: &str = "media";

/// The file name one Page document is stored under.
#[must_use]
pub fn page_file_v1(index: usize) -> String {
    format!("page-{index}.html")
}

/// The file name one payload is stored under: its content identity, made path-safe.
#[must_use]
pub fn media_file_v1(content_key: &str) -> String {
    let mut name: String = content_key
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' {
                character
            } else {
                '_'
            }
        })
        .collect();
    name.push_str(".bin");
    name
}

#[cfg(test)]
mod artefact_tests {
    use super::*;

    fn artefact() -> PublicationArtefactV1 {
        let media = vec![ArtefactMediaV1::new(
            "sha256/aaa.png",
            "image/png",
            std::sync::Arc::<[u8]>::from(vec![1u8, 2, 3, 4]),
        )];
        let pages = vec![ArtefactPageV1::new(
            "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001",
            "https://example.org/en-001/home",
            std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
            vec![ArtefactRecordV1::new(
                "sha256/aaa.png",
                "https://example.org/_solo/media/sha256/aaa.png",
                "image/png",
                4,
                publication_artefact_sha256_v1(&[1, 2, 3, 4]),
            )],
        )];
        PublicationArtefactV1::assemble(
            "candidate-digest",
            "manifest-digest",
            "1.0.0",
            "catalogue-digest",
            pages.len(),
            pages,
            media,
        )
        .expect("the fixture assembles")
    }

    fn store_root(name: &str) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("solo-artefact-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn sha256_matches_the_published_vectors() {
        assert_eq!(
            publication_artefact_sha256_v1(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            publication_artefact_sha256_v1(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn round_trip_reloads_the_exact_bytes_and_metadata() {
        let artefact = artefact();
        let root = store_root("round-trip");
        artefact.store(&root).expect("store");
        let reloaded = PublicationArtefactV1::load(&root).expect("load");
        assert_eq!(reloaded, artefact);
        assert_eq!(
            reloaded
                .page("https://example.org/en-001/home")
                .expect("the required Page")
                .html(),
            artefact.pages()[0].html()
        );
        assert_eq!(
            reloaded
                .media_for("sha256/aaa.png")
                .expect("the stored payload")
                .bytes(),
            &[1u8, 2, 3, 4]
        );
        assert!(!reloaded.grants_serving_authority());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_corrupt_payload_is_refused() {
        let artefact = artefact();
        let root = store_root("corrupt");
        artefact.store(&root).expect("store");
        let file = root
            .join(MEDIA_DIRECTORY_V1)
            .join(media_file_v1("sha256/aaa.png"));
        std::fs::write(&file, b"tampered").expect("tamper");
        let refusal = PublicationArtefactV1::load(&root).expect_err("corruption is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_payload_and_a_foreign_payload_are_refused() {
        let artefact = artefact();
        let root = store_root("missing");
        artefact.store(&root).expect("store");
        let file = root
            .join(MEDIA_DIRECTORY_V1)
            .join(media_file_v1("sha256/aaa.png"));
        std::fs::remove_file(&file).expect("remove");
        let refusal = PublicationArtefactV1::load(&root).expect_err("a missing payload is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MissingRecord
        );
        let _ = std::fs::remove_dir_all(&root);

        let root = store_root("foreign");
        artefact.store(&root).expect("store");
        std::fs::write(root.join(MEDIA_DIRECTORY_V1).join("stranger.bin"), b"x").expect("foreign");
        let refusal = PublicationArtefactV1::load(&root).expect_err("a foreign payload is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::ForeignRecord
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_unknown_profile_and_a_missing_required_page_are_refused() {
        let artefact = artefact();
        let root = store_root("profile");
        artefact.store(&root).expect("store");
        let inventory = std::fs::read_to_string(root.join(INVENTORY_FILE_V1)).expect("inventory");
        let tampered = inventory.replace(
            PUBLICATION_ARTEFACT_PROFILE_V1,
            "solo.publication-artefact.v0",
        );
        std::fs::write(root.join(INVENTORY_FILE_V1), tampered).expect("tamper");
        let refusal =
            PublicationArtefactV1::load(&root).expect_err("an unknown profile is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::UnsupportedProfile
        );
        let _ = std::fs::remove_dir_all(&root);

        // Graphic approval alone is not a published Page: a required Page that did not render refuses the artefact.
        let refusal = PublicationArtefactV1::assemble(
            "candidate-digest",
            "manifest-digest",
            "1.0.0",
            "catalogue-digest",
            2,
            artefact.pages().to_vec(),
            artefact.media().to_vec(),
        )
        .expect_err("a missing required Page is refused");
        assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Incomplete);
    }
}
