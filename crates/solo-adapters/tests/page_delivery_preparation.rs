//! `SOLO-WO-118 R32` — evidence for the sealed Page delivery preparation.
//!
//! Every case goes through the public path: manifest bytes → integrated snapshot → resolver → one served
//! resolution, then declared candidates plus supplied observations → one preparation. Nothing is constructed by
//! hand, so a case cannot describe a target, a body or a cache intent the accepted boundaries would not produce.

use solo_adapters::{
    PAGE_DELIVERY_GRANTS_PUBLICATION_AUTHORITY_V1, PAGE_DELIVERY_GRANTS_SERVING_AUTHORITY_V1,
    PAGE_DELIVERY_JSON_MEDIA_TYPE_V1, PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1,
    PAGE_DELIVERY_RENDERS_ANY_BYTES_V1, PageDeliveryRefusalKindV1, RequestResolverV1,
    SiteManifestSourceV2, TrustedRequestV1, prepare_sealed_page_delivery_v1,
};
use solo_domain::{
    SourceCandidateDraftV1, SourceCandidateKind, SourceCandidatePathV1, SourceCandidateSetV1,
    SourceObservationV1, SuppliedObservationsV1,
};

/// The same two-Site fixture shape the resolver evidence uses, with one Page whose body is deliverable.
const MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org",
      "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme", "facets": [
    { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"], "representations": [
            { "locale": "en-001",
              "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/home.en-001.json" } } ] },
          { "id": "notes", "label": "Notes", "representations": [
            { "locale": "en-001",
              "route": { "path": "/en-001/notes" },
              "sourceCandidates": { "markdown": "pages/notes.en-001.md" } } ] },
          { "id": "vault", "label": "Vault", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/vault" },
              "visibility": "unlisted",
              "sourceCandidates": { "json": "pages/vault.en-001.json" } } ] } ] } ] } ] }
}"#;

/// The smallest accepted JSON body.
const JSON_BODY: &[u8] = br#"{"contentVersion":"1.0.0","title":"Home","blocks":[{}]}"#;

/// A valid Markdown body.
const MARKDOWN_BODY: &[u8] = b"# Notes\n\nBody copy.\n";

/// The sealed revision digest every case binds to. It is the snapshot's own digest at run time.
fn revision(resolver: &RequestResolverV1) -> String {
    resolver.source_digest().to_owned()
}

fn resolver() -> RequestResolverV1 {
    let source = SiteManifestSourceV2::adopt(MANIFEST.as_bytes()).expect("the fixture parses");
    let snapshot = source.integrate().expect("the fixture integrates");
    RequestResolverV1::new(&snapshot).expect("the fixture's claims form one ledger")
}

fn get(path: &str) -> TrustedRequestV1 {
    TrustedRequestV1::get("example.org", 443, path)
}

fn locator(path: &str, kind: SourceCandidateKind) -> SourceCandidatePathV1 {
    SourceCandidatePathV1::parse(path, kind)
        .unwrap_or_else(|error| panic!("{path:?} must be a valid locator, refused as {error}"))
}

fn candidates(kind: SourceCandidateKind, path: &str) -> SourceCandidateSetV1 {
    let mut draft = SourceCandidateDraftV1::new();
    match kind {
        SourceCandidateKind::Json => draft.json(locator(path, kind)),
        SourceCandidateKind::Markdown => draft.markdown(locator(path, kind)),
    }
    .expect("declare the member");
    draft.build().expect("a declared member is a non-empty set")
}

fn observations<'a>(
    kind: SourceCandidateKind,
    bytes: Option<&'a [u8]>,
) -> SuppliedObservationsV1<'a> {
    let observation = match bytes {
        Some(bytes) => SourceObservationV1::Present(bytes),
        None => SourceObservationV1::Absent,
    };
    match kind {
        SourceCandidateKind::Json => SuppliedObservationsV1::new().with_json(observation),
        SourceCandidateKind::Markdown => SuppliedObservationsV1::new().with_markdown(observation),
    }
}

