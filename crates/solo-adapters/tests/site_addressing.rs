//! `SOLO-WO-118 R24` integration evidence for the concurrent Site addressing foundation.
//!
//! Every case exercises the public API over bytes already in hand. No test writes or reads a
//! content tree, because neither the parser nor the address boundary performs any I/O.

use solo_adapters::{
    CanonicalHostV1, IDNA_ADAPTER_VERSION_V1, IDNA_CRATE_VERSION_V1, MAX_REQUEST_PATH_BYTES_V1,
    MAX_REQUEST_TARGET_PATH_BYTES_V1, ManifestErrorKind, ParsedManifestV2,
    SiteAddressMigrationRefusalKindV1, SiteAddressRefusalKindV1, SiteAddressRefusalV1,
    SiteAddressSchemeV1, SiteBindingOwnerV2, SiteManifestSourceV2, SiteSnapshotRefusalKindV1,
    ValidatedSiteAddressIndexV1, encoded_path_bytes_v1, migrate_v1_single_site_address_v1,
    parse_manifest_bytes, parse_manifest_v2_bytes, validate_manifest_site_addresses_v1,
};

// ---------------------------------------------------------------------------
// Authored-shape helpers. Nothing here decides anything: every accepted or refused value comes
// from the parser or the address authority.
// ---------------------------------------------------------------------------

/// One Page with one representation.
fn page(id: &str, locale: &str, candidate: &str) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Page", "representations": [
             {{ "locale": "{locale}", "route": {{ "path": "/" }},
                "sourceCandidates": {{ "json": "pages/{candidate}.json" }} }} ] }}"#
    )
}

/// One Site with the given Pages.
fn site(id: &str, locale: &str, pages: &[String]) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Site", "defaultLocale": "{locale}", "pages": [{}] }}"#,
        pages.join(", ")
    )
}

/// One Facet with the given Sites.
fn facet(id: &str, sites: &[String]) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Facet", "sites": [{}] }}"#,
        sites.join(", ")
    )
}

/// The one Entity carrying the given Facets.
fn entity(facets: &[String]) -> String {
    format!(
        r#"{{ "id": "acme", "label": "Acme", "facets": [{}] }}"#,
        facets.join(", ")
    )
}

/// One `siteBindings` member.
fn binding(
    facet: &str,
    site: &str,
    canonical: &str,
    aliases: &[&str],
    landing: Option<&str>,
) -> String {
    let aliases = if aliases.is_empty() {
        String::new()
    } else {
        let quoted: Vec<String> = aliases.iter().map(|alias| format!("\"{alias}\"")).collect();
        format!(r#", "aliases": [{}]"#, quoted.join(", "))
    };
    let landing = landing
        .map(|id| format!(r#", "landing": "{id}""#))
        .unwrap_or_default();
    format!(
        r#"{{ "facetId": "{facet}", "siteId": "{site}", "canonical": "{canonical}"{aliases}{landing} }}"#
    )
}

/// A complete 2.0.0 manifest from authored facets, bindings and an optional `defaultSite` tail.
fn manifest_v2(facets: &[String], bindings: &[String], default_site: &str) -> String {
    format!(
        r#"{{ "schemaVersion": "2.0.0", "propertyRegistryVersion": "1.0.0",
             "platformAssetLibraryVersion": "1.0.0",
             "siteBindings": [{}], "entity": {}{default_site} }}"#,
        bindings.join(", "),
        entity(facets)
    )
}

/// The default `main`/`corporate` Site used by most cases.
fn corporate() -> Vec<String> {
    vec![facet(
        "main",
        &[site(
            "corporate",
            "en-001",
            &[page("home", "en-001", "home")],
        )],
    )]
}

fn parse_v2(bytes: &str) -> ParsedManifestV2 {
    parse_manifest_v2_bytes(bytes.as_bytes()).expect("the authored shape must parse")
}

/// Parses and validates, returning the refusal when the address authority refuses.
fn address_refusal(bytes: &str) -> SiteAddressRefusalV1 {
    match validate_manifest_site_addresses_v1(&parse_v2(bytes)) {
        Ok(index) => panic!(
            "the address set must be refused, accepted with {} claims",
            index.claim_count()
        ),
        Err(refusal) => {
            assert!(
                !refusal.token().is_empty() && refusal.token().is_ascii(),
                "the refusal token must be a safe ASCII word"
            );
            refusal
        }
    }
}

fn accepts(bytes: &str) -> ValidatedSiteAddressIndexV1 {
    validate_manifest_site_addresses_v1(&parse_v2(bytes))
        .unwrap_or_else(|refusal| panic!("the address set must be accepted: {refusal}"))
}

// ---------------------------------------------------------------------------
// N135_01 — one Site, bare and prefixed origins, and the sanctioned normalisations.
// ---------------------------------------------------------------------------

#[test]
fn n135_01_single_site_bare_and_prefixed_origins() {
    let bare = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org",
            &[],
            None,
        )],
        "",
    );
    let index = accepts(&bare);
    let only = &index.bindings()[0];
    assert_eq!(only.canonical().canonical(), "https://example.org");
    assert_eq!(only.canonical().prefix(), "");
    assert_eq!(only.canonical().segments().len(), 0);
    assert_eq!(only.canonical().scheme(), SiteAddressSchemeV1::Https);
    assert_eq!(only.canonical().port(), 443);
    assert!(!only.canonical().renders_port());
    assert_eq!(index.claim_count(), 1);
    assert_eq!(index.origin_count(), 1);
    assert_eq!(index.entity().as_str(), "acme");

    let prefixed = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org/corporate",
            &[],
            Some("home"),
        )],
        "",
    );
    let index = accepts(&prefixed);
    let only = &index.bindings()[0];
    assert_eq!(only.canonical().origin_key(), "https://example.org");
    assert_eq!(only.canonical().prefix(), "/corporate");
    assert_eq!(
        only.canonical().canonical(),
        "https://example.org/corporate"
    );
    assert_eq!(only.landing().map(|page| page.as_str()), Some("home"));

    // The origin root is also a legal single-Site address and lands on the same origin key.
    let root = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org/",
            &[],
            None,
        )],
        "",
    );
    assert_eq!(accepts(&root).bindings()[0].canonical().prefix(), "");

    // `:443` on `https` collapses into the scheme default and one trailing slash is not part of the
    // canonical base; an upper-case host canonicalises to the same value. That is why an alias that
    // says the same thing is refused as a non-alias rather than accepted as migration cover.
    let collapsed = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://Example.ORG:443/corporate/",
            &[],
            None,
        )],
        "",
    );
    let index = accepts(&collapsed);
    assert_eq!(
        index.bindings()[0].canonical().canonical(),
        "https://example.org/corporate"
    );
    assert!(!index.bindings()[0].canonical().renders_port());

    let same_thing = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org/corporate",
            &["https://EXAMPLE.org:443/corporate/"],
            None,
        )],
        "",
    );
    assert_eq!(
        address_refusal(&same_thing).kind(),
        SiteAddressRefusalKindV1::AliasEqualsCanonical
    );

    // A non-default port is preserved and rendered, so it is a distinct origin key.
    let ported = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "http://example.org:8080",
            &[],
            None,
        )],
        "",
    );
    let index = accepts(&ported);
    assert_eq!(index.bindings()[0].canonical().port(), 8080);
    assert!(index.bindings()[0].canonical().renders_port());
    assert_eq!(
        index.bindings()[0].canonical().canonical(),
        "http://example.org:8080"
    );

    println!("n135_host_canonical=true");
    println!("n135_default_port_collapsed=true");
    println!("n135_trailing_slash_normalized=true");
    println!("n135_port_preserved=true");
    println!("n135_evidence case=01");
}

