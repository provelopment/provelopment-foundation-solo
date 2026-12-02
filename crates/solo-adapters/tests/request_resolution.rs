//! `SOLO-WO-118 R30` — end-to-end evidence for the pure request resolver.
//!
//! Every case goes through the public path a caller has: bytes → `SiteManifestSourceV2` →
//! `IntegratedSiteSnapshotV1` → `RequestResolverV1` → one typed answer. Nothing is constructed by hand, so
//! a case cannot describe a snapshot, a ledger or a route set that the accepted boundaries would not produce.

use solo_adapters::{
    RequestMethodV1, RequestRefusalKindV1, RequestResolutionV1, RequestResolverV1,
    ResolutionStatusV1, SiteAddressSchemeV1, SiteManifestSourceV2, TrustedRequestV1, VaryFieldV1,
};

/// One realistic 2.0.0 manifest: two Sites on three origins, a prefixed Site, repeated Page identifiers,
/// aliases, a sensitive route, a strict Page, a `locale`-mode Page and an unlisted Page.
const MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org",
      "aliases": ["https://www.example.org"], "landing": "home" },
    { "facetId": "main", "siteId": "partner", "canonical": "https://partner.example/partner",
      "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme", "facets": [
    { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "languagePreferences": { "en": "en-001", "fr": "fr-001" },
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"], "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/c-home-en.json" } },
            { "locale": "fr-001",
              "route": { "path": "/fr-001/home", "aliases": [{ "path": "/fr-001/accueil" }] },
              "sourceCandidates": { "json": "pages/c-home-fr.json" } } ] },
          { "id": "shop", "label": "Shop", "entryPaths": ["/shop"],
            "missingTranslation": { "mode": "default" }, "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/shop" },
              "sourceCandidates": { "json": "pages/c-shop-en.json" } },
            { "locale": "fr-001", "route": { "path": "/fr-001/shop" },
              "sourceCandidates": { "json": "pages/c-shop-fr.json" } } ] },
          { "id": "docs", "label": "Docs", "entryPaths": ["/docs"],
            "missingTranslation": { "mode": "strict" }, "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/docs" },
              "sourceCandidates": { "json": "pages/c-docs-en.json" } } ] },
          { "id": "legal", "label": "Legal", "entryPaths": ["/legal"],
            "missingTranslation": { "mode": "locale", "fallbackLocale": "de-DE" },
            "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/legal" },
              "sourceCandidates": { "json": "pages/c-legal-en.json" } },
            { "locale": "de-DE", "route": { "path": "/de-de/legal" },
              "sourceCandidates": { "json": "pages/c-legal-de.json" } } ] },
          { "id": "terms", "label": "Terms", "representations": [
            { "locale": "en-001",
              "route": { "path": "/en-001/terms", "caseMatching": "sensitive" },
              "sourceCandidates": { "json": "pages/c-terms-en.json" } } ] },
          { "id": "news", "label": "News", "representations": [
            { "locale": "fr-001", "route": { "path": "/fr-001/actualit\u00e9s" },
              "sourceCandidates": { "json": "pages/c-news-fr.json" } } ] },
          { "id": "vault", "label": "Vault", "entryPaths": ["/vault"],
            "missingTranslation": { "mode": "default" }, "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/vault" },
              "sourceCandidates": { "json": "pages/c-vault-en.json" } },
            { "locale": "fr-001", "route": { "path": "/fr-001/vault" }, "visibility": "unlisted",
              "sourceCandidates": { "json": "pages/c-vault-fr.json" } } ] },
          { "id": "private", "label": "Private", "visibilityDefault": "unlisted",
            "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/private" },
              "sourceCandidates": { "json": "pages/c-private-en.json" } } ] } ] },
      { "id": "partner", "label": "Partner", "defaultLocale": "en-001",
        "languagePreferences": { "en": "en-001" },
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"], "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/p-home-en.json" } } ] },
          { "id": "shop", "label": "Shop", "entryPaths": ["/shop"],
            "missingTranslation": { "mode": "default" }, "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/shop" },
              "sourceCandidates": { "json": "pages/p-shop-en.json" } } ] } ] } ] } ] }
}"#;

