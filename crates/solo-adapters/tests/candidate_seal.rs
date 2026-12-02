//! `SOLO-WO-118 R34` — evidence for the **whole-candidate source seal**.
//!
//! The cases pair an in-memory port (so every refusal is attributable) with one real-filesystem case that goes
//! through the held [`solo_adapters::ContentRootCapability`], because the point of the seal is that exactly one held
//! root supplies the physical evidence.

use std::collections::BTreeMap;

use solo_adapters::{
    CANDIDATE_SEAL_GRANTS_PUBLICATION_AUTHORITY, CANDIDATE_SEAL_GRANTS_SERVING_AUTHORITY,
    CANDIDATE_SEAL_IS_WHOLE_CANDIDATE, CandidateSealRefusalKindV1, IntegratedSiteSnapshotV1,
    RequestResolverV1, SiteManifestSourceV2, TrustedRequestV1, prepare_from_seal_v1,
    seal_whole_candidate_v1,
};
use solo_application::{
    CandidateBodyV1, CandidateProbeV1, PhysicalIdentityV1, SourceReadPort, fingerprint_of,
};
use solo_domain::{SourceCandidateKind, SourceCandidatePathV1};

/// Four Pages: JSON-only, Markdown-only, one that declares **both** members, and one unlisted representation.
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
          { "id": "guide", "label": "Guide", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/guide" },
              "sourceCandidates": {
                "json": "pages/guide.en-001.json",
                "markdown": "pages/guide.en-001.md" } } ] },
          { "id": "notes", "label": "Notes", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/notes" },
              "sourceCandidates": { "markdown": "pages/notes.en-001.md" } } ] },
          { "id": "vault", "label": "Vault", "representations": [
            { "locale": "en-001", "route": { "path": "/en-001/vault" },
              "visibility": "unlisted",
              "sourceCandidates": { "json": "pages/vault.en-001.json" } } ] } ] } ] } ] }
}"#;

const JSON_HOME: &[u8] = br#"{"contentVersion":"1.0.0","title":"Home","blocks":[{}]}"#;
const JSON_GUIDE: &[u8] = br#"{"contentVersion":"1.0.0","title":"Guide","blocks":[{}]}"#;
const JSON_VAULT: &[u8] = br#"{"contentVersion":"1.0.0","title":"Vault","blocks":[{}]}"#;
const MD_GUIDE: &[u8] = b"# Guide\n\nThe Markdown guide.\n";
const MD_NOTES: &[u8] = b"# Notes\n\nNotes body.\n";

/// One in-memory root: a locator map plus a per-locator probe counter, so a case can make a member change between its
/// read and its recheck.
struct MapPort {
    files: BTreeMap<&'static str, &'static [u8]>,
    mutate_on_second_probe: Vec<&'static str>,
    seen: std::cell::RefCell<BTreeMap<&'static str, usize>>,
    refuse: Vec<&'static str>,
}

impl MapPort {
    fn new(files: BTreeMap<&'static str, &'static [u8]>) -> Self {
        Self {
            files,
            mutate_on_second_probe: Vec::new(),
            seen: std::cell::RefCell::new(BTreeMap::new()),
            refuse: Vec::new(),
        }
    }

    fn identity(&self, path: &str) -> PhysicalIdentityV1 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in path.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        // A mutated member reports a different physical object on its second probe.
        let seen = self.seen.borrow().get(path).copied().unwrap_or(0);
        if self.mutate_on_second_probe.contains(&path) && seen > 1 {
            return PhysicalIdentityV1::new(hash ^ 0xdead_beef, 1, 0);
        }
        PhysicalIdentityV1::new(hash, hash ^ 0x5a5a_5a5a_5a5a_5a5a, 0)
    }

    fn count(&self, path: &str) {
        let key = self
            .files
            .keys()
            .copied()
            .find(|candidate| *candidate == path)
            .unwrap_or("");
        if key.is_empty() {
            return;
        }
        if let Some(count) = self.seen.borrow_mut().get_mut(key) {
            *count += 1;
        } else {
            self.seen.borrow_mut().insert(key, 1);
        }
    }
}

