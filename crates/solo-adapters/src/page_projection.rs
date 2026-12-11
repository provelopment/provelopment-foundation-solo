//! `SOLO-WO-118 R33` — the **minimal qualified Page projection and Markdown presentation slice**.
//!
//! This is the smallest honest vertical step from a selected, declared source to real HTML bytes, and it is
//! deliberately thin at every boundary it does not own:
//!
//! * **facts** come only from the revision: the qualified owner, the declared Site and Page labels, the declared
//!   locale, the addressing facts the resolver proved and the cache intent it computed. The schema-2.0.0 tree keeps
//!   authored `properties` **inert**, so this projection exposes their count and refuses to invent values: a
//!   property projection needs the accepted property validator to consume them, which is not wired for this schema
//!   version. Nothing here guesses a title, a description, an image or a colour.
//! * **visibility** is the visibility the validated ledger decided for the representation's own canonical route,
//!   and it is propagated into the Page that renders: an unlisted representation renders at its own route with its
//!   own eligible media and gains no navigation, alternates, discovery entry or serving authority.
//! * **content** is the revision-bound preparation from [`crate::page_delivery_preparation`], so the bytes, the
//!   locator and the member are the declaration's own.
//! * **presentation** is the accepted Markdown profile from [`crate::markdown_profile`]: escaped structural HTML,
//!   generated anchors, validated links and no authored markup. A JSON body is refused rather than rendered,
//!   because the JSON module catalogue and its renderer are later work and a placeholder would be a fake renderer.
//!
//! Both digests are bound to the same immutable revision: the body digest over the selected bytes, and the rendered
//! digest over revision, canonical URL, language, title and the exact HTML. A caller can therefore tell whether two
//! rendered pages differ because the content changed or because the revision did.

use solo_application::{SourceReadOutcomeV1, sha256_media_worker_bytes_v1};
use solo_domain::{QualifiedOwnerV1, RepresentationVisibilityV1, SourceCandidateKind};

use crate::manifest_request_resolution::{CacheIntentV1, RequestResolutionV1};
use crate::manifest_route_ledger::RouteClaimLedgerV1;
use crate::manifest_site_snapshot::IntegratedSiteSnapshotV1;
use crate::markdown_profile::{MarkdownRenderContextV1, render_markdown_v1};
use crate::page_delivery_preparation::{
    PageDeliveryRefusalV1, framed_digest_v1, prepare_provisional_page_delivery_v1,
};

/// The projection profile this module implements, as a stable token.
pub const PAGE_PROJECTION_PROFILE_V1: &str = "minimal-qualified-page-projection-v1";

/// Whether a projected Page may be served. Always `false`: transport delivery is a later, separate step.
pub const PAGE_PROJECTION_GRANTS_SERVING_AUTHORITY_V1: bool = false;

/// Whether a projected Page may be published. Always `false`.
pub const PAGE_PROJECTION_GRANTS_PUBLICATION_AUTHORITY_V1: bool = false;

/// Whether this projection projects authored properties. It does, through the governed catalogue only: the v2 bridge
/// resolves the accepted registry, and only values the catalogue itself exposes as `public` become facts. An internal
/// value, a suppressed value and a value the author never selected never appear.
pub const PAGE_PROJECTION_PROJECTS_PROPERTIES_V1: bool = true;

/// Whether this projection renders JSON bodies. Always `false`: the module catalogue and its renderer are later work.
pub const PAGE_PROJECTION_RENDERS_JSON_BODIES_V1: bool = false;

/// Why one Page could not be projected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageProjectionRefusalKindV1 {
    /// The preparation this projection would render was refused.
    DeliveryRefused,
    /// The route ledger supplied does not describe this revision.
    ForeignRevision,
    /// The resolved representation has no address binding, so no origin could be projected.
    MissingBinding,
    /// The selected body is JSON, which this slice does not render.
    JsonBodyNotRendered,
    /// The selected Markdown body was refused by the accepted profile.
    MarkdownRefused,
    /// A named Entity asset could not be delivered, so the image is not bound to real bytes.
    ImageNotDelivered,
    /// The body names a direct Markdown image, which the governed media path does not support.
    DirectImageUnsupported,
    /// The media were prepared for a different representation owner.
    OwnerSubstitution,
    /// The media were read through a different Entity root than the sealed body.
    ForeignRoot,
    /// An eligible effective graphic has no approved media, so the page would silently drop it.
    MediaIncomplete,
    /// The media carry a role this page does not select.
    MediaForeignRole,
    /// An approved content key is not the accepted content-addressed shape.
    MediaReferenceInvalid,
    /// A derived media path collides with a route or alias the Site's own ledger already claims.
    MediaPathCollision,
    /// The delivery index was derived for a different Site binding than this Page's own.
    MediaSiteMismatch,
    /// Media exist for the role, but they name a different authored source than the page selected.
    MediaSourceMismatch,
    /// The governed property catalogue refused a declaration anywhere in this candidate.
    PropertyRefused,
}

impl PageProjectionRefusalKindV1 {
    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::DeliveryRefused => "delivery-refused",
            Self::ForeignRevision => "foreign-revision",
            Self::MissingBinding => "missing-binding",
            Self::JsonBodyNotRendered => "json-body-not-rendered",
            Self::MarkdownRefused => "markdown-refused",
            Self::ImageNotDelivered => "image-not-delivered",
            Self::DirectImageUnsupported => "direct-image-unsupported",
            Self::OwnerSubstitution => "owner-substitution",
            Self::ForeignRoot => "foreign-root",
            Self::MediaIncomplete => "media-incomplete",
            Self::MediaForeignRole => "media-foreign-role",
            Self::MediaReferenceInvalid => "media-reference-invalid",
            Self::MediaPathCollision => "media-path-collision",
            Self::MediaSiteMismatch => "media-site-mismatch",
            Self::MediaSourceMismatch => "media-source-mismatch",
            Self::PropertyRefused => "property-refused",
        }
    }
}

/// One refused projection: the closed kind and the underlying reason's own safe token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageProjectionRefusalV1 {
    kind: PageProjectionRefusalKindV1,
    detail: String,
}

impl PageProjectionRefusalV1 {
    fn new(kind: PageProjectionRefusalKindV1, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }

    /// The closed refusal kind.
    #[must_use]
    pub const fn kind(&self) -> PageProjectionRefusalKindV1 {
        self.kind
    }

    /// The underlying reason's safe token: a refusal token, a kind token and a source position.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl core::fmt::Display for PageProjectionRefusalV1 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.kind.token(), self.detail)
    }
}

impl From<PageDeliveryRefusalV1> for PageProjectionRefusalV1 {
    fn from(refusal: PageDeliveryRefusalV1) -> Self {
        Self::new(
            PageProjectionRefusalKindV1::DeliveryRefused,
            format!("{}:{}", refusal.token(), refusal.detail()),
        )
    }
}

/// The validated effective public facts of one representation, projected from its own revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualifiedPageFactsV1 {
    owner: QualifiedOwnerV1,
    site_label: String,
    page_label: String,
    locale: String,
    canonical_url: String,
    visibility: RepresentationVisibilityV1,
    seo_title: Option<String>,
    seo_description: Option<String>,
    contact_email: Option<String>,
    graphics: Vec<ProjectedGraphicV1>,
    locations: Vec<ProjectedLocationFactV1>,
}

impl QualifiedPageFactsV1 {
    /// The exact qualified representation owner.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        &self.owner
    }

    /// The declared Site display label.
    #[must_use]
    pub fn site_label(&self) -> &str {
        &self.site_label
    }

    /// The declared Page display label.
    #[must_use]
    pub fn page_label(&self) -> &str {
        &self.page_label
    }

    /// The authored locale of this representation.
    #[must_use]
    pub fn locale(&self) -> &str {
        &self.locale
    }

    /// The canonical URL the resolver proved for this representation.
    #[must_use]
    pub fn canonical_url(&self) -> &str {
        &self.canonical_url
    }

    /// The visibility the resolver proved.
    #[must_use]
    pub const fn visibility(&self) -> RepresentationVisibilityV1 {
        self.visibility
    }

    /// The validated effective public SEO title, when the governed catalogue yields one.
    #[must_use]
    pub fn seo_title(&self) -> Option<&str> {
        self.seo_title.as_deref()
    }

    /// The validated effective public SEO description, when the governed catalogue yields one.
    #[must_use]
    pub fn seo_description(&self) -> Option<&str> {
        self.seo_description.as_deref()
    }

    /// The validated effective public contact mailbox, when the governed catalogue yields one.
    #[must_use]
    pub fn contact_email(&self) -> Option<&str> {
        self.contact_email.as_deref()
    }

    /// The validated effective public graphic selections, by role, with their Entity asset references.
    #[must_use]
    pub fn graphics(&self) -> &[ProjectedGraphicV1] {
        &self.graphics
    }

    /// The validated effective public location facts, in effective order.
    #[must_use]
    pub fn locations(&self) -> &[ProjectedLocationFactV1] {
        &self.locations
    }

    /// The number of validated effective public facts this projection carries.
    ///
    /// It counts facts that survived the governed catalogue's own exposure and suppression rules — never a private
    /// value, a default the author did not select, or an internal provenance record.
    #[must_use]
    pub fn effective_fact_count(&self) -> usize {
        usize::from(self.seo_title.is_some())
            + usize::from(self.seo_description.is_some())
            + usize::from(self.contact_email.is_some())
            + self.graphics.len()
            + self.locations.len()
    }
}

/// One projected Page: its facts, its exact HTML bytes, and the digests that bind both to one revision.
pub struct ProjectedPageV1 {
    facts: QualifiedPageFactsV1,
    title: String,
    lang: String,
    html: String,
    anchors: Vec<String>,
    rendered_sha256: String,
    body_sha256: String,
    cache: CacheIntentV1,
    candidate_digest: Option<String>,
    selected_locator: String,
    delivered_assets: Vec<(String, String)>,
    media: Vec<ProjectedMediaV1>,
    delivery: Vec<DeliveryRecordV1>,
}

impl ProjectedPageV1 {
    /// The validated effective public facts.
    #[must_use]
    pub const fn facts(&self) -> &QualifiedPageFactsV1 {
        &self.facts
    }

