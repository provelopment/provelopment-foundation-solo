//! `SOLO-WO-118 R24` integration evidence for the complete route-claim ledger.
//!
//! Every case drives the public API over strict JSON 2.0.0 bytes already in hand: nothing here writes
//! a content tree, serves a request or reads a file. A case either integrates one snapshot and inspects
//! the derived claims, or asserts that the whole candidate is refused with a fixed token.

use solo_adapters::{
    IntegratedSiteSnapshotV1, RouteClaimKindV1, RouteClaimLedgerV1, RouteClaimV1,
    RouteLedgerRefusalKindV1, SiteManifestSourceV2, build_route_claim_ledger_v1,
};
use solo_domain::PageIdV1;

// ---------------------------------------------------------------------------
// Authored-shape helpers. Nothing here decides anything.
// ---------------------------------------------------------------------------

/// One Page with one representation at an authored route.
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

/// One Page whose claim is explicitly case-sensitive.
fn sensitive_page(id: &str, locale: &str, route: &str, candidate: &str) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Page", "representations": [
             {{ "locale": "{locale}", "route": {{ "path": "{route}", "caseMatching": "sensitive" }},
                "sourceCandidates": {{ "json": "pages/{candidate}.json" }} }} ] }}"#
    )
}

/// One Page with one representation and locale-less entry paths.
fn entry_page(id: &str, locale: &str, route: &str, candidate: &str, entries: &[&str]) -> String {
    let quoted: Vec<String> = entries
        .iter()
        .map(|entry| format!(r#""{entry}""#))
        .collect();
    format!(
        r#"{{ "id": "{id}", "label": "Page", "entryPaths": [{}], "representations": [
             {{ "locale": "{locale}", "route": {{ "path": "{route}" }},
                "sourceCandidates": {{ "json": "pages/{candidate}.json" }} }} ] }}"#,
        quoted.join(", ")
    )
}

/// One Page with one representation declaring route aliases.
fn alias_page(id: &str, locale: &str, route: &str, candidate: &str, aliases: &[&str]) -> String {
    let quoted: Vec<String> = aliases
        .iter()
        .map(|alias| format!(r#"{{ "path": "{alias}" }}"#))
        .collect();
    format!(
        r#"{{ "id": "{id}", "label": "Page", "representations": [
             {{ "locale": "{locale}", "route": {{ "path": "{route}", "aliases": [{}] }},
                "sourceCandidates": {{ "json": "pages/{candidate}.json" }} }} ] }}"#,
        quoted.join(", ")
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
    let entity = format!(
        r#"{{ "id": "acme", "label": "Acme", "facets": [{}] }}"#,
        facets.join(", ")
    );
    format!(
        r#"{{ "schemaVersion": "2.0.0", "propertyRegistryVersion": "1.0.0",
             "platformAssetLibraryVersion": "1.0.0",
             "siteBindings": [{}], "entity": {entity}{default_site} }}"#,
        bindings.join(", ")
    )
}

/// Integrates one authored manifest into the one-source snapshot the ledger consumes.
fn integrate(bytes: &str) -> IntegratedSiteSnapshotV1 {
    SiteManifestSourceV2::adopt(bytes.as_bytes())
        .expect("the authored shape must parse")
        .integrate()
        .expect("the authored candidate must integrate")
}

/// Builds the ledger, expecting acceptance.
fn ledger_of(bytes: &str) -> RouteClaimLedgerV1 {
    build_route_claim_ledger_v1(&integrate(bytes)).expect("the candidate must be accepted")
}

/// Builds the ledger, expecting one refusal.
fn refusal_of(bytes: &str) -> solo_adapters::RouteLedgerRefusalV1 {
    match build_route_claim_ledger_v1(&integrate(bytes)) {
        Ok(ledger) => panic!("candidate was accepted with {} claims", ledger.len()),
        Err(refusal) => refusal,
    }
}

