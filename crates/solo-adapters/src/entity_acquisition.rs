//! The whole-Entity source acquisition: one bounded transaction, two settle passes, retained bytes.
//!
//! A candidate is not a set of independent reads. It is the state one held root was observed in, twice, over
//! **every** source the manifest declares, with the two observations compared before anything is consumed. This
//! module is that transaction: it acquires the whole declared source set through the caller's held capability,
//! refuses the candidate when the two passes disagree, keeps the bytes it checked, and then serves the seal from
//! those bytes so no representation is ever re-acquired.
//!
//! The two products are deliberately separate. [`EntityAcquisitionV1::source_identity`] is **portable**: the same
//! content observed through any root produces the same identity. [`EntityAcquisitionV1::root`] is **physical**: it
//! names the one root this observation was made through, and it is not part of the portable identity.

use std::collections::BTreeMap;

use solo_application::sha256_media_worker_bytes_v1;
use solo_application::{CandidateBodyV1, CandidateProbeV1, PhysicalIdentityV1, SourceReadPort};

use crate::IntegratedSiteSnapshotV1;
use solo_domain::{SourceCandidateKind, SourceCandidatePathV1};

/// The number of independent passes one acquisition makes over the declared source set.
pub const ENTITY_ACQUISITION_PASSES_V1: u32 = 2;

/// Whether one acquisition retains the bytes it checked.
pub const ENTITY_ACQUISITION_RETAINS_CHECKED_BYTES_V1: bool = true;

/// Whether one acquisition is an atomic snapshot of the whole candidate. It is not: it is a two-pass observation.
pub const ENTITY_ACQUISITION_IS_ATOMIC_SNAPSHOT_V1: bool = false;

/// Whether holding an acquisition grants serving or publication authority. It does not.
pub const ENTITY_ACQUISITION_GRANTS_AUTHORITY_V1: bool = false;

/// One declared member, as both passes observed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcquiredMemberV1 {
    kind: SourceCandidateKind,
    path: String,
    present: bool,
    byte_length: u64,
    sha256: String,
    links: u64,
    changed_nanos: (i64, i64),
    fingerprint: u64,
    identity: Option<PhysicalIdentityV1>,
}

impl AcquiredMemberV1 {
    /// Which declared member this is.
    #[must_use]
    pub const fn kind(&self) -> SourceCandidateKind {
        self.kind
    }

    /// The validated portable locator, never a physical path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Whether the member was positively present in both passes.
    #[must_use]
    pub const fn present(&self) -> bool {
        self.present
    }

    /// The exact byte length, zero for a member that is absent.
    #[must_use]
    pub const fn byte_length(&self) -> u64 {
        self.byte_length
    }

    /// The SHA-256 of exactly the bytes this acquisition retained.
    #[must_use]
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// The physical identity the member's own handle reported (internal evidence).
    #[must_use]
    pub const fn identity(&self) -> Option<PhysicalIdentityV1> {
        self.identity
    }

    /// The portable canonical line this member contributes to the source identity.
    fn canonical_line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\n",
            member_token(self.kind),
            self.path,
            if self.present { "present" } else { "absent" },
            self.byte_length,
            self.sha256
        )
    }
}

/// Why one whole-Entity acquisition could not complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcquisitionRefusalV1 {
    kind: &'static str,
    detail: String,
}

impl AcquisitionRefusalV1 {
    pub(crate) fn new(kind: &'static str, detail: impl Into<String>) -> Self {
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

    /// The safe underlying detail.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl core::fmt::Display for AcquisitionRefusalV1 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.kind, self.detail)
    }
}

fn member_token(kind: SourceCandidateKind) -> &'static str {
    match kind {
        SourceCandidateKind::Json => "json",
        SourceCandidateKind::Markdown => "markdown",
    }
}

/// One authored graphic obligation, as the accepted staged inspection observed it.
///
/// The bytes behind this record are the bytes the inspection just vouched for and the bytes the package stages,
/// so a candidate's graphic evidence is not a second read that happens to agree with the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcquiredAssetV1 {
    namespace: &'static str,
    reference: String,
    role: &'static str,
    slot: Option<String>,
    declaring_owner: Option<String>,
    local_index: Option<usize>,
    exposure: &'static str,
    logical_path: String,
    byte_length: u64,
    sha256: String,
}

