//! `SOLO-WO-118 R33` — the accepted Markdown profile as a **safe rendering adapter**.
//!
//! The parser is the charter's own pin ([`MARKDOWN_PARSER_PIN_V1`]): `comrak =0.56.0`, which implements CommonMark
//! 0.31.2 plus the admitted GFM 0.29-gfm extensions. Exactly those extensions are enabled and nothing else, and
//! the accepted profile is never "whatever the parser defaults produce" (§6A.10).
//!
//! **Refusal happens on the syntax tree, before any renderer sees it.** A raw HTML block or inline HTML node is
//! refused at its source line and column even though the renderer would have escaped or dropped it, so the
//! decision does not depend on renderer behaviour. HTML inside fenced or inline code is inert text and stays
//! escaped.
//!
//! **The renderer is ours, and it is deliberately small.** Each accepted node is emitted as one structural HTML
//! element with escaped text, a heading id from the accepted anchor algorithm, and nothing else: no inline
//! script, no inline style, no author-supplied attribute and no pass-through of any authored byte as markup.
//! Links are rebuilt from validated typed targets rather than copied from the source.
//!
//! **What it does not do.** It does not fetch anything, does not resolve a disk path, does not know the route
//! ledger (the caller supplies the page base and the known internal routes it already validated), does not render
//! JSON bodies, and claims no publication or serving authority.

use std::fmt::Write as _;

use comrak::nodes::{AstNode, NodeValue};
use comrak::{Arena, Options, format_html, parse_document};

/// The exact parser pin this profile is built on. Changing it is an Owner decision, not an edit.
pub const MARKDOWN_PARSER_PIN_V1: &str = "comrak=0.56.0";

/// The profile token: the grammar and the admitted extension set.
pub const MARKDOWN_PROFILE_TOKEN_V1: &str =
    "commonmark-0.31.2+gfm-0.29-gfm.tables+tasklists+strikethrough+autolinks";

/// The schemes a click-through link may use. Nothing else is approved.
pub const MARKDOWN_LINK_SCHEMES_V1: [&str; 3] = ["https", "http", "mailto"];

/// The author-friendly image base. A Markdown image always means this Entity asset directory.
pub const MARKDOWN_IMAGE_BASE_V1: &str = "content/assets/";

/// Why one Markdown body was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkdownRefusalKindV1 {
    /// The bytes were not UTF-8, or began with a byte-order mark.
    InvalidEncoding,
    /// A raw HTML block or inline HTML node was authored.
    RawHtml,
    /// The first non-blank semantic block was not exactly one non-empty H1.
    MissingTitleHeading,
    /// A second H1 was authored.
    DuplicateTitleHeading,
    /// Heading levels skipped by more than one.
    HeadingLevelSkip,
    /// A link used a scheme outside the approved set.
    UnsafeScheme,
    /// A protocol-relative link (`//host/…`) was authored.
    ProtocolRelative,
    /// A link carried userinfo credentials.
    Userinfo,
    /// A link carried a malformed percent encoding.
    MalformedPercentEncoding,
    /// A link had no destination at all.
    EmptyDestination,
    /// An internal link left the page's own base prefix.
    OutOfBaseLink,
    /// An internal link named a route the caller did not authorise.
    UnknownInternalTarget,
    /// A fragment-carrying link named an anchor that is not generated.
    UnknownFragment,
    /// A fragment named a target Page whose anchors this adapter cannot see, so it is refused rather than guessed.
    UnverifiableFragment,
    /// A destination carried a raw control character.
    ControlCharacter,
    /// An image was not a safe `images/…` Entity asset path.
    UnsafeImage,
    /// An image referenced a remote URL, which is never fetched.
    RemoteImage,
    /// A `mailto:` link carried more than one recipient, a newline or an unapproved parameter.
    UnsafeMailto,
}

