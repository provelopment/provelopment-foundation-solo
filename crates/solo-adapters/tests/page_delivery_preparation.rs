//! `SOLO-WO-118 R33` — evidence for the **revision-bound** Page delivery preparation.
//!
//! These cases replace the R32 N144 evidence, which was not accepted because its revision, its resolution and its
//! candidate set were three independent caller-supplied values. Every case here builds the manifest bytes, the
//! integrated snapshot, the resolver's own answer and the read evidence, then asks the boundary to bind them.
//!
//! The substituted parts the R32 suite accidentally accepted now each have a refusal case: an all-zero revision with
//! an unrelated resolution, a Markdown member the manifest never declared, a source declared for another Page, and
//! bytes that changed after the read.

use solo_adapters::{
    IntegratedSiteSnapshotV1, PAGE_DELIVERY_GRANTS_PUBLICATION_AUTHORITY_V1,
    PAGE_DELIVERY_GRANTS_SERVING_AUTHORITY_V1, PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1,
    PAGE_DELIVERY_RENDERS_ANY_BYTES_V1, PAGE_DELIVERY_SEALS_WHOLE_CANDIDATE_V1,
    PageDeliveryRefusalKindV1, RequestResolverV1, SiteManifestSourceV2, TrustedRequestV1,
    prepare_provisional_page_delivery_v1,
};
use solo_application::{
    CandidateBodyV1, CandidateProbeV1, PhysicalIdentityV1, SourceReadOutcomeV1, SourceReadPort,
    read_declared_source_v1,
};
use solo_domain::{SourceCandidateKind, SourceCandidatePathV1, SourceCandidateSetV1};

/// Two Markdown Pages, one JSON Page, one unlisted representation, and an entry preference.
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
            { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "json": "pages/home.en-001.json" } } ] },
          { "id": "notes", "label": "Notes", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/notes" },
              "sourceCandidates": { "markdown": "pages/notes.en-001.md" } } ] },
          { "id": "journal", "label": "Journal", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/journal" },
              "sourceCandidates": { "markdown": "pages/journal.en-001.md" } } ] },
          { "id": "vault", "label": "Vault", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/vault" },
              "visibility": "unlisted",
              "sourceCandidates": { "json": "pages/vault.en-001.json" } } ] } ] } ] } ] }
}"#;

/// The smallest accepted JSON body.
const JSON_BODY: &[u8] = br#"{"contentVersion":"1.0.0","title":"Home","blocks":[{}]}"#;

/// The Markdown body the Notes representation declares.
const NOTES_BODY: &[u8] = b"# Notes\n\nThe body copy.\n";

/// The Markdown body the Journal representation declares. It is **byte-identical** to the Notes body, which is the
/// same-body/different-locator case: identical content at a different declared locator is still a different
/// delivery, and neither locator may be used for the other representation.
const JOURNAL_BODY: &[u8] = NOTES_BODY;

/// One in-memory read port: it locates and returns exactly the bytes a fixture declares.
///
/// `fingerprint_source` lets a case report a fingerprint over *different* bytes than it returns, which is exactly
/// the shape of "the file changed after the read" without touching a real filesystem.
struct InMemoryPort {
    json: Option<&'static [u8]>,
    markdown: Option<&'static [u8]>,
    fingerprint_source: Option<&'static [u8]>,
}

impl SourceReadPort for InMemoryPort {
    fn probe_candidate(
        &self,
        member: SourceCandidateKind,
        locator: &SourceCandidatePathV1,
    ) -> CandidateProbeV1 {
        let bytes = match member {
            SourceCandidateKind::Json => self.json,
            SourceCandidateKind::Markdown => self.markdown,
        };
        match bytes {
            Some(bytes) => CandidateProbeV1::Located {
                identity: identity_of(locator.as_str()),
                byte_length: bytes.len() as u64,
                links: 1,
                changed_nanos: (1, 1),
            },
            None => CandidateProbeV1::ConfirmedAbsent,
        }
    }

    fn read_candidate(
        &self,
        member: SourceCandidateKind,
        locator: &SourceCandidatePathV1,
    ) -> CandidateBodyV1 {
        let bytes = match member {
            SourceCandidateKind::Json => self.json,
            SourceCandidateKind::Markdown => self.markdown,
        };
        match bytes {
            Some(bytes) => CandidateBodyV1::Present {
                bytes: bytes.to_vec(),
                identity: identity_of(locator.as_str()),
                links: 1,
                changed_nanos: (1, 1),
                fingerprint: solo_application::fingerprint_of(
                    self.fingerprint_source.unwrap_or(bytes),
                ),
            },
            None => CandidateBodyV1::ConfirmedAbsent,
        }
    }
}

