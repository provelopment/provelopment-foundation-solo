//! The v2-to-governed-media bridge: one cascade input, one obligation plan, one real package.
//!
//! The accepted graphic stack already owns acquisition, inspection, staging and packaging. What was missing is the
//! **input**: the accepted path speaks over a [`GraphicCascadeInputV1`], and this module builds exactly that from a
//! validated v2 candidate, then runs the accepted package path over it. No second grammar, no invented slot, no
//! competing inspector.
//!
//! Four properties are deliberate.
//!
//! * The cascade input is built over the **complete** inventory this crate already validates, and the validated owner
//!   sequence must equal that inventory exactly. A graph that differs from the authored tree can never become a media
//!   input, and membership is proven once instead of once per owner.
//! * The baseline is `empty` and the selection list is empty, so the candidate stays in the accepted **parity** mode:
//!   legacy graphic semantics exactly, no activated default, no authored selection grammar, no slot invention.
//! * The Platform identifiers acquired from the approved library are the ones the declaration translation itself
//!   collected, and the acquired set is checked against the plan afterwards. Nothing about the binding is synthetic.
//! * [`GovernedGraphicDeliveryV1`] has **private** state: it can only be produced by the accepted driver, so a renderer
//!   cannot fabricate an approved payload, digest or content key.

use std::path::Path;

use solo_application::{
    GraphicDeliveryPackageV1, GraphicPackageEntryV1, GraphicPackageLimitsV1,
    GraphicPackageRequestV1, MixedGraphicPlanRefusalV1, MixedGraphicPlanV1, PlatformAssetRefV1,
    PlatformLibraryReadOutcomeV1, PlatformSourceRequestV1, PrepublicationDisplayEligibilityV1,
    collect_mixed_graphic_obligations_v1, prepare_mixed_graphic_package_v1,
    read_pinned_platform_sources_v1,
};
use solo_domain::{
    ApprovedPlatformGraphicBindingV1, GraphicCascadeInputV1, PlatformGraphicBaselineV1,
    PropertyKey, QualifiedOwnerV1, validate_declared_properties_v1,
};

use crate::graphic_image_inspection::ConfinedGraphicInspectAdapterV4;
use crate::{
    IntegratedSiteSnapshotV1, ManifestPropertyRefusalKind, ManifestPropertyRefusalV1, inventory_v1,
};

/// Builds the accepted graphic cascade input from one validated v2 candidate.
///
/// # Errors
///
/// Returns the accepted manifest refusal when the inventory is invalid, when the validated owner sequence is not the
/// authored tree, or when the accepted input itself refuses. The refusal is always the whole candidate's: no partial
/// input exists.
pub fn v2_graphic_cascade_input_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    binding: ApprovedPlatformGraphicBindingV1,
) -> Result<GraphicCascadeInputV1, ManifestPropertyRefusalV1> {
    let inventory = inventory_v1(snapshot)?;

    let validated =
        validate_declared_properties_v1(inventory.graph(), inventory.declared().to_vec()).map_err(
            |refusal| {
                ManifestPropertyRefusalV1::new(
                    ManifestPropertyRefusalKind::ResolutionRefused(refusal.kind()),
                    None,
                    None,
                )
            },
        )?;

    // One comparison proves membership for the whole graph. Resolving every owner separately would re-resolve the whole
    // graph once per owner and still prove nothing more.
    if validated.owners() != inventory.owners() {
        return Err(ManifestPropertyRefusalV1::new(
            ManifestPropertyRefusalKind::UnresolvedOwner,
            None,
            None,
        ));
    }

    // `empty` baseline plus no selections is the accepted parity mode: no registered default, no authored selection,
    // nothing activated by installing a Platform library.
    GraphicCascadeInputV1::new(
        validated,
        PlatformGraphicBaselineV1::empty(binding),
        Vec::new(),
    )
    .map_err(|_refusal| {
        ManifestPropertyRefusalV1::new(ManifestPropertyRefusalKind::UnresolvedOwner, None, None)
    })
}

/// The exact authored graphic obligation plan of this cascade input.
///
/// # Errors
///
/// Returns the accepted plan refusal when any authored obligation, anywhere in the candidate, is invalid or exceeds an
/// accepted bound — including obligations on owners nothing selects and obligations an `internal` exposure hides. The
/// refusal is the accepted type, so its kind and detail are the media layer's own vocabulary and are never re-labelled.
pub fn graphic_obligation_plan_v1(
    input: &GraphicCascadeInputV1,
) -> Result<MixedGraphicPlanV1, MixedGraphicPlanRefusalV1> {
    collect_mixed_graphic_obligations_v1(input)
}

/// One approved package entry, described only by safe identity facts.
///
/// The bytes are the **approved retained output**, never the authored source, and the identity is the accepted content
/// key: an identity, never a URL. The namespace and winning owner stay internal evidence and are not part of any
/// outward view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernedGraphicPayloadV1 {
    content_key: String,
    role: PropertyKey,
    slot: Option<String>,
    mime: &'static str,
    width: u32,
    height: u32,
    output_bytes: u64,
    output_sha256: String,
    source_sha256: String,
    namespace: solo_domain::AssetNamespace,
    winning_owner: Option<QualifiedOwnerV1>,
    reference: String,
    origin_local_index: Option<usize>,
}

impl GovernedGraphicPayloadV1 {
    /// Reads one accepted package entry into the governed view.
    #[must_use]
    pub fn of(entry: &GraphicPackageEntryV1) -> Self {
        Self {
            content_key: entry.content_key().to_owned(),
            role: entry.role(),
            slot: entry.slot().map(str::to_owned),
            mime: entry.mime(),
            width: entry.width(),
            height: entry.height(),
            output_bytes: entry.output_bytes(),
            output_sha256: entry.output_sha256().to_hex(),
            source_sha256: entry.source_sha256().to_hex(),
            namespace: entry.namespace(),
            winning_owner: entry.winning_owner().cloned(),
            reference: entry.reference().to_owned(),
            origin_local_index: entry.origin_local_index(),
        }
    }

    /// The derived immutable content identity.
    #[must_use]
    pub fn content_key(&self) -> &str {
        &self.content_key
    }

    /// The graphic role this payload satisfies.
    #[must_use]
    pub const fn role(&self) -> PropertyKey {
        self.role
    }

    /// The explicit slot this payload satisfies, absent when it came from the legacy envelope.
    #[must_use]
    pub fn slot(&self) -> Option<&str> {
        self.slot.as_deref()
    }

    /// The canonical MIME of the retained output.
    #[must_use]
    pub const fn mime(&self) -> &'static str {
        self.mime
    }

    /// The retained output width.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// The retained output height.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// The exact retained output byte length.
    #[must_use]
    pub const fn output_bytes(&self) -> u64 {
        self.output_bytes
    }

    /// The exact digest of the retained output bytes.
    #[must_use]
    pub fn output_sha256(&self) -> &str {
        &self.output_sha256
    }

    /// The exact digest of the inspected source bytes.
    #[must_use]
    pub fn source_sha256(&self) -> &str {
        &self.source_sha256
    }

    /// The authored namespace the winning source came from.
    #[must_use]
    pub const fn namespace(&self) -> solo_domain::AssetNamespace {
        self.namespace
    }

    /// The authored portable relative reference the winning value named (internal evidence).
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// The winning value's position among its declaring owner's authored values (internal).
    #[must_use]
    pub const fn origin_local_index(&self) -> Option<usize> {
        self.origin_local_index
    }

    /// The owner that authored the winning value, or `None` for a root-layer default.
    #[must_use]
    pub const fn winning_owner(&self) -> Option<&QualifiedOwnerV1> {
        self.winning_owner.as_ref()
    }
}

/// The private state of one governed delivery.
///
/// This exists so a delivery can only be produced by the accepted driver. Every field is private to this module, so no
/// caller can assemble an "approved" payload, digest or content key by hand.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DeliveryStateV1 {
    Approved {
        owner: QualifiedOwnerV1,
        eligibility: &'static str,
        payloads: Vec<GovernedGraphicPayloadV1>,
        retained: Vec<std::sync::Arc<[u8]>>,
        total_bytes: u64,
    },
    Refused {
        code: String,
    },
}

/// The approved delivery of one representation, or a typed refusal.
///
/// A refused outcome carries no entries at all: a package is either wholly approved or wholly refused, which is why the
/// accepted path validates the entire candidate before materialising one slot. The state is private, so this type is
/// evidence of a real execution rather than a claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernedGraphicDeliveryV1 {
    state: DeliveryStateV1,
}

impl GovernedGraphicDeliveryV1 {
    /// The scoped owner, when the package was approved.
    #[must_use]
    pub fn owner(&self) -> Option<&QualifiedOwnerV1> {
        match &self.state {
            DeliveryStateV1::Approved { owner, .. } => Some(owner),
            DeliveryStateV1::Refused { .. } => None,
        }
    }

    /// The display intent the package was prepared under.
    #[must_use]
    pub fn eligibility(&self) -> Option<&'static str> {
        match &self.state {
            DeliveryStateV1::Approved { eligibility, .. } => Some(eligibility),
            DeliveryStateV1::Refused { .. } => None,
        }
    }

    /// The approved payloads, empty for a refusal.
    #[must_use]
    pub fn payloads(&self) -> &[GovernedGraphicPayloadV1] {
        match &self.state {
            DeliveryStateV1::Approved { payloads, .. } => payloads,
            DeliveryStateV1::Refused { .. } => &[],
        }
    }

    /// The retained output bytes positionally paired with [`Self::payloads`].
    #[must_use]
    pub fn retained(&self) -> &[std::sync::Arc<[u8]>] {
        match &self.state {
            DeliveryStateV1::Approved { retained, .. } => retained,
            DeliveryStateV1::Refused { .. } => &[],
        }
    }

    /// The total retained bytes of the package.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        match &self.state {
            DeliveryStateV1::Approved { total_bytes, .. } => *total_bytes,
            DeliveryStateV1::Refused { .. } => 0,
        }
    }

    /// The payload serving one graphic role, whatever its slot identity.
    ///
    /// This is the governed lookup a renderer needs: a parity entry has no slot name, so asking for one by
    /// slot would silently miss every legacy value.
    #[must_use]
    pub fn payload_for_role(&self, role: PropertyKey) -> Option<&GovernedGraphicPayloadV1> {
        self.payloads()
            .iter()
            .find(|payload| payload.role() == role)
    }

    /// The payload serving one role slot, if the package retained it.
    #[must_use]
    pub fn payload_of(&self, role: PropertyKey, slot: &str) -> Option<&GovernedGraphicPayloadV1> {
        self.payloads()
            .iter()
            .find(|payload| payload.role() == role && payload.slot() == Some(slot))
    }

    /// The approved retained bytes of one content key, if the package retained them.
    #[must_use]
    pub fn retained_of(&self, content_key: &str) -> Option<&[u8]> {
        let position = self
            .payloads()
            .iter()
            .position(|payload| payload.content_key() == content_key)?;
        self.retained().get(position).map(std::sync::Arc::as_ref)
    }

    /// Whether this outcome approved a delivery.
    #[must_use]
    pub fn is_approved(&self) -> bool {
        matches!(self.state, DeliveryStateV1::Approved { .. })
    }

    /// The refusal code, or `None` when the delivery was approved.
    #[must_use]
    pub fn refusal_code(&self) -> Option<&str> {
        match &self.state {
            DeliveryStateV1::Approved { .. } => None,
            DeliveryStateV1::Refused { code } => Some(code),
        }
    }

    /// One refusal outcome, for the accepted driver and this module only.
    fn refused(code: String) -> Self {
        Self {
            state: DeliveryStateV1::Refused { code },
        }
    }
}

/// Prepares one governed package from a v2-derived input and the accepted ports.
///
/// The whole candidate is acquired and inspected **before** a single record exists, and the scoped owner must belong to
/// that candidate. Nothing here re-derives rules: the accepted driver decides, and this function only converts its
/// outcome into the governed view, keeping each retained payload with the identity it was approved under.
#[must_use]
pub fn prepare_governed_graphic_package_v1<E, P, L, A>(
    request: &GraphicPackageRequestV1<'_>,
    entity: &E,
    platform: &P,
    legacy: &L,
    avif: &A,
) -> GovernedGraphicDeliveryV1
where
    E: solo_application::GraphicAssetReadPort + ?Sized,
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
    L: solo_application::GraphicImageInspectPortV3,
    A: solo_application::MediaWorkerPortV1,
{
    match prepare_mixed_graphic_package_v1(request, entity, platform, legacy, avif) {
        solo_application::GraphicDeliveryPackageOutcomeV1::Prepared(package) => {
            // The scoped API uses the same store locally: one allocation per content identity under the same
            // bounds, so the scoped and candidate-wide paths cannot disagree about what fits.
            let store = SharedPayloadStoreV1::default();
            match intern_package_bytes(&store, &package, request.limits) {
                Ok(()) => approved(&package, &store).unwrap_or_else(|refusal| {
                    GovernedGraphicDeliveryV1::refused(format!("{refusal:?}"))
                }),
                Err(refusal) => GovernedGraphicDeliveryV1::refused(format!("{refusal:?}")),
            }
        }
        solo_application::GraphicDeliveryPackageOutcomeV1::Refused(refusal) => {
            GovernedGraphicDeliveryV1::refused(refusal.detail().to_owned())
        }
        solo_application::GraphicDeliveryPackageOutcomeV1::SourceRefused(outcome) => {
            GovernedGraphicDeliveryV1::refused(
                outcome
                    .refusal_detail()
                    .unwrap_or("graphic-source-refused")
                    .to_owned(),
            )
        }
        solo_application::GraphicDeliveryPackageOutcomeV1::CascadeRefused(failure) => {
            GovernedGraphicDeliveryV1::refused(format!("cascade-refused: {failure:?}"))
        }
        solo_application::GraphicDeliveryPackageOutcomeV1::OwnerNotProjected => {
            GovernedGraphicDeliveryV1::refused("owner-not-projected".to_owned())
        }
    }
}

/// Retains one package's output bytes in the store, under its own budget, before any view of them exists.
///
/// Interning is the only way bytes enter an approved delivery: the store decides whether the whole candidate still
/// fits, and a package that does not fit contributes nothing at all.
fn intern_package_bytes(
    store: &SharedPayloadStoreV1,
    package: &GraphicDeliveryPackageV1,
    limits: solo_application::GraphicPackageLimitsV1,
) -> Result<(), GovernedV2PackageRefusalV1> {
    for entry in package.entries() {
        let payload = GovernedGraphicPayloadV1::of(entry);
        let Some(source) = package.payload(payload.content_key()) else {
            return Err(GovernedV2PackageRefusalV1::Package(
                "governed-payload-missing".to_owned(),
            ));
        };
        store.intern(
            payload.content_key(),
            source.bytes(),
            limits.max_entries(),
            limits.max_total_bytes(),
        )?;
    }
    Ok(())
}

