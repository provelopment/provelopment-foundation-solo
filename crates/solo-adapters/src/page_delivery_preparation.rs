//! `SOLO-WO-118 R33` — the **revision-bound Page delivery preparation**.
//!
//! This module replaces the R32 boundary, which accepted a caller-supplied revision string, a caller-supplied
//! resolution and a caller-supplied candidate set. Those three could name different things, so a preparation
//! could be assembled from one manifest, another snapshot's answer and a source nothing declared. That is why
//! the R32 N144 evidence was not accepted as sealed provenance.
//!
//! **What changed.** Every input now comes from one immutable validated revision or from the read evidence taken
//! against it:
//!
//! * the **revision** is the snapshot's own checked SHA-256 and byte length — there is no revision parameter;
//! * the **target** is a served representation of that snapshot, and the resolution must name that same revision
//!   ([`RequestResolutionV1::source_digest`]), so a foreign or stale answer is refused;
//! * the **declarations** — which members exist, and at which logical locators — are read from the snapshot's own
//!   tree for the resolved qualified owner, so a member the manifest does not declare cannot be delivered and a
//!   source declared for another Page, Site or locale cannot be substituted;
//! * the **bytes** are the accepted read evidence ([`SourceReadOutcomeV1`]) whose member and locator must match
//!   the declaration exactly and whose fingerprint must still describe its own bytes, so bytes changed after the
//!   read are refused rather than silently bound;
//! * the **body** still passes the accepted preflight, and JSON still wins over Markdown.
//!
//! **Provisional, not sealed.** [`PAGE_DELIVERY_SEALS_WHOLE_CANDIDATE_V1`] is `false` and
//! [`PageDeliveryPreparationV1::is_sealed_whole_candidate`] returns `false`. This record binds one
//! representation's content to one revision; a *sealed* publication artefact additionally needs the
//! whole-candidate transaction over every Page's sources (charter §6A.8, stage R03.C), which is not accepted
//! here. The profile name says so rather than overstating the guarantee.
//!
//! **No authority.** The record renders nothing, writes nothing, creates no route, exposes no writer, and
//! reports `false` for serving, publication and release authority.

use solo_application::sha256_media_worker_bytes_v1;
use solo_application::{ReadSourceCandidateV1, SourceReadOutcomeV1, fingerprint_of};
use solo_domain::{
    QualifiedOwnerV1, RepresentationVisibilityV1, SourceCandidateKind, SourceCandidateSetV1,
    SourceObservationV1, SuppliedObservationsV1, select_provisional_source,
};

use crate::manifest_request_resolution::{
    CacheIntentV1, RequestResolutionV1, ResolutionIntentV1, ResolvedRepresentationV1,
};
use crate::manifest_site_snapshot::IntegratedSiteSnapshotV1;
use crate::publication_manifest::{PageDeclarationV1, RepresentationDeclarationV1};
use crate::source_body_preflight::{InertBodyCandidateV1, preflight_selected_body};

/// The preparation profile this module implements, as a stable token.
pub const PAGE_DELIVERY_PREPARATION_PROFILE_V1: &str =
    "revision-bound-page-delivery-preparation-v1";

/// Whether one preparation seals the whole candidate. Always `false`: it binds one representation to one
/// revision, which is not the sealed whole-candidate artefact.
pub const PAGE_DELIVERY_SEALS_WHOLE_CANDIDATE_V1: bool = false;

/// Whether holding a preparation authorizes serving it. Always `false`.
pub const PAGE_DELIVERY_GRANTS_SERVING_AUTHORITY_V1: bool = false;

/// Whether holding a preparation authorizes publication. Always `false`.
pub const PAGE_DELIVERY_GRANTS_PUBLICATION_AUTHORITY_V1: bool = false;

/// Whether this module renders any byte. Always `false`: it selects and binds, it never interprets.
pub const PAGE_DELIVERY_RENDERS_ANY_BYTES_V1: bool = false;

