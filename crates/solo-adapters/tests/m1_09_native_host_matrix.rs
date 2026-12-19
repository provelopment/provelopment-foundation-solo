//! M1-09 native filesystem/host evidence matrix (S13, attempt 1).
//!
//! One integration target that maps the mandatory native behaviour matrix NF-01 to NF-14 to real
//! host observations through this crate's public API and `std` only. Every case uses a uniquely
//! named task-owned scratch tree and removes it on drop; no case touches repository content, an
//! Owner file or shared state.
//!
//! Host gating is truthful: Group A rows (NF-01 to NF-03) run on both hosts, Group B rows (NF-04
//! to NF-08) are Linux-only and Group C rows (NF-09 to NF-13) are Windows-only. A case gated out
//! on the counterpart host is recorded in the M1-09 report as host-inapplicable, never as a pass.
//! A case that needs the CI fixture filesystems keeps the baseline loud-failure convention: a
//! missing fixture variable is a failure on Linux, never a quiet skip.
//!
//! Every case prints one stable evidence line beginning `m1_09 ` with the row identity, the host
//! facts and the observed refusal tokens, so the raw job log carries the outcome.

use std::fs;
use std::path::{Path, PathBuf};

use solo_adapters::{ContentRootCapability, RootProvenanceV1};
use solo_application::{SourceReadOutcomeV1, SourceReadRefusalKind, read_declared_source_v1};
use solo_domain::{
    SourceCandidateDraftV1, SourceCandidateKind, SourceCandidatePathV1, SourceCandidateSetV1,
};

/// The trust assertion every fixture makes: the operator designated this directory.
const TRUSTED: RootProvenanceV1 = RootProvenanceV1::OperatorDesignatedContentRoot;

/// The body of an authored JSON candidate used by the confinement cases.
const JSON_BODY: &[u8] = br#"{"contentVersion":"1.0.0"}"#;

/// The Markdown source of the minimal M1-09 candidate (NF-01 to NF-03).
const HOME_MARKDOWN: &[u8] = b"# Home\n\nA body.\n";

/// The directory a scratch tree is created in.
///
/// On Linux the confined reader takes an immutable `FICLONE` clone, so every fixture must be on
/// the reflink-capable fixture filesystem the workflow exports; a missing value is a loud
/// failure, exactly as the accepted suites do. Windows and other hosts keep the runner temp dir.
fn scratch_parent() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        match std::env::var_os("SOLO_TEST_SOURCE_FS_ROOT") {
            Some(root) if !root.is_empty() => PathBuf::from(root),
            _ => panic!(
                "SOLO_TEST_SOURCE_FS_ROOT must name the M1-09 reflink fixture filesystem; refusing to run the native host matrix on an unverified filesystem"
            ),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::env::temp_dir()
    }
}

/// A task-owned scratch tree with a `content/pages` root, removed on drop.
struct Scratch {
    base: PathBuf,
}

impl Scratch {
    fn new(label: &str) -> Self {
        Self::on(scratch_parent(), label)
    }

