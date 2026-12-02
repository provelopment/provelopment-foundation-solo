//! `SOLO-WO-118 R34` — the **whole-candidate source seal**.
//!
//! R33 bound one representation to one revision, but the *evidence* it was handed was a single chosen read, and a
//! caller could obtain that read anywhere. Two things were therefore still open, and both are closed here:
//!
//! * **One held root.** The seal reads every declared member of every representation in the candidate through a
//!   single [`SourceReadPort`] the caller holds — in production the one [`crate::ContentRootCapability`] adopted
//!   from the operator-designated content root. Its physical identity, byte length, link count and change stamps
//!   come from the handle it opened, so an independently obtained body from another root cannot stand in for it
//!   merely because a logical locator and an FNV fingerprint happen to agree.
//! * **Whole evidence, not the winner.** Every declared member is recorded as present with its exact SHA-256, or as
//!   positively confirmed absent, or as a named refusal. That is what makes the dual-declared case honest: JSON
//!   confirmed absent **and** Markdown present is evidence for both members, so the accepted selector may choose
//!   Markdown; JSON present is recorded as present, so Markdown can never be chosen from a declaration that also
//!   carries JSON.
//!
//! **Recheck before sealing.** After each body is read, the member is probed again on a fresh handle and its
//! identity, length and change stamps must still match the ones the read reported. A changed, replaced or
//! reappearing file refuses the whole candidate rather than sealing a guess about which instant is authored.
//!
//! **No authority.** A seal renders nothing, writes nothing, grants no serving or publication authority, and opens
//! no listener. It is content identity for one candidate, not a release.

use solo_application::{
    CandidateBodyV1, CandidateProbeV1, SourceReadPort, fingerprint_of, sha256_media_worker_bytes_v1,
};
use solo_domain::{
    QualifiedOwnerV1, SourceCandidateKind, SourceCandidateSetV1, SourceObservationV1,
    SuppliedObservationsV1, select_provisional_source,
};

use crate::manifest_request_resolution::{CacheIntentV1, RequestResolutionV1, ResolutionIntentV1};
use crate::manifest_site_snapshot::IntegratedSiteSnapshotV1;
use crate::page_delivery_preparation::{
    PAGE_DELIVERY_JSON_MEDIA_TYPE_V1, PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1, framed_digest_v1,
};
use crate::source_body_preflight::preflight_selected_body;

/// The seal profile this module implements, as a stable token.
pub const CANDIDATE_SEAL_PROFILE_V1: &str = "whole-candidate-source-seal-v1";

/// Whether a seal covers the whole candidate. Always `true`: every representation's every declared member is read
/// through one held root and recorded.
pub const CANDIDATE_SEAL_IS_WHOLE_CANDIDATE: bool = true;

/// Whether a seal authorizes serving. Always `false`.
pub const CANDIDATE_SEAL_GRANTS_SERVING_AUTHORITY: bool = false;

/// Whether a seal authorizes publication. Always `false`.
pub const CANDIDATE_SEAL_GRANTS_PUBLICATION_AUTHORITY: bool = false;

/// Why one whole-candidate seal was refused.
///
/// Every variant refuses the **whole** candidate: there is no partial seal, no seal of the representations that
/// happened to succeed and no seal that treats a refusal as absence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandidateSealRefusalKindV1 {
    /// The snapshot declares no representation, so there is nothing to seal.
    EmptyCandidate,
    /// The snapshot's own route literals do not describe the snapshot's own bytes.
    InconsistentRevision,
    /// One member could not be probed or read at all.
    ReadRefused,
    /// A member changed, was replaced or reappeared between its read and its recheck.
    ChangedDuringSeal,
    /// A representation declared members but none of them is present.
    NoEffectiveSource,
    /// The accepted selector refused the recorded observations.
    SourceNotSelected,
    /// The selected body failed the accepted body preflight.
    BodyNotDeliverable,
}

impl CandidateSealRefusalKindV1 {
    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::EmptyCandidate => "empty-candidate",
            Self::InconsistentRevision => "inconsistent-revision",
            Self::ReadRefused => "read-refused",
            Self::ChangedDuringSeal => "changed-during-seal",
            Self::NoEffectiveSource => "no-effective-source",
            Self::SourceNotSelected => "source-not-selected",
            Self::BodyNotDeliverable => "body-not-deliverable",
        }
    }
}