// ---------------------------------------------------------------------------
// N135_02 — concurrent Sites: siblings on one host, a different host, and one Site ID reused
// under two Facets.
// ---------------------------------------------------------------------------

fn concurrent_facets() -> Vec<String> {
    vec![
        facet(
            "main",
            &[
                site("corporate", "en-001", &[page("home", "en-001", "home")]),
                site("services", "en-001", &[page("index", "en-001", "services")]),
            ],
        ),
        facet(
            "regional",
            &[site(
                "main",
                "de-DE",
                &[page("start", "de-DE", "regional-start")],
            )],
        ),
    ]
}

#[test]
fn n135_02_concurrent_sites_are_independently_addressable() {
    let facets = concurrent_facets();
    let manifest = manifest_v2(
        &facets,
        &[
            binding(
                "main",
                "corporate",
                "https://example.org/corporate",
                &[],
                None,
            ),
            binding(
                "main",
                "services",
                "https://example.org/services",
                &[],
                None,
            ),
            binding("regional", "main", "https://example.de", &[], None),
        ],
        "",
    );
    let index = accepts(&manifest);
    assert_eq!(index.bindings().len(), 3);
    assert_eq!(index.claim_count(), 3);
    assert_eq!(index.origin_count(), 2);

    // Sibling disjoint prefixes on one host are the point of the model: two Sites, one authority,
    // no ancestor relationship and therefore no ambiguity.
    let corporate = &index.bindings()[0];
    let services = &index.bindings()[1];
    assert_eq!(
        corporate.canonical().origin_key(),
        services.canonical().origin_key()
    );
    assert_ne!(
        corporate.canonical().prefix(),
        services.canonical().prefix()
    );

    // A different host may reuse any path, and the same Site ID under two Facets is two distinct
    // owners rather than a duplicate.
    let regional = index
        .binding(&owner("regional", "main"))
        .expect("the regional Site is bound");
    assert_eq!(regional.canonical().canonical(), "https://example.de");
    assert!(index.binding(&owner("main", "corporate")).is_some());
    assert!(index.binding(&owner("regional", "corporate")).is_none());

    // Every authored Site must be bound: dropping one is refused at parse time, not inferred.
    let missing = manifest_v2(
        &facets,
        &[
            binding(
                "main",
                "corporate",
                "https://example.org/corporate",
                &[],
                None,
            ),
            binding("regional", "main", "https://example.de", &[], None),
        ],
        "",
    );
    let error =
        parse_manifest_v2_bytes(missing.as_bytes()).expect_err("an omitted Site must refuse");
    assert_eq!(error.kind(), ManifestErrorKind::MissingBinding);

    // Two bindings for one Site are refused as well, and the refusal names the owner, not an index.
    let duplicated = manifest_v2(
        &facets,
        &[
            binding(
                "main",
                "corporate",
                "https://example.org/corporate",
                &[],
                None,
            ),
            binding(
                "main",
                "services",
                "https://example.org/services",
                &[],
                None,
            ),
            binding("regional", "main", "https://example.de", &[], None),
            binding("main", "corporate", "https://example.net", &[], None),
        ],
        "",
    );
    let error =
        parse_manifest_v2_bytes(duplicated.as_bytes()).expect_err("a duplicate must refuse");
    assert_eq!(error.kind(), ManifestErrorKind::DuplicateBinding);
    assert!(
        error.location().contains("facet=main,site=corporate"),
        "the refusal must name the owner: {}",
        error.location()
    );

    // A binding that names a Site the Entity does not declare is refused, never guessed.
    let foreign = manifest_v2(
        &facets,
        &[
            binding(
                "main",
                "corporate",
                "https://example.org/corporate",
                &[],
                None,
            ),
            binding(
                "main",
                "services",
                "https://example.org/services",
                &[],
                None,
            ),
            binding("regional", "main", "https://example.de", &[], None),
            binding("main", "absent", "https://example.net", &[], None),
        ],
        "",
    );
    let error =
        parse_manifest_v2_bytes(foreign.as_bytes()).expect_err("a foreign owner must refuse");
    assert_eq!(error.kind(), ManifestErrorKind::UnresolvedOwner);

    println!("n135_sites=3");
    println!("n135_origins=2");
    println!("n135_missing_binding=refused");
    println!("n135_duplicate_binding=refused");
    println!("n135_foreign_owner=refused");
    println!("n135_evidence case=02");
}

fn owner(facet: &str, site: &str) -> SiteBindingOwnerV2 {
    SiteBindingOwnerV2::new(
        solo_domain::FacetIdV1::parse(facet).expect("facet id"),
        solo_domain::SiteIdV1::parse(site).expect("site id"),
    )
}

// ---------------------------------------------------------------------------
// N135_03 — explicit default, no default, and a default that names no bound Site.
// ---------------------------------------------------------------------------

#[test]
fn n135_03_explicit_and_absent_default_site() {
    let facets = concurrent_facets();
    let bindings = [
        binding(
            "main",
            "corporate",
            "https://example.org/corporate",
            &[],
            None,
        ),
        binding(
            "main",
            "services",
            "https://example.org/services",
            &[],
            None,
        ),
        binding("regional", "main", "https://example.de", &[], None),
    ];

    // Explicit: an operator entry preference, recorded exactly as authored.
    let explicit = manifest_v2(
        &facets,
        &bindings,
        r#", "defaultSite": { "facetId": "main", "siteId": "corporate" }"#,
    );
    let index = accepts(&explicit);
    assert_eq!(index.default_site(), Some(&owner("main", "corporate")));

    // Absent: no entry preference at all. Nothing is inferred from the authored order, and the first
    // binding is not promoted to a default.
    let absent = manifest_v2(&facets, &bindings, "");
    let index = accepts(&absent);
    assert!(index.default_site().is_none());

    // A default that names a Site the Entity does not declare is refused as an unresolved owner, and
    // a default that names an authored Site is only reachable if that Site is bound, because every
    // authored Site must be bound.
    let unbound = manifest_v2(
        &facets,
        &bindings,
        r#", "defaultSite": { "facetId": "main", "siteId": "absent" }"#,
    );
    let error =
        parse_manifest_v2_bytes(unbound.as_bytes()).expect_err("a foreign default must refuse");
    assert_eq!(error.kind(), ManifestErrorKind::UnresolvedOwner);
    assert_eq!(error.location(), "defaultSite");

    // The binding rule itself is enforced where a binding set can arrive from anywhere else too: a
    // default outside the set is refused by the one address authority.
    let candidate = parse_v2(&explicit);
    let mut shortened = candidate.site_bindings().to_vec();
    shortened.truncate(1);
    let refusal = solo_adapters::validate_site_address_bindings_v1(
        candidate.entity().id(),
        &shortened,
        Some(&owner("regional", "main")),
    )
    .expect_err("a default outside the binding set must refuse");
    assert_eq!(refusal.kind(), SiteAddressRefusalKindV1::UnboundDefaultSite);

    println!("n135_default_explicit=true");
    println!("n135_default_absent=true");
    println!("n135_unbound_default=refused");
    println!("n135_evidence case=03");
}

