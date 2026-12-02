//! One immutable 2.0.0 manifest source, and the address, ownership, visibility and route-literal
//! facts derived from **that same source**.
//!
//! This module is the join between the concurrent Site addressing boundary and the accepted
//! visibility and Unicode route-literal preflights. It exists because those preflights must never be
//! fed a graph, ledger or claim set that came from somewhere else: a [`SiteManifestSourceV2`] owns
//! the exact supplied bytes, their checked SHA-256 and the one candidate parsed from them, and the
//! only way to obtain an [`IntegratedSiteSnapshotV1`] is [`SiteManifestSourceV2::integrate`]. There
//! is no public constructor that accepts an index, a ledger, a page set or a digest from a caller,
//! so "separately supplied unrelated indexes" is not merely refused — it is unrepresentable.
//!
//! # Revision identity is the source digest, not the Entity identifier
//!
//! Two revisions of one Entity are two different sources and must never be mixed. Every derived part
//! therefore carries the digest of the bytes it came from, the integration checks them against the
//! source before returning, and [`IntegratedSiteSnapshotV1::ensure_same_source`] refuses a digest
//! that belongs to another revision. Nothing here compares Entity identifiers to decide identity.
//!
//! # Preserved behaviour
//!
//! The 1.0.0 path is untouched: [`crate::parse_manifest_visibility_snapshot_v1`],
//! [`crate::build_manifest_route_visibility_policy_v1`],
//! [`crate::validate_manifest_unicode_route_literals_v1`] and the explicit
//! [`crate::migrate_v1_single_site_address_v1`] transition keep their signatures, their results and
//! their tests. This module reuses their **bodies** through one shape-neutral facts view, so a 2.0.0
//! source is validated by the same graph, ledger, policy and Unicode algorithms rather than by a
//! second implementation.
//!
//! # No serving authority
//!
//! The result is inert. It produces no route ledger, no canonical URL, no redirect, no HTTP response
//! and no publication decision, and every authority claim on it is a constant `false`.

use std::collections::BTreeMap;
use std::fmt;

use solo_application::{MediaWorkerDigestV1, sha256_media_worker_bytes_v1};
use solo_domain::{
    EntityIdV1, PageIdV1, QualifiedOwnerV1, RepresentationVisibilityLedgerV1,
    RepresentationVisibilityV1,
};

use crate::manifest_route_visibility_policy::ManifestRoutePolicyRefusalKindV1;
use crate::manifest_site_addressing::{
    SiteAddressRefusalKindV1, SiteBaseAddressV1, ValidatedSiteAddressIndexV1,
    validate_manifest_site_addresses_v1,
};
use crate::manifest_unicode_route_literals::{
    RouteLiteralRefusalKindV1, ValidatedManifestRouteLiteralsV1,
    validate_route_literals_from_manifest_facts_v1,
};
use crate::manifest_visibility_bridge::{
    ManifestSourceFactsV1, ManifestVisibilityBridgeRefusalKindV1, build_visibility_parts_v1,
};
use crate::publication_manifest::{
    ManifestErrorKind, ParsedManifestV2, SiteBindingOwnerV2, parse_manifest_v2_bytes,
};

/// The integration profile this module enforces, as a stable token.
pub const SITE_SNAPSHOT_PROFILE_V1: &str = "one-source-address-visibility-route-literals";

/// Why one 2.0.0 source or one integrated view was refused.
///
/// Every variant wraps an **existing** closed refusal family, so a caller can always tell which
/// preflight refused and no new diagnostic vocabulary is invented for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteSnapshotRefusalKindV1 {
    /// The strict parser refused the bytes.
    Manifest(ManifestErrorKind),
    /// The address authority refused a binding.
    Address(SiteAddressRefusalKindV1),
    /// The accepted ownership or visibility conversion refused the tree.
    Visibility(ManifestVisibilityBridgeRefusalKindV1),
    /// The R22 policy builder refused the tree.
    RoutePolicy(ManifestRoutePolicyRefusalKindV1),
    /// The N134 route-literal preflight refused the tree.
    RouteLiteral(RouteLiteralRefusalKindV1),
    /// A binding's `landing` Page has no public representation, so it could never be selected.
    LandingNotEligible,
    /// Two derived parts, or two views, came from different source revisions of the same Entity.
    MixedSnapshot,
}

