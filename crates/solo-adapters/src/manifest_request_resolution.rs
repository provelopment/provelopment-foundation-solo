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
//! to inject one, so an untrusted forwarding header cannot create authority. The host is re-canonicalized
//! through the pinned profile rather than trusted, and an authority that is not a usable origin — an empty
//! host, a host that cannot be canonicalized, or **port zero**, which no listener can own — is refused as
//! malformed. A valid origin that no binding claims is refused as misdirected rather than falling back to a
//! default Site.
//!
//! # One controlled decoding boundary
//!
//! The request path is percent-decoded **exactly once**, byte by byte, bounded before it is examined, then
//! UTF-8 validated and normalized to NFC. The boundary refuses — with a distinct token for each — a
//! malformed escape, invalid UTF-8, an encoded delimiter (`%2F`, `%5C`), a backslash, a `.`/`..` segment, a
//! decoded control, and a Unicode format character: the embedding and isolate classes **and** the three
//! implicit directional marks, which carry ordinary directional classes and would otherwise reorder a path
//! with no embedding character anywhere in it. A well-formed escape *left inside* the decoded text is refused
//! as an ambiguous double encoding — `%252F` decodes once to `%2F`, and a second decoder would read a
//! separator there — and a target that still carries `?` or `#` is refused because the adapter did not
//! separate the query and the fragment. Nothing is decoded twice. Everything else that is well-formed but is
//! simply not a route of this Site is a **not-found**: the split between "malformed" and "missing" is encoding
//! versus matching, never taste, and a percent that is not an escape (it arrives as `%25`) stays text. An empty
//! target is the absolute form of `/`, which is the Site's entry.
//!
//! # The locale segment and the Page token are two different case rules
//!
//! A localized route begins with the segment that *is* its locale. That segment has no case at all under
//! BCP47, so it is compared **ASCII case-insensitively** and corrected to its lowercase canonical spelling,
//! independently of whether the Page token beside it is case-sensitive: `/EN-001/terms` is the same route as
//! `/en-001/terms` while `/en-001/Terms` is not. A locale-less entry path and a base prefix have no locale
//! segment, so nothing about them is normalized as a locale, and an entry answers by its own Page-token
//! policy. The ledger derives the same rule, so two claims that differ only in locale case collide there
//! exactly as they would be ambiguous here.
//!
//! An unlisted claim is the one exception, and it keeps its promise: a locale-only variant of it is
//! **served**, never corrected, because a 308 would publish its canonical address as a `Location`.

//!
//! # Locale is negotiated in two stages, and matching comes first
//!
//! A Page route is matched by its Unicode route keys — NFC and full fold for an insensitive claim, NFC and
//! case for an exact-only one — and *then* a locale is chosen for it. The two are never conflated: locale
//! negotiation is not part of a route's identity, and an explicit full-locale URL never consults a
//! preference at all.
//!
//! Only a locale-less Page entry negotiates, and it does so at the **Site** first: the saved full locale,
//! then the ordered `Accept-Language` tags exactly or through the Site's declared mapping table, then the
//! Site default. Only then is that locale resolved against the selected Page's public representations, and
//! only when the Page has none in it does the Page's authored same-Page missing-translation policy decide —
//! `default`, `strict`, or a `locale` the Site actually declares. So a preference the Site does not support
//! is not a preference: it continues to the default and never manufactures a missing translation on a
//! `strict` Page. There is no geographic, sibling, cross-Page, cross-Site or language-prefix inference.
//!
//! # Corrections are stable, and preference-dependent answers are not
//!
//! A 308 is issued only for a correction that does not depend on anything about the visitor: another origin,
//! a declared alias route, a spelling that is not the canonical one. An alias entry is therefore corrected
//! to the canonical entry **before** any negotiation — it consults no header, never refuses because a
//! preference selects nothing, and never varies. A 302 is issued for a preference-dependent destination and
//! is never shareable, including when this request carried no preference at all.
//!
//! [`CacheIntentV1`] keeps three facts apart: the **key** (authority and path), the **`Vary` fields** (the
//! one request header read, `Accept-Language`), and **shareability**. It claims no cache lifetime for a
//! served representation, because this boundary cannot know one.
//!
//! # Unlisted content stays unadvertised
//!
//! An unlisted representation resolves only from its own exact authorized path, and "exact" means NFC and
//! case exact: a canonically equivalent spelling is the same route, a case variant is not. It is never a
//! locale candidate, never an entry target, never a redirect destination, and never a canonical URL produced
//! for another request. Reaching one through an alias base is refused **before** a redirect is built, so the
//! canonical address of unlisted content can never appear as a `Location`.

use std::collections::BTreeMap;

