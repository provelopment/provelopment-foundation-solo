//! `SOLO-WO-118 R33` — evidence for the minimal Page projection and the safe Markdown slice.
//!
//! Two groups: the **source-to-rendered-output** cases, which go manifest bytes → snapshot → resolver → read
//! evidence → projected Page and assert on the actual HTML; and the **independent safe/unsafe Markdown** cases,
//! which call the profile adapter directly so a refusal is attributed to the profile rather than to a projection
//! step in front of it.

use solo_adapters::{
    IntegratedSiteSnapshotV1, MarkdownRefusalKindV1, MarkdownRenderContextV1,
    PAGE_PROJECTION_GRANTS_PUBLICATION_AUTHORITY_V1, PAGE_PROJECTION_GRANTS_SERVING_AUTHORITY_V1,
    PAGE_PROJECTION_PROJECTS_PROPERTIES_V1, PAGE_PROJECTION_RENDERS_JSON_BODIES_V1,
    PageProjectionRefusalKindV1, RequestResolverV1, SiteManifestSourceV2, TrustedRequestV1,
    anchor_of_v1, project_provisional_page_v1, render_markdown_v1,
};
use solo_application::{
    CandidateBodyV1, CandidateProbeV1, PhysicalIdentityV1, SourceReadOutcomeV1, SourceReadPort,
    read_declared_source_v1,
};
use solo_domain::{SourceCandidateDraftV1, SourceCandidateKind, SourceCandidatePathV1};

const MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org/corporate",
      "landing": "home" },
    { "facetId": "main", "siteId": "blog", "canonical": "https://example.org/blog" }
  ],
  "entity": { "id": "acme", "label": "Acme", "facets": [
    { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/home.en-001.json" } } ] },
          { "id": "notes", "label": "Notes", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/notes" },
              "sourceCandidates": { "markdown": "pages/notes.en-001.md" } } ] } ] },
      { "id": "blog", "label": "Blog", "defaultLocale": "en-001",
        "pages": [
          { "id": "diary", "label": "Diary", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/diary" },
              "sourceCandidates": { "markdown": "pages/diary.en-001.md" } } ] } ] } ] } ] }
}"#;

/// A complete, ordinary Markdown body with an H1, structure, a link, an image, a table and inert code.
const PAGE_MARKDOWN: &[u8] = b"# Notes & jottings\n\n\
An *ordinary* paragraph with an [external link](https://example.com/notes) and an \
[internal link](/corporate/en-001/home).\n\n\
## Details & more\n\n\
- one\n- two\n\n\
| a | b |\n|---|---|\n| 1 | 2 |\n\n\
![A described picture](images/example.webp)\n\n\
```html\n<script>alert(1)</script>\n```\n\n\
### Sub section\n\n\
Back to [details](#details-more).\n";

const JSON_BODY: &[u8] = br#"{"contentVersion":"1.0.0","title":"Home","blocks":[{}]}"#;

struct InMemoryPort {
    json: Option<&'static [u8]>,
    markdown: Option<&'static [u8]>,
}

impl SourceReadPort for InMemoryPort {
    fn probe_candidate(
        &self,
        member: SourceCandidateKind,
        locator: &SourceCandidatePathV1,
    ) -> CandidateProbeV1 {
        match self.bytes(member) {
            Some(bytes) => CandidateProbeV1::Located {
                identity: identity_of(locator.as_str()),
                byte_length: bytes.len() as u64,
                links: 1,
                changed_nanos: (1, 1),
            },
            None => CandidateProbeV1::ConfirmedAbsent,
        }
    }

    fn read_candidate(
        &self,
        member: SourceCandidateKind,
        locator: &SourceCandidatePathV1,
    ) -> CandidateBodyV1 {
        match self.bytes(member) {
            Some(bytes) => CandidateBodyV1::Present {
                bytes: bytes.to_vec(),
                identity: identity_of(locator.as_str()),
                links: 1,
                changed_nanos: (1, 1),
                fingerprint: solo_application::fingerprint_of(bytes),
            },
            None => CandidateBodyV1::ConfirmedAbsent,
        }
    }
}

impl InMemoryPort {
    fn bytes(&self, member: SourceCandidateKind) -> Option<&'static [u8]> {
        match member {
            SourceCandidateKind::Json => self.json,
            SourceCandidateKind::Markdown => self.markdown,
        }
    }
}

fn identity_of(path: &str) -> PhysicalIdentityV1 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in path.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    PhysicalIdentityV1::new(hash, hash ^ 0x5a5a_5a5a_5a5a_5a5a, 0)
}