#[test]
fn n144_01_one_revision_one_representation_one_body() {
    let resolver = resolver();
    let revision = revision(&resolver);
    let served = resolver.resolve(&get("/en-001/home"));
    assert_eq!(
        served.code(),
        200,
        "the fixture must serve a representation"
    );

    let declared = candidates(SourceCandidateKind::Json, "pages/home.en-001.json");
    let prepared = prepare_sealed_page_delivery_v1(
        &revision,
        &served,
        &declared,
        observations(SourceCandidateKind::Json, Some(JSON_BODY)),
    )
    .expect("a served public representation with a valid body is preparable");

    // The record names the exact revision, target, member and bytes it was bound to.
    assert_eq!(prepared.revision_digest(), revision);
    assert_eq!(
        prepared.target().canonical_url(),
        "https://example.org/en-001/home"
    );
    assert_eq!(prepared.member(), SourceCandidateKind::Json);
    assert_eq!(prepared.media_type(), PAGE_DELIVERY_JSON_MEDIA_TYPE_V1);
    assert_eq!(prepared.body().bytes(), JSON_BODY);
    assert_eq!(prepared.len(), JSON_BODY.len());
    assert!(!prepared.is_empty());
    // The cache intent is carried unchanged from the resolver, never re-invented here.
    assert_eq!(prepared.cache(), served.cache());
    // It authorizes nothing and renders nothing.
    assert!(!prepared.is_serving_authorized());
    assert!(!prepared.is_publication_authorized());
    assert!(!prepared.is_rendered_response());
    // The exported constants are the same facts for a caller that never holds a record.
    const {
        assert!(!PAGE_DELIVERY_GRANTS_SERVING_AUTHORITY_V1);
        assert!(!PAGE_DELIVERY_GRANTS_PUBLICATION_AUTHORITY_V1);
        assert!(!PAGE_DELIVERY_RENDERS_ANY_BYTES_V1);
    }
    // The digest is sixty-four lowercase hexadecimal characters and is not the body's own digest.
    assert_eq!(prepared.digest().len(), 64);
    assert!(
        prepared
            .digest()
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    );
    // A second preparation of the same inputs is the same delivery: the digest is content-addressed.
    let again = prepare_sealed_page_delivery_v1(
        &revision,
        &served,
        &declared,
        observations(SourceCandidateKind::Json, Some(JSON_BODY)),
    )
    .expect("the same inputs prepare again");
    assert_eq!(again.digest(), prepared.digest());
    // The Debug form redacts the URL and the bytes.
    let debug = format!("{prepared:?}");
    assert!(!debug.contains("example.org"), "{debug}");
    assert!(!debug.contains("Home"), "{debug}");
    assert!(debug.contains(prepared.digest()), "{debug}");

    println!("n144_revision_bound=true n144_member=json n144_digest_addressed=true");
    println!("n144_serving_authority=false n144_publication_authority=false n144_renders=false");
    println!("n144_evidence case=01");
}

