//! The validated concurrent Site address binding boundary —
//! version 2.0.0 of the [Site addressing contract](../../.documents/site-addressing.md).
//!
//! One Entity may publish every authored Site concurrently, each with exactly one canonical
//! `http:`/`https:` base and up to eight explicit migration aliases. This module is the **one
//! address authority** for that model: it canonicalises every authored base with the pinned
//! IDNA / UTS #46 implementation the archived charter §6A.7 selects by exact version
//! (`idna` 1.1.0 over `idna_adapter` 1.2.2, which resolves onto the same locked ICU4X 2.4.0
//! Unicode 18 / CLDR 49 data the route preflight uses), and it builds **one global
//! nonoverlapping index** over every canonical and alias claim.
//!
//! # What this is, and what it is not
//!
//! It is a pure, in-memory derivation from an already-parsed 2.0.0 manifest candidate. It reads no
//! file, opens no socket, resolves no DNS name, loads no provider, holds no handle and mutates no
//! global. It is **not** a router, a request resolver, a redirect emitter, a canonical-URL
//! producer, a published artefact, a release or a deployment, and it never lets a `Host` or
//! forwarding header create authority. [`ValidatedSiteAddressIndexV1`] reports every authority
//! claim as a constant `false`.
//!
//! # Host canonicalisation is not handwritten
//!
//! No IDNA rule is transcribed here. The host goes through `idna::uts46::Uts46::to_ascii` with the
//! explicit flags this profile requires — `AsciiDenyList::STD3` (strict LDH host syntax, so no
//! underscore, space, control or separator character survives), `Hyphens::Check` (no leading or
//! trailing hyphen and no misplaced `--`) and `DnsLength::Verify` (63-byte labels and a 253-byte
//! name) — and the result is the ASCII A-label form. That is non-transitional UTS #46, so `faß.de`
//! canonicalises to `xn--fa-hia.de`; upper-case and full-width host spellings canonicalise to the
//! same lowercase ASCII name, which is exactly what makes two authored bases compare equal.
//!
//! # A browser must reach the origin this boundary validated
//!
//! The canonical ASCII host is exactly the string a browser hands to its IPv4 parser, so that parser
//! is applied to it here: a special-scheme host that "ends in a number" is an IPv4 address under the
//! WHATWG URL Standard, and a failure there fails the whole host. `127.1`, `2130706433`,
//! `0x7f.0.0.1`, `0177.0.0.1`, `1.2.3.4.5` and `example.999` are therefore **refused**, not accepted
//! as independent DNS origins that no browser could ever visit; only the canonical dotted-decimal
//! spelling of the address a browser derives — `192.0.2.10` and friends — is accepted, beside
//! bracketed IPv6 and every genuine non-numeric DNS name. This is checked on the normalised output,
//! so an authored U-label or full-width spelling that canonicalises into a numeric host is caught by
//! the same rule.
//!
//! # Comparison authority
//!
//! The comparison of one normalized authority is its **origin**: scheme, canonical host and
//! *effective* port, with `:443`/`:80` collapsed into the scheme's default and therefore never
//! rendered. Prefix identity is compared through [`crate::pinned_fold_key_v1`] — the same pinned
//! NFC → full default case folding → NFC key the Unicode route preflight uses — so the address
//! boundary instantiates no second Unicode profile. The authored prefix grammar `[a-z][a-z0-9-]*`
//! is already lowercase ASCII, so the fold key can only ever equal the exact spelling here; it is
//! applied anyway so the rule is implemented once, in one place, rather than restated.
//!
//! # Whole-candidate, order-independent collisions
//!
//! Claims are grouped by origin and sorted by segment vector, owner and alias ordinal before they
//! are compared, and each claim is compared with its immediate predecessor. Because descendants of
//! a prefix are contiguous in that order, this detects **every** identical or ancestor/descendant
//! pair, including the origin-root prefix overlapping any other prefix, and it does so identically
//! whatever order the authored array used. Sibling disjoint prefixes are allowed, and different
//! origins may reuse any path. Refusals name owners, never array indices, so a refusal reads the
//! same when the authored order changes.

use std::collections::BTreeSet;
use std::fmt;
use std::net::{Ipv4Addr, Ipv6Addr};

use idna::uts46::{AsciiDenyList, DnsLength, Hyphens, Uts46};

use solo_domain::{EntityIdV1, PageIdV1};

use crate::manifest_unicode_route_literals::pinned_fold_key_v1;
use crate::publication_manifest::{
    ParsedManifestCandidateV1, ParsedManifestV2, SiteBindingOwnerV2, SiteBindingV2,
};

/// The address profile this boundary enforces, as a stable token.
pub const SITE_ADDRESS_PROFILE_V1: &str = "icu4x-idna-uts46-nontransitional-strict-host";

/// The exact `idna` release the archived charter §6A.7 selects for host canonicalisation.
pub const IDNA_CRATE_VERSION_V1: &str = "1.1.0";

/// The exact `idna_adapter` release pinned beside it, so the UTS #46 tables cannot drift onto a
/// different Unicode data source than the one this boundary is tested against.
pub const IDNA_ADAPTER_VERSION_V1: &str = "1.2.2";

/// The most aliases one binding may declare (§6.2J.1).
pub const MAX_SITE_BINDING_ALIASES_V1: usize = 8;

/// The most segments one canonical or alias prefix may carry (§6.2J.1).
pub const MAX_SITE_PREFIX_SEGMENTS_V1: usize = 5;

/// The most bytes one received request target's path may carry, before decoding.
///
/// The bound lives here because it is an **address** bound: it decides which authored coordinate a client can
/// ever name. The request resolver applies it to the raw target it receives, and every authority that creates a
/// coordinate — a Site base, a migration alias, a route or entry claim, a media address — applies this same
/// number to the coordinate it creates. One number, one authority: an authored address that no request could
/// reach is refused where it is authored, never accepted and then found unusable at the response boundary.
pub const MAX_REQUEST_TARGET_PATH_BYTES_V1: usize = 2_048;

/// The request-target byte length of one path coordinate once a conforming client encodes it.
///
/// A path character that may appear literally in a path costs one byte: the RFC 3986 `unreserved` and
/// `sub-delims` sets, plus `:`, `@` and the `/` separator. Every other byte of the coordinate's UTF-8 encoding
/// costs three, because it has to be percent-escaped. This is the shortest encoding a client can send, so it is
/// the length that decides whether a coordinate is reachable at all — never the byte count of the decoded
/// spelling, which would understate the target a client must actually send for a non-ASCII route.
#[must_use]
pub fn encoded_path_bytes_v1(path: &str) -> usize {
    path.bytes()
        .map(|byte| if is_literal_path_byte(byte) { 1 } else { 3 })
        .sum()
}