use solo_domain::{LocaleKeyV1, QualifiedOwnerV1};

use crate::manifest_route_bidi::BidiClassV1;
use crate::manifest_route_ledger::{
    RouteClaimKindV1, RouteClaimLedgerV1, RouteClaimV1, RouteLedgerRefusalV1,
    build_route_claim_ledger_v1,
};
use crate::manifest_site_addressing::{
    CanonicalHostV1, MAX_REQUEST_TARGET_PATH_BYTES_V1, SiteAddressSchemeV1, SiteBaseAddressV1,
    ValidatedSiteAddressIndexV1, ValidatedSiteBindingV1, canonicalize_host_v1,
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

/// The most bytes one received path may carry, before decoding.
///
/// The widest resolvable path is a handful of ASCII segments; this bound is deliberately far above it and far
/// below anything that would make one request expensive to examine. A longer target is refused before it is
/// decoded at all, so no input can make this boundary do unbounded work.
///
/// The number is the **address** authority's ([`MAX_REQUEST_TARGET_PATH_BYTES_V1`]), not a second opinion: the
/// authorities that accept an authored base, route or media coordinate measure the identical bound, so a
/// coordinate that is accepted here can be requested, and one that cannot be requested is never accepted.
pub const MAX_REQUEST_PATH_BYTES_V1: usize = MAX_REQUEST_TARGET_PATH_BYTES_V1;

/// The most `Accept-Language` entries one request may offer, and the most bytes the field may carry.
///
/// Language negotiation is a ladder, not a search: past a couple of dozen tags the client is not expressing a
/// preference this boundary can honour. An over-long field is not refused — it is treated as no preference at
/// all, so a junk header degrades to the Site default instead of becoming a client error.
pub const MAX_ACCEPT_LANGUAGE_ENTRIES_V1: usize = 32;

/// The byte bound of one `Accept-Language` field value.
pub const MAX_ACCEPT_LANGUAGE_BYTES_V1: usize = 1_024;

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
    /// A decoded segment that still carries a well-formed `%XX` escape, so the request double-encoded
    /// something and two decoders would disagree about what it names.
    AmbiguousEncodedEscape,
    /// The target carried a `?` or `#`, so the adapter did not separate the query or fragment from the path.
    PathNotSeparatedFromQueryOrFragment,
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
            Self::AmbiguousEncodedEscape => "ambiguous-encoded-escape",
            Self::PathNotSeparatedFromQueryOrFragment => {
                "path-not-separated-from-query-or-fragment"
            }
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
            | Self::ControlCharacter
            | Self::AmbiguousEncodedEscape
            | Self::PathNotSeparatedFromQueryOrFragment => ResolutionStatusV1::BadRequest,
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

/// One input of the **cache key** of a resolution: what the answer is a function of, before any header.
///
/// These are not `Vary` fields. A request's authority and path are the resource's identity, so they belong in
/// the key a cache is built on; putting them in a `Vary` header would name pseudo-headers that do not exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CacheKeyFieldV1 {
    /// The trusted authority.
    Authority,
    /// The request path.
    Path,
}

impl CacheKeyFieldV1 {
    /// The stable token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Authority => "authority",
            Self::Path => "path",
        }
    }
}

/// One **request header** a resolution actually consulted, spelled as `Vary` spells it.
///
/// There is exactly one, and that is the point: the only header this boundary reads is `Accept-Language`.
/// A saved preference is not a header, so it can never appear here; it makes an answer unshareable instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VaryHeaderV1 {
    /// `Accept-Language`.
    AcceptLanguage,
}

impl VaryHeaderV1 {
    /// The field name, exactly as a `Vary` header would write it.
    #[must_use]
    pub const fn field_name(self) -> &'static str {
        match self {
            Self::AcceptLanguage => "Accept-Language",
        }
    }
}

/// The cache intent of one resolution: its key, its `Vary` fields, and whether it may be shared at all.
///
/// It is derived from the inputs that were **actually** consulted, and from nothing else. Three distinct
/// facts are kept apart on purpose:
///
/// * the **key** — authority and path — is what makes two requests the same resource;
/// * the **`Vary` fields** — at most `Accept-Language` — are request headers a shared cache must match;
/// * **shareability** is a policy, not an observation: a preference-dependent answer is never shareable,
///   including when the preference was absent and the Site default was chosen, because the *next* request
///   may carry one.
///
/// `permanent` is claimed only for a stable correction (a 308). A served representation is deliberately
/// **not** marked permanent: this boundary knows nothing about how long an authored representation stays
/// valid, and claiming otherwise would be an invented cache lifetime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheIntentV1 {
    shareable: bool,
    permanent: bool,
    key: Vec<CacheKeyFieldV1>,
    vary: Vec<VaryHeaderV1>,
    preference_consulted: bool,
}

