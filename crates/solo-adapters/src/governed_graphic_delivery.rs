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
        retained: Vec<Vec<u8>>,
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
    pub fn retained(&self) -> &[Vec<u8>] {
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
        self.retained().get(position).map(Vec::as_slice)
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
        solo_application::GraphicDeliveryPackageOutcomeV1::Prepared(package) => approved(&package),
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
    }
}

/// Converts one accepted package into the governed view, keeping identities and bytes together.
fn approved(package: &GraphicDeliveryPackageV1) -> GovernedGraphicDeliveryV1 {
    let payloads: Vec<GovernedGraphicPayloadV1> = package
        .entries()
        .iter()
        .map(GovernedGraphicPayloadV1::of)
        .collect();
    let mut retained: Vec<Vec<u8>> = Vec::with_capacity(payloads.len());
    for payload in &payloads {
        match package.payload(payload.content_key()) {
            Some(source) => retained.push(source.bytes().to_vec()),
            None => {
                // An entry without its retained bytes is not a package; the accepted path cannot emit one, so this is a
                // refusal rather than a delivery with a hole in it.
                return GovernedGraphicDeliveryV1::refused("governed-payload-missing".to_owned());
            }
        }
    }
    GovernedGraphicDeliveryV1 {
        state: DeliveryStateV1::Approved {
            owner: package.owner().clone(),
            eligibility: package.eligibility().as_str(),
            payloads,
            retained,
            total_bytes: package.total_bytes(),
        },
    }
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
    /// retained bytes and content identities, so a Page cannot name media that no approved package produced.
    #[must_use]
    pub(crate) fn media_items(&self) -> Vec<crate::page_projection::ProjectedMediaV1> {
        self.delivery
            .payloads()
            .iter()
            .map(|payload| {
                let bytes = self
                    .delivery
                    .retained_of(payload.content_key())
                    .map_or_else(Vec::new, <[u8]>::to_vec);
                crate::page_projection::ProjectedMediaV1::item(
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
                    bytes,
                )
            })
            .collect()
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

/// Runs the accepted native package path over one v2 candidate and two real roots.
///
/// Everything here is accepted machinery, composed once:
///
/// * the Platform identifiers come from the declaration translation that validated the candidate;
/// * the approved binding is either the evidence of the read the pinned reader actually performed, or,
///   for a candidate that declares no Platform graphic, a verified parity binding over this catalogue
///   that resolves no asset at all;
/// * the obligation plan is the accepted recomputation over that input;
/// * the display intent is **derived** from the accepted visibility ledger of the same manifest bytes,
///   and that ledger must govern the scoped owner;
/// * the package is the accepted driver's, run exactly once over the confined worker.
///
/// # Errors
///
/// Returns a typed refusal when the candidate, the manifest visibility, the plan, the approved library,
/// the binding or the package itself refuses. A refused package is an `Err`, never an `Ok` carrying a
/// refused delivery: the success boundary is the approved package only.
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
    // The generic form cannot state which root it read, so it records nothing: a Page that needs the proof
    // refuses package media carrying no root evidence. Only the held-root entry point below can state one.
    let entity_root_evidence: Option<solo_application::PhysicalIdentityV1> = None;

    // 1. The exact Platform identifiers this candidate declares, from the translation that validated it.
    let inventory = inventory_v1(snapshot).map_err(GovernedV2PackageRefusalV1::Candidate)?;

    // 2. The accepted visibility ledger this very source integrated, and the intent it implies.
    let Some(entry) = snapshot.ledger().for_owner(target) else {
        return Err(GovernedV2PackageRefusalV1::Visibility(
            "target-not-in-ledger".to_owned(),
        ));
    };
    let (eligibility, visibility_token) = match entry.effective() {
        solo_domain::RepresentationVisibilityV1::Public => {
            (PrepublicationDisplayEligibilityV1::Public, "public")
        }
        solo_domain::RepresentationVisibilityV1::Unlisted => {
            (PrepublicationDisplayEligibilityV1::Unlisted, "unlisted")
        }
    };

    // 3. The Platform acquisition: exactly the declared identifiers, or none at all.
    let mut evidence: Vec<String> = Vec::new();
    let binding = if inventory.platform_references().is_empty() {
        // Parity: the catalogue is verified against the accepted pin, nothing is read, nothing is promoted.
        // The digest and version here are the *accepted* ones, never whatever a caller presents: an arbitrary
        // or mismatched catalogue would otherwise be able to call itself verified.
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
        match solo_domain::ApprovedPlatformGraphicBindingV1::verified_parity(
            platform.selected_version,
            &digest,
        ) {
            Ok(binding) => binding,
            Err(_refusal) => {
                return Err(GovernedV2PackageRefusalV1::Binding(
                    "parity-binding-refused".to_owned(),
                ));
            }
        }
    } else {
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
            Ok(binding) => binding,
            Err(_refusal) => {
                return Err(GovernedV2PackageRefusalV1::Binding(
                    "approved-binding-refused".to_owned(),
                ));
            }
        }
    };

    // 4. The input and plan over exactly that candidate and that binding.
    let input = v2_graphic_cascade_input_v1(snapshot, binding)
        .map_err(GovernedV2PackageRefusalV1::Candidate)?;
    let plan = graphic_obligation_plan_v1(&input).map_err(GovernedV2PackageRefusalV1::Plan)?;
    let plan_roles = plan.len();

    // 5. The accepted driver, over the confined worker the caller names, exactly once.
    let request = GraphicPackageRequestV1 {
        input: &input,
        plan: &plan,
        target,
        eligibility,
        limits,
        platform,
    };
    let worker = ConfinedGraphicInspectAdapterV4::new(executable);
    let delivery =
        prepare_governed_graphic_package_v1(&request, entity_root, platform_root, &worker, &worker);
    if let Some(code) = delivery.refusal_code() {
        return Err(GovernedV2PackageRefusalV1::Package(code.to_owned()));
    }
    // The accepted driver already refuses any candidate whose eligible value could not be selected, so there
    // is deliberately no second emptiness rule here: an empty package for a candidate that authored nothing
    // eligible is valid, and the counts below state exactly what was obligated, selected and retained.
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
        manifest_sha256: snapshot.source_digest(),
        owner: target.clone(),
        eligibility: eligibility.as_str(),
        visibility: visibility_token,
        platform_evidence: evidence,
        plan_roles,
        entry_count: delivery.payloads().len(),
        payload_count: distinct_payloads,
        total_bytes: delivery.total_bytes(),
        entity_root: entity_root_evidence,
        delivery,
    })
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
    package: ApprovedV2PackageV1,
    media: Vec<crate::page_projection::ProjectedMediaV1>,
    index: crate::page_projection::DeliveryIndexV1,
}