/// The resolver under the fixture, built the one way a caller can build it.
fn resolver() -> RequestResolverV1 {
    let source = SiteManifestSourceV2::adopt(MANIFEST.as_bytes()).expect("the fixture parses");
    let snapshot = source.integrate().expect("the fixture integrates");
    RequestResolverV1::new(&snapshot).expect("the fixture's claims form one ledger")
}

/// One `GET` request against the corporate origin.
fn get(path: &str) -> TrustedRequestV1 {
    TrustedRequestV1::get("example.org", 443, path)
}

/// One `GET` request against the partner origin, whose prefix is `/partner`.
fn partner_get(path: &str) -> TrustedRequestV1 {
    TrustedRequestV1::get("partner.example", 443, path)
}

/// The refusal of one resolution, panicking when it did not refuse.
fn refusal(resolution: &RequestResolutionV1) -> RequestRefusalKindV1 {
    resolution
        .refusal()
        .unwrap_or_else(|| panic!("expected a refusal, got {:?}", resolution.status()))
}

#[test]
fn n141_01_the_resolver_is_derived_from_one_source() {
    let resolver = resolver();
    assert_eq!(
        resolver.origin_count(),
        3,
        "two canonical origins and one alias"
    );
    assert_eq!(resolver.site_count(), 2);
    assert!(!resolver.serves_http() && !resolver.is_publication_authorized());
    assert!(!resolver.source_digest().is_empty());
    // Repeated Page identifiers stay two different claims: the qualified Site is part of the key.
    let corporate = resolver.ledger().claim_count_for("main", "corporate");
    let partner = resolver.ledger().claim_count_for("main", "partner");
    assert!(corporate > 0 && partner > 0 && corporate != partner);
    println!(
        "n141_origins={} n141_sites={}",
        resolver.origin_count(),
        resolver.site_count()
    );
    println!("n141_evidence case=01");
}

#[test]
fn n141_02_canonical_resolution_and_urls() {
    let resolver = resolver();

    // The canonical address serves the representation directly.
    let answer = resolver.resolve(&get("/en-001/home"));
    assert_eq!(answer.status(), ResolutionStatusV1::Ok);
    assert_eq!(answer.code(), 200);
    let representation = answer.representation().expect("a served answer names one");
    assert_eq!(
        representation.canonical_url(),
        "https://example.org/en-001/home",
        "prefix applied exactly once, from the bound canonical address"
    );
    assert_eq!(
        representation.owner().site_id().map(|site| site.as_str()),
        Some("corporate")
    );
    assert_eq!(
        representation
            .owner()
            .locale()
            .map(|locale| locale.as_str()),
        Some("en-001")
    );
    assert!(!representation.is_unlisted());
    assert!(!answer.is_http_response() && !answer.is_publication_authorized());

    // HEAD resolves identically: the method decides the body, not the route.
    let head = resolver.resolve(&get("/en-001/home").with_method(RequestMethodV1::Head));
    assert_eq!(head.status(), ResolutionStatusV1::Ok);

    // A different case variant of an insensitive route is a stable correction, not a second representation.
    let shouted = resolver.resolve(&get("/EN-001/HOME"));
    assert_eq!(shouted.status(), ResolutionStatusV1::PermanentRedirect);
    assert_eq!(shouted.code(), 308);
    assert_eq!(shouted.location(), Some("https://example.org/en-001/home"));

    // A declared alias is a stable correction to the canonical route.
    let alias = resolver.resolve(&get("/fr-001/accueil"));
    assert_eq!(alias.status(), ResolutionStatusV1::PermanentRedirect);
    assert_eq!(alias.location(), Some("https://example.org/fr-001/home"));

    // A percent-encoded spelling that decodes to the canonical path serves the representation.
    let encoded = resolver.resolve(&get("/en-001/ho%6De"));
    assert_eq!(encoded.status(), ResolutionStatusV1::Ok);
    assert_eq!(encoded.location(), Some("https://example.org/en-001/home"));

    // A case-sensitive route answers only its exact spelling.
    assert_eq!(
        refusal(&resolver.resolve(&get("/EN-001/TERMS"))),
        RequestRefusalKindV1::NoRoute
    );
    assert_eq!(
        resolver.resolve(&get("/en-001/terms")).status(),
        ResolutionStatusV1::Ok
    );

    println!("n141_canonical=ok n141_spelling_correction=308 n141_alias=308 n141_sensitive=exact");
    println!("n141_evidence case=02");
}