// ---------------------------------------------------------------------------
// N135_04 — aliases, the alias bound, and binding lookup bound to one manifest snapshot.
// ---------------------------------------------------------------------------

#[test]
fn n135_04_aliases_and_same_manifest_binding() {
    let manifest = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org",
            &[
                "https://old.example.org",
                "http://example.org:8080",
                "https://EXAMPLE.net",
            ],
            None,
        )],
        "",
    );
    let index = accepts(&manifest);
    let only = &index.bindings()[0];
    assert_eq!(only.aliases().len(), 3);
    assert_eq!(only.claim_count(), 4);
    assert_eq!(index.claim_count(), 4);
    // Three distinct origins: the canonical one, the migration host, the non-default port and the
    // second migration host. An alias is an equivalent address of *this* Site, never a publisher.
    assert_eq!(index.origin_count(), 4);
    assert_eq!(only.aliases()[0].canonical(), "https://old.example.org");
    // The parser's budget and the address model's published bound are one number by contract.
    assert_eq!(
        solo_adapters::MAX_SITE_BINDING_ALIASES_V1,
        solo_adapters::MAX_BASE_ALIASES
    );
    assert_eq!(only.aliases()[1].canonical(), "http://example.org:8080");
    assert_eq!(only.aliases()[2].canonical(), "https://example.net");

    // The lookup is bound to the same manifest snapshot: a known owner resolves, anything else is
    // absent rather than defaulted.
    assert!(index.binding(&owner("main", "corporate")).is_some());
    assert!(index.binding(&owner("main", "services")).is_none());

    // Nine aliases exceed the accepted maximum of eight, and the refusal is a budget refusal.
    let too_many = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org",
            &[
                "https://a.example",
                "https://b.example",
                "https://c.example",
                "https://d.example",
                "https://e.example",
                "https://f.example",
                "https://g.example",
                "https://h.example",
                "https://i.example",
            ],
            None,
        )],
        "",
    );
    let error = parse_manifest_v2_bytes(too_many.as_bytes()).expect_err("nine aliases must refuse");
    assert_eq!(error.kind(), ManifestErrorKind::BudgetExceeded);

    // An authored-exact duplicate alias is a shape error; the normalised duplicate is the
    // authority's decision (proved in N135_06).
    let duplicate = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org",
            &["https://old.example.org", "https://old.example.org"],
            None,
        )],
        "",
    );
    let error =
        parse_manifest_v2_bytes(duplicate.as_bytes()).expect_err("a duplicate alias must refuse");
    assert_eq!(error.kind(), ManifestErrorKind::DuplicateScopedId);

    println!("n135_aliases=3");
    println!("n135_claims=4");
    println!("n135_alias_bound=true");
    println!("n135_alias_budget=refused");
    println!("n135_evidence case=04");
}

// ---------------------------------------------------------------------------
// N135_05 — unsafe and malformed authored addresses, one closed refusal each.
// ---------------------------------------------------------------------------

#[test]
fn n135_05_unsafe_addresses_are_refused() {
    // Every entry is authored JSON text, so `\\u202e` and `\\\\` reach the boundary as one bidi
    // character and one backslash respectively.
    let table: [(&str, SiteAddressRefusalKindV1); 23] = [
        (
            "ftp://example.org",
            SiteAddressRefusalKindV1::SchemeUnsupported,
        ),
        (
            "HTTPS://example.org",
            SiteAddressRefusalKindV1::SchemeUnsupported,
        ),
        ("example.org", SiteAddressRefusalKindV1::SchemeMalformed),
        ("https://", SiteAddressRefusalKindV1::EmptyHost),
        (
            "https://user:pw@example.org",
            SiteAddressRefusalKindV1::CredentialsForbidden,
        ),
        (
            "https://example.org/x?y=1",
            SiteAddressRefusalKindV1::QueryOrFragmentForbidden,
        ),
        (
            "https://example.org/x#f",
            SiteAddressRefusalKindV1::QueryOrFragmentForbidden,
        ),
        (
            "https://example.org/a//b",
            SiteAddressRefusalKindV1::EmptyPrefixSegment,
        ),
        (
            "https://example.org/a/../b",
            SiteAddressRefusalKindV1::DotSegmentForbidden,
        ),
        (
            "https://example.org/%2e%2e/x",
            SiteAddressRefusalKindV1::PercentEscapeForbidden,
        ),
        (
            "https://example.org/Corporate",
            SiteAddressRefusalKindV1::PrefixSegmentInvalid,
        ),
        (
            "https://example.org/content/x",
            SiteAddressRefusalKindV1::PrefixReservedNamespace,
        ),
        (
            "https://exa mple.org",
            SiteAddressRefusalKindV1::UnsafeCharacter,
        ),
        (
            "https://example.org/a/b/c/d/e/f",
            SiteAddressRefusalKindV1::PrefixTooManySegments,
        ),
        (
            "https://example.org:0",
            SiteAddressRefusalKindV1::PortOutOfRange,
        ),
        (
            "https://example.org:70000",
            SiteAddressRefusalKindV1::PortOutOfRange,
        ),
        (
            "https://example.org:",
            SiteAddressRefusalKindV1::PortInvalid,
        ),
        (
            "https://example.org.",
            SiteAddressRefusalKindV1::HostTrailingDot,
        ),
        ("https://[::1", SiteAddressRefusalKindV1::Ipv6LiteralInvalid),
        (
            "https://_dmarc.example.org",
            SiteAddressRefusalKindV1::HostNotCanonical,
        ),
        (
            r"https://example.org/\u202ex",
            SiteAddressRefusalKindV1::UnsafeCharacter,
        ),
        (
            r"https://example.org/\u0007x",
            SiteAddressRefusalKindV1::UnsafeCharacter,
        ),
        (
            r"https://example.org/a\\b",
            SiteAddressRefusalKindV1::AmbiguousSeparator,
        ),
    ];

    for (authored, expected) in table {
        let manifest = manifest_v2(
            &corporate(),
            &[binding("main", "corporate", authored, &[], None)],
            "",
        );
        let refusal = address_refusal(&manifest);
        assert_eq!(
            refusal.kind(),
            expected,
            "{authored} must be refused as {}",
            expected.token()
        );
        // A refusal is whole-candidate and names only structure: never the authored text.
        assert!(
            !refusal.location().contains("example"),
            "the refusal must not echo the authored address: {}",
            refusal.location()
        );
        assert!(
            refusal
                .location()
                .starts_with("siteBindings[facet=main,site=corporate]")
        );
    }

    // The same boundary still accepts a legal prefixed origin, so the table is not vacuous.
    let legal = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org/a-b/c1",
            &[],
            None,
        )],
        "",
    );
    assert_eq!(
        accepts(&legal).bindings()[0].canonical().prefix(),
        "/a-b/c1"
    );

    println!("n135_refused=23");
    println!("n135_whole_candidate_refusal=true");
    println!("n135_no_authored_text=true");
    println!("n135_legal_prefix=accepted");
    println!("n135_evidence case=05");
}

// ---------------------------------------------------------------------------
// N135_06 — normalised collisions, nesting, sibling safety and IDNA conformance.
// ---------------------------------------------------------------------------

