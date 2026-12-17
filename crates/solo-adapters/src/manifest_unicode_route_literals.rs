//! `SOLO-WO-118 R23` — the pinned **Unicode 18 / ICU4X 2.4.0** locale and route-literal preflight.
//!
//! This module installs the already Owner-selected Unicode data and exercises it to validate, and
//! derive compare keys for, every authored route literal of one accepted R21 manifest snapshot: each
//! Site `defaultLocale`, each representation or public alias path, and each locale-less Page
//! `entryPaths` claim. It binds every literal to **the same manifest's** R22 policy.
//!
//! # This is a literal preflight, not a route ledger
//!
//! Every authored path is validated as a whole and then given three *distinct* derived keys. The
//! result is a typed, in-memory input for the future complete `R04.A` collision ledger. It is **not**
//! that ledger: cross-claim key overlap is preserved by design and never resolved, deduplicated,
//! prioritised or refused here. It is also not an IDNA/base-URL validator, a request-language
//! negotiator, a canonical-URL producer, a router, a publication decision or a release. Nothing is
//! served, written, activated or published.
//!
//! # Unicode 18 keys, derived from pinned data only
//!
//! All three normalizations are computed from `icu_*` 2.4.0 compiled data (Unicode 18 / CLDR 49).
//! Rust `std` case mapping and ASCII-only folding are never the authority:
//!
//! 1. **Authored/exact spelling** — NFC. A sensitive public claim and an unlisted claim compare on
//!    this exact NFC key and keep the authored capitalisation.
//! 2. **Insensitive compare key** — NFC → full **default** Unicode case folding → NFC. Not simple
//!    lowercase, not Turkic tailoring, not a language-specific lower operation. `Straße` and
//!    `STRASSE` share this key while remaining different spellings.
//! 3. **Public-insensitive canonical spelling** — NFC → full **root/default** Unicode lowercase
//!    mapping → NFC. `Straße` and `STRASSE` therefore share a fold key but **not** this spelling,
//!    which is why the two are separate fields and separate functions here.
//!
//! Character eligibility is decided by the Unicode 18 **General_Category** property data, never by
//! `char::is_alphabetic`/`char::is_alphanumeric` or by an ASCII table.
//!
//! # Locale identity
//!
//! Authored locale identity is parsed and alias-canonicalized by ICU4X, then required to be **exactly**
//! the canonical serialization and to carry an explicit region, with no variant and no extension:
//! language + optional script + region only. `de-de`, `EN-001`, the deprecated `iw-IL` alias and a
//! bare `en` are therefore closed refusals — they are never silently normalized into an apparently
//! authored member, and no region is ever invented. A *valid* BCP47 tag outside this first-release
//! profile (a variant, an extension key) is refused as **unsupported by the product profile**, which
//! is not a claim that BCP47 forbids it. The accepted R21 bridge and its narrower source profile are
//! untouched: this module refuses more, never less.
//!
//! # Authority
//!
//! [`ValidatedManifestRouteLiteralsV1`] reports `publication=false`, `public_route_authority=false`,
//! `http=false`, `derived_output=false`, `release=false` and `deployment=false`, always. The module
//! has no filesystem, network, process, clock, environment, source-reader, worker or provider
//! dependency, no port and no mutable global: it is pure and bounded.
//!
//! # Known and deliberate limits
//!
//! N134 is bounded evidence, not conformance. Full `NormalizationTest.txt`, `CaseFolding.txt`,
//! `SpecialCasing.txt` and UTS #39 18.0.0 confusable-table corpus verification, IDNA host
//! validation, the complete whole-graph collision ledger, request-language negotiation and the HTTP
//! delivery surface all remain separate, explicitly unproven work.

use std::fmt;

use icu_casemap::CaseMapperBorrowed;
use icu_locale::LocaleCanonicalizer;
use icu_locale_core::{LanguageIdentifier, Locale};
use icu_normalizer::ComposingNormalizerBorrowed;
use icu_properties::{CodePointMapDataBorrowed, props::GeneralCategory};

use solo_domain::{LocaleKeyV1, QualifiedOwnerV1};

use crate::manifest_route_visibility_policy::{
    ManifestRoutePolicyRefusalKindV1, RouteComparisonIntentV1, build_policy_from_manifest_facts_v1,
};
use crate::manifest_visibility_bridge::{ManifestSourceFactsV1, ManifestVisibilitySnapshotV1};
use crate::publication_manifest::DeclaredCaseMatching;

/// The Unicode version the pinned `icu_*` 2.4.0 data carries, as a stable token.
pub const UNICODE_DATA_VERSION_V1: &str = "18";

/// The CLDR version the pinned `icu_*` 2.4.0 data carries, as a stable token.
pub const CLDR_DATA_VERSION_V1: &str = "49";

/// The authored locale identity profile this preflight enforces, as a stable token.
pub const MANIFEST_ROUTE_LITERAL_LOCALE_PROFILE: &str = "canonical-region-qualified-unicode18";

/// How many Page-route segments one path may carry after its locale segment, and how many a
/// locale-less Page entry may carry in total.
pub const MAX_PAGE_SEGMENTS_V1: usize = 8;

