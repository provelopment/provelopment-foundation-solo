//! `SOLO-WO-118 R32` — the sealed Page **delivery-preparation** record.
//!
//! This is the bounded step after the accepted request resolver and the accepted source read. It binds one
//! **served** resolution, one **sealed revision digest**, one deterministically selected source member and its
//! already preflighted bytes into a single immutable, content-addressed record. It is deliberately **not** a
//! publisher, a renderer or a server:
//!
//! * it creates no route, host, sitemap entry or discovery document — the canonical URL it carries is the one
//!   the resolver already decided, kept as an identity, never derived here;
//! * it writes nothing: the body bytes are an in-memory copy that came from the accepted preflight;
//! * it renders nothing: there is no HTML, no template and no Markdown interpretation here, so no
//!   presentation profile is invented;
//! * it exposes no writer and no store, so no caller can overwrite a source, a previous preparation or a
//!   served byte;
//! * it carries no serving, publication or release authority
//!   ([`PAGE_DELIVERY_GRANTS_SERVING_AUTHORITY_V1`] and [`PAGE_DELIVERY_GRANTS_PUBLICATION_AUTHORITY_V1`] are
//!   both `false`).
//!
//! **What it does prove.** That for one exact revision and one exact public representation, the body a future
//! delivery step would carry is fully determined: which declared member won (JSON before Markdown, absence of
//! JSON the only thing that permits Markdown), the exact bytes that won, the media type of those bytes, the
//! canonical URL and visibility the resolver proved, the cache intent it computed, and a content-addressed
//! digest over all of it. Two callers holding the same digest hold the same delivery.
//!
//! **What it does not prove.** Content correctness beyond the accepted preflight, Markdown or JSON rendering,
//! the presentation profile, properties, graphics, navigation, response status lines, headers, a listening
//! socket, activation, or that any byte reached a client. Stages 04/05/07 own those, and this record claims
//! none of them.

use solo_application::sha256_media_worker_bytes_v1;
use solo_domain::{
    RepresentationVisibilityV1, SourceCandidateKind, SourceCandidateSetV1, SuppliedObservationsV1,
    select_provisional_source,
};

use crate::manifest_request_resolution::{
    CacheIntentV1, RequestResolutionV1, ResolutionIntentV1, ResolvedRepresentationV1,
};
use crate::source_body_preflight::{InertBodyCandidateV1, preflight_selected_body};

/// The preparation profile this module implements, as a stable token.
pub const PAGE_DELIVERY_PREPARATION_PROFILE_V1: &str = "sealed-page-delivery-preparation-v1";

/// Whether holding a preparation authorizes serving it. Always `false`.
pub const PAGE_DELIVERY_GRANTS_SERVING_AUTHORITY_V1: bool = false;

/// Whether holding a preparation authorizes publication. Always `false`.
pub const PAGE_DELIVERY_GRANTS_PUBLICATION_AUTHORITY_V1: bool = false;

/// Whether this module renders any byte. Always `false`: it selects and binds, it never interprets.
pub const PAGE_DELIVERY_RENDERS_ANY_BYTES_V1: bool = false;

/// The media type of the selected Markdown member's bytes.
///
/// It is the type of the **source member**, not of the eventual response: a future rendering stage decides
/// `text/html`, and this record must not claim a type it did not produce.
pub const PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1: &str = "text/markdown; charset=utf-8";

/// The media type of the selected JSON member's bytes.
pub const PAGE_DELIVERY_JSON_MEDIA_TYPE_V1: &str = "application/json; charset=utf-8";

/// The exact qualified representation one preparation is bound to, as the resolver proved it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedPageTargetV1 {
    representation: ResolvedRepresentationV1,
}

impl SealedPageTargetV1 {
    /// The resolved representation this preparation serves, exactly as the resolver proved it.
    #[must_use]
    pub const fn representation(&self) -> &ResolvedRepresentationV1 {
        &self.representation
    }

    /// The exact qualified owner, never a guessed one.
    #[must_use]
    pub fn owner(&self) -> &solo_domain::QualifiedOwnerV1 {
        self.representation.owner()
    }

    /// The canonical URL the resolver decided, carried as an identity and never re-derived here.
    #[must_use]
    pub fn canonical_url(&self) -> &str {
        self.representation.canonical_url()
    }

    /// Whether the representation is publicly visible.
    #[must_use]
    pub const fn visibility(&self) -> RepresentationVisibilityV1 {
        if self.representation.is_unlisted() {
            RepresentationVisibilityV1::Unlisted
        } else {
            RepresentationVisibilityV1::Public
        }
    }
}

/// Why one preparation was refused.
///
/// Every variant refuses the whole preparation: no partial record, no repaired body and no second candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageDeliveryRefusalKindV1 {
    /// The resolution is not a served representation, so there is no body to prepare.
    NotServed,
    /// The representation is unlisted, so it is not publicly deliverable.
    Unlisted,
    /// The revision digest is not sixty-four lowercase hexadecimal characters.
    RevisionInvalid,
    /// No declared member could be selected from the supplied observations.
    SourceNotSelected,
    /// The selected member's bytes failed the accepted body preflight.
    BodyNotDeliverable,
}

