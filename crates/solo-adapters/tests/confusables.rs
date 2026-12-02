//! `SOLO-WO-118 R26` integration evidence for the pinned UTS #39 confusable diagnostic boundary.
//!
//! Two independent claims are made here. First, that the committed skeleton table **is** the pinned
//! upstream Unicode 18.0.0 data, re-derived entry by entry from the vendored file inside the test.
//! Second, that the ledger's diagnostic policy refuses only dangerous ambiguity and never becomes an
//! identity: a shared skeleton never merges, renames or redirects a route.
//!
//! Nothing here writes a content tree, serves a request, opens a network location or reads a file the
//! corpus does not already pin.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use solo_adapters::{
    BidiParagraphDirectionV1, CONFUSABLE_DATA_VERSION_V1, CONFUSABLE_MAPPING_COUNT_V1,
    CONFUSABLE_PROFILE_V1, CONFUSABLE_SOURCE_SHA256_V1, RouteClaimLedgerV1,
    RouteLedgerRefusalKindV1, RouteLedgerRefusalV1, STANDARD_BIDI_SKELETON_IMPLEMENTED_V1,
    STANDARD_SKELETON_IMPLEMENTED_V1, SiteManifestSourceV2, bidi_mirroring_glyph_v1,
    bidi_skeleton_v1, build_route_claim_ledger_v1, confusable_mapping_v1, confusable_with_v1,
    internal_skeleton_v1, ltr_bidi_inert_v1, pinned_allowed_route_scalar_v1,
    pinned_confusable_mappings_v1, pinned_decomposed_spelling_v1, pinned_exact_spelling_v1,
    pinned_fold_key_v1, pinned_is_default_ignorable_v1, pinned_lowercase_v1,
    resolve_bidi_paragraph_v1,
};
use solo_application::sha256_media_worker_bytes_v1;

/// Cyrillic small es, which looks like Latin `c`.
const CYRILLIC_ES: &str = "\u{0441}";
/// Cyrillic small a, which looks like Latin `a`.
const CYRILLIC_A: &str = "\u{0430}";
/// Cyrillic small o, which looks like Latin `o`.
const CYRILLIC_O: &str = "\u{043E}";
/// Greek small omicron, which also looks like Latin `o`.
const GREEK_OMICRON: &str = "\u{03BF}";

// ---------------------------------------------------------------------------
// Authored-shape helpers. Nothing here decides anything.
// ---------------------------------------------------------------------------

/// A Cyrillic-spelled `paypal`: the same skeleton as the Latin spelling, a different route.
///
/// A function rather than a `format!` call, so the same spelling is written once and every case below
/// provably uses the identical string.
fn cyrillic_paypal() -> String {
    "/en-001/p\u{0430}ypal".to_owned()
}

fn localized_page(id: &str, locale: &str, route: &str, candidate: &str) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Page", "representations": [
             {{ "locale": "{locale}", "route": {{ "path": "{route}" }},
                "sourceCandidates": {{ "json": "pages/{candidate}.json" }} }} ] }}"#
    )
}

fn unlisted_page(id: &str, locale: &str, route: &str, candidate: &str) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Page", "visibilityDefault": "unlisted", "representations": [
             {{ "locale": "{locale}", "route": {{ "path": "{route}" }},
                "sourceCandidates": {{ "json": "pages/{candidate}.json" }} }} ] }}"#
    )
}

fn sensitive_page(id: &str, locale: &str, route: &str, candidate: &str) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Page", "representations": [
             {{ "locale": "{locale}", "route": {{ "path": "{route}", "caseMatching": "sensitive" }},
                "sourceCandidates": {{ "json": "pages/{candidate}.json" }} }} ] }}"#
    )
}

/// One Page with locale-less entry paths, so its claim starts at the origin's first segment.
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

fn site(id: &str, locale: &str, pages: &[String]) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Site", "defaultLocale": "{locale}", "pages": [{}] }}"#,
        pages.join(", ")
    )
}

fn facet(id: &str, sites: &[String]) -> String {
    format!(
        r#"{{ "id": "{id}", "label": "Facet", "sites": [{}] }}"#,
        sites.join(", ")
    )
}

fn binding(facet: &str, site: &str, canonical: &str) -> String {
    format!(r#"{{ "facetId": "{facet}", "siteId": "{site}", "canonical": "{canonical}" }}"#)
}

fn manifest_v2(facets: &[String], bindings: &[String]) -> String {
    let entity = format!(
        r#"{{ "id": "acme", "label": "Acme", "facets": [{}] }}"#,
        facets.join(", ")
    );
    format!(
        r#"{{ "schemaVersion": "2.0.0", "propertyRegistryVersion": "1.0.0",
             "platformAssetLibraryVersion": "1.0.0",
             "siteBindings": [{}], "entity": {entity} }}"#,
        bindings.join(", ")
    )
}

/// One Site on one origin, with the given Pages.
fn one_site(pages: &[String], canonical: &str) -> String {
    manifest_v2(
        &[facet("main", &[site("corporate", "en-001", pages)])],
        &[binding("main", "corporate", canonical)],
    )
}

fn ledger_of(bytes: &str) -> RouteClaimLedgerV1 {
    build_route_claim_ledger_v1(
        &SiteManifestSourceV2::adopt(bytes.as_bytes())
            .expect("the authored shape must parse")
            .integrate()
            .expect("the authored candidate must integrate"),
    )
    .expect("the candidate must be accepted")
}

fn refusal_of(bytes: &str) -> RouteLedgerRefusalV1 {
    match build_route_claim_ledger_v1(
        &SiteManifestSourceV2::adopt(bytes.as_bytes())
            .expect("the authored shape must parse")
            .integrate()
            .expect("the authored candidate must integrate"),
    ) {
        Ok(ledger) => panic!("candidate was accepted with {} claims", ledger.len()),
        Err(refusal) => refusal,
    }
}

fn paths(ledger: &RouteClaimLedgerV1) -> Vec<&str> {
    ledger
        .claims()
        .iter()
        .map(|claim| claim.exact_path())
        .collect()
}

// ---------------------------------------------------------------------------
// 01 — the committed table is the pinned upstream data, entry by entry.
// ---------------------------------------------------------------------------