/// Whether one path coordinate can be named by a request at all.
#[must_use]
pub fn path_is_reachable_v1(path: &str) -> bool {
    encoded_path_bytes_v1(path) <= MAX_REQUEST_TARGET_PATH_BYTES_V1
}

/// The path of one coordinate, which may be a bare path or a whole absolute address.
///
/// A coordinate with no path at all is the origin root, so its path is the empty string — the same spelling a
/// root base uses. `None` is returned only for text that is neither: no leading `/` and no `scheme://`.
#[must_use]
pub fn coordinate_path_v1(coordinate: &str) -> Option<&str> {
    if coordinate.starts_with('/') {
        return Some(coordinate);
    }
    let authority = coordinate.split_once("://")?.1;
    Some(match authority.find('/') {
        Some(index) => &authority[index..],
        None => "",
    })
}

/// Whether one coordinate — a bare path or a whole absolute address — can be named by a request at all.
#[must_use]
pub fn coordinate_is_reachable_v1(coordinate: &str) -> bool {
    coordinate_path_v1(coordinate).is_some_and(path_is_reachable_v1)
}

/// Whether one byte may stand literally in a request path instead of being percent-escaped.
///
/// The two RFC 3986 sets a path admits literally, plus `:`, `@` and the separator itself. Bytes outside this set
/// — control characters, spaces, the delimiters that mean something else, and every non-ASCII byte — must be
/// escaped, so each costs three bytes of the target.
const fn is_literal_path_byte(byte: u8) -> bool {
    matches!(
        byte,
        b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'.'
            | b'_'
            | b'~'
            | b'!'
            | b'$'
            | b'&'
            | b'\''
            | b'('
            | b')'
            | b'*'
            | b'+'
            | b','
            | b';'
            | b'='
            | b':'
            | b'@'
            | b'/'
    )
}

/// Prefix namespaces that are never an authored Site address.
///
/// These are the product's §6.2C namespace roots. A Site prefix may not impersonate one, so
/// `/content/...`, `/platform/...` and `/contracts/...` are refused rather than reserved for a
/// later release. The set is deliberately narrow and cited; it is not a general path denylist.
pub const RESERVED_PREFIX_NAMESPACES_V1: [&str; 3] = ["content", "platform", "contracts"];

/// The two authored schemes. HTTP stays a valid declared address (§6.2J.1); HTTPS is preferred for
/// public use and a deployment policy may disallow it without redefining this authored model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SiteAddressSchemeV1 {
    /// `http:` — explicitly supported for compatible local or declared delivery.
    Http,
    /// `https:` — the preferred public scheme.
    Https,
}

impl SiteAddressSchemeV1 {
    /// The stable token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
        }
    }

    /// The scheme's default port, which is normalized away before any comparison.
    #[must_use]
    pub const fn default_port(self) -> u16 {
        match self {
            Self::Http => 80,
            Self::Https => 443,
        }
    }
}

impl fmt::Display for SiteAddressSchemeV1 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.token())
    }
}

/// One canonical host: a UTS #46 ASCII DNS name or a normalised IP literal.
///
/// The value is already in its single canonical spelling — lowercase A-label form for a DNS name,
/// the compressed lowercase form for IPv6 — so two authored spellings of one host become equal
/// values here and nowhere else.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CanonicalHostV1 {
    /// A UTS #46 canonicalised DNS name in ASCII A-label form.
    Dns(String),
    /// A dotted-quad IPv4 literal.
    Ipv4(Ipv4Addr),
    /// A bracketed IPv6 literal, stored without its brackets.
    Ipv6(Ipv6Addr),
}

impl CanonicalHostV1 {
    /// The stable kind token.
    #[must_use]
    pub const fn kind_token(&self) -> &'static str {
        match self {
            Self::Dns(_) => "dns",
            Self::Ipv4(_) => "ipv4",
            Self::Ipv6(_) => "ipv6",
        }
    }

    /// Whether the host is an IP literal rather than a DNS name.
    #[must_use]
    pub const fn is_ip_literal(&self) -> bool {
        !matches!(self, Self::Dns(_))
    }

    /// The canonical host text, with an IPv6 literal bracketed as a URL authority requires.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Dns(name) => name.clone(),
            Self::Ipv4(address) => address.to_string(),
            Self::Ipv6(address) => format!("[{address}]"),
        }
    }
}

impl fmt::Display for CanonicalHostV1 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text())
    }
}

/// One canonicalised base address: scheme, canonical host, effective port and prefix segments.
///
/// `explicit_port` records only whether the **canonical text** must render a port, so `:443` on an
/// `https` base and an omitted port become the *same* value: equal addresses compare equal here
/// rather than further downstream.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SiteBaseAddressV1 {
    scheme: SiteAddressSchemeV1,
    host: CanonicalHostV1,
    port: u16,
    explicit_port: bool,
    segments: Vec<String>,
}

impl SiteBaseAddressV1 {
    /// The scheme.
    #[must_use]
    pub const fn scheme(&self) -> SiteAddressSchemeV1 {
        self.scheme
    }

    /// The canonical host.
    #[must_use]
    pub const fn host(&self) -> &CanonicalHostV1 {
        &self.host
    }

    /// The effective port, always present and always the scheme's default when none was authored.
    #[must_use]
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// Whether the canonical text renders the port (that is, whether it is non-default).
    #[must_use]
    pub const fn renders_port(&self) -> bool {
        self.explicit_port
    }

    /// The validated prefix segments, in order. Empty for an origin root.
    #[must_use]
    pub fn segments(&self) -> &[String] {
        &self.segments
    }

    /// The prefix as a path, `""` at the origin root.
    #[must_use]
    pub fn prefix(&self) -> String {
        if self.segments.is_empty() {
            String::new()
        } else {
            format!("/{}", self.segments.join("/"))
        }
    }

    /// The normalized origin — scheme, canonical host and effective port — that owns this claim.
    ///
    /// Two authored bases are compared only when their origin keys are equal, which is what lets
    /// different origins reuse any path while one origin never owns one prefix twice.
    #[must_use]
    pub fn origin_key(&self) -> String {
        let host = self.host.text();
        if self.explicit_port {
            format!("{}://{host}:{}", self.scheme.token(), self.port)
        } else {
            format!("{}://{host}", self.scheme.token())
        }
    }

    /// The canonical base text, with the prefix applied **exactly once**.
    #[must_use]
    pub fn canonical(&self) -> String {
        format!("{}{}", self.origin_key(), self.prefix())
    }

    /// The prefix comparison key, from the one pinned Unicode 18 profile.
    #[must_use]
    pub fn comparison_key(&self) -> String {
        pinned_fold_key_v1(&self.prefix())
    }
}

