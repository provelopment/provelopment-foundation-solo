//! The v2-to-governed-media bridge: one cascade input, one obligation plan, one package.
//!
//! The accepted graphic stack already owns acquisition, inspection, staging and packaging. What was missing is the
//! **input**: the accepted path speaks over a [`GraphicCascadeInputV1`], and this module builds exactly that from a
//! validated v2 candidate, so the media machinery runs over authored v2 declarations with no second grammar and no
//! invented slots.
//!
//! Three properties are deliberate.
//!
//! * The cascade input is built over the **complete** inventory this crate already validates, and every owner is
//!   resolved against that same inventory before the input exists. A graph that differs from the authored tree can
//!   therefore never become a media input.
//! * The baseline is `empty` and the selection list is empty, so the candidate stays in the accepted **parity** mode:
//!   legacy graphic semantics exactly, no activated default, no authored selection grammar, no slot invention.
//! * The plan is the accepted `collect_mixed_graphic_obligations_v1` result, recomputed from the input rather than
//!   carried in, so the package path's own "plan must be this candidate's plan" check stays load-bearing.

use solo_application::{
    GraphicDeliveryPackageV1, GraphicPackageEntryV1, GraphicPackageRequestV1,
    MixedGraphicPlanRefusalV1, MixedGraphicPlanV1, collect_mixed_graphic_obligations_v1,
    prepare_mixed_graphic_package_v1,
};
use solo_domain::{
    ApprovedPlatformGraphicBindingV1, GraphicCascadeInputV1, PlatformGraphicBaselineV1,
    PropertyKey, QualifiedOwnerV1, validate_declared_properties_v1,
};

use crate::{
    IntegratedSiteSnapshotV1, ManifestPropertyRefusalKind, ManifestPropertyRefusalV1, inventory_v1,
    resolve_page_properties_v1,
};

/// Builds the accepted graphic cascade input from one validated v2 candidate.
///
/// # Errors
///
/// Returns the accepted manifest refusal when the inventory is invalid, when any owner's resolution refuses, or when
/// the validated input itself refuses. The refusal is always the whole candidate's: no partial input exists.
pub fn v2_graphic_cascade_input_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    binding: ApprovedPlatformGraphicBindingV1,
) -> Result<GraphicCascadeInputV1, ManifestPropertyRefusalV1> {
    let inventory = inventory_v1(snapshot)?;

    // Every inventoried owner must resolve over this complete inventory before any media work exists. This is the same
    // membership-bound resolution the Page projection uses, so a declaration cannot be valid for a Page and invalid
    // for the media path.
    for owner in inventory.owners() {
        resolve_page_properties_v1(snapshot, owner)?;
    }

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

/// The approved delivery of one representation, or a typed refusal.
///
/// A refused outcome carries no entries at all: a package is either wholly approved or wholly refused, which is why the
/// accepted path validates the entire candidate before materialising one slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernedGraphicDeliveryV1 {
    /// Every authored obligation was acquired and inspected and the public slots were retained.
    Approved {
        /// The fully-qualified representation the package is scoped to.
        owner: QualifiedOwnerV1,
        /// The retained public slots, in accepted order.
        payloads: Vec<GovernedGraphicPayloadV1>,
        /// The exact retained output bytes, positionally paired with `payloads`.
        retained: Vec<Vec<u8>>,
        /// The package's total retained bytes.
        total_bytes: u64,
    },
    /// The candidate or the package was refused; no payload exists.
    Refused {
        /// The refusal code, exactly as the accepted path reports it.
        code: String,
    },
}

impl GovernedGraphicDeliveryV1 {
    /// The approved payloads, empty for a refusal.
    #[must_use]
    pub fn payloads(&self) -> &[GovernedGraphicPayloadV1] {
        match self {
            Self::Approved { payloads, .. } => payloads,
            Self::Refused { .. } => &[],
        }
    }

    /// The retained output bytes positionally paired with [`Self::payloads`].
    #[must_use]
    pub fn retained(&self) -> &[Vec<u8>] {
        match self {
            Self::Approved { retained, .. } => retained,
            Self::Refused { .. } => &[],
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
        matches!(self, Self::Approved { .. })
    }

    /// The refusal code, or `None` when the delivery was approved.
    #[must_use]
    pub fn refusal_code(&self) -> Option<&str> {
        match self {
            Self::Approved { .. } => None,
            Self::Refused { code } => Some(code),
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
            GovernedGraphicDeliveryV1::Refused {
                code: refusal.detail().to_owned(),
            }
        }
        solo_application::GraphicDeliveryPackageOutcomeV1::SourceRefused(outcome) => {
            GovernedGraphicDeliveryV1::Refused {
                code: outcome
                    .refusal_detail()
                    .unwrap_or("graphic-source-refused")
                    .to_owned(),
            }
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
                return GovernedGraphicDeliveryV1::Refused {
                    code: "governed-payload-missing".to_owned(),
                };
            }
        }
    }
    GovernedGraphicDeliveryV1::Approved {
        owner: package.owner().clone(),
        payloads,
        retained,
        total_bytes: package.total_bytes(),
    }
}
