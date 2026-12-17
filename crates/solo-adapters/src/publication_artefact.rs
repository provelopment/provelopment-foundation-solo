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

use solo_domain::RepresentationVisibilityV1;

use crate::manifest_site_addressing::{coordinate_path_v1, path_is_reachable_v1};

/// The artefact profile this build writes and the only one it reads.
pub const PUBLICATION_ARTEFACT_PROFILE_V1: &str = "solo.publication-artefact.v4";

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

impl core::fmt::Display for PublicationArtefactRefusalV1 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.token(), self.detail)
    }
}

/// The SHA-256 of a byte sequence, lower-case hexadecimal.
///
/// The artefact verifies its stored bytes with the same digest the accepted pipeline reports, and the workspace has no
/// external hashing dependency, so the digest is computed here over exactly these bytes.
#[must_use]
pub fn publication_artefact_sha256_v1(bytes: &[u8]) -> String {
    solo_application::sha256_media_worker_bytes_v1(bytes).to_hex()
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
///
/// Every addressing fact is a **bound** value: the origin the typed base held, the exact Site base prefix, and the
/// visibility the ledger and the resolver independently proved. There is deliberately no constructor that derives any
/// of them from the canonical URL, so a Page either states its addressing explicitly or is refused by assembly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtefactPageV1 {
    owner: String,
    canonical_url: String,
    origin: Option<String>,
    site_base: Option<String>,
    visibility: Option<RepresentationVisibilityV1>,
    html: std::sync::Arc<[u8]>,
    records: Vec<ArtefactRecordV1>,
}

impl ArtefactPageV1 {
    /// One Page that states **no** addressing: only a canonical URL string, its exact rendered HTML and its records.
    ///
    /// This exists so a value can be built before its typed addressing is known, and it is deliberately unaddressable:
    /// [`PublicationArtefactV1::assemble`] refuses a Page that has not been bound through [`Self::addressed`], because a
    /// published Page always knows the origin, base and visibility its own revision proved.
    #[must_use]
    pub fn unaddressed(
        owner: impl Into<String>,
        canonical_url: impl Into<String>,
        html: impl Into<std::sync::Arc<[u8]>>,
        records: Vec<ArtefactRecordV1>,
    ) -> Self {
        Self {
            owner: owner.into(),
            canonical_url: canonical_url.into(),
            origin: None,
            site_base: None,
            visibility: None,
            html: html.into(),
            records,
        }
    }

    /// One Page bound to the exact addressing its own revision proved.
    ///
    /// `origin` is the typed base's own `origin_key()`, `site_base` its exact prefix (`""` at an origin root) and
    /// `visibility` the ledger's closed effective state. Every one of them is carried, so neither assembly nor a reload
    /// can invent, normalise or infer an address the manifest never stated.
    #[must_use]
    pub fn addressed(
        owner: impl Into<String>,
        canonical_url: impl Into<String>,
        origin: impl Into<String>,
        site_base: impl Into<String>,
        visibility: RepresentationVisibilityV1,
        html: impl Into<std::sync::Arc<[u8]>>,
        records: Vec<ArtefactRecordV1>,
    ) -> Self {
        Self {
            owner: owner.into(),
            canonical_url: canonical_url.into(),
            origin: Some(origin.into()),
            site_base: Some(site_base.into()),
            visibility: Some(visibility),
            html: html.into(),
            records,
        }
    }

    /// The validated origin this Page publishes under, exactly as the typed base held it.
    #[must_use]
    pub fn origin(&self) -> Option<&str> {
        self.origin.as_deref()
    }

    /// The qualified Site base this Page publishes under; `Some("")` at an origin root and `None` when unbound.
    #[must_use]
    pub fn site_base(&self) -> Option<&str> {
        self.site_base.as_deref()
    }

    /// The visibility the resolver proved for this representation, as a closed typed state.
    #[must_use]
    pub const fn visibility(&self) -> Option<RepresentationVisibilityV1> {
        self.visibility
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

/// The exact origin and Site base one page addressing triple states, validated by the one addressing authority.
///
/// This is the single implementation used by assembly, by the pre-transfer validation of a stored inventory and by the
/// pre-creation validation of a store, so a value that would be refused on reload can never be written and a value that
/// would be refused on write can never be read back.
///
/// Three separate claims are enforced. First the two persisted strings are re-canonicalised through
/// [`crate::canonicalize_site_base_v1`] — the same grammar the manifest validator used — and the result must equal both
/// of them **exactly**, so a lookalike authority or a base that is merely a string neighbour is refused. Second the
/// canonical URL must be that exact origin followed at a **segment boundary** by a path inside that exact base. Third the
/// path grammar must be canonical: no dot segment, no encoded delimiter, no query, no fragment and no separator.
fn exact_address_parts_v1(
    canonical_url: &str,
    origin: &str,
    site_base: &str,
) -> Result<crate::SiteBaseAddressV1, PublicationArtefactRefusalV1> {
    use PublicationArtefactRefusalKindV1 as Kind;
    let authored = format!("{origin}{site_base}");
    let parsed = crate::canonicalize_site_base_v1(&authored).map_err(|kind| {
        PublicationArtefactRefusalV1::of(
            Kind::MalformedInventory,
            format!("address:{}:{authored}", kind.token()),
        )
    })?;
    if parsed.origin_key() != origin {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::MalformedInventory,
            format!("origin:{origin}:{}", parsed.origin_key()),
        ));
    }
    if parsed.prefix() != site_base {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::MalformedInventory,
            format!("site-base:{site_base}:{}", parsed.prefix()),
        ));
    }
    // The address must be this exact origin, never a longer authority that merely starts with it.
    let Some(path) = canonical_url.strip_prefix(origin) else {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::MalformedInventory,
            format!("origin:{origin}:{canonical_url}"),
        ));
    };
    if !path.is_empty() && !path.starts_with('/') {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::MalformedInventory,
            format!("origin-boundary:{origin}:{canonical_url}"),
        ));
    }
    // And the path must live inside this Site's own base, compared per segment rather than per character.
    let inside_base = site_base.is_empty()
        || path == site_base
        || path
            .strip_prefix(site_base)
            .is_some_and(|rest| rest.starts_with('/'));
    if !inside_base {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::MalformedInventory,
            format!("site-base-coordinate:{site_base}:{canonical_url}"),
        ));
    }
    // A canonical path is judged by the **authority**, not by a local scan: the path is decoded at the one decoding
    // boundary this product has and re-encoded by the one encoder, and the result must be the stored spelling itself.
    // That single equality refuses a malformed escape, invalid UTF-8, a control, an encoded delimiter, a backslash, a
    // dot segment, a double encoding, a lower-case or unnecessary escape, a raw character that should have been escaped,
    // a query and a fragment — with the authority's own token, so no second grammar can drift from it.
    if !path.is_empty() {
        let decoded =
            crate::manifest_request_resolution::decode_canonical_path_v1(path).map_err(|kind| {
                PublicationArtefactRefusalV1::of(
                    Kind::MalformedInventory,
                    format!("path:{}:{canonical_url}", kind.token()),
                )
            })?;
        if crate::manifest_request_resolution::encode_canonical_path_v1(&decoded) != path {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::MalformedInventory,
                format!("path-noncanonical:{canonical_url}"),
            ));
        }
        // An empty inner segment round-trips through the authority unchanged, and is still refused here: a canonical
        // address of this product never carries one.
        if path[1..].split('/').any(str::is_empty) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::MalformedInventory,
                format!("path-segment:{canonical_url}"),
            ));
        }
    }
    Ok(parsed)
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

/// One payload as an inventory **declares** it: content identity, canonical MIME, declared length and declared digest.
///
/// Declared facts are what a store is about to write and what a stored inventory claims, before or without any byte
/// having been read. Using one shape for both is what makes the write and the read validation the same validation.
type DeclaredMediaV1 = (String, String, u64, String);

/// One Page as an inventory declares it, borrowing the fields the declared validation needs.
struct DeclaredPageV1<'a> {
    owner: &'a str,
    canonical_url: &'a str,
    origin: Option<&'a str>,
    site_base: Option<&'a str>,
    visibility: Option<RepresentationVisibilityV1>,
    html_sha256: String,
    records: &'a [ArtefactRecordV1],
}

/// The declared payload table of a value that already holds bytes.
fn declared_media_of(media: &[ArtefactMediaV1]) -> Vec<DeclaredMediaV1> {
    media
        .iter()
        .map(|item| {
            (
                item.content_key().to_owned(),
                item.mime().to_owned(),
                item.output_bytes(),
                item.output_sha256(),
            )
        })
        .collect()
}

/// Whether one text is exactly 64 lower-case hexadecimal characters, the only digest spelling this inventory stores.
fn is_lower_hex_digest_v1(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Validates the whole **declared** inventory: the required owner set, every Page's exact addressing, every ordered
/// record against the payload table, and the payload table itself.
///
/// This is the one implementation of the artefact's cross-record invariants. Assembly calls it on a value that already
/// holds bytes, the loader calls it on a parsed inventory **before a single file is transferred**, and the store calls
/// it **before a single file is created**, so a value that could not be reloaded can never be written and a store that
/// will be refused is never read from. The checks are ordered so the refusal a caller sees is the same in all three.
fn validate_declared_v1(
    required_owners: &[String],
    pages: &[DeclaredPageV1<'_>],
    declared_media: &[DeclaredMediaV1],
) -> Result<(), PublicationArtefactRefusalV1> {
    use PublicationArtefactRefusalKindV1 as Kind;
    if required_owners.len() > MAX_PAGES_V1 || pages.len() > MAX_PAGES_V1 {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::Incomplete,
            "too-many-pages",
        ));
    }
    // The required inventory is compared as an exact set of qualified owners, never as a count: a required
    // representation that did not render and a rendered representation nobody required are both refusals.
    for (position, owner) in required_owners.iter().enumerate() {
        if required_owners[..position]
            .iter()
            .any(|earlier| earlier == owner)
        {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::DuplicateRecord,
                owner.clone(),
            ));
        }
        if !pages.iter().any(|page| page.owner == owner.as_str()) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                owner.clone(),
            ));
        }
    }
    if let Some(unrequired) = pages
        .iter()
        .find(|page| !required_owners.iter().any(|owner| owner == page.owner))
    {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::ForeignRecord,
            unrequired.owner.to_owned(),
        ));
    }
    // One qualified owner is one representation: two Pages claiming the same owner are refused even when their URLs
    // differ, because the required inventory is a set of owners and not a set of addresses.
    for (position, page) in pages.iter().enumerate() {
        if pages[..position]
            .iter()
            .any(|earlier| earlier.owner == page.owner)
        {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::DuplicateRecord,
                page.owner.to_owned(),
            ));
        }
    }
    for (position, page) in pages.iter().enumerate() {
        if pages[..position]
            .iter()
            .any(|earlier| earlier.canonical_url == page.canonical_url)
        {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::DuplicateRecord,
                page.canonical_url.to_owned(),
            ));
        }
    }
    for (position, (key, _, _, _)) in declared_media.iter().enumerate() {
        if declared_media[..position]
            .iter()
            .any(|(earlier, _, _, _)| earlier == key)
        {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::DuplicateRecord,
                key.clone(),
            ));
        }
    }
    if declared_media.len() > MAX_MEDIA_V1 {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::Incomplete,
            "too-many-payloads",
        ));
    }
    let mut record_total = 0_usize;
    for page in pages {
        // Framing first: a value that cannot be written into a tab-separated line is refused before anything else about
        // it is judged, because a value that reloads as a different record is not a value this inventory can carry.
        if !is_frameable_v1(page.owner) || !is_frameable_v1(page.canonical_url) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::MalformedInventory,
                format!("framing:{}", page.canonical_url),
            ));
        }
        // The stored Page digest is checked as a **shape** here, before any transfer: a hand-edited digest is refused on
        // its own account rather than after the bytes it does not describe have been read.
        if !is_lower_hex_digest_v1(&page.html_sha256) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::CorruptRecord,
                format!("page-digest:{}", page.canonical_url),
            ));
        }
        // Addressing is exact, not approximate: `exact_address_parts_v1` re-canonicalises the persisted origin and Site
        // base through the one addressing authority, requires the canonical URL to sit inside both at a segment
        // boundary, and requires a canonical path grammar. A string prefix test would accept a lookalike authority, a
        // neighbouring base, a dot segment or an encoded delimiter.
        let (Some(origin), Some(site_base), Some(_visibility)) =
            (page.origin, page.site_base, page.visibility)
        else {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::MalformedInventory,
                format!("unaddressed:{}", page.canonical_url),
            ));
        };
        let base = exact_address_parts_v1(page.canonical_url, origin, site_base)?;
        if !has_frameable_bytes_v1(origin) || !has_frameable_bytes_v1(site_base) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::MalformedInventory,
                format!("framing-base:{}", page.canonical_url),
            ));
        }
        let route = crate::page_projection::SiteRouteV1::new(base.origin_key(), base.prefix());
        record_total = record_total
            .checked_add(page.records.len())
            .ok_or_else(|| {
                PublicationArtefactRefusalV1::of(Kind::Incomplete, "too-many-records")
            })?;
        if record_total > MAX_RECORDS_V1 {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                "too-many-records",
            ));
        }
        for (position, record) in page.records.iter().enumerate() {
            // One page delivers one content identity once: a second record naming it would be two answers for one
            // address, so it is refused rather than deduplicated.
            if page.records[..position]
                .iter()
                .any(|earlier| earlier.content_key() == record.content_key())
            {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::DuplicateRecord,
                    record.content_key(),
                ));
            }
            // The stored digest spelling is fixed: a record whose digest is not 64 lower-case hexadecimal characters is
            // corrupt on its own account, before any payload is consulted.
            if !is_lower_hex_digest_v1(record.output_sha256()) {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::CorruptRecord,
                    record.content_key(),
                ));
            }
            // The key addresses the bytes it names: the digest it embeds must be the digest the record declares, so a key
            // that addresses other content can never stand in for this record's payload. Judged here, in the validator
            // that assembly, store and load all call, so no path can write or read a store the others would refuse.
            if content_key_digest_v1(record.content_key()) != Some(record.output_sha256()) {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::CorruptRecord,
                    record.content_key(),
                ));
            }
            // Framing and the MIME grammar are decided here too: a key or emitted path that cannot be written into one
            // inventory line, or a MIME that is not a canonical type, is corrupt before any payload is transferred.
            if !is_frameable_v1(record.content_key())
                || !is_frameable_v1(record.emitted_path())
                || !is_canonical_mime_v1(record.mime())
            {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::CorruptRecord,
                    record.content_key(),
                ));
            }
            // Its permitted extension is bound to the canonical delivered MIME through the approved formats.
            if !extension_matches_mime_v1(record.content_key(), record.mime()) {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::CorruptRecord,
                    record.content_key(),
                ));
            }
            let Some((_, mime, bytes, digest)) = declared_media
                .iter()
                .find(|(key, _, _, _)| key == record.content_key())
            else {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::Incomplete,
                    record.content_key(),
                ));
            };
            let path =
                crate::page_projection::media_path("", record.content_key()).ok_or_else(|| {
                    PublicationArtefactRefusalV1::of(Kind::CorruptRecord, record.content_key())
                })?;
            let expected = route.emitted(&path);
            if record.emitted_path() != expected {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::CorruptRecord,
                    record.emitted_path().to_owned(),
                ));
            }
            // The media coordinate is a request target like any other, and it is the one coordinate derived rather
            // than authored, so it is measured here, where the real content key is known, against the same bound the
            // resolver applies. The measurement is of the **request path** — the Site prefix and the derived suffix —
            // and never of the origin: no request target carries a scheme or an authority, so charging those bytes to
            // the bound would refuse a coordinate that a request can name. The path measured here is the path the
            // stored absolute address carries, so the two describe one coordinate rather than two.
            let coordinate = route.path_coordinate(&path);
            if !path_is_reachable_v1(&coordinate)
                || coordinate_path_v1(record.emitted_path()) != Some(coordinate.as_str())
            {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::CorruptRecord,
                    record.emitted_path().to_owned(),
                ));
            }
            if digest != record.output_sha256()
                || *bytes != record.output_bytes()
                || mime != record.mime()
            {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::CorruptRecord,
                    record.content_key(),
                ));
            }
        }
    }
    // A payload nobody delivers is not part of this publication.
    for (key, mime, _, digest) in declared_media {
        // The payload table carries its own framing, MIME and digest shapes, decided before any record refers to it.
        if !is_frameable_v1(key) || !is_canonical_mime_v1(mime) || !is_lower_hex_digest_v1(digest) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::CorruptRecord,
                key.clone(),
            ));
        }
        let referenced = pages.iter().any(|page| {
            page.records
                .iter()
                .any(|record| record.content_key() == key)
        });
        if !referenced {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                format!("orphan:{key}"),
            ));
        }
    }
    Ok(())
}

/// Whether one text can be written into the tab-separated inventory without changing its framing.
///
/// The inventory is line- and tab-delimited, so a value carrying a tab, a line break or a control character would reload
/// as a **different** record — or as no record — than the one the store believed it wrote. Such a value is refused
/// before it is created rather than read back as a mismatch, which is what keeps write and read symmetric on framing.
fn is_frameable_v1(text: &str) -> bool {
    !text.is_empty()
        && !text
            .bytes()
            .any(|byte| matches!(byte, b'\t' | b'\n' | b'\r') || byte < 0x20 || byte == 0x7f)
}

/// Whether one text carries no character that would break the inventory's framing, with the empty string allowed.
///
/// A Site base is legitimately empty (a Site published at its origin root), so it is judged by this weaker rule while an
/// owner, a URL, a content key and a MIME value must also be non-empty.
fn has_frameable_bytes_v1(text: &str) -> bool {
    !text
        .bytes()
        .any(|byte| matches!(byte, b'\t' | b'\n' | b'\r') || byte < 0x20 || byte == 0x7f)
}

/// Whether one text is a canonical MIME type: an HTTP-token `type/subtype`, optionally followed by one parameter tail.
///
/// The token grammar is the RFC 7230 one, so `image/avif` and `image/svg+xml` are canonical and an empty part, a space in
/// the essence or a second slash is not. A parameter tail after the first `;` is permitted because it is legal in a
/// carried MIME value, but it must still be frameable.
fn is_canonical_mime_v1(text: &str) -> bool {
    fn token(byte: u8) -> bool {
        byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'!' | b'#'
                    | b'$'
                    | b'%'
                    | b'&'
                    | b'\''
                    | b'*'
                    | b'+'
                    | b'-'
                    | b'.'
                    | b'^'
                    | b'_'
                    | b'`'
                    | b'|'
                    | b'~'
            )
    }
    if !is_frameable_v1(text) {
        return false;
    }
    let (essence, parameters) = match text.split_once(';') {
        Some((essence, parameters)) => (essence, Some(parameters)),
        None => (text, None),
    };
    let Some((kind, subtype)) = essence.split_once('/') else {
        return false;
    };
    if kind.is_empty() || subtype.is_empty() {
        return false;
    }
    if !kind.bytes().all(token) || !subtype.bytes().all(token) {
        return false;
    }
    parameters.is_none_or(|tail| !tail.trim().is_empty())
}

/// Whether one text is a canonical **representation-level** qualified owner.
///
/// The five identifiers are parsed by the domain's own validated constructors and the owner is re-rendered by the
/// canonical renderer; the stored spelling must equal that rendering exactly, so a padded level (`level=04`), an invalid
/// Entity or locale spelling or a stray segment is refused rather than proxied locally. Only level 4 is accepted here: an
/// artefact stores the representations that were required and delivered, so an Entity, Facet, Site or Page coordinate is
/// not an owner of bytes.
fn is_canonical_representation_owner_v1(text: &str) -> bool {
    if !is_frameable_v1(text) {
        return false;
    }
    let mut fields = text.split(';');
    if fields.next() != Some("level=4") {
        return false;
    }
    let mut values: Vec<&str> = Vec::with_capacity(5);
    for name in ["entity", "facet", "site", "page", "locale"] {
        let Some(field) = fields.next() else {
            return false;
        };
        let Some(value) = field
            .strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('='))
        else {
            return false;
        };
        values.push(value);
    }
    if fields.next().is_some() {
        return false;
    }
    let (Ok(entity), Ok(facet), Ok(site), Ok(page), Ok(locale)) = (
        solo_domain::EntityIdV1::parse(values[0]),
        solo_domain::FacetIdV1::parse(values[1]),
        solo_domain::SiteIdV1::parse(values[2]),
        solo_domain::PageIdV1::parse(values[3]),
        solo_domain::LocaleKeyV1::from_already_canonical(values[4]),
    ) else {
        return false;
    };
    solo_domain::QualifiedOwnerV1::representation(entity, facet, site, page, locale)
        .canonical_text()
        == text
}

/// The digest a content key embeds, when it names one in the canonical `sha256/<64 lower-case hex>` form with nothing
/// after it but an extension.
fn content_key_digest_v1(key: &str) -> Option<&str> {
    let rest = key.strip_prefix("sha256/")?;
    let digest = rest.get(..64)?;
    if !is_lower_hex_digest_v1(digest) {
        return None;
    }
    match rest.get(64..) {
        Some(tail) if tail.is_empty() || tail.starts_with('.') => Some(digest),
        _ => None,
    }
}

/// The extension a content key carries, if any.
fn content_key_extension_v1(key: &str) -> Option<&str> {
    key.strip_prefix("sha256/")?
        .split_once('.')
        .map(|(_, extension)| extension)
}

/// Whether a content key's extension and a declared MIME agree through the approved graphic formats.
///
/// The formats and their extensions are the production media authority; nothing is re-listed here. A payload delivered as
/// one of those formats must carry that format's own extension, and an approved graphic extension cannot be declared under
/// a different MIME. Payloads outside the graphic formats keep only the canonical-MIME grammar.
fn extension_matches_mime_v1(key: &str, mime: &str) -> bool {
    // One authority decides both halves: the delivered extension is the canonical spelling the delivery authority names
    // for that exact canonical MIME, so a source alternative such as `.jpeg` and a parameter tail such as
    // `;charset=utf-8` are both refused, while a delivered SVG key is accepted because that same authority covers it.
    let Some(extension) = content_key_extension_v1(key) else {
        return false;
    };
    solo_application::delivered_extension_v1(mime) == Some(extension)
}

/// Whether one field is a decimal number spelled the way the serializer writes it: digits only, no padding, no surplus
/// zero and no sign. The canonical serializer writes `0`, `1`, `2`, … and never `00` or `+1`.
fn is_canonical_decimal_v1(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'))
}

/// Whether the trailing digest line is the canonical trailer: one line, last, carrying a 64-character lower-case
/// hexadecimal digest, with the body before it exactly the bytes the digest names.
fn canonical_inventory_trailer_v1(text: &str, body: &str, digest: &str) -> bool {
    is_lower_hex_digest_v1(digest)
        && text.starts_with(body)
        && text.len() == body.len() + INVENTORY_DIGEST_FIELD_V1.len() + 1 + 64 + 1
        && text.ends_with('\n')
}

/// Whether one inventory body is framed exactly as the canonical serializer writes it: every line is one non-empty
/// tab-separated record terminated by a single newline, with no carriage return and no blank line.
fn canonical_inventory_framing_v1(body: &str) -> bool {
    body.ends_with('\n')
        && !body.contains('\r')
        && body
            .lines()
            .all(|line| !line.is_empty() && !line.starts_with('\t') && !line.ends_with('\t'))
}