/// One validated binding: the Site it belongs to, its canonical base, its aliases and its landing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedSiteBindingV1 {
    owner: SiteBindingOwnerV2,
    canonical: SiteBaseAddressV1,
    aliases: Vec<SiteBaseAddressV1>,
    landing: Option<PageIdV1>,
}

impl ValidatedSiteBindingV1 {
    /// The qualified Site this binding addresses.
    #[must_use]
    pub const fn owner(&self) -> &SiteBindingOwnerV2 {
        &self.owner
    }

    /// The one canonical base of this Site.
    #[must_use]
    pub const fn canonical(&self) -> &SiteBaseAddressV1 {
        &self.canonical
    }

    /// The canonicalised migration aliases, in authored order.
    #[must_use]
    pub fn aliases(&self) -> &[SiteBaseAddressV1] {
        &self.aliases
    }

    /// The Site-local landing Page, if any.
    ///
    /// An entry preference for public locale selection only. It is never a publication selector and
    /// never a fallback for an unknown authority.
    #[must_use]
    pub fn landing(&self) -> Option<&PageIdV1> {
        self.landing.as_ref()
    }

    /// How many prefixes, canonical and aliases together, this one Site claims.
    #[must_use]
    pub fn claim_count(&self) -> usize {
        1 + self.aliases.len()
    }
}

/// Why one authored Site address was refused.
///
/// Every token is a fixed ASCII word, so no authored address text can leak through a refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SiteAddressRefusalKindV1 {
    /// No binding was supplied at all.
    NoBindings,
    /// The scheme was not an exact lowercase `http` or `https`.
    SchemeUnsupported,
    /// The value carried no `://` separator, or the authority was missing.
    SchemeMalformed,
    /// The authority was empty.
    EmptyHost,
    /// UTS #46 refused the host under this profile's strict rules.
    HostNotCanonical,
    /// The canonical host ended in a root label dot.
    HostTrailingDot,
    /// The canonical host carried an empty label.
    HostEmptyLabel,
    /// A bracketed literal was not a valid IPv6 address.
    Ipv6LiteralInvalid,
    /// The port was not one or more ASCII digits.
    PortInvalid,
    /// The port was zero or outside `u16`.
    PortOutOfRange,
    /// The authority carried user information.
    CredentialsForbidden,
    /// The value carried a query or a fragment.
    QueryOrFragmentForbidden,
    /// The value carried a control character, a space or a bidi format character.
    UnsafeCharacter,
    /// The value carried a percent escape.
    PercentEscapeForbidden,
    /// The value carried a backslash or another ambiguous separator.
    AmbiguousSeparator,
    /// A prefix segment was empty.
    EmptyPrefixSegment,
    /// A prefix segment was `.` or `..`.
    DotSegmentForbidden,
    /// A prefix carried more than [`MAX_SITE_PREFIX_SEGMENTS_V1`] segments.
    PrefixTooManySegments,
    /// A prefix segment was outside `[a-z][a-z0-9-]*`.
    PrefixSegmentInvalid,
    /// A prefix began with a reserved product namespace.
    PrefixReservedNamespace,
    /// Two claims used the same prefix on one normalized origin.
    DuplicateAddress,
    /// One claim's prefix was an ancestor of another's on one normalized origin.
    NestedAddress,
    /// `defaultSite` named a Site that carries no binding.
    UnboundDefaultSite,
    /// An alias named the same address as its own canonical base.
    AliasEqualsCanonical,
    /// A browser would read the canonical host as a numeric IPv4 address that it does not spell.
    NumericHostAmbiguous,
    /// A canonical base or a migration alias is longer than any request target may be.
    BaseUnreachable,
}

impl SiteAddressRefusalKindV1 {
    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::NoBindings => "no-bindings",
            Self::SchemeUnsupported => "scheme-unsupported",
            Self::SchemeMalformed => "scheme-malformed",
            Self::EmptyHost => "empty-host",
            Self::HostNotCanonical => "host-not-canonical",
            Self::HostTrailingDot => "host-trailing-dot",
            Self::HostEmptyLabel => "host-empty-label",
            Self::Ipv6LiteralInvalid => "ipv6-literal-invalid",
            Self::PortInvalid => "port-invalid",
            Self::PortOutOfRange => "port-out-of-range",
            Self::CredentialsForbidden => "credentials-forbidden",
            Self::QueryOrFragmentForbidden => "query-or-fragment-forbidden",
            Self::UnsafeCharacter => "unsafe-character",
            Self::PercentEscapeForbidden => "percent-escape-forbidden",
            Self::AmbiguousSeparator => "ambiguous-separator",
            Self::EmptyPrefixSegment => "empty-prefix-segment",
            Self::DotSegmentForbidden => "dot-segment-forbidden",
            Self::PrefixTooManySegments => "prefix-too-many-segments",
            Self::PrefixSegmentInvalid => "prefix-segment-invalid",
            Self::PrefixReservedNamespace => "prefix-reserved-namespace",
            Self::DuplicateAddress => "duplicate-address",
            Self::NestedAddress => "nested-address",
            Self::UnboundDefaultSite => "unbound-default-site",
            Self::AliasEqualsCanonical => "alias-equals-canonical",
            Self::NumericHostAmbiguous => "numeric-host-ambiguous",
            Self::BaseUnreachable => "base-unreachable",
        }
    }
}

/// One closed refusal: the reason, the safe structural location of the refused claim, and — for a
/// collision — the safe structural location of the claim it collides with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteAddressRefusalV1 {
    kind: SiteAddressRefusalKindV1,
    location: String,
    conflicts_with: Option<String>,
}

impl SiteAddressRefusalV1 {
    fn new(kind: SiteAddressRefusalKindV1, location: impl Into<String>) -> Self {
        Self {
            kind,
            location: location.into(),
            conflicts_with: None,
        }
    }

    fn collision(
        kind: SiteAddressRefusalKindV1,
        location: impl Into<String>,
        other: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            location: location.into(),
            conflicts_with: Some(other.into()),
        }
    }

    /// The refusal reason.
    #[must_use]
    pub const fn kind(&self) -> SiteAddressRefusalKindV1 {
        self.kind
    }

    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(&self) -> &'static str {
        self.kind.token()
    }

    /// The safe structural location of the refused claim, built only from validated identifiers.
    #[must_use]
    pub fn location(&self) -> &str {
        &self.location
    }

    /// The safe structural location of the other claim, for a collision refusal.
    #[must_use]
    pub fn conflicts_with(&self) -> Option<&str> {
        self.conflicts_with.as_deref()
    }
}