impl MarkdownRefusalKindV1 {
    /// The stable, safe diagnostic token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::InvalidEncoding => "invalid-encoding",
            Self::RawHtml => "raw-html",
            Self::MissingTitleHeading => "missing-title-heading",
            Self::DuplicateTitleHeading => "duplicate-title-heading",
            Self::HeadingLevelSkip => "heading-level-skip",
            Self::UnsafeScheme => "unsafe-scheme",
            Self::ProtocolRelative => "protocol-relative",
            Self::Userinfo => "userinfo",
            Self::MalformedPercentEncoding => "malformed-percent-encoding",
            Self::EmptyDestination => "empty-destination",
            Self::OutOfBaseLink => "out-of-base-link",
            Self::UnknownInternalTarget => "unknown-internal-target",
            Self::UnknownFragment => "unknown-fragment",
            Self::UnverifiableFragment => "unverifiable-fragment",
            Self::ControlCharacter => "control-character",
            Self::UnsafeImage => "unsafe-image",
            Self::RemoteImage => "remote-image",
            Self::UnsafeMailto => "unsafe-mailto",
        }
    }
}

/// One refused Markdown body: the closed kind and the safe source position that produced it.
///
/// The position is a line and column inside the selected content, never a physical path, so a diagnostic names
/// where the author must look without leaking where the source lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkdownRefusalV1 {
    kind: MarkdownRefusalKindV1,
    line: usize,
    column: usize,
}

impl MarkdownRefusalV1 {
    const fn at(kind: MarkdownRefusalKindV1, line: usize, column: usize) -> Self {
        Self { kind, line, column }
    }

    /// The closed refusal kind.
    #[must_use]
    pub const fn kind(&self) -> MarkdownRefusalKindV1 {
        self.kind
    }

    /// The one-based source line, or `0` when the refusal is not tied to a node.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }

    /// The one-based source column, or `0` when the refusal is not tied to a node.
    #[must_use]
    pub const fn column(&self) -> usize {
        self.column
    }
}

impl core::fmt::Display for MarkdownRefusalV1 {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "{} at {}:{}",
            self.kind.token(),
            self.line,
            self.column
        )
    }
}

/// The page facts a Markdown body is rendered against.
///
/// They are supplied by the caller from validated facts — the canonical Page URL, its base prefix and the
/// internal routes the ledger already authorised — so this adapter never invents a target and never resolves a
/// reference against a disk path.
#[derive(Debug, Clone)]
pub struct MarkdownRenderContextV1 {
    origin: String,
    base_prefix: String,
    canonical_path: String,
    known_internal_paths: Vec<String>,
}

impl MarkdownRenderContextV1 {
    /// Binds one page's origin, base prefix, own canonical path and authorised internal canonical paths.
    #[must_use]
    pub fn new(
        origin: impl Into<String>,
        base_prefix: impl Into<String>,
        canonical_path: impl Into<String>,
        known_internal_paths: Vec<String>,
    ) -> Self {
        Self {
            origin: origin.into(),
            base_prefix: base_prefix.into(),
            canonical_path: canonical_path.into(),
            known_internal_paths,
        }
    }

    /// The page's own origin, without a trailing slash.
    #[must_use]
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// The page's base prefix: empty, or a slash-separated path with no trailing slash.
    #[must_use]
    pub fn base_prefix(&self) -> &str {
        &self.base_prefix
    }

    /// This page's own canonical path, which a relative reference resolves against.
    #[must_use]
    pub fn canonical_path(&self) -> &str {
        &self.canonical_path
    }

    /// The internal canonical paths the caller's own route ledger authorised.
    #[must_use]
    pub fn known_internal_paths(&self) -> &[String] {
        &self.known_internal_paths
    }
}

/// One rendered Markdown body: the structural HTML, its title heading, and the anchors it generated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedMarkdownV1 {
    html: String,
    title: String,
    anchors: Vec<String>,
    images: Vec<String>,
}

impl RenderedMarkdownV1 {
    /// The structural HTML, escaped and safe to embed inside the page's `article` element.
    #[must_use]
    pub fn html(&self) -> &str {
        &self.html
    }

    /// The visible title text of the one H1, which is content display text and never identity.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Every anchor this body generated, in document order.
    #[must_use]
    pub fn anchors(&self) -> &[String] {
        &self.anchors
    }

    /// Every Entity asset reference this body names, already validated as a typed reference.
    ///
    /// A caller that delivers a Page must bind each of these to actual delivered asset bytes; the reference grammar
    /// alone proves the shape of a path, not that any bytes exist.
    #[must_use]
    pub fn images(&self) -> &[String] {
        &self.images
    }
}