/// Two Sites under one Facet, so a collision test can author both bindings.
fn pair() -> Vec<String> {
    vec![facet(
        "main",
        &[
            site("corporate", "en-001", &[page("home", "en-001", "home")]),
            site("services", "en-001", &[page("index", "en-001", "services")]),
        ],
    )]
}

/// The two bindings for [`pair`], in the given order.
fn pair_bindings(first: &str, second: &str) -> [String; 2] {
    [
        binding("main", "corporate", first, &[], None),
        binding("main", "services", second, &[], None),
    ]
}

/// The unordered pair of claim locations a collision refusal names.
fn collision_locations(refusal: &SiteAddressRefusalV1) -> Vec<String> {
    let mut locations = vec![
        refusal.location().to_owned(),
        refusal
            .conflicts_with()
            .expect("a collision refusal names both claims")
            .to_owned(),
    ];
    locations.sort();
    locations
}

#[test]
fn n135_06_normalised_collisions_and_nesting() {
    // Identical after normalisation: case, the default port and the trailing slash all collapse.
    let duplicate = manifest_v2(
        &pair(),
        &pair_bindings("https://example.org/a", "https://EXAMPLE.org:443/a/"),
        "",
    );
    let refusal = address_refusal(&duplicate);
    assert_eq!(refusal.kind(), SiteAddressRefusalKindV1::DuplicateAddress);
    assert_eq!(collision_locations(&refusal).len(), 2);

    // The origin root overlaps any other prefix on the same origin.
    let root_overlap = manifest_v2(
        &pair(),
        &pair_bindings("https://example.org", "https://example.org/a"),
        "",
    );
    assert_eq!(
        address_refusal(&root_overlap).kind(),
        SiteAddressRefusalKindV1::NestedAddress
    );

    // A deeper ancestor is refused too, and the comparison is segment-wise: `/a-b` is not a child of
    // `/a`, so those two are legal siblings.
    let deep = manifest_v2(
        &pair(),
        &pair_bindings("https://example.org/a", "https://example.org/a/b"),
        "",
    );
    assert_eq!(
        address_refusal(&deep).kind(),
        SiteAddressRefusalKindV1::NestedAddress
    );
    let sibling = manifest_v2(
        &pair(),
        &pair_bindings("https://example.org/a", "https://example.org/a-b"),
        "",
    );
    assert_eq!(accepts(&sibling).claim_count(), 2);

    // Different origins may reuse any path, including a different host, a different non-default port
    // and a different scheme.
    for (first, second) in [
        ("https://example.org/a", "https://other.example/a"),
        ("https://example.org/a", "http://example.org/a"),
        ("https://example.org:8443/a", "https://example.org/a"),
    ] {
        let manifest = manifest_v2(&pair(), &pair_bindings(first, second), "");
        assert_eq!(
            accepts(&manifest).origin_count(),
            2,
            "{first} and {second} must be distinct origins"
        );
    }

    // An alias is validated in the same global index: it cannot shadow another Site's canonical base.
    let alias_collision = manifest_v2(
        &pair(),
        &[
            binding("main", "corporate", "https://example.org/a", &[], None),
            binding(
                "main",
                "services",
                "https://example.net",
                &["https://example.org/a"],
                None,
            ),
        ],
        "",
    );
    assert_eq!(
        address_refusal(&alias_collision).kind(),
        SiteAddressRefusalKindV1::DuplicateAddress
    );

    println!("n135_duplicate=refused");
    println!("n135_nested=refused");
    println!("n135_root_overlap=refused");
    println!("n135_siblings=accepted");
    println!("n135_cross_origin=accepted");
    println!("n135_alias_in_index=refused");
    println!("n135_evidence case=06");
}

// ---------------------------------------------------------------------------
// N135_07 — IDNA host conformance, IP literals, declaration-order independence, determinism,
// the explicit 1.0.0 migration, the locked pins and the non-authority boundary.
// ---------------------------------------------------------------------------

#[test]
fn n135_07_idna_order_migration_and_boundary() {
    // UTS #46 non-transitional host canonicalisation, proven on both accepted spellings.
    let idna = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://BÜCHER.example",
            &["https://faß.de", "https://例え.example"],
            None,
        )],
        "",
    );
    let index = accepts(&idna);
    let canonical = index.bindings()[0].canonical();
    assert_eq!(
        canonical.host(),
        &CanonicalHostV1::Dns("xn--bcher-kva.example".to_owned())
    );
    assert_eq!(canonical.canonical(), "https://xn--bcher-kva.example");
    assert_eq!(
        index.bindings()[0].aliases()[0].host(),
        &CanonicalHostV1::Dns("xn--fa-hia.de".to_owned())
    );
    assert_eq!(
        index.bindings()[0].aliases()[1].host(),
        &CanonicalHostV1::Dns("xn--r8jz45g.example".to_owned())
    );

    // The U-label and its A-label are one authority, so authoring both is a duplicate.
    let idna_duplicate = manifest_v2(
        &pair(),
        &pair_bindings("https://bücher.example", "https://xn--bcher-kva.example"),
        "",
    );
    assert_eq!(
        address_refusal(&idna_duplicate).kind(),
        SiteAddressRefusalKindV1::DuplicateAddress
    );

    // IP literals are canonicalised by `std`: IPv6 compresses and lowercases, IPv4 keeps its form.
    let literal = manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "http://[2001:DB8::1]:8080",
            &["http://192.0.2.10"],
            None,
        )],
        "",
    );
    let index = accepts(&literal);
    assert_eq!(
        index.bindings()[0].canonical().canonical(),
        "http://[2001:db8::1]:8080"
    );
    assert!(index.bindings()[0].canonical().host().is_ip_literal());
    assert_eq!(
        index.bindings()[0].aliases()[0].canonical(),
        "http://192.0.2.10"
    );

    // Declaration order never decides anything: the same set in three authored orders is accepted,
    // and a colliding set is refused with the same kind and the same pair of claims every time.
    let facets = pair();
    let forward = pair_bindings("https://example.org/a", "https://example.org/b");
    let reversed = pair_bindings("https://example.org/b", "https://example.org/a");
    for set in [&forward, &reversed] {
        let manifest = manifest_v2(&facets, set, "");
        assert_eq!(accepts(&manifest).claim_count(), 2);
    }

    let collide_forward = manifest_v2(
        &facets,
        &pair_bindings("https://example.org/a", "https://example.org/a/b"),
        "",
    );
    let collide_reversed = manifest_v2(
        &facets,
        &pair_bindings("https://example.org/a/b", "https://example.org/a"),
        "",
    );
    let first = address_refusal(&collide_forward);
    let second = address_refusal(&collide_reversed);
    assert_eq!(first.kind(), second.kind());
    assert_eq!(
        collision_locations(&first),
        collision_locations(&second),
        "the refused pair must not depend on the authored order"
    );

    // Determinism: two validations of the same bytes are equal, and authority is always absent.
    let manifest = manifest_v2(&facets, &forward, "");
    let once = accepts(&manifest);
    let twice = accepts(&manifest);
    assert_eq!(once, twice);
    assert!(!once.is_publication_authorized());
    assert!(!once.is_public_route_authority());
    assert!(!once.is_http());
    assert!(!once.is_derived_output());
    assert!(!once.is_release());
    assert!(!once.is_deployment());
    assert!(!parse_v2(&manifest).is_publication_authorized());
    println!(
        "n135_authority publication={} public_route_authority={} http={} derived_output={} release={} deployment={}",
        once.is_publication_authorized(),
        once.is_public_route_authority(),
        once.is_http(),
        once.is_derived_output(),
        once.is_release(),
        once.is_deployment()
    );

    // The pinned IDNA roots really are the locked ones, so "pinned" is evidence and not a comment.
    //
    // The checkout's line endings are not part of the evidence: the tracked blob is LF, while a
    // Windows working copy is CRLF, so the content is normalised before it is compared and the
    // assertion is about the locked package and version rather than about a host's terminator.
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock"))
        .expect("the tracked lock file must be readable")
        .replace("\r\n", "\n");
    assert!(
        lock.contains(&format!(
            "name = \"idna\"\nversion = \"{IDNA_CRATE_VERSION_V1}\""
        )),
        "the lock must pin idna {IDNA_CRATE_VERSION_V1}"
    );
    assert!(
        lock.contains(&format!(
            "name = \"idna_adapter\"\nversion = \"{IDNA_ADAPTER_VERSION_V1}\""
        )),
        "the lock must pin idna_adapter {IDNA_ADAPTER_VERSION_V1}"
    );
    // `multiple-versions = "deny"` needs exactly one ICU4X family, so the adapter must not have
    // pulled a second `icu_normalizer` or `icu_properties` beside the pinned 2.4.0 roots.
    assert_eq!(lock.matches("name = \"icu_normalizer\"\n").count(), 1);
    assert_eq!(lock.matches("name = \"icu_properties\"\n").count(), 1);
    assert_eq!(IDNA_CRATE_VERSION_V1, "1.1.0");
    assert_eq!(IDNA_ADAPTER_VERSION_V1, "1.2.2");

    println!("n135_idna_alabel=true");
    println!("n135_idna_deviation=true");
    println!("n135_idna_nonlatin=true");
    println!("n135_ip_literal=true");
    println!("n135_order_independent=true");
    println!("n135_deterministic=true");
    println!("n135_pins_locked=true");
    println!("n135_evidence case=07");
}