impl SourceReadPort for MapPort {
    fn probe_candidate(
        &self,
        member: SourceCandidateKind,
        locator: &SourceCandidatePathV1,
    ) -> CandidateProbeV1 {
        let path = locator.as_str();
        self.count(path);
        if self.refuse.contains(&path) {
            return CandidateProbeV1::Refused(solo_application::SourceReadRefusalV1::new(
                solo_application::SourceReadRefusalKind::UnsafeLocation,
                Some(member),
            ));
        }
        match self.files.get(path) {
            None => CandidateProbeV1::ConfirmedAbsent,
            Some(bytes) => CandidateProbeV1::Located {
                identity: self.identity(path),
                byte_length: bytes.len() as u64,
                links: 1,
                changed_nanos: (1, 1),
            },
        }
    }

    fn read_candidate(
        &self,
        member: SourceCandidateKind,
        locator: &SourceCandidatePathV1,
    ) -> CandidateBodyV1 {
        let path = locator.as_str();
        if self.refuse.contains(&path) {
            return CandidateBodyV1::Refused(solo_application::SourceReadRefusalV1::new(
                solo_application::SourceReadRefusalKind::UnsafeLocation,
                Some(member),
            ));
        }
        match self.files.get(path) {
            None => CandidateBodyV1::ConfirmedAbsent,
            Some(bytes) => CandidateBodyV1::Present {
                bytes: bytes.to_vec(),
                identity: self.identity(path),
                links: 1,
                changed_nanos: (1, 1),
                fingerprint: fingerprint_of(bytes),
            },
        }
    }
}

fn port(files: &[(&'static str, &'static [u8])]) -> MapPort {
    MapPort::new(files.iter().copied().collect())
}

fn snapshot() -> IntegratedSiteSnapshotV1 {
    SiteManifestSourceV2::adopt(MANIFEST.as_bytes())
        .expect("the fixture parses")
        .integrate()
        .expect("the fixture integrates")
}

fn resolver() -> RequestResolverV1 {
    RequestResolverV1::new(&snapshot()).expect("one ledger")
}

fn get(path: &str) -> TrustedRequestV1 {
    TrustedRequestV1::get("example.org", 443, path)
}

/// Every declared member of the fixture, present.
fn complete() -> MapPort {
    port(&[
        ("pages/home.en-001.json", JSON_HOME),
        ("pages/guide.en-001.json", JSON_GUIDE),
        ("pages/guide.en-001.md", MD_GUIDE),
        ("pages/notes.en-001.md", MD_NOTES),
        ("pages/vault.en-001.json", JSON_VAULT),
    ])
}

#[test]
fn n147_01_one_held_root_seals_every_representation_with_both_members_recorded() {
    let snapshot = snapshot();
    let seal = seal_whole_candidate_v1(&snapshot, &complete())
        .expect("a complete candidate seals through one root");

    // The seal covers the whole candidate, against this revision, and authorizes nothing.
    assert!(seal.is_sealed_whole_candidate());
    assert_eq!(seal.manifest_sha256(), snapshot.source_digest());
    assert_eq!(seal.byte_len(), snapshot.byte_len());
    assert_eq!(seal.representation_count(), 4);
    assert!(!seal.is_serving_authorized());
    assert!(!seal.is_publication_authorized());
    const {
        assert!(CANDIDATE_SEAL_IS_WHOLE_CANDIDATE);
        assert!(!CANDIDATE_SEAL_GRANTS_SERVING_AUTHORITY);
        assert!(!CANDIDATE_SEAL_GRANTS_PUBLICATION_AUTHORITY);
    }

    // The dual-declared representation records **both** members: JSON present wins, Markdown is still present.
    let guide = seal
        .representations()
        .iter()
        .find(|sealed| sealed.declared_route() == "/en-001/guide")
        .expect("the dual-declared representation is sealed");
    assert_eq!(
        guide.declared_members(),
        vec![SourceCandidateKind::Json, SourceCandidateKind::Markdown]
    );
    assert!(guide.json().is_some_and(|item| item.is_present()));
    assert!(guide.markdown().is_some_and(|item| item.is_present()));
    assert_eq!(guide.chosen(), SourceCandidateKind::Json);
    assert_eq!(guide.chosen_locator(), "pages/guide.en-001.json");
    assert_eq!(guide.chosen_sha256().len(), 64);
    assert_eq!(guide.confirmed_absent_count(), 0);

    // A JSON-only representation declares no Markdown member at all.
    let home = seal
        .representations()
        .iter()
        .find(|sealed| sealed.declared_route() == "/en-001/home")
        .expect("the JSON-only representation is sealed");
    assert_eq!(home.markdown(), None);
    assert_eq!(home.chosen(), SourceCandidateKind::Json);

    // Identical evidence is one seal; the Debug form never carries a body or an authored string.
    let again =
        seal_whole_candidate_v1(&snapshot, &complete()).expect("the same evidence seals again");
    assert_eq!(again.digest(), seal.digest());
    let debug = format!("{seal:?}");
    assert!(!debug.contains("Guide"), "{debug}");
    assert!(debug.contains(seal.digest()), "{debug}");

    println!("n147_representations=4 n147_dual_members_recorded=true n147_sealed=true");
    println!("n147_evidence case=01");
}

