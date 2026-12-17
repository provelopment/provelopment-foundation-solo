//! `SOLO-WO-118 R24` — the complete, fail-closed manifest-bound route-claim ledger.
//!
//! This is the publication-engine boundary the accepted N134 literal preflight and N135 integrated
//! snapshot were built for: one deterministic set of **every** claim the manifest makes on the public
//! address space, checked for collisions across the whole candidate at once.
//!
//! # What it derives
//!
//! From one [`IntegratedSiteSnapshotV1`] — never from separately supplied indexes — it derives every
//! claim in §6.2J.6:
//!
//! * each canonical localized route, with the bound Site prefix applied **exactly once**;
//! * each public alias route, on the owning representation's canonical origin;
//! * each locale-less Page `entryPaths` claim;
//! * each configured base entry (the Site's canonical root region);
//! * each base alias (its own origin and prefix region).
//!
//! Each claim carries its normalized origin, its final path segments, its exact NFC key, its full-fold
//! key and its canonical public-insensitive spelling. Keys come from the one pinned Unicode 18 profile
//! (`pinned_fold_key_v1`), never from a second table, and the prefix is never re-applied: the literal
//! preflight already refused a path that repeats its own locale segment.
//!
//! # Collision rules (§6.2J.5, §6.2J.6)
//!
//! Only claims on the **same normalized origin** can collide; different origins may reuse any path.
//! On one origin:
//!
//! * two route claims collide when their final paths are equal and, for a caseless pair, when their
//!   full-fold keys are equal. An **insensitive** claim overlaps every case variant, a **sensitive**
//!   claim overlaps only its own exact spelling — unless an insensitive claim is present — and a
//!   public claim overlaps an unlisted one **caselessly**, because a request must resolve to one of
//!   them. Two distinct sensitive public paths differing only in case therefore coexist, and so do two
//!   distinct unlisted paths differing only in exact case, exactly as the charter permits.
//! * a claim may not be equal to, or nested inside, another **Site's** base region: that region is
//!   that Site's address space. A Site's own routes are of course inside its own region.
//! * no claim's first final segment may be a reserved product namespace, so a locale-less entry can
//!   never occupy `content/`, `platform/` or `contracts/`.
//!
//! There is no first-match priority, no longest-prefix rule and no order dependence: any conflict
//! refuses the **whole** candidate. Claims are kept in a deterministic structural order so the same
//! authored set refuses the same way whatever order its arrays happened to use.
//!
//! # This is not serving
//!
//! No request is matched, no locale negotiated, no URL produced, no redirect chosen, nothing is
//! written, activated, published or deployed. The ledger reports `false` for publication, public route,
//! HTTP, derived-output, release and deployment authority, always.
//!
//! # Known limits
//!
//! Base-alias regions are recorded and checked, but the accepted address index already refuses every
//! equal, ancestor and descendant prefix on one origin, so a route claim cannot reach a foreign base
//! region through a manifest the index accepts. The check is therefore defence in depth, and this
//! module says so rather than claiming it is load-bearing. UTS #39 confusable diagnosis, request
//! matching, locale negotiation, canonical-URL generation and HTTP delivery remain separate work.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use solo_domain::{EntityIdV1, QualifiedOwnerV1};

use crate::manifest_route_bidi::bidi_skeleton_v1;
use crate::manifest_route_confusables::internal_skeleton_v1;
use crate::manifest_route_visibility_policy::RouteComparisonIntentV1;
use crate::manifest_site_addressing::{
    RESERVED_PREFIX_NAMESPACES_V1, SiteBaseAddressV1, path_is_reachable_v1,
};
use crate::manifest_site_snapshot::IntegratedSiteSnapshotV1;
use crate::manifest_unicode_route_literals::{
    RouteLiteralKindV1, ValidatedRouteLiteralV1, pinned_fold_key_v1,
};

/// The complete-ledger profile this module enforces, as a stable token.
pub const ROUTE_LEDGER_PROFILE_V1: &str = "unicode18-complete-route-claim-ledger";

/// One claim's closed kind in the public address space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RouteClaimKindV1 {
    /// A canonical localized representation route.
    CanonicalRoute,
    /// One public alias route of a representation.
    PublicAliasRoute,
    /// One locale-less Page `entryPaths` claim.
    PageEntry,
    /// The configured base entry of one Site.
    BaseRoot,
    /// One declared base alias of one Site.
    BaseAliasRoot,
}

impl RouteClaimKindV1 {
    /// The stable diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::CanonicalRoute => "canonical-route",
            Self::PublicAliasRoute => "public-alias-route",
            Self::PageEntry => "page-entry",
            Self::BaseRoot => "base-root",
            Self::BaseAliasRoot => "base-alias-root",
        }
    }

    /// Whether this claim is one of the two base **regions** rather than a route.
    #[must_use]
    pub const fn is_base_region(self) -> bool {
        matches!(self, Self::BaseRoot | Self::BaseAliasRoot)
    }

    /// The kind a validated N134 literal maps onto.
    #[must_use]
    const fn of_literal(kind: RouteLiteralKindV1) -> Self {
        match kind {
            RouteLiteralKindV1::Canonical => Self::CanonicalRoute,
            RouteLiteralKindV1::Alias => Self::PublicAliasRoute,
            RouteLiteralKindV1::PageEntry => Self::PageEntry,
        }
    }
}
/// How one ledger claim is compared.
///
/// This is the ledger's own closed class, derived from the accepted R22 intent plus the two base
/// regions, so a base region is never described as a "public insensitive route".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RouteClaimIntentV1 {
    /// Public and case-insensitive: every case variant is the same claim.
    PublicInsensitive,
    /// Public and case-sensitive: only this exact spelling, but any insensitive sibling still wins.
    PublicSensitive,
    /// Effectively unlisted: exact spelling only, never discoverable, never aliased.
    ExactUnlisted,
    /// A base root or base alias region: an exact normalized ASCII origin and prefix.
    ExactBase,
}