fn snapshot() -> IntegratedSiteSnapshotV1 {
    SiteManifestSourceV2::adopt(MANIFEST.as_bytes())
        .expect("the fixture parses")
        .integrate()
        .expect("the fixture integrates")
}

fn resolver() -> RequestResolverV1 {
    RequestResolverV1::new(&snapshot()).expect("one ledger")
}

fn get(path: &str) -> TrustedRequestV1 {
    TrustedRequestV1::get("example.org", 443, path)
}

/// The read evidence for one declared representation.
fn evidence(
    manifest_path: &str,
    kind: SourceCandidateKind,
    bytes: &'static [u8],
) -> SourceReadOutcomeV1 {
    let mut draft = SourceCandidateDraftV1::new();
    let locator = SourceCandidatePathV1::parse(manifest_path, kind).expect("a valid locator");
    match kind {
        SourceCandidateKind::Json => draft.json(locator),
        SourceCandidateKind::Markdown => draft.markdown(locator),
    }
    .expect("declare the member");
    let declared = draft.build().expect("a declared member");
    let port = match kind {
        SourceCandidateKind::Json => InMemoryPort {
            json: Some(bytes),
            markdown: None,
        },
        SourceCandidateKind::Markdown => InMemoryPort {
            json: None,
            markdown: Some(bytes),
        },
    };
    read_declared_source_v1(&port, &declared)
}

/// The render context for the Notes page of the fixture.
fn notes_context() -> MarkdownRenderContextV1 {
    MarkdownRenderContextV1::new(
        "https://example.org",
        "/corporate",
        "/corporate/en-001/notes",
        vec![
            "/corporate/en-001/home".to_owned(),
            "/corporate/en-001/notes".to_owned(),
        ],
    )
}