impl CacheIntentV1 {
    /// Whether a shared cache may store this resolution.
    #[must_use]
    pub const fn is_shareable(&self) -> bool {
        self.shareable
    }

    /// Whether the answer is a stable correction rather than a momentary one.
    ///
    /// Only a 308 sets this. A served representation and a preference-dependent redirect both report `false`.
    #[must_use]
    pub const fn is_permanent(&self) -> bool {
        self.permanent
    }

    /// The cache key fields, in a fixed order.
    #[must_use]
    pub fn cache_key(&self) -> &[CacheKeyFieldV1] {
        &self.key
    }

    /// The request headers a shared cache must match, in a fixed order.
    #[must_use]
    pub fn vary_headers(&self) -> &[VaryHeaderV1] {
        &self.vary
    }

    /// Whether the `Accept-Language` header was consulted.
    #[must_use]
    pub fn varies_on_accept_language(&self) -> bool {
        self.vary.contains(&VaryHeaderV1::AcceptLanguage)
    }

    /// Whether a per-visitor saved preference was consulted.
    ///
    /// It is never a `Vary` field — a saved preference is not a header — and it is the reason a
    /// preference-dependent answer cannot be shared.
    #[must_use]
    pub const fn consulted_saved_preference(&self) -> bool {
        self.preference_consulted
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

/// The request facts one resolution validated: the canonical origin and the canonical path.
///
/// The resolver canonicalises the authority and decodes the target exactly once, at one boundary. These are the results
/// of that work, carried in the answer so a later stage composes an address from **validated facts** instead of reading
/// the raw request again. A second reading would be a second opinion: two canonicalisations can disagree, and an address
/// that disagrees with the one routing validated is an address for something the resolver never decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedRequestFactsV1 {
    origin: String,
    path: String,
}

impl ValidatedRequestFactsV1 {
    /// Composes the facts from the origin key this resolver already validated and the segments it decoded from the
    /// request target. The path is re-encoded through the one deterministic encoder, so `address()` is the canonical
    /// spelling of the request that was validated — never the spelling the client typed.
    fn compose(origin: String, segments: &[String]) -> Self {
        Self {
            origin,
            path: encode_path(&format!("/{}", segments.join("/"))),
        }
    }

    /// The canonical origin this resolution validated: scheme, canonical host and, when it is not the scheme's
    /// default, the port.
    #[must_use]
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// The canonical encoded path this resolution decoded and re-encoded from the request target.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The one address the validated request names, exactly as the artefact composes and emits it.
    #[must_use]
    pub fn address(&self) -> String {
        format!("{}{}", self.origin, self.path)
    }
}

/// One complete, inert resolution of one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestResolutionV1 {
    source_digest: String,
    status: ResolutionStatusV1,
    intent: ResolutionIntentV1,
    cache: CacheIntentV1,
    validated: Option<ValidatedRequestFactsV1>,
}

impl RequestResolutionV1 {
    /// The checked SHA-256 of the exact source revision this answer was derived from.
    ///
    /// A resolution names its own revision, so a later stage can refuse an answer produced from one snapshot
    /// when it is handed another. It is an identity, not a claim of freshness: it never replaces the
    /// snapshot's own digest check.
    #[must_use]
    pub fn source_digest(&self) -> &str {
        &self.source_digest
    }

    /// The request facts this answer validated, when it validated any.
    ///
    /// `Some` once the authority and the target have both passed this resolver's single validation boundary, which
    /// happens before any route is looked up; `None` when the answer refused the authority or the method, where no
    /// address was ever validated. A stage that composes an address reads it from here — never from the raw request —
    /// so the address it uses is the address routing decided.
    #[must_use]
    pub fn validated_request(&self) -> Option<&ValidatedRequestFactsV1> {
        self.validated.as_ref()
    }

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
    /// Every locale the Site declares anywhere, in authored order and without duplicates.
    supported_locales: Vec<String>,
    /// The Site's declared request-preference to authored-locale mappings, in authored order.
    language_preferences: Vec<(String, String)>,
    /// The Site's entry preference, when a binding declared one.
    landing: Option<solo_domain::PageIdV1>,
    /// Every route claim of this Site, in ledger order.
    claims: Vec<RouteClaimV1>,
    /// The Site's Pages by identifier.
    pages: BTreeMap<String, PageViewV1>,
}

impl SiteViewV1 {
    /// The declared spelling of one locale, compared case-insensitively as BCP47 requires.
    fn supported_locale_matching(&self, tag: &str) -> Option<&str> {
        self.supported_locales
            .iter()
            .find(|locale| locale.eq_ignore_ascii_case(tag))
            .map(String::as_str)
    }