impl UnifiedCandidateV1 {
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

    /// The portable identity of this candidate as a whole.
    ///
    /// It binds the manifest, the observed source identity, the verified Platform pin and every approved output
    /// identity, and it deliberately excludes the physical root: the same content through two roots is the same
    /// candidate, and the root is stated separately by [`Self::entity_root`].
    #[must_use]
    pub fn portable_identity(&self) -> String {
        let mut canonical = String::from(
            "solo.candidate.v1
",
        );
        canonical.push_str(self.manifest_sha256());
        canonical.push('\n');
        canonical.push_str(self.source_identity());
        canonical.push('\n');
        for evidence in self.package.platform_evidence() {
            canonical.push_str("platform\t");
            canonical.push_str(evidence);
            canonical.push('\n');
        }
        for record in self.index.records() {
            canonical.push_str(&format!(
                "delivery\t{}\t{}\t{}\t{}
",
                record.suffix(),
                record.output_sha256(),
                record.mime(),
                record.output_bytes()
            ));
        }
        solo_application::sha256_media_worker_bytes_v1(canonical.as_bytes()).to_hex()
    }

    /// The sealed sources of this candidate.
    #[must_use]
    pub const fn seal(&self) -> &crate::candidate_seal::SealedCandidateV1 {
        &self.seal
    }

    /// The approved media of this candidate.
    #[must_use]
    pub fn media(&self) -> &[crate::page_projection::ProjectedMediaV1] {
        &self.media
    }

    /// The immutable ordered delivery index of this candidate.
    #[must_use]
    pub const fn index(&self) -> &crate::page_projection::DeliveryIndexV1 {
        &self.index
    }

    /// The exact SHA-256 of the manifest bytes both halves came from.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        self.package.manifest_sha256()
    }

    /// The qualified owner the media were approved for.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        self.package.owner()
    }

    /// The physical identity of the one Entity root both halves were read through.
    #[must_use]
    pub const fn entity_root(&self) -> Option<solo_application::PhysicalIdentityV1> {
        self.package.entity_root()
    }

    /// The approved package behind this candidate.
    #[must_use]
    pub const fn package(&self) -> &ApprovedV2PackageV1 {
        &self.package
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
    // One acquisition, twice over the whole declared set, through the one capability the caller holds.
    let acquisition = crate::entity_acquisition::acquire_whole_entity_v1(snapshot, entity)
        .map_err(|refusal| {
            UnifiedCandidateRefusalV1::new("acquisition-refused", refusal.to_string())
        })?;
    // The seal then reads **through the acquisition**: the whole candidate is not acquired a second time.
    let seal = crate::candidate_seal::seal_whole_candidate_v1(snapshot, &acquisition)
        .map_err(|refusal| UnifiedCandidateRefusalV1::new("seal-refused", refusal.to_string()))?;
    let package = prepare_v2_graphic_package_from_held_roots_v1(
        snapshot,
        target,
        limits,
        platform,
        entity,
        platform_root,
        executable,
    )
    .map_err(|refusal| UnifiedCandidateRefusalV1::new("package-refused", format!("{refusal:?}")))?;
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
    let media = package.media_items();
    let index = crate::page_projection::DeliveryIndexV1::of(&media).map_err(|refusal| {
        UnifiedCandidateRefusalV1::new("index-inconsistent", format!("{refusal:?}"))
    })?;
    Ok(UnifiedCandidateV1 {
        acquisition,
        seal,
        package,
        media,
        index,
    })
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