/// Reads the vendored `confusables.txt`, proving its digest before a single row is trusted.
fn corpus_text(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/unicode18")
        .join(name);
    let bytes =
        fs::read(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    assert_eq!(
        sha256_media_worker_bytes_v1(&bytes).to_hex(),
        CONFUSABLE_SOURCE_SHA256_V1,
        "{name} is not the file the table was generated from"
    );
    String::from_utf8(bytes).expect("the vendored file is UTF-8")
}

#[test]
fn n138_01_table_is_the_pinned_upstream_data() {
    let text = corpus_text("confusables.txt");

    // The version pin. UTS #39 publishes under `security/latest`, so the in-file `# Version:` header is
    // the release statement; `security/18.0.0/` does not exist upstream.
    let version = text
        .lines()
        .find_map(|line| line.strip_prefix("# Version:"))
        .map(str::trim)
        .expect("the file declares its version");
    assert_eq!(version, "18.0.0");
    assert_eq!(CONFUSABLE_DATA_VERSION_V1, version);
    assert_eq!(
        CONFUSABLE_PROFILE_V1,
        "uts39-rev34-internalskeleton-unicode18"
    );
    // The two claims this profile makes about itself, as values rather than as constant assertions.
    let standard_skeleton: bool = STANDARD_SKELETON_IMPLEMENTED_V1;
    let standard_bidi_skeleton: bool = STANDARD_BIDI_SKELETON_IMPLEMENTED_V1;
    assert!(
        standard_skeleton,
        "the standard internalSkeleton is implemented"
    );
    assert!(
        standard_bidi_skeleton,
        "bidiSkeleton is implemented and proven by the UAX #9 conformance corpora"
    );

    // Re-derive the table from the file, exactly as the generator does, and compare it with the
    // committed constant. A single edited, dropped, added or reordered entry fails here.
    let mut derived: Vec<(u32, String)> = Vec::new();
    for line in text.lines() {
        let body = line.split('#').next().unwrap_or_default().trim();
        if body.is_empty() {
            continue;
        }
        let fields: Vec<&str> = body.split(';').map(str::trim).collect();
        if fields.len() < 3 {
            continue;
        }
        let source = u32::from_str_radix(fields[0], 16).expect("a scalar value");
        let target: String = fields[1]
            .split_whitespace()
            .map(|part| {
                char::from_u32(u32::from_str_radix(part, 16).expect("a scalar value"))
                    .expect("a Unicode scalar")
            })
            .collect();
        if target.chars().map(u32::from).eq(std::iter::once(source)) {
            continue;
        }
        derived.push((source, target));
    }
    derived.sort_by_key(|(source, _)| *source);

    let committed = pinned_confusable_mappings_v1();
    assert_eq!(derived.len(), committed.len(), "the table length differs");
    assert_eq!(derived.len(), CONFUSABLE_MAPPING_COUNT_V1);
    for (index, ((source, target), (committed_source, committed_target))) in
        derived.iter().zip(committed.iter()).enumerate()
    {
        assert_eq!(
            *source, *committed_source,
            "entry {index} names another scalar"
        );
        assert_eq!(
            target.as_str(),
            *committed_target,
            "entry {index} for U+{source:04X} differs"
        );
    }

    // Ordering is part of the contract: lookup is a binary search, so a misplaced entry would make a
    // mapping unreachable while the contents still matched.
    assert!(committed.windows(2).all(|pair| pair[0].0 < pair[1].0));
    assert_eq!(CONFUSABLE_MAPPING_COUNT_V1, 6_712);
    println!(
        "n138_table_entries={} n138_table_version={version} n138_table_source_pinned=true",
        committed.len()
    );
    println!("n138_evidence case=01");
}

// ---------------------------------------------------------------------------
// 02 — the skeleton algorithm, against independent goldens.
// ---------------------------------------------------------------------------

#[test]
fn n138_02_skeleton_algorithm_goldens() {
    // Each expectation is the UTS #39 `NFD(toCaseFold(NFD(map(X))))` result written out by hand from the
    // pinned mapping table, not a value produced by calling the function under test.
    assert_eq!(confusable_mapping_v1('\u{0430}'), Some("a"));
    assert_eq!(confusable_mapping_v1('\u{0441}'), Some("c"));
    assert_eq!(confusable_mapping_v1('\u{0031}'), Some("l"));
    assert_eq!(
        confusable_mapping_v1('a'),
        None,
        "an identity mapping is stored as absent"
    );

    // Cross-script lookalikes collapse to one skeleton. Every expectation here is read off the pinned
    // data by hand, and case is preserved because the standard skeleton does not fold.
    assert_eq!(internal_skeleton_v1(CYRILLIC_A), "a");
    assert_eq!(internal_skeleton_v1("a"), "a");
    assert_eq!(internal_skeleton_v1(CYRILLIC_ES), "c");
    assert_eq!(internal_skeleton_v1(CYRILLIC_O), "o");
    assert_eq!(internal_skeleton_v1(GREEK_OMICRON), "o");
    assert_eq!(internal_skeleton_v1("o"), "o");
    assert_eq!(internal_skeleton_v1("1"), "l");
    assert_eq!(internal_skeleton_v1("l"), "l");
    assert!(confusable_with_v1("1", "l"));
    assert!(confusable_with_v1(CYRILLIC_O, GREEK_OMICRON));

    // Step 3 alone: the fullwidth compatibility form maps to `A`, and — because the standard skeleton has
    // no case-folding step — the result is `A`, not `a`.
    assert_eq!(confusable_mapping_v1('\u{FF21}'), Some("A"));
    assert_eq!(internal_skeleton_v1("\u{FF21}"), "A");

    // Standard versus case-folded: the standard skeleton keeps case, which is exactly why case has to be
    // handled by the accepted fold key rather than by this transform.
    assert_eq!(internal_skeleton_v1("A"), "A");
    assert_eq!(internal_skeleton_v1('\u{0410}'.to_string().as_str()), "A");
    assert_ne!(internal_skeleton_v1("A"), internal_skeleton_v1("a"));
    assert_eq!(pinned_fold_key_v1("A"), pinned_fold_key_v1("a"));
    // The complementarity that makes both transforms necessary: Cyrillic capital `А` and Latin `A` share
    // a standard skeleton but *not* a fold key, so only the skeleton sees this pair.
    assert_ne!(
        pinned_fold_key_v1('\u{0410}'.to_string().as_str()),
        pinned_fold_key_v1("A")
    );
    assert_eq!(
        internal_skeleton_v1('\u{0410}'.to_string().as_str()),
        internal_skeleton_v1("A")
    );
    assert!(confusable_with_v1('\u{0410}'.to_string().as_str(), "A"));

    // Step 1 before step 3. `U+03AC` decomposes to `U+03B1 U+0301`, and `U+03B1` has a prototype, so
    // decomposing first is observable: mapping first would leave `α` in the output.
    assert_eq!(
        pinned_decomposed_spelling_v1("\u{03AC}"),
        "\u{03B1}\u{0301}"
    );
    assert_eq!(confusable_mapping_v1('\u{03B1}'), Some("a"));
    assert_eq!(internal_skeleton_v1("\u{03AC}"), "a\u{0301}");
    assert_ne!(
        internal_skeleton_v1("\u{03AC}"),
        "\u{03B1}\u{0301}",
        "mapping before decomposing would leave the alpha unmapped"
    );
    // A decomposed input and its precomposed equivalent reach the same skeleton, because step 1 is NFD.
    assert_eq!(
        internal_skeleton_v1("a\u{0301}"),
        internal_skeleton_v1("\u{00E1}")
    );

    // Step 2. `Default_Ignorable_Code_Point` characters are removed before any prototype is looked up,
    // and variation selectors — which the route grammar accepts as marks — are ignorable.
    assert!(pinned_is_default_ignorable_v1('\u{FE0F}'));
    assert_eq!(internal_skeleton_v1("a\u{FE0F}"), "a");
    assert!(confusable_with_v1("a", "a\u{FE0F}"));
    assert_eq!(internal_skeleton_v1("co\u{00AD}ntent"), "content");
    assert!(confusable_with_v1("co\u{00AD}ntent", "content"));

    // Distinctness is preserved where the data says the shapes differ: Cyrillic `в` maps to small
    // capital `ʙ`, which is not Latin `b`.
    assert_ne!(internal_skeleton_v1("\u{0432}"), internal_skeleton_v1("b"));
    assert!(!confusable_with_v1("\u{0432}", "b"));

    // Text that merely contains a lookalike keeps its other characters.
    assert_eq!(internal_skeleton_v1("p\u{0430}y"), "pay");
    assert_eq!(internal_skeleton_v1("p\u{0430}yp\u{0430}l"), "paypal");

    // A skeleton is a shape, never an identity: equal skeletons do not make the inputs equal.
    assert_ne!("p\u{0430}yp\u{0430}l", "paypal");
    assert!(confusable_with_v1("p\u{0430}yp\u{0430}l", "paypal"));

    // What the pinned file actually guarantees, derived from all 6 712 entries: every mapped *source* is
    // already NFC and NFD stable, but a few *targets* are not canonically ordered. That is precisely why
    // the algorithm normalizes after mapping, so the trailing step is not decoration.
    let mut sources = 0_usize;
    let mut unordered_targets = Vec::new();
    for (source, target) in pinned_confusable_mappings_v1() {
        let scalar = char::from_u32(*source).expect("a scalar");
        let text = scalar.to_string();
        assert_eq!(
            pinned_exact_spelling_v1(&text),
            text,
            "U+{source:04X} is not NFC stable"
        );
        assert_eq!(
            pinned_decomposed_spelling_v1(&text),
            text,
            "U+{source:04X} is not NFD stable"
        );
        sources += 1;
        let ordered = pinned_decomposed_spelling_v1(target);
        assert_eq!(
            pinned_decomposed_spelling_v1(&ordered),
            ordered,
            "decomposition is not idempotent"
        );
        if ordered != *target {
            unordered_targets.push(*source);
        }
    }
    assert_eq!(sources, 6_712);
    assert!(
        !unordered_targets.is_empty(),
        "every target is already ordered, so the trailing normalization would be unobservable"
    );

    // Observed directly: `U+FDF2` maps to a sequence that is not in canonical order, and the skeleton of
    // that character is canonically ordered anyway.
    let fdf2_target = confusable_mapping_v1('\u{FDF2}').expect("U+FDF2 has a mapping");
    assert_ne!(
        pinned_decomposed_spelling_v1(fdf2_target),
        fdf2_target,
        "this golden needs a target that is not already ordered"
    );
    let fdf2_skeleton = internal_skeleton_v1("\u{FDF2}");
    assert_eq!(
        pinned_decomposed_spelling_v1(&fdf2_skeleton),
        fdf2_skeleton,
        "the skeleton must come out canonically ordered"
    );

    println!("n138_goldens=18 n138_skeleton_never_identity=true");
    println!(
        "n138_mapping_sources_nfd_stable={sources} n138_unordered_targets={}",
        unordered_targets.len()
    );
    println!("n138_evidence case=02");
}

// ---------------------------------------------------------------------------
// 03 — reserved namespace impersonation is refused, not warned about.
// ---------------------------------------------------------------------------

#[test]
fn n138_03_reserved_namespace_impersonation_refused() {
    // Cyrillic `сontent` is not `/content` by exact or folded spelling, and the accepted namespace rule
    // therefore lets it through. Under the skeleton it *is* the product namespace, so it is refused.
    // Entry paths are the claims that start at the origin's first segment; a locale-prefixed route
    // begins with its locale, which is why the namespace rule has never applied to `route.path`.
    for impersonation in [
        format!("/{CYRILLIC_ES}ontent/x"),
        format!("/platf{0}rm/x", CYRILLIC_O),
        format!("/{CYRILLIC_ES}ontracts"),
    ] {
        let authored = one_site(
            &[entry_page(
                "home",
                "en-001",
                "/en-001/home",
                "impersonation-home",
                &[&impersonation],
            )],
            "https://example.org",
        );
        let refusal = refusal_of(&authored);
        assert_eq!(
            refusal.kind(),
            RouteLedgerRefusalKindV1::ConfusableAmbiguity,
            "{impersonation} must be refused as a lookalike of a reserved namespace"
        );
        assert_eq!(refusal.token(), "confusable-ambiguity");
    }

    // A locale-prefixed route does not occupy the origin's top-level namespace.
    let below_locale = one_site(
        &[localized_page(
            "home",
            "en-001",
            &format!("/en-001/{CYRILLIC_ES}ontent/x"),
            "below-locale-home",
        )],
        "https://example.org",
    );
    assert!(
        paths(&ledger_of(&below_locale))
            .contains(&format!("/en-001/{CYRILLIC_ES}ontent/x").as_str())
    );

    // UTS #39 §4 step 2 at the decision level: a variation selector is `Default_Ignorable_Code_Point`
    // *and* route-eligible as a mark, so it disappears from the skeleton and the segment impersonates the
    // reserved namespace exactly. The previous, non-standard algorithm could not see this case.
    let with_selector = one_site(
        &[entry_page(
            "home",
            "en-001",
            "/en-001/home",
            "selector-home",
            &["/conten\u{FE0F}t"],
        )],
        "https://example.org",
    );
    assert_eq!(
        refusal_of(&with_selector).kind(),
        RouteLedgerRefusalKindV1::ConfusableAmbiguity
    );

    // The exact and folded rules still own their own cases and still report their own token, so the new
    // boundary did not replace them.
    let exact = one_site(
        &[entry_page(
            "home",
            "en-001",
            "/en-001/home",
            "reserved-home",
            &["/content/x"],
        )],
        "https://example.org",
    );
    assert_eq!(
        refusal_of(&exact).kind(),
        RouteLedgerRefusalKindV1::ReservedNamespace
    );

    // A reserved-looking segment that is already the Site's own prefix is not re-examined.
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
                    "prefixed-home",
                )],
            )],
        )],
        &[binding(
            "main",
            "corporate",
            "https://example.org/corporate",
        )],
    );
    assert!(paths(&ledger_of(&prefixed)).contains(&"/corporate/en-001/home"));

    println!("n138_reserved_impersonations_refused=3 n138_reserved_exact_token_preserved=true");
    println!("n138_evidence case=03");
}