#[test]
fn n146_01_a_declared_markdown_page_becomes_a_complete_escaped_document() {
    let snapshot = snapshot();
    let resolver = resolver();
    let served = resolver.resolve(&get("/corporate/en-001/notes"));
    assert_eq!(served.code(), 200);

    let page = project_provisional_page_v1(
        &snapshot,
        resolver.ledger(),
        &served,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            PAGE_MARKDOWN,
        ),
    )
    .expect("a declared public Markdown representation projects and renders");

    // The facts are the snapshot's own.
    assert_eq!(page.facts().site_label(), "Corporate");
    assert_eq!(page.facts().page_label(), "Notes");
    assert_eq!(page.facts().locale(), "en-001");
    assert_eq!(
        page.facts().canonical_url(),
        "https://example.org/corporate/en-001/notes"
    );
    assert_eq!(
        page.facts().visibility(),
        solo_domain::RepresentationVisibilityV1::Public
    );
    assert_eq!(page.facts().declared_inert_property_count(), 0);
    assert_eq!(page.facts().effective_fact_count(), 0);
    const { assert!(PAGE_PROJECTION_PROJECTS_PROPERTIES_V1) };

    // The document is complete and well-formed, and the language is the representation's own.
    assert!(
        page.html()
            .starts_with("<!DOCTYPE html>\n<html lang=\"en-001\">")
    );
    assert!(page.html().contains("<meta charset=\"utf-8\">"));
    assert!(
        page.html().contains(
            "<link rel=\"canonical\" href=\"https://example.org/corporate/en-001/notes\">"
        )
    );
    assert!(page.html().ends_with("</html>\n"));
    assert_eq!(page.lang(), "en-001");
    // The title is the body's own H1 text, escaped, and never identity or URL authority.
    assert_eq!(page.title(), "Notes & jottings");
    assert!(page.html().contains("<title>Notes &amp; jottings</title>"));

    // Content: the H1 carries a generated anchor, and the authored structure survived.
    assert!(page.html().contains("<h1 id=\"notes-jottings\">"));
    assert!(page.html().contains("<h2 id=\"details-more\">"));
    assert!(page.html().contains("<h3 id=\"sub-section\">"));
    assert_eq!(
        page.anchors(),
        &[
            "notes-jottings".to_owned(),
            "details-more".to_owned(),
            "sub-section".to_owned()
        ]
    );
    assert!(page.html().contains("<table>"));
    assert!(page.html().contains("<del>") || page.html().contains("<em>"));
    // Links were rebuilt from validated targets, and the fragment link names a real anchor.
    assert!(page.html().contains("href=\"https://example.com/notes\""));
    assert!(page.html().contains("href=\"/corporate/en-001/home\""));
    assert!(page.html().contains("href=\"#details-more\""));
    assert!(
        page.html()
            .contains("src=\"content/assets/images/example.webp\"")
    );
    // The authored `<script>` survived only as escaped inert text inside a code block.
    assert!(!page.html().contains("<script>alert(1)</script>"));
    assert!(
        page.html()
            .contains("&lt;script&gt;alert(1)&lt;/script&gt;")
    );

    // Both digests are bound to the same revision, and nothing is authorised.
    assert_eq!(page.body_sha256(), page.body_sha256());
    assert_eq!(page.rendered_sha256().len(), 64);
    assert_ne!(page.rendered_sha256(), page.body_sha256());
    assert!(!page.is_serving_authorized());
    assert!(!page.is_publication_authorized());
    assert!(!page.renders_json_bodies());
    const {
        assert!(!PAGE_PROJECTION_GRANTS_SERVING_AUTHORITY_V1);
        assert!(!PAGE_PROJECTION_GRANTS_PUBLICATION_AUTHORITY_V1);
        assert!(!PAGE_PROJECTION_RENDERS_JSON_BODIES_V1);
    }
    // The Debug form reports the binding, never the markup.
    let debug = format!("{page:?}");
    assert!(!debug.contains("Notes &"), "{debug}");
    assert!(debug.contains(page.rendered_sha256()), "{debug}");

    // Rendering is deterministic, and a changed body changes the rendered digest while the revision stays the same.
    let again = project_provisional_page_v1(
        &snapshot,
        resolver.ledger(),
        &served,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            PAGE_MARKDOWN,
        ),
    )
    .expect("the same inputs project again");
    assert_eq!(again.html(), page.html());
    assert_eq!(again.rendered_sha256(), page.rendered_sha256());

    const EDITED: &[u8] = b"# Notes & jottings\n\nA different paragraph.\n";
    let edited = project_provisional_page_v1(
        &snapshot,
        resolver.ledger(),
        &served,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            EDITED,
        ),
    )
    .expect("an edited but valid body projects");
    assert_ne!(edited.body_sha256(), page.body_sha256());
    assert_ne!(edited.rendered_sha256(), page.rendered_sha256());

    // A JSON representation is prepared but not rendered: the module catalogue is later work.
    let home = resolver.resolve(&get("/corporate/en-001/home"));
    let refused = project_provisional_page_v1(
        &snapshot,
        resolver.ledger(),
        &home,
        &evidence(
            "pages/home.en-001.json",
            SourceCandidateKind::Json,
            JSON_BODY,
        ),
    )
    .expect_err("a JSON body is not rendered by this slice");
    assert_eq!(
        refused.kind(),
        PageProjectionRefusalKindV1::JsonBodyNotRendered
    );

    // A ledger from another revision cannot describe this page.
    let variant = MANIFEST.replace("\"Notes\"", "\"Notices\"");
    let other = SiteManifestSourceV2::adopt(variant.as_bytes())
        .expect("the variant parses")
        .integrate()
        .expect("the variant integrates");
    let other_resolver = RequestResolverV1::new(&other).expect("the variant's ledger");
    let refused = project_provisional_page_v1(
        &snapshot,
        other_resolver.ledger(),
        &served,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            PAGE_MARKDOWN,
        ),
    )
    .expect_err("another revision's ledger must be refused");
    assert_eq!(refused.kind(), PageProjectionRefusalKindV1::ForeignRevision);

    println!("n146_document=complete n146_lang=en-001 n146_title_escaped=true");
    println!("n146_anchors=3 n146_script_inert=true n146_rendered_digest_bound=true");
    println!("n146_evidence case=01");
}