impl AcquiredAssetV1 {
    /// Records one inspected obligation's exact source evidence.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        namespace: &'static str,
        reference: &str,
        role: &'static str,
        slot: Option<String>,
        declaring_owner: Option<String>,
        local_index: Option<usize>,
        exposure: &'static str,
        logical_path: &str,
        byte_length: u64,
        sha256: &str,
    ) -> Self {
        Self {
            namespace,
            reference: reference.to_owned(),
            role,
            slot,
            declaring_owner,
            local_index,
            exposure,
            logical_path: logical_path.to_owned(),
            byte_length,
            sha256: sha256.to_owned(),
        }
    }

    /// The namespace the bytes were read from.
    #[must_use]
    pub const fn namespace(&self) -> &'static str {
        self.namespace
    }

    /// The exact authored reference.
    #[must_use]
    pub fn reference(&self) -> &str {
        &self.reference
    }

    /// The role the obligation was authored under.
    #[must_use]
    pub const fn role(&self) -> &'static str {
        self.role
    }

    /// The authored slot, when the obligation named one.
    #[must_use]
    pub fn slot(&self) -> Option<&str> {
        self.slot.as_deref()
    }

    /// The qualified owner that declared this obligation, as a structured coordinate.
    ///
    /// It is built from the owner's own typed identifiers (`entity`, `facet`, `site`, `page`), never from a debug
    /// rendering, so two owners that declare one identical source at the same local position stay distinct here.
    #[must_use]
    pub fn declaring_owner(&self) -> Option<&str> {
        self.declaring_owner.as_deref()
    }

    /// The authored position of this obligation inside its declaring owner's own list.
    ///
    /// It is the coordinate that keeps two obligations of different owners, or of the same owner at different
    /// positions, distinct even when they name one identical source.
    #[must_use]
    pub const fn local_index(&self) -> Option<usize> {
        self.local_index
    }

    /// The authored exposure, including the non-public ones.
    #[must_use]
    pub const fn exposure(&self) -> &'static str {
        self.exposure
    }

    /// The confined logical path the bytes came from.
    #[must_use]
    pub fn logical_path(&self) -> &str {
        &self.logical_path
    }

    /// The exact source byte length.
    #[must_use]
    pub const fn byte_length(&self) -> u64 {
        self.byte_length
    }

    /// The SHA-256 of exactly those source bytes.
    #[must_use]
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// The portable canonical line this obligation contributes to the source identity.
    fn canonical_line(&self) -> String {
        format!(
            "asset\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}
",
            self.declaring_owner.as_deref().unwrap_or("-"),
            self.namespace,
            self.reference,
            self.role,
            self.slot.as_deref().unwrap_or("-"),
            self.local_index
                .map(|index| index.to_string())
                .unwrap_or_else(|| "-".to_owned()),
            self.exposure,
            self.byte_length,
            self.sha256
        )
    }
}
/// The one whole-Entity acquisition of one candidate revision.
///
/// It holds the checked bytes and the two-pass evidence for every declared member, and it is itself the port the
/// seal reads through. Holding one proves what one root reported twice; it proves nothing about publication.
#[derive(Debug, Clone)]
pub struct EntityAcquisitionV1 {
    manifest_sha256: String,
    root: Option<PhysicalIdentityV1>,
    passes: u32,
    members: Vec<AcquiredMemberV1>,
    retained: BTreeMap<String, Vec<u8>>,
    canonical_prefix: String,
    assets: Vec<AcquiredAssetV1>,
    source_identity: String,
}

impl EntityAcquisitionV1 {
    /// The exact SHA-256 of the manifest these members were declared by.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// The physical identity of the one root every member was observed through.
    #[must_use]
    pub const fn root(&self) -> Option<PhysicalIdentityV1> {
        self.root
    }

    /// How many independent passes this acquisition made.
    #[must_use]
    pub const fn passes(&self) -> u32 {
        self.passes
    }

    /// Every declared member, ordered by locator then member kind.
    #[must_use]
    pub fn members(&self) -> &[AcquiredMemberV1] {
        &self.members
    }

