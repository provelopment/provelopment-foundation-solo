//! The v2 candidate is the real input of the governed media path.
//!
//! These cases prove the bridge itself: the accepted cascade input built from a validated v2 candidate, the accepted
//! obligation plan taken from exactly that input, parity with the effective public values the Page projection already
//! exposes, and whole-candidate refusal for an invalid authored obligation that no owner selects.

use solo_adapters::{
    IntegratedSiteSnapshotV1, SiteManifestSourceV2, graphic_obligation_plan_v1, inventory_v1,
    resolve_page_properties_v1, v2_graphic_cascade_input_v1,
};
use solo_application::collect_mixed_graphic_obligations_v1;
use solo_domain::{
    ApprovedPlatformAssetV1, ApprovedPlatformGraphicBindingV1, PlatformAssetMediaClassV1,
    PropertyKey, QualifiedOwnerV1,
};

const PROPERTY_REGISTRY_VERSION: &str = "1.0.0";

/// A synthetic approved binding. It declares no asset this fixture uses, which is the accepted shape for a candidate
/// that authors no Platform-sourced graphic: nothing is activated by installing a library.
fn binding() -> ApprovedPlatformGraphicBindingV1 {
    let asset = ApprovedPlatformAssetV1::new(
        "icons/icon-home.svg",
        &"0".repeat(64),
        PlatformAssetMediaClassV1::Svg,
    )
    .expect("a valid approved asset");
    ApprovedPlatformGraphicBindingV1::new(
        "1.0.0",
        "ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7",
        vec![asset],
    )
    .expect("a valid approved binding")
}

