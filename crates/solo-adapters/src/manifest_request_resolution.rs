//! The pure, transport-neutral request resolver over **one** immutable validated 2.0.0 Site snapshot.
//!
//! This module turns a trusted, already-adapter-normalized request into a typed outcome: a resolved
//! representation with its canonical URL, a permanent or temporary redirect to one, or a closed refusal.
//! It is the first thing in this project that *decides* anything about a request, so its boundaries are
//! stated rather than implied.
//!
//! # What it is, and what it is not
//!
//! It is a pure function of two values: the digest-bound [`IntegratedSiteSnapshotV1`] and a
//! [`TrustedRequestV1`]. It reads no file, opens no socket, resolves no DNS name, consults no clock, holds
//! no handle and mutates no global. It is **not** an HTTP server, a listener, a renderer, a cache, a
//! publisher or a deployment: it produces no bytes on a wire, and every authority claim on its results is
//! a constant `false`.
//!
//! # Authority comes only from the adapter, never from a header
//!
//! The scheme, host and port of a [`TrustedRequestV1`] are supplied by the adapter that terminated the
//! connection. Nothing here reads a `Host`, `X-Forwarded-Host` or `Forwarded` value, and there is no API
//! to inject one, so an untrusted forwarding header cannot create authority. A valid origin that no
//! binding claims is refused as misdirected rather than falling back to a default Site.
//!
//! # One controlled decoding boundary
//!
//! The request path is percent-decoded **exactly once**, byte by byte, and then UTF-8 validated. The
//! boundary refuses — with a distinct token for each — a malformed escape, invalid UTF-8, an encoded
//! delimiter (`%2F`, `%5C`), a backslash, a `.`/`..` segment, and a decoded control character. Nothing is
//! decoded twice, so an encoded `%252F` becomes the literal text `%2F` and is never re-read as a
//! separator. Everything else that is well-formed but is simply not a route of this Site is a
//! **not-found**: the split between "malformed" and "missing" is encoding versus matching, never taste.
//!
//! # Locale is negotiated separately from matching
//!
//! A Page route is matched by its Unicode route keys — NFC and full fold, or exact — and *then* a locale
//! is chosen for it. The two are never conflated: `locale negotiation` is not part of a route's identity.
//! Only a locale-less Page entry consults a preference, and the ladder is exactly the authored one: an
//! explicit full-locale URL wins, then the saved preference, then the accepted-language preference through
//! the Site's **declared** mapping table, then the Site default. There is no geographic, sibling or
//! language-prefix inference; a preference the Site does not declare selects nothing. A Page's declared
//! missing-translation policy governs the last rung — `default` serves the Site default, `locale` names one
//! full locale of the same Page, and `strict` reports not-found — but a request that expressed **no**
//! preference is not a missing translation, so it still receives the default.
//!
//! # Unlisted content stays unadvertised
//!
//! An unlisted representation resolves only from its own exact authorized path. It is never a locale
//! candidate, never an entry target, never a redirect destination and never a canonical URL produced for
//! another request: if a correction would have to advertise one, the request is refused as not found
//! instead.

use std::collections::BTreeMap;

use solo_domain::{LocaleKeyV1, QualifiedOwnerV1};

use crate::manifest_route_bidi::BidiClassV1;
use crate::manifest_route_ledger::{
    RouteClaimKindV1, RouteClaimLedgerV1, RouteClaimV1, RouteLedgerRefusalV1,
    build_route_claim_ledger_v1,
};
use crate::manifest_site_addressing::{
    CanonicalHostV1, SiteAddressSchemeV1, SiteBaseAddressV1, ValidatedSiteAddressIndexV1,
    ValidatedSiteBindingV1, canonicalize_host_v1,
};
use crate::manifest_site_snapshot::IntegratedSiteSnapshotV1;
use crate::manifest_unicode_route_literals::{MAX_PAGE_SEGMENTS_V1, pinned_fold_key_v1};

/// The resolution profile this module implements, as a stable token.
pub const REQUEST_RESOLUTION_PROFILE_V1: &str = "transport-neutral-request-resolution-v1";

/// The most path segments one request target may carry.
///
/// A Site prefix uses at most [`crate::manifest_site_addressing::MAX_SITE_PREFIX_SEGMENTS_V1`] segments
/// and a Page route at most [`MAX_PAGE_SEGMENTS_V1`]; the sum plus one is the widest path this contract
/// can ever resolve, so a longer target is refused before any matching work is done.
pub const MAX_REQUEST_SEGMENTS_V1: usize =
    crate::manifest_site_addressing::MAX_SITE_PREFIX_SEGMENTS_V1 + MAX_PAGE_SEGMENTS_V1 + 1;

/// The request method, reduced to the closed set this boundary can answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestMethodV1 {
    /// `GET`.
    Get,
    /// `HEAD`, which resolves exactly like `GET` and carries no body.
    Head,
    /// Anything else, refused as an unsupported method rather than guessed at.
    Other,
}

impl RequestMethodV1 {
    /// Classifies one method token, case-insensitively as the protocol requires.
    #[must_use]
    pub fn from_token(token: &str) -> Self {
        if token.eq_ignore_ascii_case("get") {
            Self::Get
        } else if token.eq_ignore_ascii_case("head") {
            Self::Head
        } else {
            Self::Other
        }
    }

    /// The stable token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Get => "get",
            Self::Head => "head",
            Self::Other => "other",
        }
    }

    /// Whether this boundary can answer the method at all.
    #[must_use]
    pub const fn is_supported(self) -> bool {
        matches!(self, Self::Get | Self::Head)
    }
}

/// One request the adapter has already normalized, and nothing else.
///
/// The authority is the one the adapter proved by terminating the connection. `host` is the host spelling
/// the adapter produced, with brackets kept for an IPv6 literal; it is canonicalized here through the
/// **same** pinned profile every authored base goes through, so two spellings of one host are one authority
/// and never two. `port` is the effective port, with the scheme default already applied by the adapter for
/// a request that carried none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedRequestV1 {
    scheme: SiteAddressSchemeV1,
    host: String,
    port: u16,
    method: RequestMethodV1,
    raw_path: String,
    accept_language: Option<String>,
    saved_locale_preference: Option<String>,
}

impl TrustedRequestV1 {
    /// One trusted request.
    ///
    /// `raw_path` is the request target's path **as received**, still percent-encoded, and may be empty for
    /// a request that carried no path. `accept_language` is the raw `Accept-Language` field value when the
    /// adapter forwarded one, and `saved_locale_preference` is the locale the caller already resolved from
    /// its own Site-scoped preference store — this boundary never reads a cookie or a store itself.
    #[must_use]
    pub fn new(
        scheme: SiteAddressSchemeV1,
        host: impl Into<String>,
        port: u16,
        method: RequestMethodV1,
        raw_path: impl Into<String>,
        accept_language: Option<String>,
        saved_locale_preference: Option<String>,
    ) -> Self {
        Self {
            scheme,
            host: host.into(),
            port,
            method,
            raw_path: raw_path.into(),
            accept_language,
            saved_locale_preference,
        }
    }