    /// How many declared members were acquired.
    #[must_use]
    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    /// The portable content identity of the observed source set.
    ///
    /// It covers the manifest and every declared member's presence, length and digest. It is the same for the same
    /// content through any root, and it says nothing about where that content physically lives.
    #[must_use]
    pub fn source_identity(&self) -> &str {
        &self.source_identity
    }

    /// The retained bytes of one checked content identity, when this acquisition kept them.
    #[must_use]
    pub fn retained_bytes(&self, sha256: &str) -> Option<&[u8]> {
        self.retained.get(sha256).map(Vec::as_slice)
    }

    /// How many distinct content identities this acquisition retains.
    #[must_use]
    pub fn retained_count(&self) -> usize {
        self.retained.len()
    }

    /// The exact total retained byte count.
    #[must_use]
    pub fn retained_total_bytes(&self) -> u64 {
        self.retained
            .values()
            .map(|bytes| u64::try_from(bytes.len()).unwrap_or(u64::MAX))
            .sum()
    }

    /// Every authored graphic obligation this candidate was observed to have, in plan order.
    ///
    /// It covers the whole plan, including obligations no Page selects and obligations an `internal` exposure
    /// hides, because a candidate is the state of all of them and not of the subset one render happens to use.
    #[must_use]
    pub fn assets(&self) -> &[AcquiredAssetV1] {
        &self.assets
    }

    /// How many authored graphic obligations were observed.
    #[must_use]
    pub fn asset_count(&self) -> usize {
        self.assets.len()
    }

    /// The exact total source byte count across those obligations.
    #[must_use]
    pub fn asset_source_bytes(&self) -> u64 {
        self.assets.iter().map(|asset| asset.byte_length).sum()
    }

    /// Folds the observed graphic obligations into this acquisition, recomputing the portable source identity.
    ///
    /// The assets are observed by the accepted staged inspection, over the same held capability and the same
    /// in-flight bytes the package stages, so this is one acquisition of one candidate rather than two that agree.
    #[must_use]
    pub fn bind_assets(mut self, assets: Vec<AcquiredAssetV1>) -> Self {
        let mut canonical = self.canonical_prefix.clone();
        for asset in &assets {
            canonical.push_str(&asset.canonical_line());
        }
        self.source_identity = sha256_media_worker_bytes_v1(canonical.as_bytes()).to_hex();
        self.assets = assets;
        self
    }
    /// The checked body of one declared member, straight from the retained bytes.
    ///
    /// This is what makes a validated representation cheap: the candidate answers from what it already observed, so
    /// no Page, and no representation, re-acquires the whole candidate.
    #[must_use]
    pub fn body_of(
        &self,
        member: SourceCandidateKind,
        locator: &SourceCandidatePathV1,
    ) -> Option<&[u8]> {
        let acquired = self
            .members
            .iter()
            .find(|acquired| acquired.kind == member && acquired.path == locator.as_str())?;
        if !acquired.present {
            return None;
        }
        self.retained_bytes(&acquired.sha256)
    }
}

impl SourceReadPort for EntityAcquisitionV1 {
    /// Answers from the recorded evidence, never from the root: a member that was already observed twice is not
    /// asked for a third time.
    fn probe_candidate(
        &self,
        member: SourceCandidateKind,
        locator: &SourceCandidatePathV1,
    ) -> CandidateProbeV1 {
        let Some(acquired) = self
            .members
            .iter()
            .find(|acquired| acquired.kind == member && acquired.path == locator.as_str())
        else {
            return CandidateProbeV1::ConfirmedAbsent;
        };
        if !acquired.present {
            return CandidateProbeV1::ConfirmedAbsent;
        }
        match acquired.identity {
            Some(identity) => CandidateProbeV1::Located {
                identity,
                byte_length: acquired.byte_length,
                links: acquired.links,
                changed_nanos: acquired.changed_nanos,
            },
            None => CandidateProbeV1::ConfirmedAbsent,
        }
    }