#[test]
fn n147_02_confirmed_json_absence_is_what_lets_markdown_be_chosen() {
    let snapshot = snapshot();
    // Guide's JSON is positively absent and its Markdown is present: the only shape in which a dual-declared
    // representation may select Markdown. R33 could not express this at all, because it supplied one observation.
    let json_absent = port(&[
        ("pages/home.en-001.json", JSON_HOME),
        ("pages/guide.en-001.md", MD_GUIDE),
        ("pages/notes.en-001.md", MD_NOTES),
        ("pages/vault.en-001.json", JSON_VAULT),
    ]);
    let seal = seal_whole_candidate_v1(&snapshot, &json_absent)
        .expect("a dual-declared representation with JSON absent seals");

    let guide = seal
        .representations()
        .iter()
        .find(|sealed| sealed.declared_route() == "/en-001/guide")
        .expect("the dual-declared representation is sealed");
    assert!(guide.json().is_some_and(|item| !item.is_present()));
    assert!(guide.markdown().is_some_and(|item| item.is_present()));
    assert_eq!(guide.chosen(), SourceCandidateKind::Markdown);
    assert_eq!(guide.chosen_locator(), "pages/guide.en-001.md");
    assert_eq!(guide.confirmed_absent_count(), 1);
    assert_eq!(guide.chosen_bytes(), MD_GUIDE);

    // JSON present is the opposite decision, and it is a different candidate digest.
    let both =
        seal_whole_candidate_v1(&snapshot, &complete()).expect("the complete candidate seals");
    assert_ne!(both.digest(), seal.digest());

    // When every declared member of a representation is positively absent, the whole candidate is refused rather
    // than sealed with a hole in it.
    let absent_both = port(&[
        ("pages/home.en-001.json", JSON_HOME),
        ("pages/notes.en-001.md", MD_NOTES),
        ("pages/vault.en-001.json", JSON_VAULT),
    ]);
    assert_eq!(
        seal_whole_candidate_v1(&snapshot, &absent_both)
            .expect_err("a representation with no member present refuses the candidate")
            .kind(),
        CandidateSealRefusalKindV1::SourceNotSelected
    );

    println!("n147_json_absent_markdown_chosen=true n147_none_present_refused=true");
    println!("n147_evidence case=02");
}