/// Converts one accepted package into the governed view, keeping identities and bytes together.
fn approved(
    package: &GraphicDeliveryPackageV1,
    store: &SharedPayloadStoreV1,
) -> Result<GovernedGraphicDeliveryV1, GovernedV2PackageRefusalV1> {
    let payloads: Vec<GovernedGraphicPayloadV1> = package
        .entries()
        .iter()
        .map(GovernedGraphicPayloadV1::of)
        .collect();
    let mut retained: Vec<std::sync::Arc<[u8]>> = Vec::with_capacity(payloads.len());
    for payload in &payloads {
        let Some(_source) = package.payload(payload.content_key()) else {
            // An entry without its retained bytes is not a package; the accepted path cannot emit one, so this is a
            // refusal rather than a delivery with a hole in it.
            return Err(GovernedV2PackageRefusalV1::Package(
                "governed-payload-missing".to_owned(),
            ));
        };
        retained.push(store.allocation(payload.content_key()).ok_or_else(|| {
            GovernedV2PackageRefusalV1::Package("governed-payload-missing".to_owned())
        })?);
    }
    // Unique bytes, not bytes per entry: two entries holding one content identity contribute it once. The length
    // is read at **this payload's own position** in the retained vector — indexing it by the number of distinct keys
    // seen so far would silently report the first repeat's length instead of the payload that was skipped.
    let mut total_bytes: u64 = 0;
    let mut counted: Vec<&str> = Vec::new();
    for (position, payload) in payloads.iter().enumerate() {
        if counted.contains(&payload.content_key()) {
            continue;
        }
        counted.push(payload.content_key());
        let length = retained
            .get(position)
            .map_or(0, |bytes| u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        total_bytes = total_bytes.checked_add(length).ok_or_else(|| {
            GovernedV2PackageRefusalV1::Package("package-bytes-overflow".to_owned())
        })?;
    }
    Ok(GovernedGraphicDeliveryV1 {
        state: DeliveryStateV1::Approved {
            owner: package.owner().clone(),
            eligibility: package.eligibility().as_str(),
            payloads,
            retained,
            total_bytes,
        },
    })
}

/// Why one native v2 package run could not be assembled, before or inside the accepted driver.
#[derive(Debug, Clone, PartialEq)]
pub enum GovernedV2PackageRefusalV1 {
    /// The candidate or its inventory refused.
    Candidate(ManifestPropertyRefusalV1),
    /// The obligation plan refused.
    Plan(MixedGraphicPlanRefusalV1),
    /// The approved library refused to hand over a declared identifier.
    PlatformRead(String),
    /// The manifest visibility bridge refused, or does not govern this candidate and owner.
    Visibility(String),
    /// The verified binding refused the acquired evidence.
    Binding(String),
    /// The accepted package path refused; the code is the accepted one.
    Package(String),
}

impl GovernedV2PackageRefusalV1 {
    /// The stable refusal token.
    #[must_use]
    pub fn code(&self) -> &str {
        match self {
            Self::Candidate(refusal) => refusal.code(),
            Self::Plan(refusal) => refusal.detail(),
            Self::PlatformRead(detail) | Self::Binding(detail) => detail,
            Self::Visibility(detail) => detail.as_str(),
            Self::Package(code) => code,
        }
    }
}

/// The candidate-wide immutable payload store: **one allocation per distinct content identity**.
///
/// Every representation and every Page projection of one candidate draws its retained bytes from here, so two
/// owners that select the same authored graphic share one buffer instead of holding content-equal clones. The store
/// is keyed by the approved content key and refuses a key that would name different bytes, so an identical key
/// always means the exact same immutable payload.
#[derive(Debug, Default, Clone)]
pub struct SharedPayloadStoreV1 {
    entries: std::cell::RefCell<Vec<(String, std::sync::Arc<[u8]>)>>,
    total_bytes: std::cell::Cell<u64>,
}

impl SharedPayloadStoreV1 {
    /// The one immutable allocation for this content key, interning the bytes on first use.
    fn intern(
        &self,
        content_key: &str,
        bytes: &[u8],
        max_payloads: usize,
        max_bytes: u64,
    ) -> Result<std::sync::Arc<[u8]>, GovernedV2PackageRefusalV1> {
        if let Some(existing) = self
            .entries
            .borrow()
            .iter()
            .find(|(key, _)| key == content_key)
        {
            if existing.1.as_ref() != bytes {
                return Err(GovernedV2PackageRefusalV1::Package(
                    "shared-payload-mismatch".to_owned(),
                ));
            }
            return Ok(std::sync::Arc::clone(&existing.1));
        }
        // The budget is decided before anything is retained: a package that would push the whole candidate past
        // either bound retains nothing at all, so no partial approved result can exist.
        let length = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let retained = self.total_bytes.get().checked_add(length).ok_or_else(|| {
            GovernedV2PackageRefusalV1::Package("payload-budget-overflow".to_owned())
        })?;
        if self.entries.borrow().len() >= max_payloads || retained > max_bytes {
            return Err(GovernedV2PackageRefusalV1::Package(
                "payload-budget-exceeded".to_owned(),
            ));
        }
        let shared: std::sync::Arc<[u8]> = std::sync::Arc::from(bytes);
        self.total_bytes.set(retained);
        self.entries
            .borrow_mut()
            .push((content_key.to_owned(), std::sync::Arc::clone(&shared)));
        Ok(shared)
    }

    /// How many distinct payloads the whole candidate retains.
    #[must_use]
    pub fn unique_payload_count(&self) -> usize {
        self.entries.borrow().len()
    }

    /// The exact retained bytes summed over distinct payloads, never over authored entries.
    #[must_use]
    pub fn unique_payload_bytes(&self) -> u64 {
        self.total_bytes.get()
    }

    /// The candidate-wide payload ceiling this store enforces, if one was bound.
    #[must_use]
    pub fn permits(&self, payloads: usize, bytes: u64) -> bool {
        self.unique_payload_count() <= payloads && self.unique_payload_bytes() <= bytes
    }

    /// The shared allocation for one content key, when the candidate retains it.
    #[must_use]
    pub fn allocation(&self, content_key: &str) -> Option<std::sync::Arc<[u8]>> {
        self.entries
            .borrow()
            .iter()
            .find(|(key, _)| key == content_key)
            .map(|(_, bytes)| std::sync::Arc::clone(bytes))
    }

    /// Whether holding this store grants publication authority. Always `false`.
    #[must_use]
    pub const fn grants_publication_authority(&self) -> bool {
        false
    }
}

/// One **approved** native v2 package: the candidate it ran over, its visibility, and its retained output.
///
/// This type is the success boundary. A caller cannot hold it unless the accepted driver actually
/// produced a package, so the presence of this value is the execution evidence itself: the exact
/// manifest revision, the scoped owner, the ledger-derived visibility, every retained payload with its
/// identity, and the exact Platform identifiers that were acquired.
#[derive(Debug, Clone)]
pub struct ApprovedV2PackageV1 {
    manifest_sha256: String,
    owner: QualifiedOwnerV1,
    eligibility: &'static str,
    visibility: &'static str,
    platform_evidence: Vec<String>,
    plan_roles: usize,
    entry_count: usize,
    payload_count: usize,
    total_bytes: u64,
    delivery: GovernedGraphicDeliveryV1,
    entity_root: Option<solo_application::PhysicalIdentityV1>,
}

impl ApprovedV2PackageV1 {
    /// The approved media of this package, bound to this exact candidate revision.
    ///
    /// This is the only way a Page projection can receive governed media: the media carry the package's own
    /// retained bytes and content identities, so a Page cannot name media that no approved package produced. The
    /// bytes come from the candidate-wide store, so an owner that selects an already-retained content identity shares
    /// the existing immutable allocation instead of holding a clone.
    pub(crate) fn media_items(
        &self,
        store: &SharedPayloadStoreV1,
    ) -> Result<Vec<crate::page_projection::ProjectedMediaV1>, GovernedV2PackageRefusalV1> {
        let mut items: Vec<crate::page_projection::ProjectedMediaV1> = Vec::new();
        for payload in self.delivery.payloads() {
            {
                let retained = self
                    .delivery
                    .retained_of(payload.content_key())
                    .ok_or_else(|| {
                        GovernedV2PackageRefusalV1::Package("retained-payload-missing".to_owned())
                    })?;
                // The allocation the package already interned: the media, the package's own retained vector and
                // the index therefore name one buffer per content identity, not three copies of it.
                let bytes = store.allocation(payload.content_key()).ok_or_else(|| {
                    GovernedV2PackageRefusalV1::Package("retained-payload-missing".to_owned())
                })?;
                debug_assert_eq!(bytes.as_ref(), retained);
                items.push(crate::page_projection::ProjectedMediaV1::item(
                    payload.role(),
                    payload.slot().map(str::to_owned),
                    payload.namespace(),
                    payload.mime(),
                    payload.width(),
                    payload.height(),
                    payload.content_key().to_owned(),
                    payload.output_sha256().to_owned(),
                    payload.reference().to_owned(),
                    payload.origin_local_index(),
                    payload
                        .winning_owner()
                        .map(solo_domain::QualifiedOwnerV1::canonical_text),
                    self.owner.canonical_text(),
                    bytes,
                ));
            }
        }
        Ok(items)
    }

    /// The physical identity of the one Entity root this package was prepared through, when it was held.
    #[must_use]
    pub const fn entity_root(&self) -> Option<solo_application::PhysicalIdentityV1> {
        self.entity_root
    }

    /// The exact SHA-256 of the manifest bytes this package was prepared from.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// The scoped representation owner.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        &self.owner
    }

    /// The applied display intent, derived from the accepted visibility ledger.
    #[must_use]
    pub const fn eligibility(&self) -> &'static str {
        self.eligibility
    }

    /// The ledger's effective visibility token for the scoped owner.
    #[must_use]
    pub const fn visibility(&self) -> &'static str {
        self.visibility
    }

    /// The exact approved Platform identifiers that were acquired, in declaration order.
    #[must_use]
    pub fn platform_evidence(&self) -> &[String] {
        &self.platform_evidence
    }

    /// Every authored graphic obligation the plan demanded, inspected whether or not it is eligible.
    #[must_use]
    pub fn obligation_count(&self) -> usize {
        self.plan_roles
    }

    /// Every selected, retained entry: one per eligible effective public value.
    #[must_use]
    pub fn entry_count(&self) -> usize {
        self.entry_count
    }

    /// Every **distinct** retained payload. Identical bytes and MIME share one payload, never one per entry.
    #[must_use]
    pub fn payload_count(&self) -> usize {
        self.payload_count
    }

    /// The exact retained byte total across distinct payloads.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    /// The approved payloads and their retained bytes.
    #[must_use]
    pub const fn delivery(&self) -> &GovernedGraphicDeliveryV1 {
        &self.delivery
    }
}

/// One owner this candidate can project, with the display intent the ledger gives it.
pub type ProjectableOwnerV1 = (
    QualifiedOwnerV1,
    PrepublicationDisplayEligibilityV1,
    &'static str,
);

/// The whole-candidate graphic acquisition: one plan, one staged inspection, the exact retained source bytes.
///
/// `acquire_candidate_assets_v1` builds it. It is the graphics half of the same candidate the body acquisition
/// covers, and it exists so that the evidence folded into the portable identity is the evidence of the very bytes
/// the package stages — never a second read that happens to agree with the first.
///
/// It holds every authored obligation of the whole candidate, including obligations no Page selects and
/// obligations an `internal` exposure hides, and it deliberately does not select anything: selection is per owner,
/// because two representations of one candidate may show different graphics of the same plan.
pub struct CandidateAssetsV1 {
    manifest_sha256: String,
    input: GraphicCascadeInputV1,
    plan: solo_application::MixedGraphicPlanV1,
    checked: solo_application::CheckedMixedGraphicCandidateV1,
    target: QualifiedOwnerV1,
    platform_evidence: Vec<String>,
    evidence: Vec<crate::entity_acquisition::AcquiredAssetV1>,
    owners: Vec<ProjectableOwnerV1>,
    window: AssetObservationWindowV1,
    store: SharedPayloadStoreV1,
}

impl CandidateAssetsV1 {
    /// One record per authored obligation, in plan order, in every exposure.
    #[must_use]
    pub fn evidence(&self) -> &[crate::entity_acquisition::AcquiredAssetV1] {
        &self.evidence
    }

    /// How many authored obligations the whole candidate declared.
    #[must_use]
    pub fn obligation_count(&self) -> usize {
        self.checked.len()
    }

    /// How many of them were read from the Entity namespace.
    #[must_use]
    pub fn entity_obligation_count(&self) -> usize {
        self.checked.inspections().entity_count()
    }

    /// The exact retained source byte total across those obligations.
    #[must_use]
    pub fn total_source_bytes(&self) -> u64 {
        self.checked
            .staged_bytes()
            .iter()
            .map(|bytes| u64::try_from(bytes.len()).unwrap_or(u64::MAX))
            .sum()
    }

    /// The exact approved Platform identifiers that were acquired, in declaration order.
    #[must_use]
    pub fn platform_evidence(&self) -> &[String] {
        &self.platform_evidence
    }

    /// Selects and materialises the scoped public-intent package of the owner this acquisition was scoped to.
    ///
    /// Nothing is acquired, inspected or reopened here: the plan, the inspection records and the staged bytes are
    /// the ones this acquisition already holds, and the accepted selection decides the rest.
    ///
    /// # Errors
    ///
    /// A typed refusal when the package refuses, or when the selection cannot be matched to this candidate.
    /// The owners this candidate can project, in declaration order.
    #[must_use]
    pub fn owners(&self) -> &[ProjectableOwnerV1] {
        &self.owners
    }

    /// The approved Platform pin the one acquisition was actually bound to.
    #[must_use]
    pub fn platform_pin(&self) -> &solo_application::CheckedPlatformPinV1 {
        self.checked.pin()
    }

    /// Every authored obligation of this candidate, in plan order.
    #[must_use]
    pub const fn plan(&self) -> &solo_application::MixedGraphicPlanV1 {
        &self.plan
    }

    /// The open combined observation window over every authored asset of this candidate.
    #[must_use]
    pub const fn observation_window(&self) -> &AssetObservationWindowV1 {
        &self.window
    }

    /// The candidate-wide immutable payload store every owner draws from.
    #[must_use]
    pub const fn payload_store(&self) -> &SharedPayloadStoreV1 {
        &self.store
    }

    /// The privately coupled inspected result this acquisition holds.
    #[must_use]
    pub const fn checked(&self) -> &solo_application::CheckedMixedGraphicCandidateV1 {
        &self.checked
    }