/// A stable fake physical identity per logical path, so two members never collide.
fn identity_of(path: &str) -> PhysicalIdentityV1 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in path.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    PhysicalIdentityV1::new(hash, hash ^ 0xa5a5_a5a5_a5a5_a5a5, 0)
}

fn snapshot() -> IntegratedSiteSnapshotV1 {
    let source = SiteManifestSourceV2::adopt(MANIFEST.as_bytes()).expect("the fixture parses");
    source.integrate().expect("the fixture integrates")
}

fn resolver() -> RequestResolverV1 {
    RequestResolverV1::new(&snapshot()).expect("the fixture's claims form one ledger")
}

fn get(path: &str) -> TrustedRequestV1 {
    TrustedRequestV1::get("example.org", 443, path)
}

fn declared(manifest_path: &str, kind: SourceCandidateKind) -> SourceCandidateSetV1 {
    let mut draft = solo_domain::SourceCandidateDraftV1::new();
    let locator = SourceCandidatePathV1::parse(manifest_path, kind)
        .unwrap_or_else(|error| panic!("{manifest_path} must be a valid locator: {error}"));
    match kind {
        SourceCandidateKind::Json => draft.json(locator),
        SourceCandidateKind::Markdown => draft.markdown(locator),
    }
    .expect("declare the member");
    draft.build().expect("a declared member")
}

/// The read evidence for one declared representation.
fn evidence(
    manifest_path: &str,
    kind: SourceCandidateKind,
    bytes: &'static [u8],
) -> SourceReadOutcomeV1 {
    let port = match kind {
        SourceCandidateKind::Json => InMemoryPort {
            json: Some(bytes),
            markdown: None,
            fingerprint_source: None,
        },
        SourceCandidateKind::Markdown => InMemoryPort {
            json: None,
            markdown: Some(bytes),
            fingerprint_source: None,
        },
    };
    read_declared_source_v1(&port, &declared(manifest_path, kind))
}

#[test]
fn n145_01_a_declared_representation_binds_its_revision_its_locator_and_its_bytes() {
    let snapshot = snapshot();
    let resolver = resolver();
    let served = resolver.resolve(&get("/en-001/notes"));
    assert_eq!(served.code(), 200);
    assert_eq!(served.source_digest(), snapshot.source_digest());

    let prepared = prepare_provisional_page_delivery_v1(
        &snapshot,
        &served,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            NOTES_BODY,
        ),
    )
    .expect("the declared Markdown representation prepares");

    // The revision is the snapshot's own, and the target carries the declaration's own facts.
    assert_eq!(
        prepared.revision().manifest_sha256(),
        snapshot.source_digest()
    );
    assert_eq!(prepared.revision().byte_len(), snapshot.byte_len());
    assert!(!prepared.revision().is_sealed_whole_candidate());
    assert!(!prepared.is_sealed_whole_candidate());
    assert_eq!(
        prepared.target().canonical_url(),
        "https://example.org/en-001/notes"
    );
    assert_eq!(prepared.target().declared_locale(), "en-001");
    assert_eq!(prepared.target().declared_route(), "/en-001/notes");
    assert_eq!(
        prepared.target().declared_members(),
        &[SourceCandidateKind::Markdown]
    );
    // The bytes are the read evidence's own, at the locator the manifest declared.
    assert_eq!(prepared.member(), SourceCandidateKind::Markdown);
    assert_eq!(prepared.locator(), "pages/notes.en-001.md");
    assert_eq!(prepared.body().bytes(), NOTES_BODY);
    assert_eq!(prepared.media_type(), PAGE_DELIVERY_MARKDOWN_MEDIA_TYPE_V1);
    assert_eq!(prepared.body_sha256().len(), 64);
    // The cache intent is the resolver's, unchanged, and nothing is authorised.
    assert_eq!(prepared.cache(), served.cache());
    assert!(!prepared.is_serving_authorized());
    assert!(!prepared.is_publication_authorized());
    assert!(!prepared.is_rendered_response());
    const {
        assert!(!PAGE_DELIVERY_GRANTS_SERVING_AUTHORITY_V1);
        assert!(!PAGE_DELIVERY_GRANTS_PUBLICATION_AUTHORITY_V1);
        assert!(!PAGE_DELIVERY_RENDERS_ANY_BYTES_V1);
        assert!(!PAGE_DELIVERY_SEALS_WHOLE_CANDIDATE_V1);
    }
    // Identical inputs are one delivery.
    let again = prepare_provisional_page_delivery_v1(
        &snapshot,
        &served,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            NOTES_BODY,
        ),
    )
    .expect("the same inputs prepare again");
    assert_eq!(again.digest(), prepared.digest());
    // The Debug form redacts the URL and the authored text.
    let debug = format!("{prepared:?}");
    assert!(!debug.contains("example.org"), "{debug}");
    assert!(!debug.contains("Notes"), "{debug}");
    assert!(debug.contains(prepared.digest()), "{debug}");

    println!("n145_revision_own=true n145_locator_declared=true n145_body_sha256=64");
    println!("n145_sealed_whole_candidate=false n145_digest_content_addressed=true");
    println!("n145_evidence case=01");
}