impl RouteClaimIntentV1 {
    /// The stable diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::PublicInsensitive => "public-insensitive",
            Self::PublicSensitive => "public-sensitive",
            Self::ExactUnlisted => "exact-unlisted",
            Self::ExactBase => "exact-base",
        }
    }

    /// Whether this claim is reachable only by its exact authored spelling.
    #[must_use]
    pub const fn is_exact_only(self) -> bool {
        matches!(
            self,
            Self::PublicSensitive | Self::ExactUnlisted | Self::ExactBase
        )
    }

    /// Whether this claim is an unlisted one.
    #[must_use]
    pub const fn is_unlisted(self) -> bool {
        matches!(self, Self::ExactUnlisted)
    }

    /// Whether this claim is a base region.
    #[must_use]
    pub const fn is_base(self) -> bool {
        matches!(self, Self::ExactBase)
    }

    /// Whether this claim is a public one.
    #[must_use]
    pub const fn is_public(self) -> bool {
        matches!(self, Self::PublicInsensitive | Self::PublicSensitive)
    }
}

/// One normalized path with its **locale segment** normalized independently of the Page-token case policy.
///
/// The locale segment is the segment that *is* the representation's own locale: the first in-base segment of
/// a localized route whose spelling equals that locale under BCP47's ASCII case-insensitive full-tag
/// comparison. Its comparison form is **ASCII lowercase**, which is the whole of BCP47 case normalization —
/// no Unicode lowercasing is applied, because a locale tag is ASCII by definition, and no language-prefix,
/// variant or region inference is performed.
///
/// This is deliberately *not* the Page-token rule. A sensitive Page token keeps its case exactly; a locale
/// segment does not have a case at all, so `/EN-001/terms` and `/en-001/terms` name the same route while
/// `/en-001/Terms` and `/en-001/terms` do not. A locale-less entry path and a base prefix have no locale
/// segment, so nothing about them is normalized here.
#[must_use]
pub fn locale_normalised_path(segments: &[String], locale_index: Option<usize>) -> String {
    let Some(index) = locale_index.filter(|index| *index < segments.len()) else {
        return join_segments(segments);
    };
    let mut normalised = segments.to_vec();
    normalised[index] = normalised[index].to_ascii_lowercase();
    join_segments(&normalised)
}

/// One claim the manifest makes on the public address space.
///
/// A claim is a **record**, not a route: it is not registered anywhere, not matched, not redirected
/// and not served. It carries the normalized origin it belongs to, its final path with the bound
/// prefix applied exactly once, and the three pinned keys the charter needs.
#[derive(Clone, PartialEq, Eq)]
pub struct RouteClaimV1 {
    kind: RouteClaimKindV1,
    intent: RouteClaimIntentV1,
    owner: QualifiedOwnerV1,
    base: SiteBaseAddressV1,
    origin: String,
    segments: Vec<String>,
    exact_path: String,
    fold_path: String,
    canonical_path: Option<String>,
    locale_index: Option<usize>,
    location: String,
}

impl RouteClaimV1 {
    /// The closed kind of claim.
    #[must_use]
    pub const fn kind(&self) -> RouteClaimKindV1 {
        self.kind
    }

    /// How this claim is compared.
    #[must_use]
    pub const fn intent(&self) -> RouteClaimIntentV1 {
        self.intent
    }

    /// The exact qualified owner: representation, Page or Site, never a guessed one.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        &self.owner
    }

    /// The normalized origin this claim was bound to.
    #[must_use]
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// The validated typed base this claim was bound to: scheme, canonical host, effective port and prefix.
    ///
    /// This is the addressing the manifest validator accepted. A consumer asks the base for its scheme and authority
    /// instead of parsing `origin` again, so there is one addressing implementation and not a second one downstream.
    #[must_use]
    pub const fn base(&self) -> &SiteBaseAddressV1 {
        &self.base
    }

    /// The final path segments, prefix applied exactly once. Empty for an origin-root base region.
    #[must_use]
    pub fn segments(&self) -> &[String] {
        &self.segments
    }

    /// The final path with the prefix applied once, `""` for an origin-root base region.
    #[must_use]
    pub fn exact_path(&self) -> &str {
        &self.exact_path
    }

    /// The full-fold comparison key of the final path.
    #[must_use]
    pub fn fold_path(&self) -> &str {
        &self.fold_path
    }

    /// The public-insensitive canonical spelling of the final path, when that intent applies.
    #[must_use]
    pub fn canonical_path(&self) -> Option<&str> {
        self.canonical_path.as_deref()
    }

    /// The index of this claim's **locale segment** in its final segments, when it has one.
    ///
    /// It is `Some` only for a localized route whose first in-base segment is the representation's own
    /// locale. A locale-less entry path and a base region never have one, so nothing about them is
    /// normalized as a locale.
    #[must_use]
    pub const fn locale_segment_index(&self) -> Option<usize> {
        self.locale_index
    }

    /// The final path with its locale segment in its BCP47 comparison form, when it has one.
    ///
    /// The ledger and the resolver compare this same string, so two claims that differ only in the ASCII case
    /// of a locale segment are one reachable path here and one matched claim there.
    #[must_use]
    pub fn locale_normalised_path(&self) -> String {
        locale_normalised_path(&self.segments, self.locale_index)
    }

    /// The safe structural location this claim was authored at. Indices and identifiers only.
    #[must_use]
    pub fn location(&self) -> &str {
        &self.location
    }
}