    /// The digest of the whole candidate this page was rendered from, when it came from a seal.
    #[must_use]
    pub fn candidate_digest(&self) -> Option<&str> {
        self.candidate_digest.as_deref()
    }

    /// The declared locator of the member that was rendered.
    #[must_use]
    pub fn selected_locator(&self) -> &str {
        &self.selected_locator
    }

    /// Every delivered Entity asset, with the SHA-256 of the bytes that were delivered.
    #[must_use]
    pub fn delivered_assets(&self) -> &[(String, String)] {
        &self.delivered_assets
    }

    /// Every approved media item bound into this Page, with its immutable retained bytes.
    ///
    /// The identity of each item is its derived content key, so a Page names its media without inventing a
    /// route, a path or a URL.
    #[must_use]
    pub fn media(&self) -> &[ProjectedMediaV1] {
        &self.media
    }

    /// The immutable delivery records of this Page, in candidate entry order.
    ///
    /// Every path this Page emits appears here exactly, with the retained digest, MIME, geometry and authored
    /// provenance of the payload it delivers.
    #[must_use]
    pub fn delivery_records(&self) -> &[DeliveryRecordV1] {
        &self.delivery
    }

    /// The visible content title: the Markdown H1's text, never EFS identity or URL authority.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The `lang` attribute value: the representation's authored locale.
    #[must_use]
    pub fn lang(&self) -> &str {
        &self.lang
    }

    /// The complete HTML bytes, ready for a transport adapter to write.
    #[must_use]
    pub fn html(&self) -> &str {
        &self.html
    }

    /// Every anchor the content generated, in document order.
    #[must_use]
    pub fn anchors(&self) -> &[String] {
        &self.anchors
    }

    /// The cache intent the resolver computed, carried unchanged.
    #[must_use]
    pub const fn cache(&self) -> &CacheIntentV1 {
        &self.cache
    }

    /// The SHA-256 of the selected source bytes.
    #[must_use]
    pub fn body_sha256(&self) -> &str {
        &self.body_sha256
    }

    /// The SHA-256 of revision, canonical URL, language, title and the exact HTML.
    #[must_use]
    pub fn rendered_sha256(&self) -> &str {
        &self.rendered_sha256
    }

    /// Whether this page may be served. It never may: delivery is a separate step.
    #[must_use]
    pub const fn is_serving_authorized(&self) -> bool {
        PAGE_PROJECTION_GRANTS_SERVING_AUTHORITY_V1
    }

    /// Whether this page may be published. It never may.
    #[must_use]
    pub const fn is_publication_authorized(&self) -> bool {
        PAGE_PROJECTION_GRANTS_PUBLICATION_AUTHORITY_V1
    }

    /// Whether this projection renders JSON bodies. It does not.
    #[must_use]
    pub const fn renders_json_bodies(&self) -> bool {
        PAGE_PROJECTION_RENDERS_JSON_BODIES_V1
    }
}

impl core::fmt::Debug for ProjectedPageV1 {
    /// Reports the binding and the digests, never the markup or the authored text.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("ProjectedPageV1")
            .field("profile", &PAGE_PROJECTION_PROFILE_V1)
            .field("owner", &self.facts.owner.describe())
            .field("revision", &self.body_sha256)
            .field("selected_locator", &self.selected_locator)
            .field("body_sha256", &self.body_sha256)
            .field("rendered_sha256", &self.rendered_sha256)
            .finish_non_exhaustive()
    }
}

/// The largest Entity asset this composition will bind, in bytes.
pub const MAX_DELIVERED_ASSET_BYTES_V1: u64 = 8 * 1024 * 1024;

/// **Production composition** — renders one Page directly from a whole-candidate seal.
///
/// The body is the seal's immutable chosen bytes: nothing is re-read, so a delivery cannot describe content that
/// postdates the seal. Two further bindings are enforced here:
///
/// * every Entity asset the body names must be **delivered**: its bytes are read through the held asset port and their
///   SHA-256 is bound into the rendered identity. A reference that parses but cannot be delivered is refused, because
///   the reference grammar proves a path's shape and never that the asset exists;
/// * the rendered identity frames the candidate digest, the selected locator and the qualified owner, so a rendered
///   Page can never be attributed to another candidate, another member or another Page.
///
/// # Errors
///
/// Returns a [`PageProjectionRefusalV1`] when the seal holds no such owner, the body is JSON, the Markdown profile
/// refuses it, an asset cannot be delivered, or the ledger belongs to another revision.
/// The visibility the validated ledger decided for this representation's own canonical route.
///
/// The same claim the delivery inventory addresses decides the Page's visibility, so a rendered Page and the
/// required inventory that serves it cannot disagree about whether it is public or unlisted. Unlisted is a
/// discovery decision: the Page keeps its route, its own body and every eligible graphic.
fn canonical_visibility_v1(
    ledger: &RouteClaimLedgerV1,
    owner: &solo_domain::QualifiedOwnerV1,
) -> RepresentationVisibilityV1 {
    let unlisted = ledger.claims().iter().any(|claim| {
        claim.owner() == owner
            && claim.kind() == crate::manifest_route_ledger::RouteClaimKindV1::CanonicalRoute
            && claim.intent().is_unlisted()
    });
    if unlisted {
        RepresentationVisibilityV1::Unlisted
    } else {
        RepresentationVisibilityV1::Public
    }
}