#[test]
fn n141_03_authority_comes_only_from_the_adapter() {
    let resolver = resolver();

    // A valid origin that no binding claims is misdirected, never a default-Site fallback.
    let unknown = resolver.resolve(&TrustedRequestV1::get("other.example", 443, "/en-001/home"));
    assert_eq!(unknown.status(), ResolutionStatusV1::MisdirectedRequest);
    assert_eq!(unknown.code(), 421);
    assert_eq!(refusal(&unknown), RequestRefusalKindV1::UnknownAuthority);

    // A host that cannot be canonicalized is malformed, which is a client error rather than a 421.
    let malformed = resolver.resolve(&TrustedRequestV1::get("exa mple.org", 443, "/"));
    assert_eq!(malformed.status(), ResolutionStatusV1::BadRequest);
    assert_eq!(
        refusal(&malformed),
        RequestRefusalKindV1::MalformedAuthority
    );

    // The same host through a different scheme, or a non-default port, is a different origin.
    let plain = resolver.resolve(&TrustedRequestV1::new(
        SiteAddressSchemeV1::Http,
        "example.org",
        80,
        RequestMethodV1::Get,
        "/en-001/home",
        None,
        None,
    ));
    assert_eq!(refusal(&plain), RequestRefusalKindV1::UnknownAuthority);
    let port = resolver.resolve(&TrustedRequestV1::get("example.org", 8443, "/en-001/home"));
    assert_eq!(refusal(&port), RequestRefusalKindV1::UnknownAuthority);

    // The default port is not part of the identity, so it reaches the same origin.
    let default_port = resolver.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    assert_eq!(default_port.status(), ResolutionStatusV1::Ok);

    // An alias origin is a stable correction to the canonical origin, for a route and for the base itself.
    let alias_route = resolver.resolve(&TrustedRequestV1::get(
        "www.example.org",
        443,
        "/en-001/home",
    ));
    assert_eq!(alias_route.status(), ResolutionStatusV1::PermanentRedirect);
    assert_eq!(
        alias_route.location(),
        Some("https://example.org/en-001/home")
    );
    let alias_base = resolver.resolve(&TrustedRequestV1::get("www.example.org", 443, "/"));
    assert_eq!(alias_base.status(), ResolutionStatusV1::PermanentRedirect);
    assert_eq!(alias_base.location(), Some("https://example.org"));

    println!("n141_unknown_authority=421 n141_malformed_authority=400 n141_alias_origin=308");
    println!("n141_evidence case=03");
}

#[test]
fn n141_04_the_locale_ladder_is_the_authored_one() {
    let resolver = resolver();
    let entry = || resolver.resolve(&get("/"));

    // No expressed preference: the Site default, and a preference-dependent answer.
    let plain = entry();
    assert_eq!(plain.status(), ResolutionStatusV1::TemporaryRedirect);
    assert_eq!(plain.code(), 302);
    assert_eq!(plain.location(), Some("https://example.org/en-001/home"));

    // A supported saved preference wins over everything else.
    let saved = resolver.resolve(&get("/").with_saved_locale("fr-001"));
    assert_eq!(saved.location(), Some("https://example.org/fr-001/home"));

    // A declared mapping is honoured: `fr` maps to `fr-001` through the Site's own table.
    let mapped = resolver.resolve(&get("/").with_accept_language("fr"));
    assert_eq!(mapped.location(), Some("https://example.org/fr-001/home"));

    // An undeclared tag selects nothing: `fr-FR` is not `fr-001`, and the shape of a tag is never inferred.
    let sibling = resolver.resolve(&get("/").with_accept_language("fr-FR"));
    assert_eq!(sibling.location(), Some("https://example.org/en-001/home"));

    // An unsupported language is not a locale of this Site at all.
    let unsupported = resolver.resolve(&get("/").with_accept_language("es-ES"));
    assert_eq!(
        unsupported.location(),
        Some("https://example.org/en-001/home")
    );

    // Quality values order the tags, and an unsupported tag falls through to the next one.
    let ordered = resolver.resolve(&get("/").with_accept_language("de-DE;q=0.9, fr;q=0.2"));
    assert_eq!(ordered.location(), Some("https://example.org/fr-001/home"));

    // The saved preference wins over the field, which is the authored order.
    let both = resolver.resolve(
        &get("/")
            .with_saved_locale("en-001")
            .with_accept_language("fr"),
    );
    assert_eq!(both.location(), Some("https://example.org/en-001/home"));

    // A wildcard selects nothing rather than reaching the default through the ladder.
    let wildcard = resolver.resolve(&get("/").with_accept_language("*"));
    assert_eq!(wildcard.location(), Some("https://example.org/en-001/home"));

    println!("n141_ladder=default,saved,mapped,exact-order,no-inference");
    println!("n141_evidence case=04");
}