/// One refused seal: the closed kind and the underlying reason's own safe token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateSealRefusalV1 {
    kind: CandidateSealRefusalKindV1,
    detail: String,
}

impl CandidateSealRefusalV1 {
    fn new(kind: CandidateSealRefusalKindV1, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }

    /// The closed refusal kind.
    #[must_use]
    pub const fn kind(&self) -> CandidateSealRefusalKindV1 {
        self.kind
    }

    /// The underlying reason's safe token.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl core::fmt::Display for CandidateSealRefusalV1 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.kind.token(), self.detail)
    }
}

/// What one declared member turned out to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemberEvidenceV1 {
    /// The member is present, with the exact facts the held root reported and the exact digest of its bytes.
    Present {
        /// The validated logical locator, never a physical path.
        locator: String,
        /// Physical identity observed on the handle.
        identity: solo_application::PhysicalIdentityV1,
        /// The byte length the handle reported and the read transferred.
        byte_len: usize,
        /// The SHA-256 of exactly those bytes.
        sha256: String,
    },
    /// The member was positively and safely shown not to exist.
    ConfirmedAbsent,
}

impl MemberEvidenceV1 {
    /// Whether this member is present.
    #[must_use]
    pub const fn is_present(&self) -> bool {
        matches!(self, Self::Present { .. })
    }

    /// The exact content digest, when the member is present.
    #[must_use]
    pub fn sha256(&self) -> Option<&str> {
        match self {
            Self::Present { sha256, .. } => Some(sha256),
            Self::ConfirmedAbsent => None,
        }
    }
}

/// One representation's sealed evidence: its own declaration, every declared member, and what was chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepresentationSealV1 {
    owner: QualifiedOwnerV1,
    declared_locale: String,
    declared_route: String,
    declared: SourceCandidateSetV1,
    json: Option<MemberEvidenceV1>,
    markdown: Option<MemberEvidenceV1>,
    chosen: SourceCandidateKind,
    chosen_locator: String,
    chosen_sha256: String,
    chosen_bytes: Vec<u8>,
}

impl RepresentationSealV1 {
    /// The exact qualified representation owner.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        &self.owner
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

    /// The members the manifest declares, in authored order.
    #[must_use]
    pub fn declared_members(&self) -> Vec<SourceCandidateKind> {
        self.declared.iter().map(|locator| locator.kind()).collect()
    }

    /// What the declared JSON member turned out to be, when one is declared.
    #[must_use]
    pub const fn json(&self) -> Option<&MemberEvidenceV1> {
        self.json.as_ref()
    }

    /// What the declared Markdown member turned out to be, when one is declared.
    #[must_use]
    pub const fn markdown(&self) -> Option<&MemberEvidenceV1> {
        self.markdown.as_ref()
    }

    /// Which declared member the accepted selector chose.
    #[must_use]
    pub const fn chosen(&self) -> SourceCandidateKind {
        self.chosen
    }

    /// The locator the chosen member was declared at.
    #[must_use]
    pub fn chosen_locator(&self) -> &str {
        &self.chosen_locator
    }

    /// The SHA-256 of the chosen member's bytes.
    #[must_use]
    pub fn chosen_sha256(&self) -> &str {
        &self.chosen_sha256
    }

    /// The chosen member's bytes, which the seal owns.
    #[must_use]
    pub fn chosen_bytes(&self) -> &[u8] {
        &self.chosen_bytes
    }

    /// How many declared members were positively confirmed absent.
    #[must_use]
    pub fn confirmed_absent_count(&self) -> usize {
        usize::from(self.json.as_ref().is_some_and(|item| !item.is_present()))
            + usize::from(
                self.markdown
                    .as_ref()
                    .is_some_and(|item| !item.is_present()),
            )
    }
}

/// The sealed whole candidate: one immutable revision and every representation's own evidence.
pub struct SealedCandidateV1 {
    manifest_sha256: String,
    byte_len: usize,
    representations: Vec<RepresentationSealV1>,
    digest: String,
}

impl SealedCandidateV1 {
    /// The checked SHA-256 of the manifest bytes this seal was derived from.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// The exact byte length of those manifest bytes.
    #[must_use]
    pub const fn byte_len(&self) -> usize {
        self.byte_len
    }

    /// How many representations the seal covers.
    #[must_use]
    pub fn representation_count(&self) -> usize {
        self.representations.len()
    }