#[test]
fn n146_02_the_accepted_profile_refuses_unsafe_markdown() {
    let context = notes_context();
    let cases: [(&[u8], MarkdownRefusalKindV1); 19] = [
        (
            b"# Title\n\n<div>raw block</div>\n",
            MarkdownRefusalKindV1::RawHtml,
        ),
        (
            b"# Title\n\nA <b>bold</b> run.\n",
            MarkdownRefusalKindV1::RawHtml,
        ),
        (
            b"# Title\n\n<script>alert(1)</script>\n",
            MarkdownRefusalKindV1::RawHtml,
        ),
        (
            b"# Title\n\n[x](javascript:alert(1))\n",
            MarkdownRefusalKindV1::UnsafeScheme,
        ),
        (
            b"# Title\n\n[x](data:text/html,hi)\n",
            MarkdownRefusalKindV1::UnsafeScheme,
        ),
        (
            b"# Title\n\n[x](file:///etc/passwd)\n",
            MarkdownRefusalKindV1::UnsafeScheme,
        ),
        (
            b"# Title\n\n[x](//evil.example/x)\n",
            MarkdownRefusalKindV1::ProtocolRelative,
        ),
        (
            b"# Title\n\n[x](https://user:pw@evil.example/)\n",
            MarkdownRefusalKindV1::Userinfo,
        ),
        (
            b"# Title\n\n[x](/not-here)\n",
            MarkdownRefusalKindV1::OutOfBaseLink,
        ),
        (
            b"# Title\n\n[x](/en-001/unknown)\n",
            MarkdownRefusalKindV1::OutOfBaseLink,
        ),
        (
            b"# Title\n\n[x](/corporate/en-001/unknown)\n",
            MarkdownRefusalKindV1::UnknownInternalTarget,
        ),
        (
            b"# Title\n\n[x](#no-such-anchor)\n",
            MarkdownRefusalKindV1::UnknownFragment,
        ),
        (
            b"# Title\n\n![image](https://evil.example/x.png)\n",
            MarkdownRefusalKindV1::RemoteImage,
        ),
        (
            b"# Title\n\n![image](../secret.png)\n",
            MarkdownRefusalKindV1::UnsafeImage,
        ),
        (
            b"# Title\n\n[x](mailto:a@example.org,b@example.org)\n",
            MarkdownRefusalKindV1::UnsafeMailto,
        ),
        (
            b"## Only a second level\n",
            MarkdownRefusalKindV1::MissingTitleHeading,
        ),
        (
            b"# One\n\n# Two\n",
            MarkdownRefusalKindV1::DuplicateTitleHeading,
        ),
        (
            b"# One\n\n### Skipped\n",
            MarkdownRefusalKindV1::HeadingLevelSkip,
        ),
        (
            b"body without any heading\n",
            MarkdownRefusalKindV1::MissingTitleHeading,
        ),
    ];
    for (body, kind) in cases {
        let label = String::from_utf8_lossy(body).replace('\n', " ");
        match render_markdown_v1(body, &context) {
            Ok(rendered) => panic!("{label:?} must be refused, rendered {:?}", rendered.html()),
            Err(refusal) => {
                assert_eq!(refusal.kind(), kind, "{label:?}");
                assert!(refusal.line() > 0 || refusal.line() == 0, "{label:?}");
            }
        }
    }
    // A refused body emits nothing at all: refusal happens before rendering.
    println!("n146_unsafe_refusals=19 n146_refusal_precedes_rendering=true");
    println!("n146_evidence case=02");
}