impl fmt::Debug for RouteClaimV1 {
    /// Redacts the path text so an accidental log cannot leak authored material.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RouteClaimV1")
            .field("kind", &self.kind.token())
            .field("intent", &self.intent.token())
            .field("owner", &self.owner.describe())
            .field("location", &self.location)
            .finish_non_exhaustive()
    }
}

/// The complete, nonpublishing route-claim ledger for one accepted manifest revision.
///
/// It exists only through [`build_route_claim_ledger_v1`], so a caller can never assemble a ledger from
/// its own claims, its own indexes or a second parsing of the same manifest. It owns the exact source
/// digest every claim was derived from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteClaimLedgerV1 {
    manifest_sha256: String,
    entity: EntityIdV1,
    claims: Vec<RouteClaimV1>,
    confusable_warnings: Vec<RouteConfusableDiagnosticV1>,
}

impl RouteClaimLedgerV1 {
    /// The exact SHA-256 of the source revision every claim came from.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// The one Entity this ledger describes.
    #[must_use]
    pub const fn entity(&self) -> &EntityIdV1 {
        &self.entity
    }

    /// Every claim, in deterministic structural order rather than authored order.
    #[must_use]
    pub fn claims(&self) -> &[RouteClaimV1] {
        &self.claims
    }

    /// How many claims the ledger holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.claims.len()
    }

    /// Whether the ledger holds no claim at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.claims.is_empty()
    }

    /// How many claims belong to one bound Site. A Site is fully qualified: Facet **and** Site.
    #[must_use]
    pub fn claim_count_for(&self, facet: &str, site: &str) -> usize {
        self.claims
            .iter()
            .filter(|claim| {
                claim
                    .owner
                    .facet_id()
                    .is_some_and(|id| id.as_str() == facet)
                    && claim.owner.site_id().is_some_and(|id| id.as_str() == site)
            })
            .count()
    }

    /// The profile this ledger enforced.
    #[must_use]
    pub const fn profile(&self) -> &'static str {
        ROUTE_LEDGER_PROFILE_V1
    }

    /// The lookalike findings this ledger carries: distinct public claims on one origin that share one
    /// pinned UTS #39 skeleton without sharing an exact or folded path.
    ///
    /// A warning is a **diagnostic**, never a decision: both claims stay claimed, no path changes, no
    /// ownership changes and no redirect is introduced. Only a cross-visibility pair is refused, and it
    /// is refused before a ledger exists at all.
    #[must_use]
    pub fn confusable_warnings(&self) -> &[RouteConfusableDiagnosticV1] {
        &self.confusable_warnings
    }

    /// This ledger grants no publication authority. Always `false`.
    #[must_use]
    pub const fn grants_publication_authority(&self) -> bool {
        false
    }

    /// This ledger grants no public route authority. Always `false`.
    #[must_use]
    pub const fn grants_public_route_authority(&self) -> bool {
        false
    }

    /// This ledger serves no HTTP response. Always `false`.
    #[must_use]
    pub const fn serves_http(&self) -> bool {
        false
    }

    /// This ledger publishes no derived output. Always `false`.
    #[must_use]
    pub const fn publishes_derived_output(&self) -> bool {
        false
    }

    /// This ledger authorizes no release. Always `false`.
    #[must_use]
    pub const fn grants_release_authority(&self) -> bool {
        false
    }

    /// This ledger authorizes no deployment. Always `false`.
    #[must_use]
    pub const fn grants_deployment_authority(&self) -> bool {
        false
    }
}

/// One lookalike finding: two distinct public claims on one origin that share one pinned UTS #39
/// skeleton.
///
/// The record carries the skeleton — which is by definition identical to both claims' shapes — plus the
/// two qualified owner descriptions and the two **structural** locations. It never carries authored path
/// text, so a warning cannot become an unlisted-route disclosure even if it is logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteConfusableDiagnosticV1 {
    skeleton: String,
    requires_visual_reordering: bool,
    owner: String,
    conflicting_owner: String,
    location: String,
    conflicting_location: String,
}

impl RouteConfusableDiagnosticV1 {
    /// The pinned UTS #39 `internalSkeleton` the two claims share. A shape, never a route key.
    #[must_use]
    pub fn skeleton(&self) -> &str {
        &self.skeleton
    }

    /// Whether this finding exists only because of visual reordering.
    ///
    /// `true` means the two spellings have *different* `internalSkeleton`s, so the pinned mapping alone
    /// does not equate them: only rules L2, L3 or L4 of UAX #9 — reordering, mark placement, mirroring —
    /// make them one shape. It is the difference between "these characters map to the same prototypes"
    /// and "these characters are laid out the same way", and a reviewer needs it to judge a warning.
    #[must_use]
    pub const fn requires_visual_reordering(&self) -> bool {
        self.requires_visual_reordering
    }