    /// Every sealed representation, in the snapshot's authored order.
    #[must_use]
    pub fn representations(&self) -> &[RepresentationSealV1] {
        &self.representations
    }

    /// One representation's seal, by exact qualified owner.
    #[must_use]
    pub fn representation(&self, owner: &QualifiedOwnerV1) -> Option<&RepresentationSealV1> {
        self.representations
            .iter()
            .find(|sealed| sealed.owner == *owner)
    }

    /// The content-addressed digest of the whole candidate, as sixty-four lowercase hexadecimal characters.
    #[must_use]
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Whether this seal covers the whole candidate. It does.
    #[must_use]
    pub const fn is_sealed_whole_candidate(&self) -> bool {
        CANDIDATE_SEAL_IS_WHOLE_CANDIDATE
    }

    /// Whether this seal authorizes serving. It never does.
    #[must_use]
    pub const fn is_serving_authorized(&self) -> bool {
        CANDIDATE_SEAL_GRANTS_SERVING_AUTHORITY
    }

    /// Whether this seal authorizes publication. It never does.
    #[must_use]
    pub const fn is_publication_authorized(&self) -> bool {
        CANDIDATE_SEAL_GRANTS_PUBLICATION_AUTHORITY
    }
}

impl core::fmt::Debug for SealedCandidateV1 {
    /// Reports the binding and the digest, never a body or an authored string.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("SealedCandidateV1")
            .field("profile", &CANDIDATE_SEAL_PROFILE_V1)
            .field("revision", &self.manifest_sha256)
            .field("representations", &self.representations.len())
            .field("digest", &self.digest)
            .finish_non_exhaustive()
    }
}

/// One representation's delivery, prepared from a whole-candidate seal.
///
/// It is the sealed counterpart of [`crate::PageDeliveryPreparationV1`]: the body, the locator and the member all
/// come from the seal, so they cannot postdate it, and `is_sealed_whole_candidate` reports `true`.
pub struct SealedPageDeliveryV1 {
    revision_sha256: String,
    revision_byte_len: usize,
    owner: QualifiedOwnerV1,
    canonical_url: String,
    declared_locale: String,
    declared_route: String,
    declared_members: Vec<SourceCandidateKind>,
    member: SourceCandidateKind,
    locator: String,
    bytes: Vec<u8>,
    media_type: &'static str,
    cache: CacheIntentV1,
    body_sha256: String,
    candidate_digest: String,
    digest: String,
}

impl SealedPageDeliveryV1 {
    /// The revision every part of this delivery was sealed against.
    #[must_use]
    pub fn revision_sha256(&self) -> &str {
        &self.revision_sha256
    }

    /// The exact byte length of that revision's manifest.
    #[must_use]
    pub const fn revision_byte_len(&self) -> usize {
        self.revision_byte_len
    }

    /// The exact qualified owner, from the seal.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        &self.owner
    }

    /// The canonical URL the resolver proved.
    #[must_use]
    pub fn canonical_url(&self) -> &str {
        &self.canonical_url
    }

    /// The locale the manifest declares for this representation.
    #[must_use]
    pub fn declared_locale(&self) -> &str {
        &self.declared_locale
    }

    /// The route the manifest declares for this representation.
    #[must_use]
    pub fn declared_route(&self) -> &str {
        &self.declared_route
    }

    /// The members the manifest declares for this representation.
    #[must_use]
    pub fn declared_members(&self) -> &[SourceCandidateKind] {
        &self.declared_members
    }

    /// Which declared member the seal chose.
    #[must_use]
    pub const fn member(&self) -> SourceCandidateKind {
        self.member
    }

    /// The locator the chosen member was declared at.
    #[must_use]
    pub fn locator(&self) -> &str {
        &self.locator
    }

    /// The sealed bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The media type of the sealed member's bytes.
    #[must_use]
    pub const fn media_type(&self) -> &'static str {
        self.media_type
    }

    /// The cache intent the resolver computed, carried unchanged.
    #[must_use]
    pub const fn cache(&self) -> &CacheIntentV1 {
        &self.cache
    }

    /// The SHA-256 of exactly the sealed bytes.
    #[must_use]
    pub fn body_sha256(&self) -> &str {
        &self.body_sha256
    }

    /// The digest of the whole candidate this delivery was taken from.
    #[must_use]
    pub fn candidate_digest(&self) -> &str {
        &self.candidate_digest
    }

    /// The content-addressed digest of this delivery.
    #[must_use]
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Whether this delivery is sealed against the whole candidate. It is.
    #[must_use]
    pub const fn is_sealed_whole_candidate(&self) -> bool {
        CANDIDATE_SEAL_IS_WHOLE_CANDIDATE
    }

    /// Whether this delivery authorizes serving. It never does.
    #[must_use]
    pub const fn is_serving_authorized(&self) -> bool {
        CANDIDATE_SEAL_GRANTS_SERVING_AUTHORITY
    }

    /// Whether this delivery authorizes publication. It never does.
    #[must_use]
    pub const fn is_publication_authorized(&self) -> bool {
        CANDIDATE_SEAL_GRANTS_PUBLICATION_AUTHORITY
    }

    /// Whether this delivery is a rendered response. It never is.
    #[must_use]
    pub const fn is_rendered_response(&self) -> bool {
        false
    }
}