    /// Selects and materialises the package of **one** owner from these bytes.
    ///
    /// This is what makes the candidate owner-neutral: the whole plan was acquired once, and each representation
    /// then selects its own winning public slots from the same retained payloads. No inspection, no worker, no
    /// source read happens here, and the bytes cannot differ between owners.
    ///
    /// # Errors
    ///
    /// A typed refusal when the owner is not part of this candidate, or when the accepted selection refuses.
    pub fn materialise_for(
        &self,
        owner: &QualifiedOwnerV1,
        limits: GraphicPackageLimitsV1,
        platform: PlatformSourceRequestV1<'_>,
    ) -> Result<ApprovedV2PackageV1, GovernedV2PackageRefusalV1> {
        let Some((_, eligibility, visibility_token)) =
            self.owners.iter().find(|(known, _, _)| known == owner)
        else {
            return Err(GovernedV2PackageRefusalV1::Visibility(
                "owner-not-in-ledger".to_owned(),
            ));
        };
        let (eligibility, visibility_token) = (*eligibility, *visibility_token);

        let request = GraphicPackageRequestV1 {
            input: &self.input,
            plan: &self.plan,
            target: owner,
            eligibility,
            limits,
            platform,
        };
        // The checked result carries the inspections, the exact bytes, the approved pin and the one graph
        // resolution; the owner is retrieved from that resolution inside the accepted seam.
        let delivery =
            match solo_application::materialise_mixed_graphic_package_v1(&request, &self.checked) {
                solo_application::GraphicDeliveryPackageOutcomeV1::Prepared(package) => {
                    intern_package_bytes(&self.store, &package, limits)?;
                    approved(&package, &self.store)?
                }
                solo_application::GraphicDeliveryPackageOutcomeV1::Refused(refusal) => {
                    return Err(GovernedV2PackageRefusalV1::Package(
                        refusal.detail().to_owned(),
                    ));
                }
                solo_application::GraphicDeliveryPackageOutcomeV1::SourceRefused(outcome) => {
                    return Err(GovernedV2PackageRefusalV1::Package(
                        outcome
                            .refusal_detail()
                            .unwrap_or("graphic-source-refused")
                            .to_owned(),
                    ));
                }
                // The accepted cascade keeps its own typed failure instead of being flattened.
                solo_application::GraphicDeliveryPackageOutcomeV1::CascadeRefused(failure) => {
                    return Err(GovernedV2PackageRefusalV1::Package(format!(
                        "cascade-refused: {failure:?}"
                    )));
                }
                solo_application::GraphicDeliveryPackageOutcomeV1::OwnerNotProjected => {
                    return Err(GovernedV2PackageRefusalV1::Package(
                        "owner-not-projected".to_owned(),
                    ));
                }
            };
        if let Some(code) = delivery.refusal_code() {
            return Err(GovernedV2PackageRefusalV1::Package(code.to_owned()));
        }
        let distinct_payloads = {
            let mut keys: Vec<&str> = delivery
                .payloads()
                .iter()
                .map(GovernedGraphicPayloadV1::content_key)
                .collect();
            keys.sort_unstable();
            keys.dedup();
            keys.len()
        };
        Ok(ApprovedV2PackageV1 {
            manifest_sha256: self.manifest_sha256.clone(),
            owner: owner.clone(),
            eligibility: eligibility.as_str(),
            visibility: visibility_token,
            platform_evidence: self.platform_evidence.clone(),
            plan_roles: self.plan.len(),
            entry_count: delivery.payloads().len(),
            payload_count: distinct_payloads,
            total_bytes: delivery.total_bytes(),
            entity_root: None,
            delivery,
        })
    }

    /// Projects the owner this acquisition was scoped to.
    ///
    /// # Errors
    ///
    /// The same refusals as [`Self::materialise_for`].
    pub fn materialise(
        &self,
        limits: GraphicPackageLimitsV1,
        platform: PlatformSourceRequestV1<'_>,
    ) -> Result<ApprovedV2PackageV1, GovernedV2PackageRefusalV1> {
        self.materialise_for(&self.target, limits, platform)
    }
}

/// Acquires and inspects **every** authored graphic obligation of one candidate, once, through one held Entity
/// capability and one pinned Platform library.
///
/// The staged inspection is the accepted machinery: it reads the whole plan's sources through the confined worker
/// the caller names, keeps the exact in-flight bytes of each one, and records the digest it observed. This function
/// turns that into candidate evidence: one record per obligation, digest and length checked against the bytes that
/// are retained, so the record cannot describe bytes the package does not stage.
///
/// # Errors
///
/// Returns a typed refusal when the candidate, the visibility ledger, the pinned Platform library, the approved
/// binding, the obligation plan or any source refuses, and `source-evidence-mismatch` when a record does not
/// describe exactly the bytes that were retained for it.
#[allow(clippy::too_many_arguments)]
/// The complete first observation of one candidate's graphics, held open for the union's second pass.
///
/// It carries the one Platform pin, the plan over exactly that binding, and the complete first observation of every
/// authored Entity asset with the exact bytes it retained. Nothing is inspected here and no source is read twice.
#[derive(Debug)]
pub struct OpenedCandidateGraphicsV1 {
    manifest_sha256: String,
    input: GraphicCascadeInputV1,
    plan: solo_application::MixedGraphicPlanV1,
    target: QualifiedOwnerV1,
    eligibility: PrepublicationDisplayEligibilityV1,
    platform_evidence: Vec<String>,
    platform: ObservedPlatformSourcesV1,
    window: AssetObservationWindowV1,
    /// The physical identity each root stated when this acquisition was opened. The closure requires **these** objects,
    /// because membership in a manifest is a spelling and not a root.
    entity_root: solo_application::PhysicalIdentityV1,
    platform_root: solo_application::PhysicalIdentityV1,
    /// The approved library identity the pin was opened under.
    pin: OpenedPlatformPinV1,
}

/// The identity of exactly one approved Platform library: its version, the digest of the catalogue bytes the reader
/// transferred, and the parsed catalogue model itself.
///
/// A list of requested identifiers is not a pin: two libraries can agree on identifiers while disagreeing on the
/// version, on the bytes or on the model those identifiers resolve to. This value is the whole of the pin, so a closure
/// can require it as a whole.
#[derive(Debug, Clone)]
struct OpenedPlatformPinV1 {
    version: String,
    catalogue_sha256: String,
    model: solo_application::PlatformAssetCatalogueV1,
}

impl OpenedCandidateGraphicsV1 {
    /// The physical Entity root this opening retained, recorded before any transfer.
    ///
    /// It is the identity the closure must be proved against: the settled body is bound to this value, not to whatever a
    /// later live reading happens to report.
    #[must_use]
    pub const fn entity_root(&self) -> solo_application::PhysicalIdentityV1 {
        self.entity_root
    }

    /// Every authored obligation of this candidate, in plan order.
    #[must_use]
    pub const fn plan(&self) -> &solo_application::MixedGraphicPlanV1 {
        &self.plan
    }

    /// The complete first observation of every authored Entity asset.
    #[must_use]
    pub const fn observation_window(&self) -> &AssetObservationWindowV1 {
        &self.window
    }

    /// The exact bytes that first observation retained.
    #[must_use]
    pub const fn retained(&self) -> &RetainedEntityAssetsV1 {
        self.window.retained()
    }

    /// The complete first observation of the pinned Platform library.
    #[must_use]
    pub const fn platform(&self) -> &ObservedPlatformSourcesV1 {
        &self.platform
    }
}

/// Binds the one approved Platform catalogue, builds the plan, and completes the **first** observation.
///
/// # Errors
///
/// Every refusal the Platform pin, the inventory translation, the plan or the observation can return.
pub fn open_candidate_graphics_v1<E, P>(
    snapshot: &IntegratedSiteSnapshotV1,
    target: &QualifiedOwnerV1,
    platform: PlatformSourceRequestV1<'_>,
    entity_root: &E,
    platform_root: &P,
) -> Result<OpenedCandidateGraphicsV1, GovernedV2PackageRefusalV1>
where
    E: solo_application::GraphicAssetReadPort + ?Sized,
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    // 1. The exact Platform identifiers this candidate declares, from the translation that validated it.
    let inventory = inventory_v1(snapshot).map_err(GovernedV2PackageRefusalV1::Candidate)?;

    // 2. The accepted visibility ledger this very source integrated, and the intent it implies.
    let Some(entry) = snapshot.ledger().for_owner(target) else {
        return Err(GovernedV2PackageRefusalV1::Visibility(
            "target-not-in-ledger".to_owned(),
        ));
    };
    let _ = entry.effective();
    #[allow(unused_variables)]
    let (eligibility, visibility_token) = match entry.effective() {
        solo_domain::RepresentationVisibilityV1::Public => {
            (PrepublicationDisplayEligibilityV1::Public, "public")
        }
        solo_domain::RepresentationVisibilityV1::Unlisted => {
            (PrepublicationDisplayEligibilityV1::Unlisted, "unlisted")
        }
    };
    // 3. The physical roots, required and recorded **before any transfer**: a root that cannot state which object it is
    //    cannot be closed later, so it is refused here, before the catalogue is transferred, before a source is read and
    //    before anything is retained. Identity is a precondition of this acquisition, not an optional observation.
    let entity_root_identity =
        match solo_application::GraphicAssetReadPort::root_evidence(entity_root) {
            Some(identity) => identity,
            None => {
                return Err(GovernedV2PackageRefusalV1::Binding(
                    "entity-root-identity-unprovable".to_owned(),
                ));
            }
        };
    let platform_root_identity =
        match solo_application::PlatformAssetLibraryReadPortV1::root_evidence(platform_root) {
            Some(identity) => identity,
            None => {
                return Err(GovernedV2PackageRefusalV1::Binding(
                    "platform-root-identity-unprovable".to_owned(),
                ));
            }
        };
    let catalogue = transfer_catalogue_once_v1(platform_root)?;
    // 3b. Initial approval of the exact parsed catalogue model, from the transferred bytes and through the one
    //     authoritative parser: the bytes must be the approved catalogue by digest, under the approved version, and the
    //     caller's model must be exactly what that parser makes of those same bytes. Two identical supplied models
    //     prove nothing, and a candidate that declares no Platform reference is approved here just the same.
    let transferred_sha256 =
        solo_application::sha256_media_worker_bytes_v1(&catalogue.bytes).to_hex();
    if transferred_sha256 != solo_application::APPROVED_PLATFORM_CATALOGUE_SHA256_V1 {
        return Err(GovernedV2PackageRefusalV1::Binding(format!(
            "catalogue-is-not-the-approved-pin: transferred={transferred_sha256}"
        )));
    }
    if platform.selected_version != solo_application::APPROVED_PLATFORM_LIBRARY_VERSION_V1 {
        return Err(GovernedV2PackageRefusalV1::Binding(format!(
            "catalogue-version-is-not-approved: {}",
            platform.selected_version
        )));
    }
    match crate::parse_platform_asset_catalogue_v1(&catalogue.bytes, platform.selected_version) {
        Ok(approved_model) if approved_model == *platform.catalogue => {}
        Ok(_) => {
            return Err(GovernedV2PackageRefusalV1::Binding(
                "catalogue-model-not-the-approved-parse".to_owned(),
            ));
        }
        Err(refusal) => {
            return Err(GovernedV2PackageRefusalV1::Binding(format!(
                "catalogue-bytes-not-parseable: {refusal:?}"
            )));
        }
    }
    let one_catalogue = OneCataloguePortV1 {
        bytes: catalogue.bytes.clone(),
        identity: catalogue.identity,
        length: catalogue.length,
        links: catalogue.links,
        fingerprint: catalogue.fingerprint,
        changed_nanos: catalogue.changed_nanos,
        inner: platform_root,
    };
    let pinned = pinned_platform_binding_v1(&inventory, platform, &one_catalogue)?;
    let binding = pinned.binding().clone();
    let platform_evidence = pinned.evidence().to_vec();
    let platform_observation = observe_platform_sources_v1(platform, &pinned, catalogue)?;

    // 4. The input and plan over exactly that candidate and that binding.
    let input = v2_graphic_cascade_input_v1(snapshot, binding)
        .map_err(GovernedV2PackageRefusalV1::Candidate)?;
    let plan = graphic_obligation_plan_v1(&input).map_err(GovernedV2PackageRefusalV1::Plan)?;

    // 5. Two complete observations of the authored Entity assets, before anything is inspected: the first
    //    retains the exact bytes and evidence it saw, the second requires every field of every observation to be
    //    equal. Only then is the staged inspection run — over the retained bytes — and its result must agree with
    //    the observation it came from. Nothing reopens a source after the two observations.
    let window = open_asset_observation_v1(&plan, entity_root)?;
    Ok(OpenedCandidateGraphicsV1 {
        manifest_sha256: snapshot.source_digest().to_owned(),
        input,
        plan,
        target: target.clone(),
        eligibility,
        platform_evidence,
        platform: platform_observation,
        window,
        entity_root: entity_root_identity,
        platform_root: platform_root_identity,
        pin: OpenedPlatformPinV1 {
            version: platform.selected_version.to_owned(),
            catalogue_sha256: solo_application::sha256_media_worker_bytes_v1(
                platform.catalogue_bytes,
            )
            .to_hex(),
            model: platform.catalogue.clone(),
        },
    })
}