impl SiteSnapshotRefusalKindV1 {
    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Manifest(kind) => kind.detail(),
            Self::Address(kind) => kind.token(),
            Self::Visibility(kind) => kind.detail(),
            Self::RoutePolicy(kind) => kind.detail(),
            Self::RouteLiteral(kind) => kind.detail(),
            Self::LandingNotEligible => "landing-not-eligible",
            Self::MixedSnapshot => "mixed-snapshot",
        }
    }
}

/// One closed refusal: the family, the exact cause and the safe structural location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteSnapshotRefusalV1 {
    kind: SiteSnapshotRefusalKindV1,
    location: String,
}

impl SiteSnapshotRefusalV1 {
    fn at(kind: SiteSnapshotRefusalKindV1, location: impl Into<String>) -> Self {
        Self {
            kind,
            location: location.into(),
        }
    }

    /// The refusal family and exact cause.
    #[must_use]
    pub const fn kind(&self) -> SiteSnapshotRefusalKindV1 {
        self.kind
    }

    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(&self) -> &'static str {
        self.kind.token()
    }

    /// The safe structural location, built only from fixed key words, validated identifiers and
    /// decimal indices — never from an authored value.
    #[must_use]
    pub fn location(&self) -> &str {
        &self.location
    }
}

impl fmt::Display for SiteSnapshotRefusalV1 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.kind.token())?;
        formatter.write_str(" at ")?;
        formatter.write_str(&self.location)
    }
}

/// One immutable 2.0.0 source: the exact supplied bytes' digest, and the one candidate parsed from
/// them.
///
/// It is the only entry point to the 2.0.0 preflights. The candidate is never rebuilt, replaced or
/// re-parsed, so every fact derived from this value comes from these bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct SiteManifestSourceV2 {
    digest: MediaWorkerDigestV1,
    byte_len: usize,
    parsed: ParsedManifestV2,
}

impl SiteManifestSourceV2 {
    /// Adopts already-supplied bytes as the one immutable source of this revision.
    ///
    /// The bytes are hashed **and** parsed once. A parse failure yields no source at all, so a
    /// caller can never hold a digest for bytes that were refused.
    ///
    /// # Errors
    ///
    /// Returns [`SiteSnapshotRefusalV1`] wrapping the strict parser's exact refusal kind.
    pub fn adopt(supplied_manifest_bytes: &[u8]) -> Result<Self, SiteSnapshotRefusalV1> {
        let parsed = parse_manifest_v2_bytes(supplied_manifest_bytes).map_err(|error| {
            SiteSnapshotRefusalV1::at(
                SiteSnapshotRefusalKindV1::Manifest(error.kind()),
                error.location(),
            )
        })?;
        Ok(Self {
            digest: sha256_media_worker_bytes_v1(supplied_manifest_bytes),
            byte_len: supplied_manifest_bytes.len(),
            parsed,
        })
    }

    /// The checked SHA-256 of the exact supplied bytes: this revision's identity.
    #[must_use]
    pub fn source_digest(&self) -> String {
        self.digest.to_hex()
    }

    /// The exact byte length of the supplied source.
    #[must_use]
    pub const fn byte_len(&self) -> usize {
        self.byte_len
    }

    /// The one candidate parsed from those bytes.
    #[must_use]
    pub const fn candidate(&self) -> &ParsedManifestV2 {
        &self.parsed
    }
}

/// One Site inside an integrated snapshot: its own address, its own entry preference and its own
/// share of the parsed tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegratedSiteV1 {
    owner: SiteBindingOwnerV2,
    canonical: SiteBaseAddressV1,
    alias_count: usize,
    landing: Option<PageIdV1>,
    page_count: usize,
    representation_count: usize,
    route_literal_count: usize,
}

impl IntegratedSiteV1 {
    /// The qualified Site this view describes.
    #[must_use]
    pub const fn owner(&self) -> &SiteBindingOwnerV2 {
        &self.owner
    }