// ---------------------------------------------------------------------------
// N135_08 — the explicit 1.0.0 → 2.0.0 address transition: what it preserves and what it refuses.
// ---------------------------------------------------------------------------

/// A 1.0.0 manifest with the given `base` object and `sites` array.
fn manifest_v1(base: &str, sites: &[String]) -> String {
    format!(
        r#"{{ "schemaVersion": "1.0.0", "propertyRegistryVersion": "1.0.0",
             "platformAssetLibraryVersion": "1.0.0", "base": {base},
             "entity": {{ "id": "acme", "label": "Acme", "facets": [
               {{ "id": "main", "label": "Facet", "sites": [{}] }} ] }} }}"#,
        sites.join(", ")
    )
}

#[test]
fn n135_08_explicit_v1_to_v2_address_migration() {
    let one = site("corporate", "en-001", &[page("home", "en-001", "home")]);

    // Accepted: identity and address are preserved exactly, and no entry preference is invented.
    let legacy = manifest_v1(
        r#"{ "canonical": "https://example.org/corporate",
             "aliases": ["https://old.example.org"],
             "landing": { "entity": "acme", "facet": "main", "site": "corporate", "page": "home" } }"#,
        std::slice::from_ref(&one),
    );
    let parsed = parse_manifest_bytes(legacy.as_bytes()).expect("the 1.0.0 shape must parse");
    let migrated =
        migrate_v1_single_site_address_v1(&parsed).expect("a single-Site manifest must migrate");
    assert_eq!(migrated.bindings().len(), 1);
    assert!(migrated.default_site().is_none());

    let index = migrated
        .validate(parsed.entity().id())
        .expect("the migrated address must be accepted");
    let only = &index.bindings()[0];
    assert_eq!(only.owner().facet().as_str(), "main");
    assert_eq!(only.owner().site().as_str(), "corporate");
    assert_eq!(
        only.canonical().canonical(),
        "https://example.org/corporate"
    );
    assert_eq!(only.aliases()[0].canonical(), "https://old.example.org");
    assert_eq!(only.landing().map(|page| page.as_str()), Some("home"));
    assert_eq!(index.entity().as_str(), "acme");

    // A single-Site legacy manifest with no aliases and no landing migrates just as exactly.
    let bare = manifest_v1(
        r#"{ "canonical": "https://example.org" }"#,
        std::slice::from_ref(&one),
    );
    let parsed = parse_manifest_bytes(bare.as_bytes()).expect("the bare shape must parse");
    let index = migrate_v1_single_site_address_v1(&parsed)
        .expect("a bare single Site must migrate")
        .validate(parsed.entity().id())
        .expect("a bare origin must be accepted");
    assert_eq!(
        index.bindings()[0].canonical().canonical(),
        "https://example.org"
    );
    assert!(index.bindings()[0].aliases().is_empty());
    assert!(index.bindings()[0].landing().is_none());

    println!("n135_migration_preserved=true");
    println!("n135_migration_default_absent=true");
    println!("n135_migration_address_accepted=true");
    println!("n135_evidence case=08");
}

#[test]
fn n135_09_migration_refuses_what_it_cannot_preserve() {
    let one = site("corporate", "en-001", &[page("home", "en-001", "home")]);

    // More than one authored Site cannot be addressed by one legacy `base`, and guessing an
    // allocation is exactly what the contract forbids.
    let two_sites = manifest_v1(
        r#"{ "canonical": "https://example.org" }"#,
        &[
            one.clone(),
            site("services", "en-001", &[page("index", "en-001", "services")]),
        ],
    );
    let parsed = parse_manifest_bytes(two_sites.as_bytes()).expect("the shape must parse");
    let refusal = migrate_v1_single_site_address_v1(&parsed).expect_err("two Sites must refuse");
    assert_eq!(
        refusal.kind(),
        SiteAddressMigrationRefusalKindV1::MultiSiteLegacyAddress
    );
    assert_eq!(refusal.location(), "base");

    // A locale-bearing landing has no 2.0.0 representation, and dropping the locale would silently
    // change which representation the entry prefers.
    let localized = manifest_v1(
        r#"{ "canonical": "https://example.org",
             "landing": { "entity": "acme", "facet": "main", "site": "corporate",
                          "page": "home", "locale": "en-001" } }"#,
        std::slice::from_ref(&one),
    );
    let parsed = parse_manifest_bytes(localized.as_bytes()).expect("the shape must parse");
    let refusal =
        migrate_v1_single_site_address_v1(&parsed).expect_err("a localized landing must refuse");
    assert_eq!(
        refusal.kind(),
        SiteAddressMigrationRefusalKindV1::LandingLocaleNotRepresentable
    );
    assert_eq!(refusal.location(), "base.landing.locale");

    // A landing outside the manifest's own Entity, or naming an undeclared Page, is refused too.
    let foreign = manifest_v1(
        r#"{ "canonical": "https://example.org",
             "landing": { "entity": "other", "facet": "main", "site": "corporate", "page": "home" } }"#,
        std::slice::from_ref(&one),
    );
    let parsed = parse_manifest_bytes(foreign.as_bytes()).expect("the shape must parse");
    let refusal =
        migrate_v1_single_site_address_v1(&parsed).expect_err("a foreign Entity must refuse");
    assert_eq!(
        refusal.kind(),
        SiteAddressMigrationRefusalKindV1::LandingForeignEntity
    );

    let absent = manifest_v1(
        r#"{ "canonical": "https://example.org",
             "landing": { "entity": "acme", "facet": "main", "site": "corporate", "page": "absent" } }"#,
        std::slice::from_ref(&one),
    );
    let parsed = parse_manifest_bytes(absent.as_bytes()).expect("the shape must parse");
    let refusal =
        migrate_v1_single_site_address_v1(&parsed).expect_err("an undeclared Page must refuse");
    assert_eq!(
        refusal.kind(),
        SiteAddressMigrationRefusalKindV1::LandingUnresolved
    );
    assert_eq!(refusal.location(), "base.landing.page");

    // The migration is not itself an acceptance: a legacy base that only passed the 1.0.0 shape test
    // is refused by the one address authority after migrating, never normalized into validity.
    let unsafe_legacy = manifest_v1(r#"{ "canonical": "https://exa mple.org" }"#, &[one]);
    let parsed = parse_manifest_bytes(unsafe_legacy.as_bytes()).expect("the shape must parse");
    let migrated = migrate_v1_single_site_address_v1(&parsed).expect("the address set migrates");
    let refusal = migrated
        .validate(parsed.entity().id())
        .expect_err("an unsafe legacy base must be refused by the authority");
    assert_eq!(refusal.kind(), SiteAddressRefusalKindV1::UnsafeCharacter);
    assert!(
        refusal
            .location()
            .contains("siteBindings[facet=main,site=corporate].canonical"),
        "the refusal must locate the migrated canonical base"
    );

    println!("n135_multi_site=refused");
    println!("n135_landing_locale=refused");
    println!("n135_landing_foreign=refused");
    println!("n135_landing_unresolved=refused");
    println!("n135_legacy_unsafe=refused");
    println!("n135_evidence case=09");
}