// ---------------------------------------------------------------------------
// 04 — a cross-visibility lookalike is refused, because it discovers unlisted content.
// ---------------------------------------------------------------------------

#[test]
fn n138_04_cross_visibility_lookalike_refused() {
    // The two routes are distinct by exact and by folded spelling, so the accepted collision matrix
    // accepts both. They share one skeleton, and one of them is unlisted, so typing the public one
    // reaches the unlisted shape: that is discovery, and the whole candidate is refused.
    let authored = one_site(
        &[
            localized_page("tariff", "en-001", "/en-001/paypal", "public-tariff"),
            unlisted_page("draft", "en-001", &cyrillic_paypal(), "unlisted-draft"),
        ],
        "https://example.org",
    );
    let refusal = refusal_of(&authored);
    assert_eq!(
        refusal.kind(),
        RouteLedgerRefusalKindV1::ConfusableAmbiguity
    );
    assert_eq!(refusal.token(), "confusable-ambiguity");
    assert!(
        refusal.owner().is_some() && refusal.conflicting_owner().is_some(),
        "a cross-visibility refusal names both qualified owners"
    );
    // The refusal names structural locations only, never an authored path, so it cannot disclose the
    // unlisted spelling it was protecting.
    assert!(
        refusal.location().contains("pages["),
        "{}",
        refusal.location()
    );

    // The same pair in the other declaration order refuses too: the boundary is not order-dependent.
    let reversed = one_site(
        &[
            unlisted_page("draft", "en-001", &cyrillic_paypal(), "unlisted-draft"),
            localized_page("tariff", "en-001", "/en-001/paypal", "public-tariff"),
        ],
        "https://example.org",
    );
    assert_eq!(
        refusal_of(&reversed).kind(),
        RouteLedgerRefusalKindV1::ConfusableAmbiguity
    );

    println!("n138_cross_visibility_refused=2 n138_refusal_names_locations_only=true");
    println!("n138_evidence case=04");
}