    /// The first lookalike claim's qualified structural description.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The second lookalike claim's qualified structural description.
    #[must_use]
    pub fn conflicting_owner(&self) -> &str {
        &self.conflicting_owner
    }

    /// The first claim's structural location.
    #[must_use]
    pub fn location(&self) -> &str {
        &self.location
    }

    /// The second claim's structural location.
    #[must_use]
    pub fn conflicting_location(&self) -> &str {
        &self.conflicting_location
    }
}

impl fmt::Display for RouteConfusableDiagnosticV1 {
    /// Reports the shape and the two structural locations, never the authored paths.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "confusable-public-lookalike at {} and {}",
            self.location, self.conflicting_location
        )
    }
}

/// Refuses dangerous lookalike ambiguity, or returns the warnings a ledger may carry.
///
/// The policy is deliberately narrow and asymmetric, and it is unchanged from the accepted revision.
/// What changed is the *evidence* it is applied to: the comparison now uses the full standard
/// `skeleton(X) = bidiSkeleton(LTR, X)`, rules L2, L3 and L4 included, and it runs over every spelling
/// the ledger uses for identity rather than only the authored one.
///
/// * **Reserved namespace impersonation is refused.** A publicly reachable claim whose first final
///   segment shares the pinned skeleton of a reserved product name looks like a product endpoint even
///   when its exact and folded spellings do not, so it is refused rather than warned about. The fold key
///   is one of the spellings tested, which is what catches a Cyrillic capital `C` in `/Content`: the
///   authored spelling looks like `/Content`, and the spelling the router compares looks like `/content`.
/// * **Cross-visibility lookalikes are refused.** A public claim and an unlisted claim whose compared
///   spellings share one skeleton but no exact or folded path make the unlisted route reachable by
///   typing the public one. That is discovery of unlisted content, so it refuses the whole candidate.
/// * **Same-class public lookalikes warn.** Two public claims that merely look alike are kept exactly as
///   authored: they are distinct routes, both stay claimed, and the finding is recorded. Refusing them
///   would blanket-reject legitimate multilingual routes, which this profile does not do.
/// * **Two unlisted lookalikes are silent.** They are reachable only by exact spelling, neither is
///   publicly discoverable, and recording them could only spread unlisted material.
///
/// Exact and folded equality are not lookalike findings at all: the accepted collision matrix has
/// already decided those, including the sensitive/unlisted pairs that coexist on the same fold key.
/// A skeleton is never a key: it decides only whether this pass refuses or records.
fn check_confusables(
    claims: &[RouteClaimV1],
) -> Result<Vec<RouteConfusableDiagnosticV1>, RouteLedgerRefusalV1> {
    use RouteLedgerRefusalKindV1 as Kind;

    for claim in claims.iter().filter(|claim| !claim.intent.is_unlisted()) {
        let Some(first) = claim.segments.first() else {
            continue;
        };
        // Both spellings this claim is reachable by: the authored one and the insensitive one the
        // router compares. A lookalike in either spelling is an impersonation.
        for spelling in [first.clone(), pinned_fold_key_v1(first)] {
            let skeleton = bidi_skeleton_v1(&spelling);
            if RESERVED_PREFIX_NAMESPACES_V1
                .iter()
                .any(|reserved| bidi_skeleton_v1(reserved) == skeleton)
            {
                return Err(RouteLedgerRefusalV1::at(
                    Kind::ConfusableAmbiguity,
                    claim.location(),
                ));
            }
        }
    }

    let mut buckets: BTreeMap<(&str, String), Vec<(usize, usize)>> = BTreeMap::new();
    for (index, claim) in claims.iter().enumerate() {
        for (slot, spelling) in comparison_spellings(claim).iter().enumerate() {
            buckets
                .entry((claim.origin.as_str(), bidi_skeleton_v1(spelling)))
                .or_default()
                .push((index, slot));
        }
    }

    let mut decided: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut warnings: Vec<RouteConfusableDiagnosticV1> = Vec::new();
    for ((_origin, skeleton), bucket) in &buckets {
        for (position, (left_index, left_slot)) in bucket.iter().enumerate() {
            for (right_index, right_slot) in bucket.iter().skip(position + 1) {
                if left_index == right_index {
                    continue;
                }
                let pair = if left_index < right_index {
                    (*left_index, *right_index)
                } else {
                    (*right_index, *left_index)
                };
                if !decided.insert(pair) {
                    continue;
                }
                let (left, right) = (&claims[pair.0], &claims[pair.1]);
                if left.exact_path == right.exact_path || left.fold_path == right.fold_path {
                    continue;
                }
                let left_unlisted = left.intent.is_unlisted();
                let right_unlisted = right.intent.is_unlisted();
                if left_unlisted && right_unlisted {
                    continue;
                }
                if left_unlisted != right_unlisted {
                    return Err(RouteLedgerRefusalV1::between(
                        Kind::ConfusableAmbiguity,
                        left.owner(),
                        right.owner(),
                        right.location(),
                    ));
                }
                let left_spelling = comparison_spellings(left)[*left_slot];
                let right_spelling = comparison_spellings(right)[*right_slot];
                warnings.push(RouteConfusableDiagnosticV1 {
                    skeleton: skeleton.clone(),
                    requires_visual_reordering: internal_skeleton_v1(left_spelling)
                        != internal_skeleton_v1(right_spelling),
                    owner: left.owner().describe(),
                    conflicting_owner: right.owner().describe(),
                    location: left.location().to_owned(),
                    conflicting_location: right.location().to_owned(),
                });
            }
        }
    }

    Ok(warnings)
}