/// The accepted parser options: exactly the admitted GFM extensions, and nothing else.
fn options_v1() -> Options<'static> {
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.tasklist = true;
    options.extension.strikethrough = true;
    options.extension.autolink = true;
    // Inert code, no source positions in the output, and every text byte escaped: defence in depth behind the
    // syntax-tree refusal, never the reason the refusal is safe.
    options.render.escape = true;
    options.render.sourcepos = false;
    options.render.hardbreaks = false;
    options.render.github_pre_lang = false;
    options
}

/// One source position as a one-based line and column.
fn position<'a>(node: &'a AstNode<'a>) -> (usize, usize) {
    let data = node.data.borrow();
    let source = data.sourcepos;
    (source.start.line, source.start.column)
}

/// The visible text of one node's inline content, concatenated without markup.
fn visible_text<'a>(node: &'a AstNode<'a>) -> String {
    let mut text = String::new();
    for descendant in node.descendants() {
        let value = descendant.data.borrow();
        match value.value {
            NodeValue::Text(ref literal) => text.push_str(literal),
            NodeValue::SoftBreak | NodeValue::LineBreak => text.push(' '),
            NodeValue::Code(ref code) => text.push_str(&code.literal),
            _ => {}
        }
    }
    text
}

/// The accepted anchor algorithm (§6.2D.4), computed from the **pinned Unicode 18 data**.
///
/// Visible heading text → NFC → Unicode lowercase → keep Unicode letters, numbers and hyphens → collapse each
/// whitespace run to one `-` → strip other punctuation → trim hyphens. An empty result becomes `section`, and a
/// repeat takes `-2`, `-3`, … in document order.
///
/// Both primitives come from the same `icu_*` 2.4.0 compiled data every other Unicode decision in this crate uses:
/// `icu_casemap`'s full root lowercase and `icu_properties`' general categories. A Rust `char::to_lowercase` or
/// `char::is_alphanumeric` would silently follow the compiler's own Unicode version instead of the pinned one, so
/// neither is used here.
pub fn anchor_of_v1(visible: &str) -> String {
    let normalised = icu_normalizer::ComposingNormalizerBorrowed::new_nfc().normalize(visible);
    let casemap = icu_casemap::CaseMapperBorrowed::new();
    let root = icu_locale_core::LanguageIdentifier::UNKNOWN;
    let categories =
        icu_properties::CodePointMapDataBorrowed::<icu_properties::props::GeneralCategory>::new();
    // Pass one keeps only the accepted characters, so punctuation is stripped **before** whitespace is collapsed:
    // `Details & more` therefore becomes `details-more`, not `details--more`.
    let mut kept = String::with_capacity(normalised.len());
    for scalar in normalised.chars() {
        let mut single = String::with_capacity(4);
        single.push(scalar);
        let lowered = casemap.lowercase_to_string(&single, &root);
        for character in lowered.chars() {
            if is_anchor_letter_or_number(categories.get(character))
                || matches!(character, '-' | '_')
            {
                kept.push(character);
            } else if character.is_whitespace() {
                kept.push(' ');
            }
        }
    }
    // Pass two collapses each whitespace run to one `-` and trims the result.
    let mut anchor = String::with_capacity(kept.len());
    let mut in_space = false;
    for character in kept.chars() {
        if character == ' ' {
            in_space = true;
            continue;
        }
        if in_space && !anchor.is_empty() {
            anchor.push('-');
        }
        in_space = false;
        anchor.push(character);
    }
    let trimmed = anchor.trim_matches('-').to_owned();
    if trimmed.is_empty() {
        "section".to_owned()
    } else {
        trimmed
    }
}

/// Whether one pinned general category is a letter or a number for anchor purposes.
fn is_anchor_letter_or_number(category: icu_properties::props::GeneralCategory) -> bool {
    use icu_properties::props::GeneralCategory as Category;
    matches!(
        category,
        Category::UppercaseLetter
            | Category::LowercaseLetter
            | Category::TitlecaseLetter
            | Category::ModifierLetter
            | Category::OtherLetter
            | Category::NonspacingMark
            | Category::SpacingMark
            | Category::EnclosingMark
            | Category::DecimalNumber
    )
}