/// The most Unicode scalar values one Page-route segment may carry.
pub const MAX_PAGE_SEGMENT_SCALARS_V1: usize = 60;

/// The most Unicode scalar values the complete Page-token portion of a path may carry.
pub const MAX_PAGE_TOKEN_SCALARS_V1: usize = 160;

/// The closed kind of one validated route literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteLiteralKindV1 {
    /// The canonical, authored path of one representation.
    Canonical,
    /// One alias path declared on one public representation.
    Alias,
    /// One locale-less Page `entryPaths` claim. A preference-dependent entry, never a representation
    /// and never a guessed target.
    PageEntry,
}

impl RouteLiteralKindV1 {
    /// The stable diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Canonical => "canonical",
            Self::Alias => "alias",
            Self::PageEntry => "page-entry",
        }
    }
}

/// One validated route literal and its derived keys.
///
/// The record keeps the exact owning EFS node, the closed kind, the closed comparison intent inherited
/// from the same manifest's R22 policy, a deterministic authored-order ordinal, the authored path's
/// **validated NFC** spelling, the public-insensitive canonical spelling when that intent applies, an
/// explicit compare key, and a safe structural location. It is deliberately not a URL, not a route,
/// not a redirect and not an activated claim, and its [`fmt::Debug`] form redacts the literal text so
/// that an accidental log cannot leak authored material.
#[derive(Clone, PartialEq, Eq)]
pub struct ValidatedRouteLiteralV1 {
    owner: QualifiedOwnerV1,
    kind: RouteLiteralKindV1,
    intent: RouteComparisonIntentV1,
    ordinal: usize,
    nfc: String,
    canonical: Option<String>,
    compare_key: String,
    location: String,
}

impl ValidatedRouteLiteralV1 {
    /// The exact qualified owner this literal belongs to.
    ///
    /// A [`RouteLiteralKindV1::PageEntry`] record is owned by its Page, never by a representation.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        &self.owner
    }

    /// The closed kind of claim.
    #[must_use]
    pub const fn kind(&self) -> RouteLiteralKindV1 {
        self.kind
    }

    /// The closed comparison intent taken from the same manifest's R22 policy.
    #[must_use]
    pub const fn intent(&self) -> RouteComparisonIntentV1 {
        self.intent
    }

    /// This literal's deterministic position in authored containment order.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.ordinal
    }

    /// The authored path's validated NFC spelling, retaining the authored capitalisation.
    #[must_use]
    pub fn nfc(&self) -> &str {
        &self.nfc
    }

    /// The public-insensitive canonical spelling, present only for
    /// [`RouteComparisonIntentV1::PublicInsensitive`] claims.
    #[must_use]
    pub fn canonical(&self) -> Option<&str> {
        self.canonical.as_deref()
    }

    /// The explicit compare key for this claim's closed intent.
    #[must_use]
    pub fn compare_key(&self) -> &str {
        &self.compare_key
    }

    /// The safe structural location this literal was declared at. Indices only: no authored value.
    #[must_use]
    pub fn location(&self) -> &str {
        &self.location
    }
}

impl fmt::Debug for ValidatedRouteLiteralV1 {
    /// Redacts the literal text: only typed facts and the safe structural location are shown.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ValidatedRouteLiteralV1")
            .field("owner", &self.owner)
            .field("kind", &self.kind.token())
            .field("intent", &self.intent.token())
            .field("ordinal", &self.ordinal)
            .field("location", &self.location)
            .finish_non_exhaustive()
    }
}

/// The complete, nonpublishing set of validated route literals for one accepted manifest snapshot.
///
/// It exists only through [`validate_manifest_unicode_route_literals_v1`], so a foreign record set can
/// never be presented as manifest-derived: there is no public constructor, no setter, no interior
/// mutability and no authority flag that can be raised. It owns the exact source digest of the bytes
/// the snapshot was parsed from, and it is never an activated route set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedManifestRouteLiteralsV1 {
    manifest_sha256: String,
    literals: Vec<ValidatedRouteLiteralV1>,
}

impl ValidatedManifestRouteLiteralsV1 {
    /// The exact SHA-256 of the supplied manifest bytes this preflight validated. Never an authority
    /// claim, a signature or a source/publication approval.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }

    /// Every validated literal, in authored containment order.
    #[must_use]
    pub fn literals(&self) -> &[ValidatedRouteLiteralV1] {
        &self.literals
    }