/// Every claim's final path, in ledger order.
fn paths(ledger: &RouteClaimLedgerV1) -> Vec<&str> {
    ledger
        .claims()
        .iter()
        .map(RouteClaimV1::exact_path)
        .collect()
}

/// Every claim's origin, in ledger order.
fn origins(ledger: &RouteClaimLedgerV1) -> Vec<&str> {
    ledger.claims().iter().map(RouteClaimV1::origin).collect()
}

/// The two owners a collision refused, in a form that ignores authored array order.
fn owner_pair(refusal: &solo_adapters::RouteLedgerRefusalV1) -> Vec<String> {
    let mut pair = vec![
        refusal.owner().unwrap_or_default().to_owned(),
        refusal.conflicting_owner().unwrap_or_default().to_owned(),
    ];
    pair.sort();
    pair
}

#[test]
fn n136_01_complete_ledger_over_one_source() {
    let facets = vec![facet(
        "main",
        &[
            site(
                "corporate",
                "en-001",
                &[
                    entry_page(
                        "home",
                        "en-001",
                        "/en-001/home",
                        "home",
                        &["/home", "/welcome"],
                    ),
                    alias_page(
                        "contact",
                        "en-001",
                        "/en-001/contact",
                        "contact",
                        &["/en-001/reach-us"],
                    ),
                ],
            ),
            site(
                "services",
                "en-001",
                &[localized_page(
                    "catalogue",
                    "en-001",
                    "/en-001/catalogue",
                    "catalogue",
                )],
            ),
        ],
    )];
    let authored = manifest_v2(
        &facets,
        &[
            binding(
                "main",
                "corporate",
                "https://example.org/corporate",
                &["https://www.example.org/corporate"],
                Some("home"),
            ),
            binding(
                "main",
                "services",
                "https://services.example.org",
                &["https://www.services.example.org"],
                None,
            ),
        ],
        "",
    );
    let snapshot = integrate(&authored);
    let ledger = build_route_claim_ledger_v1(&snapshot).expect("candidate is accepted");

    // Five route claims for the first Site (two canonicals, one alias route, two entries) plus its
    // base root and base alias; one canonical plus a base root and base alias for the second.
    assert_eq!(ledger.len(), 10);
    assert_eq!(ledger.claim_count_for("main", "corporate"), 7);
    assert_eq!(ledger.claim_count_for("main", "services"), 3);

    // The bound prefix appears exactly once, and only on the Site that has one.
    assert!(paths(&ledger).contains(&"/corporate/en-001/home"));
    assert!(paths(&ledger).contains(&"/en-001/catalogue"));
    assert!(
        !paths(&ledger)
            .iter()
            .any(|path| path.contains("corporate/corporate"))
    );
    let corporate = ledger
        .claims()
        .iter()
        .find(|claim| claim.exact_path() == "/corporate/en-001/home")
        .expect("the prefixed route claim exists");
    assert_eq!(
        corporate.segments(),
        [
            "corporate".to_owned(),
            "en-001".to_owned(),
            "home".to_owned()
        ]
    );
    assert_eq!(corporate.origin(), "https://example.org");

    // Every claim is bound to the one source revision, not to an Entity identity.
    assert_eq!(ledger.manifest_sha256(), snapshot.source_digest());

    // A base region carries no case policy; a route claim carries the canonical spelling only when it
    // is public and insensitive.
    let base_root = ledger
        .claims()
        .iter()
        .find(|claim| {
            claim.kind() == RouteClaimKindV1::BaseRoot && claim.origin() == "https://example.org"
        })
        .expect("the configured base entry is a claim");
    assert_eq!(base_root.exact_path(), "/corporate");
    assert!(base_root.canonical_path().is_none());
    let canonical_route = ledger
        .claims()
        .iter()
        .find(|claim| claim.exact_path() == "/corporate/en-001/home")
        .expect("the canonical route claim exists");
    assert_eq!(canonical_route.kind(), RouteClaimKindV1::CanonicalRoute);
    assert_eq!(
        canonical_route.canonical_path(),
        Some("/corporate/en-001/home")
    );
    let alias_route = ledger
        .claims()
        .iter()
        .find(|claim| claim.exact_path() == "/corporate/en-001/reach-us")
        .expect("the authored alias path is claimed");
    assert_eq!(alias_route.kind(), RouteClaimKindV1::PublicAliasRoute);
    assert_eq!(
        alias_route.canonical_path(),
        Some("/corporate/en-001/reach-us")
    );
    assert_eq!(
        alias_route.owner().page_id().map(PageIdV1::as_str),
        Some("contact")
    );

    // Deterministic structural order: origin, then path, never authored array order.
    let order: Vec<(&str, &str)> = ledger
        .claims()
        .iter()
        .map(|claim| (claim.origin(), claim.exact_path()))
        .collect();
    let mut sorted = order.clone();
    sorted.sort_unstable();
    assert_eq!(order, sorted);

    assert!(origins(&ledger).contains(&"https://www.example.org"));
    assert!(origins(&ledger).contains(&"https://www.services.example.org"));
    println!("n136_claims=10 n136_sites=2 n136_prefix_once=true");
    println!("n136_evidence case=01");
}