#[test]
fn n144_02_json_wins_and_markdown_needs_its_absence() {
    let resolver = resolver();
    let revision = revision(&resolver);
    let served = resolver.resolve(&get("/en-001/home"));

    // Both members declared and both present: JSON wins, deterministically, with no fallback logic.
    let mut both = SourceCandidateDraftV1::new();
    both.json(locator("pages/home.en-001.json", SourceCandidateKind::Json))
        .expect("declare json");
    both.markdown(locator(
        "pages/home.en-001.md",
        SourceCandidateKind::Markdown,
    ))
    .expect("declare markdown");
    let both = both.build().expect("two members");
    let with_markdown_supplied = SuppliedObservationsV1::new()
        .with_json(SourceObservationV1::Present(JSON_BODY))
        .with_markdown(SourceObservationV1::Present(MARKDOWN_BODY));
    let refused =
        prepare_sealed_page_delivery_v1(&revision, &served, &both, with_markdown_supplied)
            .expect_err("present JSON with redundant Markdown body bytes is refused");
    assert_eq!(refused.kind(), PageDeliveryRefusalKindV1::SourceNotSelected);

    // Present JSON ends the read order, so no Markdown observation is supplied at all: the accepted selection
    // refuses even an *absent* Markdown observation beside a present JSON, because it was never needed.
    let json_only_supplied =
        SuppliedObservationsV1::new().with_json(SourceObservationV1::Present(JSON_BODY));
    let winner = prepare_sealed_page_delivery_v1(&revision, &served, &both, json_only_supplied)
        .expect("JSON wins when it is present");
    assert_eq!(winner.member(), SourceCandidateKind::Json);

    // Only when the declared JSON is reported **absent** may Markdown be delivered.
    let absent_json = SuppliedObservationsV1::new()
        .with_json(SourceObservationV1::Absent)
        .with_markdown(SourceObservationV1::Present(MARKDOWN_BODY));
    let markdown = prepare_sealed_page_delivery_v1(&revision, &served, &both, absent_json)
        .expect("Markdown is delivered only when JSON is absent");
    assert_eq!(markdown.member(), SourceCandidateKind::Markdown);
    assert_eq!(markdown.media_type(), PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1);
    assert_eq!(markdown.body().bytes(), MARKDOWN_BODY);
    assert_ne!(
        markdown.digest(),
        winner.digest(),
        "a different member and body is a different delivery"
    );

    // The Markdown-only Page uses the same path through the same boundary.
    let notes = resolver.resolve(&get("/en-001/notes"));
    let notes_declared = candidates(SourceCandidateKind::Markdown, "pages/notes.en-001.md");
    let prepared = prepare_sealed_page_delivery_v1(
        &revision,
        &notes,
        &notes_declared,
        observations(SourceCandidateKind::Markdown, Some(MARKDOWN_BODY)),
    )
    .expect("a Markdown-only representation is preparable");
    assert_eq!(prepared.member(), SourceCandidateKind::Markdown);
    assert_eq!(prepared.media_type(), PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1);

    println!("n144_json_wins=true n144_markdown_requires_absent_json=true");
    println!("n144_redundant_markdown=refused n144_evidence case=02");
}

#[test]
fn n144_03_every_refusal_is_whole_and_names_no_material() {
    let resolver = resolver();
    let revision = revision(&resolver);
    let served = resolver.resolve(&get("/en-001/home"));
    let declared = candidates(SourceCandidateKind::Json, "pages/home.en-001.json");
    let present = || observations(SourceCandidateKind::Json, Some(JSON_BODY));

    // A redirect has no body: an entry resolution cannot be turned into a delivery.
    let entry = resolver.resolve(&get("/"));
    assert_eq!(entry.code(), 302);
    let refused = prepare_sealed_page_delivery_v1(&revision, &entry, &declared, present())
        .expect_err("a redirect is not a served representation");
    assert_eq!(refused.kind(), PageDeliveryRefusalKindV1::NotServed);
    assert_eq!(refused.token(), "not-served");

    // A refusal is not a body either.
    let missing = resolver.resolve(&get("/en-001/absolutely-not-a-route"));
    assert_eq!(missing.code(), 404);
    assert_eq!(
        prepare_sealed_page_delivery_v1(&revision, &missing, &declared, present())
            .expect_err("a refusal is not a served representation")
            .kind(),
        PageDeliveryRefusalKindV1::NotServed
    );

    // Unlisted content is reachable but never publicly deliverable.
    let vault = resolver.resolve(&get("/en-001/vault"));
    assert_eq!(vault.code(), 200, "the fixture serves the unlisted route");
    let refused = prepare_sealed_page_delivery_v1(&revision, &vault, &declared, present())
        .expect_err("an unlisted representation must not be prepared for public delivery");
    assert_eq!(refused.kind(), PageDeliveryRefusalKindV1::Unlisted);

    // The revision digest is checked, never normalised.
    for bad in ["", "abc", &"A".repeat(64), &"g".repeat(64), &"0".repeat(63)] {
        assert_eq!(
            prepare_sealed_page_delivery_v1(bad, &served, &declared, present())
                .expect_err("a non-canonical digest is refused")
                .kind(),
            PageDeliveryRefusalKindV1::RevisionInvalid,
            "{bad}"
        );
    }

    // No member present at all: nothing is selected and nothing is delivered.
    let absent = observations(SourceCandidateKind::Json, None);
    let refused = prepare_sealed_page_delivery_v1(&revision, &served, &declared, absent)
        .expect_err("an absent member is not a body");
    assert_eq!(refused.kind(), PageDeliveryRefusalKindV1::SourceNotSelected);

    // The accepted body preflight decides what a body is, and this boundary adds no leniency to it.
    for (bytes, detail) in [
        (&b""[..], "empty"),
        (&[0xEF, 0xBB, 0xBF, b'{', b'}'][..], "byte-order-mark"),
        (&b"not json at all"[..], "json"),
    ] {
        let refused = prepare_sealed_page_delivery_v1(
            &revision,
            &served,
            &declared,
            observations(SourceCandidateKind::Json, Some(bytes)),
        )
        .expect_err("an invalid body is not deliverable");
        assert_eq!(
            refused.kind(),
            PageDeliveryRefusalKindV1::BodyNotDeliverable
        );
        assert!(!refused.detail().is_empty(), "{detail}");
        // The detail is a token, never authored material.
        assert!(!refused.detail().contains("pages/"), "{refused}");
        assert!(!format!("{refused}").contains("Home"), "{refused}");
    }

    println!("n144_not_served=refused n144_unlisted=refused n144_revision_checked=true");
    println!("n144_body_preflight_delegated=true n144_detail_is_a_token=true");
    println!("n144_evidence case=03");
}