/// Canonicalises one **persisted** base text through this one addressing authority.
///
/// A stored artefact carries its origin and Site base as two separate strings, and nothing downstream may re-invent a
/// second grammar to judge them: this entry point is the same canonicalisation every authored base went through, so a
/// persisted value is accepted only if it is exactly what the manifest validator would have produced. The caller
/// compares the returned value's own [`SiteBaseAddressV1::origin_key`] and [`SiteBaseAddressV1::prefix`] against the two
/// persisted strings, which makes the comparison exact equality rather than a prefix test.
///
/// # Errors
///
/// Returns the closed [`SiteAddressRefusalKindV1`] cause, unchanged from the authored path.
pub fn canonicalize_site_base_v1(
    authored: &str,
) -> Result<SiteBaseAddressV1, SiteAddressRefusalKindV1> {
    parse_base_address_kind(authored)
}

/// Canonicalises one authored base, attaching the safe structural location to any refusal.
fn parse_base_address(
    authored: &str,
    location: &str,
) -> Result<SiteBaseAddressV1, SiteAddressRefusalV1> {
    parse_base_address_kind(authored)
        .map_err(|kind| SiteAddressRefusalV1::new(kind, location.to_owned()))
}

/// Canonicalises one authored base into its single accepted spelling.
///
/// Every step refuses rather than repairs. The one normalization the contract sanctions is
/// performed explicitly: `:443` on `https` and `:80` on `http` collapse into the scheme default, and
/// one trailing slash normalizes away, both of which only ever make two equal bases compare equal.
fn parse_base_address_kind(authored: &str) -> Result<SiteBaseAddressV1, SiteAddressRefusalKindV1> {
    use SiteAddressRefusalKindV1 as Kind;

    // Nothing that can make one address look like another in a terminal, an editor or a log gets
    // past this point: a control character, a space or a bidi format character is refused before
    // the value is even split.
    for character in authored.chars() {
        if character.is_control() || character == ' ' || is_bidi_format(character) {
            return Err(Kind::UnsafeCharacter);
        }
    }

    let (scheme, rest) = split_scheme(authored)?;

    if rest.contains('@') {
        return Err(Kind::CredentialsForbidden);
    }
    if rest.contains('?') || rest.contains('#') {
        return Err(Kind::QueryOrFragmentForbidden);
    }
    if rest.contains('\\') {
        return Err(Kind::AmbiguousSeparator);
    }
    if rest.contains('%') {
        return Err(Kind::PercentEscapeForbidden);
    }

    let (authority, path) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, ""),
    };

    let (host, port) = parse_authority(authority, scheme)?;
    let segments = parse_prefix(path)?;
    let explicit_port = port != scheme.default_port();

    Ok(SiteBaseAddressV1 {
        scheme,
        host,
        port,
        explicit_port,
        segments,
    })
}

/// Splits the authored scheme. Only the exact lowercase canonical spelling is accepted, so a
/// differently-cased scheme is refused rather than rewritten.
fn split_scheme(authored: &str) -> Result<(SiteAddressSchemeV1, &str), SiteAddressRefusalKindV1> {
    let separator = authored
        .find("://")
        .ok_or(SiteAddressRefusalKindV1::SchemeMalformed)?;
    let scheme = match &authored[..separator] {
        "https" => SiteAddressSchemeV1::Https,
        "http" => SiteAddressSchemeV1::Http,
        _ => return Err(SiteAddressRefusalKindV1::SchemeUnsupported),
    };
    let rest = &authored[separator + 3..];
    if rest.is_empty() {
        return Err(SiteAddressRefusalKindV1::EmptyHost);
    }
    Ok((scheme, rest))
}

fn parse_authority(
    authority: &str,
    scheme: SiteAddressSchemeV1,
) -> Result<(CanonicalHostV1, u16), SiteAddressRefusalKindV1> {
    use SiteAddressRefusalKindV1 as Kind;

    if authority.is_empty() {
        return Err(Kind::EmptyHost);
    }

    // A bracketed literal is an IPv6 address, parsed by `std` and re-rendered in its one compressed
    // lowercase form; it is never handed to UTS #46, which would refuse the brackets.
    if let Some(rest) = authority.strip_prefix('[') {
        let close = rest.find(']').ok_or(Kind::Ipv6LiteralInvalid)?;
        let address = rest[..close]
            .parse::<Ipv6Addr>()
            .map_err(|_| Kind::Ipv6LiteralInvalid)?;
        let tail = &rest[close + 1..];
        let port = match tail {
            "" => scheme.default_port(),
            _ => parse_port(tail.strip_prefix(':').ok_or(Kind::AmbiguousSeparator)?)?,
        };
        return Ok((CanonicalHostV1::Ipv6(address), port));
    }

    let (host_text, port_text) = match authority.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    let host = canonical_host(host_text)?;
    let port = match port_text {
        Some(digits) => parse_port(digits)?,
        None => scheme.default_port(),
    };
    Ok((host, port))
}

fn parse_port(digits: &str) -> Result<u16, SiteAddressRefusalKindV1> {
    use SiteAddressRefusalKindV1 as Kind;

    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Kind::PortInvalid);
    }
    let value: u32 = digits.parse().map_err(|_| Kind::PortInvalid)?;
    if value == 0 || value > u32::from(u16::MAX) {
        return Err(Kind::PortOutOfRange);
    }
    Ok(value as u16)
}

/// Canonicalises one authored **host** exactly as the address boundary does.
///
/// This is the production function, not a second implementation: [`parse_authority`] reaches it for
/// every authored base, so what the conformance corpora measure here is what a manifest submission is
/// judged by. It exists as a public entry so the pinned UTS #46 and WHATWG corpora can exercise the
/// validator case by case instead of synthesising a manifest per case.
///
/// The argument is a host as it appears in an authority: a bracketed IPv6 literal keeps its brackets,
/// nothing else may carry a colon, and no port, user information, query or fragment is accepted here
/// because the authority parser deals with those before the host is canonicalised.
///
/// # Errors
///
/// Every refusal is a [`SiteAddressRefusalKindV1`]: the UTS #46 profile's own refusal
/// ([`SiteAddressRefusalKindV1::HostNotCanonical`]), a trailing root dot, an empty label, an invalid
/// bracketed literal, or the browser-numeric rule this profile adds on top of UTS #46. Each is a
/// deliberate part of the accepted profile rather than an accident of the implementation.
pub fn canonicalize_host_v1(authored: &str) -> Result<CanonicalHostV1, SiteAddressRefusalKindV1> {
    use SiteAddressRefusalKindV1 as Kind;

    if let Some(rest) = authored.strip_prefix('[') {
        let close = rest.find(']').ok_or(Kind::Ipv6LiteralInvalid)?;
        if close + 1 != rest.len() {
            return Err(Kind::AmbiguousSeparator);
        }
        let address = rest[..close]
            .parse::<Ipv6Addr>()
            .map_err(|_| Kind::Ipv6LiteralInvalid)?;
        return Ok(CanonicalHostV1::Ipv6(address));
    }
    if authored.contains(':') {
        return Err(Kind::PortInvalid);
    }
    canonical_host(authored)
}