    /// A scratch tree created inside an explicitly chosen directory.
    fn on(parent: PathBuf, label: &str) -> Self {
        let base = parent.join(format!("solo-m1-09-{}-{label}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("content").join("pages"))
            .expect("create scratch content root");
        Self { base }
    }

    fn content(&self) -> PathBuf {
        self.base.join("content")
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.content().join(relative)
    }

    fn write(&self, relative: &str, bytes: &[u8]) {
        if let Some(parent) = self.path(relative).parent() {
            fs::create_dir_all(parent).expect("create fixture parent");
        }
        fs::write(self.path(relative), bytes).expect("write fixture");
    }

    fn capability(&self) -> ContentRootCapability {
        let capability = ContentRootCapability::adopt_bootstrap_path(&self.content(), TRUSTED)
            .expect("adopt the scratch content root");
        // The trust input is explicit and recorded, never inferred from the path.
        assert_eq!(capability.provenance(), TRUSTED);
        capability
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

/// A disposable artefact store root whose parent is private, removed on drop.
struct StoreRoot {
    base: PathBuf,
    root: PathBuf,
}

impl StoreRoot {
    fn new(label: &str) -> Self {
        let base =
            scratch_parent().join(format!("solo-m1-09-store-{}-{label}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir(&base).expect("the private base directory");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&base, fs::Permissions::from_mode(0o700)).expect("a private base");
        }
        let root = base.join("store");
        Self { base, root }
    }
}

impl Drop for StoreRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn locator(path: &str, kind: SourceCandidateKind) -> SourceCandidatePathV1 {
    match SourceCandidatePathV1::parse(path, kind) {
        Ok(value) => value,
        Err(error) => panic!("{path} must be an accepted locator: {error}"),
    }
}

fn declaration(json: Option<&str>, markdown: Option<&str>) -> SourceCandidateSetV1 {
    let mut draft = SourceCandidateDraftV1::new();
    if let Some(path) = json {
        draft
            .json(locator(path, SourceCandidateKind::Json))
            .expect("json declared once");
    }
    if let Some(path) = markdown {
        draft
            .markdown(locator(path, SourceCandidateKind::Markdown))
            .expect("markdown declared once");
    }
    draft.build().expect("a non-empty declaration")
}

fn chosen(outcome: SourceReadOutcomeV1) -> solo_application::ReadSourceCandidateV1 {
    match outcome {
        SourceReadOutcomeV1::Chosen(choice) => choice,
        SourceReadOutcomeV1::Refused(refusal) => {
            panic!("expected a chosen body, got refusal {refusal}")
        }
    }
}

fn refused(outcome: SourceReadOutcomeV1) -> (SourceReadRefusalKind, String) {
    match outcome {
        SourceReadOutcomeV1::Refused(refusal) => (refusal.kind(), refusal.code().to_owned()),
        SourceReadOutcomeV1::Chosen(choice) => {
            panic!("expected a refusal, got the {} body", choice.member())
        }
    }
}

fn host_facts() -> String {
    format!(
        "os={} arch={}",
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

/// The filesystem fact for `path`: the mount type the kernel reports for that path on Linux.
#[cfg(target_os = "linux")]
fn filesystem_type(path: &Path) -> Option<String> {
    let canonical = fs::canonicalize(path).ok()?;
    let table = fs::read_to_string("/proc/self/mountinfo").ok()?;
    let mut best: Option<(usize, String)> = None;
    for line in table.lines() {
        let Some((left, right)) = line.split_once(" - ") else {
            continue;
        };
        let fields: Vec<&str> = left.split_whitespace().collect();
        if fields.len() < 5 {
            continue;
        }
        let mount_point = fields[4];
        if !canonical.starts_with(mount_point) {
            continue;
        }
        let fstype = right.split_whitespace().next().unwrap_or_default();
        let length = mount_point.len();
        if best.as_ref().is_none_or(|(seen, _)| length >= *seen) {
            best = Some((length, fstype.to_owned()));
        }
    }
    best.map(|(_, fstype)| fstype)
}

/// The filesystem type of the Windows volume that holds the runner temp directory.
///
/// The Windows job runs on the runner's NTFS volume; this reads the host's own answer through
/// the operating system's `fsutil fsinfo volumeinfo` so the row records the volume and
/// filesystem fact rather than assuming it.
#[cfg(windows)]
fn windows_volume_filesystem() -> String {
    use std::path::Prefix;
    let Ok(temp) = std::env::temp_dir().canonicalize() else {
        return "unknown".to_owned();
    };
    let letter = temp
        .components()
        .next()
        .and_then(|component| match component {
            std::path::Component::Prefix(prefix) => match prefix.kind() {
                Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => Some(letter),
                _ => None,
            },
            _ => None,
        });
    let Some(letter) = letter else {
        return "unknown".to_owned();
    };
    let drive = format!("{}:", letter as char);
    let Ok(output) = std::process::Command::new("fsutil")
        .args(["fsinfo", "volumeinfo", &drive])
        .output()
    else {
        return "unknown".to_owned();
    };
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        if let Some((name, value)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("File System Name")
        {
            return value.trim().to_owned();
        }
    }
    "unknown".to_owned()
}

/// The host filesystem fact printed on every evidence line, so each row carries it.
#[cfg(target_os = "linux")]
fn host_fs_fact(path: &Path) -> String {
    format!(
        "fstype={}",
        filesystem_type(path).unwrap_or_else(|| "unknown".to_owned())
    )
}

/// The host filesystem fact printed on every evidence line, so each row carries it.
#[cfg(windows)]
fn host_fs_fact(_path: &Path) -> String {
    format!("volume_fs={}", windows_volume_filesystem())
}

/// The host filesystem fact printed on every evidence line, so each row carries it.
#[cfg(not(any(target_os = "linux", windows)))]
fn host_fs_fact(_path: &Path) -> String {
    "fstype=unknown".to_owned()
}

/// Emits one evidence line to the raw process stdout, bypassing the test harness capture.
///
/// `cargo test` captures `println!` output for a passing test, so a captured line never reaches
/// the CI job log. A direct write to the stdout handle is not captured: the observed outcome,
/// the filesystem facts and the refusal tokens become durable evidence in the raw job log.
fn emit_evidence(line: &str) {
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

/// The minimal schema 2.0.0 candidate with no graphic: one Entity, one Facet, one Site, one Page,
/// one Markdown representation. It is the fixture NF-01 to NF-03 assemble, store and reload.
const M1_09_MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [ { "facetId": "main", "siteId": "corporate",
    "canonical": "https://example.org", "landing": "home" } ],
  "entity": { "id": "acme", "label": "Acme",
    "facets": [ { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [ { "id": "home", "label": "Home", "entryPaths": ["/home"],
          "representations": [ { "locale": "en-001", "route": { "path": "/en-001/home" },
            "sourceCandidates": { "markdown": "pages/home.en-001.md" } } ] } ] } ] } ] }
}"#;

/// The approved catalogue digest the fixture asserts, from the same authority the product binds.
const APPROVED_CATALOGUE_SHA256: &str =
    "ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7";

/// Copies one directory tree of regular files without dereferencing links.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create a scratch directory");
    for entry in fs::read_dir(from).expect("read a product directory") {
        let entry = entry.expect("a product directory entry");
        let file_type = entry.file_type().expect("a product file type");
        assert!(!file_type.is_symlink(), "the tracked product holds no link");
        let target = to.join(entry.file_name());
        if file_type.is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy one product file");
        }
    }
}

/// A disposable copy of the installed approved Platform library, removed on drop.
struct PlatformFixture {
    base: PathBuf,
    platform: PathBuf,
}

impl PlatformFixture {
    fn new(label: &str) -> Self {
        let base = scratch_parent().join(format!(
            "solo-m1-09-platform-{}-{label}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let platform = base.join("platform");
        copy_tree(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../platform"),
            &platform,
        );
        Self { base, platform }
    }

    fn capability(&self) -> solo_adapters::PlatformRootCapabilityV1 {
        solo_adapters::PlatformRootCapabilityV1::adopt_bootstrap_path(
            &self.platform,
            solo_application::PlatformRootProvenanceV1::OperatorDesignatedPlatformRoot,
        )
        .expect("the scratch Platform root is adoptable")
    }

    fn catalogue(&self) -> Catalogue {
        let bytes = fs::read(self.platform.join("assets").join("catalogue-1.0.0.json"))
            .expect("the installed catalogue is present");
        assert_eq!(
            solo_application::sha256_media_worker_bytes_v1(&bytes).to_hex(),
            APPROVED_CATALOGUE_SHA256,
            "the installed catalogue is the approved one"
        );
        let model = solo_adapters::parse_platform_asset_catalogue_v1(&bytes, "1.0.0")
            .expect("the strict parser accepts the installed catalogue");
        Catalogue { model, bytes }
    }
}

impl Drop for PlatformFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

/// The installed approved catalogue, parsed strictly, with the exact bytes it came from.
struct Catalogue {
    model: solo_application::PlatformAssetCatalogueV1,
    bytes: Vec<u8>,
}

/// Builds the one real candidate and assembles its publication artefact through the public seam.
///
/// The manifest declares no graphic, so no confined media worker is invoked: the placeholder
/// executable path is never spawned. Everything else is the production path a caller uses.
fn build_no_graphics_artefact(
    entity: &Scratch,
    platform: &PlatformFixture,
) -> solo_adapters::publication_artefact::PublicationArtefactV1 {
    let snapshot = solo_adapters::SiteManifestSourceV2::adopt(M1_09_MANIFEST.as_bytes())
        .unwrap_or_else(|error| panic!("the M1-09 fixture manifest must parse: {error}"))
        .integrate()
        .unwrap_or_else(|error| panic!("the M1-09 fixture manifest must integrate: {error}"));
    let model = snapshot.candidate().entity();
    let facet = model.facets()[0].id().clone();
    let site = model.facets()[0].sites()[0].id().clone();
    let page = model.facets()[0].sites()[0].pages()[0].id().clone();
    let target = solo_application::preflight_domain::QualifiedOwnerV1::representation(
        model.id().clone(),
        facet,
        site,
        page,
        solo_application::preflight_domain::LocaleKeyV1::from_already_canonical("en-001")
            .expect("canonical locale"),
    );
    let catalogue = platform.catalogue();
    let request = solo_application::PlatformSourceRequestV1 {
        selection: solo_application::PlatformRootSelectionV1::adopt(
            solo_application::PlatformRootProvenanceV1::OperatorDesignatedPlatformRoot,
        ),
        selected_version: "1.0.0",
        catalogue: &catalogue.model,
        catalogue_bytes: &catalogue.bytes,
    };
    let entity_capability = entity.capability();
    let platform_capability = platform.capability();
    let candidate = solo_adapters::unify_candidate_v1(
        &snapshot,
        &target,
        solo_application::GraphicPackageLimitsV1::hard(),
        request,
        &entity_capability,
        &platform_capability,
        Path::new("m1-09-no-graphic-worker-not-invoked"),
    )
    .unwrap_or_else(|refusal| panic!("the M1-09 fixture candidate must unify: {refusal}"));
    solo_adapters::publication_artefact::from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the M1-09 fixture artefact must assemble: {refusal}"))
}

/// NF-01 — a stored artefact reloads through the verified-reload authority against the trusted
/// expected identity and returns the stored bytes, digest, inventory and visibility.
#[test]
fn m1_09_nf01_verified_reload_returns_stored_bytes_digest_inventory_and_visibility() {
    use solo_adapters::publication_artefact::{
        SealedServingIdentityV1, VerifiedServingArtefactV1, publication_artefact_sha256_v1,
    };
    use solo_domain::RepresentationVisibilityV1;

    let entity = Scratch::new("nf01-entity");
    entity.write("pages/home.en-001.md", HOME_MARKDOWN);
    let platform = PlatformFixture::new("nf01");
    let artefact = build_no_graphics_artefact(&entity, &platform);
    let store = StoreRoot::new("nf01");
    artefact
        .store(&store.root)
        .expect("the artefact stores on the native host");
    let identity = SealedServingIdentityV1::new(
        artefact.manifest_sha256(),
        artefact.candidate_digest(),
        artefact.inventory_sha256(),
    );
    let verified =
        VerifiedServingArtefactV1::verify(&store.root, &identity).unwrap_or_else(|refusal| {
            panic!("the stored artefact must verify against the expected identity: {refusal}")
        });
    let reloaded = verified.artefact();
    assert_eq!(reloaded.inventory_sha256(), identity.inventory_sha256());
    assert_eq!(reloaded.manifest_sha256(), identity.manifest_sha256());
    assert_eq!(reloaded.candidate_digest(), identity.candidate_digest());
    assert_eq!(reloaded.inventory(), artefact.inventory());
    assert!(reloaded.inventory().contains("page\t0\t"));
    let page = reloaded
        .page("https://example.org/en-001/home")
        .expect("the reloaded Page resolves at its canonical URL");
    assert_eq!(page.visibility(), Some(RepresentationVisibilityV1::Public));
    assert_eq!(
        page.html(),
        artefact
            .page("https://example.org/en-001/home")
            .expect("the assembled Page")
            .html(),
        "the reload returns the stored Page bytes"
    );
    assert_eq!(
        publication_artefact_sha256_v1(page.html()),
        page.html_sha256(),
        "the reloaded digest names the reloaded bytes"
    );
    emit_evidence(&format!(
        "m1_09 nf01 host={} {} mechanism={} reload=verified visibility=public inventory_sha256={}",
        host_facts(),
        host_fs_fact(&store.base),
        entity.capability().mechanism(),
        reloaded.inventory_sha256()
    ));
}

/// NF-02 — a store whose content, inventory or expected identity does not match is refused with a
/// typed refusal and yields no serving authority. A refusal is never a reload success.
#[test]
fn m1_09_nf02_reload_refusal_on_a_mismatched_store() {
    use solo_adapters::publication_artefact::{
        INVENTORY_FILE_V1, PublicationArtefactRefusalKindV1, PublicationArtefactV1,
        SealedServingIdentityV1, VerifiedServingArtefactV1, page_file_v1,
        publication_artefact_sha256_v1,
    };

    let entity = Scratch::new("nf02-entity");
    entity.write("pages/home.en-001.md", HOME_MARKDOWN);
    let platform = PlatformFixture::new("nf02");
    let artefact = build_no_graphics_artefact(&entity, &platform);
    let store = StoreRoot::new("nf02");
    artefact
        .store(&store.root)
        .expect("the fixture artefact stores");
    let identity = SealedServingIdentityV1::new(
        artefact.manifest_sha256(),
        artefact.candidate_digest(),
        artefact.inventory_sha256(),
    );

    // 1. Another expected identity: each of the three identity facts is refused on its own.
    let wrong_inventory = SealedServingIdentityV1::new(
        artefact.manifest_sha256(),
        artefact.candidate_digest(),
        "0000000000000000000000000000000000000000000000000000000000000000",
    );
    let refusal = VerifiedServingArtefactV1::verify(&store.root, &wrong_inventory)
        .expect_err("a mismatched expected inventory digest must not mint a serving authority");
    assert_eq!(
        refusal.kind(),
        PublicationArtefactRefusalKindV1::CorruptRecord
    );
    assert_eq!(refusal.detail(), "expected-inventory-digest");

    let wrong_candidate = SealedServingIdentityV1::new(
        artefact.manifest_sha256(),
        "1111111111111111111111111111111111111111111111111111111111111111",
        artefact.inventory_sha256(),
    );
    let refusal = VerifiedServingArtefactV1::verify(&store.root, &wrong_candidate)
        .expect_err("a store that is not the expected candidate must not mint a serving authority");
    assert_eq!(
        refusal.kind(),
        PublicationArtefactRefusalKindV1::CorruptRecord
    );
    assert_eq!(refusal.detail(), "expected-identity");

    let wrong_manifest = SealedServingIdentityV1::new(
        "2222222222222222222222222222222222222222222222222222222222222222",
        artefact.candidate_digest(),
        artefact.inventory_sha256(),
    );
    let refusal = VerifiedServingArtefactV1::verify(&store.root, &wrong_manifest).expect_err(
        "a store that is not the expected manifest revision must not mint a serving authority",
    );
    assert_eq!(
        refusal.kind(),
        PublicationArtefactRefusalKindV1::CorruptRecord
    );
    assert_eq!(refusal.detail(), "expected-identity");

    // 2. A store whose recorded inventory is internally consistent but names a Page digest the
    //    stored bytes do not have: the content mismatch is refused as a corrupt record.
    let inventory_path = store.root.join(INVENTORY_FILE_V1);
    let original_inventory =
        fs::read_to_string(&inventory_path).expect("read the stored inventory");
    let html_digest = publication_artefact_sha256_v1(
        artefact
            .page("https://example.org/en-001/home")
            .expect("the assembled Page")
            .html(),
    );
    assert_eq!(
        original_inventory.matches(html_digest.as_str()).count(),
        1,
        "the inventory names the Page digest once"
    );
    let (body, _) = original_inventory
        .rsplit_once("inventory-sha256\t")
        .expect("the inventory trailer");
    let tampered_body = body.replacen(html_digest.as_str(), &"0".repeat(64), 1);
    assert_ne!(
        tampered_body, body,
        "the fixture must change the recorded digest"
    );
    let tampered_inventory = format!(
        "{tampered_body}inventory-sha256\t{}\n",
        publication_artefact_sha256_v1(tampered_body.as_bytes())
    );
    fs::write(&inventory_path, &tampered_inventory).expect("rewrite the inventory");
    let refusal = PublicationArtefactV1::load(&store.root)
        .expect_err("a store whose recorded digest disagrees with its bytes must not reload");
    assert_eq!(
        refusal.kind(),
        PublicationArtefactRefusalKindV1::CorruptRecord
    );
    fs::write(&inventory_path, &original_inventory).expect("restore the inventory");

    // 3. A store whose Page bytes were changed after it was written is refused by the pinned load.
    let page_path = store.root.join(page_file_v1(0));
    let original_page = fs::read(&page_path).expect("read the stored Page");
    fs::write(&page_path, b"tampered").expect("tamper the stored Page");
    let refusal = VerifiedServingArtefactV1::verify(&store.root, &identity)
        .expect_err("a tampered store must not mint a serving authority");
    assert_eq!(
        refusal.kind(),
        PublicationArtefactRefusalKindV1::CorruptRecord
    );
    fs::write(&page_path, &original_page).expect("restore the stored Page");

    // The untampered store still verifies: the refusals came from the mismatches.
    VerifiedServingArtefactV1::verify(&store.root, &identity)
        .expect("the restored store verifies against its expected identity");
    emit_evidence(&format!(
        "m1_09 nf02 host={} {} mismatched_identity=corrupt-record tampered_inventory=corrupt-record tampered_bytes=corrupt-record restored=verified",
        host_facts(),
        host_fs_fact(&store.base)
    ));
}

/// Applies one ACL fixture to a directory through the host's own tool (Windows only).
#[cfg(windows)]
fn windows_icacls(directory: &Path, arguments: &[&str]) {
    let status = std::process::Command::new("icacls")
        .arg(directory)
        .args(arguments)
        .status()
        .expect("icacls is present on this host");
    assert!(status.success(), "the ACL fixture must be applied");
}

/// NF-03 — a store root or parent that fails the host precondition is refused rather than written.
#[test]
fn m1_09_nf03_store_root_precondition_refusal() {
    use solo_adapters::publication_artefact::PublicationArtefactRefusalKindV1;

    let entity = Scratch::new("nf03-entity");
    entity.write("pages/home.en-001.md", HOME_MARKDOWN);
    let platform = PlatformFixture::new("nf03");
    let artefact = build_no_graphics_artefact(&entity, &platform);

    // 1. An existing root is refused rather than written into.
    let occupied = StoreRoot::new("nf03-occupied");
    fs::create_dir(&occupied.root).expect("create the occupied root");
    let refusal = artefact
        .store(&occupied.root)
        .expect_err("an existing root must be refused");
    assert_eq!(
        refusal.kind(),
        PublicationArtefactRefusalKindV1::ForeignRecord
    );
    assert_eq!(refusal.detail(), "root-exists");
    assert_eq!(
        fs::read_dir(&occupied.root)
            .expect("list the occupied root")
            .count(),
        0,
        "nothing is written into the occupied root"
    );

    // 2. A parent that group or others can write to (a foreign write grant) is refused before any
    //    entry is created.
    let untrusted = StoreRoot::new("nf03-untrusted");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&untrusted.base, fs::Permissions::from_mode(0o777))
            .expect("the world-writable parent fixture");
    }
    #[cfg(windows)]
    windows_icacls(&untrusted.base, &["/grant", "*S-1-1-0:(W)"]);
    let refusal = artefact
        .store(&untrusted.root)
        .expect_err("an untrusted parent must be refused");
    assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Io);
    assert_eq!(refusal.detail(), "parent-untrusted");
    assert!(
        !untrusted.root.exists(),
        "no root is created under an untrusted parent"
    );

    // 3. A root under an absent parent cannot be adopted and is refused rather than created.
    let missing_base = scratch_parent().join(format!("solo-m1-09-absent-{}", std::process::id()));
    let _ = fs::remove_dir_all(&missing_base);
    let absent_root = missing_base.join("store");
    let refusal = artefact
        .store(&absent_root)
        .expect_err("a root under an absent parent must be refused");
    assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Io);
    assert!(
        !absent_root.exists(),
        "no root is created under an absent parent"
    );

    emit_evidence(&format!(
        "m1_09 nf03 host={} {} occupied=foreign-record untrusted=parent-untrusted absent=io-refused",
        host_facts(),
        host_fs_fact(&entity.base)
    ));
}

/// Group B — Linux native confinement, immutable instant and reflink rows (NF-04 to NF-08).
#[cfg(target_os = "linux")]
mod linux_matrix {
    use super::*;
    use solo_application::preflight_domain::{AssetNamespace, AssetReferenceV1};
    use solo_application::{EntityAssetSourceV1, GraphicAssetReadPort};