// ---------------------------------------------------------------------------
// N135_10 — browser numeric host ambiguity: a validated origin must be one a browser can reach.
// ---------------------------------------------------------------------------

#[test]
fn n135_10_browser_numeric_host_ambiguity() {
    // Every one of these is an IPv4 address to a browser, spelled differently from the address it
    // denotes. Accepting them as separate DNS origins would let two validated origins collapse.
    let refused = [
        "https://127.1",
        "https://1.2.3",
        "https://2130706433",
        "https://0x7f000001",
        "https://0x7f.0.0.1",
        "https://0177.0.0.1",
        "https://1.2.3.04",
        "https://1.2.3.256",
        "https://999.1.1.1",
        "https://1.2.3.4.5",
        "https://example.999",
        "https://123",
        // A bare hexadecimal prefix is the standard's zero, so it ends in a number exactly as the
        // number parser says it does — classification and evaluation share one implementation.
        "https://0x",
        "https://0X",
        "https://example.0x",
        "https://1.0x",
        "https://0x0",
        // Octal-looking spellings: classified numeric by the digit rule, refused by the parser.
        "https://08",
        "https://example.08",
        // Authored non-ASCII that canonicalises into an ambiguous numeric host, proving the check is
        // applied to the normalised IDNA output and not only to the authored spelling.
        "https://１２７.１",
        "https://０x７f.0.0.1",
        "https://０x",
        // Numeric spellings that do not fit in 32 bits. A browser reads these as numeric hosts and then
        // fails them, so the ledger must never let them through as DNS names: recognition is lexical,
        // and the magnitude refusal happens in the parser.
        "https://0x100000000",
        "https://0X100000000",
        "https://example.0x100000000",
        "https://4294967296",
        "https://example.4294967296",
        "https://０x１００００００００",
        // The largest representable single-part value is numeric and canonicalises to a different
        // spelling, which the canonical-text rule already refuses without a special case.
        "https://0xffffffff",
        "https://4294967295",
    ];
    for authored in refused {
        let manifest = manifest_v2(
            &corporate(),
            &[binding("main", "corporate", authored, &[], None)],
            "",
        );
        let refusal = address_refusal(&manifest);
        assert_eq!(
            refusal.kind(),
            SiteAddressRefusalKindV1::NumericHostAmbiguous,
            "{authored} must be refused as ambiguous numeric"
        );
        assert!(
            !refusal.location().contains("example"),
            "the refusal must not echo the authored address"
        );
    }

    // Canonical dotted-decimal IPv4 stays an address literal, bracketed IPv6 stays IPv6, and a
    // genuine non-numeric DNS name stays a name.
    for (authored, expected) in [
        ("https://192.0.2.10", "192.0.2.10"),
        ("https://0.0.0.0", "0.0.0.0"),
        ("https://1.2.3.4", "1.2.3.4"),
        ("https://255.255.255.255", "255.255.255.255"),
    ] {
        let manifest = manifest_v2(
            &corporate(),
            &[binding("main", "corporate", authored, &[], None)],
            "",
        );
        let index = accepts(&manifest);
        let canonical = index.bindings()[0].canonical();
        assert!(
            canonical.host().is_ip_literal(),
            "{authored} must be a literal"
        );
        assert_eq!(canonical.host().text(), expected);
    }
    for authored in [
        "https://example.org",
        "https://1a.example",
        "https://a1b2.example",
        "https://xn--bcher-kva.example",
        "https://1.2.3.4.example",
        // A numeric-looking *leading* label is still a name: only the last label decides.
        "https://0x.example",
        "https://0123.example",
        "http://[2001:db8::1]",
    ] {
        let manifest = manifest_v2(
            &corporate(),
            &[binding("main", "corporate", authored, &[], None)],
            "",
        );
        let index = accepts(&manifest);
        let canonical = index.bindings()[0].canonical();
        assert!(!canonical.host().is_ip_literal() || authored.contains('['));
        assert!(!canonical.canonical().is_empty());
    }

    // The one canonical spelling of an address and the ambiguous spellings of the *same* address
    // never become two origins: the ambiguous one is refused before any index comparison.
    let ambiguous = manifest_v2(
        &pair(),
        &pair_bindings("https://127.0.0.1", "https://127.1"),
        "",
    );
    assert_eq!(
        address_refusal(&ambiguous).kind(),
        SiteAddressRefusalKindV1::NumericHostAmbiguous
    );

    println!("n135_numeric_refused=30");
    println!("n135_numeric_canonical=4");
    println!("n135_nonnumeric_dns=8");
    println!("n135_fullwidth_numeric=refused");
    println!("n135_bare_hex_refused=true");
    println!("n135_evidence case=10");
}

// ---------------------------------------------------------------------------
// N135_11 — one immutable source, and the address, ownership, visibility and route-literal facts
// derived from that same source revision.
// ---------------------------------------------------------------------------

/// One Page carrying one localized representation with an explicit locale-qualified route.
fn localized_page(id: &str, locale: &str, route: &str, candidate: &str) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Page", "representations": [
             {{ "locale": "{locale}", "route": {{ "path": "{route}" }},
                "sourceCandidates": {{ "json": "pages/{candidate}.json" }} }} ] }}"#
    )
}

/// The same Page, declared fully unlisted.
fn unlisted_page(id: &str, locale: &str, route: &str, candidate: &str) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Page", "visibilityDefault": "unlisted", "representations": [
             {{ "locale": "{locale}", "route": {{ "path": "{route}" }},
                "sourceCandidates": {{ "json": "pages/{candidate}.json" }} }} ] }}"#
    )
}