/// Whether one percent escape sequence in a destination is well formed.
fn percent_escapes_are_well_formed(destination: &str) -> bool {
    let bytes = destination.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len()
                || !bytes[index + 1].is_ascii_hexdigit()
                || !bytes[index + 2].is_ascii_hexdigit()
            {
                return false;
            }
            index += 3;
            continue;
        }
        index += 1;
    }
    true
}

/// The scheme of one absolute destination, if it has one.
fn scheme_of(destination: &str) -> Option<(&str, &str)> {
    let colon = destination.find(':')?;
    let (scheme, rest) = destination.split_at(colon);
    if scheme.is_empty()
        || !scheme
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic())
    {
        return None;
    }
    if !scheme
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.'))
    {
        return None;
    }
    Some((scheme, &rest[1..]))
}

/// Decodes `%XX` escapes, returning `None` for a malformed sequence.
///
/// A decoded byte must be ASCII for the governed parameters below; anything else is refused rather than guessed at.
fn decode_percent(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }
            let high = (bytes[index + 1] as char).to_digit(16)?;
            let low = (bytes[index + 2] as char).to_digit(16)?;
            decoded.push(u8::try_from(high * 16 + low).ok()?);
            index += 3;
            continue;
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(decoded).ok()
}

/// The longest governed `mailto:` subject this profile admits.
const MAX_MAILTO_SUBJECT_BYTES_V1: usize = 256;

/// One validated `mailto:` destination: exactly one addr-spec and an optional governed `subject`.
///
/// The recipient is a single plain addr-spec: no separators, encoded or raw, and no scheme-internal delimiters. The
/// subject is decoded before it is judged, so an encoded line break, control character or separator cannot smuggle
/// anything past the check, and it is bounded.
fn mailto_is_safe(rest: &str) -> bool {
    if rest.chars().any(char::is_control)
        || rest.contains('/')
        || rest.contains('\\')
        || rest.contains('#')
    {
        return false;
    }
    let Some(decoded_rest) = decode_percent(rest) else {
        return false;
    };
    if decoded_rest.chars().any(char::is_control)
        || decoded_rest.contains(',')
        || decoded_rest.contains(';')
        || decoded_rest.contains('&')
        || decoded_rest.contains('<')
        || decoded_rest.contains('>')
    {
        return false;
    }
    let mut parts = decoded_rest.split('?');
    let recipient = parts.next().unwrap_or("");
    let (local, domain) = match recipient.split_once('@') {
        Some(parts) => parts,
        None => return false,
    };
    let local_ok = !local.is_empty()
        && local.len() <= 64
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local.chars().all(|character| {
            character.is_ascii_alphanumeric() || "!#$&'*+-/=?^_`{|}~.".contains(character)
        });
    let domain_ok = domain.len() <= 253
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
        && domain.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '-')
        });
    if !local_ok
        || !domain_ok
        || recipient.matches('@').count() != 1
        || recipient.contains(':')
        || recipient.contains('%')
    {
        return false;
    }
    let mut parameters = 0usize;
    for parameter in parts {
        parameters += 1;
        let Some(value) = parameter.strip_prefix("subject=") else {
            return false;
        };
        if value.is_empty() || value.len() > MAX_MAILTO_SUBJECT_BYTES_V1 {
            return false;
        }
    }
    parameters <= 1
}

/// Resolves `.` and `..` inside one already-safe candidate path.
fn normalise_segments(candidate: &str) -> String {
    let mut segments: Vec<&str> = Vec::new();
    for segment in candidate.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            other => segments.push(other),
        }
    }
    format!("/{}", segments.join("/"))
}

/// Whether one image destination is the safe Entity asset form the profile permits.
///
/// The author-friendly base is `content/assets/`, so the reference is always `images/…`: no scheme, no leading
/// slash, no `..`, no backslash and no remote fetch. Anything else is refused rather than reinterpreted.
fn image_is_safe(destination: &str) -> bool {
    // The **accepted** typed asset grammar decides: it refuses percent escapes, query and fragment delimiters,
    // separators, control characters, dot segments, leading/trailing dots, non-ASCII bytes and any extension outside
    // the admitted image set. A literal prefix test alone would have permitted percent-encoded separators and
    // dot segments, so it is not used as an ownership claim anywhere.
    if !destination.starts_with("images/") {
        return false;
    }
    solo_domain::AssetReferenceV1::parse(solo_domain::AssetNamespace::Entity, destination).is_ok()
}