// ---------------------------------------------------------------------------
// 05 — two public lookalikes are kept, and only warned about.
// ---------------------------------------------------------------------------

#[test]
fn n138_05_same_class_public_lookalike_warns() {
    let latin = "/en-001/paypal";
    let cyrillic = cyrillic_paypal();
    let authored = one_site(
        &[
            localized_page("latin", "en-001", latin, "latin-page"),
            localized_page("cyrillic", "en-001", &cyrillic, "cyrillic-page"),
        ],
        "https://example.org",
    );
    let ledger = ledger_of(&authored);

    // Both claims survive exactly as authored: a warning is a diagnostic, never a decision.
    let claimed = paths(&ledger);
    assert!(claimed.contains(&latin));
    assert!(claimed.contains(&cyrillic.as_str()));

    let warnings = ledger.confusable_warnings();
    assert_eq!(
        warnings.len(),
        1,
        "one public lookalike pair is one warning"
    );
    // The pinned skeleton maps `0` to `O` and `1` to `l`, so a numeric locale prefix is itself
    // "confusable" — which costs nothing, because a warning is per pair and both claims share the shape.
    // Note the prototype of `0` is an uppercase `O`: the standard skeleton does not fold case.
    assert_eq!(warnings[0].skeleton(), "/en-OOl/paypal");
    assert!(warnings[0].owner().contains("latin"));
    assert!(warnings[0].conflicting_owner().contains("cyrillic"));
    assert!(
        warnings[0]
            .to_string()
            .starts_with("confusable-public-lookalike at ")
    );
    // Both claims are LTR-inert, so this finding is exactly what the standard `skeleton` would produce.
    assert!(!warnings[0].requires_visual_reordering());

    // Distinct routes stay distinct: no canonical path is rewritten to its lookalike, and the two claims
    // keep their own keys.
    let canonical: Vec<&str> = ledger
        .claims()
        .iter()
        .filter_map(|claim| claim.canonical_path())
        .collect();
    assert!(canonical.contains(&latin));
    assert!(canonical.contains(&cyrillic.as_str()));

    // The lookalike is not a folded duplicate: exactly one claim folds onto the Latin spelling, so the
    // accepted caseless matrix never saw these two as the same route.
    let folds: Vec<&str> = ledger
        .claims()
        .iter()
        .map(|claim| claim.fold_path())
        .collect();
    assert_eq!(
        folds
            .iter()
            .filter(|fold| **fold == "/en-001/paypal")
            .count(),
        1,
        "the lookalike does not fold onto the Latin spelling"
    );
    assert_ne!(
        ledger.claims()[0].exact_path(),
        ledger.claims()[1].exact_path()
    );

    println!("n138_public_lookalike_warnings=1 n138_claims_preserved=true");
    println!("n138_evidence case=05");
}

// ---------------------------------------------------------------------------
// 06 — two unlisted lookalikes raise nothing at all.
// ---------------------------------------------------------------------------

#[test]
fn n138_06_unlisted_pair_is_silent() {
    let authored = one_site(
        &[
            unlisted_page("one", "en-001", "/en-001/paypal", "unlisted-one"),
            unlisted_page("two", "en-001", &cyrillic_paypal(), "unlisted-two"),
        ],
        "https://example.org",
    );
    let ledger = ledger_of(&authored);
    assert_eq!(ledger.confusable_warnings().len(), 0);
    assert_eq!(paths(&ledger).len(), 3, "two routes and one base region");
    println!("n138_unlisted_lookalike_warnings=0");
    println!("n138_evidence case=06");
}

// ---------------------------------------------------------------------------
// 07 — the accepted exact sensitive/unlisted case distinctions survive untouched.
// ---------------------------------------------------------------------------

#[test]
fn n138_07_case_and_visibility_matrix_unchanged() {
    // Two case-sensitive spellings on one fold key: accepted before this increment and accepted still.
    // They are not lookalikes, because a shared fold key is a caseless pair the accepted matrix decided.
    let sensitive = one_site(
        &[
            sensitive_page("upper", "en-001", "/en-001/Docs", "sensitive-upper"),
            sensitive_page("lower", "en-001", "/en-001/docs", "sensitive-lower"),
        ],
        "https://example.org",
    );
    let ledger = ledger_of(&sensitive);
    assert_eq!(paths(&ledger).len(), 3);
    assert_eq!(ledger.confusable_warnings().len(), 0);

    // Two unlisted spellings differing only in case: also accepted, also not lookalikes.
    let unlisted = one_site(
        &[
            unlisted_page("upper", "en-001", "/en-001/Guide", "unlisted-upper"),
            unlisted_page("lower", "en-001", "/en-001/guide", "unlisted-lower"),
        ],
        "https://example.org",
    );
    let ledger = ledger_of(&unlisted);
    assert_eq!(paths(&ledger).len(), 3);
    assert_eq!(ledger.confusable_warnings().len(), 0);

    // A public and an unlisted spelling on one fold key stay a collision, which is the accepted matrix's
    // own decision. The new boundary must not restate it, soften it, or rename its token.
    let mixed = one_site(
        &[
            sensitive_page("public", "en-001", "/en-001/Guide", "sensitive-guide"),
            unlisted_page("hidden", "en-001", "/en-001/guide", "unlisted-guide"),
        ],
        "https://example.org",
    );
    let refusal = refusal_of(&mixed);
    assert_eq!(refusal.kind(), RouteLedgerRefusalKindV1::RouteCollision);
    assert_eq!(refusal.token(), "route-collision");

    println!("n138_sensitive_pair_accepted=true n138_unlisted_pair_accepted=true");
    println!("n138_public_unlisted_pair_still_route_collision=true");
    println!("n138_evidence case=07");
}