impl PageDeliveryRefusalKindV1 {
    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::NotServed => "not-served",
            Self::Unlisted => "unlisted",
            Self::RevisionInvalid => "revision-invalid",
            Self::SourceNotSelected => "source-not-selected",
            Self::BodyNotDeliverable => "body-not-deliverable",
        }
    }
}

/// One refused preparation: a closed kind plus the underlying reason's own safe token.
///
/// The detail is a token, never an authored path, locale, label or byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageDeliveryRefusalV1 {
    kind: PageDeliveryRefusalKindV1,
    detail: &'static str,
}

impl PageDeliveryRefusalV1 {
    const fn new(kind: PageDeliveryRefusalKindV1, detail: &'static str) -> Self {
        Self { kind, detail }
    }

    /// The closed refusal kind.
    #[must_use]
    pub const fn kind(&self) -> PageDeliveryRefusalKindV1 {
        self.kind
    }

    /// The underlying reason's safe token.
    #[must_use]
    pub const fn detail(&self) -> &'static str {
        self.detail
    }

    /// The stable, safe diagnostic token of the kind.
    #[must_use]
    pub const fn token(&self) -> &'static str {
        self.kind.token()
    }
}

impl core::fmt::Display for PageDeliveryRefusalV1 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.kind.token(), self.detail)
    }
}

/// One immutable, content-addressed Page delivery preparation.
///
/// It owns its bytes and its digests, and it names its revision, so a record can never be combined with a body
/// or a target from another revision: the digest is computed over all four facts together.
pub struct SealedPageDeliveryV1 {
    revision_digest: String,
    target: SealedPageTargetV1,
    body: InertBodyCandidateV1,
    media_type: &'static str,
    cache: CacheIntentV1,
    digest: String,
}

impl SealedPageDeliveryV1 {
    /// The sealed revision digest every part of this record was bound to.
    #[must_use]
    pub fn revision_digest(&self) -> &str {
        &self.revision_digest
    }

    /// The public representation this delivery serves.
    #[must_use]
    pub const fn target(&self) -> &SealedPageTargetV1 {
        &self.target
    }

    /// The selected body, copied from the accepted preflight.
    #[must_use]
    pub const fn body(&self) -> &InertBodyCandidateV1 {
        &self.body
    }

    /// Which declared member won.
    #[must_use]
    pub const fn member(&self) -> SourceCandidateKind {
        self.body.kind()
    }

    /// The media type of the bytes this record carries: the *source* member's, never the response's.
    #[must_use]
    pub const fn media_type(&self) -> &'static str {
        self.media_type
    }

    /// How many body bytes this record carries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.body.len()
    }

    /// Whether the body is empty. It never is: the accepted preflight refuses empty bodies.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.body.is_empty()
    }

    /// The cache intent the resolver computed for this representation.
    ///
    /// It is carried unchanged, so a delivery step cannot invent a shareability policy of its own.
    #[must_use]
    pub const fn cache(&self) -> &CacheIntentV1 {
        &self.cache
    }

    /// The content-addressed digest of this whole record, as sixty-four lowercase hexadecimal characters.
    ///
    /// Two records with the same digest carry the same revision, the same target, the same member and the same
    /// bytes. A caller holding it holds the delivery, and nothing more.
    #[must_use]
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Whether this record authorizes serving. It never does.
    #[must_use]
    pub const fn is_serving_authorized(&self) -> bool {
        PAGE_DELIVERY_GRANTS_SERVING_AUTHORITY_V1
    }

    /// Whether this record authorizes publication. It never does.
    #[must_use]
    pub const fn is_publication_authorized(&self) -> bool {
        PAGE_DELIVERY_GRANTS_PUBLICATION_AUTHORITY_V1
    }

    /// Whether this record is a rendered response. It never is.
    #[must_use]
    pub const fn is_rendered_response(&self) -> bool {
        PAGE_DELIVERY_RENDERS_ANY_BYTES_V1
    }
}

impl core::fmt::Debug for SealedPageDeliveryV1 {
    /// Redacts the body bytes and the URL text so an accidental log cannot leak authored or served material.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("SealedPageDeliveryV1")
            .field("profile", &PAGE_DELIVERY_PREPARATION_PROFILE_V1)
            .field("revision", &self.revision_digest)
            .field("owner", &self.target.owner().describe())
            .field("member", &self.body.kind().member())
            .field("media_type", &self.media_type)
            .field("len", &self.body.len())
            .field("digest", &self.digest)
            .finish_non_exhaustive()
    }
}