///
/// Each of these is written into one delimited inventory line, so each must be framable: a value carrying a tab or a line
/// break would reload as a different line, and the store would then hold an artefact that does not describe itself. Beyond
/// framing, each field is judged by its own contract: the three digests are 64 lower-case hexadecimal characters, the
/// library pin is the approved version spelling, and every required owner is a canonical qualified owner. This runs before
/// a single file is created and before a single byte is transferred, in the same three places as
/// [`validate_declared_v1`], so the identity is judged identically on write and on read.
fn validate_identity_v1(
    candidate_digest: &str,
    manifest_sha256: &str,
    pin_library: &str,
    pin_catalogue: &str,
    required_owners: &[String],
) -> Result<(), PublicationArtefactRefusalV1> {
    use PublicationArtefactRefusalKindV1 as Kind;
    // A digest spelling that is not 64 lower-case hexadecimal characters cannot be the sha256 of anything, so it is
    // refused on its own account rather than allowed to sit in the inventory as free text.
    for (field, value) in [
        ("candidate", candidate_digest),
        ("manifest", manifest_sha256),
        ("pin-catalogue", pin_catalogue),
    ] {
        if !is_lower_hex_digest_v1(value) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::MalformedInventory,
                format!("identity:{field}"),
            ));
        }
    }
    // The pin is judged by the approved Platform binding that produced it, never by a local length rule: that binding's
    // own constructor requires a dotted numeric library version and a lower-case hexadecimal catalogue digest.
    if solo_domain::ApprovedPlatformGraphicBindingV1::verified_parity(pin_library, pin_catalogue)
        .is_err()
    {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::MalformedInventory,
            "identity:pin",
        ));
    }
    // The catalogue the pin names is the one this product approved, taken from the same authority the approved Platform
    // binding uses: no second authority is created here.
    if pin_catalogue != solo_application::APPROVED_PLATFORM_CATALOGUE_SHA256_V1 {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::MalformedInventory,
            "identity:pin-catalogue",
        ));
    }
    // Structural validity is not approval: the library version must be the one this product approves.
    if pin_library != solo_application::APPROVED_PLATFORM_LIBRARY_VERSION_V1 {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::MalformedInventory,
            "identity:pin-version",
        ));
    }
    for owner in required_owners {
        if !is_canonical_representation_owner_v1(owner) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::MalformedInventory,
                format!("identity:required:{owner}"),
            ));
        }
    }
    Ok(())
}

/// The complete stored publication artefact of one accepted candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicationArtefactV1 {
    candidate_digest: String,
    manifest_sha256: String,
    pin_library: String,
    pin_catalogue: String,
    required_owners: Vec<String>,
    pages: Vec<ArtefactPageV1>,
    media: Vec<ArtefactMediaV1>,
}

/// One typed artefact refusal with its exact native diagnostic kept intact.
fn refuse_a(
    kind: PublicationArtefactRefusalKindV1,
    detail: String,
) -> PublicationArtefactRefusalV1 {
    PublicationArtefactRefusalV1::of(kind, detail)
}

/// A held artefact root: adopted once from the caller's path, then used only through its operating-system handle.
///
/// Every component handed to the native open is a fixed constant or a name this module derived itself, and every transfer
/// goes through the handle the root was adopted as, so a path swapped after adoption cannot redirect a byte.
struct ArtefactRootV1 {
    root: crate::source_read_native::RootHandle,
}

impl ArtefactRootV1 {
    fn adopt(path: &Path) -> Result<Self, PublicationArtefactRefusalV1> {
        crate::source_read_native::RootHandle::adopt_bootstrap_path(path)
            .map(|root| Self { root })
            .map_err(|error| {
                refuse_a(
                    PublicationArtefactRefusalKindV1::Io,
                    format!("adopt-artefact-root:{error:?}"),
                )
            })
    }

    /// Retains one directory beneath the root, so it can be listed and opened through the same handle.
    fn directory(
        &self,
        components: &[&str],
    ) -> Result<crate::source_read_native::HeldDirectory, PublicationArtefactRefusalV1> {
        use PublicationArtefactRefusalKindV1 as Kind;
        let label = components.join("/");
        crate::source_read_native::open_directory(&self.root, components).map_err(|error| {
            match error {
                crate::source_read_native::NativeError::Absent => {
                    refuse_a(Kind::MissingRecord, label)
                }
                other => refuse_a(
                    Kind::CorruptRecord,
                    format!("open-directory:{label}:{other:?}"),
                ),
            }
        })
    }

    /// The exact names one retained directory holds, enumerated through that handle rather than a path.
    fn names(
        &self,
        directory: &crate::source_read_native::HeldDirectory,
    ) -> Result<Vec<String>, PublicationArtefactRefusalV1> {
        crate::source_read_native::names_in(directory).map_err(|error| {
            refuse_a(
                PublicationArtefactRefusalKindV1::CorruptRecord,
                format!("enumerate:{error:?}"),
            )
        })
    }

    /// One bounded, single-link, no-follow transfer of one regular file beneath the held root.
    ///
    /// Each stage reports itself: adoption, open, the facts at open, the transfer itself, and the recheck after it. A
    /// failure therefore names the stage and keeps the native error, instead of collapsing into one corruption.
    /// One bounded transfer through the **retained** directory that was enumerated.
    ///
    /// The name is opened inside the directory handle the caller already listed, so a directory replaced after the
    /// listing cannot redirect this read: the transfer follows the object that was enumerated or it refuses.
    fn read_in(
        &self,
        directory: &crate::source_read_native::HeldDirectory,
        name: &str,
        max_bytes: u64,
    ) -> Result<Vec<u8>, PublicationArtefactRefusalV1> {
        use crate::source_read_native::NativeError;
        use PublicationArtefactRefusalKindV1 as Kind;
        let mut leaf = crate::source_read_native::open_leaf_in(directory, name).map_err(
            |error| match error {
                NativeError::Absent => refuse_a(Kind::MissingRecord, name.to_owned()),
                other => refuse_a(Kind::CorruptRecord, format!("open:{name}:{other:?}")),
            },
        )?;
        let before = leaf.facts();
        if before.links != 1 || before.length > max_bytes {
            return Err(refuse_a(
                Kind::CorruptRecord,
                format!(
                    "facts:{name}:links={}:length={}",
                    before.links, before.length
                ),
            ));
        }
        let bytes =
            crate::source_read_native::read_bounded_verified(&self.root, &mut leaf, max_bytes)
                .map_err(|error| {
                    refuse_a(Kind::CorruptRecord, format!("transfer:{name}:{error:?}"))
                })?;
        let after = crate::source_read_native::recheck(&leaf)
            .map_err(|error| refuse_a(Kind::CorruptRecord, format!("recheck:{name}:{error:?}")))?;
        if after != before || u64::try_from(bytes.len()).unwrap_or(u64::MAX) != before.length {
            return Err(refuse_a(Kind::CorruptRecord, format!("changed:{name}")));
        }
        Ok(bytes)
    }

    fn read(
        &self,
        components: &[&str],
        max_bytes: u64,
    ) -> Result<Vec<u8>, PublicationArtefactRefusalV1> {
        use crate::source_read_native::NativeError;
        use PublicationArtefactRefusalKindV1 as Kind;
        let label = components.join("/");
        let mut leaf =
            crate::source_read_native::open_leaf(&self.root, components).map_err(|error| {
                match error {
                    NativeError::Absent => refuse_a(Kind::MissingRecord, label.clone()),
                    other => refuse_a(Kind::CorruptRecord, format!("open:{label}:{other:?}")),
                }
            })?;
        let before = leaf.facts();
        if before.links != 1 || before.length > max_bytes {
            return Err(refuse_a(
                Kind::CorruptRecord,
                format!(
                    "facts:{label}:links={}:length={}",
                    before.links, before.length
                ),
            ));
        }
        let bytes =
            crate::source_read_native::read_bounded_verified(&self.root, &mut leaf, max_bytes)
                .map_err(|error| {
                    refuse_a(Kind::CorruptRecord, format!("transfer:{label}:{error:?}"))
                })?;
        let after = crate::source_read_native::recheck(&leaf)
            .map_err(|error| refuse_a(Kind::CorruptRecord, format!("recheck:{label}:{error:?}")))?;
        if after != before || u64::try_from(bytes.len()).unwrap_or(u64::MAX) != before.length {
            return Err(refuse_a(Kind::CorruptRecord, format!("changed:{label}")));
        }
        Ok(bytes)
    }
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
    fn assemble(
        candidate_digest: impl Into<String>,
        manifest_sha256: impl Into<String>,
        pin_library: impl Into<String>,
        pin_catalogue: impl Into<String>,
        required_owners: &[String],
        pages: Vec<ArtefactPageV1>,
        media: Vec<ArtefactMediaV1>,
    ) -> Result<Self, PublicationArtefactRefusalV1> {
        // The four carried identity values are converted once, so the identity that is validated is exactly the identity
        // that is stored rather than a re-rendered spelling of it.
        let candidate_digest: String = candidate_digest.into();
        let manifest_sha256: String = manifest_sha256.into();
        let pin_library: String = pin_library.into();
        let pin_catalogue: String = pin_catalogue.into();
        let declared: Vec<DeclaredPageV1<'_>> = pages
            .iter()
            .map(|page| DeclaredPageV1 {
                owner: page.owner(),
                canonical_url: page.canonical_url(),
                origin: page.origin(),
                site_base: page.site_base(),
                visibility: page.visibility(),
                html_sha256: page.html_sha256(),
                records: page.records(),
            })
            .collect();
        let declared_media = declared_media_of(&media);
        validate_identity_v1(
            &candidate_digest,
            &manifest_sha256,
            &pin_library,
            &pin_catalogue,
            required_owners,
        )?;
        validate_declared_v1(required_owners, &declared, &declared_media)?;
        Ok(Self {
            candidate_digest,
            manifest_sha256,
            pin_library,
            pin_catalogue,
            required_owners: required_owners.to_vec(),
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

    /// The exact required qualified owner inventory, independent of the rendered outputs.
    #[must_use]
    pub fn required_owners(&self) -> &[String] {
        &self.required_owners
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
    /// The Pages that participate in **public discovery**: this artefact's own required delivery inventory, viewed
    /// through the visibility each Page's own revision proved and persisted.
    ///
    /// This is a view and nothing more. It neither filters the required delivery inventory nor grants serving
    /// authority, and an unlisted Page remains directly deliverable at its own canonical URL through [`Self::page`].
    /// Unlisted is a discovery decision, not privacy and not an access control.
    #[must_use]
    pub fn public_discovery(&self) -> Vec<&ArtefactPageV1> {
        self.pages
            .iter()
            .filter(|page| page.visibility() == Some(RepresentationVisibilityV1::Public))
            .collect()
    }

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

    /// Every exact emitted URL this artefact delivers a content identity at, one per qualified Site that uses it.
    ///
    /// A payload shared by two Sites is served at two different URLs; both are retained, in Page order, because a
    /// serving layer must answer each of them and neither is an alias of the other.
    #[must_use]
    pub fn emitted_urls(&self, content_key: &str) -> Vec<&str> {
        let mut urls: Vec<&str> = Vec::new();
        for page in &self.pages {
            for record in page.records() {
                if record.content_key() == content_key && !urls.contains(&record.emitted_path()) {
                    urls.push(record.emitted_path());
                }
            }
        }
        urls
    }

    /// The retained payload a Page's exact emitted URL resolves to, when one record claims exactly that URL.
    ///
    /// This is a lookup by the whole emitted URL, never by content key and never by a prefix: a path that is not a
    /// record of this artefact resolves to nothing at all.
    #[must_use]
    pub fn payload_at_url(&self, url: &str) -> Option<&ArtefactMediaV1> {
        let key = self.pages.iter().find_map(|page| {
            page.records()
                .iter()
                .find(|record| record.emitted_path() == url)
                .map(|record| record.content_key())
        })?;
        self.media.iter().find(|item| item.content_key() == key)
    }

    /// The digest of the inventory body: the expectation a loader may hold independently of the store.
    #[must_use]
    pub fn inventory_sha256(&self) -> String {
        publication_artefact_sha256_v1(self.inventory_body().as_bytes())
    }

    /// The complete inventory text this artefact stores beside its bytes.
    #[must_use]
    pub fn inventory(&self) -> String {
        let mut text = self.inventory_body();
        let digest = publication_artefact_sha256_v1(text.as_bytes());
        let _ = writeln!(text, "{INVENTORY_DIGEST_FIELD_V1}\t{digest}");
        text
    }

    /// The inventory body, without its own digest trailer.
    fn inventory_body(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}");
        let _ = writeln!(text, "candidate\t{}", self.candidate_digest);
        let _ = writeln!(text, "manifest\t{}", self.manifest_sha256);
        let _ = writeln!(text, "pin\t{}\t{}", self.pin_library, self.pin_catalogue);
        for owner in &self.required_owners {
            let _ = writeln!(text, "required\t{owner}");
        }
        for (index, page) in self.pages.iter().enumerate() {
            // Every assembled Page is bound, so these are the carried values themselves; the empty fallbacks are
            // unreachable for a value this type can produce, and an unbound Page never reaches an inventory.
            let _ = writeln!(
                text,
                "page\t{index}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                page.owner(),
                page.canonical_url(),
                page.origin().unwrap_or_default(),
                page.site_base().unwrap_or_default(),
                page.visibility()
                    .map_or("", RepresentationVisibilityV1::token),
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
        let too_large = || PublicationArtefactRefusalV1::of(Kind::Incomplete, "artefact-too-large");
        // The inventory text is built **once, here**, and every decision below is made on the exact bytes that will be
        // written: its size is bounded before anything is created, so an inventory the loader would refuse as too large
        // can never be placed on disk in the first place, and the bytes that are written are the bytes that were judged.
        let inventory = self.inventory();
        if u64::try_from(inventory.len()).unwrap_or(u64::MAX) > MAX_INVENTORY_BYTES_V1 {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                "inventory-too-large",
            ));
        }
        validate_identity_v1(
            &self.candidate_digest,
            &self.manifest_sha256,
            &self.pin_library,
            &self.pin_catalogue,
            &self.required_owners,
        )?;
        // Symmetric with the loader, and decided **before a single file is created**: the whole declared inventory — the
        // required owner set, every Page's exact addressing, every ordered record and the payload table — plus the
        // per-page and per-payload bounds and record count the loader enforces. A store its own reader would refuse is
        // therefore never written.
        let declared: Vec<DeclaredPageV1<'_>> = self
            .pages
            .iter()
            .map(|page| DeclaredPageV1 {
                owner: page.owner(),
                canonical_url: page.canonical_url(),
                origin: page.origin(),
                site_base: page.site_base(),
                visibility: page.visibility(),
                html_sha256: page.html_sha256(),
                records: page.records(),
            })
            .collect();
        let declared_media = declared_media_of(&self.media);
        validate_declared_v1(&self.required_owners, &declared, &declared_media)?;
        for page in &self.pages {
            if u64::try_from(page.html().len()).unwrap_or(u64::MAX) > MAX_PAYLOAD_BYTES_V1 {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::Incomplete,
                    format!("page-too-large:{}", page.canonical_url()),
                ));
            }
        }
        for item in &self.media {
            if item.output_bytes() > MAX_PAYLOAD_BYTES_V1 {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::CorruptRecord,
                    item.content_key(),
                ));
            }
        }
        // The same checked aggregate the loader reconstructs, so a store that could not be reloaded is never written.
        let mut declared_bytes = u64::try_from(inventory.len()).unwrap_or(u64::MAX);
        for page in self.pages() {
            declared_bytes = declared_bytes
                .checked_add(u64::try_from(page.html().len()).unwrap_or(u64::MAX))
                .ok_or_else(too_large)?;
        }
        for item in self.media() {
            declared_bytes = declared_bytes
                .checked_add(item.output_bytes())
                .ok_or_else(too_large)?;
        }
        if declared_bytes > MAX_ARTEFACT_BYTES_V1 {
            return Err(too_large());
        }
        // The parent of the requested root is adopted once, and everything below is created **relative to a retained
        // handle**: no path join, no `create_dir_all`, no check-then-create. An existing root of any content is refused
        // by the exclusive create itself, and an unrelated file beside it is never touched.
        let name = root
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| PublicationArtefactRefusalV1::of(Kind::Io, "root-name"))?
            .to_owned();
        let parent_path = match root.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
            _ => std::path::PathBuf::from("."),
        };
        let parent = crate::source_read_native::RootHandle::adopt_bootstrap_path(&parent_path)
            .map_err(|error| {
                PublicationArtefactRefusalV1::of(Kind::Io, format!("adopt-parent:{error:?}"))
            })?;
        let parent_directory =
            crate::source_read_native::open_directory(&parent, &[]).map_err(|error| {
                PublicationArtefactRefusalV1::of(Kind::Io, format!("parent:{error:?}"))
            })?;
        let created_root = crate::source_read_native::create_directory_in(&parent_directory, &name)
            .map_err(|error| match error {
                // Occupation and an unsafe location are different facts and are reported as different refusals: a
                // taken name says nothing about the path, and a refused path says nothing about occupation.
                crate::source_read_native::NativeError::Collision => {
                    PublicationArtefactRefusalV1::of(Kind::ForeignRecord, "root-exists")
                }
                crate::source_read_native::NativeError::Unsafe => {
                    PublicationArtefactRefusalV1::of(Kind::Io, "root-unsafe")
                }
                // The parent is not private: refused before any entry was created, and named as the parent rather than
                // as a defective path.
                crate::source_read_native::NativeError::UntrustedParent => {
                    PublicationArtefactRefusalV1::of(Kind::Io, "parent-untrusted")
                }
                other => {
                    PublicationArtefactRefusalV1::of(Kind::Io, format!("create-root:{other:?}"))
                }
            })?;
        let (root_handle, _) = crate::source_read_native::adopt_held_directory(created_root)
            .map_err(|error| {
                PublicationArtefactRefusalV1::of(Kind::Io, format!("adopt-created-root:{error:?}"))
            })?;
        let held = ArtefactRootV1 { root: root_handle };
        let root_directory = held.directory(&[])?;
        let media_directory =
            crate::source_read_native::create_directory_in(&root_directory, MEDIA_DIRECTORY_V1)
                .map_err(|error| {
                    PublicationArtefactRefusalV1::of(Kind::Io, format!("media:{error:?}"))
                })?;
        for (index, page) in self.pages.iter().enumerate() {
            crate::source_read_native::create_persistent_in(
                &root_directory,
                &page_file_v1(index),
                page.html(),
            )
            .map_err(|error| {
                PublicationArtefactRefusalV1::of(Kind::Io, format!("page:{error:?}"))
            })?;
        }
        for (index, item) in self.media.iter().enumerate() {
            crate::source_read_native::create_persistent_in(
                &media_directory,
                &media_file_v1(index, item.content_key()),
                item.bytes(),
            )
            .map_err(|error| {
                PublicationArtefactRefusalV1::of(Kind::Io, format!("media:{error:?}"))
            })?;
        }
        crate::source_read_native::create_persistent_in(
            &root_directory,
            INVENTORY_FILE_V1,
            inventory.as_bytes(),
        )
        .map_err(|error| {
            PublicationArtefactRefusalV1::of(Kind::Io, format!("inventory:{error:?}"))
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
        Self::load_expecting(root, None)
    }

    /// Reloads a stored artefact, requiring the inventory digest held outside the store to match.
    ///
    /// # Errors
    ///
    /// The refusals `load` makes, plus `CorruptRecord` when the stored inventory is not the expected one.
    pub fn load_expected(
        root: &Path,
        expected: &str,
    ) -> Result<Self, PublicationArtefactRefusalV1> {
        Self::load_expecting(root, Some(expected))
    }

    fn load_expecting(
        root: &Path,
        expected_digest: Option<&str>,
    ) -> Result<Self, PublicationArtefactRefusalV1> {
        use PublicationArtefactRefusalKindV1 as Kind;
        let malformed = |detail: &str| {
            PublicationArtefactRefusalV1::of(Kind::MalformedInventory, detail.to_owned())
        };
        // The root is adopted once; every transfer below is relative to that held handle.
        let held = ArtefactRootV1::adopt(root)?;
        let text = String::from_utf8(held.read(&[INVENTORY_FILE_V1], MAX_INVENTORY_BYTES_V1)?)
            .map_err(|_| malformed("non-utf8-inventory"))?;
        // The inventory names the digest of its own bytes, so a well-formed edit is still refused.
        let Some((body, named_digest)) = text
            .rsplit_once("inventory-sha256\t")
            .map(|(body, named)| (body.to_owned(), named.trim_end().to_owned()))
        else {
            return Err(malformed("inventory-digest"));
        };
        if publication_artefact_sha256_v1(body.as_bytes()) != named_digest {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::CorruptRecord,
                INVENTORY_DIGEST_FIELD_V1,
            ));
        }
        // The trusted expectation is compared to the canonical inventory body **immediately after** the store's own
        // self-digest and **before a single record is parsed**: a store that is not the expected one is refused without
        // doing any parsing work for it, and — because this precedes the record walk — a re-digested tamper that also
        // lost a payload names the expectation rather than the missing payload.
        if expected_digest
            .is_some_and(|digest| publication_artefact_sha256_v1(body.as_bytes()) != digest)
        {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::CorruptRecord,
                "expected-inventory-digest",
            ));
        }
        // The trailing digest line must be the canonical trailer of exactly this body before the body is framed: an
        // inventory the canonical serializer would never have written is malformed as framing, not as a record.
        if !canonical_inventory_trailer_v1(&text, &body, &named_digest) {
            return Err(malformed("trailer"));
        }
        if !canonical_inventory_framing_v1(&body) {
            return Err(malformed("framing"));
        }
        struct PageMeta {
            owner: String,
            url: String,
            origin: String,
            site_base: String,
            visibility: String,
            digest: String,
            bytes: u64,
            records: Vec<ArtefactRecordV1>,
        }
        let mut candidate_digest = None;
        let mut manifest = None;
        let mut pin_library = None;
        let mut pin_catalogue = None;
        let mut required_owners: Vec<String> = Vec::new();
        let mut pages: Vec<PageMeta> = Vec::new();
        let mut media_meta: Vec<(String, String, u64, String)> = Vec::new();
        // Parsing is bounded as it happens: a store cannot buy unbounded work by declaring more than the limits allow.
        let mut record_total = 0_usize;
        let mut saw_profile = false;
        // The canonical serializer writes its sections once, in one order. A line that moves a section backwards is a
        // framing error rather than a second declaration, so the order is checked with the sections themselves.
        let mut stage = 0_u8;
        for line in body.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.first().copied() {
                Some("profile") if fields.len() == 2 => {
                    if fields[1] != PUBLICATION_ARTEFACT_PROFILE_V1 {
                        return Err(PublicationArtefactRefusalV1::of(
                            Kind::UnsupportedProfile,
                            fields[1],
                        ));
                    }
                    // The profile leads the inventory, and there is exactly one: a profile after any other section, or a
                    // second profile, is a late header rather than a later override.
                    if saw_profile {
                        return Err(malformed("duplicate-profile"));
                    }
                    if stage != 0 {
                        return Err(malformed(line));
                    }
                    saw_profile = true;
                }
                Some("candidate") if fields.len() == 2 => {
                    if stage > 1 {
                        return Err(malformed(line));
                    }
                    stage = 1;
                    if candidate_digest.replace(fields[1].to_owned()).is_some() {
                        return Err(malformed("duplicate-candidate"));
                    }
                }
                Some("manifest") if fields.len() == 2 => {
                    if stage > 2 {
                        return Err(malformed(line));
                    }
                    stage = 2;
                    if manifest.replace(fields[1].to_owned()).is_some() {
                        return Err(malformed("duplicate-manifest"));
                    }
                }
                Some("required") if fields.len() == 2 => {
                    if stage > 4 {
                        return Err(malformed(line));
                    }
                    stage = 4;
                    if required_owners.len() >= MAX_REQUIRED_OWNERS_V1 {
                        return Err(malformed("too-many-required-owners"));
                    }
                    required_owners.push(fields[1].to_owned());
                }
                Some("pin") if fields.len() == 3 => {
                    if stage > 3 {
                        return Err(malformed(line));
                    }
                    stage = 3;
                    if pin_library.replace(fields[1].to_owned()).is_some()
                        || pin_catalogue.replace(fields[2].to_owned()).is_some()
                    {
                        return Err(malformed("duplicate-pin"));
                    }
                }
                Some("page") if fields.len() == 9 => {
                    // Pages repeat, and each is followed by its own records: a page may follow the previous page's
                    // records. It may not appear before the header is complete, nor after the media section began.
                    if stage < 4 || stage == 7 {
                        return Err(malformed(line));
                    }
                    stage = 5;
                    if !is_canonical_decimal_v1(fields[1]) || !is_canonical_decimal_v1(fields[8]) {
                        return Err(malformed(line));
                    }
                    if fields[1].parse::<usize>().ok() != Some(pages.len()) {
                        return Err(malformed(line));
                    }
                    let declared: u64 = fields[8].parse().map_err(|_| malformed(line))?;
                    if pages.len() >= MAX_PAGES_V1 {
                        return Err(malformed("too-many-pages"));
                    }
                    if declared > MAX_PAYLOAD_BYTES_V1 {
                        return Err(malformed("page-too-large"));
                    }
                    pages.push(PageMeta {
                        owner: fields[2].to_owned(),
                        url: fields[3].to_owned(),
                        origin: fields[4].to_owned(),
                        site_base: fields[5].to_owned(),
                        visibility: fields[6].to_owned(),
                        digest: fields[7].to_owned(),
                        bytes: declared,
                        records: Vec::new(),
                    });
                }
                Some("record") if fields.len() == 7 => {
                    // A record belongs to the page that immediately precedes it: the canonical serializer writes each
                    // page's records directly after it, so a record naming an earlier page is a late line, and no
                    // record may follow the media section.
                    if stage < 5 || stage == 7 {
                        return Err(malformed(line));
                    }
                    stage = 6;
                    if record_total >= MAX_RECORDS_V1 {
                        return Err(malformed("too-many-records"));
                    }
                    record_total += 1;
                    if !is_canonical_decimal_v1(fields[1]) || !is_canonical_decimal_v1(fields[5]) {
                        return Err(malformed(line));
                    }
                    let index: usize = fields[1].parse().map_err(|_| malformed(line))?;
                    if Some(index) != pages.len().checked_sub(1) {
                        return Err(malformed(line));
                    }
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
                    // Media is written after the last page's records: it may repeat, but it may not precede a record.
                    if stage < 6 {
                        return Err(malformed(line));
                    }
                    stage = 7;
                    if media_meta.len() >= MAX_MEDIA_V1 {
                        return Err(malformed("too-many-media"));
                    }
                    if !is_canonical_decimal_v1(fields[3]) {
                        return Err(malformed(line));
                    }
                    let declared: u64 = fields[3].parse().map_err(|_| malformed(line))?;
                    if declared > MAX_PAYLOAD_BYTES_V1 {
                        return Err(malformed("payload-too-large"));
                    }
                    media_meta.push((
                        fields[1].to_owned(),
                        fields[2].to_owned(),
                        declared,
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
        // The declared total is summed with checked arithmetic **before** anything is transferred, so a store that
        // declares more bytes than an artefact may hold is refused without allocating or reading for it.
        let mut declared_total = u64::try_from(text.len()).unwrap_or(u64::MAX);
        for meta in &pages {
            declared_total = declared_total
                .checked_add(meta.bytes)
                .ok_or_else(|| malformed("too-large"))?;
        }
        for (_, _, declared, _) in &media_meta {
            declared_total = declared_total
                .checked_add(*declared)
                .ok_or_else(|| malformed("too-large"))?;
        }
        if declared_total > MAX_ARTEFACT_BYTES_V1 {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                "artefact-too-large",
            ));
        }
        // The persisted visibility is read back through the same closed parser the manifest uses, and the whole declared
        // inventory is then validated — required owner set, exact addressing, ordered records, payload table — **before a
        // single byte is transferred**. A store whose declared facts contradict each other therefore costs no transfer,
        // and the refusal names the declared cause instead of a payload that merely happened to be read first.
        let mut page_visibility: Vec<RepresentationVisibilityV1> = Vec::with_capacity(pages.len());
        for meta in &pages {
            page_visibility.push(
                RepresentationVisibilityV1::parse_token(&meta.visibility).map_err(|_| {
                    PublicationArtefactRefusalV1::of(
                        Kind::MalformedInventory,
                        format!("visibility:{}", meta.visibility),
                    )
                })?,
            );
        }
        let declared_pages: Vec<DeclaredPageV1<'_>> = pages
            .iter()
            .zip(page_visibility.iter())
            .map(|(meta, visibility)| DeclaredPageV1 {
                owner: &meta.owner,
                canonical_url: &meta.url,
                origin: Some(&meta.origin),
                site_base: Some(&meta.site_base),
                visibility: Some(*visibility),
                html_sha256: meta.digest.clone(),
                records: &meta.records,
            })
            .collect();
        validate_identity_v1(
            &candidate_digest,
            &manifest,
            &pin_library,
            &pin_catalogue,
            &required_owners,
        )?;
        validate_declared_v1(&required_owners, &declared_pages, &media_meta)?;
        // The exact root set is enumerated through the held root **before** any Page byte is read: an unexpected entry
        // and a missing one are both refusals, never something to work around.
        let mut expected_root: Vec<String> = Vec::with_capacity(pages.len() + 2);
        expected_root.push(INVENTORY_FILE_V1.to_owned());
        expected_root.push(MEDIA_DIRECTORY_V1.to_owned());
        for index in 0..pages.len() {
            expected_root.push(page_file_v1(index));
        }
        let root_names = held.names(&held.directory(&[])?)?;
        for name in &root_names {
            if !expected_root.contains(name) {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::ForeignRecord,
                    name.clone(),
                ));
            }
        }
        for name in &expected_root {
            if !root_names.contains(name) {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::MissingRecord,
                    name.clone(),
                ));
            }
        }
        // **Both** retained name sets are decided before any content transfer: the payload directory is enumerated here,
        // through its own retained handle, so a missing payload or an unexpected entry is refused without a single Page
        // byte having been read. The previous order discovered a bad media set only after every Page had been transferred.
        let media_directory = held.directory(&[MEDIA_DIRECTORY_V1])?;
        let mut expected_media: Vec<String> = Vec::with_capacity(media_meta.len());
        for (index, (key, _, _, _)) in media_meta.iter().enumerate() {
            expected_media.push(media_file_v1(index, key));
        }
        let media_names = held.names(&media_directory)?;
        for name in &media_names {
            if !expected_media.contains(name) {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::ForeignRecord,
                    name.clone(),
                ));
            }
        }
        for name in &expected_media {
            if !media_names.contains(name) {
                return Err(PublicationArtefactRefusalV1::of(
                    Kind::MissingRecord,
                    name.clone(),
                ));
            }
        }
        let mut page_values: Vec<ArtefactPageV1> = Vec::with_capacity(pages.len());
        for (index, meta) in pages.into_iter().enumerate() {
            let file = page_file_v1(index);
            // The declared length *is* the transfer bound, narrowed further by the global payload bound at parse time.
            let bytes = held.read(&[file.as_str()], meta.bytes.min(MAX_PAYLOAD_BYTES_V1))?;
            if u64::try_from(bytes.len()).unwrap_or(u64::MAX) != meta.bytes
                || publication_artefact_sha256_v1(&bytes) != meta.digest
            {
                return Err(PublicationArtefactRefusalV1::of(Kind::CorruptRecord, file));
            }
            // The visibility token was parsed and validated before any transfer, so nothing is re-decided here.
            let visibility = page_visibility[index];
            page_values.push(ArtefactPageV1::addressed(
                meta.owner,
                meta.url,
                meta.origin,
                meta.site_base,
                visibility,
                bytes,
                meta.records,
            ));
        }
        let mut media_values: Vec<ArtefactMediaV1> = Vec::with_capacity(media_meta.len());
        for (index, (key, mime, bytes_len, digest)) in media_meta.into_iter().enumerate() {
            let file = media_file_v1(index, &key);
            if bytes_len > MAX_PAYLOAD_BYTES_V1 {
                return Err(PublicationArtefactRefusalV1::of(Kind::CorruptRecord, file));
            }
            let bytes =
                held.read_in(&media_directory, &file, bytes_len.min(MAX_PAYLOAD_BYTES_V1))?;
            if u64::try_from(bytes.len()).unwrap_or(u64::MAX) != bytes_len
                || publication_artefact_sha256_v1(&bytes) != digest
            {
                return Err(PublicationArtefactRefusalV1::of(Kind::CorruptRecord, file));
            }
            media_values.push(ArtefactMediaV1::new(key, mime, bytes));
        }
        // A **bounded final consistency pass**, and no more than that: both retained name sets are enumerated once more
        // through their retained handles after the transfers, and must still be exactly the sets the inventory named. This
        // is not an atomic snapshot of the directory — an entry could be added between this check and the caller's next
        // read — it is a bounded second look that catches a set which changed while the bytes were being read.
        let root_after = held.names(&held.directory(&[])?)?;
        if root_after.len() != expected_root.len()
            || !expected_root.iter().all(|name| root_after.contains(name))
        {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::CorruptRecord,
                "root-names-changed",
            ));
        }
        let media_after = held.names(&media_directory)?;
        if media_after.len() != expected_media.len()
            || !expected_media.iter().all(|name| media_after.contains(name))
        {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::CorruptRecord,
                "media-names-changed",
            ));
        }
        let loaded = Self::assemble(
            candidate_digest,
            manifest,
            pin_library,
            pin_catalogue,
            &required_owners,
            page_values,
            media_values,
        )?;
        if expected_digest.is_some_and(|digest| loaded.inventory_sha256() != digest) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::CorruptRecord,
                "expected-inventory-digest",
            ));
        }
        Ok(loaded)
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