    /// Whether this Site declares one locale at all.
    ///
    /// It is what makes an authored `locale` fallback a destination rather than a guess: a policy may only
    /// name a locale the Site has, so a fallback can never leave the Site's declared set.
    fn supports_locale(&self, tag: &str) -> bool {
        self.supported_locale_matching(tag).is_some()
    }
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

/// The canonical URL of one route, through this resolver's own encoder.
///
/// This is the narrow interface a consumer of resolved routes uses instead of rebuilding an address itself: the
/// expectation for a route is `origin + encode_path(path)` and never `origin + decoded path`, so a localized or
/// otherwise non-ASCII route has exactly one spelling in an assertion as well as in an answer.
#[must_use]
pub fn canonical_route_url_v1(base: &SiteBaseAddressV1, path: &str) -> String {
    canonical_url(base, path)
}

/// Decodes one canonical path through the **one** decoding boundary this product has, returning its decoded spelling.
///
/// This is the narrow interface a consumer that must judge a stored canonical URL uses, so a publication artefact can
/// never grow a second, weaker percent-decoding grammar of its own: the same call that decides whether a request path is
/// well formed decides whether a stored path is. `Err` carries the authority's own refusal kind, so the caller reports
/// that token rather than inventing one.
pub(crate) fn decode_canonical_path_v1(path: &str) -> Result<String, RequestRefusalKindV1> {
    let segments = decode_request_path(path)?;
    Ok(if segments.is_empty() {
        String::new()
    } else {
        format!("/{}", segments.join("/"))
    })
}

/// Re-encodes one decoded path through the resolver's deterministic encoder.
///
/// `encode(decode(path)) == path` is what makes a stored canonical URL *canonical*: one spelling per route, uppercase
/// escapes only where an escape is required, no double encoding, no dot segment, no query and no fragment.
#[must_use]
pub(crate) fn encode_canonical_path_v1(path: &str) -> String {
    encode_path(path)
}

/// The raw request target that names one route to [`RequestResolverV1::resolve`].
///
/// The resolver decodes the request path at exactly one boundary, so a caller asking for a canonical route must hand
/// it the **encoded** spelling; passing the ledger's decoded path would be decoded a second time and would not name
/// the route the ledger recorded.
#[must_use]
pub fn canonical_request_target_v1(path: &str) -> String {
    encode_path(path)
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
        let mut supported_locales: Vec<String> = Vec::new();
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
                    for declared in declared_page.representations() {
                        let locale = declared.locale();
                        if !supported_locales
                            .iter()
                            .any(|known: &String| known.eq_ignore_ascii_case(locale))
                        {
                            supported_locales.push(locale.to_owned());
                        }
                    }
                }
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
                supported_locales,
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
        // A well-formed escape *inside the decoded text* means the request was encoded twice: `%252F` decodes
        // once to the four characters `%2F`, and a second decoder would read a separator there. That is
        // ambiguous, so it is refused before matching rather than treated as literal text. A `%` that does not
        // begin a two-digit hexadecimal escape is ordinary unmatched text (`/100%`, `/a%z`) and stays a
        // not-found, which is the difference this rule exists to draw.
        if contains_percent_escape(&decoded) {
            return Err(RequestRefusalKindV1::AmbiguousEncodedEscape);
        }
        if decoded == "." || decoded == ".." {
            return Err(RequestRefusalKindV1::DotSegmentForbidden);
        }
        // The pinned NFC spelling, so a canonically equivalent request is the same route. Locale-segment
        // normalisation is this and only this: case is never touched, because a case-sensitive route's locale
        // segment is part of its identity and an insensitive route compares through the fold key instead.
        segments.push(crate::manifest_unicode_route_literals::pinned_exact_spelling_v1(&decoded));
    }
    Ok(segments)
}