pub fn project_candidate_page_v1(
    candidate: &crate::UnifiedCandidateV1,
    snapshot: &IntegratedSiteSnapshotV1,
    ledger: &RouteClaimLedgerV1,
    resolution: &RequestResolutionV1,
) -> Result<ProjectedPageV1, PageProjectionRefusalV1> {
    use PageProjectionRefusalKindV1 as Kind;

    let seal = candidate.seal();
    let sealed =
        crate::candidate_seal::prepare_from_seal_v1(seal, resolution).map_err(|refusal| {
            PageProjectionRefusalV1::new(Kind::DeliveryRefused, refusal.to_string())
        })?;
    if ledger.manifest_sha256() != snapshot.source_digest()
        || seal.manifest_sha256() != snapshot.source_digest()
    {
        return Err(PageProjectionRefusalV1::new(
            Kind::ForeignRevision,
            "ledger",
        ));
    }
    // The candidate must be exactly this revision, and its media must have been produced for exactly this owner
    // through exactly this root. The unified candidate already proves the last two; the checks stay because a
    // future caller could hold a candidate and a snapshot that disagree.
    if candidate.manifest_sha256() != snapshot.source_digest() {
        return Err(PageProjectionRefusalV1::new(
            Kind::ForeignRevision,
            "candidate",
        ));
    }
    let owner = sealed.owner().clone();
    // The candidate is owner-neutral: each representation has its own immutable projection over the one
    // acquisition, and only the projection of exactly this owner may supply this Page's media.
    let Some(projection) = candidate.projection_for(&owner) else {
        return Err(PageProjectionRefusalV1::new(
            Kind::OwnerSubstitution,
            "owner",
        ));
    };
    let Some((package, media, index)) = projection.approved() else {
        return Err(PageProjectionRefusalV1::new(
            Kind::DeliveryRefused,
            "projection-refused",
        ));
    };
    match (package.entity_root(), seal.root_evidence()) {
        (Some(media_root), Some(seal_root)) if media_root == seal_root => {}
        _ => return Err(PageProjectionRefusalV1::new(Kind::ForeignRoot, "root")),
    }
    let Some((origin, base_prefix)) = binding_of(snapshot, &owner) else {
        return Err(PageProjectionRefusalV1::new(
            Kind::MissingBinding,
            "binding",
        ));
    };
    let (site_label, page_label) = declared_labels(snapshot, &owner);
    let canonical_url = sealed.canonical_url().to_owned();
    let canonical_path = canonical_url
        .strip_prefix(&origin)
        .unwrap_or(&canonical_url)
        .to_owned();

    if sealed.member() != SourceCandidateKind::Markdown {
        return Err(PageProjectionRefusalV1::new(
            Kind::JsonBodyNotRendered,
            "member",
        ));
    }
    let context = MarkdownRenderContextV1::new(
        origin.clone(),
        base_prefix.clone(),
        canonical_path,
        authorised_paths(ledger, &origin, &owner),
    );
    let rendered = render_markdown_v1(sealed.bytes(), &context).map_err(|refusal| {
        PageProjectionRefusalV1::new(Kind::MarkdownRefused, refusal.to_string())
    })?;

    // Governed media only. A body that names its own images would have to be bound through the raw asset
    // port, so the governed path refuses it outright instead of inventing a read or a URL.
    if !rendered.images().is_empty() {
        return Err(PageProjectionRefusalV1::new(
            Kind::DirectImageUnsupported,
            "image",
        ));
    }

    // The delivered media are the approved package's own retained payloads, identified by their derived
    // path suffix and content key. Nothing here reads a source, and nothing here constructs a URL.
    let mut delivered: Vec<(String, String)> = Vec::new();
    for record in index.records() {
        delivered.push((
            record.suffix().to_owned(),
            record.output_sha256().to_owned(),
        ));
    }
    // Every ordered entry, not only the unique paths: this Page's identity must follow a repeated layer's own
    // position and provenance even though the delivered path stays shared.
    let mut associations: Vec<Vec<u8>> = Vec::with_capacity(index.association_count());
    for association in index.associations() {
        associations.push(
            format!(
                "entry\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                association.entry_position(),
                association.role().name(),
                association.namespace_token(),
                association.reference(),
                association
                    .origin_local_index()
                    .map_or_else(|| "none".to_owned(), |index| index.to_string()),
                association.suffix(),
                association.output_sha256()
            )
            .into_bytes(),
        );
    }

    let facts_of = effective_property_facts(snapshot, &owner)?;
    // Every eligible effective public graphic must be present exactly once, from exactly the source that was
    // selected: same role, same namespace and same authored reference. A different asset under the same role is
    // a substitution, not a match, and an empty or partial set can never silently drop a graphic.
    // Exact **ordered** provenance, not set membership: the page's own effective graphics and the media must be
    // the same sequence, entry by entry, on role, namespace and authored reference. A repeated reference is
    // therefore expected and correct — two ordered layers may name the same asset — while a substituted asset or a
    // reordered, missing or extra entry is still refused. Requiring "exactly one" match per graphic rejected the
    // legitimate repeated case and is what this replaces.
    if media.len() != facts_of.graphics.len() {
        let foreign = media.iter().any(|item| {
            !facts_of
                .graphics
                .iter()
                .any(|graphic| graphic.role() == item.role())
        });
        return Err(PageProjectionRefusalV1::new(
            if foreign {
                Kind::MediaForeignRole
            } else {
                Kind::MediaIncomplete
            },
            "cardinality",
        ));
    }
    verify_ordered_provenance_v1(
        &facts_of.graphics,
        media,
        index.associations(),
        &owner.canonical_text(),
    )?;
    // The index must have been derived under this Page's own Site binding, and no emitted media path may collide
    // with a route or alias this Site's ledger already claims. Both checks are exact string comparisons over the
    // stored paths, so a foreign Site's index and a reserved-namespace collision are refused rather than rendered.
    let route = SiteRouteV1::new(origin.as_str(), base_prefix.as_str());
    if index.route() != &route {
        return Err(PageProjectionRefusalV1::new(
            Kind::MediaSiteMismatch,
            "site",
        ));
    }
    let claimed = authorised_paths(ledger, &origin, &owner);
    for record in index.records() {
        // The record's own path must be exactly the coordinate this Site's route derives for its suffix. A record
        // carrying another origin's or another base's path is refused before any collision question is asked.
        if route.emitted(record.suffix()) != record.emitted_path() {
            return Err(PageProjectionRefusalV1::new(
                Kind::MediaSiteMismatch,
                "coordinate",
            ));
        }
        // One coordinate is compared with the ledger: the base-prefixed path this Site would answer. The ledger's
        // claims are origin-scoped paths, so a base-less suffix or an absolute URL would be a different coordinate
        // and could miss a claimed path under a non-root base.
        let coordinate = route.path_coordinate(record.suffix());
        if claimed.iter().any(|path| path == &coordinate) {
            return Err(PageProjectionRefusalV1::new(
                Kind::MediaPathCollision,
                "route",
            ));
        }
    }
    let graphics = RenderedGraphicMediaV1::derive(index, &owner)?;
    let facts = QualifiedPageFactsV1 {
        owner: owner.clone(),
        site_label,
        page_label,
        locale: sealed.declared_locale().to_owned(),
        canonical_url: canonical_url.clone(),
        // The visibility this representation's own delivery preparation proved. A stamped constant here made every
        // rendered Page claim `public`, so an unlisted representation's Page disagreed with the ledger that decided it.
        visibility: canonical_visibility_v1(ledger, &owner),
        seo_title: facts_of.seo_title,
        seo_description: facts_of.seo_description,
        contact_email: facts_of.contact_email,
        graphics: facts_of.graphics,
        locations: facts_of.locations,
    };
    let lang = facts.locale.clone();
    let title = facts
        .seo_title
        .clone()
        .unwrap_or_else(|| rendered.title().to_owned());
    let html = document_shell(
        &lang,
        &title,
        facts.seo_description(),
        &canonical_url,
        facts.site_label(),
        rendered.html(),
        &graphics,
    );

    // The rendered identity: revision, the owner-independent candidate digest, owner, locator, member, language, title,
    // delivered assets and the exact HTML. Nothing about this Page can be re-attributed without changing it.
    //
    // The ordered association provenance is bound **transitively**: the candidate digest framed at v5 already
    // carries every payload's declaring owner, authored position and reference and every association's declaring and
    // effective owner, so folding it here binds that provenance into this identity without restating it in a second
    // format. A change to any owner, position or association therefore moves the candidate digest and, through it,
    // every rendered identity that depends on this candidate.
    let mut identity: Vec<Vec<u8>> = vec![
        PAGE_PROJECTION_PROFILE_V1.as_bytes().to_vec(),
        seal.manifest_sha256().as_bytes().to_vec(),
        candidate.candidate_digest().as_bytes().to_vec(),
        owner.canonical_text().into_bytes(),
        sealed.locator().as_bytes().to_vec(),
        sealed.member().member().as_bytes().to_vec(),
        canonical_url.as_bytes().to_vec(),
        lang.as_bytes().to_vec(),
        title.as_bytes().to_vec(),
    ];
    for (reference, digest) in &delivered {
        identity.push(reference.as_bytes().to_vec());
        identity.push(digest.as_bytes().to_vec());
    }
    for association in &associations {
        identity.push(association.clone());
    }
    for record in index.records() {
        identity.push(record.emitted_path().as_bytes().to_vec());
    }
    identity.push(html.as_bytes().to_vec());
    let borrowed: Vec<&[u8]> = identity.iter().map(Vec::as_slice).collect();
    let rendered_sha256 = framed_digest_v1(&borrowed);

    Ok(ProjectedPageV1 {
        facts,
        title,
        lang,
        html,
        anchors: rendered.anchors().to_vec(),
        rendered_sha256,
        body_sha256: sealed.body_sha256().to_owned(),
        cache: sealed.cache().clone(),
        candidate_digest: Some(candidate.candidate_digest().to_owned()),
        selected_locator: sealed.locator().to_owned(),
        delivered_assets: delivered,
        media: media.to_vec(),
        delivery: index.records().to_vec(),
    })
}

/// One approved media item bound into a projected Page.
///
/// The bytes are the **retained approved output**, never a re-read source: a Page carries what the accepted
/// driver approved, and the identity is the derived content key — an identity, never a URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedMediaV1 {
    role: solo_domain::PropertyKey,
    slot: Option<String>,
    namespace: solo_domain::AssetNamespace,
    mime: &'static str,
    width: u32,
    height: u32,
    content_key: String,
    output_sha256: String,
    reference: String,
    origin_local_index: Option<usize>,
    /// The qualified owner that authored this source, as its complete canonical text.
    declaring_owner: Option<String>,
    /// The qualified owner this delivery was selected for, as its complete canonical text.
    effective_owner: String,
    /// The retained payload, held as one shared immutable allocation per distinct content identity.
    bytes: std::sync::Arc<[u8]>,
}

impl ProjectedMediaV1 {
    /// The qualified owner that authored this source, as its complete canonical text.
    #[must_use]
    pub fn declaring_owner(&self) -> Option<&str> {
        self.declaring_owner.as_deref()
    }

    /// The qualified owner this delivery was selected for, as its complete canonical text.
    #[must_use]
    pub fn effective_owner(&self) -> &str {
        &self.effective_owner
    }

    /// The graphic role this media satisfies.
    #[must_use]
    pub const fn role(&self) -> solo_domain::PropertyKey {
        self.role
    }

    /// The explicit slot, absent when the value came from the legacy envelope.
    #[must_use]
    pub fn slot(&self) -> Option<&str> {
        self.slot.as_deref()
    }

    /// The typed asset namespace this media came from.
    #[must_use]
    pub const fn namespace(&self) -> solo_domain::AssetNamespace {
        self.namespace
    }

    /// The canonical MIME of the retained output.
    #[must_use]
    pub const fn mime(&self) -> &'static str {
        self.mime
    }

    /// The accepted intrinsic width.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// The accepted intrinsic height.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// The derived immutable content identity.
    #[must_use]
    pub fn content_key(&self) -> &str {
        &self.content_key
    }

    /// The SHA-256 of exactly the retained bytes.
    #[must_use]
    pub fn output_sha256(&self) -> &str {
        &self.output_sha256
    }

    /// The exact retained byte length.
    #[must_use]
    pub fn output_bytes(&self) -> u64 {
        u64::try_from(self.bytes.len()).unwrap_or(u64::MAX)
    }

    /// The authored portable relative reference the winning value named (internal provenance).
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// The winning value's position among its declaring owner's authored values (internal provenance).
    #[must_use]
    pub const fn origin_local_index(&self) -> Option<usize> {
        self.origin_local_index
    }

    /// The immutable retained output bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl ProjectedMediaV1 {
    /// The Page-level constructor used by the unified candidate only.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub(crate) fn item(
        role: solo_domain::PropertyKey,
        slot: Option<String>,
        namespace: solo_domain::AssetNamespace,
        mime: &'static str,
        width: u32,
        height: u32,
        content_key: String,
        output_sha256: String,
        reference: String,
        origin_local_index: Option<usize>,
        declaring_owner: Option<String>,
        effective_owner: String,
        bytes: std::sync::Arc<[u8]>,
    ) -> Self {
        Self {
            role,
            slot,
            namespace,
            mime,
            width,
            height,
            content_key,
            output_sha256,
            reference,
            origin_local_index,
            declaring_owner,
            effective_owner,
            bytes,
        }
    }

    /// Whether these two media hold **the same immutable allocation**, not merely equal bytes.
    ///
    /// Two representations that select the same authored graphic share one retained buffer through the
    /// candidate-wide payload store, which is what makes the sharing real rather than a cloned `Vec`.
    #[must_use]
    pub fn shares_allocation_with(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.bytes, &other.bytes)
    }
}

/// Whether one Page's effective graphics, approved media and ordered associations agree **exactly**, entry by entry.
///
/// The comparison is positional and complete: the same count, the same role, namespace and authored reference, the
/// same declaring owner, the same authored local position and the Page's own effective owner, at the same position in
/// all three sequences. A reordered layer, a substituted source, a foreign or missing owner and an extra or absent
/// entry are all refused — even when the retained bytes, digest and emitted path are identical — because the refusal
/// is about *which* authored obligation produced this entry, not merely which bytes it produced.
fn verify_ordered_provenance_v1(
    graphics: &[ProjectedGraphicV1],
    media: &[ProjectedMediaV1],
    associations: &[DeliveryAssociationV1],
    effective_owner: &str,
) -> Result<(), PageProjectionRefusalV1> {
    if graphics.len() != media.len() || media.len() != associations.len() {
        return Err(PageProjectionRefusalV1::new(
            PageProjectionRefusalKindV1::MediaIncomplete,
            "ordered-provenance",
        ));
    }
    for (position, ((graphic, item), association)) in graphics
        .iter()
        .zip(media.iter())
        .zip(associations.iter())
        .enumerate()
    {
        let namespace_token = match item.namespace() {
            solo_domain::AssetNamespace::Entity => "entity",
            solo_domain::AssetNamespace::Platform => "platform",
        };
        // Each record is checked against the **independently resolved** authored declaration: role, namespace,
        // reference, declaring owner and authored position. Media and association are each compared to that expected
        // value, so two records that agree with each other on the same wrong owner or position are still refused.
        let expected_declaring = Some(graphic.declaring_owner.as_str());
        let exact = item.role() == graphic.role()
            && item.namespace() == graphic.namespace()
            && item.reference() == graphic.reference()
            && item.effective_owner() == effective_owner
            && item.declaring_owner() == expected_declaring
            && item.origin_local_index() == Some(graphic.origin_local_index)
            && association.entry_position() == position
            && association.role() == graphic.role()
            && association.namespace_token() == namespace_token
            && association.reference() == graphic.reference()
            && association.effective_owner() == effective_owner
            && association.declaring_owner() == expected_declaring
            && association.origin_local_index() == Some(graphic.origin_local_index);
        if !exact {
            return Err(PageProjectionRefusalV1::new(
                PageProjectionRefusalKindV1::MediaSourceMismatch,
                "ordered-provenance",
            ));
        }
    }
    Ok(())
}