/// The file name one payload is stored under.
///
/// The name is injective: the payload's own position plus the digest of its content identity, so two different keys can
/// never collapse to one file and every byte of the name is `[a-z0-9.-]`.
#[must_use]
pub fn media_file_v1(index: usize, content_key: &str) -> String {
    let digest = publication_artefact_sha256_v1(content_key.as_bytes());
    let mut name = format!("media-{index}-");
    name.push_str(&digest[..16]);
    name.push_str(".bin");
    name
}

/// The largest inventory the reader will consider.
pub const MAX_INVENTORY_BYTES_V1: u64 = 1 << 20;

/// The largest number of required Pages one artefact may carry.
pub const MAX_PAGES_V1: usize = 1024;

/// The widest directory name this artefact can legally create, in the host's own name units.
///
/// The longest generated name is a media file at the highest permitted index: `media-` + four index digits + `-` +
/// sixteen digest characters + `.bin` = 31 ASCII characters, which is 31 UTF-8 bytes on Linux and 62 UTF-16 bytes on
/// Windows. Every page file (`page-1023.html`, 14), the inventory and the media directory are shorter. The listing budget
/// in `source_read_native::DirNameBudgetV1` is derived as `MAX_ENTRIES_V1 * MAX_GENERATED_NAME_UNITS_V1` from this
/// quantity, and this module's tests assert it against the real generated names and against a full-length listing, so
/// no directory this artefact creates can be unlistable by its own reader.
pub const MAX_GENERATED_NAME_UNITS_V1: usize = 64;

/// The largest number of stored payloads one artefact may carry.
pub const MAX_MEDIA_V1: usize = 4096;

/// The most association records one stored artefact may declare.
///
/// Bounded apart from the Page count, so a store cannot buy unbounded parsing by attaching an endlessly long
/// association list to one Page.
pub const MAX_RECORDS_V1: usize = 16 * MAX_PAGES_V1;

/// The most required owners one stored artefact may declare.
pub const MAX_REQUIRED_OWNERS_V1: usize = 4 * MAX_PAGES_V1;

/// The largest single stored payload.
pub const MAX_PAYLOAD_BYTES_V1: u64 = 64 << 20;

/// The largest aggregate artefact.
pub const MAX_ARTEFACT_BYTES_V1: u64 = 512 << 20;

/// The inventory field that names the digest of the inventory's own bytes.
pub const INVENTORY_DIGEST_FIELD_V1: &str = "inventory-sha256";

/// The artefact built directly from the accepted candidate, its checked snapshot and that snapshot's own ledger.
///
/// Every required representation the seal names is addressed through the ledger claim that owns it, resolved by the
/// production resolver, and rendered by the production renderer. A representation that finds no claim, does not resolve
/// with `200`, or does not render refuses the **whole** artefact: no unsupported required output is silently omitted.
/// The required inventory is the sealed representation owners themselves, so a caller cannot substitute a count, an
/// arbitrary string or pre-made HTML for approval.
///
/// # Errors
///
/// `Incomplete` naming the offending owner, address or the renderer's own detail, `DuplicateRecord` for two
/// representations of one owner, or the first refusal the assembly itself makes.
/// One required representation, derived before anything renders.
///
/// The inventory is a *set of addressed obligations*: the typed qualified owner the seal requires, the exact canonical
/// URL it must answer, the origin and Site base that URL is qualified by, the closed visibility the same revision
/// proved, and the canonical path the resolver will be asked for. It is built from the sealed representations and the
/// validated ledger at one revision, so it never reads an address, an owner or a visibility back out of the renderer it
/// is about to check.
struct RequiredRepresentationV1 {
    owner: solo_domain::QualifiedOwnerV1,
    canonical_url: String,
    origin: String,
    site_base: String,
    visibility: RepresentationVisibilityV1,
    request_target: String,
    claim_index: usize,
}

impl RequiredRepresentationV1 {
    /// The stable token a refusal names: the qualified owner and the exact address it must answer.
    fn token(&self) -> String {
        format!(
            "required:{}|{}",
            self.owner.canonical_text(),
            self.canonical_url
        )
    }
}

/// The complete required inventory: every sealed owner, its canonical claim, its qualified address, and nothing else.
///
/// Both directions are decided here: a sealed representation without exactly one canonical claim, and a canonical claim
/// no sealed representation requires, are both refusals. Two required representations that would answer one address are
/// refused as a duplicate, because the artefact is a set of locators and not a list of Pages.
fn required_representations_v1(
    sealed_owners: &[solo_domain::QualifiedOwnerV1],
    ledger: &crate::manifest_route_ledger::RouteClaimLedgerV1,
) -> Result<Vec<RequiredRepresentationV1>, PublicationArtefactRefusalV1> {
    use PublicationArtefactRefusalKindV1 as Kind;
    let mut required: Vec<RequiredRepresentationV1> = Vec::new();
    for owner in sealed_owners {
        let owner_text = owner.canonical_text();
        // One sealed representation is one qualified owner value: typed equality, not a re-parsed string.
        if required.iter().any(|earlier| earlier.owner == *owner) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::DuplicateRecord,
                owner_text,
            ));
        }
        // The ledger's **canonical route** claim for this exact owner is the only addressing this inventory trusts. An
        // alias or entry-path claim is not the canonical representation route, and two canonical claims for one owner are
        // ambiguous rather than a preference to break: nothing here takes the first match that happens to fit.
        let mut canonical = ledger.claims().iter().enumerate().filter(|(_, claim)| {
            claim.owner() == owner
                && claim.kind() == crate::manifest_route_ledger::RouteClaimKindV1::CanonicalRoute
        });
        let Some((claim_index, claim)) = canonical.next() else {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                format!("no-canonical-claim:{owner_text}"),
            ));
        };
        if canonical.next().is_some() {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::DuplicateRecord,
                format!("ambiguous-canonical-claim:{owner_text}"),
            ));
        }
        let origin = claim.origin().to_owned();
        let site_base = claim.base().prefix().to_owned();
        let path = claim
            .canonical_path()
            .unwrap_or_else(|| claim.exact_path())
            .to_owned();
        // The address and the request are both produced by the resolver's own encoder: one spelling for the route, so a
        // localized or otherwise escaped path cannot be compared in one form and requested in another.
        let canonical_url = crate::canonical_route_url_v1(claim.base(), &path);
        let request_target = crate::canonical_request_target_v1(&path);
        required.push(RequiredRepresentationV1 {
            owner: owner.clone(),
            canonical_url,
            origin,
            site_base,
            // The visibility is the ledger's own closed intent for this canonical claim, decided from the same
            // revision. It is never adopted from the renderer, which is what makes the comparison below independent.
            visibility: if claim.intent().is_unlisted() {
                RepresentationVisibilityV1::Unlisted
            } else {
                RepresentationVisibilityV1::Public
            },
            request_target,
            claim_index,
        });
    }
    // The reverse set: a canonical claim that no sealed representation requires is refused, exactly as a sealed
    // representation with no canonical claim already is.
    for claim in ledger.claims().iter().filter(|claim| {
        claim.kind() == crate::manifest_route_ledger::RouteClaimKindV1::CanonicalRoute
    }) {
        if !required.iter().any(|entry| entry.owner == *claim.owner()) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                format!("unclaimed-canonical:{}", claim.owner().canonical_text()),
            ));
        }
    }
    // The reverse set: a canonical claim that no sealed representation requires is refused, exactly as a sealed
    // representation with no canonical claim already is.
    for claim in ledger.claims().iter().filter(|claim| {
        claim.kind() == crate::manifest_route_ledger::RouteClaimKindV1::CanonicalRoute
    }) {
        if !required.iter().any(|entry| entry.owner == *claim.owner()) {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                format!("unclaimed-canonical:{}", claim.owner().canonical_text()),
            ));
        }
    }
    if required.is_empty() {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::Incomplete,
            "no-required",
        ));
    }
    for (position, entry) in required.iter().enumerate() {
        if required[..position]
            .iter()
            .any(|earlier| earlier.canonical_url == entry.canonical_url)
        {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::DuplicateRecord,
                entry.token(),
            ));
        }
    }
    Ok(required)
}

pub fn from_candidate(
    candidate: &crate::UnifiedCandidateV1,
    snapshot: &crate::IntegratedSiteSnapshotV1,
) -> Result<PublicationArtefactV1, PublicationArtefactRefusalV1> {
    use PublicationArtefactRefusalKindV1 as Kind;
    let resolver = crate::RequestResolverV1::new(snapshot)
        .map_err(|_| PublicationArtefactRefusalV1::of(Kind::Incomplete, "no-ledger"))?;
    let ledger = resolver.ledger();
    let seal = candidate.seal();
    // One revision, or nothing is projected: the ledger's manifest and the sealed candidate must describe the same
    // manifest, and that is decided before the first claim is read rather than discovered per Page.
    if ledger.manifest_sha256() != seal.manifest_sha256() {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::Incomplete,
            format!(
                "revision:{}:{}",
                ledger.manifest_sha256(),
                seal.manifest_sha256()
            ),
        ));
    }
    // FIRST, before a single Page renders: the complete required inventory, from the seal and the validated ledger at
    // the same revision. Every address below is derived here; the renderer is then checked against it rather than asked
    // what it produced.
    let mut sealed_owners: Vec<solo_domain::QualifiedOwnerV1> = Vec::new();
    for representation in seal.representations() {
        sealed_owners.push(representation.owner().clone());
    }
    let required = required_representations_v1(&sealed_owners, ledger)?;
    let mut pages: Vec<ArtefactPageV1> = Vec::new();
    let mut media: Vec<ArtefactMediaV1> = Vec::new();
    for entry in &required {
        let claim = &ledger.claims()[entry.claim_index];
        // The claim's own validated base supplies scheme, canonical host, effective port and prefix. Nothing here
        // parses an origin a second time and nothing assumes a scheme: the manifest's typed addressing is the only
        // authority, and the resolver's own route encoding is the only encoder.
        let resolution =
            resolver.resolve(&artefact_request_for_claim_v1(claim, &entry.request_target));
        if resolution.code() != 200 {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                format!(
                    "status:{}:{}:{}",
                    resolution.code(),
                    entry.request_target,
                    entry.canonical_url
                ),
            ));
        }
        let page = crate::project_candidate_page_v1(candidate, snapshot, ledger, &resolution)
            .map_err(|refusal| {
                PublicationArtefactRefusalV1::of(
                    Kind::Incomplete,
                    format!(
                        "render:{}:{}",
                        entry.owner.canonical_text(),
                        refusal.detail()
                    ),
                )
            })?;
        // The renderer's own owner must be the required representation: typed equality against the sealed owner, so a
        // Page can never be stored under another representation's address, base or media.
        if page.facts().owner() != &entry.owner {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                format!(
                    "owner:{}:{}",
                    entry.token(),
                    page.facts().owner().canonical_text()
                ),
            ));
        }
        // And the visibility the resolver proved must be the visibility the ledger decided. Neither value is taken from
        // the other, so a resolver that leaked a state, or a ledger that under-declared, is refused rather than
        // silently reconciled. The comparison is the one production validation extracted below, so the fixture that
        // exercises it is exercising this call and not a copy of it.
        require_rendered_visibility_v1(
            page.facts().visibility(),
            entry.visibility,
            &entry.token(),
        )?;
        let canonical_url = page.facts().canonical_url().to_owned();
        // The rendered address must be the one the inventory required. A Page that answers another URL — another
        // scheme, another port, another base, another path — is refused here and never stored under a borrowed owner.
        if canonical_url != entry.canonical_url {
            return Err(PublicationArtefactRefusalV1::of(
                Kind::Incomplete,
                format!("address:{0}:{canonical_url}", entry.token()),
            ));
        }
        let mut records: Vec<ArtefactRecordV1> = Vec::new();
        for record in page.delivery_records() {
            records.push(ArtefactRecordV1::new(
                record.content_key(),
                record.emitted_path(),
                record.mime(),
                record.output_bytes(),
                record.output_sha256(),
            ));
        }
        for item in page.media() {
            let key = item.content_key().to_owned();
            match media.iter().find(|existing| existing.content_key() == key) {
                // One shared payload per content identity, however many Pages reference it.
                Some(existing) => {
                    if existing.output_sha256() != item.output_sha256()
                        || existing.output_bytes() != item.output_bytes()
                    {
                        return Err(PublicationArtefactRefusalV1::of(Kind::CorruptRecord, key));
                    }
                }
                // One payload allocation, **the candidate's own retained projected buffer** — never a copy of it. Equal
                // content keys, equal bytes and equal digests are not allocation identity, so the retained projection
                // is asked for the buffer by content key and the buffer it hands back is the one that is stored. A
                // candidate that cannot hand back the allocation it projected, or whose buffer no longer describes the
                // digest and length the record states, is refused here rather than published under a fresh allocation.
                None => {
                    let Some(allocation) = candidate.shared_allocation(&key) else {
                        return Err(PublicationArtefactRefusalV1::of(
                            Kind::CorruptRecord,
                            format!("allocation:{key}"),
                        ));
                    };
                    if publication_artefact_sha256_v1(&allocation) != item.output_sha256()
                        || u64::try_from(allocation.len()).ok() != Some(item.output_bytes())
                    {
                        return Err(PublicationArtefactRefusalV1::of(
                            Kind::CorruptRecord,
                            format!("allocation-bytes:{key}"),
                        ));
                    }
                    media.push(ArtefactMediaV1::new(key, item.mime(), allocation));
                }
            }
        }
        pages.push(ArtefactPageV1::addressed(
            entry.owner.canonical_text(),
            canonical_url,
            entry.origin.clone(),
            entry.site_base.clone(),
            entry.visibility,
            std::sync::Arc::<[u8]>::from(page.html().as_bytes().to_vec()),
            records,
        ));
    }
    let required_owners: Vec<String> = required
        .iter()
        .map(|entry| entry.owner.canonical_text())
        .collect();
    if required.is_empty() {
        return Err(PublicationArtefactRefusalV1::of(
            Kind::Incomplete,
            "no-required",
        ));
    }
    PublicationArtefactV1::assemble(
        candidate.candidate_digest(),
        seal.manifest_sha256(),
        candidate.platform_pin().library_version(),
        candidate.platform_pin().catalogue_sha256(),
        &required_owners,
        pages,
        media,
    )
}