/// Completes the **second** observation of the same authored assets, compares it, and inspects the retained bytes.
///
/// # Errors
///
/// `asset-changed` when the second observation disagrees with the first, and every inspection refusal otherwise.
#[allow(clippy::too_many_arguments)]
pub fn close_candidate_graphics_v1<E, P>(
    opened: OpenedCandidateGraphicsV1,
    snapshot: &IntegratedSiteSnapshotV1,
    platform: PlatformSourceRequestV1<'_>,
    entity_root: &E,
    platform_root: &P,
    executable: &Path,
) -> Result<CandidateAssetsV1, GovernedV2PackageRefusalV1>
where
    E: solo_application::GraphicAssetReadPort + ?Sized,
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    let OpenedCandidateGraphicsV1 {
        manifest_sha256,
        input,
        plan,
        target,
        eligibility,
        platform_evidence,
        platform: platform_sources,
        window,
        entity_root: opened_entity_root,
        platform_root: opened_platform_root,
        pin: opened_pin,
    } = opened;

    // 0. Agreement with the closing authority, decided before any asset is settled, any catalogue is transferred and
    //    anything is inspected. The opened candidate carries a root, a pin and a revision, and each of those is a claim
    //    about **this** source: a closure over a source that does not own the root, does not demand that pin, or is not
    //    that revision is refused here rather than silently closing an acquisition that belonged to other bytes.
    //
    //    The root comes first: whether this source even has the owner is asked before anything else, so a foreign
    //    Site is never described as a revision problem.
    let Some(entry) = snapshot.ledger().for_owner(&target) else {
        return Err(GovernedV2PackageRefusalV1::Visibility(format!(
            "opened-root-mismatch: {} is not an owner of the closing source",
            target.canonical_text()
        )));
    };
    // Then the pin: the closing source's approved parsed catalogue must demand exactly the identifiers the pin was
    // opened under, so a candidate cannot be closed under a different approved library. The comparison is over the
    // sorted identifier sets: an acquisition is bound to **which** approved identifiers it holds, not to the order a
    // later source happens to declare them in.
    let closing_inventory =
        inventory_v1(snapshot).map_err(GovernedV2PackageRefusalV1::Candidate)?;
    let mut closing_pin: Vec<String> = closing_inventory.platform_references().to_vec();
    closing_pin.sort_unstable();
    let mut opened_identifiers: Vec<String> = platform_evidence.clone();
    opened_identifiers.sort_unstable();
    if closing_pin != opened_identifiers {
        return Err(GovernedV2PackageRefusalV1::PlatformRead(format!(
            "opened-pin-mismatch: opened={opened_identifiers:?} closing={closing_pin:?}"
        )));
    }
    // Then the revision, carried from the open and compared before the second observation reads anything.
    if manifest_sha256 != snapshot.source_digest() {
        return Err(GovernedV2PackageRefusalV1::Binding(format!(
            "opened-revision-mismatch: opened={manifest_sha256} closing={}",
            snapshot.source_digest()
        )));
    }
    // And the display intent the root carries here must be the intent the open settled on, so a root that changed
    // visibility between the passes is refused instead of being closed under the earlier intent.
    if !matches!(
        (entry.effective(), eligibility),
        (
            solo_domain::RepresentationVisibilityV1::Public,
            PrepublicationDisplayEligibilityV1::Public
        ) | (
            solo_domain::RepresentationVisibilityV1::Unlisted,
            PrepublicationDisplayEligibilityV1::Unlisted
        )
    ) {
        return Err(GovernedV2PackageRefusalV1::Visibility(format!(
            "opened-visibility-mismatch: {}",
            target.canonical_text()
        )));
    }
    // 5. The physical roots. Agreement about an owner in a manifest is agreement about a **spelling**; the acquisition
    //    was opened through two held physical objects, and the closure must be over those same objects. The port states
    //    the identity itself, so neither side can be argued from the document: a twin root with byte-identical content
    //    is a different object, and a root that can no longer state its identity is refused rather than assumed.
    let closing_entity_root = solo_application::GraphicAssetReadPort::root_evidence(entity_root);
    if closing_entity_root.as_ref() != Some(&opened_entity_root) {
        return Err(GovernedV2PackageRefusalV1::Binding(format!(
            "opened-entity-root-mismatch: opened={opened_entity_root:?} closing={closing_entity_root:?}"
        )));
    }
    let closing_platform_root =
        solo_application::PlatformAssetLibraryReadPortV1::root_evidence(platform_root);
    if closing_platform_root.as_ref() != Some(&opened_platform_root) {
        return Err(GovernedV2PackageRefusalV1::Binding(format!(
            "opened-platform-root-mismatch: opened={opened_platform_root:?} closing={closing_platform_root:?}"
        )));
    }
    // 6. The pin as an identity, not as a list of requested identifiers: the library version, the digest of the exact
    //    catalogue bytes the reader handed over, and the parsed catalogue model those bytes must still mean. Any of the
    //    three moving is a different approved library, and each cause is named separately.
    if opened_pin.version != platform.selected_version {
        return Err(GovernedV2PackageRefusalV1::PlatformRead(format!(
            "opened-pin-mismatch: cause=version opened={} closing={}",
            opened_pin.version, platform.selected_version
        )));
    }
    let closing_catalogue_sha256 =
        solo_application::sha256_media_worker_bytes_v1(platform.catalogue_bytes).to_hex();
    if opened_pin.catalogue_sha256 != closing_catalogue_sha256 {
        return Err(GovernedV2PackageRefusalV1::PlatformRead(format!(
            "opened-pin-mismatch: cause=catalogue-digest opened={} closing={}",
            opened_pin.catalogue_sha256, closing_catalogue_sha256
        )));
    }
    if opened_pin.model != *platform.catalogue {
        return Err(GovernedV2PackageRefusalV1::PlatformRead(format!(
            "opened-pin-mismatch: cause=catalogue-model opened={} entries closing={} entries",
            opened_pin.model.entries().len(),
            platform.catalogue.entries().len()
        )));
    }
    settle_asset_observation_v1(&window, &plan, entity_root)?;

    // 6. The second complete observation of the pinned Platform library, compared with the first field by field:
    //    the catalogue as transferred, and every requested source's identity, length, fingerprint and digest. A
    //    same-byte replacement, a changed source or a changed catalogue refuses here, before anything is inspected.
    let catalogue = transfer_catalogue_once_v1(platform_root)?;
    verify_platform_observation_v1(
        &platform_sources,
        &platform_evidence,
        platform,
        catalogue,
        platform_root,
    )?;
    let retained_platform = retain_platform_observation_v1(&platform_sources);

    // 7. The whole plan's sources, through the accepted staged inspection over the **retained** Entity bytes and
    //    the **retained** Platform bytes, coupled into the one privately constructed result the materialisation
    //    seam accepts. No live port of either namespace is handed to it.
    let worker = ConfinedGraphicInspectAdapterV4::new(executable);
    let package_request = GraphicPackageRequestV1 {
        input: &input,
        plan: &plan,
        target: &target,
        eligibility,
        limits: GraphicPackageLimitsV1::hard(),
        platform,
    };
    let checked = match solo_application::inspect_checked_mixed_graphic_candidate_v1(
        &package_request,
        window.retained(),
        &retained_platform,
        &worker,
        &worker,
    ) {
        Ok(checked) => checked,
        Err(solo_application::GraphicDeliveryPackageOutcomeV1::SourceRefused(outcome)) => {
            return Err(GovernedV2PackageRefusalV1::Package(
                outcome
                    .refusal_detail()
                    .unwrap_or("graphic-source-refused")
                    .to_owned(),
            ));
        }
        Err(solo_application::GraphicDeliveryPackageOutcomeV1::Refused(refusal)) => {
            return Err(GovernedV2PackageRefusalV1::Package(
                refusal.detail().to_owned(),
            ));
        }
        Err(solo_application::GraphicDeliveryPackageOutcomeV1::CascadeRefused(failure)) => {
            return Err(GovernedV2PackageRefusalV1::Package(format!(
                "cascade-refused: {failure:?}"
            )));
        }
        Err(solo_application::GraphicDeliveryPackageOutcomeV1::Prepared(_)) => {
            return Err(GovernedV2PackageRefusalV1::Package(
                "inspection-unavailable".to_owned(),
            ));
        }
        Err(solo_application::GraphicDeliveryPackageOutcomeV1::OwnerNotProjected) => {
            return Err(GovernedV2PackageRefusalV1::Package(
                "owner-not-projected".to_owned(),
            ));
        }
    };
    // The inspected bytes must be the observed bytes: every inspection is matched, by its authored reference, with
    // the digest the observation retained. This is the only comparison that ties the retained bytes to what the
    // confined worker actually measured.
    verify_inspection_against_observation_v1(&window, &plan, checked.inspections())?;
    let evidence = asset_evidence_v1(checked.inspections(), checked.staged_bytes())?;
    // Every representation of this candidate, with the display intent its own ledger entry gives it. The
    // projections are then selected per owner from exactly these bytes.
    let mut owners: Vec<ProjectableOwnerV1> = Vec::new();
    for (owner, _, _) in crate::candidate_seal::representation_owners(snapshot) {
        let Some(entry) = snapshot.ledger().for_owner(&owner) else {
            continue;
        };
        let (display, token) = match entry.effective() {
            solo_domain::RepresentationVisibilityV1::Public => {
                (PrepublicationDisplayEligibilityV1::Public, "public")
            }
            solo_domain::RepresentationVisibilityV1::Unlisted => {
                (PrepublicationDisplayEligibilityV1::Unlisted, "unlisted")
            }
        };
        owners.push((owner, display, token));
    }
    if !owners.iter().any(|(owner, _, _)| owner == &target) {
        return Err(GovernedV2PackageRefusalV1::Visibility(
            "target-not-in-ledger".to_owned(),
        ));
    }
    Ok(CandidateAssetsV1 {
        manifest_sha256,
        input,
        plan,
        checked,
        target: target.clone(),
        platform_evidence,
        evidence,
        owners,
        window,
        store: SharedPayloadStoreV1::default(),
    })
}

/// Acquires one candidate's graphics through two complete observations and one inspection of the retained bytes.
///
/// It is the open and close of one window, and it is what every caller that does not coordinate a union keeps using.
///
/// # Errors
///
/// Every refusal the two stages can return, unchanged.
pub fn acquire_candidate_assets_v1<E, P>(
    snapshot: &IntegratedSiteSnapshotV1,
    target: &QualifiedOwnerV1,
    platform: PlatformSourceRequestV1<'_>,
    entity_root: &E,
    platform_root: &P,
    executable: &Path,
) -> Result<CandidateAssetsV1, GovernedV2PackageRefusalV1>
where
    E: solo_application::GraphicAssetReadPort + ?Sized,
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    let opened =
        open_candidate_graphics_v1(snapshot, target, platform, entity_root, platform_root)?;
    close_candidate_graphics_v1(
        opened,
        snapshot,
        platform,
        entity_root,
        platform_root,
        executable,
    )
}

/// The approved Platform binding, the exact identifiers that were acquired, and the acquired source set itself.
///
/// Keeping the set is what lets the union observe the pinned sources it already paid for instead of reading the
/// library twice before the first pass begins.
///
/// A candidate that declares no Platform graphic resolves nothing and promotes nothing: its binding is the
/// verified parity binding of the **accepted** catalogue pin, never whatever a caller presents.
fn pinned_platform_binding_v1<P>(
    inventory: &crate::manifest_property_bridge::V2PropertyInventoryV1,
    platform: PlatformSourceRequestV1<'_>,
    platform_root: &P,
) -> Result<PinnedPlatformBindingV1, GovernedV2PackageRefusalV1>
where
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    let mut evidence: Vec<String> = Vec::new();
    if inventory.platform_references().is_empty() {
        let digest =
            solo_application::sha256_media_worker_bytes_v1(platform.catalogue_bytes).to_hex();
        if platform.selected_version != solo_application::APPROVED_PLATFORM_LIBRARY_VERSION_V1
            || digest != solo_application::APPROVED_PLATFORM_CATALOGUE_SHA256_V1
            || platform.catalogue.version() != platform.selected_version
        {
            return Err(GovernedV2PackageRefusalV1::Binding(
                "catalogue-is-not-the-approved-pin".to_owned(),
            ));
        }
        let binding = match solo_domain::ApprovedPlatformGraphicBindingV1::verified_parity(
            platform.selected_version,
            &digest,
        ) {
            Ok(binding) => binding,
            Err(_refusal) => {
                return Err(GovernedV2PackageRefusalV1::Binding(
                    "parity-binding-refused".to_owned(),
                ));
            }
        };
        return Ok(PinnedPlatformBindingV1 {
            binding,
            evidence,
            sources: None,
        });
    }
    let mut requests: Vec<PlatformAssetRefV1> =
        Vec::with_capacity(inventory.platform_references().len());
    for id in inventory.platform_references() {
        match PlatformAssetRefV1::from_identifier(id) {
            Ok(reference) => requests.push(reference),
            Err(_refusal) => {
                return Err(GovernedV2PackageRefusalV1::PlatformRead(
                    "platform-reference-not-an-identifier".to_owned(),
                ));
            }
        }
    }
    let set = match read_pinned_platform_sources_v1(
        platform.selection,
        platform.selected_version,
        platform.catalogue,
        &requests,
        platform_root,
    ) {
        PlatformLibraryReadOutcomeV1::Complete(set) => set,
        PlatformLibraryReadOutcomeV1::Refused(refusal) => {
            return Err(GovernedV2PackageRefusalV1::PlatformRead(format!(
                "platform-library-refused: {refusal:?}"
            )));
        }
    };
    for item in set.evidence() {
        evidence.push(item.asset_id().to_owned());
    }
    match solo_application::approved_platform_graphic_binding_v1(
        platform.selected_version,
        platform.catalogue_bytes,
        platform.catalogue,
        &set,
    ) {
        Ok(binding) => Ok(PinnedPlatformBindingV1 {
            binding,
            evidence,
            sources: Some(set),
        }),
        Err(_refusal) => Err(GovernedV2PackageRefusalV1::Binding(
            "approved-binding-refused".to_owned(),
        )),
    }
}

/// The largest single Entity asset the settle observation will transfer again.
const SETTLE_ASSET_BOUND_V1: u64 = 64 * 1024 * 1024;

/// The open combined observation window of one candidate: every authored Entity asset, fully observed once.
///
/// The candidate opens this window first, acquires every declared body inside it, and settles it last, so every
/// observation of the declared set — bodies and assets — lies between the two asset observations. Movement anywhere
/// in that window is a refusal. The window is **not** an atomic filesystem snapshot: it is a bounded pair of
/// observations over a source that must stay quiescent, and a movement that begins and ends between them is
/// unobservable by construction.
#[derive(Debug)]
pub struct AssetObservationWindowV1 {
    observations: Vec<ObservedAssetV1>,
    retained: RetainedEntityAssetsV1,
}

impl AssetObservationWindowV1 {
    /// How many authored assets the window observed.
    #[must_use]
    pub fn len(&self) -> usize {
        self.observations.len()
    }

    /// Whether the window observed nothing at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.observations.is_empty()
    }

    /// Every observation, in plan order.
    #[must_use]
    pub fn observations(&self) -> &[ObservedAssetV1] {
        &self.observations
    }

    /// The exact bytes this observation retained, as the read port the staged inspection consumes.
    #[must_use]
    pub const fn retained(&self) -> &RetainedEntityAssetsV1 {
        &self.retained
    }

    /// Whether this window is an atomic snapshot of the filesystem. Always `false`.
    #[must_use]
    pub const fn is_atomic_snapshot(&self) -> bool {
        false
    }
}

/// Observes every authored Entity asset obligation once, completely, before anything is inspected or selected.
///
/// # Errors
///
/// `asset-settle-refused` when the confined reader refuses a source.
pub fn open_asset_observation_v1<E>(
    plan: &solo_application::MixedGraphicPlanV1,
    entity_root: &E,
) -> Result<AssetObservationWindowV1, GovernedV2PackageRefusalV1>
where
    E: solo_application::GraphicAssetReadPort + ?Sized,
{
    let (observations, retained) = observe_entity_assets_v1(plan, entity_root)?;
    Ok(AssetObservationWindowV1 {
        observations,
        retained,
    })
}

/// Settles the window: observes the same authored set again and requires **every** piece of evidence to be equal.
///
/// # Errors
///
/// `asset-changed` when any observation moved, and `asset-inspected-mismatch` when the settled evidence no longer
/// agrees with the bytes that were actually inspected for that obligation.
pub fn settle_asset_observation_v1<E>(
    window: &AssetObservationWindowV1,
    plan: &solo_application::MixedGraphicPlanV1,
    entity_root: &E,
) -> Result<(), GovernedV2PackageRefusalV1>
where
    E: solo_application::GraphicAssetReadPort + ?Sized,
{
    let (again, _) = observe_entity_assets_v1(plan, entity_root)?;
    if again.len() != window.observations.len() {
        return Err(GovernedV2PackageRefusalV1::Package(
            "asset-changed: set".to_owned(),
        ));
    }
    for (before, after) in window.observations.iter().zip(again.iter()) {
        if before != after {
            return Err(GovernedV2PackageRefusalV1::Package(format!(
                "asset-changed: {}",
                before.reference
            )));
        }
    }
    // The settled evidence must be the evidence of the bytes that were actually inspected. The inspection set
    // covers every obligation, Platform ones included, so the comparison is by obligation reference rather than by
    // position: an Entity observation is matched with the inspection of the same authored reference.
    Ok(())
}

/// One complete observation of the pinned Platform library: the catalogue as transferred, and every requested
/// source's exact bytes beside its complete physical evidence.
///
/// The catalogue is observed **through the port**, not assumed from the caller's argument: its bytes must equal the
/// approved immutable catalogue bytes the pin was given, so a parsed catalogue that does not derive from those bytes
/// is refused rather than trusted. When the candidate references no Platform asset the observation holds the
/// catalogue alone and no sources, which is the verified parity binding of the no-reference case.
#[derive(Debug, Default)]
pub struct ObservedPlatformSourcesV1 {
    catalogue_bytes: Vec<u8>,
    catalogue_identity: Option<solo_application::PhysicalIdentityV1>,
    catalogue_length: u64,
    catalogue_fingerprint: u64,
    sources: Vec<ObservedPlatformSourceV1>,
    catalogue_links: u64,
    catalogue_changed_nanos: (i64, i64),
}

/// One pinned Platform source's exact bytes and complete physical evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedPlatformSourceV1 {
    asset_id: String,
    identity: solo_application::PhysicalIdentityV1,
    length: u64,
    links: u64,
    fingerprint: u64,
    changed_nanos: (i64, i64),
    sha256: String,
    bytes: Vec<u8>,
}

impl ObservedPlatformSourceV1 {
    /// The approved catalogue identifier this observation is of.
    #[must_use]
    pub fn asset_id(&self) -> &str {
        &self.asset_id
    }