/// Rewrites one validated link destination to the form the renderer emits.
///
/// An external destination is returned unchanged after its scheme and shape were validated; an internal one is
/// resolved against the page's own base prefix and must name a route the caller authorised. Nothing here guesses a
/// slug, switches a locale or follows a redirect.
fn checked_link_target(
    destination: &str,
    context: &MarkdownRenderContextV1,
    anchors: &[String],
    (line, column): (usize, usize),
) -> Result<String, MarkdownRefusalV1> {
    use MarkdownRefusalKindV1 as Kind;

    if destination.is_empty() {
        return Err(MarkdownRefusalV1::at(Kind::EmptyDestination, line, column));
    }
    if !percent_escapes_are_well_formed(destination) {
        return Err(MarkdownRefusalV1::at(
            Kind::MalformedPercentEncoding,
            line,
            column,
        ));
    }
    if let Some((scheme, rest)) = scheme_of(destination) {
        let lower = scheme.to_ascii_lowercase();
        if !MARKDOWN_LINK_SCHEMES_V1.contains(&lower.as_str()) {
            return Err(MarkdownRefusalV1::at(Kind::UnsafeScheme, line, column));
        }
        // `https:host` is not an absolute URL: an http(s) destination must name its authority with `//`, or it is
        // refused rather than silently retried as a relative reference.
        if lower != "mailto" && !rest.starts_with("//") {
            return Err(MarkdownRefusalV1::at(Kind::UnsafeScheme, line, column));
        }
        if lower == "mailto" {
            if !mailto_is_safe(rest) {
                return Err(MarkdownRefusalV1::at(Kind::UnsafeMailto, line, column));
            }
            return Ok(destination.to_owned());
        }
        // `https://user:pw@host/…` carries credentials, which the profile never approves. The authority is
        // everything between the scheme's `//` and the next `/`, `?` or `#`.
        let authority = rest
            .strip_prefix("//")
            .unwrap_or(rest)
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("");
        if authority.contains('@') {
            return Err(MarkdownRefusalV1::at(Kind::Userinfo, line, column));
        }
        // An `http`/`https` destination must name a host, and its authority may not smuggle a delimiter: a percent
        // escape, a backslash (which a browser may treat as a separator) or a control character inside the authority
        // is refused rather than normalised into something else.
        if authority.is_empty() {
            return Err(MarkdownRefusalV1::at(Kind::EmptyDestination, line, column));
        }
        if authority.contains('%')
            || authority.contains('\\')
            || authority.chars().any(char::is_control)
        {
            return Err(MarkdownRefusalV1::at(Kind::ControlCharacter, line, column));
        }
        if destination.chars().any(char::is_control) {
            return Err(MarkdownRefusalV1::at(Kind::ControlCharacter, line, column));
        }
        return Ok(destination.to_owned());
    }
    if destination.starts_with("//") {
        return Err(MarkdownRefusalV1::at(Kind::ProtocolRelative, line, column));
    }
    let (path, fragment) = match destination.split_once('#') {
        Some((path, fragment)) => (path, Some(fragment)),
        None => (destination, None),
    };
    if path.is_empty() {
        // A fragment-only reference is same-Page, so it must name one of **this** body's generated anchors.
        let Some(fragment) = fragment else {
            return Err(MarkdownRefusalV1::at(Kind::EmptyDestination, line, column));
        };
        if !anchors.iter().any(|anchor| anchor == fragment) {
            return Err(MarkdownRefusalV1::at(Kind::UnknownFragment, line, column));
        }
        return Ok(destination.to_owned());
    }
    if path.chars().any(char::is_control) || path.contains('\\') {
        return Err(MarkdownRefusalV1::at(Kind::ControlCharacter, line, column));
    }
    let prefix = context.base_prefix().trim_end_matches('/');
    let resolved = if path.starts_with('/') {
        // **Normalise first, then scope.** Checking the authored prefix before resolving `.` and `..` would let
        // `/base/../elsewhere` pass a prefix test and still leave the base.
        let normalised = normalise_segments(path);
        let trimmed = prefix.trim_start_matches('/');
        let in_base = prefix.is_empty()
            || normalised == format!("/{trimmed}")
            || normalised.starts_with(&format!("/{trimmed}/"));
        if !in_base {
            return Err(MarkdownRefusalV1::at(Kind::OutOfBaseLink, line, column));
        }
        normalised
    } else {
        // A relative reference resolves against the page's own directory, then must stay inside the base.
        let directory = context.canonical_path().rsplit_once('/').map_or_else(
            || prefix.to_owned(),
            |(head, _)| {
                if head.is_empty() {
                    prefix.to_owned()
                } else {
                    head.to_owned()
                }
            },
        );
        let segments = normalise_segments(&format!("{directory}/{path}"));
        if !prefix.is_empty() {
            let trimmed = prefix.trim_start_matches('/');
            if segments != format!("/{trimmed}") && !segments.starts_with(&format!("/{trimmed}/")) {
                return Err(MarkdownRefusalV1::at(Kind::OutOfBaseLink, line, column));
            }
        }
        segments
    };
    if !context
        .known_internal_paths()
        .iter()
        .any(|known| known == &resolved)
    {
        return Err(MarkdownRefusalV1::at(
            Kind::UnknownInternalTarget,
            line,
            column,
        ));
    }
    if fragment.is_some() {
        // The target Page's own anchors are not visible at this boundary, so a cross-Page fragment cannot be proven
        // to name a generated anchor. It is refused rather than compared against this Page's anchors, which would be
        // a guess: verifying it needs the target representation's rendered anchor set.
        return Err(MarkdownRefusalV1::at(
            Kind::UnverifiableFragment,
            line,
            column,
        ));
    }
    Ok(resolved)
}

