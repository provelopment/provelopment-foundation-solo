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
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n\
      \"canonical\": \"https://example.org\", \"landing\": \"home\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",\n\
    \"properties\": {{ \"graphic.logo\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
      {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/logo.png\" }}, \"exposure\": \"public\" }} ] }} }},\n\
    \"facets\": [ {{ \"id\": \"main\", \"label\": \"Main\", \"sites\": [\n\
      {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
        \"properties\": {{ \"seo.title\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
          {{ \"text\": \"Acme Corporate\", \"exposure\": \"public\" }} ] }} }},\n\
        \"pages\": [\n\
          {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
            \"properties\": {{ \"seo.description\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
              {{ \"text\": \"The site description.\", \"exposure\": \"public\" }} ] }} }},\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"sourceCandidates\": {{ \"json\": \"pages/home.en-001.json\" }} }} ] }},\n\
          {{ \"id\": \"notes\", \"label\": \"Notes\",\n\
            \"properties\": {{ \"seo.title\": {{ \"inheritance\": \"suppress\", \"currentContext\": [\n\
              {{ \"text\": \"Notes only\", \"exposure\": \"public\" }} ] }} }},\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/notes\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/notes.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n}}"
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

#[test]
fn n149_01_the_inventory_is_every_owner_in_parent_before_child_authored_order() {
    let snapshot = snapshot(&manifest());
    let inventory = inventory_v1(&snapshot).expect("a valid candidate inventories");
    let owners: Vec<String> = inventory
        .owners()
        .iter()
        .map(QualifiedOwnerV1::describe)
        .collect();

    // Entity, Facet, Site, Page home, its representation, Page notes, its representation: five levels, authored order.
    println!("n149 owners={owners:?}");
    assert_eq!(owners.len(), 7, "{owners:?}");
    // Only three of the seven declare anything, and the undeclared owners are still first-class inventory entries.
    assert_eq!(
        inventory.declared().len(),
        4,
        "the Entity, the Site and both Pages declare; the Facet and both representations do not"
    );
    assert!(
        owners.iter().any(|owner| owner.contains("notes")),
        "an undeclared owner must still be inventoried: {owners:?}"
    );
    println!("n149_evidence case=01");
}

#[test]
fn n149_02_inheritance_suppression_and_exposure_are_the_catalogues_own() {
    let snapshot = snapshot(&manifest());

    // The home representation inherits the Site's title and the Page's description, and the Entity's logo.
    let candidate = resolve_page_properties_v1(&snapshot, &representation_owner(&snapshot, 0))
        .expect("resolves");
    let public = candidate.public();
    assert!(
        public
            .property(PropertyKey::SeoTitle)
            .and_then(|record| record.values().first())
            .is_some(),
        "the Site title must be inherited by the representation"
    );
    assert!(
        public
            .property(PropertyKey::SeoDescription)
            .and_then(|record| record.values().first())
            .is_some(),
        "the Page description must be inherited"
    );
    assert!(
        public
            .property(PropertyKey::GraphicLogo)
            .and_then(|record| record.values().first())
            .is_some(),
        "the Entity logo must be inherited downward"
    );

    // The notes Page suppresses the inherited title and contributes only its own public one.
    let notes = resolve_page_properties_v1(&snapshot, &page_owner(&snapshot, 1)).expect("resolves");
    let titles = notes
        .public()
        .property(PropertyKey::SeoTitle)
        .map(|record| record.values().len())
        .unwrap_or(0);
    assert_eq!(titles, 1, "suppression must leave exactly one public title");

    println!("n149_inherited=true n149_suppressed=1 n149_evidence case=02");
}

#[test]
fn n149_03_unknown_invalid_and_misplaced_declarations_refuse_the_whole_candidate() {
    for (label, needle, replacement) in [
        ("unknown-key", "\"seo.title\"", "\"seo.headline\""),
        (
            "entity-level-seo",
            "\"graphic.logo\"",
            "\"seo.description\"",
        ),
        ("invalid-inheritance", "\"suppress\"", "\"replace\""),
        (
            "invalid-exposure",
            "\"text\": \"Notes only\", \"exposure\": \"public\"",
            "\"text\": \"Notes only\", \"exposure\": \"private\"",
        ),
        (
            "wrong-entry-shape",
            "\"text\": \"The site description.\", \"exposure\": \"public\"",
            "\"value\": \"The site description.\", \"exposure\": \"public\"",
        ),
    ] {
        let broken = manifest().replacen(needle, replacement, 1);
        assert_ne!(broken, manifest(), "{label}: the fixture must change");
        let snapshot = snapshot(&broken);
        let refused = inventory_v1(&snapshot)
            .err()
            .unwrap_or_else(|| panic!("{label}: must refuse the candidate"));
        println!("n149 {label} -> {}", refused.code());
    }
    println!("n149_unknown_invalid_misplaced=refused n149_evidence case=03");
}