    /// A `GET` request on `https`.
    #[must_use]
    pub fn get(host: impl Into<String>, port: u16, raw_path: impl Into<String>) -> Self {
        Self::new(
            SiteAddressSchemeV1::Https,
            host,
            port,
            RequestMethodV1::Get,
            raw_path,
            None,
            None,
        )
    }

    /// The same request carrying one `Accept-Language` field value.
    #[must_use]
    pub fn with_accept_language(mut self, field: impl Into<String>) -> Self {
        self.accept_language = Some(field.into());
        self
    }

    /// The same request carrying one already-resolved saved locale preference.
    #[must_use]
    pub fn with_saved_locale(mut self, locale: impl Into<String>) -> Self {
        self.saved_locale_preference = Some(locale.into());
        self
    }

    /// The same request with another method.
    #[must_use]
    pub fn with_method(mut self, method: RequestMethodV1) -> Self {
        self.method = method;
        self
    }

    /// The trusted scheme.
    #[must_use]
    pub const fn scheme(&self) -> SiteAddressSchemeV1 {
        self.scheme
    }

    /// The trusted host spelling.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The effective port.
    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// The request method.
    #[must_use]
    pub const fn method(&self) -> RequestMethodV1 {
        self.method
    }

    /// The received path, still percent-encoded.
    #[must_use]
    pub fn raw_path(&self) -> &str {
        &self.raw_path
    }

    /// The `Accept-Language` field value, when the adapter forwarded one.
    #[must_use]
    pub fn accept_language(&self) -> Option<&str> {
        self.accept_language.as_deref()
    }

    /// The saved locale preference, when the caller resolved one.
    #[must_use]
    pub fn saved_locale_preference(&self) -> Option<&str> {
        self.saved_locale_preference.as_deref()
    }
}

/// Why a request was refused, as a closed set with one token each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestRefusalKindV1 {
    /// The trusted host could not be canonicalized at all.
    MalformedAuthority,
    /// The authority is a valid origin, but no binding claims it.
    UnknownAuthority,
    /// The method is neither `GET` nor `HEAD`.
    MethodNotAllowed,
    /// The path did not begin with `/`.
    PathNotAbsolute,
    /// The path carried more segments than any declared route can.
    PathTooLong,
    /// A `%` escape was incomplete or not hexadecimal.
    MalformedPercentEncoding,
    /// The decoded bytes were not UTF-8.
    InvalidUtf8,
    /// An escaped `/` or `\`, which would change how the path is split.
    EncodedDelimiter,
    /// A literal backslash, which is a separator to some clients and not to others.
    BackslashForbidden,
    /// A `.` or `..` segment.
    DotSegmentForbidden,
    /// A decoded C0, DEL or C1 control character.
    ControlCharacter,
    /// No route of the bound Site matches the path.
    NoRoute,
    /// A preference-dependent entry with no eligible public representation.
    NoEligibleRepresentation,
    /// A correction would have had to advertise an unlisted representation.
    UnlistedNotAdvertised,
    /// More than one claim matched, which the accepted ledger proves unreachable.
    AmbiguousRoute,
}

impl RequestRefusalKindV1 {
    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::MalformedAuthority => "malformed-authority",
            Self::UnknownAuthority => "unknown-authority",
            Self::MethodNotAllowed => "method-not-allowed",
            Self::PathNotAbsolute => "path-not-absolute",
            Self::PathTooLong => "path-too-long",
            Self::MalformedPercentEncoding => "malformed-percent-encoding",
            Self::InvalidUtf8 => "invalid-utf8",
            Self::EncodedDelimiter => "encoded-delimiter",
            Self::BackslashForbidden => "backslash-forbidden",
            Self::DotSegmentForbidden => "dot-segment-forbidden",
            Self::ControlCharacter => "control-character",
            Self::NoRoute => "no-route",
            Self::NoEligibleRepresentation => "no-eligible-representation",
            Self::UnlistedNotAdvertised => "unlisted-not-advertised",
            Self::AmbiguousRoute => "ambiguous-route",
        }
    }

    /// The status this refusal stands for.
    #[must_use]
    pub const fn status(self) -> ResolutionStatusV1 {
        match self {
            Self::UnknownAuthority => ResolutionStatusV1::MisdirectedRequest,
            Self::MethodNotAllowed => ResolutionStatusV1::MethodNotAllowed,
            Self::MalformedAuthority
            | Self::PathNotAbsolute
            | Self::PathTooLong
            | Self::MalformedPercentEncoding
            | Self::InvalidUtf8
            | Self::EncodedDelimiter
            | Self::BackslashForbidden
            | Self::DotSegmentForbidden
            | Self::ControlCharacter => ResolutionStatusV1::BadRequest,
            Self::NoRoute
            | Self::NoEligibleRepresentation
            | Self::UnlistedNotAdvertised
            | Self::AmbiguousRoute => ResolutionStatusV1::NotFound,
        }
    }
}

/// The status one resolution stands for, before any protocol rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionStatusV1 {
    /// The representation is served at the address that was requested.
    Ok,
    /// A stable correction: an alias, or a spelling that is not the canonical one.
    PermanentRedirect,
    /// A preference-dependent destination: an entry, or a locale the preference chose.
    TemporaryRedirect,
    /// The request itself was malformed.
    BadRequest,
    /// No route of the bound Site matches.
    NotFound,
    /// The authority is valid but not bound to any Site of this Entity.
    MisdirectedRequest,
    /// The method is not supported by this boundary.
    MethodNotAllowed,
}

impl ResolutionStatusV1 {
    /// The numeric status, for a caller that renders one.
    #[must_use]
    pub const fn code(self) -> u16 {
        match self {
            Self::Ok => 200,
            Self::PermanentRedirect => 308,
            Self::TemporaryRedirect => 302,
            Self::BadRequest => 400,
            Self::NotFound => 404,
            Self::MisdirectedRequest => 421,
            Self::MethodNotAllowed => 405,
        }
    }

    /// The stable token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::PermanentRedirect => "permanent-redirect",
            Self::TemporaryRedirect => "temporary-redirect",
            Self::BadRequest => "bad-request",
            Self::NotFound => "not-found",
            Self::MisdirectedRequest => "misdirected-request",
            Self::MethodNotAllowed => "method-not-allowed",
        }
    }
}