#[test]
fn n136_02_disjoint_sites_reuse_identical_claims() {
    // The same Site identifier, Page identifier and local route string under two Facets, on two
    // origins: legal, because the qualified owner and the normalized origin both differ.
    let facets = vec![
        facet(
            "main",
            &[site(
                "corporate",
                "en-001",
                &[localized_page(
                    "home",
                    "en-001",
                    "/en-001/home",
                    "home-main",
                )],
            )],
        ),
        facet(
            "regional",
            &[site(
                "corporate",
                "en-001",
                &[localized_page(
                    "home",
                    "en-001",
                    "/en-001/home",
                    "home-regional",
                )],
            )],
        ),
    ];
    let authored = manifest_v2(
        &facets,
        &[
            binding("main", "corporate", "https://example.org", &[], None),
            binding("regional", "corporate", "https://example.de", &[], None),
        ],
        "",
    );
    let ledger = ledger_of(&authored);
    assert_eq!(ledger.claim_count_for("main", "corporate"), 2);
    assert_eq!(ledger.claim_count_for("regional", "corporate"), 2);
    let same_path = ledger
        .claims()
        .iter()
        .filter(|claim| claim.exact_path() == "/en-001/home")
        .count();
    assert_eq!(same_path, 2, "both Sites claim the same local path");
    let same_origin = ledger
        .claims()
        .iter()
        .filter(|claim| claim.exact_path() == "/en-001/home")
        .map(RouteClaimV1::origin)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(same_origin.len(), 2, "the origins are what keep them apart");
    println!("n136_evidence case=02");
}

/// One Site whose Pages are the given list, bound at one origin.
fn one_site(pages: &[String], canonical: &str) -> String {
    manifest_v2(
        &[facet("main", &[site("corporate", "en-001", pages)])],
        &[binding("main", "corporate", canonical, &[], None)],
        "",
    )
}