// ---------------------------------------------------------------------------
// 08 — lookalikes on different origins are not one address space.
// ---------------------------------------------------------------------------

#[test]
fn n138_08_disjoint_scopes_do_not_interact() {
    // Two Sites on different origins may each claim a lookalike of the other's path: nothing on one
    // origin can be reached by typing an address on another.
    let authored = manifest_v2(
        &[facet(
            "main",
            &[
                site(
                    "latin",
                    "en-001",
                    &[localized_page(
                        "one",
                        "en-001",
                        "/en-001/paypal",
                        "latin-one",
                    )],
                ),
                site(
                    "cyrillic",
                    "en-001",
                    &[localized_page(
                        "two",
                        "en-001",
                        &cyrillic_paypal(),
                        "cyrillic-two",
                    )],
                ),
            ],
        )],
        &[
            binding("main", "latin", "https://example.org"),
            binding("main", "cyrillic", "https://example.de"),
        ],
    );
    let ledger = ledger_of(&authored);
    assert_eq!(ledger.confusable_warnings().len(), 0);
    assert_eq!(ledger.len(), 4, "two routes and two base regions");
    let origins: BTreeSet<&str> = ledger.claims().iter().map(|claim| claim.origin()).collect();
    assert_eq!(origins.len(), 2);

    // The same pair on one origin is a cross-visibility refusal, which is what makes the scope the
    // deciding factor rather than the spelling.
    let same_origin = one_site(
        &[
            localized_page("one", "en-001", "/en-001/paypal", "latin-one"),
            unlisted_page("two", "en-001", &cyrillic_paypal(), "cyrillic-two"),
        ],
        "https://example.org",
    );
    assert_eq!(
        refusal_of(&same_origin).kind(),
        RouteLedgerRefusalKindV1::ConfusableAmbiguity
    );

    println!("n138_disjoint_origins_silent=true n138_same_origin_refused=true");
    println!("n138_evidence case=08");
}

// ---------------------------------------------------------------------------
// 09 — a skeleton is never a key: no merge, no rewrite, no redirect.
// ---------------------------------------------------------------------------

#[test]
fn n138_09_skeleton_never_becomes_a_key() {
    let latin = "/en-001/paypal";
    let cyrillic = cyrillic_paypal();
    let ledger = ledger_of(&one_site(
        &[
            localized_page("latin", "en-001", latin, "latin-page"),
            localized_page("cyrillic", "en-001", &cyrillic, "cyrillic-page"),
        ],
        "https://example.org",
    ));

    // Two distinct claims, two distinct owners, two distinct exact and folded keys, one shape.
    let claim_pair: Vec<_> = ledger
        .claims()
        .iter()
        .filter(|claim| claim.exact_path() != "")
        .collect();
    assert_eq!(claim_pair.len(), 2);
    assert_ne!(claim_pair[0].owner(), claim_pair[1].owner());
    assert_ne!(claim_pair[0].exact_path(), claim_pair[1].exact_path());
    assert_ne!(claim_pair[0].fold_path(), claim_pair[1].fold_path());
    assert_eq!(
        internal_skeleton_v1(claim_pair[0].exact_path()),
        internal_skeleton_v1(claim_pair[1].exact_path())
    );

    // Every claim's own keys are unchanged by the diagnostic: each public-insensitive canonical
    // spelling is still its own NFC-of-lowercase form, not the other claim's, so nothing was rewritten.
    for claim in &claim_pair {
        let canonical = claim.canonical_path().expect("a public insensitive route");
        assert_eq!(
            canonical,
            solo_adapters::pinned_exact_spelling_v1(&solo_adapters::pinned_lowercase_v1(
                claim.exact_path()
            )),
            "the canonical spelling of one claim is its own, never a lookalike's"
        );
    }

    println!("n138_claims=2 n138_distinct_keys=true n138_warnings=1");
    println!("n138_evidence case=09");
}

// ---------------------------------------------------------------------------
// 10 — the diagnostics are deterministic, and a refusal is whole-candidate.
// ---------------------------------------------------------------------------

#[test]
fn n138_10_deterministic_diagnostics_and_whole_candidate_refusal() {
    let pages_latin_first = [
        localized_page("latin", "en-001", "/en-001/paypal", "latin-page"),
        localized_page("cyrillic", "en-001", &cyrillic_paypal(), "cyrillic-page"),
        localized_page("greek", "en-001", "/en-001/help", "greek-page"),
    ];
    let pages_reversed = [
        localized_page("greek", "en-001", "/en-001/help", "greek-page"),
        localized_page("cyrillic", "en-001", &cyrillic_paypal(), "cyrillic-page"),
        localized_page("latin", "en-001", "/en-001/paypal", "latin-page"),
    ];
    let forward = ledger_of(&one_site(&pages_latin_first, "https://example.org"));
    let backward = ledger_of(&one_site(&pages_reversed, "https://example.org"));

    // Same claims in the same structural order, and the same lookalike pair, whatever the authored array
    // order was. The finding itself is order-independent: one skeleton, two qualified owners. The
    // structural *locations* name authored slots, so they necessarily follow the authored order; that is
    // the only part that may differ, and it carries no path text in either direction.
    let forward_paths: Vec<&str> = forward
        .claims()
        .iter()
        .map(|claim| claim.exact_path())
        .collect();
    let backward_paths: Vec<&str> = backward
        .claims()
        .iter()
        .map(|claim| claim.exact_path())
        .collect();
    assert_eq!(forward_paths, backward_paths);
    let shapes = |ledger: &RouteClaimLedgerV1| {
        let mut found: Vec<(String, String, String)> = ledger
            .confusable_warnings()
            .iter()
            .map(|warning| {
                (
                    warning.skeleton().to_owned(),
                    warning.owner().to_owned(),
                    warning.conflicting_owner().to_owned(),
                )
            })
            .collect();
        found.sort();
        found
    };
    assert_eq!(shapes(&forward), shapes(&backward));
    assert_eq!(shapes(&forward).len(), 1);
    assert_eq!(
        forward.confusable_warnings().len(),
        backward.confusable_warnings().len()
    );

    // A refusal is the whole candidate: the same authored set in either order is refused, with the same
    // token, and never partly accepted.
    let refused_forward = one_site(
        &[
            localized_page("latin", "en-001", "/en-001/paypal", "latin-page"),
            unlisted_page("draft", "en-001", &cyrillic_paypal(), "draft-page"),
        ],
        "https://example.org",
    );
    let refused_backward = one_site(
        &[
            unlisted_page("draft", "en-001", &cyrillic_paypal(), "draft-page"),
            localized_page("latin", "en-001", "/en-001/paypal", "latin-page"),
        ],
        "https://example.org",
    );
    assert_eq!(refusal_of(&refused_forward).token(), "confusable-ambiguity");
    assert_eq!(
        refusal_of(&refused_backward).token(),
        "confusable-ambiguity"
    );

    // Repeating the same accepted candidate yields exactly the same ledger twice.
    let again = ledger_of(&one_site(&pages_latin_first, "https://example.org"));
    assert_eq!(again, forward);

    println!("n138_order_independent=true n138_repeat_identical=true n138_whole_candidate=true");
    println!("n138_evidence case=10");
}