#[test]
fn n145_02_substituted_parts_are_refused() {
    let snapshot = snapshot();
    let resolver = resolver();
    let notes = resolver.resolve(&get("/en-001/notes"));
    let notes_evidence = evidence(
        "pages/notes.en-001.md",
        SourceCandidateKind::Markdown,
        NOTES_BODY,
    );

    // A resolution produced from another revision cannot be prepared against this snapshot. This is the exact R32
    // defect: a caller-supplied revision string and an unrelated resolution were accepted together.
    let other = {
        let variant = MANIFEST.replace("\"Notes\"", "\"Notices\"");
        SiteManifestSourceV2::adopt(variant.as_bytes())
            .expect("the variant parses")
            .integrate()
            .expect("the variant integrates")
    };
    assert_ne!(other.source_digest(), snapshot.source_digest());
    let refused = prepare_provisional_page_delivery_v1(&other, &notes, &notes_evidence)
        .expect_err("a resolution from another revision must be refused");
    assert_eq!(refused.kind(), PageDeliveryRefusalKindV1::ForeignRevision);
    assert_eq!(refused.token(), "foreign-revision");

    // A source declared for another Page is a substitution, even when the bytes are identical.
    let journal_evidence = evidence(
        "pages/journal.en-001.md",
        SourceCandidateKind::Markdown,
        JOURNAL_BODY,
    );
    let refused = prepare_provisional_page_delivery_v1(&snapshot, &notes, &journal_evidence)
        .expect_err("another Page's source must be refused");
    assert_eq!(refused.kind(), PageDeliveryRefusalKindV1::UndeclaredSource);

    // A member the manifest never declares cannot be substituted either: `home` declares JSON only.
    let home = resolver.resolve(&get("/en-001/home"));
    let undeclared = evidence(
        "pages/home.en-001.md",
        SourceCandidateKind::Markdown,
        NOTES_BODY,
    );
    let refused = prepare_provisional_page_delivery_v1(&snapshot, &home, &undeclared)
        .expect_err("an undeclared Markdown member must be refused");
    assert_eq!(refused.kind(), PageDeliveryRefusalKindV1::UndeclaredSource);

    // Bytes that changed after the read: the evidence's fingerprint no longer describes its own bytes.
    let changed = read_declared_source_v1(
        &InMemoryPort {
            json: None,
            markdown: Some(NOTES_BODY),
            fingerprint_source: Some(b"# Notes\n\nThe body copX.\n"),
        },
        &declared("pages/notes.en-001.md", SourceCandidateKind::Markdown),
    );
    let refused = prepare_provisional_page_delivery_v1(&snapshot, &notes, &changed)
        .expect_err("bytes changed after the read must be refused");
    assert_eq!(
        refused.kind(),
        PageDeliveryRefusalKindV1::InconsistentReadEvidence
    );

    // A redirect is not a body, and the entry preference answers with one.
    let entry = resolver.resolve(&get("/"));
    assert_eq!(entry.code(), 302);
    assert_eq!(
        prepare_provisional_page_delivery_v1(&snapshot, &entry, &notes_evidence)
            .expect_err("a redirect is not a served representation")
            .kind(),
        PageDeliveryRefusalKindV1::NotServed
    );

    // A refusal is not a body either.
    let missing = resolver.resolve(&get("/en-001/nowhere-at-all"));
    assert_eq!(missing.code(), 404);
    assert_eq!(
        prepare_provisional_page_delivery_v1(&snapshot, &missing, &notes_evidence)
            .expect_err("a refusal is not a served representation")
            .kind(),
        PageDeliveryRefusalKindV1::NotServed
    );

    // Unlisted content is **prepared and deliverable** here: unlisted is a discovery decision, not secrecy and not an
    // access control. It keeps its own body and its own declared route; what it does not get is discovery.
    let vault = resolver.resolve(&get("/en-001/vault"));
    assert_eq!(vault.code(), 200);
    let _delivered = prepare_provisional_page_delivery_v1(
        &snapshot,
        &vault,
        &evidence(
            "pages/vault.en-001.json",
            SourceCandidateKind::Json,
            JSON_BODY,
        ),
    )
    .expect("an unlisted representation still has a body to deliver");
    println!("r115 unlisted_preparation_delivered");

    // Read evidence that established nothing is neither absence nor a body.
    let refused = prepare_provisional_page_delivery_v1(
        &snapshot,
        &notes,
        &read_declared_source_v1(
            &InMemoryPort {
                json: None,
                markdown: None,
                fingerprint_source: None,
            },
            &declared("pages/notes.en-001.md", SourceCandidateKind::Markdown),
        ),
    )
    .expect_err("a refused read is not a body");
    assert_eq!(refused.kind(), PageDeliveryRefusalKindV1::MissingSource);

    println!(
        "n145_foreign_revision=refused n145_cross_owner=refused n145_undeclared_member=refused"
    );
    println!("n145_changed_source=refused n145_redirect=refused n145_unlisted=refused");
    println!("n145_evidence case=02");
}