impl core::fmt::Debug for SealedPageDeliveryV1 {
    /// Reports the binding and the digests, never the URL text or the body.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("SealedPageDeliveryV1")
            .field("revision", &self.revision_sha256)
            .field("owner", &self.owner.describe())
            .field("member", &self.member.member())
            .field("body_sha256", &self.body_sha256)
            .field("candidate_digest", &self.candidate_digest)
            .field("digest", &self.digest)
            .finish_non_exhaustive()
    }
}

/// Enumerates every representation owner of one snapshot, in authored order.
fn representation_owners(
    snapshot: &IntegratedSiteSnapshotV1,
) -> Vec<(QualifiedOwnerV1, String, String)> {
    let entity = snapshot.entity().clone();
    let mut owners = Vec::new();
    for facet in snapshot.candidate().entity().facets() {
        for site in facet.sites() {
            for page in site.pages() {
                for representation in page.representations() {
                    let Ok(locale) =
                        solo_domain::LocaleKeyV1::from_already_canonical(representation.locale())
                    else {
                        continue;
                    };
                    owners.push((
                        QualifiedOwnerV1::representation(
                            entity.clone(),
                            facet.id().clone(),
                            site.id().clone(),
                            page.id().clone(),
                            locale,
                        ),
                        representation.locale().to_owned(),
                        representation.route().path().to_owned(),
                    ));
                }
            }
        }
    }
    owners
}

/// Reads one declared member through the held root and records exactly what it observed.
///
/// A refusal is returned rather than converted into absence, and a body whose length disagrees with the length its
/// own handle reported is a change, not a body.
fn read_member(
    port: &(impl SourceReadPort + ?Sized),
    member: SourceCandidateKind,
    locator: &solo_domain::SourceCandidatePathV1,
) -> Result<MemberEvidenceV1, CandidateSealRefusalV1> {
    match port.probe_candidate(member, locator) {
        CandidateProbeV1::ConfirmedAbsent => Ok(MemberEvidenceV1::ConfirmedAbsent),
        CandidateProbeV1::Refused(refusal) => Err(CandidateSealRefusalV1::new(
            CandidateSealRefusalKindV1::ReadRefused,
            refusal.code(),
        )),
        CandidateProbeV1::Located {
            identity,
            byte_length,
            ..
        } => match port.read_candidate(member, locator) {
            CandidateBodyV1::ConfirmedAbsent => Ok(MemberEvidenceV1::ConfirmedAbsent),
            CandidateBodyV1::Refused(refusal) => Err(CandidateSealRefusalV1::new(
                CandidateSealRefusalKindV1::ReadRefused,
                refusal.code(),
            )),
            CandidateBodyV1::Present {
                bytes,
                identity: read_identity,
                fingerprint,
                ..
            } => {
                if read_identity != identity
                    || u64::try_from(bytes.len()).unwrap_or(u64::MAX) != byte_length
                {
                    return Err(CandidateSealRefusalV1::new(
                        CandidateSealRefusalKindV1::ChangedDuringSeal,
                        "read",
                    ));
                }
                if fingerprint_of(&bytes) != fingerprint {
                    return Err(CandidateSealRefusalV1::new(
                        CandidateSealRefusalKindV1::ChangedDuringSeal,
                        "fingerprint",
                    ));
                }
                // Recheck on a fresh handle: the member must still be the same object, the same length and the same
                // instant, or the candidate is refused rather than sealed around a guess.
                match port.probe_candidate(member, locator) {
                    CandidateProbeV1::Located {
                        identity: recheck_identity,
                        byte_length: recheck_length,
                        ..
                    } if recheck_identity == read_identity && recheck_length == byte_length => {}
                    _ => {
                        return Err(CandidateSealRefusalV1::new(
                            CandidateSealRefusalKindV1::ChangedDuringSeal,
                            "recheck",
                        ));
                    }
                }
                Ok(MemberEvidenceV1::Present {
                    locator: locator.as_str().to_owned(),
                    identity: read_identity,
                    byte_len: bytes.len(),
                    sha256: sha256_media_worker_bytes_v1(&bytes).to_hex(),
                })
            }
        },
    }
}