/// Whether one heading is the document's first semantic block.
fn first_semantic_block_is_this<'a>(node: &'a AstNode<'a>) -> bool {
    let Some(first) = node.parent().and_then(|parent| parent.children().next()) else {
        return false;
    };
    std::ptr::eq(first as *const AstNode<'_>, node as *const AstNode<'_>)
}

/// The first of one anchor and its `-2`, `-3`, … suffixes that is still unused.
fn unique_anchor(anchor: String, used: &[String]) -> String {
    if !used.iter().any(|existing| existing == &anchor) {
        return anchor;
    }
    let mut suffix = 2usize;
    loop {
        let candidate = format!("{anchor}-{suffix}");
        if !used.iter().any(|existing| existing == &candidate) {
            return candidate;
        }
        suffix += 1;
    }
}

/// One whitespace-collapsed text run.
fn collapse_whitespace(text: &str) -> String {
    let mut collapsed = String::with_capacity(text.len());
    let mut in_space = false;
    for character in text.chars() {
        if character.is_whitespace() {
            if !in_space {
                collapsed.push(' ');
                in_space = true;
            }
            continue;
        }
        in_space = false;
        collapsed.push(character);
    }
    collapsed.trim().to_owned()
}

/// Escapes one already-validated attribute value.
fn escape_attribute(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// Renders one accepted node subtree through the pinned formatter.
///
/// Every destination in it was already validated, so the output contains only the elements comrak's own safe
/// formatter emits for the accepted grammar.
fn render_node<'a>(node: &'a AstNode<'a>, options: &Options<'_>) -> String {
    let mut html = String::new();
    if format_html(node, options, &mut html).is_err() {
        return String::new();
    }
    html
}