    /// Every mount point beneath `/proc/` reported by the kernel's mount table.
    fn mounts_beneath_proc() -> Vec<String> {
        let Ok(table) = fs::read_to_string("/proc/self/mountinfo") else {
            return Vec::new();
        };
        table
            .lines()
            .filter_map(|line| {
                let (left, _) = line.split_once(" - ")?;
                let fields: Vec<&str> = left.split_whitespace().collect();
                let mount_point = fields.get(4)?;
                if mount_point.starts_with("/proc/") {
                    Some((*mount_point).to_owned())
                } else {
                    None
                }
            })
            .collect()
    }

    fn kernel_release() -> String {
        fs::read_to_string("/proc/sys/kernel/osrelease")
            .map(|text| text.trim().to_owned())
            .unwrap_or_default()
    }

    /// Every file descriptor this process holds on the scratch tree, by its real path.
    fn descriptors_under(path: &Path) -> usize {
        let root = fs::canonicalize(path).expect("canonicalise the scratch tree");
        let entries = match fs::read_dir("/proc/self/fd") {
            Ok(entries) => entries,
            Err(error) => panic!("read /proc/self/fd: {error}"),
        };
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| fs::read_link(entry.path()).ok())
            .filter(|target| target.starts_with(&root))
            .count()
    }