/// Whether one digest text is sixty-four lowercase hexadecimal characters.
///
/// It is checked rather than normalised: a lenient spelling would let two textual claims name one digest.
fn is_lower_hex_digest(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// One length-prefixed field of the digest framing.
///
/// Lengths are part of the framing, so no two different field lists can produce the same byte string: an
/// owner ending in `x` followed by a member named `y` can never collide with one owner named `xy`.
fn frame(field: &[u8], into: &mut Vec<u8>) {
    into.extend_from_slice(&u64::try_from(field.len()).unwrap_or(u64::MAX).to_be_bytes());
    into.extend_from_slice(field);
}

/// The content-addressed digest of one whole preparation.
fn delivery_digest(
    revision_digest: &str,
    target: &SealedPageTargetV1,
    member: SourceCandidateKind,
    media_type: &str,
    cache: &CacheIntentV1,
    body: &[u8],
) -> String {
    let mut framing: Vec<u8> = Vec::with_capacity(128 + body.len());
    frame(
        PAGE_DELIVERY_PREPARATION_PROFILE_V1.as_bytes(),
        &mut framing,
    );
    frame(revision_digest.as_bytes(), &mut framing);
    frame(target.owner().describe().as_bytes(), &mut framing);
    frame(target.canonical_url().as_bytes(), &mut framing);
    frame(member.member().as_bytes(), &mut framing);
    frame(media_type.as_bytes(), &mut framing);
    let mut policy = Vec::new();
    for field in cache.cache_key() {
        frame(field.token().as_bytes(), &mut policy);
    }
    for header in cache.vary_headers() {
        frame(header.field_name().as_bytes(), &mut policy);
    }
    policy.push(u8::from(cache.is_shareable()));
    policy.push(u8::from(cache.is_permanent()));
    policy.push(u8::from(cache.consulted_saved_preference()));
    frame(&policy, &mut framing);
    frame(body, &mut framing);
    sha256_media_worker_bytes_v1(&framing).to_hex()
}

/// Prepares one sealed Page delivery from an already accepted resolution and an already read source set.
///
/// # Errors
///
/// Returns a [`PageDeliveryRefusalV1`] when the resolution is a redirect or a refusal ([`NotServed`]), when the
/// representation is unlisted ([`Unlisted`]) — unlisted content is reachable but never publicly deliverable —
/// when the revision digest is not canonical lowercase hexadecimal ([`RevisionInvalid`]), when the declared
/// members cannot be selected deterministically ([`SourceNotSelected`]) or when the winning bytes fail the
/// accepted body preflight ([`BodyNotDeliverable`]).
///
/// [`NotServed`]: PageDeliveryRefusalKindV1::NotServed
/// [`Unlisted`]: PageDeliveryRefusalKindV1::Unlisted
/// [`RevisionInvalid`]: PageDeliveryRefusalKindV1::RevisionInvalid
/// [`SourceNotSelected`]: PageDeliveryRefusalKindV1::SourceNotSelected
/// [`BodyNotDeliverable`]: PageDeliveryRefusalKindV1::BodyNotDeliverable
pub fn prepare_sealed_page_delivery_v1(
    revision_digest: &str,
    resolution: &RequestResolutionV1,
    candidates: &SourceCandidateSetV1,
    observations: SuppliedObservationsV1<'_>,
) -> Result<SealedPageDeliveryV1, PageDeliveryRefusalV1> {
    use PageDeliveryRefusalKindV1 as Kind;

    if !is_lower_hex_digest(revision_digest) {
        return Err(PageDeliveryRefusalV1::new(
            Kind::RevisionInvalid,
            "revision",
        ));
    }

    // Only a served representation has a body. A 302, a 308 or a refusal is the resolver's answer and the
    // preparation step cannot turn one into a delivery.
    let ResolutionIntentV1::Serve(representation) = resolution.intent() else {
        return Err(PageDeliveryRefusalV1::new(Kind::NotServed, "intent"));
    };
    if representation.is_unlisted() {
        return Err(PageDeliveryRefusalV1::new(Kind::Unlisted, "visibility"));
    }

    let choice = select_provisional_source(candidates, observations)
        .map_err(|refusal| PageDeliveryRefusalV1::new(Kind::SourceNotSelected, refusal.code()))?;
    let body = preflight_selected_body(&choice)
        .map_err(|refusal| PageDeliveryRefusalV1::new(Kind::BodyNotDeliverable, refusal.code()))?;
    let media_type = match body.kind() {
        SourceCandidateKind::Json => PAGE_DELIVERY_JSON_MEDIA_TYPE_V1,
        SourceCandidateKind::Markdown => PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1,
    };

    let target = SealedPageTargetV1 {
        representation: representation.clone(),
    };
    let digest = delivery_digest(
        revision_digest,
        &target,
        body.kind(),
        media_type,
        resolution.cache(),
        body.bytes(),
    );

    Ok(SealedPageDeliveryV1 {
        revision_digest: revision_digest.to_owned(),
        target,
        body,
        media_type,
        cache: resolution.cache().clone(),
        digest,
    })
}
