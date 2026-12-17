//! `SOLO-WO-118 R34` — evidence for the **whole-candidate source seal**.
//!
//! The cases pair an in-memory port (so every refusal is attributable) with one real-filesystem case that goes
//! through the held [`solo_adapters::ContentRootCapability`], because the point of the seal is that exactly one held
//! root supplies the physical evidence.

use std::collections::BTreeMap;

use solo_adapters::{
    CANDIDATE_SEAL_GRANTS_PUBLICATION_AUTHORITY, CANDIDATE_SEAL_GRANTS_SERVING_AUTHORITY,
    CANDIDATE_SEAL_IS_WHOLE_CANDIDATE, CANDIDATE_SEAL_PROVES_LATER_READS,
    CANDIDATE_SEAL_PROVES_OBSERVATION_STABILITY, CANDIDATE_SEAL_TRANSACTION_BOUNDARY_V1,
    CandidateSealRefusalKindV1, IntegratedSiteSnapshotV1, RepresentationSealV1, RequestResolverV1,
    SiteManifestSourceV2, TrustedRequestV1, prepare_from_seal_v1, seal_whole_candidate_v1,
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

/// How one member moves after it has been observed once.
///
/// Each variant models a real filesystem event, and each must be caught by the settle pass rather than being read as
/// "unchanged" or mistaken for a confirmed absence.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Movement {
    /// The bytes are rewritten to a different body of the **same length**; the stamps move, the identity does not.
    SameSizeRewrite,
    /// The file is replaced by a different object with **identical bytes**: the digest matches, the identity moves.
    IdenticalBytesReplacement,
    /// The member was absent on the first pass and appears afterwards.
    AppearLater,
    /// The member was present on the first pass and is gone afterwards.
    DisappearLater,
    /// The probe locates the member and the read of that same member, in the same pass, finds nothing. This is
    /// movement inside one observation window, not a positive absence.
    VanishOnRead,
}

/// One in-memory root: a locator map plus per-locator observation state, so a case can make a member move after it was
/// read — including while a later member is being read, which is the case an immediate recheck cannot see.
struct MapPort {
    files: BTreeMap<&'static str, &'static [u8]>,
    movements: BTreeMap<&'static str, Movement>,
    seen: std::cell::RefCell<BTreeMap<&'static str, usize>>,
    read: std::cell::RefCell<BTreeMap<&'static str, usize>>,
    refuse: Vec<&'static str>,
}

impl MapPort {
    fn new(files: BTreeMap<&'static str, &'static [u8]>) -> Self {
        Self {
            files,
            movements: BTreeMap::new(),
            seen: std::cell::RefCell::new(BTreeMap::new()),
            read: std::cell::RefCell::new(BTreeMap::new()),
            refuse: Vec::new(),
        }
    }

    /// Declares one member's movement.
    fn with_movement(mut self, path: &'static str, movement: Movement) -> Self {
        self.movements.insert(path, movement);
        self
    }

    /// The movement this member has reached, if any.
    ///
    /// It takes effect once the member has been observed more than once — a first probe and, when it is present, a
    /// first read — which is exactly the boundary between the seal's first pass and its settle pass. An absent member
    /// is never read, so the probe count is what activates its movement.
    fn movement(&self, path: &str) -> Option<Movement> {
        let movement = *self.movements.get(path)?;
        let reads = self.read.borrow().get(path).copied().unwrap_or(0);
        let probes = self.seen.borrow().get(path).copied().unwrap_or(0);
        if reads == 0 && probes <= 1 {
            return None;
        }
        Some(movement)
    }