    fn create_file_link(target: &Path, link: &Path) {
        std::os::unix::fs::symlink(target, link).expect("create a file symlink fixture");
    }

    fn create_directory_link(target: &Path, link: &Path) {
        std::os::unix::fs::symlink(target, link).expect("create a directory symlink fixture");
    }

    /// NF-04 — Linux no-follow confinement: leaf, intermediate and root links are each refused; a
    /// type-mismatched component is refused and never mistaken for absence; an absent component
    /// is its own typed absence outcome.
    #[test]
    fn m1_09_nf04_linux_no_follow_confinement() {
        // A leaf that is a symbolic link.
        let leaf = Scratch::new("nf04-leaf-link");
        leaf.write("pages/real.en-001.json", JSON_BODY);
        create_file_link(
            &leaf.path("pages/real.en-001.json"),
            &leaf.path("pages/link.en-001.json"),
        );
        let leaf_capability = leaf.capability();
        let candidates = declaration(Some("pages/link.en-001.json"), None);
        let (leaf_kind, leaf_code) =
            refused(read_declared_source_v1(&leaf_capability, &candidates));
        assert_eq!(leaf_kind, SourceReadRefusalKind::UnsafeLocation);
        assert_eq!(leaf_code, "SOURCE_UNSAFE_PATH");

        // An intermediate directory component that is a symbolic link.
        let middle = Scratch::new("nf04-middle-link");
        middle.write("elsewhere/deep.en-001.json", JSON_BODY);
        create_directory_link(&middle.path("elsewhere"), &middle.path("pages/linked"));
        let middle_capability = middle.capability();
        let candidates = declaration(Some("pages/linked/deep.en-001.json"), None);
        let (middle_kind, middle_code) =
            refused(read_declared_source_v1(&middle_capability, &candidates));
        assert_eq!(middle_kind, SourceReadRefusalKind::UnsafeLocation);
        assert_eq!(middle_code, "SOURCE_UNSAFE_PATH");

        // A root that is a symbolic link is refused at adoption.
        let root_link = Scratch::new("nf04-root-link");
        root_link.write("pages/p.en-001.json", JSON_BODY);
        let linked_root = root_link.base.join("content-link");
        create_directory_link(&root_link.content(), &linked_root);
        let root_code = match ContentRootCapability::adopt_bootstrap_path(&linked_root, TRUSTED) {
            Ok(_) => panic!("a root that is a symbolic link must not be adopted"),
            Err(refusal) => {
                assert_eq!(refusal.kind(), SourceReadRefusalKind::UnsafeLocation);
                refusal.code().to_owned()
            }
        };

        // Type-mismatched components are refused, never mistaken for absence.
        let mismatch = Scratch::new("nf04-type-mismatch");
        fs::create_dir_all(mismatch.path("pages/dir.en-001.json"))
            .expect("directory at the leaf name");
        fs::write(mismatch.path("pages/notdir"), b"x")
            .expect("regular file where a directory is required");
        let mismatch_capability = mismatch.capability();
        let candidates = declaration(Some("pages/dir.en-001.json"), None);
        let (dir_kind, dir_code) =
            refused(read_declared_source_v1(&mismatch_capability, &candidates));
        assert_eq!(dir_kind, SourceReadRefusalKind::UnsafeLocation);
        assert_eq!(dir_code, "SOURCE_UNSAFE_PATH");
        let candidates = declaration(Some("pages/notdir/deep.en-001.json"), None);
        let (notdir_kind, notdir_code) =
            refused(read_declared_source_v1(&mismatch_capability, &candidates));
        assert_eq!(notdir_kind, SourceReadRefusalKind::UnsafeLocation);
        assert_eq!(notdir_code, "SOURCE_UNSAFE_PATH");

        // An absent component is its own typed absence outcome, distinct from every refusal.
        let candidates = declaration(Some("pages/missing/deep.en-001.json"), None);
        let (absent_kind, absent_code) =
            refused(read_declared_source_v1(&mismatch_capability, &candidates));
        assert_eq!(absent_kind, SourceReadRefusalKind::NoneEffective);
        assert_eq!(absent_code, "SOURCE_NONE_EFFECTIVE");

        emit_evidence(&format!(
            "m1_09 nf04 host={} {} kernel={} leaf_link={} middle_link={} root_link={} type_mismatch_leaf={} type_mismatch_dir={} absent={}",
            host_facts(),
            host_fs_fact(&leaf.base),
            kernel_release(),
            leaf_code,
            middle_code,
            root_code,
            dir_code,
            notdir_code,
            absent_code
        ));
    }