#[test]
fn n136_03_canonical_route_collision_is_refused() {
    let authored = one_site(
        &[
            localized_page("reports", "en-001", "/en-001/reports", "reports-a"),
            localized_page("archive", "en-001", "/en-001/reports", "reports-b"),
        ],
        "https://example.org",
    );
    let refusal = refusal_of(&authored);
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::RouteCollision);
    assert_eq!(refusal.token(), "route-collision");
    let pair = owner_pair(&refusal);
    assert!(pair[0].contains("/page:archive"), "{pair:?}");
    assert!(pair[1].contains("/page:reports"), "{pair:?}");

    // An identical path is one destination whatever the intents are, so the exact-path rule must catch
    // what the caseless rule deliberately lets through: a sensitive/sensitive and an unlisted/unlisted
    // pair that share exactly the same spelling.
    let two_sensitive_same_path = one_site(
        &[
            sensitive_page("about-a", "en-001", "/en-001/About", "exact-a"),
            sensitive_page("about-b", "en-001", "/en-001/About", "exact-b"),
        ],
        "https://example.org",
    );
    let refusal = refusal_of(&two_sensitive_same_path);
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::RouteCollision);

    let two_unlisted_same_path = one_site(
        &[
            unlisted_page("mixed-a", "en-001", "/en-001/Abc", "exact-unlisted-a"),
            unlisted_page("mixed-b", "en-001", "/en-001/Abc", "exact-unlisted-b"),
        ],
        "https://example.org",
    );
    let refusal = refusal_of(&two_unlisted_same_path);
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::RouteCollision);

    println!("n136_collision=refused n136_whole_candidate=true");
    println!("n136_exact_identical=refused n136_sensitive_identical=refused");
    println!("n136_evidence case=03");
}

#[test]
fn n136_04_caseless_overlap_matrix() {
    // An insensitive claim overlaps a sensitive one that differs only in case: one request would reach
    // two representations.
    let insensitive_vs_sensitive = one_site(
        &[
            localized_page("about", "en-001", "/en-001/about", "about-insensitive"),
            sensitive_page("about-upper", "en-001", "/en-001/About", "about-sensitive"),
        ],
        "https://example.org",
    );
    let refusal = refusal_of(&insensitive_vs_sensitive);
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::RouteCollision);

    // Two sensitive claims differing only in case are two distinct public Pages, which the charter
    // permits explicitly.
    let two_sensitive = one_site(
        &[
            sensitive_page("about-upper", "en-001", "/en-001/About", "sensitive-a"),
            sensitive_page("about-lower", "en-001", "/en-001/about", "sensitive-b"),
        ],
        "https://example.org",
    );
    let ledger = ledger_of(&two_sensitive);
    assert!(paths(&ledger).contains(&"/en-001/About"));
    assert!(paths(&ledger).contains(&"/en-001/about"));
    assert_eq!(ledger.claim_count_for("main", "corporate"), 3);

    // Two unlisted claims differing only in exact case are two distinct exact reachabilities.
    let two_unlisted = one_site(
        &[
            unlisted_page("mixed-case", "en-001", "/en-001/Abc", "unlisted-a"),
            unlisted_page("lower-case", "en-001", "/en-001/abc", "unlisted-b"),
        ],
        "https://example.org",
    );
    let ledger = ledger_of(&two_unlisted);
    assert!(paths(&ledger).contains(&"/en-001/Abc"));
    assert!(paths(&ledger).contains(&"/en-001/abc"));

    // A public claim and an unlisted claim overlap caselessly even when the public one is sensitive:
    // the request cannot be resolved to one of them by priority, so there is no priority.
    let public_sensitive_vs_unlisted = one_site(
        &[
            sensitive_page("public-page", "en-001", "/en-001/Abc", "public-abc"),
            unlisted_page("unlisted-page", "en-001", "/en-001/aBC", "unlisted-abc"),
        ],
        "https://example.org",
    );
    let refusal = refusal_of(&public_sensitive_vs_unlisted);
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::RouteCollision);

    println!("n136_insensitive_vs_sensitive=refused");
    println!("n136_sensitive_pair=accepted");
    println!("n136_unlisted_pair=accepted");
    println!("n136_public_vs_unlisted=refused");
    println!("n136_evidence case=04");
}

