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
    slot: String,
    mime: &'static str,
    width: u32,
    height: u32,
    output_bytes: u64,
    output_sha256: String,
    source_sha256: String,
    namespace: solo_domain::AssetNamespace,
    winning_owner: Option<QualifiedOwnerV1>,
}

impl GovernedGraphicPayloadV1 {
    /// Reads one accepted package entry into the governed view.
    #[must_use]
    pub fn of(entry: &GraphicPackageEntryV1) -> Self {
        Self {
            content_key: entry.content_key().to_owned(),
            role: entry.role(),
            slot: entry.slot().to_owned(),
            mime: entry.mime(),
            width: entry.width(),
            height: entry.height(),
            output_bytes: entry.output_bytes(),
            output_sha256: entry.output_sha256().to_hex(),
            source_sha256: entry.source_sha256().to_hex(),
            namespace: entry.namespace(),
            winning_owner: entry.winning_owner().cloned(),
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

    /// The exact role slot.
    #[must_use]
    pub fn slot(&self) -> &str {
        &self.slot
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

    /// The payload serving one role slot, if the package retained it.
    #[must_use]
    pub fn payload_of(&self, role: PropertyKey, slot: &str) -> Option<&GovernedGraphicPayloadV1> {
        self.payloads()
            .iter()
            .find(|payload| payload.role() == role && payload.slot() == slot)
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

/// What one native v2 package run produced: the exact candidate it ran over and its approved delivery.
#[derive(Debug, Clone)]
pub struct GovernedV2PackageV1 {
    input: GraphicCascadeInputV1,
    plan: MixedGraphicPlanV1,
    delivery: GovernedGraphicDeliveryV1,
}

impl GovernedV2PackageV1 {
    /// The accepted cascade input this run was built over.
    #[must_use]
    pub const fn input(&self) -> &GraphicCascadeInputV1 {
        &self.input
    }

    /// The exact plan the accepted driver was given.
    #[must_use]
    pub const fn plan(&self) -> &MixedGraphicPlanV1 {
        &self.plan
    }

    /// The approved delivery, or its typed refusal.
    #[must_use]
    pub const fn delivery(&self) -> &GovernedGraphicDeliveryV1 {
        &self.delivery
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
    PlatformRead(&'static str),
    /// The verified binding refused the acquired evidence.
    Binding(&'static str),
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
            Self::Package(code) => code,
        }
    }
}

/// Runs the accepted native package path over one v2 candidate and two real roots.
///
/// This is the whole composition and it invents nothing: the Platform identifiers come from the declaration
/// translation that validated the candidate, the binding comes from
/// [`solo_application::approved_platform_graphic_binding_v1`] over the evidence the pinned reader actually transferred,
/// the input and plan come from this module, and the package comes from the accepted driver with the confined worker
/// executable the caller names.
///
/// A candidate that declares no Platform graphic cannot use this entry point: an approved binding is evidence of a real
/// library read, and inventing one to satisfy a type would be exactly the synthetic construction this path forbids. Such
/// a candidate supplies its binding through [`v2_graphic_cascade_input_v1`] after the accepted baseline path.
///
/// # Errors
///
/// Returns a typed refusal when the candidate, the plan, the approved library, the binding or the package itself
/// refuses. A partial package never exists: the accepted driver validates the entire candidate first.
#[allow(clippy::too_many_arguments)]
pub fn prepare_v2_graphic_package_from_roots_v1<E, P>(
    snapshot: &IntegratedSiteSnapshotV1,
    target: &QualifiedOwnerV1,
    eligibility: PrepublicationDisplayEligibilityV1,
    limits: GraphicPackageLimitsV1,
    platform: PlatformSourceRequestV1<'_>,
    entity_root: &E,
    platform_root: &P,
    executable: &Path,
) -> Result<GovernedV2PackageV1, GovernedV2PackageRefusalV1>
where
    E: solo_application::GraphicAssetReadPort + ?Sized,
    P: solo_application::PlatformAssetLibraryReadPortV1 + ?Sized,
{
    // 1. The exact Platform identifiers this candidate declares, from the same translation that validated it.
    let inventory = inventory_v1(snapshot).map_err(GovernedV2PackageRefusalV1::Candidate)?;
    if inventory.platform_references().is_empty() {
        return Err(GovernedV2PackageRefusalV1::Binding(
            "candidate-declares-no-platform-source",
        ));
    }

    // 2. The accepted pinned Platform acquisition over exactly those identifiers, once.
    let mut requests: Vec<PlatformAssetRefV1> =
        Vec::with_capacity(inventory.platform_references().len());
    for id in inventory.platform_references() {
        match PlatformAssetRefV1::from_identifier(id) {
            Ok(reference) => requests.push(reference),
            Err(_refusal) => {
                return Err(GovernedV2PackageRefusalV1::PlatformRead(
                    "platform-reference-not-an-identifier",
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
        PlatformLibraryReadOutcomeV1::Refused(_) => {
            return Err(GovernedV2PackageRefusalV1::PlatformRead(
                "platform-library-refused",
            ));
        }
    };

    // 3. The verified binding over the evidence that was actually acquired, never a synthetic table.
    let binding = match solo_application::approved_platform_graphic_binding_v1(
        platform.selected_version,
        platform.catalogue_bytes,
        platform.catalogue,
        &set,
    ) {
        Ok(binding) => binding,
        Err(_refusal) => {
            return Err(GovernedV2PackageRefusalV1::Binding(
                "approved-binding-refused",
            ));
        }
    };

    // 4. The R38 input and plan over exactly that candidate and that binding.
    let input = v2_graphic_cascade_input_v1(snapshot, binding)
        .map_err(GovernedV2PackageRefusalV1::Candidate)?;
    let plan = graphic_obligation_plan_v1(&input).map_err(GovernedV2PackageRefusalV1::Plan)?;

    // 5. The accepted driver, over the confined worker the caller names.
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
    Ok(GovernedV2PackageV1 {
        input,
        plan,
        delivery,
    })
}