#[test]
fn n147_03_a_changed_refused_or_invalid_member_refuses_the_whole_candidate() {
    let snapshot = snapshot();

    // A member that changes between its read and its recheck refuses the candidate.
    let mut changing = complete();
    changing.mutate_on_second_probe = vec!["pages/notes.en-001.md"];
    assert_eq!(
        seal_whole_candidate_v1(&snapshot, &changing)
            .expect_err("a member that changed after its read refuses the candidate")
            .kind(),
        CandidateSealRefusalKindV1::ChangedDuringSeal
    );

    // A member that could not be established at all is a refusal, never absence.
    let mut refusing = complete();
    refusing.refuse = vec!["pages/home.en-001.json"];
    assert_eq!(
        seal_whole_candidate_v1(&snapshot, &refusing)
            .expect_err("an unestablishable member refuses the candidate")
            .kind(),
        CandidateSealRefusalKindV1::ReadRefused
    );

    // A body that is present but not acceptable content refuses the candidate at the accepted preflight.
    const NOT_JSON: &[u8] = b"# not json at all\n";
    let invalid = port(&[
        ("pages/home.en-001.json", NOT_JSON),
        ("pages/guide.en-001.json", JSON_GUIDE),
        ("pages/guide.en-001.md", MD_GUIDE),
        ("pages/notes.en-001.md", MD_NOTES),
        ("pages/vault.en-001.json", JSON_VAULT),
    ]);
    assert_eq!(
        seal_whole_candidate_v1(&snapshot, &invalid)
            .expect_err("an invalid selected body refuses the candidate")
            .kind(),
        CandidateSealRefusalKindV1::BodyNotDeliverable
    );

    // Different bytes are a different candidate: the digest is content-addressed over every member.
    const EDITED: &[u8] = b"# Notes\n\nEdited body.\n";
    let edited = port(&[
        ("pages/home.en-001.json", JSON_HOME),
        ("pages/guide.en-001.json", JSON_GUIDE),
        ("pages/guide.en-001.md", MD_GUIDE),
        ("pages/notes.en-001.md", EDITED),
        ("pages/vault.en-001.json", JSON_VAULT),
    ]);
    let edited_seal = seal_whole_candidate_v1(&snapshot, &edited).expect("an edited body seals");
    let original = seal_whole_candidate_v1(&snapshot, &complete()).expect("the original seals");
    assert_eq!(
        edited_seal.representation_count(),
        original.representation_count()
    );
    assert_ne!(edited_seal.digest(), original.digest());

    println!("n147_changed=refused n147_refused_read=refused n147_invalid_body=refused");
    println!("n147_digest_content_addressed=true n147_evidence case=03");
}

#[test]
fn n147_04_a_delivery_taken_from_a_seal_cannot_describe_anything_newer() {
    let snapshot = snapshot();
    let resolver = resolver();
    let seal = seal_whole_candidate_v1(&snapshot, &complete()).expect("the candidate seals");

    // A public, JSON-selected representation delivers with the seal's own bytes.
    let home = resolver.resolve(&get("/en-001/home"));
    let delivery = prepare_from_seal_v1(&seal, &home).expect("a sealed delivery is prepared");
    assert!(delivery.is_sealed_whole_candidate());
    assert_eq!(delivery.revision_sha256(), seal.manifest_sha256());
    assert_eq!(delivery.candidate_digest(), seal.digest());
    assert_eq!(delivery.body_sha256().len(), 64);
    assert_eq!(delivery.member(), SourceCandidateKind::Json);
    assert_eq!(delivery.locator(), "pages/home.en-001.json");
    assert_eq!(delivery.bytes(), JSON_HOME);
    assert_eq!(delivery.cache(), home.cache());
    assert!(!delivery.is_serving_authorized());
    assert!(!delivery.is_publication_authorized());
    assert!(!delivery.is_rendered_response());
    let debug = format!("{delivery:?}");
    assert!(!debug.contains("example.org"), "{debug}");
    assert!(!debug.contains("Home"), "{debug}");

    // A resolution from another revision cannot be taken from this seal.
    let variant = MANIFEST.replace("\"Notes\"", "\"Notes and jottings\"");
    let other = SiteManifestSourceV2::adopt(variant.as_bytes())
        .expect("the variant parses")
        .integrate()
        .expect("the variant integrates");
    let other_resolver = RequestResolverV1::new(&other).expect("the variant's ledger");
    let foreign = other_resolver.resolve(&get("/en-001/home"));
    assert_eq!(
        prepare_from_seal_v1(&seal, &foreign)
            .expect_err("a foreign revision is refused")
            .kind(),
        CandidateSealRefusalKindV1::InconsistentRevision
    );

    // A redirect is not a body, and an unlisted representation is refused at this stage.
    assert_eq!(
        prepare_from_seal_v1(&seal, &resolver.resolve(&get("/")))
            .expect_err("a redirect is refused")
            .kind(),
        CandidateSealRefusalKindV1::NoEffectiveSource
    );
    assert_eq!(
        prepare_from_seal_v1(&seal, &resolver.resolve(&get("/en-001/vault")))
            .expect_err("an unlisted representation is refused at this stage")
            .kind(),
        CandidateSealRefusalKindV1::NoEffectiveSource
    );

    println!("n147_sealed_delivery=true n147_foreign_revision=refused n147_unlisted=refused");
    println!("n147_evidence case=04");
}