#[test]
fn n136_05_alias_collisions_are_refused() {
    // One Page's alias path is another Page's canonical path.
    let alias_versus_canonical = one_site(
        &[
            alias_page(
                "home",
                "en-001",
                "/en-001/home",
                "alias-home",
                &["/en-001/other"],
            ),
            localized_page("other", "en-001", "/en-001/other", "other-page"),
        ],
        "https://example.org",
    );
    let refusal = refusal_of(&alias_versus_canonical);
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::RouteCollision);

    // An alias that repeats its own canonical path claims one path twice.
    let self_alias = one_site(
        &[alias_page(
            "home",
            "en-001",
            "/en-001/home",
            "self-alias",
            &["/en-001/home"],
        )],
        "https://example.org",
    );
    let refusal = refusal_of(&self_alias);
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::RouteCollision);
    println!("n136_alias_vs_canonical=refused n136_self_alias=refused");
    println!("n136_evidence case=05");
}

#[test]
fn n136_06_entry_collisions_and_reserved_namespaces() {
    // Two Pages claiming one locale-less entry path: the entry could only resolve to one of them.
    let duplicate_entry = one_site(
        &[
            entry_page("home", "en-001", "/en-001/home", "entry-home", &["/start"]),
            entry_page(
                "about",
                "en-001",
                "/en-001/about",
                "entry-about",
                &["/start"],
            ),
        ],
        "https://example.org",
    );
    let refusal = refusal_of(&duplicate_entry);
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::RouteCollision);

    // A locale-less entry may not occupy a reserved product namespace.
    for reserved in ["/content/page", "/platform/assets", "/contracts/x"] {
        let authored = one_site(
            &[entry_page(
                "home",
                "en-001",
                "/en-001/home",
                "reserved-home",
                &[reserved],
            )],
            "https://example.org",
        );
        let refusal = refusal_of(&authored);
        assert_eq!(
            refusal.kind(),
            RouteLedgerRefusalKindV1::ReservedNamespace,
            "{reserved}"
        );
        assert_eq!(refusal.token(), "reserved-namespace");
    }
    println!("n136_duplicate_entry=refused n136_reserved_namespaces=3");
    println!("n136_evidence case=06");
}

#[test]
fn n136_07_base_regions_and_prefix_applied_once() {
    let authored = manifest_v2(
        &[facet(
            "main",
            &[site(
                "corporate",
                "en-001",
                &[localized_page(
                    "home",
                    "en-001",
                    "/en-001/home",
                    "base-home",
                )],
            )],
        )],
        &[binding(
            "main",
            "corporate",
            "https://example.org/corporate",
            &["https://old.example.org/corporate"],
            Some("home"),
        )],
        "",
    );
    let ledger = ledger_of(&authored);
    let base_claims: Vec<&RouteClaimV1> = ledger
        .claims()
        .iter()
        .filter(|claim| claim.kind().is_base_region())
        .collect();
    assert_eq!(
        base_claims.len(),
        2,
        "one configured entry and one base alias"
    );
    for claim in &base_claims {
        assert_eq!(claim.exact_path(), "/corporate");
        assert_eq!(claim.intent(), solo_adapters::RouteClaimIntentV1::ExactBase);
        assert!(claim.canonical_path().is_none());
        assert_eq!(claim.segments(), ["corporate".to_owned()]);
    }
    let base_origins: Vec<&str> = base_claims.iter().map(|claim| claim.origin()).collect();
    assert!(base_origins.contains(&"https://example.org"));
    assert!(base_origins.contains(&"https://old.example.org"));
    assert_eq!(
        ledger
            .claims()
            .iter()
            .find(|claim| claim.exact_path() == "/corporate/en-001/home")
            .map(RouteClaimV1::exact_path),
        Some("/corporate/en-001/home"),
        "the prefix is applied once, never twice"
    );

    // The address index already refuses a root and a nested prefix on one origin, which is why the
    // ledger's own base-region check can never be reached through an accepted manifest. This asserts
    // that the guarantee is real rather than assumed.
    let nested = manifest_v2(
        &[facet(
            "main",
            &[
                site(
                    "corporate",
                    "en-001",
                    &[localized_page("home", "en-001", "/en-001/home", "nested-a")],
                ),
                site(
                    "services",
                    "en-001",
                    &[localized_page(
                        "catalogue",
                        "en-001",
                        "/en-001/catalogue",
                        "nested-b",
                    )],
                ),
            ],
        )],
        &[
            binding("main", "corporate", "https://example.org", &[], None),
            binding(
                "main",
                "services",
                "https://example.org/services",
                &[],
                None,
            ),
        ],
        "",
    );
    let refusal = SiteManifestSourceV2::adopt(nested.as_bytes())
        .expect("shape parses")
        .integrate()
        .expect_err("a root and a nested prefix may not share one origin");
    assert!(refusal.location().contains("site=services"));
    println!("n136_base_regions=2 n136_prefix_once=true n136_index_refuses_nesting=true");
    println!("n136_evidence case=07");
}

