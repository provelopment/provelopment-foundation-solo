//! `SOLO-WO-118 R30` — end-to-end evidence for the pure request resolver.
//!
//! Every case goes through the public path a caller has: bytes → `SiteManifestSourceV2` →
//! `IntegratedSiteSnapshotV1` → `RequestResolverV1` → one typed answer. Nothing is constructed by hand, so
//! a case cannot describe a snapshot, a ledger or a route set that the accepted boundaries would not produce.

use solo_adapters::{
    CacheKeyFieldV1, RequestMethodV1, RequestRefusalKindV1, RequestResolutionV1, RequestResolverV1,
    ResolutionStatusV1, SiteAddressSchemeV1, SiteManifestSourceV2, TrustedRequestV1, VaryHeaderV1,
};

/// One realistic 2.0.0 manifest: three Sites, a prefixed Site with a same-origin alias prefix, repeated
/// Page identifiers, a sensitive route, a strict Page, a `locale`-mode Page, an unlisted Page and a Site
/// with no entry at all.
const MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org",
      "aliases": ["https://www.example.org"], "landing": "home" },
    { "facetId": "main", "siteId": "partner", "canonical": "https://partner.example/partner",
      "aliases": ["https://partner.example/partner-legacy"], "landing": "home" },
    { "facetId": "main", "siteId": "orphan", "canonical": "https://orphan.example",
      "aliases": ["https://www.orphan.example"] }
  ],
  "entity": { "id": "acme", "label": "Acme", "facets": [
    { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "languagePreferences": { "en": "en-001", "fr": "fr-001", "de": "de-DE" },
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
            { "locale": "en-001", "route": { "path": "/en-001/priv\u00e9" },
              "sourceCandidates": { "json": "pages/c-private-en.json" } } ] } ] },
      { "id": "partner", "label": "Partner", "defaultLocale": "en-001",
        "languagePreferences": { "en": "en-001" },
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"], "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/p-home-en.json" } } ] },
          { "id": "shop", "label": "Shop", "entryPaths": ["/shop"],
            "missingTranslation": { "mode": "strict" }, "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/shop" },
              "sourceCandidates": { "json": "pages/p-shop-en.json" } } ] } ] },
      { "id": "orphan", "label": "Orphan", "defaultLocale": "en-001", "pages": [
          { "id": "only", "label": "Only", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/only" },
              "sourceCandidates": { "json": "pages/o-only-en.json" } } ] } ] } ] } ] }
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