    /// How many validated literals the set holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.literals.len()
    }

    /// Whether the set holds no literal. Only an Entity with no claim at all reaches this.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.literals.is_empty()
    }

    /// The Unicode version the pinned data carries.
    #[must_use]
    pub const fn unicode_data_version(&self) -> &'static str {
        UNICODE_DATA_VERSION_V1
    }

    /// The CLDR version the pinned data carries.
    #[must_use]
    pub const fn cldr_data_version(&self) -> &'static str {
        CLDR_DATA_VERSION_V1
    }

    /// The authored locale identity profile this preflight enforced.
    #[must_use]
    pub const fn locale_profile(&self) -> &'static str {
        MANIFEST_ROUTE_LITERAL_LOCALE_PROFILE
    }

    /// This preflight grants no publication authority. Always `false`.
    #[must_use]
    pub const fn grants_publication_authority(&self) -> bool {
        false
    }

    /// This preflight grants no public route authority. Always `false`.
    #[must_use]
    pub const fn grants_public_route_authority(&self) -> bool {
        false
    }

    /// This preflight serves no HTTP response. Always `false`.
    #[must_use]
    pub const fn serves_http(&self) -> bool {
        false
    }

    /// This preflight publishes no derived output. Always `false`.
    #[must_use]
    pub const fn publishes_derived_output(&self) -> bool {
        false
    }

    /// This preflight authorizes no release. Always `false`.
    #[must_use]
    pub const fn grants_release_authority(&self) -> bool {
        false
    }

    /// This preflight authorizes no deployment. Always `false`.
    #[must_use]
    pub const fn grants_deployment_authority(&self) -> bool {
        false
    }
}

/// Why one route-literal preflight refused the snapshot.
///
/// The set is closed. Every variant is a refusal of the whole candidate: there is no partial result,
/// no repair, no silent normalization into acceptance and no alternate-manifest selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteLiteralRefusalKindV1 {
    /// The same manifest's accepted R22 policy refused the snapshot first; its exact cause is kept.
    Policy(ManifestRoutePolicyRefusalKindV1),
    /// The authored locale is not syntactically a locale at all.
    LocaleInvalid,
    /// The authored locale parses but is not already the canonical serialization (for example
    /// `de-de`, `EN-001`, or the deprecated `iw-IL` alias).
    LocaleNonCanonical,
    /// The authored locale is valid BCP47 but outside the first-release profile: it carries a
    /// variant or an extension, or it declares no region. Deliberately **not** a claim that BCP47
    /// forbids the tag.
    LocaleProfileUnsupported,
    /// Two representations of one Page share a locale identity after canonicalization.
    LocaleDuplicate,
    /// A path's locale segment is not exactly the lowercase canonical spelling of its own locale.
    LocalePathMismatch,
    /// The path is structurally malformed: missing or doubled separator, a trailing separator, no
    /// Page segment, or more than [`MAX_PAGE_SEGMENTS_V1`] Page segments.
    RouteShapeInvalid,
    /// One Page segment is empty, is longer than [`MAX_PAGE_SEGMENT_SCALARS_V1`], begins or ends with
    /// `-`/`_`, or carries a code point whose Unicode 18 general category is not an allowed letter,
    /// mark or decimal digit. The whole page-token portion is also refused above
    /// [`MAX_PAGE_TOKEN_SCALARS_V1`] scalars.
    RouteSegmentInvalid,
    /// The path carries material this source-declaration validator must never decode: a `%` escape,
    /// a backslash, or a `.`/`..` segment.
    RouteEncodingUnsafe,
    /// The R22 policy and the authored claims disagree about unlisted discoverability: an unlisted
    /// representation carries an alias, or an entry-bearing Page has no public representation.
    UnlistedPolicyInconsistent,
    /// A representation, alias or Page has no corresponding record of the **same** manifest's R22
    /// policy, or the walked membership and that policy disagree in order or cardinality.
    PolicyMembershipMismatch,
    /// An authored alias could not be bound to exactly its containing public representation.
    AliasInvalid,
    /// An authored `entryPaths` claim is not a locale-less Page entry, or it claims a reserved
    /// full-locale first segment.
    EntryPathInvalid,
    /// A bounded count or scalar accumulation overflowed. Never expected; refused rather than
    /// wrapped.
    Overflow,
}

impl RouteLiteralRefusalKindV1 {
    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn detail(self) -> &'static str {
        match self {
            Self::Policy(kind) => kind.detail(),
            Self::LocaleInvalid => "locale-invalid",
            Self::LocaleNonCanonical => "locale-non-canonical",
            Self::LocaleProfileUnsupported => "locale-profile-unsupported",
            Self::LocaleDuplicate => "locale-duplicate",
            Self::LocalePathMismatch => "locale-path-mismatch",
            Self::RouteShapeInvalid => "route-shape-invalid",
            Self::RouteSegmentInvalid => "route-segment-invalid",
            Self::RouteEncodingUnsafe => "route-encoding-unsafe",
            Self::UnlistedPolicyInconsistent => "unlisted-policy-inconsistent",
            Self::PolicyMembershipMismatch => "policy-membership-mismatch",
            Self::AliasInvalid => "alias-invalid",
            Self::EntryPathInvalid => "entry-path-invalid",
            Self::Overflow => "route-literal-overflow",
        }
    }
}

/// One refused route-literal preflight, attributed to a safe structural location only.
///
/// The location is a fixed dotted field path with indices, such as
/// `entity.facets[0].sites[1].pages[0].representations[2].route.path`. It never contains an authored
/// path, locale, label, source candidate, property value or secret, and it is never a public response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteLiteralRefusalV1 {
    kind: RouteLiteralRefusalKindV1,
    location: String,
}