/// The reserved public path prefix a governed media reference is derived under.
///
/// It is a **derived identity path**, not an asserted route: this projection grants no serving authority, and a
/// transport that later answers these paths is the component that owns that authority. The path is derived from
/// the approved content key alone, never from an authored source path.
pub const RESERVED_MEDIA_ROUTE_PREFIX_V1: &str = "/_solo/media";

/// Whether this projection emits reserved media paths into its HTML.
pub const PAGE_PROJECTION_EMITS_RESERVED_MEDIA_PATHS_V1: bool = true;

/// The governed graphics one Page renders, each with the public path derived from its approved content key.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RenderedGraphicMediaV1 {
    favicon: Option<(String, &'static str)>,
    logo: Option<(String, &'static str, u32, u32)>,
}

impl RenderedGraphicMediaV1 {
    /// Derives the renderable references from the candidate's immutable delivery index.
    ///
    /// Only roles whose governed presentation exists are rendered: the favicon and the logo. Every other role
    /// stays a typed ordered record on the Page, so nothing is invented for it. Each emitted path is the exact
    /// record's suffix under this Site's base, so the HTML and the index cannot disagree.
    fn derive(
        index: &DeliveryIndexV1,
        owner: &solo_domain::QualifiedOwnerV1,
    ) -> Result<Self, PageProjectionRefusalV1> {
        let effective = owner.canonical_text();
        let mut favicon = None;
        let mut logo = None;
        for record in index.records() {
            for role in [
                solo_domain::PropertyKey::GraphicFavicon,
                solo_domain::PropertyKey::GraphicLogo,
            ] {
                if !record.serves(role) {
                    continue;
                }
                // The exact ordered association that produced this record for **this** owner: the effective
                // provenance must be this Page's own owner, and the association must name the same emitted path and
                // role. A record whose provenance belongs to another owner is refused even when its bytes are equal.
                let matched = index.associations().iter().find(|association| {
                    association.effective_owner() == effective
                        && association.emitted_path() == record.emitted_path()
                        && association.role() == role
                });
                if matched.is_none() {
                    return Err(PageProjectionRefusalV1::new(
                        PageProjectionRefusalKindV1::MediaSourceMismatch,
                        "provenance",
                    ));
                }
                if role == solo_domain::PropertyKey::GraphicFavicon {
                    favicon = Some((record.emitted_path().to_owned(), record.mime()));
                } else {
                    logo = Some((
                        record.emitted_path().to_owned(),
                        record.mime(),
                        record.width(),
                        record.height(),
                    ));
                }
            }
        }
        Ok(Self { favicon, logo })
    }
}

/// The single reserved path one approved content key is served under.
///
/// The key must be the accepted `sha256/<lowercase hex>` shape, so the derived path can carry no scheme, no
/// traversal and no authored filename.
pub(crate) fn media_path(base_prefix: &str, content_key: &str) -> Option<String> {
    let remainder = content_key.strip_prefix("sha256/")?;
    let (digest, extension) = match remainder.split_once('.') {
        Some((digest, extension)) => (digest, Some(extension)),
        None => (remainder, None),
    };
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return None;
    }
    if let Some(extension) = extension
        && (extension.is_empty()
            || extension.len() > 16
            || !extension
                .bytes()
                .all(|byte| byte.is_ascii_digit() || byte.is_ascii_lowercase()))
    {
        return None;
    }
    let base = base_prefix.trim_end_matches('/');
    Some(format!(
        "{base}{RESERVED_MEDIA_ROUTE_PREFIX_V1}/sha256/{remainder}"
    ))
}

/// The validated Site binding one Page's media paths are emitted under: canonical origin and base.
///
/// It is resolved once from the accepted Site binding, and every emitted media path is `origin + base + suffix`.
/// Nothing is assembled from an authored source path at render time, and holding this value grants no serving
/// authority: it is the address a path would be *derived under*, not permission to answer it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteRouteV1 {
    origin: String,
    base: String,
}

impl SiteRouteV1 {
    /// One route from the validated origin and base.
    #[must_use]
    pub fn new(origin: impl Into<String>, base: impl Into<String>) -> Self {
        Self {
            origin: origin.into(),
            base: base.into().trim_end_matches('/').to_owned(),
        }
    }

    /// The complete site-relative path coordinate of one suffix: the Site's own base followed by the suffix.
    ///
    /// This is the only form a ledger path claim is compared with: the claim is origin-scoped and expressed as a
    /// path, so the comparison must be path against path. Comparing a base-less suffix, or an absolute URL, with a
    /// claimed path is a different coordinate and can silently miss a collision under a non-root base.
    #[must_use]
    pub fn path_coordinate(&self, suffix: &str) -> String {
        format!("{}{suffix}", self.base)
    }

    /// The canonical origin, e.g. `https://example.org`.
    #[must_use]
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// The canonical base prefix, empty at the root.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    /// The exact emitted path of one derived suffix under this route.
    #[must_use]
    pub fn emitted(&self, suffix: &str) -> String {
        format!("{}{suffix}", self.origin_and_base())
    }

    /// The Site-qualified prefix every emitted path starts with.
    #[must_use]
    pub fn origin_and_base(&self) -> String {
        format!("{}{}", self.origin, self.base)
    }

    /// Whether holding this route grants serving authority. Always `false`.
    #[must_use]
    pub const fn grants_serving_authority(&self) -> bool {
        false
    }
}

/// One immutable delivery record: the exact retained payload one derived path names.
///
/// The record is the whole mapping — derived path suffix, content identity, digest, MIME, geometry and the
/// authored provenance — so a transport or a reviewer can answer "what does this URL deliver, and where did it
/// come from" without re-reading anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryRecordV1 {
    suffix: String,
    emitted_path: String,
    content_key: String,
    output_sha256: String,
    mime: &'static str,
    output_bytes: u64,
    width: u32,
    height: u32,
    sources: Vec<DeliverySourceV1>,
}

/// One authored source that maps onto a delivery record.
///
/// A record's payload can serve more than one authored source — two roles that resolve to the same asset are one
/// delivery — so each source keeps its own role, slot identity, namespace, reference and origin index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliverySourceV1 {
    role: solo_domain::PropertyKey,
    slot: Option<String>,
    namespace: solo_domain::AssetNamespace,
    reference: String,
    origin_local_index: Option<usize>,
    declaring_owner: Option<String>,
    effective_owner: String,
}

impl DeliverySourceV1 {
    /// The graphic role of this source.
    #[must_use]
    pub const fn role(&self) -> solo_domain::PropertyKey {
        self.role
    }

    /// The explicit slot, absent for the legacy envelope.
    #[must_use]
    pub fn slot(&self) -> Option<&str> {
        self.slot.as_deref()
    }

    /// The namespace this source lived in.
    #[must_use]
    pub const fn namespace(&self) -> solo_domain::AssetNamespace {
        self.namespace
    }

    /// The authored portable relative reference this source named (internal provenance).
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// This source's position among its declaring owner's authored values (internal provenance).
    #[must_use]
    pub const fn origin_local_index(&self) -> Option<usize> {
        self.origin_local_index
    }

    /// The qualified owner that authored this source, as its complete canonical text.
    ///
    /// Retained rather than recomputed: a source inherited from an ancestor is declared by that ancestor, not by the
    /// Page that delivers it, and the two owners are different facts.
    #[must_use]
    pub fn declaring_owner(&self) -> Option<&str> {
        self.declaring_owner.as_deref()
    }

    /// The qualified owner this source is delivered for: the owner of the record that serves it.
    #[must_use]
    pub fn effective_owner(&self) -> &str {
        &self.effective_owner
    }
}

impl DeliveryRecordV1 {
    /// The path suffix this record is delivered under, before the Site base.
    #[must_use]
    pub fn suffix(&self) -> &str {
        &self.suffix
    }

    /// The exact Site-qualified path this payload is delivered under.
    ///
    /// It is `canonical origin + base + derived suffix`, resolved once when the index was built. A renderer emits
    /// this string directly; nothing re-assembles a path from a suffix or from an authored source at render time.
    #[must_use]
    pub fn emitted_path(&self) -> &str {
        &self.emitted_path
    }

    /// The derived content identity of the retained payload.
    #[must_use]
    pub fn content_key(&self) -> &str {
        &self.content_key
    }

    /// The SHA-256 of exactly the retained bytes.
    #[must_use]
    pub fn output_sha256(&self) -> &str {
        &self.output_sha256
    }

    /// The canonical MIME of the retained output.
    #[must_use]
    pub const fn mime(&self) -> &'static str {
        self.mime
    }

    /// The exact retained byte length.
    #[must_use]
    pub const fn output_bytes(&self) -> u64 {
        self.output_bytes
    }

    /// The accepted intrinsic width.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// The accepted intrinsic height.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Every authored source this one payload serves, in entry order.
    ///
    /// Identical bytes are one delivery, so more than one authored source can share a record: values that resolve
    /// to the same asset map to the same derived path and the same retained payload.
    #[must_use]
    pub fn sources(&self) -> &[DeliverySourceV1] {
        &self.sources
    }

    /// Whether this record serves the given role.
    #[must_use]
    pub fn serves(&self, role: solo_domain::PropertyKey) -> bool {
        self.sources.iter().any(|source| source.role == role)
    }

    /// The source that named the given role.
    #[must_use]
    pub fn source_for(&self, role: solo_domain::PropertyKey) -> Option<&DeliverySourceV1> {
        self.sources.iter().find(|source| source.role == role)
    }
}