/// Two Sites whose local route strings are identical but whose addresses are disjoint.
fn isolated_facets() -> Vec<String> {
    vec![facet(
        "main",
        &[
            site(
                "corporate",
                "en-001",
                &[localized_page("home", "en-001", "/en-001/home", "home")],
            ),
            site(
                "services",
                "en-001",
                &[localized_page(
                    "home",
                    "en-001",
                    "/en-001/home",
                    "services-home",
                )],
            ),
        ],
    )]
}

#[test]
fn n135_11_one_source_binds_address_visibility_and_route_literals() {
    let facets = isolated_facets();
    let revision_a = manifest_v2(
        &facets,
        &pair_bindings("https://example.org/a", "https://example.org/b"),
        "",
    );
    let source = SiteManifestSourceV2::adopt(revision_a.as_bytes()).expect("adopt revision A");
    let view = source.integrate().expect("integrate revision A");

    // One source: the digest of the adopted bytes, the digest the route literals carry, and the
    // digest the view reports are the same revision identity.
    assert_eq!(view.source_digest(), source.source_digest());
    assert_eq!(
        view.route_literals().manifest_sha256(),
        view.source_digest()
    );
    assert_eq!(view.byte_len(), revision_a.len());
    assert_eq!(view.entity().as_str(), "acme");

    // Address, ownership and visibility all came from this revision's own tree.
    assert_eq!(view.addresses().bindings().len(), 2);
    assert_eq!(view.addresses().claim_count(), 2);
    assert_eq!(view.sites().len(), 2);
    assert_eq!(view.ledger().len(), 2);

    // v2 Site isolation: two Sites carry the *same* local route string on disjoint prefixes, and each
    // literal stays owned by its own Site instead of being merged across them.
    let corporate_site = view
        .site(&owner("main", "corporate"))
        .expect("corporate view");
    let services_site = view
        .site(&owner("main", "services"))
        .expect("services view");
    assert_eq!(corporate_site.canonical().prefix(), "/a");
    assert_eq!(services_site.canonical().prefix(), "/b");
    assert_eq!(corporate_site.page_count(), 1);
    assert_eq!(corporate_site.representation_count(), 1);
    assert_eq!(corporate_site.route_literal_count(), 1);
    assert_eq!(services_site.route_literal_count(), 1);
    assert_eq!(view.route_literals().literals().len(), 2);

    // Same Entity, different revision: the digest differs, so the two views may never be combined.
    let revision_b = manifest_v2(
        &facets,
        &pair_bindings("https://example.net/a", "https://example.net/b"),
        "",
    );
    let source_b = SiteManifestSourceV2::adopt(revision_b.as_bytes()).expect("adopt revision B");
    let view_b = source_b.integrate().expect("integrate revision B");
    assert_eq!(view_b.entity().as_str(), view.entity().as_str());
    assert_ne!(view_b.source_digest(), view.source_digest());
    assert!(view.ensure_same_source(&view.source_digest()).is_ok());
    let mixed = view
        .ensure_same_source(&view_b.source_digest())
        .expect_err("another revision must be refused");
    assert_eq!(mixed.kind(), SiteSnapshotRefusalKindV1::MixedSnapshot);
    assert_eq!(mixed.token(), "mixed-snapshot");
    // Each revision keeps its own address; nothing leaked between them.
    assert_eq!(
        view.addresses().bindings()[0].canonical().origin_key(),
        "https://example.org"
    );
    assert_eq!(
        view_b.addresses().bindings()[0].canonical().origin_key(),
        "https://example.net"
    );

    // Malformed or unsafe claims refuse the whole snapshot: no partial view is produced.
    let unsafe_base = manifest_v2(
        &isolated_facets(),
        &pair_bindings("https://exa mple.org/a", "https://example.org/b"),
        "",
    );
    let source_unsafe = SiteManifestSourceV2::adopt(unsafe_base.as_bytes()).expect("shape parses");
    let refusal = source_unsafe
        .integrate()
        .expect_err("an unsafe claim must refuse");
    assert_eq!(
        refusal.kind(),
        SiteSnapshotRefusalKindV1::Address(SiteAddressRefusalKindV1::UnsafeCharacter)
    );
    assert_eq!(refusal.token(), "unsafe-character");
    assert!(refusal.location().contains("facet=main,site=corporate"));

    // A landing that could never be publicly selected is refused rather than becoming a silent
    // not-found entry.
    let unlisted = vec![facet(
        "main",
        &[
            site(
                "corporate",
                "en-001",
                &[localized_page("home", "en-001", "/en-001/home", "home")],
            ),
            site(
                "services",
                "en-001",
                &[unlisted_page(
                    "home",
                    "en-001",
                    "/en-001/home",
                    "services-home",
                )],
            ),
        ],
    )];
    let bad_landing = manifest_v2(
        &unlisted,
        &[
            binding("main", "corporate", "https://example.org/a", &[], None),
            binding(
                "main",
                "services",
                "https://example.org/b",
                &[],
                Some("home"),
            ),
        ],
        "",
    );
    let source_landing = SiteManifestSourceV2::adopt(bad_landing.as_bytes()).expect("shape parses");
    let refusal = source_landing
        .integrate()
        .expect_err("an unselectable landing must refuse");
    assert_eq!(
        refusal.kind(),
        SiteSnapshotRefusalKindV1::LandingNotEligible
    );
    assert_eq!(refusal.token(), "landing-not-eligible");
    // The same Site and Page identifiers under two different Facets are two different Sites. A
    // sibling Facet's public representation says nothing about this one, so an unlisted landing there
    // must refuse even though the identically named sibling is public.
    let cross_facet_unlisted = vec![
        facet(
            "main",
            &[site(
                "corporate",
                "en-001",
                &[localized_page("home", "en-001", "/en-001/home", "home")],
            )],
        ),
        facet(
            "regional",
            &[site(
                "corporate",
                "en-001",
                &[unlisted_page(
                    "home",
                    "en-001",
                    "/en-001/home",
                    "regional-home",
                )],
            )],
        ),
    ];
    let cross_facet_manifest = manifest_v2(
        &cross_facet_unlisted,
        &[
            binding("main", "corporate", "https://example.org/main", &[], None),
            binding(
                "regional",
                "corporate",
                "https://example.org/regional",
                &[],
                Some("home"),
            ),
        ],
        "",
    );
    let cross_facet_source =
        SiteManifestSourceV2::adopt(cross_facet_manifest.as_bytes()).expect("shape parses");
    let refusal = cross_facet_source
        .integrate()
        .expect_err("a sibling Facet's public Page must not make this landing eligible");
    assert_eq!(
        refusal.kind(),
        SiteSnapshotRefusalKindV1::LandingNotEligible,
        "landing eligibility must use the qualified Facet and Site, not the Site identifier"
    );
    assert!(refusal.location().contains("facet=regional,site=corporate"));

    // With both landings public the manifest is accepted, and the two same-named Sites keep their own
    // independently counted trees and literals instead of sharing one Site identifier's numbers.
    let cross_facet_public = vec![
        facet(
            "main",
            &[site(
                "corporate",
                "en-001",
                &[localized_page("home", "en-001", "/en-001/home", "home")],
            )],
        ),
        facet(
            "regional",
            &[site(
                "corporate",
                "en-001",
                &[
                    localized_page("home", "en-001", "/en-001/home", "regional-home"),
                    localized_page("about", "en-001", "/en-001/about", "regional-about"),
                ],
            )],
        ),
    ];
    let cross_facet_public_manifest = manifest_v2(
        &cross_facet_public,
        &[
            binding("main", "corporate", "https://example.org/main", &[], None),
            binding(
                "regional",
                "corporate",
                "https://example.org/regional",
                &[],
                Some("home"),
            ),
        ],
        "",
    );
    let cross_facet_public_source =
        SiteManifestSourceV2::adopt(cross_facet_public_manifest.as_bytes()).expect("shape parses");
    let cross_facet_view = cross_facet_public_source
        .integrate()
        .expect("two public same-named Sites integrate");
    let main_site = cross_facet_view
        .site(&owner("main", "corporate"))
        .expect("main Facet view");
    let regional_site = cross_facet_view
        .site(&owner("regional", "corporate"))
        .expect("regional Facet view");
    assert_eq!(main_site.page_count(), 1);
    assert_eq!(main_site.route_literal_count(), 1);
    assert_eq!(regional_site.page_count(), 2);
    assert_eq!(regional_site.route_literal_count(), 2);
    assert_ne!(main_site, regional_site);
    assert_eq!(cross_facet_view.sites().len(), 2);
    assert_eq!(cross_facet_view.route_literals().literals().len(), 3);
    assert_eq!(
        main_site.route_literal_count() + regional_site.route_literal_count(),
        3,
        "the two Sites must not both see the merged count"
    );

    // The 1.0.0 path is preserved: the accepted snapshot, policy and route-literal entry points and
    // the explicit migration still produce their facts from v1 bytes.
    let v1 = manifest_v1(
        r#"{ "canonical": "https://example.org" }"#,
        &[site(
            "corporate",
            "en-001",
            &[localized_page("home", "en-001", "/en-001/home", "home")],
        )],
    );
    let v1_snapshot = solo_adapters::parse_manifest_visibility_snapshot_v1(v1.as_bytes())
        .expect("the v1 snapshot still builds");
    let v1_literals = solo_adapters::validate_manifest_unicode_route_literals_v1(&v1_snapshot)
        .expect("the v1 route literals still build");
    assert_eq!(v1_literals.manifest_sha256(), v1_snapshot.manifest_sha256());
    assert_eq!(v1_literals.literals().len(), 1);
    let v1_parsed = parse_manifest_bytes(v1.as_bytes()).expect("the v1 shape still parses");
    let migrated =
        migrate_v1_single_site_address_v1(&v1_parsed).expect("the v1 transition still applies");
    assert!(migrated.validate(v1_parsed.entity().id()).is_ok());

    // Authority is absent, always.
    assert!(!view.is_publication_authorized());
    assert!(!view.is_route_ledger());
    assert!(!view.serves_requests());
    assert!(!view.produces_canonical_url());
    assert!(!view.is_release());
    assert!(!view.is_deployment());

    println!("n135_snapshot_digest_bound=true");
    println!("n135_snapshot_sites_isolated=true");
    println!("n135_snapshot_revisions_distinct=true");
    println!("n135_mixed_snapshot=refused");
    println!("n135_unsafe_claim=refused");
    println!("n135_landing_not_eligible=refused");
    println!("n135_qualified_landing=refused");
    println!("n135_facet_isolated_counts=true");
    println!("n135_v1_evidence_preserved=true");
    println!("n135_evidence case=11");
}