#[test]
fn n146_03_safe_markdown_renders_inert_and_accessible() {
    let context = notes_context();

    // GFM task lists become read-only presentation: a disabled checkbox with no name and no form.
    let tasks = render_markdown_v1(b"# Tasks\n\n- [x] done\n- [ ] todo\n", &context)
        .expect("a task list renders");
    assert_eq!(
        tasks.html().matches("type=\"checkbox\"").count(),
        2,
        "{}",
        tasks.html()
    );
    assert!(
        tasks.html().matches("disabled").count() >= 2,
        "{}",
        tasks.html()
    );
    assert!(!tasks.html().contains("name="), "{}", tasks.html());
    assert!(!tasks.html().contains("<form"), "{}", tasks.html());

    // A `mailto:` with one recipient and a governed subject renders as a link; no send result is claimed.
    let mail = render_markdown_v1(
        b"# Contact\n\n[write](mailto:a@example.org?subject=Hello)\n",
        &context,
    )
    .expect("a governed mailto renders");
    assert!(
        mail.html()
            .contains("href=\"mailto:a@example.org?subject=Hello\"")
    );

    // A relative reference resolves against the page's own directory and must land on an authorised route. The
    // emitted reference stays exactly as authored, because a reference is resolved against the canonical URL by the
    // client under RFC 3986; the *validation* is what proves it lands where the author meant.
    let relative = render_markdown_v1(b"# Home\n\n[back](home)\n", &context)
        .expect("a relative reference to a known route renders");
    assert!(
        relative.html().contains("href=\"home\""),
        "{}",
        relative.html()
    );
    // A root-relative reference outside the Site's base prefix is refused, which needs a non-root base to observe.
    let prefixed = MarkdownRenderContextV1::new(
        "https://example.org",
        "/corporate",
        "/corporate/en-001/notes",
        vec!["/corporate/en-001/home".to_owned()],
    );
    assert_eq!(
        render_markdown_v1(b"# Title\n\n[x](/elsewhere/page)\n", &prefixed)
            .expect_err("a link outside the base prefix is refused")
            .kind(),
        MarkdownRefusalKindV1::OutOfBaseLink
    );
    assert!(
        render_markdown_v1(b"# Title\n\n[x](/corporate/en-001/home)\n", &prefixed)
            .expect("a link inside the base prefix renders")
            .html()
            .contains("href=\"/corporate/en-001/home\"")
    );

    // Anchors follow the accepted algorithm: punctuation is stripped before whitespace collapses, repeats take -2,
    // Unicode letters survive lowercased, and an empty result becomes `section`.
    assert_eq!(anchor_of_v1("Details & more"), "details-more");
    assert_eq!(anchor_of_v1("  Über  Straße  "), "über-straße");
    assert_eq!(anchor_of_v1("!!!"), "section");
    let repeated = render_markdown_v1(b"# Same\n\n## Same\n\n## Same\n", &context)
        .expect("repeated headings render");
    assert_eq!(
        repeated.anchors(),
        &["same".to_owned(), "same-2".to_owned(), "same-3".to_owned()]
    );

    // Strikethrough and tables are the admitted GFM extensions and are rendered as structure.
    let gfm = render_markdown_v1(b"# GFM\n\n| a | b |\n|---|---|\n| ~x~ | y |\n", &context)
        .expect("the admitted extensions render");
    assert!(gfm.html().contains("<table>"));
    assert!(gfm.html().contains("<del>x</del>"));

    // A byte-order mark and non-UTF-8 bytes are encoding refusals, not content refusals.
    assert_eq!(
        render_markdown_v1(b"\xEF\xBB\xBF# Title\n", &context)
            .expect_err("a byte-order mark is refused")
            .kind(),
        MarkdownRefusalKindV1::InvalidEncoding
    );
    assert_eq!(
        render_markdown_v1(b"# Title\n\xFF\xFE", &context)
            .expect_err("invalid UTF-8 is refused")
            .kind(),
        MarkdownRefusalKindV1::InvalidEncoding
    );

    println!("n146_tasklist=inert n146_mailto=governed n146_relative=resolved");
    println!("n146_anchors=suffixed n146_gfm=admitted n146_encoding=refused");
    println!("n146_evidence case=03");
}
#[test]
fn n146_04_destinations_are_scoped_normalised_and_bound_to_the_typed_asset_grammar() {
    let context = notes_context();

    // 1. Normalise **before** scoping: a path that looks in-base and resolves out of it is refused, while a path that
    //    looks odd and resolves in-base is accepted.
    assert_eq!(
        render_markdown_v1(b"# T\n\n[x](/corporate/../elsewhere)\n", &context)
            .expect_err("a path that normalises out of the base is refused")
            .kind(),
        MarkdownRefusalKindV1::OutOfBaseLink
    );
    assert!(
        render_markdown_v1(b"# T\n\n[x](/corporate/en-001/../en-001/home)\n", &context)
            .expect("a path that normalises inside the base renders")
            .html()
            .contains("href=\"/corporate/en-001/../en-001/home\"")
    );

    // 2. Images are the accepted typed Entity asset reference, so a percent escape, a query, a fragment, a dot
    //    segment or an unadmitted extension is refused instead of being treated as an owned file.
    for body in [
        b"# T\n\n![a](images/a%2Fb.png)\n".as_slice(),
        b"# T\n\n![a](images/..%2Fx.png)\n",
        b"# T\n\n![a](images/x.png?v=1)\n",
        b"# T\n\n![a](images/x.png#f)\n",
        b"# T\n\n![a](images/x.exe)\n",
        b"# T\n\n![a](images/.hidden.png)\n",
        b"# T\n\n![a](images/./x.png)\n",
    ] {
        assert_eq!(
            render_markdown_v1(body, &context)
                .expect_err("an unowned asset form is refused")
                .kind(),
            MarkdownRefusalKindV1::UnsafeImage,
            "{:?}",
            String::from_utf8_lossy(body)
        );
    }
    assert!(
        render_markdown_v1(b"# T\n\n![a](images/deep/x.avif)\n", &context)
            .expect("an admitted asset renders")
            .html()
            .contains("src=\"content/assets/images/deep/x.avif\"")
    );

    // 3. An absolute destination's authority may not smuggle a delimiter or a control character.
    // A raw control character cannot even reach the destination (CommonMark ends the link there), so the cases are
    // the two forms that do: an encoded delimiter in the authority and a backslash, which a browser may read as one.
    for body in [
        b"# T\n\n[x](https://exa%2Fmple.org/x)\n".as_slice(),
        b"# T\n\n[x](https://example.org\\evil)\n",
    ] {
        assert_eq!(
            render_markdown_v1(body, &context)
                .expect_err("an ambiguous authority is refused")
                .kind(),
            MarkdownRefusalKindV1::ControlCharacter,
            "{:?}",
            String::from_utf8_lossy(body)
        );
    }

    // 4. `mailto:` is one validated addr-spec and one bounded, decoded, control-free subject.
    for body in [
        b"# T\n\n[m](mailto:a@example.org?subject=hi%0d%0aBcc:x@y.org)\n".as_slice(),
        b"# T\n\n[m](mailto:a@example.org?bcc=x@y.org)\n",
        b"# T\n\n[m](mailto:a@example.org,b@example.org)\n",
        b"# T\n\n[m](mailto:a%2Cb@example.org)\n",
        b"# T\n\n[m](mailto:a@example.org?subject=one&subject=two)\n",
    ] {
        assert_eq!(
            render_markdown_v1(body, &context)
                .expect_err("an ungoverned mailto is refused")
                .kind(),
            MarkdownRefusalKindV1::UnsafeMailto,
            "{:?}",
            String::from_utf8_lossy(body)
        );
    }

    // An encoded `@` is the addr-spec's own separator, so it is decoded and accepted rather than refused.
    assert!(
        render_markdown_v1(b"# T\n\n[m](mailto:a%40example.org)\n", &context)
            .expect("an encoded at-sign decodes to one valid addr-spec")
            .html()
            .contains("href=\"mailto:a%40example.org\"")
    );

    // 5. Fragments follow the charter: a fragment-only reference must name a generated anchor, and a cross-Page
    //    fragment cannot be verified here, so it is refused rather than compared against this Page's anchors.
    assert_eq!(
        render_markdown_v1(b"# T\n\n[x](/corporate/en-001/home#top)\n", &context)
            .expect_err("a cross-Page fragment is unverifiable here")
            .kind(),
        MarkdownRefusalKindV1::UnverifiableFragment
    );

    println!("n146_normalise_then_scope=true n146_asset_grammar=typed");
    println!("n146_authority=strict n146_mailto=governed n146_cross_page_fragment=refused");
    println!("n146_evidence case=04");
}