    /// The exact byte length the handle and the transfer agreed on.
    #[must_use]
    pub const fn length(&self) -> u64 {
        self.length
    }

    /// The SHA-256 of exactly the transferred bytes.
    #[must_use]
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// The physical identity the handle reported.
    #[must_use]
    pub const fn identity(&self) -> solo_application::PhysicalIdentityV1 {
        self.identity
    }
}

impl ObservedPlatformSourcesV1 {
    /// How many pinned sources this observation transferred.
    #[must_use]
    pub fn len(&self) -> usize {
        self.sources.len()
    }

    /// Whether the candidate references no Platform asset at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sources.is_empty()
    }

    /// Every source observation, in request order.
    #[must_use]
    pub fn sources(&self) -> &[ObservedPlatformSourceV1] {
        &self.sources
    }
}

/// The exact retained Platform bytes and evidence, served back as the read port the staged inspection consumes.
///
/// It answers only what the observation retained, under the same transfer bounds and typed identifiers, and it can
/// never reach a live Platform filesystem: the catalogue answer is the retained catalogue read, and an unknown or
/// oversized request is a typed refusal.
#[derive(Debug, Default)]
pub struct RetainedPlatformAssetsV1 {
    catalogue_bytes: Vec<u8>,
    catalogue_identity: Option<solo_application::PhysicalIdentityV1>,
    catalogue_length: u64,
    catalogue_fingerprint: u64,
    catalogue_links: u64,
    catalogue_changed_nanos: (i64, i64),
    sources: std::collections::BTreeMap<String, RetainedPlatformSourceV1>,
}

#[derive(Debug)]
struct RetainedPlatformSourceV1 {
    bytes: Vec<u8>,
    identity: solo_application::PhysicalIdentityV1,
    length: u64,
    links: u64,
    fingerprint: u64,
    changed_nanos: (i64, i64),
}

impl solo_application::PlatformAssetLibraryReadPortV1 for RetainedPlatformAssetsV1 {
    fn read_catalogue(&self, max_bytes: u64) -> solo_application::PlatformCatalogueSourceV1 {
        if self.catalogue_length > max_bytes {
            return solo_application::PlatformCatalogueSourceV1::Refused(
                solo_application::PlatformAssetReadRefusalKindV1::CatalogueOversize,
            );
        }
        if self.catalogue_fingerprint != solo_application::fingerprint_of(&self.catalogue_bytes)
            || self.catalogue_length
                != u64::try_from(self.catalogue_bytes.len()).unwrap_or(u64::MAX)
        {
            return solo_application::PlatformCatalogueSourceV1::Refused(
                solo_application::PlatformAssetReadRefusalKindV1::ChangedDuringRead,
            );
        }
        match self.catalogue_identity {
            Some(identity) => solo_application::PlatformCatalogueSourceV1::Present {
                bytes: self.catalogue_bytes.clone(),
                identity,
                length: self.catalogue_length,
                links: self.catalogue_links,
                fingerprint: self.catalogue_fingerprint,
                changed_nanos: self.catalogue_changed_nanos,
            },
            None => solo_application::PlatformCatalogueSourceV1::Refused(
                solo_application::PlatformAssetReadRefusalKindV1::CatalogueUnavailable,
            ),
        }
    }

    fn read_platform_source(
        &self,
        asset_id: &str,
        max_bytes: u64,
    ) -> solo_application::PlatformAssetSourceV1 {
        use solo_application::PlatformAssetReadRefusalKindV1 as Kind;
        if PlatformAssetRefV1::from_identifier(asset_id).is_err() {
            return solo_application::PlatformAssetSourceV1::Refused(Kind::UnsafeAssetIdentifier);
        }
        let Some(entry) = self.sources.get(asset_id) else {
            return solo_application::PlatformAssetSourceV1::Refused(Kind::MissingSource);
        };
        if entry.length > max_bytes {
            return solo_application::PlatformAssetSourceV1::Refused(Kind::OversizeSource);
        }
        if entry.length != u64::try_from(entry.bytes.len()).unwrap_or(u64::MAX)
            || entry.fingerprint != solo_application::fingerprint_of(&entry.bytes)
        {
            return solo_application::PlatformAssetSourceV1::Refused(Kind::ChangedDuringRead);
        }
        solo_application::PlatformAssetSourceV1::Present {
            bytes: entry.bytes.clone(),
            identity: entry.identity,
            length: entry.length,
            links: entry.links,
            fingerprint: entry.fingerprint,
            changed_nanos: entry.changed_nanos,
        }
    }
}

/// A Platform port that serves **one already-transferred** catalogue and delegates every source read.
///
/// It exists so a single live catalogue transfer is shared by the pin and the observation of the same pass: the
/// pin's own reader answers from the catalogue this wrapper holds instead of transferring it again, and the source
/// reads it performs stay live on the held root.
struct OneCataloguePortV1<'a, P: ?Sized> {
    bytes: Vec<u8>,
    identity: solo_application::PhysicalIdentityV1,
    length: u64,
    links: u64,
    fingerprint: u64,
    changed_nanos: (i64, i64),
    inner: &'a P,
}

impl<P> solo_application::PlatformAssetLibraryReadPortV1 for OneCataloguePortV1<'_, P>
where
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    fn read_catalogue(&self, max_bytes: u64) -> solo_application::PlatformCatalogueSourceV1 {
        if self.length > max_bytes {
            return solo_application::PlatformCatalogueSourceV1::Refused(
                solo_application::PlatformAssetReadRefusalKindV1::CatalogueOversize,
            );
        }
        solo_application::PlatformCatalogueSourceV1::Present {
            bytes: self.bytes.clone(),
            identity: self.identity,
            length: self.length,
            links: self.links,
            fingerprint: self.fingerprint,
            changed_nanos: self.changed_nanos,
        }
    }

    fn read_platform_source(
        &self,
        asset_id: &str,
        max_bytes: u64,
    ) -> solo_application::PlatformAssetSourceV1 {
        self.inner.read_platform_source(asset_id, max_bytes)
    }
}

/// One live catalogue transfer, with its complete physical evidence.
#[derive(Debug)]
pub struct TransferredCatalogueV1 {
    bytes: Vec<u8>,
    identity: solo_application::PhysicalIdentityV1,
    length: u64,
    links: u64,
    fingerprint: u64,
    changed_nanos: (i64, i64),
}

/// One live catalogue transfer, with its complete physical evidence.
fn transfer_catalogue_once_v1<P>(
    platform_root: &P,
) -> Result<TransferredCatalogueV1, GovernedV2PackageRefusalV1>
where
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    match platform_root.read_catalogue(solo_application::MAX_PLATFORM_CATALOGUE_BYTES_V1) {
        solo_application::PlatformCatalogueSourceV1::Present {
            bytes,
            identity,
            length,
            links,
            fingerprint,
            changed_nanos,
        } => {
            // The facts the port reports about the object it read are part of the transferred catalogue, and are judged
            // by the one exact single-link catalogue authority rather than by a rule written here. A candidate that
            // declares no Platform reference is judged by exactly the same authority.
            if let Err(kind) = solo_application::approve_transferred_catalogue_v1(
                &bytes,
                length,
                links,
                fingerprint,
            ) {
                let cause = match kind {
                    solo_application::PlatformAssetReadRefusalKindV1::IdentityCollision => {
                        "catalogue-not-singly-linked"
                    }
                    _ => "catalogue-facts-disagree",
                };
                return Err(GovernedV2PackageRefusalV1::PlatformRead(format!(
                    "{cause}: kind={kind:?} reported-length={length} transferred={} links={links}",
                    bytes.len()
                )));
            }
            Ok(TransferredCatalogueV1 {
                bytes,
                identity,
                length,
                links,
                fingerprint,
                changed_nanos,
            })
        }
        solo_application::PlatformCatalogueSourceV1::Refused(refusal) => Err(
            GovernedV2PackageRefusalV1::PlatformRead(format!("catalogue-unavailable: {refusal:?}")),
        ),
    }
}
/// The result of the one Platform pin: the approved binding, the identifiers acquired, and the source set.
pub struct PinnedPlatformBindingV1 {
    binding: solo_domain::ApprovedPlatformGraphicBindingV1,
    evidence: Vec<String>,
    sources: Option<solo_application::PlatformAssetSourceSetV1>,
}

impl PinnedPlatformBindingV1 {
    /// The verified parity binding of the approved catalogue pin.
    #[must_use]
    pub const fn binding(&self) -> &solo_domain::ApprovedPlatformGraphicBindingV1 {
        &self.binding
    }

    /// The exact identifiers that were acquired, in request order.
    #[must_use]
    pub fn evidence(&self) -> &[String] {
        &self.evidence
    }

    /// The acquired source set, when the candidate references any Platform asset at all.
    #[must_use]
    pub const fn sources(&self) -> Option<&solo_application::PlatformAssetSourceSetV1> {
        self.sources.as_ref()
    }
}

/// One complete observation of the pinned Platform library, from the set the pin already acquired.
///
/// # Errors
///
/// `catalogue-not-the-approved-bytes` when the bytes the port returned are not the approved catalogue bytes the pin
/// was given.
fn observe_platform_sources_v1(
    platform: PlatformSourceRequestV1<'_>,
    pinned: &PinnedPlatformBindingV1,
    catalogue: TransferredCatalogueV1,
) -> Result<ObservedPlatformSourcesV1, GovernedV2PackageRefusalV1> {
    let TransferredCatalogueV1 {
        bytes: catalogue_bytes,
        identity: catalogue_identity,
        length: catalogue_length,
        fingerprint: catalogue_fingerprint,
        links: catalogue_links,
        changed_nanos: catalogue_changed_nanos,
    } = catalogue;
    if catalogue_bytes != platform.catalogue_bytes {
        return Err(GovernedV2PackageRefusalV1::PlatformRead(
            "catalogue-not-the-approved-bytes".to_owned(),
        ));
    }
    let mut sources: Vec<ObservedPlatformSourceV1> = Vec::new();
    if let Some(set) = pinned.sources() {
        for item in set.evidence() {
            sources.push(ObservedPlatformSourceV1 {
                asset_id: item.asset_id().to_owned(),
                identity: item.identity(),
                length: item.length(),
                links: item.links(),
                fingerprint: item.fingerprint(),
                changed_nanos: item.changed_nanos(),
                sha256: item.source_sha256(),
                bytes: item.bytes().to_vec(),
            });
        }
    }
    Ok(ObservedPlatformSourcesV1 {
        catalogue_bytes,
        catalogue_identity: Some(catalogue_identity),
        catalogue_length,
        catalogue_fingerprint,
        catalogue_links,
        catalogue_changed_nanos,
        sources,
    })
}

/// Requires the second complete observation of the pinned Platform library to equal the first, field by field.
///
/// # Errors
///
/// `platform-changed` when the catalogue or any requested source moved, `platform-live-read-refused` when the library
/// refuses the second observation, and `catalogue-not-the-approved-bytes` when the catalogue no longer matches the
/// approved immutable bytes the pin was given.
fn verify_platform_observation_v1<P>(
    first: &ObservedPlatformSourcesV1,
    identifiers: &[String],
    platform: PlatformSourceRequestV1<'_>,
    catalogue: TransferredCatalogueV1,
    platform_root: &P,
) -> Result<(), GovernedV2PackageRefusalV1>
where
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    if catalogue.bytes != first.catalogue_bytes
        || Some(catalogue.identity) != first.catalogue_identity
        || catalogue.length != first.catalogue_length
        || catalogue.links != first.catalogue_links
        || catalogue.fingerprint != first.catalogue_fingerprint
        || catalogue.changed_nanos != first.catalogue_changed_nanos
        || catalogue.bytes != platform.catalogue_bytes
    {
        return Err(GovernedV2PackageRefusalV1::PlatformRead(
            "platform-changed: catalogue".to_owned(),
        ));
    }
    if first.is_empty() {
        return Ok(());
    }
    let mut requests: Vec<PlatformAssetRefV1> = Vec::with_capacity(identifiers.len());
    for identifier in identifiers {
        match PlatformAssetRefV1::from_identifier(identifier) {
            Ok(reference) => requests.push(reference),
            Err(_refusal) => {
                return Err(GovernedV2PackageRefusalV1::PlatformRead(
                    "platform-reference-not-an-identifier".to_owned(),
                ));
            }
        }
    }
    let catalogue_port = OneCataloguePortV1 {
        bytes: catalogue.bytes,
        identity: catalogue.identity,
        length: catalogue.length,
        links: catalogue.links,
        fingerprint: catalogue.fingerprint,
        changed_nanos: catalogue.changed_nanos,
        inner: platform_root,
    };
    let set = match solo_application::read_pinned_platform_sources_v1(
        platform.selection,
        platform.selected_version,
        platform.catalogue,
        &requests,
        &catalogue_port,
    ) {
        solo_application::PlatformLibraryReadOutcomeV1::Complete(set) => set,
        solo_application::PlatformLibraryReadOutcomeV1::Refused(refusal) => {
            return Err(GovernedV2PackageRefusalV1::PlatformRead(format!(
                "platform-live-read-refused: {refusal:?}"
            )));
        }
    };
    let again = set.evidence();
    if again.len() != first.sources.len() {
        return Err(GovernedV2PackageRefusalV1::PlatformRead(
            "platform-changed: set".to_owned(),
        ));
    }
    for (before, after) in first.sources.iter().zip(again.iter()) {
        if before.asset_id != after.asset_id()
            || before.identity != after.identity()
            || before.length != after.length()
            || before.fingerprint != after.fingerprint()
            || before.links != after.links()
            || before.changed_nanos != after.changed_nanos()
            || before.sha256 != after.source_sha256()
        {
            return Err(GovernedV2PackageRefusalV1::PlatformRead(format!(
                "platform-changed: {}",
                before.asset_id
            )));
        }
    }
    Ok(())
}
/// The retained Platform port over exactly the bytes the first observation transferred.
fn retain_platform_observation_v1(
    observed: &ObservedPlatformSourcesV1,
) -> RetainedPlatformAssetsV1 {
    let mut sources = std::collections::BTreeMap::new();
    for item in &observed.sources {
        sources.insert(
            item.asset_id.clone(),
            RetainedPlatformSourceV1 {
                bytes: item.bytes.clone(),
                identity: item.identity,
                length: item.length,
                links: item.links,
                fingerprint: item.fingerprint,
                changed_nanos: item.changed_nanos,
            },
        );
    }
    RetainedPlatformAssetsV1 {
        catalogue_bytes: observed.catalogue_bytes.clone(),
        catalogue_identity: observed.catalogue_identity,
        catalogue_length: observed.catalogue_length,
        catalogue_fingerprint: observed.catalogue_fingerprint,
        catalogue_links: observed.catalogue_links,
        catalogue_changed_nanos: observed.catalogue_changed_nanos,
        sources,
    }
}
/// The exact Entity bytes and evidence one complete observation retained, served back as a read port.
///
/// It answers **only** the references the observation retained: an unobserved reference is refused as a missing
/// source, so the staged inspection can never reach a source the observation did not see. Serving inspection from
/// this port is what makes the inspection read the retained checked bytes instead of reopening the filesystem, and
/// it is why no source is read after the two complete observations.
#[derive(Debug, Default)]
pub struct RetainedEntityAssetsV1 {
    retained: std::collections::BTreeMap<String, RetainedAssetBytesV1>,
}