/// The one request a canonical claim projects through: the manifest's own typed base, asked for its addressing.
///
/// `target` is the **encoded** request target produced by the resolver's own route encoder, which is exactly the form
/// [`RequestResolverV1::resolve`] decodes at its one decoding boundary. Handing it the ledger's decoded path instead
/// would decode a second time and would not name the route the ledger recorded.
fn artefact_request_for_claim_v1(
    claim: &crate::manifest_route_ledger::RouteClaimV1,
    target: &str,
) -> crate::TrustedRequestV1 {
    let base = claim.base();
    crate::TrustedRequestV1::new(
        base.scheme(),
        base.host().text(),
        base.port(),
        crate::RequestMethodV1::Get,
        target,
        None,
        None,
    )
}

#[cfg(test)]
mod artefact_tests {
    use super::*;

    /// The visibility guard is the originating boundary for redirect and serve agreement, and it refuses rather than
    /// choosing a side. A missing decided visibility is not a claim, a disagreement is not a preference, and only the two
    /// agreed pairs answer — so neither a projection that decided nothing nor one that decided the opposite of routing
    /// can be reconciled into a delivery.
    #[test]
    fn visibility_disagreement_is_refused_at_its_own_boundary() {
        assert!(!visibility_agrees(None, false), "no decided visibility");
        assert!(!visibility_agrees(None, true), "no decided visibility");
        assert!(
            !visibility_agrees(Some("public"), true),
            "decided public, resolved unlisted"
        );
        assert!(
            !visibility_agrees(Some("unlisted"), false),
            "decided unlisted, resolved listed"
        );
        assert!(
            !visibility_agrees(Some("internal"), false),
            "an exposure this boundary never agrees with"
        );
        assert!(visibility_agrees(Some("public"), false), "the agreed pair");
        assert!(visibility_agrees(Some("unlisted"), true), "the agreed pair");
    }

    /// The assembly's own visibility validation — the function `from_candidate` now calls — held to both directions.
    ///
    /// Each value comes from its own side: the rendered one from the candidate's projected facts, the required one from
    /// the validated ledger. Only equality is accepted, and each disagreement names both tokens in a fixed order, so a
    /// refusal is diagnosable rather than merely absent.
    #[test]
    fn the_rendered_visibility_must_be_the_required_one() {
        use RepresentationVisibilityV1::{Public, Unlisted};
        assert!(require_rendered_visibility_v1(Public, Public, OWNER).is_ok());
        assert!(require_rendered_visibility_v1(Unlisted, Unlisted, OWNER).is_ok());
        let claims_discovery = require_rendered_visibility_v1(Public, Unlisted, OWNER).expect_err(
            "a Page claiming discovery where the inventory required unlisted is refused",
        );
        assert_eq!(
            claims_discovery.kind(),
            PublicationArtefactRefusalKindV1::Incomplete
        );
        assert_eq!(
            claims_discovery.detail(),
            format!("visibility:{OWNER}:unlisted:public"),
            "required before rendered"
        );
        let hides_itself = require_rendered_visibility_v1(Unlisted, Public, OWNER)
            .expect_err("a self-hidden Page where the inventory required public is refused");
        assert_eq!(
            hides_itself.kind(),
            PublicationArtefactRefusalKindV1::Incomplete,
            "the second projection mismatch is the same refusal kind, not a different one"
        );
        assert_eq!(
            hides_itself.detail(),
            format!("visibility:{OWNER}:public:unlisted"),
            "the same fixed order in the other direction"
        );
    }

    /// The response boundary's own refusals, together with their positive control, over one **real** ledger.
    ///
    /// `respond_v1` resolves the request itself, then answers from what the artefact has stored. This reuses the
    /// integrated manifest fixture from the canonical-claim case — the same real ledger, no fabricated claims — and
    /// holds the artefact's stored Page against it three ways, so each refusal is attributable to its own guard rather
    /// than to a boundary that refuses everything: the owner agrees and the Page answers, a **foreign owner** is
    /// refused, and a **missing target** is refused.
    #[test]
    fn a_configured_plain_http_site_answers_its_own_page_and_media() {
        // A Site configured on plain HTTP at a non-default port. Nothing here is TLS: the authority the artefact emits
        // and the authority a request must name are `http://plain.example:8080`, scheme and port included.
        const MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "plain", "canonical": "http://plain.example:8080",
      "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme", "facets": [
    { "id": "main", "label": "Main", "sites": [
      { "id": "plain", "label": "Plain", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/home.en-001.json" } } ] } ] } ] } ] }
}"#;
        const OWNER: &str = "level=4;entity=acme;facet=main;site=plain;page=home;locale=en-001";
        const HOME_URL: &str = "http://plain.example:8080/en-001/home";

        let source =
            crate::SiteManifestSourceV2::adopt(MANIFEST.as_bytes()).expect("the fixture parses");
        let snapshot = source.integrate().expect("the fixture integrates");
        let resolver = crate::RequestResolverV1::new(&snapshot).expect("one ledger");
        let manifest_sha256 = resolver.ledger().manifest_sha256().to_owned();
        let bytes = [7u8, 7, 7, 7];
        let key = key_for(&bytes);
        let emitted = format!("http://plain.example:8080/_solo/media/{key}");
        // A second, independently retained output: a vector document whose geometry is authored, not derived. Its key
        // carries the `.svg` extension and its MIME type says the same thing, so the bytes are addressed and typed as
        // the document they are.
        let vector = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"12\" height=\"8\" viewBox=\"0 0 12 8\"><rect width=\"12\" height=\"8\"/></svg>";
        let vector_key = key_for_extension(vector, "svg");
        let vector_url = format!("http://plain.example:8080/_solo/media/{vector_key}");
        let artefact = PublicationArtefactV1::assemble(
            DIGEST_A,
            manifest_sha256.as_str(),
            "1.0.0",
            APPROVED_CATALOGUE,
            &[OWNER.to_owned()],
            vec![ArtefactPageV1::addressed(
                OWNER,
                HOME_URL,
                expected_origin_of_url(HOME_URL),
                "",
                RepresentationVisibilityV1::Public,
                std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>plain</p>".to_vec()),
                vec![
                    record(&key, &emitted, &bytes),
                    record_typed(&vector_key, &vector_url, "image/svg+xml", vector),
                ],
            )],
            vec![
                payload(&key, &bytes),
                payload_typed(&vector_key, "image/svg+xml", vector),
            ],
        )
        .expect("a stored Page assembles");
        // From here the answer can only come from the store: the fixture is written, reloaded and verified first.
        let served = serving(&artefact, "plain-http");

        let plain = |host: &'static str, path: &str| {
            crate::TrustedRequestV1::new(
                crate::manifest_site_addressing::SiteAddressSchemeV1::Http,
                host,
                8080,
                RequestMethodV1::Get,
                path,
                None,
                None,
            )
        };

        // The representation answers at the configured plain-HTTP authority, at its own emitted address.
        let page_request = plain("plain.example", "/en-001/home");
        match respond_v1(&served, &resolver, &page_request) {
            SealedResponseV1::Page(page) => {
                assert_eq!(
                    page.url(),
                    HOME_URL,
                    "the artefact's own plain-HTTP address"
                );
                assert_eq!(page.owner(), OWNER);
            }
            other => panic!("a configured plain-HTTP Site answers its Page: {other:?}"),
        }

        // And the payload answers over the same plain-HTTP authority, in full, at its exact emitted address.
        let media_path = format!("/_solo/media/{key}");
        let SealedResponseV1::Media(reply) =
            respond_payload_v1(&served, &resolver, &plain("plain.example", &media_path))
        else {
            panic!("the retained payload answers at its exact plain-HTTP address")
        };
        assert_eq!(reply.url(), emitted, "scheme, port and path, exactly");
        assert!(reply.url().starts_with("http://"), "plain HTTP, not TLS");
        assert_eq!(reply.bytes(), bytes.as_slice());
        assert_eq!(
            reply.sha256(),
            artefact
                .payload_at_url(&emitted)
                .expect("the emitted payload is retained")
                .output_sha256(),
            "the answered digest is the retained payload's own"
        );

        // The host spelling comes from the terminated connection, so a differently cased Host is the same authority:
        // the facts the resolver validated canonicalise it once, and the answer names the emitted address unchanged.
        let SealedResponseV1::Media(cased) =
            respond_payload_v1(&served, &resolver, &plain("PLAIN.Example", &media_path))
        else {
            panic!("a differently cased plain-HTTP host names the configured authority")
        };
        assert_eq!(cased.url(), emitted);
        assert_eq!(cased.bytes(), bytes.as_slice());

        // The vector answers as the document it is: typed by the key it is addressed by, byte-exact, and digest-checked
        // against a value computed here from the authored bytes — an independent expectation, not the artefact's own
        // word for itself.
        let vector_path = format!("/_solo/media/{vector_key}");
        let SealedResponseV1::Media(svg_reply) =
            respond_payload_v1(&served, &resolver, &plain("plain.example", &vector_path))
        else {
            panic!("the retained vector answers at its exact plain-HTTP address")
        };
        assert_eq!(svg_reply.url(), vector_url);
        assert!(
            svg_reply.mime() == "image/svg+xml",
            "a `.svg` key is delivered as a vector document, got {}",
            svg_reply.mime()
        );
        assert_eq!(svg_reply.bytes(), vector.as_slice());
        assert_eq!(
            svg_reply.sha256(),
            publication_artefact_sha256_v1(vector),
            "the answered digest is the authored document's own"
        );

        // The coordinate is closed: the same host at TLS, and the same host on IPv4's default HTTP port, are different
        // authorities and are refused before any address is looked at.
        for (scheme, port) in [
            (
                crate::manifest_site_addressing::SiteAddressSchemeV1::Https,
                8080,
            ),
            (
                crate::manifest_site_addressing::SiteAddressSchemeV1::Http,
                80,
            ),
        ] {
            let request = crate::TrustedRequestV1::new(
                scheme,
                "plain.example",
                port,
                RequestMethodV1::Get,
                &media_path,
                None,
                None,
            );
            assert_eq!(
                respond_payload_v1(&served, &resolver, &request),
                SealedResponseV1::Refused {
                    status: ResolutionStatusV1::MisdirectedRequest
                },
                "a plain-HTTP Site answers only its own scheme and port"
            );
        }
    }

    #[test]
    fn the_response_boundary_refuses_a_foreign_owner_and_a_missing_target() {
        const MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org",
      "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme", "facets": [
    { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/home.en-001.json" } } ] } ] } ] } ] }
}"#;
        const HOME_URL: &str = "https://example.org/en-001/home";
        /// The manifest's own qualified owner for that representation.
        const MANIFEST_OWNER: &str =
            "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001";
        /// Another qualified owner in the same Site: a real owner, simply not this destination's.
        const FOREIGN_OWNER: &str =
            "level=4;entity=acme;facet=main;site=corporate;page=notes;locale=en-001";

        let source =
            crate::SiteManifestSourceV2::adopt(MANIFEST.as_bytes()).expect("the fixture parses");
        let snapshot = source.integrate().expect("the fixture integrates");
        let resolver = crate::RequestResolverV1::new(&snapshot).expect("one ledger");
        let manifest_sha256 = resolver.ledger().manifest_sha256().to_owned();
        let bytes = [9u8, 8, 7];
        let key = key_for(&bytes);
        let emitted = format!("https://example.org/_solo/media/{key}");
        let stored_with = |owner: &str, url: &str, visibility: RepresentationVisibilityV1| {
            PublicationArtefactV1::assemble(
                DIGEST_A,
                manifest_sha256.as_str(),
                "1.0.0",
                APPROVED_CATALOGUE,
                &[owner.to_owned()],
                vec![ArtefactPageV1::addressed(
                    owner,
                    url,
                    expected_origin_of_url(url),
                    "",
                    visibility,
                    std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
                    vec![record(&key, &emitted, &bytes)],
                )],
                vec![payload(&key, &bytes)],
            )
            .expect("a stored Page assembles")
        };
        let stored =
            |owner: &str, url: &str| stored_with(owner, url, RepresentationVisibilityV1::Public);
        let request = crate::TrustedRequestV1::get("example.org", 443, "/en-001/home");

        // Control: the same request, with the stored Page belonging to the destination's own owner, answers.
        let agreeing = stored(MANIFEST_OWNER, HOME_URL);
        match respond_v1(&serving(&agreeing, "agreeing"), &resolver, &request) {
            SealedResponseV1::Page(page) => {
                assert_eq!(page.owner(), MANIFEST_OWNER, "the destination's own owner");
                assert_eq!(page.url(), HOME_URL, "the artefact's own address");
            }
            other => panic!("the owner agrees, so the stored Page answers: {other:?}"),
        }

        // A stored Page that belongs to another owner is not this destination's Page, however deliverable it is.
        assert_eq!(
            respond_v1(
                &serving(&stored(FOREIGN_OWNER, HOME_URL), "foreign-owner"),
                &resolver,
                &request
            ),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::NotFound
            },
            "a correction or serve must not hand one owner's address to another owner's Page"
        );

        // Nothing stored at the resolved address is a missing target, not a delivery.
        let elsewhere = serving(
            &stored(FOREIGN_OWNER, "https://example.org/en-001/notes"),
            "elsewhere",
        );
        assert_eq!(
            respond_v1(&elsewhere, &resolver, &request),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::NotFound
            },
            "a resolved representation with no stored Page is a missing target"
        );

        // The **Redirect** branch is a different answer with the same question: an entry selection resolves to the
        // destination representation, so the stored Page at that destination is what a correction answers from.
        let entry = crate::TrustedRequestV1::get("example.org", 443, "/");
        let redirect_of =
            |served: &VerifiedServingArtefactV1| match respond_v1(served, &resolver, &entry) {
                SealedResponseV1::Redirect {
                    status,
                    location,
                    cache: _,
                } => Some((status, location)),
                _ => None,
            };
        assert_eq!(
            redirect_of(&serving(&stored(MANIFEST_OWNER, HOME_URL), "entry-owner")),
            Some((ResolutionStatusV1::TemporaryRedirect, HOME_URL.to_owned())),
            "the control: an entry selection to a Page of its own owner is a correction"
        );
        assert_eq!(
            redirect_of(&serving(&stored(FOREIGN_OWNER, HOME_URL), "entry-foreign")),
            None,
            "a correction must not resolve one owner's entry to another owner's Page"
        );
        assert_eq!(
            respond_v1(
                &serving(&stored(FOREIGN_OWNER, HOME_URL), "entry-foreign-direct"),
                &resolver,
                &entry
            ),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::NotFound
            },
            "the foreign-owner correction is refused, not silently served"
        );
        assert_eq!(
            redirect_of(&elsewhere),
            None,
            "a selected representation with nothing stored at its address is never a redirect"
        );
        assert_eq!(
            respond_v1(&elsewhere, &resolver, &entry),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::NotFound
            },
            "the missing redirect destination is refused, not relayed"
        );