/// Whether one decoded segment still carries a well-formed `%XX` escape.
///
/// Only a percent that begins two hexadecimal digits counts. Decoded text from a single-encoded request has no
/// escape left in it, so a match can only come from a second encoding — which is what this boundary refuses.
fn contains_percent_escape(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.windows(3).any(|window| {
        window[0] == b'%' && window[1].is_ascii_hexdigit() && window[2].is_ascii_hexdigit()
    })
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
    // The three implicit directional marks are named by UAX #9 §2 as the bidi controls that carry the
    // *directional* classes rather than an embedding class: LRM is `L`, RLM is `R` and ALM is `AL`. Their
    // classes are ordinary directional classes, so a class test alone would let them through while refusing
    // every embedding — and they are exactly the characters that reorder a rendered path without any
    // embedding character at all.
    if matches!(scalar, '\u{200E}' | '\u{200F}' | '\u{061C}') {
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
    digest: String,
    authority: bool,
    path: bool,
    accept_language: bool,
    saved_preference: bool,
    validated: Option<ValidatedRequestFactsV1>,
}

impl ConsultedV1 {
    /// A fresh record bound to the exact revision every answer is derived from.
    fn of(manifest_sha256: &str) -> Self {
        Self {
            digest: manifest_sha256.to_owned(),
            authority: false,
            path: false,
            accept_language: false,
            saved_preference: false,
            validated: None,
        }
    }

    /// The cache key of this resolution: authority and path, in a fixed order.
    fn key_of(&self) -> Vec<CacheKeyFieldV1> {
        let mut fields: Vec<CacheKeyFieldV1> = Vec::new();
        if self.authority {
            fields.push(CacheKeyFieldV1::Authority);
        }
        if self.path {
            fields.push(CacheKeyFieldV1::Path);
        }
        fields
    }

    /// The `Vary` fields of this resolution: request headers only, never a key field and never a preference.
    fn vary_of(&self) -> Vec<VaryHeaderV1> {
        let mut fields: Vec<VaryHeaderV1> = Vec::new();
        if self.accept_language {
            fields.push(VaryHeaderV1::AcceptLanguage);
        }
        fields
    }

    /// A refusal: never shareable, because a refusal policy is the caller's to set, not this boundary's.
    fn refused_answer(&self, kind: RequestRefusalKindV1) -> RequestResolutionV1 {
        RequestResolutionV1 {
            source_digest: self.digest.clone(),
            status: kind.status(),
            intent: ResolutionIntentV1::Refuse(kind),
            validated: self.validated.clone(),
            cache: CacheIntentV1 {
                shareable: false,
                permanent: false,
                key: self.key_of(),
                vary: self.vary_of(),
                preference_consulted: self.saved_preference,
            },
        }
    }

    /// A stable answer: shareable, and permanent only when it is a correction.
    ///
    /// A served representation is not marked permanent: this boundary has no idea how long an authored
    /// representation stays valid, and a cache lifetime it cannot know is not a fact it may claim.
    fn stable_answer(&self, intent: ResolutionIntentV1) -> RequestResolutionV1 {
        let status = match &intent {
            ResolutionIntentV1::Serve(_) => ResolutionStatusV1::Ok,
            ResolutionIntentV1::Redirect { .. } => ResolutionStatusV1::PermanentRedirect,
            ResolutionIntentV1::Refuse(kind) => kind.status(),
        };
        RequestResolutionV1 {
            source_digest: self.digest.clone(),
            status,
            intent,
            validated: self.validated.clone(),
            cache: CacheIntentV1 {
                shareable: true,
                permanent: status == ResolutionStatusV1::PermanentRedirect,
                key: self.key_of(),
                vary: self.vary_of(),
                preference_consulted: self.saved_preference,
            },
        }
    }
    /// A preference-dependent answer: **never** shareable, and never permanent.
    ///
    /// A shared cache must not store it even when this particular request carried no preference, because the
    /// next request may carry one and would then be served this answer. That is why the flag is a policy of
    /// the outcome rather than a record of what this request happened to contain.
    fn preference_answer(
        &self,
        location: String,
        representation: Option<ResolvedRepresentationV1>,
    ) -> RequestResolutionV1 {
        RequestResolutionV1 {
            source_digest: self.digest.clone(),
            status: ResolutionStatusV1::TemporaryRedirect,
            intent: ResolutionIntentV1::Redirect {
                location,
                representation,
                permanent: false,
            },
            validated: self.validated.clone(),
            cache: CacheIntentV1 {
                shareable: false,
                permanent: false,
                key: self.key_of(),
                vary: self.vary_of(),
                preference_consulted: self.saved_preference,
            },
        }
    }
}

/// Whether one claim's own path matches the request's path inside the bound base.
///
/// The comparison is the **accepted** one, and it runs on whole segments so no spelling can cross a `/`
/// boundary and `%2F` can never manufacture a separator. Two *independent* rules apply:
///
/// * the **locale segment** — the first in-base segment when it is the claim's own locale — is compared under
///   BCP47's ASCII case-insensitive full-tag semantics, whatever the claim's Page-token policy is. A locale
///   segment has no case, so `/EN-001/terms` names the same route as `/en-001/terms` even though `terms` is
///   case-sensitive;
/// * the **Page token** keeps the claim's own policy: an exact-only claim is compared case-sensitively, so
///   `/en-001/Terms` is a different request from `/en-001/terms`, and an insensitive claim is compared through
///   the pinned NFC-and-full-fold key.
///
/// A locale-less entry path and a base prefix have no locale segment, so nothing about them is normalized.
fn claim_matches(claim: &RouteClaimV1, expected: &[String], actual: &[String]) -> bool {
    if expected.len() != actual.len() {
        return false;
    }
    // The locale segment's index inside the in-base path, derived from the claim's absolute index.
    let locale = claim
        .locale_segment_index()
        .and_then(|index| index.checked_sub(claim.segments().len() - expected.len()))
        .filter(|index| *index < expected.len());
    if let Some(index) = locale
        && !expected[index].eq_ignore_ascii_case(&actual[index])
    {
        return false;
    }
    if !claim.intent().is_exact_only() {
        return pinned_fold_key_v1(&join_segments(expected))
            == pinned_fold_key_v1(&join_segments(actual));
    }
    expected
        .iter()
        .zip(actual.iter())
        .enumerate()
        .all(|(index, (left, right))| left == right || Some(index) == locale)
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
///
/// The quality is parsed by the HTTP grammar rather than by `f32::from_str`: a `qvalue` is `0` or `1`,
/// optionally followed by a dot and at most three digits (`1` may only be followed by zeros). Everything else
/// — `NaN`, `inf`, `1e9`, `2`, `0.0001`, an empty value — is **not** a quality, and an entry that states one
/// is dropped rather than promoted to the default weight of 1. `q=0` means "not acceptable" and is dropped
/// too, but as a stated preference rather than a malformed one.
///
/// A parameter may appear at most once, so an entry that states `q` more than once — in any case, in any
/// order, whether the two values agree or one of them is zero — has no quality to apply and is dropped whole.
/// Picking one of the two would let the last or the strongest spelling decide, which is exactly the reading
/// the grammar does not have.
///
/// A field longer than [`MAX_ACCEPT_LANGUAGE_BYTES_V1`], or one offering more than
/// [`MAX_ACCEPT_LANGUAGE_ENTRIES_V1`] entries, is treated as **no preference at all**: a junk header degrades
/// to the Site default instead of becoming a client error, and no input can make the ladder unbounded.
fn ordered_language_tags(field: &str) -> Vec<String> {
    if field.len() > MAX_ACCEPT_LANGUAGE_BYTES_V1 {
        return Vec::new();
    }
    let mut entries: Vec<(String, u16, usize)> = Vec::new();
    for (index, entry) in field.split(',').enumerate() {
        if index >= MAX_ACCEPT_LANGUAGE_ENTRIES_V1 {
            return Vec::new();
        }
        let mut parts = entry.split(';');
        let Some(tag) = parts.next() else {
            continue;
        };
        let tag = tag.trim();
        if tag.is_empty() || tag == "*" {
            continue;
        }
        // The default weight is 1000 (that is, `q=1` in thousandths) and a stated quality replaces it.
        let mut quality: Option<u16> = None;
        let mut malformed = false;
        for parameter in parts {
            let parameter = parameter.trim();
            let (name, value) = match parameter.split_once('=') {
                Some((name, value)) => (name.trim(), Some(value.trim())),
                None => (parameter, None),
            };
            if !name.eq_ignore_ascii_case("q") {
                continue;
            }
            // A second `q` parameter on the same entry: the entry states two qualities for one tag, so it
            // states none this boundary may apply.
            if quality.is_some() {
                malformed = true;
                continue;
            }
            // A `q` parameter is a quality or it is malformed — there is no third reading in which a bare
            // `q` silently means the default weight of 1.
            match value.and_then(parse_qvalue_thousandths) {
                Some(parsed) => quality = Some(parsed),
                None => malformed = true,
            }
        }
        if malformed {
            continue;
        }
        let weight = quality.unwrap_or(1_000);
        if weight == 0 {
            continue;
        }
        entries.push((tag.to_owned(), weight, index));
    }
    // Highest preference first, and authored order among equals, so the ladder is deterministic.
    entries.sort_by(|left, right| right.1.cmp(&left.1).then(left.2.cmp(&right.2)));
    entries.into_iter().map(|(tag, _, _)| tag).collect()
}

/// One `qvalue` in thousandths, or `None` when the text is not one.
///
/// `1000` is `q=1`; the grammar admits at most three fractional digits, so `0.5`, `0.50` and `0.500` are the
/// same weight and `0.0001` is not a weight at all.
fn parse_qvalue_thousandths(text: &str) -> Option<u16> {
    let (whole, fraction) = match text.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (text, None),
    };
    if whole.is_empty() || whole.len() > 1 || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let fraction = fraction.unwrap_or("");
    if fraction.len() > 3 || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if whole != "0" && whole != "1" {
        return None;
    }
    let digits: u16 = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<u16>().ok()? * 100,
        2 => fraction.parse::<u16>().ok()? * 10,
        3 => fraction.parse::<u16>().ok()?,
        _ => return None,
    };
    if whole == "1" && digits != 0 {
        // `1` may only be followed by zeros: `q=1.5` is out of range, not a very strong preference.
        return None;
    }
    Some(if whole == "1" { 1_000 } else { digits })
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

/// Chooses the locale of one locale-less Page entry, in the two stages the contract requires.
///
/// **Stage one — the Site.** The preference is resolved against the locales the *Site* declares, never against
/// the Page: the saved full locale, then the ordered `Accept-Language` tags exactly or through the Site's
/// declared mapping, then the Site default. A preference the Site does not support is not a preference at all,
/// so an unsupported tag continues to the default instead of manufacturing a missing translation on a `strict`
/// Page.
///
/// **Stage two — the Page.** The selected locale is resolved against that exact Page's public representations.
/// Only when that Page has no public representation in the selected locale does its authored
/// same-Page missing-translation policy decide: `default` falls back to the Site default, `strict` reports
/// nothing, and `locale` names one full locale *that the Site declares*. A policy naming a locale the Site does
/// not declare is not a destination and yields nothing, so no fallback can leave the Site's declared set.
fn select_locale<'a>(
    site: &SiteViewV1,
    page: &'a PageViewV1,
    request: &TrustedRequestV1,
    consulted: &mut ConsultedV1,
) -> Option<(&'a RouteEntryV1, LocaleSelectionSourceV1)> {
    let (locale, source) = select_site_locale(site, request, consulted);
    if let Some(route) = page.public_route_matching(&locale) {
        return Some((route, source));
    }
    match &page.missing_translation {
        crate::publication_manifest::DeclaredMissingTranslation::Default => {
            if locale.eq_ignore_ascii_case(&site.default_locale) {
                // The default is the locale that just failed: there is nothing left to fall back to.
                return None;
            }
            page.public_route_matching(&site.default_locale)
                .map(|route| (route, LocaleSelectionSourceV1::SiteDefault))
        }
        crate::publication_manifest::DeclaredMissingTranslation::Strict => None,
        crate::publication_manifest::DeclaredMissingTranslation::Locale(fallback) => {
            if !site.supports_locale(fallback) {
                return None;
            }
            page.public_route_matching(fallback)
                .map(|route| (route, LocaleSelectionSourceV1::MissingTranslationLocale))
        }
    }
}