/// Every spelling the ledger compares for one claim, as a **bounded diagnostic policy**.
///
/// The bound is deliberate, and it is not the same thing as "every spelling the router reaches". A claim
/// contributes:
///
/// * its **exact path**, always, because that is the authored identity;
/// * its **canonical path** and its **fold path**, but only when the router compares the claim
///   insensitively. An insensitive claim *is* reachable by any spelling that folds to its fold key, so the
///   fold key is itself a reachable spelling and a lookalike in it is a real lookalike. A case-sensitive
///   claim (`PublicSensitive`, `ExactUnlisted`, `ExactBase`) is reachable by its exact spelling alone, so
///   inventing a lowercased or folded form for it would report — and, on a cross-visibility pair, *refuse* —
///   a lookalike between two routes no user can confuse.
///
/// The two insensitive forms are not interchangeable, which is why both are present:
///
/// * the **canonical** form is the root-lowercase spelling, which is what a canonical URL uses. Root
///   lowercasing maps a capital sigma to the ordinary `σ`, and leaves an ordinary `ς` where the input
///   already had one;
/// * the **fold** form is NFC → full default case folding → NFC, which maps a **final sigma to the ordinary
///   sigma** and expands `ß` to `ss`. So `/strasse` genuinely reaches an insensitive `/STRAßE`: they have
///   one fold key, and the matcher compares fold keys. A diagnostic that looked only at the authored and
///   canonical spellings would miss a lookalike of `/strasse`.
///
/// What is still **not** enumerated: the other case variants of those three forms (`/STRASSE`, `/StrAsSe`),
/// any spelling outside them, and the visual consequences of arbitrary bidi or combining material. This is a
/// bounded policy that catches every spelled-out identity of a claim, not an exhaustive search of the
/// reachable case space.
fn comparison_spellings(claim: &RouteClaimV1) -> Vec<&str> {
    let mut spellings = vec![claim.exact_path.as_str()];
    if claim.intent.is_exact_only() {
        return spellings;
    }
    if let Some(canonical) = claim.canonical_path.as_deref()
        && canonical != claim.exact_path
    {
        spellings.push(canonical);
    }
    if claim.fold_path != claim.exact_path
        && Some(claim.fold_path.as_str()) != claim.canonical_path.as_deref()
    {
        spellings.push(claim.fold_path.as_str());
    }
    spellings
}

impl From<RouteComparisonIntentV1> for RouteClaimIntentV1 {
    fn from(intent: RouteComparisonIntentV1) -> Self {
        match intent {
            RouteComparisonIntentV1::PublicInsensitive => Self::PublicInsensitive,
            RouteComparisonIntentV1::PublicSensitive => Self::PublicSensitive,
            RouteComparisonIntentV1::ExactUnlisted => Self::ExactUnlisted,
        }
    }
}

/// Why one route-claim ledger refused the candidate.
///
/// The set is closed and every variant refuses the **whole** candidate: no partial ledger, no repaired
/// path, no first-match winner and no alternate manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteLedgerRefusalKindV1 {
    /// The derived parts do not all name the same source revision.
    MixedSource,
    /// A claim's Site has no accepted address binding, so no origin could be bound to it.
    BindingMissing,
    /// A claim's first final segment is a reserved product namespace.
    ReservedNamespace,
    /// Two claims describe one reachable path on one origin.
    RouteCollision,
    /// A claim is equal to, or nested inside, another Site's base region.
    BaseRegionConflict,
    /// A publicly reachable claim is confusable with a claim of a different visibility, or impersonates
    /// a reserved product namespace under the pinned UTS #39 skeleton.
    ConfusableAmbiguity,
    /// A claim's final path — on its own base, or the same suffix under one of the Site's aliases — is longer
    /// than any request target may be.
    ClaimUnreachable,
}

impl RouteLedgerRefusalKindV1 {
    /// The stable diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::MixedSource => "mixed-source",
            Self::BindingMissing => "binding-missing",
            Self::ReservedNamespace => "reserved-namespace",
            Self::RouteCollision => "route-collision",
            Self::BaseRegionConflict => "base-region-conflict",
            Self::ConfusableAmbiguity => "confusable-ambiguity",
            Self::ClaimUnreachable => "claim-unreachable",
        }
    }
}

/// One refusal, naming the two fully qualified owners that cannot both exist.
///
/// The owners are carried as their stable structural descriptions (`entity/facet/site/page/…`) rather
/// than as typed ids: a refusal is a diagnostic, and this keeps the error small enough to return by
/// value while still naming exactly which two claims conflict, in a form that does not depend on
/// authored array order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteLedgerRefusalV1 {
    kind: RouteLedgerRefusalKindV1,
    owner: Option<String>,
    conflicting_owner: Option<String>,
    location: String,
}

impl RouteLedgerRefusalV1 {
    /// Builds a refusal from a kind and a safe structural location.
    fn at(kind: RouteLedgerRefusalKindV1, location: impl Into<String>) -> Self {
        Self {
            kind,
            owner: None,
            conflicting_owner: None,
            location: location.into(),
        }
    }