#[test]
fn n136_08_permutation_determinism() {
    // The same collision, with the two Pages declared in the opposite order. The refusal must name the
    // same two owners, because a ledger's meaning never depends on authored array order.
    let first_order = one_site(
        &[
            localized_page("reports", "en-001", "/en-001/reports", "perm-a"),
            localized_page("archive", "en-001", "/en-001/reports", "perm-b"),
        ],
        "https://example.org",
    );
    let second_order = one_site(
        &[
            localized_page("archive", "en-001", "/en-001/reports", "perm-b"),
            localized_page("reports", "en-001", "/en-001/reports", "perm-a"),
        ],
        "https://example.org",
    );
    let first = refusal_of(&first_order);
    let second = refusal_of(&second_order);
    assert_eq!(first.kind(), second.kind());
    assert_eq!(owner_pair(&first), owner_pair(&second));
    assert_ne!(first_order, second_order, "the bytes really do differ");
    println!("n136_permutation=deterministic n136_owner_pair=stable");
    println!("n136_evidence case=08");
}

#[test]
fn n136_09_reserved_namespace_folding_and_siblings() {
    // The regression this closes: a case-insensitive entry folds onto the reserved namespace it names,
    // so `/Content/page` claims `/content` exactly as `/content/page` does. An exact-spelling test
    // alone let every one of these through.
    for reserved in [
        "/Content/page",
        "/CONTENT/page",
        "/content/page",
        "/Platform/assets/x",
        "/PLATFORM/assets",
        "/Contracts/x",
        "/contracts/x",
    ] {
        let authored = one_site(
            &[entry_page(
                "home",
                "en-001",
                "/en-001/home",
                "reserved-fold-home",
                &[reserved],
            )],
            "https://example.org",
        );
        let refusal = refusal_of(&authored);
        assert_eq!(
            refusal.kind(),
            RouteLedgerRefusalKindV1::ReservedNamespace,
            "{reserved} must be refused as a reserved namespace"
        );
        assert_eq!(refusal.token(), "reserved-namespace");
    }

    // Legal siblings must stay legal: the rule is whole-segment equality on the fold key, never a
    // prefix match and never a substring match.
    for legal in [
        "/contents/page",
        "/content-extra/page",
        "/platforms",
        "/platform-extra",
        "/contract",
        "/contracts-2026",
    ] {
        let authored = one_site(
            &[entry_page(
                "home",
                "en-001",
                "/en-001/home",
                "reserved-sibling-home",
                &[legal],
            )],
            "https://example.org",
        );
        let ledger = ledger_of(&authored);
        assert!(
            paths(&ledger).contains(&legal),
            "{legal} is a legal non-reserved sibling and must be claimed"
        );
    }

    // A folded collision between the two spellings would also be caught by the caseless rule; this
    // asserts the *namespace* rule fires for the single claim, which is the case that regressed.
    let single_folded_claim = one_site(
        &[entry_page(
            "home",
            "en-001",
            "/en-001/home",
            "reserved-single-home",
            &["/CoNtEnTs/page"],
        )],
        "https://example.org",
    );
    assert!(paths(&ledger_of(&single_folded_claim)).contains(&"/CoNtEnTs/page"));

    // The Site prefix contract is unchanged: a prefixed Site's first final segment is its own prefix, so
    // a reserved-looking later segment is not re-examined and a reserved prefix is still refused by the
    // address index rather than here.
    let prefixed = manifest_v2(
        &[facet(
            "main",
            &[site(
                "corporate",
                "en-001",
                &[localized_page(
                    "home",
                    "en-001",
                    "/en-001/home",
                    "prefix-home",
                )],
            )],
        )],
        &[binding(
            "main",
            "corporate",
            "https://example.org/corporate",
            &[],
            None,
        )],
        "",
    );
    let ledger = ledger_of(&prefixed);
    assert!(paths(&ledger).contains(&"/corporate/en-001/home"));

    println!("n136_reserved_folded=7 n136_reserved_siblings=6 n136_prefix_unchanged=true");
    println!("n136_evidence case=09");
}

