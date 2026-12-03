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
//! * **visibility** is the resolver's own answer, and unlisted representations stay refused at this bounded stage.
//!   That is a stage limitation, not a delivery policy: an unlisted direct route must still be served later, without
//!   projection, navigation, alternates or discovery.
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
pub fn project_sealed_page_v1(
    seal: &crate::candidate_seal::SealedCandidateV1,
    snapshot: &IntegratedSiteSnapshotV1,
    ledger: &RouteClaimLedgerV1,
    resolution: &RequestResolutionV1,
    media: &ApprovedPageMediaV1,
) -> Result<ProjectedPageV1, PageProjectionRefusalV1> {
    use PageProjectionRefusalKindV1 as Kind;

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
    // The media must belong to exactly this candidate revision, or the page would be bound to another run.
    if media.manifest_sha256() != snapshot.source_digest() {
        return Err(PageProjectionRefusalV1::new(Kind::ForeignRevision, "media"));
    }
    let owner = sealed.owner().clone();
    // A package prepared for another owner, or read through another root, is not this page's media.
    if let Some(package_owner) = media.owner() {
        if package_owner != &owner {
            return Err(PageProjectionRefusalV1::new(
                Kind::OwnerSubstitution,
                "owner",
            ));
        }
        match (media.entity_root(), seal.root_evidence()) {
            (Some(media_root), Some(seal_root)) if media_root == seal_root => {}
            _ => return Err(PageProjectionRefusalV1::new(Kind::ForeignRoot, "root")),
        }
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
    // content keys. Nothing here reads a source, and nothing here constructs a URL.
    let mut delivered: Vec<(String, String)> = Vec::new();
    for item in media.media() {
        delivered.push((
            item.content_key().to_owned(),
            item.output_sha256().to_owned(),
        ));
    }

    let facts_of = effective_property_facts(snapshot, &owner)?;
    // Every eligible effective public graphic must be present exactly once, and no media may carry a role this
    // page does not select. An empty or partial media set can therefore never silently drop or add a graphic,
    // which is what keeps the empty test seam honest.
    let mut matched = 0_usize;
    for graphic in &facts_of.graphics {
        let mut items = media
            .media()
            .iter()
            .filter(|item| item.role() == graphic.role());
        if items.next().is_none() {
            return Err(PageProjectionRefusalV1::new(Kind::MediaIncomplete, "media"));
        }
        if items.next().is_some() {
            return Err(PageProjectionRefusalV1::new(
                Kind::MediaForeignRole,
                "duplicate",
            ));
        }
        matched += 1;
    }
    if media.media().len() != matched {
        return Err(PageProjectionRefusalV1::new(
            Kind::MediaForeignRole,
            "media",
        ));
    }
    let graphics = RenderedGraphicMediaV1::derive(media.media(), &base_prefix)?;
    let facts = QualifiedPageFactsV1 {
        owner: owner.clone(),
        site_label,
        page_label,
        locale: sealed.declared_locale().to_owned(),
        canonical_url: canonical_url.clone(),
        visibility: RepresentationVisibilityV1::Public,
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
        rendered.html(),
        &graphics,
    );

    // The rendered identity: revision, candidate digest, owner, locator, member, language, title, delivered assets and
    // the exact HTML. Nothing about this Page can be re-attributed without changing it.
    let mut identity: Vec<Vec<u8>> = vec![
        PAGE_PROJECTION_PROFILE_V1.as_bytes().to_vec(),
        seal.manifest_sha256().as_bytes().to_vec(),
        seal.digest().as_bytes().to_vec(),
        owner.describe().into_bytes(),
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
        candidate_digest: Some(seal.digest().to_owned()),
        selected_locator: sealed.locator().to_owned(),
        delivered_assets: delivered,
        media: media.media().to_vec(),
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
    bytes: Vec<u8>,
}

impl ProjectedMediaV1 {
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

    /// The immutable retained output bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// The approved media of exactly one candidate revision, as a Page projection consumes it.
///
/// The only production constructor is [`crate::ApprovedV2PackageV1::page_media`], so a Page cannot be handed
/// media that no approved package produced. The test seam below is empty by construction: it can stand in for
/// a candidate that authored no eligible graphic, and it can never manufacture retained bytes.
///
/// The value also carries the owner and the physical Entity root the package was prepared through, so the
/// projection can refuse a package prepared for another owner or read from another root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovedPageMediaV1 {
    manifest_sha256: String,
    owner: Option<QualifiedOwnerV1>,
    entity_root: Option<solo_application::PhysicalIdentityV1>,
    media: Vec<ProjectedMediaV1>,
}

impl ApprovedPageMediaV1 {
    /// Builds the media view of one approved package.
    #[must_use]
    pub(crate) fn from_parts(
        manifest_sha256: String,
        owner: QualifiedOwnerV1,
        entity_root: Option<solo_application::PhysicalIdentityV1>,
        media: Vec<ProjectedMediaV1>,
    ) -> Self {
        Self {
            manifest_sha256,
            owner: Some(owner),
            entity_root,
            media,
        }
    }

    /// The owner this package was prepared for, when it came from an approved package.
    #[must_use]
    pub fn owner(&self) -> Option<&QualifiedOwnerV1> {
        self.owner.as_ref()
    }

    /// The physical Entity root this package was prepared through, when it was a held root.
    #[must_use]
    pub const fn entity_root(&self) -> Option<solo_application::PhysicalIdentityV1> {
        self.entity_root
    }

    /// An **empty** media view for the named candidate revision.
    ///
    /// Test-only: it carries no bytes, no content key and no owner, so it can stand in for a candidate that
    /// authored no eligible graphic but can never manufacture retained media evidence. A page that selects any
    /// graphic refuses it as `MediaIncomplete`, so it cannot be used to hide governed media either.
    #[doc(hidden)]
    #[must_use]
    pub fn test_seam_empty_v1(manifest_sha256: &str) -> Self {
        Self {
            manifest_sha256: manifest_sha256.to_owned(),
            owner: None,
            entity_root: None,
            media: Vec::new(),
        }
    }

    /// A Page-level constructor used by the approved package only.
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
        bytes: Vec<u8>,
    ) -> ProjectedMediaV1 {
        ProjectedMediaV1 {
            role,
            slot,
            namespace,
            mime,
            width,
            height,
            content_key,
            output_sha256,
            bytes,
        }
    }

    /// The candidate revision these media belong to.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// Every approved media item, in package entry order.
    #[must_use]
    pub fn media(&self) -> &[ProjectedMediaV1] {
        &self.media
    }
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
    /// Derives the renderable references from the approved media.
    ///
    /// Only roles whose governed presentation exists are rendered: the favicon and the logo. Every other role
    /// stays a typed ordered record on the Page, so nothing is invented for it.
    fn derive(
        media: &[ProjectedMediaV1],
        base_prefix: &str,
    ) -> Result<Self, PageProjectionRefusalV1> {
        let mut favicon = None;
        let mut logo = None;
        for item in media {
            let path = media_path(base_prefix, item.content_key()).ok_or_else(|| {
                PageProjectionRefusalV1::new(
                    PageProjectionRefusalKindV1::MediaReferenceInvalid,
                    "key",
                )
            })?;
            if item.role() == solo_domain::PropertyKey::GraphicFavicon {
                favicon = Some((path, item.mime()));
            } else if item.role() == solo_domain::PropertyKey::GraphicLogo {
                logo = Some((path, item.mime(), item.width(), item.height()));
            }
        }
        Ok(Self { favicon, logo })
    }
}

/// The single reserved path one approved content key is served under.
///
/// The key must be the accepted `sha256/<lowercase hex>` shape, so the derived path can carry no scheme, no
/// traversal and no authored filename.
fn media_path(base_prefix: &str, content_key: &str) -> Option<String> {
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
        let Some(record) = public.property(key) else {
            continue;
        };
        // Every ordered effective public value is kept. Taking only the first would silently drop the second to
        // fourth accepted background layers, and dropping the namespace would make an Entity reference and a
        // Platform reference indistinguishable.
        for value in record.values() {
            if let solo_domain::PropertyValueV1::Graphic(reference) = value {
                graphics.push(ProjectedGraphicV1 {
                    role: key,
                    namespace: reference.namespace(),
                    reference: reference.reference().to_owned(),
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
fn authorised_paths(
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
        visibility: RepresentationVisibilityV1::Public,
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
                escape_html(title),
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