/// Canonicalises one authored host through the pinned UTS #46 implementation.
///
/// UTS #46 output is exactly the string a browser hands to its IPv4 parser, so the browser
/// interpretation of the canonical form is checked here and nowhere else: a host a browser would
/// read as an address must **be** that address in its one canonical dotted-decimal spelling,
/// otherwise two validated origins could collapse in ordinary navigation.
fn canonical_host(text: &str) -> Result<CanonicalHostV1, SiteAddressRefusalKindV1> {
    use SiteAddressRefusalKindV1 as Kind;

    if text.is_empty() {
        return Err(Kind::EmptyHost);
    }
    if text.ends_with('.') {
        return Err(Kind::HostTrailingDot);
    }

    let ascii = Uts46::new()
        .to_ascii(
            text.as_bytes(),
            AsciiDenyList::STD3,
            Hyphens::Check,
            DnsLength::Verify,
        )
        .map_err(|_| Kind::HostNotCanonical)?;
    let ascii = ascii.as_ref();

    if ascii.is_empty() {
        return Err(Kind::EmptyHost);
    }
    if ascii.split('.').any(str::is_empty) {
        return Err(Kind::HostEmptyLabel);
    }

    // WHATWG URL Standard: a special-scheme host that "ends in a number" is an IPv4 address, and a
    // failure there fails the whole host rather than falling back to a name. Only the canonical
    // dotted-decimal spelling of the resulting address is accepted, so `127.1`, `2130706433`,
    // `0x7f.0.0.1` and `0177.0.0.1` are refused instead of becoming independent DNS origins that a
    // browser can never reach.
    if !ends_in_a_number(ascii) {
        return Ok(CanonicalHostV1::Dns(ascii.to_owned()));
    }
    let address = parse_browser_ipv4(ascii).ok_or(Kind::NumericHostAmbiguous)?;
    if address.to_string() != ascii {
        return Err(Kind::NumericHostAmbiguous);
    }
    Ok(CanonicalHostV1::Ipv4(address))
}

/// The WHATWG URL Standard's "ends in a number" test.
///
/// The last non-empty part is a number when it is all ASCII digits — which includes an octal-looking
/// `08` that the number parser would reject — or when the **same** IPv4 number parser accepts it. A
/// bare `0x`/`0X` is that parser's documented zero, so it ends in a number here too. Both branches are
/// needed and neither may be a private re-implementation: the digit branch is the standard's step 4,
/// and the value branch is its step 5, so a spelling the parser rejects but a browser still treats as
/// numeric cannot slip through as a DNS name.
fn ends_in_a_number(host: &str) -> bool {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.len() > 1 && parts.last() == Some(&"") {
        parts.pop();
    }
    let Some(last) = parts.last() else {
        return false;
    };
    if !last.is_empty() && last.bytes().all(|byte| byte.is_ascii_digit()) {
        return true;
    }
    // Any outcome other than a definite non-number counts, so an overflowing numeric part still ends
    // in a number and therefore still reaches the parser, which fails the host.
    !matches!(ipv4_number_value(last), Ipv4NumberV1::NotANumber)
}

/// The WHATWG URL Standard's "IPv4 parser", returning the address it denotes.
///
/// Each part is parsed in the radix its spelling selects — `0x`/`0X` hex, a leading `0` octal,
/// otherwise decimal — the leading parts must fit in one octet, and fewer than four parts are
/// widened into the trailing octets. Any overflow, empty part, more than four parts or non-numeric
/// part fails the whole parse, exactly as a browser fails the whole host.
fn parse_browser_ipv4(host: &str) -> Option<Ipv4Addr> {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.len() > 1 && parts.last() == Some(&"") {
        parts.pop();
    }
    if parts.is_empty() || parts.len() > 4 {
        return None;
    }

    let mut numbers: Vec<u64> = Vec::with_capacity(parts.len());
    for part in &parts {
        match ipv4_number_value(part) {
            Ipv4NumberV1::Value(number) => numbers.push(u64::from(number)),
            // A non-number or an overflowing number fails the whole host, exactly as a browser fails
            // `http://0x100000000/` rather than treating it as a name.
            Ipv4NumberV1::NotANumber | Ipv4NumberV1::Overflow => return None,
        }
    }

    let count = numbers.len();
    // Widened into `u64` so the single-part limit of 2^32 is expressible without overflow.
    let mut value: u64 = 0;
    for (index, number) in numbers.iter().enumerate() {
        if index + 1 == count {
            // The final part supplies every octet the leading parts left over.
            let limit = 256_u64.pow(u32::try_from(4 - (count - 1)).ok()?);
            if *number >= limit {
                return None;
            }
            value = value.checked_add(*number)?;
        } else {
            if *number > 255 {
                return None;
            }
            value = value
                .checked_add(number.checked_mul(256_u64.pow(u32::try_from(3 - index).ok()?))?)?;
        }
    }
    let value = u32::try_from(value).ok()?;
    Some(Ipv4Addr::from(value))
}

/// One "IPv4 number" as a value, in the radix its own spelling selects.
///
/// This is the single classifier: [`ends_in_a_number`] and [`parse_browser_ipv4`] both delegate here,
/// so classification and evaluation cannot disagree. A bare `0x`/`0X` is the standard's zero, and a
/// leading `0` selects octal, which is why `08` is classified numeric yet fails to parse.
///
/// # Recognition and magnitude are separate facts
///
/// A spelling is **lexically** a number as soon as its characters are valid in the radix it selects.
/// Whether that number then fits in 32 bits is a different question, and a browser answers the first
/// one when it decides the host "ends in a number" and only then attempts the parse. Folding both into
/// one `Option` made `0x100000000` look like a non-number, so it was accepted as a DNS name even
/// though every browser reads it as a numeric host and then fails it. [`Ipv4NumberV1`] keeps the two
/// facts apart, which is why an overflowing numeric part classifies as numeric and still refuses.
fn ipv4_number_value(part: &str) -> Ipv4NumberV1 {
    if part.is_empty() {
        return Ipv4NumberV1::NotANumber;
    }
    let (digits, radix) =
        if let Some(rest) = part.strip_prefix("0x").or_else(|| part.strip_prefix("0X")) {
            (rest, 16_u32)
        } else if part.len() >= 2 && part.starts_with('0') {
            (&part[1..], 8)
        } else {
            (part, 10)
        };
    if digits.is_empty() {
        // `0` and a bare `0x` are both the value zero in the standard.
        return Ipv4NumberV1::Value(0);
    }
    let valid = match radix {
        16 => digits.bytes().all(|byte| byte.is_ascii_hexdigit()),
        8 => digits.bytes().all(|byte| (b'0'..=b'7').contains(&byte)),
        _ => digits.bytes().all(|byte| byte.is_ascii_digit()),
    };
    if !valid {
        return Ipv4NumberV1::NotANumber;
    }
    // Lexically a number from here on. Accumulate in `u64` so a value beyond `u32` is still detected
    // as numeric, and saturate to `Overflow` rather than discarding that fact.
    let mut value: u64 = 0;
    for byte in digits.bytes() {
        let digit = match (byte as char).to_digit(radix) {
            Some(digit) => u64::from(digit),
            // Unreachable after the radix test above, but a refusal beats a panic.
            None => return Ipv4NumberV1::Overflow,
        };
        let Some(next) = value
            .checked_mul(u64::from(radix))
            .and_then(|scaled| scaled.checked_add(digit))
        else {
            return Ipv4NumberV1::Overflow;
        };
        if next > u64::from(u32::MAX) {
            return Ipv4NumberV1::Overflow;
        }
        value = next;
    }
    u32::try_from(value).map_or(Ipv4NumberV1::Overflow, Ipv4NumberV1::Value)
}