    /// The bytes this member reports now, after any movement.
    fn bytes_for(&self, path: &str) -> Option<&'static [u8]> {
        match self.movement(path) {
            None => self.files.get(path).copied(),
            Some(Movement::AppearLater) => self.files.get(path).copied(),
            Some(Movement::DisappearLater) => None,
            Some(Movement::VanishOnRead) => self.files.get(path).copied(),
            Some(Movement::SameSizeRewrite) => {
                // A same-length body with different content.
                self.files.get(path).map(|bytes| {
                    let mut moved = bytes.to_vec();
                    if let Some(last) = moved.last_mut() {
                        *last = if *last == b'X' { b'Y' } else { b'X' };
                    }
                    &*Box::leak(moved.into_boxed_slice())
                })
            }
            Some(Movement::IdenticalBytesReplacement) => self.files.get(path).copied(),
        }
    }

    /// Whether this member is visible now: `AppearLater` starts hidden, `DisappearLater` ends hidden.
    fn present_for(&self, path: &str) -> bool {
        match (self.files.contains_key(path), self.movement(path)) {
            (_, Some(Movement::AppearLater)) => true,
            (_, Some(Movement::VanishOnRead)) => true,
            (_, Some(Movement::DisappearLater)) => false,
            (present, _) => present,
        }
    }

    /// Whether this member is visible on the **first** pass, before any movement.
    fn present_before_movement(&self, path: &str) -> bool {
        match self.movements.get(path) {
            Some(Movement::AppearLater) => false,
            Some(Movement::VanishOnRead) => true,
            Some(Movement::DisappearLater) => true,
            _ => self.files.contains_key(path),
        }
    }

    fn identity(&self, path: &str) -> PhysicalIdentityV1 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in path.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        // A replacement is a different physical object even when the bytes are identical.
        if self.movement(path) == Some(Movement::IdenticalBytesReplacement) {
            return PhysicalIdentityV1::new(hash ^ 0xdead_beef, 1, 0);
        }
        PhysicalIdentityV1::new(hash, hash ^ 0x5a5a_5a5a_5a5a_5a5a, 0)
    }

    /// The identity the member had before any movement.
    fn identity_unmoved(&self, path: &str) -> PhysicalIdentityV1 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in path.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        PhysicalIdentityV1::new(hash, hash ^ 0x5a5a_5a5a_5a5a_5a5a, 0)
    }

    /// One member's modification and change stamps, which move on any rewrite.
    fn stamps(&self, path: &str) -> (i64, i64) {
        match self.movement(path) {
            None | Some(Movement::IdenticalBytesReplacement) => (1, 1),
            Some(_) => (2, 2),
        }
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
        let visible = if self.movement(path).is_some() {
            self.present_for(path)
        } else {
            self.present_before_movement(path)
        };
        if !visible {
            return CandidateProbeV1::ConfirmedAbsent;
        }
        let bytes = self.bytes_for(path).unwrap_or(b"");
        CandidateProbeV1::Located {
            identity: self.identity(path),
            byte_length: bytes.len() as u64,
            links: 1,
            changed_nanos: self.stamps(path),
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
        // A member that vanishes between its own probe and its own read has already moved inside this pass. The
        // lookup is direct because the movement is defined by the probe/read pair itself, not by a later pass.
        if self.movements.get(path) == Some(&Movement::VanishOnRead) {
            return CandidateBodyV1::ConfirmedAbsent;
        }
        // The first read observes the member as it was authored; the movement takes effect **after** that read, which
        // is exactly the situation the settle pass has to detect.
        let already_read = self.movement(path).is_some();
        let visible = if already_read {
            self.present_for(path)
        } else {
            self.present_before_movement(path)
        };
        let observed = if visible {
            let bytes = if already_read {
                self.bytes_for(path)
            } else {
                self.files.get(path).copied()
            }
            .unwrap_or(b"");
            Some(CandidateBodyV1::Present {
                bytes: bytes.to_vec(),
                identity: if already_read {
                    self.identity(path)
                } else {
                    self.identity_unmoved(path)
                },
                links: 1,
                changed_nanos: if already_read {
                    self.stamps(path)
                } else {
                    (1, 1)
                },
                fingerprint: fingerprint_of(bytes),
            })
        } else {
            None
        };
        if let Some(count) = self.read.borrow_mut().get_mut(path) {
            *count += 1;
        } else {
            let key = self
                .files
                .keys()
                .copied()
                .find(|candidate| *candidate == path)
                .unwrap_or("");
            if !key.is_empty() {
                self.read.borrow_mut().insert(key, 1);
            }
        }
        observed.unwrap_or(CandidateBodyV1::ConfirmedAbsent)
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
    // Not an atomic whole-candidate snapshot: an observation-window consistency proof, and it says so.
    assert!(!seal.is_sealed_whole_candidate());
    assert!(seal.proves_observation_stability());
    assert!(!seal.proves_later_reads());
    assert_eq!(seal.manifest_sha256(), snapshot.source_digest());
    assert_eq!(seal.byte_len(), snapshot.byte_len());
    assert_eq!(seal.representation_count(), 4);
    assert!(!seal.is_serving_authorized());
    assert!(!seal.is_publication_authorized());
    const {
        assert!(!CANDIDATE_SEAL_IS_WHOLE_CANDIDATE);
        assert!(CANDIDATE_SEAL_PROVES_OBSERVATION_STABILITY);
        assert!(!CANDIDATE_SEAL_PROVES_LATER_READS);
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

    // The content digest is portable and the physical evidence is not: they are two different digests, both exact.
    assert_eq!(seal.digest().len(), 64);
    assert_eq!(seal.physical_evidence_digest().len(), 64);
    assert_ne!(seal.digest(), seal.physical_evidence_digest());
    assert!(CANDIDATE_SEAL_TRANSACTION_BOUNDARY_V1.contains("observation-window"));
    println!("n147_representations=4 n147_dual_members_recorded=true n147_sealed=true");
    println!("n147_transaction_boundary={CANDIDATE_SEAL_TRANSACTION_BOUNDARY_V1}");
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

    // The six movements the settle pass must catch. Each is a real filesystem event, and none of them may be read as
    // "unchanged" or mistaken for a confirmed absence.
    for (movement, label) in [
        // The first member of the candidate moves while later members are still being read.
        (
            Movement::SameSizeRewrite,
            "early-member-moved-while-later-read",
        ),
        (Movement::SameSizeRewrite, "same-size-rewrite"),
        (
            Movement::IdenticalBytesReplacement,
            "identical-bytes-replacement",
        ),
        (Movement::AppearLater, "preferred-json-appeared"),
        (Movement::DisappearLater, "member-disappeared"),
    ] {
        let mut moving = complete();
        let target = match movement {
            Movement::AppearLater => "pages/guide.en-001.json",
            Movement::DisappearLater => "pages/notes.en-001.md",
            _ => "pages/home.en-001.json",
        };
        moving.movements.insert(target, movement);
        match seal_whole_candidate_v1(&snapshot, &moving) {
            Ok(sealed) => panic!("{label}: must be refused, sealed {}", sealed.digest()),
            Err(refused) => assert_eq!(
                refused.kind(),
                CandidateSealRefusalKindV1::ChangedDuringSeal,
                "{label}"
            ),
        }
    }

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
    assert!(!delivery.is_sealed_whole_candidate());
    assert!(delivery.proves_observation_stability());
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
    // An unlisted representation is **not** refused here: unlisted is a discovery decision, not privacy and not an
    // access control, so it keeps a body of its own and stays deliverable at its own declared route. What it never
    // gains is serving authority: this boundary hands back a body and no more.
    let unlisted = prepare_from_seal_v1(&seal, &resolver.resolve(&get("/en-001/vault")))
        .expect("an unlisted representation still has a body to deliver");
    assert!(!unlisted.is_serving_authorized());
    assert!(!unlisted.is_publication_authorized());
    assert!(!unlisted.is_rendered_response());

    println!("n147_sealed_delivery=true n147_foreign_revision=refused n147_unlisted=delivered");
    println!("n147_evidence case=04");
}

/// The unified candidate is the only way a Page receives governed media, and it seals and packages through one
/// held root, so this file keeps the seal-side assertions and the native render cases live in the governed v2
/// suite (`r42_01`, `r44_01`, `r44_02`), where a real held root and the confined worker are both available.
#[test]
fn n147_06_a_dual_declared_candidate_seals_and_carries_its_own_body() {
    let snapshot = snapshot();
    let resolver = resolver();
    // Guide declares JSON and Markdown; the JSON is positively absent, so the seal chooses Markdown.
    let json_absent = port(&[
        ("pages/home.en-001.json", JSON_HOME),
        ("pages/guide.en-001.md", MD_GUIDE),
        ("pages/notes.en-001.md", MD_NOTES),
        ("pages/vault.en-001.json", JSON_VAULT),
    ]);
    let seal = seal_whole_candidate_v1(&snapshot, &json_absent)
        .expect("the candidate seals with JSON absent");
    let resolution = resolver.resolve(&get("/en-001/guide"));
    assert_eq!(resolution.code(), 200);

    // The seal carries the chosen body itself: a Page needs no later read to render it.
    let guide = seal
        .representations()
        .iter()
        .find(|sealed| sealed.declared_route() == "/en-001/guide")
        .expect("the guide representation is sealed");
    assert_eq!(guide.chosen(), SourceCandidateKind::Markdown);
    assert_eq!(
        guide.chosen_sha256(),
        solo_application::sha256_media_worker_bytes_v1(MD_GUIDE).to_hex()
    );

    // A body that names its own image is the governed renderer's refusal, not this file's: the seal still seals
    // it, and the render cases assert `DirectImageUnsupported` with a real unified candidate.
    const WITH_IMAGE: &[u8] = b"# Notes\n\n![A picture](images/picture.webp)\n";
    let notes_index = port(&[
        ("pages/home.en-001.json", JSON_HOME),
        ("pages/guide.en-001.md", MD_GUIDE),
        ("pages/notes.en-001.md", WITH_IMAGE),
        ("pages/vault.en-001.json", JSON_VAULT),
    ]);
    let notes_seal =
        seal_whole_candidate_v1(&snapshot, &notes_index).expect("the notes candidate seals");
    let notes_resolution = resolver.resolve(&get("/en-001/notes"));
    assert_eq!(notes_resolution.code(), 200);
    assert_eq!(
        notes_seal
            .representations()
            .iter()
            .find(|sealed| sealed.declared_route() == "/en-001/notes")
            .map(RepresentationSealV1::chosen),
        Some(SourceCandidateKind::Markdown)
    );

    println!(
        "n147_sealed_body_carried=true n147_candidate_bound=true n147_media_gate=unified_candidate"
    );
    println!("n147_evidence case=06");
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
    // Not an atomic whole-candidate snapshot: an observation-window consistency proof, and it says so.
    assert!(!seal.is_sealed_whole_candidate());
    assert!(seal.proves_observation_stability());
    assert!(!seal.proves_later_reads());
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

    // Identical content from a **different** root keeps the portable content digest and changes only the physical
    // evidence digest, which is exactly what "portable content, host-specific evidence" has to mean.
    let twin = Scratch::new("twin");
    twin.write("pages/home.en-001.json", JSON_HOME);
    twin.write("pages/guide.en-001.json", JSON_GUIDE);
    twin.write("pages/guide.en-001.md", MD_GUIDE);
    twin.write("pages/notes.en-001.md", MD_NOTES);
    twin.write("pages/vault.en-001.json", JSON_VAULT);
    let twin_seal = seal_whole_candidate_v1(&snapshot, &twin.capability())
        .expect("an identical twin root seals");
    assert_eq!(
        twin_seal.digest(),
        seal.digest(),
        "identical authored content must digest identically on another root"
    );
    assert_ne!(
        twin_seal.physical_evidence_digest(),
        seal.physical_evidence_digest(),
        "the physical evidence must describe the objects actually observed"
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

#[test]
fn n150_01_a_member_that_vanishes_between_its_probe_and_its_read_refuses_the_candidate() {
    // `pages/notes.en-001.md` is a declared member of a real representation in this snapshot. Its probe locates it and
    // its read, in the same pass, reports nothing: that is movement inside the observation window, never absence.
    let vanishing = complete().with_movement("pages/notes.en-001.md", Movement::VanishOnRead);
    let refused = seal_whole_candidate_v1(&snapshot(), &vanishing)
        .expect_err("a member vanishing inside one pass must refuse the candidate");
    assert_eq!(refused.detail(), "read-absent");
    println!(
        "n150 probe-located-read-absent -> {:?} / {}",
        refused.kind(),
        refused.detail()
    );
}

#[test]
fn n150_02_identical_bytes_or_a_same_size_rewrite_still_refuses_the_candidate() {
    // Neither a replacement by a different object with identical bytes nor a same-length rewrite is the same member.
    for (label, movement) in [
        (
            "identical-bytes-replacement",
            Movement::IdenticalBytesReplacement,
        ),
        ("same-size-rewrite", Movement::SameSizeRewrite),
    ] {
        let moving = complete().with_movement("pages/notes.en-001.md", movement);
        let refused = seal_whole_candidate_v1(&snapshot(), &moving)
            .err()
            .unwrap_or_else(|| panic!("{label}: must refuse"));
        println!(
            "n150 {label} -> {:?} / {}",
            refused.kind(),
            refused.detail()
        );
    }
}

/// `n147_07` — the whole candidate is **every** representation, so a second locale of one Page seals beside the first.
///
/// A Page is not its locale: each authored representation is its own qualified owner, declares its own route and
/// carries its own chosen member. Sealing one Page in two locales therefore produces two sealed representations, and the
/// seal's identity covers both. Nothing here needs a second target, and nothing collapses to one locale.
#[test]
fn n147_07_a_second_locale_seals_beside_the_first_in_the_whole_candidate() {
    let manifest = MANIFEST.replace(
        r#""sourceCandidates": { "json": "pages/home.en-001.json" } } ] },"#,
        r#""sourceCandidates": { "json": "pages/home.en-001.json" } }, { "locale": "fr-001", "route": { "path": "/fr-001/home" }, "sourceCandidates": { "json": "pages/home.fr-001.json" } } ] },"#,
    );
    assert_ne!(
        manifest, MANIFEST,
        "the second locale is authored in the fixture"
    );
    let snapshot = SiteManifestSourceV2::adopt(manifest.as_bytes())
        .expect("the two-locale fixture parses")
        .integrate()
        .expect("the two-locale fixture integrates");

    const JSON_HOME_FR: &[u8] = br#"{"contentVersion":"1.0.0","title":"Accueil","blocks":[{}]}"#;
    let port = port(&[
        ("pages/home.en-001.json", JSON_HOME),
        ("pages/home.fr-001.json", JSON_HOME_FR),
        ("pages/guide.en-001.json", JSON_GUIDE),
        ("pages/guide.en-001.md", MD_GUIDE),
        ("pages/notes.en-001.md", MD_NOTES),
        ("pages/vault.en-001.json", JSON_VAULT),
    ]);
    let seal = seal_whole_candidate_v1(&snapshot, &port)
        .expect("a candidate whose Page is authored in two locales seals");

    // Four Pages, five representations: the second locale is a sealed representation of its own.
    assert_eq!(
        seal.representations().len(),
        5,
        "every authored representation is sealed, not one per Page"
    );
    let home_locales: Vec<&str> = seal
        .representations()
        .iter()
        .filter(|sealed| sealed.declared_route().ends_with("/home"))
        .map(|sealed| sealed.declared_locale())
        .collect();
    assert_eq!(
        home_locales,
        vec!["en-001", "fr-001"],
        "both authored locales of the Home are sealed, in authored order"
    );

    let french = seal
        .representations()
        .iter()
        .find(|sealed| sealed.declared_route() == "/fr-001/home")
        .expect("the French representation is sealed");
    let english = seal
        .representations()
        .iter()
        .find(|sealed| sealed.declared_route() == "/en-001/home")
        .expect("the English representation is sealed");
    assert_ne!(
        english.owner(),
        french.owner(),
        "a locale is part of the qualified owner, so the two representations are distinct owners"
    );
    for sealed in [english, french] {
        assert_eq!(sealed.declared_members(), vec![SourceCandidateKind::Json]);
        assert_eq!(sealed.chosen(), SourceCandidateKind::Json);
        let expected = if sealed.declared_locale() == "fr-001" {
            "pages/home.fr-001.json"
        } else {
            "pages/home.en-001.json"
        };
        assert_eq!(
            sealed.chosen_locator(),
            expected,
            "each locale selects its own declared member"
        );
        assert_eq!(sealed.confirmed_absent_count(), 0);
    }
    assert_ne!(
        french.chosen_sha256(),
        english.chosen_sha256(),
        "the two locales carry different authored bytes"
    );

    // The seal covers both, and the same evidence seals to the same identity.
    let again = seal_whole_candidate_v1(&snapshot, &port).expect("the same evidence seals again");
    assert_eq!(again.digest(), seal.digest());
    println!(
        "n147_07 representations={} home_locales={home_locales:?} digest={}",
        seal.representations().len(),
        seal.digest()
    );
}