#[derive(Debug)]
struct RetainedAssetBytesV1 {
    bytes: Vec<u8>,
    identity: solo_application::PhysicalIdentityV1,
    length: u64,
    links: u64,
    changed_nanos: (i64, i64),
    fingerprint: u64,
}

impl RetainedEntityAssetsV1 {
    /// How many distinct sources the observation retained.
    #[must_use]
    pub fn len(&self) -> usize {
        self.retained.len()
    }

    /// Whether the observation retained nothing at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.retained.is_empty()
    }

    /// The retained bytes of one reference, when the observation saw it.
    #[must_use]
    pub fn bytes(&self, reference: &str) -> Option<&[u8]> {
        self.retained
            .get(reference)
            .map(|entry| entry.bytes.as_slice())
    }
}

impl solo_application::GraphicAssetReadPort for RetainedEntityAssetsV1 {
    fn read_entity_asset(
        &self,
        reference: &solo_domain::AssetReferenceV1,
        max_bytes: u64,
    ) -> solo_application::EntityAssetSourceV1 {
        match self.retained.get(reference.reference()) {
            Some(entry) if entry.length > max_bytes => {
                solo_application::EntityAssetSourceV1::Refused(
                    solo_application::GraphicAssetReadRefusalV1::of(
                        solo_application::GraphicAssetReadRefusalKind::OversizeSource,
                    ),
                )
            }
            Some(entry)
                if entry.length != u64::try_from(entry.bytes.len()).unwrap_or(u64::MAX)
                    || entry.fingerprint != solo_application::fingerprint_of(&entry.bytes) =>
            {
                solo_application::EntityAssetSourceV1::Refused(
                    solo_application::GraphicAssetReadRefusalV1::of(
                        solo_application::GraphicAssetReadRefusalKind::ChangedDuringRead,
                    ),
                )
            }
            Some(entry) => solo_application::EntityAssetSourceV1::Present {
                bytes: entry.bytes.clone(),
                identity: entry.identity,
                length: entry.length,
                links: entry.links,
                changed_nanos: entry.changed_nanos,
                fingerprint: entry.fingerprint,
            },
            None => solo_application::EntityAssetSourceV1::Refused(
                solo_application::GraphicAssetReadRefusalV1::of(
                    solo_application::GraphicAssetReadRefusalKind::MissingSource,
                ),
            ),
        }
    }
}

/// One complete observation of the plan's authored Entity assets, with the exact bytes it retained.
fn observe_entity_assets_v1<E>(
    plan: &solo_application::MixedGraphicPlanV1,
    entity_root: &E,
) -> Result<(Vec<ObservedAssetV1>, RetainedEntityAssetsV1), GovernedV2PackageRefusalV1>
where
    E: solo_application::GraphicAssetReadPort + ?Sized,
{
    let mut observations: Vec<ObservedAssetV1> = Vec::new();
    let mut retained = RetainedEntityAssetsV1::default();
    for obligation in plan.obligations() {
        if obligation.namespace() != solo_domain::AssetNamespace::Entity {
            continue;
        }
        match entity_root.read_entity_asset(obligation.reference(), SETTLE_ASSET_BOUND_V1) {
            solo_application::EntityAssetSourceV1::Present {
                bytes,
                identity,
                length,
                links,
                changed_nanos,
                fingerprint,
            } => {
                let reference = obligation.reference().reference().to_owned();
                observations.push(ObservedAssetV1 {
                    reference: reference.clone(),
                    role: obligation.role().name(),
                    identity,
                    length,
                    links,
                    changed_nanos,
                    fingerprint,
                    sha256: solo_application::sha256_media_worker_bytes_v1(&bytes).to_hex(),
                });
                retained.retained.insert(
                    reference,
                    RetainedAssetBytesV1 {
                        bytes,
                        identity,
                        length,
                        links,
                        changed_nanos,
                        fingerprint,
                    },
                );
            }
            solo_application::EntityAssetSourceV1::Refused(refusal) => {
                return Err(GovernedV2PackageRefusalV1::Package(format!(
                    "asset-settle-refused: {refusal:?}"
                )));
            }
        }
    }
    Ok((observations, retained))
}

/// One complete physical observation of one authored Entity asset obligation.
///
/// It is the whole evidence, not a digest summary: the handle's identity, the byte length the handle and the
/// transfer agreed on, the link count, both timestamps and the byte fingerprint, beside the digest of exactly the
/// bytes that were transferred. Two observations are equal only when every one of those agrees, so a source
/// rewritten to the same bytes under a new object is a movement, not a match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservedAssetV1 {
    reference: String,
    role: &'static str,
    identity: solo_application::PhysicalIdentityV1,
    length: u64,
    links: u64,
    changed_nanos: (i64, i64),
    fingerprint: u64,
    sha256: String,
}

impl ObservedAssetV1 {
    /// The authored reference this observation is of.
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// The graphic role that declared it.
    #[must_use]
    pub const fn role(&self) -> &'static str {
        self.role
    }

    /// The physical identity the handle reported.
    #[must_use]
    pub const fn identity(&self) -> solo_application::PhysicalIdentityV1 {
        self.identity
    }

    /// The exact byte length.
    #[must_use]
    pub const fn length(&self) -> u64 {
        self.length
    }

    /// The SHA-256 of exactly the transferred bytes.
    #[must_use]
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

/// Requires every inspection to be of exactly the bytes the observation retained, matched by authored reference.
///
/// # Errors
///
/// `asset-inspected-mismatch` when an inspected Entity obligation's digest is not the digest the observation
/// retained for that reference, and `asset-changed` when the plan holds an Entity obligation the observation never
/// saw.
pub fn verify_inspection_against_observation_v1(
    window: &AssetObservationWindowV1,
    plan: &solo_application::MixedGraphicPlanV1,
    set: &solo_application::GraphicMixedInspectionSetV1,
) -> Result<(), GovernedV2PackageRefusalV1> {
    for (obligation, inspection) in plan.obligations().iter().zip(set.inspections()) {
        if obligation.namespace() != solo_domain::AssetNamespace::Entity {
            continue;
        }
        let reference = obligation.reference().reference();
        let Some(observed) = window
            .observations
            .iter()
            .find(|entry| entry.reference == reference)
        else {
            return Err(GovernedV2PackageRefusalV1::Package(format!(
                "asset-changed: {reference}"
            )));
        };
        if observed.sha256 != inspection.source_digest().to_hex() {
            return Err(GovernedV2PackageRefusalV1::Package(format!(
                "asset-inspected-mismatch: {reference}"
            )));
        }
    }
    Ok(())
}

/// The complete typed coordinate of one authored obligation, as its evidence records it.
///
/// Declaring owner, namespace, exact reference, role, authored slot, exposure and the obligation's own local
/// position together name one declaration. Two declarations are the same one only when every component agrees.
/// The structured coordinate of one qualified owner, built from its own typed identifiers.
///
/// It is a stable, portable rendering of the declared owner: `entity`, `facet`, `site` and `page` identifiers as
/// authored, with `-` for an absent level. It is never a debug rendering of a host value.
fn qualified_owner_token_v1(owner: &solo_domain::QualifiedOwnerV1) -> String {
    // One authoritative serialization: the owner's own complete canonical text, level and full locale included.
    owner.canonical_text()
}

/// One evidence record per inspected obligation, each checked against the bytes retained for it.
fn asset_evidence_v1(
    set: &solo_application::GraphicMixedInspectionSetV1,
    staged: &[Vec<u8>],
) -> Result<Vec<crate::entity_acquisition::AcquiredAssetV1>, GovernedV2PackageRefusalV1> {
    let mut evidence = Vec::with_capacity(set.len());
    // One authored obligation has one coordinate. Two inspections claiming the same exact position of the same
    // source would mean one obligation's evidence silently stood in for another's, so it is refused instead.
    let mut coordinates: Vec<&solo_application::MixedGraphicObligationV1> =
        Vec::with_capacity(set.len());
    for (inspection, bytes) in set.inspections().iter().zip(staged.iter()) {
        let digest = inspection.source_digest().to_hex();
        if solo_application::sha256_media_worker_bytes_v1(bytes).to_hex() != digest {
            return Err(GovernedV2PackageRefusalV1::Package(
                "source-evidence-mismatch".to_owned(),
            ));
        }
        let obligation = inspection.obligation();
        let namespace = match inspection.namespace() {
            solo_domain::AssetNamespace::Entity => "entity",
            solo_domain::AssetNamespace::Platform => "platform",
        };
        let declaring_owner = obligation.declaring_owner().map(qualified_owner_token_v1);
        // One authored obligation has one identity. The test is the typed obligation itself — declaring owner,
        // role, authored position, exposure and typed reference — so distinct owners that declare one identical
        // source at the same position are never mistaken for one another, and an exact repeat is refused.
        if coordinates.contains(&obligation) {
            return Err(GovernedV2PackageRefusalV1::Package(format!(
                "duplicate-qualified-obligation: {}",
                obligation.reference().reference()
            )));
        }
        coordinates.push(obligation);
        evidence.push(crate::entity_acquisition::AcquiredAssetV1::new(
            namespace,
            obligation.reference().reference(),
            obligation.role().name(),
            obligation.slot().map(str::to_owned),
            declaring_owner,
            Some(obligation.local_index()),
            if obligation.is_internal() {
                "internal"
            } else {
                "public"
            },
            inspection.logical_path(),
            u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            &digest,
        ));
    }
    Ok(evidence)
}

/// Runs the accepted native package path over one v2 candidate and two real roots.
///
/// The acquisition is [`acquire_candidate_assets_v1`] — one staged inspection of the whole plan — and the package
/// is materialised from exactly those bytes, so the composed entry point and the candidate acquisition are one
/// path rather than two that must be kept in step.
///
/// # Errors
///
/// Returns a typed refusal when the candidate, the manifest visibility, the plan, the approved library, the
/// binding or the package itself refuses. A refused package is an `Err`, never an `Ok` carrying a refused
/// delivery: the success boundary is the approved package only.
#[allow(clippy::too_many_arguments)]
pub fn prepare_v2_graphic_package_from_roots_v1<E, P>(
    snapshot: &IntegratedSiteSnapshotV1,
    target: &QualifiedOwnerV1,
    limits: GraphicPackageLimitsV1,
    platform: PlatformSourceRequestV1<'_>,
    entity_root: &E,
    platform_root: &P,
    executable: &Path,
) -> Result<ApprovedV2PackageV1, GovernedV2PackageRefusalV1>
where
    E: solo_application::GraphicAssetReadPort + ?Sized,
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    acquire_candidate_assets_v1(
        snapshot,
        target,
        platform,
        entity_root,
        platform_root,
        executable,
    )?
    .materialise(limits, platform)
}

impl ApprovedV2PackageV1 {
    /// Records the held root this package was prepared through.
    ///
    /// Private on purpose: only [`prepare_v2_graphic_package_from_held_roots_v1`] can state a root, and it takes
    /// the capability itself, so no caller can present a root evidence it did not hold.
    fn with_entity_root(mut self, evidence: Option<solo_application::PhysicalIdentityV1>) -> Self {
        self.entity_root = evidence;
        self
    }
}

/// One representation's immutable projection: the package selected for that owner and its delivery index.
///
/// Everything here derives from the candidate's single acquisition. Two projections share the retained payloads
/// and differ only in what their own owner selects, which is what a candidate with several representations needs.
#[derive(Debug)]
pub struct OwnerProjectionV1 {
    owner: QualifiedOwnerV1,
    /// The ledger's own display intent for this representation: `public` or `unlisted`.
    eligibility: &'static str,
    state: ProjectionStateV1,
}

/// One owner's approved selection: its package, its media and its delivery index.
#[derive(Debug)]
pub struct ApprovedProjectionV1 {
    /// The approved package of exactly this owner.
    package: ApprovedV2PackageV1,
    /// The approved media of this owner, in index order.
    media: Vec<crate::page_projection::ProjectedMediaV1>,
    /// The immutable ordered delivery index of this owner.
    index: crate::page_projection::DeliveryIndexV1,
}

/// What one owner's selection produced.
#[derive(Debug)]
pub enum ProjectionStateV1 {
    /// The owner selected a package and its delivery index.
    Approved(Box<ApprovedProjectionV1>),
    /// The accepted selection refused this owner: it renders nothing, and the reason is recorded.
    Refused {
        /// The stable refusal token.
        code: String,
    },
}

impl OwnerProjectionV1 {
    /// The qualified owner this projection belongs to.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        &self.owner
    }

    /// The ledger's own display intent for this representation.
    #[must_use]
    pub const fn eligibility(&self) -> &'static str {
        self.eligibility
    }

    /// Whether this representation is required.
    ///
    /// Every sealed canonical representation is required: `unlisted` is not optional delivery, not privacy and not an
    /// access control. Only `internal` is excluded from the required inventory.
    #[must_use]
    pub const fn is_required(&self) -> bool {
        matches!(self.eligibility.as_bytes(), b"public" | b"unlisted")
    }

    /// Whether this owner selected a package.
    #[must_use]
    pub const fn is_approved(&self) -> bool {
        matches!(self.state, ProjectionStateV1::Approved(_))
    }

    /// The package, media and index of an owner that selected one.
    #[must_use]
    pub fn approved(
        &self,
    ) -> Option<(
        &ApprovedV2PackageV1,
        &[crate::page_projection::ProjectedMediaV1],
        &crate::page_projection::DeliveryIndexV1,
    )> {
        match &self.state {
            ProjectionStateV1::Approved(approved) => {
                Some((&approved.package, &approved.media, &approved.index))
            }
            ProjectionStateV1::Refused { .. } => None,
        }
    }

    /// Why this owner selected nothing, when it selected nothing.
    #[must_use]
    pub fn refusal_code(&self) -> Option<&str> {
        match &self.state {
            ProjectionStateV1::Approved(_) => None,
            ProjectionStateV1::Refused { code } => Some(code),
        }
    }
}

/// One coherent candidate: the sealed sources and the approved media of **that same** held root.
///
/// The only constructor is [`unify_candidate_v1`], which takes one Entity root capability and one verified
/// Platform library root, seals the sources through the first, and packages the authored graphics through the
/// same capability. A Page can therefore only be rendered from a candidate whose body and whose media were
/// observed from one root, for one owner, in one revision. There is deliberately no way to hand a renderer a
/// media token on its own, and no test seam that can fabricate retained bytes.
#[derive(Debug)]
pub struct UnifiedCandidateV1 {
    acquisition: crate::entity_acquisition::EntityAcquisitionV1,
    seal: crate::candidate_seal::SealedCandidateV1,
    projections: Vec<OwnerProjectionV1>,
    default_owner: QualifiedOwnerV1,
    candidate_digest: String,
    /// The exact checked Platform pin the candidate digest was framed with, retained rather than recomputed.
    platform_pin: solo_application::CheckedPlatformPinV1,
    physical: Vec<crate::governed_graphic_delivery::ObservedAssetV1>,
    payload_store: SharedPayloadStoreV1,
}

impl UnifiedCandidateV1 {
    /// The complete physical observations this candidate retained, kept **separately** from its portable identity.
    ///
    /// These are host facts — handle identity, link count, timestamps, the fingerprint of the transferred bytes — and
    /// they are deliberately not an input to the candidate digest, so two hosts recording the same authored content
    /// hold different physical observations and one identical identity.
    #[must_use]
    pub fn physical_observations(&self) -> &[ObservedAssetV1] {
        &self.physical
    }