impl RouteLiteralRefusalV1 {
    /// One refusal of a closed kind at a safe structural location.
    fn at(kind: RouteLiteralRefusalKindV1, location: &str) -> Self {
        Self {
            kind,
            location: location.to_owned(),
        }
    }

    /// The closed cause.
    #[must_use]
    pub const fn kind(&self) -> RouteLiteralRefusalKindV1 {
        self.kind
    }

    /// The safe structural location this refusal concerns.
    #[must_use]
    pub fn location(&self) -> &str {
        &self.location
    }

    /// The stable diagnostic token.
    #[must_use]
    pub const fn detail(&self) -> &'static str {
        self.kind.detail()
    }

    /// The stable refusal code: this preflight has exactly one refusal family.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        "PREFLIGHT_MANIFEST_UNICODE_ROUTE_LITERAL_INVALID"
    }
}

impl fmt::Display for RouteLiteralRefusalV1 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} at {}", self.detail(), self.location)
    }
}

/// The pinned Unicode 18 data this preflight derives keys from.
///
/// Every constructor here reads compiled, in-binary data from the locked `icu_*` 2.4.0 graph: there is
/// no provider file, no registry lookup, no environment table and no platform ICU library.
struct UnicodeContextV1 {
    nfc: ComposingNormalizerBorrowed<'static>,
    casemap: CaseMapperBorrowed<'static>,
    /// The invariant root language, never a visitor locale.
    root: LanguageIdentifier,
    categories: CodePointMapDataBorrowed<'static, GeneralCategory>,
}

impl UnicodeContextV1 {
    /// The one pinned data set.
    fn pinned() -> Self {
        Self {
            nfc: ComposingNormalizerBorrowed::new_nfc(),
            casemap: CaseMapperBorrowed::new(),
            root: LanguageIdentifier::UNKNOWN,
            categories: CodePointMapDataBorrowed::<GeneralCategory>::new(),
        }
    }

    /// The authored/exact spelling: canonical composition, capitalization retained.
    fn exact_spelling(&self, authored: &str) -> String {
        self.nfc.normalize(authored).to_string()
    }

    /// The canonical decomposition, capitalization retained. The UTS #39 skeleton is defined in terms of
    /// NFD, so the confusable suite states its invariants through this one derived operation.
    fn decomposed(&self, authored: &str) -> String {
        icu_normalizer::DecomposingNormalizerBorrowed::new_nfd()
            .normalize(authored)
            .to_string()
    }

    /// The insensitive compare key: NFC → full **default** case folding → NFC.
    fn insensitive_key(&self, exact: &str) -> String {
        let folded = self.casemap.fold_string(exact);
        self.nfc.normalize(&folded).to_string()
    }

    /// The public-insensitive canonical spelling: NFC → full **root** lowercase → NFC.
    ///
    /// This is deliberately not the same operation as [`Self::insensitive_key`]: `Straße` folds to
    /// `strasse` while its canonical spelling stays `straße`.
    fn canonical_spelling(&self, exact: &str) -> String {
        let lowered = self.casemap.lowercase_to_string(exact, &self.root);
        self.nfc.normalize(&lowered).to_string()
    }

    /// Whether one code point is an allowed route-token character under Unicode 18 property data.
    fn is_allowed_scalar(&self, scalar: char) -> bool {
        matches!(
            self.categories.get(scalar),
            GeneralCategory::UppercaseLetter
                | GeneralCategory::LowercaseLetter
                | GeneralCategory::TitlecaseLetter
                | GeneralCategory::ModifierLetter
                | GeneralCategory::OtherLetter
                | GeneralCategory::NonspacingMark
                | GeneralCategory::SpacingMark
                | GeneralCategory::EnclosingMark
                | GeneralCategory::DecimalNumber
        )
    }
}

/// The pinned Unicode 18 comparison key for any already-validated authored route or address text.
///
/// This is NFC → full **default** Unicode case folding → NFC, computed from the same `icu_*` 2.4.0
/// compiled data every other key in this crate comes from. It exists so the Site addressing
/// boundary compares host and prefix spellings through the **one** Unicode authority instead of
/// instantiating a second profile or transcribing an ASCII lowercase table; it is never a canonical
/// spelling and never an acceptance decision on its own.
#[must_use]
pub fn pinned_fold_key_v1(text: &str) -> String {
    let context = UnicodeContextV1::pinned();
    let exact = context.exact_spelling(text);
    context.insensitive_key(&exact)
}

/// The pinned **exact spelling** of any already-validated authored text: NFC only.
///
/// This is the first of the three distinct operations the charter keeps apart, exposed so the pinned
/// Unicode 18 conformance corpus can compare the production derivation against the official data
/// rather than against a second implementation. It is never an acceptance decision on its own.
#[must_use]
pub fn pinned_exact_spelling_v1(text: &str) -> String {
    UnicodeContextV1::pinned().exact_spelling(text)
}

/// The pinned **full default case folding** alone: no normalization is applied afterwards.
///
/// Exposed for the same reason as [`pinned_exact_spelling_v1`]. `CaseFolding.txt` tabulates the folding
/// step and only that step, while [`pinned_fold_key_v1`] is the composed route key — folding *then* NFC.
#[must_use]
pub fn pinned_fold_v1(text: &str) -> String {
    UnicodeContextV1::pinned()
        .casemap
        .fold_string(text)
        .into_owned()
}

