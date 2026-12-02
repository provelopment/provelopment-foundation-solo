//! `SOLO-WO-118 R36` — the **schema 2.0.0 governed property bridge**.
//!
//! The MCA clarification recorded in `.documents/architecture.md` settles the design question: archived charter
//! §6.2G.1 already authorizes direct properties on **Entity, Facet, Site, Page and Representation**, so the v2
//! inventory is every such qualified owner — including owners with no local declaration — traversed parent-before-child
//! in authored sibling order, with the graph and the declarations derived from the same validated v2 bytes.
//!
//! **Nothing here is a second grammar.** The authored `properties` objects of the v2 tree are the same
//! `InertPropertiesV1` the 1.0.0 path carries, and they are translated by the **same** `translate_owner` and validated
//! by the **same** registry, envelope, level, inheritance, suppression, exposure, cardinality and provenance rules.
//! This module only decides *which nodes are owners* and *in what order*, which the clarification fixes.
//!
//! **Fail-closed.** An unknown key, an invalid envelope, an unregistered value, a refused level or a cardinality breach
//! anywhere in the one Entity refuses the whole candidate, including declarations on owners the request never selects.
//! Nothing is silently omitted and no inert value is invented.
//!
//! **What it returns is effective, eligible public fact.** Internal resolved provenance stays internal: the caller gets
//! the validated `PublicPropertyProjectionV1` for one owner, and only its `public` values, so a private fallback can
//! never become a projected fact.

use solo_application::{
    PropertyResolutionCandidateV1, PropertyResolutionRequestV1, resolve_declared_properties_v1,
};
use solo_domain::{DeclaredOwnerPropertiesV1, EfsOwnershipGraph, QualifiedOwnerV1};

use crate::manifest_site_snapshot::IntegratedSiteSnapshotV1;
use crate::manifest_visibility_bridge::build_visibility_parts_v1;
use crate::property_resolution::{ManifestPropertyRefusalKind, ManifestPropertyRefusalV1};

/// The bridge profile, as a stable token.
pub const PROPERTY_BRIDGE_PROFILE_V1: &str = "schema-2.0.0-governed-property-bridge-v1";

/// The owner levels the clarification fixes, in parent-before-child order.
pub const PROPERTY_OWNER_LEVELS_V1: [&str; 5] =
    ["entity", "facet", "site", "page", "representation"];

/// The whole v2 property inventory and its declarations, derived from one validated snapshot.
///
/// The owners are **every** qualified owner at the five levels, in parent-before-child authored sibling order, whether
/// or not the node declares anything. The declarations carry only the owners that do declare, which is the accepted
/// shape the resolver expects.
pub struct V2PropertyInventoryV1 {
    owners: Vec<QualifiedOwnerV1>,
    declared: Vec<DeclaredOwnerPropertiesV1>,
    platform_references: Vec<String>,
    graph: EfsOwnershipGraph,
}

impl V2PropertyInventoryV1 {
    /// Every qualified owner of the one Entity, in parent-before-child authored order.
    #[must_use]
    pub fn owners(&self) -> &[QualifiedOwnerV1] {
        &self.owners
    }

    /// The owners that actually declare at least one property.
    #[must_use]
    pub fn declared(&self) -> &[DeclaredOwnerPropertiesV1] {
        &self.declared
    }

    /// The exact Platform identifiers the candidate declares anywhere, in authored order without duplicates.
    ///
    /// This is what the media path must acquire from the approved library. It is collected by the one place that
    /// translates the accepted typed values, so it can never disagree with the declarations it came from.
    #[must_use]
    pub fn platform_references(&self) -> &[String] {
        &self.platform_references
    }

    /// The validated ancestry graph the declarations resolve against.
    #[must_use]
    pub const fn graph(&self) -> &EfsOwnershipGraph {
        &self.graph
    }
}