/// One input a resolution actually consulted, for `Vary`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VaryFieldV1 {
    /// The trusted authority.
    Authority,
    /// The request path.
    Path,
    /// The `Accept-Language` field value.
    AcceptLanguage,
    /// The caller's saved locale preference.
    SavedPreference,
}

impl VaryFieldV1 {
    /// The stable token, which is also the field name a response would name.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Authority => "authority",
            Self::Path => "path",
            Self::AcceptLanguage => "accept-language",
            Self::SavedPreference => "saved-preference",
        }
    }
}

/// The cache and `Vary` intent of one resolution.
///
/// It is derived from the inputs that were **actually** consulted, and from nothing else: a resolution that
/// never looked at a preference does not vary on one, and one that did is not shareable. This is intent, not
/// a cache directive the caller must obey, and it invents no policy the contract does not state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheIntentV1 {
    shareable: bool,
    permanent: bool,
    vary: Vec<VaryFieldV1>,
}

impl CacheIntentV1 {
    /// Whether a shared cache may store this resolution.
    #[must_use]
    pub const fn is_shareable(&self) -> bool {
        self.shareable
    }

    /// Whether the answer is permanently cacheable (a stable correction) rather than momentary.
    #[must_use]
    pub const fn is_permanent(&self) -> bool {
        self.permanent
    }

    /// The inputs this answer depends on, in a fixed order and without duplicates.
    #[must_use]
    pub fn vary(&self) -> &[VaryFieldV1] {
        &self.vary
    }

    /// Whether the given input was consulted.
    #[must_use]
    pub fn varies_on(&self, field: VaryFieldV1) -> bool {
        self.vary.contains(&field)
    }
}

/// One resolved representation: the exact qualified owner and the canonical URL it is served at.
#[derive(Clone, PartialEq, Eq)]
pub struct ResolvedRepresentationV1 {
    owner: QualifiedOwnerV1,
    canonical_url: String,
    unlisted: bool,
}

impl ResolvedRepresentationV1 {
    /// The fully qualified owner: Entity, Facet, Site, Page **and** locale.
    #[must_use]
    pub const fn owner(&self) -> &QualifiedOwnerV1 {
        &self.owner
    }

    /// The canonical URL, built from the bound canonical address and this representation's own route.
    #[must_use]
    pub fn canonical_url(&self) -> &str {
        &self.canonical_url
    }

    /// Whether this representation is unlisted, and therefore reachable only by this exact URL.
    #[must_use]
    pub const fn is_unlisted(&self) -> bool {
        self.unlisted
    }
}

impl std::fmt::Debug for ResolvedRepresentationV1 {
    /// Redacts the URL: only typed facts are shown, so a log cannot leak an authored route.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ResolvedRepresentationV1")
            .field("owner", &self.owner)
            .field("unlisted", &self.unlisted)
            .finish_non_exhaustive()
    }
}

/// What the caller does with one resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolutionIntentV1 {
    /// Serve the representation found at the requested address, which is its canonical URL.
    Serve(ResolvedRepresentationV1),
    /// Send the client to another address.
    Redirect {
        /// The absolute URL the client must request next.
        location: String,
        /// The representation the correction leads to, when the location names one.
        representation: Option<ResolvedRepresentationV1>,
        /// Whether the correction is stable (`true`, a 308) or preference-dependent (`false`, a 302).
        permanent: bool,
    },
    /// Refuse, naming the closed reason.
    Refuse(RequestRefusalKindV1),
}

/// One complete, inert resolution of one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestResolutionV1 {
    status: ResolutionStatusV1,
    intent: ResolutionIntentV1,
    cache: CacheIntentV1,
}

impl RequestResolutionV1 {
    /// The status this resolution stands for.
    #[must_use]
    pub const fn status(&self) -> ResolutionStatusV1 {
        self.status
    }

    /// The numeric status, for a caller that renders one.
    #[must_use]
    pub const fn code(&self) -> u16 {
        self.status.code()
    }

    /// What the caller does with it.
    #[must_use]
    pub const fn intent(&self) -> &ResolutionIntentV1 {
        &self.intent
    }

    /// The resolved representation, when the answer names one.
    #[must_use]
    pub fn representation(&self) -> Option<&ResolvedRepresentationV1> {
        match &self.intent {
            ResolutionIntentV1::Serve(representation) => Some(representation),
            ResolutionIntentV1::Redirect { representation, .. } => representation.as_ref(),
            ResolutionIntentV1::Refuse(_) => None,
        }
    }

    /// The URL this answer names: the served URL, or the redirect target.
    #[must_use]
    pub fn location(&self) -> Option<&str> {
        match &self.intent {
            ResolutionIntentV1::Serve(representation) => Some(representation.canonical_url()),
            ResolutionIntentV1::Redirect { location, .. } => Some(location),
            ResolutionIntentV1::Refuse(_) => None,
        }
    }

    /// The refusal, when the answer refuses.
    #[must_use]
    pub const fn refusal(&self) -> Option<RequestRefusalKindV1> {
        match &self.intent {
            ResolutionIntentV1::Refuse(kind) => Some(*kind),
            _ => None,
        }
    }

    /// The cache and `Vary` intent.
    #[must_use]
    pub const fn cache(&self) -> &CacheIntentV1 {
        &self.cache
    }

    /// Whether anything here authorizes publication. Always `false`.
    #[must_use]
    pub const fn is_publication_authorized(&self) -> bool {
        false
    }

    /// Whether this answer is an HTTP response. Always `false`: the caller renders one.
    #[must_use]
    pub const fn is_http_response(&self) -> bool {
        false
    }
}

/// One bound base address inside the resolver: a Site's canonical base, or one of its aliases.
#[derive(Debug, Clone, PartialEq, Eq)]
struct OriginBindingV1 {
    /// The Facet that owns the Site.
    facet: solo_domain::FacetIdV1,
    /// The Site that owns the base.
    site: solo_domain::SiteIdV1,
    /// The base address itself, prefix applied exactly once.
    base: SiteBaseAddressV1,
    /// Whether this base is an alias rather than the Site's canonical base.
    is_alias: bool,
}

/// One canonical route of one representation: the locale it serves and the path it answers on.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RouteEntryV1 {
    /// The locale this representation serves.
    locale: LocaleKeyV1,
    /// The accepted canonical path, prefix included, in the spelling a canonical URL uses.
    path: String,
    /// Whether this representation is unlisted: reachable only by this exact path.
    unlisted: bool,
}

/// One Page of one Site, reduced to the facts a locale decision needs.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PageViewV1 {
    /// The Page's declared missing-translation policy.
    missing_translation: crate::publication_manifest::DeclaredMissingTranslation,
    /// Every representation the Page declares that has a canonical route, in authored order.
    routes: Vec<RouteEntryV1>,
}