/// The pinned **root lowercase mapping** alone: no normalization is applied afterwards.
///
/// Lowercasing and folding are different operations: `Straße` folds to `strasse` and lowercases to
/// `straße`. This is the lowercase step only, which is what `SpecialCasing.txt` and `UnicodeData.txt`
/// tabulate.
#[must_use]
pub fn pinned_lowercase_v1(text: &str) -> String {
    let context = UnicodeContextV1::pinned();
    context
        .casemap
        .lowercase_to_string(text, &context.root)
        .into_owned()
}

/// The pinned **decomposition** of any text: NFD only.
///
/// Exposed for the same reason as [`pinned_exact_spelling_v1`]: the UTS #39 skeleton is defined in terms
/// of NFD, so the confusable suite must be able to state the NFD-stability of the pinned mappings
/// without a second normalizer.
#[must_use]
pub fn pinned_decomposed_spelling_v1(text: &str) -> String {
    UnicodeContextV1::pinned().decomposed(text)
}

/// Whether the pinned Unicode 18 data marks one scalar `Default_Ignorable_Code_Point`.
///
/// Exposed for the UTS #39 §4 step 2 evidence: the conformance suite compares it with the property as
/// `DerivedCoreProperties.txt` states it, for every scalar.
#[must_use]
pub fn pinned_is_default_ignorable_v1(scalar: char) -> bool {
    crate::manifest_route_confusables::is_default_ignorable_v1(scalar)
}

/// Whether the pinned Unicode 18 `General_Category` data permits one scalar in a route token.
///
/// The same predicate the route grammar enforces, exposed so the pinned property corpus can compare it
/// against `UnicodeData.txt` instead of trusting a summary of it.
#[must_use]
pub fn pinned_allowed_route_scalar_v1(scalar: char) -> bool {
    UnicodeContextV1::pinned().is_allowed_scalar(scalar)
}

/// One authored locale identity that is already exactly its own canonical serialization.
struct AuthoredLocaleV1 {
    /// The canonical authored key, for example `zh-Hans-CN`.
    key: String,
    /// The lowercase path spelling of that same key, for example `zh-hans-cn`.
    path: String,
}

/// Parses and alias-canonicalizes one authored locale, then requires it to be authored-canonical.
///
/// The value is accepted only when ICU4X's canonical serialization of the tag is byte-identical to the
/// authored string, an explicit region is present, and no variant and no extension is carried. A tag
/// that canonicalizes into a *different* apparently-authored member (`de-de` → `de-DE`, `iw-IL` →
/// `he-IL`) is refused rather than repaired, and no region is ever likely-subtag-maximized into
/// existence.
fn authored_locale_identity(
    candidate: &str,
    canonicalizer: &LocaleCanonicalizer,
) -> Result<AuthoredLocaleV1, RouteLiteralRefusalKindV1> {
    use RouteLiteralRefusalKindV1 as Kind;

    let mut parsed: Locale = candidate.parse().map_err(|_| Kind::LocaleInvalid)?;
    let _canonicalized = canonicalizer.canonicalize(&mut parsed);
    if !parsed.id.variants.is_empty() || !parsed.extensions.is_empty() {
        return Err(Kind::LocaleProfileUnsupported);
    }
    if parsed.id.region.is_none() {
        return Err(Kind::LocaleProfileUnsupported);
    }
    let key = parsed.id.to_string();
    if key != candidate {
        return Err(Kind::LocaleNonCanonical);
    }
    Ok(AuthoredLocaleV1 {
        path: key.to_ascii_lowercase(),
        key,
    })
}

/// Whether one locale-less Page segment is actually a full authored locale and therefore reserved.
///
/// A Page entry names a locale-less preference; `en-001` or `zh-Hans-CN` as its first segment would be
/// indistinguishable from a localized route, so such a claim is ambiguous by construction and refused.
/// The test is the pinned ICU4X parse, canonicalization and region presence, not an ASCII guess.
fn is_reserved_locale_first_segment(segment: &str, canonicalizer: &LocaleCanonicalizer) -> bool {
    let Ok(mut parsed) = segment.parse::<Locale>() else {
        return false;
    };
    let _canonicalized = canonicalizer.canonicalize(&mut parsed);
    parsed.id.region.is_some() && parsed.id.variants.is_empty() && parsed.extensions.is_empty()
}

/// Splits one authored path on `/`, refusing every structural defect before any key is derived.
///
/// Exactly one leading separator is required, no trailing separator is permitted, and no segment may
/// be empty — which is what refuses `//`, a doubled separator anywhere and a bare `/`.
fn split_authored_path(path: &str) -> Result<Vec<&str>, RouteLiteralRefusalKindV1> {
    use RouteLiteralRefusalKindV1 as Kind;

    let Some(rest) = path.strip_prefix('/') else {
        return Err(Kind::RouteShapeInvalid);
    };
    if rest.is_empty() || rest.ends_with('/') {
        return Err(Kind::RouteShapeInvalid);
    }
    let segments: Vec<&str> = rest.split('/').collect();
    if segments.iter().any(|segment| segment.is_empty()) {
        return Err(Kind::RouteShapeInvalid);
    }
    Ok(segments)
}