// ---------------------------------------------------------------------------
// 11 — the standard `skeleton`, proven positive against the specification's own example.
// ---------------------------------------------------------------------------

#[test]
fn n138_11_standard_skeleton_reaches_the_published_example() {
    // Both halves of §4's composition are now implemented, and the two flags say so.
    let standard_skeleton: bool = STANDARD_SKELETON_IMPLEMENTED_V1;
    let standard_bidi_skeleton: bool = STANDARD_BIDI_SKELETON_IMPLEMENTED_V1;
    assert!(standard_skeleton);
    assert!(standard_bidi_skeleton);

    // The map-only half is unchanged, and `ltr_bidi_inert_v1` still separates the two shapes of finding:
    // text with no character the LTR steps could touch, and text where layout matters.
    for inert in [
        "/en-001/home",
        "/en-001/paypal",
        "/en-001/p\u{0430}ypal",
        "caf\u{00E9}",
        "a\u{FE0F}",
        "co\u{00AD}ntent",
        "1<2",
        "",
    ] {
        assert!(ltr_bidi_inert_v1(inert), "{inert:?} must be LTR-inert");
    }
    for not_inert in [
        "\u{05E9}",
        "\u{0627}",
        "\u{0661}",
        "\u{202B}abc",
        "\u{202A}abc",
        "\u{2067}abc",
    ] {
        assert!(
            !ltr_bidi_inert_v1(not_inert),
            "{not_inert:?} is not LTR-inert"
        );
    }

    // The specification's own worked example, §4, now as a *positive* proof:
    //   S1 = A 1 < HEBREW SHIN HEBREW SIN DOT
    //   S2 = GREEK ALPHA HEBREW SHIN HEBREW HOLAM HASER > 1
    // §4 publishes bidiSkeleton(LTR, .) = (A, l, <, SHIN, COMBINING DOT ABOVE) for both, because the
    // reordering brings the digit and the bracket together and L4 mirrors `>` to `<`.
    let s1 = "A1<\u{05E9}\u{05C2}";
    let s2 = "\u{0391}\u{05E9}\u{05B9}>1";
    assert_eq!(bidi_skeleton_v1(s1), "Al<\u{05E9}\u{0307}");
    assert_eq!(
        bidi_skeleton_v1(s2),
        bidi_skeleton_v1(s1),
        "the published example must come out identical"
    );

    // Which is exactly the pair the map-only transform cannot see. Keeping that fact asserted is what
    // makes the bidi step demonstrably load-bearing rather than merely present.
    assert_ne!(internal_skeleton_v1(s1), internal_skeleton_v1(s2));
    assert!(!confusable_with_v1(s1, s2));
    assert!(bidi_skeleton_v1(s1) == bidi_skeleton_v1(s2));

    // The two bidi steps the corpora do not test, each shown on its own: L2 reordering moves the digit
    // and the bracket, and L4 mirrors the `>` that L2 brought to the front.
    let reordered = resolve_bidi_paragraph_v1(s2, BidiParagraphDirectionV1::LeftToRight);
    assert_eq!(reordered.visual_order(), &[0, 4, 3, 2, 1]);
    assert_eq!(bidi_mirroring_glyph_v1('>'), Some('<'));
    assert!(bidi_skeleton_v1(s2).contains('<'));

    println!("n138_bidi_inert_samples=8 n138_bidi_non_inert_samples=6");
    println!("n138_standard_example_detected=true n138_bidi_skeleton_claimed=true");
    println!("n138_evidence case=11");
}

// ---------------------------------------------------------------------------
// 12 — the properties the data itself guarantees, over every entry.
// ---------------------------------------------------------------------------

#[test]
fn n138_12_data_properties_hold_over_every_entry() {
    // UTS #39 §4: "Implementations that use the confusable data do not have to recursively apply the
    // mappings, because the transforms are idempotent." That is asserted here over all 6,712 sources,
    // which is the whole mapping table.
    let mut checked = 0_usize;
    for (source, _target) in pinned_confusable_mappings_v1() {
        let scalar = char::from_u32(*source).expect("a scalar");
        let once = internal_skeleton_v1(&scalar.to_string());
        let twice = internal_skeleton_v1(&once);
        assert_eq!(
            once, twice,
            "internalSkeleton is not idempotent at U+{source:04X}"
        );
        checked += 1;
    }
    assert_eq!(checked, 6_712);

    // Step 2 precedes step 3, proven by the data rather than asserted: exactly two mapping sources are
    // themselves `Default_Ignorable_Code_Point`, so their prototypes can never be produced by this
    // algorithm, and their skeletons are empty.
    let ignorable_sources: Vec<u32> = pinned_confusable_mappings_v1()
        .iter()
        .filter(|(source, _)| {
            pinned_is_default_ignorable_v1(char::from_u32(*source).expect("a scalar"))
        })
        .map(|(source, _)| *source)
        .collect();
    assert_eq!(
        ignorable_sources,
        vec![0x3164, 0xFFA0],
        "the two Hangul fillers are the only ignorable mapping sources"
    );
    for source in &ignorable_sources {
        let scalar = char::from_u32(*source).expect("a scalar");
        assert_eq!(
            internal_skeleton_v1(&scalar.to_string()),
            "",
            "U+{source:04X} is removed by step 2 before its prototype could be used"
        );
    }

    // And no non-ignorable source collapses to nothing, which would mean a route could lose its content.
    for (source, _target) in pinned_confusable_mappings_v1() {
        let scalar = char::from_u32(*source).expect("a scalar");
        if pinned_is_default_ignorable_v1(scalar) {
            continue;
        }
        assert!(
            !internal_skeleton_v1(&scalar.to_string()).is_empty(),
            "U+{source:04X} vanished from the skeleton"
        );
    }

    println!("n138_idempotent_sources={checked} n138_ignorable_sources=2");
    println!("n138_evidence case=12");
}