/// A task-owned scratch content root, removed on drop.
struct Scratch {
    base: std::path::PathBuf,
}

impl Scratch {
    fn new(label: &str) -> Self {
        // The held capability establishes an immutable instant of each leaf, so this suite runs on the same
        // dedicated fixture filesystem the accepted source-read suite requires: on Linux the variable is mandatory
        // and a missing value is a loud failure, never a quiet run on a filesystem that was never verified.
        #[cfg(target_os = "linux")]
        let parent = match std::env::var_os("SOLO_TEST_SOURCE_FS_ROOT") {
            Some(root) if !root.is_empty() => std::path::PathBuf::from(root),
            _ => panic!(
                "SOLO_TEST_SOURCE_FS_ROOT must name the R03 snapshot fixture filesystem; refusing to seal on a filesystem that was never verified to support an immutable instant"
            ),
        };
        #[cfg(not(target_os = "linux"))]
        let parent = std::env::temp_dir();
        let base = parent.join(format!("solo-seal-{}-{label}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("content").join("pages")).expect("create scratch root");
        Self { base }
    }

    fn write(&self, relative: &str, bytes: &[u8]) {
        let path = self.base.join("content").join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create fixture parent");
        }
        std::fs::write(path, bytes).expect("write fixture");
    }

    fn capability(&self) -> solo_adapters::ContentRootCapability {
        solo_adapters::ContentRootCapability::adopt_bootstrap_path(
            &self.base.join("content"),
            solo_adapters::RootProvenanceV1::OperatorDesignatedContentRoot,
        )
        .expect("adopt the scratch content root")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

#[test]
fn n147_05_the_seal_reads_through_one_held_content_root_and_no_other() {
    let snapshot = snapshot();
    let root = Scratch::new("held");
    root.write("pages/home.en-001.json", JSON_HOME);
    root.write("pages/guide.en-001.json", JSON_GUIDE);
    root.write("pages/guide.en-001.md", MD_GUIDE);
    root.write("pages/notes.en-001.md", MD_NOTES);
    root.write("pages/vault.en-001.json", JSON_VAULT);
    let held = root.capability();

    // The real reader supplies the physical identity, the length and the digest of every member.
    let seal = seal_whole_candidate_v1(&snapshot, &held)
        .expect("a real content root seals the whole candidate");
    assert_eq!(seal.representation_count(), 4);
    assert!(seal.is_sealed_whole_candidate());
    let notes = seal
        .representations()
        .iter()
        .find(|sealed| sealed.declared_route() == "/en-001/notes")
        .expect("the Markdown representation is sealed");
    assert_eq!(notes.chosen(), SourceCandidateKind::Markdown);
    assert_eq!(
        notes.chosen_sha256(),
        solo_application::sha256_media_worker_bytes_v1(MD_NOTES).to_hex()
    );

    // A *different* root holding different bytes cannot stand in: the seal is taken from the root it was given, so
    // the same snapshot sealed through another root is another candidate with another digest.
    let other = Scratch::new("other");
    other.write("pages/home.en-001.json", JSON_HOME);
    other.write("pages/guide.en-001.json", JSON_GUIDE);
    other.write("pages/guide.en-001.md", MD_GUIDE);
    other.write(
        "pages/notes.en-001.md",
        b"# Notes\n\nA different root's body.\n",
    );
    other.write("pages/vault.en-001.json", JSON_VAULT);
    let other_seal =
        seal_whole_candidate_v1(&snapshot, &other.capability()).expect("the other root also seals");
    assert_ne!(
        other_seal.digest(),
        seal.digest(),
        "the seal describes the bytes of the root it read"
    );

    // A member removed from the held root is positively absent, so a representation with nothing left refuses the
    // whole candidate instead of sealing a silent hole.
    std::fs::remove_file(root.base.join("content").join("pages/notes.en-001.md"))
        .expect("remove the only member of one representation");
    assert_eq!(
        seal_whole_candidate_v1(&snapshot, &held)
            .expect_err("a representation with nothing present refuses the candidate")
            .kind(),
        CandidateSealRefusalKindV1::SourceNotSelected
    );

    println!("n147_native_root=held n147_native_members=5 n147_other_root_distinct=true");
    println!("n147_evidence case=05");
}