    fn read_candidate(
        &self,
        member: SourceCandidateKind,
        locator: &SourceCandidatePathV1,
    ) -> CandidateBodyV1 {
        let Some(acquired) = self
            .members
            .iter()
            .find(|acquired| acquired.kind == member && acquired.path == locator.as_str())
        else {
            return CandidateBodyV1::ConfirmedAbsent;
        };
        if !acquired.present {
            return CandidateBodyV1::ConfirmedAbsent;
        }
        let Some(identity) = acquired.identity else {
            return CandidateBodyV1::ConfirmedAbsent;
        };
        match self.retained.get(&acquired.sha256) {
            Some(bytes) => CandidateBodyV1::Present {
                bytes: bytes.clone(),
                identity,
                links: acquired.links,
                changed_nanos: acquired.changed_nanos,
                fingerprint: acquired.fingerprint,
            },
            None => CandidateBodyV1::ConfirmedAbsent,
        }
    }

    fn root_evidence(&self) -> Option<PhysicalIdentityV1> {
        self.root
    }
}

/// One complete observation of **every declared body member**, with the exact bytes it retained.
///
/// It is a single pass over the manifest's own declared set: nothing is compared, nothing is settled and no source is
/// inspected. It exists so a caller can order the complete observation of every half before any half is observed a
/// second time.
#[derive(Debug)]
pub struct WholeEntityObservationV1 {
    manifest_sha256: String,
    root: Option<PhysicalIdentityV1>,
    members: Vec<AcquiredMemberV1>,
    retained: BTreeMap<String, Vec<u8>>,
}

impl WholeEntityObservationV1 {
    /// How many declared members this pass observed.
    #[must_use]
    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// Whether the manifest declared no member at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// Every observation, in declared order.
    #[must_use]
    pub fn members(&self) -> &[AcquiredMemberV1] {
        &self.members
    }
}

/// Observes every declared source member of one candidate **once**, through one held capability.
///
/// # Errors
///
/// `read-refused` when the capability refuses a member, `empty-candidate` when nothing is declared, or
/// `inconsistent-revision` when the snapshot contradicts its own manifest digest.
pub fn observe_whole_entity_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    port: &(impl SourceReadPort + ?Sized),
) -> Result<WholeEntityObservationV1, AcquisitionRefusalV1> {
    if snapshot.route_literals().manifest_sha256() != snapshot.source_digest() {
        return Err(AcquisitionRefusalV1::new(
            "inconsistent-revision",
            "revision",
        ));
    }
    let mut declared = crate::candidate_seal::declared_source_members(snapshot);
    declared.sort_by(|left, right| {
        (left.1.as_str(), member_token(left.0)).cmp(&(right.1.as_str(), member_token(right.0)))
    });
    if declared.is_empty() {
        return Err(AcquisitionRefusalV1::new("empty-candidate", "members"));
    }
    let mut members: Vec<AcquiredMemberV1> = Vec::with_capacity(declared.len());
    let mut retained: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (member, locator) in &declared {
        let (acquired, bytes) = observe_member(port, *member, locator)?;
        if let Some(bytes) = bytes {
            retained.insert(acquired.sha256.clone(), bytes);
        }
        members.push(acquired);
    }
    Ok(WholeEntityObservationV1 {
        manifest_sha256: snapshot.source_digest().to_owned(),
        root: port.root_evidence(),
        members,
        retained,
    })
}

/// Requires two complete observations of the same declared set to agree on **every** field, then settles them.
///
/// The bytes retained by the **first** pass are the bytes the candidate keeps: the second pass exists only to prove the
/// source did not move, so nothing is transferred into retention twice.
///
/// # Errors
///
/// `changed` when the two passes disagree about the member set or about any member's presence, identity, length, link
/// count, timestamps, fingerprint or digest.
pub fn settle_whole_entity_v1(
    first: WholeEntityObservationV1,
    second: &WholeEntityObservationV1,
) -> Result<EntityAcquisitionV1, AcquisitionRefusalV1> {
    // The two passes must agree about the revision they observed and the root they came through, not only about the
    // members: a substitute observation of another revision or another root is a different candidate.
    if first.manifest_sha256 != second.manifest_sha256 {
        return Err(AcquisitionRefusalV1::new("changed", "revision"));
    }
    if first.root != second.root {
        return Err(AcquisitionRefusalV1::new("changed", "root"));
    }
    if first.root.is_none() {
        return Err(AcquisitionRefusalV1::new("root-unavailable", "root"));
    }
    if first.members.len() != second.members.len() {
        return Err(AcquisitionRefusalV1::new("changed", "member-set"));
    }
    for (before, after) in first.members.iter().zip(second.members.iter()) {
        if before != after {
            return Err(AcquisitionRefusalV1::new("changed", after.path()));
        }
    }
    let mut canonical_prefix = String::from("solo.entity.source.v1\n");
    canonical_prefix.push_str(&first.manifest_sha256);
    canonical_prefix.push('\n');
    for member in &first.members {
        canonical_prefix.push_str(&member.canonical_line());
    }
    let source_identity = sha256_media_worker_bytes_v1(canonical_prefix.as_bytes()).to_hex();
    Ok(EntityAcquisitionV1 {
        manifest_sha256: first.manifest_sha256,
        root: first.root,
        passes: ENTITY_ACQUISITION_PASSES_V1,
        members: first.members,
        retained: first.retained,
        canonical_prefix,
        assets: Vec::new(),
        source_identity,
    })
}