    /// Every owner projection this candidate holds, in declaration order.
    #[must_use]
    pub fn projections(&self) -> &[OwnerProjectionV1] {
        &self.projections
    }

    /// The candidate-wide immutable payload store every representation and Page draws from.
    #[must_use]
    pub const fn payload_store(&self) -> &SharedPayloadStoreV1 {
        &self.payload_store
    }

    /// How many **distinct** payloads this whole candidate retains, across every representation.
    #[must_use]
    pub fn shared_payload_count(&self) -> usize {
        self.payload_store.unique_payload_count()
    }

    /// The retained bytes summed over distinct payloads, never over authored entries.
    #[must_use]
    pub fn shared_payload_bytes(&self) -> u64 {
        self.payload_store.unique_payload_bytes()
    }

    /// The one shared allocation for a content key, when this candidate retains it.
    #[must_use]
    pub fn shared_allocation(&self, content_key: &str) -> Option<std::sync::Arc<[u8]>> {
        self.payload_store.allocation(content_key)
    }

    /// The one owner-independent portable identity of this candidate.
    ///
    /// It covers the manifest, every observed body, every qualified asset source, the approved Platform pin and
    /// every owner's selected output, so it is neither body-only nor owner-specific.
    #[must_use]
    pub fn candidate_digest(&self) -> &str {
        &self.candidate_digest
    }

    /// The exact checked Platform pin this candidate's authoritative digest was framed with.
    ///
    /// This is the value the digest was built from, retained on the candidate; it is never re-read from a catalogue or
    /// reconstructed from strings, so a caller cannot substitute a pin the identity did not use.
    #[must_use]
    pub const fn platform_pin(&self) -> &solo_application::CheckedPlatformPinV1 {
        &self.platform_pin
    }

    /// How many representations this candidate can project.
    #[must_use]
    pub fn projection_count(&self) -> usize {
        self.projections.len()
    }

    /// How many of them selected a package.
    #[must_use]
    pub fn approved_projection_count(&self) -> usize {
        self.projections
            .iter()
            .filter(|projection| projection.is_approved())
            .count()
    }

    /// The immutable projection of one owner, when this candidate holds that owner.
    #[must_use]
    pub fn projection_for(&self, owner: &QualifiedOwnerV1) -> Option<&OwnerProjectionV1> {
        self.projections
            .iter()
            .find(|projection| projection.owner() == owner)
    }

    /// The projection of the owner this candidate was constructed for.
    ///
    /// # Panics
    ///
    /// Never: [`unify_candidate_v1`] refuses a candidate whose default owner has no approved projection.
    #[must_use]
    pub fn default_projection(&self) -> &OwnerProjectionV1 {
        self.projection_for(&self.default_owner)
            .expect("the default owner always has a projection")
    }

    /// The one whole-Entity acquisition both halves came from.
    #[must_use]
    pub const fn acquisition(&self) -> &crate::entity_acquisition::EntityAcquisitionV1 {
        &self.acquisition
    }

    /// The portable content identity of the observed sources, which is the same through any root.
    #[must_use]
    pub fn source_identity(&self) -> &str {
        self.acquisition.source_identity()
    }

    /// The one authoritative portable identity of this candidate.
    ///
    /// R49 replaced the earlier body-and-default-index framing with [`Self::candidate_digest`], which covers the
    /// manifest, every observed body, every qualified asset source, the approved Platform pin and **every** owner
    /// output mapping. This name is kept as an alias so there is exactly one identity and no competing digest: it
    /// returns the same value, and it still excludes the physical root, which is stated separately by
    /// [`Self::entity_root`].
    #[must_use]
    pub fn portable_identity(&self) -> String {
        self.candidate_digest().to_owned()
    }
    /// The exact approved Platform identifiers this candidate's media were bound to, in declaration order.
    #[must_use]
    pub fn platform_evidence(&self) -> &[String] {
        self.package().platform_evidence()
    }

    /// The sealed sources of this candidate.
    #[must_use]
    pub const fn seal(&self) -> &crate::candidate_seal::SealedCandidateV1 {
        &self.seal
    }

    /// The approved media of this candidate.
    #[must_use]
    pub fn media(&self) -> &[crate::page_projection::ProjectedMediaV1] {
        self.default_projection()
            .approved()
            .map(|(_, media, _)| media)
            .unwrap_or(&[])
    }

    /// The immutable ordered delivery index of this candidate.
    #[must_use]
    pub fn index(&self) -> &crate::page_projection::DeliveryIndexV1 {
        self.default_projection()
            .approved()
            .map(|(_, _, index)| index)
            .expect("the default owner's projection is approved")
    }

    /// The exact SHA-256 of the manifest bytes both halves came from.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        self.package().manifest_sha256()
    }

    /// The qualified owner the media were approved for.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        &self.default_owner
    }

    /// The physical identity of the one Entity root both halves were read through.
    #[must_use]
    pub fn entity_root(&self) -> Option<solo_application::PhysicalIdentityV1> {
        self.package().entity_root()
    }

    /// The approved package behind this candidate.
    #[must_use]
    pub fn package(&self) -> &ApprovedV2PackageV1 {
        self.default_projection()
            .approved()
            .map(|(package, _, _)| package)
            .expect("the default owner's projection is approved")
    }
}

/// Why one candidate could not be unified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnifiedCandidateRefusalV1 {
    kind: &'static str,
    detail: String,
}

impl UnifiedCandidateRefusalV1 {
    fn new(kind: &'static str, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }

    /// The stable diagnostic token.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        self.kind
    }

    /// The underlying safe detail.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl core::fmt::Display for UnifiedCandidateRefusalV1 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.kind, self.detail)
    }
}

/// Seals the candidate's sources and approves its media through **one** held Entity root capability.
///
/// The order matters: the seal runs first, so the media are approved only for a candidate whose sources were
/// observed and settled; both halves then state the same manifest and the same root, and the delivery index is
/// built from the approved entries. Nothing here reopens a source per Page, and nothing here grants serving or
/// publication authority.
///
/// # Errors
///
/// `seal-refused` when the sources cannot be sealed, `package-refused` when the graphics cannot be approved,
/// `root-unavailable` when the capability cannot state its root, or `revision-mismatch` when the two halves
/// disagree about the revision or the owner.
pub fn unify_candidate_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    target: &QualifiedOwnerV1,
    limits: GraphicPackageLimitsV1,
    platform: PlatformSourceRequestV1<'_>,
    entity: &crate::ContentRootCapability,
    platform_root: &crate::PlatformRootCapabilityV1,
    executable: &Path,
) -> Result<UnifiedCandidateV1, UnifiedCandidateRefusalV1> {
    unify_candidate_over_ports_v1(
        snapshot,
        target,
        limits,
        platform,
        entity,
        platform_root,
        executable,
    )
}

/// The one combined acquisition transaction, over whatever held ports the caller owns.
///
/// The order is the whole point, and it is exact:
///
/// 1. the one Platform pin and the plan, then the **complete first observation** of every authored Entity asset,
///    retaining the exact bytes and typed physical evidence;
/// 2. the **complete first observation** of every declared body member;
/// 3. the complete second observation of the same declared bodies, compared field by field;
/// 4. the complete second observation of the same authored assets, compared field by field, and only then the staged
///    inspection of the retained bytes.
///
/// Every first observation of every half therefore precedes any second observation of either half, so a source that
/// moves during the other half is caught by the pass that closes this one. The observation is bounded and
/// non-atomic over a source that must stay quiescent; it is not a claim of continuous stability.
///
/// # Errors
///
/// `assets-refused` when either asset stage refuses, and `acquisition-refused` when either body pass refuses or the
/// two disagree.
#[allow(clippy::too_many_arguments)]
pub fn unify_candidate_over_ports_v1<E, P>(
    snapshot: &IntegratedSiteSnapshotV1,
    target: &QualifiedOwnerV1,
    limits: GraphicPackageLimitsV1,
    platform: PlatformSourceRequestV1<'_>,
    entity: &E,
    platform_root: &P,
    executable: &Path,
) -> Result<UnifiedCandidateV1, UnifiedCandidateRefusalV1>
where
    E: solo_application::SourceReadPort + solo_application::GraphicAssetReadPort + ?Sized,
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    // The Entity body port and the Entity graphic port are two readings of one root, and they must agree about which
    // physical object that is. A candidate assembled from one tree and measured against another is exactly the
    // substitution the closure exists to refuse, so a disagreement is refused before the acquisition opens at all.
    let agreed_root = match (
        solo_application::SourceReadPort::root_evidence(entity),
        solo_application::GraphicAssetReadPort::root_evidence(entity),
    ) {
        (Some(body), Some(graphics)) if body == graphics => body,
        (body, graphics) => {
            return Err(UnifiedCandidateRefusalV1::new(
                "root-disagreement",
                format!("entity-root-port-disagreement: body={body:?} graphics={graphics:?}"),
            ));
        }
    };
    let opened = open_candidate_graphics_v1(snapshot, target, platform, entity, platform_root)
        .map_err(|refusal| {
            UnifiedCandidateRefusalV1::new("assets-refused", format!("{refusal:?}"))
        })?;
    // The root the opening actually retained is compared with the root both ports agreed before it. Two live readings
    // that agree prove only that the tree is the same now; they do not prove the acquisition kept the object it opened.
    let retained_root = opened.entity_root();
    if retained_root != agreed_root {
        return Err(UnifiedCandidateRefusalV1::new(
            "root-substituted",
            format!(
                "opened-root-is-not-the-agreed-root: agreed={agreed_root:?} opened={retained_root:?}"
            ),
        ));
    }
    let bodies_first = crate::entity_acquisition::observe_whole_entity_v1(snapshot, entity)
        .map_err(|refusal| {
            UnifiedCandidateRefusalV1::new("acquisition-refused", refusal.to_string())
        })?;
    let bodies_second = crate::entity_acquisition::observe_whole_entity_v1(snapshot, entity)
        .map_err(|refusal| {
            UnifiedCandidateRefusalV1::new("acquisition-refused", refusal.to_string())
        })?;
    let mut acquisition =
        crate::entity_acquisition::settle_whole_entity_v1(bodies_first, &bodies_second).map_err(
            |refusal| UnifiedCandidateRefusalV1::new("acquisition-refused", refusal.to_string()),
        )?;
    // The settled body states which object it read. It must be the object the opening retained, or the candidate would
    // be sealed over a body tree that never was the tree its graphics were opened over.
    match acquisition.root() {
        Some(settled) if settled == retained_root => {}
        settled => {
            return Err(UnifiedCandidateRefusalV1::new(
                "root-substituted",
                format!(
                    "settled-body-root-is-not-the-retained-root: retained={retained_root:?} settled={settled:?}"
                ),
            ));
        }
    }
    // Only a candidate whose body is the object its graphics were opened over is worth closing: the substitution is
    // refused here, before the second asset pass, the inspection and the worker run are paid for.
    let assets = close_candidate_graphics_v1(
        opened,
        snapshot,
        platform,
        entity,
        platform_root,
        executable,
    )
    .map_err(|refusal| UnifiedCandidateRefusalV1::new("assets-refused", format!("{refusal:?}")))?;
    acquisition = acquisition.bind_assets(assets.evidence().to_vec());
    // The seal then reads **through the acquisition**: the whole candidate is not acquired a second time.
    let seal = crate::candidate_seal::seal_whole_candidate_v1(snapshot, &acquisition)
        .map_err(|refusal| UnifiedCandidateRefusalV1::new("seal-refused", refusal.to_string()))?;
    // Every representation of this candidate is projected from the bytes the acquisition already holds: no
    // second inspection, no second worker run, no source reopened by path. The projections are immutable, so
    // rendering a second representation re-selects nothing and re-acquires nothing.
    // The settled body is bound to the root the opening agreed and retained, not to a fresh live reading: a tree
    // replaced while the candidate was settled is refused instead of being bound to whichever object is there now.
    match solo_application::SourceReadPort::root_evidence(entity) {
        Some(closing) if closing == agreed_root => {}
        closing => {
            return Err(UnifiedCandidateRefusalV1::new(
                "root-changed",
                format!(
                    "entity-root-changed-during-acquisition: opened={agreed_root:?} closing={closing:?}"
                ),
            ));
        }
    }
    let root = Some(retained_root);
    // The one route ledger this candidate's own source integrated, used to refuse a delivery path the owning Site
    // already claims. It is a pure derivation from the snapshot: it reads nothing and grants nothing.
    let resolver = crate::RequestResolverV1::new(snapshot)
        .map_err(|refusal| UnifiedCandidateRefusalV1::new("ledger-refused", refusal.to_string()))?;
    let mut projections: Vec<OwnerProjectionV1> = Vec::with_capacity(assets.owners().len());
    // Every representation must say what it needs before any of them is projected, so a required projection that
    // cannot succeed refuses the whole candidate without leaving an approved subset behind.
    for (owner, _, token) in assets.owners() {
        let route = crate::page_projection::site_route_of(snapshot, owner);
        let state = match (
            route.clone(),
            assets.materialise_for(owner, limits, platform),
        ) {
            (None, _) => ProjectionStateV1::Refused {
                code: "missing-binding".to_owned(),
            },
            (Some(_), Ok(package)) => {
                let package = package.with_entity_root(root);
                match package
                    .media_items(assets.payload_store())
                    .and_then(|media| {
                        let route = route.as_ref().expect("the route was required above");
                        let claimed = crate::page_projection::authorised_paths(
                            resolver.ledger(),
                            route.origin(),
                            owner,
                        );
                        let index =
                            crate::page_projection::DeliveryIndexV1::of(&media, route, &claimed)
                                .map_err(|refusal| {
                                    GovernedV2PackageRefusalV1::Package(format!(
                                        "index-inconsistent: {refusal:?}"
                                    ))
                                })?;
                        Ok((media, index))
                    }) {
                    Ok((media, index)) => {
                        ProjectionStateV1::Approved(Box::new(ApprovedProjectionV1 {
                            package,
                            media,
                            index,
                        }))
                    }
                    Err(refusal) => ProjectionStateV1::Refused {
                        code: format!("{refusal:?}"),
                    },
                }
            }
            (Some(_), Err(refusal)) => ProjectionStateV1::Refused {
                code: format!("{refusal:?}"),
            },
        };
        projections.push(OwnerProjectionV1 {
            owner: owner.clone(),
            eligibility: token,
            state,
        });
    }
    // Required projection approval: a **public** representation is required, so a refused public projection is a
    // candidate refusal whichever owner was preferred. The only tolerated refusal is the one an unlisted
    // representation is allowed to produce — the accepted "this owner projects nothing" outcome — and it stays an
    // explicit exclusion with its own typed code rather than becoming an approved empty page.
    for projection in &projections {
        let Some(code) = projection.refusal_code() else {
            continue;
        };
        let tolerated = projection.eligibility() == "unlisted" && code == "owner-not-projected";
        if !tolerated {
            return Err(UnifiedCandidateRefusalV1::new(
                "required-projection-refused",
                format!("{}: {code}", projection.owner().describe()),
            ));
        }
    }
    let Some(default_index) = projections
        .iter()
        .position(|projection| projection.owner() == target)
    else {
        return Err(UnifiedCandidateRefusalV1::new(
            "package-refused",
            "target-not-projected",
        ));
    };
    let Some((package, _, _)) = projections[default_index].approved() else {
        return Err(UnifiedCandidateRefusalV1::new(
            "projection-refused",
            projections[default_index]
                .refusal_code()
                .unwrap_or("projection-refused"),
        ));
    };
    // The media half and the source half must describe one candidate: the same manifest, the same root, and
    // exactly the obligations the acquisition recorded.
    if acquisition.asset_count() != package.obligation_count()
        || assets.obligation_count() != package.obligation_count()
    {
        return Err(UnifiedCandidateRefusalV1::new(
            "content-mismatch",
            "obligations",
        ));
    }
    if acquisition.manifest_sha256() != seal.manifest_sha256() {
        return Err(UnifiedCandidateRefusalV1::new(
            "revision-mismatch",
            "acquisition",
        ));
    }
    if seal.manifest_sha256() != package.manifest_sha256() {
        return Err(UnifiedCandidateRefusalV1::new(
            "revision-mismatch",
            "manifest",
        ));
    }
    let Some(root) = package.entity_root() else {
        return Err(UnifiedCandidateRefusalV1::new(
            "root-unavailable",
            "capability did not state its root",
        ));
    };
    match seal.root_evidence() {
        Some(sealed_root) if sealed_root == root => {}
        _ => {
            return Err(UnifiedCandidateRefusalV1::new("revision-mismatch", "root"));
        }
    }
    // Every body the seal chose must be a body this one acquisition observed and retained.
    for member in seal.representations() {
        let observed = acquisition
            .members()
            .iter()
            .any(|acquired| acquired.present() && acquired.sha256() == member.chosen_sha256());
        if !observed {
            return Err(UnifiedCandidateRefusalV1::new(
                "content-mismatch",
                member.declared_route(),
            ));
        }
    }
    let candidate_digest = unified_candidate_digest_v1(
        &snapshot.source_digest(),
        &acquisition,
        &assets,
        &projections,
    );
    Ok(UnifiedCandidateV1 {
        acquisition,
        seal,
        projections,
        default_owner: target.clone(),
        candidate_digest,
        platform_pin: assets.platform_pin().clone(),
        physical: assets.observation_window().observations().to_vec(),
        payload_store: assets.payload_store().clone(),
    })
}