impl PageViewV1 {
    /// The canonical route of one locale, if this Page declares one.
    fn route(&self, locale: &str) -> Option<&RouteEntryV1> {
        self.routes
            .iter()
            .find(|route| route.locale.as_str() == locale)
    }
}

/// One Site of the snapshot, reduced to the facts resolution needs.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SiteViewV1 {
    /// The Site's canonical base.
    canonical: SiteBaseAddressV1,
    /// The Site's declared default locale, as authored.
    default_locale: String,
    /// The Site's declared request-preference to authored-locale mappings, in authored order.
    language_preferences: Vec<(String, String)>,
    /// The Site's entry preference, when a binding declared one.
    landing: Option<solo_domain::PageIdV1>,
    /// Every route claim of this Site, in ledger order.
    claims: Vec<RouteClaimV1>,
    /// The Site's Pages by identifier.
    pages: BTreeMap<String, PageViewV1>,
}

/// The pure request resolver of one immutable snapshot.
///
/// It is built from the snapshot alone — there is no parameter for a ledger, an address index or a locale
/// table — and the ledger it holds is the one the snapshot derives, so a resolver can never answer from a
/// claim set that belongs to another revision. `resolve` is total: every request produces a typed
/// [`RequestResolutionV1`], and a caller that cannot build a resolver has no request path at all.
#[derive(Debug)]
pub struct RequestResolverV1 {
    snapshot: IntegratedSiteSnapshotV1,
    ledger: RouteClaimLedgerV1,
    origins: BTreeMap<String, Vec<OriginBindingV1>>,
    sites: BTreeMap<(String, String), SiteViewV1>,
}

impl RequestResolverV1 {
    /// Builds the resolver over one snapshot, deriving every lookup from that snapshot's own bytes.
    ///
    /// # Errors
    ///
    /// Returns the accepted ledger's refusal when the snapshot's claims do not form one consistent route
    /// set. A resolver is never built from a refused ledger, so no request can be answered from one.
    pub fn new(snapshot: &IntegratedSiteSnapshotV1) -> Result<Self, RouteLedgerRefusalV1> {
        let ledger = build_route_claim_ledger_v1(snapshot)?;
        let sites = build_site_views(snapshot, &ledger);
        let origins = build_origin_bindings(snapshot.addresses());
        Ok(Self {
            snapshot: snapshot.clone(),
            ledger,
            origins,
            sites,
        })
    }

    /// The checked SHA-256 of the source revision every answer is derived from.
    #[must_use]
    pub fn source_digest(&self) -> String {
        self.snapshot.source_digest()
    }

    /// The route-claim ledger this resolver answers from.
    #[must_use]
    pub const fn ledger(&self) -> &RouteClaimLedgerV1 {
        &self.ledger
    }

    /// How many distinct origins carry a claim.
    #[must_use]
    pub fn origin_count(&self) -> usize {
        self.origins.len()
    }

    /// How many Sites the resolver can answer for.
    #[must_use]
    pub fn site_count(&self) -> usize {
        self.sites.len()
    }

    /// Whether anything here serves HTTP. Always `false`: the caller renders a response.
    #[must_use]
    pub const fn serves_http(&self) -> bool {
        false
    }

    /// Whether anything here authorizes publication. Always `false`.
    #[must_use]
    pub const fn is_publication_authorized(&self) -> bool {
        false
    }
}

/// Indexes every canonical and alias base of the address index by its normalized origin.
///
/// One origin may carry several Sites with disjoint prefixes, so the value is the list of bases that claim
/// that origin; a path then selects the one base whose prefix it starts with.
fn build_origin_bindings(
    addresses: &ValidatedSiteAddressIndexV1,
) -> BTreeMap<String, Vec<OriginBindingV1>> {
    let mut origins: BTreeMap<String, Vec<OriginBindingV1>> = BTreeMap::new();
    for binding in addresses.bindings() {
        push_origin(&mut origins, binding, binding.canonical(), false);
        for alias in binding.aliases() {
            push_origin(&mut origins, binding, alias, true);
        }
    }
    origins
}

/// Adds one base of one binding under its own origin.
fn push_origin(
    origins: &mut BTreeMap<String, Vec<OriginBindingV1>>,
    binding: &ValidatedSiteBindingV1,
    base: &SiteBaseAddressV1,
    is_alias: bool,
) {
    origins
        .entry(base.origin_key())
        .or_default()
        .push(OriginBindingV1 {
            facet: binding.owner().facet().clone(),
            site: binding.owner().site().clone(),
            base: base.clone(),
            is_alias,
        });
}

/// The non-empty segments of one already-validated path, exactly as the ledger builds them.
fn path_segments(path: &str) -> Vec<&str> {
    path.split('/')
        .filter(|segment| !segment.is_empty())
        .collect()
}

/// Percent-encodes one decoded path for a URL, deterministically.
///
/// Only the unreserved set (`ALPHA` / `DIGIT` / `-` `.` `_` `~`) stays literal; every other byte becomes an
/// uppercase `%XX` escape, including the non-ASCII UTF-8 bytes a localized route carries. The result is a
/// pure function of the input, so two runs can never produce two spellings for one route.
fn encode_path(path: &str) -> String {
    let mut encoded = String::with_capacity(path.len() + 8);
    for (index, segment) in path.split('/').enumerate() {
        if index > 0 {
            encoded.push('/');
        }
        for byte in segment.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                encoded.push(char::from(byte));
            } else {
                let high = char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0');
                let low = char::from_digit(u32::from(byte & 0x0F), 16).unwrap_or('0');
                encoded.push('%');
                encoded.push(high.to_ascii_uppercase());
                encoded.push(low.to_ascii_uppercase());
            }
        }
    }
    if path.starts_with('/') && !encoded.starts_with('/') {
        format!("/{encoded}")
    } else {
        encoded
    }
}

/// The canonical URL of one route: the bound canonical origin plus its percent-encoded path.
///
/// The Site prefix is already part of the accepted canonical path, so it is applied **exactly once**, here
/// and nowhere else.
fn canonical_url(base: &SiteBaseAddressV1, path: &str) -> String {
    format!("{}{}", base.origin_key(), encode_path(path))
}