    /// Builds a collision refusal naming both claimants.
    fn between(
        kind: RouteLedgerRefusalKindV1,
        owner: &QualifiedOwnerV1,
        conflicting_owner: &QualifiedOwnerV1,
        location: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            owner: Some(owner.describe()),
            conflicting_owner: Some(conflicting_owner.describe()),
            location: location.into(),
        }
    }

    /// The closed cause.
    #[must_use]
    pub const fn kind(&self) -> RouteLedgerRefusalKindV1 {
        self.kind
    }

    /// The stable diagnostic token.
    #[must_use]
    pub const fn token(&self) -> &'static str {
        self.kind.token()
    }

    /// The first claimant's qualified structural description, when the refusal names one.
    #[must_use]
    pub fn owner(&self) -> Option<&str> {
        self.owner.as_deref()
    }

    /// The claimant it conflicts with, when the refusal names one.
    #[must_use]
    pub fn conflicting_owner(&self) -> Option<&str> {
        self.conflicting_owner.as_deref()
    }

    /// The safe structural location of the refusing claim. Indices and identifiers only.
    #[must_use]
    pub fn location(&self) -> &str {
        &self.location
    }
}

impl fmt::Display for RouteLedgerRefusalV1 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} at {}", self.token(), self.location)
    }
}

/// The final path text of one segment list: `""` at an origin root, otherwise `/a/b`.
fn join_segments(segments: &[String]) -> String {
    if segments.is_empty() {
        String::new()
    } else {
        format!("/{}", segments.join("/"))
    }
}

/// The non-empty segments of one already-validated authored path.
///
/// The literal preflight has already refused an empty segment and a trailing separator, so this only
/// drops the leading separator's empty field.
fn path_segments(path: &str) -> Vec<String> {
    path.split('/')
        .filter(|segment| !segment.is_empty())
        .map(str::to_owned)
        .collect()
}

/// One route claim: a validated literal placed on its Site's canonical origin and prefix.
fn route_claim(literal: &ValidatedRouteLiteralV1, base: &SiteBaseAddressV1) -> RouteClaimV1 {
    let authored = path_segments(literal.nfc());
    let mut segments: Vec<String> = base.segments().to_vec();
    segments.extend(authored.iter().cloned());
    let exact_path = join_segments(&segments);
    let fold_path = pinned_fold_key_v1(&exact_path);
    let canonical_path = literal.canonical().map(|canonical| {
        let mut canonical_segments: Vec<String> = base.segments().to_vec();
        canonical_segments.extend(path_segments(canonical));
        join_segments(&canonical_segments)
    });
    // The locale segment is the first in-base segment when it *is* the representation's own locale. A
    // locale-less entry has no locale, so it gets no locale index and no locale normalization.
    let locale_index = literal.owner().locale().and_then(|locale| {
        authored
            .first()
            .filter(|first| first.eq_ignore_ascii_case(locale.as_str()))
            .map(|_| base.segments().len())
    });
    RouteClaimV1 {
        kind: RouteClaimKindV1::of_literal(literal.kind()),
        intent: RouteClaimIntentV1::from(literal.intent()),
        owner: literal.owner().clone(),
        base: base.clone(),
        origin: base.origin_key(),
        segments,
        exact_path,
        fold_path,
        canonical_path,
        locale_index,
        location: literal.location().to_owned(),
    }
}

/// One base region claim: the configured entry or one declared alias.
///
/// A base region has no case policy at all — its origin and prefix are already canonical ASCII — so it
/// carries `ExactBase` and no canonical spelling.
fn base_claim(
    kind: RouteClaimKindV1,
    location: String,
    owner: QualifiedOwnerV1,
    base: &SiteBaseAddressV1,
) -> RouteClaimV1 {
    let segments: Vec<String> = base.segments().to_vec();
    let exact_path = join_segments(&segments);
    let fold_path = pinned_fold_key_v1(&exact_path);
    RouteClaimV1 {
        kind,
        intent: RouteClaimIntentV1::ExactBase,
        owner,
        base: base.clone(),
        origin: base.origin_key(),
        segments,
        exact_path,
        fold_path,
        canonical_path: None,
        locale_index: None,
        location,
    }
}

/// Whether one claim segment is a reserved product namespace.
///
/// The authored segment is compared on the pinned Unicode 18 **fold key** as well as by exact spelling,
/// so `/Content`, `/CONTENT` and any other folding equivalent of a reserved name are the same namespace
/// claim. The comparison is per whole segment: `/content-extra` and `/contents` are legal siblings, not
/// partial matches, and folding never crosses a `/` boundary because each segment is folded on its own.
fn is_reserved_namespace_segment(segment: &str) -> bool {
    let folded = pinned_fold_key_v1(segment);
    RESERVED_PREFIX_NAMESPACES_V1
        .iter()
        .any(|reserved| segment == *reserved || folded == pinned_fold_key_v1(reserved))
}

/// The deterministic structural order of one claim.
///
/// It never depends on authored array order, which is what makes the same set of claims refuse the
/// same way whatever order the manifest happened to declare them in.
fn order_key(claim: &RouteClaimV1) -> (String, String, u8, u8, String) {
    (
        claim.origin.clone(),
        claim.exact_path.clone(),
        claim.kind as u8,
        claim.intent as u8,
        claim.owner.describe(),
    )
}