/// One ordered entry of the delivery sequence: exactly which authored entry a delivered payload answers.
///
/// The index keeps **both** facts, because they are different facts: the ordered entry sequence (one association per
/// authored value, so a value can never lose its provenance) and the unique path-to-payload map (one record per
/// distinct content identity, so two entries holding identical bytes share one delivered path and no second URL is
/// ever invented).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryAssociationV1 {
    entry_position: usize,
    content_key: String,
    suffix: String,
    emitted_path: String,
    role: solo_domain::PropertyKey,
    slot: Option<String>,
    namespace: solo_domain::AssetNamespace,
    reference: String,
    origin_local_index: Option<usize>,
    declaring_owner: Option<String>,
    effective_owner: String,
    output_sha256: String,
}

impl DeliveryAssociationV1 {
    /// The position of this authored entry in the package's own entry order.
    #[must_use]
    pub const fn entry_position(&self) -> usize {
        self.entry_position
    }

    /// The content identity this entry is delivered as.
    #[must_use]
    pub fn content_key(&self) -> &str {
        &self.content_key
    }

    /// The derived path suffix this entry resolves to; several entries may share it.
    #[must_use]
    pub fn suffix(&self) -> &str {
        &self.suffix
    }

    /// The graphic role this entry answers.
    #[must_use]
    pub const fn role(&self) -> solo_domain::PropertyKey {
        self.role
    }

    /// The explicit slot, absent for a legacy envelope value.
    #[must_use]
    pub fn slot(&self) -> Option<&str> {
        self.slot.as_deref()
    }

    /// The typed asset namespace.
    #[must_use]
    pub const fn namespace(&self) -> solo_domain::AssetNamespace {
        self.namespace
    }

    /// The validated authored reference.
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// The authored local index of the value that produced this entry.
    #[must_use]
    pub const fn origin_local_index(&self) -> Option<usize> {
        self.origin_local_index
    }

    /// The exact Site-qualified path this entry is delivered under; several entries may share it.
    #[must_use]
    pub fn emitted_path(&self) -> &str {
        &self.emitted_path
    }

    /// The SHA-256 of the retained payload this entry is delivered as.
    #[must_use]
    pub fn output_sha256(&self) -> &str {
        &self.output_sha256
    }

    /// The qualified owner that authored this source, as its complete canonical text.
    #[must_use]
    pub fn declaring_owner(&self) -> Option<&str> {
        self.declaring_owner.as_deref()
    }

    /// The qualified owner this entry was selected for, as its complete canonical text.
    #[must_use]
    pub fn effective_owner(&self) -> &str {
        &self.effective_owner
    }

    /// The stable namespace token this entry was read from.
    #[must_use]
    pub const fn namespace_token(&self) -> &'static str {
        match self.namespace {
            solo_domain::AssetNamespace::Entity => "entity",
            solo_domain::AssetNamespace::Platform => "platform",
        }
    }
}

/// The immutable, ordered delivery index of one candidate.
///
/// Order is the package's own entry order, so the index and the approved entries can never disagree about what
/// came first. Every record maps exactly one derived path to exactly one retained payload; nothing is inferred
/// from an authored source path, and the index grants no route or serving authority by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryIndexV1 {
    route: SiteRouteV1,
    records: Vec<DeliveryRecordV1>,
    associations: Vec<DeliveryAssociationV1>,
}

impl DeliveryIndexV1 {
    /// The index of exactly these media, in this order.
    ///
    /// Every record's path, digest and MIME must agree with the retained payload it names, and no two records may
    /// share a path, or the index is refused instead of silently serving one of them.
    pub(crate) fn of(
        media: &[ProjectedMediaV1],
        route: &SiteRouteV1,
        claimed: &[String],
    ) -> Result<Self, PageProjectionRefusalV1> {
        let mut records: Vec<DeliveryRecordV1> = Vec::with_capacity(media.len());
        let mut associations: Vec<DeliveryAssociationV1> = Vec::with_capacity(media.len());
        for (entry_position, item) in media.iter().enumerate() {
            let suffix = media_path("", item.content_key()).ok_or_else(|| {
                PageProjectionRefusalV1::new(
                    PageProjectionRefusalKindV1::MediaReferenceInvalid,
                    "key",
                )
            })?;
            let emitted_path = route.emitted(&suffix);
            // The reserved namespace is checked here, where the path is derived, against the owning Site's own
            // route and alias claims — not only when a Page happens to render. A path the Site already claims can
            // never become a delivery, so no approved index can contain one.
            if claimed
                .iter()
                .any(|path| path == &route.path_coordinate(&suffix))
            {
                return Err(PageProjectionRefusalV1::new(
                    PageProjectionRefusalKindV1::MediaPathCollision,
                    "route",
                ));
            }
            let source = DeliverySourceV1 {
                role: item.role(),
                slot: item.slot().map(str::to_owned),
                namespace: item.namespace(),
                reference: item.reference().to_owned(),
                origin_local_index: item.origin_local_index(),
                declaring_owner: item.declaring_owner().map(str::to_owned),
                effective_owner: item.effective_owner().to_owned(),
            };
            // Every ordered entry is recorded as its own association, whether or not an earlier entry already holds
            // the same bytes: dropping a same-role entry would lose the provenance of an ordered layer while adding
            // nothing to delivery, because the path stays shared.
            associations.push(DeliveryAssociationV1 {
                entry_position,
                content_key: item.content_key().to_owned(),
                suffix: suffix.clone(),
                emitted_path: emitted_path.clone(),
                role: item.role(),
                slot: item.slot().map(str::to_owned),
                namespace: item.namespace(),
                reference: item.reference().to_owned(),
                origin_local_index: item.origin_local_index(),
                declaring_owner: item.declaring_owner().map(str::to_owned),
                effective_owner: item.effective_owner().to_owned(),
                output_sha256: item.output_sha256().to_owned(),
            });
            if let Some(existing) = records.iter_mut().find(|record| record.suffix == suffix) {
                // The same content identity is one delivery: the payload must agree exactly, and this entry joins
                // the record's own ordered source list instead of duplicating the record.
                if existing.output_sha256 != item.output_sha256()
                    || existing.output_bytes != item.output_bytes()
                    || existing.mime != item.mime()
                    || existing.width != item.width()
                    || existing.height != item.height()
                {
                    return Err(PageProjectionRefusalV1::new(
                        PageProjectionRefusalKindV1::MediaSourceMismatch,
                        "shared-key",
                    ));
                }
                existing.sources.push(source);
                continue;
            }
            records.push(DeliveryRecordV1 {
                suffix,
                emitted_path,
                content_key: item.content_key().to_owned(),
                output_sha256: item.output_sha256().to_owned(),
                mime: item.mime(),
                output_bytes: item.output_bytes(),
                width: item.width(),
                height: item.height(),
                sources: vec![source],
            });
        }
        Ok(Self {
            route: route.clone(),
            records,
            associations,
        })
    }

    /// The validated Site route every emitted path in this index was derived under.
    #[must_use]
    pub const fn route(&self) -> &SiteRouteV1 {
        &self.route
    }

    /// The exact record one Site-qualified emitted path delivers, if this index delivers it.
    ///
    /// This is the whole lookup a transport or a renderer needs: one exact path in, one immutable record out. No
    /// suffix arithmetic, no source path, and no inference from a file name.
    #[must_use]
    pub fn lookup(&self, emitted_path: &str) -> Option<&DeliveryRecordV1> {
        self.records
            .iter()
            .find(|record| record.emitted_path == emitted_path)
    }

    /// The ordered entry association that is delivered under one exact emitted path.
    #[must_use]
    pub fn lookup_entry(&self, emitted_path: &str) -> Option<&DeliveryAssociationV1> {
        self.associations
            .iter()
            .find(|association| association.emitted_path == emitted_path)
    }

    /// Every ordered entry association, in package entry order, one per authored value.
    ///
    /// This is the provenance side of the index: it answers "what did entry *n* deliver" without inventing a path
    /// per entry, and several associations may name the same record.
    #[must_use]
    pub fn associations(&self) -> &[DeliveryAssociationV1] {
        &self.associations
    }

    /// How many ordered entries the index accounts for.
    #[must_use]
    pub fn association_count(&self) -> usize {
        self.associations.len()
    }

    /// How many distinct delivered payloads the index carries.
    #[must_use]
    pub fn unique_payload_count(&self) -> usize {
        self.records.len()
    }

    /// Every record, in the order its first entry appeared.
    #[must_use]
    pub fn records(&self) -> &[DeliveryRecordV1] {
        &self.records
    }

    /// How many records the index holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether the index holds no record at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// The record that delivers this role, if the index holds one.
    #[must_use]
    pub fn record_for_role(&self, role: solo_domain::PropertyKey) -> Option<&DeliveryRecordV1> {
        self.records.iter().find(|record| record.serves(role))
    }

    /// The record delivered at this path suffix, if the index holds one.
    #[must_use]
    pub fn record_at(&self, suffix: &str) -> Option<&DeliveryRecordV1> {
        self.records.iter().find(|record| record.suffix == suffix)
    }
}

/// The validated effective public facts of one owner, as the governed catalogue exposes them.
struct EffectivePropertyFactsV1 {
    seo_title: Option<String>,
    seo_description: Option<String>,
    contact_email: Option<String>,
    graphics: Vec<ProjectedGraphicV1>,
    locations: Vec<ProjectedLocationFactV1>,
}

/// One validated effective public graphic selection.
///
/// The typed namespace is kept with the reference: the same relative path may name an Entity asset or a Platform
/// library asset, and a projection that dropped the namespace would have to guess which library to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedGraphicV1 {
    role: solo_domain::PropertyKey,
    namespace: solo_domain::AssetNamespace,
    reference: String,
    /// The declaring owner resolved for this value, as its complete canonical text.
    ///
    /// It is taken from the author's own resolved declaration record, never from the delivery it is compared
    /// against, so a media item and an association that agree on the *same* wrong owner are still refused. It stays
    /// internal: no accessor exposes an authored declaration through the public Page facts.
    declaring_owner: String,
    /// The authored local position of this value inside that owner's declaration.
    origin_local_index: usize,
}