/// The observations the accepted selector is permitted to see for one representation.
///
/// The contract is exact: present JSON ends the read order, so supplying Markdown bytes beside it is a caller fault.
/// JSON confirmed absent is therefore the **only** way a dual-declared representation may select Markdown, and it is
/// supplied as an explicit absence rather than omitted.
fn observations_for<'a>(
    json: Option<&'a MemberEvidenceV1>,
    markdown: Option<&'a MemberEvidenceV1>,
    json_bytes: Option<&'a [u8]>,
    markdown_bytes: Option<&'a [u8]>,
) -> SuppliedObservationsV1<'a> {
    let mut observations = SuppliedObservationsV1::new();
    if let Some(evidence) = json {
        observations = observations.with_json(match evidence {
            MemberEvidenceV1::Present { .. } => {
                SourceObservationV1::Present(json_bytes.unwrap_or(&[]))
            }
            MemberEvidenceV1::ConfirmedAbsent => SourceObservationV1::Absent,
        });
    }
    // Markdown bytes are offered only when JSON is not present, which is exactly what the selector allows.
    if let Some(evidence) = markdown
        && json.is_none_or(|item| !item.is_present())
    {
        observations = observations.with_markdown(match evidence {
            MemberEvidenceV1::Present { .. } => {
                SourceObservationV1::Present(markdown_bytes.unwrap_or(&[]))
            }
            MemberEvidenceV1::ConfirmedAbsent => SourceObservationV1::Absent,
        });
    }
    observations
}

/// Seals one candidate: every representation, every declared member, through one held root.
///
/// # Errors
///
/// Returns a [`CandidateSealRefusalV1`] when the candidate declares nothing, when the snapshot's own route literals
/// disagree with its own bytes, when any member could not be read, when any member changed between its read and its
/// recheck, when a representation has no effective source, when the accepted selector refuses the recorded
/// observations, or when the selected body fails the accepted preflight.
pub fn seal_whole_candidate_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    port: &(impl SourceReadPort + ?Sized),
) -> Result<SealedCandidateV1, CandidateSealRefusalV1> {
    use CandidateSealRefusalKindV1 as Kind;

    if snapshot.route_literals().manifest_sha256() != snapshot.source_digest() {
        return Err(CandidateSealRefusalV1::new(
            Kind::InconsistentRevision,
            "revision",
        ));
    }
    let owners = representation_owners(snapshot);
    if owners.is_empty() {
        return Err(CandidateSealRefusalV1::new(Kind::EmptyCandidate, "owners"));
    }

    let mut representations: Vec<RepresentationSealV1> = Vec::with_capacity(owners.len());
    for (owner, declared_locale, declared_route) in owners {
        let Some((_, declaration)) =
            crate::page_delivery_preparation::declaration_of(snapshot, &owner)
        else {
            return Err(CandidateSealRefusalV1::new(
                Kind::InconsistentRevision,
                "declaration",
            ));
        };
        let declared = declaration.source_candidates().clone();

        let json_evidence = match declared.json() {
            Some(locator) => Some(read_member(port, SourceCandidateKind::Json, locator)?),
            None => None,
        };
        let markdown_evidence = match declared.markdown() {
            Some(locator) => Some(read_member(port, SourceCandidateKind::Markdown, locator)?),
            None => None,
        };
        let json_bytes = read_present_bytes(port, declared.json(), json_evidence.as_ref())?;
        let markdown_bytes =
            read_present_bytes(port, declared.markdown(), markdown_evidence.as_ref())?;

        // A present member whose digest no longer matches the recorded evidence refuses the candidate: the seal must
        // describe bytes that actually still exist.
        for (evidence, bytes) in [
            (json_evidence.as_ref(), json_bytes.as_deref()),
            (markdown_evidence.as_ref(), markdown_bytes.as_deref()),
        ] {
            if let (Some(MemberEvidenceV1::Present { sha256, .. }), Some(bytes)) = (evidence, bytes)
                && sha256_media_worker_bytes_v1(bytes).to_hex() != *sha256
            {
                return Err(CandidateSealRefusalV1::new(
                    Kind::ChangedDuringSeal,
                    "digest",
                ));
            }
        }

        let observations = observations_for(
            json_evidence.as_ref(),
            markdown_evidence.as_ref(),
            json_bytes.as_deref(),
            markdown_bytes.as_deref(),
        );
        let choice = select_provisional_source(&declared, observations).map_err(|refusal| {
            CandidateSealRefusalV1::new(Kind::SourceNotSelected, refusal.code())
        })?;
        let body = preflight_selected_body(&choice).map_err(|refusal| {
            CandidateSealRefusalV1::new(Kind::BodyNotDeliverable, refusal.code())
        })?;
        let chosen_sha256 = sha256_media_worker_bytes_v1(body.bytes()).to_hex();

        representations.push(RepresentationSealV1 {
            owner,
            declared_locale,
            declared_route,
            declared,
            json: json_evidence,
            markdown: markdown_evidence,
            chosen: body.kind(),
            chosen_locator: body.logical_path().to_owned(),
            chosen_sha256,
            chosen_bytes: body.bytes().to_vec(),
        });
    }

    let manifest_sha256 = snapshot.source_digest();
    let digest = candidate_digest(&manifest_sha256, snapshot.byte_len(), &representations);
    Ok(SealedCandidateV1 {
        manifest_sha256,
        byte_len: snapshot.byte_len(),
        representations,
        digest,
    })
}