/// Builds one view per bound Site: its base, its declared locale policy, its routes and its Pages.
fn build_site_views(
    snapshot: &IntegratedSiteSnapshotV1,
    ledger: &RouteClaimLedgerV1,
) -> BTreeMap<(String, String), SiteViewV1> {
    // Every representation's canonical route, keyed by the fully qualified owner. The stored spelling is the
    // one a canonical URL must use: the accepted lowercase form for an insensitive claim, the authored
    // spelling for an exact-only one.
    let mut routes: BTreeMap<(String, String, String, String), Vec<RouteEntryV1>> = BTreeMap::new();
    let mut claims: BTreeMap<(String, String), Vec<RouteClaimV1>> = BTreeMap::new();
    for claim in ledger.claims() {
        let owner = claim.owner();
        let (Some(facet), Some(site)) = (owner.facet_id(), owner.site_id()) else {
            continue;
        };
        claims
            .entry((facet.as_str().to_owned(), site.as_str().to_owned()))
            .or_default()
            .push(claim.clone());
        if claim.kind() != RouteClaimKindV1::CanonicalRoute {
            continue;
        }
        let (Some(page), Some(locale)) = (owner.page_id(), owner.locale()) else {
            continue;
        };
        routes
            .entry((
                facet.as_str().to_owned(),
                site.as_str().to_owned(),
                page.as_str().to_owned(),
                locale.as_str().to_owned(),
            ))
            .or_default()
            .push(RouteEntryV1 {
                locale: locale.clone(),
                path: claim
                    .canonical_path()
                    .unwrap_or(claim.exact_path())
                    .to_owned(),
                unlisted: claim.intent().is_unlisted(),
            });
    }

    let mut views: BTreeMap<(String, String), SiteViewV1> = BTreeMap::new();
    for binding in snapshot.addresses().bindings() {
        let facet = binding.owner().facet().as_str().to_owned();
        let site = binding.owner().site().as_str().to_owned();
        let mut pages: BTreeMap<String, PageViewV1> = BTreeMap::new();
        let mut default_locale = String::new();
        let mut language_preferences: Vec<(String, String)> = Vec::new();
        for declared_facet in snapshot.candidate().entity().facets() {
            if declared_facet.id().as_str() != facet {
                continue;
            }
            for declared_site in declared_facet.sites() {
                if declared_site.id().as_str() != site {
                    continue;
                }
                default_locale = declared_site.default_locale().to_owned();
                language_preferences = declared_site.language_preferences().to_vec();
                for declared_page in declared_site.pages() {
                    let page_id = declared_page.id().as_str().to_owned();
                    let mut page_routes: Vec<RouteEntryV1> = Vec::new();
                    for declared in declared_page.representations() {
                        let Some(entries) = routes.get(&(
                            facet.clone(),
                            site.clone(),
                            page_id.clone(),
                            declared.locale().to_owned(),
                        )) else {
                            continue;
                        };
                        page_routes.extend(entries.iter().cloned());
                    }
                    pages.insert(
                        page_id,
                        PageViewV1 {
                            missing_translation: declared_page.missing_translation().clone(),
                            routes: page_routes,
                        },
                    );
                }
            }
        }
        views.insert(
            (facet.clone(), site.clone()),
            SiteViewV1 {
                canonical: binding.canonical().clone(),
                default_locale,
                language_preferences,
                landing: binding.landing().cloned(),
                claims: claims.remove(&(facet, site)).unwrap_or_default(),
                pages,
            },
        );
    }
    views
}

/// Decodes one received request path, exactly once, into its segments.
///
/// This is the whole of the controlled decoding boundary. An escape is consumed character by character and
/// never re-examined, so `%252F` becomes the two characters `%2F` and is **not** a separator. A decoded `/`
/// or `\` is refused rather than silently re-splitting the path, a decoded control is refused rather than
/// being matched against nothing, and a `.` or `..` segment is refused because the request would otherwise
/// mean a different address than the one the client typed.
///
/// A path that is well formed but is simply not a route — a space, a `+`, a trailing slash, an empty inner
/// segment — is *not* refused here: it decodes, matches nothing and becomes a not-found, which is the one
/// honest answer for it.
fn decode_request_path(raw: &str) -> Result<Vec<String>, RequestRefusalKindV1> {
    if raw.is_empty() || raw == "/" {
        return Ok(Vec::new());
    }
    let Some(body) = raw.strip_prefix('/') else {
        return Err(RequestRefusalKindV1::PathNotAbsolute);
    };
    let pieces: Vec<&str> = body.split('/').collect();
    if pieces.len() > MAX_REQUEST_SEGMENTS_V1 {
        return Err(RequestRefusalKindV1::PathTooLong);
    }
    let mut segments: Vec<String> = Vec::with_capacity(pieces.len());
    for piece in pieces {
        let mut bytes: Vec<u8> = Vec::with_capacity(piece.len());
        let mut characters = piece.chars();
        while let Some(scalar) = characters.next() {
            if scalar != '%' {
                if scalar == '\\' {
                    return Err(RequestRefusalKindV1::BackslashForbidden);
                }
                let mut buffer = [0_u8; 4];
                bytes.extend_from_slice(scalar.encode_utf8(&mut buffer).as_bytes());
                continue;
            }
            let mut hex = String::with_capacity(2);
            for _ in 0..2 {
                let Some(digit) = characters.next() else {
                    return Err(RequestRefusalKindV1::MalformedPercentEncoding);
                };
                if !digit.is_ascii_hexdigit() {
                    return Err(RequestRefusalKindV1::MalformedPercentEncoding);
                }
                hex.push(digit);
            }
            let Ok(value) = u8::from_str_radix(&hex, 16) else {
                return Err(RequestRefusalKindV1::MalformedPercentEncoding);
            };
            if value == b'/' || value == b'\\' {
                return Err(RequestRefusalKindV1::EncodedDelimiter);
            }
            bytes.push(value);
        }
        let Ok(decoded) = String::from_utf8(bytes) else {
            return Err(RequestRefusalKindV1::InvalidUtf8);
        };
        if decoded.chars().any(is_request_control) {
            return Err(RequestRefusalKindV1::ControlCharacter);
        }
        if decoded == "." || decoded == ".." {
            return Err(RequestRefusalKindV1::DotSegmentForbidden);
        }
        segments.push(decoded);
    }
    Ok(segments)
}

/// Whether one decoded character is a control or a format character that must never reach route matching.
///
/// C0, DEL and C1 are the classes that can terminate a field early or rewrite a terminal. The format classes
/// come from the **pinned** bidi data rather than from a handwritten table: `BN`, the embeddings, overrides and
/// isolates (`LRE`, `RLE`, `LRO`, `RLO`, `PDF`, `LRI`, `RLI`, `FSI`, `PDI`) are exactly the characters that can
/// make a logged path read as a different one. None of them can appear in a validated route literal, so
/// refusing them here removes a whole class of disagreement between what a log shows and what was matched.
fn is_request_control(scalar: char) -> bool {
    let value = u32::from(scalar);
    if value <= 0x1F || value == 0x7F || (0x80..=0x9F).contains(&value) {
        return true;
    }
    matches!(
        crate::manifest_route_bidi::bidi_class_v1(scalar),
        BidiClassV1::Bn
            | BidiClassV1::Lre
            | BidiClassV1::Rle
            | BidiClassV1::Lro
            | BidiClassV1::Rlo
            | BidiClassV1::Pdf
            | BidiClassV1::Lri
            | BidiClassV1::Rli
            | BidiClassV1::Fsi
            | BidiClassV1::Pdi
    )
}