/// What one authored part of a numeric-looking host is.
///
/// The three outcomes exist so that "is this a number" and "does it fit" stay separate: a browser
/// treats `0x100000000` as a numeric host and then fails it, which is a refusal, never a DNS name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ipv4NumberV1 {
    /// Not numeric in its own radix. The only outcome that lets a host be a DNS name.
    NotANumber,
    /// Numeric, but larger than 32 bits. Numeric for classification; fatal for the parse.
    Overflow,
    /// A representable number.
    Value(u32),
}

/// Validates the optional prefix: `""` or `/seg/seg`, 0–5 segments of `[a-z][a-z0-9-]*`.
fn parse_prefix(path: &str) -> Result<Vec<String>, SiteAddressRefusalKindV1> {
    use SiteAddressRefusalKindV1 as Kind;

    if path.is_empty() || path == "/" {
        return Ok(Vec::new());
    }
    let body = path.strip_prefix('/').ok_or(Kind::AmbiguousSeparator)?;
    // The one sanctioned normalization: a single trailing slash is not part of the canonical base.
    let body = body.strip_suffix('/').unwrap_or(body);

    let mut segments: Vec<String> = Vec::new();
    for segment in body.split('/') {
        if segment.is_empty() {
            return Err(Kind::EmptyPrefixSegment);
        }
        if segment == "." || segment == ".." {
            return Err(Kind::DotSegmentForbidden);
        }
        if !is_prefix_segment(segment) {
            return Err(Kind::PrefixSegmentInvalid);
        }
        if segments.is_empty() && RESERVED_PREFIX_NAMESPACES_V1.contains(&segment) {
            return Err(Kind::PrefixReservedNamespace);
        }
        segments.push(segment.to_owned());
    }
    if segments.len() > MAX_SITE_PREFIX_SEGMENTS_V1 {
        return Err(Kind::PrefixTooManySegments);
    }
    Ok(segments)
}

/// `[a-z][a-z0-9-]*`, checked byte-wise so no Unicode case operation can widen it.
fn is_prefix_segment(segment: &str) -> bool {
    let mut bytes = segment.bytes();
    match bytes.next() {
        Some(first) if first.is_ascii_lowercase() => {}
        _ => return false,
    }
    bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// The Unicode bidi format characters, which no authored address may carry.
fn is_bidi_format(character: char) -> bool {
    matches!(
        character,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

impl fmt::Display for SiteAddressRefusalV1 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.kind.token())?;
        formatter.write_str(" at ")?;
        formatter.write_str(&self.location)
    }
}

/// One claim in the global index: which Site owns it, where it was authored, and its address.
struct AddressClaimV1<'a> {
    owner: &'a SiteBindingOwnerV2,
    address: &'a SiteBaseAddressV1,
    /// `None` for the canonical base, `Some(ordinal)` for an alias.
    alias_ordinal: Option<usize>,
}

impl AddressClaimV1<'_> {
    /// The safe structural location of this claim: owners only, never an array index.
    fn location(&self) -> String {
        match self.alias_ordinal {
            Some(ordinal) => format!("{}.aliases[{ordinal}]", self.owner.location()),
            None => format!("{}.canonical", self.owner.location()),
        }
    }
}

/// The whole-candidate validated address index: one Entity's Sites, each with one canonical base
/// and its aliases, proved to be mutually nonoverlapping.
///
/// It carries **no** authority. [`Self::is_publication_authorized`],
/// [`Self::is_public_route_authority`], [`Self::is_http`], [`Self::is_derived_output`],
/// [`Self::is_release`] and [`Self::is_deployment`] are constant `false`; this type is an input for
/// the later complete route ledger, not a route, a redirect, a canonical-URL producer or a
/// publication decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedSiteAddressIndexV1 {
    entity: EntityIdV1,
    bindings: Vec<ValidatedSiteBindingV1>,
    default_site: Option<SiteBindingOwnerV2>,
    claim_count: usize,
    origin_count: usize,
}

impl ValidatedSiteAddressIndexV1 {
    /// The Entity these bindings belong to, so the index is bound to one manifest snapshot.
    #[must_use]
    pub const fn entity(&self) -> &EntityIdV1 {
        &self.entity
    }

    /// The validated bindings, in authored order.
    #[must_use]
    pub fn bindings(&self) -> &[ValidatedSiteBindingV1] {
        &self.bindings
    }

    /// The one binding of a qualified Site, if it is bound.
    #[must_use]
    pub fn binding(&self, owner: &SiteBindingOwnerV2) -> Option<&ValidatedSiteBindingV1> {
        self.bindings
            .iter()
            .find(|binding| binding.owner() == owner)
    }

    /// The optional operator entry preference, exactly as authored.
    #[must_use]
    pub fn default_site(&self) -> Option<&SiteBindingOwnerV2> {
        self.default_site.as_ref()
    }

    /// How many prefixes — canonical and alias — the whole index proves distinct.
    #[must_use]
    pub const fn claim_count(&self) -> usize {
        self.claim_count
    }

    /// How many distinct normalized origins carry a claim.
    #[must_use]
    pub const fn origin_count(&self) -> usize {
        self.origin_count
    }

    /// Whether anything here authorizes publication. Always `false`.
    #[must_use]
    pub const fn is_publication_authorized(&self) -> bool {
        false
    }

    /// Whether anything here is public route authority. Always `false`.
    #[must_use]
    pub const fn is_public_route_authority(&self) -> bool {
        false
    }

    /// Whether anything here serves HTTP. Always `false`.
    #[must_use]
    pub const fn is_http(&self) -> bool {
        false
    }