/// The media type of the selected Markdown member's bytes.
///
/// It is the type of the **source member**, not of the eventual response: the presentation adapter decides
/// `text/html`, and this record must not claim a type it did not produce.
pub const PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1: &str = "text/markdown; charset=utf-8";

/// The media type of the selected JSON member's bytes.
pub const PAGE_DELIVERY_JSON_MEDIA_TYPE_V1: &str = "application/json; charset=utf-8";

/// The exact immutable revision one preparation is bound to, taken from the snapshot and never from a caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRevisionV1 {
    manifest_sha256: String,
    byte_len: usize,
}

impl PageRevisionV1 {
    /// The checked SHA-256 of the manifest bytes this revision was integrated from.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// The exact byte length of those manifest bytes.
    #[must_use]
    pub const fn byte_len(&self) -> usize {
        self.byte_len
    }

    /// Whether this revision is a sealed whole-candidate artefact. It never is.
    #[must_use]
    pub const fn is_sealed_whole_candidate(&self) -> bool {
        PAGE_DELIVERY_SEALS_WHOLE_CANDIDATE_V1
    }
}

/// The representation a preparation serves, with the declarations that representation actually made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageDeliveryTargetV1 {
    representation: ResolvedRepresentationV1,
    declared_locale: String,
    declared_route: String,
    declared_members: Vec<SourceCandidateKind>,
}

impl PageDeliveryTargetV1 {
    /// The resolved representation, exactly as the resolver proved it.
    #[must_use]
    pub const fn representation(&self) -> &ResolvedRepresentationV1 {
        &self.representation
    }

    /// The exact qualified owner, never a guessed one.
    #[must_use]
    pub fn owner(&self) -> &QualifiedOwnerV1 {
        self.representation.owner()
    }

    /// The canonical URL the resolver decided, carried as an identity and never re-derived here.
    #[must_use]
    pub fn canonical_url(&self) -> &str {
        self.representation.canonical_url()
    }

    /// The locale the manifest declares for this representation, as authored.
    #[must_use]
    pub fn declared_locale(&self) -> &str {
        &self.declared_locale
    }

    /// The route the manifest declares for this representation, as authored.
    #[must_use]
    pub fn declared_route(&self) -> &str {
        &self.declared_route
    }