/// The origin key of one trusted authority, computed exactly as [`SiteBaseAddressV1::origin_key`] does.
///
/// The default port never appears, because the accepted address model collapses it: `:443` on `https` and an
/// omitted port are one origin, and a request must be one origin with them.
fn request_origin_key(scheme: SiteAddressSchemeV1, host: &CanonicalHostV1, port: u16) -> String {
    let text = host.text();
    if port == scheme.default_port() {
        format!("{}://{text}", scheme.token())
    } else {
        format!("{}://{text}:{}", scheme.token(), port)
    }
}

/// The inputs one resolution has consulted so far.
#[derive(Debug, Default)]
struct ConsultedV1 {
    authority: bool,
    path: bool,
    accept_language: bool,
    saved_preference: bool,
}

impl ConsultedV1 {
    /// The `Vary` intent of an answer that is not shareable, naming what was consulted.
    fn vary_of(&self) -> Vec<VaryFieldV1> {
        let mut fields: Vec<VaryFieldV1> = Vec::new();
        if self.authority {
            fields.push(VaryFieldV1::Authority);
        }
        if self.path {
            fields.push(VaryFieldV1::Path);
        }
        if self.accept_language {
            fields.push(VaryFieldV1::AcceptLanguage);
        }
        if self.saved_preference {
            fields.push(VaryFieldV1::SavedPreference);
        }
        fields
    }

    /// A refusal: never shareable, because a refusal policy is the caller's to set, not this boundary's.
    fn refused_answer(&self, kind: RequestRefusalKindV1) -> RequestResolutionV1 {
        RequestResolutionV1 {
            status: kind.status(),
            intent: ResolutionIntentV1::Refuse(kind),
            cache: CacheIntentV1 {
                shareable: false,
                permanent: false,
                vary: self.vary_of(),
            },
        }
    }

    /// A stable answer: shareable, and permanently cacheable.
    fn stable_answer(&self, intent: ResolutionIntentV1) -> RequestResolutionV1 {
        let status = match &intent {
            ResolutionIntentV1::Serve(_) => ResolutionStatusV1::Ok,
            ResolutionIntentV1::Redirect { .. } => ResolutionStatusV1::PermanentRedirect,
            ResolutionIntentV1::Refuse(kind) => kind.status(),
        };
        RequestResolutionV1 {
            status,
            intent,
            cache: CacheIntentV1 {
                shareable: true,
                permanent: true,
                vary: self.vary_of(),
            },
        }
    }
    /// A preference-dependent answer: shareable only when no per-visitor preference was consulted.
    fn preference_answer(
        &self,
        location: String,
        representation: Option<ResolvedRepresentationV1>,
    ) -> RequestResolutionV1 {
        RequestResolutionV1 {
            status: ResolutionStatusV1::TemporaryRedirect,
            intent: ResolutionIntentV1::Redirect {
                location,
                representation,
                permanent: false,
            },
            cache: CacheIntentV1 {
                shareable: !self.saved_preference,
                permanent: false,
                vary: self.vary_of(),
            },
        }
    }
}

/// Whether one claim's own path matches the request's path inside the bound base.
///
/// The comparison is the **accepted** one: an exact-only claim is compared literally, and an insensitive
/// claim is compared through the pinned NFC-and-full-fold key. Both run on whole segments, so no spelling can
/// cross a `/` boundary and `%2F` can never manufacture a separator.
fn claim_matches(claim: &RouteClaimV1, expected: &[String], actual: &[String]) -> bool {
    if claim.intent().is_exact_only() {
        return expected == actual;
    }
    pinned_fold_key_v1(&join_segments(expected)) == pinned_fold_key_v1(&join_segments(actual))
}

/// One segment list as the path text the ledger uses: `""` when empty, otherwise `/a/b`.
fn join_segments(segments: &[String]) -> String {
    if segments.is_empty() {
        String::new()
    } else {
        format!("/{}", segments.join("/"))
    }
}

/// Whether the request spelling is the canonical one, segment for segment.
fn is_canonical_spelling(path: &str, actual: &[String]) -> bool {
    let expected: Vec<String> = path_segments(path).into_iter().map(str::to_owned).collect();
    expected == actual
}

/// One ordered language tag from an `Accept-Language` field, with its quality already applied.
fn ordered_language_tags(field: &str) -> Vec<String> {
    let mut entries: Vec<(String, f32, usize)> = Vec::new();
    for (index, entry) in field.split(',').enumerate() {
        let mut parts = entry.split(';');
        let Some(tag) = parts.next() else {
            continue;
        };
        let tag = tag.trim();
        if tag.is_empty() || tag == "*" {
            continue;
        }
        let mut quality = 1.0_f32;
        for parameter in parts {
            let parameter = parameter.trim();
            if let Some(value) = parameter.strip_prefix("q=")
                && let Ok(parsed) = value.trim().parse::<f32>()
            {
                quality = parsed;
            }
        }
        if quality <= 0.0 {
            continue;
        }
        entries.push((tag.to_owned(), quality, index));
    }
    // Highest preference first, and authored order among equals, so the ladder is deterministic.
    entries.sort_by(|left, right| {
        right
            .1
            .partial_cmp(&left.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(left.2.cmp(&right.2))
    });
    entries.into_iter().map(|(tag, _, _)| tag).collect()
}

/// Maps one request preference to an authored locale through the Site's **declared** table.
///
/// Only a declared mapping is honoured. A bare language subtag with no declared mapping selects nothing:
/// inferring `en` → `en-001` from the shape of a tag would be exactly the sibling inference this contract
/// forbids.
fn map_declared_preference(site: &SiteViewV1, preference: &str) -> Option<String> {
    site.language_preferences
        .iter()
        .find(|(request, _)| request.eq_ignore_ascii_case(preference))
        .map(|(_, locale)| locale.clone())
}

/// Where one locale decision came from, for the report and the tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleSelectionSourceV1 {
    /// The request named the locale in its own full-locale URL.
    ExplicitUrl,
    /// The caller's saved preference.
    SavedPreference,
    /// An `Accept-Language` tag that named an authored locale exactly.
    AcceptLanguageExact,
    /// An `Accept-Language` tag that reached an authored locale through the declared mapping.
    AcceptLanguageMapped,
    /// The Site's declared default through the `default` missing-translation policy.
    SiteDefault,
    /// A full locale the `locale` missing-translation policy names.
    MissingTranslationLocale,
}