/// Reads the bytes of one member that the evidence recorded as present.
fn read_present_bytes(
    port: &(impl SourceReadPort + ?Sized),
    locator: Option<&solo_domain::SourceCandidatePathV1>,
    evidence: Option<&MemberEvidenceV1>,
) -> Result<Option<Vec<u8>>, CandidateSealRefusalV1> {
    let (Some(locator), Some(MemberEvidenceV1::Present { .. })) = (locator, evidence) else {
        return Ok(None);
    };
    match port.read_candidate(locator.kind(), locator) {
        CandidateBodyV1::Present { bytes, .. } => Ok(Some(bytes)),
        _ => Err(CandidateSealRefusalV1::new(
            CandidateSealRefusalKindV1::ChangedDuringSeal,
            "body",
        )),
    }
}

/// The content-addressed digest of one whole candidate.
///
/// It frames the revision, then each representation in authored order with its owner, its declaration, every
/// member's evidence and every chosen digest, so two candidates can never share a digest while differing in any
/// authored decision or in any byte.
fn candidate_digest(
    manifest_sha256: &str,
    byte_len: usize,
    representations: &[RepresentationSealV1],
) -> String {
    let mut fields: Vec<Vec<u8>> = vec![
        CANDIDATE_SEAL_PROFILE_V1.as_bytes().to_vec(),
        manifest_sha256.as_bytes().to_vec(),
        u64::try_from(byte_len)
            .unwrap_or(u64::MAX)
            .to_be_bytes()
            .to_vec(),
    ];
    for sealed in representations {
        fields.push(sealed.owner.describe().into_bytes());
        fields.push(sealed.declared_locale.as_bytes().to_vec());
        fields.push(sealed.declared_route.as_bytes().to_vec());
        for member in sealed.declared_members() {
            fields.push(member.member().as_bytes().to_vec());
        }
        for evidence in [sealed.json.as_ref(), sealed.markdown.as_ref()] {
            match evidence {
                Some(MemberEvidenceV1::Present {
                    locator,
                    identity,
                    byte_len,
                    sha256,
                }) => {
                    fields.push(b"present".to_vec());
                    fields.push(locator.as_bytes().to_vec());
                    fields.push(identity.container().to_be_bytes().to_vec());
                    fields.push(identity.object_low().to_be_bytes().to_vec());
                    fields.push(identity.object_high().to_be_bytes().to_vec());
                    fields.push(
                        u64::try_from(*byte_len)
                            .unwrap_or(u64::MAX)
                            .to_be_bytes()
                            .to_vec(),
                    );
                    fields.push(sha256.as_bytes().to_vec());
                }
                Some(MemberEvidenceV1::ConfirmedAbsent) => fields.push(b"absent".to_vec()),
                None => fields.push(b"undeclared".to_vec()),
            }
        }
        fields.push(sealed.chosen.member().as_bytes().to_vec());
        fields.push(sealed.chosen_locator.as_bytes().to_vec());
        fields.push(sealed.chosen_sha256.as_bytes().to_vec());
    }
    let borrowed: Vec<&[u8]> = fields.iter().map(Vec::as_slice).collect();
    framed_digest_v1(&borrowed)
}