    /// NF-05 — `/proc` adopted as the root: a descendant open beneath it is observed as the real
    /// kernel answers. The public locator namespaces are the only descendant paths available, so
    /// the outcome the kernel returns is recorded as found and never inferred or waived.
    #[test]
    fn m1_09_nf05_linux_proc_descendant_confinement() {
        let mounts = mounts_beneath_proc();
        let mount_names = if mounts.is_empty() {
            "none".to_owned()
        } else {
            mounts.join(",")
        };
        match ContentRootCapability::adopt_bootstrap_path(Path::new("/proc"), TRUSTED) {
            Ok(capability) => {
                let candidates = declaration(Some("pages/probe.en-001.json"), None);
                let (kind, code) = match read_declared_source_v1(&capability, &candidates) {
                    SourceReadOutcomeV1::Refused(refusal) => {
                        (refusal.kind(), refusal.code().to_owned())
                    }
                    SourceReadOutcomeV1::Chosen(choice) => panic!(
                        "a descendant beneath /proc must never be read as a chosen body (got {})",
                        choice.member()
                    ),
                };
                let reference = AssetReferenceV1::parse(AssetNamespace::Entity, "m109/probe.png")
                    .expect("an accepted Entity asset reference");
                let asset = match GraphicAssetReadPort::read_entity_asset(
                    &capability,
                    &reference,
                    65_536,
                ) {
                    EntityAssetSourceV1::Present { .. } => {
                        panic!("a descendant beneath /proc must never produce an asset source")
                    }
                    EntityAssetSourceV1::Refused(refusal) => {
                        format!("refused:{}", refusal.code())
                    }
                };
                emit_evidence(&format!(
                    "m1_09 nf05 host={} kernel={} root=/proc adopted=true descendant={} asset={} mounts_beneath_proc={} mounts={}",
                    host_facts(),
                    kernel_release(),
                    code,
                    asset,
                    mounts.len(),
                    mount_names
                ));
                assert!(
                    matches!(
                        kind,
                        SourceReadRefusalKind::UnsafeLocation
                            | SourceReadRefusalKind::NoneEffective
                    ),
                    "the kernel answers the descendant probe with a typed refusal or absence, never a body"
                );
            }
            Err(refusal) => {
                emit_evidence(&format!(
                    "m1_09 nf05 host={} kernel={} root=/proc adopted=false refusal={} mounts_beneath_proc={} mounts={}",
                    host_facts(),
                    kernel_release(),
                    refusal.code(),
                    mounts.len(),
                    mount_names
                ));
                assert_eq!(refusal.kind(), SourceReadRefusalKind::UnsafeLocation);
            }
        }
    }