/// Builds the whole v2 property inventory from one integrated snapshot.
///
/// # Errors
///
/// Returns the accepted property refusal when any authored declaration anywhere in the Entity is unknown, malformed,
/// out of level, outside the registry version, or inconsistent with the validated graph.
pub fn inventory_v1(
    snapshot: &IntegratedSiteSnapshotV1,
) -> Result<V2PropertyInventoryV1, ManifestPropertyRefusalV1> {
    use ManifestPropertyRefusalKind as Kind;

    let manifest = snapshot.candidate();
    if manifest.property_registry_version().as_str() != solo_domain::PROPERTY_REGISTRY_VERSION {
        return Err(ManifestPropertyRefusalV1::new(
            Kind::UnsupportedRegistryVersion,
            None,
            None,
        ));
    }
    let entity = manifest.entity();
    let (graph, _) = build_visibility_parts_v1(
        entity,
        manifest.page_count(),
        manifest.representation_count(),
    )
    .map_err(|_refusal| ManifestPropertyRefusalV1::new(Kind::UnresolvedOwner, None, None))?;

    let mut owners: Vec<QualifiedOwnerV1> = Vec::new();
    let mut declared: Vec<DeclaredOwnerPropertiesV1> = Vec::new();
    let mut platform_references: Vec<String> = Vec::new();

    // Entity first, then each Facet with its own Sites, Pages and Representations, in authored order.
    let entity_owner = QualifiedOwnerV1::entity(entity.id().clone());
    owners.push(entity_owner.clone());
    if let Some(entry) =
        crate::property_resolution::translate_owner(entity_owner, entity.properties())?
    {
        absorb_owner(entry, &mut declared, &mut platform_references);
    }
    for facet in entity.facets() {
        let facet_owner = QualifiedOwnerV1::facet(entity.id().clone(), facet.id().clone());
        owners.push(facet_owner.clone());
        if let Some(entry) =
            crate::property_resolution::translate_owner(facet_owner, facet.properties())?
        {
            absorb_owner(entry, &mut declared, &mut platform_references);
        }
        for site in facet.sites() {
            let site_owner =
                QualifiedOwnerV1::site(entity.id().clone(), facet.id().clone(), site.id().clone());
            owners.push(site_owner.clone());
            if let Some(entry) =
                crate::property_resolution::translate_owner(site_owner, site.properties())?
            {
                absorb_owner(entry, &mut declared, &mut platform_references);
            }
            for page in site.pages() {
                let page_owner = QualifiedOwnerV1::page(
                    entity.id().clone(),
                    facet.id().clone(),
                    site.id().clone(),
                    page.id().clone(),
                );
                owners.push(page_owner.clone());
                if let Some(entry) =
                    crate::property_resolution::translate_owner(page_owner, page.properties())?
                {
                    absorb_owner(entry, &mut declared, &mut platform_references);
                }
                for representation in page.representations() {
                    let Ok(locale) =
                        solo_domain::LocaleKeyV1::from_already_canonical(representation.locale())
                    else {
                        return Err(ManifestPropertyRefusalV1::new(
                            Kind::UnresolvedOwner,
                            None,
                            None,
                        ));
                    };
                    let representation_owner = QualifiedOwnerV1::representation(
                        entity.id().clone(),
                        facet.id().clone(),
                        site.id().clone(),
                        page.id().clone(),
                        locale,
                    );
                    owners.push(representation_owner.clone());
                    if let Some(entry) = crate::property_resolution::translate_owner(
                        representation_owner,
                        representation.properties(),
                    )? {
                        absorb_owner(entry, &mut declared, &mut platform_references);
                    }
                }
            }
        }
    }

    Ok(V2PropertyInventoryV1 {
        owners,
        declared,
        platform_references,
        graph,
    })
}

/// Records one translated owner into the inventory, keeping its exact Platform identifiers.
fn absorb_owner(
    entry: crate::property_resolution::TranslatedOwnerV1,
    declared: &mut Vec<DeclaredOwnerPropertiesV1>,
    platform_references: &mut Vec<String>,
) {
    for reference in entry.platform_references() {
        if !platform_references.iter().any(|seen| seen == reference) {
            platform_references.push(reference.clone());
        }
    }
    declared.push(entry.into_declared());
}

/// Resolves the validated effective properties of one qualified owner in this snapshot.
///
/// The membership requirement is the **complete** inventory, so a graph that differs from the authored tree can never
/// be resolved against it, and a declaration on an unrelated owner is still validated before this owner answers.
///
/// # Errors
///
/// Returns the accepted refusal for any declaration anywhere in the Entity, or an `unresolved-owner` refusal when the
/// target is not an owner of this graph.
pub fn resolve_page_properties_v1(
    snapshot: &IntegratedSiteSnapshotV1,
    owner: &QualifiedOwnerV1,
) -> Result<PropertyResolutionCandidateV1, ManifestPropertyRefusalV1> {
    use ManifestPropertyRefusalKind as Kind;

    let inventory = inventory_v1(snapshot)?;
    if !inventory.owners.iter().any(|candidate| candidate == owner) {
        return Err(ManifestPropertyRefusalV1::new(
            Kind::UnresolvedOwner,
            Some(owner.clone()),
            None,
        ));
    }
    resolve_declared_properties_v1(
        PropertyResolutionRequestV1::new(
            &inventory.graph,
            inventory.declared.clone(),
            owner.clone(),
        )
        .with_required_membership(inventory.owners.clone()),
    )
    .map_err(|refusal| {
        ManifestPropertyRefusalV1::new(
            Kind::ResolutionRefused(refusal.kind()),
            Some(owner.clone()),
            None,
        )
    })
}