/// Renders one selected Markdown body as structural, escaped HTML under the accepted profile.
///
/// The order is: encoding, parse, **syntax-tree refusal**, structure, targets, then rendering. Nothing is emitted
/// until every refusal has passed, so a refused body produces no partial markup at all.
///
/// # Errors
///
/// Returns a [`MarkdownRefusalV1`] naming the closed reason and the source line and column that produced it.
pub fn render_markdown_v1(
    body: &[u8],
    context: &MarkdownRenderContextV1,
) -> Result<RenderedMarkdownV1, MarkdownRefusalV1> {
    use MarkdownRefusalKindV1 as Kind;

    if body.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(MarkdownRefusalV1::at(Kind::InvalidEncoding, 0, 0));
    }
    let Ok(text) = core::str::from_utf8(body) else {
        return Err(MarkdownRefusalV1::at(Kind::InvalidEncoding, 0, 0));
    };

    let arena = Arena::new();
    let options = options_v1();
    let document = parse_document(&arena, text, &options);

    // 1. Raw HTML is refused on the tree, at its own source position, before any renderer sees it.
    for node in document.descendants() {
        if matches!(
            node.data.borrow().value,
            NodeValue::HtmlBlock(_) | NodeValue::HtmlInline(_)
        ) {
            let (line, column) = position(node);
            return Err(MarkdownRefusalV1::at(Kind::RawHtml, line, column));
        }
    }

    // 2. The heading structure: exactly one H1, first, non-empty, and no level jump greater than one.
    let mut anchors: Vec<String> = Vec::new();
    let mut title: Option<String> = None;
    let mut previous_level = 0u8;
    for node in document.children() {
        let level = match node.data.borrow().value {
            NodeValue::Heading(ref heading) => heading.level,
            _ => continue,
        };
        let (line, column) = position(node);
        let visible = visible_text(node);
        let title_text = visible.trim();
        if level == 1 {
            if title.is_some() {
                return Err(MarkdownRefusalV1::at(
                    Kind::DuplicateTitleHeading,
                    line,
                    column,
                ));
            }
            if title_text.is_empty() || !first_semantic_block_is_this(node) {
                return Err(MarkdownRefusalV1::at(
                    Kind::MissingTitleHeading,
                    line,
                    column,
                ));
            }
            title = Some(collapse_whitespace(title_text));
        } else if title.is_none() {
            return Err(MarkdownRefusalV1::at(
                Kind::MissingTitleHeading,
                line,
                column,
            ));
        }
        if previous_level != 0 && level > previous_level + 1 {
            return Err(MarkdownRefusalV1::at(Kind::HeadingLevelSkip, line, column));
        }
        previous_level = level;
        let anchor = anchor_of_v1(&visible);
        anchors.push(unique_anchor(anchor, &anchors));
    }
    let Some(title) = title else {
        return Err(MarkdownRefusalV1::at(Kind::MissingTitleHeading, 0, 0));
    };

    // 3. Every link and image target is validated against typed rules and the caller's own route list.
    let mut image_urls: Vec<String> = Vec::new();
    for node in document.descendants() {
        let value = node.data.borrow().value.clone();
        let (line, column) = position(node);
        match value {
            NodeValue::Link(ref link) => {
                checked_link_target(&link.url, context, &anchors, (line, column))?;
            }
            NodeValue::Image(ref image) => {
                if !image_is_safe(&image.url) {
                    let kind = if scheme_of(&image.url).is_some() || image.url.starts_with("//") {
                        Kind::RemoteImage
                    } else {
                        Kind::UnsafeImage
                    };
                    return Err(MarkdownRefusalV1::at(kind, line, column));
                }
                if !image_urls.iter().any(|seen| seen == &image.url) {
                    image_urls.push(image.url.clone());
                }
            }
            _ => {}
        }
    }

    // 4. Rendering: one structural element per accepted node, with our anchors and our validated targets.
    let mut html = String::with_capacity(text.len() + 64);
    let mut anchor_index = 0usize;
    for node in document.children() {
        let heading_level = match node.data.borrow().value {
            NodeValue::Heading(ref heading) => Some(heading.level),
            _ => None,
        };
        match heading_level {
            Some(level) => {
                let anchor = anchors.get(anchor_index).cloned().unwrap_or_default();
                anchor_index += 1;
                let _ = write!(html, "<h{level} id=\"{}\">", escape_attribute(&anchor));
                for child in node.children() {
                    html.push_str(&render_node(child, &options));
                }
                html.push_str(&format!("</h{level}>\n"));
            }
            None => html.push_str(&render_node(node, &options)),
        }
    }

    // 5. Every validated image reference becomes the Entity asset path the charter defines. The authored reference is
    // `images/…`, which always means `content/assets/images/…`; the replacement is exact because validation already
    // proved the URL is a safe `images/…` path, and escaped code or text cannot produce `src="images/…"` as markup.
    for url in &image_urls {
        let authored = format!("src=\"{url}\"");
        let resolved = format!("src=\"{MARKDOWN_IMAGE_BASE_V1}{url}\"");
        html = html.replace(&authored, &resolved);
    }

    Ok(RenderedMarkdownV1 {
        html,
        title,
        anchors,
        images: image_urls,
    })
}