    /// NF-06 — one object reachable through a second directory entry (a hard link) is refused as
    /// a two-name object; the single-name control reads normally.
    #[test]
    fn m1_09_nf06_linux_duplicate_name_refusal() {
        let scratch = Scratch::new("nf06-duplicate");
        scratch.write("pages/p.en-001.json", JSON_BODY);
        let capability = scratch.capability();
        let candidates = declaration(Some("pages/p.en-001.json"), None);
        let control = chosen(read_declared_source_v1(&capability, &candidates));
        assert_eq!(control.bytes(), JSON_BODY);

        fs::create_dir_all(scratch.path("pages/holding")).expect("holding directory");
        fs::hard_link(
            scratch.path("pages/p.en-001.json"),
            scratch.path("pages/holding/second.json"),
        )
        .expect("create a second directory entry for the same object");
        let (kind, code) = refused(read_declared_source_v1(&capability, &candidates));
        assert_eq!(kind, SourceReadRefusalKind::IdentityCollision);
        assert_eq!(code, "SOURCE_COLLISION");

        emit_evidence(&format!(
            "m1_09 nf06 host={} kernel={} fstype={:?} control=chosen second_name={} class=two-name-object",
            host_facts(),
            kernel_release(),
            filesystem_type(&scratch.content()),
            code
        ));
    }

    /// NF-07 — the Linux immutable instant on a reflink filesystem: bytes taken from an anonymous
    /// copy-on-write clone survive an in-place rewrite of the source, leave no named destination
    /// and re-snapshot fresh bytes on a second read.
    #[test]
    fn m1_09_nf07_linux_reflink_immutable_instant() {
        let Some(fixture_root) = std::env::var_os("SOLO_TEST_SOURCE_FS_ROOT") else {
            panic!(
                "SOLO_TEST_SOURCE_FS_ROOT must name the M1-09 reflink fixture filesystem; the NF-07 proof cannot run without it"
            );
        };
        let scratch = Scratch::on(PathBuf::from(fixture_root), "nf07-reflink");
        let fstype = filesystem_type(&scratch.content()).unwrap_or_default();
        assert_eq!(
            fstype, "btrfs",
            "NF-07 requires a reflink-capable Linux filesystem (the Btrfs fixture)"
        );
        scratch.write("pages/p.en-001.json", JSON_BODY);
        let capability = scratch.capability();
        let candidates = declaration(Some("pages/p.en-001.json"), None);
        let pages_dir = scratch.path("pages");
        let entries_before = fs::read_dir(&pages_dir).expect("list pages").count();
        let fds_before = descriptors_under(&scratch.base);

        let first = chosen(read_declared_source_v1(&capability, &candidates));
        assert_eq!(first.bytes(), JSON_BODY);

        // An in-place rewrite of the source after the first instant was taken.
        let rewritten: &[u8] = br#"{"contentVersion":"1.0.0","note":"second"}"#;
        scratch.write("pages/p.en-001.json", rewritten);

        // The first instant is the bytes that were taken; the second read re-snapshots fresh bytes.
        assert_eq!(first.bytes(), JSON_BODY);
        let second = chosen(read_declared_source_v1(&capability, &candidates));
        assert_eq!(second.bytes(), rewritten);
        assert_ne!(first.fingerprint(), second.fingerprint());

        assert_eq!(
            fs::read_dir(&pages_dir).expect("list pages").count(),
            entries_before,
            "the snapshot must never create a named destination"
        );
        assert_eq!(
            descriptors_under(&scratch.base),
            fds_before,
            "every snapshot descriptor must be closed before the read returns"
        );
        assert!(
            capability.mechanism().contains("ficlone")
                && capability.mechanism().contains("otmpfile"),
            "the Linux mechanism names the anonymous clone: {}",
            capability.mechanism()
        );
        emit_evidence(&format!(
            "m1_09 nf07 host={} kernel={} fstype={} mechanism={} first=snapshot second=fresh named_entries={} leaked_fds=0",
            host_facts(),
            kernel_release(),
            fstype,
            capability.mechanism(),
            entries_before
        ));
    }

    /// NF-08 — on a Linux filesystem that genuinely lacks reflink the same operation is a typed
    /// Unsupported refusal, never a silent copy.
    #[test]
    fn m1_09_nf08_linux_reflink_refusal_without_reflink() {
        let Some(fixture_root) = std::env::var_os("SOLO_TEST_UNSUPPORTED_FS_ROOT") else {
            panic!(
                "SOLO_TEST_UNSUPPORTED_FS_ROOT must name a filesystem without reflink; the NF-08 refusal cannot be proven without it"
            );
        };
        let scratch = Scratch::on(PathBuf::from(fixture_root), "nf08-no-reflink");
        let fstype = filesystem_type(&scratch.content()).unwrap_or_default();
        assert_eq!(
            fstype, "tmpfs",
            "NF-08 requires the genuinely non-reflink fixture filesystem (tmpfs)"
        );
        scratch.write("pages/p.en-001.json", JSON_BODY);
        let capability = scratch.capability();
        let candidates = declaration(Some("pages/p.en-001.json"), None);
        let (kind, code) = refused(read_declared_source_v1(&capability, &candidates));
        assert_eq!(kind, SourceReadRefusalKind::Unsupported);
        assert_eq!(code, "SOURCE_UNSUPPORTED");
        emit_evidence(&format!(
            "m1_09 nf08 host={} kernel={} fstype={} refusal={} mechanism={}",
            host_facts(),
            kernel_release(),
            fstype,
            code,
            capability.mechanism()
        ));
    }
}

/// Group C and D — Windows native handle, reparse-point, staging and non-claim rows (NF-09 to
/// NF-14).
#[cfg(windows)]
mod windows_matrix {
    use super::*;
    use solo_adapters::{StagingRootCapability, TrustedDirectoryHandle};
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use std::os::windows::io::OwnedHandle;

    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_SHARE_READ: u32 = 0x0000_0001;