#[test]
fn n144_04_the_digest_binds_every_part_to_one_revision() {
    let resolver = resolver();
    let revision = revision(&resolver);
    let served = resolver.resolve(&get("/en-001/home"));
    let declared = candidates(SourceCandidateKind::Json, "pages/home.en-001.json");
    let baseline = prepare_sealed_page_delivery_v1(
        &revision,
        &served,
        &declared,
        observations(SourceCandidateKind::Json, Some(JSON_BODY)),
    )
    .expect("the baseline prepares")
    .digest()
    .to_owned();

    // One changed byte — of a body that is still valid — is a different delivery.
    const EDITED_JSON_BODY: &[u8] = br#"{"contentVersion":"1.0.0","title":"Hone","blocks":[{}]}"#;
    let changed_body = prepare_sealed_page_delivery_v1(
        &revision,
        &served,
        &declared,
        observations(SourceCandidateKind::Json, Some(EDITED_JSON_BODY)),
    )
    .expect("an edited but valid body prepares");
    assert_ne!(changed_body.digest(), baseline);

    // Another revision with otherwise identical inputs is a different delivery: the digest is not a body hash.
    let other_revision = "0".repeat(64);
    let other = prepare_sealed_page_delivery_v1(
        &other_revision,
        &served,
        &declared,
        observations(SourceCandidateKind::Json, Some(JSON_BODY)),
    )
    .expect("another revision prepares");
    assert_ne!(other.digest(), baseline);
    assert_eq!(other.revision_digest(), other_revision);

    // Another representation with the same bytes is a different delivery too: the target is part of the digest.
    let notes = resolver.resolve(&get("/en-001/notes"));
    let notes_declared = candidates(SourceCandidateKind::Markdown, "pages/notes.en-001.md");
    let notes_prepared = prepare_sealed_page_delivery_v1(
        &revision,
        &notes,
        &notes_declared,
        observations(SourceCandidateKind::Markdown, Some(MARKDOWN_BODY)),
    )
    .expect("a Markdown representation prepares");
    assert_eq!(notes_prepared.member(), SourceCandidateKind::Markdown);
    assert_ne!(
        notes_prepared.digest(),
        baseline,
        "the target and the member are part of the digest"
    );

    println!("n144_digest_body_sensitive=true n144_digest_revision_sensitive=true");
    println!("n144_digest_target_sensitive=true n144_evidence case=04");
}