impl ProjectedGraphicV1 {
    /// The graphic role this selection satisfies.
    #[must_use]
    pub const fn role(&self) -> solo_domain::PropertyKey {
        self.role
    }

    /// The typed asset namespace (`entity` or `platform`).
    #[must_use]
    pub const fn namespace(&self) -> solo_domain::AssetNamespace {
        self.namespace
    }

    /// The validated portable relative reference, exactly as authored.
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }
}

/// One validated effective public location fact.
///
/// The identifier and kind are the catalogue's own typing, and the ordered field names are the set fields the
/// accepted domain exposes. The values themselves stay inside the domain fact: no Page surface consumes them yet, and
/// inventing a display form here would be a projection the charter does not authorize.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedLocationFactV1 {
    fact_id: String,
    kind: solo_domain::LocationKind,
    field_names: Vec<&'static str>,
}

impl ProjectedLocationFactV1 {
    /// The stable authored fact identifier.
    #[must_use]
    pub fn fact_id(&self) -> &str {
        &self.fact_id
    }

    /// The authored location kind.
    #[must_use]
    pub const fn kind(&self) -> solo_domain::LocationKind {
        self.kind
    }

    /// The ordered names of the fields this fact sets.
    #[must_use]
    pub fn field_names(&self) -> &[&'static str] {
        &self.field_names
    }
}

/// Reads one owner's effective public facts from the governed property projection.
///
/// Only `public` values are read, and only the keys whose public form is a plain display or contact fact. A graphic
/// selection is carried as its validated Entity asset reference; its bytes are a delivery question, not a fact.
fn effective_property_facts(
    snapshot: &IntegratedSiteSnapshotV1,
    owner: &QualifiedOwnerV1,
) -> Result<EffectivePropertyFactsV1, PageProjectionRefusalV1> {
    use solo_domain::PropertyKey;

    let candidate = crate::manifest_property_bridge::resolve_page_properties_v1(snapshot, owner)
        .map_err(|refusal| {
            PageProjectionRefusalV1::new(
                PageProjectionRefusalKindV1::PropertyRefused,
                refusal.code(),
            )
        })?;
    let resolved = candidate.resolved();
    let public = candidate.public();
    let text_of = |key: PropertyKey| -> Option<String> {
        public.property(key).and_then(|record| {
            record.values().iter().find_map(|value| match value {
                solo_domain::PropertyValueV1::Text(text) => Some(text.as_str().to_owned()),
                _ => None,
            })
        })
    };
    let mailbox = public
        .property(PropertyKey::ContactEmail)
        .and_then(|record| {
            record.values().iter().find_map(|value| match value {
                solo_domain::PropertyValueV1::Mailbox(mailbox) => Some(mailbox.as_str().to_owned()),
                _ => None,
            })
        });
    let mut graphics: Vec<ProjectedGraphicV1> = Vec::new();
    for key in [
        PropertyKey::GraphicLogo,
        PropertyKey::GraphicFavicon,
        PropertyKey::GraphicBanner,
        PropertyKey::GraphicBackground,
        PropertyKey::GraphicSocialPreview,
    ] {
        // A role with no public record has no expected public graphic, whatever its internal values are.
        if public.property(key).is_none() {
            continue;
        }
        // Every ordered effective public value is kept. Taking only the first would silently drop the second to
        // fourth accepted background layers, and dropping the namespace would make an Entity reference and a
        // Platform reference indistinguishable.
        // The declaring owner and authored position come from the resolved provenance record itself, so they are
        // the author's own values and not the delivery's claim about them.
        for value in resolved.values_of(key) {
            if !value.exposure().is_public() {
                continue;
            }
            if let solo_domain::PropertyValueV1::Graphic(reference) = value.data() {
                graphics.push(ProjectedGraphicV1 {
                    role: key,
                    namespace: reference.namespace(),
                    reference: reference.reference().to_owned(),
                    declaring_owner: value.origin_owner().canonical_text(),
                    origin_local_index: value.origin_local_index(),
                });
            }
        }
    }
    let mut locations: Vec<ProjectedLocationFactV1> = Vec::new();
    if let Some(record) = public.property(PropertyKey::Location) {
        for value in record.values() {
            if let solo_domain::PropertyValueV1::Location(fact) = value {
                locations.push(ProjectedLocationFactV1 {
                    fact_id: fact.fact_id().as_str().to_owned(),
                    kind: fact.kind(),
                    field_names: fact.fields().set_field_names(),
                });
            }
        }
    }
    Ok(EffectivePropertyFactsV1 {
        seo_title: text_of(PropertyKey::SeoTitle),
        seo_description: text_of(PropertyKey::SeoDescription),
        contact_email: mailbox,
        graphics,
        locations,
    })
}

/// Escapes one text or attribute value for HTML.
fn escape_html(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// Every canonical path the ledger claims for **one Page's own Facet and Site** on one origin, in ledger order.
///
/// These are the internal targets a Markdown link may name. The filter is exact and owner-qualified: a claim of
/// another Site on the same origin is not this Page's scope, so its path is never authorised here. Nothing derives a
/// slug, and a link to a real route still has to be authored.
pub(crate) fn authorised_paths(
    ledger: &RouteClaimLedgerV1,
    origin: &str,
    owner: &QualifiedOwnerV1,
) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for claim in ledger.claims() {
        if claim.origin() != origin || claim.kind().is_base_region() {
            continue;
        }
        if claim.owner().facet_id() != owner.facet_id()
            || claim.owner().site_id() != owner.site_id()
        {
            continue;
        }
        let path = claim
            .canonical_path()
            .map_or_else(|| claim.exact_path().to_owned(), str::to_owned);
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    paths
}

/// The declared Site and Page labels for one owner.
fn declared_labels(
    snapshot: &IntegratedSiteSnapshotV1,
    owner: &QualifiedOwnerV1,
) -> (String, String) {
    let entity = snapshot.candidate().entity();
    let mut site_label = String::new();
    let mut page_label = String::new();
    for facet in entity.facets() {
        // A Site identifier is only unique inside its own Facet, so the owner's Facet must match this Facet before any
        // Site is considered. Without it, two disjoint Facets that reuse `corporate` would read each other's label.
        if owner.facet_id() != Some(facet.id()) {
            continue;
        }
        for site in facet.sites() {
            if owner.site_id() != Some(site.id()) {
                continue;
            }
            site_label = site.label().to_owned();
            for page in site.pages() {
                if owner.page_id() == Some(page.id()) {
                    page_label = page.label().to_owned();
                }
            }
        }
    }
    (site_label, page_label)
}

/// The origin and base prefix of one Site's canonical binding.
pub(crate) fn site_route_of(
    snapshot: &IntegratedSiteSnapshotV1,
    owner: &QualifiedOwnerV1,
) -> Option<SiteRouteV1> {
    binding_of(snapshot, owner).map(|(origin, base)| SiteRouteV1::new(origin, base))
}

fn binding_of(
    snapshot: &IntegratedSiteSnapshotV1,
    owner: &QualifiedOwnerV1,
) -> Option<(String, String)> {
    let (facet_id, site_id) = (owner.facet_id()?, owner.site_id()?);
    for binding in snapshot.addresses().bindings() {
        if binding.owner().facet() == facet_id && binding.owner().site() == site_id {
            let prefix = if binding.canonical().segments().is_empty() {
                String::new()
            } else {
                format!("/{}", binding.canonical().segments().join("/"))
            };
            return Some((binding.canonical().origin_key().to_owned(), prefix));
        }
    }
    None
}

/// **Provisional composition** — renders one public representation from independently supplied read evidence.
///
/// This is the fixture-scale path: its evidence is a `SourceReadOutcomeV1` the caller obtained, which is exactly the
/// substitutable shape the seal replaced. Production composition must use [`project_sealed_page_v1`].
///
/// The pipeline is: revision-bound preparation → declared facts → accepted Markdown profile → document shell →
/// digests. Every fact is read from the snapshot, the resolver's own answer or the ledger; nothing is guessed, and
/// a JSON body is refused rather than rendered.
///
/// # Errors
///
/// Returns a [`PageProjectionRefusalV1`] when the preparation refuses, when the ledger belongs to another revision,
/// when the representation has no address binding, when the selected body is JSON, or when the accepted profile
/// refuses the Markdown.
pub fn project_provisional_page_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    ledger: &RouteClaimLedgerV1,
    resolution: &RequestResolutionV1,
    read: &SourceReadOutcomeV1,
) -> Result<ProjectedPageV1, PageProjectionRefusalV1> {
    use PageProjectionRefusalKindV1 as Kind;

    let preparation = prepare_provisional_page_delivery_v1(snapshot, resolution, read)?;
    if ledger.manifest_sha256() != snapshot.source_digest() {
        return Err(PageProjectionRefusalV1::new(
            Kind::ForeignRevision,
            "ledger",
        ));
    }
    let owner = preparation.target().owner().clone();
    let Some((origin, base_prefix)) = binding_of(snapshot, &owner) else {
        return Err(PageProjectionRefusalV1::new(
            Kind::MissingBinding,
            "binding",
        ));
    };
    let (site_label, page_label) = declared_labels(snapshot, &owner);
    let canonical_url = preparation.target().canonical_url().to_owned();
    let canonical_path = canonical_url
        .strip_prefix(&origin)
        .unwrap_or(&canonical_url)
        .to_owned();

    if preparation.member() != SourceCandidateKind::Markdown {
        return Err(PageProjectionRefusalV1::new(
            Kind::JsonBodyNotRendered,
            "member",
        ));
    }
    let context = MarkdownRenderContextV1::new(
        origin.clone(),
        base_prefix,
        canonical_path,
        authorised_paths(ledger, &origin, &owner),
    );
    let rendered = render_markdown_v1(preparation.body().bytes(), &context).map_err(|refusal| {
        PageProjectionRefusalV1::new(Kind::MarkdownRefused, refusal.to_string())
    })?;

    let facts_of = effective_property_facts(snapshot, &owner)?;
    let facts = QualifiedPageFactsV1 {
        owner,
        site_label,
        page_label,
        locale: preparation.target().declared_locale().to_owned(),
        canonical_url: canonical_url.clone(),
        // As above: the preparation's own proved visibility, propagated into the Page rather than assumed.
        visibility: preparation.target().visibility(),
        seo_title: facts_of.seo_title,
        seo_description: facts_of.seo_description,
        contact_email: facts_of.contact_email,
        graphics: facts_of.graphics,
        locations: facts_of.locations,
    };
    let lang = facts.locale.clone();
    let title = facts
        .seo_title
        .clone()
        .unwrap_or_else(|| rendered.title().to_owned());
    let html = document_shell(
        &lang,
        &title,
        facts.seo_description(),
        &canonical_url,
        facts.site_label(),
        rendered.html(),
        &RenderedGraphicMediaV1 {
            favicon: None,
            logo: None,
        },
    );
    let rendered_sha256 = rendered_digest(
        preparation.revision().manifest_sha256(),
        &canonical_url,
        &lang,
        &title,
        &html,
    );

    Ok(ProjectedPageV1 {
        facts,
        body_sha256: preparation.body_sha256().to_owned(),
        cache: preparation.cache().clone(),
        candidate_digest: None,
        selected_locator: preparation.locator().to_owned(),
        delivered_assets: Vec::new(),
        media: Vec::new(),
        delivery: Vec::new(),
        title,
        lang,
        html,
        anchors: rendered.anchors().to_vec(),
        rendered_sha256,
    })
}