// ---------------------------------------------------------------------------
// R2-01 — one byte bound, applied where the coordinate is authored.
// ---------------------------------------------------------------------------

/// A prefix path of exactly `bytes` bytes: `/` followed by one segment.
///
/// The prefix alphabet is `[a-z0-9-]`, every byte of which stands literally in a request path, so this coordinate's
/// request-target length is its own byte length — the one case where the two measures coincide exactly.
fn prefix_of(bytes: usize) -> String {
    format!("/{}", "a".repeat(bytes - 1))
}

#[test]
fn r2_01_a_base_no_request_can_name_is_refused_where_it_is_authored() {
    let bound = MAX_REQUEST_TARGET_PATH_BYTES_V1;
    // One number, not two: the resolver's transport bound *is* the address authority's bound.
    assert_eq!(MAX_REQUEST_PATH_BYTES_V1, bound);
    assert_eq!(encoded_path_bytes_v1(&prefix_of(bound)), bound);
    assert_eq!(encoded_path_bytes_v1(&prefix_of(bound + 1)), bound + 1);

    let with_prefix = |prefix: &str| {
        manifest_v2(
            &corporate(),
            &[binding(
                "main",
                "corporate",
                &format!("https://example.org{prefix}"),
                &[],
                None,
            )],
            "",
        )
    };

    // One byte below the bound: accepted, and the accepted prefix is the one authored.
    let below = prefix_of(bound - 1);
    let index = accepts(&with_prefix(&below));
    assert_eq!(index.bindings()[0].canonical().prefix(), below);

    // Exactly at the bound: accepted. The resolver refuses a target longer than the bound, so a base the size of the
    // bound is still a coordinate a request can name — which is why the refusal below is at `bound + 1`, not here.
    let at = prefix_of(bound);
    let index = accepts(&with_prefix(&at));
    assert_eq!(index.bindings()[0].canonical().prefix(), at);

    // One byte above it: refused as an authored base, with its own token and a structural location that names no
    // path.
    let above = prefix_of(bound + 1);
    let refusal = address_refusal(&with_prefix(&above));
    assert_eq!(refusal.kind(), SiteAddressRefusalKindV1::BaseUnreachable);
    assert_eq!(refusal.token(), "base-unreachable");
    assert!(
        refusal.location().contains("facet=main,site=corporate"),
        "the location names the binding, not the path: {}",
        refusal.location()
    );
    assert!(refusal.location().ends_with(".canonical"));

    // A migration alias is measured on its own account. The canonical base here is a short sibling prefix, so nothing
    // about it is long; the alias is the unreachable coordinate, and it is refused rather than accepted because its
    // canonical counterpart happens to be short.
    let long_alias = format!("https://example.org{}", prefix_of(bound + 1));
    let refusal = address_refusal(&manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org/main",
            &[long_alias.as_str()],
            None,
        )],
        "",
    ));
    assert_eq!(refusal.kind(), SiteAddressRefusalKindV1::BaseUnreachable);
    assert!(
        refusal.location().ends_with(".aliases[0]"),
        "the refused coordinate is the alias: {}",
        refusal.location()
    );

    // And an alias at the bound is still an address a request can name, so the pair below/at/above holds for the
    // alias direction too.
    let alias_at_bound = format!("https://example.org{}", prefix_of(bound));
    let index = accepts(&manifest_v2(
        &corporate(),
        &[binding(
            "main",
            "corporate",
            "https://example.org/main",
            &[alias_at_bound.as_str()],
            None,
        )],
        "",
    ));
    assert_eq!(index.bindings()[0].aliases().len(), 1);
    assert_eq!(index.bindings()[0].aliases()[0].prefix(), prefix_of(bound));

    println!("r2_01_bound={bound} below=accepted at=accepted above=refused alias=measured");
}