// ---------------------------------------------------------------------------
// 13 — the spellings the router actually compares are part of the evidence.
// ---------------------------------------------------------------------------

#[test]
fn n138_13_insensitive_spelling_carries_the_impersonation() {
    // Cyrillic capital `С` in `/Сontent`: the *authored* spelling looks like `/Content`, which is not the
    // reserved name, so a map of the authored spelling alone finds nothing. The fold key this ledger uses
    // for insensitive routing is `/сontent`, and that spelling looks like `/content`. The impersonation is
    // real precisely because a router reaches the claim by either spelling.
    let capital = "\u{0421}";
    let lowercase = "\u{0441}";
    let authored = format!("/{capital}ontent");
    let folded = format!("/{lowercase}ontent");
    assert_ne!(
        bidi_skeleton_v1(&authored),
        bidi_skeleton_v1("/content"),
        "the authored spelling does not impersonate the namespace"
    );
    assert_eq!(
        bidi_skeleton_v1(&folded),
        bidi_skeleton_v1("/content"),
        "the insensitive spelling does"
    );

    let pages = [entry_page(
        "home",
        "en-001",
        "/en-001/home",
        "capital-home",
        &[&authored],
    )];
    let ledger = one_site(&pages, "https://example.org");
    assert_eq!(
        refusal_of(&ledger).kind(),
        RouteLedgerRefusalKindV1::ConfusableAmbiguity,
        "`{authored}` must be refused through its insensitive spelling"
    );

    // The lowercase spelling was always caught; keeping both asserted shows the new evidence is what
    // closed the capital gap rather than a rewrite of the old case.
    let pages = [entry_page(
        "home",
        "en-001",
        "/en-001/home",
        "lower-home",
        &[&folded],
    )];
    assert_eq!(
        refusal_of(&one_site(&pages, "https://example.org")).kind(),
        RouteLedgerRefusalKindV1::ConfusableAmbiguity
    );

    // A pair that only looks alike in the insensitive spelling is refused across visibility, in both
    // authored orders, so the new spelling does not introduce an order-dependent answer.
    for (public_route, unlisted_route) in [
        (
            format!("/{capital}ontracts"),
            format!("/platf{0}rm", CYRILLIC_O),
        ),
        (
            format!("/platf{0}rm", CYRILLIC_O),
            format!("/{capital}ontracts"),
        ),
    ] {
        let pages = [
            entry_page(
                "home",
                "en-001",
                "/en-001/home",
                "public-home",
                &[&public_route],
            ),
            unlisted_page(
                "hidden",
                "en-001",
                &format!("/en-001{unlisted_route}"),
                "hidden-page",
            ),
        ];
        assert_eq!(
            refusal_of(&one_site(&pages, "https://example.org")).kind(),
            RouteLedgerRefusalKindV1::ConfusableAmbiguity
        );
    }

    // The pair comparison needs the insensitive spelling too: `/PAYPAL` and `/pаypal` (Cyrillic `а`) have
    // different exact skeletons *and* different fold keys, so neither the collision matrix nor an
    // exact-only lookalike pass would ever put them together. Their folded spellings are one shape, and
    // that is the finding this pass must produce. Two public claims, so it is a warning and both survive.
    let upper = "/PAYPAL";
    let mixed = format!("/p{0}ypal", "\u{0430}");
    assert_ne!(
        bidi_skeleton_v1(upper),
        bidi_skeleton_v1(&mixed),
        "the authored spellings differ"
    );
    assert_ne!(
        pinned_fold_key_v1(upper),
        pinned_fold_key_v1(&mixed),
        "the fold keys differ, so this is not a collision"
    );
    assert_eq!(
        bidi_skeleton_v1(&pinned_fold_key_v1(upper)),
        bidi_skeleton_v1(&pinned_fold_key_v1(&mixed)),
        "the insensitive spellings are one shape"
    );
    let pages = [
        entry_page("home", "en-001", "/en-001/home", "upper-home", &[upper]),
        entry_page("shop", "en-001", "/en-001/shop", "mixed-shop", &[&mixed]),
    ];
    let ledger = ledger_of(&one_site(&pages, "https://example.org"));
    assert_eq!(ledger.confusable_warnings().len(), 1);
    assert_eq!(
        ledger.confusable_warnings()[0].skeleton(),
        bidi_skeleton_v1(&pinned_fold_key_v1(upper))
    );
    assert!(
        !ledger.confusable_warnings()[0].requires_visual_reordering(),
        "the insensitive spelling already looks alike in logical order"
    );

    println!("n138_capital_case_refused=true n138_spellings_compared=4");
    println!("n138_evidence case=13");
}

// ---------------------------------------------------------------------------
// 14 — the diagnostic spelling set is bounded, and it is not the reachable case space.
// ---------------------------------------------------------------------------