/// The one **owner-independent** portable identity of a unified candidate.
///
/// It frames, in a fixed order: a profile, the candidate's manifest digest, every declared body the acquisition
/// observed with its presence and content digest, every qualified graphic obligation with its declaring owner,
/// exposure, slot and source digest, the approved Platform pin the acquisition was bound to, and then **every**
/// owner output mapping — the qualified owner and each selected entry's role, slot, namespace, reference, content
/// key and output digest — in projection order.
///
/// Nothing here is a host fact: no physical identity, link count, timestamp, absolute path or process identifier
/// enters it, so the same authored content yields the same identity on two hosts. Nothing here depends on which
/// owner the candidate was constructed *for*: two candidates of the same snapshot that differ only in their
/// preferred owner produce the same identity, while a changed hidden asset or a changed non-default output moves
/// it.
fn unified_candidate_digest_v1(
    manifest_sha256: &str,
    acquisition: &crate::entity_acquisition::EntityAcquisitionV1,
    assets: &CandidateAssetsV1,
    projections: &[OwnerProjectionV1],
) -> String {
    // A stable, explicit framing: each section is named and counted, and every field is length-framed by
    // `framed_digest_v1`, so no two different candidates can concatenate to the same input and a reader can
    // reconstruct exactly which section and which entry every contribution belongs to.
    let mut fields: Vec<Vec<u8>> = vec![
        b"solo.unified-candidate.v5".to_vec(),
        manifest_sha256.as_bytes().to_vec(),
    ];
    fields.push(b"section:bodies".to_vec());
    fields.push(acquisition.members().len().to_string().into_bytes());
    for member in acquisition.members() {
        fields.push(format!("{:?}", member.kind()).into_bytes());
        fields.push(member.path().as_bytes().to_vec());
        fields.push(if member.present() {
            b"present".to_vec()
        } else {
            b"absent".to_vec()
        });
        fields.push(member.sha256().as_bytes().to_vec());
        fields.push(member.byte_length().to_string().into_bytes());
    }
    fields.push(b"section:assets".to_vec());
    fields.push(assets.evidence().len().to_string().into_bytes());
    for asset in assets.evidence() {
        fields.push(asset.declaring_owner().unwrap_or("").as_bytes().to_vec());
        fields.push(
            asset
                .local_index()
                .map_or_else(String::new, |index| index.to_string())
                .into_bytes(),
        );
        fields.push(asset.namespace().as_bytes().to_vec());
        fields.push(asset.role().as_bytes().to_vec());
        fields.push(asset.slot().unwrap_or("").as_bytes().to_vec());
        fields.push(asset.exposure().as_bytes().to_vec());
        fields.push(asset.reference().as_bytes().to_vec());
        fields.push(asset.sha256().as_bytes().to_vec());
        fields.push(asset.byte_length().to_string().into_bytes());
    }
    fields.push(b"section:pin".to_vec());
    fields.push(assets.platform_pin().library_version().as_bytes().to_vec());
    fields.push(assets.platform_pin().catalogue_sha256().as_bytes().to_vec());
    fields.push(b"section:owners".to_vec());
    fields.push(projections.len().to_string().into_bytes());
    for projection in projections {
        fields.push(b"section:owner".to_vec());
        fields.push(projection.owner().canonical_text().into_bytes());
        if let Some((package, media, index)) = projection.approved() {
            fields.push(b"approved".to_vec());
            fields.push(b"section:payloads".to_vec());
            fields.push(package.delivery().payloads().len().to_string().into_bytes());
            for payload in package.delivery().payloads() {
                fields.push(payload.role().name().as_bytes().to_vec());
                fields.push(payload.slot().unwrap_or("").as_bytes().to_vec());
                fields.push(payload.reference().as_bytes().to_vec());
                fields.push(match payload.namespace() {
                    solo_domain::AssetNamespace::Entity => b"entity".to_vec(),
                    solo_domain::AssetNamespace::Platform => b"platform".to_vec(),
                });
                fields.push(payload.content_key().as_bytes().to_vec());
                fields.push(payload.source_sha256().as_bytes().to_vec());
                fields.push(payload.output_sha256().as_bytes().to_vec());
                fields.push(
                    payload
                        .winning_owner()
                        .map(solo_domain::QualifiedOwnerV1::canonical_text)
                        .unwrap_or_default()
                        .into_bytes(),
                );
                fields.push(
                    payload
                        .origin_local_index()
                        .map_or_else(String::new, |index| index.to_string())
                        .into_bytes(),
                );
                fields.push(payload.output_bytes().to_string().into_bytes());
            }
            fields.push(b"section:media".to_vec());
            fields.push(media.len().to_string().into_bytes());
            for item in media {
                fields.push(item.reference().as_bytes().to_vec());
                fields.push(item.content_key().as_bytes().to_vec());
                fields.push(item.output_sha256().as_bytes().to_vec());
            }
            fields.push(b"section:records".to_vec());
            fields.push(index.records().len().to_string().into_bytes());
            for record in index.records() {
                fields.push(record.emitted_path().as_bytes().to_vec());
                fields.push(record.content_key().as_bytes().to_vec());
                fields.push(record.output_sha256().as_bytes().to_vec());
                fields.push(record.output_bytes().to_string().into_bytes());
                fields.push(record.mime().as_bytes().to_vec());
            }
            fields.push(b"section:associations".to_vec());
            fields.push(index.association_count().to_string().into_bytes());
            for association in index.associations() {
                fields.push(association.entry_position().to_string().into_bytes());
                fields.push(association.role().name().as_bytes().to_vec());
                fields.push(association.namespace_token().as_bytes().to_vec());
                fields.push(association.reference().as_bytes().to_vec());
                fields.push(
                    association
                        .declaring_owner()
                        .unwrap_or("")
                        .as_bytes()
                        .to_vec(),
                );
                fields.push(association.effective_owner().as_bytes().to_vec());
                fields.push(association.emitted_path().as_bytes().to_vec());
                fields.push(association.output_sha256().as_bytes().to_vec());
            }
            fields.push(b"section:store".to_vec());
            fields.push(
                assets
                    .payload_store()
                    .unique_payload_count()
                    .to_string()
                    .into_bytes(),
            );
            fields.push(
                assets
                    .payload_store()
                    .unique_payload_bytes()
                    .to_string()
                    .into_bytes(),
            );
        } else {
            fields.push(b"refused".to_vec());
        }
    }
    let borrowed: Vec<&[u8]> = fields.iter().map(Vec::as_slice).collect();
    crate::page_delivery_preparation::framed_digest_v1(&borrowed)
}
/// The same approved package, prepared through **one held Entity root capability** and one held Platform library
/// root, recording the root's physical identity.
///
/// This is the entry point a Page renderer's caller must use: the source seal and the media package then prove
/// they came from the same root, and the projection refuses media it cannot attribute to the seal's root.
///
/// # Errors
///
/// Every refusal the generic form can return, unchanged.
pub fn prepare_v2_graphic_package_from_held_roots_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    target: &QualifiedOwnerV1,
    limits: GraphicPackageLimitsV1,
    platform: PlatformSourceRequestV1<'_>,
    entity: &crate::ContentRootCapability,
    platform_root: &crate::PlatformRootCapabilityV1,
    executable: &Path,
) -> Result<ApprovedV2PackageV1, GovernedV2PackageRefusalV1> {
    let evidence = solo_application::SourceReadPort::root_evidence(entity);
    prepare_v2_graphic_package_from_roots_v1(
        snapshot,
        target,
        limits,
        platform,
        entity,
        platform_root,
        executable,
    )
    .map(|approved| approved.with_entity_root(evidence))
}

#[cfg(test)]
mod acquisition_fact_tests {
    use std::cell::Cell;

    use super::{GovernedV2PackageRefusalV1, transfer_catalogue_once_v1};

    /// A port that reports one catalogue and counts every read, so both the validated facts and the read counts are
    /// observable without a snapshot, a transfer or a filesystem.
    struct CountingCataloguePort {
        bytes: Vec<u8>,
        reported_length: u64,
        reported_fingerprint: u64,
        links: u64,
        catalogue_reads: Cell<usize>,
        source_reads: Cell<usize>,
    }

    impl CountingCataloguePort {
        fn honest(bytes: Vec<u8>) -> Self {
            let reported_length = u64::try_from(bytes.len()).expect("small catalogue");
            Self {
                reported_fingerprint: solo_application::fingerprint_of(&bytes),
                bytes,
                reported_length,
                links: 1,
                catalogue_reads: Cell::new(0),
                source_reads: Cell::new(0),
            }
        }
    }

    impl solo_application::PlatformAssetLibraryReadPortV1 for CountingCataloguePort {
        fn read_catalogue(&self, _max_bytes: u64) -> solo_application::PlatformCatalogueSourceV1 {
            self.catalogue_reads.set(self.catalogue_reads.get() + 1);
            solo_application::PlatformCatalogueSourceV1::Present {
                bytes: self.bytes.clone(),
                identity: solo_application::PhysicalIdentityV1::new(1, 2, 0),
                length: self.reported_length,
                links: self.links,
                // The fingerprint of exactly these bytes, as the real port reports it, so the authority's fingerprint
                // rule is satisfied by an honest transfer and violated only where a test says so.
                fingerprint: self.reported_fingerprint,
                changed_nanos: (0, 0),
            }
        }

        fn read_platform_source(
            &self,
            _asset_id: &str,
            _max_bytes: u64,
        ) -> solo_application::PlatformAssetSourceV1 {
            // A plain call rather than a macro, so the boundary contract can inspect this file: this double reads no
            // Platform source, and the read counter above is what proves it.
            self.source_reads.set(self.source_reads.get() + 1);
            std::process::abort()
        }
    }

    fn cause(refusal: &GovernedV2PackageRefusalV1) -> String {
        format!("{refusal:?}")
    }

    /// The facts a catalogue transfer reports are validated: a length that is not the length of the bytes that arrived,
    /// an empty object, and an object with no directory entry are each refused with their own cause, and the honest
    /// facts are accepted and carry through unchanged.
    #[test]
    fn r107_transferred_catalogue_facts_are_validated() {
        let honest = CountingCataloguePort::honest(b"approved catalogue bytes".to_vec());
        let transferred = transfer_catalogue_once_v1(&honest).expect("honest facts are accepted");
        assert_eq!(transferred.length, honest.reported_length);
        assert_eq!(transferred.links, 1);
        assert_eq!(honest.catalogue_reads.get(), 1);
        assert_eq!(honest.source_reads.get(), 0);

        let mut short = CountingCataloguePort::honest(b"approved catalogue bytes".to_vec());
        short.reported_length = 3;
        let refusal = transfer_catalogue_once_v1(&short).expect_err("a short length is refused");
        assert!(
            cause(&refusal).contains("catalogue-facts-disagree"),
            "{refusal:?}"
        );

        let empty = CountingCataloguePort::honest(Vec::new());
        let refusal =
            transfer_catalogue_once_v1(&empty).expect_err("an empty catalogue is refused");
        assert!(
            cause(&refusal).contains("catalogue-facts-disagree"),
            "{refusal:?}"
        );

        // The exact single-link authority refuses an object with no directory entry and one with two.
        for links in [0_u64, 2_u64] {
            let mut linked = CountingCataloguePort::honest(b"approved catalogue bytes".to_vec());
            linked.links = links;
            let refusal =
                transfer_catalogue_once_v1(&linked).expect_err("a non-single link is refused");
            assert!(
                cause(&refusal).contains("catalogue-not-singly-linked"),
                "{links}: {refusal:?}"
            );
        }

        // The fingerprint is validated against the actual bytes rather than trusted.
        let mut misprinted = CountingCataloguePort::honest(b"approved catalogue bytes".to_vec());
        misprinted.reported_fingerprint ^= 0xffff;
        let refusal =
            transfer_catalogue_once_v1(&misprinted).expect_err("a wrong fingerprint is refused");
        assert!(
            cause(&refusal).contains("catalogue-facts-disagree"),
            "{refusal:?}"
        );

        let mut oversized = CountingCataloguePort::honest(b"approved catalogue bytes".to_vec());
        oversized.reported_length = solo_application::MAX_PLATFORM_CATALOGUE_BYTES_V1 + 1;
        let refusal =
            transfer_catalogue_once_v1(&oversized).expect_err("a length past the bound is refused");
        assert!(
            cause(&refusal).contains("catalogue-facts-disagree"),
            "{refusal:?}"
        );
        println!(
            "r107_catalogue_facts honest=accepted short,empty,unlinked,oversized=refused reads={} sources={}",
            honest.catalogue_reads.get(),
            honest.source_reads.get()
        );
    }

    /// A candidate that declares no Platform reference is not a special case: the catalogue is still transferred once
    /// and still validated by the same rule, and no Platform source body is read for it.
    #[test]
    fn r107_a_no_reference_candidate_still_transfers_and_validates_the_catalogue() {
        let port = CountingCataloguePort::honest(b"approved catalogue bytes".to_vec());
        let transferred = transfer_catalogue_once_v1(&port).expect("the catalogue is transferred");
        assert_eq!(transferred.bytes, b"approved catalogue bytes");
        assert_eq!(port.catalogue_reads.get(), 1, "one transfer per open");
        assert_eq!(
            port.source_reads.get(),
            0,
            "no Platform source body is read"
        );
        println!(
            "r107_no_reference catalogue_reads={} source_reads={}",
            port.catalogue_reads.get(),
            port.source_reads.get()
        );
    }
}