/// One v2 candidate: Entity graphics, a Site title and internal favicon, two Pages, and a disjoint Facet reusing an id.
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
        {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/bg-2.png\" }}, \"exposure\": \"public\" }} ] }} }},\n\
    \"facets\": [ {{ \"id\": \"main\", \"label\": \"Main\", \"sites\": [\n\
      {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
        \"properties\": {{ \"seo.title\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
          {{ \"text\": \"Acme Corporate\", \"exposure\": \"public\" }} ] }},\n\
          \"graphic.favicon\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
            {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/favicon.png\" }},\n\
               \"exposure\": \"internal\" }} ] }} }},\n\
        \"pages\": [\n\
          {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }} ] }},\n\
          {{ \"id\": \"notes\", \"label\": \"Notes\",\n\
            \"properties\": {{ \"graphic.banner\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
              {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/banner.png\" }},\n\
                 \"exposure\": \"internal\" }} ] }} }},\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/notes\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/notes.en-001.md\" }} }} ] }} ] }} ] }},\n\
    {{ \"id\": \"archive\", \"label\": \"Archive\", \"sites\": [\n\
      {{ \"id\": \"corporate\", \"label\": \"Archive Corporate\", \"defaultLocale\": \"en-001\",\n\
        \"pages\": [\n\
          {{ \"id\": \"home\", \"label\": \"Archive home\", \"entryPaths\": [\"/home\"],\n\
            \"properties\": {{ \"graphic.social-preview\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
              {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"images/social.png\" }},\n\
                 \"exposure\": \"internal\" }} ] }} }},\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/archive-home.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n}}"
    )
}

/// Builds the integrated snapshot the bridge consumes, without a source read.
fn snapshot(text: &str) -> IntegratedSiteSnapshotV1 {
    SiteManifestSourceV2::adopt(text.as_bytes())
        .unwrap_or_else(|error| panic!("the fixture must parse: {error}"))
        .integrate()
        .unwrap_or_else(|error| panic!("the fixture must integrate: {error}"))
}

#[test]
fn r38_01_the_cascade_input_is_the_validated_v2_candidate_in_parity_mode() {
    let snapshot = snapshot(&manifest());
    let input = v2_graphic_cascade_input_v1(&snapshot, binding())
        .expect("a valid v2 candidate becomes a cascade input");
    let inventory = inventory_v1(&snapshot).expect("the same candidate inventories");

    // The input is the validated candidate and nothing else: same owners, same order, no invented slot selection.
    assert_eq!(
        input.validated().owners(),
        inventory.owners(),
        "the cascade input carries exactly the validated owners"
    );
    assert!(
        input.selections().is_empty(),
        "no authored selection exists"
    );
    assert!(
        !input.is_slot_aware(),
        "an empty baseline with no selection stays in accepted parity mode"
    );
    assert_eq!(
        input.baseline().binding().assets().len(),
        1,
        "the approved binding is the accepted one, not a fabricated table"
    );
    println!(
        "r38_input owners={} selections={} parity=true",
        input.validated().owners().len(),
        input.selections().len()
    );
}

#[test]
fn r38_02_the_plan_is_exactly_the_candidate_obligations_including_hidden_ones() {
    let primary = snapshot(&manifest());
    let input = v2_graphic_cascade_input_v1(&primary, binding()).expect("input");
    let plan = graphic_obligation_plan_v1(&input).expect("the plan builds");

    // Every authored obligation, in authored order, described by role, namespace, reference, declaring owner and
    // exposure. The internal favicon, banner and social preview stay obligations: exposure hides a value from the
    // public projection, never from acquisition and inspection.
    let described: Vec<String> = plan
        .obligations()
        .iter()
        .map(|obligation| {
            format!(
                "{}|{}|{}|{}|{}",
                obligation.role().name(),
                obligation.namespace().as_str(),
                obligation.reference().reference(),
                obligation
                    .declaring_owner()
                    .map_or_else(|| "root".to_owned(), QualifiedOwnerV1::describe),
                if obligation.is_internal() {
                    "internal"
                } else {
                    "public"
                }
            )
        })
        .collect();
    assert_eq!(
        described,
        vec![
            "graphic.logo|entity|images/logo.png|entity:acme|public",
            "graphic.background|entity|images/bg-1.png|entity:acme|public",
            "graphic.background|entity|images/bg-2.png|entity:acme|public",
            "graphic.favicon|entity|images/favicon.png|entity:acme/facet:main/site:corporate|internal",
            "graphic.banner|entity|images/banner.png|entity:acme/facet:main/site:corporate/page:notes|internal",
            "graphic.social-preview|entity|images/social.png|entity:acme/facet:archive/site:corporate/page:home|internal",
        ]
    );
    assert_eq!(plan.entity_count(), 6);
    assert_eq!(plan.platform_count(), 0);

    // The plan is the accepted recomputation, not a carried value, and a different candidate has a different plan.
    assert_eq!(
        plan,
        collect_mixed_graphic_obligations_v1(&input).expect("recomputed")
    );
    let other = v2_graphic_cascade_input_v1(
        &snapshot(&manifest().replacen("images/logo.png", "images/logo-alt.png", 1)),
        binding(),
    )
    .expect("input");
    assert_ne!(
        plan,
        graphic_obligation_plan_v1(&other).expect("other plan")
    );
    println!(
        "r38_plan obligations={} entity={} platform={}",
        plan.len(),
        plan.entity_count(),
        plan.platform_count()
    );
}

#[test]
fn r38_03_every_public_graphic_value_is_a_plan_obligation_and_no_internal_one_leaks() {
    let snapshot = snapshot(&manifest());
    let input = v2_graphic_cascade_input_v1(&snapshot, binding()).expect("input");
    let plan = graphic_obligation_plan_v1(&input).expect("the plan builds");

    let entity = snapshot.candidate().entity();
    let home_owner = QualifiedOwnerV1::representation(
        entity.id().clone(),
        entity.facets()[0].id().clone(),
        entity.facets()[0].sites()[0].id().clone(),
        entity.facets()[0].sites()[0].pages()[0].id().clone(),
        solo_domain::LocaleKeyV1::from_already_canonical("en-001").expect("canonical locale"),
    );
    let resolved = resolve_page_properties_v1(&snapshot, &home_owner).expect("resolves");
    let public = resolved.public();

    // Every ordered public graphic value the Page projection exposes is a plan obligation with the same identity.
    let mut checked = 0usize;
    for role in [
        PropertyKey::GraphicLogo,
        PropertyKey::GraphicFavicon,
        PropertyKey::GraphicBanner,
        PropertyKey::GraphicBackground,
        PropertyKey::GraphicSocialPreview,
    ] {
        let Some(record) = public.property(role) else {
            continue;
        };
        for value in record.values() {
            let solo_domain::PropertyValueV1::Graphic(reference) = value else {
                continue;
            };
            assert!(
                plan.obligations().iter().any(|obligation| {
                    obligation.role() == role
                        && obligation.namespace() == reference.namespace()
                        && obligation.reference().reference() == reference.reference()
                        && !obligation.is_internal()
                }),
                "public value {role:?} {} {} must be a plan obligation",
                reference.namespace().as_str(),
                reference.reference()
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 3, "the logo and both ordered background layers");

    // The internal-only favicon is an obligation but never a public value.
    assert!(
        public
            .property(PropertyKey::GraphicFavicon)
            .is_none_or(|record| record.values().is_empty()),
        "an internal-only key projects no value"
    );
    assert!(
        plan.obligations().iter().any(|obligation| {
            obligation.is_internal() && obligation.reference().reference() == "images/favicon.png"
        }),
        "the hidden favicon is still acquired and inspected"
    );
    println!("r38_parity public_values={checked} internal_kept=true");
}
#[test]
fn r38_04_an_invalid_unselected_obligation_refuses_the_whole_candidate() {
    // The archive Facet's social preview is internal and no representation selects it. Its extension is still authored
    // media, so an unsupported format refuses the candidate before any acquisition exists.
    let broken = manifest().replacen("images/social.png", "images/social.tiff", 1);
    let refused = v2_graphic_cascade_input_v1(&snapshot(&broken), binding())
        .expect_err("an invalid authored obligation anywhere refuses the candidate");
    assert_eq!(refused.code(), "PROPERTY_DECLARATION_REFUSED");
    println!(
        "r38_unselected_invalid -> {} / {}",
        refused.code(),
        refused.detail()
    );

    // A reference that escapes the root is refused the same way, and equally before any media work.
    let escaping = manifest().replacen("images/banner.png", "../escape.png", 1);
    let refused = v2_graphic_cascade_input_v1(&snapshot(&escaping), binding())
        .expect_err("a traversal reference refuses the candidate");
    assert_eq!(refused.code(), "PROPERTY_DECLARATION_REFUSED");
    println!("r38_traversal -> {} / {}", refused.code(), refused.detail());
}