/// One `GET` request against the Site that declares no entry preference at all.
fn orphan_get(path: &str) -> TrustedRequestV1 {
    TrustedRequestV1::get("orphan.example", 443, path)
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
        5,
        "three canonical origins and the alias origins of two of them"
    );
    assert_eq!(resolver.site_count(), 3);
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

    // A canonically equivalent (NFD) spelling is the *same* route and is served, not redirected: matching
    // normalises to NFC first, and the canonical spelling is then already the request's spelling.
    let decomposed = resolver.resolve(&get("/fr-001/actualite%CC%81s"));
    assert_eq!(decomposed.status(), ResolutionStatusV1::Ok);
    assert_eq!(
        decomposed.location(),
        Some("https://example.org/fr-001/actualit%C3%A9s")
    );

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
    let ordered = resolver.resolve(&get("/").with_accept_language("es-ES;q=0.9, fr;q=0.2"));
    assert_eq!(ordered.location(), Some("https://example.org/fr-001/home"));

    // A **supported** Site locale that the Page happens not to have does not fall through to a lower-weighted
    // tag: the Site selects `de-DE` first, and only then does the Page's policy decide. `home` has no German
    // representation and a `default` policy, so the answer is the Site default rather than the `fr` that a
    // Page-first ladder would have chosen.
    let site_first = resolver.resolve(&get("/").with_accept_language("de-DE;q=0.9, fr;q=0.2"));
    assert_eq!(
        site_first.location(),
        Some("https://example.org/en-001/home"),
        "the Site selects the locale before the Page does"
    );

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

    // `strict` reports not-found for a **supported** preference the Page does not have.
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
    // An **unsupported** tag never manufactures a missing translation, even on a `strict` Page: the Site does
    // not have `es-ES` at all, so the request continues to the Site default and is served.
    let docs_es = resolver.resolve(&get("/docs").with_accept_language("es-ES"));
    assert_eq!(
        docs_es.status(),
        ResolutionStatusV1::TemporaryRedirect,
        "an unsupported tag is not a missing translation"
    );
    assert_eq!(
        docs_es.location(),
        Some("https://example.org/en-001/docs"),
        "the Site default, not a refusal"
    );

    // `locale` names one full locale of the same Page — and only when the Page lacks the *selected* Site
    // locale. `fr` is a supported Site locale, `legal` has no French representation, so the authored fallback
    // decides; `es-ES` is unsupported, so the Site default `en-001` is selected and `legal` simply has it.
    let legal_fr = resolver.resolve(&get("/legal").with_accept_language("fr"));
    assert_eq!(legal_fr.location(), Some("https://example.org/de-de/legal"));
    let legal_es = resolver.resolve(&get("/legal").with_accept_language("es-ES"));
    assert_eq!(
        legal_es.location(),
        Some("https://example.org/en-001/legal")
    );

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
    let private = resolver.resolve(&get("/en-001/priv%C3%A9"));
    assert_eq!(private.status(), ResolutionStatusV1::Ok);
    let representation = private.representation().expect("served");
    assert!(representation.is_unlisted());
    assert_eq!(
        representation.canonical_url(),
        "https://example.org/en-001/priv%C3%A9"
    );

    // A canonically equivalent (NFD) spelling is the same route and is still exact: NFC equivalence is not a
    // case variant, so it is served rather than refused.
    let decomposed = resolver.resolve(&get("/en-001/prive%CC%81"));
    assert_eq!(decomposed.status(), ResolutionStatusV1::Ok);
    assert_eq!(
        decomposed.location(),
        Some("https://example.org/en-001/priv%C3%A9")
    );

    // A case variant does not: an unlisted route is exact-only, so it never answers a second spelling.
    assert_eq!(
        refusal(&resolver.resolve(&get("/EN-001/PRIV%C3%89"))),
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

    // **No canonical `Location` leak on an alias base.** The same unlisted route reached through the alias
    // origin is refused before any redirect is built, and the answer names no URL at all.
    let through_alias = resolver.resolve(&TrustedRequestV1::get(
        "www.example.org",
        443,
        "/en-001/priv%C3%A9",
    ));
    assert_eq!(through_alias.status(), ResolutionStatusV1::NotFound);
    assert_eq!(
        refusal(&through_alias),
        RequestRefusalKindV1::UnlistedNotAdvertised
    );
    assert!(
        through_alias.location().is_none(),
        "an unlisted address must never appear in a Location"
    );
    assert!(through_alias.representation().is_none());

    println!("n141_unlisted_served=true n141_unlisted_nfc=true n141_unlisted_case_variant=false");
    println!("n141_unlisted_alias_location_leak=false n141_unlisted_entry=false");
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

    // **A same-origin alias prefix**: the alias lives on the *same* origin as the canonical base with a
    // different prefix, and it is corrected to the canonical prefix on that same origin — one hop, no loop.
    let legacy = resolver.resolve(&partner_get("/partner-legacy/en-001/home"));
    assert_eq!(legacy.status(), ResolutionStatusV1::PermanentRedirect);
    assert_eq!(
        legacy.location(),
        Some("https://partner.example/partner/en-001/home")
    );
    // The alias prefix is a base region of its own, and its entry corrects the same way.
    let legacy_entry = resolver.resolve(&partner_get("/partner-legacy"));
    assert_eq!(legacy_entry.status(), ResolutionStatusV1::PermanentRedirect);
    assert_eq!(
        legacy_entry.location(),
        Some("https://partner.example/partner")
    );
    // Outside both prefixes on that origin there is nothing.
    assert_eq!(
        refusal(&resolver.resolve(&partner_get("/nowhere/en-001/home"))),
        RequestRefusalKindV1::NoRoute
    );

    // **No dead redirect**: the Site that declares no entry preference refuses its alias base rather than
    // correcting to a canonical base that would itself not resolve.
    assert_eq!(
        refusal(&resolver.resolve(&orphan_get("/"))),
        RequestRefusalKindV1::NoEligibleRepresentation
    );
    let orphan_alias_root =
        resolver.resolve(&TrustedRequestV1::get("www.orphan.example", 443, "/"));
    assert_eq!(orphan_alias_root.status(), ResolutionStatusV1::NotFound);
    assert!(
        orphan_alias_root.location().is_none(),
        "a correction to nothing is not a correction"
    );
    // Its own routes still resolve, so the refusal is about the entry and not about the Site.
    assert_eq!(
        resolver.resolve(&orphan_get("/en-001/only")).status(),
        ResolutionStatusV1::Ok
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
fn n141_08_cache_key_vary_and_shareability_are_three_different_facts() {
    let resolver = resolver();

    // A served canonical route depends on the authority and the path — and those are the **key**, never
    // `Vary` pseudo-fields — and it reads no header at all.
    let served = resolver.resolve(&get("/en-001/home"));
    assert!(served.cache().is_shareable());
    assert!(
        !served.cache().is_permanent(),
        "a served representation claims no cache lifetime"
    );
    assert_eq!(
        served.cache().cache_key(),
        &[CacheKeyFieldV1::Authority, CacheKeyFieldV1::Path]
    );
    assert!(served.cache().vary_headers().is_empty());
    assert!(!served.cache().varies_on_accept_language());
    assert!(!served.cache().consulted_saved_preference());

    // A stable correction is shareable and permanent, and still reads no header.
    let corrected = resolver.resolve(&get("/fr-001/accueil"));
    assert!(corrected.cache().is_shareable() && corrected.cache().is_permanent());
    assert!(corrected.cache().vary_headers().is_empty());

    // Every preference-dependent answer is unshareable — including the one that carried **no** preference and
    // selected the Site default, because the next request may carry one.
    let entry = resolver.resolve(&get("/"));
    assert!(
        !entry.cache().is_shareable(),
        "a preference-dependent 302 is never shareable"
    );
    assert!(!entry.cache().is_permanent());
    assert!(entry.cache().vary_headers().is_empty());
    assert!(!entry.cache().consulted_saved_preference());

    let with_field = resolver.resolve(&get("/").with_accept_language("fr"));
    assert!(!with_field.cache().is_shareable());
    assert_eq!(
        with_field.cache().vary_headers(),
        &[VaryHeaderV1::AcceptLanguage],
        "the one header consulted is the one field named"
    );

    let with_saved = resolver.resolve(&get("/").with_saved_locale("fr-001"));
    assert!(!with_saved.cache().is_shareable());
    assert!(with_saved.cache().consulted_saved_preference());
    assert!(
        with_saved.cache().vary_headers().is_empty(),
        "a saved preference is not a request header and never becomes a Vary field"
    );

    // A refusal is never shareable, and its key names only what it actually consulted.
    let missing = resolver.resolve(&get("/nope"));
    assert!(!missing.cache().is_shareable() && !missing.cache().is_permanent());
    assert_eq!(
        missing.cache().cache_key(),
        &[CacheKeyFieldV1::Authority, CacheKeyFieldV1::Path]
    );
    let misdirected = resolver.resolve(&TrustedRequestV1::get("other.example", 443, "/"));
    assert_eq!(
        misdirected.cache().cache_key(),
        &[CacheKeyFieldV1::Authority]
    );
    let malformed = resolver.resolve(&TrustedRequestV1::get("exa mple.org", 443, "/"));
    assert!(
        malformed.cache().cache_key().is_empty(),
        "no input was consulted"
    );
    let method = resolver.resolve(&get("/en-001/home").with_method(RequestMethodV1::Other));
    assert_eq!(method.cache().cache_key(), &[CacheKeyFieldV1::Authority]);
    assert!(method.cache().vary_headers().is_empty());

    println!("n141_key=authority,path n141_vary=accept-language-only n141_302_shareable=false");
    println!("n141_200_permanent=false n141_saved_preference_is_not_a_header=true");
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
    // And so is one longer than the byte bound, refused *before* it is decoded at all.
    let huge = format!("/{}", "a".repeat(2_049));
    assert_eq!(
        refusal(&resolver.resolve(&get(&huge))),
        RequestRefusalKindV1::PathTooLong
    );

    // Directional marks that carry an ordinary directional class rather than an embedding class are refused
    // too: they reorder a rendered path with no embedding character anywhere in it.
    for mark in [
        "%E2%80%8E",
        "%E2%80%8F",
        "%D8%9C",
        "%E2%80%AE",
        "%EF%BB%BF",
        "%C2%AD",
    ] {
        let path = format!("/en-001/ho{mark}me");
        let answer = resolver.resolve(&get(&path));
        assert_eq!(answer.code(), 400, "{path} must be a client error");
        assert_eq!(
            refusal(&answer),
            RequestRefusalKindV1::ControlCharacter,
            "{path}"
        );
    }
    // Port zero is not an origin any listener can own.
    let zero_port = resolver.resolve(&TrustedRequestV1::get("example.org", 0, "/en-001/home"));
    assert_eq!(zero_port.code(), 400);
    assert_eq!(
        refusal(&zero_port),
        RequestRefusalKindV1::MalformedAuthority
    );

    // An empty request target is the absolute form of `/`, which is the Site's entry, not a client error.
    let empty = resolver.resolve(&get(""));
    assert_eq!(empty.status(), ResolutionStatusV1::TemporaryRedirect);
    assert_eq!(empty.location(), Some("https://example.org/en-001/home"));

    // A well-formed escape left inside the decoded text is a *double encoding*, so it is refused before
    // matching: two decoders would disagree about what it names. A percent that does not begin two
    // hexadecimal digits is ordinary text and stays a not-found, which is the distinction this rule draws.
    for (path, kind) in [
        (
            "/en-001%252Fhome",
            RequestRefusalKindV1::AmbiguousEncodedEscape,
        ),
        (
            "/en-001%255Chome",
            RequestRefusalKindV1::AmbiguousEncodedEscape,
        ),
        ("/%252E%252E", RequestRefusalKindV1::AmbiguousEncodedEscape),
        ("/%2525", RequestRefusalKindV1::AmbiguousEncodedEscape),
        (
            "/en-001/home?x=1",
            RequestRefusalKindV1::PathNotSeparatedFromQueryOrFragment,
        ),
        (
            "/en-001/home#top",
            RequestRefusalKindV1::PathNotSeparatedFromQueryOrFragment,
        ),
    ] {
        let answer = resolver.resolve(&get(path));
        assert_eq!(answer.code(), 400, "{path} must be a client error");
        assert_eq!(refusal(&answer), kind, "{path}");
    }

    // Well-formed paths that are not routes are not-found, not client errors: the split is encoding versus
    // matching. A percent that is not an escape is ordinary text — it arrives percent-encoded as `%25` — so it
    // never becomes a decoding refusal, and an incomplete escape never reaches matching at all.
    for path in [
        "/en-001/ho%20me",
        "/en-001/home/",
        "/en-001//home",
        "/en-001/home/extra",
        "/a+b",
        "/100%25",
        "/a%25z",
        "/en-001/ho%252",
    ] {
        let answer = resolver.resolve(&get(path));
        assert_eq!(answer.code(), 404, "{path} must be not-found");
        assert_eq!(refusal(&answer), RequestRefusalKindV1::NoRoute, "{path}");
    }

    // Every canonical URL this boundary emits resolves back to itself, so the output is a fixed point: no
    // redirect loop and no spelling the resolver would itself correct.
    for path in ["/en-001/home", "/fr-001/actualit%C3%A9s", "/en-001/terms"] {
        let forward = resolver.resolve(&get(path));
        let location = forward.location().expect("a located answer");
        let target = location
            .strip_prefix("https://example.org")
            .unwrap_or_else(|| panic!("{location} must be on this Site"));
        let round_trip = resolver.resolve(&get(target));
        assert_eq!(round_trip.code(), 200, "{path} must round-trip");
        assert_eq!(
            round_trip.location().expect("a located answer"),
            location,
            "{path}"
        );
    }

    println!("n141_method=405 n141_decode_faults=15 n141_not_found_forms=8");
    println!("n141_directional_marks=6 n141_port_zero=400 n141_empty_path=entry");
    println!("n141_double_encoding=refused n141_literal_percent=not-found n141_round_trip=200");
    println!("n141_evidence case=09");
}

#[test]
fn n142_01_alias_entries_correct_before_negotiation() {
    let resolver = resolver();

    // `docs` is a `strict` Page with only `en-001`, so on the *canonical* origin an `fr` preference selects a
    // supported Site locale the Page does not have and the request is refused.
    assert_eq!(
        refusal(&resolver.resolve(&get("/docs").with_accept_language("fr"))),
        RequestRefusalKindV1::NoEligibleRepresentation
    );

    // The same entry through the **alias** origin is a stable correction issued *before* any negotiation: it
    // never consults the field, never refuses, and never varies on it.
    let alias_entry = resolver.resolve(
        &TrustedRequestV1::get("www.example.org", 443, "/docs").with_accept_language("fr"),
    );
    assert_eq!(
        alias_entry.status(),
        ResolutionStatusV1::PermanentRedirect,
        "the correction is stable, so it cannot depend on a preference"
    );
    assert_eq!(alias_entry.location(), Some("https://example.org/docs"));
    assert!(alias_entry.cache().is_shareable() && alias_entry.cache().is_permanent());
    assert!(
        alias_entry.cache().vary_headers().is_empty(),
        "the correction consulted no header at all"
    );
    assert!(!alias_entry.cache().consulted_saved_preference());

    // A saved preference is equally invisible to the correction.
    let alias_saved = resolver.resolve(
        &TrustedRequestV1::get("www.example.org", 443, "/shop").with_saved_locale("fr-001"),
    );
    assert_eq!(alias_saved.status(), ResolutionStatusV1::PermanentRedirect);
    assert_eq!(alias_saved.location(), Some("https://example.org/shop"));
    assert!(!alias_saved.cache().consulted_saved_preference());

    // The real chain, hop by hop: alias entry (308) → canonical entry (302) → representation (200). Every hop
    // is a *different* address, so the chain terminates.
    let hop_one = resolver.resolve(&TrustedRequestV1::get("www.example.org", 443, "/shop"));
    assert_eq!(hop_one.code(), 308);
    assert_eq!(hop_one.location(), Some("https://example.org/shop"));
    let hop_two = resolver.resolve(&get("/shop").with_accept_language("fr"));
    assert_eq!(hop_two.code(), 302);
    assert_eq!(hop_two.location(), Some("https://example.org/fr-001/shop"));
    let hop_three = resolver.resolve(&get("/fr-001/shop"));
    assert_eq!(hop_three.code(), 200);
    assert_eq!(
        hop_three.location(),
        Some("https://example.org/fr-001/shop")
    );
    assert_eq!(
        hop_three.location(),
        hop_two.location(),
        "the last hop is the canonical address itself, so no further correction exists"
    );

    println!("n142_alias_entry_corrections_before_negotiation=true");
    println!("n142_chain=308,302,200 n142_correction_consults_no_header=true");
    println!("n142_evidence case=01");
}

#[test]
fn n142_02_accept_language_quality_follows_the_http_grammar() {
    let resolver = resolver();
    let entry = |field: &str| {
        resolver
            .resolve(&get("/").with_accept_language(field))
            .location()
            .map(str::to_owned)
    };
    let french = Some("https://example.org/fr-001/home".to_owned());
    let english = Some("https://example.org/en-001/home".to_owned());

    // A stated quality inside the grammar is honoured, in every spelling of the same weight.
    for field in [
        "fr;q=0.5",
        "fr;q=0.500",
        "fr;q=0.50",
        "fr;q=1",
        "fr;q=1.000",
    ] {
        assert_eq!(entry(field), french, "{field}");
    }
    // Malformed or out-of-range qualities are never promoted to the default weight of 1: the entry is
    // dropped, so the request continues to the Site default.
    for field in [
        "fr;q=NaN",
        "fr;q=inf",
        "fr;q=1e9",
        "fr;q=2",
        "fr;q=0.0001",
        "fr;q=abc",
        "fr;q=",
        "fr;q",
        "fr;q=1.1",
        "fr;q=01",
    ] {
        assert_eq!(entry(field), english, "{field} is not a preference");
    }
    // `q=0` is a stated *rejection*, so it is dropped as well.
    assert_eq!(entry("fr;q=0"), english);
    assert_eq!(entry("fr;q=0, en"), english);

    // Ties are broken by authored order, deterministically.
    assert_eq!(entry("en;q=0.5, fr;q=0.5"), english);
    assert_eq!(entry("fr;q=0.5, en;q=0.5"), french);
    // A higher weight wins regardless of order.
    assert_eq!(entry("en;q=0.4, fr;q=0.6"), french);

    // The bounds: an over-long field, or more entries than the ladder accepts, is *no preference at all*
    // rather than a client error.
    let over_long = format!("fr;q=0.5, {}", "x".repeat(1_100));
    assert_eq!(entry(&over_long), english);
    let too_many = (0..40).map(|_| "fr").collect::<Vec<_>>().join(",");
    assert_eq!(entry(&too_many), english);
    assert_eq!(
        resolver
            .resolve(&get("/").with_accept_language(&too_many))
            .code(),
        302
    );

    println!("n142_qvalue_grammar=ok n142_qvalue_malformed_dropped=10 n142_q_zero_dropped=true");
    println!("n142_ties=authored-order n142_bounds=no-preference");
    println!("n142_evidence case=02");
}

#[test]
fn n143_01_the_locale_segment_is_normalised_independently_of_the_page_token() {
    let resolver = resolver();

    // The sensitive claim `terms` is authored as `/en-001/terms`. A locale segment has no case under BCP47, so
    // an uppercase locale with an *identical* Page token is the same route and is corrected to the canonical
    // spelling — not refused, and not served at the non-canonical spelling.
    let uppercase_locale = resolver.resolve(&get("/EN-001/terms"));
    assert_eq!(uppercase_locale.code(), 308);
    assert_eq!(
        uppercase_locale.location(),
        Some("https://example.org/en-001/terms")
    );
    // Mixed case is the same rule: `/En-001/terms` is still one locale spelled differently.
    assert_eq!(
        resolver.resolve(&get("/En-001/terms")).location(),
        Some("https://example.org/en-001/terms")
    );

    // A wrong-case Page token with a canonical locale is a *different* route, and there is none there.
    assert_eq!(
        refusal(&resolver.resolve(&get("/en-001/Terms"))),
        RequestRefusalKindV1::NoRoute
    );
    assert_eq!(
        refusal(&resolver.resolve(&get("/en-001/TERMS"))),
        RequestRefusalKindV1::NoRoute
    );

    // Both differing is not a route either: the locale normalizes, the Page token does not.
    assert_eq!(
        refusal(&resolver.resolve(&get("/EN-001/Terms"))),
        RequestRefusalKindV1::NoRoute
    );

    // An insensitive claim is unaffected: it already answered any case, and now still corrects the locale.
    assert_eq!(
        resolver.resolve(&get("/EN-001/home")).location(),
        Some("https://example.org/en-001/home")
    );

    // A locale whose authored spelling carries uppercase letters is *refused at preflight*: the accepted
    // literal contract requires the locale segment to be the lowercase canonical spelling of its own locale.
    // That is why no valid claim can need normalizing, and why the resolver's normalization only ever applies
    // to the **request**.
    let uppercase_authored = MANIFEST.replace("/de-de/legal", "/de-DE/legal");
    let refused = SiteManifestSourceV2::adopt(uppercase_authored.as_bytes())
        .expect("the bytes still parse")
        .integrate();
    assert!(
        refused.is_err(),
        "an authored uppercase locale segment must be refused by the accepted literal contract"
    );

    // The request's locale segment may be any ASCII case, and every spelling corrects to the authored
    // lowercase canonical one.
    for requested in [
        "/de-de/legal",
        "/DE-DE/legal",
        "/de-DE/legal",
        "/De-De/legal",
    ] {
        let answer = resolver.resolve(&get(requested));
        if requested == "/de-de/legal" {
            assert_eq!(answer.code(), 200, "the canonical spelling must be served");
            continue;
        }
        assert_eq!(answer.code(), 308, "{requested}");
        assert_eq!(
            answer.location(),
            Some("https://example.org/de-de/legal"),
            "{requested}"
        );
    }

    // The unlisted claim `privé` has an exact Page token and a locale segment. An uppercase locale reaches the
    // same route and is **served**, not redirected: a 308 here would publish the unlisted canonical URL as a
    // Location, which is precisely the discovery the visibility contract forbids.
    let unlisted_locale = resolver.resolve(&get("/EN-001/priv%C3%A9"));
    assert_eq!(
        unlisted_locale.code(),
        200,
        "a locale-only variant is the same unlisted route"
    );
    assert!(
        unlisted_locale.location().is_some(),
        "the served representation names itself"
    );
    assert!(unlisted_locale.cache().is_shareable() && !unlisted_locale.cache().is_permanent());
    // The Page token is still exact, so a case variant of it is still not a route.
    assert_eq!(
        refusal(&resolver.resolve(&get("/EN-001/PRIV%C3%89"))),
        RequestRefusalKindV1::NoRoute
    );

    // A locale-less entry path has no locale segment at all, so nothing about it is locale-normalized. The
    // ledger proves that directly, and the entry still answers by its own (insensitive) Page-token policy.
    let mut entries = 0;
    let mut localized = 0;
    for claim in resolver.ledger().claims() {
        if claim.kind().is_base_region() {
            continue;
        }
        if claim.locale_segment_index().is_none() {
            assert_eq!(
                claim.locale_normalised_path(),
                claim.exact_path(),
                "a claim without a locale segment must not be locale-normalized"
            );
            entries += 1;
        } else {
            localized += 1;
        }
    }
    assert!(entries > 0 && localized > 0, "both classes must be present");
    let localized_claim = resolver
        .ledger()
        .claims()
        .iter()
        .find(|claim| claim.locale_segment_index().is_some())
        .expect("one localized claim");
    let index = localized_claim
        .locale_segment_index()
        .expect("a localized claim");
    assert_eq!(
        localized_claim.segments()[index],
        localized_claim.segments()[index].to_ascii_lowercase(),
        "an authored locale segment is already its lowercase canonical spelling"
    );
    assert_eq!(
        localized_claim.locale_normalised_path(),
        localized_claim.exact_path(),
        "so no valid claim is changed by the locale normalization"
    );
    assert_eq!(
        resolver.resolve(&get("/SHOP")).location(),
        Some("https://example.org/en-001/shop"),
        "an entry path is matched by its own fold rule, not by a locale rule"
    );

    println!("n143_locale_upper_sensitive=308 n143_locale_wrong_token=404");
    println!("n143_locale_both_differ=404 n143_locale_unlisted_served=200");
    println!("n143_entry_path_not_normalised=true n143_localized_claims={localized}");
    println!("n143_evidence case=01");
}

#[test]
fn n143_02_a_saved_preference_is_a_full_locale_and_only_the_browser_is_mapped() {
    let resolver = resolver();

    // The Site declares the browser mapping `de` → `de-DE`, and `legal` has a `de-DE` representation, so the
    // two rungs are distinguishable on this one Page.
    let browser = resolver.resolve(&get("/legal").with_accept_language("de"));
    assert_eq!(
        browser.location(),
        Some("https://example.org/de-de/legal"),
        "a bare language tag from a browser is translated by the declared table"
    );
    assert_eq!(browser.status(), ResolutionStatusV1::TemporaryRedirect);

    // A **saved** preference is not translated. `de` is not a full locale the Site supports, so it selects
    // nothing at all and the request continues to the Site default, which `legal` has.
    let saved_bare = resolver.resolve(&get("/legal").with_saved_locale("de"));
    assert_eq!(
        saved_bare.location(),
        Some("https://example.org/en-001/legal"),
        "a stored preference must be a full Site locale, not a mapped bare language"
    );
    assert!(saved_bare.cache().consulted_saved_preference());
    assert!(!saved_bare.cache().is_shareable());

    // A saved *full* locale is honoured, compared under full-tag case-insensitivity.
    for saved in ["de-DE", "de-de", "DE-DE"] {
        let answer = resolver.resolve(&get("/legal").with_saved_locale(saved));
        assert_eq!(
            answer.location(),
            Some("https://example.org/de-de/legal"),
            "{saved}"
        );
    }
    // An unsupported full locale selects nothing and falls to the default.
    assert_eq!(
        resolver
            .resolve(&get("/legal").with_saved_locale("es-ES"))
            .location(),
        Some("https://example.org/en-001/legal")
    );

    // The saved preference is the first rung, so it wins over a field that would select something else.
    let both = resolver.resolve(
        &get("/legal")
            .with_saved_locale("de-DE")
            .with_accept_language("fr"),
    );
    assert_eq!(both.location(), Some("https://example.org/de-de/legal"));

    println!("n143_saved_full_locale=honoured n143_saved_bare_language=not-a-locale");
    println!("n143_browser_bare_language=mapped n143_saved_wins=true");
    println!("n143_evidence case=02");
}

/// One manifest whose only Site is bound at plain HTTP on a non-default port, so the configured scheme and the effective
/// port are both part of that Site's one origin.
const PLAIN_MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "plain", "canonical": "http://plain.example:8080", "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme", "facets": [
    { "id": "main", "label": "Main", "sites": [
      { "id": "plain", "label": "Plain", "defaultLocale": "en-001",
        "languagePreferences": { "en": "en-001" },
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"], "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/plain-home-en.json" } } ] } ] } ] } ] }
}"#;

/// `R119` — a Site bound at the configured `http:` scheme on a non-default port resolves positively, at its normalised
/// origin, and the same host over another scheme or on another port stays unknown.
///
/// The scheme, the host and the effective port are the resolver's own validated authority; there is no second policy, so
/// the media path that reuses this decision cannot disagree with it about which origin a request belongs to.
#[test]
fn n147_01_a_configured_http_site_resolves_at_its_normalised_origin() {
    let source = SiteManifestSourceV2::adopt(PLAIN_MANIFEST.as_bytes())
        .expect("the accepted manifest boundary adopts a declared http binding");
    let snapshot = source.integrate().expect("the http fixture integrates");
    let resolver = RequestResolverV1::new(&snapshot).expect("the fixture's claims form one ledger");

    // A resolver grants no serving authority at all: `serves_http` is a no-authority claim, not a scheme report.
    assert!(!resolver.serves_http());
    assert_eq!(resolver.site_count(), 1);
    assert_eq!(resolver.origin_count(), 1, "one declared origin");

    let plain = TrustedRequestV1::new(
        SiteAddressSchemeV1::Http,
        "plain.example",
        8080,
        RequestMethodV1::Get,
        "/en-001/home",
        None,
        None,
    );
    let answer = resolver.resolve(&plain);
    assert_eq!(answer.status(), ResolutionStatusV1::Ok);
    assert_eq!(answer.code(), 200);
    let representation = answer.representation().expect("a served answer names one");
    assert_eq!(
        representation.canonical_url(),
        "http://plain.example:8080/en-001/home",
        "the served URL states the configured scheme and the effective port"
    );

    // The same origin spelled differently is the same origin: the host is normalised before it is compared.
    let normalised = TrustedRequestV1::new(
        SiteAddressSchemeV1::Http,
        "PLAIN.Example",
        8080,
        RequestMethodV1::Get,
        "/en-001/home",
        None,
        None,
    );
    let again = resolver.resolve(&normalised);
    assert_eq!(again.status(), ResolutionStatusV1::Ok);
    assert_eq!(
        again.representation().map(|served| served.canonical_url()),
        Some("http://plain.example:8080/en-001/home"),
        "a differently spelled host reaches the one canonical address"
    );

    // A trailing-dot spelling is refused rather than silently normalised: the typed boundary accepts a canonical host
    // and leaves the terminating adapter to produce one, so no second spelling policy exists here.
    let dotted = TrustedRequestV1::new(
        SiteAddressSchemeV1::Http,
        "plain.example.",
        8080,
        RequestMethodV1::Get,
        "/en-001/home",
        None,
        None,
    );
    let dotted_answer = resolver.resolve(&dotted);
    assert_eq!(
        dotted_answer.status(),
        ResolutionStatusV1::BadRequest,
        "a non-canonical host spelling is refused, never quietly rewritten"
    );
    assert_eq!(dotted_answer.code(), 400);

    // The scheme and the effective port are part of the origin, so neither substitution reaches this Site.
    for other in [
        TrustedRequestV1::new(
            SiteAddressSchemeV1::Https,
            "plain.example",
            443,
            RequestMethodV1::Get,
            "/en-001/home",
            None,
            None,
        ),
        TrustedRequestV1::new(
            SiteAddressSchemeV1::Http,
            "plain.example",
            80,
            RequestMethodV1::Get,
            "/en-001/home",
            None,
            None,
        ),
    ] {
        assert_eq!(
            refusal(&resolver.resolve(&other)),
            RequestRefusalKindV1::UnknownAuthority,
            "an undeclared scheme or port is not this Site's authority"
        );
    }

    println!("n147_evidence case=01 scheme=http port=8080 status=200");
}

/// `R2-02` — an entry that states its quality twice states none, and the rest of the ladder still decides.
///
/// A parameter may appear at most once, so `fr;q=0.5;q=0.9` has no single quality: taking the last, the first or the
/// largest would be a reading the grammar does not have. The entry is dropped whole — in every case, order and
/// spelling — and the tags around it keep their own weights, so a duplicate never promotes a tag *and* never removes
/// a sibling preference.
#[test]
fn r2_02_a_duplicate_quality_parameter_drops_the_entry_and_keeps_the_ladder() {
    let resolver = resolver();
    let entry = |field: &str| {
        resolver
            .resolve(&get("/").with_accept_language(field))
            .location()
            .map(str::to_owned)
    };
    const FR: &str = "https://example.org/fr-001/home";
    const DEFAULT: &str = "https://example.org/en-001/home";

    // The positive control: one stated quality per entry still selects the tag it names.
    assert_eq!(entry("fr;q=0.9").as_deref(), Some(FR));

    // Two qualities on one entry: the entry is dropped, so the Site default answers. Each spelling is its own case,
    // and none of them may reach `fr` — not by taking the later value, nor the earlier one, nor the larger one.
    for field in [
        "fr;q=0.5;q=0.9",    // a later, stronger value would win under a last-wins reading
        "fr;q=0.9;q=0.5",    // a later, weaker value would win under a last-wins reading
        "fr;q=0;q=0.9",      // zero then positive: a last-wins reading would promote a refused tag
        "fr;q=0.9;q=0",      // positive then zero
        "fr;q=0.5;q=0.5",    // identical values agree, and still state the parameter twice
        "fr;Q=0.9;q=0.2",    // the parameter name is case-insensitive
        "fr;q=0.9;Q=0.2",    // in either order
        "fr; Q=0.9 ; q=0.2", // and through surrounding whitespace
    ] {
        assert_eq!(
            entry(field).as_deref(),
            Some(DEFAULT),
            "{field} states two qualities for one tag, so it selects nothing"
        );
    }

    // The other entries of the same field keep their own weights: dropping the duplicate neither cancels the field
    // nor reorders what remains.
    assert_eq!(
        entry("fr;q=0.5;q=0.9, de-DE;q=0.6").as_deref(),
        Some(DEFAULT),
        "the dropped `fr` entry leaves `de-DE`, and this Page has no German representation"
    );
    assert_eq!(
        entry("fr;q=0.5;q=0.9, en-001;q=0.2").as_deref(),
        Some(DEFAULT),
        "the surviving entry is selected on its own weight"
    );
    // Two *entries* naming one tag are not a duplicate parameter: each is well formed, and the stronger one orders the
    // ladder exactly as it always did.
    assert_eq!(
        entry("fr;q=0.2, fr;q=0.9").as_deref(),
        Some(FR),
        "a repeated tag is not a repeated parameter"
    );
    // A malformed second parameter is still a dropped entry, and it does not damage its neighbours.
    assert_eq!(
        entry("fr;q=0.9;q=bogus, de-DE;q=0.1").as_deref(),
        Some(DEFAULT),
        "an unparseable duplicate is a dropped entry, not a promoted tag"
    );

    println!("r2_02 duplicate_q=dropped ladder=preserved");
}