    /// This Site's canonical base, prefix applied exactly once.
    #[must_use]
    pub const fn canonical(&self) -> &SiteBaseAddressV1 {
        &self.canonical
    }

    /// How many migration aliases this Site declares.
    #[must_use]
    pub const fn alias_count(&self) -> usize {
        self.alias_count
    }

    /// This Site's own entry preference, if it authored one.
    #[must_use]
    pub fn landing(&self) -> Option<&PageIdV1> {
        self.landing.as_ref()
    }

    /// How many Pages this Site declares.
    #[must_use]
    pub const fn page_count(&self) -> usize {
        self.page_count
    }

    /// How many representations this Site declares.
    #[must_use]
    pub const fn representation_count(&self) -> usize {
        self.representation_count
    }

    /// How many validated route literals belong to this Site.
    ///
    /// Ownership is the qualified Site, so an identically spelled route in a sibling Site is counted
    /// here only if it is authored here.
    #[must_use]
    pub const fn route_literal_count(&self) -> usize {
        self.route_literal_count
    }
}

/// The complete inert view of **one** 2.0.0 source revision.
///
/// It exists only through [`SiteManifestSourceV2::integrate`], so its address index, ledger and route
/// literals can never be assembled from unrelated sources. It has no public constructor, no setter
/// and no interior mutability, and every authority claim is a constant `false`.
#[derive(Debug, Clone, PartialEq)]
pub struct IntegratedSiteSnapshotV1 {
    digest: MediaWorkerDigestV1,
    byte_len: usize,
    entity: EntityIdV1,
    candidate: ParsedManifestV2,
    addresses: ValidatedSiteAddressIndexV1,
    ledger: RepresentationVisibilityLedgerV1,
    route_literals: ValidatedManifestRouteLiteralsV1,
    sites: Vec<IntegratedSiteV1>,
}

impl IntegratedSiteSnapshotV1 {
    /// The checked SHA-256 of the exact source revision this view was derived from.
    #[must_use]
    pub fn source_digest(&self) -> String {
        self.digest.to_hex()
    }

    /// The exact byte length of that source.
    #[must_use]
    pub const fn byte_len(&self) -> usize {
        self.byte_len
    }

    /// The one Entity this revision declares.
    #[must_use]
    pub const fn entity(&self) -> &EntityIdV1 {
        &self.entity
    }

    /// The validated address index derived from this source.
    #[must_use]
    pub const fn addresses(&self) -> &ValidatedSiteAddressIndexV1 {
        &self.addresses
    }

    /// The R20 visibility ledger derived from this source's own tree.
    #[must_use]
    pub const fn ledger(&self) -> &RepresentationVisibilityLedgerV1 {
        &self.ledger
    }

    /// The validated route literals derived from this source by the accepted N134 algorithm.
    #[must_use]
    pub const fn route_literals(&self) -> &ValidatedManifestRouteLiteralsV1 {
        &self.route_literals
    }

    /// The per-Site views, in authored binding order.
    #[must_use]
    pub fn sites(&self) -> &[IntegratedSiteV1] {
        &self.sites
    }

    /// The one candidate parsed from this revision's own bytes.
    ///
    /// It is exposed so a derived boundary can read a declared fact the typed views do not reduce — a Site's
    /// `defaultLocale`, its declared request-preference table, or a Page's missing-translation policy — from
    /// **these** bytes. The candidate is never rebuilt or replaced, so a reader cannot obtain a tree that
    /// belongs to another revision.
    #[must_use]
    pub const fn candidate(&self) -> &ParsedManifestV2 {
        &self.candidate
    }

    /// The view of one qualified Site, if it is bound.
    #[must_use]
    pub fn site(&self, owner: &SiteBindingOwnerV2) -> Option<&IntegratedSiteV1> {
        self.sites.iter().find(|site| site.owner() == owner)
    }