impl LocaleSelectionSourceV1 {
    /// The stable token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::ExplicitUrl => "explicit-url",
            Self::SavedPreference => "saved-preference",
            Self::AcceptLanguageExact => "accept-language-exact",
            Self::AcceptLanguageMapped => "accept-language-mapped",
            Self::SiteDefault => "site-default",
            Self::MissingTranslationLocale => "missing-translation-locale",
        }
    }
}

impl PageViewV1 {
    /// The public canonical route of one locale, compared case-insensitively as BCP47 requires.
    ///
    /// Only a **public** representation is ever returned: an unlisted representation is never chosen by a
    /// preference, an entry or a fallback, because a preference must never discover one.
    fn public_route_matching(&self, tag: &str) -> Option<&RouteEntryV1> {
        self.routes
            .iter()
            .find(|route| !route.unlisted && route.locale.as_str().eq_ignore_ascii_case(tag))
    }
}

/// Chooses the locale of one locale-less Page entry, and reports where the choice came from.
///
/// The ladder is exactly the authored one, and every rung is a *declared* fact: the saved preference, then
/// the ordered `Accept-Language` tags resolved exactly or through the Site's declared mapping, then the
/// missing-translation policy — which is the only place a default or another full locale may appear. No rung
/// inspects geography, a sibling Site, or the shape of a tag.
fn select_locale<'a>(
    site: &SiteViewV1,
    page: &'a PageViewV1,
    request: &TrustedRequestV1,
    consulted: &mut ConsultedV1,
) -> Option<(&'a RouteEntryV1, LocaleSelectionSourceV1)> {
    let mut expressed = false;

    if let Some(saved) = request.saved_locale_preference() {
        expressed = true;
        consulted.saved_preference = true;
        if let Some(route) = page.public_route_matching(saved) {
            return Some((route, LocaleSelectionSourceV1::SavedPreference));
        }
        if let Some(mapped) = map_declared_preference(site, saved)
            && let Some(route) = page.public_route_matching(&mapped)
        {
            return Some((route, LocaleSelectionSourceV1::SavedPreference));
        }
    }

    if let Some(field) = request.accept_language() {
        expressed = true;
        consulted.accept_language = true;
        for tag in ordered_language_tags(field) {
            if let Some(route) = page.public_route_matching(&tag) {
                return Some((route, LocaleSelectionSourceV1::AcceptLanguageExact));
            }
            if let Some(mapped) = map_declared_preference(site, &tag)
                && let Some(route) = page.public_route_matching(&mapped)
            {
                return Some((route, LocaleSelectionSourceV1::AcceptLanguageMapped));
            }
        }
    }

    // A request that expressed no preference has no missing translation to report, so the Site default is the
    // answer and the policy is only consulted when that default itself has no public representation.
    if !expressed {
        return page
            .public_route_matching(&site.default_locale)
            .map(|route| (route, LocaleSelectionSourceV1::SiteDefault))
            .or_else(|| declared_fallback(page, &page.missing_translation));
    }

    match &page.missing_translation {
        crate::publication_manifest::DeclaredMissingTranslation::Default => page
            .public_route_matching(&site.default_locale)
            .map(|route| (route, LocaleSelectionSourceV1::SiteDefault)),
        crate::publication_manifest::DeclaredMissingTranslation::Strict => None,
        crate::publication_manifest::DeclaredMissingTranslation::Locale(_) => {
            declared_fallback(page, &page.missing_translation)
        }
    }
}

/// The `locale` rung of one Page's missing-translation policy, when it declares one.
fn declared_fallback<'a>(
    page: &'a PageViewV1,
    policy: &crate::publication_manifest::DeclaredMissingTranslation,
) -> Option<(&'a RouteEntryV1, LocaleSelectionSourceV1)> {
    match policy {
        crate::publication_manifest::DeclaredMissingTranslation::Locale(locale) => page
            .public_route_matching(locale)
            .map(|route| (route, LocaleSelectionSourceV1::MissingTranslationLocale)),
        _ => None,
    }
}

/// One resolved representation built from a Site's canonical base and one canonical route.
fn representation_of(
    site: &SiteViewV1,
    owner: &QualifiedOwnerV1,
    route: &RouteEntryV1,
) -> ResolvedRepresentationV1 {
    ResolvedRepresentationV1 {
        owner: owner.clone(),
        canonical_url: canonical_url(&site.canonical, &route.path),
        unlisted: route.unlisted,
    }
}

impl RequestResolverV1 {
    /// Resolves one trusted request into a typed outcome.
    ///
    /// The order is deliberate and observable: the authority is decided first, so an unbound origin can never
    /// learn whether a path exists; the method second, so an unsupported method is answered before any path
    /// work; the decoding boundary third; and matching last. Every answer records the inputs it consulted.
    #[must_use]
    pub fn resolve(&self, request: &TrustedRequestV1) -> RequestResolutionV1 {
        use RequestRefusalKindV1 as Kind;

        let mut consulted = ConsultedV1::default();

        // 1. The authority, canonicalized through the same profile every authored base went through.
        let Ok(host) = canonicalize_host_v1(request.host()) else {
            return consulted.refused_answer(Kind::MalformedAuthority);
        };
        let origin_key = request_origin_key(request.scheme(), &host, request.port());
        consulted.authority = true;
        let Some(bindings) = self.origins.get(&origin_key) else {
            return consulted.refused_answer(Kind::UnknownAuthority);
        };

        // 2. The method, before any path is examined.
        if !request.method().is_supported() {
            return consulted.refused_answer(Kind::MethodNotAllowed);
        }

        // 3. The one decoding boundary.
        let segments = match decode_request_path(request.raw_path()) {
            Ok(segments) => segments,
            Err(kind) => return consulted.refused_answer(kind),
        };
        consulted.path = true;

        // 4. The one bound base whose prefix the path starts with. The accepted index proves that at most one
        // base of one origin can match a given path, because nested and duplicate prefixes are refused there.
        let mut candidates: Vec<&OriginBindingV1> = bindings
            .iter()
            .filter(|binding| segments.starts_with(binding.base.segments()))
            .collect();
        candidates.sort_by_key(|binding| std::cmp::Reverse(binding.base.segments().len()));
        let Some(binding) = candidates.first().copied() else {
            return consulted.refused_answer(Kind::NoRoute);
        };
        if let Some(second) = candidates.get(1)
            && second.base.segments().len() == binding.base.segments().len()
        {
            return consulted.refused_answer(Kind::AmbiguousRoute);
        }
        let Some(site) = self.sites.get(&(
            binding.facet.as_str().to_owned(),
            binding.site.as_str().to_owned(),
        )) else {
            return consulted.refused_answer(Kind::NoRoute);
        };

        // 5. The base region itself, or one claim inside it.
        let relative: Vec<String> = segments[binding.base.segments().len()..].to_vec();
        if relative.is_empty() {
            return self.base_region_answer(binding, site, request, &mut consulted);
        }

        let base_len = site.canonical.segments().len();
        let mut hits: Vec<&RouteClaimV1> = Vec::new();
        for claim in &site.claims {
            if claim.kind().is_base_region() {
                continue;
            }
            let Some(expected) = claim.segments().get(base_len..) else {
                continue;
            };
            if claim_matches(claim, expected, &relative) {
                hits.push(claim);
            }
        }
        match hits.len() {
            0 => consulted.refused_answer(Kind::NoRoute),
            1 => self.claim_answer(binding, site, hits[0], &segments, request, &mut consulted),
            _ => consulted.refused_answer(Kind::AmbiguousRoute),
        }
    }
}