#[test]
fn n141_05_entries_and_missing_translation_stay_inside_one_page() {
    let resolver = resolver();

    // A locale-less entry answers through the ladder.
    let shop_fr = resolver.resolve(&get("/shop").with_accept_language("fr"));
    assert_eq!(shop_fr.status(), ResolutionStatusV1::TemporaryRedirect);
    assert_eq!(shop_fr.location(), Some("https://example.org/fr-001/shop"));

    // `strict` reports not-found for an unsupported preference instead of falling back.
    let docs_fr = resolver.resolve(&get("/docs").with_accept_language("fr"));
    assert_eq!(docs_fr.status(), ResolutionStatusV1::NotFound);
    assert_eq!(
        refusal(&docs_fr),
        RequestRefusalKindV1::NoEligibleRepresentation
    );
    // A request that expresses no preference has no missing translation to report, so `strict` still serves the
    // default: the policy governs a *missing* translation, not the absence of a preference.
    let docs_plain = resolver.resolve(&get("/docs"));
    assert_eq!(
        docs_plain.location(),
        Some("https://example.org/en-001/docs")
    );

    // `locale` names one full locale of the same Page.
    let legal_es = resolver.resolve(&get("/legal").with_accept_language("es-ES"));
    assert_eq!(legal_es.location(), Some("https://example.org/de-de/legal"));

    // The fallback never crosses Pages: `shop` has no German representation, and `legal`'s is not offered.
    let shop_de = resolver.resolve(&get("/shop").with_accept_language("de-DE"));
    assert_eq!(shop_de.location(), Some("https://example.org/en-001/shop"));

    // Nor does it cross Sites: the partner Site has no French representation and borrows none.
    let partner_fr = resolver.resolve(&partner_get("/partner/shop").with_accept_language("fr"));
    assert_eq!(
        partner_fr.location(),
        Some("https://partner.example/partner/en-001/shop")
    );

    // Only a public representation is eligible, even when the unlisted one is the preferred locale.
    let vault_fr = resolver.resolve(&get("/vault").with_accept_language("fr"));
    assert_eq!(
        vault_fr.location(),
        Some("https://example.org/en-001/vault")
    );

    println!(
        "n141_entry_ladder=ok n141_strict=refused n141_locale_fallback=ok n141_same_page_only=ok"
    );
    println!("n141_evidence case=05");
}

#[test]
fn n141_06_unlisted_is_reachable_and_unadvertised() {
    let resolver = resolver();

    // The exact authorized path serves an unlisted representation.
    let private = resolver.resolve(&get("/en-001/private"));
    assert_eq!(private.status(), ResolutionStatusV1::Ok);
    let representation = private.representation().expect("served");
    assert!(representation.is_unlisted());
    assert_eq!(
        representation.canonical_url(),
        "https://example.org/en-001/private"
    );

    // A case variant does not: an unlisted route is exact-only, so it never answers a second spelling.
    assert_eq!(
        refusal(&resolver.resolve(&get("/EN-001/PRIVATE"))),
        RequestRefusalKindV1::NoRoute
    );

    // It is never an entry target: the Page declares no locale-less entry, and a request for one is not a route.
    assert_eq!(
        refusal(&resolver.resolve(&get("/private"))),
        RequestRefusalKindV1::NoRoute
    );
    // And it is never a preference candidate, even when the preference names its locale.
    let vault = resolver.resolve(&get("/vault").with_saved_locale("fr-001"));
    assert_eq!(vault.location(), Some("https://example.org/en-001/vault"));

    println!(
        "n141_unlisted_served=true n141_unlisted_case_variant=false n141_unlisted_entry=false"
    );
    println!("n141_evidence case=06");
}