/// Validates one Page-route segment against the Unicode 18 token grammar and returns its scalar count.
///
/// Letters, marks and decimal digits are admitted from the pinned general-category data, with `-` and
/// `_` admitted only at internal positions. Everything else — controls, format and bidi characters,
/// symbols, punctuation, `%` escapes, backslashes — fails closed.
fn check_page_segment(
    segment: &str,
    context: &UnicodeContextV1,
) -> Result<usize, RouteLiteralRefusalKindV1> {
    use RouteLiteralRefusalKindV1 as Kind;

    if segment.is_empty() {
        return Err(Kind::RouteShapeInvalid);
    }
    if segment == "." || segment == ".." {
        return Err(Kind::RouteEncodingUnsafe);
    }
    let mut scalars = 0_usize;
    for scalar in segment.chars() {
        scalars = scalars.checked_add(1).ok_or(Kind::Overflow)?;
        if scalar == '-' || scalar == '_' {
            continue;
        }
        if scalar == '%' || scalar == '\\' {
            return Err(Kind::RouteEncodingUnsafe);
        }
        if !context.is_allowed_scalar(scalar) {
            return Err(Kind::RouteSegmentInvalid);
        }
    }
    if scalars > MAX_PAGE_SEGMENT_SCALARS_V1 {
        return Err(Kind::RouteSegmentInvalid);
    }
    let Some(first) = segment.chars().next() else {
        return Err(Kind::RouteShapeInvalid);
    };
    let Some(last) = segment.chars().next_back() else {
        return Err(Kind::RouteShapeInvalid);
    };
    if matches!(first, '-' | '_') || matches!(last, '-' | '_') {
        return Err(Kind::RouteSegmentInvalid);
    }
    Ok(scalars)
}

/// Validates one whole authored path; the segments themselves are not retained.
///
/// A localized path is `/` + the exact lowercase canonical locale spelling + 1–8 Page segments; a
/// locale-less Page entry is `/` + 1–8 Page segments that never claim a reserved full-locale first
/// segment. Nothing is percent-decoded, case-folded or repaired: unsafe URI material is refused rather
/// than interpreted, because request decoding belongs to a later, separately authorized boundary.
fn check_authored_path(
    authored: &str,
    expected_locale: Option<&str>,
    context: &UnicodeContextV1,
    canonicalizer: &LocaleCanonicalizer,
) -> Result<(), RouteLiteralRefusalKindV1> {
    use RouteLiteralRefusalKindV1 as Kind;

    if authored.contains('%') || authored.contains('\\') {
        return Err(Kind::RouteEncodingUnsafe);
    }
    let segments = split_authored_path(authored)?;
    let pages: &[&str] = match expected_locale {
        Some(expected) => {
            let (locale_segment, rest) = segments.split_first().ok_or(Kind::RouteShapeInvalid)?;
            if *locale_segment != expected {
                return Err(Kind::LocalePathMismatch);
            }
            rest
        }
        None => segments.as_slice(),
    };
    if pages.is_empty() || pages.len() > MAX_PAGE_SEGMENTS_V1 {
        return Err(Kind::RouteShapeInvalid);
    }
    if expected_locale.is_none() {
        let Some(first) = pages.first() else {
            return Err(Kind::RouteShapeInvalid);
        };
        if is_reserved_locale_first_segment(first, canonicalizer) {
            return Err(Kind::EntryPathInvalid);
        }
    }
    let mut total = 0_usize;
    for (index, segment) in pages.iter().enumerate() {
        if index != 0 {
            total = total.checked_add(1).ok_or(Kind::Overflow)?;
        }
        total = total
            .checked_add(check_page_segment(segment, context)?)
            .ok_or(Kind::Overflow)?;
    }
    if total > MAX_PAGE_TOKEN_SCALARS_V1 {
        return Err(Kind::RouteSegmentInvalid);
    }
    Ok(())
}

/// Appends one validated literal with its three derived keys.
///
/// The exact spelling is NFC; an insensitive claim gains both the full-fold compare key and the
/// root-lowercase canonical spelling; a sensitive or unlisted claim keeps the exact NFC key as its
/// compare key and gets no separate canonical spelling, because it must never be published in a
/// lowercased form.
fn push_literal(
    literals: &mut Vec<ValidatedRouteLiteralV1>,
    owner: &QualifiedOwnerV1,
    kind: RouteLiteralKindV1,
    intent: RouteComparisonIntentV1,
    authored: &str,
    location: &str,
    context: &UnicodeContextV1,
) {
    let exact = context.exact_spelling(authored);
    let (compare_key, canonical) = match intent {
        RouteComparisonIntentV1::PublicInsensitive => (
            context.insensitive_key(&exact),
            Some(context.canonical_spelling(&exact)),
        ),
        RouteComparisonIntentV1::PublicSensitive | RouteComparisonIntentV1::ExactUnlisted => {
            (exact.clone(), None)
        }
    };
    literals.push(ValidatedRouteLiteralV1 {
        owner: owner.clone(),
        kind,
        intent,
        ordinal: literals.len(),
        nfc: exact,
        canonical,
        compare_key,
        location: location.to_owned(),
    });
}