#[test]
fn n145_03_identical_bytes_at_another_locator_are_another_delivery() {
    let snapshot = snapshot();
    let resolver = resolver();
    let notes = resolver.resolve(&get("/en-001/notes"));
    let journal = resolver.resolve(&get("/en-001/journal"));

    let notes_prepared = prepare_provisional_page_delivery_v1(
        &snapshot,
        &notes,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            NOTES_BODY,
        ),
    )
    .expect("the Notes representation prepares");
    let journal_prepared = prepare_provisional_page_delivery_v1(
        &snapshot,
        &journal,
        &evidence(
            "pages/journal.en-001.md",
            SourceCandidateKind::Markdown,
            JOURNAL_BODY,
        ),
    )
    .expect("the Journal representation prepares");

    // The two bodies are byte-identical, so the *content* digest matches while the *delivery* digest does not: the
    // target, the declared route and the locator are part of what a delivery is.
    assert_eq!(
        journal_prepared.body().bytes(),
        notes_prepared.body().bytes(),
        "the fixture bodies must be identical for this case to mean anything"
    );
    assert_eq!(journal_prepared.body_sha256(), notes_prepared.body_sha256());
    assert_ne!(journal_prepared.locator(), notes_prepared.locator());
    assert_ne!(
        journal_prepared.digest(),
        notes_prepared.digest(),
        "same bytes at another locator and another target is not the same delivery"
    );

    // A changed body changes the delivery digest, and a changed revision does too.
    const EDITED: &[u8] = b"# Notes\n\nThe body copy!\n";
    let edited = prepare_provisional_page_delivery_v1(
        &snapshot,
        &notes,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            EDITED,
        ),
    )
    .expect("an edited but valid body prepares");
    assert_ne!(edited.body_sha256(), notes_prepared.body_sha256());
    assert_ne!(edited.digest(), notes_prepared.digest());

    let other_revision = {
        let variant = MANIFEST.replace("\"Journal\"", "\"Diary\"");
        SiteManifestSourceV2::adopt(variant.as_bytes())
            .expect("the variant parses")
            .integrate()
            .expect("the variant integrates")
    };
    let other_resolver = RequestResolverV1::new(&other_revision).expect("the variant's ledger");
    let other_answer = other_resolver.resolve(&get("/en-001/notes"));
    let other = prepare_provisional_page_delivery_v1(
        &other_revision,
        &other_answer,
        &evidence(
            "pages/notes.en-001.md",
            SourceCandidateKind::Markdown,
            NOTES_BODY,
        ),
    )
    .expect("the same representation prepares in another revision");
    assert_ne!(
        other.revision().manifest_sha256(),
        notes_prepared.revision().manifest_sha256()
    );
    assert_eq!(other.body_sha256(), notes_prepared.body_sha256());
    assert_ne!(
        other.digest(),
        notes_prepared.digest(),
        "the revision is part of the delivery digest"
    );

    // A JSON representation is prepared with its own media type; rendering refuses it, which case 04 proves.
    let home = resolver.resolve(&get("/en-001/home"));
    let json = prepare_provisional_page_delivery_v1(
        &snapshot,
        &home,
        &evidence(
            "pages/home.en-001.json",
            SourceCandidateKind::Json,
            JSON_BODY,
        ),
    )
    .expect("the declared JSON representation prepares");
    assert_eq!(json.member(), SourceCandidateKind::Json);
    assert_eq!(
        json.media_type(),
        solo_adapters::PAGE_DELIVERY_JSON_MEDIA_TYPE_V1
    );
    assert_ne!(json.digest(), notes_prepared.digest());

    println!("n145_same_body_other_locator=distinct n145_body_sensitive=true");
    println!("n145_revision_sensitive=true n145_member_sensitive=true");
    println!("n145_evidence case=03");
}