impl RequestResolverV1 {
    /// Answers a request for the base region itself: the Site's entry point.
    ///
    /// On an alias base the correction is stable — the client is using an address that will never be the
    /// canonical one — so the answer is a 308 to the Site's own canonical base, and the canonical base then
    /// answers the entry. On the canonical base the answer is the entry preference itself, which is by nature
    /// preference-dependent and therefore a 302.
    fn base_region_answer(
        &self,
        binding: &OriginBindingV1,
        site: &SiteViewV1,
        request: &TrustedRequestV1,
        consulted: &mut ConsultedV1,
    ) -> RequestResolutionV1 {
        use RequestRefusalKindV1 as Kind;

        if binding.is_alias {
            return consulted.stable_answer(ResolutionIntentV1::Redirect {
                location: site.canonical.canonical(),
                representation: None,
                permanent: true,
            });
        }
        let Some(landing) = site.landing.clone() else {
            return consulted.refused_answer(Kind::NoEligibleRepresentation);
        };
        let Some(page) = site.pages.get(landing.as_str()) else {
            return consulted.refused_answer(Kind::NoEligibleRepresentation);
        };
        let Some((route, _source)) = select_locale(site, page, request, consulted) else {
            return consulted.refused_answer(Kind::NoEligibleRepresentation);
        };
        let owner = QualifiedOwnerV1::representation(
            self.snapshot.entity().clone(),
            binding.facet.clone(),
            binding.site.clone(),
            landing,
            route.locale.clone(),
        );
        let representation = representation_of(site, &owner, route);
        consulted.preference_answer(
            representation.canonical_url().to_owned(),
            Some(representation),
        )
    }

    /// The canonical route of one representation, from the Site's own route table.
    fn canonical_route_of<'a>(
        &self,
        site: &'a SiteViewV1,
        owner: &QualifiedOwnerV1,
    ) -> Option<&'a RouteEntryV1> {
        let page = owner.page_id()?;
        let locale = owner.locale()?;
        site.pages.get(page.as_str())?.route(locale.as_str())
    }
}

impl RequestResolverV1 {
    /// Answers one matched claim: canonical, alias or locale-less Page entry.
    fn claim_answer(
        &self,
        binding: &OriginBindingV1,
        site: &SiteViewV1,
        claim: &RouteClaimV1,
        segments: &[String],
        request: &TrustedRequestV1,
        consulted: &mut ConsultedV1,
    ) -> RequestResolutionV1 {
        use RequestRefusalKindV1 as Kind;

        match claim.kind() {
            RouteClaimKindV1::CanonicalRoute => {
                let path = claim
                    .canonical_path()
                    .unwrap_or_else(|| claim.exact_path())
                    .to_owned();
                let representation = ResolvedRepresentationV1 {
                    owner: claim.owner().clone(),
                    canonical_url: canonical_url(&site.canonical, &path),
                    unlisted: claim.intent().is_unlisted(),
                };
                // A stable correction whenever the client is not already at the canonical address: another
                // origin, or a spelling that is not the one the canonical URL uses.
                if binding.is_alias || !is_canonical_spelling(&path, segments) {
                    return consulted.stable_answer(ResolutionIntentV1::Redirect {
                        location: representation.canonical_url().to_owned(),
                        representation: Some(representation),
                        permanent: true,
                    });
                }
                consulted.stable_answer(ResolutionIntentV1::Serve(representation))
            }
            RouteClaimKindV1::PublicAliasRoute => {
                let Some(route) = self.canonical_route_of(site, claim.owner()) else {
                    return consulted.refused_answer(Kind::NoRoute);
                };
                // An alias is declared on a public representation only — the accepted literal preflight
                // refuses one on an unlisted representation — so this is a proof, not a policy choice.
                if route.unlisted {
                    return consulted.refused_answer(Kind::UnlistedNotAdvertised);
                }
                let representation = representation_of(site, claim.owner(), route);
                consulted.stable_answer(ResolutionIntentV1::Redirect {
                    location: representation.canonical_url().to_owned(),
                    representation: Some(representation),
                    permanent: true,
                })
            }
            RouteClaimKindV1::PageEntry => {
                let Some(page_id) = claim.owner().page_id().cloned() else {
                    return consulted.refused_answer(Kind::NoEligibleRepresentation);
                };
                let Some(page) = site.pages.get(page_id.as_str()) else {
                    return consulted.refused_answer(Kind::NoEligibleRepresentation);
                };
                let Some((route, _source)) = select_locale(site, page, request, consulted) else {
                    return consulted.refused_answer(Kind::NoEligibleRepresentation);
                };
                let owner = QualifiedOwnerV1::representation(
                    self.snapshot.entity().clone(),
                    binding.facet.clone(),
                    binding.site.clone(),
                    page_id,
                    route.locale.clone(),
                );
                let representation = representation_of(site, &owner, route);
                if binding.is_alias {
                    // The origin correction is stable even though the destination is not: the entry path is
                    // fixed, so the client is sent to the canonical entry and re-resolved there.
                    let entry_path = claim
                        .canonical_path()
                        .unwrap_or_else(|| claim.exact_path())
                        .to_owned();
                    return consulted.stable_answer(ResolutionIntentV1::Redirect {
                        location: canonical_url(&site.canonical, &entry_path),
                        representation: None,
                        permanent: true,
                    });
                }
                consulted.preference_answer(
                    representation.canonical_url().to_owned(),
                    Some(representation),
                )
            }
            RouteClaimKindV1::BaseRoot | RouteClaimKindV1::BaseAliasRoot => {
                consulted.refused_answer(Kind::NoRoute)
            }
        }
    }
}