/// Acquires **every declared source member** of one candidate through one held capability, twice.
///
/// It is the settle of two complete observations of the declared set, and it is what every non-unified caller keeps
/// using; the union coordinator calls the two stages directly so it can order both halves' first observations before
/// either half's second.
///
/// # Errors
///
/// Every refusal the two stages can return, unchanged.
pub fn acquire_whole_entity_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    port: &(impl SourceReadPort + ?Sized),
) -> Result<EntityAcquisitionV1, AcquisitionRefusalV1> {
    let first = observe_whole_entity_v1(snapshot, port)?;
    let second = observe_whole_entity_v1(snapshot, port)?;
    settle_whole_entity_v1(first, &second)
}

/// Observes one member's own handle and, when it is present, the digest of the bytes behind it.
fn observe_member(
    port: &(impl SourceReadPort + ?Sized),
    member: SourceCandidateKind,
    locator: &SourceCandidatePathV1,
) -> Result<(AcquiredMemberV1, Option<Vec<u8>>), AcquisitionRefusalV1> {
    let (identity, byte_length, links, changed_nanos) = match port.probe_candidate(member, locator)
    {
        CandidateProbeV1::Located {
            identity,
            byte_length,
            links,
            changed_nanos,
        } => (identity, byte_length, links, changed_nanos),
        CandidateProbeV1::ConfirmedAbsent => {
            return Ok((
                AcquiredMemberV1 {
                    kind: member,
                    path: locator.as_str().to_owned(),
                    present: false,
                    byte_length: 0,
                    sha256: String::new(),
                    links: 0,
                    changed_nanos: (0, 0),
                    fingerprint: 0,
                    identity: None,
                },
                None,
            ));
        }
        CandidateProbeV1::Refused(refusal) => {
            return Err(AcquisitionRefusalV1::new("read-refused", refusal.code()));
        }
    };
    match port.read_candidate(member, locator) {
        CandidateBodyV1::Present {
            bytes,
            identity: read_identity,
            links: read_links,
            changed_nanos: read_changed,
            fingerprint,
        } => {
            if read_identity != identity || read_links != links || read_changed != changed_nanos {
                return Err(AcquisitionRefusalV1::new("changed", locator.as_str()));
            }
            if u64::try_from(bytes.len()).unwrap_or(u64::MAX) != byte_length {
                return Err(AcquisitionRefusalV1::new("changed", locator.as_str()));
            }
            let sha256 = sha256_media_worker_bytes_v1(&bytes).to_hex();
            Ok((
                AcquiredMemberV1 {
                    kind: member,
                    path: locator.as_str().to_owned(),
                    present: true,
                    byte_length,
                    sha256: sha256.clone(),
                    links: read_links,
                    changed_nanos: read_changed,
                    fingerprint,
                    identity: Some(identity),
                },
                // The exact bytes this observation already transferred, kept for retention so the
                // candidate never reopens a source it just read.
                Some(bytes),
            ))
        }
        CandidateBodyV1::ConfirmedAbsent => {
            Err(AcquisitionRefusalV1::new("changed", "read-absent"))
        }
        CandidateBodyV1::Refused(refusal) => {
            Err(AcquisitionRefusalV1::new("read-refused", refusal.code()))
        }
    }
}