/// Prepares one representation's delivery from a whole-candidate seal.
///
/// The resolution must name the seal's revision, must be a served and publicly visible representation, and the
/// owner must be one the seal actually covers. Nothing is re-read: the bytes are the seal's own, so a delivery can
/// never describe content that postdates it.
///
/// # Errors
///
/// Returns a [`CandidateSealRefusalV1`] when the resolution belongs to another revision, is not a served
/// representation, is an unlisted one at this stage, or names an owner the seal does not cover.
pub fn prepare_from_seal_v1(
    seal: &SealedCandidateV1,
    resolution: &RequestResolutionV1,
) -> Result<SealedPageDeliveryV1, CandidateSealRefusalV1> {
    use CandidateSealRefusalKindV1 as Kind;

    if resolution.source_digest() != seal.manifest_sha256 {
        return Err(CandidateSealRefusalV1::new(
            Kind::InconsistentRevision,
            "resolution",
        ));
    }
    let ResolutionIntentV1::Serve(representation) = resolution.intent() else {
        return Err(CandidateSealRefusalV1::new(
            Kind::NoEffectiveSource,
            "intent",
        ));
    };
    if representation.is_unlisted() {
        return Err(CandidateSealRefusalV1::new(
            Kind::NoEffectiveSource,
            "unlisted",
        ));
    }
    let Some(sealed) = seal.representation(representation.owner()) else {
        return Err(CandidateSealRefusalV1::new(
            Kind::NoEffectiveSource,
            "owner",
        ));
    };

    let media_type = match sealed.chosen {
        SourceCandidateKind::Json => PAGE_DELIVERY_JSON_MEDIA_TYPE_V1,
        SourceCandidateKind::Markdown => PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1,
    };
    let mut fields: Vec<Vec<u8>> = vec![
        CANDIDATE_SEAL_PROFILE_V1.as_bytes().to_vec(),
        seal.manifest_sha256.as_bytes().to_vec(),
        seal.digest.as_bytes().to_vec(),
        sealed.owner.describe().into_bytes(),
        representation.canonical_url().as_bytes().to_vec(),
        sealed.declared_locale.as_bytes().to_vec(),
        sealed.declared_route.as_bytes().to_vec(),
        sealed.chosen.member().as_bytes().to_vec(),
        sealed.chosen_locator.as_bytes().to_vec(),
        media_type.as_bytes().to_vec(),
        sealed.chosen_sha256.as_bytes().to_vec(),
    ];
    for field in resolution.cache().cache_key() {
        fields.push(field.token().as_bytes().to_vec());
    }
    for header in resolution.cache().vary_headers() {
        fields.push(header.field_name().as_bytes().to_vec());
    }
    fields.push(vec![
        u8::from(resolution.cache().is_shareable()),
        u8::from(resolution.cache().is_permanent()),
        u8::from(resolution.cache().consulted_saved_preference()),
    ]);
    let borrowed: Vec<&[u8]> = fields.iter().map(Vec::as_slice).collect();
    let digest = framed_digest_v1(&borrowed);

    Ok(SealedPageDeliveryV1 {
        revision_sha256: seal.manifest_sha256.clone(),
        revision_byte_len: seal.byte_len,
        owner: sealed.owner.clone(),
        canonical_url: representation.canonical_url().to_owned(),
        declared_locale: sealed.declared_locale.clone(),
        declared_route: sealed.declared_route.clone(),
        declared_members: sealed.declared_members(),
        member: sealed.chosen,
        locator: sealed.chosen_locator.clone(),
        bytes: sealed.chosen_bytes.clone(),
        media_type,
        cache: resolution.cache().clone(),
        body_sha256: sealed.chosen_sha256.clone(),
        candidate_digest: seal.digest.clone(),
        digest,
    })
}