#[test]
fn n141_07_prefixes_and_disjoint_sites() {
    let resolver = resolver();

    // A Site prefix is applied exactly once, and only inside its own base region.
    let prefixed = resolver.resolve(&partner_get("/partner/en-001/home"));
    assert_eq!(prefixed.status(), ResolutionStatusV1::Ok);
    assert_eq!(
        prefixed.location(),
        Some("https://partner.example/partner/en-001/home")
    );
    // The same route outside the prefix is not part of that Site.
    assert_eq!(
        refusal(&resolver.resolve(&partner_get("/en-001/home"))),
        RequestRefusalKindV1::NoRoute
    );
    // A route only the corporate Site declares is not reachable on the partner origin.
    assert_eq!(
        refusal(&resolver.resolve(&partner_get("/partner/fr-001/home"))),
        RequestRefusalKindV1::NoRoute
    );

    // The base region of the prefixed Site is its entry.
    let partner_entry = resolver.resolve(&partner_get("/partner"));
    assert_eq!(
        partner_entry.status(),
        ResolutionStatusV1::TemporaryRedirect
    );
    assert_eq!(
        partner_entry.location(),
        Some("https://partner.example/partner/en-001/home")
    );

    // Two Sites declaring the same Page identifier and the same relative path stay two representations.
    let corporate = resolver.resolve(&get("/en-001/home"));
    let partner = resolver.resolve(&partner_get("/partner/en-001/home"));
    assert_eq!(corporate.status(), ResolutionStatusV1::Ok);
    assert_eq!(partner.status(), ResolutionStatusV1::Ok);
    assert_ne!(
        corporate
            .representation()
            .map(|value| value.owner().site_id().map(|site| site.as_str())),
        partner
            .representation()
            .map(|value| value.owner().site_id().map(|site| site.as_str())),
        "the qualified Site is part of the identity"
    );
    assert_ne!(corporate.location(), partner.location());

    // A non-ASCII route is served from its percent-encoded spelling, and its canonical URL is that encoding.
    let news = resolver.resolve(&get("/fr-001/actualit%C3%A9s"));
    assert_eq!(news.status(), ResolutionStatusV1::Ok);
    assert_eq!(
        news.location(),
        Some("https://example.org/fr-001/actualit%C3%A9s")
    );

    println!("n141_prefix_once=true n141_disjoint_sites=true n141_encoded_route=ok");
    println!("n141_evidence case=07");
}

#[test]
fn n141_08_cache_and_vary_name_the_inputs_consulted() {
    let resolver = resolver();

    // A served canonical route depends on the authority and the path, and on nothing else.
    let served = resolver.resolve(&get("/en-001/home"));
    assert!(served.cache().is_shareable() && served.cache().is_permanent());
    assert_eq!(
        served.cache().vary(),
        &[VaryFieldV1::Authority, VaryFieldV1::Path]
    );

    // A stable correction is shareable and permanent in the same way.
    let corrected = resolver.resolve(&get("/fr-001/accueil"));
    assert!(corrected.cache().is_shareable() && corrected.cache().is_permanent());

    // A preference-dependent entry is not permanent, and is shareable only while no per-visitor preference was
    // consulted.
    let entry = resolver.resolve(&get("/"));
    assert!(!entry.cache().is_permanent() && entry.cache().is_shareable());
    assert!(!entry.cache().varies_on(VaryFieldV1::AcceptLanguage));

    let with_field = resolver.resolve(&get("/").with_accept_language("fr"));
    assert!(with_field.cache().is_shareable());
    assert!(with_field.cache().varies_on(VaryFieldV1::AcceptLanguage));
    assert!(!with_field.cache().varies_on(VaryFieldV1::SavedPreference));

    let with_saved = resolver.resolve(&get("/").with_saved_locale("fr-001"));
    assert!(
        !with_saved.cache().is_shareable(),
        "a per-visitor preference is not shareable"
    );
    assert!(with_saved.cache().varies_on(VaryFieldV1::SavedPreference));

    // A refusal is never shareable, and names only what it actually consulted.
    let missing = resolver.resolve(&get("/nope"));
    assert!(!missing.cache().is_shareable() && !missing.cache().is_permanent());
    assert_eq!(
        missing.cache().vary(),
        &[VaryFieldV1::Authority, VaryFieldV1::Path]
    );
    let misdirected = resolver.resolve(&TrustedRequestV1::get("other.example", 443, "/"));
    assert_eq!(misdirected.cache().vary(), &[VaryFieldV1::Authority]);
    let malformed = resolver.resolve(&TrustedRequestV1::get("exa mple.org", 443, "/"));
    assert!(
        malformed.cache().vary().is_empty(),
        "no input was consulted"
    );
    let method = resolver.resolve(&get("/en-001/home").with_method(RequestMethodV1::Other));
    assert_eq!(method.cache().vary(), &[VaryFieldV1::Authority]);

    println!(
        "n141_vary_served=authority,path n141_vary_preference=private n141_vary_refusal=consulted"
    );
    println!("n141_evidence case=08");
}