/// Validates every authored route literal of one accepted R21 snapshot and derives its keys.
///
/// The snapshot is the **only** input: there is no parameter for a policy, ledger, boolean, page set,
/// record or graph. The same manifest's accepted R22 policy is built exactly once, and every walked
/// representation and Page must have exactly one record there, in the same fully qualified order and
/// the same cardinality. Traversal follows the parsed Entity's authored containment order, so the
/// result's ordinals are deterministic for identical bytes.
///
/// A failure of any kind discards the whole candidate: no earlier acceptable row survives, no value is
/// normalized into acceptance and no alternate manifest is considered.
///
/// # Errors
///
/// Returns one [`RouteLiteralRefusalV1`] for a wrapped R22 policy failure, a
/// non-canonical/unsupported/duplicate authored locale, a locale-to-path mismatch, an unsafe or
/// malformed route shape, segment or encoding, an unlisted-consistency breach, a policy-membership
/// mismatch, an invalid alias or Page entry, or bounded overflow. Every refusal carries a fixed ASCII
/// token and a structural location only — never an authored path, locale or label.
pub fn validate_manifest_unicode_route_literals_v1(
    snapshot: &ManifestVisibilitySnapshotV1,
) -> Result<ValidatedManifestRouteLiteralsV1, RouteLiteralRefusalV1> {
    validate_route_literals_from_manifest_facts_v1(&ManifestSourceFactsV1 {
        entity: snapshot.parsed().entity(),
        ledger: snapshot.ledger(),
        page_count: snapshot.page_count(),
        representation_count: snapshot.representation_count(),
        source_digest: snapshot.manifest_sha256(),
        global_landing: snapshot.parsed().base().landing(),
    })
}