    /// Creates a directory junction at `link` naming `target`, and proves it is a reparse point.
    ///
    /// The two paths travel as environment variables rather than being interpolated into a
    /// command line, so a path containing spaces, quotes or parentheses can neither restructure
    /// the command nor turn into a differently-named fixture.
    fn create_junction(target: &Path, link: &Path) {
        let status = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "New-Item -ItemType Junction -Path $env:SOLO_M109_LINK -Target $env:SOLO_M109_TARGET -ErrorAction Stop | Out-Null",
            ])
            .env("SOLO_M109_LINK", link)
            .env("SOLO_M109_TARGET", target)
            .status()
            .expect("run PowerShell to create a junction fixture");
        assert!(status.success(), "junction fixture creation failed");
        let metadata = fs::symlink_metadata(link).expect("the junction fixture exists");
        assert!(
            metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0,
            "the fixture must be a reparse point, not an ordinary directory"
        );
    }

    fn open_directory_handle(path: &Path) -> TrustedDirectoryHandle {
        let file = fs::File::options()
            .read(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .expect("open the directory as a handle");
        OwnedHandle::from(file)
    }

    fn open_file_handle(path: &Path) -> TrustedDirectoryHandle {
        OwnedHandle::from(fs::File::open(path).expect("open the leaf as a handle"))
    }

    fn open_reparse_handle(path: &Path) -> TrustedDirectoryHandle {
        let file = fs::File::options()
            .read(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .expect("open the reparse point as a handle");
        OwnedHandle::from(file)
    }

    fn entries(path: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(path)
            .expect("list directory")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn windows_build() -> String {
        std::process::Command::new("cmd")
            .args(["/C", "ver"])
            .output()
            .ok()
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
            .unwrap_or_default()
    }

    /// NF-09 — a directory reparse point (junction or directory symbolic link) is refused as an
    /// adopted root, while the real directory at another path remains adoptable.
    #[test]
    fn m1_09_nf09_windows_reparse_point_refusal() {
        let scratch = Scratch::new("nf09-reparse");
        scratch.write("pages/p.en-001.json", JSON_BODY);
        let real = scratch.content();

        let junction = scratch.base.join("content-junction");
        create_junction(&real, &junction);
        let junction_code = match ContentRootCapability::adopt_bootstrap_path(&junction, TRUSTED) {
            Ok(_) => panic!("a directory junction must not be adopted as a content root"),
            Err(refusal) => {
                assert_eq!(refusal.kind(), SourceReadRefusalKind::UnsafeLocation);
                refusal.code().to_owned()
            }
        };

        let symlink = scratch.base.join("content-symlink");
        std::os::windows::fs::symlink_dir(&real, &symlink).unwrap_or_else(|error| {
            panic!(
                "a directory symbolic-link fixture is required on this host and could not be created: {error}"
            )
        });
        let symlink_code = match ContentRootCapability::adopt_bootstrap_path(&symlink, TRUSTED) {
            Ok(_) => panic!("a directory symbolic link must not be adopted as a content root"),
            Err(refusal) => {
                assert_eq!(refusal.kind(), SourceReadRefusalKind::UnsafeLocation);
                refusal.code().to_owned()
            }
        };

        // The real directory at another path remains adoptable and reads.
        let capability = scratch.capability();
        let candidates = declaration(Some("pages/p.en-001.json"), None);
        let choice = chosen(read_declared_source_v1(&capability, &candidates));
        assert_eq!(choice.bytes(), JSON_BODY);

        emit_evidence(&format!(
            "m1_09 nf09 host={} {} build={} mechanism={} junction={} symlink={} real_dir=adopted",
            host_facts(),
            host_fs_fact(&scratch.base),
            windows_build(),
            capability.mechanism(),
            junction_code,
            symlink_code
        ));
    }

    /// NF-10 — a transferred handle to a regular file where a directory is required is refused; a
    /// transferred directory handle is verified against the bootstrap identity and reads.
    #[test]
    fn m1_09_nf10_windows_handle_type_refusal_and_accepted_directory_handle() {
        let scratch = Scratch::new("nf10-handle");
        scratch.write("pages/p.en-001.json", JSON_BODY);

        let file_handle = open_file_handle(&scratch.path("pages/p.en-001.json"));
        let file_code = match ContentRootCapability::from_trusted_directory(file_handle, TRUSTED) {
            Ok(_) => panic!("a handle naming a regular file must not become a content root"),
            Err(refusal) => {
                assert_eq!(refusal.kind(), SourceReadRefusalKind::UnsafeLocation);
                refusal.code().to_owned()
            }
        };

        let by_path = scratch.capability();
        let by_handle = ContentRootCapability::from_trusted_directory(
            open_directory_handle(&scratch.content()),
            TRUSTED,
        )
        .expect("a real directory handle must be accepted");
        assert_eq!(by_handle.provenance(), TRUSTED);
        assert_eq!(by_handle.identity(), by_path.identity());
        assert_eq!(by_handle.mechanism(), by_path.mechanism());
        let candidates = declaration(Some("pages/p.en-001.json"), None);
        let choice = chosen(read_declared_source_v1(&by_handle, &candidates));
        assert_eq!(choice.bytes(), JSON_BODY);

        let junction = scratch.base.join("handle-junction");
        create_junction(&scratch.content(), &junction);
        let reparse_code = match ContentRootCapability::from_trusted_directory(
            open_reparse_handle(&junction),
            TRUSTED,
        ) {
            Ok(_) => panic!("a handle naming a junction must not become a content root"),
            Err(refusal) => {
                assert_eq!(refusal.kind(), SourceReadRefusalKind::UnsafeLocation);
                refusal.code().to_owned()
            }
        };

        emit_evidence(&format!(
            "m1_09 nf10 host={} {} file_handle={} directory_handle=accepted identity_equal=true reparse_handle={}",
            host_facts(),
            host_fs_fact(&scratch.base),
            file_code,
            reparse_code
        ));
    }

    /// NF-11 — the Windows sharing-mode behaviour: a pre-existing write handle prevents the body
    /// read with a typed refusal, and the reader's own read handle denies a competing writer and
    /// a delete, observed as real NTFS sharing outcomes.
    #[test]
    fn m1_09_nf11_windows_sharing_mode_behaviour() {
        use std::fs::OpenOptions;

        let scratch = Scratch::new("nf11-preexisting");
        scratch.write("pages/p.en-001.json", JSON_BODY);
        let path = scratch.path("pages/p.en-001.json");
        let writer = OpenOptions::new()
            .write(true)
            .open(&path)
            .expect("a writer may hold the body before the reader arrives");
        let capability = scratch.capability();
        let candidates = declaration(Some("pages/p.en-001.json"), None);
        let (kind, code) = refused(read_declared_source_v1(&capability, &candidates));
        assert_eq!(kind, SourceReadRefusalKind::OtherIo);
        assert_eq!(code, "SOURCE_OBSERVATION_IO_ERROR");
        drop(writer);
        // With the writer gone the same read is a chosen body: the refusal came from sharing.
        let choice = chosen(read_declared_source_v1(&capability, &candidates));
        assert_eq!(choice.bytes(), JSON_BODY);

        // Exactly the handle the reader takes for a body: read access, share-read only.
        let pinned = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&path)
            .expect("open the body the way the reader does");
        assert!(
            OpenOptions::new().write(true).open(&path).is_err(),
            "a competing writer must be denied while the body handle is pinned"
        );
        assert!(
            fs::remove_file(&path).is_err(),
            "a delete must be denied while the body handle is pinned"
        );
        assert_eq!(
            fs::read(&path).expect("read the pinned body directly"),
            JSON_BODY
        );
        drop(pinned);
        let writer_after = OpenOptions::new().write(true).open(&path);
        assert!(
            writer_after.is_ok(),
            "a writer must succeed once the pin is released"
        );
        drop(writer_after);
        assert!(
            fs::remove_file(&path).is_ok(),
            "a delete must succeed once the pin is released"
        );

        emit_evidence(&format!(
            "m1_09 nf11 host={} {} build={} preexisting_writer={} writer_denied=true delete_denied=true after_release=ok",
            host_facts(),
            host_fs_fact(&scratch.base),
            windows_build(),
            code
        ));
    }

    /// NF-12 — Windows staging confinement: an intermediate junction component and a symlinked
    /// staging root are each refused; a host-denied staging disposition refuses before any
    /// plaintext is staged.
    #[test]
    fn m1_09_nf12_windows_staging_confinement() {
        // 1. An intermediate junction component is refused, and the redirect exists first.
        let junction_fixture = Scratch::new("nf12-junction");
        let real = junction_fixture.base.join("real");
        fs::create_dir_all(real.join("child")).expect("create the real tree");
        let junction = junction_fixture.base.join("junction");
        create_junction(&real, &junction);
        fs::write(junction.join("child").join("redirect-probe.txt"), b"probe")
            .expect("write a probe through the junction");
        assert!(
            real.join("child").join("redirect-probe.txt").exists(),
            "the created junction must actually redirect into the real tree"
        );
        fs::remove_file(junction.join("child").join("redirect-probe.txt"))
            .expect("remove the redirect probe");
        let junction_code = match StagingRootCapability::adopt(&junction.join("child")) {
            Ok(_) => panic!("an intermediate junction component must be refused"),
            Err(refusal) => {
                assert_eq!(refusal.code(), "SOURCE_UNSAFE_PATH");
                refusal.code().to_owned()
            }
        };

        // 2. A symlinked staging root is refused.
        let link_fixture = Scratch::new("nf12-symlink");
        let real_root = link_fixture.base.join("real-staging");
        fs::create_dir(&real_root).expect("create the real staging root");
        let link_root = link_fixture.base.join("link-staging");
        std::os::windows::fs::symlink_dir(&real_root, &link_root).unwrap_or_else(|error| {
            panic!(
                "a directory symbolic-link fixture is required on this host and could not be created: {error}"
            )
        });
        let symlink_code = match StagingRootCapability::adopt(&link_root) {
            Ok(_) => panic!("a symlinked staging root must be refused"),
            Err(refusal) => {
                assert_eq!(refusal.code(), "SOURCE_UNSAFE_PATH");
                refusal.code().to_owned()
            }
        };

        // 3. A host-denied staging disposition refuses before any plaintext is staged.
        let denied = Scratch::new("nf12-denied");
        let staging = denied.base.join("staging");
        fs::create_dir(&staging).expect("create the staging root");
        let capability = StagingRootCapability::adopt(&staging).expect("adopt the staging root");
        let before = entries(&staging);
        windows_icacls(&staging, &["/deny", "*S-1-1-0:(W)"]);
        let mut store = capability
            .begin()
            .expect("begin creates nothing and still succeeds");
        let denied_code = match store.stage_body(b"plaintext that must not be staged") {
            Ok(_) => panic!("a host-denied staging disposition must refuse the write"),
            Err(refusal) => {
                assert_eq!(refusal.code(), "SOURCE_OBSERVATION_PERMISSION_DENIED");
                refusal.code().to_owned()
            }
        };
        drop(store);
        drop(capability);
        // The deny that refused the staging create also denies a directory listing, so the
        // post-condition is read after the fixture ACL is removed.
        windows_icacls(&staging, &["/remove:d", "*S-1-1-0"]);
        assert_eq!(
            entries(&staging),
            before,
            "no staging-owned entry may appear in the retained root"
        );

        emit_evidence(&format!(
            "m1_09 nf12 host={} {} junction_component={} symlink_root={} host_denied={} staged=false",
            host_facts(),
            host_fs_fact(&denied.base),
            junction_code,
            symlink_code,
            denied_code
        ));
    }

    /// NF-13 — Windows retained-root negative case: a retained root that was removed cannot
    /// receive a staged byte, and no staging-owned entry appears in the retained root.
    #[test]
    fn m1_09_nf13_windows_retained_root_removed_negative_case() {
        let fixture = Scratch::new("nf13-removed-root");
        let staging = fixture.base.join("staging");
        fs::create_dir(&staging).expect("create the staging root");
        let capability = StagingRootCapability::adopt(&staging).expect("adopt the staging root");
        let mut store = capability.begin().expect("begin a staging store");
        // Remove the adopted directory while its handle is retained: the handle was opened with
        // delete sharing, so the directory leaves the name space.
        fs::remove_dir(&staging)
            .expect("remove the adopted staging root while its handle is retained");
        assert!(
            !staging.exists(),
            "the retained root is gone from the name space"
        );
        // A fresh directory at the same name is a replacement, never the retained object.
        fs::create_dir(&staging).expect("create a replacement directory at the same name");
        let refusal = store
            .stage_body(b"bytes that must not land in the replacement root")
            .expect_err("a removed retained root must refuse a staged write");
        assert_eq!(refusal.code(), "SOURCE_UNSAFE_PATH");
        assert!(
            entries(&staging).is_empty(),
            "no staging-owned entry may appear in the retained root"
        );
        drop(store);
        drop(capability);
        emit_evidence(&format!(
            "m1_09 nf13 host={} {} removed_root=refused code={} replacement_entries=0",
            host_facts(),
            host_fs_fact(&fixture.base),
            refusal.code()
        ));
    }

    /// NF-14 — Windows reflink/clone non-claim: no reflink or clone capability is claimed for
    /// Windows. The immutable instant is the NF-11 read-handle sharing rule, not a clone.
    #[test]
    fn m1_09_nf14_windows_reflink_clone_non_claim() {
        let scratch = Scratch::new("nf14-non-claim");
        scratch.write("pages/p.en-001.json", JSON_BODY);
        let capability = scratch.capability();
        let mechanism = capability.mechanism();
        assert_eq!(
            mechanism, "windows-ntcreatefile-obj-dont-reparse-file-id-info",
            "the Windows reader names its own NT handle mechanism"
        );
        assert!(
            !mechanism.contains("ficlone")
                && !mechanism.contains("reflink")
                && !mechanism.contains("clone"),
            "no reflink or clone capability is claimed for Windows: {mechanism}"
        );
        let candidates = declaration(Some("pages/p.en-001.json"), None);
        let choice = chosen(read_declared_source_v1(&capability, &candidates));
        assert_eq!(choice.bytes(), JSON_BODY);
        emit_evidence(&format!(
            "m1_09 nf14 host={} {} class=NOT-CLAIMED mechanism={} immutable_instant=NF-11-read-handle-sharing",
            host_facts(),
            host_fs_fact(&scratch.base),
            mechanism
        ));
    }
}