    /// Whether anything here is derived output. Always `false`.
    #[must_use]
    pub const fn is_derived_output(&self) -> bool {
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

/// Validates the whole address set of one 2.0.0 manifest candidate.
///
/// A thin wrapper over [`validate_site_address_bindings_v1`], so the manifest path, an explicitly
/// migrated 1.0.0 manifest and a test fixture all pass through the **same** authority.
///
/// # Errors
///
/// Returns one [`SiteAddressRefusalV1`] for the first refused base and for every collision, with a
/// whole-candidate refusal and no partial index.
pub fn validate_manifest_site_addresses_v1(
    candidate: &ParsedManifestV2,
) -> Result<ValidatedSiteAddressIndexV1, SiteAddressRefusalV1> {
    validate_site_address_bindings_v1(
        candidate.entity().id(),
        candidate.site_bindings(),
        candidate.default_site(),
    )
}

/// Validates an authored binding set against the one Entity that owns it.
///
/// This is the **one** address authority: every canonical base, every alias and the optional
/// `defaultSite` are canonicalised here and then placed in a single global index, so nothing is
/// accepted that has not been compared with every other claim.
///
/// # Errors
///
/// Returns one [`SiteAddressRefusalV1`] for the first refused base and for every identical or
/// ancestor/descendant prefix pair on one normalized origin.
pub fn validate_site_address_bindings_v1(
    entity: &EntityIdV1,
    bindings: &[SiteBindingV2],
    default_site: Option<&SiteBindingOwnerV2>,
) -> Result<ValidatedSiteAddressIndexV1, SiteAddressRefusalV1> {
    use SiteAddressRefusalKindV1 as Kind;

    if bindings.is_empty() {
        return Err(SiteAddressRefusalV1::new(Kind::NoBindings, "siteBindings"));
    }

    let mut validated: Vec<ValidatedSiteBindingV1> = Vec::with_capacity(bindings.len());
    for binding in bindings {
        let owner = binding.owner();
        let canonical_location = format!("{}.canonical", owner.location());
        let canonical = parse_base_address(binding.canonical(), &canonical_location)?;
        // The base region is a coordinate a client must be able to name: an entry request, an alias correction or a
        // route under it all begin with this path. A prefix so long that the target itself exceeds the transport
        // bound is refused here, where the binding is authored, and not left for a request to discover.
        require_reachable_base_v1(&canonical, &canonical_location)?;

        let mut aliases: Vec<SiteBaseAddressV1> = Vec::with_capacity(binding.aliases().len());
        for (ordinal, authored) in binding.aliases().iter().enumerate() {
            let location = format!("{}.aliases[{ordinal}]", owner.location());
            let address = parse_base_address(authored, &location)?;
            // An alias that canonicalises onto its own canonical base is not a migration alias.
            if address == canonical {
                return Err(SiteAddressRefusalV1::new(
                    Kind::AliasEqualsCanonical,
                    location,
                ));
            }
            // An alias is reachable in its own right or it is not a migration alias at all: a short canonical base
            // does not excuse an alias no request can name, because the client that holds the old address sends it.
            require_reachable_base_v1(&address, &location)?;
            aliases.push(address);
        }

        validated.push(ValidatedSiteBindingV1 {
            owner: owner.clone(),
            canonical,
            aliases,
            landing: binding.landing().cloned(),
        });
    }

    if let Some(default) = default_site
        && !validated.iter().any(|binding| binding.owner() == default)
    {
        return Err(SiteAddressRefusalV1::new(
            Kind::UnboundDefaultSite,
            "defaultSite",
        ));
    }

    validate_global_collisions_v1(&validated)?;

    let claim_count: usize = validated
        .iter()
        .map(ValidatedSiteBindingV1::claim_count)
        .sum();
    let origins: BTreeSet<String> = validated
        .iter()
        .flat_map(|binding| std::iter::once(&binding.canonical).chain(binding.aliases.iter()))
        .map(SiteBaseAddressV1::origin_key)
        .collect();

    Ok(ValidatedSiteAddressIndexV1 {
        entity: entity.clone(),
        bindings: validated,
        default_site: default_site.cloned(),
        claim_count,
        origin_count: origins.len(),
    })
}

/// Whether one base can be named by a request at all.
///
/// The base region itself is the coordinate measured here — the prefix the client must send. A route under the base
/// is measured by the ledger, which knows every relative suffix the manifest makes under each base; this function
/// refuses the base that is already unreachable on its own account.
fn require_reachable_base_v1(
    address: &SiteBaseAddressV1,
    location: &str,
) -> Result<(), SiteAddressRefusalV1> {
    if path_is_reachable_v1(&address.prefix()) {
        return Ok(());
    }
    Err(SiteAddressRefusalV1::new(
        SiteAddressRefusalKindV1::BaseUnreachable,
        location.to_owned(),
    ))
}

/// The whole-index collision pass.
///
/// Grouping by origin and sorting by segment vector makes every descendant of a prefix contiguous,
/// so comparing each claim with its immediate predecessor detects **every** identical or
/// ancestor/descendant pair. The total order is completed by owner and alias ordinal, so the pair a
/// refusal names does not depend on the authored array order.
fn validate_global_collisions_v1(
    bindings: &[ValidatedSiteBindingV1],
) -> Result<(), SiteAddressRefusalV1> {
    use SiteAddressRefusalKindV1 as Kind;

    let mut claims: Vec<AddressClaimV1<'_>> = Vec::new();
    for binding in bindings {
        claims.push(AddressClaimV1 {
            owner: binding.owner(),
            address: &binding.canonical,
            alias_ordinal: None,
        });
        for (ordinal, alias) in binding.aliases.iter().enumerate() {
            claims.push(AddressClaimV1 {
                owner: binding.owner(),
                address: alias,
                alias_ordinal: Some(ordinal),
            });
        }
    }

    claims.sort_by(|left, right| {
        left.address
            .origin_key()
            .cmp(&right.address.origin_key())
            .then_with(|| left.address.segments().cmp(right.address.segments()))
            .then_with(|| left.owner.cmp(right.owner))
            .then_with(|| left.alias_ordinal.cmp(&right.alias_ordinal))
    });

    for pair in claims.windows(2) {
        let (earlier, later) = (&pair[0], &pair[1]);
        if earlier.address.origin_key() != later.address.origin_key() {
            continue;
        }
        if earlier.address.comparison_key() == later.address.comparison_key() {
            return Err(SiteAddressRefusalV1::collision(
                Kind::DuplicateAddress,
                later.location(),
                earlier.location(),
            ));
        }
        if is_strict_segment_prefix(earlier.address.segments(), later.address.segments()) {
            return Err(SiteAddressRefusalV1::collision(
                Kind::NestedAddress,
                later.location(),
                earlier.location(),
            ));
        }
    }
    Ok(())
}

/// Whether `ancestor` is a strict segment-wise prefix of `descendant`.
///
/// Segment-boundary comparison, never a string prefix, so `/corp` is an ancestor of `/corp/x` and
/// **not** of `/corporate`.
fn is_strict_segment_prefix(ancestor: &[String], descendant: &[String]) -> bool {
    ancestor.len() < descendant.len() && descendant.starts_with(ancestor)
}

/// Why a 1.0.0 manifest's single `base` could not become an explicit 2.0.0 binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SiteAddressMigrationRefusalKindV1 {
    /// The Entity declares more than one Site, so one `base` cannot address them all. The contract
    /// requires explicit bindings rather than guessed allocation.
    MultiSiteLegacyAddress,
    /// `base.landing` names a specific locale, which the 2.0.0 Site-local landing model cannot carry.
    /// Dropping the locale would silently change which representation the entry prefers.
    LandingLocaleNotRepresentable,
    /// `base.landing` names an Entity other than the manifest's own.
    LandingForeignEntity,
    /// `base.landing` names a Page the single Site does not declare.
    LandingUnresolved,
}

impl SiteAddressMigrationRefusalKindV1 {
    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::MultiSiteLegacyAddress => "multi-site-legacy-address",
            Self::LandingLocaleNotRepresentable => "landing-locale-not-representable",
            Self::LandingForeignEntity => "landing-foreign-entity",
            Self::LandingUnresolved => "landing-unresolved",
        }
    }
}