/// Runs the same N134 algorithm over one parsed source's shape-neutral facts.
///
/// Both manifest shapes reach the literals through this one body, so a 2.0.0 source cannot acquire a
/// second route-literal implementation and its keys are derived by exactly the accepted Unicode 18
/// profile. The facts carry the source digest, so the result is bound to this revision's bytes rather
/// than to an Entity identifier.
///
/// # Errors
///
/// Returns one [`RouteLiteralRefusalV1`] for the same causes as
/// [`validate_manifest_unicode_route_literals_v1`].
pub(crate) fn validate_route_literals_from_manifest_facts_v1(
    facts: &ManifestSourceFactsV1<'_>,
) -> Result<ValidatedManifestRouteLiteralsV1, RouteLiteralRefusalV1> {
    use RouteLiteralRefusalKindV1 as Kind;

    let policy = build_policy_from_manifest_facts_v1(facts).map_err(|refusal| {
        RouteLiteralRefusalV1::at(Kind::Policy(refusal.kind()), refusal.location())
    })?;

    let context = UnicodeContextV1::pinned();
    let canonicalizer = LocaleCanonicalizer::new_extended();

    let entity = facts.entity;
    let entity_id = entity.id().clone();
    let mut literals: Vec<ValidatedRouteLiteralV1> = Vec::new();
    let mut walked_representations: Vec<QualifiedOwnerV1> = Vec::new();
    let mut walked_pages: Vec<QualifiedOwnerV1> = Vec::new();

    for (facet_index, facet) in entity.facets().iter().enumerate() {
        let facet_id = facet.id().clone();
        for (site_index, site) in facet.sites().iter().enumerate() {
            let site_id = site.id().clone();
            let site_location = format!("entity.facets[{facet_index}].sites[{site_index}]");
            // The Site default is authored locale identity too, and is held to the same canonical,
            // region-qualified profile. It never invents a representation.
            let _site_default = authored_locale_identity(site.default_locale(), &canonicalizer)
                .map_err(|kind| {
                    RouteLiteralRefusalV1::at(kind, &format!("{site_location}.defaultLocale"))
                })?;
            for (page_index, page) in site.pages().iter().enumerate() {
                let page_location = format!("{site_location}.pages[{page_index}]");
                let page_owner = QualifiedOwnerV1::page(
                    entity_id.clone(),
                    facet_id.clone(),
                    site_id.clone(),
                    page.id().clone(),
                );
                let page_policy = policy.page(&page_owner).ok_or_else(|| {
                    RouteLiteralRefusalV1::at(Kind::PolicyMembershipMismatch, &page_location)
                })?;
                walked_pages.push(page_owner.clone());

                let mut page_locales: Vec<String> = Vec::new();
                for (representation_index, representation) in
                    page.representations().iter().enumerate()
                {
                    let representation_location =
                        format!("{page_location}.representations[{representation_index}]");
                    let locale_location = format!("{representation_location}.locale");
                    let locale = authored_locale_identity(representation.locale(), &canonicalizer)
                        .map_err(|kind| RouteLiteralRefusalV1::at(kind, &locale_location))?;
                    if page_locales.contains(&locale.key) {
                        return Err(RouteLiteralRefusalV1::at(
                            Kind::LocaleDuplicate,
                            &locale_location,
                        ));
                    }
                    page_locales.push(locale.key);

                    let owner = QualifiedOwnerV1::representation(
                        entity_id.clone(),
                        facet_id.clone(),
                        site_id.clone(),
                        page.id().clone(),
                        LocaleKeyV1::from_already_canonical(representation.locale()).map_err(
                            |_| RouteLiteralRefusalV1::at(Kind::LocaleInvalid, &locale_location),
                        )?,
                    );
                    let representation_policy = policy.representation(&owner).ok_or_else(|| {
                        RouteLiteralRefusalV1::at(
                            Kind::PolicyMembershipMismatch,
                            &representation_location,
                        )
                    })?;
                    walked_representations.push(owner.clone());

                    let path_location = format!("{representation_location}.route.path");
                    let path = representation.route().path();
                    check_authored_path(path, Some(&locale.path), &context, &canonicalizer)
                        .map_err(|kind| RouteLiteralRefusalV1::at(kind, &path_location))?;
                    push_literal(
                        &mut literals,
                        &owner,
                        RouteLiteralKindV1::Canonical,
                        representation_policy.comparison(),
                        path,
                        &path_location,
                        &context,
                    );

                    for (alias_index, alias) in representation.route().aliases().iter().enumerate()
                    {
                        let alias_location =
                            format!("{representation_location}.route.aliases[{alias_index}]");
                        // R22 already refuses this; the literal preflight re-states it so a policy and
                        // a literal set can never disagree about unlisted discoverability.
                        if representation_policy.comparison()
                            == RouteComparisonIntentV1::ExactUnlisted
                        {
                            return Err(RouteLiteralRefusalV1::at(
                                Kind::UnlistedPolicyInconsistent,
                                &alias_location,
                            ));
                        }
                        check_authored_path(
                            alias.path(),
                            Some(&locale.path),
                            &context,
                            &canonicalizer,
                        )
                        .map_err(|_| {
                            RouteLiteralRefusalV1::at(Kind::AliasInvalid, &alias_location)
                        })?;
                        let intent = match alias.case_matching() {
                            Some(DeclaredCaseMatching::Sensitive) => {
                                RouteComparisonIntentV1::PublicSensitive
                            }
                            Some(DeclaredCaseMatching::Insensitive) | None => {
                                RouteComparisonIntentV1::PublicInsensitive
                            }
                        };
                        push_literal(
                            &mut literals,
                            &owner,
                            RouteLiteralKindV1::Alias,
                            intent,
                            alias.path(),
                            &alias_location,
                            &context,
                        );
                    }
                }

                let authored_entries = page.entry_paths();
                let entry_location = format!("{page_location}.entryPaths");
                if !authored_entries.is_empty() {
                    if page_policy.public_representation_count() == 0 {
                        return Err(RouteLiteralRefusalV1::at(
                            Kind::UnlistedPolicyInconsistent,
                            &entry_location,
                        ));
                    }
                    if page_policy.entry_paths().count() != authored_entries.len() {
                        return Err(RouteLiteralRefusalV1::at(
                            Kind::PolicyMembershipMismatch,
                            &entry_location,
                        ));
                    }
                }
                for (entry_index, entry) in authored_entries.iter().enumerate() {
                    let item_location = format!("{entry_location}[{entry_index}]");
                    check_authored_path(entry, None, &context, &canonicalizer).map_err(|_| {
                        RouteLiteralRefusalV1::at(Kind::EntryPathInvalid, &item_location)
                    })?;
                    // An entry is preference-dependent and locale-less, so the public default is the
                    // only honest intent: no per-claim case policy can be authored on `entryPaths`.
                    push_literal(
                        &mut literals,
                        &page_owner,
                        RouteLiteralKindV1::PageEntry,
                        RouteComparisonIntentV1::PublicInsensitive,
                        entry,
                        &item_location,
                        &context,
                    );
                }
            }
        }
    }

    // Every policy record must correspond to exactly one walked fully qualified owner, in the same
    // order: no missing record, no extra record, no substitute owner and no partial set.
    let policy_representations: Vec<&QualifiedOwnerV1> = policy
        .representations()
        .iter()
        .map(|record| record.owner())
        .collect();
    let policy_pages: Vec<&QualifiedOwnerV1> =
        policy.pages().iter().map(|record| record.owner()).collect();
    if walked_representations
        .iter()
        .collect::<Vec<&QualifiedOwnerV1>>()
        != policy_representations
        || walked_pages.iter().collect::<Vec<&QualifiedOwnerV1>>() != policy_pages
        || walked_representations.len() != facts.representation_count
        || walked_pages.len() != facts.page_count
    {
        return Err(RouteLiteralRefusalV1::at(
            Kind::PolicyMembershipMismatch,
            "entity",
        ));
    }

    Ok(ValidatedManifestRouteLiteralsV1 {
        manifest_sha256: facts.source_digest.clone(),
        literals,
    })
}