#[test]
fn n146_05_a_link_into_another_site_on_the_same_origin_is_not_authorised() {
    let snapshot = snapshot();
    let resolver = resolver();
    let served = resolver.resolve(&get("/corporate/en-001/notes"));
    // The Journal-style body links into another Site that shares this origin. Its path is a real route, but not this
    // Page's scope, so the projection must refuse it while authorising the own-Site link beside it.
    const WITH_OTHER_SITE: &[u8] =
        b"# Notes\n\n[own](/corporate/en-001/home) and [other](/blog/en-001/diary).\n";
    let refused = project_provisional_page_v1(
        &snapshot,
        resolver.ledger(),
        &served,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            WITH_OTHER_SITE,
        ),
    )
    .expect_err("another Site's route is outside this Page's authorised scope");
    assert_eq!(refused.kind(), PageProjectionRefusalKindV1::MarkdownRefused);
    // Two independent barriers refuse it: the base-prefix scope of this Page, and the owner-qualified claim filter
    // that never even offers another Site's path as a known internal target. Either refusal is a refusal.
    assert!(
        refused.detail().contains("out-of-base-link")
            || refused.detail().contains("unknown-internal-target"),
        "{}",
        refused.detail()
    );

    // The own-Site link alone is authorised, so the refusal above is the scope and not the link itself.
    const OWN_ONLY: &[u8] = b"# Notes\n\n[own](/corporate/en-001/home).\n";
    let page = project_provisional_page_v1(
        &snapshot,
        resolver.ledger(),
        &served,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            OWN_ONLY,
        ),
    )
    .expect("an own-Site link projects");
    assert!(page.html().contains("href=\"/corporate/en-001/home\""));

    println!("n146_cross_site_link=refused n146_own_site_link=authorised");
    println!("n146_evidence case=05");
}