/// Whether two claims with equal fold keys describe one reachable path.
///
/// Base regions carry no case policy, and an exact-equal base pair is already refused by the exact
/// pass, so a base is never a caseless conflict here.
fn caseless_conflict(left: &RouteClaimV1, right: &RouteClaimV1) -> bool {
    if left.intent.is_base() || right.intent.is_base() {
        return false;
    }
    match (left.intent.is_unlisted(), right.intent.is_unlisted()) {
        // Two distinct unlisted spellings differing only in exact case may coexist.
        (true, true) => false,
        // Two distinct sensitive public spellings may coexist, but any insensitive sibling wins.
        (false, false) => {
            !(left.intent == RouteClaimIntentV1::PublicSensitive
                && right.intent == RouteClaimIntentV1::PublicSensitive)
        }
        // One public and one unlisted claim: the stronger caseless rule applies, so a request cannot
        // reach a public and an unlisted representation at once.
        _ => true,
    }
}

/// Whether both claims belong to the same fully qualified Site.
fn same_site(left: &RouteClaimV1, right: &RouteClaimV1) -> bool {
    left.owner.facet_id() == right.owner.facet_id()
        && left.owner.site_id() == right.owner.site_id()
        && left.owner.facet_id().is_some()
}

/// Whether `prefix` is a strict segment-boundary prefix of `path`.
fn is_strict_segment_prefix(prefix: &[String], path: &[String]) -> bool {
    prefix.len() < path.len() && path.starts_with(prefix)
}

/// Builds the complete route-claim ledger for one accepted integrated snapshot.
///
/// The snapshot is the only input: there is no parameter for a ledger, an index, a policy, a claim set
/// or a boolean. Every claim is derived from the same source revision, and the derived digest is
/// re-asserted, so two revisions of one Entity can never be mixed.
///
/// # Errors
///
/// Returns one [`RouteLedgerRefusalV1`] when the derived parts belong to different revisions, a claim's
/// Site has no accepted binding, a claim occupies a reserved product namespace, a claim could not be named
/// by any request — on its own base or under one of the Site's aliases — two claims describe one reachable
/// path, or a claim reaches into another Site's base region. Each refusal names a fixed token and a
/// structural location, never an authored path.
pub fn build_route_claim_ledger_v1(
    snapshot: &IntegratedSiteSnapshotV1,
) -> Result<RouteClaimLedgerV1, RouteLedgerRefusalV1> {
    use RouteLedgerRefusalKindV1 as Kind;

    let digest = snapshot.source_digest();
    if snapshot.route_literals().manifest_sha256() != digest {
        return Err(RouteLedgerRefusalV1::at(Kind::MixedSource, "manifest"));
    }

    let mut bases: BTreeMap<(String, String), &SiteBaseAddressV1> = BTreeMap::new();
    for binding in snapshot.addresses().bindings() {
        bases.insert(
            (
                binding.owner().facet().as_str().to_owned(),
                binding.owner().site().as_str().to_owned(),
            ),
            binding.canonical(),
        );
    }

    let mut claims: Vec<RouteClaimV1> = Vec::new();
    for literal in snapshot.route_literals().literals() {
        let (Some(facet), Some(site)) = (literal.owner().facet_id(), literal.owner().site_id())
        else {
            return Err(RouteLedgerRefusalV1::at(
                Kind::BindingMissing,
                literal.location(),
            ));
        };
        let Some(base) = bases.get(&(facet.as_str().to_owned(), site.as_str().to_owned())) else {
            return Err(RouteLedgerRefusalV1::at(
                Kind::BindingMissing,
                literal.location(),
            ));
        };
        claims.push(route_claim(literal, base));
    }

    for binding in snapshot.addresses().bindings() {
        let owner = QualifiedOwnerV1::site(
            snapshot.entity().clone(),
            binding.owner().facet().clone(),
            binding.owner().site().clone(),
        );
        let binding_location = binding.owner().location();
        claims.push(base_claim(
            RouteClaimKindV1::BaseRoot,
            format!("{binding_location}.canonical"),
            owner.clone(),
            binding.canonical(),
        ));
        for (index, alias) in binding.aliases().iter().enumerate() {
            claims.push(base_claim(
                RouteClaimKindV1::BaseAliasRoot,
                format!("{binding_location}.aliases[{index}]"),
                owner.clone(),
                alias,
            ));
        }
    }

    claims.sort_by_key(order_key);

    // No claim may occupy a reserved product namespace, whatever kind it is. The comparison is on the
    // pinned Unicode 18 fold key as well as the exact spelling, because an insensitive entry such as
    // `/Content/page` folds onto `/content` and would otherwise claim a reserved namespace by case.
    // Only a root-prefix Site can reach this, since the address index already refuses a reserved prefix
    // segment; a Site's own prefix is never re-examined and the prefix contract is unchanged.
    for claim in &claims {
        if claim
            .segments
            .first()
            .is_some_and(|segment| is_reserved_namespace_segment(segment))
        {
            return Err(RouteLedgerRefusalV1::at(
                Kind::ReservedNamespace,
                claim.location(),
            ));
        }
    }

    check_reachability(&claims, snapshot)?;
    check_collisions(&claims)?;
    let confusable_warnings = check_confusables(&claims)?;

    Ok(RouteClaimLedgerV1 {
        manifest_sha256: digest,
        entity: snapshot.entity().clone(),
        claims,
        confusable_warnings,
    })
}