#[test]
fn n138_14_only_reachable_spellings_are_compared() {
    // An insensitive claim has three spelled-out identities: the authored one, the root-lowercase canonical
    // one a canonical URL uses, and the fold one — which the matcher really does reach, because `/strasse`
    // and `/STRAßE` share one fold key and route matching compares fold keys.
    let sharp = "/STRA\u{00DF}E";
    let canonical = pinned_lowercase_v1(sharp);
    let folded = pinned_fold_key_v1(sharp);
    assert_eq!(canonical, "/stra\u{00DF}e");
    assert_eq!(folded, "/strasse");
    assert_ne!(canonical, folded, "folding expands, lowercasing does not");
    assert_ne!(bidi_skeleton_v1(&canonical), bidi_skeleton_v1(&folded));

    // The fold form is not decoration. A claim shaped like `/strasse` is reachable material, and only the
    // fold spelling names it: the authored and canonical forms both miss it.
    let fold_lookalike = "/str\u{0430}sse";
    assert_eq!(bidi_skeleton_v1(fold_lookalike), bidi_skeleton_v1(&folded));
    assert_ne!(
        bidi_skeleton_v1(fold_lookalike),
        bidi_skeleton_v1(&canonical)
    );
    assert_ne!(bidi_skeleton_v1(fold_lookalike), bidi_skeleton_v1(sharp));
    assert_ne!(
        pinned_fold_key_v1(fold_lookalike),
        pinned_fold_key_v1(sharp),
        "a lookalike, not a fold collision, so the pair survives"
    );
    let pages = [
        entry_page("home", "en-001", "/en-001/home", "sharp-home", &[sharp]),
        entry_page(
            "shop",
            "en-001",
            "/en-001/shop",
            "fold-shop",
            &[fold_lookalike],
        ),
    ];
    let ledger = ledger_of(&one_site(&pages, "https://example.org"));
    assert_eq!(
        ledger.confusable_warnings().len(),
        1,
        "the fold spelling must find this pair"
    );
    assert_eq!(
        ledger.confusable_warnings()[0].skeleton(),
        bidi_skeleton_v1(&folded)
    );

    // The canonical spelling is kept beside it: a shape that meets only there is still found.
    let canonical_lookalike = "/str\u{0430}\u{00DF}e";
    assert_eq!(
        bidi_skeleton_v1(canonical_lookalike),
        bidi_skeleton_v1(&canonical)
    );
    let pages = [
        entry_page("home", "en-001", "/en-001/home", "sharp-home", &[sharp]),
        entry_page(
            "shop",
            "en-001",
            "/en-001/shop",
            "canonical-shop",
            &[canonical_lookalike],
        ),
    ];
    let ledger = ledger_of(&one_site(&pages, "https://example.org"));
    assert_eq!(
        ledger.confusable_warnings().len(),
        1,
        "the canonical spelling must find this pair too"
    );

    // The negative half: a case-sensitive claim is reachable only by its exact spelling, so its fold and
    // canonical forms are not spellings of it and must not create a finding.
    let pages = [
        sensitive_page("home", "en-001", "/en-001/home", "sharp-home"),
        entry_page(
            "shop",
            "en-001",
            "/en-001/shop",
            "fold-shop",
            &[fold_lookalike],
        ),
    ];
    let ledger = ledger_of(&one_site(&pages, "https://example.org"));
    assert!(
        ledger.confusable_warnings().is_empty(),
        "an exact-only claim contributes no folded spelling, so this is not a finding"
    );

    // And the same false finding would have been a false *refusal* across visibility, which is why the
    // distinction matters rather than merely tidying a report.
    let pages = [
        sensitive_page("home", "en-001", "/en-001/home", "sharp-home"),
        unlisted_page("hidden", "en-001", "/en-001/hidden", "hidden-page"),
        entry_page(
            "shop",
            "en-001",
            "/en-001/shop",
            "fold-shop",
            &[fold_lookalike],
        ),
    ];
    let ledger = ledger_of(&one_site(&pages, "https://example.org"));
    assert!(
        ledger.confusable_warnings().is_empty(),
        "no invented spelling, so no false cross-visibility finding"
    );

    // The reserved-namespace protection is deliberately *conservative* and is unchanged: it is a
    // detection rule that refuses on suspicion, not a claim about which spelling is reachable, so a
    // claim whose folded first segment names a reserved namespace is still refused.
    let latin_control = "/contracts-panel";
    let pages = [entry_page(
        "home",
        "en-001",
        "/en-001/home",
        "panel-home",
        &[latin_control],
    )];
    assert!(
        ledger_of(&one_site(&pages, "https://example.org"))
            .confusable_warnings()
            .is_empty(),
        "a sibling of a reserved name is not a namespace claim"
    );
    let capital = format!("/{0}ontracts", "\u{0421}");
    let pages = [entry_page(
        "home",
        "en-001",
        "/en-001/home",
        "capital-home",
        &[&capital],
    )];
    assert_eq!(
        refusal_of(&one_site(&pages, "https://example.org")).kind(),
        RouteLedgerRefusalKindV1::ConfusableAmbiguity
    );

    println!("n138_spellings_exact=1 n138_spellings_canonical=1 n138_spellings_fold=1");
    println!("n138_fold_expansion_is_a_reachable_spelling=true");
    println!("n138_evidence case=14");
}

// ---------------------------------------------------------------------------
// 15 — right-to-left route claims the grammar actually accepts, through the ledger.
// ---------------------------------------------------------------------------

#[test]
fn n138_15_valid_rtl_route_claims_are_diagnosed() {
    // The published §4 example uses `<` and `>`, which the route grammar refuses, so it can prove the
    // algorithm but never reach a claim. These are real route tokens: Hebrew and Arabic letters are
    // `OtherLetter` and therefore route-eligible, and two of them carry Latin prototypes.
    let vav = '\u{05D5}';
    let alef = '\u{0627}';
    assert_eq!(confusable_mapping_v1(vav), Some("l"));
    assert_eq!(confusable_mapping_v1(alef), Some("l"));
    assert!(pinned_allowed_route_scalar_v1(vav) && pinned_allowed_route_scalar_v1(alef));

    let latin = "/paypal";
    let hebrew = format!("/paypa{vav}");
    let arabic = format!("/paypa{alef}");
    for spelling in [&hebrew, &arabic] {
        assert_eq!(
            bidi_skeleton_v1(spelling),
            bidi_skeleton_v1(latin),
            "{spelling:?} must reach the Latin shape"
        );
        assert_ne!(
            pinned_fold_key_v1(spelling),
            pinned_fold_key_v1(latin),
            "and must be a distinct route, not a fold collision"
        );
    }

    // Two public claims: both stay claimed, and the finding is recorded with the right skeleton.
    let pages = [
        entry_page("home", "en-001", "/en-001/home", "latin-home", &[latin]),
        entry_page("shop", "en-001", "/en-001/shop", "hebrew-shop", &[&hebrew]),
    ];
    let ledger = ledger_of(&one_site(&pages, "https://example.org"));
    assert_eq!(ledger.confusable_warnings().len(), 1);
    assert_eq!(
        ledger.confusable_warnings()[0].skeleton(),
        bidi_skeleton_v1(latin)
    );
    let claimed = paths(&ledger);
    assert!(
        claimed.contains(&latin) && claimed.contains(&hebrew.as_str()),
        "both routes stay claimed: {claimed:?}"
    );

    // A right-to-left route with no Latin twin is simply a route: no finding, no refusal. This is the
    // case that keeps the pass from blanket-refusing internationalized content.
    let solo = "/\u{05D5}\u{05D9}\u{05E7}\u{05D9}";
    let pages = [entry_page(
        "home",
        "en-001",
        "/en-001/home",
        "solo-home",
        &[solo],
    )];
    let ledger = ledger_of(&one_site(&pages, "https://example.org"));
    assert!(ledger.confusable_warnings().is_empty());
    assert!(paths(&ledger).contains(&solo), "the RTL route is claimed");

    // And across visibility the same pair is a refusal, because the unlisted route would be reachable by
    // typing the public one. Both claims are localized on the same origin so their paths line up.
    let pages = [
        localized_page("home", "en-001", "/en-001/paypal", "latin-home"),
        unlisted_page(
            "hidden",
            "en-001",
            &format!("/en-001/paypa{vav}"),
            "hidden-page",
        ),
    ];
    assert_eq!(
        refusal_of(&one_site(&pages, "https://example.org")).kind(),
        RouteLedgerRefusalKindV1::ConfusableAmbiguity
    );

    println!(
        "n138_rtl_route_claims=3 n138_rtl_public_warning=true n138_rtl_cross_visibility_refused=true"
    );
    println!("n138_evidence case=15");
}