    /// Refuses a digest that belongs to another source revision.
    ///
    /// This is the only identity comparison that decides whether two derived results may be combined:
    /// two revisions of one Entity have different digests and never match.
    ///
    /// # Errors
    ///
    /// Returns [`SiteSnapshotRefusalKindV1::MixedSnapshot`] for any digest other than this one.
    pub fn ensure_same_source(&self, other_digest: &str) -> Result<(), SiteSnapshotRefusalV1> {
        if other_digest == self.source_digest() {
            Ok(())
        } else {
            Err(SiteSnapshotRefusalV1::at(
                SiteSnapshotRefusalKindV1::MixedSnapshot,
                "manifest",
            ))
        }
    }

    /// Whether anything here authorizes publication. Always `false`.
    #[must_use]
    pub const fn is_publication_authorized(&self) -> bool {
        false
    }

    /// Whether anything here is a route ledger. Always `false`.
    #[must_use]
    pub const fn is_route_ledger(&self) -> bool {
        false
    }

    /// Whether anything here serves a request. Always `false`.
    #[must_use]
    pub const fn serves_requests(&self) -> bool {
        false
    }

    /// Whether anything here produces a canonical URL. Always `false`.
    #[must_use]
    pub const fn produces_canonical_url(&self) -> bool {
        false
    }

    /// Whether anything here is a release. Always `false`.
    #[must_use]
    pub const fn is_release(&self) -> bool {
        false
    }

    /// Whether anything here is a deployment. Always `false`.
    #[must_use]
    pub const fn is_deployment(&self) -> bool {
        false
    }
}

impl SiteManifestSourceV2 {
    /// Derives the address, ownership, visibility and route-literal facts of **this** source.
    ///
    /// Every step reads this value's own candidate, and the resulting view records the digest of
    /// these exact bytes. Each derived part is checked against that digest before the view is
    /// returned, so a mis-wired derivation is refused rather than published as fact.
    ///
    /// # Errors
    ///
    /// Returns [`SiteSnapshotRefusalV1`] for the first refusal of the address authority, the
    /// ownership/visibility conversion, the R22 policy or the N134 route-literal preflight, and for a
    /// binding whose `landing` Page could never be publicly selected.
    pub fn integrate(&self) -> Result<IntegratedSiteSnapshotV1, SiteSnapshotRefusalV1> {
        use SiteSnapshotRefusalKindV1 as Kind;

        let candidate = &self.parsed;
        let digest = self.digest.to_hex();

        // Ownership and visibility, from this candidate's own tree, through the accepted builders.
        let (_graph, ledger) = build_visibility_parts_v1(
            candidate.entity(),
            candidate.page_count(),
            candidate.representation_count(),
        )
        .map_err(|refusal| {
            SiteSnapshotRefusalV1::at(Kind::Visibility(refusal.kind()), refusal.location())
        })?;

        // The concurrent address bindings of that same tree.
        let addresses = validate_manifest_site_addresses_v1(candidate).map_err(|refusal| {
            SiteSnapshotRefusalV1::at(Kind::Address(refusal.kind()), refusal.location())
        })?;

        // One facts view, so the accepted R22 policy and N134 route-literal bodies run unchanged on a
        // 2.0.0 source. A 2.0.0 manifest has no root landing: every Site carries its own, and those
        // are recorded by the address index above rather than invented here.
        let facts = ManifestSourceFactsV1 {
            entity: candidate.entity(),
            ledger: &ledger,
            page_count: candidate.page_count(),
            representation_count: candidate.representation_count(),
            source_digest: digest.clone(),
            global_landing: None,
        };

        let route_literals =
            validate_route_literals_from_manifest_facts_v1(&facts).map_err(|refusal| {
                let kind = match refusal.kind() {
                    RouteLiteralRefusalKindV1::Policy(policy) => Kind::RoutePolicy(policy),
                    other => Kind::RouteLiteral(other),
                };
                SiteSnapshotRefusalV1::at(kind, refusal.location())
            })?;

        // Revision binding: every derived part must name the bytes it came from.
        if route_literals.manifest_sha256() != digest {
            return Err(SiteSnapshotRefusalV1::at(Kind::MixedSnapshot, "manifest"));
        }

        // A landing is an entry preference that only ever selects a public representation, so a Page
        // with none is refused instead of becoming a silent not-found entry. The test is the fully
        // qualified owner — Facet **and** Site **and** Page — because the same Site and Page
        // identifiers may be declared under several Facets, where a sibling's public representation
        // says nothing about this one.
        for binding in candidate.site_bindings() {
            let Some(landing) = binding.landing() else {
                continue;
            };
            let eligible = ledger.entries().iter().any(|entry| {
                let owner = entry.owner();
                owner.facet_id() == Some(binding.facet())
                    && owner.site_id() == Some(binding.site())
                    && owner.page_id() == Some(landing)
                    && entry.effective() == RepresentationVisibilityV1::Public
            });
            if !eligible {
                return Err(SiteSnapshotRefusalV1::at(
                    Kind::LandingNotEligible,
                    format!("{}.landing", binding.owner().location()),
                ));
            }
        }

        let sites = build_integrated_sites(candidate, &addresses, &route_literals);

        Ok(IntegratedSiteSnapshotV1 {
            digest: self.digest,
            byte_len: self.byte_len,
            entity: candidate.entity().id().clone(),
            candidate: candidate.clone(),
            addresses,
            ledger,
            route_literals,
            sites,
        })
    }
}