/// Refuses the first claim no request could name, in the ledger's deterministic structural order.
///
/// A claim is reachable when its final path fits the transport bound of the address authority. It must also be
/// reachable under **every** base its own Site answers on: a migration alias serves the same relative suffix from
/// another origin and prefix, so an alias longer than the canonical base would accept a route on the canonical base
/// that the old address could never answer. The suffix is therefore measured against the canonical base it was
/// authored under and again under each alias, with the base's own prefix applied exactly once.
fn check_reachability(
    claims: &[RouteClaimV1],
    snapshot: &IntegratedSiteSnapshotV1,
) -> Result<(), RouteLedgerRefusalV1> {
    use RouteLedgerRefusalKindV1 as Kind;

    let mut site_bases: BTreeMap<(String, String), Vec<&SiteBaseAddressV1>> = BTreeMap::new();
    for binding in snapshot.addresses().bindings() {
        let key = (
            binding.owner().facet().as_str().to_owned(),
            binding.owner().site().as_str().to_owned(),
        );
        let entry = site_bases.entry(key).or_default();
        entry.push(binding.canonical());
        entry.extend(binding.aliases().iter());
    }

    for claim in claims {
        if !path_is_reachable_v1(claim.exact_path()) {
            return Err(RouteLedgerRefusalV1::at(
                Kind::ClaimUnreachable,
                claim.location(),
            ));
        }
        let (Some(facet), Some(site)) = (claim.owner().facet_id(), claim.owner().site_id()) else {
            continue;
        };
        let Some(all_bases) =
            site_bases.get(&(facet.as_str().to_owned(), site.as_str().to_owned()))
        else {
            continue;
        };
        // The claim's segments already carry the canonical prefix exactly once, so what remains is the relative
        // suffix that every other base of this Site must also be able to carry.
        let canonical = claim.base().segments().len();
        let Some(relative) = claim.segments().get(canonical..) else {
            continue;
        };
        for base in all_bases {
            let mut coordinate = base.prefix();
            for segment in relative {
                coordinate.push('/');
                coordinate.push_str(segment);
            }
            if !path_is_reachable_v1(&coordinate) {
                return Err(RouteLedgerRefusalV1::at(
                    Kind::ClaimUnreachable,
                    claim.location(),
                ));
            }
        }
    }
    Ok(())
}

/// Refuses the first conflicting claim pair, in the ledger's deterministic structural order.
fn check_collisions(claims: &[RouteClaimV1]) -> Result<(), RouteLedgerRefusalV1> {
    use RouteLedgerRefusalKindV1 as Kind;

    // Two claims on one origin with the same final path can never both be reachable, whatever their
    // intents: one path is one destination. The exact comparison uses the **locale-normalized** path, so two
    // claims that differ only in the ASCII case of a locale segment collide here for the same reason the
    // resolver would match both of them: BCP47 gives a locale segment no case, and a Page token's case policy
    // says nothing about the segment that names its own locale.
    let mut by_exact: BTreeMap<(&str, String), Vec<usize>> = BTreeMap::new();
    let mut by_fold: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    for (index, claim) in claims.iter().enumerate() {
        by_exact
            .entry((claim.origin.as_str(), claim.locale_normalised_path()))
            .or_default()
            .push(index);
        by_fold
            .entry((claim.origin.as_str(), claim.fold_path.as_str()))
            .or_default()
            .push(index);
    }

    if let Some(bucket) = by_exact.values().find(|bucket| bucket.len() > 1) {
        let (left, right) = (&claims[bucket[0]], &claims[bucket[1]]);
        return Err(RouteLedgerRefusalV1::between(
            Kind::RouteCollision,
            left.owner(),
            right.owner(),
            right.location(),
        ));
    }

    // A shared folded path is a collision only where the intents overlap caselessly, which is what
    // lets two sensitive spellings or two exact unlisted spellings that differ by case coexist.
    for bucket in by_fold.values().filter(|bucket| bucket.len() > 1) {
        for (position, left_index) in bucket.iter().enumerate() {
            for right_index in bucket.iter().skip(position + 1) {
                let (left, right) = (&claims[*left_index], &claims[*right_index]);
                if caseless_conflict(left, right) {
                    return Err(RouteLedgerRefusalV1::between(
                        Kind::RouteCollision,
                        left.owner(),
                        right.owner(),
                        right.location(),
                    ));
                }
            }
        }
    }

    // A claim may not be nested in another Site's base region. On the accepted index this cannot
    // happen, because every prefix on one origin is disjoint from every other; the check is kept so the
    // ledger does not depend on that guarantee holding forever.
    let base_claim_indices: Vec<usize> = claims
        .iter()
        .enumerate()
        .filter(|(_, claim)| claim.intent.is_base())
        .map(|(index, _)| index)
        .collect();
    for (index, claim) in claims.iter().enumerate() {
        for base_index in &base_claim_indices {
            if *base_index == index {
                continue;
            }
            let base_claim = &claims[*base_index];
            if base_claim.origin != claim.origin || same_site(base_claim, claim) {
                continue;
            }
            if is_strict_segment_prefix(&base_claim.segments, &claim.segments) {
                return Err(RouteLedgerRefusalV1::between(
                    Kind::BaseRegionConflict,
                    base_claim.owner(),
                    claim.owner(),
                    claim.location(),
                ));
            }
        }
    }

    Ok(())
}