/// The complete document: metadata that is permitted, then the content.
///
/// The only metadata emitted is the character set, the viewport, the language, the content title and — because this
/// page is public — its canonical link. No description, image, social card, alternate, sitemap entry or structured
/// data is invented: those come from the governed property catalogue, which this stage does not project.
fn document_shell(
    lang: &str,
    title: &str,
    description: Option<&str>,
    canonical_url: &str,
    logo_alt: &str,
    content: &str,
    graphics: &RenderedGraphicMediaV1,
) -> String {
    let favicon = graphics
        .favicon
        .as_ref()
        .map_or_else(String::new, |(path, mime)| {
            format!(
                "<link rel=\"icon\" type=\"{}\" href=\"{}\">\n",
                escape_html(mime),
                escape_html(path)
            )
        });
    let logo = graphics
        .logo
        .as_ref()
        .map_or_else(String::new, |(path, _mime, width, height)| {
            format!(
                "<header>\n<img src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\">\n</header>\n",
                escape_html(path),
                // The alternative text describes the Site the logo identifies, never the Page or SEO title.
                escape_html(logo_alt),
                width,
                height
            )
        });
    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{title}</title>\n{description}{favicon}\
<link rel=\"canonical\" href=\"{canonical}\">\n</head>\n\
         <body>\n{logo}<main>\n<article>\n{content}</article>\n</main>\n</body>\n</html>\n",
        lang = escape_html(lang),
        title = escape_html(title),
        canonical = escape_html(canonical_url),
        content = content,
        favicon = favicon,
        logo = logo,
        description = description.map_or_else(String::new, |text| format!(
            "<meta name=\"description\" content=\"{}\">\n",
            escape_html(text)
        )),
    )
}

/// The digest that binds the rendered bytes to their revision and their target.
fn rendered_digest(
    manifest_sha256: &str,
    canonical_url: &str,
    lang: &str,
    title: &str,
    html: &str,
) -> String {
    let mut framing: Vec<u8> = Vec::with_capacity(128 + html.len());
    for field in [manifest_sha256, canonical_url, lang, title, html] {
        framing.extend_from_slice(&u64::try_from(field.len()).unwrap_or(u64::MAX).to_be_bytes());
        framing.extend_from_slice(field.as_bytes());
    }
    sha256_media_worker_bytes_v1(&framing).to_hex()
}

/// The exact ordered provenance comparison, exercised at its own private seam.
///
/// Every case uses **one identical source**: the same reference, the same content key and the same retained bytes. The
/// only differences are the qualified owners and the positions, so each refusal below is caused by provenance alone,
/// never by two different assets.
#[cfg(test)]
mod ordered_provenance_tests {
    use super::*;
    use solo_domain::{AssetNamespace, PropertyKey};
    use std::sync::Arc;

    const SOURCE: &str = "favicon.png";
    const KEY: &str = "sha256/0000000000000000000000000000000000000000000000000000000000000000.png";
    const DIGEST: &str = "0000000000000000000000000000000000000000000000000000000000000000";
    const PAGE: &str = "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001";
    const AUTHOR_A: &str = "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001";
    const AUTHOR_B: &str =
        "level=4;entity=acme;facet=secondary;site=corporate;page=home;locale=en-001";

    fn graphic(role: PropertyKey, declaring: &str, position: usize) -> ProjectedGraphicV1 {
        ProjectedGraphicV1 {
            role,
            namespace: AssetNamespace::Entity,
            reference: SOURCE.to_owned(),
            declaring_owner: declaring.to_owned(),
            origin_local_index: position,
        }
    }

    fn media(
        role: PropertyKey,
        declaring: Option<&str>,
        effective: &str,
        position: Option<usize>,
    ) -> ProjectedMediaV1 {
        ProjectedMediaV1::item(
            role,
            None,
            AssetNamespace::Entity,
            "image/png",
            1,
            1,
            KEY.to_owned(),
            DIGEST.to_owned(),
            SOURCE.to_owned(),
            position,
            declaring.map(str::to_owned),
            effective.to_owned(),
            Arc::from(vec![1u8, 2, 3]),
        )
    }

    fn association(
        entry_position: usize,
        role: PropertyKey,
        declaring: Option<&str>,
        effective: &str,
        position: Option<usize>,
    ) -> DeliveryAssociationV1 {
        DeliveryAssociationV1 {
            entry_position,
            content_key: KEY.to_owned(),
            suffix: KEY.to_owned(),
            emitted_path: format!("/_solo/media/{KEY}"),
            role,
            slot: None,
            namespace: AssetNamespace::Entity,
            reference: SOURCE.to_owned(),
            origin_local_index: position,
            declaring_owner: declaring.map(str::to_owned),
            effective_owner: effective.to_owned(),
            output_sha256: DIGEST.to_owned(),
        }
    }

    fn check(
        graphics: &[ProjectedGraphicV1],
        media: &[ProjectedMediaV1],
        associations: &[DeliveryAssociationV1],
    ) -> Result<(), PageProjectionRefusalV1> {
        verify_ordered_provenance_v1(graphics, media, associations, PAGE)
    }

    fn two_layers() -> [ProjectedGraphicV1; 2] {
        [
            graphic(PropertyKey::GraphicFavicon, AUTHOR_A, 0),
            graphic(PropertyKey::GraphicBackground, AUTHOR_A, 1),
        ]
    }

    #[test]
    fn identical_provenance_is_accepted() {
        let graphics = two_layers();
        let items = [
            media(PropertyKey::GraphicFavicon, Some(AUTHOR_A), PAGE, Some(0)),
            media(
                PropertyKey::GraphicBackground,
                Some(AUTHOR_A),
                PAGE,
                Some(1),
            ),
        ];
        let associations = [
            association(
                0,
                PropertyKey::GraphicFavicon,
                Some(AUTHOR_A),
                PAGE,
                Some(0),
            ),
            association(
                1,
                PropertyKey::GraphicBackground,
                Some(AUTHOR_A),
                PAGE,
                Some(1),
            ),
        ];
        assert_eq!(check(&graphics, &items, &associations), Ok(()));
    }

    /// The defect this round closes: media **and** association agree on the same wrong declaring owner.
    #[test]
    fn mutually_consistent_wrong_declaring_owner_is_refused() {
        let graphics = two_layers();
        let items = [
            media(PropertyKey::GraphicFavicon, Some(AUTHOR_A), PAGE, Some(0)),
            media(
                PropertyKey::GraphicBackground,
                Some(AUTHOR_B),
                PAGE,
                Some(1),
            ),
        ];
        let associations = [
            association(
                0,
                PropertyKey::GraphicFavicon,
                Some(AUTHOR_A),
                PAGE,
                Some(0),
            ),
            association(
                1,
                PropertyKey::GraphicBackground,
                Some(AUTHOR_B),
                PAGE,
                Some(1),
            ),
        ];
        let refusal =
            check(&graphics, &items, &associations).expect_err("agreement is not evidence");
        assert_eq!(refusal.detail(), "ordered-provenance");
    }

    /// The same defect for the authored position: both records agree on the wrong index.
    #[test]
    fn mutually_consistent_wrong_origin_index_is_refused() {
        let graphics = two_layers();
        let items = [
            media(PropertyKey::GraphicFavicon, Some(AUTHOR_A), PAGE, Some(0)),
            media(
                PropertyKey::GraphicBackground,
                Some(AUTHOR_A),
                PAGE,
                Some(0),
            ),
        ];
        let associations = [
            association(
                0,
                PropertyKey::GraphicFavicon,
                Some(AUTHOR_A),
                PAGE,
                Some(0),
            ),
            association(
                1,
                PropertyKey::GraphicBackground,
                Some(AUTHOR_A),
                PAGE,
                Some(0),
            ),
        ];
        let refusal = check(&graphics, &items, &associations)
            .expect_err("a repeated wrong position is still wrong");
        assert_eq!(refusal.detail(), "ordered-provenance");
    }

    #[test]
    fn foreign_effective_owner_is_refused() {
        let graphics = [graphic(PropertyKey::GraphicFavicon, AUTHOR_A, 0)];
        let items = [media(
            PropertyKey::GraphicFavicon,
            Some(AUTHOR_A),
            AUTHOR_B,
            Some(0),
        )];
        let associations = [association(
            0,
            PropertyKey::GraphicFavicon,
            Some(AUTHOR_A),
            PAGE,
            Some(0),
        )];
        assert_eq!(
            check(&graphics, &items, &associations)
                .expect_err("foreign owner")
                .detail(),
            "ordered-provenance"
        );
    }

    #[test]
    fn reordered_layers_are_refused() {
        let graphics = two_layers();
        let items = [
            media(
                PropertyKey::GraphicBackground,
                Some(AUTHOR_A),
                PAGE,
                Some(1),
            ),
            media(PropertyKey::GraphicFavicon, Some(AUTHOR_A), PAGE, Some(0)),
        ];
        let associations = [
            association(
                0,
                PropertyKey::GraphicBackground,
                Some(AUTHOR_A),
                PAGE,
                Some(1),
            ),
            association(
                1,
                PropertyKey::GraphicFavicon,
                Some(AUTHOR_A),
                PAGE,
                Some(0),
            ),
        ];
        assert_eq!(
            check(&graphics, &items, &associations)
                .expect_err("reorder")
                .detail(),
            "ordered-provenance"
        );
    }