/// Stage one: the locale this **Site** would choose for one request, and where that choice came from.
///
/// Only a locale the Site declares can be selected, so the answer is always a locale the Site could serve
/// somewhere — which is exactly what makes "the Page has no representation in it" a real missing translation
/// rather than an unsupported tag.
fn select_site_locale(
    site: &SiteViewV1,
    request: &TrustedRequestV1,
    consulted: &mut ConsultedV1,
) -> (String, LocaleSelectionSourceV1) {
    if let Some(saved) = request.saved_locale_preference() {
        consulted.saved_preference = true;
        // A saved preference must be a **full locale this Site supports**, so it is compared to the declared
        // locales and to nothing else. The declared mapping table is a *browser* convenience — it translates
        // the bare language tags a browser sends — and it is deliberately not applied here: a stored
        // preference is a decision the Site made for this visitor, so `en` is not `en-001`.
        if let Some(locale) = site.supported_locale_matching(saved) {
            return (locale.to_owned(), LocaleSelectionSourceV1::SavedPreference);
        }
    }

    if let Some(field) = request.accept_language() {
        consulted.accept_language = true;
        for tag in ordered_language_tags(field) {
            if let Some(locale) = site.supported_locale_matching(&tag) {
                return (
                    locale.to_owned(),
                    LocaleSelectionSourceV1::AcceptLanguageExact,
                );
            }
            if let Some(mapped) = map_declared_preference(site, &tag)
                && let Some(locale) = site.supported_locale_matching(&mapped)
            {
                return (
                    locale.to_owned(),
                    LocaleSelectionSourceV1::AcceptLanguageMapped,
                );
            }
        }
    }

    (
        site.default_locale.clone(),
        LocaleSelectionSourceV1::SiteDefault,
    )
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

        let mut consulted = ConsultedV1::of(self.ledger.manifest_sha256());

        // 1. The authority, canonicalized through the same profile every authored base went through.
        let Ok(host) = canonicalize_host_v1(request.host()) else {
            return consulted.refused_answer(Kind::MalformedAuthority);
        };
        let origin_key = request_origin_key(request.scheme(), &host, request.port());
        consulted.authority = true;
        // Port zero is not a port any listener can own, so an authority that carries it is malformed rather
        // than merely unbound: it is refused before it can be looked up.
        if request.port() == 0 {
            return consulted.refused_answer(Kind::MalformedAuthority);
        }
        let Some(bindings) = self.origins.get(&origin_key) else {
            return consulted.refused_answer(Kind::UnknownAuthority);
        };

        // 2. The method, before any path is examined.
        if !request.method().is_supported() {
            return consulted.refused_answer(Kind::MethodNotAllowed);
        }

        // 3. The one decoding boundary.
        if request.raw_path().len() > MAX_REQUEST_PATH_BYTES_V1 {
            return consulted.refused_answer(Kind::PathTooLong);
        }
        // A request target that still carries a `?` or `#` was not separated by the adapter, so this boundary
        // cannot know whether the client meant a query, a fragment or a path character: it refuses rather than
        // guessing, and a literal one arrives percent-encoded.
        if request.raw_path().contains(['?', '#']) {
            return consulted.refused_answer(Kind::PathNotSeparatedFromQueryOrFragment);
        }
        let segments = match decode_request_path(request.raw_path()) {
            Ok(segments) => segments,
            Err(kind) => return consulted.refused_answer(kind),
        };
        consulted.path = true;
        // The validated facts are recorded here, at the one place the authority and the target have both been
        // validated, and travel with every answer built from this record. A stage that needs the request's canonical
        // address reads these facts; nothing re-canonicalises the host or re-decodes the target a second time.
        consulted.validated = Some(ValidatedRequestFactsV1::compose(
            origin_key.clone(),
            &segments,
        ));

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
    /// On an **alias** base the correction is stable — the client is using an address that will never be the
    /// canonical one — so the answer is a 308 to the Site's own canonical base, and the canonical base then
    /// answers the entry. That correction is issued only when the canonical base would itself answer: a Site
    /// with no entry preference, or with a landing Page that has no eligible public representation for this
    /// request, is refused as not-found instead, because a 308 to a base that will 404 is a correction to
    /// nothing. The check needs no preference: it asks whether *any* public representation of the landing Page
    /// exists, which is a declared fact and not a negotiation.
    ///
    /// On the canonical base the answer is the entry preference itself, which is by nature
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
            if !site.has_public_landing() {
                return consulted.refused_answer(Kind::NoEligibleRepresentation);
            }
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

impl SiteViewV1 {
    /// Whether the Site's entry preference names a Page with at least one public representation.
    ///
    /// It answers a *declared* question — does this Site have an entry at all — and never negotiates: a Site
    /// whose landing Page exists only as unlisted content has no entry a redirect could honestly correct to.
    fn has_public_landing(&self) -> bool {
        let Some(landing) = self.landing.as_ref() else {
            return false;
        };
        self.pages
            .get(landing.as_str())
            .is_some_and(|page| page.routes.iter().any(|route| !route.unlisted))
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
                let unlisted = claim.intent().is_unlisted();
                // An unlisted representation is reachable only through its own canonical address. A request
                // that arrived on an alias base must therefore be refused **before** any redirect is built:
                // a 308 here would publish the unlisted canonical URL as a `Location`, which is exactly the
                // discovery the visibility contract forbids.
                if unlisted && binding.is_alias {
                    return consulted.refused_answer(Kind::UnlistedNotAdvertised);
                }
                let representation = ResolvedRepresentationV1 {
                    owner: claim.owner().clone(),
                    canonical_url: canonical_url(&site.canonical, &path),
                    unlisted,
                };
                let canonical_spelling = is_canonical_spelling(&path, segments);
                // A request whose only difference is the **ASCII case of the locale segment** names this same
                // route, so a public claim corrects it to its canonical spelling. An unlisted claim may not:
                // a 308 would publish the unlisted canonical URL as a `Location`, so it is served at the
                // request's own spelling instead, which advertises nothing the client did not already name.
                if unlisted
                    && !canonical_spelling
                    && !binding.is_alias
                    && claim.locale_normalised_path()
                        == crate::manifest_route_ledger::locale_normalised_path(
                            segments,
                            claim.locale_segment_index(),
                        )
                {
                    return consulted.stable_answer(ResolutionIntentV1::Serve(representation));
                }
                // A stable correction whenever the client is not already at the canonical address: another
                // origin, or a spelling that is not the one the canonical URL uses.
                if binding.is_alias || !canonical_spelling {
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
                // A locale-less entry on an **alias** base is corrected to the canonical entry *before* any
                // negotiation: the correction is stable, so it must not depend on — or even look at — a
                // preference, and it must not fail because a preference happens to select nothing. The client
                // re-resolves at the canonical entry, where the ladder runs once.
                if binding.is_alias {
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