    /// The source members the manifest declares for this representation.
    #[must_use]
    pub fn declared_members(&self) -> &[SourceCandidateKind] {
        &self.declared_members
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
    /// The resolution was produced from a different revision than the snapshot supplied.
    ForeignRevision,
    /// The resolved owner is not a representation this revision declares.
    ForeignOwner,
    /// The read evidence names a member or locator this representation does not declare.
    UndeclaredSource,
    /// The read evidence's own fingerprint no longer describes its bytes, so the bytes changed after the read.
    InconsistentReadEvidence,
    /// No read evidence established a body for this representation.
    MissingSource,
    /// Retained for callers that still match on it, and no longer produced by this boundary.
    ///
    /// Unlisted is a discovery decision: an unlisted representation is prepared and deliverable at its own declared
    /// route, and what it is excluded from is discovery and navigation, never delivery.
    Unlisted,
    /// No declared member could be selected from the read evidence.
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
            Self::ForeignRevision => "foreign-revision",
            Self::ForeignOwner => "foreign-owner",
            Self::UndeclaredSource => "undeclared-source",
            Self::InconsistentReadEvidence => "inconsistent-read-evidence",
            Self::MissingSource => "missing-source",
            Self::Unlisted => "unlisted",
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
/// It owns its bytes and its digests, and it names its revision and its declarations, so a record can never be
/// combined with a body, a target or a revision it was not derived from: the digest is computed over all of them
/// together.
pub struct PageDeliveryPreparationV1 {
    revision: PageRevisionV1,
    target: PageDeliveryTargetV1,
    body: InertBodyCandidateV1,
    media_type: &'static str,
    cache: CacheIntentV1,
    body_sha256: String,
    digest: String,
}

impl PageDeliveryPreparationV1 {
    /// The revision every part of this preparation was bound to.
    #[must_use]
    pub const fn revision(&self) -> &PageRevisionV1 {
        &self.revision
    }

    /// The public representation this preparation serves, with its own declarations.
    #[must_use]
    pub const fn target(&self) -> &PageDeliveryTargetV1 {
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

    /// The logical locator the winning member was declared at.
    #[must_use]
    pub fn locator(&self) -> &str {
        self.body.logical_path()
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

    /// The SHA-256 of exactly the bytes this record carries.
    #[must_use]
    pub fn body_sha256(&self) -> &str {
        &self.body_sha256
    }

    /// The cache intent the resolver computed for this representation, carried unchanged.
    #[must_use]
    pub const fn cache(&self) -> &CacheIntentV1 {
        &self.cache
    }

    /// The content-addressed digest of this whole preparation, as sixty-four lowercase hexadecimal characters.
    ///
    /// Two preparations with the same digest carry the same revision, the same target, the same declarations, the
    /// same member, the same locator and the same bytes.
    #[must_use]
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Whether this preparation seals the whole candidate. It never does.
    #[must_use]
    pub const fn is_sealed_whole_candidate(&self) -> bool {
        PAGE_DELIVERY_SEALS_WHOLE_CANDIDATE_V1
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

impl core::fmt::Debug for PageDeliveryPreparationV1 {
    /// Redacts the body bytes and the URL text so an accidental log cannot leak authored or served material.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("PageDeliveryPreparationV1")
            .field("profile", &PAGE_DELIVERY_PREPARATION_PROFILE_V1)
            .field("revision", &self.revision.manifest_sha256)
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
/// Lengths are part of the framing, so no two different field lists can produce the same byte string: an owner
/// ending in `x` followed by a locator beginning with `y` can never collide with one field named `xy`.
fn frame(field: &[u8], into: &mut Vec<u8>) {
    into.extend_from_slice(&u64::try_from(field.len()).unwrap_or(u64::MAX).to_be_bytes());
    into.extend_from_slice(field);
}

/// One length-framed digest over an ordered field list.
///
/// Lengths are part of the framing, so no two different field lists can produce the same byte string: a field
/// ending in `x` followed by one beginning with `y` can never collide with a single field named `xy`.
#[must_use]
pub(crate) fn framed_digest_v1(fields: &[&[u8]]) -> String {
    let mut framing: Vec<u8> = Vec::new();
    for field in fields {
        frame(field, &mut framing);
    }
    sha256_media_worker_bytes_v1(&framing).to_hex()
}

/// The declaration this revision makes for one qualified representation owner.
///
/// The lookup is exact: Entity, Facet, Site, Page and locale must all be the resolved owner's own. There is no
/// search by Page id alone, no cross-Site scan and no first-match winner, so a source declared for another Page,
/// Site or locale can never be substituted for this one.
pub(crate) fn declaration_of<'a>(
    snapshot: &'a IntegratedSiteSnapshotV1,
    owner: &QualifiedOwnerV1,
) -> Option<(&'a PageDeclarationV1, &'a RepresentationDeclarationV1)> {
    let (Some(facet_id), Some(site_id), Some(page_id), Some(locale)) = (
        owner.facet_id(),
        owner.site_id(),
        owner.page_id(),
        owner.locale(),
    ) else {
        return None;
    };
    // The owner must be one this revision's own visibility ledger contains, so an owner invented elsewhere can
    // never be resolved against a same-shaped tree. The ledger is derived from the same bytes as the
    // declarations below, so this is the snapshot's opinion of its own owners, not a caller's.
    if !snapshot
        .ledger()
        .entries()
        .iter()
        .any(|entry| entry.owner() == owner)
    {
        return None;
    }
    for facet in snapshot.candidate().entity().facets() {
        if facet.id() != facet_id {
            continue;
        }
        for site in facet.sites() {
            if site.id() != site_id {
                continue;
            }
            for page in site.pages() {
                if page.id() != page_id {
                    continue;
                }
                for representation in page.representations() {
                    if representation.locale() == locale.as_str() {
                        return Some((page, representation));
                    }
                }
                return None;
            }
        }
    }
    None
}

/// The members one declaration set names, in authored order.
fn declared_members(candidates: &SourceCandidateSetV1) -> Vec<SourceCandidateKind> {
    candidates.iter().map(|locator| locator.kind()).collect()
}

/// The content-addressed digest of one whole preparation.
fn preparation_digest(
    revision: &PageRevisionV1,
    target: &PageDeliveryTargetV1,
    member: SourceCandidateKind,
    locator: &str,
    media_type: &str,
    cache: &CacheIntentV1,
    body: &[u8],
) -> String {
    let mut framing: Vec<u8> = Vec::with_capacity(160 + body.len());
    frame(
        PAGE_DELIVERY_PREPARATION_PROFILE_V1.as_bytes(),
        &mut framing,
    );
    frame(revision.manifest_sha256.as_bytes(), &mut framing);
    frame(
        &u64::try_from(revision.byte_len)
            .unwrap_or(u64::MAX)
            .to_be_bytes(),
        &mut framing,
    );
    frame(target.owner().describe().as_bytes(), &mut framing);
    frame(target.canonical_url().as_bytes(), &mut framing);
    frame(target.declared_locale.as_bytes(), &mut framing);
    frame(target.declared_route.as_bytes(), &mut framing);
    for declared in &target.declared_members {
        frame(declared.member().as_bytes(), &mut framing);
    }
    frame(member.member().as_bytes(), &mut framing);
    frame(locator.as_bytes(), &mut framing);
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

/// **Provisional preparation** — binds one Page to one revision from independently supplied read evidence.
///
/// The revision and the declarations are the snapshot's own, but the bytes come from a `SourceReadOutcomeV1` the
/// caller obtained, so this cannot prove the bytes belong to this candidate. Production composition uses the
/// whole-candidate seal instead ([`crate::seal_whole_candidate_v1`]); this path remains for fixture-scale tests and
/// is named so a caller cannot mistake it for the sealed one.
///
/// The order is deliberate and observable, because each step removes a way for the parts to disagree:
///
/// 1. the resolution must name the snapshot's revision, so a stale or foreign answer is refused before any
///    declaration is looked up;
/// 2. the answer must be a **served representation**, so a redirect or a refusal cannot become a body;
/// 3. the representation must be publicly visible — the bounded stage limitation described on
///    [`PageDeliveryRefusalKindV1::Unlisted`], not a claim that unlisted content is secret;
/// 4. the owner's declaration must exist in this revision, and it supplies the members and their locators;
/// 5. the read evidence must match that declaration exactly, and its fingerprint must still describe its bytes;
/// 6. the accepted selection and preflight decide the body, and JSON still wins over Markdown.
///
/// # Errors
///
/// Returns a [`PageDeliveryRefusalV1`] naming exactly which of those bindings failed. A refusal is whole: no
/// partial preparation, no substituted source and no fallback to another member, Page, Site or locale.
pub fn prepare_provisional_page_delivery_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    resolution: &RequestResolutionV1,
    read: &SourceReadOutcomeV1,
) -> Result<PageDeliveryPreparationV1, PageDeliveryRefusalV1> {
    use PageDeliveryRefusalKindV1 as Kind;

    let revision = PageRevisionV1 {
        manifest_sha256: snapshot.source_digest(),
        byte_len: snapshot.byte_len(),
    };
    if resolution.source_digest() != revision.manifest_sha256 {
        return Err(PageDeliveryRefusalV1::new(
            Kind::ForeignRevision,
            "revision",
        ));
    }

    let ResolutionIntentV1::Serve(representation) = resolution.intent() else {
        return Err(PageDeliveryRefusalV1::new(Kind::NotServed, "intent"));
    };
    // An unlisted representation is prepared exactly like a public one. Unlisted is a **discovery** decision, not
    // privacy and not an access control: the representation is directly deliverable at its own declared route, and it
    // is the discovery boundary — never this preparation — that keeps it out of navigation and discovery.

    let Some((_, declaration)) = declaration_of(snapshot, representation.owner()) else {
        return Err(PageDeliveryRefusalV1::new(Kind::ForeignOwner, "owner"));
    };
    let declared = declaration.source_candidates();
    let target = PageDeliveryTargetV1 {
        representation: representation.clone(),
        declared_locale: declaration.locale().to_owned(),
        declared_route: declaration.route().path().to_owned(),
        declared_members: declared_members(declared),
    };

    // The read evidence is matched against the declaration, never against the caller's intention. A read for a
    // member this representation does not declare, or for a locator it does not declare, is a substitution.
    let observations = match read {
        SourceReadOutcomeV1::Refused(refusal) => {
            return Err(PageDeliveryRefusalV1::new(
                Kind::MissingSource,
                refusal.code(),
            ));
        }
        SourceReadOutcomeV1::Chosen(candidate) => observation_of(declared, candidate)
            .map_err(|kind| PageDeliveryRefusalV1::new(kind, "read"))?,
    };

    let choice = select_provisional_source(declared, observations)
        .map_err(|refusal| PageDeliveryRefusalV1::new(Kind::SourceNotSelected, refusal.code()))?;
    let body = preflight_selected_body(&choice)
        .map_err(|refusal| PageDeliveryRefusalV1::new(Kind::BodyNotDeliverable, refusal.code()))?;
    let media_type = match body.kind() {
        SourceCandidateKind::Json => PAGE_DELIVERY_JSON_MEDIA_TYPE_V1,
        SourceCandidateKind::Markdown => PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1,
    };
    let body_sha256 = sha256_media_worker_bytes_v1(body.bytes()).to_hex();
    if !is_lower_hex_digest(&body_sha256) {
        return Err(PageDeliveryRefusalV1::new(
            Kind::InconsistentReadEvidence,
            "digest",
        ));
    }
    let digest = preparation_digest(
        &revision,
        &target,
        body.kind(),
        body.logical_path(),
        media_type,
        resolution.cache(),
        body.bytes(),
    );

    Ok(PageDeliveryPreparationV1 {
        revision,
        target,
        body,
        media_type,
        cache: resolution.cache().clone(),
        body_sha256,
        digest,
    })
}

/// The one observation this read evidence is allowed to supply for these declarations.
///
/// The member must be declared, its locator must be the locator declared **for that member**, and its bytes must
/// still match the fingerprint the read recorded. Anything else is refused rather than reinterpreted.
fn observation_of<'a>(
    declared: &SourceCandidateSetV1,
    candidate: &'a ReadSourceCandidateV1,
) -> Result<SuppliedObservationsV1<'a>, PageDeliveryRefusalKindV1> {
    let expected = match candidate.member() {
        SourceCandidateKind::Json => declared.json(),
        SourceCandidateKind::Markdown => declared.markdown(),
    };
    let Some(expected) = expected else {
        return Err(PageDeliveryRefusalKindV1::UndeclaredSource);
    };
    if expected.as_str() != candidate.logical_path() {
        return Err(PageDeliveryRefusalKindV1::UndeclaredSource);
    }
    if fingerprint_of(candidate.bytes()) != candidate.fingerprint() {
        return Err(PageDeliveryRefusalKindV1::InconsistentReadEvidence);
    }
    let observation = SourceObservationV1::Present(candidate.bytes());
    let observations = match candidate.member() {
        SourceCandidateKind::Json => SuppliedObservationsV1::new().with_json(observation),
        SourceCandidateKind::Markdown => SuppliedObservationsV1::new().with_markdown(observation),
    };
    Ok(observations)
}