    #[test]
    fn mismatched_ordered_position_is_refused() {
        let graphics = [graphic(PropertyKey::GraphicFavicon, AUTHOR_A, 0)];
        let items = [media(
            PropertyKey::GraphicFavicon,
            Some(AUTHOR_A),
            PAGE,
            Some(0),
        )];
        let associations = [association(
            1,
            PropertyKey::GraphicFavicon,
            Some(AUTHOR_A),
            PAGE,
            Some(0),
        )];
        assert_eq!(
            check(&graphics, &items, &associations)
                .expect_err("wrong position")
                .detail(),
            "ordered-provenance"
        );
    }

    #[test]
    fn extra_association_is_refused() {
        let graphics = [graphic(PropertyKey::GraphicFavicon, AUTHOR_A, 0)];
        let items = [media(
            PropertyKey::GraphicFavicon,
            Some(AUTHOR_A),
            PAGE,
            Some(0),
        )];
        let associations = [
            association(
                0,
                PropertyKey::GraphicFavicon,
                Some(AUTHOR_A),
                PAGE,
                Some(0),
            ),
            association(
                1,
                PropertyKey::GraphicFavicon,
                Some(AUTHOR_A),
                PAGE,
                Some(1),
            ),
        ];
        assert!(check(&graphics, &items, &associations).is_err());
    }

    /// The projection's own visibility decision, over a **real** integrated manifest — not a stamped constant.
    ///
    /// A rendered Page takes the visibility the validated ledger decided for its own canonical route, which is the same
    /// claim the required inventory is built from, so the two cannot disagree about discovery. Proven with one public
    /// and one unlisted representation: the unlisted Page keeps its route and becomes undiscoverable, and its neighbour
    /// stays public. An owner the ledger never claims is not "unlisted" here — this function answers only the discovery
    /// question, and delivery for an unclaimed owner is refused by its own guard (`required_representations_v1`),
    /// which is exactly why the two boundaries are asserted separately.
    #[test]
    fn the_rendered_visibility_is_the_ledgers_own_decision() {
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
              "sourceCandidates": { "json": "pages/home.en-001.json" } } ] },
          { "id": "vault", "label": "Vault", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/vault" }, "visibility": "unlisted",
              "sourceCandidates": { "json": "pages/vault.en-001.json" } } ] } ] } ] } ] }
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

        assert_eq!(
            canonical_visibility_v1(resolver.ledger(), &owner("home")),
            RepresentationVisibilityV1::Public,
            "the rendered Page is as discoverable as the ledger decided"
        );
        assert_eq!(
            canonical_visibility_v1(resolver.ledger(), &owner("vault")),
            RepresentationVisibilityV1::Unlisted,
            "an unlisted representation renders undiscoverable, not undiscoverable-and-absent"
        );
        assert_eq!(
            canonical_visibility_v1(resolver.ledger(), &owner("absent")),
            RepresentationVisibilityV1::Public,
            "no claim is not an unlisted claim; delivery refuses an unclaimed owner on its own boundary"
        );
    }
}

/// The **derived media coordinate** is a private address, and the index that derives it is the boundary that owns it.
///
/// A media path is never authored: it is `Site base + /_solo/media/sha256/<digest>.<ext>`. Two decisions therefore
/// belong here rather than at a transport. The first is whether the coordinate a Site would answer is already a
/// route that Site claims — a collision, refused outright, because an approved index must never contain a path the
/// Site's own ledger has already spoken for. The second is whether one content-addressed output keeps the exact
/// ordered provenance of every authored value that resolves to it.
///
/// Every case below uses the index's own seam (`of`, `records`, `associations`); no transport and no Page is
/// involved, so nothing here can pass by rendering something the index would have refused.
#[cfg(test)]
mod media_coordinate_tests {
    use super::*;
    use solo_domain::{AssetNamespace, PropertyKey};
    use std::sync::Arc;

    const ORIGIN: &str = "https://example.org";
    const BASE: &str = "/shop";
    const PAGE: &str = "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001";
    const FACET: &str = "level=2;entity=acme;facet=main";
    const SOURCE: &str = "favicon.png";
    const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    fn key() -> String {
        format!("sha256/{DIGEST}.png")
    }

    fn media(role: PropertyKey, position: usize) -> ProjectedMediaV1 {
        ProjectedMediaV1::item(
            role,
            None,
            AssetNamespace::Entity,
            "image/png",
            1,
            1,
            key(),
            DIGEST.to_owned(),
            SOURCE.to_owned(),
            Some(position),
            Some(FACET.to_owned()),
            PAGE.to_owned(),
            Arc::from(vec![1u8, 2, 3]),
        )
    }

    /// The one derived coordinate of this Site, and the claims it must and must not be compared with.
    #[test]
    fn a_non_root_media_coordinate_collides_only_with_its_own_base_prefixed_claim() {
        let route = SiteRouteV1::new(ORIGIN, BASE);
        let items = [media(PropertyKey::GraphicFavicon, 0)];
        let suffix = media_path("", &key()).expect("the approved key has an addressable shape");
        let coordinate = route.path_coordinate(&suffix);
        assert_eq!(
            coordinate,
            format!("{BASE}{suffix}"),
            "the measured coordinate is the Site's own base followed by the derived suffix"
        );
        assert!(
            coordinate.starts_with(&format!("{BASE}{RESERVED_MEDIA_ROUTE_PREFIX_V1}/sha256/")),
            "the derived coordinate is inside the reserved media namespace: {coordinate}"
        );

        // Accepted: a Site that claims no such path keeps its delivery, and holding the index authorises nothing.
        let index = DeliveryIndexV1::of(&items, &route, &[])
            .expect("an unclaimed coordinate is a delivery");
        assert_eq!(index.records().len(), 1);
        assert_eq!(index.records()[0].emitted_path(), route.emitted(&suffix));
        assert_eq!(index.route(), &route);
        assert!(
            !index.route().grants_serving_authority(),
            "deriving a coordinate answers nothing; serving stays another authority's decision"
        );

        // Accepted: the base-less suffix is a **different** coordinate — a root Site's path, not this one's — so a
        // claim on it does not describe the path this Site answers.
        DeliveryIndexV1::of(&items, &route, std::slice::from_ref(&suffix)).expect(
            "a claim on the base-less suffix is not a claim on this base-prefixed coordinate",
        );

        // Accepted: a sibling coordinate that differs only in its last segment is a different path.
        DeliveryIndexV1::of(&items, &route, &[format!("{coordinate}.bak")])
            .expect("whole-coordinate equality, never a prefix match");

        // Refused: exactly the coordinate this Site answers is already a route claim, with its own cause.
        let refused = DeliveryIndexV1::of(&items, &route, std::slice::from_ref(&coordinate))
            .expect_err("a coordinate the Site's own ledger claims can never become a delivery");
        assert_eq!(
            refused.kind(),
            PageProjectionRefusalKindV1::MediaPathCollision
        );
        assert_eq!(refused.kind().token(), "media-path-collision");
        assert_eq!(refused.detail(), "route");

        // The same rule at the root, where suffix and coordinate are one string: what refuses a collision is the
        // claim, not the namespace the path happens to sit in.
        let root = SiteRouteV1::new(ORIGIN, "");
        let root_refused = DeliveryIndexV1::of(&items, &root, std::slice::from_ref(&suffix))
            .expect_err("a root Site's claimed suffix collides with its own derived coordinate");
        assert_eq!(
            root_refused.kind(),
            PageProjectionRefusalKindV1::MediaPathCollision
        );
        println!(
            "media_coordinate base={BASE} suffix={} claimed=refused sibling=accepted base_less=accepted",
            suffix.len()
        );
    }

    /// Two authored values that resolve to one output are one delivery and **two** ordered sources.
    ///
    /// The pair is the case that loses provenance if a shared key is allowed to collapse entries: the bytes cannot
    /// tell the two layers apart, so only the retained sources can. Each keeps its own role, namespace, authored
    /// reference, authored position, declaring owner and the Page's effective owner, in entry order.
    #[test]
    fn one_content_addressed_output_keeps_both_ordered_sources_and_their_owners() {
        let route = SiteRouteV1::new(ORIGIN, BASE);
        let items = [
            media(PropertyKey::GraphicFavicon, 0),
            media(PropertyKey::GraphicBackground, 1),
        ];
        let index = DeliveryIndexV1::of(&items, &route, &[])
            .expect("two values resolving to one output are one delivery");
        assert_eq!(index.records().len(), 1, "one content identity is one path");
        assert_eq!(
            index.associations().len(),
            2,
            "every authored value stays its own ordered entry"
        );
        let record = &index.records()[0];
        assert_eq!(record.sources().len(), 2);
        for (position, source) in record.sources().iter().enumerate() {
            assert_eq!(source.effective_owner(), PAGE);
            assert_eq!(
                source.declaring_owner(),
                Some(FACET),
                "the owner that authored the inherited value is retained, not recomputed"
            );
            assert_eq!(source.namespace(), AssetNamespace::Entity);
            assert_eq!(source.reference(), SOURCE);
            assert_eq!(source.origin_local_index(), Some(position));
        }
        assert_eq!(record.sources()[0].role(), PropertyKey::GraphicFavicon);
        assert_eq!(
            record.sources()[1].role(),
            PropertyKey::GraphicBackground,
            "the authored order is the record's own source order"
        );
        for (position, association) in index.associations().iter().enumerate() {
            assert_eq!(association.entry_position(), position);
            assert_eq!(association.effective_owner(), PAGE);
            assert_eq!(association.declaring_owner(), Some(FACET));
            assert_eq!(association.namespace_token(), "entity");
            assert_eq!(association.origin_local_index(), Some(position));
            assert_eq!(
                association.emitted_path(),
                record.emitted_path(),
                "both entries name the one delivery rather than inventing a second address"
            );
            assert_eq!(association.output_sha256(), DIGEST);
        }
        println!("media_coordinate records=1 associations=2 sources=2 addresses=1");
    }
}