/// The fully qualified Site key: the Facet **and** the Site, never the Site identifier alone.
///
/// The same Site identifier may be declared under several Facets, so a key of the Site identifier
/// alone silently merges two different Sites — which is exactly how a wholly unlisted landing could
/// pass on a sibling Facet's public representation and how two Sites could share one literal count.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct QualifiedSiteKeyV1 {
    facet: String,
    site: String,
}

impl QualifiedSiteKeyV1 {
    /// The key of one bound Site.
    fn of_binding(owner: &SiteBindingOwnerV2) -> Self {
        Self {
            facet: owner.facet().as_str().to_owned(),
            site: owner.site().as_str().to_owned(),
        }
    }

    /// The key of one ledger or literal owner, which is fully qualified by construction.
    fn of_owner(owner: &QualifiedOwnerV1) -> Option<Self> {
        Some(Self {
            facet: owner.facet_id()?.as_str().to_owned(),
            site: owner.site_id()?.as_str().to_owned(),
        })
    }
}

/// Builds the per-Site views, attributing every page, representation and route literal to the Site
/// that owns it through its fully qualified owner.
fn build_integrated_sites(
    candidate: &ParsedManifestV2,
    addresses: &ValidatedSiteAddressIndexV1,
    route_literals: &ValidatedManifestRouteLiteralsV1,
) -> Vec<IntegratedSiteV1> {
    let mut literals_by_site: BTreeMap<QualifiedSiteKeyV1, usize> = BTreeMap::new();
    for literal in route_literals.literals() {
        if let Some(key) = QualifiedSiteKeyV1::of_owner(literal.owner()) {
            *literals_by_site.entry(key).or_default() += 1;
        }
    }

    let mut sites: Vec<IntegratedSiteV1> = Vec::new();
    for binding in addresses.bindings() {
        let owner = binding.owner();
        let key = QualifiedSiteKeyV1::of_binding(owner);
        let (page_count, representation_count) = tree_counts(candidate, owner);
        sites.push(IntegratedSiteV1 {
            owner: owner.clone(),
            canonical: binding.canonical().clone(),
            alias_count: binding.aliases().len(),
            landing: binding.landing().cloned(),
            page_count,
            representation_count,
            route_literal_count: literals_by_site.get(&key).copied().unwrap_or(0),
        });
    }
    sites
}

/// How many Pages and representations one qualified Site declares.
///
/// A Site identifier may repeat under different Facets, so the match is the **pair**, never the Site
/// identifier alone.
fn tree_counts(candidate: &ParsedManifestV2, owner: &SiteBindingOwnerV2) -> (usize, usize) {
    let mut pages = 0_usize;
    let mut representations = 0_usize;
    for facet in candidate.entity().facets() {
        if facet.id() != owner.facet() {
            continue;
        }
        for site in facet.sites() {
            if site.id() != owner.site() {
                continue;
            }
            pages += site.pages().len();
            for page in site.pages() {
                representations += page.representations().len();
            }
        }
    }
    (pages, representations)
}