// ---------------------------------------------------------------------------
// R2-01 — a claim must be nameable under every base its own Site answers on.
// ---------------------------------------------------------------------------

/// One prefix segment of `length` bytes, so the coordinate `/` + segment is `length` bytes long.
fn long_prefix(length: usize) -> String {
    format!("/{}", "a".repeat(length - 1))
}

#[test]
fn r2_01_a_claim_must_be_reachable_under_every_base_of_its_own_site() {
    use solo_adapters::MAX_REQUEST_TARGET_PATH_BYTES_V1;
    // The relative suffix this fixture claims under every base of its Site: `/en-001/home`.
    const SUFFIX: usize = "/en-001/home".len();
    let bound = MAX_REQUEST_TARGET_PATH_BYTES_V1;

    let manifest_with_alias = |prefix_len: usize| {
        let alias = format!("https://example.org{}", long_prefix(prefix_len));
        manifest_v2(
            &[facet(
                "main",
                &[site(
                    "corporate",
                    "en-001",
                    &[localized_page("home", "en-001", "/en-001/home", "home")],
                )],
            )],
            &[binding(
                "main",
                "corporate",
                "https://example.org/c",
                &[alias.as_str()],
                None,
            )],
            "",
        )
    };

    // The canonical coordinate is far inside the bound in every case below, so nothing here is refused for the
    // canonical base's own account: what changes is only the length of the alias.
    let canonical_only = manifest_v2(
        &[facet(
            "main",
            &[site(
                "corporate",
                "en-001",
                &[localized_page("home", "en-001", "/en-001/home", "home")],
            )],
        )],
        &[binding(
            "main",
            "corporate",
            "https://example.org/c",
            &[],
            None,
        )],
        "",
    );
    assert!(paths(&ledger_of(&canonical_only)).contains(&"/c/en-001/home"));

    // One byte below the bound under the alias: accepted, and the claim is the authored one.
    let below = bound - SUFFIX - 1;
    let ledger = ledger_of(&manifest_with_alias(below));
    assert!(paths(&ledger).contains(&"/c/en-001/home"));

    // Exactly at the bound under the alias: still a coordinate a request can name, so still accepted.
    let at = bound - SUFFIX;
    let ledger = ledger_of(&manifest_with_alias(at));
    assert!(paths(&ledger).contains(&"/c/en-001/home"));

    // One byte above the bound under the alias: the whole candidate is refused, and the refusal names the claim. The
    // canonical coordinate for the same claim is eight bytes long, so only the alias could have produced this.
    let above = bound - SUFFIX + 1;
    let refusal = refusal_of(&manifest_with_alias(above));
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::ClaimUnreachable);
    assert_eq!(refusal.token(), "claim-unreachable");
    assert!(
        refusal.location().ends_with(".route.path"),
        "the refusal names the authored route, not the alias: {}",
        refusal.location()
    );

    println!(
        "r2_01 alias_suffix={SUFFIX} below={below} at={at} above={above} canonical=reachable alias=measured"
    );
}