#[test]
fn n141_09_method_refusal_and_the_decoding_boundary() {
    let resolver = resolver();

    // The method is refused for a known authority, and the authority is refused first for an unknown one.
    assert_eq!(
        refusal(&resolver.resolve(&get("/en-001/home").with_method(RequestMethodV1::Other))),
        RequestRefusalKindV1::MethodNotAllowed
    );
    assert_eq!(
        resolver
            .resolve(&get("/en-001/home").with_method(RequestMethodV1::Other))
            .code(),
        405
    );
    assert_eq!(
        resolver
            .resolve(
                &TrustedRequestV1::get("other.example", 443, "/")
                    .with_method(RequestMethodV1::Other)
            )
            .code(),
        421,
        "an unbound origin learns nothing about the method"
    );
    assert_eq!(RequestMethodV1::from_token("get"), RequestMethodV1::Get);
    assert_eq!(RequestMethodV1::from_token("HEAD"), RequestMethodV1::Head);
    assert_eq!(RequestMethodV1::from_token("POST"), RequestMethodV1::Other);

    // Every encoding fault is a client error with its own token.
    for (path, kind) in [
        ("/en-001%2Fhome", RequestRefusalKindV1::EncodedDelimiter),
        ("/en-001%2fhome", RequestRefusalKindV1::EncodedDelimiter),
        ("/en-001%5Chome", RequestRefusalKindV1::EncodedDelimiter),
        (
            "/en-001%zzhome",
            RequestRefusalKindV1::MalformedPercentEncoding,
        ),
        ("/en-001%4", RequestRefusalKindV1::MalformedPercentEncoding),
        ("/en-001%", RequestRefusalKindV1::MalformedPercentEncoding),
        ("/en-001/%FF", RequestRefusalKindV1::InvalidUtf8),
        ("/en-001/ho%00me", RequestRefusalKindV1::ControlCharacter),
        ("/en-001/ho\\me", RequestRefusalKindV1::BackslashForbidden),
        ("/..", RequestRefusalKindV1::DotSegmentForbidden),
        ("/.%2E", RequestRefusalKindV1::DotSegmentForbidden),
        ("/en-001/..", RequestRefusalKindV1::DotSegmentForbidden),
        ("en-001/home", RequestRefusalKindV1::PathNotAbsolute),
    ] {
        let answer = resolver.resolve(&get(path));
        assert_eq!(answer.code(), 400, "{path} must be a client error");
        assert_eq!(refusal(&answer), kind, "{path}");
    }

    // A path with more segments than any declared route can carry is refused before matching.
    let long = format!("/{}", vec!["a"; 20].join("/"));
    assert_eq!(
        refusal(&resolver.resolve(&get(&long))),
        RequestRefusalKindV1::PathTooLong
    );

    // Well-formed paths that are not routes are not-found, not client errors: the split is encoding versus
    // matching. A double escape decodes once to the literal text `%2F` and never re-splits.
    for path in [
        "/en-001/ho%20me",
        "/en-001/home/",
        "/en-001//home",
        "/en-001%252Fhome",
        "/en-001/home/extra",
        "/a+b",
    ] {
        let answer = resolver.resolve(&get(path));
        assert_eq!(answer.code(), 404, "{path} must be not-found");
        assert_eq!(refusal(&answer), RequestRefusalKindV1::NoRoute, "{path}");
    }

    println!("n141_method=405 n141_decode_faults=13 n141_not_found_forms=6");
    println!("n141_evidence case=09");
}