        // Visibility is the other half of the same question, and every stored Page above was `public`. A Page that
        // declares itself undiscoverable where the ledger decided discovery is not that representation's delivery:
        assert_eq!(
            respond_v1(
                &serving(
                    &stored_with(
                        MANIFEST_OWNER,
                        HOME_URL,
                        RepresentationVisibilityV1::Unlisted
                    ),
                    "self-hidden"
                ),
                &resolver,
                &request
            ),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::NotFound
            },
            "a self-hidden Page is not the public representation the ledger decided"
        );
        // And the correction branch must not absorb it either:
        assert_eq!(
            redirect_of(&serving(
                &stored_with(
                    MANIFEST_OWNER,
                    HOME_URL,
                    RepresentationVisibilityV1::Unlisted
                ),
                "self-hidden-redirect"
            )),
            None,
            "a correction to a self-hidden Page is not a correction"
        );
        // `not a redirect` is not the whole fact: the answer is the boundary's own exact refusal. The stored Page
        // matches the resolved destination's owner **and** its address, so the owner and the missing-target guards
        // both pass and only the visibility disagreement can produce this answer — which is why the status is stated
        // here rather than inferred from the absence of a redirect.
        assert_eq!(
            respond_v1(
                &serving(
                    &stored_with(
                        MANIFEST_OWNER,
                        HOME_URL,
                        RepresentationVisibilityV1::Unlisted
                    ),
                    "self-hidden-entry"
                ),
                &resolver,
                &entry
            ),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::NotFound
            },
            "a correction to a self-hidden Page is refused as not-found, with no `Location`"
        );

        // The other direction needs a genuinely unlisted representation. Its Page must still answer — undiscoverable
        // is a discovery decision, not an absence — while a Page claiming discovery there is refused.
        const VAULT_MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org",
      "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme", "facets": [
    { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/home.en-001.json" } } ] },
          { "id": "vault", "label": "Vault", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/vault" }, "visibility": "unlisted",
              "sourceCandidates": { "json": "pages/vault.en-001.json" } } ] } ] } ] } ] }
}"#;
        const VAULT_URL: &str = "https://example.org/en-001/vault";
        const VAULT_OWNER: &str =
            "level=4;entity=acme;facet=main;site=corporate;page=vault;locale=en-001";
        let vault_source = crate::SiteManifestSourceV2::adopt(VAULT_MANIFEST.as_bytes())
            .expect("the unlisted fixture parses");
        let vault_snapshot = vault_source
            .integrate()
            .expect("the unlisted fixture integrates");
        let vault_resolver =
            crate::RequestResolverV1::new(&vault_snapshot).expect("one unlisted ledger");
        let vault_digest = vault_resolver.ledger().manifest_sha256().to_owned();
        let vault_stored = |visibility: RepresentationVisibilityV1| {
            PublicationArtefactV1::assemble(
                DIGEST_A,
                vault_digest.as_str(),
                "1.0.0",
                APPROVED_CATALOGUE,
                &[String::from(VAULT_OWNER)],
                vec![ArtefactPageV1::addressed(
                    VAULT_OWNER,
                    VAULT_URL,
                    expected_origin_of_url(VAULT_URL),
                    "",
                    visibility,
                    std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>vault</p>".to_vec()),
                    vec![record(&key, &emitted, &bytes)],
                )],
                vec![payload(&key, &bytes)],
            )
            .expect("a stored unlisted Page assembles")
        };
        let vault_request = crate::TrustedRequestV1::get("example.org", 443, "/en-001/vault");
        match respond_v1(
            &serving(
                &vault_stored(RepresentationVisibilityV1::Unlisted),
                "vault-unlisted",
            ),
            &vault_resolver,
            &vault_request,
        ) {
            SealedResponseV1::Page(page) => {
                let rendered = format!("{page:?}");
                assert!(
                    rendered.contains("discoverable: false"),
                    "an unlisted Page answers undiscoverable: {rendered}"
                );
            }
            other => panic!("the unlisted representation answers its own Page: {other:?}"),
        }
        assert_eq!(
            respond_v1(
                &serving(
                    &vault_stored(RepresentationVisibilityV1::Public),
                    "vault-public",
                ),
                &vault_resolver,
                &vault_request
            ),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::NotFound
            },
            "a Page claiming discovery where the ledger decided unlisted is refused"
        );
    }

    ///
    /// `required_representations_v1` trusts exactly one thing: the ledger's canonical route claim for the precise
    /// sealed owner. This builds that ledger through the real manifest source and integration — never a fabricated
    /// claim set — and proves both sides of the requirement: an owner the ledger claims yields exactly that owner's
    /// representation, and an owner it never claims canonically is `Incomplete`, naming the owner rather than being
    /// dropped or matched to the first route that happens to fit.
    #[test]
    fn an_owner_without_a_canonical_claim_is_incomplete_at_its_own_boundary() {
        const MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org",
      "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme", "facets": [
    { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/home.en-001.json" } } ] } ] } ] } ] }
}"#;
        let source =
            crate::SiteManifestSourceV2::adopt(MANIFEST.as_bytes()).expect("the fixture parses");
        let snapshot = source.integrate().expect("the fixture integrates");
        let resolver = crate::RequestResolverV1::new(&snapshot).expect("one ledger");
        let owner = |page: &str| {
            solo_domain::QualifiedOwnerV1::representation(
                solo_domain::EntityIdV1::parse("acme").expect("an Entity identifier"),
                solo_domain::FacetIdV1::parse("main").expect("a Facet identifier"),
                solo_domain::SiteIdV1::parse("corporate").expect("a Site identifier"),
                solo_domain::PageIdV1::parse(page).expect("a Page identifier"),
                solo_domain::LocaleKeyV1::from_already_canonical("en-001").expect("a locale key"),
            )
        };

        let claimed = owner("home");
        let required =
            required_representations_v1(std::slice::from_ref(&claimed), resolver.ledger())
                .expect("the fixture's home representation has one canonical claim");
        assert_eq!(required.len(), 1, "one sealed owner is one requirement");
        assert_eq!(required[0].owner, claimed, "the sealed owner itself");

        let unclaimed = owner("absent");
        let refusal = match required_representations_v1(
            std::slice::from_ref(&unclaimed),
            resolver.ledger(),
        ) {
            Ok(required) => panic!(
                "an owner no route claims canonically cannot be required, yet {} requirement(s) came back",
                required.len()
            ),
            Err(refusal) => refusal,
        };
        assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Incomplete);
        assert_eq!(
            refusal.detail(),
            format!("no-canonical-claim:{}", unclaimed.canonical_text())
        );
    }

    /// Two well-formed digests, so a fixture is a valid contract fact rather than a spelling the contract refuses.
    const DIGEST_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    const DIGEST_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    const OWNER: &str = "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001";

    const OWNER_B: &str = "level=4;entity=acme;facet=secondary;site=corporate-secondary;page=home-secondary;locale=en-001";

    /// The origin a fixture URL states, written out here so the expected value is independent of the module.
    ///
    /// This is a **test** expectation: production code has no such derivation, because a projected Page carries the
    /// origin its typed base held.
    fn expected_origin_of_url(url: &str) -> String {
        url.split('/').take(3).collect::<Vec<_>>().join("/")
    }

    /// One Page of one qualified owner: the same payload, its own Site and its own identity.
    fn page_for(
        owner: &str,
        url: &str,
        site_base: &str,
        key: &str,
        emitted: &str,
        bytes: &[u8],
    ) -> ArtefactPageV1 {
        ArtefactPageV1::addressed(
            owner,
            url,
            expected_origin_of_url(url),
            site_base,
            RepresentationVisibilityV1::Public,
            std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
            vec![record(key, emitted, bytes)],
        )
    }

    /// The catalogue digest this product approved, from the same authority the approved Platform binding uses.
    const APPROVED_CATALOGUE: &str = solo_application::APPROVED_PLATFORM_CATALOGUE_SHA256_V1;

    /// The exact content key of one payload: that payload's own digest, in the form the content-key authority
    /// requires. A test that writes its own bytes writes its own key, so no fixture addresses other content.
    fn key_for(bytes: &[u8]) -> String {
        format!("sha256/{}.png", publication_artefact_sha256_v1(bytes))
    }

    /// The exact content key of the artefact fixture's four-byte payload: the digest of the bytes it addresses, in the
    /// form the content-key authority requires. A valid fixture never spells a key that addresses other bytes.
    fn artefact_payload_key() -> String {
        format!(
            "sha256/{}.png",
            publication_artefact_sha256_v1(&[1, 2, 3, 4])
        )
    }

    /// The exact emitted address of that payload at one Site.
    fn artefact_payload_url() -> String {
        format!("https://example.org/_solo/media/{}", artefact_payload_key())
    }

    fn artefact() -> PublicationArtefactV1 {
        let media = vec![ArtefactMediaV1::new(
            artefact_payload_key(),
            "image/png",
            std::sync::Arc::<[u8]>::from(vec![1u8, 2, 3, 4]),
        )];
        let pages = vec![ArtefactPageV1::addressed(
            "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001",
            "https://example.org/en-001/home",
            "https://example.org",
            "",
            RepresentationVisibilityV1::Public,
            std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
            vec![ArtefactRecordV1::new(
                artefact_payload_key(),
                artefact_payload_url(),
                "image/png",
                4,
                publication_artefact_sha256_v1(&[1, 2, 3, 4]),
            )],
        )];
        PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            pages,
            media,
        )
        .expect("the fixture assembles")
    }

    /// A store root whose **parent** is private, because the store refuses a parent that group or others can write to.
    fn store_root(name: &str) -> std::path::PathBuf {
        let base =
            std::env::temp_dir().join(format!("solo-artefact-{name}-base-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir(&base).expect("the private base directory");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o700))
                .expect("a private base");
        }
        base.join("artefact")
    }

    /// The one serving authority a fixture can answer through: store the artefact, then reload it against the identity
    /// a sealing caller would hold.
    ///
    /// The third identity fact is the inventory digest the store itself wrote, which is exactly the value a caller
    /// records out of band when it seals. Nothing here is a shortcut past the boundary: the bytes are written, read
    /// back and compared before an authority exists, because an in-memory artefact cannot answer at all.
    fn serving(artefact: &PublicationArtefactV1, name: &str) -> VerifiedServingArtefactV1 {
        let root = store_root(name);
        artefact.store(&root).expect("the fixture stores");
        let identity = SealedServingIdentityV1::new(
            artefact.manifest_sha256(),
            artefact.candidate_digest(),
            artefact.inventory_sha256(),
        );
        let authority = VerifiedServingArtefactV1::verify(&root, &identity)
            .expect("the fixture reloads against its own sealed identity");
        let _ = std::fs::remove_dir_all(&root);
        authority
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
                .media_for(&artefact_payload_key())
                .expect("the stored payload")
                .bytes(),
            &[1u8, 2, 3, 4]
        );
        assert!(!reloaded.grants_serving_authority());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_duplicate_header_or_a_stale_digest_is_refused() {
        let artefact = artefact();
        let root = store_root("headers");
        artefact.store(&root).expect("store");
        let inventory = std::fs::read_to_string(root.join(INVENTORY_FILE_V1)).expect("inventory");
        let doubled = inventory.replace(
            "candidate\taaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n",
            "candidate\taaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\ncandidate\taaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n",
        );
        std::fs::write(root.join(INVENTORY_FILE_V1), &doubled).expect("rewrite");
        let refusal =
            PublicationArtefactV1::load(&root).expect_err("an edited inventory is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert_eq!(refusal.detail(), INVENTORY_DIGEST_FIELD_V1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_occupied_root_is_never_written_into() {
        let artefact = artefact();
        let root = store_root("occupied");
        std::fs::create_dir_all(&root).expect("root");
        std::fs::write(root.join("unrelated.txt"), b"owner work").expect("unrelated");
        let refusal = artefact
            .store(&root)
            .expect_err("a non-empty root is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::ForeignRecord
        );
        assert_eq!(refusal.detail(), "root-exists");
        assert_eq!(
            std::fs::read(root.join("unrelated.txt")).expect("unrelated survives"),
            b"owner work"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_corrupt_payload_is_refused() {
        let artefact = artefact();
        let root = store_root("corrupt");
        artefact.store(&root).expect("store");
        let file = root
            .join(MEDIA_DIRECTORY_V1)
            .join(media_file_v1(0, &artefact_payload_key()));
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
            .join(media_file_v1(0, &artefact_payload_key()));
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
        let body = inventory
            .rsplit_once("inventory-sha256\t")
            .map(|(body, _)| body.to_owned())
            .expect("digest field");
        let tampered = body.replace(
            PUBLICATION_ARTEFACT_PROFILE_V1,
            "solo.publication-artefact.v0",
        );
        // A correctly re-signed inventory still refuses a profile this build does not read.
        let resigned = format!(
            "{tampered}inventory-sha256\t{}\n",
            publication_artefact_sha256_v1(tampered.as_bytes())
        );
        std::fs::write(root.join(INVENTORY_FILE_V1), resigned).expect("tamper");
        let refusal =
            PublicationArtefactV1::load(&root).expect_err("an unknown profile is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::UnsupportedProfile
        );
        let _ = std::fs::remove_dir_all(&root);

        // Graphic approval alone is not a published Page: a required Page that did not render refuses the artefact.
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[
                String::from(OWNER),
                String::from(
                    "level=4;entity=acme;facet=main;site=corporate;page=about;locale=en-001",
                ),
            ],
            artefact.pages().to_vec(),
            artefact.media().to_vec(),
        )
        .expect_err("a missing required identity is refused");
        assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Incomplete);

        // The inventory is an exact set, not a count: a rendered Page nobody required is refused too.
        let extra = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[],
            artefact.pages().to_vec(),
            artefact.media().to_vec(),
        )
        .expect_err("an unrequired rendered Page is refused");
        assert_eq!(
            extra.kind(),
            PublicationArtefactRefusalKindV1::ForeignRecord,
            "expected {extra:?}"
        );
        assert_eq!(extra.detail(), OWNER);

        // A payload nobody delivers is not part of the publication.
        let orphan = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            artefact.pages().to_vec(),
            vec![ArtefactMediaV1::new(
                "sha256/bbb.png",
                "image/png",
                std::sync::Arc::<[u8]>::from(vec![9u8]),
            )],
        )
        .expect_err("an orphan payload is refused");
        assert_eq!(orphan.kind(), PublicationArtefactRefusalKindV1::Incomplete);
        // The Page still names its own payload, so the missing payload is the first refusal named.
        assert_eq!(orphan.detail(), KEY_A);
    }
    /// The content key of the artefact fixture payload, spelled once so every reference names the same identity.
    const KEY_A: &str =
        "sha256/9f64a747e1b97f131fabb6b447296c9b6f0201e79fb3c5356e6c77e89b6a806a.png";
    const KEY_B: &str =
        "sha256/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.png";

    fn payload(key: &str, bytes: &[u8]) -> ArtefactMediaV1 {
        ArtefactMediaV1::new(
            key,
            "image/png",
            std::sync::Arc::<[u8]>::from(bytes.to_vec()),
        )
    }

    fn record(key: &str, emitted: &str, bytes: &[u8]) -> ArtefactRecordV1 {
        ArtefactRecordV1::new(
            key,
            emitted,
            "image/png",
            bytes.len() as u64,
            publication_artefact_sha256_v1(bytes),
        )
    }

    /// A content key in the exact form the content-key authority requires for one MIME extension.
    ///
    /// The extension is part of the key, so the key and the MIME type are two spellings of one fact: a `.png` key cannot
    /// address a vector document, and an artefact that said so would be delivering SVG bytes labelled `image/png`.
    fn key_for_extension(bytes: &[u8], extension: &str) -> String {
        format!(
            "sha256/{}.{extension}",
            publication_artefact_sha256_v1(bytes)
        )
    }

    /// One retained output, named and typed by the same key.
    fn payload_typed(key: &str, mime: &str, bytes: &[u8]) -> ArtefactMediaV1 {
        ArtefactMediaV1::new(key, mime, std::sync::Arc::<[u8]>::from(bytes.to_vec()))
    }

    /// One delivered payload record, whose MIME type agrees with the extension of its own key.
    fn record_typed(key: &str, emitted: &str, mime: &str, bytes: &[u8]) -> ArtefactRecordV1 {
        ArtefactRecordV1::new(
            key,
            emitted,
            mime,
            bytes.len() as u64,
            publication_artefact_sha256_v1(bytes),
        )
    }

    fn page_at(
        url: &str,
        site_base: &str,
        key: &str,
        emitted: &str,
        bytes: &[u8],
    ) -> ArtefactPageV1 {
        ArtefactPageV1::addressed(
            OWNER,
            url,
            expected_origin_of_url(url),
            site_base,
            RepresentationVisibilityV1::Public,
            std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
            vec![record(key, emitted, bytes)],
        )
    }

    fn assemble_one(
        url: &str,
        site_base: &str,
        key: &str,
        emitted: &str,
        bytes: &[u8],
    ) -> Result<PublicationArtefactV1, PublicationArtefactRefusalV1> {
        PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![page_at(url, site_base, key, emitted, bytes)],
            vec![payload(key, bytes)],
        )
    }

    /// The control: only the derived address is accepted, and the URL lookup answers from it exactly.
    #[test]
    fn the_derived_media_address_is_the_only_one_accepted() {
        let bytes = [1u8, 2, 3, 4];
        let good = format!("https://example.org/_solo/media/{KEY_A}");
        let artefact = assemble_one("https://example.org/en-001/home", "", KEY_A, &good, &bytes)
            .expect("the derived address assembles");
        assert_eq!(artefact.emitted_urls(KEY_A), vec![good.as_str()]);
        assert_eq!(
            artefact
                .payload_at_url(&good)
                .expect("the exact URL resolves")
                .bytes(),
            &bytes
        );
        assert!(
            artefact
                .payload_at_url("https://example.org/other/media/sha256/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.png")
                .is_none(),
            "a foreign path resolves to nothing"
        );
    }

    /// One record in another reserved namespace is refused although its key and bytes are exactly right.
    #[test]
    fn a_record_in_another_reserved_namespace_is_refused() {
        let bytes = [1u8, 2, 3];
        let key = key_for(&bytes);
        let wrong = format!("https://example.org/other/media/{key}");
        let refusal = assemble_one("https://example.org/en-001/home", "", &key, &wrong, &bytes)
            .expect_err("another namespace is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert_eq!(refusal.detail(), wrong);
    }

    /// A non-root Site publishes under its own base: an address one base too high is refused.
    #[test]
    fn a_wrong_base_and_a_lookalike_origin_are_refused() {
        let bytes = [7u8, 7];
        let key = key_for(&bytes);
        let wrong_base = format!("https://secondary.example.org/_solo/media/{key}");
        let refusal = assemble_one(
            "https://secondary.example.org/s/en-001/home",
            "/s",
            &key,
            &wrong_base,
            &bytes,
        )
        .expect_err("a wrong base is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );

        let at_base = format!("https://secondary.example.org/s/_solo/media/{key}");
        assemble_one(
            "https://secondary.example.org/s/en-001/home",
            "/s",
            &key,
            &at_base,
            &bytes,
        )
        .expect("the exact base still assembles");

        let lookalike = format!("https://example.org.attacker.test/_solo/media/{key}");
        let refusal = assemble_one(
            "https://example.org/en-001/home",
            "",
            &key,
            &lookalike,
            &bytes,
        )
        .expect_err("a lookalike origin is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
    }

    /// A record whose path ends in another key is refused even when that key is itself delivered.
    #[test]
    fn a_record_with_the_wrong_key_suffix_is_refused() {
        let bytes = [4u8, 4];
        let wrong = format!("https://example.org/_solo/media/{KEY_B}");
        let refusal = assemble_one("https://example.org/en-001/home", "", KEY_A, &wrong, &bytes)
            .expect_err("a wrong suffix is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
    }

    /// Two records sharing one consistently wrong tail are refused: the expectation is derived, not learned.
    #[test]
    fn a_consistently_wrong_tail_is_still_refused() {
        let bytes = [9u8, 9];
        let wrong_a = format!("https://example.org/wrong/_solo/media/{KEY_A}");
        let wrong_b = format!("https://example.org/wrong/_solo/media/{KEY_B}");
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![ArtefactPageV1::addressed(
                OWNER,
                "https://example.org/en-001/home",
                "https://example.org",
                "",
                RepresentationVisibilityV1::Public,
                std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
                vec![
                    record(KEY_A, &wrong_a, &bytes),
                    record(KEY_B, &wrong_b, &bytes),
                ],
            )],
            vec![payload(KEY_A, &bytes), payload(KEY_B, &bytes)],
        )
        .expect_err("a consistently wrong tail is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
    }

    /// Two Pages claiming one qualified owner are refused even when their canonical URLs differ.
    #[test]
    fn a_duplicate_qualified_owner_is_refused_even_with_distinct_urls() {
        let bytes = [8u8, 8];
        let url = format!("https://example.org/_solo/media/{KEY_A}");
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![
                page_at("https://example.org/en-001/home", "", KEY_A, &url, &bytes),
                page_at("https://example.org/en-002/home", "", KEY_A, &url, &bytes),
            ],
            vec![payload(KEY_A, &bytes)],
        )
        .expect_err("one owner is one representation");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::DuplicateRecord
        );
        assert_eq!(refusal.detail(), OWNER);
    }

    /// One shared payload served by two Sites is retained at both exact URLs, and neither is a fallback.
    #[test]
    fn a_shared_payload_resolves_at_every_exact_url_it_is_emitted_at() {
        let bytes = [5u8, 5, 5];
        let key = key_for(&bytes);
        let root_url = format!("https://example.org/_solo/media/{key}");
        let base_url = format!("https://secondary.example.org/s/_solo/media/{key}");
        let artefact = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER), String::from(OWNER_B)],
            vec![
                page_at(
                    "https://example.org/en-001/home",
                    "",
                    &key,
                    &root_url,
                    &bytes,
                ),
                page_for(
                    OWNER_B,
                    "https://secondary.example.org/s/en-001/home-secondary",
                    "/s",
                    &key,
                    &base_url,
                    &bytes,
                ),
            ],
            vec![payload(&key, &bytes)],
        )
        .expect("one payload, two Sites");
        assert_eq!(
            artefact.emitted_urls(&key),
            vec![root_url.as_str(), base_url.as_str()],
            "both exact URLs are retained, in Page order"
        );
        for url in [&root_url, &base_url] {
            assert_eq!(
                artefact.payload_at_url(url).expect("resolves").bytes(),
                &bytes
            );
        }
        assert!(
            artefact
                .payload_at_url("https://example.org/s/_solo/media/sha256/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.png")
                .is_none(),
            "the base of the other Site is not this Site's address"
        );
    }
    /// A payload longer than its declared length is refused: the bound is applied to the transfer, and the declared
    /// length is then compared to what was actually transferred.
    #[test]
    fn a_payload_longer_than_its_declared_length_is_refused() {
        let artefact = artefact();
        let root = store_root("oversize");
        artefact.store(&root).expect("store");
        let file = root.join(MEDIA_DIRECTORY_V1).join(media_file_v1(0, KEY_A));
        let mut bigger = std::fs::read(&file).expect("payload");
        bigger.extend_from_slice(b"extra");
        std::fs::write(&file, &bigger).expect("grow");
        let refusal = PublicationArtefactV1::load(&root).expect_err("a longer payload is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A payload that is a link is refused by the held root before any byte is transferred through it.
    #[cfg(unix)]
    #[test]
    fn a_linked_payload_is_refused_by_the_held_root() {
        let artefact = artefact();
        let root = store_root("linked");
        artefact.store(&root).expect("store");
        let file = root.join(MEDIA_DIRECTORY_V1).join(media_file_v1(0, KEY_A));
        // The target lives outside the artefact root, so the only defect inside the store is the link itself.
        let field = store_root("linked-outside");
        std::fs::create_dir_all(&field).expect("field");
        let outside = field.join("outside.bin");
        std::fs::write(&outside, [1u8, 2, 3, 4]).expect("outside");
        std::fs::remove_file(&file).expect("remove the payload");
        std::os::unix::fs::symlink(&outside, &file).expect("link the payload");
        let refusal = PublicationArtefactV1::load(&root).expect_err("a link is refused");
        assert!(
            matches!(
                refusal.kind(),
                PublicationArtefactRefusalKindV1::MissingRecord
                    | PublicationArtefactRefusalKindV1::CorruptRecord
            ),
            "a link is never a regular single-link file: {refusal}"
        );
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&field);
    }

    /// Storing again over an existing artefact is refused: every file is created exclusively, never overwritten.
    #[test]
    fn a_second_store_into_the_same_root_is_refused() {
        let artefact = artefact();
        let root = store_root("exclusive");
        artefact.store(&root).expect("first store");
        let refusal = artefact
            .store(&root)
            .expect_err("the same root is not written twice");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::ForeignRecord
        );
        let _ = std::fs::remove_dir_all(&root);
    }
    /// The artefact contract reads an ordinary file through the held handle, with no reflink capability required.
    #[test]
    fn an_ordinary_file_is_read_through_the_held_root() {
        let root = store_root("plain-transfer");
        std::fs::create_dir_all(&root).expect("root");
        std::fs::write(root.join("leaf.bin"), b"plain bytes").expect("leaf");
        let held = ArtefactRootV1::adopt(&root).expect("adopt the artefact root");
        assert_eq!(
            held.read(&["leaf.bin"], 64)
                .expect("the bounded handle transfer reads it"),
            b"plain bytes".to_vec()
        );
        let refusal = held
            .read(&["leaf.bin"], 4)
            .expect_err("the bound is applied");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert!(
            refusal.detail().starts_with("facts:leaf.bin"),
            "the refusing stage is named: {refusal}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
    /// Writes an inventory whose trailing digest is correct, so only the bound under test can refuse it.
    fn write_bounded_inventory(root: &std::path::Path, body: &str) {
        let mut text = body.to_owned();
        let digest = publication_artefact_sha256_v1(text.as_bytes());
        text.push_str(&format!("{INVENTORY_DIGEST_FIELD_V1}\t{digest}\n"));
        std::fs::write(root.join(INVENTORY_FILE_V1), text).expect("inventory");
    }

    /// An empty but shaped root: the refusals these cases prove must arrive before any payload is looked for.
    fn bounded_fixture(name: &str) -> std::path::PathBuf {
        let root = store_root(name);
        std::fs::create_dir_all(root.join(MEDIA_DIRECTORY_V1)).expect("media");
        std::fs::write(root.join(page_file_v1(0)), b"<html></html>").expect("page");
        root
    }

    #[test]
    fn a_declared_count_beyond_the_bound_is_refused_before_any_transfer() {
        let root = bounded_fixture("r78-count");
        let mut body = format!(
            "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\ncandidate\taaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nmanifest\tbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\npin\t1.0.0\taaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n"
        );
        for index in 0..=MAX_REQUIRED_OWNERS_V1 {
            body.push_str(&format!("required\towner-{index}\n"));
        }
        write_bounded_inventory(&root, &body);
        let refusal = PublicationArtefactV1::load(&root).expect_err("the count bound refuses it");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert!(
            refusal.detail().contains("too-many-required-owners"),
            "{refusal}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_declared_total_beyond_the_bound_is_refused_before_any_payload_is_transferred() {
        let mut body = format!(
            "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\ncandidate\taaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nmanifest\tbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\npin\t1.0.0\t{APPROVED_CATALOGUE}\nrequired\t{OWNER}\npage\t0\t{OWNER}\thttps://example.org/en-001/home\thttps://example.org\t/en-001\tpublic\tbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\t16\nrecord\t0\tsha256/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.png\t/en-001/media/a.png\timage/png\t9\tbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n"
        );
        let mut total = 0_u64;
        let mut index = 0_usize;
        while total <= MAX_ARTEFACT_BYTES_V1 {
            body.push_str(&format!(
                "media\tkey-{index}\timage/png\t{MAX_PAYLOAD_BYTES_V1}\t0\n"
            ));
            total += MAX_PAYLOAD_BYTES_V1;
            index += 1;
        }
        // Nine declarations of the largest permitted payload already exceed the artefact bound, and none of those files
        // exists: a transfer would be refused as missing, so the aggregate refusal has to arrive first.
        let root = bounded_fixture("r78-total");
        write_bounded_inventory(&root, &body);
        let refusal =
            PublicationArtefactV1::load(&root).expect_err("the aggregate bound refuses it");
        assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Incomplete);
        assert_eq!(refusal.detail(), "artefact-too-large");
        let _ = std::fs::remove_dir_all(&root);
    }
    /// The minimal native proof: one retained directory handle lists exactly the names it holds.
    #[test]
    fn a_held_directory_enumerates_its_own_names() {
        let root = store_root("r79-enumerate");
        std::fs::create_dir_all(root.join(MEDIA_DIRECTORY_V1)).expect("media");
        std::fs::write(root.join("leaf.bin"), b"x").expect("leaf");
        std::fs::write(root.join(MEDIA_DIRECTORY_V1).join("payload.bin"), b"y").expect("payload");
        let held = ArtefactRootV1::adopt(&root).expect("adopt the artefact root");
        let mut root_names = held
            .names(&held.directory(&[]).expect("root directory"))
            .expect("enumerate the root");
        root_names.sort();
        assert_eq!(root_names, vec!["leaf.bin", MEDIA_DIRECTORY_V1]);
        let mut media_names = held
            .names(
                &held
                    .directory(&[MEDIA_DIRECTORY_V1])
                    .expect("media directory"),
            )
            .expect("enumerate the media directory");
        media_names.sort();
        assert_eq!(media_names, vec!["payload.bin"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_unexpected_entry_beside_the_artefact_is_refused_by_the_held_root() {
        let root = store_root("r79-extra");
        artefact().store(&root).expect("store");
        std::fs::write(root.join("stray.txt"), b"x").expect("stray");
        let refusal = PublicationArtefactV1::load(&root).expect_err("the extra entry is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::ForeignRecord
        );
        assert_eq!(refusal.detail(), "stray.txt");
        std::fs::remove_file(root.join("stray.txt")).expect("remove the stray entry");
        std::fs::write(root.join(MEDIA_DIRECTORY_V1).join("extra.bin"), b"x")
            .expect("extra payload");
        let refusal = PublicationArtefactV1::load(&root).expect_err("the extra payload is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::ForeignRecord
        );
        assert_eq!(refusal.detail(), "extra.bin");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_media_directory_is_refused_by_the_held_root() {
        let root = store_root("r79-no-media");
        artefact().store(&root).expect("store");
        std::fs::remove_dir_all(root.join(MEDIA_DIRECTORY_V1)).expect("remove media");
        let refusal = PublicationArtefactV1::load(&root).expect_err("the missing set is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MissingRecord
        );
        assert_eq!(refusal.detail(), MEDIA_DIRECTORY_V1);
        let _ = std::fs::remove_dir_all(&root);
    }
    /// The synthetic record parser: every malformed shape the host must never produce is refused, and a well-formed
    /// chain still yields its names in order. This is pure parsing, so it executes identically on both hosts.
    #[test]
    fn the_directory_parser_refuses_malformed_records() {
        use crate::source_read_native::{DirRecordLayoutV1, parse_dir_records};
        let layout = DirRecordLayoutV1::pinned_v1();
        let record = |next: u32, name: &[u8]| {
            let mut bytes = vec![0_u8; layout.name_at];
            bytes[layout.next_at..layout.next_at + 4].copy_from_slice(&next.to_le_bytes());
            let len = u32::try_from(name.len()).expect("name length");
            bytes[layout.name_length_at..layout.name_length_at + 4]
                .copy_from_slice(&len.to_le_bytes());
            bytes.extend_from_slice(name);
            bytes
        };
        let utf16 = |text: &str| {
            text.encode_utf16()
                .flat_map(|unit| unit.to_le_bytes())
                .collect::<Vec<u8>>()
        };
        let mut names: Vec<String> = Vec::new();
        // A header cut short of the fixed fields.
        let short_header = vec![0_u8; layout.name_length_at];
        assert!(
            parse_dir_records(
                &short_header,
                layout,
                &mut names,
                &mut crate::source_read_native::DirNameBudgetV1::default()
            )
            .is_err()
        );
        // A name the buffer does not hold.
        let mut clipped = record(0, &utf16("abc"));
        clipped.truncate(clipped.len() - 1);
        assert!(
            parse_dir_records(
                &clipped,
                layout,
                &mut names,
                &mut crate::source_read_native::DirNameBudgetV1::default()
            )
            .is_err()
        );
        // An odd name length is not UTF-16 at all.
        assert!(
            parse_dir_records(
                &record(0, &[0x61, 0x00, 0x62]),
                layout,
                &mut names,
                &mut crate::source_read_native::DirNameBudgetV1::default()
            )
            .is_err()
        );
        // An unpaired surrogate is refused, never replaced.
        assert!(
            parse_dir_records(
                &record(0, &[0x00, 0xd8]),
                layout,
                &mut names,
                &mut crate::source_read_native::DirNameBudgetV1::default()
            )
            .is_err()
        );
        // A next offset that does not reach past its own record would overlap the next one.
        assert!(
            parse_dir_records(
                &record(8, &utf16("abc")),
                layout,
                &mut names,
                &mut crate::source_read_native::DirNameBudgetV1::default()
            )
            .is_err()
        );
        assert!(names.is_empty(), "a refusal appends nothing: {names:?}");
        // A well-formed chain yields its names in order. The host pads each record to the next 8-byte boundary and puts
        // that padded length in `NextEntryOffset`, so the fixture pads identically — including the head record, whose
        // padding is the very gap the next offset has to cross.
        let mut head = record(0, &utf16("alpha"));
        head.resize(head.len().next_multiple_of(8), 0);
        let advance = u32::try_from(head.len()).expect("advance");
        let mut chain = record(advance, &utf16("alpha"));
        chain.resize(chain.len().next_multiple_of(8), 0);
        chain.extend_from_slice(&record(0, &utf16("beta")));
        parse_dir_records(
            &chain,
            layout,
            &mut names,
            &mut crate::source_read_native::DirNameBudgetV1::default(),
        )
        .expect("a well-formed chain parses");
        assert_eq!(names, vec!["alpha".to_owned(), "beta".to_owned()]);
        // A name that repeats is refused rather than silently collapsed.
        let mut repeated = record(advance, &utf16("alpha"));
        repeated.resize(repeated.len().next_multiple_of(8), 0);
        repeated.extend_from_slice(&record(0, &utf16("alpha")));
        let mut fresh: Vec<String> = Vec::new();
        assert!(
            parse_dir_records(
                &repeated,
                layout,
                &mut fresh,
                &mut crate::source_read_native::DirNameBudgetV1::default()
            )
            .is_err()
        );
        // One record past the entry bound is refused before it is appended.
        let mut many = Vec::new();
        let step = u32::try_from((layout.name_at + 10).next_multiple_of(8)).expect("step");
        for index in 0..4097_u32 {
            let next = if index == 4096 { 0 } else { step };
            let mut one = record(next, &utf16(&format!("n{index:04}")));
            one.resize(one.len().next_multiple_of(8), 0);
            many.extend_from_slice(&one);
        }
        let mut bounded: Vec<String> = Vec::new();
        let refused = parse_dir_records(
            &many,
            layout,
            &mut bounded,
            &mut crate::source_read_native::DirNameBudgetV1::default(),
        );
        assert!(refused.is_err(), "the entry bound must be reached");
        assert_eq!(
            bounded.len(),
            4096,
            "the listing stops exactly at the bound"
        );
    }

    /// A payload transfer follows the directory handle it was given, not the root, not a path and not a name.
    ///
    /// A second directory under the same retained root receives a payload of the same name with different bytes. The
    /// enumerated handle must still read the original bytes and must not see a name only the rival holds, and the rival
    /// handle must read its own bytes — so the assertion discriminates between the two objects rather than passing by
    /// doing nothing. Both halves execute on both hosts; a rename swap is deliberately not used, because a host may deny
    /// renaming a directory it holds open and a denied rename must never stand in for a proof.
    #[test]
    fn a_payload_transfer_reads_through_the_retained_media_handle() {
        use crate::source_read_native::{create_directory_in, create_persistent_in};
        let artefact = artefact();
        let root = store_root("r81-retained");
        artefact.store(&root).expect("store");
        let name = media_file_v1(0, KEY_A);
        let original = std::fs::read(root.join(MEDIA_DIRECTORY_V1).join(&name)).expect("payload");
        let held = ArtefactRootV1::adopt(&root).expect("adopt the artefact root");
        let root_directory = held.directory(&[]).expect("root handle");
        let media_directory = held.directory(&[MEDIA_DIRECTORY_V1]).expect("media handle");
        let listed = held
            .names(&media_directory)
            .expect("the retained media handle enumerates");
        assert!(
            listed.iter().any(|entry| entry == &name),
            "the enumeration must see the payload before the rival exists: {listed:?}"
        );
        // The rival lives under the same retained root and holds the same payload name with different bytes.
        let rival = create_directory_in(&root_directory, "rival-media").expect("rival directory");
        create_persistent_in(&rival, &name, b"replacement bytes").expect("rival payload");
        create_persistent_in(&rival, "only-in-rival.bin", b"x").expect("rival-only payload");
        let bound = u64::try_from(original.len()).expect("bound") + 1;
        let bytes = held
            .read_in(&media_directory, &name, bound)
            .expect("the retained handle reads its own directory");
        assert_eq!(bytes, original, "the rival must never be transferred");
        let rival_bytes = held
            .read_in(&rival, &name, 32)
            .expect("the rival handle reads its own directory");
        assert_ne!(
            rival_bytes, original,
            "the two handles must name different bytes for this case to discriminate"
        );
        let refusal = held
            .read_in(&media_directory, "only-in-rival.bin", 8)
            .expect_err("a rival-only name is not visible through the enumerated handle");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MissingRecord
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A Page that states no addressing is refused: there is no URL-derived origin fallback to reach for.
    #[test]
    fn an_unaddressed_page_is_refused_by_assembly() {
        let bytes = [3u8, 3];
        let emitted = format!("https://example.org/_solo/media/{KEY_A}");
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![ArtefactPageV1::unaddressed(
                OWNER,
                "https://example.org/en-001/home",
                std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
                vec![record(KEY_A, &emitted, &bytes)],
            )],
            vec![payload(KEY_A, &bytes)],
        )
        .expect_err("a Page that states no addressing is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert!(
            refusal.detail().starts_with("unaddressed:"),
            "the refusal names the unbound address: {refusal}"
        );
    }

    /// A lookalike authority, and a base that is only a string neighbour, are both refused.
    ///
    /// Both cases pass a `starts_with` test on the carried origin and a shape test on the base, which is exactly why the
    /// persisted pair is re-canonicalised and compared exactly instead.
    #[test]
    fn a_lookalike_authority_and_a_neighbouring_base_are_refused() {
        let bytes = [6u8, 6];
        let emitted = format!("https://example.org/_solo/media/{KEY_A}");
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![ArtefactPageV1::addressed(
                OWNER,
                "https://example.org.attacker.test/en-001/home",
                "https://example.org",
                "",
                RepresentationVisibilityV1::Public,
                std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
                vec![record(KEY_A, &emitted, &bytes)],
            )],
            vec![payload(KEY_A, &bytes)],
        )
        .expect_err("a canonical URL under a longer authority is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert!(
            refusal.detail().starts_with("origin-boundary:"),
            "the refusal names the authority boundary: {refusal}"
        );

        let at_neighbour = format!("https://example.org/s/_solo/media/{KEY_A}");
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![ArtefactPageV1::addressed(
                OWNER,
                "https://example.org/secondary/en-001/home",
                "https://example.org",
                "/s",
                RepresentationVisibilityV1::Public,
                std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
                vec![record(KEY_A, &at_neighbour, &bytes)],
            )],
            vec![payload(KEY_A, &bytes)],
        )
        .expect_err("a canonical URL outside its own base is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert!(
            refusal.detail().starts_with("site-base-coordinate:"),
            "the refusal names the base coordinate: {refusal}"
        );
    }

    /// An origin that spells the scheme's default port is not the normalised origin, so it is refused.
    #[test]
    fn an_explicitly_rendered_default_port_is_not_the_normalised_origin() {
        let bytes = [5u8];
        let emitted = format!("https://example.org/_solo/media/{KEY_A}");
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![ArtefactPageV1::addressed(
                OWNER,
                "https://example.org:443/en-001/home",
                "https://example.org:443",
                "",
                RepresentationVisibilityV1::Public,
                std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
                vec![record(KEY_A, &emitted, &bytes)],
            )],
            vec![payload(KEY_A, &bytes)],
        )
        .expect_err("a non-canonical origin spelling is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert_eq!(
            refusal.detail(),
            "origin:https://example.org:443:https://example.org",
            "the persisted spelling and the canonical one are both named"
        );
    }

    /// The persisted visibility is read back through the closed token parser, never defaulted or case-folded.
    #[test]
    fn a_persisted_visibility_outside_the_closed_set_is_refused() {
        let artefact = artefact();
        let root = store_root("r86-visibility");
        artefact.store(&root).expect("store");
        let inventory = std::fs::read_to_string(root.join(INVENTORY_FILE_V1)).expect("inventory");
        let (body, _) = inventory
            .rsplit_once("inventory-sha256\t")
            .expect("digest field");
        let mut rewritten = String::new();
        for line in body.lines() {
            if line.starts_with("page\t") {
                let mut fields: Vec<&str> = line.split('\t').collect();
                fields[6] = "Internal";
                rewritten.push_str(&fields.join("\t"));
            } else {
                rewritten.push_str(line);
            }
            rewritten.push('\n');
        }
        write_bounded_inventory(&root, &rewritten);
        let refusal =
            PublicationArtefactV1::load(&root).expect_err("an unknown visibility is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert_eq!(refusal.detail(), "visibility:Internal");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The previous profile is refused outright, and the refusal names it: nothing is migrated or guessed.
    #[test]
    fn an_older_artefact_profile_is_refused() {
        let artefact = artefact();
        let root = store_root("r86-profile-v3");
        artefact.store(&root).expect("store");
        let inventory = std::fs::read_to_string(root.join(INVENTORY_FILE_V1)).expect("inventory");
        let (body, _) = inventory
            .rsplit_once("inventory-sha256\t")
            .expect("digest field");
        let older = body.replace(
            PUBLICATION_ARTEFACT_PROFILE_V1,
            "solo.publication-artefact.v3",
        );
        write_bounded_inventory(&root, &older);
        let refusal =
            PublicationArtefactV1::load(&root).expect_err("v3 is not this build's profile");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::UnsupportedProfile
        );
        assert_eq!(refusal.detail(), "solo.publication-artefact.v3");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The externally held expectation is decided before any record is parsed, so it wins over a missing payload.
    #[test]
    fn the_trusted_expectation_precedes_a_missing_payload() {
        let artefact = artefact();
        let expected = artefact.inventory_sha256();
        let root = store_root("r86-precedence");
        artefact.store(&root).expect("store");
        let inventory = std::fs::read_to_string(root.join(INVENTORY_FILE_V1)).expect("inventory");
        let (body, _) = inventory
            .rsplit_once("inventory-sha256\t")
            .expect("digest field");
        // A self-consistent edit: the store's own trailing digest is recomputed over the edited body.
        // The edit stays inside the identity contract: a different, still well-formed digest in a payload field, so the
        // store remains a store the loader could accept if the payload it names were there.
        let edited = body.replace(DIGEST_B, &"c".repeat(64));
        write_bounded_inventory(&root, &edited);
        std::fs::remove_file(root.join(MEDIA_DIRECTORY_V1).join(media_file_v1(0, KEY_A)))
            .expect("remove the payload");
        let refusal = PublicationArtefactV1::load_expected(&root, &expected)
            .expect_err("a store that is not the expected one is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert_eq!(refusal.detail(), "expected-inventory-digest");
        // The same store judged without an external expectation is refused for its payload, so the two causes are
        // distinguishable rather than one masking the other.
        let without = PublicationArtefactV1::load(&root).expect_err("the payload is missing");
        assert_eq!(
            without.kind(),
            PublicationArtefactRefusalKindV1::MissingRecord
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A second profile line is malformed even when the trust anchor matches the tampered body exactly.
    #[test]
    fn a_duplicate_profile_line_is_refused_with_a_matching_expectation() {
        let artefact = artefact();
        let root = store_root("r86-duplicate-profile");
        artefact.store(&root).expect("store");
        let inventory = std::fs::read_to_string(root.join(INVENTORY_FILE_V1)).expect("inventory");
        let (body, _) = inventory
            .rsplit_once("inventory-sha256\t")
            .expect("digest field");
        let doubled = format!("profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\n{body}");
        write_bounded_inventory(&root, &doubled);
        // The expectation is the tampered body's own digest, so the refusal cannot be the digest comparison.
        let matching = publication_artefact_sha256_v1(doubled.as_bytes());
        let refusal = PublicationArtefactV1::load_expected(&root, &matching)
            .expect_err("a second profile line is malformed");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert_eq!(refusal.detail(), "duplicate-profile");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The listing budget is derived from the widest name this artefact can generate, and a full directory fits it.
    ///
    /// The real worst case is measured, not invented: every media name at every permitted index, encoded as UTF-16 the
    /// way the Windows host reports it, must fit both the per-name width and the whole-listing budget, and a listing of
    /// exactly the permitted number of entries must parse. One entry beyond the bound still refuses, stopping at the
    /// bound rather than accepting the excess.
    #[test]
    fn the_listing_budget_is_derived_from_the_generated_names() {
        use crate::source_read_native::{DirNameBudgetV1, DirRecordLayoutV1, parse_dir_records};
        let layout = DirRecordLayoutV1::pinned_v1();
        let record = |next: u32, name: &str| {
            let mut bytes = vec![0_u8; layout.name_at];
            bytes[layout.next_at..layout.next_at + 4].copy_from_slice(&next.to_le_bytes());
            let units: Vec<u8> = name
                .encode_utf16()
                .flat_map(|unit| unit.to_le_bytes())
                .collect();
            let length = u32::try_from(units.len()).expect("name length");
            bytes[layout.name_length_at..layout.name_length_at + 4]
                .copy_from_slice(&length.to_le_bytes());
            bytes.extend_from_slice(&units);
            bytes
        };
        // The widest real names, in host name units.
        let widest = [
            media_file_v1(MAX_MEDIA_V1 - 1, KEY_A),
            page_file_v1(MAX_PAGES_V1 - 1),
            String::from(INVENTORY_FILE_V1),
            String::from(MEDIA_DIRECTORY_V1),
        ]
        .into_iter()
        .map(|name| name.encode_utf16().count() * 2)
        .max()
        .expect("a generated name");
        assert!(
            widest <= MAX_GENERATED_NAME_UNITS_V1,
            "the declared width {MAX_GENERATED_NAME_UNITS_V1} must cover the widest real name {widest}"
        );
        assert_eq!(
            DirNameBudgetV1::MAX_NAME_BYTES_V1,
            DirNameBudgetV1::MAX_ENTRIES_V1 * MAX_GENERATED_NAME_UNITS_V1,
            "the budget is derived, not an unrelated constant"
        );
        // One whole-listing budget is shared by both hosts, and it covers a full directory of this product's widest names
        // in either host's units: UTF-8 bytes on Linux and UTF-16 bytes on Windows. Without this the Linux reader kept an
        // unrelated 64 KiB cap that a full legal media directory already exceeded.
        assert_eq!(
            crate::source_read_native::MAX_LISTING_ENTRIES_V1,
            DirNameBudgetV1::MAX_ENTRIES_V1,
            "both hosts enforce one entry bound"
        );
        assert_eq!(
            crate::source_read_native::MAX_LISTING_NAME_BYTES_V1,
            DirNameBudgetV1::MAX_NAME_BYTES_V1,
            "both hosts enforce one name-byte bound"
        );
        let widest_utf8 = [
            media_file_v1(MAX_MEDIA_V1 - 1, KEY_A),
            page_file_v1(MAX_PAGES_V1 - 1),
        ]
        .into_iter()
        .map(|name| name.len())
        .max()
        .expect("a generated name");
        assert!(
            widest_utf8 <= MAX_GENERATED_NAME_UNITS_V1,
            "the stated width must also cover the widest real UTF-8 name {widest_utf8}"
        );

        // One chain builder: real media names at each permitted index, each record advancing to the next.
        let chain = |count: usize| {
            let mut names: Vec<String> = Vec::with_capacity(count);
            let mut buffer: Vec<u8> = Vec::new();
            let mut offsets: Vec<usize> = Vec::with_capacity(count);
            for index in 0..count {
                offsets.push(buffer.len());
                names.push(media_file_v1(index, KEY_A));
                let mut one = record(0, &names[index]);
                // The host pads each record to the next 8-byte boundary and stores that padded length in
                // `NextEntryOffset`, so the fixture writes the shape a real listing has.
                one.resize(one.len().next_multiple_of(8), 0);
                buffer.extend_from_slice(&one);
            }
            for position in 0..count.saturating_sub(1) {
                let at = offsets[position] + layout.next_at;
                let advance =
                    u32::try_from(offsets[position + 1] - offsets[position]).expect("advance");
                buffer[at..at + 4].copy_from_slice(&advance.to_le_bytes());
            }
            (names, buffer)
        };

        let count = DirNameBudgetV1::MAX_ENTRIES_V1;
        let (names, buffer) = chain(count);
        let spent: usize = names
            .iter()
            .map(|name| name.encode_utf16().count() * 2)
            .sum();
        assert!(
            spent <= DirNameBudgetV1::MAX_NAME_BYTES_V1,
            "a whole legal directory spends {spent} of {} permitted bytes",
            DirNameBudgetV1::MAX_NAME_BYTES_V1
        );
        let mut listed: Vec<String> = Vec::new();
        parse_dir_records(
            &buffer,
            layout,
            &mut listed,
            &mut DirNameBudgetV1::default(),
        )
        .expect("a full legal directory lists");
        assert_eq!(listed, names, "every retained name is listed exactly");

        // One entry past the permitted count is refused, before it is appended.
        let (_, excess) = chain(count + 1);
        let mut bounded: Vec<String> = Vec::new();
        assert!(
            parse_dir_records(
                &excess,
                layout,
                &mut bounded,
                &mut DirNameBudgetV1::default()
            )
            .is_err(),
            "one entry past the bound must refuse"
        );
        assert_eq!(
            bounded.len(),
            count,
            "the listing stops exactly at the bound instead of accepting the excess"
        );
    }

    /// A store beneath a parent that group or others can write to is refused **before** anything is created.
    #[cfg(unix)]
    #[test]
    fn a_store_beneath_a_world_writable_parent_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let artefact = artefact();
        let base = std::env::temp_dir().join(format!(
            "solo-artefact-r88-untrusted-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir(&base).expect("the base directory");
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o777))
            .expect("the world-writable parent fixture");
        let root = base.join("artefact");
        let refusal = artefact
            .store(&root)
            .expect_err("a world-writable parent is not a private write parent");
        assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Io);
        assert_eq!(
            refusal.detail(),
            "parent-untrusted",
            "the parent is named as the parent"
        );
        assert!(
            !root.exists(),
            "nothing is created beneath an untrusted parent"
        );
        // The control: the same store succeeds once the parent is private, and reloads.
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o700))
            .expect("the private parent fixture");
        artefact
            .store(&root)
            .expect("a private parent permits the store");
        PublicationArtefactV1::load(&root).expect("the artefact reloads");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A payload that has a second directory entry anywhere is refused by the read contract's own link count.
    ///
    /// The extra link is created **outside** the artefact root, so no name set changes: the refusal can only come from
    /// the payload handle reporting two links, which is exactly the fact worth proving.
    #[test]
    fn a_payload_with_a_second_link_outside_the_store_is_refused() {
        let artefact = artefact();
        let root = store_root("r87-hardlink");
        artefact.store(&root).expect("store");
        let field = store_root("r87-hardlink-field");
        std::fs::create_dir_all(&field).expect("the field directory");
        std::fs::hard_link(
            root.join(MEDIA_DIRECTORY_V1).join(media_file_v1(0, KEY_A)),
            field.join("second-name.bin"),
        )
        .expect("the hardlink fixture");
        let refusal = PublicationArtefactV1::load(&root).expect_err("a linked payload is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert!(
            refusal.detail().starts_with("facts:"),
            "the refusal names the observed link count: {refusal}"
        );
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&field);
    }

    /// A store whose parent does not exist is refused, and nothing is created on the way to it.
    #[test]
    fn a_store_with_an_absent_parent_is_refused() {
        let artefact = artefact();
        let base = store_root("r87-absent-parent");
        std::fs::create_dir_all(&base).expect("the base directory");
        let target = base.join("missing").join("artefact");
        let refusal = artefact
            .store(&target)
            .expect_err("an absent parent is refused");
        assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Io);
        assert!(
            refusal.detail().starts_with("adopt-parent:"),
            "the refusal names the bootstrap stage: {refusal}"
        );
        assert!(
            !base.join("missing").exists(),
            "no component is created on the way to the root"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    /// An unrelated object beside the artefact survives both a successful store and a refused one.
    #[test]
    fn a_foreign_sentinel_is_never_removed_or_overwritten() {
        let artefact = artefact();
        let base = store_root("r87-sentinel");
        std::fs::create_dir_all(&base).expect("the base directory");
        let sentinel = base.join("owner-work.txt");
        std::fs::write(&sentinel, b"operator material").expect("the sentinel");
        let root = base.join("artefact");
        artefact.store(&root).expect("the first store succeeds");
        assert_eq!(
            std::fs::read(&sentinel).expect("the sentinel survives a successful store"),
            b"operator material"
        );
        let refusal = artefact
            .store(&root)
            .expect_err("a second store into the same root is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::ForeignRecord
        );
        assert_eq!(
            refusal.detail(),
            "root-exists",
            "occupation is named as occupation, not as an unsafe path"
        );
        assert_eq!(
            std::fs::read(&sentinel).expect("the sentinel survives a refused store"),
            b"operator material"
        );
        // And the artefact it did write is still intact and loadable.
        PublicationArtefactV1::load(&root).expect("the first artefact is untouched");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A root reached through a symlinked ancestor is refused as unsafe, which is not the same as occupation.
    #[cfg(unix)]
    #[test]
    fn a_root_beneath_a_symlinked_parent_is_refused_as_unsafe() {
        let artefact = artefact();
        let base = store_root("r87-parent-link");
        std::fs::create_dir_all(base.join("real")).expect("the real parent");
        std::os::unix::fs::symlink(base.join("real"), base.join("link"))
            .expect("the ancestor symlink fixture");
        let refusal = artefact
            .store(&base.join("link").join("artefact"))
            .expect_err("a symlinked ancestor is refused");
        assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Io);
        assert!(
            refusal.detail().starts_with("adopt-parent:"),
            "the refusal names the bootstrap stage, not occupation: {refusal}"
        );
        assert!(
            !base.join("real").join("artefact").exists(),
            "nothing is created through the link"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A canonical path is strictly canonical: a dot segment, an encoded delimiter or a query is refused.
    #[test]
    fn a_non_canonical_canonical_path_is_refused() {
        let bytes = [4u8, 4];
        let key = key_for(&bytes);
        let emitted = format!("https://example.org/_solo/media/{key}");
        for (url, expected) in [
            (
                "https://example.org/en-001/../home",
                "dot-segment-forbidden",
            ),
            ("https://example.org/en-001/./home", "dot-segment-forbidden"),
            (
                "https://example.org/en-001/%2E%2E/home",
                "dot-segment-forbidden",
            ),
            ("https://example.org/en-001/%2Fhome", "encoded-delimiter"),
            // A lower-case escape is a second spelling of the same escape, so the round trip refuses it.
            ("https://example.org/en-001/caf%c3%a9", "path-noncanonical:"),
            // A raw byte the encoder would have escaped is a second spelling too.
            ("https://example.org/en-001/caf\u{e9}", "path-noncanonical:"),
            // Double encoding reaches the decoder as an escape that survived one round.
            (
                "https://example.org/en-001/%252Fhome",
                "ambiguous-encoded-escape",
            ),
            ("https://example.org/en-001/%01home", "control-character"),
            ("https://example.org/en-001/home?x=1", "path-noncanonical:"),
            ("https://example.org/en-001/home#top", "path-noncanonical:"),
            ("https://example.org/en-001//home", "path-segment:"),
        ] {
            let refusal = assemble_one(url, "", &key, &emitted, &bytes)
                .expect_err("a non-canonical canonical path is refused");
            assert_eq!(
                refusal.kind(),
                PublicationArtefactRefusalKindV1::MalformedInventory,
                "{url}"
            );
            assert!(
                refusal.detail().contains(expected),
                "{url} must refuse as {expected}: {refusal}"
            );
        }
        // The control: an **actually non-ASCII** route in its one canonical spelling is accepted, so the rules above
        // refuse spellings rather than non-ASCII routes.
        let unicode = assemble_one(
            "https://example.org/en-001/caf%C3%A9",
            "",
            &key,
            &emitted,
            &bytes,
        )
        .expect("a canonical non-ASCII route is an ordinary address");
        assert!(
            unicode
                .page("https://example.org/en-001/caf%C3%A9")
                .is_some(),
            "the canonical Unicode route is carried verbatim"
        );
    }

    /// A record whose digest is not the stored spelling is corrupt before any payload is consulted.
    #[test]
    fn a_record_with_a_malformed_digest_is_refused() {
        let bytes = [2u8, 2];
        let emitted = format!("https://example.org/_solo/media/{KEY_A}");
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![ArtefactPageV1::addressed(
                OWNER,
                "https://example.org/en-001/home",
                "https://example.org",
                "",
                RepresentationVisibilityV1::Public,
                std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
                vec![ArtefactRecordV1::new(
                    KEY_A,
                    &emitted,
                    "image/png",
                    2,
                    "ZZZZ",
                )],
            )],
            vec![payload(KEY_A, &bytes)],
        )
        .expect_err("a malformed stored digest is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert_eq!(refusal.detail(), KEY_A);
    }

    /// An over-wide single name is refused, the stated width is accepted, and the budget is carried across buffers.
    #[test]
    fn an_over_wide_name_and_a_cumulative_listing_excess_are_refused() {
        use crate::source_read_native::{DirNameBudgetV1, DirRecordLayoutV1, parse_dir_records};
        let layout = DirRecordLayoutV1::pinned_v1();
        let record = |next: u32, name: &str| {
            let mut bytes = vec![0_u8; layout.name_at];
            bytes[layout.next_at..layout.next_at + 4].copy_from_slice(&next.to_le_bytes());
            let units: Vec<u8> = name
                .encode_utf16()
                .flat_map(|unit| unit.to_le_bytes())
                .collect();
            let length = u32::try_from(units.len()).expect("name length");
            bytes[layout.name_length_at..layout.name_length_at + 4]
                .copy_from_slice(&length.to_le_bytes());
            bytes.extend_from_slice(&units);
            bytes
        };
        let width = crate::source_read_native::MAX_LISTING_SINGLE_NAME_BYTES_V1;
        // One name wider than the stated width is refused on its own account.
        let wide = record(0, &"w".repeat((width / 2) + 1));
        assert!(
            parse_dir_records(
                &wide,
                layout,
                &mut Vec::new(),
                &mut DirNameBudgetV1::default()
            )
            .is_err(),
            "a name wider than the stated width must refuse"
        );
        // Exactly the stated width is accepted, so the bound is a bound and not an off-by-one.
        let exact = record(0, &"e".repeat(width / 2));
        let mut names: Vec<String> = Vec::new();
        parse_dir_records(&exact, layout, &mut names, &mut DirNameBudgetV1::default())
            .expect("a name of exactly the stated width is accepted");
        assert_eq!(names.len(), 1, "{names:?}");

        // The budget lives for the whole listing: two buffers that each fit comfortably, but whose sum exceeds the
        // entry bound, are refused. A per-buffer budget would have accepted both.
        let half = (DirNameBudgetV1::MAX_ENTRIES_V1 / 2) + 1;
        // Two buffers of **distinct** names, so the only bound that can refuse them is the shared whole-list budget: a
        // per-buffer budget would have accepted both, and a duplicate-name refusal is a different case entirely.
        let chain = |count: usize, prefix: char| {
            let mut buffer: Vec<u8> = Vec::new();
            let mut offsets: Vec<usize> = Vec::with_capacity(count);
            for index in 0..count {
                offsets.push(buffer.len());
                let mut one = record(0, &format!("{prefix}{index:07}"));
                // The host writes each record padded to the next 8-byte boundary and puts that padded length in
                // `NextEntryOffset`, so the fixture writes exactly the shape the real listing has.
                one.resize(one.len().next_multiple_of(8), 0);
                buffer.extend_from_slice(&one);
            }
            for position in 0..count.saturating_sub(1) {
                let at = offsets[position] + layout.next_at;
                let advance =
                    u32::try_from(offsets[position + 1] - offsets[position]).expect("advance");
                buffer[at..at + 4].copy_from_slice(&advance.to_le_bytes());
            }
            buffer
        };
        let mut shared: Vec<String> = Vec::new();
        let mut budget = DirNameBudgetV1::default();
        let first = chain(half, 'a');
        parse_dir_records(&first, layout, &mut shared, &mut budget)
            .expect("the first buffer fits on its own");
        assert_eq!(shared.len(), half);
        let second = chain(half, 'b');
        assert!(
            parse_dir_records(&second, layout, &mut shared, &mut budget).is_err(),
            "the whole-list bound is carried across buffers"
        );
        assert_eq!(
            shared.len(),
            DirNameBudgetV1::MAX_ENTRIES_V1,
            "the listing stops exactly at the whole-list bound"
        );
    }

    /// The production inventory bound at its **actual** value: one byte over the real limit, with the cap untouched and
    /// no transform spent on producing the overrun.
    #[test]
    fn r99_the_production_inventory_limit_is_refused_at_its_actual_value() {
        let root = store_root("r99-inventory-limit");
        std::fs::create_dir_all(&root).expect("root");
        let oversize = usize::try_from(MAX_INVENTORY_BYTES_V1).expect("a bounded limit") + 1;
        std::fs::write(root.join(INVENTORY_FILE_V1), vec![b'a'; oversize]).expect("inventory");
        let refusal = PublicationArtefactV1::load(&root)
            .expect_err("the production bound refuses the inventory");
        assert!(
            refusal.detail().starts_with("facts:inventory.txt"),
            "the bounded transfer is the refusal: {refusal}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Writes one stored inventory exactly as composed, with a correct trailer, and returns the root and the digest of the
    /// body the loader compares an expectation against. **No payload is written**: a declaration refusal that arrives
    /// here has arrived before any payload was enumerated or transferred.
    fn crafted_declaration(name: &str, body: &str) -> (std::path::PathBuf, String) {
        let root = store_root(name);
        std::fs::create_dir_all(&root).expect("root");
        let digest = publication_artefact_sha256_v1(body.as_bytes());
        let mut text = body.to_owned();
        text.push_str(&format!("{INVENTORY_DIGEST_FIELD_V1}\t{digest}\n"));
        std::fs::write(root.join(INVENTORY_FILE_V1), text).expect("inventory");
        (root, digest)
    }

    /// A body whose identity is a valid contract fact and whose one record carries an upper-case digest: a declaration
    /// that is malformed on its own account, in a store that holds no payload at all.
    fn malformed_record_body() -> String {
        format!(
            "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\ncandidate\taaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nmanifest\tbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\npin\t1.0.0\t{APPROVED_CATALOGUE}\nrequired\t{OWNER}\npage\t0\t{OWNER}\thttps://example.org/en-001/home\thttps://example.org\t/en-001\tpublic\tbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\t16\nrecord\t0\tsha256/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.png\t/en-001/media/a.png\timage/png\t9\t{}\nmedia\tsha256/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.png\timage/png\t9\tbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n",
            DIGEST_B.to_uppercase()
        )
    }

    #[test]
    fn r99_a_malformed_declaration_is_refused_before_the_payload_is_transferred() {
        let (root, _) = crafted_declaration("r99-malformed-declaration", &malformed_record_body());
        let refusal = PublicationArtefactV1::load(&root).expect_err("the declaration is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert!(
            refusal.detail().starts_with("sha256/"),
            "the refusal names the malformed record, not a payload: {refusal}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn r99_an_expected_digest_is_decided_before_a_malformed_record() {
        let (root, body_digest) = crafted_declaration("r99-precedence", &malformed_record_body());
        let wrong = "0".repeat(64);
        let refused = PublicationArtefactV1::load_expected(&root, &wrong)
            .expect_err("a store that is not the expected one is refused");
        assert_eq!(refused.detail(), "expected-inventory-digest", "{refused}");
        let refused = PublicationArtefactV1::load_expected(&root, &body_digest)
            .expect_err("the same store, now expected, reaches its malformed record");
        assert!(
            refused.detail().starts_with("sha256/"),
            "with the expectation satisfied the declaration itself refuses: {refused}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The **production** store-side inventory guard, reached through a bounded internal fixture: a serialized artefact
    /// one byte over the real limit, built directly so the pre-creation guard is what decides. The cap is untouched, no
    /// media transform runs, the refusal is the exact token and the destination root is never created.
    #[test]
    fn r101_the_production_store_inventory_guard_refuses_before_creating_the_root() {
        let oversize =
            "x".repeat(usize::try_from(MAX_INVENTORY_BYTES_V1).expect("a bounded limit") + 1);
        let artefact = PublicationArtefactV1 {
            candidate_digest: DIGEST_A.to_owned(),
            manifest_sha256: DIGEST_B.to_owned(),
            pin_library: "1.0.0".to_owned(),
            pin_catalogue: DIGEST_A.to_owned(),
            required_owners: vec![oversize],
            pages: Vec::new(),
            media: Vec::new(),
        };
        assert!(
            u64::try_from(artefact.inventory().len()).expect("bounded") > MAX_INVENTORY_BYTES_V1,
            "the serialized inventory really exceeds the production limit"
        );
        let root = store_root("r101-store-cap");
        let refusal = artefact
            .store(&root)
            .expect_err("the production guard refuses it");
        assert_eq!(refusal.detail(), "inventory-too-large", "{refusal}");
        assert!(!root.exists(), "the destination root is never created");
    }

    /// A structurally valid pin whose library version is not the approved one is refused: `verified_parity` proves shape,
    /// not approval.
    #[test]
    fn r102_a_pin_version_outside_the_approved_library_version_is_refused() {
        let page = page_for(
            OWNER,
            "https://example.org/en-001/home",
            "",
            KEY_A,
            artefact_payload_url().as_str(),
            &[1u8, 2, 3, 4],
        );
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "2.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![page],
            vec![ArtefactMediaV1::new(
                artefact_payload_key(),
                "image/png",
                std::sync::Arc::<[u8]>::from(vec![1u8, 2, 3, 4]),
            )],
        )
        .expect_err("a version this product does not approve is refused");
        assert_eq!(refusal.detail(), "identity:pin-version", "{refusal}");
    }

    /// The same artefact with the approved version assembles: the negative above is about the version, not about the
    /// fixture.
    #[test]
    fn r102_the_approved_library_version_is_the_control() {
        let page = page_for(
            OWNER,
            "https://example.org/en-001/home",
            "",
            KEY_A,
            artefact_payload_url().as_str(),
            &[1u8, 2, 3, 4],
        );
        let artefact = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            solo_application::APPROVED_PLATFORM_LIBRARY_VERSION_V1,
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![page],
            vec![ArtefactMediaV1::new(
                artefact_payload_key(),
                "image/png",
                std::sync::Arc::<[u8]>::from(vec![1u8, 2, 3, 4]),
            )],
        )
        .expect("the approved version is accepted");
        assert_eq!(
            artefact.pin_library(),
            solo_application::APPROVED_PLATFORM_LIBRARY_VERSION_V1
        );
    }

    /// A padded index is not the canonical spelling the serializer writes, and is refused as framing before any payload.
    #[test]
    fn r102_a_padded_decimal_index_is_refused() {
        let body = format!(
            "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\ncandidate\t{DIGEST_A}\nmanifest\t{DIGEST_B}\npin\t1.0.0\t{APPROVED_CATALOGUE}\nrequired\t{OWNER}\npage\t00\t{OWNER}\thttps://example.org/en-001/home\thttps://example.org\t/en-001\tpublic\t{DIGEST_B}\t16\n"
        );
        let (root, _) = crafted_declaration("r102-padded-index", &body);
        let refusal = PublicationArtefactV1::load(&root).expect_err("a padded index is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        println!(
            "r102_framing padded_index=refused detail={}",
            refusal.detail()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A pin naming a catalogue other than the one this product approved is refused, while the approved catalogue is the
    /// standing control that still assembles.
    #[test]
    fn r105_a_catalogue_digest_outside_the_approved_one_is_refused() {
        let bytes = [4u8, 4];
        let key = key_for(&bytes);
        let page = page_for(
            OWNER,
            "https://example.org/en-001/home",
            "/en-001",
            &key,
            &format!("https://example.org/_solo/media/{key}"),
            &bytes,
        );
        let refusal = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            solo_application::APPROVED_PLATFORM_LIBRARY_VERSION_V1,
            DIGEST_A,
            &[String::from(OWNER)],
            vec![page],
            vec![ArtefactMediaV1::new(
                &key,
                "image/png",
                std::sync::Arc::<[u8]>::from(bytes.to_vec()),
            )],
        )
        .expect_err("a catalogue this product did not approve is refused");
        assert_eq!(refusal.detail(), "identity:pin-catalogue", "{refusal}");
        println!("r105_pin catalogue=unapproved refused");
    }

    /// A record whose key embeds a digest other than the one it declares addresses other bytes and is refused. The honest
    /// key for the same declaration is the control: with it the refusal moves on to the missing payload, so the key is
    /// what refused.
    #[test]
    fn r105_a_key_that_embeds_another_digest_is_refused() {
        let honest = "b".repeat(64);
        let other = "a".repeat(64);
        let body = |key_digest: &str| {
            format!(
                "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\ncandidate\t{honest}\nmanifest\t{honest}\npin\t1.0.0\t{APPROVED_CATALOGUE}\nrequired\t{OWNER}\npage\t0\t{OWNER}\thttps://example.org/en-001/home\thttps://example.org\t/en-001\tpublic\t{honest}\t16\nrecord\t0\tsha256/{key_digest}.png\t/en-001/media/a.png\timage/png\t9\t{honest}\nmedia\tsha256/{honest}.png\timage/png\t9\t{honest}\n"
            )
        };
        let (root, _) = crafted_declaration("r105-key-digest", &body(&other));
        let refusal = PublicationArtefactV1::load(&root)
            .expect_err("a key that addresses other bytes is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert!(
            refusal.detail().starts_with(&format!("sha256/{other}")),
            "the refusal names the offending key: {refusal}"
        );
        let _ = std::fs::remove_dir_all(&root);

        let (root, _) = crafted_declaration("r105-key-digest-control", &body(&honest));
        let control = PublicationArtefactV1::load(&root)
            .expect_err("the payload is absent, so this refuses at the payload stage");
        assert!(
            !control.detail().contains(&other),
            "the honest key passes the key rule, so the refusal names something else: {control}"
        );
        println!(
            "r105_key_digest mutated=refused control=past-the-key-rule kind={}",
            control.token()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The canonical interleaved order every other fixture uses is the standing control that ordering is not refused on
    /// The key-digest rule lives in the shared declaration validator, so assembly refuses a key that addresses other bytes
    /// before anything is written. The honest key for the same payload is the control that assembles.
    #[test]
    fn r106_assembly_refuses_a_key_that_embeds_another_digest() {
        let payload = [7u8, 7, 7];
        let other = [8u8, 8];
        let wrong = key_for(&other);
        let build = |key: &str| {
            let page = page_for(
                OWNER,
                "https://example.org/en-001/home",
                "/en-001",
                key,
                &format!("https://example.org/en-001/_solo/media/{key}"),
                &payload,
            );
            PublicationArtefactV1::assemble(
                DIGEST_A,
                DIGEST_B,
                solo_application::APPROVED_PLATFORM_LIBRARY_VERSION_V1,
                APPROVED_CATALOGUE,
                &[String::from(OWNER)],
                vec![page],
                vec![ArtefactMediaV1::new(
                    key,
                    "image/png",
                    std::sync::Arc::<[u8]>::from(payload.to_vec()),
                )],
            )
        };
        let refusal = build(&wrong).expect_err("assembly refuses a key for other bytes");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert_eq!(refusal.detail(), wrong, "{refusal}");
        let honest = key_for(&payload);
        build(&honest).expect("the honest key assembles");
        println!("r106_shared_key_rule assembly=refused control=assembled");
    }

    /// The delivered extension is decided by the one delivery authority, so every format a delivered artefact can carry
    /// is covered: `jpg` for JPEG, `svg` for the mixed SVG delivery, `png` and `webp` for theirs. A source alternative
    /// (`jpeg`) and a parameter tail are refused, each naming the key it refused.
    #[test]
    fn r107_the_delivered_extension_comes_from_the_delivery_authority() {
        use solo_application::delivered_extension_v1 as delivered;
        assert_eq!(delivered("image/jpeg"), Some("jpg"));
        assert_eq!(delivered("image/svg+xml"), Some("svg"));
        assert_eq!(delivered("image/png"), Some("png"));
        assert_eq!(delivered("image/webp"), Some("webp"));
        assert_eq!(delivered("image/gif"), Some("gif"));
        assert_eq!(delivered("image/avif"), Some("avif"));
        assert_eq!(delivered("image/jpeg;charset=utf-8"), None);
        let digest = "d".repeat(64);
        let body = |extension: &str, mime: &str| {
            format!(
                "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\ncandidate\t{digest}\nmanifest\t{digest}\npin\t1.0.0\t{APPROVED_CATALOGUE}\nrequired\t{OWNER}\npage\t0\t{OWNER}\thttps://example.org/en-001/home\thttps://example.org\t/en-001\tpublic\t{digest}\t16\nrecord\t0\tsha256/{digest}.{extension}\t/en-001/media/a.{extension}\t{mime}\t9\t{digest}\nmedia\tsha256/{digest}.{extension}\t{mime}\t9\t{digest}\n"
            )
        };
        for (extension, mime) in [("jpeg", "image/jpeg"), ("jpg", "image/jpeg;charset=utf-8")] {
            let (root, _) = crafted_declaration("r107-extension", &body(extension, mime));
            let refusal = PublicationArtefactV1::load(&root)
                .expect_err("a non-canonical delivered spelling is refused");
            assert_eq!(
                refusal.kind(),
                PublicationArtefactRefusalKindV1::CorruptRecord,
                "{extension} {mime}: {refusal}"
            );
            assert_eq!(refusal.detail(), format!("sha256/{digest}.{extension}"));
            let _ = std::fs::remove_dir_all(&root);
        }
        // The controls: the canonical jpg and the delivered svg spelling both pass the extension rule, so the refusal
        // above is about the extension and not about the rest of the declaration.
        for (extension, mime) in [("jpg", "image/jpeg"), ("svg", "image/svg+xml")] {
            let (root, _) = crafted_declaration("r107-extension-control", &body(extension, mime));
            let control = PublicationArtefactV1::load(&root)
                .expect_err("the payload is absent, so this refuses at the payload stage");
            assert_ne!(
                control.detail(),
                format!("sha256/{digest}.{extension}"),
                "the canonical {extension} spelling passes the delivered-extension rule: {control}"
            );
            let _ = std::fs::remove_dir_all(&root);
        }
        println!("r107_extension jpg,svg=canonical jpeg,parameter-tail=refused");
    }

    /// The profile leads the inventory: a profile line after another section is a late header, not an override.
    #[test]
    fn r106_a_profile_that_does_not_lead_is_refused() {
        let body = format!(
            "candidate\t{DIGEST_A}\nprofile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\nmanifest\t{DIGEST_B}\npin\t1.0.0\t{APPROVED_CATALOGUE}\nrequired\t{OWNER}\n"
        );
        let (root, _) = crafted_declaration("r106-profile-late", &body);
        let refusal =
            PublicationArtefactV1::load(&root).expect_err("a late profile line is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert!(
            refusal.detail().starts_with("profile"),
            "the refusal names the late profile: {refusal}"
        );
        println!("r106_header profile_late=refused");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// its own.
    #[test]
    fn r104_a_section_out_of_order_is_refused() {
        let body = format!(
            "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\ncandidate\t{DIGEST_A}\nmanifest\t{DIGEST_B}\npage\t0\t{OWNER}\thttps://example.org/en-001/home\thttps://example.org\t/en-001\tpublic\t{DIGEST_B}\t16\npin\t1.0.0\t{APPROVED_CATALOGUE}\nrequired\t{OWNER}\n"
        );
        let (root, _) = crafted_declaration("r104-order", &body);
        let refusal =
            PublicationArtefactV1::load(&root).expect_err("an out-of-order section is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert!(
            refusal.detail().starts_with("page"),
            "the refusal names the line that arrived early: {refusal}"
        );
        println!("r104_order page_before_pin=refused");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A record that names a Page other than the one immediately before it is a late line: the canonical serializer writes
    /// each Page's records directly after it, so a record for an earlier Page cannot appear later.
    #[test]
    fn r105_a_record_for_an_earlier_page_is_refused() {
        let body = format!(
            "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\ncandidate\t{DIGEST_A}\nmanifest\t{DIGEST_B}\npin\t1.0.0\t{APPROVED_CATALOGUE}\nrequired\t{OWNER}\npage\t0\t{OWNER}\thttps://example.org/en-001/home\thttps://example.org\t/en-001\tpublic\t{DIGEST_B}\t16\npage\t1\t{OWNER}\thttps://example.org/en-002/home\thttps://example.org\t/en-002\tpublic\t{DIGEST_B}\t16\nrecord\t0\tsha256/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.png\t/en-001/media/a.png\timage/png\t9\t{DIGEST_B}\n"
        );
        let (root, _) = crafted_declaration("r105-late-record", &body);
        let refusal = PublicationArtefactV1::load(&root).expect_err("a late record is refused");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory
        );
        assert!(
            refusal.detail().starts_with("record"),
            "the refusal names the late record: {refusal}"
        );
        println!("r105_order record_for_earlier_page=refused");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The canonical serializer interleaves each Page with its own records and writes media last. A store built that way
    /// must pass the ordering rule and reach the payload stage: under a flat section ranking the second Page was refused as
    /// a late line, which is exactly the regression that failed six governed reloads. Single-Page stores are the standing
    /// control, and every store test in this suite reloads one.
    #[test]
    fn r105_an_interleaved_page_and_record_store_is_not_refused_by_ordering() {
        let payload = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let body = format!(
            "profile\t{PUBLICATION_ARTEFACT_PROFILE_V1}\ncandidate\t{payload}\nmanifest\t{payload}\npin\t1.0.0\t{APPROVED_CATALOGUE}\nrequired\t{OWNER}\npage\t0\t{OWNER}\thttps://example.org/en-001/home\thttps://example.org\t/en-001\tpublic\t{payload}\t16\nrecord\t0\tsha256/{payload}.png\t/en-001/media/a.png\timage/png\t9\t{payload}\npage\t1\t{OWNER}\thttps://example.org/en-001/about\thttps://example.org\t/en-001\tpublic\t{payload}\t16\nrecord\t1\tsha256/{payload}.png\t/en-001/media/b.png\timage/png\t9\t{payload}\nmedia\tsha256/{payload}.png\timage/png\t9\t{payload}\nmedia\tsha256/{payload}.png\timage/png\t9\t{payload}\n"
        );
        let (root, _) = crafted_declaration("r105-interleaved", &body);
        let refusal = PublicationArtefactV1::load(&root).expect_err(
            "these payloads do not exist, so the refusal must arrive at the payload stage",
        );
        assert_ne!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::MalformedInventory,
            "the canonical interleaved order is accepted by the ordering rule: {refusal}"
        );
        println!(
            "r105_interleaved pages=2 ordering=accepted detail={}",
            refusal.detail()
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `R2-01` — the media coordinate is measured at the one place the real content key is known.
    ///
    /// A Site base may be inside the transport bound while a payload emitted under it is not: the base is the
    /// coordinate the binding authority measures, and the reserved media suffix is the one this boundary adds. Nothing
    /// authored here is long, so the only coordinate over the bound is the derived one.
    #[test]
    fn r2_01_a_media_coordinate_no_request_can_name_is_refused() {
        let bound = crate::manifest_site_addressing::MAX_REQUEST_TARGET_PATH_BYTES_V1;
        let bytes = [4u8, 1, 5, 9];
        let key = key_for(&bytes);
        let suffix = crate::page_projection::media_path("", &key)
            .expect("the key is an addressable identity");
        // One byte over: the base alone is inside the bound, the base plus the derived suffix is not.
        let base = format!("/{}", "a".repeat(bound - suffix.len()));
        assert!(
            path_is_reachable_v1(&base),
            "the base itself is a coordinate a request can name"
        );
        let coordinate = format!("{base}{suffix}");
        assert!(
            !path_is_reachable_v1(&coordinate),
            "the derived coordinate is one byte over the bound"
        );
        let emitted = format!("https://example.org{coordinate}");
        // The Page itself sits inside that base, so the addressing authority accepts the pair; only the derived media
        // coordinate is over the bound.
        let page_url = format!("https://example.org{base}/en-001/home");
        let refused = PublicationArtefactV1::assemble(
            DIGEST_A,
            DIGEST_B,
            "1.0.0",
            APPROVED_CATALOGUE,
            &[String::from(OWNER)],
            vec![ArtefactPageV1::addressed(
                OWNER,
                &page_url,
                "https://example.org",
                &base,
                RepresentationVisibilityV1::Public,
                std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
                vec![record(&key, &emitted, &bytes)],
            )],
            vec![payload(&key, &bytes)],
        )
        .expect_err("a payload emitted where no request can name it is not a delivery");
        assert_eq!(
            refused.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert_eq!(
            refused.detail(),
            emitted,
            "the refusal names the coordinate it measured, not the base"
        );
        println!(
            "r2_01_media bound={bound} suffix={} over=refused",
            suffix.len()
        );
    }

    /// `R2-01` — the bound is measured on the request path, so a media coordinate a request can name stays a
    /// delivery even though its absolute address is longer than the bound.
    ///
    /// The absolute address carries a scheme and an authority that no request target carries. Measuring that whole
    /// string against a request-path bound refuses coordinates a client can send, which is the defect this case pins:
    /// the two accepted paths are one byte below and exactly at the bound, and the address each is emitted under is
    /// longer than the bound — so a measurement that counted the origin would refuse both. Each is then stored and
    /// reloaded against the identity held outside the store, because a coordinate only counts as delivered when the
    /// store answers it.
    #[test]
    fn r2_01_a_media_coordinate_inside_the_bound_is_a_delivery_without_its_origin() {
        let bound = crate::manifest_site_addressing::MAX_REQUEST_TARGET_PATH_BYTES_V1;
        let bytes = [4u8, 1, 5, 9];
        let key = key_for(&bytes);
        let digest = publication_artefact_sha256_v1(&bytes);
        let suffix = crate::page_projection::media_path("", &key)
            .expect("the key is an addressable identity");

        for path_length in [bound - 1, bound] {
            let base_length = path_length - suffix.len();
            let base = format!("/{}", "a".repeat(base_length - 1));
            let page_url = format!("https://example.org{base}/en-001/home");
            let emitted = format!("https://example.org{base}{suffix}");
            assert_eq!(base.len() + suffix.len(), path_length);
            assert!(
                path_is_reachable_v1(&format!("{base}{suffix}")),
                "a {path_length}-byte request path is one a request can name"
            );
            assert!(
                emitted.len() > bound,
                "the absolute address is longer than the bound, so counting the origin would refuse it"
            );

            let artefact = PublicationArtefactV1::assemble(
                DIGEST_A,
                DIGEST_B,
                "1.0.0",
                APPROVED_CATALOGUE,
                &[String::from(OWNER)],
                vec![ArtefactPageV1::addressed(
                    OWNER,
                    &page_url,
                    "https://example.org",
                    &base,
                    RepresentationVisibilityV1::Public,
                    std::sync::Arc::<[u8]>::from(b"<!DOCTYPE html><p>hi</p>".to_vec()),
                    vec![record(&key, &emitted, &bytes)],
                )],
                vec![payload(&key, &bytes)],
            )
            .unwrap_or_else(|refusal| {
                panic!("a {path_length}-byte media path is a delivery: {refusal}")
            });

            let root = store_root(&format!("media-bound-{path_length}"));
            let inventory = artefact.inventory_sha256().to_owned();
            artefact.store(&root).expect("the artefact stores");
            let reloaded = PublicationArtefactV1::load_expected(&root, &inventory)
                .expect("the stored artefact reloads against the identity held outside it");
            let media = reloaded.payload_at_url(&emitted).unwrap_or_else(|| {
                panic!("the {path_length}-byte coordinate answers after the reload")
            });
            assert_eq!(media.bytes(), bytes.as_slice());
            assert_eq!(media.mime(), "image/png");
            assert_eq!(media.output_sha256(), digest.as_str());
            let _ = std::fs::remove_dir_all(&root);
            println!(
                "r2_01_media_path bound={bound} path={path_length} absolute={} delivered",
                emitted.len()
            );
        }
    }

    /// `R1-01` — serving authority is minted by a verified reload and by nothing else.
    ///
    /// An in-memory artefact and an ordinary unpinned `load` cannot produce the authority type at all, and another
    /// publication's identity or a corrupted store is refused by the one constructor that can. That constructor is the
    /// only path to [`respond_v1`] and [`respond_payload_v1`], so no caller convention can stand in for the reload.
    #[test]
    fn r1_01_serving_authority_is_minted_only_by_a_verified_reload() {
        let artefact = artefact();
        let root = store_root("authority");
        artefact.store(&root).expect("the fixture stores");
        let identity = SealedServingIdentityV1::new(
            artefact.manifest_sha256(),
            artefact.candidate_digest(),
            artefact.inventory_sha256(),
        );

        // The pinned reload mints the authority, carrying the artefact and the identity it was verified against.
        let served = VerifiedServingArtefactV1::verify(&root, &identity)
            .expect("the sealed store verifies against the identity a caller holds");
        assert_eq!(served.identity(), &identity);
        assert_eq!(
            served.artefact().inventory_sha256(),
            identity.inventory_sha256()
        );
        assert_eq!(
            served.artefact().candidate_digest(),
            identity.candidate_digest()
        );
        assert_eq!(
            served.artefact().page("https://example.org/en-001/home"),
            artefact.page("https://example.org/en-001/home"),
            "the authority holds the stored bytes, and they are the assembled ones"
        );

        // An unpinned load verifies the store against its own inventory and returns an artefact — never the authority.
        // There is no conversion between the two types, which is what makes an unpinned reload unusable at the
        // boundary rather than merely discouraged there.
        let unpinned =
            PublicationArtefactV1::load(&root).expect("the store is intact by its own account");
        assert_eq!(unpinned.inventory_sha256(), artefact.inventory_sha256());

        // Another publication, intact by its own account, mints nothing: the expected identity decides, not the
        // store's self-check. Each of the three facts is exercised on its own.
        for wrong in [
            SealedServingIdentityV1::new(
                artefact.manifest_sha256(),
                DIGEST_B,
                artefact.inventory_sha256(),
            ),
            SealedServingIdentityV1::new(
                DIGEST_A,
                artefact.candidate_digest(),
                artefact.inventory_sha256(),
            ),
            SealedServingIdentityV1::new(
                artefact.manifest_sha256(),
                artefact.candidate_digest(),
                DIGEST_B,
            ),
        ] {
            let refusal = VerifiedServingArtefactV1::verify(&root, &wrong)
                .expect_err("another publication mints no serving authority");
            assert_eq!(
                refusal.kind(),
                PublicationArtefactRefusalKindV1::CorruptRecord,
                "a mismatch is refused as corruption of the identity, not a best guess: {refusal}"
            );
            assert!(
                matches!(
                    refusal.detail(),
                    "expected-identity" | "expected-inventory-digest"
                ),
                "the refusal names the identity fact it compared: {refusal}"
            );
        }
        // A corrupted store mints nothing either: every stored byte is verified against the inventory before any
        // identity is compared, so one flipped Page byte is refused with the file it names.
        let corrupt_root = store_root("authority-corrupt");
        artefact.store(&corrupt_root).expect("the fixture stores");
        let page_file = corrupt_root.join(page_file_v1(0));
        let mut tampered = std::fs::read(&page_file).expect("the stored Page reads");
        tampered[0] ^= 0xFF;
        std::fs::write(&page_file, &tampered).expect("the stored Page is rewritten");
        let refusal = VerifiedServingArtefactV1::verify(&corrupt_root, &identity)
            .expect_err("a corrupted store mints no serving authority");
        assert_eq!(
            refusal.kind(),
            PublicationArtefactRefusalKindV1::CorruptRecord
        );
        assert_eq!(refusal.detail(), page_file_v1(0));
        let _ = std::fs::remove_dir_all(&corrupt_root);
        let _ = std::fs::remove_dir_all(&root);
        println!("r1_01 authority=reload-only unpinned=none mismatch=refused corrupt=refused");
    }
}

//
// ---------------------------------------------------------------------------------------------------------------
// The transport-neutral response, consuming the request resolver's own decisions.
// ---------------------------------------------------------------------------------------------------------------

use crate::manifest_request_resolution::{
    CacheIntentV1, RequestMethodV1, RequestResolverV1, ResolutionIntentV1, ResolutionStatusV1,
    TrustedRequestV1,
};

/// The sealed identity a caller must hold independently of the artefact it is serving.
///
/// It is taken from the verified candidate and from the store operation that wrote the artefact — never from the
/// artefact in front of this boundary — so no manifest digest alone can make an artefact acceptable: the candidate
/// a caller intended to publish, the inventory it sealed and the artefact being served must be one publication, by
/// the manifest revision, the candidate digest **and** the inventory digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedServingIdentityV1 {
    manifest_sha256: String,
    candidate_digest: String,
    inventory_sha256: String,
}

impl SealedServingIdentityV1 {
    /// The identity a caller verified independently.
    #[must_use]
    pub fn new(
        manifest_sha256: impl Into<String>,
        candidate_digest: impl Into<String>,
        inventory_sha256: impl Into<String>,
    ) -> Self {
        Self {
            manifest_sha256: manifest_sha256.into(),
            candidate_digest: candidate_digest.into(),
            inventory_sha256: inventory_sha256.into(),
        }
    }

    /// The manifest revision the caller verified.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// The candidate digest the caller verified.
    #[must_use]
    pub fn candidate_digest(&self) -> &str {
        &self.candidate_digest
    }

    /// The inventory digest the caller recorded when it sealed this store.
    #[must_use]
    pub fn inventory_sha256(&self) -> &str {
        &self.inventory_sha256
    }
}

/// The one serving authority this crate mints: a store that was reloaded and verified against a trusted identity.
///
/// It is deliberately the **only** way to reach [`respond_v1`] or [`respond_payload_v1`]. Its fields are private and
/// its single constructor performs the reload, the expected-inventory comparison and the manifest/candidate/inventory
/// comparison before it returns, so no in-memory artefact, no public constructor and no ordinary unpinned
/// [`PublicationArtefactV1::load`] can mint an equivalent authority, and no caller convention decides it: holding
/// this value means exactly one thing — the bytes a transport would answer with came back, byte for byte, from the
/// store this publication sealed, and that store is the candidate a caller verified.
///
/// Assembly, projection and an in-memory artefact stay non-serving: they are how a candidate is inspected, not how it
/// is answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedServingArtefactV1 {
    artefact: PublicationArtefactV1,
    identity: SealedServingIdentityV1,
}

impl VerifiedServingArtefactV1 {
    /// Reloads the store at `root` and verifies it against `identity`.
    ///
    /// # Errors
    ///
    /// Every refusal [`PublicationArtefactV1::load_expected`] makes — the inventory digest is not the expected one, a
    /// Page or payload does not match the bytes its record names, an expected record is missing or a foreign one is
    /// present — plus `CorruptRecord` with `expected-identity` when the store is intact but is not the candidate the
    /// caller verified.
    pub fn verify(
        root: &Path,
        identity: &SealedServingIdentityV1,
    ) -> Result<Self, PublicationArtefactRefusalV1> {
        // The expected inventory digest is what makes this a *pinned* reload: an unpinned load verifies the store
        // against its own inventory, which any well-formed rewrite can satisfy.
        let artefact = PublicationArtefactV1::load_expected(root, identity.inventory_sha256())?;
        if artefact.manifest_sha256() != identity.manifest_sha256()
            || artefact.candidate_digest() != identity.candidate_digest()
            || artefact.inventory_sha256() != identity.inventory_sha256()
        {
            return Err(PublicationArtefactRefusalV1::of(
                PublicationArtefactRefusalKindV1::CorruptRecord,
                "expected-identity",
            ));
        }
        Ok(Self {
            artefact,
            identity: identity.clone(),
        })
    }

    /// The verified, reloaded artefact. Reading it is not serving it.
    #[must_use]
    pub const fn artefact(&self) -> &PublicationArtefactV1 {
        &self.artefact
    }

    /// The identity this store was verified against.
    #[must_use]
    pub const fn identity(&self) -> &SealedServingIdentityV1 {
        &self.identity
    }
}

/// Whether the artefact's own decided visibility agrees with the resolver's answer.
///
/// A missing claim is not a claim: when the artefact retained no decided visibility, or when the two disagree, the
/// answer cannot be reconciled and must refuse rather than pick one of them.
fn visibility_agrees(visibility: Option<&str>, resolved_unlisted: bool) -> bool {
    match visibility {
        Some("public") => !resolved_unlisted,
        Some("unlisted") => resolved_unlisted,
        _ => false,
    }
}

/// The rendered visibility a Page declares must be the visibility the inventory required for it.
///
/// Extracted from the assembly rather than restated, so the validation `from_candidate` performs on a real candidate is
/// the same code a fixture can be pointed at. Neither value is derived from the other here: one comes from the
/// candidate's own projected facts and the other from the validated ledger, and the only accepted relation is equality.
fn require_rendered_visibility_v1(
    rendered: RepresentationVisibilityV1,
    required: RepresentationVisibilityV1,
    token: &str,
) -> Result<(), PublicationArtefactRefusalV1> {
    if rendered == required {
        return Ok(());
    }
    Err(PublicationArtefactRefusalV1::of(
        PublicationArtefactRefusalKindV1::Incomplete,
        format!(
            "visibility:{token}:{}:{}",
            required.token(),
            rendered.token()
        ),
    ))
}

/// Answer a payload request under the same trusted request authority the Page path uses.
///
/// The resolver routes representations, not payload bytes, so the authority for a payload address is the artefact's own
/// emitted address set. The key is the address this resolution **validated** — its canonical origin and canonical path,
/// carried in the answer — never a caller-supplied URL and never a second reading of the request; it is matched whole:
/// an address the artefact does not emit is `NotFound`. `HEAD` resolves like `GET` and carries no body.
///
/// The artefact is only reachable through [`VerifiedServingArtefactV1`], so the bytes answered here are always the
/// bytes of a verified reload; the one reconciliation left to make is that the **resolver** deciding this address is
/// the ledger of the same revision.
#[must_use]
pub fn respond_payload_v1(
    authority: &VerifiedServingArtefactV1,
    resolver: &RequestResolverV1,
    request: &TrustedRequestV1,
) -> SealedResponseV1 {
    let artefact = authority.artefact();
    // The resolver that preflights this address must be the ledger of the very revision the caller verified. A resolver
    // built over another revision would decide an address this artefact never emitted, so it is refused as a seal
    // mismatch before its verdict is consulted — the same binding the Page path proves with `decision.source_digest()`.
    let decision = resolver.resolve(request);
    if decision.source_digest() != authority.identity().manifest_sha256() {
        return SealedResponseV1::SealMismatch;
    }
    // The preflight is the resolver's, not this boundary's: a malformed or unbound authority, an unsupported method
    // and every raw-path refusal reach the payload with the status routing would give them, before any lookup. Only
    // the route-level verdicts are not payload refusals — a payload address is deliberately not a route — and they
    // all stand for not-found, so the emitted set below is what answers for the address.
    if let Some(kind) = decision.refusal()
        && kind.status() != ResolutionStatusV1::NotFound
    {
        return SealedResponseV1::Refused {
            status: kind.status(),
        };
    }
    // The address is composed from the facts this resolution validated — its canonical origin and its canonical path —
    // and not from a second reading of the raw request. This boundary canonicalises nothing and decodes nothing: an
    // address it composed itself could disagree with the one routing validated, and then the payload map would be asked
    // about a target the resolver never decided.
    let Some(validated) = decision.validated_request() else {
        return SealedResponseV1::Refused {
            status: ResolutionStatusV1::BadRequest,
        };
    };
    let address = validated.address();
    let Some(media) = artefact.payload_at_url(&address) else {
        return SealedResponseV1::Refused {
            status: ResolutionStatusV1::NotFound,
        };
    };
    SealedResponseV1::Media(SealedMediaResponseV1 {
        url: address,
        mime: media.mime().to_owned(),
        bytes: if request.method() == RequestMethodV1::Get {
            media.bytes().to_vec()
        } else {
            Vec::new()
        },
        sha256: media.output_sha256(),
    })
}

/// One Page the artefact delivers, with everything a transport needs to answer it — and nothing more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedPageResponseV1 {
    url: String,
    visibility: Option<&'static str>,
    discoverable: bool,
    owner: String,
    content_type: &'static str,
    body: Vec<u8>,
    body_sha256: String,
    cache: CacheIntentV1,
}

impl SealedPageResponseV1 {
    /// The canonical URL this Page is delivered at.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The decided visibility of this representation, absent when the artefact retained no claim.
    #[must_use]
    pub fn visibility(&self) -> Option<&'static str> {
        self.visibility
    }

    /// Whether this Page appears in public discovery.
    #[must_use]
    pub const fn discoverable(&self) -> bool {
        self.discoverable
    }

    /// The qualified owner this Page is delivered for.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The exact media type a transport must declare.
    #[must_use]
    pub const fn content_type(&self) -> &'static str {
        self.content_type
    }

    /// The sealed body bytes. Empty for `HEAD`, which resolves like `GET` and carries none.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// The digest of the sealed body, whether or not this answer carries it.
    #[must_use]
    pub fn body_sha256(&self) -> &str {
        &self.body_sha256
    }

    /// The cache and `Vary` intent the resolver decided for this answer.
    #[must_use]
    pub const fn cache(&self) -> &CacheIntentV1 {
        &self.cache
    }
}

/// One retained payload the artefact delivers, with its own identity rather than a filename.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedMediaResponseV1 {
    url: String,
    mime: String,
    bytes: Vec<u8>,
    sha256: String,
}

impl SealedMediaResponseV1 {
    /// The exact address this payload is delivered at.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The canonical media type of the retained output.
    #[must_use]
    pub fn mime(&self) -> &str {
        &self.mime
    }

    /// The retained bytes, exactly as sealed. Empty for `HEAD`.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The digest of exactly those bytes.
    #[must_use]
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

/// What a transport must do with one request, as the resolver and the sealed artefact together decide it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SealedResponseV1 {
    /// A canonical Page, public or unlisted.
    Page(SealedPageResponseV1),
    /// A retained payload at its exact emitted address.
    Media(SealedMediaResponseV1),
    /// A correction the resolver decided, at the address it named, with the intent it decided.
    Redirect {
        /// The status the resolver assigned.
        status: ResolutionStatusV1,
        /// The address the resolver named.
        location: String,
        /// The cache and `Vary` intent decided for this correction.
        cache: CacheIntentV1,
    },
    /// A refusal carrying the resolver's own status. It never carries a `Location`.
    Refused {
        /// The status the resolver assigned.
        status: ResolutionStatusV1,
    },
    /// The artefact, the resolution and the identity a caller verified are not one sealed candidate.
    SealMismatch,
}

/// Answer one Page request by consuming the resolver's decision and the verified serving authority.
///
/// The resolver decided the status, the intent, the representation, its qualified owner, its unlisted state and the
/// cache semantics; the verified authority supplies the reloaded artefact — its body, the digest and its own decided
/// visibility — and the identity that reload was verified against. This function reconciles them and refuses whenever
/// they disagree:
///
/// * a resolver built over another revision than the verified manifest is a `SealMismatch`, never a best guess;
/// * a served representation the artefact does not deliver, or whose qualified owner or unlisted state does not match
///   the artefact's Page, is `NotFound` — so a missing or mismatched canonical claim refuses instead of defaulting;
/// * a correction is published only when its target is a Page the artefact delivers **and** that Page is public;
/// * every refusal keeps the resolver's own status, and `HEAD` resolves like `GET` with no body.
#[must_use]
pub fn respond_v1(
    authority: &VerifiedServingArtefactV1,
    resolver: &RequestResolverV1,
    request: &TrustedRequestV1,
) -> SealedResponseV1 {
    let artefact = authority.artefact();
    // The request is resolved **here**, by the authority that owns routing. A caller cannot hand in a decision of its
    // own, so a substituted `Serve`, `Redirect` or `Refuse` cannot be expressed through this API at all.
    let decision = resolver.resolve(request);
    if decision.source_digest() != authority.identity().manifest_sha256() {
        return SealedResponseV1::SealMismatch;
    }
    let carries_body = request.method() == RequestMethodV1::Get;
    match decision.intent() {
        ResolutionIntentV1::Serve(representation) => {
            let Some(page) = artefact.page(representation.canonical_url()) else {
                return SealedResponseV1::Refused {
                    status: ResolutionStatusV1::NotFound,
                };
            };
            let visibility = page.visibility().map(|decided| decided.token());
            // Address binding is the resolver's own decision, not a string comparison repeated here: a request whose
            // spelling the resolver normalises to this route is a legitimate `Serve`, and comparing raw request text
            // with the canonical URL would refuse exactly those authorised answers.
            if representation.owner().canonical_text() != page.owner()
                || !visibility_agrees(visibility, representation.is_unlisted())
            {
                return SealedResponseV1::Refused {
                    status: ResolutionStatusV1::NotFound,
                };
            }
            SealedResponseV1::Page(SealedPageResponseV1 {
                url: page.canonical_url().to_owned(),
                visibility,
                discoverable: visibility == Some("public"),
                owner: page.owner().to_owned(),
                content_type: "text/html; charset=utf-8",
                body: if carries_body {
                    page.html().to_vec()
                } else {
                    Vec::new()
                },
                body_sha256: page.html_sha256(),
                cache: decision.cache().clone(),
            })
        }
        ResolutionIntentV1::Redirect {
            location,
            representation,
            permanent,
        } => {
            // A representation-bearing correction, and a representation-free correction to a stored Page, must name a
            // public representation whose own resolution agrees with the claim. A **Site-base** correction names no
            // representation and no Page at all — it corrects an address to the base — so there is nothing to look up
            // and nothing to refuse; refusing it would make every base alias unusable.
            if let Some(page) = artefact.page(location) {
                let visibility = page.visibility().map(|decided| decided.token());
                // A correction is an answer about one qualified owner's destination: the resolver's redirect
                // representation *is* the destination representation, so its owner and the stored Page's owner must be
                // the same owner, exactly as `Serve` requires. A representation-free base relay carries no owner and
                // stays untouched, and an alias or entry selection carries the selected representation's owner.
                if let Some(resolved) = representation.as_ref()
                    && resolved.owner().canonical_text() != page.owner()
                {
                    return SealedResponseV1::Refused {
                        status: ResolutionStatusV1::NotFound,
                    };
                }
                let resolved_unlisted = representation
                    .as_ref()
                    .map_or(visibility != Some("public"), |resolved| {
                        resolved.is_unlisted()
                    });
                if !visibility_agrees(visibility, resolved_unlisted) || resolved_unlisted {
                    return SealedResponseV1::Refused {
                        status: ResolutionStatusV1::NotFound,
                    };
                }
            } else if representation.is_some() {
                // A representation was selected but nothing is stored at its address: never a redirect.
                return SealedResponseV1::Refused {
                    status: ResolutionStatusV1::NotFound,
                };
            }
            SealedResponseV1::Redirect {
                status: if *permanent {
                    ResolutionStatusV1::PermanentRedirect
                } else {
                    ResolutionStatusV1::TemporaryRedirect
                },
                location: location.clone(),
                cache: decision.cache().clone(),
            }
        }
        ResolutionIntentV1::Refuse(_) => SealedResponseV1::Refused {
            status: decision.status(),
        },
    }
}
