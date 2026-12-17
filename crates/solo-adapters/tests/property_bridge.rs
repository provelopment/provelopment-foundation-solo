//! `SOLO-WO-118 R36` — evidence for the **schema 2.0.0 governed property bridge**.
//!
//! Every case drives the bridge through the real registry. Nothing here re-implements a property rule: the fixture's
//! entries use the accepted `text`/`source` entry shapes and the accepted `inherit`/`suppress` modes, so a bridge that
//! invented its own grammar would refuse them outright.

use solo_adapters::{
    IntegratedSiteSnapshotV1, SiteManifestSourceV2, inventory_v1, resolve_page_properties_v1,
};
use solo_domain::{PROPERTY_REGISTRY_VERSION, PropertyKey, QualifiedOwnerV1};

/// Declarations on Entity, Site and Page, plus a suppressing Page, so inheritance, suppression and level rules are all
/// exercised by one validated candidate.
fn manifest() -> String {
    format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"{PROPERTY_REGISTRY_VERSION}\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [\n\
    {{ \"facetId\": \"main\", \"siteId\": \"corporate\", \"canonical\": \"https://example.org\",\n\
      \"landing\": \"home\" }},\n\
    {{ \"facetId\": \"archive\", \"siteId\": \"corporate\", \"canonical\": \"https://archive.example.org\",\n\
      \"landing\": \"home\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",\n\
    \"properties\": {{\n\
      \"graphic.logo\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
        {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/logo.png\" }}, \"exposure\": \"public\" }} ] }},\n\
      \"graphic.background\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
        {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/bg-1.png\" }}, \"exposure\": \"public\" }},\n\
        {{ \"source\": {{ \"namespace\": \"platform\", \"reference\": \"backdrop/grid.png\" }}, \"exposure\": \"public\" }},\n\
        {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/bg-2.png\" }}, \"exposure\": \"public\" }},\n\
        {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/bg-3.png\" }}, \"exposure\": \"public\" }} ] }},\n\
      \"location\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
        {{ \"operation\": \"add\", \"factId\": \"hq\", \"kind\": \"premises\",\n\
           \"fields\": {{ \"countryCode\": \"GB\", \"locality\": \"London\", \"namedPlace\": \"Head office\" }},\n\
           \"exposure\": \"public\" }} ] }} }},\n\
    \"facets\": [ {{ \"id\": \"main\", \"label\": \"Main\", \"sites\": [\n\
      {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
        \"properties\": {{ \"seo.title\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
          {{ \"text\": \"Acme Corporate\", \"exposure\": \"public\" }} ] }},\n\
          \"graphic.favicon\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
            {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/favicon.png\" }},\n\
               \"exposure\": \"internal\" }} ] }} }},\n\
        \"pages\": [\n\
          {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
            \"properties\": {{ \"seo.description\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
              {{ \"text\": \"The site description.\", \"exposure\": \"public\" }} ] }} }},\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"properties\": {{ \"contact.email\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
                {{ \"address\": \"hello@example.org\", \"exposure\": \"public\" }} ] }} }},\n\
              \"sourceCandidates\": {{ \"json\": \"pages/home.en-001.json\" }} }} ] }},\n\
          {{ \"id\": \"notes\", \"label\": \"Notes\",\n\
            \"properties\": {{ \"seo.title\": {{ \"inheritance\": \"suppress\", \"currentContext\": [\n\
              {{ \"text\": \"Notes only\", \"exposure\": \"public\" }} ] }} }},\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/notes\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/notes.en-001.md\" }} }} ] }} ] }} ] }},\n\
    {{ \"id\": \"archive\", \"label\": \"Archive\", \"sites\": [\n\
      {{ \"id\": \"corporate\", \"label\": \"Archive Corporate\", \"defaultLocale\": \"en-001\",\n\
        \"pages\": [\n\
          {{ \"id\": \"home\", \"label\": \"Archive home\", \"entryPaths\": [\"/home\"],\n\
            \"properties\": {{ \"seo.title\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
              {{ \"text\": \"Archive home\", \"exposure\": \"public\" }} ] }} }},\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/archive-home.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n}}"
    )
}

fn snapshot(text: &str) -> IntegratedSiteSnapshotV1 {
    SiteManifestSourceV2::adopt(text.as_bytes())
        .unwrap_or_else(|error| panic!("the fixture must parse: {error}"))
        .integrate()
        .unwrap_or_else(|error| panic!("the fixture must integrate: {error}"))
}

/// The qualified Page owner at one authored index.
fn page_owner(snapshot: &IntegratedSiteSnapshotV1, index: usize) -> QualifiedOwnerV1 {
    let entity = snapshot.candidate().entity();
    let facet = entity.facets()[0].id().clone();
    let site = entity.facets()[0].sites()[0].id().clone();
    let page = entity.facets()[0].sites()[0].pages()[index].id().clone();
    QualifiedOwnerV1::page(entity.id().clone(), facet, site, page)
}

/// The qualified representation owner of one Page.
fn representation_owner(snapshot: &IntegratedSiteSnapshotV1, index: usize) -> QualifiedOwnerV1 {
    let entity = snapshot.candidate().entity();
    let facet = entity.facets()[0].id().clone();
    let site = entity.facets()[0].sites()[0].id().clone();
    let page = entity.facets()[0].sites()[0].pages()[index].id().clone();
    QualifiedOwnerV1::representation(
        entity.id().clone(),
        facet,
        site,
        page,
        solo_domain::LocaleKeyV1::from_already_canonical("en-001").expect("the locale"),
    )
}

/// The ordered public text values of one key, as the catalogue exposes them.
fn texts(public: &solo_domain::PublicPropertyProjectionV1, key: PropertyKey) -> Vec<String> {
    public
        .property(key)
        .map(|record| {
            record
                .values()
                .iter()
                .filter_map(|value| match value {
                    solo_domain::PropertyValueV1::Text(text) => Some(text.as_str().to_owned()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The ordered public graphic references of one key as `(namespace, reference)` pairs.
fn graphics(
    public: &solo_domain::PublicPropertyProjectionV1,
    key: PropertyKey,
) -> Vec<(String, String)> {
    public
        .property(key)
        .map(|record| {
            record
                .values()
                .iter()
                .filter_map(|value| match value {
                    solo_domain::PropertyValueV1::Graphic(reference) => Some((
                        reference.namespace().as_str().to_owned(),
                        reference.reference().to_owned(),
                    )),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The qualified Page owner of the archive Facet, which reuses the `home` Page id.
fn archive_page_owner(snapshot: &IntegratedSiteSnapshotV1) -> QualifiedOwnerV1 {
    let entity = snapshot.candidate().entity();
    let facet = entity.facets()[1].id().clone();
    let site = entity.facets()[1].sites()[0].id().clone();
    let page = entity.facets()[1].sites()[0].pages()[0].id().clone();
    QualifiedOwnerV1::page(entity.id().clone(), facet, site, page)
}

#[test]
fn n149_01_the_inventory_is_every_owner_in_parent_before_child_authored_order() {
    let snapshot = snapshot(&manifest());
    let inventory = inventory_v1(&snapshot).expect("a valid candidate inventories");
    let actual: Vec<String> = inventory
        .owners()
        .iter()
        .map(QualifiedOwnerV1::describe)
        .collect();

    // Exact lineage and order, including undeclared owners and the same Page id under a disjoint Facet and Site.
    let expected = vec![
        "entity:acme",
        "entity:acme/facet:main",
        "entity:acme/facet:main/site:corporate",
        "entity:acme/facet:main/site:corporate/page:home",
        "entity:acme/facet:main/site:corporate/page:home/representation:en-001",
        "entity:acme/facet:main/site:corporate/page:notes",
        "entity:acme/facet:main/site:corporate/page:notes/representation:en-001",
        "entity:acme/facet:archive",
        "entity:acme/facet:archive/site:corporate",
        "entity:acme/facet:archive/site:corporate/page:home",
        "entity:acme/facet:archive/site:corporate/page:home/representation:en-001",
    ];
    assert_eq!(actual, expected);

    let declaring: Vec<String> = inventory
        .declared()
        .iter()
        .map(|entry| entry.owner().describe())
        .collect();
    assert_eq!(
        declaring,
        vec![
            "entity:acme",
            "entity:acme/facet:main/site:corporate",
            "entity:acme/facet:main/site:corporate/page:home",
            "entity:acme/facet:main/site:corporate/page:home/representation:en-001",
            "entity:acme/facet:main/site:corporate/page:notes",
            "entity:acme/facet:archive/site:corporate/page:home",
        ]
    );
    println!(
        "n149_order=exact n149_owners={} n149_evidence case=01",
        actual.len()
    );
}

#[test]
fn n149_02_effective_values_are_exact_typed_and_never_resurrect_internal() {
    let snapshot = snapshot(&manifest());
    let home = resolve_page_properties_v1(&snapshot, &representation_owner(&snapshot, 0))
        .expect("resolves");
    let public = home.public();

    // Only the public title survives; the Site's internal drafting title never projects.
    assert_eq!(texts(public, PropertyKey::SeoTitle), vec!["Acme Corporate"]);
    assert_eq!(
        texts(public, PropertyKey::SeoDescription),
        vec!["The site description."]
    );
    // The internal Platform fallback never resurrects, and the typed namespace is kept.
    assert_eq!(
        graphics(public, PropertyKey::GraphicLogo),
        vec![("entity".to_owned(), "images/logo.png".to_owned())]
    );
    // Every ordered accepted background layer, cardinality applied before filtering, namespaces preserved.
    assert_eq!(
        graphics(public, PropertyKey::GraphicBackground),
        vec![
            ("entity".to_owned(), "images/bg-1.png".to_owned()),
            ("platform".to_owned(), "backdrop/grid.png".to_owned()),
            ("entity".to_owned(), "images/bg-2.png".to_owned()),
            ("entity".to_owned(), "images/bg-3.png".to_owned()),
        ]
    );

    // A key whose only declaration is `internal` projects nothing at all: no value, no fallback, no resurrection.
    assert!(
        graphics(public, PropertyKey::GraphicFavicon).is_empty(),
        "an internal-only key must project nothing"
    );
    assert!(
        graphics(public, PropertyKey::GraphicBanner).is_empty()
            && graphics(public, PropertyKey::GraphicSocialPreview).is_empty(),
        "undeclared keys project nothing"
    );

    // The inherited location fact keeps its identifier and its authored field order.
    let locations = public
        .property(PropertyKey::Location)
        .map(|record| {
            record
                .values()
                .iter()
                .filter_map(|value| match value {
                    solo_domain::PropertyValueV1::Location(fact) => Some((
                        fact.fact_id().as_str().to_owned(),
                        fact.fields().set_field_names(),
                    )),
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert_eq!(locations.len(), 1);
    assert_eq!(locations[0].0, "hq");
    assert_eq!(
        locations[0].1,
        vec!["countryCode", "locality", "namedPlace"]
    );

    // Suppression leaves exactly its own public value and never revives the internal sibling.
    let notes = resolve_page_properties_v1(&snapshot, &page_owner(&snapshot, 1)).expect("resolves");
    assert_eq!(
        texts(notes.public(), PropertyKey::SeoTitle),
        vec!["Notes only"]
    );

    // A repeated Page id in a disjoint Facet/Site resolves to its own declaration.
    let archive =
        resolve_page_properties_v1(&snapshot, &archive_page_owner(&snapshot)).expect("resolves");
    assert_eq!(
        texts(archive.public(), PropertyKey::SeoTitle),
        vec!["Archive home"]
    );

    println!("n149_values=exact n149_namespaces=typed n149_evidence case=02");
}

#[test]
fn n149_03_unknown_invalid_and_misplaced_declarations_refuse_the_whole_candidate() {
    // Every case breaks a declaration on an owner the request never selects, so the refusal proves the whole candidate
    // is validated before any owner answers.
    let unknown = "PROPERTY_UNKNOWN_KEY";
    let declaration = "PROPERTY_DECLARATION_REFUSED";
    for (label, needle, replacement, expected) in [
        ("unknown-key", "\"seo.title\"", "\"seo.headline\"", unknown),
        (
            "entity-level-seo",
            "\"graphic.logo\"",
            "\"seo.description\"",
            declaration,
        ),
        (
            "invalid-inheritance",
            "\"suppress\"",
            "\"replace\"",
            declaration,
        ),
        (
            "invalid-exposure",
            "\"text\": \"Notes only\", \"exposure\": \"public\"",
            "\"text\": \"Notes only\", \"exposure\": \"private\"",
            declaration,
        ),
        (
            "wrong-entry-shape",
            "\"text\": \"The site description.\", \"exposure\": \"public\"",
            "\"value\": \"The site description.\", \"exposure\": \"public\"",
            declaration,
        ),
        (
            "unknown-location-field",
            "\"locality\": \"London\"",
            "\"city\": \"London\"",
            declaration,
        ),
    ] {
        let broken = manifest().replacen(needle, replacement, 1);
        assert_ne!(broken, manifest(), "{label}: the fixture must change");
        let refused = inventory_v1(&snapshot(&broken))
            .err()
            .unwrap_or_else(|| panic!("{label}: must refuse the candidate"));
        assert_eq!(refused.code(), expected, "{label}");
        println!("n149 {label} -> {} / {}", refused.code(), refused.detail());
    }
    // Cardinality is counted on the effective set **before** public filtering, so two authored entries for a
    // single-value key refuse at resolution even though only one would have projected.
    let doubled = manifest().replacen(
        "\"text\": \"Archive home\", \"exposure\": \"public\"",
        "\"text\": \"Archive home\", \"exposure\": \"public\" }, { \"text\": \"Archive only\", \"exposure\": \"public\"",
        1,
    );
    let snapshot = snapshot(&doubled);
    inventory_v1(&snapshot).expect("the declarations themselves are well formed");
    let refused = resolve_page_properties_v1(&snapshot, &archive_page_owner(&snapshot))
        .expect_err("two effective values for a single-value key must refuse");
    assert_eq!(refused.code(), "PROPERTY_RESOLUTION_REFUSED", "cardinality");
    println!(
        "n149 cardinality-before-filtering -> {} / {}",
        refused.code(),
        refused.detail()
    );

    println!("n149_refusals=exact-kinds n149_evidence case=03");
}