/// One closed migration refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteAddressMigrationRefusalV1 {
    kind: SiteAddressMigrationRefusalKindV1,
    location: &'static str,
}

impl SiteAddressMigrationRefusalV1 {
    /// The refusal reason.
    #[must_use]
    pub const fn kind(&self) -> SiteAddressMigrationRefusalKindV1 {
        self.kind
    }

    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(&self) -> &'static str {
        self.kind.token()
    }

    /// The fixed structural location of the refused declaration.
    #[must_use]
    pub const fn location(&self) -> &'static str {
        self.location
    }
}

impl fmt::Display for SiteAddressMigrationRefusalV1 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.kind.token())?;
        formatter.write_str(" at ")?;
        formatter.write_str(self.location)
    }
}

/// The explicit 1.0.0 → 2.0.0 address transition: one authored `base` becomes one binding.
///
/// # What is preserved, and what is refused
///
/// The single Site's identity and its address are preserved exactly: the canonical base, every
/// alias in authored order, and the landing Page. Nothing is invented — in particular **no**
/// `defaultSite` is created, because an entry preference is an operator decision and not part of
/// the address being migrated.
///
/// A manifest the transition cannot represent is refused rather than approximated:
///
/// * more than one authored Site — one legacy `base` cannot address several Sites, and the contract
///   forbids guessing an allocation;
/// * a `landing` that names a specific locale — 2.0.0 landings are Site-local Page IDs eligible for
///   public locale selection only, so silently dropping the locale would change which
///   representation the entry prefers;
/// * a `landing` naming a foreign Entity, a Site other than the single one, or an undeclared Page.
///
/// The migrated set is not itself authority: pass it to [`MigratedSiteAddressV1::validate`], which
/// runs the **same** authoritative pass a parsed 2.0.0 manifest runs.
///
/// # Errors
///
/// Returns one [`SiteAddressMigrationRefusalV1`] with a fixed structural location.
pub fn migrate_v1_single_site_address_v1(
    candidate: &ParsedManifestCandidateV1,
) -> Result<MigratedSiteAddressV1, SiteAddressMigrationRefusalV1> {
    use SiteAddressMigrationRefusalKindV1 as Kind;

    let entity = candidate.entity();
    let mut sites = Vec::new();
    for facet in entity.facets() {
        for site in facet.sites() {
            sites.push((facet.id(), site));
        }
    }
    let [(facet_id, site)] = sites.as_slice() else {
        return Err(SiteAddressMigrationRefusalV1 {
            kind: Kind::MultiSiteLegacyAddress,
            location: "base",
        });
    };

    let base = candidate.base();
    let landing = match base.landing() {
        Some(target) => {
            if target.entity() != entity.id().as_str() {
                return Err(SiteAddressMigrationRefusalV1 {
                    kind: Kind::LandingForeignEntity,
                    location: "base.landing.entity",
                });
            }
            if target.facet() != facet_id.as_str() || target.site() != site.id().as_str() {
                return Err(SiteAddressMigrationRefusalV1 {
                    kind: Kind::LandingUnresolved,
                    location: "base.landing.site",
                });
            }
            if target.locale().is_some() {
                return Err(SiteAddressMigrationRefusalV1 {
                    kind: Kind::LandingLocaleNotRepresentable,
                    location: "base.landing.locale",
                });
            }
            let page = site
                .pages()
                .iter()
                .find(|candidate_page| candidate_page.id().as_str() == target.page())
                .map(|candidate_page| candidate_page.id().clone());
            match page {
                Some(page) => Some(page),
                None => {
                    return Err(SiteAddressMigrationRefusalV1 {
                        kind: Kind::LandingUnresolved,
                        location: "base.landing.page",
                    });
                }
            }
        }
        None => None,
    };

    let binding = SiteBindingV2::from_parts(
        SiteBindingOwnerV2::new((*facet_id).clone(), site.id().clone()),
        base.canonical().to_owned(),
        base.aliases().to_vec(),
        landing,
    );

    Ok(MigratedSiteAddressV1 {
        bindings: vec![binding],
        default_site: None,
    })
}

/// The address section an explicit 1.0.0 → 2.0.0 migration produced.
///
/// It is a *proposal*, not an accepted address set: [`Self::validate`] is what turns it into a
/// [`ValidatedSiteAddressIndexV1`] through the same authority a parsed 2.0.0 manifest uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigratedSiteAddressV1 {
    bindings: Vec<SiteBindingV2>,
    default_site: Option<SiteBindingOwnerV2>,
}

impl MigratedSiteAddressV1 {
    /// The single migrated binding.
    #[must_use]
    pub fn bindings(&self) -> &[SiteBindingV2] {
        &self.bindings
    }

    /// The migrated entry preference. Always `None`: a migration never invents one.
    #[must_use]
    pub const fn default_site(&self) -> Option<&SiteBindingOwnerV2> {
        self.default_site.as_ref()
    }

    /// Validates the migrated set through the one address authority.
    ///
    /// # Errors
    ///
    /// Returns the same [`SiteAddressRefusalV1`] a parsed 2.0.0 manifest would receive — which is how
    /// an unsafe legacy `base` that only passed the v1 shape check is refused here rather than
    /// carried forward.
    pub fn validate(
        &self,
        entity: &EntityIdV1,
    ) -> Result<ValidatedSiteAddressIndexV1, SiteAddressRefusalV1> {
        validate_site_address_bindings_v1(entity, &self.bindings, self.default_site.as_ref())
    }
}
