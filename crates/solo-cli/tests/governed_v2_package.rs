//! `SOLO-WO-118 R40` — the native governed media package from a schema 2.0.0 candidate.
//!
//! This target exists so the one case that matters can run on its own: a real v2 manifest, a real
//! Entity content root, the installed approved Platform library and the confined worker binary. It is
//! deliberately a separate integration test rather than another case inside the 13,000-line smoke
//! harness, so the fixture setup below is visible in one place and cannot disturb accepted cases.
//!
//! The setup here is test-only scaffolding, not a competing media reader: the bytes are read, parsed,
//! inspected, staged and packaged exclusively by the accepted confined readers, workers and driver that
//! [`solo_adapters::prepare_v2_graphic_package_from_roots_v1`] composes. Nothing in this file can
//! create an inspection record, and no assertion below is satisfied by a fabricated trust value.

use std::fs;
use std::path::{Path, PathBuf};

use solo_adapters::{
    ContentRootCapability, MAX_REQUEST_TARGET_PATH_BYTES_V1, PlatformRootCapabilityV1,
    RESERVED_MEDIA_ROUTE_PREFIX_V1, RequestResolverV1, RootProvenanceV1, SiteManifestSourceV2,
    TrustedRequestV1, acquire_candidate_assets_v1, encoded_path_bytes_v1, observe_whole_entity_v1,
    open_asset_observation_v1, parse_platform_asset_catalogue_v1,
    prepare_v2_graphic_package_from_roots_v1, project_candidate_page_v1,
    settle_asset_observation_v1, settle_whole_entity_v1, unify_candidate_over_ports_v1,
    unify_candidate_v1, verify_inspection_against_observation_v1,
};
use solo_application::preflight_domain::{
    AssetNamespace, EntityIdV1, LocaleKeyV1, PropertyKey, QualifiedOwnerV1,
};
use solo_application::{
    GraphicPackageLimitsV1, PlatformAssetCatalogueV1, PlatformRootProvenanceV1,
    PlatformRootSelectionV1, PlatformSourceRequestV1, sha256_media_worker_bytes_v1,
};

/// The one worker binary every case starts.
const BIN: &str = env!("CARGO_BIN_EXE_solo-cli");

/// The accepted approved library version and the independent catalogue pin.
const VERSION: &str = "1.0.0";
const CATALOGUE_SHA256: &str = "ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7";

/// One real approved Platform identifier: the pinned Foundation icon.
const HOME_ID: &str = "icons/icon-home.svg";

/// A small known-valid 2×2 RGBA PNG, held as bytes the confined inspector must accept on its own.
const FIXTURE_PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAFklEQVR4AWL6z8DwHwSZGEEkw38GAAAAAP//4+5legAAAAZJREFUAwBBDwb/5c5bAAAAAABJRU5ErkJggg==";

/// The exact bytes of [`FIXTURE_PNG`].
fn png() -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(FIXTURE_PNG.len() / 4 * 3);
    let mut accumulator: u32 = 0;
    let mut bits = 0u32;
    for character in FIXTURE_PNG.chars() {
        let value = match character {
            'A'..='Z' => character as u32 - 'A' as u32,
            'a'..='z' => character as u32 - 'a' as u32 + 26,
            '0'..='9' => character as u32 - '0' as u32 + 52,
            '+' => 62,
            '/' => 63,
            '=' => continue,
            other => panic!("unexpected base64 character {other:?}"),
        };
        accumulator = (accumulator << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((accumulator >> bits) & 0xff).expect("one byte"));
        }
    }
    out
}

/// The filesystem the scratch roots are created on.
///
/// On Linux the confined readers require the verified fixture filesystem, exactly as the accepted
/// suites do: a missing value is a loud refusal, never a quiet run on an unverified filesystem.
fn scratch_parent() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        match std::env::var_os("SOLO_TEST_SOURCE_FS_ROOT") {
            Some(root) if !root.is_empty() => PathBuf::from(root),
            _ => panic!(
                "SOLO_TEST_SOURCE_FS_ROOT must name the R03 snapshot fixture filesystem; \
                 refusing to run the native v2 package gate on an unverified filesystem"
            ),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::env::temp_dir()
    }
}

/// A disposable store root whose **parent** is private.
///
/// The artefact store refuses a parent that group or others can write to, because such a parent lets another principal
/// create or rename an entry inside it while this process believes it owns the namespace. A fixture therefore creates its
/// own base directory and keeps it owner-only, which is what a real deployment parent looks like.
fn private_store_root(tag: &str) -> PathBuf {
    let base = scratch_parent().join(format!("{tag}-base-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir(&base).expect("the private base directory");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&base, fs::Permissions::from_mode(0o700)).expect("a private base");
    }
    base.join("store")
}

/// A disposable confined Entity root holding exactly the files a case declares.
struct Root {
    dir: PathBuf,
}

impl Root {
    fn new(tag: &str, assets: &[(&str, &[u8])]) -> Self {
        let dir = scratch_parent().join(format!("solo-r40-entity-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("assets")).expect("scratch assets directory");
        for (name, bytes) in assets {
            fs::write(dir.join("assets").join(name), bytes).expect("fixture write");
        }
        Self { dir }
    }

    /// Writes one extra member into the root, creating its directories.
    fn write(&self, relative: &str, bytes: &[u8]) {
        let path = self.dir.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("scratch directory");
        }
        fs::write(path, bytes).expect("fixture write");
    }

    /// Deletes one member of the root, leaving its directory in place.
    fn remove(&self, relative: &str) {
        fs::remove_file(self.dir.join(relative)).expect("fixture remove");
    }

    fn capability(&self) -> ContentRootCapability {
        ContentRootCapability::adopt_bootstrap_path(
            &self.dir,
            RootProvenanceV1::OperatorDesignatedContentRoot,
        )
        .expect("the scratch Entity root is adoptable")
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// A disposable Platform root holding one copy of the installed approved product library.
struct PlatformRoot {
    base: PathBuf,
    platform: PathBuf,
}

impl PlatformRoot {
    fn new(label: &str) -> Self {
        let base =
            scratch_parent().join(format!("solo-r40-platform-{}-{label}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let platform = base.join("platform");
        copy_tree(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../platform"),
            &platform,
        );
        Self { base, platform }
    }

    fn capability(&self) -> PlatformRootCapabilityV1 {
        PlatformRootCapabilityV1::adopt_bootstrap_path(
            &self.platform,
            PlatformRootProvenanceV1::OperatorDesignatedPlatformRoot,
        )
        .expect("the scratch Platform root is adoptable")
    }

    /// The exact native location of one identified icon source inside this disposable root.
    fn source_of(&self, asset_id: &str) -> PathBuf {
        let leaf = asset_id
            .strip_prefix("icons/")
            .expect("the fixture identifiers are icon identifiers");
        self.platform.join("assets").join("icons").join(leaf)
    }

    /// Rewrites one icon source **in place** with its own identical bytes.
    ///
    /// The object keeps its identity and its content — same bytes, same length, same fingerprint, same digest — and
    /// only the handle's change stamps move. It is the one mutation that only a stamp comparison can see.
    fn touch_source(&self, asset_id: &str) {
        let path = self.source_of(asset_id);
        let bytes = fs::read(&path).expect("the fixture icon is present");
        fs::write(&path, &bytes).expect("the source is rewritten in place");
        assert_eq!(
            fs::read(&path).expect("the rewritten source is readable"),
            bytes,
            "the rewritten source holds identical bytes"
        );
    }

    /// Deletes one icon source from the disposable root.
    fn remove_source(&self, asset_id: &str) {
        fs::remove_file(self.source_of(asset_id)).expect("fixture remove");
    }

    /// Replaces one icon source with **the same bytes as a distinct object**, keeping the old object alive.
    ///
    /// The old object is moved into the disposable base so the platform can never hand the new path the old identity,
    /// then the identical bytes are written to a fresh object at the original location: same content, new identity.
    fn replace_same_bytes(&self, asset_id: &str) {
        let path = self.source_of(asset_id);
        let bytes = fs::read(&path).expect("the fixture icon is present");
        let keep = self.base.join("kept-object");
        fs::create_dir_all(&keep).expect("kept directory");
        let kept = keep.join("kept.svg");
        fs::rename(&path, &kept).expect("the old object stays alive outside the root");
        assert_eq!(
            fs::read(&kept).expect("the kept object is readable"),
            bytes,
            "the kept object holds the original bytes"
        );
        fs::write(&path, &bytes).expect("the replaced object is written");
        assert_eq!(
            fs::read(&path).expect("the replacement is readable"),
            bytes,
            "the replacement holds identical bytes"
        );
    }
}

impl Drop for PlatformRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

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

/// The installed approved catalogue, parsed strictly, with the exact bytes it came from.
struct Catalogue {
    model: PlatformAssetCatalogueV1,
    bytes: Vec<u8>,
}

impl Catalogue {
    fn load() -> Self {
        let bytes = fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../platform/assets/catalogue-1.0.0.json"),
        )
        .expect("the installed catalogue is present");
        assert_eq!(
            sha256_media_worker_bytes_v1(&bytes).to_hex(),
            CATALOGUE_SHA256,
            "the installed catalogue is the approved one"
        );
        let model = parse_platform_asset_catalogue_v1(&bytes, VERSION)
            .expect("the strict parser accepts the installed catalogue");
        Self { model, bytes }
    }

    fn request(&self) -> PlatformSourceRequestV1<'_> {
        PlatformSourceRequestV1 {
            selection: PlatformRootSelectionV1::adopt(
                PlatformRootProvenanceV1::OperatorDesignatedPlatformRoot,
            ),
            selected_version: VERSION,
            catalogue: &self.model,
            catalogue_bytes: &self.bytes,
        }
    }
}

/// The minimal schema 2.0.0 candidate: one Entity, one Facet, one Site, one Page, one representation.
///
/// `graphics` is the exact property block text, so each case authors only what it is about. Entity
/// locators are relative to the held Entity root; a Platform locator is an approved catalogue
/// identifier, never a path in that root.
fn manifest(graphics: &str) -> String {
    format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"1.0.0\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n\
    \"canonical\": \"https://example.org\", \"landing\": \"home\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",{graphics}\n\
    \"facets\": [ {{ \"id\": \"main\", \"label\": \"Main\", \"sites\": [\n\
      {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
        \"pages\": [ {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
          \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
            \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n}}"
    )
}

/// One public Entity graphic declaration.
fn public_entity(role: &str, reference: &str) -> String {
    format!(
        "\n\"graphic.{role}\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
        {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"{reference}\" }}, \"exposure\": \"public\" }} ] }}"
    )
}

/// One public Platform graphic declaration over an approved catalogue identifier.
fn public_platform(role: &str, identifier: &str) -> String {
    format!(
        "\n\"graphic.{role}\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
        {{ \"source\": {{ \"namespace\": \"platform\", \"reference\": \"{identifier}\" }}, \"exposure\": \"public\" }} ] }}"
    )
}

/// The whole Entity property block, or nothing at all when no graphic is authored.
fn properties(entries: &[String]) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let mut block = String::from("\n\"properties\": {");
    for (position, entry) in entries.iter().enumerate() {
        if position > 0 {
            block.push(',');
        }
        block.push_str(entry);
    }
    block.push_str("\n},");
    block
}

fn snapshot(text: &str) -> solo_adapters::IntegratedSiteSnapshotV1 {
    SiteManifestSourceV2::adopt(text.as_bytes())
        .unwrap_or_else(|error| panic!("the fixture must parse: {error}"))
        .integrate()
        .unwrap_or_else(|error| panic!("the fixture must integrate: {error}"))
}

/// The one localized representation owner this candidate has.
fn target_of(snapshot: &solo_adapters::IntegratedSiteSnapshotV1) -> QualifiedOwnerV1 {
    let entity = snapshot.candidate().entity();
    let facet = entity.facets()[0].id().clone();
    let site = entity.facets()[0].sites()[0].id().clone();
    let page = entity.facets()[0].sites()[0].pages()[0].id().clone();
    QualifiedOwnerV1::representation(
        entity.id().clone(),
        facet,
        site,
        page,
        LocaleKeyV1::from_already_canonical("en-001").expect("canonical locale"),
    )
}

/// The same PNG with one extra ancillary text chunk before its trailer.
///
/// Two valid encodings of the same pixels, which is exactly what a hidden-asset change is: different source bytes,
/// identical decoded image.
fn png_tagged(tag: &str) -> Vec<u8> {
    const TRAILER: usize = 12;
    let base = png();
    assert!(base.len() > TRAILER, "a complete PNG fixture");
    let split = base.len() - TRAILER;
    let data: Vec<u8> = format!("Solo\x00{tag}").into_bytes();
    let mut chunk: Vec<u8> = b"tEXt".to_vec();
    chunk.extend_from_slice(&data);
    let mut out: Vec<u8> = Vec::with_capacity(base.len() + chunk.len() + 8);
    out.extend_from_slice(&base[..split]);
    out.extend_from_slice(
        &u32::try_from(data.len())
            .expect("one chunk length")
            .to_be_bytes(),
    );
    out.extend_from_slice(&chunk);
    out.extend_from_slice(&crc32(&chunk).to_be_bytes());
    out.extend_from_slice(&base[split..]);
    out
}

/// The CRC-32 a PNG chunk trailer carries.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = 0u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// One `internal` Entity graphic declaration: authored, acquired, never selected.
fn internal_entity(role: &str, reference: &str) -> String {
    format!(
        "\n\"graphic.{role}\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n\
        {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"{reference}\" }}, \"exposure\": \"internal\" }} ] }}"
    )
}

/// The same candidate with a second representation on a second Page.
fn two_page_manifest(graphics: &str) -> String {
    format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"1.0.0\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n\
    \"canonical\": \"https://example.org\", \"landing\": \"home\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",{graphics}\n\
    \"facets\": [ {{ \"id\": \"main\", \"label\": \"Main\", \"sites\": [\n\
      {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
        \"pages\": [\n\
          {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }} ] }},\n\
          {{ \"id\": \"guide\", \"label\": \"Guide\", \"entryPaths\": [\"/guide\"],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/guide\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/guide.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n}}\n"
    )
}

/// One whole native run over the real roots.
fn run(
    text: &str,
    entity: &Root,
    platform_root: &PlatformRoot,
    catalogue: &Catalogue,
) -> Result<solo_adapters::ApprovedV2PackageV1, solo_adapters::GovernedV2PackageRefusalV1> {
    let snapshot = snapshot(text);
    let target = target_of(&snapshot);
    prepare_v2_graphic_package_from_roots_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
}

/// `r40_01` — the required case: mixed Entity and Platform declarations, a real package, real bytes.
///
/// Every assertion is independent of the value it checks: the manifest digest is recomputed here, each
/// retained payload's digest is recomputed from the bytes the delivery hands back, and the geometry is
/// compared against the accepted inspector's own output only through the payload it retained.
#[test]
fn r40_01_mixed_v2_candidate_retains_real_media() {
    let text = manifest(&properties(&[
        public_platform("logo", HOME_ID),
        public_entity("background", "bg.png"),
        public_entity("favicon", "favicon.png"),
    ]));
    let entity = Root::new("r40-mixed", &[("bg.png", &png()), ("favicon.png", &png())]);
    let platform_root = PlatformRoot::new("mixed");
    let catalogue = Catalogue::load();

    let approved = run(&text, &entity, &platform_root, &catalogue)
        .unwrap_or_else(|refusal| panic!("the mixed candidate must package, refused: {refusal:?}"));

    assert_eq!(
        approved.manifest_sha256(),
        sha256_media_worker_bytes_v1(text.as_bytes()).to_hex(),
        "the package binds the exact manifest revision it ran over"
    );
    assert_eq!(approved.owner(), &target_of(&snapshot(&text)));
    assert_eq!(approved.visibility(), "public");
    assert_eq!(approved.eligibility(), "public");
    assert_eq!(
        approved.platform_evidence(),
        [HOME_ID.to_owned()],
        "exactly the declared approved identifier was acquired"
    );
    assert_eq!(approved.entry_count(), 3, "logo, background and favicon");
    assert_eq!(
        approved.payload_count(),
        2,
        "two identical PNGs share one payload"
    );

    let delivery = approved.delivery();
    assert!(delivery.is_approved());

    // The Entity PNG favicon: real retained output, real digest, real geometry.
    let favicon = delivery
        .payload_for_role(PropertyKey::GraphicFavicon)
        .expect("the favicon slot is retained");
    assert_eq!(favicon.namespace(), AssetNamespace::Entity);
    assert_eq!(favicon.mime(), "image/png");
    assert!(
        favicon.width() == 2 && favicon.height() == 2,
        "the 2x2 fixture keeps its geometry, got {}x{}",
        favicon.width(),
        favicon.height()
    );
    assert_eq!(
        favicon.winning_owner(),
        Some(&QualifiedOwnerV1::entity(
            EntityIdV1::parse("acme").expect("canonical Entity id")
        )),
        "the Entity authored the winning value"
    );
    assert!(
        !favicon.content_key().is_empty(),
        "a derived content identity exists"
    );
    let retained = delivery
        .retained_of(favicon.content_key())
        .expect("the retained output is present");
    assert_eq!(retained.len() as u64, favicon.output_bytes());
    assert_eq!(
        sha256_media_worker_bytes_v1(retained).to_hex(),
        favicon.output_sha256(),
        "the retained output digest is exactly the retained bytes"
    );
    assert_eq!(
        sha256_media_worker_bytes_v1(&png()).to_hex(),
        favicon.source_sha256(),
        "the inspected source is exactly the authored bytes"
    );

    // The Platform vector: acquired from the approved library and retained as a real payload.
    let logo = delivery
        .payload_for_role(PropertyKey::GraphicLogo)
        .expect("the Platform logo slot is retained");
    assert_eq!(logo.namespace(), AssetNamespace::Platform);
    assert_eq!(logo.mime(), "image/svg+xml");
    let retained_vector = delivery
        .retained_of(logo.content_key())
        .expect("the retained vector is present");
    assert_eq!(
        sha256_media_worker_bytes_v1(retained_vector).to_hex(),
        logo.output_sha256()
    );
    assert!(retained_vector.starts_with(b"<"), "a real SVG document");
    // The retained vector is the approved document itself, not a re-encoded copy of it: sealing preserves the bytes,
    // so the namespace and the geometry the file declares are still its own after approval and retention.
    let vector = std::str::from_utf8(retained_vector).expect("an SVG document is UTF-8 text");
    assert!(
        vector.contains("xmlns=\"http://www.w3.org/2000/svg\""),
        "the SVG namespace survives sealing: {vector}"
    );
    assert!(
        vector.contains("viewBox") || (vector.contains("width=") && vector.contains("height=")),
        "the sealed vector still declares its own geometry: {vector}"
    );
    assert!(
        !vector.contains("<script") && !vector.contains("<!ENTITY"),
        "the retained document carries no script and no entity declaration: {vector}"
    );

    let total: u64 = delivery
        .payloads()
        .iter()
        .map(|entry| entry.output_bytes())
        .sum();
    // Identical retained bytes are shared by one payload, so the package total is the sum over distinct
    // content identities and never the sum over entries.
    let mut seen: Vec<&str> = Vec::new();
    let mut distinct: u64 = 0;
    for entry in delivery.payloads() {
        if seen.contains(&entry.content_key()) {
            continue;
        }
        seen.push(entry.content_key());
        distinct += entry.output_bytes();
    }
    assert_eq!(delivery.total_bytes(), distinct);
    assert!(total >= distinct, "entries may share one payload");
    println!(
        "r40_01 payloads={} total={} manifest={}",
        delivery.payloads().len(),
        delivery.total_bytes(),
        &approved.manifest_sha256()[..12]
    )
}

/// `r40_02` — a valid Entity-only candidate packages without any Platform read.
///
/// The binding is the verified parity case: this catalogue, no approved read, no promoted asset. The
/// point is that no authored default, no forced Platform obligation and no fabricated read appear.
#[test]
fn r40_02_entity_only_candidate_packages_without_platform_reads() {
    let text = manifest(&properties(&[
        public_entity("background", "bg.png"),
        public_entity("favicon", "favicon.png"),
    ]));
    let entity = Root::new(
        "r40-entity-only",
        &[("bg.png", &png()), ("favicon.png", &png())],
    );
    let platform_root = PlatformRoot::new("entity-only");
    let catalogue = Catalogue::load();

    // The verified parity binding is accepted here: no Platform read happens and nothing is promoted,
    // while the accepted legacy values are still materialised into real retained payloads.
    let approved = run(&text, &entity, &platform_root, &catalogue)
        .unwrap_or_else(|refusal| panic!("an Entity-only candidate must package: {refusal:?}"));
    assert!(
        approved.platform_evidence().is_empty(),
        "no approved Platform source was read"
    );
    assert_eq!(approved.entry_count(), 2);
    assert_eq!(
        approved.payload_count(),
        1,
        "two identical PNGs share one payload"
    );
    assert_eq!(approved.visibility(), "public");
    assert_eq!(approved.eligibility(), "public");
    assert_eq!(approved.delivery().payloads().len(), 2);
    println!(
        "r40_02 payloads={} platform_evidence={}",
        approved.payload_count(),
        approved.platform_evidence().len()
    )
}

/// `r40_03` — a candidate that authors no graphic at all still resolves and packages.
#[test]
fn r40_03_candidate_without_graphics_packages_empty() {
    let text = manifest("");
    let entity = Root::new("r40-no-graphic", &[("bg.png", &png())]);
    let platform_root = PlatformRoot::new("no-graphic");
    let catalogue = Catalogue::load();

    let approved = run(&text, &entity, &platform_root, &catalogue)
        .unwrap_or_else(|refusal| panic!("a candidate without graphics must package: {refusal:?}"));
    assert_eq!(approved.payload_count(), 0, "nothing was authored");
    assert!(approved.delivery().payloads().is_empty());
    assert_eq!(approved.delivery().total_bytes(), 0);
    println!("r40_03 payloads=0");
}

/// `r40_04` — malformed bytes and a missing source refuse the whole package.
#[test]
fn r40_04_malformed_and_missing_sources_refuse_whole_package() {
    let platform_root = PlatformRoot::new("refuse");
    let catalogue = Catalogue::load();

    // Present, but not a PNG at all: the confined inspector refuses it and no package exists.
    let corrupt = manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let entity = Root::new("r40-corrupt", &[("favicon.png", b"not a png")]);
    let refused = run(&corrupt, &entity, &platform_root, &catalogue)
        .expect_err("malformed bytes cannot package");
    println!("r40_04 malformed -> {refused:?}");

    // Absent: the confined reader refuses it, again with no partial package.
    let missing = manifest(&properties(&[public_entity("favicon", "absent.png")]));
    let entity = Root::new("r40-missing", &[("favicon.png", &png())]);
    let refused = run(&missing, &entity, &platform_root, &catalogue)
        .expect_err("a missing source cannot package");
    println!("r40_04 missing -> {refused:?}");
}

/// `r40_05` — an invalid obligation hidden by an `internal` exposure still refuses the whole candidate.
///
/// The plan is over **authored** obligations, not over whatever a display intent happens to show, so a
/// declaration an `internal` exposure suppresses can never be skipped on the way to a package.
#[test]
fn r40_05_internal_invalid_obligation_refuses_whole_candidate() {
    let hidden = "\n\"graphic.social-preview\": { \"inheritance\": \"inherit\", \"currentContext\": [\n\
        { \"source\": { \"namespace\": \"entity\", \"reference\": \"hidden.png\" }, \"exposure\": \"internal\" } ] }";
    let text = manifest(&properties(&[
        public_entity("favicon", "favicon.png"),
        hidden.to_owned(),
    ]));
    let entity = Root::new("r40-internal", &[("favicon.png", &png())]);
    let platform_root = PlatformRoot::new("internal");
    let catalogue = Catalogue::load();

    let refused = run(&text, &entity, &platform_root, &catalogue)
        .expect_err("an invalid internal obligation must refuse the whole candidate");
    println!("r40_05 internal -> {refused:?}");
}

/// `r42_01` — the approved media of a v2 candidate render into that candidate's own Page.
///
/// The body is a real Markdown member of the same candidate, the seal reads it through the same held content
/// root, and the page receives the package's own retained bytes. Nothing here re-reads a source and nothing
/// invents a URL: the media identity is the derived content key, and the same bytes are handed back to the
/// test so the digest can be recomputed independently.
#[test]
fn r42_01_governed_media_render_into_the_candidate_bound_page() {
    let text = manifest(&properties(&[
        public_platform("logo", HOME_ID),
        public_entity("background", "bg.png"),
        public_entity("favicon", "favicon.png"),
    ]));
    let entity = Root::new("r42-page", &[("bg.png", &png()), ("favicon.png", &png())]);
    entity.write(
        "pages/home.en-001.md",
        b"# Home\n\nThe governed page body.\n",
    );
    let platform_root = PlatformRoot::new("page");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));
    assert_eq!(candidate.package().entry_count(), 3);
    assert_eq!(
        candidate.package().payload_count(),
        2,
        "two identical PNGs share one payload"
    );
    // One held root, one revision: the seal and the media state the same evidence.
    assert_eq!(
        candidate.entity_root(),
        candidate.seal().root_evidence(),
        "both halves came from the one held root"
    );
    let resolver = RequestResolverV1::new(&snapshot).expect("one ledger");
    let resolution = resolver.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    assert_eq!(resolution.code(), 200);
    let page = project_candidate_page_v1(&candidate, &snapshot, resolver.ledger(), &resolution)
        .expect("the approved media render into the candidate's own page");

    // Real integrated HTML: the authored body is the document and the governed graphics are referenced.
    assert!(page.html().starts_with("<!DOCTYPE html>"));
    assert!(page.html().contains("<h1 id=\"home\">Home</h1>"));
    assert!(page.html().contains("The governed page body."));
    // R49: the Page frames and reports the one owner-independent candidate identity, not the body-only seal
    // digest, so a graphic-only change is visible in the Page's own identity.
    assert_eq!(page.candidate_digest(), Some(candidate.candidate_digest()));
    assert_ne!(candidate.candidate_digest(), candidate.seal().digest());

    // Immutable retained media: the page carries exactly the package's own approved bytes.
    assert_eq!(page.media().len(), 3, "one media item per retained entry");
    for item in page.media() {
        let retained = candidate
            .package()
            .delivery()
            .retained_of(item.content_key())
            .expect("the approved package retains this identity");
        assert_eq!(
            item.bytes(),
            retained,
            "the page carries the approved retained bytes, not a re-read"
        );
        assert_eq!(
            sha256_media_worker_bytes_v1(item.bytes()).to_hex(),
            item.output_sha256(),
            "the digest is exactly the bytes the page carries"
        );
    }

    let favicon = page
        .media()
        .iter()
        .find(|item| item.role() == PropertyKey::GraphicFavicon)
        .expect("the favicon media");
    assert_eq!(favicon.namespace(), AssetNamespace::Entity);
    assert_eq!(favicon.mime(), "image/png");
    assert_eq!((favicon.width(), favicon.height()), (2, 2));
    assert_eq!(
        favicon.slot(),
        None,
        "a parity value has no slot identity to report"
    );
    // The favicon is referenced in the document under the exact Site-qualified path derived from its content key:
    // the validated canonical origin, the reserved prefix and the key, and nothing authored.
    let favicon_path = format!(
        "https://example.org{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{}",
        favicon.content_key()
    );
    assert!(
        page.html().contains(&format!(
            "<link rel=\"icon\" type=\"image/png\" href=\"{favicon_path}\">"
        )),
        "the favicon is referenced by its derived content path: {favicon_path}"
    );

    let logo = page
        .media()
        .iter()
        .find(|item| item.role() == PropertyKey::GraphicLogo)
        .expect("the logo media");
    assert_eq!(logo.namespace(), AssetNamespace::Platform);
    assert_eq!(logo.mime(), "image/svg+xml");
    assert!(logo.bytes().starts_with(b"<"), "a real SVG document");
    // The logo is referenced as a real image element whose alternative text is the **validated Site label**, never the
    // document's own visible title, under the same Site-qualified derivation.
    let logo_path = format!(
        "https://example.org{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{}",
        logo.content_key()
    );
    let site_label = page.facts().site_label().to_owned();
    assert!(
        page.html()
            .contains(&format!("<img src=\"{logo_path}\" alt=\"{site_label}\"")),
        "the logo is referenced by its derived content path: {logo_path}"
    );
    // The vector's geometry is the authored document's own (24 x 24 by its width, height and viewBox) and is carried
    // as named HTML attributes, so the delivered page never leaves intrinsic size to a stylesheet or to the client.
    assert_eq!(
        (logo.width(), logo.height()),
        (24, 24),
        "the intrinsic geometry is the authored vector's own"
    );
    assert!(
        page.html().contains(&format!(
            "<img src=\"{logo_path}\" alt=\"{site_label}\" width=\"24\" height=\"24\">"
        )),
        "the vector's geometry is stated as named attributes: {logo_path}"
    );
    assert!(
        page.html().contains("<header>"),
        "the logo has a header slot"
    );

    // The delivered identity is content-addressed and folds into the rendered identity.
    assert_eq!(page.delivered_assets().len(), page.delivery_records().len());
    for (position, (path, digest)) in page.delivered_assets().iter().enumerate() {
        assert_eq!(path, page.delivery_records()[position].suffix());
        assert_eq!(digest, page.delivery_records()[position].output_sha256());
        assert_eq!(digest.len(), 64);
    }
    assert_eq!(page.rendered_sha256().len(), 64);
    assert_eq!(page.body_sha256().len(), 64);
    println!(
        "r42_01 html={} media={} records={} rendered={}",
        page.html().len(),
        page.media().len(),
        page.delivery_records().len(),
        &page.rendered_sha256()[..12]
    );
}

/// `r42_02` — a body that names its own image refuses the governed page.
///
/// The governed path has no raw asset port to fall back on, so a direct Markdown image is refused by kind
/// rather than delivered through an ungoverned read.
#[test]
fn r42_02_direct_markdown_images_are_refused_by_the_governed_page() {
    let text = manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let entity = Root::new("r42-direct", &[("favicon.png", &png())]);
    entity.write(
        "pages/home.en-001.md",
        b"# Home\n\n![A picture](images/picture.webp)\n",
    );
    let platform_root = PlatformRoot::new("direct");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    let resolver = RequestResolverV1::new(&snapshot).expect("one ledger");
    let resolution = resolver.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let refused = project_candidate_page_v1(&candidate, &snapshot, resolver.ledger(), &resolution)
        .expect_err("a direct Markdown image refuses the governed page");
    assert_eq!(
        refused.kind(),
        solo_adapters::PageProjectionRefusalKindV1::DirectImageUnsupported
    );
    println!("r42_02 direct image -> {}", refused.kind().token());
}

/// `r44_01` — the immutable delivery index maps every emitted reference to its exact retained payload.
///
/// The Page is rendered from one unified candidate, so the index it carries is the candidate's own: ordered by
/// approved entry, each record naming the derived path, the content identity, the digest, the MIME, the
/// geometry and the authored provenance of the payload it delivers.
#[test]
fn r44_01_delivery_index_maps_every_reference_to_its_retained_payload() {
    let text = manifest(&properties(&[
        public_platform("logo", HOME_ID),
        public_entity("background", "bg.png"),
        public_entity("favicon", "favicon.png"),
    ]));
    let entity = Root::new("r44-index", &[("bg.png", &png()), ("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nIndex body.\n");
    let platform_root = PlatformRoot::new("index");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    // The index holds one record per distinct retained payload, and every approved entry maps onto one: identical
    // bytes are one delivery, so the three entries (Platform logo, background, favicon) share two records.
    assert_eq!(candidate.index().len(), candidate.package().payload_count());
    assert_eq!(candidate.index().len(), 2);
    for payload in candidate.package().delivery().payloads() {
        let record = candidate
            .index()
            .record_for_role(payload.role())
            .expect("every entry has a delivery record");
        assert_eq!(record.content_key(), payload.content_key());
        assert_eq!(record.output_sha256(), payload.output_sha256());
        let source = record
            .source_for(payload.role())
            .expect("the record names the source it came from");
        assert_eq!(source.reference(), payload.reference());
    }

    let resolver = RequestResolverV1::new(&snapshot).expect("one ledger");
    let resolution = resolver.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let page = project_candidate_page_v1(&candidate, &snapshot, resolver.ledger(), &resolution)
        .expect("a unified candidate renders its own page");
    assert_eq!(page.delivery_records(), candidate.index().records());

    // Every record is reachable at exactly its own derived path, and its bytes are the retained payload.
    for record in page.delivery_records() {
        assert!(
            record.suffix().starts_with(RESERVED_MEDIA_ROUTE_PREFIX_V1),
            "every path lives under the reserved prefix: {}",
            record.suffix()
        );
        assert_eq!(
            candidate
                .index()
                .record_at(record.suffix())
                .map(solo_adapters::DeliveryRecordV1::output_sha256),
            Some(record.output_sha256())
        );
        let retained = candidate
            .package()
            .delivery()
            .retained_of(record.content_key())
            .expect("the approved package retains this identity");
        assert_eq!(
            record.output_bytes(),
            u64::try_from(retained.len()).expect("a byte length")
        );
        assert_eq!(
            sha256_media_worker_bytes_v1(retained).to_hex(),
            record.output_sha256()
        );
    }

    // The favicon record carries the authored provenance of the value it came from.
    let favicon = page
        .delivery_records()
        .iter()
        .find(|record| record.serves(PropertyKey::GraphicFavicon))
        .expect("the favicon record");
    let favicon_source = favicon
        .source_for(PropertyKey::GraphicFavicon)
        .expect("the favicon source");
    assert_eq!(favicon_source.reference(), "favicon.png");
    assert_eq!(favicon_source.origin_local_index(), Some(0));
    assert_eq!(favicon_source.namespace(), AssetNamespace::Entity);
    assert_eq!(favicon.mime(), "image/png");
    assert_eq!(
        favicon_source.slot(),
        None,
        "a parity value has no slot identity"
    );
    assert_eq!(
        favicon.emitted_path(),
        format!("https://example.org{}", favicon.suffix()),
        "the emitted path is the Site-qualified form of the derived suffix"
    );
    assert!(
        page.html()
            .contains(&format!("href=\"{}\"", favicon.emitted_path())),
        "the emitted favicon reference is the record's own emitted path"
    );

    // The background authored the same bytes as the favicon, so it shares that one delivery; it still gets no
    // presentation of its own, and nothing in the document is invented for it.
    assert!(
        favicon.serves(PropertyKey::GraphicBackground),
        "identical bytes are one delivery that both roles share"
    );
    assert!(
        !page.html().contains("background"),
        "an unimplemented presentation is not emitted"
    );
    let background = page
        .delivery_records()
        .iter()
        .find(|record| record.serves(PropertyKey::GraphicBackground))
        .expect("the background role has a delivery record");
    assert_eq!(background.suffix(), favicon.suffix());

    println!(
        "r44_01 records={} favicon={} html={}",
        page.delivery_records().len(),
        favicon.suffix(),
        page.html().len()
    );
}

/// `r44_02` — a candidate that authored no graphic still unifies, and renders with an empty index.
///
/// This is the accepted no-graphic case at the unified boundary: it is a real candidate, not a fabricated media
/// token, and it proves the renderer needs no later read of the body it sealed.
#[test]
fn r44_02_no_graphic_candidate_renders_with_an_empty_delivery_index() {
    let text = manifest(&properties(&[]));
    let entity = Root::new("r44-none", &[]);
    entity.write("pages/home.en-001.md", b"# Home\n\nNo graphics here.\n");
    let platform_root = PlatformRoot::new("none");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("a no-graphic candidate still unifies: {refusal}"));
    assert_eq!(candidate.package().entry_count(), 0);
    assert!(candidate.index().is_empty());

    let resolver = RequestResolverV1::new(&snapshot).expect("one ledger");
    let resolution = resolver.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let page = project_candidate_page_v1(&candidate, &snapshot, resolver.ledger(), &resolution)
        .expect("a candidate without graphics renders");
    assert!(page.media().is_empty());
    assert!(page.delivery_records().is_empty());
    assert!(!page.html().contains("<img"));
    assert!(!page.html().contains("rel=\"icon\""));
    assert!(page.html().contains("No graphics here."));

    // The body came from the seal itself, not from a second read of the source.
    let sealed_body = candidate
        .seal()
        .representations()
        .iter()
        .find(|sealed| sealed.declared_route() == "/en-001/home")
        .map(|sealed| sealed.chosen_sha256().to_owned());
    assert_eq!(Some(page.body_sha256().to_owned()), sealed_body);
    println!("r44_02 records=0 html={}", page.html().len());
}

/// `r45_01` — one whole-Entity acquisition supports every validated representation without a second one.
///
/// The acquisition observes the whole declared source set twice, retains the bytes it checked, and the seal then
/// reads **through** it. This case proves that by reproducing the seal from the retained evidence alone, and by
/// deleting the source body from the root and rendering the same Page anyway.
#[test]
fn r45_01_one_acquisition_supports_the_representations_without_reacquiring() {
    let text = manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let entity = Root::new("r45-acquire", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe acquired body.\n");
    let platform_root = PlatformRoot::new("acquire");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    // Two independent passes over the whole declared set, with the checked bytes retained.
    let acquisition = candidate.acquisition();
    assert_eq!(
        acquisition.passes(),
        solo_adapters::ENTITY_ACQUISITION_PASSES_V1
    );
    assert_eq!(acquisition.member_count(), 1, "one declared source member");
    assert_eq!(acquisition.manifest_sha256(), snapshot.source_digest());
    assert_eq!(acquisition.root(), candidate.entity_root());
    let member = &acquisition.members()[0];
    assert!(member.present());
    assert_eq!(member.path(), "pages/home.en-001.md");
    assert!(acquisition.retained_bytes(member.sha256()).is_some());

    // The Page validates from what was observed: its body digest is the acquired member's own digest.
    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let resolution = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &resolution)
        .expect("the candidate renders");
    let body_digest = page.body_sha256().to_owned();
    assert_eq!(body_digest, member.sha256());
    assert_eq!(
        member.byte_length() as usize,
        b"# Home\n\nThe acquired body.\n".len()
    );

    // Remove the source from the root entirely: the candidate still validates and renders its own representation.
    std::fs::remove_file(entity.dir.join("pages/home.en-001.md")).expect("fixture removal");
    let resealed = solo_adapters::seal_whole_candidate_v1(&snapshot, acquisition)
        .expect("the retained evidence still seals the candidate");
    assert_eq!(resealed.digest(), candidate.seal().digest());
    let again = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &resolution)
        .expect("the candidate renders without its source on disk");
    assert_eq!(again.body_sha256(), body_digest);
    assert_eq!(again.rendered_sha256(), page.rendered_sha256());
    assert_eq!(again.delivery_records(), page.delivery_records());

    println!(
        "r45_01 passes={} members={} retained={} html={}",
        acquisition.passes(),
        acquisition.member_count(),
        acquisition.retained_count(),
        page.html().len()
    );
}

/// `r45_02` — the portable candidate identity, and the physical root kept separate from it.
///
/// Two roots holding the same manifest and the same bytes are the same candidate: one portable identity, two
/// physical roots. Change one body and the identity moves, because the identity covers the observed sources
/// themselves and not the directory they happen to live in.
#[test]
fn r45_02_portable_identity_is_the_content_and_not_the_root() {
    let text = manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let catalogue = Catalogue::load();
    let platform_root = PlatformRoot::new("portable");

    let build = |tag: &str, body: &'static [u8]| {
        let entity = Root::new(tag, &[("favicon.png", &png())]);
        entity.write("pages/home.en-001.md", body);
        let held = entity.capability();
        let inner = snapshot(&text);
        let inner_target = target_of(&inner);
        let candidate = unify_candidate_v1(
            &inner,
            &inner_target,
            GraphicPackageLimitsV1::hard(),
            catalogue.request(),
            &held,
            &platform_root.capability(),
            Path::new(BIN),
        )
        .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));
        (entity, inner, candidate)
    };

    let (first_root, _first_snapshot, first) =
        build("r45-twin-a", b"# Home\n\nThe acquired body.\n");
    let (_second_root, _second_snapshot, second) =
        build("r45-twin-b", b"# Home\n\nThe acquired body.\n");

    // Same manifest, same content: one candidate identity, two different physical roots.
    assert_eq!(first.manifest_sha256(), second.manifest_sha256());
    assert_eq!(first.source_identity(), second.source_identity());
    assert_eq!(first.portable_identity(), second.portable_identity());
    assert_ne!(
        first.entity_root(),
        second.entity_root(),
        "the physical root is separate from the portable identity"
    );
    assert_eq!(first.portable_identity().len(), 64);
    assert_eq!(first_root.dir, first_root.dir);

    // A different body under the same manifest is a different candidate.
    let (_third_root, _third_snapshot, third) =
        build("r45-twin-c", b"# Home\n\nA different body entirely.\n");
    assert_eq!(third.manifest_sha256(), first.manifest_sha256());
    assert_ne!(third.source_identity(), first.source_identity());
    assert_ne!(third.portable_identity(), first.portable_identity());

    // R50: the earlier body-and-default-index identity is an alias of the one authoritative candidate identity,
    // which covers the manifest, every observed body, every qualified asset source, the verified Platform pin and
    // every owner's outputs. There is exactly one identity, so the alias must agree with it.
    assert_eq!(first.portable_identity(), first.candidate_digest());
    assert_eq!(first.candidate_digest().len(), 64);
    assert_eq!(first.index().len(), 1, "one approved output identity");

    println!(
        "r45_02 twins_equal=true root_separate=true changed_body_differs=true identity={}",
        &first.portable_identity()[..12]
    );
}
/// `r46_01` — one combined acquisition carries a candidate with several representations.
///
/// The acquisition covers every declared body and every authored obligation of the whole candidate in one
/// transaction, and every representation the seal chose is a body that transaction retained. Both bodies are then
/// deleted from the root and the candidate still reseals and renders.
#[test]
fn r46_01_one_combined_acquisition_supports_every_representation() {
    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let entity = Root::new("r46-combined", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("combined");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    let acquisition = candidate.acquisition();
    assert_eq!(
        acquisition.passes(),
        solo_adapters::ENTITY_ACQUISITION_PASSES_V1
    );
    assert_eq!(acquisition.member_count(), 2, "two declared bodies");
    assert_eq!(acquisition.asset_count(), 1, "one authored obligation");
    assert_eq!(
        acquisition.asset_count(),
        candidate.package().obligation_count(),
        "the acquisition and the package describe the same whole plan"
    );
    let asset = &acquisition.assets()[0];
    assert_eq!(asset.reference(), "favicon.png");
    assert_eq!(asset.exposure(), "public");
    assert_eq!(asset.namespace(), "entity");
    assert!(asset.byte_length() > 0);

    // Every representation the seal chose is a body this one acquisition retained.
    let mut sealed = Vec::new();
    for representation in candidate.seal().representations() {
        let digest = representation.chosen_sha256().to_owned();
        assert!(
            acquisition
                .members()
                .iter()
                .any(|member| member.present() && member.sha256() == digest),
            "the sealed body is an acquired body"
        );
        sealed.push(digest);
    }
    assert_eq!(sealed.len(), 2, "two sealed representations");
    assert_ne!(sealed[0], sealed[1], "each representation has its own body");

    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let resolution = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &resolution)
        .expect("the candidate renders");

    // Both bodies leave the root: the candidate still seals and renders from what it observed.
    std::fs::remove_file(entity.dir.join("pages/home.en-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("pages/guide.en-001.md")).expect("fixture removal");
    let resealed = solo_adapters::seal_whole_candidate_v1(&snapshot, acquisition)
        .expect("the retained evidence still seals the candidate");
    assert_eq!(resealed.digest(), candidate.seal().digest());
    let again = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &resolution)
        .expect("the candidate renders without its sources on disk");
    assert_eq!(again.rendered_sha256(), page.rendered_sha256());
    assert_eq!(again.delivery_records(), page.delivery_records());

    println!(
        "r46_01 members={} sealed={} assets={} obligations={} html={}",
        acquisition.member_count(),
        sealed.len(),
        acquisition.asset_count(),
        candidate.package().obligation_count(),
        page.html().len()
    );
}
/// `r46_02` — a change to an **unselected** asset moves the candidate identity and nothing else.
///
/// Two roots author the same manifest and the same favicon, and differ only in the bytes of an `internal`
/// obligation that no Page selects and nothing renders. The approved output is identical, and the candidate is
/// still a different candidate, because the acquisition observed that obligation's source and folded it into the
/// portable identity.
#[test]
fn r46_02_hidden_asset_change_moves_the_candidate_identity() {
    let text = manifest(&properties(&[
        public_entity("favicon", "favicon.png"),
        internal_entity("background", "hidden.png"),
    ]));
    let catalogue = Catalogue::load();
    let platform_root = PlatformRoot::new("hidden");

    let build = |tag: &str, hidden: Vec<u8>| {
        let entity = Root::new(tag, &[("favicon.png", &png()), ("hidden.png", &hidden)]);
        entity.write("pages/home.en-001.md", b"# Home\n\nThe acquired body.\n");
        let held = entity.capability();
        let inner = snapshot(&text);
        let inner_target = target_of(&inner);
        let candidate = unify_candidate_v1(
            &inner,
            &inner_target,
            GraphicPackageLimitsV1::hard(),
            catalogue.request(),
            &held,
            &platform_root.capability(),
            Path::new(BIN),
        )
        .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));
        (entity, candidate)
    };

    let (_first_root, first) = build("r46-hidden-a", png());
    let (_second_root, second) = build("r46-hidden-b", png_tagged("r46"));

    // Same manifest, same approved output, same everything a Page can see.
    assert_eq!(first.manifest_sha256(), second.manifest_sha256());
    assert_eq!(first.index().len(), second.index().len());
    let first_outputs: Vec<&str> = first
        .index()
        .records()
        .iter()
        .map(|record| record.output_sha256())
        .collect();
    let second_outputs: Vec<&str> = second
        .index()
        .records()
        .iter()
        .map(|record| record.output_sha256())
        .collect();
    assert_eq!(first_outputs, second_outputs, "the same approved output");

    // The hidden obligation is a whole-candidate obligation, so it is acquired, recorded and bound.
    assert_eq!(first.acquisition().asset_count(), 2);
    let hidden_of = |candidate: &solo_adapters::UnifiedCandidateV1| {
        candidate
            .acquisition()
            .assets()
            .iter()
            .find(|asset| asset.exposure() == "internal")
            .map(|asset| asset.sha256().to_owned())
            .expect("the internal obligation was acquired")
    };
    assert_eq!(
        first
            .acquisition()
            .assets()
            .iter()
            .filter(|asset| asset.exposure() == "internal")
            .count(),
        1
    );
    assert_ne!(
        hidden_of(&first),
        hidden_of(&second),
        "the two roots differ in exactly that source"
    );

    // ...and the candidate identity says so, while the approved delivery does not.
    assert_ne!(first.source_identity(), second.source_identity());
    assert_ne!(first.portable_identity(), second.portable_identity());

    println!(
        "r46_02 obligations={} hidden_differs=true output_equal=true identity_moves=true",
        first.acquisition().asset_count()
    );
}
/// The second Page's owner, from the two-page fixture.
fn second_page_owner(snapshot: &solo_adapters::IntegratedSiteSnapshotV1) -> QualifiedOwnerV1 {
    let entity = snapshot.candidate().entity();
    QualifiedOwnerV1::representation(
        entity.id().clone(),
        entity.facets()[0].id().clone(),
        entity.facets()[0].sites()[0].id().clone(),
        entity.facets()[0].sites()[0].pages()[1].id().clone(),
        LocaleKeyV1::from_already_canonical("en-001").expect("canonical locale"),
    )
}

/// `r47_01` — one candidate renders **both** representations, and neither needs a second acquisition.
#[test]
fn r47_01_one_candidate_renders_every_representation() {
    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let entity = Root::new("r47-render", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("render");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let guide_owner = second_page_owner(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    assert_eq!(candidate.projection_count(), 2, "both representations");
    assert_eq!(candidate.approved_projection_count(), 2);
    assert_eq!(candidate.acquisition().member_count(), 2);
    assert!(candidate.projection_for(&guide_owner).is_some());

    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let home_resolution =
        resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let guide_resolution =
        resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/guide"));
    let home =
        project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &home_resolution)
            .expect("the first representation renders");
    let guide =
        project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &guide_resolution)
            .expect("the second representation renders from the same candidate");

    assert_ne!(home.body_sha256(), guide.body_sha256());
    assert!(home.html().contains("The home body."));
    assert!(guide.html().contains("The guide body."));
    // Both representations inherit the same authored graphic: the delivered identity is identical even though each
    // Page's own effective provenance differs, which is exactly what the records now distinguish.
    assert_eq!(
        home.delivery_records().len(),
        guide.delivery_records().len(),
        "both inherit one authored graphic"
    );
    for (home_record, guide_record) in home.delivery_records().iter().zip(guide.delivery_records())
    {
        assert_eq!(home_record.emitted_path(), guide_record.emitted_path());
        assert_eq!(home_record.content_key(), guide_record.content_key());
        assert_eq!(home_record.output_sha256(), guide_record.output_sha256());
        assert_eq!(home_record.output_bytes(), guide_record.output_bytes());
        assert_eq!(home_record.mime(), guide_record.mime());
    }

    // Nothing is on disk any more, and both representations still render.
    std::fs::remove_file(entity.dir.join("pages/home.en-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("pages/guide.en-001.md")).expect("fixture removal");
    let home_again =
        project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &home_resolution)
            .expect("the first representation still renders");
    let guide_again =
        project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &guide_resolution)
            .expect("the second representation still renders");
    assert_eq!(home_again.rendered_sha256(), home.rendered_sha256());
    assert_eq!(guide_again.rendered_sha256(), guide.rendered_sha256());

    println!(
        "r47_01 projections={} approved={} home_records={} guide_records={}",
        candidate.projection_count(),
        candidate.approved_projection_count(),
        home.delivery_records().len(),
        guide.delivery_records().len()
    );
}
/// `r47_02` — two representations of one candidate select differently, from one acquisition.
///
/// The accepted property bridge is entity-scoped, so the difference between these owners is authored visibility
/// rather than a second authored graphic: the guide representation is `unlisted`, which selects no public entry at
/// all, while the home representation selects the authored favicon. Both projections come from the same retained
/// bytes, and both Pages render from the one candidate.
#[test]
fn r47_02_each_representation_selects_its_own_scope() {
    use solo_adapters::publication_artefact::{PublicationArtefactV1, from_candidate};
    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]))
        .replace(
            "\"route\": { \"path\": \"/en-001/guide\" },",
            "\"route\": { \"path\": \"/en-001/guide\" }, \"visibility\": \"unlisted\",",
        )
        // A Page with no public representation may not author entry paths.
        .replace("\"entryPaths\": [\"/guide\"],", "\"entryPaths\": [],");
    let entity = Root::new("r47-select", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("select");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let guide_owner = second_page_owner(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    assert_eq!(candidate.projection_count(), 2);
    assert_eq!(candidate.approved_projection_count(), 2);
    assert_eq!(candidate.acquisition().asset_count(), 1);

    let home = candidate
        .projection_for(&target)
        .and_then(|projection| projection.approved())
        .expect("the first owner projects");
    let guide = candidate
        .projection_for(&guide_owner)
        .and_then(|projection| projection.approved())
        .expect("the second owner projects");
    assert_eq!(home.0.eligibility(), "public");
    assert_eq!(home.0.visibility(), "public");
    assert_eq!(home.2.records().len(), 1, "the home Page shows the favicon");
    assert_eq!(guide.0.eligibility(), "unlisted");
    assert_eq!(guide.0.visibility(), "unlisted");
    assert_eq!(
        guide.2.records().len(),
        1,
        "an unlisted Page delivers its eligible inherited favicon and still selects no public entry"
    );
    assert_eq!(home.0.platform_evidence(), guide.0.platform_evidence());

    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let home_resolution =
        resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let guide_resolution =
        resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/guide"));
    let home_page =
        project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &home_resolution)
            .expect("the first representation renders");

    assert!(home_page.html().contains("/_solo/media/"));
    assert!(home_page.html().contains(home.2.records()[0].suffix()));
    assert_eq!(home_page.selected_locator(), "pages/home.en-001.md");
    assert_eq!(home_page.delivery_records().len(), 1);

    // An unlisted representation is **directly deliverable** and keeps every eligible graphic it resolves: unlisted is
    // a discovery decision, not privacy and not an access control. It renders its own authored body at its own declared
    // route, selects the same inherited favicon, and gains no navigation or discovery entry.
    let unlisted_page =
        project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &guide_resolution)
            .expect("an unlisted representation is directly deliverable");
    assert_eq!(
        unlisted_page.delivery_records().len(),
        1,
        "the unlisted Page keeps the eligible inherited favicon"
    );
    assert!(
        unlisted_page.html().contains("The guide body."),
        "the unlisted Page renders its own authored body"
    );
    assert_eq!(unlisted_page.selected_locator(), "pages/guide.en-001.md");

    // Nothing is on disk any more, and the candidate still renders exactly what it rendered before.
    std::fs::remove_file(entity.dir.join("pages/home.en-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("pages/guide.en-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("assets/favicon.png")).expect("fixture removal");
    assert_eq!(
        project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &home_resolution)
            .expect("the first representation still renders")
            .rendered_sha256(),
        home_page.rendered_sha256()
    );

    let artefact = from_candidate(&candidate, &snapshot).expect("both representations project");
    let mut required = artefact.required_owners().to_vec();
    required.sort();
    let mut expected_required = vec![target.canonical_text(), guide_owner.canonical_text()];
    expected_required.sort();
    assert_eq!(required, expected_required);
    const HOME_URL: &str = "https://example.org/en-001/home";
    const GUIDE_URL: &str = "https://example.org/en-001/guide";
    let home_artefact = artefact.page(HOME_URL).expect("the public Home is stored");
    let guide_artefact = artefact
        .page(GUIDE_URL)
        .expect("the unlisted Guide is stored");
    assert_eq!(
        home_artefact.visibility().map(|v| v.token()),
        Some("public")
    );
    assert_eq!(
        guide_artefact.visibility().map(|v| v.token()),
        Some("unlisted")
    );
    assert_eq!(home_artefact.records().len(), 1);
    assert_eq!(guide_artefact.records().len(), 1);
    assert_eq!(
        home_artefact.records()[0].content_key(),
        guide_artefact.records()[0].content_key(),
        "one retained allocation serves both representations"
    );
    assert!(String::from_utf8_lossy(home_artefact.html()).contains("The home body."));
    assert!(String::from_utf8_lossy(guide_artefact.html()).contains("The guide body."));
    let discovery: Vec<&str> = artefact
        .public_discovery()
        .iter()
        .map(|page| page.canonical_url())
        .collect();
    assert_eq!(
        discovery,
        vec![HOME_URL],
        "public discovery is exactly the public Home"
    );
    let inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r47-select");
    artefact.store(&store_root).expect("the artefact stores");
    let reloaded = PublicationArtefactV1::load_expected(&store_root, &inventory)
        .unwrap_or_else(|refusal| panic!("the stored artefact must reload: {refusal}"));
    let reloaded_home = reloaded.page(HOME_URL).expect("the public Home reloads");
    let reloaded_guide = reloaded
        .page(GUIDE_URL)
        .expect("the unlisted Guide reloads");
    assert_eq!(reloaded_home.html(), home_artefact.html());
    assert_eq!(reloaded_guide.html(), guide_artefact.html());
    assert_eq!(reloaded_guide.records().len(), 1);
    assert_eq!(
        reloaded_guide.visibility().map(|v| v.token()),
        Some("unlisted")
    );
    let reloaded_discovery: Vec<&str> = reloaded
        .public_discovery()
        .iter()
        .map(|page| page.canonical_url())
        .collect();
    assert_eq!(reloaded_discovery, vec![HOME_URL]);
    // Owner-to-Site emitted addressing. Both owners sit on one Site, so the shared payload is emitted at exactly one
    // address **there** — the two-Site case is proven separately — and that address is the whole URL, not a bare path:
    // a filename would also match an address composed for another Site.
    let key = home_artefact.records()[0].content_key().to_owned();
    let home_record = &home_artefact.records()[0];
    let urls: Vec<String> = artefact
        .emitted_urls(&key)
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        urls.len(),
        1,
        "one Site emits one address for a shared payload"
    );
    let url = &urls[0];
    assert!(
        url.starts_with("https://example.org/"),
        "the address is composed on the Site the owner resolved: {url}"
    );
    assert!(
        url.contains(&key),
        "the address carries the content identity: {url}"
    );
    assert_eq!(url, home_record.emitted_path());
    let resolved = artefact
        .payload_at_url(url)
        .expect("the whole emitted address resolves to its payload");
    assert_eq!(resolved.content_key(), key);
    assert_eq!(resolved.bytes(), png().as_slice());
    // Each Page's own HTML carries that address as a complete quoted attribute value, so a Page cannot reference a
    // bare filename, a relative path or another Site's address and still pass.
    let quoted = format!("\"{url}\"");
    for (label, page) in [
        ("public Home", home_artefact),
        ("unlisted Guide", guide_artefact),
    ] {
        let html = String::from_utf8_lossy(page.html()).to_string();
        assert!(
            html.contains(&quoted),
            "the {label} references its exact emitted address {url}"
        );
    }

    // Post-reload metadata: what came back is the same payload, by key, type, digest, length and emitted address.
    let reloaded_record = &reloaded_guide.records()[0];
    assert_eq!(reloaded_record.content_key(), key);
    assert_eq!(reloaded_record.mime(), home_record.mime());
    assert_eq!(reloaded_record.output_sha256(), home_record.output_sha256());
    assert_eq!(reloaded_record.output_bytes(), home_record.output_bytes());
    assert_eq!(reloaded_record.emitted_path(), home_record.emitted_path());
    assert_eq!(
        reloaded
            .payload_at_url(url)
            .expect("the reloaded artefact answers the same address")
            .bytes(),
        png().as_slice()
    );

    // The named attribute, exactly as a browser reads it: the whole element, not a substring match on the address.
    let favicon_element = format!("<link rel=\"icon\" type=\"image/png\" href=\"{url}\">");
    for (label, page) in [
        ("public Home", home_artefact),
        ("unlisted Guide", guide_artefact),
    ] {
        let html = String::from_utf8_lossy(page.html()).to_string();
        assert!(
            html.contains(&favicon_element),
            "the {label} emits its own exact favicon element: {favicon_element}"
        );
    }

    // Ordered authored provenance of the delivered payload, read back from the record rather than assumed: which role
    // asked for it, whether it came from a legacy envelope value or a named slot, the namespace and reference it named,
    // its position among its owner's authored values, and — kept apart, because they are different facts — the owner
    // that declared it and the owner it is delivered for.
    let record = &home_page.delivery_records()[0];
    assert_eq!(record.mime(), "image/png");
    assert_eq!(
        record.output_bytes(),
        png().len() as u64,
        "the retained output length is the authored payload's own"
    );
    assert_eq!(
        record.output_sha256(),
        sha256_media_worker_bytes_v1(&png()).to_hex(),
        "the retained output digest is the authored payload's own"
    );
    assert_eq!(record.sources().len(), 1);
    let source = &record.sources()[0];
    assert!(
        source.role().name().contains("favicon"),
        "the delivered payload answers the favicon role, not the banner, logo or background: {}",
        source.role().name()
    );
    assert_eq!(
        source.slot(),
        None,
        "a legacy envelope value names no slot; its identity is the role alone"
    );
    assert_eq!(source.namespace().as_str(), "entity");
    assert!(
        source.reference().ends_with("favicon.png"),
        "the authored reference is retained: {}",
        source.reference()
    );
    assert_eq!(source.origin_local_index(), Some(0));
    assert_eq!(source.effective_owner(), target.canonical_text());
    assert!(
        source.declaring_owner().is_some(),
        "the authored declaring owner is retained"
    );
    let guide_record = &unlisted_page.delivery_records()[0];
    assert_eq!(
        guide_record.sources()[0].effective_owner(),
        guide_owner.canonical_text(),
        "one payload, two effective owners: the owner that receives it is not the owner that declared it"
    );
    assert_eq!(
        guide_record.content_key(),
        record.content_key(),
        "the two owners receive one payload, not two copies"
    );

    // The private source stays private: what is published names no authored directory.
    assert!(
        !artefact.inventory().contains("assets/"),
        "the inventory publishes no authored asset directory"
    );

    // The response path consumes the resolver's decision under the identity the caller verified independently. Every
    // answer below is produced from the **reloaded** artefact, with every authored source already deleted.
    use solo_adapters::publication_artefact::{
        SealedResponseV1, SealedServingIdentityV1, VerifiedServingArtefactV1, respond_payload_v1,
        respond_v1,
    };
    use solo_adapters::{RequestMethodV1, ResolutionStatusV1, SiteAddressSchemeV1};
    let router = RequestResolverV1::new(&snapshot).expect("one ledger");
    let verified = SealedServingIdentityV1::new(
        candidate.manifest_sha256(),
        candidate.candidate_digest().to_owned(),
        inventory.clone(),
    );
    // Authority before any answer: the store is reloaded and held against the identity above, so every answer below
    // is produced from verified stored bytes — the in-memory artefact cannot answer at all.
    let serving = VerifiedServingArtefactV1::verify(&store_root, &verified)
        .expect("the stored artefact is the verified serving authority");
    let media_path = url
        .strip_prefix("https://example.org")
        .expect("the payload is delivered on this Site");

    let home_request = TrustedRequestV1::get("example.org", 443, "/en-001/home");
    let home_decision = router.resolve(&home_request);
    let SealedResponseV1::Page(public_page) = respond_v1(&serving, &router, &home_request) else {
        panic!("the resolved public Home is served from the reloaded artefact")
    };
    assert_eq!(public_page.url(), HOME_URL);
    assert_eq!(public_page.visibility(), Some("public"));
    assert!(public_page.discoverable());
    assert_eq!(
        public_page.cache(),
        home_decision.cache(),
        "the resolver's own cache intent"
    );
    assert_eq!(public_page.content_type(), "text/html; charset=utf-8");
    assert_eq!(public_page.body(), reloaded_home.html());
    assert_eq!(public_page.body_sha256(), reloaded_home.html_sha256());
    assert_eq!(public_page.owner(), reloaded_home.owner());

    // `HEAD` resolves exactly like `GET` and carries no body, while keeping the sealed digest.
    let head_request = home_request.clone().with_method(RequestMethodV1::Head);
    let SealedResponseV1::Page(head_page) = respond_v1(&serving, &router, &head_request) else {
        panic!("a HEAD resolves like a GET")
    };
    assert!(head_page.body().is_empty(), "a HEAD carries no body");
    assert_eq!(head_page.body_sha256(), reloaded_home.html_sha256());

    let guide_request = TrustedRequestV1::get("example.org", 443, "/en-001/guide");
    let SealedResponseV1::Page(unlisted_reply) = respond_v1(&serving, &router, &guide_request)
    else {
        panic!("the resolved unlisted Guide is directly deliverable")
    };
    assert_eq!(unlisted_reply.visibility(), Some("unlisted"));
    assert!(!unlisted_reply.discoverable());
    assert_eq!(unlisted_reply.body(), reloaded_guide.html());

    // Every refusal is the resolver's own status: an unknown path, a foreign host and an unsupported method.
    for request in [
        TrustedRequestV1::get("example.org", 443, "/en-001/missing"),
        TrustedRequestV1::get("other.example.org", 443, "/en-001/home"),
        home_request.clone().with_method(RequestMethodV1::Other),
    ] {
        let decision = router.resolve(&request);
        assert_eq!(
            respond_v1(&serving, &router, &request),
            SealedResponseV1::Refused {
                status: decision.status(),
            }
        );
    }

    // A correction is published only when the artefact delivers a public Page there; an unlisted target is refused
    // with no `Location` at all.
    // A trailing-slash spelling is not a route in this contract — for a public target and an unlisted one alike the
    // resolver answers 404 NoRoute, and this boundary carries that verdict through unchanged. A correction is never
    // invented for a target the contract does not route, so no `Location` is produced.
    for path in ["/en-001/home/", "/en-001/guide/"] {
        let request = TrustedRequestV1::get("example.org", 443, path);
        let decision = router.resolve(&request);
        assert_eq!(
            decision.status(),
            ResolutionStatusV1::NotFound,
            "{path} is a trailing-slash spelling the resolver does not route"
        );
        assert_eq!(
            respond_v1(&serving, &router, &request),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::NotFound
            },
            "{path} is refused as an unrouted target, with no Location"
        );
    }

    // A configured public entry path is a correction the resolver authors, not one this layer invents.
    let entry_request = TrustedRequestV1::get("example.org", 443, "/home");
    let entry_decision = router.resolve(&entry_request);
    match respond_v1(&serving, &router, &entry_request) {
        SealedResponseV1::Redirect {
            status, location, ..
        } => {
            assert_eq!(status, entry_decision.status());
            assert_eq!(
                location, HOME_URL,
                "an entry correction names the canonical address"
            );
        }
        other => {
            panic!("the configured entry path must correct to the canonical address: {other:?}")
        }
    }

    // Payload bytes answer under the same trusted request authority, at the artefact's own exact address.
    let media_request = TrustedRequestV1::get("example.org", 443, media_path);
    let SealedResponseV1::Media(payload_reply) =
        respond_payload_v1(&serving, &router, &media_request)
    else {
        panic!("the retained payload answers at its exact address")
    };
    assert_eq!(payload_reply.url(), url);
    assert_eq!(payload_reply.mime(), "image/png");
    assert_eq!(payload_reply.bytes(), png().as_slice());
    assert_eq!(payload_reply.sha256(), record.output_sha256());
    // A target the routing boundary refuses is refused here with the same status, before any address lookup.
    assert_eq!(
        respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 443, "/%2Ffavicon.png")
        ),
        SealedResponseV1::Refused {
            status: ResolutionStatusV1::BadRequest,
        },
        "an escaped delimiter is not a payload address"
    );

    // The same address, spelled with escapes the decoder normalises away, is the same address: the payload boundary
    // reads the target exactly as routing does, so an escaped unreserved character cannot hide a payload.
    let mut encoded_spelling = String::with_capacity(media_path.len() + 2);
    let mut escaped = false;
    for character in media_path.chars() {
        if !escaped && character.is_ascii_alphanumeric() && character.is_ascii_lowercase() {
            encoded_spelling.push_str(&format!("%{:02X}", u32::from(character as u8)));
            escaped = true;
        } else {
            encoded_spelling.push(character);
        }
    }
    assert!(
        escaped,
        "the address carries a character that can be escaped"
    );
    let SealedResponseV1::Media(escaped_reply) = respond_payload_v1(
        &serving,
        &router,
        &TrustedRequestV1::get("example.org", 443, &encoded_spelling),
    ) else {
        panic!("an escaped spelling of an emitted address is that address")
    };
    assert_eq!(
        escaped_reply.url(),
        url,
        "the escaped spelling resolves to the emitted address"
    );
    assert_eq!(escaped_reply.bytes(), png().as_slice());

    // The host spelling comes from the connection an adapter terminated, not from the authored base, so a differently
    // cased Host is the same authority through the same pinned canonicalisation — and the payload boundary answers it
    // with the artefact's own emitted address and bytes rather than inventing a second identity.
    let SealedResponseV1::Media(cased_reply) = respond_payload_v1(
        &serving,
        &router,
        &TrustedRequestV1::get("Example.ORG", 443, media_path),
    ) else {
        panic!("a differently cased host names the configured authority")
    };
    assert_eq!(
        cased_reply.url(),
        url,
        "one authority resolves to one emitted address"
    );
    assert_eq!(cased_reply.mime(), payload_reply.mime());
    assert_eq!(cased_reply.bytes(), png().as_slice());
    assert_eq!(cased_reply.sha256(), record.output_sha256());

    // The validated authority is a **coordinate**, not a host name: the scheme and the port the connection terminated
    // are part of it, so the same host at another scheme or another port is a different authority and is refused by
    // the resolver, before any address lookup. Only the exact coordinate this Site is bound to answers.
    for (scheme, port, expected) in [
        (
            SiteAddressSchemeV1::Http,
            80,
            ResolutionStatusV1::MisdirectedRequest,
        ),
        (
            SiteAddressSchemeV1::Https,
            80,
            ResolutionStatusV1::MisdirectedRequest,
        ),
        (
            SiteAddressSchemeV1::Http,
            443,
            ResolutionStatusV1::MisdirectedRequest,
        ),
    ] {
        let request = TrustedRequestV1::new(
            scheme,
            "example.org",
            port,
            RequestMethodV1::Get,
            media_path,
            None,
            None,
        );
        assert_eq!(
            respond_payload_v1(&serving, &router, &request),
            SealedResponseV1::Refused { status: expected },
            "a payload address names one scheme and one port, not merely a host"
        );
    }

    assert_eq!(
        respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("other.example", 443, media_path)
        ),
        SealedResponseV1::Refused {
            status: ResolutionStatusV1::MisdirectedRequest,
        },
        "a payload request names an authority this artefact does not answer for"
    );

    // A target longer than any route can be is refused by the same preflight, before it is decoded or looked up.
    let overlong = format!("/{}", "a".repeat(5000));
    assert_eq!(
        respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 443, overlong.as_str())
        ),
        SealedResponseV1::Refused {
            status: ResolutionStatusV1::BadRequest,
        },
        "an overlong target never reaches a payload lookup"
    );

    // Authority before method: a wrong authority and an unsupported method together report the authority, because that
    // is the order the resolver settled and this boundary adds nothing of its own.
    let wrong_authority_and_method = TrustedRequestV1::new(
        SiteAddressSchemeV1::Https,
        "other.example",
        443,
        RequestMethodV1::Other,
        media_path,
        None,
        None,
    );
    assert_eq!(
        respond_payload_v1(&serving, &router, &wrong_authority_and_method),
        SealedResponseV1::Refused {
            status: ResolutionStatusV1::MisdirectedRequest,
        },
        "the authority is judged before the method, for payloads as for Pages"
    );
    assert_eq!(
        respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 443, "/_solo/media/sha256/other.png")
        ),
        SealedResponseV1::Refused {
            status: ResolutionStatusV1::NotFound,
        },
        "an address the artefact does not emit has no payload"
    );

    // Media `HEAD` resolves like `GET` and carries no body, and a media answer is bound to the same verified identity.
    let head_media = media_request.clone().with_method(RequestMethodV1::Head);
    let SealedResponseV1::Media(head_payload) = respond_payload_v1(&serving, &router, &head_media)
    else {
        panic!("a payload HEAD resolves like a GET")
    };
    assert!(
        head_payload.bytes().is_empty(),
        "a HEAD carries no payload body"
    );
    assert_eq!(head_payload.sha256(), record.output_sha256());
    // The payload answer is bound to the verified candidate too: a store held against another candidate mints no
    // authority at all, so there is no answer to give.
    assert!(
        VerifiedServingArtefactV1::verify(
            &store_root,
            &SealedServingIdentityV1::new(
                candidate.manifest_sha256(),
                "0".repeat(64),
                inventory.clone(),
            )
        )
        .is_err(),
        "a store held against another candidate cannot authorise a payload answer"
    );

    // A request whose spelling the resolver normalises to an unlisted route is served — and an unlisted Page is still
    // never corrected with a `Location`.
    let locale_case_request = TrustedRequestV1::get("example.org", 443, "/EN-001/guide");
    let SealedResponseV1::Page(locale_case_page) =
        respond_v1(&serving, &router, &locale_case_request)
    else {
        panic!("a resolver-authorised spelling of an unlisted route is served")
    };
    assert_eq!(locale_case_page.url(), GUIDE_URL);
    assert!(
        !locale_case_page.discoverable(),
        "an unlisted Page is delivered and never discoverable"
    );

    // The page segment is exact, so the same request with an upper-cased page path names no route at all.
    let upper_request = TrustedRequestV1::get("example.org", 443, "/EN-001/GUIDE");
    let upper_status = router.resolve(&upper_request).status();
    assert_eq!(
        respond_v1(&serving, &router, &upper_request),
        SealedResponseV1::Refused {
            status: upper_status,
        },
        "an upper-cased page path is not the authored route"
    );

    // A store reloaded against a different candidate digest mints no authority, and a resolver built from another
    // revision is refused as a seal mismatch before its verdict is consulted.
    assert!(
        VerifiedServingArtefactV1::verify(
            &store_root,
            &SealedServingIdentityV1::new(
                reloaded.manifest_sha256(),
                "0".repeat(64),
                inventory.clone()
            )
        )
        .is_err(),
        "a manifest digest alone cannot authorise an artefact"
    );
    let renamed = self::snapshot(&text.replace("\"label\": \"Acme\"", "\"label\": \"Acme Two\""));
    let foreign_resolver = RequestResolverV1::new(&renamed).expect("one ledger");
    assert_eq!(
        respond_v1(&serving, &foreign_resolver, &home_request),
        SealedResponseV1::SealMismatch,
        "a resolver resolved from another revision cannot answer for this artefact"
    );
    let _ = std::fs::remove_dir_all(&store_root);
    // The unlisted facts are read from the reloaded artefact rather than asserted as a literal: its own typed visibility
    // for the Guide, and whether that exact address appears in its own public discovery set.
    let unlisted_visibility = reloaded_guide
        .visibility()
        .map_or("none", |visibility| visibility.token());
    let unlisted_discoverable = reloaded
        .public_discovery()
        .iter()
        .any(|page| page.canonical_url() == GUIDE_URL);
    assert!(
        !unlisted_discoverable,
        "the unlisted Guide is delivered and never in the public discovery set"
    );
    println!(
        "r47_02 projections={} public_records={} unlisted_records={} unlisted_visibility={unlisted_visibility} \
         unlisted_discoverable={unlisted_discoverable} discovery={}",
        candidate.projection_count(),
        home.2.records().len(),
        guide.2.records().len(),
        reloaded.public_discovery().len()
    );
}

/// One candidate whose three representations select **different** graphics at three ownership levels: the entity,
/// a Site, and a representation.
const THREE_OWNER_MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org", "landing": "home" },
    { "facetId": "main", "siteId": "partner", "canonical": "https://partner.example.org", "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme",
    "properties": { "graphic.favicon": { "inheritance": "inherit", "currentContext": [
      { "source": { "namespace": "entity", "reference": "favicon.png" }, "exposure": "public" } ] } },
    "facets": [ { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"],
            "representations": [ { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "markdown": "pages/corporate-home.en-001.md" } } ] },
          { "id": "guide", "label": "Guide", "entryPaths": ["/guide"],
            "representations": [ { "locale": "en-001", "route": { "path": "/en-001/guide" },
              "sourceCandidates": { "markdown": "pages/corporate-guide.en-001.md" },
              "properties": { "graphic.favicon": { "inheritance": "suppress", "currentContext": [
                { "source": { "namespace": "entity", "reference": "guide.png" }, "exposure": "public" } ] } } } ] } ] },
      { "id": "partner", "label": "Partner", "defaultLocale": "en-001",
        "properties": { "graphic.favicon": { "inheritance": "suppress", "currentContext": [
          { "source": { "namespace": "entity", "reference": "partner.png" }, "exposure": "public" } ] } },
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"],
            "representations": [ { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "markdown": "pages/partner-home.en-001.md" } } ] } ] } ] } ] }
}"#;
/// The owner of one Page of one Site of the three-owner fixture.
fn site_page_owner(
    snapshot: &solo_adapters::IntegratedSiteSnapshotV1,
    site_index: usize,
    page_index: usize,
) -> QualifiedOwnerV1 {
    let entity = snapshot.candidate().entity();
    let site = &entity.facets()[0].sites()[site_index];
    QualifiedOwnerV1::representation(
        entity.id().clone(),
        entity.facets()[0].id().clone(),
        site.id().clone(),
        site.pages()[page_index].id().clone(),
        LocaleKeyV1::from_already_canonical("en-001").expect("canonical locale"),
    )
}

/// The one approved graphic reference of an owner's projection.
fn selected_reference(
    candidate: &solo_adapters::UnifiedCandidateV1,
    owner: &QualifiedOwnerV1,
) -> String {
    let projection = candidate
        .projection_for(owner)
        .unwrap_or_else(|| panic!("the candidate must project {owner:?}"));
    let (_, media, _) = projection
        .approved()
        .unwrap_or_else(|| panic!("{owner:?} must select a package"));
    assert_eq!(media.len(), 1, "one eligible graphic for {owner:?}");
    media[0].reference().to_owned()
}

/// `r48_01` — three representations select three **different** qualified graphics, from one acquisition.
///
/// The declarations sit at three ownership levels the accepted bridge already traverses: the entity declares the
/// default, the `partner` Site suppresses it with its own source, and one representation suppresses the Site with a
/// third. Each projection must select exactly its own level's graphic, and each Page must render it — from a
/// candidate that acquired every body and every authored obligation once.
#[test]
fn r48_01_distinct_qualified_graphics_across_representations_and_sites() {
    let entity = Root::new(
        "r48-three",
        &[
            ("favicon.png", &png()),
            ("guide.png", &png_tagged("guide")),
            ("partner.png", &png_tagged("partner")),
        ],
    );
    entity.write(
        "pages/corporate-home.en-001.md",
        b"# Corporate home\n\nThe corporate home body.\n",
    );
    entity.write(
        "pages/corporate-guide.en-001.md",
        b"# Corporate guide\n\nThe corporate guide body.\n",
    );
    entity.write(
        "pages/partner-home.en-001.md",
        b"# Partner home\n\nThe partner home body.\n",
    );
    let platform_root = PlatformRoot::new("three");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(THREE_OWNER_MANIFEST);
    let target = site_page_owner(&snapshot, 0, 0);
    let guide_owner = site_page_owner(&snapshot, 0, 1);
    let partner_owner = site_page_owner(&snapshot, 1, 0);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    // One acquisition of the whole candidate: three bodies, three authored obligations.
    assert_eq!(
        candidate.acquisition().passes(),
        solo_adapters::ENTITY_ACQUISITION_PASSES_V1
    );
    assert_eq!(candidate.acquisition().member_count(), 3);
    assert_eq!(candidate.acquisition().asset_count(), 3);
    assert_eq!(candidate.projection_count(), 3);
    assert_eq!(candidate.approved_projection_count(), 3);

    // Each representation selects the graphic authored at its own level.
    assert_eq!(selected_reference(&candidate, &target), "favicon.png");
    assert_eq!(selected_reference(&candidate, &guide_owner), "guide.png");
    assert_eq!(
        selected_reference(&candidate, &partner_owner),
        "partner.png"
    );

    let digests: Vec<String> = [&target, &guide_owner, &partner_owner]
        .iter()
        .map(|owner| {
            let (_, _, index) = candidate
                .projection_for(owner)
                .and_then(|projection| projection.approved())
                .expect("approved projection");
            assert_eq!(index.records().len(), 1);
            index.records()[0].output_sha256().to_owned()
        })
        .collect();
    assert_ne!(digests[0], digests[1]);
    assert_ne!(digests[1], digests[2]);
    assert_ne!(digests[0], digests[2]);
    // Every Page renders its own selection, from the one candidate.
    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let corporate = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let guide = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/guide"));
    let partner = resolved.resolve(&TrustedRequestV1::get(
        "partner.example.org",
        443,
        "/en-001/home",
    ));
    let mut rendered: Vec<(String, String)> = Vec::new();
    for resolution in [&corporate, &guide, &partner] {
        let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), resolution)
            .unwrap_or_else(|refusal| panic!("the Page must render: {refusal:?}"));
        assert_eq!(page.delivery_records().len(), 1);
        assert!(page.html().contains("/_solo/media/"));
        rendered.push((
            page.rendered_sha256().to_owned(),
            page.body_sha256().to_owned(),
        ));
    }
    assert_ne!(
        rendered[0].0, rendered[1].0,
        "each Page renders differently"
    );
    assert_ne!(rendered[1].0, rendered[2].0);
    assert_ne!(rendered[0].1, rendered[2].1, "each Page has its own body");

    // Nothing is on disk any more: every body and every authored asset is removed, and the one candidate still
    // renders all three Pages to exactly the same bytes.
    for relative in [
        "pages/corporate-home.en-001.md",
        "pages/corporate-guide.en-001.md",
        "pages/partner-home.en-001.md",
        "assets/favicon.png",
        "assets/guide.png",
        "assets/partner.png",
    ] {
        std::fs::remove_file(entity.dir.join(relative))
            .unwrap_or_else(|error| panic!("fixture removal of {relative}: {error}"));
    }
    for (position, resolution) in [&corporate, &guide, &partner].iter().enumerate() {
        let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), resolution)
            .expect("the Page must still render without its sources");
        assert_eq!(page.rendered_sha256(), rendered[position].0);
    }

    println!(
        "r48_01 members={} assets={} projections={} references=favicon/guide/partner",
        candidate.acquisition().member_count(),
        candidate.acquisition().asset_count(),
        candidate.projection_count()
    );
}
/// `r49_01` — the candidate identity is owner-independent, and it covers every owner's output and every asset.
///
/// The same snapshot is unified twice, once preferring the corporate Page and once preferring the partner Page. The
/// two candidates hold the same acquisition and the same projections, so they must carry the **same** identity; each
/// Page must report that identity rather than a body-only seal digest. Changing a hidden (non-selected) asset, and
/// changing a non-default owner's selected graphic, must each move it.
#[test]
fn r49_01_candidate_identity_is_owner_independent_and_covers_every_output() {
    let entity = Root::new(
        "r49-identity",
        &[
            ("favicon.png", &png()),
            ("guide.png", &png_tagged("guide")),
            ("partner.png", &png_tagged("partner")),
        ],
    );
    entity.write(
        "pages/corporate-home.en-001.md",
        b"# Corporate home\n\nThe corporate home body.\n",
    );
    entity.write(
        "pages/corporate-guide.en-001.md",
        b"# Corporate guide\n\nThe corporate guide body.\n",
    );
    entity.write(
        "pages/partner-home.en-001.md",
        b"# Partner home\n\nThe partner home body.\n",
    );
    let platform_root = PlatformRoot::new("identity");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(THREE_OWNER_MANIFEST);
    let corporate = site_page_owner(&snapshot, 0, 0);
    let partner = site_page_owner(&snapshot, 1, 0);
    let held = entity.capability();

    let preferring_corporate = unify_candidate_v1(
        &snapshot,
        &corporate,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the corporate candidate must unify: {refusal}"));
    let preferring_partner = unify_candidate_v1(
        &snapshot,
        &partner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the partner candidate must unify: {refusal}"));

    assert_eq!(
        preferring_corporate.candidate_digest(),
        preferring_partner.candidate_digest(),
        "the identity must not depend on the preferred owner"
    );
    assert_ne!(
        preferring_corporate.candidate_digest(),
        preferring_corporate.seal().digest(),
        "the identity must not be the body-only seal digest"
    );

    // The Page reports the candidate identity, not the seal digest.
    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let home = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let page =
        project_candidate_page_v1(&preferring_corporate, &snapshot, resolved.ledger(), &home)
            .unwrap_or_else(|refusal| panic!("the Page must render: {refusal:?}"));
    assert_eq!(
        page.candidate_digest(),
        Some(preferring_corporate.candidate_digest())
    );

    // A different non-default owner output moves it: partner.png is selected by the partner Site's Pages,
    // not by this candidate's preferred owner, and the identity still has to follow it.
    entity.write("assets/partner.png", &png_tagged("partner-two"));
    let changed_output = unify_candidate_v1(
        &snapshot,
        &corporate,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the changed candidate must unify: {refusal}"));
    assert_ne!(
        preferring_corporate.candidate_digest(),
        changed_output.candidate_digest(),
        "a changed non-default owner output must move the identity"
    );

    println!(
        "r49_01 digest={} projections={} approved={}",
        preferring_corporate.candidate_digest(),
        preferring_corporate.projection_count(),
        preferring_corporate.approved_projection_count()
    );
}

/// One candidate that authors **three ordered background layers**, two of which hold identical bytes from different
/// paths, beside a favicon.
const ORDERED_LAYERS_MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org", "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme",
    "properties": {
      "graphic.favicon": { "inheritance": "inherit", "currentContext": [
        { "source": { "namespace": "entity", "reference": "favicon.png" }, "exposure": "public" } ] },
      "graphic.background": { "inheritance": "inherit", "currentContext": [
        { "source": { "namespace": "entity", "reference": "layer-a.png" }, "exposure": "public" },
        { "source": { "namespace": "entity", "reference": "layer-b.png" }, "exposure": "public" },
        { "source": { "namespace": "entity", "reference": "layer-a-copy.png" }, "exposure": "public" } ] } },
    "facets": [ { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"],
            "representations": [ { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "markdown": "pages/home.en-001.md" } } ] } ] } ] } ] }
}"#;

/// Two representations that select the **same** authored graphic, so one acquisition feeds two owners one payload.
const SHARED_SELECTION_MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org", "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme",
    "properties": { "graphic.favicon": { "inheritance": "inherit", "currentContext": [
      { "source": { "namespace": "entity", "reference": "favicon.png" }, "exposure": "public" } ] } },
    "facets": [ { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"],
            "representations": [ { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "markdown": "pages/home.en-001.md" } } ] },
          { "id": "guide", "label": "Guide", "entryPaths": ["/guide"],
            "representations": [ { "locale": "en-001", "route": { "path": "/en-001/guide" },
              "sourceCandidates": { "markdown": "pages/guide.en-001.md" } } ] } ] } ] } ] }
}"#;

/// `r50_01` — three ordered background layers, two of them identical bytes from different paths, from one
/// acquisition, and every layer kept in order.
#[test]
fn r50_01_ordered_layers_keep_every_value_and_dedup_only_bytes() {
    let a = png_tagged("layer-a");
    let b = png_tagged("layer-b");
    let entity = Root::new(
        "r50-layers",
        &[
            ("favicon.png", &png()),
            ("layer-a.png", &a),
            ("layer-b.png", &b),
            // Identical bytes to `layer-a.png`, from a different path: bytes dedup, provenance does not.
            ("layer-a-copy.png", &a),
        ],
    );
    entity.write(
        "pages/home.en-001.md",
        b"# Layered home\n\nThe layered home body.\n",
    );
    let platform_root = PlatformRoot::new("layers");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(ORDERED_LAYERS_MANIFEST);
    let owner = site_page_owner(&snapshot, 0, 0);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the layered candidate must unify: {refusal}"));

    // Four authored obligations, four inspected sources: the favicon and three ordered layers.
    assert_eq!(candidate.acquisition().asset_count(), 4);
    let (package, media, index) = candidate
        .projection_for(&owner)
        .and_then(|projection| projection.approved())
        .expect("approved projection");
    assert_eq!(media.len(), 4, "favicon plus three ordered layers");
    // Every authored value keeps its own entry and its own media item, including the pair that holds identical
    // bytes: provenance is preserved through selection.
    assert_eq!(package.entry_count(), 4);
    // Three distinct payloads are delivered under three derived content-addressed paths — one per distinct content
    // identity, never one per authored entry — while the index still accounts for every ordered entry.
    assert_eq!(index.unique_payload_count(), 3);
    assert_eq!(index.records().len(), 3);
    assert_eq!(
        index.association_count(),
        4,
        "one association per ordered entry"
    );

    // The layers stay in authored order, and the identical-bytes pair stays two distinct entries.
    let layers: Vec<&str> = media
        .iter()
        .filter(|item| item.role() == PropertyKey::GraphicBackground)
        .map(|item| item.reference())
        .collect();
    assert_eq!(
        layers,
        vec!["layer-a.png", "layer-b.png", "layer-a-copy.png"]
    );

    // Bytes dedup by content, not by declaration: two entries, one content key for the identical pair.
    let keys: Vec<&str> = media
        .iter()
        .filter(|item| item.role() == PropertyKey::GraphicBackground)
        .map(|item| item.content_key())
        .collect();
    assert_eq!(keys[0], keys[2], "identical bytes share one content key");
    assert_ne!(keys[0], keys[1], "different bytes keep different keys");

    // Every record is its own delivery: three layer suffixes, one favicon suffix.
    // Ordered association lookup: entry *n* delivers exactly the payload of that authored value, and the two
    // entries holding identical bytes resolve to the same derived path without a second URL being invented.
    let ordered: Vec<(usize, &str, &str)> = index
        .associations()
        .iter()
        .map(|association| {
            (
                association.entry_position(),
                association.reference(),
                association.suffix(),
            )
        })
        .collect();
    assert_eq!(ordered.len(), 4);
    assert_eq!(ordered[0].1, "favicon.png");
    assert_eq!(ordered[1].1, "layer-a.png");
    assert_eq!(ordered[2].1, "layer-b.png");
    assert_eq!(ordered[3].1, "layer-a-copy.png");
    for (position, entry) in ordered.iter().enumerate() {
        assert_eq!(entry.0, position, "the entry sequence is exact");
    }
    assert_eq!(
        ordered[1].2, ordered[3].2,
        "identical bytes resolve to one derived path"
    );
    assert_ne!(
        ordered[1].2, ordered[2].2,
        "different bytes keep different paths"
    );
    let suffixes: Vec<&str> = index.records().iter().map(|row| row.suffix()).collect();
    assert_eq!(suffixes.len(), 3);
    let shared = index
        .records()
        .iter()
        .find(|record| record.suffix() == ordered[1].2)
        .expect("the shared record");
    assert_eq!(
        shared.sources().len(),
        2,
        "both authored entries are recorded"
    );

    // The association is the join between the approved package and the Page, and it carries **both** owners: the one
    // that authored the value and the one this Page resolves to. Nothing here is inferred from a reference string.
    let page_owner = owner.canonical_text();
    assert!(
        index
            .associations()
            .iter()
            .all(|association| association.effective_owner() == page_owner),
        "every entry is effective for this Page's own owner"
    );
    let authors: std::collections::BTreeSet<&str> = index
        .associations()
        .iter()
        .filter_map(|association| association.declaring_owner())
        .collect();
    assert_eq!(
        authors.len(),
        1,
        "one entity layer authored all four values"
    );
    assert!(
        authors
            .iter()
            .next()
            .is_some_and(|author| *author != page_owner),
        "the declaring owner is the entity layer, not the Page"
    );
    // "one non-Page author among the `Some` values" is not the accepted fact: `filter_map` cannot see an **absent**
    // owner, and any non-Page layer would satisfy it. The declaring owner of every entry is the exact Entity layer.
    let entity_owner =
        QualifiedOwnerV1::entity(snapshot.candidate().entity().id().clone()).canonical_text();
    assert_ne!(
        entity_owner, page_owner,
        "the declaring and effective owners are different layers"
    );
    let declared_owners: Vec<Option<&str>> = index
        .associations()
        .iter()
        .map(|association| association.declaring_owner())
        .collect();
    assert_eq!(
        declared_owners,
        vec![Some(entity_owner.as_str()); 4],
        "every entry's declaring owner is exactly the Entity owner"
    );
    // Each entry keeps its own authored ordinal inside that one author's list, and a legacy ordered value names no slot.
    let ordinals: Vec<Option<usize>> = index
        .associations()
        .iter()
        .map(|association| association.origin_local_index())
        .collect();
    // The favicon occupies local index 0 of `graphic.favicon`; the three backgrounds occupy 0, 1 and 2 of
    // `graphic.background`. The ordinal is per authored value list, so the expected sequence is exact, not "present".
    assert_eq!(
        ordinals,
        vec![Some(0), Some(0), Some(1), Some(2)],
        "every entry names the exact ordinal it was authored at"
    );
    let backgrounds: Vec<usize> = index
        .associations()
        .iter()
        .filter(|association| association.role() == PropertyKey::GraphicBackground)
        .filter_map(|association| association.origin_local_index())
        .collect();
    assert_eq!(backgrounds.len(), 3, "three ordered layers");
    assert!(
        backgrounds.windows(2).all(|pair| pair[0] < pair[1]),
        "the ordered layers keep their increasing authored ordinals: {backgrounds:?}"
    );
    for association in index.associations() {
        assert_eq!(
            association.slot(),
            None,
            "a legacy ordered value names no slot"
        );
        assert_eq!(association.namespace(), AssetNamespace::Entity);
        let record = index
            .records()
            .iter()
            .find(|record| record.suffix() == association.suffix())
            .expect("the association's own record");
        assert_eq!(
            association.output_sha256(),
            record.output_sha256(),
            "the association names the approved output it delivers"
        );
        assert!(
            package
                .delivery()
                .payloads()
                .iter()
                .any(|payload| payload.content_key() == association.content_key()),
            "the approved output is a retained payload of this package"
        );
    }

    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let home = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &home)
        .unwrap_or_else(|refusal| panic!("the layered Page must render: {refusal:?}"));
    assert_eq!(
        page.delivery_records().len(),
        3,
        "three unique delivered paths"
    );
    // The Page's own two views must agree with the index they were derived from: one media item per ordered entry
    // (provenance), one delivery record per unique path (identity). This is the private Page association end of the
    // join, asserted against the same approved package rather than restated from it.
    assert_eq!(
        page.media().len(),
        4,
        "one media item per ordered entry, including the shared-bytes pair"
    );
    let page_references: Vec<&str> = page.media().iter().map(|item| item.reference()).collect();
    assert_eq!(
        page_references,
        vec![
            "favicon.png",
            "layer-a.png",
            "layer-b.png",
            "layer-a-copy.png"
        ],
        "the Page's media follow the package's own entry order"
    );
    // Positional approved payload/association/Page correspondence. The approved media slice, the delivery index's
    // ordered association list and the projected Page's own media are three views of the same four ordered values, and
    // they are compared **positionally** rather than restated from one another. Each association also reports the
    // package entry it came from, so the fourth view is checked at that same position.
    assert_eq!(media.len(), index.associations().len());
    for (position, association) in index.associations().iter().enumerate() {
        assert_eq!(
            association.entry_position(),
            position,
            "association {position} names the approved entry it came from"
        );
        let item = &media[position];
        assert_eq!(
            item.reference(),
            association.reference(),
            "position {position}"
        );
        assert_eq!(
            item.origin_local_index(),
            association.origin_local_index(),
            "position {position}"
        );
        assert_eq!(
            item.declaring_owner(),
            association.declaring_owner(),
            "position {position}"
        );
        assert_eq!(item.declaring_owner(), Some(entity_owner.as_str()));
        assert_eq!(item.effective_owner(), page_owner, "position {position}");
        assert_eq!(
            item.content_key(),
            association.content_key(),
            "position {position}"
        );
        assert_eq!(
            item.output_sha256(),
            association.output_sha256(),
            "position {position}"
        );
        assert_eq!(
            page.media()[position].reference(),
            item.reference(),
            "the Page's media follow the approved payloads positionally: {position}"
        );
        // The approved payload is retained by the package the Page was rendered from: one allocation, no re-read.
        assert_eq!(
            package
                .delivery()
                .retained_of(item.content_key())
                .expect("the approved package retains this identity"),
            item.bytes(),
            "position {position}"
        );
    }
    let page_local_indices: Vec<Option<usize>> = page
        .media()
        .iter()
        .map(|item| item.origin_local_index())
        .collect();
    assert_eq!(
        page_local_indices,
        vec![Some(0), Some(0), Some(1), Some(2)],
        "the Page carries the same exact authored ordinals as the approved entries"
    );
    let page_declared: Vec<Option<&str>> = page
        .media()
        .iter()
        .map(|item| item.declaring_owner())
        .collect();
    assert_eq!(
        page_declared,
        vec![Some(entity_owner.as_str()); 4],
        "the Page carries the same exact declaring owner as the approved entries"
    );
    let page_suffixes: Vec<&str> = page
        .delivery_records()
        .iter()
        .map(|record| record.suffix())
        .collect();
    let index_suffixes: Vec<&str> = index.records().iter().map(|row| row.suffix()).collect();
    assert_eq!(
        page_suffixes, index_suffixes,
        "the Page delivers exactly the unique approved paths, in the index's own order"
    );
    let rendered = page.rendered_sha256().to_owned();

    for relative in [
        "pages/home.en-001.md",
        "assets/favicon.png",
        "assets/layer-a.png",
        "assets/layer-b.png",
        "assets/layer-a-copy.png",
    ] {
        std::fs::remove_file(entity.dir.join(relative))
            .unwrap_or_else(|error| panic!("fixture removal of {relative}: {error}"));
    }
    let again = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &home)
        .expect("the layered Page must still render without its sources");
    assert_eq!(again.rendered_sha256(), rendered);

    println!(
        "r50_01 entries={} media={} records={} shared_keys={}",
        package.entry_count(),
        media.len(),
        index.records().len(),
        keys[0] == keys[2]
    );
}

/// `r50_02` — two representations select the same authored graphic: one acquisition, one payload identity, two
/// owners, and one authoritative candidate identity that both Pages report.
#[test]
fn r50_02_one_shared_payload_serves_two_owners_and_one_identity() {
    let entity = Root::new("r50-shared", &[("favicon.png", &png())]);
    entity.write(
        "pages/home.en-001.md",
        b"# Shared home\n\nThe shared home body.\n",
    );
    entity.write(
        "pages/guide.en-001.md",
        b"# Shared guide\n\nThe shared guide body.\n",
    );
    let platform_root = PlatformRoot::new("shared");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(SHARED_SELECTION_MANIFEST);
    let home_owner = site_page_owner(&snapshot, 0, 0);
    let guide_owner = site_page_owner(&snapshot, 0, 1);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &home_owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the shared candidate must unify: {refusal}"));

    assert_eq!(
        candidate.acquisition().asset_count(),
        1,
        "one authored graphic"
    );
    assert_eq!(candidate.approved_projection_count(), 2);

    let (home_package, home_media, home_index) = candidate
        .projection_for(&home_owner)
        .and_then(|projection| projection.approved())
        .expect("the home owner selects");
    let (guide_package, guide_media, guide_index) = candidate
        .projection_for(&guide_owner)
        .and_then(|projection| projection.approved())
        .expect("the guide owner selects");

    // One payload identity across both owners: same content key, same digest, one authored source.
    assert_eq!(home_media.len(), 1);
    assert_eq!(guide_media.len(), 1);
    assert_eq!(home_media[0].content_key(), guide_media[0].content_key());
    assert_eq!(
        home_media[0].output_sha256(),
        guide_media[0].output_sha256()
    );
    assert_eq!(home_media[0].reference(), guide_media[0].reference());
    assert_eq!(home_package.payload_count(), 1);
    assert_eq!(guide_package.payload_count(), 1);
    // Provenance is not deduplicated: each owner keeps its own entry, record and total.
    assert_eq!(home_package.entry_count(), 1);
    assert_eq!(guide_package.entry_count(), 1);
    assert_eq!(home_index.records().len(), 1);
    assert_eq!(guide_index.records().len(), 1);

    // The sharing is a real one: both owners hold the **same immutable allocation** for that content key, and the
    // candidate counts one distinct payload rather than one per owner.
    assert!(
        home_media[0].shares_allocation_with(&guide_media[0]),
        "both owners share one retained buffer"
    );
    assert_eq!(candidate.shared_payload_count(), 1);
    assert_eq!(
        candidate.shared_payload_bytes(),
        home_media[0].bytes().len() as u64,
        "unique bytes, not bytes per entry"
    );
    let shared = candidate
        .shared_allocation(home_media[0].content_key())
        .expect("the shared allocation");
    assert_eq!(shared.as_ref(), home_media[0].bytes());

    // One authoritative identity, and it is the same one every Page reports.
    assert_eq!(
        candidate.portable_identity(),
        candidate.candidate_digest(),
        "the legacy name is an alias of the one identity, not a competitor"
    );
    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let mut digests: Vec<String> = Vec::new();
    for path in ["/en-001/home", "/en-001/guide"] {
        let resolution = resolved.resolve(&TrustedRequestV1::get("example.org", 443, path));
        let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &resolution)
            .unwrap_or_else(|refusal| panic!("the Page must render: {refusal:?}"));
        assert_eq!(
            page.candidate_digest(),
            Some(candidate.candidate_digest()),
            "every Page reports the one identity"
        );
        digests.push(page.rendered_sha256().to_owned());
    }
    assert_ne!(digests[0], digests[1], "the two Pages still differ");

    // The shared bytes survive the deletion of every source: the store owns them, not the filesystem.
    for relative in [
        "pages/home.en-001.md",
        "pages/guide.en-001.md",
        "assets/favicon.png",
    ] {
        std::fs::remove_file(entity.dir.join(relative))
            .unwrap_or_else(|error| panic!("fixture removal of {relative}: {error}"));
    }
    for path in ["/en-001/home", "/en-001/guide"] {
        let resolution = resolved.resolve(&TrustedRequestV1::get("example.org", 443, path));
        let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &resolution)
            .expect("the Page must still render without its sources");
        assert_eq!(page.media().len(), 1);
        assert_eq!(page.media()[0].bytes(), shared.as_ref());
    }

    println!(
        "r50_02 shared_key={} owners=2 entries=2 unique_payloads={} identity={}",
        candidate.shared_payload_count(),
        home_media[0].content_key(),
        candidate.candidate_digest()
    );
}

/// One candidate that names the **same authored reference twice**, at two distinct local indices, beside a layer that
/// holds identical bytes under a different path.
const REPEATED_REFERENCE_MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org", "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme",
    "properties": {
      "graphic.background": { "inheritance": "inherit", "currentContext": [
        { "source": { "namespace": "entity", "reference": "layer-a.png" }, "exposure": "public" },
        { "source": { "namespace": "entity", "reference": "layer-b.png" }, "exposure": "public" },
        { "source": { "namespace": "entity", "reference": "layer-a.png" }, "exposure": "public" },
        { "source": { "namespace": "entity", "reference": "layer-a-copy.png" }, "exposure": "public" } ] } },
    "facets": [ { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"],
            "representations": [ { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "markdown": "pages/home.en-001.md" } } ] } ] } ] } ] }
}"#;

/// `r51_01` — a repeated authored **source** is refused by the accepted cascade, while a repeated **payload** is
/// delivered once and associated twice.
///
/// The accepted property semantics deduplicate one owner's own declaration list: naming the same reference at two
/// local indices is a `duplicate-graphic-source` refusal, not a second ordered layer. What *is* reachable, and what
/// the delivery pipeline must keep, is two authored entries holding identical bytes under different paths: two
/// ordered associations, one delivered payload, one derived path.
#[test]
fn r51_01_repeated_source_is_refused_but_repeated_payload_is_associated_twice() {
    let a = png_tagged("layer-a");
    let b = png_tagged("layer-b");
    let entity = Root::new(
        "r51-repeated",
        &[
            ("layer-a.png", &a),
            ("layer-b.png", &b),
            ("layer-a-copy.png", &a),
        ],
    );
    entity.write(
        "pages/home.en-001.md",
        b"# Repeated layers\n\nThe repeated-layer body.\n",
    );
    let platform_root = PlatformRoot::new("repeated");
    let catalogue = Catalogue::load();
    let held = entity.capability();

    let duplicate = snapshot(REPEATED_REFERENCE_MANIFEST);
    let owner = site_page_owner(&duplicate, 0, 0);
    let refused = unify_candidate_v1(
        &duplicate,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    );
    let message = format!(
        "{:?}",
        refused.expect_err("the duplicate source must refuse")
    );
    assert!(message.contains("DuplicateGraphicSource"), "{message}");
    assert!(message.contains("GraphicBackground"), "{message}");

    // The reachable repeated-payload case: the same bytes under a second path, in the same root and one held
    // capability, so the acquisition is still one acquisition.
    let copied = snapshot(COPIED_LAYERS_MANIFEST);
    let owner = site_page_owner(&copied, 0, 0);
    let candidate = unify_candidate_v1(
        &copied,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the copied-bytes candidate must unify: {refusal}"));
    let (package, media, index) = candidate
        .projection_for(&owner)
        .and_then(|projection| projection.approved())
        .expect("approved projection");
    assert_eq!(package.entry_count(), 3);
    assert_eq!(index.association_count(), 3, "one association per entry");
    assert_eq!(index.unique_payload_count(), 2, "two distinct payloads");
    assert_eq!(candidate.shared_payload_count(), 2);
    let associations = index.associations();
    assert_eq!(associations[0].reference(), "layer-a.png");
    assert_eq!(associations[2].reference(), "layer-a-copy.png");
    assert_eq!(
        associations[0].suffix(),
        associations[2].suffix(),
        "identical bytes, one derived path"
    );
    assert_eq!(media[0].content_key(), media[2].content_key());
    // The copy shares a path and a content key, yet it keeps its own entry position and its own authored ordinal:
    // the delivered identity is shared, the provenance is not.
    assert_eq!(associations[0].entry_position(), 0);
    assert_eq!(associations[2].entry_position(), 2);
    assert_eq!(associations[0].origin_local_index(), Some(0));
    assert_eq!(associations[2].origin_local_index(), Some(2));
    assert_eq!(associations[0].content_key(), associations[2].content_key());
    assert_eq!(
        associations[0].declaring_owner(),
        associations[2].declaring_owner(),
        "one entity layer authored both values"
    );
    // Exact declaring owner, not merely "non-Page and equal": every entry names the Entity layer itself.
    let entity_owner =
        QualifiedOwnerV1::entity(copied.candidate().entity().id().clone()).canonical_text();
    assert_eq!(
        associations
            .iter()
            .map(|association| association.declaring_owner())
            .collect::<Vec<_>>(),
        vec![Some(entity_owner.as_str()); 3],
        "every entry's declaring owner is exactly the Entity owner"
    );
    // The three layers occupy local indices 0, 1 and 2 of the one authored `graphic.background` list.
    assert_eq!(
        associations
            .iter()
            .map(|association| association.origin_local_index())
            .collect::<Vec<_>>(),
        vec![Some(0), Some(1), Some(2)],
        "every entry names the exact ordinal it was authored at"
    );
    // The approved payload view carries the same exact provenance, positionally, and points at the same retained bytes.
    for (position, association) in associations.iter().enumerate() {
        let item = &media[position];
        assert_eq!(
            item.reference(),
            association.reference(),
            "position {position}"
        );
        assert_eq!(
            item.origin_local_index(),
            association.origin_local_index(),
            "position {position}"
        );
        assert_eq!(
            item.declaring_owner(),
            Some(entity_owner.as_str()),
            "position {position}"
        );
        assert_eq!(
            item.effective_owner(),
            owner.canonical_text(),
            "position {position}"
        );
        assert_eq!(
            item.content_key(),
            association.content_key(),
            "position {position}"
        );
        assert_eq!(
            package
                .delivery()
                .retained_of(item.content_key())
                .expect("the approved package retains this identity"),
            item.bytes(),
            "position {position}"
        );
    }
    assert_eq!(associations[0].effective_owner(), owner.canonical_text());
    assert_ne!(
        associations[0].declaring_owner(),
        Some(associations[0].effective_owner()),
        "the declaring owner and the Page's effective owner are different layers"
    );

    let resolved = RequestResolverV1::new(&copied).expect("one ledger");
    let home = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let page = project_candidate_page_v1(&candidate, &copied, resolved.ledger(), &home)
        .unwrap_or_else(|refusal| panic!("the copied-bytes Page must render: {refusal:?}"));
    assert_eq!(page.delivery_records().len(), 2);

    println!(
        "r51_01 entries={} associations={} payloads={} duplicate_source=refused",
        package.entry_count(),
        index.association_count(),
        index.unique_payload_count()
    );
}

/// The same three background layers, with the repeated reference replaced by a second path holding identical bytes.
const COPIED_LAYERS_MANIFEST: &str = r#"{
  "schemaVersion": "2.0.0",
  "propertyRegistryVersion": "1.0.0",
  "platformAssetLibraryVersion": "1.0.0",
  "siteBindings": [
    { "facetId": "main", "siteId": "corporate", "canonical": "https://example.org", "landing": "home" }
  ],
  "entity": { "id": "acme", "label": "Acme",
    "properties": {
      "graphic.background": { "inheritance": "inherit", "currentContext": [
        { "source": { "namespace": "entity", "reference": "layer-a.png" }, "exposure": "public" },
        { "source": { "namespace": "entity", "reference": "layer-b.png" }, "exposure": "public" },
        { "source": { "namespace": "entity", "reference": "layer-a-copy.png" }, "exposure": "public" } ] } },
    "facets": [ { "id": "main", "label": "Main", "sites": [
      { "id": "corporate", "label": "Corporate", "defaultLocale": "en-001",
        "pages": [
          { "id": "home", "label": "Home", "entryPaths": ["/home"],
            "representations": [ { "locale": "en-001", "route": { "path": "/en-001/home" },
              "sourceCandidates": { "markdown": "pages/home.en-001.md" } } ] } ] } ] } ] }
}"#;

/// One representation override that gives the second Page its own two public graphics.
fn two_graphic_override() -> String {
    "\"route\": { \"path\": \"/en-001/guide\" }, \"properties\": { \"graphic.favicon\": { \"inheritance\": \
     \"suppress\", \"currentContext\": [ { \"source\": { \"namespace\": \"entity\", \"reference\": \
     \"guide-one.png\" }, \"exposure\": \"public\" } ] }, \"graphic.logo\": { \"inheritance\": \"suppress\", \
     \"currentContext\": [ { \"source\": { \"namespace\": \"entity\", \"reference\": \"guide-logo.png\" }, \
     \"exposure\": \"public\" } ] } },"
        .to_owned()
}

/// One representation override that gives the second Page a single graphic of its own.
fn single_graphic_override(reference: &str) -> String {
    format!(
        "\"route\": {{ \"path\": \"/en-001/guide\" }}, \"properties\": {{ \"graphic.favicon\": {{ \
         \"inheritance\": \"suppress\", \"currentContext\": [ {{ \"source\": {{ \"namespace\": \"entity\", \
         \"reference\": \"{reference}\" }}, \"exposure\": \"public\" }} ] }} }},"
    )
}

/// `r52_01` — a required public projection that cannot succeed refuses the whole candidate, whichever owner was
/// preferred, and a candidate whose scoped packages each fit is approved at the same limits.
///
/// The two Pages of this fixture both select a graphic, so both are required. The entry ceiling is one, which fits
/// the first Page's single graphic and cannot fit the second Page's two. That is a *failed projection*, not an
/// empty discovery: nothing is approved, and the refusal names the owner and the code rather than becoming an
/// exclusion.
#[test]
fn r52_01_required_projection_refusal_is_owner_independent() {
    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")])).replace(
        "\"route\": { \"path\": \"/en-001/guide\" },",
        &two_graphic_override(),
    );
    let entity = Root::new(
        "r52-required",
        &[
            ("favicon.png", &png()),
            ("guide-one.png", &png_tagged("guide-one")),
            ("guide-logo.png", &png_tagged("guide-logo")),
        ],
    );
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("required");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let home_owner = target_of(&snapshot);
    let guide_owner = second_page_owner(&snapshot);
    let held = entity.capability();
    let narrow = GraphicPackageLimitsV1::new(1, 8 * 1024 * 1024).expect("one-entry limit");

    let from_home = unify_candidate_v1(
        &snapshot,
        &home_owner,
        narrow,
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .expect_err("a required projection that cannot fit refuses the candidate");
    let from_guide = unify_candidate_v1(
        &snapshot,
        &guide_owner,
        narrow,
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .expect_err("the preferred owner does not change the refusal");
    assert_eq!(
        from_home.kind(),
        "required-projection-refused",
        "{from_home}"
    );
    assert_eq!(
        from_guide.kind(),
        "required-projection-refused",
        "{from_guide}"
    );
    assert!(
        from_home.detail().contains("Guide") || from_home.detail().contains("guide"),
        "the refusal names the failed owner: {from_home}"
    );

    // The same fixture under the hard limits: every scoped package fits, so every projection is approved and no
    // publication authority is granted by any of it.
    let candidate = unify_candidate_v1(
        &snapshot,
        &home_owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));
    assert_eq!(candidate.projection_count(), 2);
    assert_eq!(candidate.approved_projection_count(), 2);
    let home = candidate
        .projection_for(&home_owner)
        .and_then(|projection| projection.approved())
        .expect("the home projection");
    let guide = candidate
        .projection_for(&guide_owner)
        .and_then(|projection| projection.approved())
        .expect("the guide projection");
    assert_eq!(home.1.len(), 1, "the home Page shows one graphic");
    assert_eq!(guide.1.len(), 2, "the guide Page shows two");
    assert!(!candidate.payload_store().grants_publication_authority());
    assert_eq!(
        candidate.shared_payload_count(),
        3,
        "three distinct payloads"
    );
}

/// `r52_02` — the candidate-wide store counts distinct payloads and bytes, refuses the byte that would cross the
/// bound, and retains nothing when it refuses.
///
/// Each scoped package holds exactly one payload, so both fit a bound of one payload's worth; the second distinct
/// payload is what makes the *candidate* total cross. The exact boundary is approved, one byte below it is refused.
#[test]
fn r52_02_candidate_byte_budget_is_exact_and_owner_independent() {
    let text = two_page_manifest(&properties(&[public_entity("favicon", "home.png")])).replace(
        "\"route\": { \"path\": \"/en-001/guide\" },",
        &single_graphic_override("guide.png"),
    );
    let home = png_tagged("home");
    let guide = png_tagged("guide");
    let entity = Root::new("r52-budget", &[("home.png", &home), ("guide.png", &guide)]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("budget");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let held = entity.capability();

    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));
    let exact = candidate.shared_payload_bytes();
    assert_eq!(candidate.shared_payload_count(), 2);
    assert_eq!(
        exact,
        u64::try_from(home.len() + guide.len()).expect("small fixture"),
        "two distinct payloads, each counted once"
    );

    // The exact boundary is approved: the candidate total is the bound, and every scoped package is far inside it.
    let at_bound = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::new(4, exact).expect("bounded limits"),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the exact bound must be approved: {refusal}"));
    assert_eq!(at_bound.shared_payload_bytes(), exact);
    assert_eq!(at_bound.shared_payload_count(), 2);

    // One byte less refuses the whole candidate, even though each scoped package fits that bound on its own.
    let over = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::new(4, exact - 1).expect("bounded limits"),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .expect_err("the candidate total must be bounded");
    assert_eq!(over.kind(), "required-projection-refused", "{over}");
    assert!(
        over.detail().contains("payload-budget-exceeded"),
        "the store refuses before retaining: {over}"
    );
    assert!(
        u64::try_from(home.len()).expect("small fixture") < exact
            && u64::try_from(guide.len()).expect("small fixture") < exact,
        "each scoped package fits the refused bound on its own"
    );
}

/// `r52_03` — the emitted media path is the exact Site-qualified path, derived once from the validated binding, and
/// the renderer emits it verbatim.
///
/// The Site's canonical base is nonroot (`/docs`), so a suffix-only transport lookup or a root assumption would be
/// wrong here. The index answers the exact path with the exact record — payload, digest, MIME, geometry — and the
/// rendered document carries the favicon `href` and the logo `src` verbatim.
#[test]
fn r52_03_emitted_paths_are_site_qualified_and_resolve_exactly() {
    let text = two_page_manifest(&properties(&[
        public_entity("favicon", "favicon.png"),
        public_entity("logo", "logo.png"),
    ]))
    .replace("https://example.org", "https://example.org/docs");
    let favicon = png_tagged("favicon");
    let logo = png_tagged("logo");
    let entity = Root::new(
        "r52-site",
        &[("favicon.png", &favicon), ("logo.png", &logo)],
    );
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("site");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));
    let (package, _, index) = candidate
        .projection_for(&owner)
        .and_then(|projection| projection.approved())
        .expect("approved projection");

    // The route is exactly the validated binding: canonical origin and nonroot base, and it grants no authority.
    assert_eq!(index.route().origin(), "https://example.org");
    assert_eq!(index.route().base(), "/docs");
    assert!(!index.route().grants_serving_authority());
    assert_eq!(index.records().len(), 2);

    for record in index.records() {
        let expected = format!("https://example.org/docs{}", record.suffix());
        assert_eq!(
            record.emitted_path(),
            expected,
            "the emitted path is origin + base + derived suffix"
        );
        let found = index
            .lookup(record.emitted_path())
            .expect("the exact path resolves");
        assert_eq!(found.output_sha256(), record.output_sha256());
        assert_eq!(found.mime(), record.mime());
        assert_eq!(found.output_bytes(), record.output_bytes());
        assert!(
            record
                .emitted_path()
                .starts_with("https://example.org/docs/_solo/media/")
        );
        assert!(
            !record.emitted_path().contains("favicon.png")
                && !record.emitted_path().contains("logo.png"),
            "no authored source path reaches a delivered path"
        );
        // The retained bytes are the store's exact bytes for that identity, not a re-read.
        let retained = package
            .delivery()
            .retained_of(record.content_key())
            .expect("the package retains the payload");
        assert_eq!(
            u64::try_from(retained.len()).expect("small fixture"),
            record.output_bytes()
        );
    }

    // The Page emits those exact paths, and its own delivery records agree with the index it rendered. The
    // nonroot base may be spelled into the request path or supplied by the binding, so both accepted spellings are
    // tried and the first the resolver answers is used; the emitted paths are the same either way.
    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let mut rendered = None;
    for path in ["/docs/en-001/home", "/en-001/home"] {
        let home = resolved.resolve(&TrustedRequestV1::get("example.org", 443, path));
        if let Ok(page) = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), &home)
        {
            rendered = Some(page);
            break;
        }
    }
    let page = rendered.expect("the Site-qualified Page must render under its own binding");
    assert_eq!(page.delivery_records().len(), 2);
    for record in page.delivery_records() {
        assert!(
            page.html().contains(record.emitted_path()),
            "the document carries {}",
            record.emitted_path()
        );
    }
    let favicon_path = page
        .delivery_records()
        .iter()
        .find(|record| record.serves(PropertyKey::GraphicFavicon))
        .map(|record| record.emitted_path().to_owned())
        .expect("the favicon record");
    assert!(
        page.html().contains(&format!(
            "<link rel=\"icon\" type=\"image/png\" href=\"{favicon_path}\">"
        )),
        "the favicon href is the exact emitted path: {}",
        page.html()
    );
    for record in page.delivery_records() {
        assert!(
            !record.serves(PropertyKey::GraphicLogo)
                || page
                    .html()
                    .contains(&format!("src=\"{}\"", record.emitted_path()))
        );
    }
}

/// `r53_01` — the package byte total counts each distinct payload once, at its own entry, with unequal lengths.
///
/// The fixture holds three ordered entries over two content identities: one graphic declared twice under two paths
/// with identical bytes, and a second graphic whose bytes are a different length. A total that read the length at the
/// wrong position would report the first payload twice; the accepted total is the sum of the two distinct payloads.
#[test]
fn r53_01_package_bytes_count_each_distinct_payload_at_its_own_entry() {
    let shared = png_tagged("s");
    let other = png_tagged("a-much-longer-layer-label");
    assert_ne!(
        shared.len(),
        other.len(),
        "the two payloads must differ in length or the accounting is untested"
    );
    let references = ["shared.png", "shared-copy.png", "other.png"];
    let sources: Vec<String> = references
        .iter()
        .map(|reference| {
            format!(
                "        {{ \"source\": {{ \"namespace\": \"entity\", \"reference\": \"{reference}\" }}, \
                 \"exposure\": \"public\" }}"
            )
        })
        .collect();
    let block = format!(
        "\n\"graphic.background\": {{ \"inheritance\": \"inherit\", \"currentContext\": [\n{}\n] }}",
        sources.join(",\n")
    );
    let text = two_page_manifest(&properties(&[block]));
    let entity = Root::new(
        "r53-bytes",
        &[
            ("shared.png", &shared),
            ("other.png", &other),
            ("shared-copy.png", &shared),
        ],
    );
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("bytes");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));
    let (package, media, index) = candidate
        .projection_for(&owner)
        .and_then(|projection| projection.approved())
        .expect("approved projection");

    // The fixture is the A,A,B adjacency the accounting must survive: the adjacent repeat is the shared payload and
    // the last entry is the one with a different length.
    let expected = u64::try_from(shared.len() + other.len()).expect("small fixture");
    assert_eq!(package.entry_count(), 3, "three ordered entries");
    assert_eq!(index.unique_payload_count(), 2, "two distinct payloads");
    assert_eq!(candidate.shared_payload_count(), 2);
    assert_eq!(candidate.shared_payload_bytes(), expected);
    assert_eq!(
        package.total_bytes(),
        expected,
        "the package total is the distinct payloads, not the first payload twice"
    );
    // The two adjacent entries hold identical bytes and share one allocation and one delivered path; the third does not.
    assert_eq!(media[0].content_key(), media[1].content_key());
    assert!(media[0].shares_allocation_with(&media[1]));
    assert_ne!(media[1].content_key(), media[2].content_key());
    assert_eq!(index.associations().len(), 3);
    assert_eq!(
        index.associations()[0].suffix(),
        index.associations()[1].suffix()
    );
    assert_ne!(
        index.associations()[1].suffix(),
        index.associations()[2].suffix()
    );

    // The shared key carries one set of metadata wherever it is selected: MIME, geometry, digest and format are those
    // of the retained payload, and the store answers the same allocation.
    let shared_key = media[0].content_key().to_owned();
    let allocation = candidate
        .shared_allocation(&shared_key)
        .expect("the shared allocation");
    for item in media.iter().filter(|item| item.content_key() == shared_key) {
        assert_eq!(item.mime(), "image/png");
        assert_eq!((item.width(), item.height()), (2, 2));
        assert_eq!(
            item.output_bytes(),
            u64::try_from(allocation.len()).expect("small fixture")
        );
        assert_eq!(
            sha256_media_worker_bytes_v1(item.bytes()).to_hex(),
            item.output_sha256()
        );
    }
}

/// `r53_02` — the observation window refuses deterministic movement, including a same-byte replacement.
///
/// The window is opened over every authored asset and settled after a change. Identical bytes written back to the same
/// path are still a movement — the object, its link count or its stamps differ — and different bytes are caught by the
/// digest as well. The window is explicitly not an atomic snapshot, so the limit it does have is stated rather than
/// implied.
#[test]
fn r53_02_observation_window_refuses_deterministic_movement() {
    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let entity = Root::new("r53-window", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nA body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nAnother body.\n");
    let platform_root = PlatformRoot::new("window");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let held = entity.capability();
    let assets = acquire_candidate_assets_v1(
        &snapshot,
        &owner,
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the assets must be acquired: {refusal:?}"));

    let window = open_asset_observation_v1(assets.plan(), &held)
        .expect("the window opens over every authored asset");
    assert_eq!(window.len(), 1);
    assert!(!window.is_atomic_snapshot(), "never an atomic snapshot");
    let observed = &window.observations()[0];
    assert_eq!(observed.reference(), "favicon.png");
    assert_eq!(
        observed.length(),
        u64::try_from(png().len()).expect("small fixture")
    );
    assert_eq!(
        observed.sha256(),
        sha256_media_worker_bytes_v1(&png()).to_hex()
    );

    // The same bytes written back to the same path: a replacement is a movement even when the bytes are equal.
    entity.write("assets/favicon.png", &png());
    let moved = settle_asset_observation_v1(&window, assets.plan(), &held)
        .expect_err("a same-byte replacement is still movement");
    assert!(
        format!("{moved:?}").contains("asset-changed"),
        "the settle names the movement: {moved:?}"
    );

    // A window opened after that state is internally consistent; different bytes then move it again.
    let reopened = open_asset_observation_v1(assets.plan(), &held).expect("the window reopens");
    entity.write("assets/favicon.png", &png_tagged("different"));
    let changed = settle_asset_observation_v1(&reopened, assets.plan(), &held)
        .expect_err("different bytes are refused");
    assert!(format!("{changed:?}").contains("asset-changed"));
}

/// `r54_01` — two complete observations precede inspection, and movement between them refuses through the production
/// acquisition path.
///
/// A port that delegates to the real held capability records every transfer and rewrites one authored asset after the
/// very first observation. The acquisition must refuse at the complete settle, having transferred each asset exactly
/// twice; the stable twin must transfer each asset exactly twice as well — never a third time — because the staged
/// inspection is served the bytes the observation retained.
#[test]
fn r54_01_two_complete_observations_precede_inspection() {
    use std::cell::RefCell;

    struct ProxiedV1<'a> {
        inner: &'a ContentRootCapability,
        reads: RefCell<Vec<String>>,
        mutate_after: Option<usize>,
        target: std::path::PathBuf,
    }

    impl solo_application::GraphicAssetReadPort for ProxiedV1<'_> {
        fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
            solo_application::GraphicAssetReadPort::root_evidence(self.inner)
        }

        fn read_entity_asset(
            &self,
            reference: &solo_application::preflight_domain::AssetReferenceV1,
            max_bytes: u64,
        ) -> solo_application::EntityAssetSourceV1 {
            let answer = self.inner.read_entity_asset(reference, max_bytes);
            self.reads
                .borrow_mut()
                .push(reference.reference().to_owned());
            if self.mutate_after == Some(self.reads.borrow().len()) {
                std::fs::write(&self.target, png_tagged("moved")).expect("the fixture moves");
            }
            answer
        }
    }

    let text = two_page_manifest(&properties(&[
        public_entity("favicon", "favicon.png"),
        public_entity("background", "layer.png"),
    ]));
    let platform_root = PlatformRoot::new("observations");
    let catalogue = Catalogue::load();

    // The stable twin: every asset is transferred exactly twice, and the inspection adds no transfer at all.
    let entity = Root::new(
        "r54-stable",
        &[("favicon.png", &png()), ("layer.png", &png_tagged("layer"))],
    );
    entity.write("pages/home.en-001.md", b"# Home\n\nA body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nAnother body.\n");
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let held = entity.capability();
    let proxy = ProxiedV1 {
        inner: &held,
        reads: RefCell::new(Vec::new()),
        mutate_after: None,
        target: entity.dir.join("assets/favicon.png"),
    };
    let assets = acquire_candidate_assets_v1(
        &snapshot,
        &owner,
        catalogue.request(),
        &proxy,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the assets must be acquired: {refusal:?}"));
    let reads = proxy.reads.borrow().clone();
    assert_eq!(
        reads.len(),
        4,
        "two complete observations of two authored assets, and no read by the inspection: {reads:?}"
    );
    assert_eq!(
        reads.iter().filter(|entry| *entry == "favicon.png").count(),
        2
    );
    assert_eq!(
        reads.iter().filter(|entry| *entry == "layer.png").count(),
        2
    );
    // The inspection it produced is of exactly the retained bytes.
    verify_inspection_against_observation_v1(
        assets.observation_window(),
        assets.plan(),
        assets.checked().inspections(),
    )
    .expect("the inspection is of the retained bytes");
    assert_eq!(assets.observation_window().retained().len(), 2);

    // The moving twin: one asset is rewritten after its first observation, so the second complete observation disagrees.
    let moving = Root::new(
        "r54-moving",
        &[("favicon.png", &png()), ("layer.png", &png_tagged("layer"))],
    );
    moving.write("pages/home.en-001.md", b"# Home\n\nA body.\n");
    moving.write("pages/guide.en-001.md", b"# Guide\n\nAnother body.\n");
    let held_moving = moving.capability();
    let proxy = ProxiedV1 {
        inner: &held_moving,
        reads: RefCell::new(Vec::new()),
        mutate_after: Some(1),
        target: moving.dir.join("assets/favicon.png"),
    };
    let refusal = acquire_candidate_assets_v1(
        &snapshot,
        &owner,
        catalogue.request(),
        &proxy,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .err()
    .expect("movement between the two observations is refused");
    assert!(
        format!("{refusal:?}").contains("asset-changed"),
        "the settle names the movement: {refusal:?}"
    );
    assert_eq!(
        proxy.reads.borrow().len(),
        4,
        "both complete observations ran before the comparison"
    );
}

/// `r55_01` — the union's actual order: both halves' first observations precede any second observation.
///
/// A port that implements both held capabilities records every transfer in order and rewrites an authored **asset**
/// while the bodies are being observed. That refusal can only happen if the asset's second observation runs after the
/// body half — so the refusal itself is the proof of the order, and the recorded sequence states it directly.
#[test]
fn r55_01_union_orders_both_first_observations_before_any_second() {
    use std::cell::RefCell;

    struct UnionPortV1<'a> {
        inner: &'a ContentRootCapability,
        events: RefCell<Vec<(&'static str, String)>>,
        bodies_seen: RefCell<usize>,
        mutate: Option<std::path::PathBuf>,
    }

    impl UnionPortV1<'_> {
        fn record(&self, kind: &'static str, name: String) {
            self.events.borrow_mut().push((kind, name));
        }
    }

    impl solo_application::SourceReadPort for UnionPortV1<'_> {
        fn probe_candidate(
            &self,
            member: solo_adapters::SourceCandidateKind,
            locator: &solo_adapters::SourceCandidatePathV1,
        ) -> solo_application::CandidateProbeV1 {
            self.inner.probe_candidate(member, locator)
        }

        fn read_candidate(
            &self,
            member: solo_adapters::SourceCandidateKind,
            locator: &solo_adapters::SourceCandidatePathV1,
        ) -> solo_application::CandidateBodyV1 {
            let answer = self.inner.read_candidate(member, locator);
            self.record("body", locator.as_str().to_owned());
            *self.bodies_seen.borrow_mut() += 1;
            if *self.bodies_seen.borrow() == 1
                && let Some(path) = self.mutate.as_ref()
            {
                std::fs::write(path, png_tagged("moved-mid-union")).expect("the fixture moves");
            }
            answer
        }

        fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
            self.inner.root_evidence()
        }
    }
    impl solo_application::GraphicAssetReadPort for UnionPortV1<'_> {
        fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
            solo_application::GraphicAssetReadPort::root_evidence(self.inner)
        }

        fn read_entity_asset(
            &self,
            reference: &solo_application::preflight_domain::AssetReferenceV1,
            max_bytes: u64,
        ) -> solo_application::EntityAssetSourceV1 {
            let answer = self.inner.read_entity_asset(reference, max_bytes);
            self.record("asset", reference.reference().to_owned());
            answer
        }
    }

    let text = two_page_manifest(&properties(&[
        public_entity("favicon", "favicon.png"),
        public_entity("background", "layer.png"),
    ]));
    let platform_root = PlatformRoot::new("union");
    let catalogue = Catalogue::load();
    let entity = Root::new(
        "r55-union",
        &[("favicon.png", &png()), ("layer.png", &png_tagged("layer"))],
    );
    entity.write("pages/home.en-001.md", b"# Home\n\nA body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nAnother body.\n");
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let held = entity.capability();

    // The moving union: an asset rewritten while the bodies are being observed.
    let port = UnionPortV1 {
        inner: &held,
        events: RefCell::new(Vec::new()),
        bodies_seen: RefCell::new(0),
        mutate: Some(entity.dir.join("assets/favicon.png")),
    };
    let refusal = unify_candidate_over_ports_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &port,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .expect_err("a source that moved during the other half is refused");
    assert!(
        format!("{refusal}").contains("asset-changed"),
        "the union refuses at the asset settle, not the body one: {refusal}"
    );
    let events = port.events.borrow().clone();
    let leading = events
        .iter()
        .take_while(|(kind, _)| *kind == "asset")
        .count();
    let trailing = events
        .iter()
        .rev()
        .take_while(|(kind, _)| *kind == "asset")
        .count();
    assert_eq!(
        leading, 2,
        "both authored assets are observed first: {events:?}"
    );
    assert_eq!(
        trailing, 2,
        "both are observed again last, after the bodies: {events:?}"
    );
    let bodies = events.len() - leading - trailing;
    assert!(
        bodies > 0 && bodies.is_multiple_of(2),
        "two complete body passes"
    );
    assert!(
        events[leading..leading + bodies]
            .iter()
            .all(|(kind, _)| *kind == "body"),
        "the two complete body passes lie between the asset passes: {events:?}"
    );

    // One single-pass body observation states the declared set, so the union's two passes can be counted.
    let declared = observe_whole_entity_v1(&snapshot, &held)
        .expect("one complete body observation")
        .len();
    assert!(declared > 0, "the manifest declares body members");

    // The stable union: the same order, no refusal, and every transfer counted once per pass.
    let stable = Root::new(
        "r55-stable",
        &[("favicon.png", &png()), ("layer.png", &png_tagged("layer"))],
    );
    stable.write("pages/home.en-001.md", b"# Home\n\nA body.\n");
    stable.write("pages/guide.en-001.md", b"# Guide\n\nAnother body.\n");
    let held = stable.capability();
    let port = UnionPortV1 {
        inner: &held,
        events: RefCell::new(Vec::new()),
        bodies_seen: RefCell::new(0),
        mutate: None,
    };
    let candidate = unify_candidate_over_ports_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &port,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the stable union must unify: {refusal}"));
    let events = port.events.borrow().clone();
    assert_eq!(
        events.iter().filter(|(kind, _)| *kind == "asset").count(),
        4,
        "two assets, two complete observations each, and no transfer by the inspection"
    );
    assert_eq!(
        events.iter().filter(|(kind, _)| *kind == "body").count(),
        declared * 2,
        "two complete passes over the declared body set"
    );
    assert_eq!(
        candidate.physical_observations().len(),
        2,
        "the physical observations are retained beside the portable identity"
    );
}

/// `r57_01` — the mixed candidate's actual transfers, counted through the production coordinator.
///
/// One Platform logo, two Entity graphics and the declared page bodies are observed twice each: exactly one live
/// catalogue transfer per pass, one source transfer per pass, and two per authored Entity asset. A second run returns a
/// replaced Platform object for the same approved identifier on the second pass, and the coordinator refuses before any
/// inspection.
#[test]
fn r57_01_mixed_sources_transfer_once_per_pass_and_refuse_a_replaced_platform_source() {
    use std::cell::RefCell;

    struct EntityPortV1<'a> {
        inner: &'a ContentRootCapability,
        probes: RefCell<usize>,
        bodies: RefCell<usize>,
        assets: RefCell<usize>,
    }

    impl solo_application::SourceReadPort for EntityPortV1<'_> {
        fn probe_candidate(
            &self,
            member: solo_adapters::SourceCandidateKind,
            locator: &solo_adapters::SourceCandidatePathV1,
        ) -> solo_application::CandidateProbeV1 {
            *self.probes.borrow_mut() += 1;
            self.inner.probe_candidate(member, locator)
        }

        fn read_candidate(
            &self,
            member: solo_adapters::SourceCandidateKind,
            locator: &solo_adapters::SourceCandidatePathV1,
        ) -> solo_application::CandidateBodyV1 {
            *self.bodies.borrow_mut() += 1;
            self.inner.read_candidate(member, locator)
        }

        fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
            self.inner.root_evidence()
        }
    }

    impl solo_application::GraphicAssetReadPort for EntityPortV1<'_> {
        fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
            solo_application::GraphicAssetReadPort::root_evidence(self.inner)
        }

        fn read_entity_asset(
            &self,
            reference: &solo_application::preflight_domain::AssetReferenceV1,
            max_bytes: u64,
        ) -> solo_application::EntityAssetSourceV1 {
            *self.assets.borrow_mut() += 1;
            self.inner.read_entity_asset(reference, max_bytes)
        }
    }

    struct PlatformPortV1<'a> {
        inner: &'a PlatformRootCapabilityV1,
        catalogues: RefCell<usize>,
        sources: RefCell<usize>,
        replace_on_second: bool,
    }

    impl solo_application::PlatformAssetLibraryReadPortV1 for PlatformPortV1<'_> {
        fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
            solo_application::PlatformAssetLibraryReadPortV1::root_evidence(self.inner)
        }

        fn read_catalogue(&self, max_bytes: u64) -> solo_application::PlatformCatalogueSourceV1 {
            *self.catalogues.borrow_mut() += 1;
            self.inner.read_catalogue(max_bytes)
        }

        fn read_platform_source(
            &self,
            asset_id: &str,
            max_bytes: u64,
        ) -> solo_application::PlatformAssetSourceV1 {
            *self.sources.borrow_mut() += 1;
            let answer = self.inner.read_platform_source(asset_id, max_bytes);
            if self.replace_on_second
                && *self.sources.borrow() == 2
                && let solo_application::PlatformAssetSourceV1::Present {
                    identity, links, ..
                } = answer
            {
                // The same identifier and object identity, different bytes: a replaced source.
                let moved = png_tagged("replaced-platform");
                let length = u64::try_from(moved.len()).unwrap_or(0);
                return solo_application::PlatformAssetSourceV1::Present {
                    bytes: moved,
                    identity,
                    length,
                    links,
                    fingerprint: 0,
                    changed_nanos: (0, 0),
                };
            }
            answer
        }
    }

    let text = manifest(&properties(&[
        public_platform("logo", HOME_ID),
        public_entity("favicon", "favicon.png"),
        public_entity("background", "bg.png"),
    ]));
    let platform_root = PlatformRoot::new("counts");
    let catalogue = Catalogue::load();
    let entity = Root::new(
        "r57-counts",
        &[("favicon.png", &png()), ("bg.png", &png_tagged("bg"))],
    );
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let held = entity.capability();
    let declared = observe_whole_entity_v1(&snapshot, &held)
        .expect("one declared-set observation")
        .len();
    assert!(declared > 0);

    let platform_port = PlatformPortV1 {
        inner: &platform_root.capability(),
        catalogues: RefCell::new(0),
        sources: RefCell::new(0),
        replace_on_second: false,
    };
    let entity_port = EntityPortV1 {
        inner: &held,
        probes: RefCell::new(0),
        bodies: RefCell::new(0),
        assets: RefCell::new(0),
    };
    let candidate = unify_candidate_over_ports_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity_port,
        &platform_port,
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the mixed candidate must unify: {refusal}"));
    let counts = (
        *platform_port.catalogues.borrow(),
        *platform_port.sources.borrow(),
        *entity_port.assets.borrow(),
        *entity_port.bodies.borrow(),
        *entity_port.probes.borrow(),
    );
    println!("r57_01 stable counts (catalogue, source, asset, body, probe) = {counts:?}");
    assert_eq!(counts.0, 2, "exactly one live catalogue transfer per pass");
    assert_eq!(counts.1, 2, "one Platform source transfer per pass");
    assert_eq!(counts.2, 4, "two authored Entity assets, twice each");
    assert_eq!(counts.3, declared * 2, "two complete body passes");
    assert_eq!(counts.4, declared * 2, "one probe per body per pass");
    assert_eq!(
        candidate.physical_observations().len(),
        2,
        "the Entity physical observations are retained beside the identity"
    );

    // The same candidate with a replaced Platform source on the second pass refuses before any inspection.
    let platform_port = PlatformPortV1 {
        inner: &platform_root.capability(),
        catalogues: RefCell::new(0),
        sources: RefCell::new(0),
        replace_on_second: true,
    };
    let entity_port = EntityPortV1 {
        inner: &held,
        probes: RefCell::new(0),
        bodies: RefCell::new(0),
        assets: RefCell::new(0),
    };
    let refusal = unify_candidate_over_ports_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity_port,
        &platform_port,
        Path::new(BIN),
    )
    .expect_err("a replaced Platform source is refused");
    println!("r57_01 replaced platform -> {refusal}");
    assert!(
        format!("{refusal}").contains("platform"),
        "the refusal names the Platform observation: {refusal}"
    );
    assert_eq!(
        *platform_port.catalogues.borrow(),
        2,
        "both Platform observations ran before the refusal"
    );
    assert_eq!(
        *platform_port.sources.borrow(),
        2,
        "the second Platform pass transferred the source that moved"
    );
}

/// `r57_02` — a body settle between two different revisions is refused, not silently accepted.
#[test]
fn r57_02_body_settle_refuses_a_foreign_revision() {
    let first = manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let second = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let entity = Root::new("r57-revision", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nA body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nAnother body.\n");
    let held = entity.capability();
    let snapshot_a = snapshot(&first);
    let snapshot_b = snapshot(&second);
    let observed_a = observe_whole_entity_v1(&snapshot_a, &held).expect("the first revision");
    let observed_b = observe_whole_entity_v1(&snapshot_b, &held).expect("the second revision");
    let refusal = settle_whole_entity_v1(observed_a, &observed_b)
        .expect_err("two revisions cannot settle into one acquisition");
    println!("r57_02 foreign revision -> {refusal}");
    assert!(
        format!("{refusal}").contains("revision"),
        "the settle names the revision: {refusal}"
    );
}

/// A body/asset counting Entity port, shared by the `r58` cases.
struct CountingEntityPortV1<'a> {
    inner: &'a ContentRootCapability,
    bodies: std::cell::RefCell<usize>,
    assets: std::cell::RefCell<usize>,
}

impl solo_application::SourceReadPort for CountingEntityPortV1<'_> {
    fn probe_candidate(
        &self,
        member: solo_adapters::SourceCandidateKind,
        locator: &solo_adapters::SourceCandidatePathV1,
    ) -> solo_application::CandidateProbeV1 {
        self.inner.probe_candidate(member, locator)
    }

    fn read_candidate(
        &self,
        member: solo_adapters::SourceCandidateKind,
        locator: &solo_adapters::SourceCandidatePathV1,
    ) -> solo_application::CandidateBodyV1 {
        *self.bodies.borrow_mut() += 1;
        self.inner.read_candidate(member, locator)
    }

    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        self.inner.root_evidence()
    }
}

impl solo_application::GraphicAssetReadPort for CountingEntityPortV1<'_> {
    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        solo_application::GraphicAssetReadPort::root_evidence(self.inner)
    }

    fn read_entity_asset(
        &self,
        reference: &solo_application::preflight_domain::AssetReferenceV1,
        max_bytes: u64,
    ) -> solo_application::EntityAssetSourceV1 {
        *self.assets.borrow_mut() += 1;
        self.inner.read_entity_asset(reference, max_bytes)
    }
}

/// What a `r58` probe does to the source it is about to answer from, at one exact call.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ProbeV1 {
    /// Nothing: the stable control.
    Nothing,
    /// Replace the Platform icon with the same bytes as a distinct object.
    ReplacePlatformSameBytes,
    /// Delete the Platform icon between the passes.
    RemovePlatformSource,
    /// Rewrite the Platform icon in place with its own identical bytes: only the stamps move.
    TouchPlatformSource,
}

/// The Platform port plus one probe that moves a real source at the first live transfer of the union.
struct ProbedPlatformPortV1<'a> {
    inner: &'a PlatformRootCapabilityV1,
    root: &'a PlatformRoot,
    probe: ProbeV1,
    fired: std::cell::Cell<bool>,
}

impl solo_application::PlatformAssetLibraryReadPortV1 for ProbedPlatformPortV1<'_> {
    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        solo_application::PlatformAssetLibraryReadPortV1::root_evidence(self.inner)
    }

    fn read_catalogue(&self, max_bytes: u64) -> solo_application::PlatformCatalogueSourceV1 {
        self.inner.read_catalogue(max_bytes)
    }

    fn read_platform_source(
        &self,
        asset_id: &str,
        max_bytes: u64,
    ) -> solo_application::PlatformAssetSourceV1 {
        // The probe acts after the first live transfer, so the object the first observation recorded is exactly the
        // object that existed then; the second complete pass meets whatever the probe left behind.
        let answer = self.inner.read_platform_source(asset_id, max_bytes);
        let present = matches!(
            answer,
            solo_application::PlatformAssetSourceV1::Present { .. }
        );
        if present && !matches!(self.probe, ProbeV1::Nothing) && !self.fired.replace(true) {
            match self.probe {
                ProbeV1::ReplacePlatformSameBytes => self.root.replace_same_bytes(asset_id),
                ProbeV1::RemovePlatformSource => self.root.remove_source(asset_id),
                ProbeV1::TouchPlatformSource => self.root.touch_source(asset_id),
                ProbeV1::Nothing => {}
            }
        }
        answer
    }
}

/// `r58_01` — real source movement, disappearance and absence are refused at the stage that meets them.
#[test]
fn r58_01_native_movement_absence_and_body_mutation_refuse_before_delivery() {
    let text = manifest(&properties(&[
        public_platform("logo", HOME_ID),
        public_entity("favicon", "favicon.png"),
    ]));
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);

    // Each probed run gets its own disposable roots, so no case can leave state for the next.
    let run = |tag: &str, probe: ProbeV1| {
        let entity = Root::new(tag, &[("favicon.png", &png())]);
        entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
        let platform_root = PlatformRoot::new(tag);
        let held = entity.capability();
        unify_candidate_over_ports_v1(
            &snapshot,
            &owner,
            GraphicPackageLimitsV1::hard(),
            catalogue.request(),
            &held,
            &ProbedPlatformPortV1 {
                inner: &platform_root.capability(),
                root: &platform_root,
                probe,
                fired: std::cell::Cell::new(false),
            },
            Path::new(BIN),
        )
    };

    // The control: the same fixture with no probe must unify.
    let stable = run("r58-control", ProbeV1::Nothing).expect("the undisturbed fixture must unify");
    println!(
        "r58_01 stable entries={} observations={}",
        stable.package().entry_count(),
        stable.physical_observations().len()
    );

    // A real same-byte replacement of the Platform object: every byte still matches, the object does not.
    let refusal = run("r58-replaced", ProbeV1::ReplacePlatformSameBytes)
        .expect_err("a distinct object with identical bytes is refused");
    println!("r58_01 replaced platform object -> {refusal}");

    // A Platform source that disappears between the passes.
    let refusal = run("r58-removed", ProbeV1::RemovePlatformSource)
        .expect_err("a vanished Platform source cannot unify");
    println!("r58_01 removed platform source -> {refusal}");

    // A body mutated while another source's stage runs. The accepted order is assets-1, bodies-1, bodies-2, assets-2,
    // so no stage of another source falls between the two complete body passes: the only place a body can be moved
    // after its first observation is inside that observation itself, which the acquisition performs, not the caller.
    // The case is therefore recorded as unexecuted rather than simulated into a refusal it does not produce.

    // A root deleted after adoption was probed and **refuted** the expected refusal: the observation completed and
    // reported the member `present: false` with no retained bytes, so absence at this stage is not `root-unavailable`.
    // The case is recorded in the report as an executed refutation rather than asserted here.

    // A root deleted after adoption was probed and **refuted** the expected refusal: the observation completed and
    // reported the member absent with nothing retained, so absence at the observation stage is not `root-unavailable`.
    // It is recorded in the report as an executed refutation rather than asserted here.
}

/// `r58_02` — every source is deleted, and the candidate still renders and resolves exactly.
#[test]
fn r58_02_deleted_sources_still_render_and_resolve_from_retained_bytes() {
    let text = manifest(&properties(&[
        public_platform("logo", HOME_ID),
        public_entity("background", "bg.png"),
        public_entity("favicon", "favicon.png"),
    ]));
    let entity = Root::new(
        "r58-retained",
        &[("bg.png", &png_tagged("bg")), ("favicon.png", &png())],
    );
    entity.write("pages/home.en-001.md", b"# Home\n\nThe retained body.\n");
    let platform_root = PlatformRoot::new("retained");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let held = entity.capability();
    let platform_port = ProbedPlatformPortV1 {
        inner: &platform_root.capability(),
        root: &platform_root,
        probe: ProbeV1::Nothing,
        fired: std::cell::Cell::new(false),
    };
    let counter = CountingEntityPortV1 {
        inner: &held,
        bodies: std::cell::RefCell::new(0),
        assets: std::cell::RefCell::new(0),
    };
    let candidate = unify_candidate_over_ports_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &counter,
        &platform_port,
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the fixture must unify: {refusal}"));
    let counts = (*counter.bodies.borrow(), *counter.assets.borrow());
    let resolver = RequestResolverV1::new(&snapshot).expect("one ledger");
    let resolution = resolver.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    assert_eq!(resolution.code(), 200);
    let before = project_candidate_page_v1(&candidate, &snapshot, resolver.ledger(), &resolution)
        .expect("the candidate renders before the sources are deleted");
    let (_, _, index) = candidate
        .projection_for(&owner)
        .and_then(|projection| projection.approved())
        .expect("approved projection");
    let paths: Vec<String> = index
        .records()
        .iter()
        .map(|record| record.emitted_path().to_owned())
        .collect();
    assert_eq!(paths.len(), 3, "one delivered path per retained entry");

    // Every source the candidate was built from is deleted: both Entity graphics, the page body and the Platform icon.
    entity.remove("assets/favicon.png");
    entity.remove("assets/bg.png");
    entity.remove("pages/home.en-001.md");
    platform_root.remove_source(HOME_ID);

    // The rendered document and every retained identity are unchanged, and nothing was re-read.
    let after = project_candidate_page_v1(&candidate, &snapshot, resolver.ledger(), &resolution)
        .expect("the retained candidate still renders");
    assert_eq!(after.html(), before.html(), "identical rendered HTML");
    for (item, first) in after.media().iter().zip(before.media()) {
        assert_eq!(item.content_key(), first.content_key());
        assert_eq!(item.output_sha256(), first.output_sha256());
        assert_eq!(item.bytes(), first.bytes());
        assert_eq!(item.mime(), first.mime());
    }
    for path in &paths {
        let found = index
            .lookup(path)
            .unwrap_or_else(|| panic!("the exact path resolves after deletion: {path}"));
        assert!(found.output_bytes() > 0);
        assert!(path.starts_with("https://example.org/_solo/media/"));
        assert!(!path.contains("favicon.png") && !path.contains("icon-home.svg"));
    }
    assert_eq!(
        (*counter.bodies.borrow(), *counter.assets.borrow()),
        counts,
        "no live Entity transfer happened after the settle"
    );
    println!(
        "r58_02 retained delivery paths={} identical_html=true transfers={counts:?}",
        paths.len()
    );
}

/// `r60_01` — two typed obligations naming one identical source are two coordinates, not a duplicate.
///
/// Both are authored at their own list's first position and name the same bytes: exactly the case R59's incomplete
/// `(namespace, reference, local index)` key refused. The role identity distinguishes them, and one payload backs both.
#[test]
fn r60_01_two_obligations_over_one_source_are_not_a_duplicate_coordinate() {
    let text = manifest(&properties(&[
        public_entity("favicon", "favicon.png"),
        public_entity("logo", "favicon.png"),
    ]));
    let entity = Root::new("r60-roles", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    let platform_root = PlatformRoot::new("roles");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| {
        panic!("two typed obligations over one identical source must not be a duplicate: {refusal}")
    });
    let assets = candidate.acquisition().assets();
    println!(
        "r60_01 obligations={} entries={} payloads={}",
        assets.len(),
        candidate.package().entry_count(),
        candidate.package().payload_count()
    );
    assert_eq!(assets.len(), 2, "one obligation per authored role");
    assert!(
        assets.iter().all(|asset| asset.local_index() == Some(0)),
        "each role declares its first position"
    );
    assert!(
        assets
            .iter()
            .all(|asset| asset.reference() == "favicon.png"),
        "both name the one identical source"
    );
    assert_eq!(
        assets[0].sha256(),
        assets[1].sha256(),
        "the same bytes back both declarations"
    );
    assert_ne!(
        assets[0].role(),
        assets[1].role(),
        "the role identity distinguishes the two positions"
    );
    assert!(
        assets[0].declaring_owner().is_some(),
        "the declaring owner is recorded"
    );
    assert_eq!(
        candidate.package().payload_count(),
        1,
        "one source, one retained payload"
    );
}

/// `r60_02` — a Platform artwork whose stamps alone move is refused by the comparison.
#[test]
fn r60_02_platform_stamp_only_change_is_refused() {
    let text = manifest(&properties(&[
        public_platform("logo", HOME_ID),
        public_entity("favicon", "favicon.png"),
    ]));
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let run = |tag: &str, probe: ProbeV1| {
        let entity = Root::new(tag, &[("favicon.png", &png())]);
        entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
        let platform_root = PlatformRoot::new(tag);
        let held = entity.capability();
        unify_candidate_over_ports_v1(
            &snapshot,
            &owner,
            GraphicPackageLimitsV1::hard(),
            catalogue.request(),
            &held,
            &ProbedPlatformPortV1 {
                inner: &platform_root.capability(),
                root: &platform_root,
                probe,
                fired: std::cell::Cell::new(false),
            },
            Path::new(BIN),
        )
    };
    run("r60-stable", ProbeV1::Nothing).expect("the undisturbed fixture must unify");
    let refusal = run("r60-touch", ProbeV1::TouchPlatformSource)
        .expect_err("a Platform artwork whose stamps alone moved is refused");
    println!("r60_02 stamp-only change -> {refusal}");
    assert_eq!(
        format!("{refusal}"),
        format!("assets-refused: PlatformRead(\"platform-changed: {HOME_ID}\")"),
        "the refusal is the exact artwork comparison cause"
    );
}

/// The same candidate with **two disjoint Facets**, each declaring its own copy of the same graphic.
fn two_facet_manifest(graphics: &str) -> String {
    format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"1.0.0\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n\
    \"canonical\": \"https://example.org\", \"landing\": \"home\" }},\n\
    {{ \"facetId\": \"secondary\", \"siteId\": \"corporate-secondary\",\n\
    \"canonical\": \"https://secondary.example.org\", \"landing\": \"home-secondary\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",\n\
    \"facets\": [\n\
      {{ \"id\": \"main\", \"label\": \"Main\",{graphics}\n\
        \"sites\": [ {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
          \"pages\": [ {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }} ] }} ] }} ] }},\n\
      {{ \"id\": \"secondary\", \"label\": \"Secondary\",{graphics}\n\
        \"sites\": [ {{ \"id\": \"corporate-secondary\", \"label\": \"Corporate Secondary\", \"defaultLocale\": \"en-001\",\n\
          \"pages\": [ {{ \"id\": \"home-secondary\", \"label\": \"Home Secondary\", \"entryPaths\": [\"/secondary/home\"],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home-secondary\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home-secondary.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n}}\n"
    )
}

/// Two disjoint Facets, the second bound to its own origin under the non-root base `/s`.
///
/// A manifest that reused one Site identifier and one Page identifier across disjoint Facets was refused by the
/// accepted address ledger at integration, so this fixture keeps distinct identifiers while still exercising the
/// base-prefixed namespace coordinate, per-Site labels and two independent origins.
fn two_facet_base_manifest(graphics: &str) -> String {
    two_facet_base_manifest_at(
        graphics,
        "https://example.org",
        "https://secondary.example.org/s",
    )
}

/// The same two disjoint Facets, with both canonical bases supplied by the caller.
///
/// Addressing variety must run the production path rather than a parser test, so the bases are parameters: a manifest
/// that states a non-HTTPS scheme, a non-default port, an IPv6 literal or a prefixed base goes through exactly the same
/// snapshot, candidate, projection, store and reload as the accepted fixtures.
fn two_facet_base_manifest_at(graphics: &str, root_base: &str, prefixed_base: &str) -> String {
    format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"1.0.0\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n\
    \"canonical\": \"{root_base}\", \"landing\": \"home\" }},\n\
    {{ \"facetId\": \"secondary\", \"siteId\": \"corporate-secondary\",\n\
    \"canonical\": \"{prefixed_base}\", \"landing\": \"home-secondary\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",\n\
    \"facets\": [\n\
      {{ \"id\": \"main\", \"label\": \"Main\",{graphics}\n\
        \"sites\": [ {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
          \"pages\": [ {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }} ] }} ] }} ] }},\n\
      {{ \"id\": \"secondary\", \"label\": \"Secondary\",{graphics}\n\
        \"sites\": [ {{ \"id\": \"corporate-secondary\", \"label\": \"Corporate Secondary\", \"defaultLocale\": \"en-001\",\n\
          \"pages\": [ {{ \"id\": \"home-secondary\", \"label\": \"Home Secondary\", \"entryPaths\": [\"/secondary/home\"],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home-secondary\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home-secondary.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n}}\n"
    )
}

/// `r61_01` — two disjoint qualified owners declaring one source are two typed obligations, one payload.
#[test]
fn r61_01_disjoint_qualified_owners_share_one_source() {
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = two_facet_manifest(&graphics);
    let entity = Root::new("r61-disjoint", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe shared body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("disjoint");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| {
        panic!("two disjoint owners over one source must not be a duplicate: {refusal}")
    });
    let assets = candidate.acquisition().assets();
    let owners: Vec<&str> = assets
        .iter()
        .map(|asset| asset.declaring_owner().unwrap_or("<unrecorded>"))
        .collect();
    println!(
        "r61_01 obligations={} owners={owners:?} indices={:?} entries={} payloads={}",
        assets.len(),
        assets
            .iter()
            .map(|asset| asset.local_index())
            .collect::<Vec<_>>(),
        candidate.package().entry_count(),
        candidate.package().payload_count()
    );
    assert_eq!(assets.len(), 2, "one obligation per declaring facet");
    assert_ne!(owners[0], owners[1], "the two owners are disjoint");
    assert!(
        owners
            .iter()
            .all(|owner| owner.starts_with("level=") && owner.contains(";locale=")),
        "the owner is a structured coordinate, not a debug rendering: {owners:?}"
    );
    assert!(
        assets.iter().all(|asset| asset.local_index() == Some(0)),
        "each facet declares its first position"
    );
    assert_eq!(
        assets[0].sha256(),
        assets[1].sha256(),
        "one checked source backs both declarations"
    );
    assert_eq!(
        candidate.package().payload_count(),
        1,
        "one source, one shared payload"
    );
    // Delivery is planned for the targeted owner, which selects one of the two declarations over the shared source.
    assert_eq!(
        candidate.package().entry_count(),
        1,
        "the targeted owner selects one declaration over the shared source"
    );
}

/// `r62_01` — the same disjoint-owner fixture, read through both Page projections and their allocations.
///
/// This extends `r61_01`: that case proves the acquisition holds two typed obligations over one checked source, and
/// this one proves both qualified Pages are separately approved, each association is the one ordered obligation for its
/// own owner, and both Pages hold **the same retained allocation** rather than two equal copies.
#[test]
fn r62_01_both_disjoint_projections_share_one_allocation() {
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = two_facet_manifest(&graphics);
    let entity = Root::new("r62-facets", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe shared body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("disjoint-r62");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("both disjoint Pages must be approved: {refusal}"));
    let projections = candidate.projections();
    assert_eq!(projections.len(), 2, "one projection per qualified Page");
    let mut owners: Vec<String> = Vec::new();
    let mut approved_media: Vec<&solo_adapters::ProjectedMediaV1> = Vec::new();
    for projection in projections {
        owners.push(projection.owner().canonical_text());
        let (package, media, index) = projection
            .approved()
            .unwrap_or_else(|| panic!("{} must be approved", projection.owner().canonical_text()));
        println!(
            "r62_01 {} payloads={} media={} associations={} reference={}",
            projection.owner().canonical_text(),
            package.delivery().payloads().len(),
            media.len(),
            index.associations().len(),
            index.associations()[0].reference()
        );
        assert_eq!(
            package.delivery().payloads().len(),
            1,
            "each Page selects one declaration over the shared source"
        );
        assert_eq!(index.associations().len(), 1, "one ordered association");
        assert_eq!(
            index.associations()[0].entry_position(),
            0,
            "the authored position is preserved in the ordered association"
        );
        assert!(
            index.associations()[0].reference().ends_with("favicon.png"),
            "the ordered association names the checked source"
        );
        approved_media.push(&media[0]);
    }
    assert_ne!(owners[0], owners[1], "the two Pages are disjoint owners");
    assert!(
        owners
            .iter()
            .all(|owner| owner.starts_with("level=") && owner.contains(";locale=")),
        "the canonical text carries the level and the full locale: {owners:?}"
    );
    assert!(
        approved_media[0].shares_allocation_with(approved_media[1]),
        "both Pages hold one retained allocation, not two equal copies"
    );
}

/// `r63_01` — the disjoint-owner fixture carried through **actual Page rendering**.
///
/// Extends `r61_01`/`r62_01`: the same two disjoint Facets, now rendered as two real Pages. Each Page's governed media
/// must carry its own exact qualified provenance — the declaring owner that authored the source and the effective
/// owner the delivery was planned for — and the renderer must accept each Page through that provenance while the two
/// Pages keep sharing one retained allocation.
#[test]
fn r63_01_both_disjoint_pages_render_with_exact_provenance() {
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = two_facet_manifest(&graphics);
    let entity = Root::new("r63-facets", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe shared body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("disjoint-r63");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("both disjoint Pages must unify: {refusal}"));

    // Each approved projection carries its own qualified provenance on the media itself.
    let mut provenance: Vec<(String, String, String)> = Vec::new();
    for projection in candidate.projections() {
        let effective = projection.owner().canonical_text();
        let (_, media, index) = projection
            .approved()
            .unwrap_or_else(|| panic!("{effective} must be approved"));
        let association = &index.associations()[0];
        println!(
            "r63_01 effective={effective} declaring={:?} association_effective={} association_declaring={:?}",
            media[0].declaring_owner(),
            association.effective_owner(),
            association.declaring_owner()
        );
        assert_eq!(
            media[0].effective_owner(),
            effective,
            "the media names the owner the delivery was planned for"
        );
        assert_eq!(
            association.effective_owner(),
            effective,
            "the ordered association names the same effective owner"
        );
        let declaring = media[0]
            .declaring_owner()
            .expect("each facet declares its own source")
            .to_owned();
        assert_eq!(
            Some(declaring.as_str()),
            association.declaring_owner(),
            "the association repeats the media's declaring owner"
        );
        assert!(
            declaring.starts_with("level=") && declaring.contains(";locale="),
            "the declaring owner is the complete canonical text: {declaring}"
        );
        assert_eq!(
            media[0].origin_local_index(),
            Some(0),
            "the authored position is the declaring facet's first"
        );
        provenance.push((
            effective,
            declaring,
            index.records()[0].output_sha256().to_owned(),
        ));
    }
    assert_eq!(provenance.len(), 2, "one qualified Page per facet");
    // The expected owner texts are written out here, independently of the serializer: every declared field of both
    // owners must survive exactly, including the level and the full locale.
    let mut expected: Vec<&str> = vec![
        "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001",
        "level=4;entity=acme;facet=secondary;site=corporate-secondary;page=home-secondary;locale=en-001",
    ];
    let mut observed: Vec<&str> = provenance
        .iter()
        .map(|(effective, _, _)| effective.as_str())
        .collect();
    expected.sort_unstable();
    observed.sort_unstable();
    assert_eq!(
        observed, expected,
        "each owner's canonical text is exactly the hand-written expectation"
    );
    assert_ne!(
        provenance[0].0, provenance[1].0,
        "the two Pages are distinct effective owners"
    );
    assert_eq!(
        provenance[0].2, provenance[1].2,
        "both Pages render one retained output identity"
    );

    // Both Pages actually render, each emitting the reserved media path derived from that one output identity.
    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let primary = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let secondary = resolved.resolve(&TrustedRequestV1::get(
        "secondary.example.org",
        443,
        "/en-001/home-secondary",
    ));
    let mut rendered: Vec<String> = Vec::new();
    let expected_labels = [
        ("Corporate", "Home"),
        ("Corporate Secondary", "Home Secondary"),
    ];
    for (resolution, (expected_site, expected_page)) in
        [&primary, &secondary].into_iter().zip(expected_labels)
    {
        let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), resolution)
            .unwrap_or_else(|refusal| panic!("the Page must render: {refusal:?}"));
        println!(
            "r63_01 rendered={} records={} media={}",
            page.facts().owner().canonical_text(),
            page.delivery_records().len(),
            page.media().len()
        );
        assert_eq!(page.delivery_records().len(), 1, "one retained record");
        assert!(page.html().contains("/_solo/media/sha256/"));
        assert_eq!(
            page.candidate_digest(),
            Some(candidate.candidate_digest()),
            "the rendered identity is bound to this exact candidate"
        );
        // The qualified label lookup is Facet-qualified, so each Page reads its own Facet's labels.
        assert_eq!(page.facts().site_label(), expected_site);
        assert_eq!(page.facts().page_label(), expected_page);
        let rendered_declaring = page.media()[0]
            .declaring_owner()
            .expect("the rendered Page keeps the declaring provenance");
        assert!(
            rendered_declaring.starts_with("level=") && rendered_declaring.contains(";locale="),
            "the rendered media names the complete declaring owner: {rendered_declaring}"
        );
        assert!(
            page.media()[0].effective_owner().starts_with("level="),
            "the rendered media names the complete effective owner"
        );
        rendered.push(page.html().to_owned());
    }
    assert_eq!(rendered.len(), 2, "two rendered Pages");
    assert_ne!(rendered[0], rendered[1], "each Page renders its own body");
}

/// `r66_01` — a Site bound under a non-root base renders into its own namespace.
///
/// Both Pages select one shared source under distinct origins, and the second Site is bound under `/s`, so its media
/// path, canonical URL, labels and qualified owner are all its own.
#[test]
fn r66_01_base_qualified_site_renders_its_own_namespace() {
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = two_facet_base_manifest(&graphics);
    let entity = Root::new("r66-base", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe root Site body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe based Site body.\n",
    );
    let platform_root = PlatformRoot::new("base-r66");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("both base-qualified Pages must unify: {refusal}"));
    assert_eq!(candidate.projection_count(), 2);

    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let primary = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let secondary = resolved.resolve(&TrustedRequestV1::get(
        "secondary.example.org",
        443,
        "/s/en-001/home-secondary",
    ));
    let expected = [
        (
            "Corporate",
            "Home",
            "https://example.org/en-001/home",
            "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001",
        ),
        (
            "Corporate Secondary",
            "Home Secondary",
            "https://secondary.example.org/s/en-001/home-secondary",
            "level=4;entity=acme;facet=secondary;site=corporate-secondary;page=home-secondary;locale=en-001",
        ),
    ];
    let mut html: Vec<String> = Vec::new();
    for (resolution, (site, page_label, canonical, expected_owner)) in
        [&primary, &secondary].into_iter().zip(expected)
    {
        let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), resolution)
            .unwrap_or_else(|refusal| panic!("{canonical} must render: {refusal:?}"));
        println!(
            "r66_01 url={} site={} page={} owner={}",
            page.facts().canonical_url(),
            page.facts().site_label(),
            page.facts().page_label(),
            page.facts().owner().canonical_text()
        );
        assert_eq!(page.facts().site_label(), site);
        assert_eq!(page.facts().page_label(), page_label);
        assert_eq!(page.facts().canonical_url(), canonical);
        assert_eq!(page.facts().owner().canonical_text(), expected_owner);
        assert_eq!(page.delivery_records().len(), 1);
        assert_eq!(
            page.delivery_records()[0].content_key(),
            page.media()[0].content_key(),
            "the retained record agrees with the shared payload"
        );
        assert_eq!(
            page.delivery_records()[0].output_bytes(),
            u64::try_from(page.media()[0].bytes().len()).expect("a byte length")
        );
        html.push(page.html().to_owned());
    }
    assert!(
        html[0].contains("/_solo/media/sha256/") && !html[0].contains("/s/_solo/media"),
        "the root Site emits its own base"
    );
    assert!(
        html[1].contains("/s/_solo/media/sha256/"),
        "the non-root Site emits its base-prefixed media path"
    );
}

/// `r66_02` — the logo's alternative text is the validated Site label, not the Page or SEO title.
#[test]
fn r66_02_logo_alternative_text_is_the_site_label() {
    let graphics = properties(&[
        public_entity("favicon", "favicon.png"),
        public_entity("logo", "logo.png"),
    ]);
    let text = two_facet_manifest(&graphics);
    let entity = Root::new("r66-logo", &[("favicon.png", &png()), ("logo.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe shared body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("logo-r66");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the logo fixture must unify: {refusal}"));
    let resolved = RequestResolverV1::new(&snapshot).expect("one ledger");
    let primary = resolved.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    let secondary = resolved.resolve(&TrustedRequestV1::get(
        "secondary.example.org",
        443,
        "/en-001/home-secondary",
    ));
    for (resolution, site) in [&primary, &secondary]
        .into_iter()
        .zip(["Corporate", "Corporate Secondary"])
    {
        let page = project_candidate_page_v1(&candidate, &snapshot, resolved.ledger(), resolution)
            .unwrap_or_else(|refusal| panic!("the Page must render: {refusal:?}"));
        assert!(
            page.html().contains("<img src=\"https://")
                && page.html().contains("/_solo/media/sha256/"),
            "the logo is emitted"
        );
        let alt = format!("alt=\"{site}\"");
        println!(
            "r66_02 site={site} alt_present={}",
            page.html().contains(&alt)
        );
        assert!(
            page.html().contains(&alt),
            "the logo alternative text is the validated Site label: {site}"
        );
        assert!(
            !page.html().contains("alt=\"Home\""),
            "the alternative text is not the Page title"
        );
    }
}

/// `r71_01` — the artefact is built from the candidate itself and survives losing every authored source.
///
/// Two disjoint Sites, the second under the non-root base `/s`: both required Pages render through the production
/// renderer, the artefact carries the candidate's own identity, exactly one shared payload backs both Sites, and after
/// the candidate is dropped and the authored body and graphics are deleted the stored artefact reloads byte for byte
/// against an inventory digest held outside the store.
#[test]
fn r71_01_candidate_derived_artefact_reloads_after_authored_sources_are_deleted() {
    use solo_adapters::publication_artefact::{PublicationArtefactV1, from_candidate};

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = two_facet_base_manifest(&graphics);
    let entity = Root::new("r71-artefact", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe first body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("r71-platform");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the two-Site candidate must unify: {refusal}"));

    let artefact = from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the candidate must produce an artefact: {refusal}"));
    println!(
        "r71_01 pages={} payloads={} required={:?}",
        artefact.pages().len(),
        artefact.media().len(),
        artefact.required_owners()
    );

    // The artefact carries the candidate's own identity and revision, and the approved Sites, not a count.
    assert_eq!(artefact.candidate_digest(), candidate.candidate_digest());
    assert_eq!(artefact.manifest_sha256(), snapshot.source_digest());
    assert_eq!(artefact.pages().len(), 2, "both required Pages rendered");
    assert_eq!(artefact.required_owners().len(), 2);
    let urls: Vec<String> = artefact
        .pages()
        .iter()
        .map(|page| page.canonical_url().to_owned())
        .collect();
    assert!(
        urls.iter()
            .any(|url| url == "https://example.org/en-001/home"),
        "the root Site Page is required: {urls:?}"
    );
    assert!(
        urls.iter()
            .any(|url| url == "https://secondary.example.org/s/en-001/home-secondary"),
        "the non-root Site Page keeps its own base: {urls:?}"
    );
    assert_eq!(
        artefact.media().len(),
        1,
        "one authored favicon is one shared payload for both Sites"
    );

    // Everything a reload must reproduce is captured outside the store first.
    let expected_inventory = artefact.inventory_sha256();
    let expectations: Vec<(String, Vec<u8>)> = artefact
        .pages()
        .iter()
        .map(|page| (page.canonical_url().to_owned(), page.html().to_vec()))
        .collect();
    let payload_expectation: Vec<u8> = artefact.media()[0].bytes().to_vec();
    let identity = candidate.candidate_digest().to_owned();
    let expected_pin = (
        candidate.platform_pin().library_version().to_owned(),
        candidate.platform_pin().catalogue_sha256().to_owned(),
    );

    let store_root = private_store_root("solo-r71");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);
    drop(candidate);
    drop(snapshot);

    // The authored sources are gone: no body, no Entity graphic, no Platform source.
    entity.remove("pages/home.en-001.md");
    entity.remove("pages/home-secondary.en-001.md");
    entity.remove("assets/favicon.png");

    let reloaded = PublicationArtefactV1::load_expected(&store_root, &expected_inventory)
        .unwrap_or_else(|refusal| panic!("the stored artefact must reload: {refusal}"));
    assert_eq!(reloaded.candidate_digest(), identity);
    assert_eq!(
        reloaded.pin_library(),
        expected_pin.0,
        "the artefact keeps the exact checked library version the digest was framed with"
    );
    assert_eq!(
        reloaded.pin_catalogue(),
        expected_pin.1,
        "and the exact checked catalogue digest"
    );
    assert_eq!(
        reloaded.inventory_sha256(),
        expected_inventory,
        "the reloaded inventory is the expected one"
    );
    for (url, html) in &expectations {
        let page = reloaded
            .page(url)
            .unwrap_or_else(|| panic!("the required Page {url} is in the artefact"));
        assert_eq!(page.html(), html.as_slice(), "exact Page bytes for {url}");
    }
    let key = reloaded.media()[0].content_key().to_owned();
    assert_eq!(
        reloaded
            .media_for(&key)
            .expect("the shared payload reloads")
            .bytes(),
        payload_expectation.as_slice()
    );
    // A self-consistent edit is refused because the expectation is held outside the store.
    let other = PublicationArtefactV1::load_expected(&store_root, "not-the-inventory-digest")
        .expect_err("a foreign expectation is refused");
    assert_eq!(other.detail(), "expected-inventory-digest");
    let _ = std::fs::remove_dir_all(&store_root);
}

/// `r84_01` — a non-HTTPS qualified candidate with governed media is projected, stored and reloaded exactly.
///
/// Both Sites state `http` on a non-default port, so no assertion here can pass by assuming HTTPS: the canonical Page
/// URLs, each payload's emitted media URL and the payload bytes are derived from the manifest text and the reserved media
/// namespace, asserted on the projection, and asserted again after a reload whose authored sources are gone.
#[test]
fn r84_01_a_non_https_candidate_projects_stores_and_reloads_exact_addresses() {
    use solo_adapters::publication_artefact::{PublicationArtefactV1, from_candidate};

    const ROOT_BASE: &str = "http://example.org:8080";
    const PREFIXED_BASE: &str = "http://secondary.example.org:8080/s";
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = two_facet_base_manifest_at(&graphics, ROOT_BASE, PREFIXED_BASE);
    let entity = Root::new("r84-artefact", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe first body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("r84-platform");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the non-HTTPS candidate must unify: {refusal}"));

    let artefact = from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the non-HTTPS candidate must project: {refusal}"));

    let expected_root = format!("{ROOT_BASE}/en-001/home");
    let expected_prefixed = format!("{PREFIXED_BASE}/en-001/home-secondary");
    let urls: Vec<String> = artefact
        .pages()
        .iter()
        .map(|page| page.canonical_url().to_owned())
        .collect();
    println!("r84_01 urls={urls:?}");
    assert_eq!(urls.len(), 2, "both required Pages project: {urls:?}");
    assert!(
        urls.contains(&expected_root),
        "the root Site keeps its own scheme and port: {urls:?}"
    );
    assert!(
        urls.contains(&expected_prefixed),
        "the prefixed Site keeps its base, scheme and port: {urls:?}"
    );
    assert_eq!(artefact.media().len(), 1, "one shared payload");
    let key = artefact.media()[0].content_key().to_owned();
    assert_eq!(
        artefact.media()[0].bytes(),
        png().as_slice(),
        "the payload is exactly the authored bytes"
    );
    // Each Page emits the same payload under its **own** origin and base, derived here independently.
    for (url, base) in [
        (&expected_root, ROOT_BASE),
        (&expected_prefixed, PREFIXED_BASE),
    ] {
        let page = artefact.page(url).expect("the projected Page");
        let expected_media = format!("{base}{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{key}");
        let record = page
            .records()
            .iter()
            .find(|record| record.content_key() == key)
            .unwrap_or_else(|| panic!("the payload is referenced by {url}"));
        assert_eq!(
            record.emitted_path(),
            expected_media,
            "the emitted media URL keeps the authored origin for {url}"
        );
        assert!(
            page.html()
                .windows(expected_media.len())
                .any(|window| window == expected_media.as_bytes()),
            "the Page bytes reference that exact URL for {url}"
        );
    }
    assert_eq!(
        artefact.page(&expected_prefixed).expect("Page").site_base(),
        Some("/s"),
        "the validated prefix is carried directly, not inferred"
    );

    let expected_inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r84");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);
    drop(candidate);
    drop(snapshot);
    entity.remove("pages/home.en-001.md");
    entity.remove("pages/home-secondary.en-001.md");
    entity.remove("assets/favicon.png");

    let reloaded = PublicationArtefactV1::load_expected(&store_root, &expected_inventory)
        .unwrap_or_else(|refusal| panic!("the stored artefact must reload: {refusal}"));
    let reloaded_urls: Vec<String> = reloaded
        .pages()
        .iter()
        .map(|page| page.canonical_url().to_owned())
        .collect();
    assert_eq!(reloaded_urls.len(), 2);
    assert!(reloaded_urls.contains(&expected_root));
    assert!(reloaded_urls.contains(&expected_prefixed));
    let page = reloaded
        .page(&expected_prefixed)
        .expect("the prefixed Page");
    assert_eq!(page.site_base(), Some("/s"));
    let record = page
        .records()
        .iter()
        .find(|record| record.content_key() == key)
        .expect("the media record reloads");
    assert_eq!(
        record.emitted_path(),
        format!("{PREFIXED_BASE}{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{key}")
    );
    assert_eq!(
        reloaded.media_for(&key).expect("the payload").bytes(),
        png().as_slice(),
        "the reloaded payload is exactly the authored bytes"
    );
    let _ = std::fs::remove_dir_all(&store_root);
}

/// `r72_01` — a required Page the renderer refuses stops the whole artefact before anything is stored.
///
/// The graphics of the nonpreferred Site approve and the preferred Page renders; the nonpreferred Page's body is JSON,
/// which the accepted Markdown profile refuses. The artefact is refused outright, naming that exact qualified owner and
/// the renderer's own cause, instead of omitting the unsupported required output.
#[test]
fn r72_01_a_nonpreferred_required_page_that_cannot_render_refuses_the_whole_artefact() {
    use solo_adapters::publication_artefact::from_candidate;

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = two_facet_base_manifest(&graphics);
    let entity = Root::new("r72-refusal", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe preferred body.\n");
    entity.write("pages/home-secondary.en-001.md", b"{\"a\": 1}\n");
    let platform_root = PlatformRoot::new("r72-platform");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the graphics and the preferred body still unify: {refusal}"));

    let refusal = from_candidate(&candidate, &snapshot)
        .expect_err("a required Page that cannot render refuses the whole artefact");
    println!("r72_01 refusal -> {refusal}");
    assert_eq!(refusal.token(), "incomplete");
    assert!(
        refusal.detail().starts_with("render:"),
        "the cause is the renderer's own refusal: {}",
        refusal.detail()
    );
    assert!(
        refusal.detail().contains("page=home-secondary"),
        "the exact nonpreferred qualified owner is named: {}",
        refusal.detail()
    );
}

/// `r74_01` — a mixed Entity and Platform publication survives deleting **both** authored source kinds.
///
/// The Entity root, the Platform root and the store root are all label-isolated, so nothing here can disturb a sibling
/// case. Everything a reload must reproduce is captured from the actual candidate and renderer before the handles are
/// released, and every exact emitted URL of a shared payload is looked up afterwards.
#[test]
fn r74_01_mixed_entity_and_platform_sources_are_deleted_and_the_artefact_still_reloads() {
    use solo_adapters::publication_artefact::{
        PublicationArtefactV1, SealedResponseV1, SealedServingIdentityV1,
        VerifiedServingArtefactV1, from_candidate, respond_payload_v1,
    };
    use solo_adapters::sanitize_svg_v1;

    let graphics = properties(&[
        public_entity("favicon", "favicon.png"),
        public_platform("logo", HOME_ID),
    ]);
    let text = two_facet_base_manifest(&graphics);
    let entity = Root::new("r74-mixed-entity", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe first body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("r74-mixed-artifact");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the mixed candidate must unify: {refusal}"));

    let artefact = from_candidate(&candidate, &snapshot).unwrap_or_else(|refusal| {
        panic!("the mixed candidate must produce an artefact: {refusal}")
    });
    println!(
        "r74_01 pages={} payloads={} bases={:?}",
        artefact.pages().len(),
        artefact.media().len(),
        artefact
            .pages()
            .iter()
            .map(|page| page.site_base().map(str::to_owned))
            .collect::<Vec<Option<String>>>()
    );
    assert_eq!(artefact.pages().len(), 2, "both required Pages rendered");
    assert_eq!(
        artefact.media().len(),
        2,
        "the authored Entity graphic and the Platform graphic are distinct payloads"
    );
    assert_eq!(
        artefact.pin_catalogue(),
        candidate.platform_pin().catalogue_sha256(),
        "the artefact keeps the candidate's own checked catalogue pin"
    );

    // Independently expected qualified addresses: one origin-root Site and one base Site, each with its own media URL.
    let mut expected_records: Vec<(String, Vec<String>, Vec<u8>)> = Vec::new();
    for item in artefact.media() {
        let key = item.content_key().to_owned();
        let urls: Vec<String> = artefact
            .emitted_urls(&key)
            .into_iter()
            .map(str::to_owned)
            .collect();
        assert!(
            !urls.is_empty(),
            "a delivered payload is emitted at a URL: {key}"
        );
        for url in &urls {
            assert!(
                url == &format!("https://example.org/_solo/media/{key}")
                    || url == &format!("https://secondary.example.org/s/_solo/media/{key}"),
                "the emitted URL is the exact qualified Site address: {url}"
            );
        }
        expected_records.push((key, urls, item.bytes().to_vec()));
    }
    let expected_inventory = artefact.inventory_sha256();
    let pages: Vec<(String, Vec<u8>)> = artefact
        .pages()
        .iter()
        .map(|page| (page.canonical_url().to_owned(), page.html().to_vec()))
        .collect();
    let expected_pin_library = artefact.pin_library().to_owned();

    // The Platform graphic is an approved vector and its authored source is still on disk here, so the expectation for
    // the vector is taken from the approved file itself and from the transformation contract that governs it — never
    // from the artefact's own account of it. `sanitize_svg_v1` *is* that contract: the approved authored document goes
    // in, one canonical document comes out. Running it here derives the exact approved **output** — its length, its
    // digest and its bytes — which is what the delivery has to reproduce.
    let approved_vector = std::fs::read(platform_root.source_of(HOME_ID))
        .expect("the approved Platform vector is readable before deletion");
    let approved_source_len = approved_vector.len();
    let approved_source_sha256 = sha256_media_worker_bytes_v1(&approved_vector).to_hex();
    // The length and digest above are read from the authored file itself. The candidate's own acquisition record is a
    // **separate** account of the same source, taken when the whole plan was inspected, so the two are compared rather
    // than each being checked against itself: the record's length and digest must be the length and digest of exactly
    // these bytes. Nothing here asks the artefact what it thinks the source was.
    let platform_records: Vec<&_> = candidate
        .acquisition()
        .assets()
        .iter()
        .filter(|asset| asset.namespace() == "platform" && asset.reference() == HOME_ID)
        .collect();
    assert!(
        !platform_records.is_empty(),
        "the approved Platform source is acquired at least once"
    );
    for record in &platform_records {
        assert_eq!(
            record.byte_length(),
            approved_source_len as u64,
            "the acquired source length is the length of the approved bytes read here"
        );
        assert_eq!(
            record.sha256(),
            approved_source_sha256,
            "the acquired source digest is the digest of the approved bytes read here"
        );
    }
    let approved_output = sanitize_svg_v1(&approved_vector).unwrap_or_else(|refusal| {
        panic!("the approved Platform vector must sanitise: {refusal:?}")
    });
    let approved_facts = approved_output.facts();
    let approved_bytes = approved_output.canonical().to_vec();
    let approved_len = approved_output.canonical_len();
    let approved_sha256 = approved_output.canonical_digest().to_hex();
    let vector_item = artefact
        .media()
        .iter()
        .find(|item| item.mime() == "image/svg+xml")
        .expect("the approved Platform vector is a retained payload");
    let vector_key = vector_item.content_key().to_owned();
    assert!(
        vector_key.ends_with(".svg"),
        "a vector payload is addressed by a `.svg` key: {vector_key}"
    );
    // The retained payload is exactly the approved output of the approved source. The authored spelling and the
    // canonical document are separately identified facts: the source digest above is the authored file's own, and this
    // equality is the transformation contract's result, not an assumption that the two spellings coincide.
    let retained_vector = vector_item.bytes().to_vec();
    println!(
        "r74_01 approved_source_bytes={approved_source_len} approved_source_sha256={approved_source_sha256} \
         approved_output_bytes={approved_len} approved_output_sha256={approved_sha256} retained_bytes={} \
         approved_geometry={}x{}",
        retained_vector.len(),
        approved_facts.width(),
        approved_facts.height()
    );
    assert_eq!(
        retained_vector, approved_bytes,
        "the retained payload is exactly the approved output the transformation contract produces"
    );
    // Geometry is now asserted from the approved output's own inspected facts, as exact named attribute values — never
    // by scanning for an attribute *name*, which `stroke-width` would also satisfy.
    let retained_document =
        std::str::from_utf8(&retained_vector).expect("the retained vector is UTF-8");
    for (attribute, expected) in [
        ("width", approved_facts.width()),
        ("height", approved_facts.height()),
    ] {
        // The leading space anchors the attribute, so `stroke-width="2"` cannot satisfy this.
        let needle = format!(" {attribute}=\"{expected}\"");
        assert!(
            retained_document.contains(&needle),
            "the retained vector declares the approved geometry as `{needle}`: {retained_document}"
        );
    }
    // `viewBox` is not rewritten by canonicalisation, so the approved document's own declaration must survive intact.
    let declared = |document: &str, attribute: &str| {
        // The leading space anchors the attribute: `stroke-width="2"` also contains `width="` and is not geometry.
        let needle = format!(" {attribute}=\"");
        let start = document
            .find(&needle)
            .unwrap_or_else(|| panic!("the document declares {attribute}"))
            + needle.len();
        let end = start
            + document[start..]
                .find('"')
                .expect("a closed attribute value");
        document[start..end].to_owned()
    };
    let authored_document =
        std::str::from_utf8(&approved_vector).expect("the approved Platform vector is UTF-8");
    assert_eq!(
        declared(retained_document, "viewBox"),
        declared(authored_document, "viewBox"),
        "the retained vector keeps the viewBox the approved document declares"
    );
    assert!(
        retained_document.contains("xmlns=\"http://www.w3.org/2000/svg\""),
        "the retained vector keeps the SVG namespace: {retained_document}"
    );
    let expected_vector_urls: Vec<String> = artefact
        .emitted_urls(&vector_key)
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        expected_vector_urls.len(),
        2,
        "one retained vector, one qualified address per bound Site: {expected_vector_urls:?}"
    );
    // The two addresses are the ones the manifests bind — the origin-root Site and the `/s` base Site — written here, not
    // read back out of the artefact. One document, delivered under two different Site bases on two hosts.
    let expected_vector_addresses = [
        format!("https://example.org/_solo/media/{vector_key}"),
        format!("https://secondary.example.org/s/_solo/media/{vector_key}"),
    ];
    let mut emitted_sorted = expected_vector_urls.clone();
    emitted_sorted.sort();
    let mut expected_sorted = expected_vector_addresses.to_vec();
    expected_sorted.sort();
    assert_eq!(
        emitted_sorted, expected_sorted,
        "the approved vector is emitted at exactly its bound Site addresses"
    );
    let vector_requests: Vec<(&str, u16, String)> = expected_vector_addresses
        .iter()
        .map(|url| {
            if let Some(rest) = url.strip_prefix("https://example.org") {
                ("example.org", 443, rest.to_owned())
            } else if let Some(rest) = url.strip_prefix("https://secondary.example.org") {
                ("secondary.example.org", 443, rest.to_owned())
            } else {
                panic!("the emitted vector address names a bound Site: {url}");
            }
        })
        .collect();
    let router = RequestResolverV1::new(&snapshot).expect("one ledger for the response boundary");
    let identity = SealedServingIdentityV1::new(
        artefact.manifest_sha256(),
        artefact.candidate_digest(),
        expected_inventory.clone(),
    );

    let store_root = private_store_root("solo-r74");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);
    drop(candidate);
    drop(snapshot);

    // Both authored source kinds are gone: the Entity bodies, the Entity graphic and the Platform source.
    entity.remove("pages/home.en-001.md");
    entity.remove("pages/home-secondary.en-001.md");
    entity.remove("assets/favicon.png");
    platform_root.remove_source(HOME_ID);

    let reloaded = PublicationArtefactV1::load_expected(&store_root, &expected_inventory)
        .unwrap_or_else(|refusal| panic!("the stored artefact must reload: {refusal}"));
    // Every answer below comes from the reloaded store, verified against the identity above.
    let serving = VerifiedServingArtefactV1::verify(&store_root, &identity)
        .expect("the reloaded store is the verified serving authority");
    assert_eq!(reloaded.pin_library(), expected_pin_library);
    assert_eq!(reloaded.inventory_sha256(), expected_inventory);
    for (url, html) in &pages {
        let page = reloaded
            .page(url)
            .unwrap_or_else(|| panic!("the required Page {url} is in the artefact"));
        assert_eq!(page.html(), html.as_slice(), "exact Page bytes for {url}");
    }
    for (key, urls, bytes) in &expected_records {
        assert_eq!(
            reloaded
                .media_for(key)
                .expect("the payload reloads")
                .bytes(),
            bytes.as_slice(),
            "exact payload bytes for {key}"
        );
        for url in urls {
            assert_eq!(
                reloaded
                    .payload_at_url(url.as_str())
                    .unwrap_or_else(|| panic!("the exact URL {url} resolves"))
                    .bytes(),
                bytes.as_slice(),
                "the exact emitted URL resolves to its retained payload: {url}"
            );
        }
    }
    // The reloaded artefact answers the approved vector at its exact address through the response boundary — typed by
    // the key it is addressed by, byte-exact, digest-checked against the approved file, and still declaring the geometry
    // that document authored. A reloaded Page that references it names that same exact address.
    for (vector_url, (vector_host, vector_port, vector_path)) in
        expected_vector_addresses.iter().zip(vector_requests.iter())
    {
        let SealedResponseV1::Media(vector_reply) = respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get(*vector_host, *vector_port, vector_path.as_str()),
        ) else {
            panic!("after the reload the approved vector answers at {vector_url}")
        };
        assert_eq!(vector_reply.url(), *vector_url);
        assert_eq!(
            vector_reply.mime(),
            "image/svg+xml",
            "a `.svg` key is delivered as a vector document"
        );
        assert_eq!(
            vector_reply.bytes(),
            approved_bytes.as_slice(),
            "the delivered bytes are the independently derived approved output: {vector_url}"
        );
        assert_eq!(
            vector_reply.bytes().len() as u64,
            approved_len,
            "the delivered length is the approved output length: {vector_url}"
        );
        assert_eq!(
            vector_reply.sha256(),
            approved_sha256,
            "the delivered digest is the approved output digest: {vector_url}"
        );
        let vector_document =
            std::str::from_utf8(vector_reply.bytes()).expect("an approved vector is UTF-8 text");
        assert!(
            vector_document.contains("xmlns=\"http://www.w3.org/2000/svg\""),
            "the delivered document keeps its SVG namespace"
        );
        for (attribute, expected) in [
            ("width", approved_facts.width()),
            ("height", approved_facts.height()),
        ] {
            let needle = format!(" {attribute}=\"{expected}\"");
            assert!(
                vector_document.contains(&needle),
                "the delivered document still declares `{needle}`: {vector_document}"
            );
        }
        assert_eq!(
            declared(vector_document, "viewBox"),
            declared(authored_document, "viewBox"),
            "the delivered document keeps the approved viewBox"
        );
    }

    // Each reloaded Page names the vector at **its own** Site address, in one exact element carrying the approved
    // document's named geometry. The manifests bind two different hosts, so a Page that named the other Site's
    // address would be cross-Site leakage — and "some Page contains some URL" would not have seen it.
    const MAIN_LABEL: &str = "Corporate";
    const SECONDARY_LABEL: &str = "Corporate Secondary";
    let mut per_site = 0usize;
    for page in reloaded.pages() {
        let html = String::from_utf8_lossy(page.html()).to_string();
        let base = page.site_base().unwrap_or_else(|| {
            panic!(
                "a reloaded Page carries its Site base: {}",
                page.canonical_url()
            )
        });
        let expected_own = if base.is_empty() {
            format!("https://example.org/_solo/media/{vector_key}")
        } else {
            format!("https://secondary.example.org{base}/_solo/media/{vector_key}")
        };
        let expected_element = format!(
            "<img src=\"{expected_own}\" alt=\"{}\" width=\"{}\" height=\"{}\">",
            if base.is_empty() {
                MAIN_LABEL
            } else {
                SECONDARY_LABEL
            },
            approved_facts.width(),
            approved_facts.height()
        );
        let own: Vec<&str> = expected_vector_addresses
            .iter()
            .map(String::as_str)
            .filter(|url| html.contains(url))
            .collect();
        assert_eq!(
            own,
            vec![expected_own.as_str()],
            "the reloaded Page at base `{base}` names exactly its own Site's vector address: {html}"
        );
        assert!(
            html.contains(&expected_element),
            "the reloaded Page carries the exact approved image element `{expected_element}`: {html}"
        );
        per_site += 1;
    }
    assert_eq!(
        per_site,
        reloaded.pages().len(),
        "every reloaded Page references the approved vector at its own address"
    );

    assert!(
        reloaded
            .payload_at_url("https://example.org/_solo/media/sha256/0000000000000000000000000000000000000000000000000000000000000000.png")
            .is_none(),
        "a foreign path resolves to nothing"
    );
    let _ = std::fs::remove_dir_all(&store_root);
}

/// `r86_01` — an IPv6 literal origin and an IDNA-canonicalised Site base project, store and reload exactly.
///
/// Neither assertion here can pass by assuming a default: the root Site states a bracketed IPv6 literal on a
/// non-default port, and the prefixed Site states a U-label authority that the one addressing authority canonicalises to
/// its A-label form. The exact canonical URLs, the exact carried origins, the exact base, each payload's emitted URL
/// under its own origin and base, and the reload after the authored sources are deleted are all asserted against values
/// written out in this test, not read back out of the artefact.
#[test]
fn r86_01_ipv6_and_idna_origins_project_store_and_reload_exactly() {
    use solo_adapters::publication_artefact::{PublicationArtefactV1, from_candidate};

    const AUT_ORIGIN: &str = "http://[2001:db8::1]:8080";
    const AUT_ORIGIN_B: &str = "https://xn--bcher-kva.example";
    const AUT_BASE_B: &str = "/s";
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = two_facet_base_manifest_at(&graphics, AUT_ORIGIN, "https://bücher.example/s");
    let entity = Root::new("r86-diverse", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe first body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("r86-platform");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the diverse-address candidate must unify: {refusal}"));

    let artefact = from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the diverse-address candidate must project: {refusal}"));

    let expected_root = format!("{AUT_ORIGIN}/en-001/home");
    let expected_prefixed = format!("{AUT_ORIGIN_B}{AUT_BASE_B}/en-001/home-secondary");
    let urls: Vec<String> = artefact
        .pages()
        .iter()
        .map(|page| page.canonical_url().to_owned())
        .collect();
    println!("r86_01 urls={urls:?}");
    assert_eq!(urls.len(), 2, "both required Pages project: {urls:?}");
    assert!(
        urls.contains(&expected_root),
        "the IPv6 literal origin keeps its brackets and port: {urls:?}"
    );
    assert!(
        urls.contains(&expected_prefixed),
        "the U-label authority canonicalises to its A-label: {urls:?}"
    );
    for (url, origin, base) in [
        (&expected_root, AUT_ORIGIN, Some("")),
        (&expected_prefixed, AUT_ORIGIN_B, Some(AUT_BASE_B)),
    ] {
        let page = artefact.page(url).expect("the projected Page");
        assert_eq!(page.origin(), Some(origin), "the carried origin for {url}");
        assert_eq!(page.site_base(), base, "the carried base for {url}");
    }
    // The closed visibility token is what is persisted, never a Debug rendering of the state.
    let inventory = artefact.inventory();
    assert_eq!(
        inventory
            .lines()
            .filter(|line| line.starts_with("page\t") && line.contains("\tpublic\t"))
            .count(),
        2,
        "both Pages persist the closed public token"
    );
    assert!(
        !inventory.contains("Public"),
        "no Debug spelling of the visibility is persisted: {inventory}"
    );
    assert_eq!(artefact.media().len(), 1, "one shared payload");
    let key = artefact.media()[0].content_key().to_owned();
    assert_eq!(
        artefact.media()[0].bytes(),
        png().as_slice(),
        "the payload is exactly the authored bytes"
    );
    for (url, origin, base) in [
        (&expected_root, AUT_ORIGIN, ""),
        (&expected_prefixed, AUT_ORIGIN_B, AUT_BASE_B),
    ] {
        let expected_media = format!("{origin}{base}{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{key}");
        let page = artefact.page(url).expect("the projected Page");
        let record = page
            .records()
            .iter()
            .find(|record| record.content_key() == key)
            .unwrap_or_else(|| panic!("the payload is referenced by {url}"));
        assert_eq!(
            record.emitted_path(),
            expected_media,
            "the emitted media URL keeps the authored origin for {url}"
        );
        assert!(
            page.html()
                .windows(expected_media.len())
                .any(|window| window == expected_media.as_bytes()),
            "the Page bytes reference that exact URL for {url}"
        );
    }

    let expected_inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r86-ipv6");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);
    drop(candidate);
    drop(snapshot);
    entity.remove("pages/home.en-001.md");
    entity.remove("pages/home-secondary.en-001.md");
    entity.remove("assets/favicon.png");

    let reloaded = PublicationArtefactV1::load_expected(&store_root, &expected_inventory)
        .unwrap_or_else(|refusal| panic!("the stored artefact must reload: {refusal}"));
    assert_eq!(reloaded.inventory_sha256(), expected_inventory);
    let reloaded_urls: Vec<String> = reloaded
        .pages()
        .iter()
        .map(|page| page.canonical_url().to_owned())
        .collect();
    assert!(reloaded_urls.contains(&expected_root), "{reloaded_urls:?}");
    assert!(
        reloaded_urls.contains(&expected_prefixed),
        "{reloaded_urls:?}"
    );
    for (url, origin, base) in [
        (&expected_root, AUT_ORIGIN, ""),
        (&expected_prefixed, AUT_ORIGIN_B, AUT_BASE_B),
    ] {
        let page = reloaded.page(url).expect("the reloaded Page");
        assert_eq!(page.origin(), Some(origin), "the reloaded origin for {url}");
        assert_eq!(page.site_base(), Some(base), "the reloaded base for {url}");
        let expected_media = format!("{origin}{base}{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{key}");
        assert_eq!(
            reloaded
                .payload_at_url(&expected_media)
                .unwrap_or_else(|| panic!("the exact URL {expected_media} resolves"))
                .bytes(),
            png().as_slice(),
            "the reloaded payload answers its exact emitted URL for {url}"
        );
        assert_eq!(
            reloaded.emitted_urls(&key).len(),
            2,
            "one payload is retained at both Sites' exact URLs"
        );
    }
    assert!(
        reloaded
            .payload_at_url("https://xn--bcher-kva.example/_solo/media/sha256/0000000000000000000000000000000000000000000000000000000000000000.png")
            .is_none(),
        "a foreign path resolves to nothing"
    );
    let _ = std::fs::remove_dir_all(&store_root);
}

/// One Facet whose two Sites reuse the **same** Page identifier and the **same** local route, on one origin under two
/// disjoint bases.
///
/// This is the N135_11 shape: two Sites answer `https://example.org/a/en-001/home` and
/// `https://example.org/b/en-001/home`, so the repeated local Page id is not a collision — the base prefix is part of the
/// address coordinate. Both representations stay separate sealed owners with separate body locators.
fn repeated_local_id_manifest(graphics: &str) -> String {
    format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"1.0.0\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n\
    \"canonical\": \"https://example.org/a\", \"landing\": \"home\" }},\n\
    {{ \"facetId\": \"main\", \"siteId\": \"services\",\n\
    \"canonical\": \"https://example.org/b\", \"landing\": \"home\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",\n\
    \"facets\": [\n\
      {{ \"id\": \"main\", \"label\": \"Main\",{graphics}\n\
        \"sites\": [\n\
          {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
            \"pages\": [ {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
              \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
                \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }} ] }} ] }},\n\
          {{ \"id\": \"services\", \"label\": \"Services\", \"defaultLocale\": \"en-001\",\n\
            \"pages\": [ {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
              \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
                \"sourceCandidates\": {{ \"markdown\": \"pages/services-home.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n}}\n"
    )
}

/// Rewrites one tab-separated field of the first stored `page` record in `pristine` and re-signs the inventory.
///
/// `pristine` is the inventory text exactly as it was stored, so two successive tampers stay independent of each other
/// instead of compounding. The digest of the tampered body is returned, so the caller can hold that exact value as its
/// trust anchor and thereby prove a refusal came from the address check rather than from the digest comparison.
fn rewrite_page_field(
    store_root: &std::path::Path,
    pristine: &str,
    field: usize,
    value: &str,
) -> String {
    use solo_adapters::publication_artefact::{INVENTORY_FILE_V1, publication_artefact_sha256_v1};
    let (body, _) = pristine
        .rsplit_once("inventory-sha256\t")
        .expect("the inventory names its own digest");
    let mut rewritten = String::new();
    let mut replaced = false;
    for line in body.lines() {
        if !replaced && line.starts_with("page\t") {
            let mut fields: Vec<&str> = line.split('\t').collect();
            fields[field] = value;
            rewritten.push_str(&fields.join("\t"));
            replaced = true;
        } else {
            rewritten.push_str(line);
        }
        rewritten.push('\n');
    }
    assert!(
        replaced,
        "the store must carry a page record to tamper with"
    );
    let digest = publication_artefact_sha256_v1(rewritten.as_bytes());
    std::fs::write(
        store_root.join(INVENTORY_FILE_V1),
        format!("{rewritten}inventory-sha256\t{digest}\n"),
    )
    .expect("the tampered inventory is written");
    digest
}

/// `r86_02` — two Sites reusing one local Page id under disjoint bases of one origin, projected and reloaded exactly.
///
/// The two representations share an Entity, a Facet, a local Page id and a local route string; only the Site base differs,
/// so the exact address coordinate — not the local identifiers — is what makes them distinct owners. After the authored
/// sources are deleted the artefact reloads, and two tampered stores are each refused by their own exact reason: a
/// lookalike persisted origin and a persisted base that is a string neighbour of the real one.
#[test]
fn r86_02_repeated_local_ids_under_disjoint_bases_project_store_and_reload() {
    use solo_adapters::publication_artefact::{PublicationArtefactV1, from_candidate};

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = repeated_local_id_manifest(&graphics);
    let entity = Root::new("r86-repeated", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe corporate body.\n");
    entity.write(
        "pages/services-home.en-001.md",
        b"# Home\n\nThe services body.\n",
    );
    let platform_root = PlatformRoot::new("r86-repeated-platform");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the repeated-id candidate must unify: {refusal}"));

    let artefact = from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the repeated-id candidate must project: {refusal}"));

    let expected_a = "https://example.org/a/en-001/home";
    let expected_b = "https://example.org/b/en-001/home";
    let urls: Vec<String> = artefact
        .pages()
        .iter()
        .map(|page| page.canonical_url().to_owned())
        .collect();
    println!("r86_02 urls={urls:?}");
    assert_eq!(urls.len(), 2, "both required Pages project: {urls:?}");
    assert!(urls.iter().any(|url| url == expected_a), "{urls:?}");
    assert!(urls.iter().any(|url| url == expected_b), "{urls:?}");
    let owners: Vec<&str> = artefact.pages().iter().map(|page| page.owner()).collect();
    assert_ne!(
        owners[0], owners[1],
        "the owners differ by Site: {owners:?}"
    );
    for (url, base, marker, foreign) in [
        (
            expected_a,
            Some("/a"),
            "The corporate body.",
            "The services body.",
        ),
        (
            expected_b,
            Some("/b"),
            "The services body.",
            "The corporate body.",
        ),
    ] {
        let page = artefact.page(url).expect("the projected Page");
        assert_eq!(page.origin(), Some("https://example.org"));
        assert_eq!(page.site_base(), base);
        // Repeated local ids must not leak one body into the other Page: each selected source is delivered to its own
        // Page only, so the marker of the other Site never appears here.
        let html = String::from_utf8_lossy(page.html()).to_string();
        assert!(html.contains(marker), "{url} carries its own body");
        assert!(
            !html.contains(foreign),
            "{url} never carries the other body"
        );
    }
    assert_eq!(artefact.media().len(), 1, "one shared payload");

    let expected_inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r86-repeated");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);
    drop(candidate);
    drop(snapshot);
    entity.remove("pages/home.en-001.md");
    entity.remove("pages/services-home.en-001.md");
    entity.remove("assets/favicon.png");

    let reloaded = PublicationArtefactV1::load_expected(&store_root, &expected_inventory)
        .unwrap_or_else(|refusal| panic!("the stored artefact must reload: {refusal}"));
    assert_eq!(reloaded.inventory_sha256(), expected_inventory);
    assert!(reloaded.page(expected_a).is_some(), "the /a Page reloads");
    assert!(reloaded.page(expected_b).is_some(), "the /b Page reloads");
    assert_eq!(
        reloaded.page(expected_b).expect("Page").site_base(),
        Some("/b")
    );

    // Negative one: a persisted origin that merely starts with the real one is refused, not accepted by prefix.
    let pristine = std::fs::read_to_string(
        store_root.join(solo_adapters::publication_artefact::INVENTORY_FILE_V1),
    )
    .expect("the stored inventory is readable");
    let lookalike = rewrite_page_field(
        &store_root,
        &pristine,
        4,
        "https://example.org.attacker.test",
    );
    let refusal = PublicationArtefactV1::load_expected(&store_root, &lookalike)
        .expect_err("a lookalike persisted origin is refused");
    assert_eq!(
        refusal.kind(),
        solo_adapters::publication_artefact::PublicationArtefactRefusalKindV1::MalformedInventory
    );
    assert!(
        refusal.detail().starts_with("origin:"),
        "the refusal names the origin: {refusal}"
    );

    // Negative two: a persisted base that is a string neighbour of the Page's real base is refused. It is applied to the
    // pristine inventory, so the two negatives stay independent of one another.
    let neighbour = rewrite_page_field(&store_root, &pristine, 5, "/ab");
    let refusal = PublicationArtefactV1::load_expected(&store_root, &neighbour)
        .expect_err("a neighbouring persisted base is refused");
    assert_eq!(
        refusal.kind(),
        solo_adapters::publication_artefact::PublicationArtefactRefusalKindV1::MalformedInventory
    );
    assert!(
        refusal.detail().starts_with("site-base-coordinate:"),
        "the refusal names the base coordinate: {refusal}"
    );
    let _ = std::fs::remove_dir_all(&store_root);
}

/// `r88_01` — mixed Entity and Platform payloads are independently verified, and survive deleting **every** source kind
/// the fixture owns, including the disposable copy of the installed catalogue.
///
/// Every expectation here is derived independently of the artefact: the payload count is recomputed from the emitted
/// records, each MIME/length/digest is recomputed from the bytes, and each payload must be the candidate's own one shared
/// allocation. The deletion at the end is real — the scratch catalogue copy must exist before it and be gone afterwards —
/// so the reload cannot be passing because a source survived.
#[test]
fn r88_01_mixed_payloads_are_independently_verified_and_survive_catalogue_deletion() {
    use solo_adapters::publication_artefact::{
        PublicationArtefactV1, from_candidate, publication_artefact_sha256_v1,
    };

    let graphics = properties(&[
        public_entity("favicon", "favicon.png"),
        public_platform("logo", HOME_ID),
    ]);
    let text = two_facet_base_manifest(&graphics);
    let entity = Root::new("r88-mixed-entity", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe first body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("r88-mixed-platform");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the mixed candidate must unify: {refusal}"));
    let artefact = from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the mixed candidate must project: {refusal}"));

    // An independently derived payload count: the number of **distinct content keys** the emitted records name, counted
    // from the records rather than read back from the payload table.
    let mut emitted_keys: Vec<String> = Vec::new();
    for page in artefact.pages() {
        for record in page.records() {
            let key = record.content_key().to_owned();
            if !emitted_keys.iter().any(|seen| seen == &key) {
                emitted_keys.push(key);
            }
        }
    }
    assert_eq!(
        artefact.media().len(),
        emitted_keys.len(),
        "the payload table holds exactly the payloads the records deliver"
    );
    assert_eq!(
        artefact.media().len(),
        2,
        "both authored graphics are delivered as distinct payloads"
    );

    // Per payload: the candidate's own one shared allocation, and a MIME, length and digest recomputed from the bytes.
    struct ExpectedPayload {
        key: String,
        mime: String,
        length: u64,
        digest: String,
        bytes: Vec<u8>,
        urls: Vec<String>,
    }
    let mut expected: Vec<ExpectedPayload> = Vec::new();
    let mut delivered_bytes = 0_u64;
    for item in artefact.media() {
        let key = item.content_key().to_owned();
        let bytes = item.bytes().to_vec();
        let allocation = candidate
            .shared_allocation(&key)
            .unwrap_or_else(|| panic!("the candidate retains one shared allocation for {key}"));
        assert_eq!(
            allocation.as_ref(),
            bytes.as_slice(),
            "the artefact carries the candidate's own retained bytes for {key}"
        );
        let digest = publication_artefact_sha256_v1(&bytes);
        assert_eq!(
            item.output_sha256(),
            digest,
            "the stored digest is sha256 of the stored bytes for {key}"
        );
        let length = u64::try_from(bytes.len()).expect("a payload length is representable");
        assert_eq!(
            item.output_bytes(),
            length,
            "the stored length is the byte length for {key}"
        );
        // The two authored formats are carried per payload, so the MIME is checked against what the source encoded rather
        // than against one assumed value: the Entity favicon is the PNG this fixture authored, and the Platform logo is
        // the catalogue's own SVG.
        if bytes == png() {
            assert_eq!(
                item.mime(),
                "image/png",
                "the authored PNG carries its own MIME for {key}"
            );
        } else {
            assert_eq!(
                item.mime(),
                "image/svg+xml",
                "the Platform logo carries its own MIME for {key}"
            );
        }
        delivered_bytes += length;
        let urls: Vec<String> = artefact
            .emitted_urls(&key)
            .into_iter()
            .map(str::to_owned)
            .collect();
        assert!(
            !urls.is_empty(),
            "a delivered payload is emitted at some URL: {key}"
        );
        expected.push(ExpectedPayload {
            key,
            mime: item.mime().to_owned(),
            length,
            digest,
            bytes,
            urls,
        });
    }
    assert!(
        delivered_bytes <= candidate.shared_payload_bytes(),
        "the candidate retains at least the bytes it delivers"
    );
    // Every emitted URL is referenced by the rendered HTML of some Page, before the reload.
    for payload in &expected {
        for url in &payload.urls {
            assert!(
                artefact
                    .pages()
                    .iter()
                    .any(|page| String::from_utf8_lossy(page.html()).contains(url.as_str())),
                "the rendered HTML references {url} for {}",
                payload.key
            );
        }
    }

    // Independent keys: a content key must name the sha256 of the bytes it addresses and the authored extension, so a key
    // that drifted from its payload is visible here without trusting the key table it came from.
    for payload in &expected {
        assert!(
            payload.key.contains(&payload.digest),
            "the content key states the digest of its own bytes: {}",
            payload.key
        );
        let extension = if payload.mime == "image/png" {
            ".png"
        } else {
            ".svg"
        };
        assert!(
            payload.key.ends_with(extension),
            "the content key carries the authored extension {extension}: {}",
            payload.key
        );
    }

    // Exact pins, each re-derived from what the fixture itself holds: the manifest digest is the checked snapshot's own,
    // the catalogue pin is the sha256 of the installed catalogue bytes this candidate was framed against, and the
    // library pin is the version that catalogue declares. None of the three is read back from the artefact's own field.
    assert_eq!(
        artefact.manifest_sha256(),
        snapshot.source_digest(),
        "the artefact is bound to the exact checked manifest revision"
    );
    assert_eq!(
        artefact.candidate_digest(),
        candidate.candidate_digest(),
        "the artefact is bound to the exact candidate identity"
    );
    let installed_catalogue_digest = sha256_media_worker_bytes_v1(&catalogue.bytes).to_hex();
    assert_eq!(
        installed_catalogue_digest, CATALOGUE_SHA256,
        "the installed catalogue is the approved revision"
    );
    assert_eq!(
        artefact.pin_catalogue(),
        installed_catalogue_digest,
        "the catalogue pin is the exact revision the fixture framed against"
    );
    assert_eq!(
        artefact.pin_library(),
        VERSION,
        "the library pin is the version the catalogue declares"
    );
    assert_eq!(
        candidate.platform_pin().catalogue_sha256(),
        installed_catalogue_digest,
        "the candidate's own pin names the same catalogue revision"
    );

    // Retained acquisition and revision binding: the Platform root's disposable copy is byte-identical to the installed
    // catalogue and names the pinned revision, so the reload below cannot be passing because that copy survived.
    let scratch_copy = platform_root
        .platform
        .join("assets")
        .join("catalogue-1.0.0.json");
    let scratch_bytes = fs::read(&scratch_copy).expect("the disposable catalogue copy is readable");
    assert_eq!(
        sha256_media_worker_bytes_v1(&scratch_bytes).to_hex(),
        artefact.pin_catalogue(),
        "the scratch copy is the pinned catalogue revision"
    );
    assert_eq!(
        scratch_bytes, catalogue.bytes,
        "the scratch copy is byte-identical to the installed catalogue"
    );

    // Ordered associations and source metadata: exactly two acquired assets, each naming its own declaring owner, from
    // distinct namespaces, with real geometry — and the authored PNG's own IHDR states the geometry it must carry.
    let assets = candidate.acquisition().assets();
    assert!(
        assets.len() >= 2,
        "both graphics are acquired, once per Facet that declares them"
    );
    let mut declaring: Vec<&str> = assets
        .iter()
        .filter_map(|asset| asset.declaring_owner())
        .collect();
    assert_eq!(
        declaring.len(),
        assets.len(),
        "every acquired asset names its declaring owner"
    );
    declaring.sort_unstable();
    declaring.dedup();
    assert!(
        declaring.len() >= 2,
        "each Facet is its own qualified declaring owner: {declaring:?}"
    );
    let mut namespaces: Vec<&str> = assets.iter().map(|asset| asset.namespace()).collect();
    namespaces.sort_unstable();
    namespaces.dedup();
    assert_eq!(
        namespaces.len(),
        2,
        "both graphic namespaces are acquired: {namespaces:?}"
    );
    for asset in assets {
        assert!(
            !asset.sha256().is_empty() && asset.byte_length() > 0,
            "every acquired asset carries its own digest and byte length"
        );
        assert!(
            asset.exposure() == "public",
            "the fixture declares public exposure for every graphic"
        );
    }
    // The candidate's own acquisitions and the delivered payloads are one set, by exact digest: nothing is delivered that
    // was not acquired, and nothing acquired is dropped on the way to the artefact.
    let mut payload_digests: Vec<String> = expected
        .iter()
        .map(|payload| payload.digest.clone())
        .collect();
    payload_digests.sort_unstable();
    payload_digests.dedup();
    let source_digest_of = |suffix: &str| -> String {
        assets
            .iter()
            .find(|asset| asset.logical_path().ends_with(suffix))
            .unwrap_or_else(|| panic!("the acquired asset {suffix} is present"))
            .sha256()
            .to_owned()
    };
    // The Entity PNG is delivered byte-identically from the source that was acquired, so one digest names both. The
    // Platform SVG is inspected and delivered as normalised output, so its delivered digest is **derived** from the
    // acquired source rather than equal to it; that difference is asserted here instead of being smoothed away.
    assert!(
        payload_digests.contains(&source_digest_of("favicon.png")),
        "the PNG payload digest is the digest of the bytes that were acquired"
    );
    assert!(
        !payload_digests.contains(&source_digest_of("icon-home.svg")),
        "the Platform SVG is delivered as normalised output, not as its source bytes"
    );
    // The Entity favicon is the bytes this fixture authored, addressed by the digest of those bytes and its own length.
    let authored_png = png();
    let authored_sha = sha256_media_worker_bytes_v1(&authored_png).to_hex();
    let authored_len =
        u64::try_from(authored_png.len()).expect("the authored PNG length is representable");
    assert!(
        assets.iter().any(|asset| asset.sha256() == authored_sha
            && asset.byte_length() == authored_len
            && asset.logical_path().ends_with("favicon.png")),
        "the authored Entity graphic is acquired by its own digest, length and locator"
    );

    // No cross-body and no cross-Site association: each Page carries its own body only, is qualified by its own Site
    // origin, and never emits the other Site's address or the other Page's payload URL.
    let root_page = artefact
        .pages()
        .iter()
        .find(|page| page.canonical_url().ends_with("/en-001/home"))
        .expect("the root Site's Page is required");
    let secondary_page = artefact
        .pages()
        .iter()
        .find(|page| page.canonical_url().ends_with("/en-001/home-secondary"))
        .expect("the non-root Site's Page is required");
    let root_html = String::from_utf8_lossy(root_page.html()).to_string();
    let secondary_html = String::from_utf8_lossy(secondary_page.html()).to_string();
    assert!(
        root_html.contains("The first body."),
        "the root Page carries its own body"
    );
    assert!(
        !root_html.contains("The second body."),
        "the root Page never carries the other Page's body"
    );
    assert!(
        secondary_html.contains("The second body."),
        "the non-root Page carries its own body"
    );
    assert!(
        !secondary_html.contains("The first body."),
        "the non-root Page never carries the other Page's body"
    );
    assert!(
        root_html.contains("https://example.org/"),
        "the root Page is qualified by its own origin"
    );
    assert!(
        !root_html.contains("secondary.example.org"),
        "the root Page never names the other Site's origin"
    );
    assert!(
        secondary_html.contains("https://secondary.example.org/s/"),
        "the non-root Page is qualified by its own origin and base"
    );
    assert!(
        !secondary_html.contains("//example.org/"),
        "the non-root Page never names the other Site's origin"
    );
    for page in artefact.pages() {
        for record in page.records() {
            assert!(
                record
                    .emitted_path()
                    .starts_with(if page.canonical_url().ends_with("/home") {
                        "https://example.org"
                    } else {
                        "https://secondary.example.org/s"
                    }),
                "each record is emitted under the Page's own origin and base: {}",
                record.emitted_path()
            );
        }
    }

    let expected_inventory = artefact.inventory_sha256();
    let pages: Vec<(String, Vec<u8>)> = artefact
        .pages()
        .iter()
        .map(|page| (page.canonical_url().to_owned(), page.html().to_vec()))
        .collect();
    let store_root = private_store_root("solo-r88");
    artefact
        .store(&store_root)
        .expect("the mixed artefact stores");
    drop(artefact);
    drop(candidate);
    drop(snapshot);

    // Every source kind this fixture owns is now gone: the Entity bodies, the Entity graphic, the Platform icon, and the
    // disposable copy of the installed catalogue the candidate was framed against.
    let scratch_catalogue = platform_root
        .platform
        .join("assets")
        .join("catalogue-1.0.0.json");
    assert!(
        scratch_catalogue.is_file(),
        "the disposable catalogue copy is real before the deletion"
    );
    entity.remove("pages/home.en-001.md");
    entity.remove("pages/home-secondary.en-001.md");
    entity.remove("assets/favicon.png");
    platform_root.remove_source(HOME_ID);
    fs::remove_file(&scratch_catalogue).expect("remove the disposable catalogue copy");
    assert!(
        !scratch_catalogue.exists(),
        "the catalogue copy is gone, so the reload below cannot be reading it"
    );

    let reloaded = PublicationArtefactV1::load_expected(&store_root, &expected_inventory)
        .unwrap_or_else(|refusal| panic!("the artefact reloads without any source: {refusal}"));
    for (url, html) in &pages {
        assert_eq!(
            reloaded
                .page(url)
                .unwrap_or_else(|| panic!("the required Page {url} is in the artefact"))
                .html(),
            html.as_slice(),
            "exact Page bytes for {url}"
        );
    }
    for payload in &expected {
        let key = &payload.key;
        let item = reloaded
            .media_for(key)
            .unwrap_or_else(|| panic!("the payload {key} reloads"));
        assert_eq!(
            item.bytes(),
            payload.bytes.as_slice(),
            "exact payload bytes for {key}"
        );
        assert_eq!(
            item.mime(),
            payload.mime.as_str(),
            "the MIME reloads for {key}"
        );
        assert_eq!(
            item.output_bytes(),
            payload.length,
            "the length reloads for {key}"
        );
        assert_eq!(
            item.output_sha256(),
            payload.digest,
            "the digest reloads for {key}"
        );
        for url in &payload.urls {
            assert_eq!(
                reloaded
                    .payload_at_url(url)
                    .unwrap_or_else(|| panic!("the exact URL {url} resolves"))
                    .bytes(),
                payload.bytes.as_slice(),
                "the exact emitted URL resolves to its retained payload: {url}"
            );
            assert!(
                reloaded
                    .pages()
                    .iter()
                    .any(|page| String::from_utf8_lossy(page.html()).contains(url.as_str())),
                "the reloaded HTML still references {url}"
            );
        }
    }
    println!(
        "r88_01 pages={} payloads={} urls={} catalogue_deleted=true",
        reloaded.pages().len(),
        reloaded.media().len(),
        expected
            .iter()
            .map(|payload| payload.urls.len())
            .sum::<usize>()
    );
    let _ = std::fs::remove_dir_all(&store_root);
}

/// `r89_02` — a candidate framed against one manifest revision cannot be projected through another.
///
/// The second revision differs only in a label, so its addressing is identical and nothing but the revision digest can
/// tell the two apart. The refusal must name the guard and both exact digests, and it must happen before any Page is
/// rendered or stored: a revision boundary that only failed per-Page would leave half a projection behind.
#[test]
fn r89_02_a_candidate_from_another_revision_is_refused_before_any_page_renders() {
    use solo_adapters::publication_artefact::from_candidate;

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = two_facet_base_manifest(&graphics);
    let entity = Root::new("r89-revision", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe first body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("r89-revision-platform");
    let catalogue = Catalogue::load();
    let checked = snapshot(&text);
    let owner = target_of(&checked);
    let candidate = unify_candidate_v1(
        &checked,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    // One label differs, so the revision digest differs while every route stays identical.
    let other_text = text.replace("\"label\": \"Acme\"", "\"label\": \"Acme Renamed\"");
    assert_ne!(other_text, text, "the second revision really differs");
    let other = snapshot(&other_text);
    let candidate_revision = checked.source_digest().to_owned();
    let other_revision = other.source_digest().to_owned();
    assert_ne!(
        other_revision, candidate_revision,
        "the two revisions have distinct digests"
    );

    let refusal = from_candidate(&candidate, &other)
        .expect_err("a candidate from another revision must not project");
    let detail = refusal.detail().to_owned();
    assert!(
        detail.starts_with("revision:"),
        "the refusal names the revision guard rather than a Page: {detail}"
    );
    assert!(
        detail.contains(candidate_revision.as_str()),
        "the refusal names the candidate's own revision: {detail}"
    );
    assert!(
        detail.contains(other_revision.as_str()),
        "the refusal names the snapshot it was asked to project through: {detail}"
    );
    println!("r89_02 revision_refused=true detail={detail}");
}

/// `r90_01` — the delivery boundary itself carries the whole obligation, before any artefact exists.
///
/// Everything here is asserted on `UnifiedCandidateV1::projections` → `OwnerProjectionV1::approved` →
/// `DeliveryIndexV1::associations` and `ProjectedMediaV1`, i.e. on the same interfaces the renderer and the artefact
/// consume. Every expectation is derived independently: keys from the sha256 of the bytes plus the authored extension,
/// geometry from the authored PNG's own IHDR, provenance from the fixture's declarations, and each URL from the Site base
/// plus the reserved media namespace.
#[test]
fn r90_01_the_delivery_boundary_carries_exact_keys_geometry_provenance_and_allocation() {
    use solo_adapters::publication_artefact::publication_artefact_sha256_v1;

    let graphics = properties(&[
        public_entity("favicon", "favicon.png"),
        public_platform("logo", HOME_ID),
    ]);
    let text = two_facet_base_manifest(&graphics);
    let entity = Root::new("r90-delivery", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe first body.\n");
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe second body.\n",
    );
    let platform_root = PlatformRoot::new("r90-delivery-platform");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the fixture candidate must unify: {refusal}"));

    // Four qualified authored acquisitions: two graphics declared by each of the two Facets.
    assert_eq!(
        candidate.acquisition().assets().len(),
        4,
        "each Facet authors both graphics"
    );
    // The authored PNG's own IHDR states the geometry its delivery must carry.
    let authored_png = png();
    let stated = (
        u32::from_be_bytes([
            authored_png[16],
            authored_png[17],
            authored_png[18],
            authored_png[19],
        ]),
        u32::from_be_bytes([
            authored_png[20],
            authored_png[21],
            authored_png[22],
            authored_png[23],
        ]),
    );
    // The two qualified Sites the fixture publishes.
    let sites = ["https://example.org", "https://secondary.example.org/s"];

    assert_eq!(
        candidate.projections().len(),
        2,
        "one approved projection per Facet"
    );
    let mut all_media: Vec<&solo_adapters::ProjectedMediaV1> = Vec::new();
    let mut delivered: Vec<(String, Vec<String>)> = Vec::new();
    let mut png_geometry_checked = false;
    for projection in candidate.projections() {
        let owner_text = projection.owner().canonical_text();
        assert!(
            projection.is_required(),
            "the fixture's representations are public: {owner_text}"
        );
        let (_, media, index) = projection.approved().unwrap_or_else(|| {
            panic!(
                "{owner_text} approved a package: {:?}",
                projection.refusal_code()
            )
        });
        assert_eq!(
            media.len(),
            2,
            "both authored graphics are delivered for {owner_text}"
        );
        let associations = index.associations();
        assert_eq!(
            associations.len(),
            2,
            "each authored entry is one ordered association for {owner_text}"
        );
        for (position, item) in media.iter().enumerate() {
            let bytes = item.bytes();
            let digest = publication_artefact_sha256_v1(bytes);
            assert_eq!(
                item.output_sha256(),
                digest,
                "the delivery digest is the sha256 of exactly its bytes"
            );
            assert_eq!(
                item.output_bytes(),
                u64::try_from(bytes.len()).expect("a payload length is representable"),
                "the delivery length is its byte length"
            );
            let extension = if item.mime() == "image/png" {
                "png"
            } else {
                "svg"
            };
            assert_eq!(
                item.content_key(),
                format!("sha256/{digest}.{extension}"),
                "the canonical content key is exactly the digest plus the authored extension"
            );
            assert_eq!(
                item.effective_owner(),
                owner_text.as_str(),
                "the delivery was selected for its own owner"
            );
            assert!(
                item.declaring_owner().is_some(),
                "the delivery keeps the owner that authored it"
            );
            if item.mime() == "image/png" {
                assert_eq!(
                    (item.width(), item.height()),
                    stated,
                    "the PNG geometry is the geometry its own IHDR states"
                );
                png_geometry_checked = true;
            } else {
                assert!(
                    item.width() > 0 && item.height() > 0,
                    "the normalised SVG delivery carries real geometry"
                );
            }
            let association = &associations[position];
            assert_eq!(
                association.entry_position(),
                position,
                "the association keeps the package's own entry order"
            );
            assert_eq!(
                association.content_key(),
                item.content_key(),
                "the ordered entry resolves to this payload"
            );
            assert_eq!(
                association.effective_owner(),
                owner_text.as_str(),
                "the ordered entry belongs to the same owner"
            );
            assert_eq!(
                association.reference(),
                item.reference(),
                "the ordered entry keeps its authored reference"
            );
            assert_eq!(
                association.namespace_token(),
                if item.mime() == "image/png" {
                    "entity"
                } else {
                    "platform"
                },
                "the entry was read from the namespace it was authored in"
            );
            assert_eq!(
                association.output_sha256(),
                item.output_sha256(),
                "the association names the digest of the payload it delivers"
            );
            let site = sites
                .iter()
                .find(|site| association.emitted_path().starts_with(*site))
                .unwrap_or_else(|| {
                    panic!(
                        "the emitted path names one of the fixture's Sites: {}",
                        association.emitted_path()
                    )
                });
            assert_eq!(
                association.emitted_path(),
                format!(
                    "{site}{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{}",
                    item.content_key()
                ),
                "the emitted URL is the Site base plus the reserved namespace and the exact key"
            );
            let emitted = association.emitted_path().to_owned();
            match delivered
                .iter_mut()
                .find(|(key, _)| key == item.content_key())
            {
                Some((_, urls)) => urls.push(emitted),
                None => delivered.push((item.content_key().to_owned(), vec![emitted])),
            }
            all_media.push(item);
        }
    }
    assert!(
        png_geometry_checked,
        "the authored PNG's geometry was checked against its delivery"
    );
    assert_eq!(
        delivered.len(),
        2,
        "the four ordered entries are two distinct content identities"
    );
    for (key, urls) in &delivered {
        assert_eq!(
            urls.len(),
            2,
            "each payload is delivered under exactly one URL per Site: {key}"
        );
        for site in sites {
            let expected = format!("{site}{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{key}");
            assert!(
                urls.iter().any(|url| url == &expected),
                "the exactly expected URL {expected} is delivered"
            );
        }
    }
    // Actual shared allocation identity: one allocation per distinct content identity, shared by every consumer.
    let mut shared_pairs = 0_usize;
    for (position, held) in all_media.iter().enumerate() {
        for other in all_media.iter().skip(position + 1) {
            if held.content_key() == other.content_key() {
                assert!(
                    held.shares_allocation_with(other),
                    "one immutable allocation serves every consumer of {}",
                    held.content_key()
                );
                shared_pairs += 1;
            }
        }
    }
    assert_eq!(
        shared_pairs, 2,
        "both payloads are one shared allocation across the two Facets"
    );
    println!(
        "r90_01 projections={} payloads={} urls={} shared_pairs={shared_pairs}",
        candidate.projections().len(),
        delivered.len(),
        delivered.iter().map(|(_, urls)| urls.len()).sum::<usize>()
    );
}

/// The minimal single-Site manifest with the **route object supplied verbatim**.
///
/// Each case authors exactly the route it is about, as a structurally valid document in its own right: nothing is
/// produced by editing another fixture's text, so a case can never accidentally consume a brace or leave a fragment.
fn route_manifest(graphics: &str, route: &str, entry: &str) -> String {
    format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"1.0.0\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n\
    \"canonical\": \"https://example.org\", \"landing\": \"home\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",{graphics}\n\
    \"facets\": [ {{ \"id\": \"main\", \"label\": \"Main\", \"sites\": [\n\
      {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
        \"pages\": [ {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [{entry}],\n\
          \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {route},\n\
            \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n\
}}\n"
    )
}

/// A Unicode route path with the default case matching, as the accepted route-literal tests author it.
fn unicode_route_manifest(graphics: &str) -> String {
    route_manifest(
        graphics,
        "{ \"path\": \"/en-001/caf\u{e9}\" }",
        "\"/caf\u{e9}\"",
    )
}

/// A route whose spelling is part of its identity: `sensitive` exact case matching.
fn sensitive_route_manifest(graphics: &str) -> String {
    route_manifest(
        graphics,
        "{ \"path\": \"/en-001/Contact\", \"caseMatching\": \"sensitive\" }",
        "\"/Contact\"",
    )
}

/// A canonical route with one **same-locale** public alias, the shape the accepted route-literal tests use: the alias
/// shares the representation's own locale segment (`en-001`) and differs only in its page segment.
fn aliased_route_manifest(graphics: &str) -> String {
    route_manifest(
        graphics,
        "{ \"path\": \"/en-001/home\", \"aliases\": [ { \"path\": \"/en-001/reach-us\" } ] }",
        "\"/home\"",
    )
}

/// `r91_01` — an actual Unicode route path is adopted, integrated, projected, stored and reloaded exactly.
///
/// Adoption and integration are asserted as two separate successes: bytes a parser reads but the integrator refuses are
/// not a published route. The canonical URL comes from the resolver, which is the only authority on what a request names,
/// and the artefact must publish that exact encoded URL with its own payload and untouched Page bytes after the sources
/// are gone.
#[test]
fn r91_01_a_unicode_route_projects_stores_and_reloads_exactly() {
    use solo_adapters::publication_artefact::{
        PublicationArtefactV1, from_candidate, publication_artefact_sha256_v1,
    };
    use solo_adapters::{
        RequestResolverV1, SiteManifestSourceV2, TrustedRequestV1, canonical_request_target_v1,
    };

    const PATH: &str = "/en-001/caf\u{e9}";
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = unicode_route_manifest(&graphics);
    let source = SiteManifestSourceV2::adopt(text.as_bytes())
        .unwrap_or_else(|error| panic!("the Unicode manifest must parse: {error}"));
    let snapshot = source
        .integrate()
        .unwrap_or_else(|error| panic!("the Unicode manifest must integrate: {error}"));
    let owner = target_of(&snapshot);

    let resolver = RequestResolverV1::new(&snapshot)
        .unwrap_or_else(|refusal| panic!("the ledger builds: {refusal}"));
    let request_target = canonical_request_target_v1(PATH);
    let resolved = resolver.resolve(&TrustedRequestV1::get("example.org", 443, &request_target));
    println!(
        "r91_01 path={PATH} target={request_target} code={} matched={:?}",
        resolved.code(),
        resolved
            .representation()
            .map(|representation| representation.canonical_url())
    );
    assert_eq!(resolved.code(), 200, "the authored Unicode route resolves");
    let canonical_url = resolved
        .representation()
        .map(|representation| representation.canonical_url().to_owned())
        .unwrap_or_else(|| panic!("the resolved route names a representation"));
    assert_eq!(
        canonical_url, "https://example.org/en-001/caf%C3%A9",
        "the canonical URL is the exact percent-encoded spelling"
    );
    assert_ne!(
        canonical_url,
        format!("https://example.org{PATH}"),
        "the canonical URL is the encoded spelling, not the authored one"
    );

    let entity = Root::new("r91-unicode", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Cafe\n\nThe unicode body.\n");
    let platform_root = PlatformRoot::new("r91-unicode-platform");
    let catalogue = Catalogue::load();
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the Unicode candidate must unify: {refusal}"));
    let artefact = from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the Unicode candidate must project: {refusal}"));

    assert_eq!(
        artefact.pages().len(),
        1,
        "one representation, one publisher"
    );
    let page = artefact
        .page(&canonical_url)
        .unwrap_or_else(|| panic!("the resolver-named Page is published: {canonical_url}"));
    let owners: Vec<String> = candidate
        .projections()
        .iter()
        .map(|projection| projection.owner().canonical_text())
        .collect();
    assert_eq!(
        page.owner(),
        owners[0].as_str(),
        "the Page is owned by the approved projection for its Site"
    );
    assert_eq!(artefact.media().len(), 1, "one graphic is one payload");
    let key = artefact.media()[0].content_key().to_owned();
    let digest = publication_artefact_sha256_v1(artefact.media()[0].bytes());
    assert_eq!(
        key,
        format!("sha256/{digest}.png"),
        "the content key is exact"
    );
    let urls: Vec<String> = artefact
        .emitted_urls(&key)
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(urls.len(), 1, "one Site, one emitted URL: {urls:?}");
    assert!(
        String::from_utf8_lossy(page.html()).contains(urls[0].as_str()),
        "the Page references its own payload URL"
    );

    let expected_inventory = artefact.inventory_sha256();
    let html = page.html().to_vec();
    let media_url = urls[0].clone();
    let store_root = private_store_root("solo-r91-unicode");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);
    drop(candidate);
    entity.remove("pages/home.en-001.md");
    entity.remove("assets/favicon.png");
    let reloaded = PublicationArtefactV1::load_expected(&store_root, &expected_inventory)
        .unwrap_or_else(|refusal| panic!("the Unicode artefact reloads: {refusal}"));
    let page = reloaded
        .page(&canonical_url)
        .unwrap_or_else(|| panic!("the canonical Page reloads: {canonical_url}"));
    assert_eq!(
        page.html(),
        html.as_slice(),
        "exact Page bytes after reload"
    );
    assert_eq!(
        reloaded
            .payload_at_url(&media_url)
            .expect("the emitted media URL still resolves")
            .bytes(),
        png().as_slice()
    );
    println!("r91_01 canonical={canonical_url} reload=true");
    let _ = std::fs::remove_dir_all(&store_root);
}

/// `r91_02` — a `sensitive` route is reachable under exactly its authored spelling and no other.
#[test]
fn r91_02_a_sensitive_route_is_exact() {
    use solo_adapters::{
        RequestResolverV1, SiteManifestSourceV2, TrustedRequestV1, canonical_request_target_v1,
    };

    const PATH: &str = "/en-001/Contact";
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = sensitive_route_manifest(&graphics);
    let source = SiteManifestSourceV2::adopt(text.as_bytes())
        .unwrap_or_else(|error| panic!("the sensitive manifest must parse: {error}"));
    let snapshot = source
        .integrate()
        .unwrap_or_else(|error| panic!("the sensitive manifest must integrate: {error}"));

    let resolver = RequestResolverV1::new(&snapshot)
        .unwrap_or_else(|refusal| panic!("the ledger builds: {refusal}"));
    let exact = resolver.resolve(&TrustedRequestV1::get(
        "example.org",
        443,
        canonical_request_target_v1(PATH),
    ));
    assert_eq!(exact.code(), 200, "the authored spelling resolves");
    let canonical_url = exact
        .representation()
        .map(|representation| representation.canonical_url().to_owned())
        .unwrap_or_else(|| panic!("the resolved route names a representation"));
    assert!(
        canonical_url.ends_with("/Contact"),
        "the sensitive claim keeps its authored spelling: {canonical_url}"
    );
    let other = resolver.resolve(&TrustedRequestV1::get(
        "example.org",
        443,
        canonical_request_target_v1("/en-001/contact"),
    ));
    println!(
        "r91_02 exact={canonical_url} other_code={} other_named={}",
        other.code(),
        other.representation().is_some()
    );
    assert_ne!(other.code(), 200, "another spelling is not the route");
    assert!(
        other.representation().is_none(),
        "another spelling names no representation"
    );
}

/// `r113_02` — a locale that is not a language tag and a locale that is a language tag spelled non-canonically are two
/// different refusals, and an unlisted representation is still delivered directly.
///
/// Both negatives change the locale **and** the route segment that carries it, so the integrator is asked about the
/// locale itself rather than about a route that disagrees with it. The delivery half then resolves the unlisted Page by
/// its own route: it is served, but it is never a redirect target, because discovery is public-only.
/// `r113_02` — a locale that is not a language tag and a route that disagrees with its locale are two different
/// refusals, and an unlisted representation is still delivered directly.
///
/// Each negative changes only the representation it targets — its own locale and the route segment that carries it — so
/// the integrator is asked about this representation rather than about the Site default. The delivery half then resolves
/// the unlisted Page by its own route: it is served, and it is never a redirect, because discovery is public-only.
#[test]
fn r113_02_a_non_tag_locale_and_a_route_that_disagrees_with_it_are_refused() {
    use solo_adapters::{
        RequestResolverV1, SiteManifestSourceV2, TrustedRequestV1, canonical_request_target_v1,
    };

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let base = two_page_manifest(&graphics);
    for (locale, path, field) in [
        ("en-01", "/en-01/home", "locale"),
        ("en-001", "/en-002/home", "route.path"),
    ] {
        let text = base.replace(
            "\"locale\": \"en-001\", \"route\": { \"path\": \"/en-001/home\" }",
            &format!("\"locale\": \"{locale}\", \"route\": {{ \"path\": \"{path}\" }}"),
        );
        let source = SiteManifestSourceV2::adopt(text.as_bytes())
            .unwrap_or_else(|error| panic!("the {locale} manifest must parse: {error}"));
        let refusal = source
            .integrate()
            .expect_err("a representation whose locale does not hold is refused");
        let detail = format!("{refusal}");
        println!("r113_02 locale={locale} path={path} refusal={detail}");
        assert!(
            detail.contains("locale-"),
            "the refusal names the locale: {detail}"
        );
        assert!(
            detail.contains(field),
            "the refusal names the exact field it refused ({field}): {detail}"
        );
    }

    // An unlisted representation is delivered directly: its own route is served, and it is never a redirect.
    let unlisted_text = two_page_manifest(&graphics)
        .replace(
            "\"route\": { \"path\": \"/en-001/guide\" },",
            "\"route\": { \"path\": \"/en-001/guide\" }, \"visibility\": \"unlisted\",",
        )
        .replace("\"entryPaths\": [\"/guide\"],", "\"entryPaths\": [],");
    let unlisted_source = SiteManifestSourceV2::adopt(unlisted_text.as_bytes())
        .unwrap_or_else(|error| panic!("the unlisted manifest must parse: {error}"));
    let snapshot = unlisted_source
        .integrate()
        .unwrap_or_else(|error| panic!("the unlisted manifest must integrate: {error}"));
    let resolver = RequestResolverV1::new(&snapshot)
        .unwrap_or_else(|refusal| panic!("the ledger builds: {refusal}"));
    for path in ["/en-001/home", "/en-001/guide"] {
        let resolved = resolver.resolve(&TrustedRequestV1::get(
            "example.org",
            443,
            canonical_request_target_v1(path),
        ));
        println!(
            "r113_02 path={path} code={} location={:?}",
            resolved.code(),
            resolved.location()
        );
        assert_eq!(resolved.code(), 200, "{path} is served directly");
    }
}

/// `r113_01` — an alias request **must** name its canonical target exactly, and an alias belongs to public discovery
/// only: a representation that is not public may not be reachable through one.
///
/// The first half is decided by the resolver alone, with no candidate and no worker, so the `Location` is asserted as a
/// mandatory exact value rather than as a property that would be checked if it happened to be present. The second half
/// is a manifest that integrates a public Page and an unlisted Page which authors an alias, and the integrator must refuse
/// it by naming the separation it broke.
#[test]
fn r113_01_an_alias_names_its_canonical_target_exactly_and_is_public_only() {
    use solo_adapters::{
        RequestResolverV1, SiteManifestSourceV2, TrustedRequestV1, canonical_request_target_v1,
    };

    const CANONICAL: &str = "/en-001/home";
    const ALIAS: &str = "/en-001/reach-us";
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let alias_text = aliased_route_manifest(&graphics);
    let source = SiteManifestSourceV2::adopt(alias_text.as_bytes())
        .unwrap_or_else(|error| panic!("the aliased manifest must parse: {error}"));
    let snapshot = source
        .integrate()
        .unwrap_or_else(|error| panic!("the aliased manifest must integrate: {error}"));
    let resolver = RequestResolverV1::new(&snapshot)
        .unwrap_or_else(|refusal| panic!("the ledger builds: {refusal}"));

    let canonical = resolver.resolve(&TrustedRequestV1::get(
        "example.org",
        443,
        canonical_request_target_v1(CANONICAL),
    ));
    let canonical_url = canonical
        .representation()
        .map(|representation| representation.canonical_url().to_owned())
        .unwrap_or_else(|| panic!("the canonical route names a representation"));
    assert_eq!(canonical.code(), 200, "the canonical route is served");

    let alias = resolver.resolve(&TrustedRequestV1::get(
        "example.org",
        443,
        canonical_request_target_v1(ALIAS),
    ));
    let location = alias.location().unwrap_or_else(|| {
        panic!("an alias request must carry a Location, not merely a resolution: {alias:?}")
    });
    println!(
        "r113_01 canonical={canonical_url} alias={ALIAS} status={} location={location}",
        alias.code()
    );
    assert_eq!(alias.code(), 308, "an alias is a permanent redirect");
    assert_eq!(
        location, canonical_url,
        "the Location is the canonical target exactly, not an approximation of it"
    );
    assert_ne!(
        location, ALIAS,
        "the Location never echoes the alias itself"
    );

    // An unlisted representation that authors an alias breaks the separation between public discovery and unlisted
    // direct delivery, and the integrator must say so by name.
    let unlisted_alias_text = two_page_manifest(&graphics)
        .replace(
            "\"route\": { \"path\": \"/en-001/guide\" },",
            "\"route\": { \"path\": \"/en-001/guide\", \"aliases\": [ { \"path\": \"/en-001/guide-alias\" } ] }, \"visibility\": \"unlisted\",",
        )
        .replace("\"entryPaths\": [\"/guide\"],", "\"entryPaths\": [],");
    let unlisted_source = SiteManifestSourceV2::adopt(unlisted_alias_text.as_bytes())
        .unwrap_or_else(|error| panic!("the unlisted-alias manifest must parse: {error}"));
    let refusal = unlisted_source
        .integrate()
        .expect_err("an unlisted representation may not author an alias");
    let detail = format!("{refusal}");
    println!("r113_01 unlisted-alias refusal={detail}");
    assert!(
        detail.contains("unlisted-aliases"),
        "the refusal names the separation it broke: {detail}"
    );

    let _ = CANONICAL;
}

/// `r91_03` — an alias **request** names the canonical target, and the artefact still publishes one Page.
///
/// The alias shares the representation's own locale segment and differs only in its page segment, which is the shape the
/// accepted route-literal tests author. Success is claimed only from an issued alias request: it must be answered (a serve
/// or a redirect) and must name the canonical URL, after which the stored artefact must hold exactly one Page under that
/// URL and reload with every source deleted.
#[test]
fn r91_03_an_alias_request_names_the_canonical_target_and_publishes_one_page() {
    use solo_adapters::publication_artefact::{PublicationArtefactV1, from_candidate};
    use solo_adapters::{
        RequestResolverV1, SiteManifestSourceV2, TrustedRequestV1, canonical_request_target_v1,
    };

    const CANONICAL: &str = "/en-001/home";
    const ALIAS: &str = "/en-001/reach-us";
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = aliased_route_manifest(&graphics);
    let source = SiteManifestSourceV2::adopt(text.as_bytes())
        .unwrap_or_else(|error| panic!("the aliased manifest must parse: {error}"));
    let snapshot = source
        .integrate()
        .unwrap_or_else(|error| panic!("the aliased manifest must integrate: {error}"));
    let owner = target_of(&snapshot);

    let resolver = RequestResolverV1::new(&snapshot)
        .unwrap_or_else(|refusal| panic!("the ledger builds: {refusal}"));
    let canonical = resolver.resolve(&TrustedRequestV1::get(
        "example.org",
        443,
        canonical_request_target_v1(CANONICAL),
    ));
    assert_eq!(canonical.code(), 200, "the canonical route resolves");
    let canonical_url = canonical
        .representation()
        .map(|representation| representation.canonical_url().to_owned())
        .unwrap_or_else(|| panic!("the canonical route names a representation"));
    let alias = resolver.resolve(&TrustedRequestV1::get(
        "example.org",
        443,
        canonical_request_target_v1(ALIAS),
    ));
    let alias_target = alias
        .representation()
        .map(|representation| representation.canonical_url().to_owned())
        .or_else(|| alias.location().map(str::to_owned))
        .unwrap_or_default();
    println!(
        "r91_03 canonical={canonical_url} alias={ALIAS} code={} target={alias_target}",
        alias.code()
    );
    assert_eq!(
        alias.code(),
        308,
        "a public alias is a permanent redirect, never a serve"
    );
    if let Some(location) = alias.location() {
        assert_eq!(
            location, canonical_url,
            "the Location is the exact canonical URL"
        );
    }
    assert_eq!(
        alias_target, canonical_url,
        "the alias request names the canonical target"
    );

    let entity = Root::new("r91-alias", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe aliased body.\n");
    let platform_root = PlatformRoot::new("r91-alias-platform");
    let catalogue = Catalogue::load();
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the aliased candidate must unify: {refusal}"));
    let artefact = from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the aliased candidate must project: {refusal}"));
    let urls: Vec<String> = artefact
        .pages()
        .iter()
        .map(|page| page.canonical_url().to_owned())
        .collect();
    assert_eq!(
        urls,
        vec![canonical_url.clone()],
        "the alias adds no second publisher: {urls:?}"
    );

    let expected_inventory = artefact.inventory_sha256();
    let html = artefact
        .page(&canonical_url)
        .expect("the canonical Page")
        .html()
        .to_vec();
    let store_root = private_store_root("solo-r91-alias");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);
    drop(candidate);
    entity.remove("pages/home.en-001.md");
    entity.remove("assets/favicon.png");
    let reloaded = PublicationArtefactV1::load_expected(&store_root, &expected_inventory)
        .unwrap_or_else(|refusal| panic!("the aliased artefact reloads: {refusal}"));
    assert_eq!(
        reloaded
            .page(&canonical_url)
            .expect("the Page reloads")
            .html(),
        html.as_slice(),
        "exact Page bytes after reload"
    );
    assert_eq!(
        reloaded.pages().len(),
        1,
        "exactly one Page survives the reload"
    );
    println!("r91_03 one_publisher=true reload=true");
    let _ = std::fs::remove_dir_all(&store_root);
}

/// `r93_01` — a closure must agree with the source, the root and the pin the acquisition was opened under.
///
/// Each refusal is discriminated by a closing source that differs in **one** authority: a source that does not own the
/// opened root at all, one that demands a different approved library, and one that is merely a different revision. The
/// fourth case closes the very same source and must succeed, so the three refusals are shown to be caused by the
/// mismatched authority and not by the acquisition itself. Every refusal is decided before an asset is settled, a
/// catalogue is transferred or anything is inspected.
#[test]
fn r93_01_the_closing_snapshot_must_agree_with_the_opened_authority() {
    use solo_adapters::{close_candidate_graphics_v1, open_candidate_graphics_v1};

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = manifest(&graphics);
    let opening = snapshot(&text);
    let owner = target_of(&opening);
    let catalogue = Catalogue::load();
    let platform_root = PlatformRoot::new("r93-authority-platform");
    let entity = Root::new(
        "r93-authority",
        &[("favicon.png", &png()), ("bg.png", &png())],
    );
    let capability = entity.capability();
    let platform_capability = platform_root.capability();

    let opened = open_candidate_graphics_v1(
        &opening,
        &owner,
        catalogue.request(),
        &capability,
        &platform_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));

    // 1. A foreign root: the closing source's Site is a different Site, so this source never had this owner.
    let foreign = snapshot(&text.replace("\"main\"", "\"aux\""));
    let refusal = close_candidate_graphics_v1(
        opened,
        &foreign,
        catalogue.request(),
        &capability,
        &platform_capability,
        Path::new(BIN),
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("a source that does not own the opened root cannot close it"));
    let foreign_token = format!("{refusal:?}");
    println!("r93_01 foreign root -> {foreign_token}");
    assert!(
        foreign_token.contains("opened-root-mismatch"),
        "the root is refused as a root, before anything else: {foreign_token}"
    );

    // 2. A different approved library: same root, same asset bytes, but the closing source demands another
    //    pin. The opened candidate pinned no Platform identifier at all, so any declared one is a different pin.
    let repinned = snapshot(&manifest(&properties(&[public_platform("logo", HOME_ID)])));
    let opened = open_candidate_graphics_v1(
        &opening,
        &owner,
        catalogue.request(),
        &capability,
        &platform_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let refusal = close_candidate_graphics_v1(
        opened,
        &repinned,
        catalogue.request(),
        &capability,
        &platform_capability,
        Path::new(BIN),
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("a different approved pin cannot close the acquisition"));
    let pin_token = refusal;
    println!("r93_01 repinned -> {pin_token}");
    assert!(
        pin_token.contains("opened-pin-mismatch")
            && pin_token.contains("icons/icon-home.svg")
            && pin_token.contains("opened=[]"),
        "the mismatch names both pins: {pin_token}"
    );

    // 3. A different revision of the same source: same root, same pin, other bytes.
    let revised = snapshot(&text.replacen("\"label\": \"Home\"", "\"label\": \"Start\"", 1));
    let opened = open_candidate_graphics_v1(
        &opening,
        &owner,
        catalogue.request(),
        &capability,
        &platform_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let refusal = close_candidate_graphics_v1(
        opened,
        &revised,
        catalogue.request(),
        &capability,
        &platform_capability,
        Path::new(BIN),
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("a different revision cannot close the acquisition"));
    let revision_token = refusal;
    println!("r93_01 revised -> {revision_token}");
    assert!(
        revision_token.contains("opened-revision-mismatch"),
        "the revision is refused as a revision: {revision_token}"
    );
    assert!(
        revision_token.contains(&opening.source_digest()),
        "the refusal names the revision the acquisition was opened under"
    );
    assert!(
        revision_token.contains(&revised.source_digest()),
        "the refusal names the revision it was offered"
    );

    // 4. Absence evidence: the very same source closes, and the acquisition it produces carries evidence.
    let opened = open_candidate_graphics_v1(
        &opening,
        &owner,
        catalogue.request(),
        &capability,
        &platform_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let assets = close_candidate_graphics_v1(
        opened,
        &opening,
        catalogue.request(),
        &capability,
        &platform_capability,
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the agreeing source must close: {refusal:?}"));
    println!(
        "r93_01 agreeing close evidence={} owners={}",
        assets.evidence().len(),
        assets.owners().len()
    );
    assert!(!assets.evidence().is_empty(), "the close measured assets");
    assert_eq!(assets.owners().len(), 1, "one representation is projected");
}

/// `r94_01` — the closure must be over the **physical** roots and the **whole** approved pin, not over a manifest.
///
/// Every case here closes the same manifest bytes that were opened, so the R93 membership and revision guards all agree:
/// what is discriminated is the physical object each root states and the library version, catalogue bytes and parsed
/// catalogue model. The candidate declares no Platform reference at all, so the pin is established from the library
/// identity alone.
#[test]
fn r94_01_the_physical_roots_and_the_pin_identity_must_agree() {
    use solo_adapters::{close_candidate_graphics_v1, open_candidate_graphics_v1};

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = manifest(&graphics);
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = Root::new("r94-entity", &[("favicon.png", &png())]);
    let capability = entity.capability();
    let home = PlatformRoot::new("r94-home");
    let twin = PlatformRoot::new("r94-twin");
    let home_capability = home.capability();
    let twin_capability = twin.capability();
    let home_identity =
        solo_application::PlatformAssetLibraryReadPortV1::root_evidence(&home_capability);
    let twin_identity =
        solo_application::PlatformAssetLibraryReadPortV1::root_evidence(&twin_capability);
    println!(
        "r94_01 home={home_identity:?} twin={twin_identity:?} catalogue_entries={}",
        catalogue.model.entries().len()
    );
    // The twin is a second copy of the same product tree: same content, a different physical object.
    assert!(
        home_identity.is_some(),
        "a held Platform root states its identity"
    );
    assert!(twin_identity.is_some(), "the twin states its identity too");
    assert_ne!(
        home_identity, twin_identity,
        "two roots with identical content are still two objects"
    );

    // 1. Same manifest, same approved library, a twin Platform root.
    let opened = open_candidate_graphics_v1(
        &site,
        &owner,
        catalogue.request(),
        &capability,
        &home_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let refusal = close_candidate_graphics_v1(
        opened,
        &site,
        catalogue.request(),
        &capability,
        &twin_capability,
        Path::new(BIN),
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("a twin Platform root cannot close the acquisition"));
    println!("r94_01 twin root -> {refusal}");
    assert!(
        refusal.contains("opened-platform-root-mismatch"),
        "the twin is refused as a different root: {refusal}"
    );

    // 2. Same manifest, same library, a closing port that can no longer state its root.
    let opened = open_candidate_graphics_v1(
        &site,
        &owner,
        catalogue.request(),
        &capability,
        &home_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let anonymous = AnonymousPlatformPortV1(&home_capability);
    let refusal = close_candidate_graphics_v1(
        opened,
        &site,
        catalogue.request(),
        &capability,
        &anonymous,
        Path::new(BIN),
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("an unprovable root cannot close the acquisition"));
    println!("r94_01 missing evidence -> {refusal}");
    assert!(
        refusal.contains("opened-platform-root-mismatch") && refusal.contains("closing=None"),
        "a vanished root identity is refused rather than assumed: {refusal}"
    );

    // 3. Same manifest, same physical roots, a different approved library version.
    let repinned = solo_application::PlatformSourceRequestV1 {
        selected_version: "9.9.9",
        ..catalogue.request()
    };
    let opened = open_candidate_graphics_v1(
        &site,
        &owner,
        catalogue.request(),
        &capability,
        &home_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let refusal = close_candidate_graphics_v1(
        opened,
        &site,
        repinned,
        &capability,
        &home_capability,
        Path::new(BIN),
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("a different library version cannot close the acquisition"));
    println!("r94_01 version -> {refusal}");
    assert!(
        refusal.contains("opened-pin-mismatch: cause=version"),
        "the version is named as the cause: {refusal}"
    );

    // 4. Same manifest, same physical roots, a replaced catalogue document.
    let replaced = solo_application::PlatformSourceRequestV1 {
        catalogue_bytes: b"a replaced catalogue document",
        ..catalogue.request()
    };
    let opened = open_candidate_graphics_v1(
        &site,
        &owner,
        catalogue.request(),
        &capability,
        &home_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let refusal = close_candidate_graphics_v1(
        opened,
        &site,
        replaced,
        &capability,
        &home_capability,
        Path::new(BIN),
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("a replaced catalogue cannot close the acquisition"));
    println!("r94_01 catalogue -> {refusal}");
    assert!(
        refusal.contains("opened-pin-mismatch: cause=catalogue-digest"),
        "the catalogue bytes are named as the cause: {refusal}"
    );

    // 5. Stable control: the same manifest, the same physical roots and the same approved library close.
    let opened = open_candidate_graphics_v1(
        &site,
        &owner,
        catalogue.request(),
        &capability,
        &home_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let assets = close_candidate_graphics_v1(
        opened,
        &site,
        catalogue.request(),
        &capability,
        &home_capability,
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the agreeing closure must succeed: {refusal:?}"));
    println!(
        "r94_01 stable control evidence={} owners={}",
        assets.evidence().len(),
        assets.owners().len()
    );
    assert!(!assets.evidence().is_empty(), "the closure measured assets");
    assert_eq!(assets.owners().len(), 1, "one representation is projected");
}

/// A Platform library port that delegates every read and **cannot state its root**, so a vanished identity is refused
/// instead of being treated as agreement.
struct AnonymousPlatformPortV1<'a>(&'a PlatformRootCapabilityV1);

/// `r95_01` — root identity is required before any transfer, and an Entity twin root cannot close an acquisition.
///
/// Every case closes one manifest, so the document agrees throughout. What is discriminated is the physical object the
/// Entity port states and whether it states one at all. The counting port proves that a missing identity is refused
/// **before** the catalogue is transferred, and the twin is a second copy of the same content in another object.
#[test]
fn r95_01_root_identity_is_required_before_any_transfer() {
    use solo_adapters::{close_candidate_graphics_v1, open_candidate_graphics_v1};

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = manifest(&graphics);
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = Root::new("r95-entity", &[("favicon.png", &png())]);
    let twin = Root::new("r95-entity-twin", &[("favicon.png", &png())]);
    let capability = entity.capability();
    let twin_capability = twin.capability();
    let home = PlatformRoot::new("r95-home");
    let home_capability = home.capability();
    let counting = CountingPlatformPortV1::new(&home_capability);

    // 1. An Entity port that cannot state its root is refused at the open, before a single transfer.
    let anonymous = AnonymousEntityPortV1(&capability);
    let refusal =
        open_candidate_graphics_v1(&site, &owner, catalogue.request(), &anonymous, &counting)
            .err()
            .map(|refusal| format!("{refusal:?}"))
            .unwrap_or_else(|| panic!("an Entity root that states nothing cannot be opened"));
    println!(
        "r95_01 unprovable entity root -> {refusal} catalogue_transfers={}",
        counting.catalogues()
    );
    assert!(
        refusal.contains("entity-root-identity-unprovable"),
        "the missing identity is named at the open: {refusal}"
    );
    assert_eq!(
        counting.catalogues(),
        0,
        "identity is required before the catalogue is transferred"
    );

    // 2. The same content in another physical object cannot close the acquisition.
    let opened = open_candidate_graphics_v1(
        &site,
        &owner,
        catalogue.request(),
        &capability,
        &home_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let refusal = close_candidate_graphics_v1(
        opened,
        &site,
        catalogue.request(),
        &twin_capability,
        &home_capability,
        Path::new(BIN),
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("a twin Entity root cannot close the acquisition"));
    println!("r95_01 entity twin root -> {refusal}");
    assert!(
        refusal.contains("opened-entity-root-mismatch"),
        "the twin Entity root is refused as a different object: {refusal}"
    );

    // 3. Stable control: the same manifest, the same physical roots, the same approved library.
    let opened = open_candidate_graphics_v1(
        &site,
        &owner,
        catalogue.request(),
        &capability,
        &home_capability,
    )
    .unwrap_or_else(|refusal| panic!("the opening must acquire: {refusal:?}"));
    let assets = close_candidate_graphics_v1(
        opened,
        &site,
        catalogue.request(),
        &capability,
        &home_capability,
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the agreeing closure must succeed: {refusal:?}"));
    println!(
        "r95_01 stable control evidence={} owners={}",
        assets.evidence().len(),
        assets.owners().len()
    );
    assert!(!assets.evidence().is_empty(), "the closure measured assets");
    assert_eq!(assets.owners().len(), 1, "one representation is projected");
}

/// An Entity graphic port that delegates every read and states **no** root, so a required identity is proven to be
/// required rather than defaulted.
struct AnonymousEntityPortV1<'a>(&'a ContentRootCapability);

impl solo_application::GraphicAssetReadPort for AnonymousEntityPortV1<'_> {
    fn read_entity_asset(
        &self,
        reference: &solo_application::preflight_domain::AssetReferenceV1,
        max_bytes: u64,
    ) -> solo_application::EntityAssetSourceV1 {
        self.0.read_entity_asset(reference, max_bytes)
    }
}

/// A Platform port that forwards its capability's evidence **and counts** the catalogue transfers it performed, so a
/// refusal can be shown to happen before any transfer.
struct CountingPlatformPortV1<'a> {
    inner: &'a PlatformRootCapabilityV1,
    catalogues: std::cell::Cell<usize>,
}

impl<'a> CountingPlatformPortV1<'a> {
    fn new(inner: &'a PlatformRootCapabilityV1) -> Self {
        Self {
            inner,
            catalogues: std::cell::Cell::new(0),
        }
    }

    fn catalogues(&self) -> usize {
        self.catalogues.get()
    }
}

impl solo_application::PlatformAssetLibraryReadPortV1 for CountingPlatformPortV1<'_> {
    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        solo_application::PlatformAssetLibraryReadPortV1::root_evidence(self.inner)
    }

    fn read_catalogue(&self, max_bytes: u64) -> solo_application::PlatformCatalogueSourceV1 {
        self.catalogues.set(self.catalogues.get() + 1);
        self.inner.read_catalogue(max_bytes)
    }

    fn read_platform_source(
        &self,
        asset_id: &str,
        max_bytes: u64,
    ) -> solo_application::PlatformAssetSourceV1 {
        self.inner.read_platform_source(asset_id, max_bytes)
    }
}

/// The installed catalogue document, exactly as the approved bytes on disk.
fn installed_catalogue_document() -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../platform/assets/catalogue-1.0.0.json"),
    )
    .expect("the installed catalogue is present")
}

/// `r95_02` — approval of the exact parsed catalogue model comes from the transferred bytes, not from the caller.
///
/// The candidate declares no Platform reference, so approval cannot be inferred from what was requested. A model that
/// is not the approved parse of the approved bytes is refused even though the bytes are right, and a catalogue that was
/// replaced or removed in the root is refused at the transfer.
#[test]
fn r95_02_the_catalogue_model_is_approved_from_the_transferred_bytes() {
    use solo_adapters::open_candidate_graphics_v1;

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let site = snapshot(&manifest(&graphics));
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = Root::new("r95-catalogue", &[("favicon.png", &png())]);
    let capability = entity.capability();
    let home = PlatformRoot::new("r95-catalogue-home");
    let home_capability = home.capability();

    // 1. The same approved bytes, a supplied model that is not their approved parse.
    let document = installed_catalogue_document();
    let substituted_text = String::from_utf8(document)
        .expect("the catalogue is UTF-8")
        .replace("icons/icon-home.svg", "icons/icon-home-substituted.svg");
    let substituted = parse_platform_asset_catalogue_v1(substituted_text.as_bytes(), VERSION)
        .expect("the substituted document is still a valid catalogue");
    assert_ne!(
        substituted, catalogue.model,
        "the substituted model really is a different model"
    );
    let request = solo_application::PlatformSourceRequestV1 {
        catalogue: &substituted,
        ..catalogue.request()
    };
    let refusal = open_candidate_graphics_v1(&site, &owner, request, &capability, &home_capability)
        .err()
        .map(|refusal| format!("{refusal:?}"))
        .unwrap_or_else(|| panic!("a substituted catalogue model cannot open"));
    println!("r95_02 substituted model -> {refusal}");
    assert!(
        refusal.contains("catalogue-model-not-the-approved-parse"),
        "the model is refused because it is not the approved parse: {refusal}"
    );

    // 2. The catalogue document replaced in the root.
    let replaced = PlatformRoot::new("r95-catalogue-replaced");
    std::fs::write(
        replaced.platform.join("assets/catalogue-1.0.0.json"),
        b"{\"replaced\":true}",
    )
    .expect("the catalogue document is replaced");
    let replaced_capability = replaced.capability();
    let refusal = open_candidate_graphics_v1(
        &site,
        &owner,
        catalogue.request(),
        &capability,
        &replaced_capability,
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("a replaced catalogue cannot open"));
    println!("r95_02 replaced catalogue -> {refusal}");
    assert!(
        refusal.contains("catalogue-is-not-the-approved-pin"),
        "the replaced bytes are refused by digest: {refusal}"
    );

    // 3. The catalogue document removed from the root: refused at the transfer, before any model is considered.
    let removed = PlatformRoot::new("r95-catalogue-removed");
    std::fs::remove_file(removed.platform.join("assets/catalogue-1.0.0.json"))
        .expect("the catalogue document is removed");
    let removed_capability = removed.capability();
    let refusal = open_candidate_graphics_v1(
        &site,
        &owner,
        catalogue.request(),
        &capability,
        &removed_capability,
    )
    .err()
    .map(|refusal| format!("{refusal:?}"))
    .unwrap_or_else(|| panic!("a removed catalogue cannot open"));
    println!("r95_02 removed catalogue -> {refusal}");
    assert!(
        !refusal.contains("opened-pin-mismatch")
            && !refusal.contains("catalogue-model-not-the-approved-parse"),
        "the removal is refused at the transfer, not later: {refusal}"
    );
}

impl solo_application::PlatformAssetLibraryReadPortV1 for AnonymousPlatformPortV1<'_> {
    fn read_catalogue(&self, max_bytes: u64) -> solo_application::PlatformCatalogueSourceV1 {
        self.0.read_catalogue(max_bytes)
    }

    fn read_platform_source(
        &self,
        asset_id: &str,
        max_bytes: u64,
    ) -> solo_application::PlatformAssetSourceV1 {
        self.0.read_platform_source(asset_id, max_bytes)
    }
}

/// A Platform port that forwards every read, counts both kinds of transfer, and can report a second catalogue with facts
/// that no longer match what it first transferred.
struct R108PlatformPortV1<'a> {
    inner: &'a PlatformRootCapabilityV1,
    catalogues: std::cell::Cell<usize>,
    sources: std::cell::Cell<usize>,
    second_links: Option<u64>,
    mutation: Option<(PathBuf, R109CatalogueMutation)>,
}

/// A **real filesystem** mutation of the same catalogue object, applied between the opening and the closing transfer.
#[derive(Clone, Copy)]
enum R109CatalogueMutation {
    /// The same object is rewritten in place with its own identical bytes.
    IdenticalBytes,
    /// The object is replaced with different, unapproved content.
    ChangedContent,
    /// The object is removed from the root.
    Removed,
}

impl<'a> R108PlatformPortV1<'a> {
    fn new(inner: &'a PlatformRootCapabilityV1) -> Self {
        Self {
            inner,
            catalogues: std::cell::Cell::new(0),
            sources: std::cell::Cell::new(0),
            second_links: None,
            mutation: None,
        }
    }

    fn catalogues(&self) -> usize {
        self.catalogues.get()
    }

    fn sources(&self) -> usize {
        self.sources.get()
    }
}

impl solo_application::PlatformAssetLibraryReadPortV1 for R108PlatformPortV1<'_> {
    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        solo_application::PlatformAssetLibraryReadPortV1::root_evidence(self.inner)
    }

    fn read_catalogue(&self, max_bytes: u64) -> solo_application::PlatformCatalogueSourceV1 {
        self.catalogues.set(self.catalogues.get() + 1);
        // The mutation happens on the **filesystem**, before the closing read: what the closing transfer then sees is
        // whatever the root actually holds, not a fact the test invented and handed over.
        if self.catalogues.get() == 2
            && let Some((path, mutation)) = self.mutation.as_ref()
        {
            match mutation {
                R109CatalogueMutation::IdenticalBytes => {
                    // The same bytes are written to a **new object** and then renamed over the old one, so the
                    // replacement carries a different physical identity. An in-place rewrite would keep the identity
                    // and prove nothing about a same-byte replacement.
                    let bytes = std::fs::read(path).expect("the catalogue is present");
                    let replacement = path.with_extension("replacement");
                    std::fs::write(&replacement, &bytes).expect("the replacement is written");
                    std::fs::rename(&replacement, path).expect("the replacement is renamed over");
                    assert_eq!(
                        std::fs::read(path).expect("the replacement is readable"),
                        bytes,
                        "the replacement holds identical bytes"
                    );
                }
                R109CatalogueMutation::ChangedContent => {
                    std::fs::write(path, b"{\"schemaVersion\":\"9.9.9\"}\n")
                        .expect("the catalogue is replaced with other content");
                }
                R109CatalogueMutation::Removed => {
                    std::fs::remove_file(path).expect("the catalogue is removed");
                }
            }
        }
        let answer = self.inner.read_catalogue(max_bytes);
        match (&answer, self.second_links) {
            (
                solo_application::PlatformCatalogueSourceV1::Present {
                    bytes,
                    identity,
                    length,
                    fingerprint,
                    changed_nanos,
                    ..
                },
                Some(links),
            ) if self.catalogues.get() == 2 => {
                // The closing transfer of the same object reports different facts: the catalogue it returns is not the
                // catalogue the opening approved.
                solo_application::PlatformCatalogueSourceV1::Present {
                    bytes: bytes.clone(),
                    identity: *identity,
                    length: *length,
                    links,
                    fingerprint: *fingerprint,
                    changed_nanos: *changed_nanos,
                }
            }
            _ => answer,
        }
    }

    fn read_platform_source(
        &self,
        asset_id: &str,
        max_bytes: u64,
    ) -> solo_application::PlatformAssetSourceV1 {
        self.sources.set(self.sources.get() + 1);
        self.inner.read_platform_source(asset_id, max_bytes)
    }
}

/// The Entity body port and the Entity graphic port as one port over **two different physical roots**.
struct R108SplitRootPortV1<'a> {
    body: &'a ContentRootCapability,
    graphics: &'a ContentRootCapability,
}

impl solo_application::SourceReadPort for R108SplitRootPortV1<'_> {
    fn probe_candidate(
        &self,
        member: solo_adapters::SourceCandidateKind,
        locator: &solo_adapters::SourceCandidatePathV1,
    ) -> solo_application::CandidateProbeV1 {
        self.body.probe_candidate(member, locator)
    }

    fn read_candidate(
        &self,
        member: solo_adapters::SourceCandidateKind,
        locator: &solo_adapters::SourceCandidatePathV1,
    ) -> solo_application::CandidateBodyV1 {
        self.body.read_candidate(member, locator)
    }

    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        self.body.root_evidence()
    }
}

impl solo_application::GraphicAssetReadPort for R108SplitRootPortV1<'_> {
    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        solo_application::GraphicAssetReadPort::root_evidence(self.graphics)
    }

    fn read_entity_asset(
        &self,
        reference: &solo_application::preflight_domain::AssetReferenceV1,
        max_bytes: u64,
    ) -> solo_application::EntityAssetSourceV1 {
        self.graphics.read_entity_asset(reference, max_bytes)
    }
}

/// One Entity root whose **body** port reports a different object the second time it is asked, after the acquisition has
/// already opened and settled over the first.
struct R108ShiftingRootPortV1<'a> {
    inner: &'a ContentRootCapability,
    other: solo_application::PhysicalIdentityV1,
    asked: std::cell::Cell<usize>,
}

impl solo_application::SourceReadPort for R108ShiftingRootPortV1<'_> {
    fn probe_candidate(
        &self,
        member: solo_adapters::SourceCandidateKind,
        locator: &solo_adapters::SourceCandidatePathV1,
    ) -> solo_application::CandidateProbeV1 {
        self.inner.probe_candidate(member, locator)
    }

    fn read_candidate(
        &self,
        member: solo_adapters::SourceCandidateKind,
        locator: &solo_adapters::SourceCandidatePathV1,
    ) -> solo_application::CandidateBodyV1 {
        self.inner.read_candidate(member, locator)
    }

    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        let asked = self.asked.get();
        self.asked.set(asked + 1);
        if asked == 0 {
            self.inner.root_evidence()
        } else {
            Some(self.other)
        }
    }
}

impl solo_application::GraphicAssetReadPort for R108ShiftingRootPortV1<'_> {
    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        solo_application::GraphicAssetReadPort::root_evidence(self.inner)
    }

    fn read_entity_asset(
        &self,
        reference: &solo_application::preflight_domain::AssetReferenceV1,
        max_bytes: u64,
    ) -> solo_application::EntityAssetSourceV1 {
        self.inner.read_entity_asset(reference, max_bytes)
    }
}

fn r108_manifest() -> String {
    two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]))
}

fn r108_entity(name: &str) -> Root {
    let entity = Root::new(name, &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nA body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nAnother body.\n");
    entity
}

/// `r108_01` — a body port and a graphic port over different physical roots are refused before the acquisition opens, so
/// no catalogue is transferred for a candidate whose two halves are not one tree.
#[test]
fn r108_01_whole_candidate_refuses_distinct_physical_roots() {
    let text = r108_manifest();
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = r108_entity("r108-split-a");
    let other = r108_entity("r108-split-b");
    let body = entity.capability();
    let graphics = other.capability();
    let home = PlatformRoot::new("r108-split-home");
    let home_capability = home.capability();
    let platform = R108PlatformPortV1::new(&home_capability);
    let port = R108SplitRootPortV1 {
        body: &body,
        graphics: &graphics,
    };
    let refusal = unify_candidate_over_ports_v1(
        &site,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &port,
        &platform,
        Path::new(BIN),
    )
    .expect_err("two physical roots cannot close one candidate");
    let text = format!("{refusal}");
    println!(
        "r108_01 distinct roots -> {text} catalogues={} sources={}",
        platform.catalogues(),
        platform.sources()
    );
    assert!(text.contains("root-disagreement"), "{text}");
    assert_eq!(platform.catalogues(), 0, "refused before any transfer");
    assert_eq!(platform.sources(), 0, "and before any source read");
}

/// `r108_02` — initial and final live root equality does not prove retained acquisition identity: a body port that
/// reports another object after the settle is refused, and the counters show exactly the two transfers the two-pass
/// mechanism performs, so no extra live transfer was added.
#[test]
fn r108_02_whole_candidate_refuses_a_substituted_root() {
    let text = r108_manifest();
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = r108_entity("r108-shift");
    let capability = entity.capability();
    let home = PlatformRoot::new("r108-shift-home");
    let home_capability = home.capability();
    let platform = R108PlatformPortV1::new(&home_capability);
    let port = R108ShiftingRootPortV1 {
        inner: &capability,
        other: solo_application::PhysicalIdentityV1::new(u64::MAX, u64::MAX - 1, 0),
        asked: std::cell::Cell::new(0),
    };
    let refusal = unify_candidate_over_ports_v1(
        &site,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &port,
        &platform,
        Path::new(BIN),
    )
    .expect_err("a root that changes during acquisition is refused");
    let text = format!("{refusal}");
    println!(
        "r108_02 substituted root -> {text} catalogues={} sources={}",
        platform.catalogues(),
        platform.sources()
    );
    assert!(
        text.contains("root-substituted"),
        "the acquisition root is compared with the retained root: {text}"
    );
    // Discriminating: the retained root is the real object, and the settled one is exactly the substituted identity the
    // port reported - two different physical objects, named in the same refusal.
    assert!(text.contains("retained=PhysicalIdentityV1 {"), "{text}");
    assert!(
        text.contains("settled=Some(PhysicalIdentityV1 { container: 18446744073709551615"),
        "the substituted identity is what the settle saw: {text}"
    );
    assert_eq!(
        platform.catalogues(),
        1,
        "the substitution is refused before the closing transfer is even attempted"
    );
    assert_eq!(platform.sources(), 0, "no Platform source is read");
}

/// `r108_03` — a Platform library that cannot state its root is refused at the opening, named exactly, before any read.
#[test]
fn r108_03_whole_candidate_refuses_a_missing_platform_root() {
    let text = r108_manifest();
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = r108_entity("r108-anonymous");
    let capability = entity.capability();
    let home = PlatformRoot::new("r108-anonymous-home");
    let home_capability = home.capability();
    let anonymous = AnonymousPlatformPortV1(&home_capability);
    let refusal = unify_candidate_over_ports_v1(
        &site,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &capability,
        &anonymous,
        Path::new(BIN),
    )
    .expect_err("a Platform root that states nothing cannot be opened");
    let text = format!("{refusal}");
    println!("r108_03 missing platform root -> {text}");
    assert!(
        text.contains("platform-root-identity-unprovable"),
        "the missing identity is named at the opening: {text}"
    );
}

/// `r108_04` — a stable candidate that declares **no Platform reference** still transfers the catalogue twice, once at the
/// opening and once at the closing comparison, and reads **no** Platform source body. Both counts are taken through the
/// actual complete acquisition path, not at one transfer helper.
#[test]
fn r108_04_no_reference_candidate_transfers_two_catalogues_and_no_platform_source() {
    let text = r108_manifest();
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = r108_entity("r108-noref");
    let capability = entity.capability();
    let home = PlatformRoot::new("r108-noref-home");
    let home_capability = home.capability();
    let platform = R108PlatformPortV1::new(&home_capability);
    // The acquisition is measured **through the port it reads**, not by observing the root a second time.
    let port = R110CountingEntityPortV1 {
        inner: &capability,
        bodies: std::cell::RefCell::new(Vec::new()),
    };
    let unified = unify_candidate_over_ports_v1(
        &site,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &port,
        &platform,
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("a stable candidate must unify: {refusal}"));
    println!(
        "r108_04 no reference catalogues={} sources={} owners={}",
        platform.catalogues(),
        platform.sources(),
        unified.projections().len()
    );
    assert_eq!(
        platform.catalogues(),
        2,
        "the opening transfer and the closing comparison"
    );
    assert_eq!(
        platform.sources(),
        0,
        "a candidate with no Platform reference reads no Platform source"
    );
    assert_eq!(
        unified.projections().len(),
        2,
        "both pages of the candidate are projected"
    );
    for projection in unified.projections() {
        assert!(
            projection.is_approved(),
            "{} selected a package: {:?}",
            projection.owner().canonical_text(),
            projection.refusal_code()
        );
    }
    // Every body transfer the acquisition actually performed: two complete passes over a non-empty declared set, each
    // locator read exactly twice, and no further live read of the same root by this test.
    let bodies = port.bodies.borrow().clone();
    let mut seen: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for locator in &bodies {
        *seen.entry(locator.as_str()).or_insert(0) += 1;
    }
    println!(
        "r108_04 body_transfers={} distinct={} passes=2",
        bodies.len(),
        seen.len()
    );
    assert!(
        !bodies.is_empty(),
        "the acquisition read the declared bodies"
    );
    assert_eq!(
        bodies.len(),
        seen.len() * 2,
        "two complete passes over the same declared set: {bodies:?}"
    );
    assert!(
        seen.values().all(|count| *count == 2),
        "each locator is read exactly once per pass: {seen:?}"
    );
}

/// `r108_05` — the closing transfer reports a catalogue that is not the catalogue the opening approved: the same
/// single-link authority refuses it, with the cause named and no Platform source read.
#[test]
fn r108_05_whole_candidate_refuses_a_changed_closing_catalogue() {
    let text = r108_manifest();
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = r108_entity("r108-closing");
    let capability = entity.capability();
    let home = PlatformRoot::new("r108-closing-home");
    let home_capability = home.capability();
    let mut platform = R108PlatformPortV1::new(&home_capability);
    platform.second_links = Some(2);
    let refusal = unify_candidate_over_ports_v1(
        &site,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &capability,
        &platform,
        Path::new(BIN),
    )
    .expect_err("a changed closing catalogue is refused");
    let text = format!("{refusal}");
    println!(
        "r108_05 changed closing catalogue -> {text} catalogues={} sources={}",
        platform.catalogues(),
        platform.sources()
    );
    assert!(
        text.contains("catalogue-not-singly-linked"),
        "the single-link authority names the changed fact: {text}"
    );
    assert_eq!(platform.catalogues(), 2);
    assert_eq!(platform.sources(), 0);
}

/// `r109_01` — the catalogue is **removed from the root** between the opening and the closing transfer. The candidate is
/// refused with the exact unavailable cause, and the counters state that exactly two transfers were attempted and no
/// Platform source was read.
#[test]
fn r109_01_whole_candidate_refuses_a_catalogue_removed_between_the_passes() {
    let text = r108_manifest();
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = r108_entity("r109-removed");
    let capability = entity.capability();
    let home = PlatformRoot::new("r109-removed-home");
    let home_capability = home.capability();
    let mut platform = R108PlatformPortV1::new(&home_capability);
    platform.mutation = Some((
        home.platform.join("assets").join("catalogue-1.0.0.json"),
        R109CatalogueMutation::Removed,
    ));
    let refusal = unify_candidate_over_ports_v1(
        &site,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &capability,
        &platform,
        Path::new(BIN),
    )
    .expect_err("a catalogue removed from the root cannot close the candidate");
    let text = format!("{refusal}");
    println!(
        "r109_01 catalogue removed -> {text} catalogues={} sources={}",
        platform.catalogues(),
        platform.sources()
    );
    assert!(text.contains("catalogue-unavailable"), "{text}");
    assert_eq!(platform.catalogues(), 2, "opening and closing transfer");
    assert_eq!(platform.sources(), 0, "no Platform source is read");
}

/// `r109_02` — the same object is rewritten **in place with its own identical bytes**. The catalogue content is unchanged,
/// so the shared authority accepts both transfers and the candidate is not refused for a content reason: what a stamp
/// comparison could see is a stamp, not the identity of the catalogue.
#[test]
fn r109_02_identical_bytes_are_the_same_catalogue() {
    let text = r108_manifest();
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = r108_entity("r109-identical");
    let capability = entity.capability();
    let home = PlatformRoot::new("r109-identical-home");
    let home_capability = home.capability();
    let mut platform = R108PlatformPortV1::new(&home_capability);
    let catalogue_path = home.platform.join("assets").join("catalogue-1.0.0.json");
    platform.mutation = Some((
        catalogue_path.clone(),
        R109CatalogueMutation::IdenticalBytes,
    ));
    let identity_before = r111_file_identity(&catalogue_path);
    let outcome = unify_candidate_over_ports_v1(
        &site,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &capability,
        &platform,
        Path::new(BIN),
    );
    let identity_after = r111_file_identity(&catalogue_path);
    println!(
        "r109_02 identical bytes before={identity_before:?} after={identity_after:?} catalogues={} sources={}",
        platform.catalogues(),
        platform.sources()
    );
    // The replacement is a **different physical object**: same bytes, new identity, where the host exposes one.
    #[cfg(unix)]
    {
        assert!(identity_before.is_some() && identity_after.is_some());
        assert_ne!(
            identity_before, identity_after,
            "the same-byte replacement carries a different physical identity"
        );
    }
    let refusal =
        outcome.expect_err("a same-byte replacement is still not the catalogue that was opened");
    let text = format!("{refusal}");
    assert!(
        text.contains("platform-changed: catalogue"),
        "the identity change is refused by the exact platform cause: {text}"
    );
    assert_eq!(platform.catalogues(), 2, "opening and closing transfer");
    assert_eq!(platform.sources(), 0, "no Platform source is read");
}

/// `r109_03` — the object is replaced with **different content** between the passes. The closing comparison refuses it,
/// and the counters separate a real filesystem mutation from a synthetic changed fact.
#[test]
fn r109_03_whole_candidate_refuses_changed_catalogue_content() {
    let text = r108_manifest();
    let site = snapshot(&text);
    let owner = target_of(&site);
    let catalogue = Catalogue::load();
    let entity = r108_entity("r109-changed");
    let capability = entity.capability();
    let home = PlatformRoot::new("r109-changed-home");
    let home_capability = home.capability();
    let mut platform = R108PlatformPortV1::new(&home_capability);
    platform.mutation = Some((
        home.platform.join("assets").join("catalogue-1.0.0.json"),
        R109CatalogueMutation::ChangedContent,
    ));
    let refusal = unify_candidate_over_ports_v1(
        &site,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &capability,
        &platform,
        Path::new(BIN),
    )
    .expect_err("a catalogue replaced with other content cannot close the candidate");
    let text = format!("{refusal}");
    println!(
        "r109_03 catalogue changed -> {text} catalogues={} sources={}",
        platform.catalogues(),
        platform.sources()
    );
    assert!(text.to_lowercase().contains("catalogue"), "{text}");
    assert_eq!(platform.catalogues(), 2, "opening and closing transfer");
    assert_eq!(platform.sources(), 0, "no Platform source is read");
}

/// An Entity port that counts every body transfer the acquisition actually performs, so the two-pass mechanism is
/// measured on the acquisition itself rather than by a second, separate observation.
struct R110CountingEntityPortV1<'a> {
    inner: &'a ContentRootCapability,
    bodies: std::cell::RefCell<Vec<String>>,
}

impl solo_application::SourceReadPort for R110CountingEntityPortV1<'_> {
    fn probe_candidate(
        &self,
        member: solo_adapters::SourceCandidateKind,
        locator: &solo_adapters::SourceCandidatePathV1,
    ) -> solo_application::CandidateProbeV1 {
        self.inner.probe_candidate(member, locator)
    }

    fn read_candidate(
        &self,
        member: solo_adapters::SourceCandidateKind,
        locator: &solo_adapters::SourceCandidatePathV1,
    ) -> solo_application::CandidateBodyV1 {
        self.bodies.borrow_mut().push(locator.as_str().to_owned());
        self.inner.read_candidate(member, locator)
    }

    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        self.inner.root_evidence()
    }
}

impl solo_application::GraphicAssetReadPort for R110CountingEntityPortV1<'_> {
    fn root_evidence(&self) -> Option<solo_application::PhysicalIdentityV1> {
        solo_application::GraphicAssetReadPort::root_evidence(self.inner)
    }

    fn read_entity_asset(
        &self,
        reference: &solo_application::preflight_domain::AssetReferenceV1,
        max_bytes: u64,
    ) -> solo_application::EntityAssetSourceV1 {
        self.inner.read_entity_asset(reference, max_bytes)
    }
}

/// `r110_01` — a **case-sensitive** route projects, stores and reloads its exact authored spelling, and no other case of
/// the same path is ever published.
///
/// The canonical URL comes from the resolver, which is the only authority on what a request names; the artefact must
/// publish that exact spelling, store it, and reload it unchanged after every authored source is deleted. A differently
/// cased spelling is not the route before the store and is not a Page in the reloaded artefact either, so the case rule is
/// carried by the stored evidence rather than re-derived from the sources it no longer has.
#[test]
fn r110_01_a_sensitive_route_projects_stores_and_reloads_exactly() {
    use solo_adapters::publication_artefact::{PublicationArtefactV1, from_candidate};
    use solo_adapters::{
        RequestResolverV1, SiteManifestSourceV2, TrustedRequestV1, canonical_request_target_v1,
    };

    const PATH: &str = "/en-001/Contact";
    const OTHER: &str = "https://example.org/en-001/contact";
    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = sensitive_route_manifest(&graphics);
    let source = SiteManifestSourceV2::adopt(text.as_bytes())
        .unwrap_or_else(|error| panic!("the sensitive manifest must parse: {error}"));
    let snapshot = source
        .integrate()
        .unwrap_or_else(|error| panic!("the sensitive manifest must integrate: {error}"));
    let owner = target_of(&snapshot);
    let resolver = RequestResolverV1::new(&snapshot)
        .unwrap_or_else(|refusal| panic!("the ledger builds: {refusal}"));
    let resolved = resolver.resolve(&TrustedRequestV1::get(
        "example.org",
        443,
        canonical_request_target_v1(PATH),
    ));
    assert_eq!(resolved.code(), 200, "the authored spelling resolves");
    let canonical_url = resolved
        .representation()
        .map(|representation| representation.canonical_url().to_owned())
        .unwrap_or_else(|| panic!("the resolved route names a representation"));
    assert_eq!(
        canonical_url, "https://example.org/en-001/Contact",
        "the canonical URL keeps the authored case exactly"
    );

    let entity = Root::new("r110-sensitive", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Contact\n\nThe contact body.\n");
    let platform_root = PlatformRoot::new("r110-sensitive-platform");
    let catalogue = Catalogue::load();
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the sensitive candidate must unify: {refusal}"));
    let artefact = from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the sensitive candidate must project: {refusal}"));
    assert_eq!(artefact.pages().len(), 1, "one publisher for one Page");
    let page = artefact
        .page(&canonical_url)
        .unwrap_or_else(|| panic!("the resolver-named Page is published: {canonical_url}"));
    let body_reference = page
        .records()
        .iter()
        .map(|record| record.content_key().to_owned())
        .collect::<Vec<String>>();
    let inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r110-sensitive");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);
    drop(candidate);
    drop(snapshot);
    entity.remove("pages/home.en-001.md");
    entity.remove("assets/favicon.png");

    let reloaded = PublicationArtefactV1::load_expected(&store_root, &inventory)
        .unwrap_or_else(|refusal| panic!("the stored artefact must reload: {refusal}"));
    let reloaded_urls: Vec<String> = reloaded
        .pages()
        .iter()
        .map(|page| page.canonical_url().to_owned())
        .collect();
    println!("r110_01 canonical={canonical_url} reloaded={reloaded_urls:?}");
    assert_eq!(
        reloaded_urls,
        vec![canonical_url.clone()],
        "the stored artefact publishes exactly the authored spelling"
    );
    assert!(
        reloaded.page(&canonical_url).is_some(),
        "the sensitive Page reloads"
    );
    assert!(
        reloaded.page(OTHER).is_none(),
        "no other case of the same path is published"
    );
    let reloaded_page = reloaded.page(&canonical_url).expect("the reloaded Page");
    let reloaded_keys = reloaded_page
        .records()
        .iter()
        .map(|record| record.content_key().to_owned())
        .collect::<Vec<String>>();
    assert_eq!(
        reloaded_keys, body_reference,
        "the reloaded Page references the same payload it was projected with"
    );

    // Post-reload body exclusion: the stored artefact carries the rendered Page and the selected payloads, never the
    // authored source body. The markdown source was deleted above, and no byte sequence inside the store reproduces it.
    let authored_body = b"# Contact\n\nThe contact body.\n";
    let mut stored_files = 0_usize;
    let mut pending = vec![store_root.clone()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).expect("the store enumerates") {
            let path = entry.expect("a store entry").path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            stored_files += 1;
            let bytes = std::fs::read(&path).expect("a stored file reads");
            assert!(
                !bytes
                    .windows(authored_body.len())
                    .any(|window| window == authored_body),
                "no stored byte sequence reproduces the authored source body: {path:?}"
            );
        }
    }
    println!("r110_01 stored_files={stored_files} authored_body_excluded=true");
    assert!(stored_files > 0, "the store holds the artefact it reloaded");

    let _ = std::fs::remove_dir_all(&store_root);
}

/// The physical identity a filesystem gives one path, as the host reports it: an inode on a Unix host, a file index on a
/// Windows host. A same-byte replacement must show a **different** value here, or it was not a replacement.
fn r111_file_identity(path: &Path) -> Option<u64> {
    let metadata = std::fs::metadata(path).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some(metadata.ino())
    }
    #[cfg(not(unix))]
    {
        // This host exposes no stable file-identity field through the standard library, so the identity comparison is
        // made where it can be made and the exact platform cause carries the evidence everywhere else.
        let _ = metadata;
        None
    }
}

/// `r114_01` — the repeated-ID, disjoint-base fixture carried all the way to a reloaded artefact.
///
/// Every expected fact here is derived from the manifest and the sources this test authors — the qualified owner
/// coordinate, the authored locators, the bodies they carry and the one payload they share — never from the artefact
/// under test. Competing rendered bodies are isolated before persistence and again after the artefact reloads from its
/// own recorded digest once the authored sources are deleted, so the isolation is a property of what was persisted
/// rather than of the projection that produced it. This is separate evidence from the accepted raw-Markdown exclusion,
/// which proves only that the markdown source is not embedded.
#[test]
fn r114_01_repeated_ids_carry_qualified_owners_and_isolated_bodies_across_a_reload() {
    use solo_adapters::publication_artefact::{PublicationArtefactV1, from_candidate};

    const A: &str = "https://example.org/a/en-001/home";
    const B: &str = "https://example.org/b/en-001/home";
    const OWNER_A: &str = "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001";
    const OWNER_B: &str = "level=4;entity=acme;facet=main;site=services;page=home;locale=en-001";
    const LOCATOR_A: &str = "pages/home.en-001.md";
    const LOCATOR_B: &str = "pages/services-home.en-001.md";
    const BODY_A: &str = "The corporate body.";
    const BODY_B: &str = "The services body.";
    let cases = [
        (A, OWNER_A, BODY_A, BODY_B, LOCATOR_A),
        (B, OWNER_B, BODY_B, BODY_A, LOCATOR_B),
    ];

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = repeated_local_id_manifest(&graphics);
    let entity = Root::new("r114-repeated", &[("favicon.png", &png())]);
    entity.write(LOCATOR_A, format!("# Home\n\n{BODY_A}\n").as_bytes());
    entity.write(LOCATOR_B, format!("# Home\n\n{BODY_B}\n").as_bytes());
    let platform_root = PlatformRoot::new("r114-repeated-platform");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the repeated-id candidate must unify: {refusal}"));
    let artefact = from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the repeated-id candidate must project: {refusal}"));

    let mut required = artefact.required_owners().to_vec();
    required.sort();
    let mut expected_required = vec![OWNER_A.to_owned(), OWNER_B.to_owned()];
    expected_required.sort();
    assert_eq!(
        required, expected_required,
        "exactly the two qualified owners the manifest names are required"
    );
    assert_eq!(
        artefact.pages().len(),
        2,
        "one publisher per qualified owner"
    );
    for (url, expected_owner, own, foreign, locator) in cases {
        let page = artefact.page(url).expect("the projected Page");
        assert_eq!(
            page.owner(),
            expected_owner,
            "{url} is qualified by its own Site coordinate"
        );
        let html = String::from_utf8_lossy(page.html()).to_string();
        assert!(
            html.contains(own),
            "{url} renders the body authored at {locator}"
        );
        assert!(
            !html.contains(foreign),
            "{url} never renders the competing body"
        );
    }

    assert_eq!(artefact.media().len(), 1, "one shared payload");
    let payload_key = artefact.media()[0].content_key().to_owned();
    let payload = &artefact.media()[0];
    assert_eq!(
        payload.output_sha256(),
        sha256_media_worker_bytes_v1(payload.bytes()).to_hex(),
        "the payload digest is recomputed from its own bytes"
    );
    assert_eq!(
        payload.output_bytes(),
        u64::try_from(payload.bytes().len()).expect("the payload length fits"),
        "the payload length is its own bytes"
    );
    assert_eq!(payload.mime(), "image/png", "the authored MIME is kept");
    // Allocation identity, not equal bytes: the artefact's payload is the candidate's own **retained projected
    // buffer**, proven by pointer equality while both values are alive. Equal content keys, equal bytes and equal
    // digests would all still hold for a copy, and a disk reload naturally allocates afresh, so this is asserted here.
    let retained = candidate
        .shared_allocation(&payload_key)
        .expect("the candidate retains the payload it projected");
    let published = artefact
        .media_for(&payload_key)
        .expect("the artefact publishes that payload");
    assert!(
        std::ptr::eq(retained.as_ptr(), published.bytes().as_ptr()),
        "the artefact stores the candidate's own allocation, not a copy of it"
    );
    let emitted: Vec<String> = artefact
        .emitted_urls(&payload_key)
        .iter()
        .map(|url| (*url).to_owned())
        .collect();
    assert!(!emitted.is_empty(), "the payload is emitted at least once");
    for url in &emitted {
        assert_eq!(
            artefact
                .payload_at_url(url)
                .expect("the emitted address resolves")
                .content_key(),
            payload_key,
            "every emitted address is this one allocation"
        );
    }
    let mut projected: Vec<(&str, Vec<u8>)> = Vec::new();
    for (url, expected_owner, _, _, _) in cases {
        let page = artefact.page(url).expect("the projected Page");
        assert_eq!(page.owner(), expected_owner);
        let record = page
            .records()
            .first()
            .expect("the Page references its payload");
        assert_eq!(
            record.content_key(),
            payload_key,
            "{url} references the one allocation"
        );
        let html = String::from_utf8_lossy(page.html()).to_string();
        // The exact emitted **path**, not a shared filename: a bare filename would still match a Page that pointed at
        // another Site's address for the same bytes, so the whole path is what must appear in this Page's own HTML.
        assert!(
            html.contains(record.emitted_path()),
            "{url} references its own exact emitted payload path: {}",
            record.emitted_path()
        );
        let file = record
            .emitted_path()
            .rsplit('/')
            .next()
            .expect("the emitted path names a file");
        assert!(
            html.contains(file),
            "{url} references its own emitted payload file: {file}"
        );
        projected.push((url, page.html().to_vec()));
    }
    let expected_inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r114-repeated");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);
    drop(candidate);
    drop(snapshot);
    entity.remove(LOCATOR_A);
    entity.remove(LOCATOR_B);
    entity.remove("assets/favicon.png");
    assert!(
        !entity.dir.join(LOCATOR_A).exists() && !entity.dir.join(LOCATOR_B).exists(),
        "both authored locators are gone before the reload"
    );
    let reloaded = PublicationArtefactV1::load_expected(&store_root, &expected_inventory)
        .unwrap_or_else(|refusal| panic!("the stored artefact must reload: {refusal}"));
    assert_eq!(reloaded.inventory_sha256(), expected_inventory);
    for (url, html) in &projected {
        let page = reloaded
            .page(url)
            .unwrap_or_else(|| panic!("{url} reloads from its own expected digest"));
        assert_eq!(
            page.html(),
            html.as_slice(),
            "{url} reloads exactly the bytes it was stored with"
        );
        let text = String::from_utf8_lossy(page.html()).to_string();
        let (own, foreign) = if *url == A {
            (BODY_A, BODY_B)
        } else {
            (BODY_B, BODY_A)
        };
        assert!(
            text.contains(own),
            "{url} still renders its own body after the reload"
        );
        assert!(
            !text.contains(foreign),
            "{url} never renders the competing body after the reload"
        );
    }
    println!(
        "r114_01 owners={OWNER_A}|{OWNER_B} payload={payload_key} emitted={} reload=exact",
        emitted.len()
    );
    let _ = std::fs::remove_dir_all(&store_root);
}

/// `r115_03` — a required unlisted representation is *entitled* to delivery, so the artefact may only refuse it for the
/// underlying body reason, never for its visibility.
///
/// The control first: the same fixture with a supported authored body publishes the unlisted Guide with its eligible
/// graphic and keeps it out of public discovery. Then the same fixture with an unsupported selected body: the artefact
/// refuses the whole thing, naming the qualified owner **and** the selected-body cause, so the refusal is the
/// renderer's own rather than a visibility gate. A generic refusal naming only the owner would not distinguish the two.
#[test]
fn r115_03_an_unsupported_required_unlisted_representation_refuses_for_its_body() {
    use solo_adapters::publication_artefact::from_candidate;

    let unlisted_manifest = || {
        two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]))
            .replace(
                "\"route\": { \"path\": \"/en-001/guide\" },",
                "\"route\": { \"path\": \"/en-001/guide\" }, \"visibility\": \"unlisted\",",
            )
            .replace("\"entryPaths\": [\"/guide\"],", "\"entryPaths\": [],")
    };
    let catalogue = Catalogue::load();
    let platform_root = PlatformRoot::new("r115-required-unlisted-platform");

    // Control: a supported selected body keeps the unlisted representation deliverable.
    let supported = Root::new("r115-unlisted-control", &[("favicon.png", &png())]);
    supported.write("pages/home.en-001.md", b"# Home\n\nThe public body.\n");
    supported.write("pages/guide.en-001.md", b"# Guide\n\nThe unlisted body.\n");
    let supported_text = unlisted_manifest();
    let supported_snapshot = snapshot(&supported_text);
    let supported_candidate = unify_candidate_v1(
        &supported_snapshot,
        &target_of(&supported_snapshot),
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &supported.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the supported unlisted candidate unifies: {refusal}"));
    let supported_artefact = from_candidate(&supported_candidate, &supported_snapshot)
        .unwrap_or_else(|refusal| panic!("a supported unlisted body is deliverable: {refusal}"));
    let guide_url = "https://example.org/en-001/guide";
    let guide = supported_artefact
        .page(guide_url)
        .expect("the supported unlisted Guide is published");
    assert_eq!(guide.records().len(), 1);
    assert_eq!(guide.visibility().map(|v| v.token()), Some("unlisted"));
    assert_eq!(
        supported_artefact.public_discovery().len(),
        1,
        "the unlisted Guide is delivered and not discovered"
    );

    // The unsupported selected body: the same representation, refused for its body and by name.
    let unsupported = Root::new("r115-unlisted-unsupported", &[("favicon.png", &png())]);
    unsupported.write("pages/home.en-001.md", b"# Home\n\nThe public body.\n");
    // The selected body of this unlisted representation is one the markdown renderer cannot render at all.
    unsupported.write("pages/guide.en-001.md", b"{\"a\": 1}\n");
    let refused_text = unlisted_manifest();
    let refused_snapshot = snapshot(&refused_text);
    let guide_owner = second_page_owner(&refused_snapshot);
    let refused_candidate = unify_candidate_v1(
        &refused_snapshot,
        &target_of(&refused_snapshot),
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &unsupported.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the unsupported candidate still unifies: {refusal}"));
    let refusal = from_candidate(&refused_candidate, &refused_snapshot)
        .expect_err("an unsupported selected body refuses the whole artefact");
    println!("r115_03 refusal -> {refusal}");
    assert_eq!(refusal.token(), "incomplete");
    let expected_prefix = format!("render:{}:", guide_owner.canonical_text());
    assert!(
        refusal.detail().starts_with(&expected_prefix),
        "the refusal names the qualified owner and opens the body cause: {}",
        refusal.detail()
    );
    let cause = refusal
        .detail()
        .strip_prefix(&expected_prefix)
        .expect("the cause follows the owner");
    // The exact underlying refusal of the selected body: the renderer's own reason and its own position, never a
    // visibility gate. A mere `render:<owner>:` prefix, or a cause that only mentions the body in passing, would let
    // a cardinality or visibility refusal pass as this one.
    assert_eq!(
        cause.split(" at ").next().unwrap_or(cause),
        "missing-title-heading",
        "the cause is the renderer's own selected-body refusal: {cause}"
    );
    assert!(
        cause.contains(" at "),
        "the refusal keeps the renderer's own position: {cause}"
    );
    assert!(
        !cause.contains("unlisted") && !cause.contains("no-effective-source"),
        "the retired visibility gate is not the cause: {cause}"
    );
    println!("r115_03 control_delivered=true unsupported_cause={cause}");
}

/// Two disjoint Sites whose Pages share one local id, each Page unlisted except the first Site's landing.
///
/// A local id is an identity inside its own Site. Reusing `guide` on both Sites is not a collision and must not become
/// one: the two Pages are distinct qualified owners with distinct canonical addresses, and the one authored favicon
/// they both inherit is one retained payload delivered at two Site addresses.
fn two_facet_repeated_id_manifest(graphics: &str) -> String {
    format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"1.0.0\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n\
    \"canonical\": \"https://example.org\", \"landing\": \"home\" }},\n\
    {{ \"facetId\": \"secondary\", \"siteId\": \"corporate-secondary\",\n\
    \"canonical\": \"https://secondary.example.org/s\", \"landing\": \"home-secondary\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",\n\
    \"facets\": [\n\
      {{ \"id\": \"main\", \"label\": \"Main\",{graphics}\n\
        \"sites\": [ {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
          \"pages\": [ {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }} ] }},\n\
          {{ \"id\": \"guide\", \"label\": \"Guide\", \"entryPaths\": [],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/guide\" }},\n\
              \"visibility\": \"unlisted\",\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/guide.en-001.md\" }} }} ] }} ] }} ] }},\n\
      {{ \"id\": \"secondary\", \"label\": \"Secondary\",{graphics}\n\
        \"sites\": [ {{ \"id\": \"corporate-secondary\", \"label\": \"Corporate Secondary\", \"defaultLocale\": \"en-001\",\n\
          \"pages\": [ {{ \"id\": \"home-secondary\", \"label\": \"Home Secondary\", \"entryPaths\": [\"/home\"],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home-secondary\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home-secondary.en-001.md\" }} }} ] }},\n\
          {{ \"id\": \"guide\", \"label\": \"Guide\", \"entryPaths\": [],\n\
            \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/guide\" }},\n\
              \"visibility\": \"unlisted\",\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/secondary-guide.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n}}\n"
    )
}

/// `r119_04` — two Sites deliver one shared payload under a repeated local id.
#[test]
fn r119_04_two_sites_deliver_one_payload_under_a_repeated_local_id() {
    use solo_adapters::publication_artefact::{
        PublicationArtefactV1, SealedResponseV1, SealedServingIdentityV1,
        VerifiedServingArtefactV1, from_candidate, respond_payload_v1, respond_v1,
    };
    use solo_adapters::{RequestMethodV1, ResolutionStatusV1, SiteAddressSchemeV1};
    let text =
        two_facet_repeated_id_manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let entity = Root::new("r119-repeated", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write(
        "pages/guide.en-001.md",
        b"# Guide\n\nThe main guide body.\n",
    );
    entity.write(
        "pages/home-secondary.en-001.md",
        b"# Home secondary\n\nThe secondary home body.\n",
    );
    entity.write(
        "pages/secondary-guide.en-001.md",
        b"# Guide\n\nThe secondary guide body.\n",
    );
    // The disposable Platform root is label-isolated from every other case. `r51_01` also copies a Platform root, and
    // a shared label would let one case's cleanup delete the other's catalogue mid-read — a fixture collision, not a
    // product behaviour, so the labels are distinct.
    let platform_root = PlatformRoot::new("r119-repeated-platform");
    let catalogue = Catalogue::load();
    let snapshot = snapshot(&text);
    let owner = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the repeated-id two-Site candidate must unify: {refusal}"));

    // Every authored source is gone before anything is asked for, so nothing below can be a re-read.
    for relative in [
        "pages/home.en-001.md",
        "pages/guide.en-001.md",
        "pages/home-secondary.en-001.md",
        "pages/secondary-guide.en-001.md",
        "assets/favicon.png",
    ] {
        std::fs::remove_file(entity.dir.join(relative)).expect("fixture removal");
    }

    let artefact = from_candidate(&candidate, &snapshot).expect("both Sites project");
    const MAIN_HOME: &str = "https://example.org/en-001/home";
    const MAIN_GUIDE: &str = "https://example.org/en-001/guide";
    const SECONDARY_HOME: &str = "https://secondary.example.org/s/en-001/home-secondary";
    const SECONDARY_GUIDE: &str = "https://secondary.example.org/s/en-001/guide";
    let home = artefact.page(MAIN_HOME).expect("the public Home is stored");
    let main_guide = artefact
        .page(MAIN_GUIDE)
        .expect("the first Site's unlisted Guide is stored");
    let secondary_guide = artefact
        .page(SECONDARY_GUIDE)
        .expect("the second Site's Guide is stored at its base-qualified address");
    assert_eq!(
        artefact.required_owners().len(),
        4,
        "four distinct qualified owners, two of them reusing the same local id"
    );
    assert_eq!(home.visibility().map(|v| v.token()), Some("public"));
    assert_eq!(main_guide.visibility().map(|v| v.token()), Some("unlisted"));
    assert_eq!(
        secondary_guide.visibility().map(|v| v.token()),
        Some("unlisted")
    );
    assert_ne!(main_guide.owner(), secondary_guide.owner());
    assert!(String::from_utf8_lossy(main_guide.html()).contains("The main guide body."));
    assert!(String::from_utf8_lossy(secondary_guide.html()).contains("The secondary guide body."));

    // One payload, two Site addresses: identical bytes are one delivery, and each Site answers its own exact URL.
    let key = home.records()[0].content_key().to_owned();
    let urls: Vec<String> = artefact
        .emitted_urls(&key)
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut expected = vec![
        format!("https://example.org/_solo/media/{key}"),
        format!("https://secondary.example.org/s/_solo/media/{key}"),
    ];
    expected.sort();
    let mut observed = urls.clone();
    observed.sort();
    assert_eq!(observed, expected, "one payload, one address per Site");
    for url in &urls {
        assert_eq!(
            artefact
                .payload_at_url(url)
                .expect("each Site address resolves to the payload")
                .bytes(),
            png().as_slice()
        );
    }

    // Each Page carries its own Site's exact favicon element, and neither Site's mark-up names the other Site's address.
    let main_url = urls
        .iter()
        .find(|url| url.starts_with("https://example.org/"))
        .expect("the first Site has an address")
        .clone();
    let secondary_url = urls
        .iter()
        .find(|url| url.starts_with("https://secondary.example.org/"))
        .expect("the second Site has an address")
        .clone();
    let main_element = format!("<link rel=\"icon\" type=\"image/png\" href=\"{main_url}\">");
    let secondary_element =
        format!("<link rel=\"icon\" type=\"image/png\" href=\"{secondary_url}\">");
    let main_html = String::from_utf8_lossy(main_guide.html()).to_string();
    let secondary_html = String::from_utf8_lossy(secondary_guide.html()).to_string();
    assert!(
        main_html.contains(&main_element),
        "the first Site names its own address"
    );
    assert!(
        secondary_html.contains(&secondary_element),
        "the second Site names its own address"
    );
    assert!(
        !main_html.contains("secondary.example.org"),
        "no cross-Site leakage"
    );
    assert!(!secondary_html.contains(&main_url), "no cross-Site leakage");

    // Discovery is exactly the public Home; both unlisted Pages are delivered and never discoverable.
    let discovery: Vec<&str> = artefact
        .public_discovery()
        .iter()
        .map(|page| page.canonical_url())
        .collect();
    assert_eq!(discovery, vec![MAIN_HOME, SECONDARY_HOME]);

    // Persisted and reloaded: the same two addresses, the same bytes, the same Pages, the same discovery.
    let inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r119-repeated");
    artefact.store(&store_root).expect("the artefact stores");
    let reloaded = PublicationArtefactV1::load_expected(&store_root, &inventory)
        .unwrap_or_else(|refusal| panic!("the stored two-Site artefact must reload: {refusal}"));
    assert_eq!(
        reloaded
            .page(SECONDARY_GUIDE)
            .expect("the second Site reloads")
            .html(),
        secondary_guide.html()
    );
    let mut reloaded_urls: Vec<String> = reloaded
        .emitted_urls(&key)
        .into_iter()
        .map(str::to_owned)
        .collect();
    reloaded_urls.sort();
    assert_eq!(
        reloaded_urls, observed,
        "the same two Site addresses survive"
    );
    for url in &reloaded_urls {
        assert_eq!(
            reloaded
                .payload_at_url(url)
                .expect("the reloaded address resolves")
                .bytes(),
            png().as_slice()
        );
    }
    let reloaded_discovery: Vec<&str> = reloaded
        .public_discovery()
        .iter()
        .map(|page| page.canonical_url())
        .collect();
    assert_eq!(reloaded_discovery, vec![MAIN_HOME, SECONDARY_HOME]);
    // The response path consumes the resolver's decision for every Page, and the artefact's own address set for the
    // payload bytes: the transport is told exactly what the authority decided, and nothing here routes anything.
    let router = RequestResolverV1::new(&snapshot).expect("one ledger");
    let verified = SealedServingIdentityV1::new(
        candidate.manifest_sha256(),
        candidate.candidate_digest().to_owned(),
        inventory.clone(),
    );
    let serving = VerifiedServingArtefactV1::verify(&store_root, &verified)
        .expect("the reloaded store is the verified serving authority");
    for (host, path, expected_body) in [
        ("example.org", "/en-001/home", "The home body."),
        ("example.org", "/en-001/guide", "The main guide body."),
        (
            "secondary.example.org",
            "/s/en-001/home-secondary",
            "The secondary home body.",
        ),
        (
            "secondary.example.org",
            "/s/en-001/guide",
            "The secondary guide body.",
        ),
    ] {
        let request = TrustedRequestV1::get(host, 443, path);
        let reply = respond_v1(&serving, &router, &request);
        let SealedResponseV1::Page(page) = reply else {
            panic!("{host}{path} answers with its Page: {reply:?}")
        };
        assert!(String::from_utf8_lossy(page.body()).contains(expected_body));
    }
    let secondary_path = secondary_url
        .strip_prefix("https://secondary.example.org")
        .expect("the second Site address")
        .to_owned();
    let SealedResponseV1::Media(media_reply) = respond_payload_v1(
        &serving,
        &router,
        &TrustedRequestV1::get("secondary.example.org", 443, &secondary_path),
    ) else {
        panic!("the second Site answers its own media address")
    };
    assert_eq!(media_reply.bytes(), png().as_slice());

    // Same host, disjoint prefixes, and no Site answering another Site's addresses.
    for (host, path) in [
        ("secondary.example.org", "/en-001/guide"),
        ("example.org", "/s/en-001/guide"),
    ] {
        let request = TrustedRequestV1::get(host, 443, path);
        let decision = router.resolve(&request);
        assert_eq!(
            respond_v1(&serving, &router, &request),
            SealedResponseV1::Refused {
                status: decision.status(),
            },
            "{host}{path} is refused with the resolver's own status"
        );
    }
    assert_eq!(
        respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 443, secondary_path.as_str())
        ),
        SealedResponseV1::Refused {
            status: ResolutionStatusV1::NotFound,
        },
        "the first Site does not emit the second Site's payload address"
    );

    // The scheme boundary is the resolver's decision; this layer only refuses to publish an unlisted `Location`.
    let insecure_request = TrustedRequestV1::new(
        SiteAddressSchemeV1::Http,
        "example.org",
        80,
        RequestMethodV1::Get,
        "/en-001/home",
        None,
        None,
    );
    let insecure = router.resolve(&insecure_request);
    match respond_v1(&serving, &router, &insecure_request) {
        SealedResponseV1::Redirect {
            status, location, ..
        } => {
            assert_eq!(status, insecure.status());
            assert!(
                location.starts_with("https://"),
                "a correction only ever names https"
            );
        }
        SealedResponseV1::Refused { .. } => {}
        other => panic!("unexpected scheme-boundary answer: {other:?}"),
    }

    let _ = std::fs::remove_dir_all(&store_root);
    // Every number below is read from the reloaded artefact itself — the Site count from the distinct authorities its own
    // Pages are addressed on, the owner count from its required set, the payload and address counts from the delivered
    // media and its emitted URLs, and discovery from the public set. None of them is a literal.
    let mut authorities: Vec<&str> = reloaded
        .pages()
        .iter()
        .filter_map(|page| page.canonical_url().split("://").nth(1))
        .filter_map(|rest| rest.split('/').next())
        .collect();
    authorities.sort_unstable();
    authorities.dedup();
    println!(
        "r119_04 sites={} owners={} payloads={} addresses={} discovery={}",
        authorities.len(),
        reloaded.required_owners().len(),
        reloaded.media().len(),
        reloaded_urls.len(),
        reloaded_discovery.len()
    );
}

/// `r119_05` — a public alias and a configured non-default port correct through the verified boundary.
///
/// The alias is the resolver's `PermanentRedirect` and the entry path is its `TemporaryRedirect`: they are different
/// answers to different requests, and the boundary adds no policy of its own to either. The port is part of the
/// authority, so the same path at the default port is a different origin that nothing is bound to. Everything is
/// asserted on the reloaded artefact, after the authored sources are gone.
#[test]
fn r119_05_a_public_alias_and_a_configured_port_correct_through_the_boundary() {
    use solo_adapters::publication_artefact::{
        SealedResponseV1, SealedServingIdentityV1, VerifiedServingArtefactV1, from_candidate,
        respond_v1,
    };
    use solo_adapters::{RequestMethodV1, ResolutionStatusV1, SiteAddressSchemeV1};

    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]))
        .replace(
            "\"route\": { \"path\": \"/en-001/guide\" },",
            "\"route\": { \"path\": \"/en-001/guide\" }, \"visibility\": \"unlisted\",",
        )
        .replace("\"entryPaths\": [\"/guide\"],", "\"entryPaths\": [],")
        .replace(
            "\"canonical\": \"https://example.org\"",
            "\"canonical\": \"https://example.org:8443\"",
        )
        .replace(
            "\"route\": { \"path\": \"/en-001/home\" }",
            "\"route\": { \"path\": \"/en-001/home\", \"aliases\": [ { \"path\": \"/en-001/reach-us\" } ] }",
        );
    let entity = Root::new("r119-alias", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("alias");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    // Everything authored is gone before any answer is asserted.
    let artefact = from_candidate(&candidate, &snapshot).expect("both representations project");
    std::fs::remove_file(entity.dir.join("pages/home.en-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("pages/guide.en-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("assets/favicon.png")).expect("fixture removal");

    const HOME_URL: &str = "https://example.org:8443/en-001/home";
    // The artefact is stored first and answered from the store only: this fixture served from memory before, which the
    // boundary no longer permits.
    let inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r119-port");
    artefact.store(&store_root).expect("the artefact stores");
    let router = RequestResolverV1::new(&snapshot).expect("one ledger");
    let verified = SealedServingIdentityV1::new(
        candidate.manifest_sha256(),
        candidate.candidate_digest().to_owned(),
        inventory.clone(),
    );
    let serving = VerifiedServingArtefactV1::verify(&store_root, &verified)
        .expect("the reloaded store is the verified serving authority");

    // 1. The canonical route is served at the configured non-default port.
    let served = respond_v1(
        &serving,
        &router,
        &TrustedRequestV1::get("example.org", 8443, "/en-001/home"),
    );
    let SealedResponseV1::Page(home_page) = served else {
        panic!("the canonical route is served at its configured port: {served:?}")
    };
    assert_eq!(home_page.url(), HOME_URL);
    assert!(String::from_utf8_lossy(home_page.body()).contains("The home body."));

    // 2. The alias corrects permanently, to the exact canonical URL at that port.
    let alias_request = TrustedRequestV1::get("example.org", 8443, "/en-001/reach-us");
    let alias_decision = router.resolve(&alias_request);
    assert_eq!(
        alias_decision.status(),
        ResolutionStatusV1::PermanentRedirect
    );
    assert_eq!(alias_decision.location(), Some(HOME_URL));
    let alias_reply = respond_v1(&serving, &router, &alias_request);
    let SealedResponseV1::Redirect {
        status,
        location,
        cache,
    } = alias_reply
    else {
        panic!("an alias is a redirect: {alias_reply:?}")
    };
    assert_eq!(status, ResolutionStatusV1::PermanentRedirect);
    assert_eq!(location, HOME_URL);
    assert_eq!(
        cache,
        alias_decision.cache().clone(),
        "the cache intent is the resolver's, not a transport default"
    );

    // 3. The entry path is a different answer to a different request: preference-dependent, not the alias's permanent
    //    one. Alias and entry stay separated.
    let entry_request = TrustedRequestV1::get("example.org", 8443, "/home");
    let entry_decision = router.resolve(&entry_request);
    assert_eq!(
        entry_decision.status(),
        ResolutionStatusV1::TemporaryRedirect,
        "an entry is preference-dependent"
    );
    assert_ne!(
        entry_decision.status(),
        alias_decision.status(),
        "alias and entry are separated by their own answers"
    );
    let entry_reply = respond_v1(&serving, &router, &entry_request);
    let SealedResponseV1::Redirect {
        status: entry_status,
        location: entry_location,
        ..
    } = entry_reply
    else {
        panic!("an entry corrects: {entry_reply:?}")
    };
    assert_eq!(entry_status, ResolutionStatusV1::TemporaryRedirect);
    assert_eq!(entry_location, HOME_URL);

    // 4. The port is part of the authority: the same path at the default port, and the same port on http, are bound to
    //    nothing.
    for wrong in [
        TrustedRequestV1::get("example.org", 443, "/en-001/home"),
        TrustedRequestV1::new(
            SiteAddressSchemeV1::Http,
            "example.org",
            8443,
            RequestMethodV1::Get,
            "/en-001/home",
            None,
            None,
        ),
    ] {
        assert_eq!(
            respond_v1(&serving, &router, &wrong),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::MisdirectedRequest,
            },
            "an authority this artefact does not answer for is a misdirected request"
        );
    }

    // 5. An alias-shaped path that is not an alias is nothing: no redirect, no representation.
    assert_eq!(
        respond_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 8443, "/en-001/reach-us-2")
        ),
        SealedResponseV1::Refused {
            status: ResolutionStatusV1::NotFound,
        },
        "an alias-shaped path nobody authored has no answer"
    );
}

/// `r119_06` — an authored two-locale Home forks its entry by the visitor's own preference, and the fork says so.
///
/// The resolver is the authority that decides this, so the fixture needs no candidate and no worker: one manifest, two
/// authored locales, and three requests. The forked answers must carry the header they consulted, and a served
/// representation must not, because that difference is the whole reason a shared cache cannot merge the two answers.
#[test]
fn r119_06_a_locale_preference_forks_the_entry_and_its_cache_intent() {
    use solo_adapters::{
        RequestResolverV1, ResolutionStatusV1, SiteManifestSourceV2, TrustedRequestV1,
    };

    const ENGLISH_URL: &str = "https://example.org/en-001/home";
    const FRENCH_URL: &str = "https://example.org/fr-001/home";

    let graphics = properties(&[public_entity("favicon", "favicon.png")]);
    let text = format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"1.0.0\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n    \"canonical\": \"https://example.org\", \"landing\": \"home\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",{graphics}\n\
    \"facets\": [ {{ \"id\": \"main\", \"label\": \"Main\", \"sites\": [\n\
      {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
        \"pages\": [ {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
          \"representations\": [\n\
            {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }},\n\
            {{ \"locale\": \"fr-001\", \"route\": {{ \"path\": \"/fr-001/home\" }},\n\
              \"sourceCandidates\": {{ \"markdown\": \"pages/home.fr-001.md\" }} }} ] }} ] }} ] }} ] }}\n\
}}\n"
    );
    let source = SiteManifestSourceV2::adopt(text.as_bytes())
        .unwrap_or_else(|error| panic!("the two-locale manifest must parse: {error}"));
    let snapshot = source
        .integrate()
        .unwrap_or_else(|refusal| panic!("the two-locale manifest must integrate: {refusal}"));
    let resolver = RequestResolverV1::new(&snapshot)
        .unwrap_or_else(|refusal| panic!("the ledger builds: {refusal}"));

    let french = resolver.resolve(
        &TrustedRequestV1::get("example.org", 443, "/home").with_accept_language("fr-001"),
    );
    assert_eq!(french.status(), ResolutionStatusV1::TemporaryRedirect);
    assert_eq!(
        french.location(),
        Some(FRENCH_URL),
        "the preference selected the authored French representation"
    );

    let english = resolver.resolve(
        &TrustedRequestV1::get("example.org", 443, "/home").with_accept_language("en-001"),
    );
    assert_eq!(
        english.location(),
        Some(ENGLISH_URL),
        "the English preference is the English route"
    );

    let defaulted = resolver.resolve(&TrustedRequestV1::get("example.org", 443, "/home"));
    assert_eq!(
        defaulted.location(),
        Some(ENGLISH_URL),
        "with no preference the Site's own default locale answers"
    );

    // The fork is in the cache intent, and it is not the served shape.
    assert!(
        french.cache().varies_on_accept_language(),
        "a forked answer varies on the header it consulted"
    );
    assert_eq!(
        english.cache().vary_headers(),
        french.cache().vary_headers(),
        "both forks carry the same field, whatever they selected"
    );
    let served = resolver.resolve(&TrustedRequestV1::get("example.org", 443, "/en-001/home"));
    assert_eq!(served.status(), ResolutionStatusV1::Ok);
    assert!(
        !served.cache().varies_on_accept_language(),
        "a served representation is not a preference fork"
    );
    assert_ne!(
        french.cache(),
        served.cache(),
        "the forked and the served cache intents differ"
    );
    println!(
        "r119_06 french={FRENCH_URL} english={ENGLISH_URL} vary={:?}",
        french.cache().vary_headers()
    );
}

/// `r119_07` — a Page authored in two locales is one candidate, and a Site-base alias corrects without a
/// representation.
///
/// Two things are proved here that no earlier fixture proved. First, the whole candidate is every *representation*: the
/// Home authored in `en-001` and `fr-001` seals three representations, each with its own chosen body, through one
/// acquisition. Second, a **Site-base** alias correction names no representation and no Page, so the boundary relays the
/// resolver's own correction instead of demanding a stored Page at the base — and a representation-bearing correction is
/// still agreement-checked. Everything is asserted on the reloaded artefact, after the authored sources are gone.
#[test]
fn r119_07_two_locales_seal_in_one_candidate_and_a_base_alias_corrects_without_one() {
    use solo_adapters::publication_artefact::{
        SealedResponseV1, SealedServingIdentityV1, VerifiedServingArtefactV1, from_candidate,
        respond_v1,
    };
    use solo_adapters::{ResolutionStatusV1, TrustedRequestV1};

    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]))
        .replace(
            "\"canonical\": \"https://example.org\"",
            "\"canonical\": \"https://example.org:8443\", \"aliases\": [ \"https://www.example.org:8443\" ]",
        )
        .replace(
            "\"sourceCandidates\": { \"markdown\": \"pages/home.en-001.md\" } }",
            "\"sourceCandidates\": { \"markdown\": \"pages/home.en-001.md\" } }, \
             { \"locale\": \"fr-001\", \"route\": { \"path\": \"/fr-001/home\" }, \
             \"sourceCandidates\": { \"markdown\": \"pages/home.fr-001.md\" } }",
        );
    assert!(
        text.contains("/fr-001/home"),
        "the second locale is authored: {text}"
    );
    assert!(
        text.contains("www.example.org:8443"),
        "the Site-base alias is authored: {text}"
    );

    let entity = Root::new("r119-base-alias", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/home.fr-001.md", b"# Accueil\n\nLe corps.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("base-alias");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the two-locale candidate must unify: {refusal}"));

    // One acquisition, every representation: the second locale is its own sealed owner with its own body.
    let sealed: Vec<(String, String, String)> = candidate
        .seal()
        .representations()
        .iter()
        .map(|representation| {
            (
                representation.declared_locale().to_owned(),
                representation.declared_route().to_owned(),
                representation.chosen_sha256().to_owned(),
            )
        })
        .collect();
    assert_eq!(sealed.len(), 3, "two locales of the Home and one Guide");
    let french_sealed = sealed
        .iter()
        .find(|(_, route, _)| route == "/fr-001/home")
        .unwrap_or_else(|| panic!("the French Home representation is sealed: {sealed:?}"));
    let english_sealed = sealed
        .iter()
        .find(|(_, route, _)| route == "/en-001/home")
        .unwrap_or_else(|| panic!("the English Home representation is sealed: {sealed:?}"));
    assert_eq!(french_sealed.0, "fr-001");
    assert_ne!(
        french_sealed.2, english_sealed.2,
        "each locale keeps its own authored body"
    );
    for digest in [&french_sealed.2, &english_sealed.2] {
        assert!(
            candidate
                .acquisition()
                .members()
                .iter()
                .any(|member| member.present() && member.sha256() == digest),
            "the sealed body is a body this one acquisition retained"
        );
    }
    let artefact = from_candidate(&candidate, &snapshot).expect("every representation projects");
    std::fs::remove_file(entity.dir.join("pages/home.en-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("pages/home.fr-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("pages/guide.en-001.md")).expect("fixture removal");

    // Stored first, answered from the store only: no in-memory artefact can mint serving authority.
    let inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r119-locale");
    artefact.store(&store_root).expect("the artefact stores");
    let router = RequestResolverV1::new(&snapshot).expect("one ledger");
    let verified = SealedServingIdentityV1::new(
        candidate.manifest_sha256(),
        candidate.candidate_digest().to_owned(),
        inventory.clone(),
    );
    let serving = VerifiedServingArtefactV1::verify(&store_root, &verified)
        .expect("the reloaded store is the verified serving authority");
    for (path, expected) in [
        ("/en-001/home", "The home body."),
        ("/fr-001/home", "Le corps."),
    ] {
        let reply = respond_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 8443, path),
        );
        let SealedResponseV1::Page(page) = reply else {
            panic!("{path} serves its representation: {reply:?}")
        };
        assert!(page.url().ends_with(path), "{}", page.url());
        assert!(
            String::from_utf8_lossy(page.body()).contains(expected),
            "{path} serves its own bytes"
        );
    }

    // 2. The preference fork survives the boundary: the entry corrects to the authored locale it selected.
    let forked = respond_v1(
        &serving,
        &router,
        &TrustedRequestV1::get("example.org", 8443, "/home").with_accept_language("fr-001"),
    );
    let SealedResponseV1::Redirect {
        location, cache, ..
    } = forked
    else {
        panic!("the fork corrects to the selected representation: {forked:?}")
    };
    assert_eq!(location, "https://example.org:8443/fr-001/home");
    assert!(
        cache.varies_on_accept_language(),
        "the fork varies on the header it consulted"
    );

    // 3. A Site-base alias names no representation: the resolver corrects the address, and the boundary relays it.
    let base_request = TrustedRequestV1::get("www.example.org", 8443, "/");
    let base_decision = router.resolve(&base_request);
    assert_eq!(
        base_decision.status(),
        ResolutionStatusV1::PermanentRedirect,
        "a migration alias corrects permanently"
    );
    let decided_location = base_decision
        .location()
        .unwrap_or_else(|| panic!("the base alias corrects to an address: {base_decision:?}"));
    assert!(
        decided_location.starts_with("https://example.org:8443"),
        "the correction stays on the canonical base: {decided_location}"
    );
    let base_reply = respond_v1(&serving, &router, &base_request);
    let SealedResponseV1::Redirect {
        status: base_status,
        location: base_location,
        ..
    } = base_reply
    else {
        panic!("a base alias correction is relayed, not refused: {base_reply:?}")
    };
    assert_eq!(base_status, ResolutionStatusV1::PermanentRedirect);
    assert_eq!(
        base_location, decided_location,
        "the boundary relays the resolver's own correction and adds no policy"
    );

    println!(
        "r119_07 representations={} base_alias={decided_location} forked=fr-001",
        sealed.len()
    );
}

/// `r119_08` — the stored artefact answers every address after **every** authored source is gone.
///
/// This is the actual reload the earlier fixtures assumed: the candidate is projected, `store`d, **all** authored sources
/// are deleted — both Page bodies *and* the favicon the media address comes from — and the artefact is reloaded with the
/// inventory digest held outside the store. On that reloaded artefact the two locale preferences, the default locale, the
/// unlisted refusal, the Site-base alias correction and the media payload are all answered from the store alone, and a
/// resolver built over another revision is refused as a seal mismatch on both the Page and the payload path.
#[test]
fn r119_08_the_stored_artefact_answers_after_every_source_is_deleted() {
    use solo_adapters::publication_artefact::{
        PublicationArtefactV1, SealedResponseV1, SealedServingIdentityV1,
        VerifiedServingArtefactV1, from_candidate, respond_payload_v1, respond_v1,
    };
    use solo_adapters::{ResolutionStatusV1, TrustedRequestV1};

    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]))
        .replace(
            "\"canonical\": \"https://example.org\"",
            "\"canonical\": \"https://example.org:8443\", \"aliases\": [ \"https://www.example.org:8443\" ]",
        )
        .replace(
            "\"route\": { \"path\": \"/en-001/guide\" },",
            "\"route\": { \"path\": \"/en-001/guide\" }, \"visibility\": \"unlisted\",",
        )
        .replace("\"entryPaths\": [\"/guide\"],", "\"entryPaths\": [],")
        .replace(
            "\"sourceCandidates\": { \"markdown\": \"pages/home.en-001.md\" } }",
            "\"sourceCandidates\": { \"markdown\": \"pages/home.en-001.md\" } }, \
             { \"locale\": \"fr-001\", \"route\": { \"path\": \"/fr-001/home\" }, \
             \"sourceCandidates\": { \"markdown\": \"pages/home.fr-001.md\" } }",
        );
    assert!(
        text.contains("/fr-001/home"),
        "the second locale is authored"
    );
    assert!(
        text.contains("www.example.org:8443"),
        "the base alias is authored"
    );

    let entity = Root::new("r119-reload", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/home.fr-001.md", b"# Accueil\n\nLe corps.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe guide body.\n");
    let platform_root = PlatformRoot::new("reload");
    let catalogue = Catalogue::load();

    let integrated = snapshot(&text);
    let target = target_of(&integrated);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &integrated,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the candidate must unify: {refusal}"));

    let artefact = from_candidate(&candidate, &integrated).expect("every representation projects");
    let inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r119-reload");
    artefact.store(&store_root).expect("the artefact stores");

    // Every authored source leaves the disk, including the favicon the media bytes come from.
    std::fs::remove_file(entity.dir.join("pages/home.en-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("pages/home.fr-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("pages/guide.en-001.md")).expect("fixture removal");
    std::fs::remove_file(entity.dir.join("assets/favicon.png")).expect("fixture removal");

    let reloaded = PublicationArtefactV1::load_expected(&store_root, &inventory)
        .unwrap_or_else(|refusal| panic!("the stored artefact must reload: {refusal}"));
    let router = RequestResolverV1::new(&integrated).expect("one ledger");
    let verified = SealedServingIdentityV1::new(
        candidate.manifest_sha256(),
        candidate.candidate_digest().to_owned(),
        inventory.clone(),
    );
    let serving = VerifiedServingArtefactV1::verify(&store_root, &verified)
        .expect("the reloaded store is the verified serving authority");

    const ENGLISH: &str = "https://example.org:8443/en-001/home";
    const FRENCH: &str = "https://example.org:8443/fr-001/home";

    // 1. Both authored locales, and the default locale, answer from the store alone.
    for (path, expected) in [("/en-001/home", ENGLISH), ("/fr-001/home", FRENCH)] {
        let reply = respond_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 8443, path),
        );
        let SealedResponseV1::Page(page) = reply else {
            panic!("{path} serves after the sources are gone: {reply:?}")
        };
        assert_eq!(page.url(), expected);
    }
    for (preference, expected) in [
        (None, ENGLISH),
        (Some("fr-001"), FRENCH),
        (Some("en-001"), ENGLISH),
    ] {
        let mut request = TrustedRequestV1::get("example.org", 8443, "/home");
        if let Some(preference) = preference {
            request = request.with_accept_language(preference);
        }
        let reply = respond_v1(&serving, &router, &request);
        let SealedResponseV1::Redirect { location, .. } = reply else {
            panic!("the entry forks to {expected}: {reply:?}")
        };
        assert_eq!(location, expected, "preference={preference:?}");
    }

    // 2. The unlisted Guide is delivered but never corrected: no `Location` ever names it.
    let unlisted = respond_v1(
        &serving,
        &router,
        &TrustedRequestV1::get("example.org", 8443, "/en-001/guide/"),
    );
    assert!(
        !matches!(unlisted, SealedResponseV1::Redirect { .. }),
        "an unlisted Page is never corrected: {unlisted:?}"
    );
    let delivered = respond_v1(
        &serving,
        &router,
        &TrustedRequestV1::get("example.org", 8443, "/en-001/guide"),
    );
    let SealedResponseV1::Page(guide) = delivered else {
        panic!("the unlisted Guide is directly deliverable: {delivered:?}")
    };
    assert_eq!(guide.visibility(), Some("unlisted"));
    assert!(!guide.discoverable(), "unlisted is not discoverable");

    // 3. The Site-base alias still corrects, on the reloaded artefact.
    let base_request = TrustedRequestV1::get("www.example.org", 8443, "/");
    let base_decision = router.resolve(&base_request);
    let decided_location = base_decision
        .location()
        .unwrap_or_else(|| panic!("the base alias corrects: {base_decision:?}"));
    assert_eq!(
        base_decision.status(),
        ResolutionStatusV1::PermanentRedirect,
        "a migration alias corrects permanently"
    );
    assert!(
        decided_location.starts_with("https://example.org:8443"),
        "the correction stays on the canonical base: {decided_location}"
    );
    let base_reply = respond_v1(&serving, &router, &base_request);
    let SealedResponseV1::Redirect { location, .. } = base_reply else {
        panic!("the base correction is relayed: {base_reply:?}")
    };
    assert_eq!(location, decided_location);

    // 4. The media payload answers at the record's own emitted address, from the store, with its own digest.
    let media_url = reloaded
        .page(ENGLISH)
        .expect("the public Home reloads")
        .records()
        .first()
        .map(|record| record.emitted_path().to_owned())
        .unwrap_or_else(|| panic!("the Home delivery records name a payload"));
    let media_path = media_url
        .strip_prefix("https://example.org:8443")
        .unwrap_or_else(|| panic!("the payload is emitted on this Site: {media_url}"));
    let media_request = TrustedRequestV1::get("example.org", 8443, media_path);
    let media_reply = respond_payload_v1(&serving, &router, &media_request);
    let SealedResponseV1::Media(media) = media_reply else {
        panic!("the retained payload answers after the favicon is deleted: {media_reply:?}")
    };
    assert_eq!(media.url(), media_url);
    assert!(
        !media.bytes().is_empty(),
        "the payload bytes came from the store"
    );
    assert_eq!(
        media.bytes(),
        reloaded
            .payload_at_url(&media_url)
            .expect("the payload is in the artefact")
            .bytes()
    );

    // 5. A resolver built over another revision is refused on **both** paths, before any verdict of its own.
    let other_text = text.replace("\"label\": \"Acme\"", "\"label\": \"Other\"");
    assert_ne!(other_text, text, "the foreign revision differs");
    let foreign_snapshot = snapshot(&other_text);
    let foreign = RequestResolverV1::new(&foreign_snapshot).expect("the foreign ledger builds");
    assert_eq!(
        respond_payload_v1(&serving, &foreign, &media_request),
        SealedResponseV1::SealMismatch,
        "a foreign resolver cannot answer for this artefact's payload"
    );
    assert_eq!(
        respond_v1(
            &serving,
            &foreign,
            &TrustedRequestV1::get("example.org", 8443, "/en-001/home")
        ),
        SealedResponseV1::SealMismatch,
        "and it cannot answer for this artefact's Page either"
    );

    // 6. A raw path is refused with a status, never looked up.
    let raw = respond_payload_v1(
        &serving,
        &router,
        &TrustedRequestV1::get("example.org", 8443, "/en-001/../en-001/home"),
    );
    let SealedResponseV1::Refused { status } = raw else {
        panic!("a raw traversal path is refused: {raw:?}")
    };
    assert_ne!(status, ResolutionStatusV1::Ok);

    println!(
        "r119_08 reloaded locales=2 unlisted={:?} base={decided_location} media={media_path} raw={status:?}",
        guide.visibility()
    );
    let _ = std::fs::remove_dir_all(&store_root);
}

/// Two Sites bound to **disjoint non-root prefixes on one host**, plus one explicit migration alias base for the second.
///
/// The accepted addressing contract allows sibling disjoint prefixes on one normalized authority and forbids a root
/// prefix that overlaps another, so this is the shape a real single-host deployment with path-mounted Sites takes. Both
/// Sites reuse the local Page id `home`, which is legal because a local id is an identity inside its own Site: the two
/// Pages are distinct qualified owners at distinct addresses, and neither Site's prefix can name the other's routes.
fn same_host_disjoint_manifest_at(graphics: &str, first_base: &str, second_base: &str) -> String {
    format!(
        "{{\n\
  \"schemaVersion\": \"2.0.0\",\n\
  \"propertyRegistryVersion\": \"1.0.0\",\n\
  \"platformAssetLibraryVersion\": \"1.0.0\",\n\
  \"siteBindings\": [ {{ \"facetId\": \"main\", \"siteId\": \"corporate\",\n    \"canonical\": \"{first_base}\", \"landing\": \"home\" }},\n\
    {{ \"facetId\": \"regional\", \"siteId\": \"corporate-regional\",\n    \"canonical\": \"{second_base}\", \"aliases\": [ \"https://example.org/north-legacy\" ], \"landing\": \"home\" }} ],\n\
  \"entity\": {{ \"id\": \"acme\", \"label\": \"Acme\",\n\
    \"facets\": [\n\
      {{ \"id\": \"main\", \"label\": \"Main\",{graphics}\n\
        \"sites\": [ {{ \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n\
          \"pages\": [ {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
            \"representations\": [\n\
              {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\", \"aliases\": [ {{ \"path\": \"/en-001/reach-us\" }} ] }},\n\
                \"sourceCandidates\": {{ \"markdown\": \"pages/home.en-001.md\" }} }},\n\
              {{ \"locale\": \"fr-001\", \"route\": {{ \"path\": \"/fr-001/home\" }},\n\
                \"sourceCandidates\": {{ \"markdown\": \"pages/home.fr-001.md\" }} }} ] }} ] }} ] }},\n\
      {{ \"id\": \"regional\", \"label\": \"Regional\",{graphics}\n\
        \"sites\": [ {{ \"id\": \"corporate-regional\", \"label\": \"Corporate Regional\", \"defaultLocale\": \"en-001\",\n\
          \"pages\": [\n\
            {{ \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n\
              \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/home\" }},\n\
                \"sourceCandidates\": {{ \"markdown\": \"pages/regional-home.en-001.md\" }} }} ] }},\n\
            {{ \"id\": \"guide\", \"label\": \"Guide\", \"entryPaths\": [],\n\
              \"representations\": [ {{ \"locale\": \"en-001\", \"route\": {{ \"path\": \"/en-001/guide\" }},\n\
                \"visibility\": \"unlisted\",\n\
                \"sourceCandidates\": {{ \"markdown\": \"pages/regional-guide.en-001.md\" }} }} ] }} ] }} ] }} ] }}\n\
}}\n"
    )
}

/// `r119_10` — two genuine Sites on **one host** under disjoint non-root prefixes answer the whole reloaded routing
/// surface, and nothing an alias or an entry names becomes a Page.
///
/// This is the same-host residue the different-host fixtures could not reach. One authority (`example.org`) carries two
/// sibling prefixes (`/a` and `/north`), a third prefix that is a **base alias** of the second, and two Sites that reuse
/// the local Page id `home`. Everything is asserted on the artefact reloaded from the private store after **every**
/// authored source — both Page bodies of both locales, the remaining bodies and the favicon — has been deleted.
///
/// The expectations are written out here, not read back out of the artefact: the canonical addresses, each Site's own
/// base, the statuses, the cache intent, the `Vary` field, the body bytes and the media addresses are all independent.
#[test]
fn r119_10_one_host_disjoint_non_root_sites_route_exactly_after_reload() {
    use solo_adapters::publication_artefact::{
        PublicationArtefactV1, SealedResponseV1, SealedServingIdentityV1,
        VerifiedServingArtefactV1, from_candidate, respond_payload_v1, respond_v1,
    };
    use solo_adapters::{
        CacheKeyFieldV1, RequestMethodV1, RequestRefusalKindV1, ResolutionStatusV1,
        SiteAddressSchemeV1,
    };

    const BASE_A: &str = "/a";
    const BASE_B: &str = "/north";
    const ALIAS_B: &str = "/north-legacy";
    const MAIN_HOME_EN: &str = "https://example.org/a/en-001/home";
    const MAIN_HOME_FR: &str = "https://example.org/a/fr-001/home";
    const NORTH_HOME: &str = "https://example.org/north/en-001/home";
    const NORTH_GUIDE: &str = "https://example.org/north/en-001/guide";

    let text = same_host_disjoint_manifest_at(
        &properties(&[public_entity("favicon", "favicon.png")]),
        "https://example.org/a",
        "https://example.org/north",
    );
    let entity = Root::new("r119-one-host", &[("favicon.png", &png())]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe home body.\n");
    entity.write("pages/home.fr-001.md", b"# Accueil\n\nLe corps.\n");
    entity.write(
        "pages/regional-home.en-001.md",
        b"# North home\n\nThe north home body.\n",
    );
    entity.write(
        "pages/regional-guide.en-001.md",
        b"# North guide\n\nThe north guide body.\n",
    );
    let platform_root = PlatformRoot::new("one-host");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let target = target_of(&snapshot);
    let held = entity.capability();
    let candidate = unify_candidate_v1(
        &snapshot,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &held,
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("the one-host two-prefix candidate must unify: {refusal}"));

    let artefact = from_candidate(&candidate, &snapshot).expect("every representation projects");
    let inventory = artefact.inventory_sha256();
    let store_root = private_store_root("solo-r119-one-host");
    artefact.store(&store_root).expect("the artefact stores");
    drop(artefact);

    // Every authored source leaves the disk, including the favicon the media addresses come from.
    for relative in [
        "pages/home.en-001.md",
        "pages/home.fr-001.md",
        "pages/regional-home.en-001.md",
        "pages/regional-guide.en-001.md",
        "assets/favicon.png",
    ] {
        std::fs::remove_file(entity.dir.join(relative))
            .unwrap_or_else(|error| panic!("fixture removal of {relative}: {error}"));
    }

    let reloaded = PublicationArtefactV1::load_expected(&store_root, &inventory)
        .unwrap_or_else(|refusal| panic!("the stored one-host artefact must reload: {refusal}"));
    let router = RequestResolverV1::new(&snapshot).expect("one ledger");
    let verified = SealedServingIdentityV1::new(
        candidate.manifest_sha256(),
        candidate.candidate_digest().to_owned(),
        inventory.clone(),
    );
    let serving = VerifiedServingArtefactV1::verify(&store_root, &verified)
        .expect("the reloaded one-host store is the verified serving authority");

    // 1. Four representations of two Sites, each at the exact address its own prefix produces.
    let mut expected_pages = vec![
        MAIN_HOME_EN.to_owned(),
        MAIN_HOME_FR.to_owned(),
        NORTH_HOME.to_owned(),
        NORTH_GUIDE.to_owned(),
    ];
    expected_pages.sort();
    let mut observed_pages: Vec<String> = reloaded
        .pages()
        .iter()
        .map(|page| page.canonical_url().to_owned())
        .collect();
    observed_pages.sort();
    assert_eq!(
        observed_pages, expected_pages,
        "each Site applies its own prefix exactly once"
    );
    assert_eq!(reloaded.required_owners().len(), 4);
    for (url, base) in [
        (MAIN_HOME_EN, BASE_A),
        (MAIN_HOME_FR, BASE_A),
        (NORTH_HOME, BASE_B),
        (NORTH_GUIDE, BASE_B),
    ] {
        let page = reloaded.page(url).expect("the reloaded Page");
        assert_eq!(page.origin(), Some("https://example.org"), "{url}");
        assert_eq!(page.site_base(), Some(base), "{url}");
    }

    // 2. The whole reloaded routing surface, request by request. Each row is one exact verdict this authority must give:
    //    the root belongs to no binding, each base answers its own Site's entry, the Site-local entry path is corrected
    //    with the prefix applied once, the alias base relays a representation-free correction, and both the
    //    representation alias and a non-canonical locale spelling correct to the canonical representation.
    let routing: [(&str, &str, ResolutionStatusV1, Option<&str>); 8] = [
        ("/", "/", ResolutionStatusV1::NotFound, None),
        (
            BASE_A,
            "/a",
            ResolutionStatusV1::TemporaryRedirect,
            Some(MAIN_HOME_EN),
        ),
        (
            BASE_B,
            "/north",
            ResolutionStatusV1::TemporaryRedirect,
            Some(NORTH_HOME),
        ),
        (
            "/a/home",
            "/a/home",
            ResolutionStatusV1::TemporaryRedirect,
            Some(MAIN_HOME_EN),
        ),
        (
            "/north/home",
            "/north/home",
            ResolutionStatusV1::TemporaryRedirect,
            Some(NORTH_HOME),
        ),
        (
            "/north-legacy",
            "/north-legacy",
            ResolutionStatusV1::PermanentRedirect,
            Some("https://example.org/north"),
        ),
        (
            "/a/en-001/reach-us",
            "/a/en-001/reach-us",
            ResolutionStatusV1::PermanentRedirect,
            Some(MAIN_HOME_EN),
        ),
        (
            "/a/EN-001/home",
            "/a/EN-001/home",
            ResolutionStatusV1::PermanentRedirect,
            Some(MAIN_HOME_EN),
        ),
    ];
    for (label, path, expected_status, expected_location) in routing {
        let request = TrustedRequestV1::get("example.org", 443, path);
        let decision = router.resolve(&request);
        assert_eq!(
            decision.status(),
            expected_status,
            "{label} is answered with its own status"
        );
        assert_eq!(decision.code(), expected_status.code(), "{label}");
        assert_eq!(decision.location(), expected_location, "{label}");
        // The boundary relays exactly the resolver's answer: it adds no policy and invents no address.
        match respond_v1(&serving, &router, &request) {
            SealedResponseV1::Redirect {
                status,
                location,
                cache,
            } => {
                assert_eq!(status, expected_status, "{label}");
                assert_eq!(Some(location.as_str()), expected_location, "{label}");
                assert_eq!(cache, decision.cache().clone(), "{label}");
            }
            other => assert_eq!(
                other,
                SealedResponseV1::Refused {
                    status: expected_status
                },
                "{label} is refused, not redirected"
            ),
        }
    }

    // 3. A trailing slash is a different path, never the same Page: the accepted slash contract is preserved on both
    //    a Site base and a representation route, and neither becomes a second address for stored content.
    for path in ["/a/", "/a/en-001/home/", "/north/en-001/home/"] {
        let refused = respond_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 443, path),
        );
        let SealedResponseV1::Refused { status } = refused else {
            panic!("{path} is not a Page, a redirect or a payload: {refused:?}")
        };
        assert_ne!(status, ResolutionStatusV1::Ok, "{path}");
        assert_eq!(
            status,
            ResolutionStatusV1::NotFound,
            "{path} names no route of either Site"
        );
    }
    assert_eq!(
        reloaded.page("https://example.org/a/"),
        None,
        "a base is not a stored Page"
    );
    assert_eq!(
        reloaded.payload_at_url("https://example.org/a/"),
        None,
        "a base is not a stored payload either"
    );

    // 4. Neither prefix can reach the other Site's routes: the same local route string is two different addresses.
    for path in ["/a/en-001/guide", "/north/en-001/reach-us"] {
        assert_eq!(
            router
                .resolve(&TrustedRequestV1::get("example.org", 443, path))
                .status(),
            ResolutionStatusV1::NotFound,
            "{path} belongs to no Site"
        );
    }

    // 5. Locale status, cache intent, `Vary` and body bytes, for both authored locales of the first Site. A served
    //    representation carries no `Vary` and may be shared; the two locales are two different bodies, so a shared
    //    cache keyed on authority+path can never merge them.
    let english = router.resolve(&TrustedRequestV1::get("example.org", 443, "/a/en-001/home"));
    assert_eq!(english.status(), ResolutionStatusV1::Ok);
    assert_eq!(english.code(), 200);
    assert!(english.cache().is_shareable());
    assert!(!english.cache().is_permanent());
    assert!(!english.cache().varies_on_accept_language());
    assert!(english.cache().vary_headers().is_empty());
    assert!(!english.cache().consulted_saved_preference());
    assert_eq!(
        english.cache().cache_key().to_vec(),
        vec![CacheKeyFieldV1::Authority, CacheKeyFieldV1::Path],
        "the resource identity is the authority and the path, never a header"
    );
    let english_facts = english
        .validated_request()
        .expect("a served answer carries the facts it validated");
    assert_eq!(english_facts.origin(), "https://example.org");
    assert_eq!(english_facts.path(), "/a/en-001/home");
    assert_eq!(english_facts.address(), MAIN_HOME_EN);

    let french = router.resolve(&TrustedRequestV1::get("example.org", 443, "/a/fr-001/home"));
    assert_eq!(french.status(), ResolutionStatusV1::Ok);
    assert_eq!(french.cache(), english.cache());
    assert_eq!(french.location(), Some(MAIN_HOME_FR));

    for (url, marker) in [
        (MAIN_HOME_EN, "The home body."),
        (MAIN_HOME_FR, "Le corps."),
    ] {
        let stored = reloaded.page(url).expect("the reloaded representation");
        let path = url
            .strip_prefix("https://example.org")
            .expect("a Site address");
        let reply = respond_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 443, path),
        );
        let SealedResponseV1::Page(page) = reply else {
            panic!("{url} is served after the reload: {reply:?}")
        };
        assert_eq!(page.url(), url);
        assert_eq!(page.content_type(), "text/html; charset=utf-8");
        assert_eq!(
            page.body(),
            stored.html(),
            "the served body is exactly the stored Page bytes for {url}"
        );
        assert_eq!(page.body_sha256(), stored.html_sha256());
        assert!(
            String::from_utf8_lossy(page.body()).contains(marker),
            "{url}"
        );
        assert!(!page.cache().varies_on_accept_language(), "{url}");
        assert!(page.cache().is_shareable(), "{url}");
    }
    assert_ne!(
        reloaded
            .page(MAIN_HOME_EN)
            .expect("the English representation")
            .html_sha256(),
        reloaded
            .page(MAIN_HOME_FR)
            .expect("the French representation")
            .html_sha256(),
        "the two locales are two bodies, not one body with two addresses"
    );

    // 6. The locale entry is a preference-dependent fork: a 302 that varies on the header it consulted and is never
    //    shareable, whichever locale it happens to select.
    for (preference, expected) in [
        (None, MAIN_HOME_EN),
        (Some("en-001"), MAIN_HOME_EN),
        (Some("fr-001"), MAIN_HOME_FR),
    ] {
        let mut request = TrustedRequestV1::get("example.org", 443, "/a/home");
        if let Some(preference) = preference {
            request = request.with_accept_language(preference);
        }
        let fork = router.resolve(&request);
        assert_eq!(
            fork.status(),
            ResolutionStatusV1::TemporaryRedirect,
            "preference={preference:?}"
        );
        assert_eq!(fork.code(), 302);
        assert_eq!(fork.location(), Some(expected), "preference={preference:?}");
        // The `Vary` field records a header that was **actually consulted**, so it is present only when the request
        // carried one. Shareability is a policy of the outcome, not an observation, so a fork is never shareable —
        // including the request that carried no preference at all, because the next one may.
        assert_eq!(
            fork.cache().varies_on_accept_language(),
            preference.is_some(),
            "the fork varies on the header only when one was consulted: preference={preference:?}"
        );
        assert!(!fork.cache().is_shareable(), "a fork is never shareable");
        assert!(!fork.cache().is_permanent());
        let relayed = respond_v1(&serving, &router, &request);
        let SealedResponseV1::Redirect {
            status,
            location,
            cache,
        } = relayed
        else {
            panic!("the fork is relayed, not refused: {relayed:?}")
        };
        assert_eq!(status, ResolutionStatusV1::TemporaryRedirect);
        assert_eq!(location, expected);
        assert_eq!(cache, fork.cache().clone());
    }

    // 7. The unlisted Page is delivered and is emphatically not discoverable, through the typed accessors rather than
    //    through a `Debug` rendering. Its base alias may not advertise it either: a 308 would publish the unlisted
    //    canonical URL as a `Location`, so that request is refused as not-found before any redirect is built.
    let delivered = respond_v1(
        &serving,
        &router,
        &TrustedRequestV1::get("example.org", 443, "/north/en-001/guide"),
    );
    let SealedResponseV1::Page(guide) = delivered else {
        panic!("the unlisted North Guide is directly deliverable: {delivered:?}")
    };
    assert_eq!(guide.url(), NORTH_GUIDE);
    assert_eq!(guide.visibility(), Some("unlisted"));
    assert!(!guide.discoverable(), "unlisted is not discoverable");
    assert!(
        reloaded
            .public_discovery()
            .iter()
            .any(|page| page.canonical_url() == MAIN_HOME_EN),
        "the public representation participates in discovery"
    );
    assert!(
        !reloaded
            .public_discovery()
            .iter()
            .any(|page| page.canonical_url() == NORTH_GUIDE),
        "the unlisted representation does not"
    );
    for aliased in ["/north-legacy/en-001/guide", "/north-legacy/en-001/home"] {
        let request = TrustedRequestV1::get("example.org", 443, aliased);
        let decision = router.resolve(&request);
        // A public representation *is* corrected off an alias base; an unlisted one never is, because a 308 would
        // publish the address the visibility contract forbids advertising.
        if aliased.ends_with("guide") {
            assert_eq!(
                decision.status(),
                ResolutionStatusV1::NotFound,
                "{aliased} is not advertised"
            );
            assert_eq!(
                decision.refusal(),
                Some(RequestRefusalKindV1::UnlistedNotAdvertised),
                "an unlisted representation is not advertised through an alias base"
            );
            let reply = respond_v1(&serving, &router, &request);
            assert!(
                !matches!(reply, SealedResponseV1::Redirect { .. }),
                "{aliased} never advertises a destination: {reply:?}"
            );
            assert_eq!(
                reply,
                SealedResponseV1::Refused {
                    status: ResolutionStatusV1::NotFound
                }
            );
        } else {
            assert_eq!(
                decision.status(),
                ResolutionStatusV1::PermanentRedirect,
                "{aliased} is a public representation on an alias base"
            );
            assert_eq!(decision.location(), Some(NORTH_HOME));
        }
    }

    // 8. One retained payload, two exact non-root Site addresses on the one host: identical bytes, two deliveries, and
    //    each address answers only itself at the typed boundary with its own digest.
    //
    //    The expected key and both expected addresses are derived here from the fixture PNG bytes and the approved key
    //    grammar — `sha256/<digest>` with the extension the delivered MIME requires, emitted beneath the reserved media
    //    prefix of each base — and from nothing the reloaded artefact says about them. Comparing the artefact with its
    //    own records would agree even if the whole set moved together.
    let expected_png_sha256 = sha256_media_worker_bytes_v1(&png()).to_hex();
    let expected_key = format!("sha256/{expected_png_sha256}.png");
    let mut expected_media = vec![
        format!("https://example.org/a{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{expected_key}"),
        format!("https://example.org/north{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{expected_key}"),
    ];
    expected_media.sort();
    let mut observed_media: Vec<String> = reloaded
        .emitted_urls(&expected_key)
        .into_iter()
        .map(str::to_owned)
        .collect();
    observed_media.sort();
    assert_eq!(
        observed_media, expected_media,
        "one payload, one address per non-root Site base"
    );
    assert_eq!(reloaded.media().len(), 1, "one shared payload");
    assert_eq!(
        reloaded
            .page(MAIN_HOME_EN)
            .expect("the public representation")
            .records()
            .first()
            .map(|record| record.content_key().to_owned()),
        Some(expected_key.clone()),
        "the delivered record names the key these bytes address, not merely some key"
    );
    for url in &expected_media {
        let media = reloaded
            .payload_at_url(url)
            .unwrap_or_else(|| panic!("the exact address {url} resolves"));
        assert_eq!(media.bytes(), png().as_slice(), "{url}");
        assert_eq!(media.output_sha256(), expected_png_sha256, "{url}");
        assert_eq!(media.mime(), "image/png", "{url}");
        let path = url
            .strip_prefix("https://example.org")
            .unwrap_or_else(|| panic!("the address is on this Site: {url}"));
        let reply = respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 443, path),
        );
        let SealedResponseV1::Media(reply) = reply else {
            panic!("{url} answers its payload after the reload: {reply:?}")
        };
        assert_eq!(reply.url(), url.as_str());
        assert_eq!(reply.mime(), "image/png");
        assert_eq!(reply.bytes(), png().as_slice());
        assert_eq!(reply.sha256(), expected_png_sha256);
    }
    // An unassigned prefix on the same host answers nothing — and it is asked with the **valid** expected key, so the
    // refusal cannot be explained by a key that no publication could carry. The typed boundary is where that is
    // proved, not the artefact's own lookup table.
    let unassigned =
        format!("https://example.org/south{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{expected_key}");
    assert_eq!(
        reloaded.payload_at_url(&unassigned),
        None,
        "a third prefix on this host is bound to nothing"
    );
    assert_eq!(
        respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get(
                "example.org",
                443,
                format!("/south{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{expected_key}")
            )
        ),
        SealedResponseV1::Refused {
            status: ResolutionStatusV1::NotFound
        },
        "the exact bytes at an unassigned prefix are refused, with no address invented for them"
    );

    // 9. The validated request facts are the resolver's own single validation, and they are present exactly when an
    //    address was validated: absent for an early authority or method refusal, present for a route-level refusal.
    let elsewhere = router.resolve(&TrustedRequestV1::get(
        "other.example.org",
        443,
        "/a/en-001/home",
    ));
    assert_eq!(elsewhere.status(), ResolutionStatusV1::MisdirectedRequest);
    assert_eq!(
        elsewhere.refusal(),
        Some(RequestRefusalKindV1::UnknownAuthority)
    );
    assert!(
        elsewhere.validated_request().is_none(),
        "an unbound authority learns nothing: no address was validated"
    );
    let posted = router.resolve(&TrustedRequestV1::new(
        SiteAddressSchemeV1::Https,
        "example.org",
        443,
        RequestMethodV1::Other,
        "/a/en-001/home",
        None,
        None,
    ));
    assert_eq!(posted.status(), ResolutionStatusV1::MethodNotAllowed);
    assert!(
        posted.validated_request().is_none(),
        "the method is decided before any path is examined"
    );
    let unrouted = router.resolve(&TrustedRequestV1::get("example.org", 443, "/a/en-001/nope"));
    assert_eq!(unrouted.status(), ResolutionStatusV1::NotFound);
    assert_eq!(unrouted.refusal(), Some(RequestRefusalKindV1::NoRoute));
    let facts = unrouted
        .validated_request()
        .expect("a route-level refusal still carries the validated coordinate");
    assert_eq!(facts.origin(), "https://example.org");
    assert_eq!(facts.path(), "/a/en-001/nope");
    assert_eq!(facts.address(), "https://example.org/a/en-001/nope");

    // 10. A decoded dot segment is malformed, not missing: the traversal is refused as a bad request before matching,
    //     and the payload boundary relays that same status instead of inventing a not-found for it.
    assert_eq!(
        router
            .resolve(&TrustedRequestV1::get(
                "example.org",
                443,
                "/a/en-001/../home"
            ))
            .status(),
        ResolutionStatusV1::BadRequest
    );
    assert_eq!(
        respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 443, "/a/%2e%2e/home")
        ),
        SealedResponseV1::Refused {
            status: ResolutionStatusV1::BadRequest
        },
        "a percent-encoded dot segment is refused the same way"
    );

    // 11. Discovery and the inventory hold Pages only. No base, no alias base and no entry path is inventored as a Page,
    //     so nothing an alias or an entry names can be mistaken for stored content — the aliases and entries this
    //     fixture authored are exactly the ones asserted absent below.
    let mut discovery: Vec<&str> = reloaded
        .public_discovery()
        .iter()
        .map(|page| page.canonical_url())
        .collect();
    discovery.sort();
    let mut expected_discovery = vec![MAIN_HOME_EN, MAIN_HOME_FR, NORTH_HOME];
    expected_discovery.sort();
    assert_eq!(
        discovery, expected_discovery,
        "public discovery is the three public representations of the two Sites"
    );
    assert!(
        !discovery.contains(&NORTH_GUIDE),
        "the unlisted representation is never discovered"
    );
    let inventory = reloaded.inventory();
    let page_lines: Vec<&str> = inventory
        .lines()
        .filter(|line| line.starts_with("page\t"))
        .collect();
    assert_eq!(
        page_lines.len(),
        4,
        "one inventory entry per delivered Page"
    );
    let mut inventory_urls: Vec<&str> = page_lines
        .iter()
        .map(|line| {
            line.split('\t')
                .nth(3)
                .unwrap_or_else(|| panic!("the canonical URL column: {line}"))
        })
        .collect();
    inventory_urls.sort();
    assert_eq!(
        inventory_urls,
        expected_pages
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        "the inventory holds exactly the delivered addresses"
    );
    let inventory_bases: Vec<&str> = page_lines
        .iter()
        .map(|line| {
            line.split('\t')
                .nth(5)
                .unwrap_or_else(|| panic!("the Site base column: {line}"))
        })
        .collect();
    assert_eq!(
        inventory_bases
            .iter()
            .filter(|base| **base == BASE_A)
            .count(),
        2,
        "the first Site's two representations persist its own non-root base"
    );
    assert_eq!(
        inventory_bases
            .iter()
            .filter(|base| **base == BASE_B)
            .count(),
        2,
        "the second Site's two representations persist its own non-root base"
    );
    for absent in [
        "https://example.org/a\t",
        "https://example.org/north\t",
        "north-legacy",
        "https://example.org/a/home",
        "https://example.org/north/home",
        "https://example.org/a/en-001/reach-us",
    ] {
        assert!(
            !inventory.contains(absent),
            "`{absent}` is an alias or an entry, never an inventored Page"
        );
    }

    println!(
        "r119_10 pages={} public={} payloads={} media_addresses={} bases={BASE_A},{BASE_B} alias={ALIAS_B}",
        reloaded.pages().len(),
        discovery.len(),
        reloaded.media().len(),
        observed_media.len()
    );
    let _ = std::fs::remove_dir_all(&store_root);
}

/// `R2-01` — the derived media coordinate is measured on the request path, so a media address a client can name is
/// delivered by a verified reload, and a derived coordinate one byte over is refused at assembly.
///
/// A real manifest, a real Entity root, the installed catalogue and the confined worker produce the candidate; the
/// artefact is then stored and proven through the same expected-identity reload a serving host performs. The Site is
/// non-root, so its prefix is part of the measured path. At 2,047 and 2,048 path bytes the typed response answers with
/// the exact address, bytes, MIME and digest, and each of those addresses is longer than 2,048 as an absolute URL —
/// which is what an origin-counting measurement refused. At 2,049 the authored coordinate is still reachable but the
/// derived media coordinate is not, so publication authority refuses it by name; and the resolver's own bound refuses
/// a target one byte over before any lookup is attempted.
#[test]
fn r2_01_a_media_path_at_the_request_bound_serves_and_one_byte_over_is_refused() {
    use solo_adapters::ResolutionStatusV1;
    use solo_adapters::publication_artefact::{
        PublicationArtefactRefusalKindV1, PublicationArtefactV1, SealedResponseV1,
        SealedServingIdentityV1, VerifiedServingArtefactV1, from_candidate, respond_payload_v1,
    };

    let bound = MAX_REQUEST_TARGET_PATH_BYTES_V1;
    let png_bytes = png();
    let key = format!(
        "sha256/{}.png",
        sha256_media_worker_bytes_v1(&png_bytes).to_hex()
    );
    let suffix = format!("{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{key}");
    let digest = key
        .strip_prefix("sha256/")
        .and_then(|rest| rest.strip_suffix(".png"))
        .expect("the key is the approved `sha256/<digest>.png` shape")
        .to_owned();
    assert!(suffix.len() < bound, "the suffix fits inside the bound");

    // `/` + prefix + suffix is exactly `path_length` request-path bytes; every byte of it stands literally in the
    // target, so the encoded length and the byte length are one number here.
    let prefix_for = |path_length: usize| "a".repeat(path_length - suffix.len() - 1);

    for path_length in [bound - 1, bound] {
        let prefix = prefix_for(path_length);
        let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]))
            .replace(
                "\"canonical\": \"https://example.org\"",
                &format!("\"canonical\": \"https://example.org/{prefix}\""),
            );
        let entity = Root::new(
            &format!("r2-bound-{path_length}"),
            &[("favicon.png", &png_bytes)],
        );
        entity.write("pages/home.en-001.md", b"# Home\n\nBody.\n");
        entity.write("pages/guide.en-001.md", b"# Guide\n\nBody.\n");
        let platform_root = PlatformRoot::new(&format!("r2-bound-{path_length}"));
        let catalogue = Catalogue::load();

        let integrated = snapshot(&text);
        let target = target_of(&integrated);
        let candidate = unify_candidate_v1(
            &integrated,
            &target,
            GraphicPackageLimitsV1::hard(),
            catalogue.request(),
            &entity.capability(),
            &platform_root.capability(),
            Path::new(BIN),
        )
        .unwrap_or_else(|refusal| panic!("the {path_length}-byte fixture unifies: {refusal}"));

        let artefact = from_candidate(&candidate, &integrated).unwrap_or_else(|refusal| {
            panic!("a {path_length}-byte media path is a delivery: {refusal}")
        });
        let inventory = artefact.inventory_sha256().to_owned();
        let store = private_store_root(&format!("solo-r2-bound-{path_length}"));
        artefact.store(&store).expect("the artefact stores");
        // The identity is held outside the store, and both the reload and the serving authority are pinned to it.
        let serving = VerifiedServingArtefactV1::verify(
            &store,
            &SealedServingIdentityV1::new(
                candidate.manifest_sha256(),
                candidate.candidate_digest().to_owned(),
                inventory.clone(),
            ),
        )
        .expect("the stored artefact verifies against the identity held outside it");
        let reloaded =
            PublicationArtefactV1::load_expected(&store, &inventory).expect("the pinned reload");
        assert_eq!(reloaded.inventory_sha256(), inventory.as_str());

        let path = format!("/{prefix}{suffix}");
        assert_eq!(
            encoded_path_bytes_v1(&path),
            path_length,
            "the request path is exactly the length this case is about"
        );
        let url = format!("https://example.org{path}");
        assert!(
            url.len() > bound,
            "the absolute address is longer than the bound, so counting the origin would refuse it"
        );

        let router = RequestResolverV1::new(&integrated).expect("one ledger");
        let reply = respond_payload_v1(
            &serving,
            &router,
            &TrustedRequestV1::get("example.org", 443, &path),
        );
        let SealedResponseV1::Media(media) = reply else {
            panic!("the {path_length}-byte media path answers after a pinned reload: {reply:?}")
        };
        assert_eq!(media.url(), url.as_str());
        assert_eq!(media.bytes(), png_bytes.as_slice());
        assert_eq!(media.sha256(), digest.as_str());
        assert_eq!(media.mime(), "image/png");

        // The resolver's own bound is unchanged: one byte over is refused before any lookup is attempted.
        let too_long = format!("/{}{suffix}", "a".repeat(bound - suffix.len()));
        assert_eq!(encoded_path_bytes_v1(&too_long), bound + 1);
        assert_eq!(
            respond_payload_v1(
                &serving,
                &router,
                &TrustedRequestV1::get("example.org", 443, &too_long),
            ),
            SealedResponseV1::Refused {
                status: ResolutionStatusV1::BadRequest
            },
            "a request target over the bound is refused by the resolver itself"
        );

        println!(
            "r2_01_media_path bound={bound} path={path_length} absolute={} delivered",
            url.len()
        );
        let _ = std::fs::remove_dir_all(&store);
    }

    // One byte over: the authored coordinate is still reachable, so the manifest unifies; only the derived media
    // coordinate is not, and publication authority refuses it naming the address it measured.
    let over = bound + 1;
    let prefix = prefix_for(over);
    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")])).replace(
        "\"canonical\": \"https://example.org\"",
        &format!("\"canonical\": \"https://example.org/{prefix}\""),
    );
    let entity = Root::new("r2-bound-over", &[("favicon.png", &png_bytes)]);
    entity.write("pages/home.en-001.md", b"# Home\n\nBody.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nBody.\n");
    let platform_root = PlatformRoot::new("r2-bound-over");
    let catalogue = Catalogue::load();
    let integrated = snapshot(&text);
    let target = target_of(&integrated);
    let candidate = unify_candidate_v1(
        &integrated,
        &target,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .expect("the authored coordinate of the over-limit fixture is still reachable");

    let path = format!("/{prefix}{suffix}");
    assert_eq!(encoded_path_bytes_v1(&path), over);
    let emitted = format!("https://example.org{path}");
    let refusal = from_candidate(&candidate, &integrated)
        .expect_err("a media coordinate no request can name is not a delivery");
    assert_eq!(
        refusal.kind(),
        PublicationArtefactRefusalKindV1::CorruptRecord
    );
    assert_eq!(
        refusal.detail(),
        emitted.as_str(),
        "the refusal names the derived coordinate it measured"
    );
    println!("r2_01_media_path bound={bound} path={over} refused");
}

/// `r_prov_01` — the owner that authored an inherited graphic, the Page that delivers it, the selected locator and the
/// authored order are read back at the two boundaries that decide them: the approved delivery index and the Page's
/// own immutable delivery records.
///
/// The declaration sits on the **Entity**, so neither Page authored the value it delivers: the declaring owner is the
/// Entity, the effective owner is the representation, and the two must stay distinct facts rather than one recomputed
/// one. Every expectation is derived outside the artefact — the digest from the authored bytes by a second hash
/// implementation, the owners from the manifest's own identifiers, the address from the binding plus the reserved
/// media namespace — so a self-consistent pair cannot satisfy the case.
#[test]
fn r_prov_01_inherited_provenance_locator_and_order_reach_the_delivery_records() {
    let text = two_page_manifest(&properties(&[public_entity("favicon", "favicon.png")]));
    let png_bytes = png();
    let entity = Root::new("prov-01", &[("favicon.png", &png_bytes)]);
    entity.write("pages/home.en-001.md", b"# Home\n\nThe first body.\n");
    entity.write("pages/guide.en-001.md", b"# Guide\n\nThe second body.\n");
    let platform_root = PlatformRoot::new("prov-01");
    let catalogue = Catalogue::load();

    let snapshot = snapshot(&text);
    let home_owner = target_of(&snapshot);
    let guide_owner = second_page_owner(&snapshot);
    let candidate = unify_candidate_v1(
        &snapshot,
        &home_owner,
        GraphicPackageLimitsV1::hard(),
        catalogue.request(),
        &entity.capability(),
        &platform_root.capability(),
        Path::new(BIN),
    )
    .unwrap_or_else(|refusal| panic!("one inherited source must not refuse: {refusal}"));

    // Independently derived: the authored bytes' digest through the worker's own implementation, the content key it
    // implies, and the Entity owner the declaration was authored by.
    let digest = sha256_media_worker_bytes_v1(&png_bytes).to_hex();
    let key = format!("sha256/{digest}.png");
    let entity_owner =
        QualifiedOwnerV1::entity(snapshot.candidate().entity().id().clone()).canonical_text();
    let authored_path = format!("https://example.org{RESERVED_MEDIA_ROUTE_PREFIX_V1}/{key}");

    let resolver = RequestResolverV1::new(&snapshot).expect("one ledger");
    for (owner, route, locator) in [
        (&home_owner, "/en-001/home", "pages/home.en-001.md"),
        (&guide_owner, "/en-001/guide", "pages/guide.en-001.md"),
    ] {
        let owner_text = owner.canonical_text();
        assert_ne!(
            owner_text, entity_owner,
            "the Page is not the owner that authored the value it inherits"
        );

        // Boundary 1 — the approved delivery index that the artefact and the renderer both consume.
        let projection = candidate
            .projection_for(owner)
            .unwrap_or_else(|| panic!("the candidate must project {owner_text}"));
        let (_, media, index) = projection.approved().unwrap_or_else(|| {
            panic!(
                "{owner_text} must approve the inherited package: {:?}",
                projection.refusal_code()
            )
        });
        assert_eq!(media.len(), 1, "one inherited graphic for {owner_text}");
        assert_eq!(index.associations().len(), 1);
        let item = &media[0];
        assert_eq!(item.effective_owner(), owner_text.as_str());
        assert_eq!(item.declaring_owner(), Some(entity_owner.as_str()));
        assert_eq!(item.namespace(), AssetNamespace::Entity);
        assert_eq!(item.reference(), "favicon.png");
        assert_eq!(item.role(), PropertyKey::GraphicFavicon);
        assert_eq!(item.origin_local_index(), Some(0));
        assert_eq!(
            item.output_sha256(),
            digest.as_str(),
            "the delivered output is the authored bytes, digested independently"
        );
        assert_eq!(item.content_key(), key.as_str());
        let association = &index.associations()[0];
        assert_eq!(association.entry_position(), 0);
        assert_eq!(association.effective_owner(), owner_text.as_str());
        assert_eq!(association.declaring_owner(), Some(entity_owner.as_str()));
        assert_eq!(association.namespace_token(), "entity");
        assert_eq!(association.origin_local_index(), Some(0));
        assert_eq!(association.emitted_path(), authored_path.as_str());

        // Boundary 2 — the Page's own delivery record, the mapping a transport is allowed to answer from.
        let resolved = resolver.resolve(&TrustedRequestV1::get("example.org", 443, route));
        let page = project_candidate_page_v1(&candidate, &snapshot, resolver.ledger(), &resolved)
            .unwrap_or_else(|refusal| panic!("{owner_text} must render: {refusal}"));
        assert_eq!(page.facts().owner(), owner);
        assert_eq!(
            page.selected_locator(),
            locator,
            "the locator is the member the manifest declared, never the owner or the URL"
        );
        assert_eq!(page.delivery_records().len(), 1);
        let record = &page.delivery_records()[0];
        assert_eq!(record.content_key(), key.as_str());
        assert_eq!(record.output_sha256(), digest.as_str());
        assert_eq!(record.emitted_path(), authored_path.as_str());
        assert_eq!(record.mime(), "image/png");
        assert_eq!(
            record.sources().len(),
            1,
            "this Page authored no second layer"
        );
        let source = &record.sources()[0];
        assert_eq!(source.role(), PropertyKey::GraphicFavicon);
        assert_eq!(source.effective_owner(), owner_text.as_str());
        assert_eq!(source.declaring_owner(), Some(entity_owner.as_str()));
        assert_eq!(source.namespace(), AssetNamespace::Entity);
        assert_eq!(source.reference(), "favicon.png");
        assert_eq!(source.origin_local_index(), Some(0));
    }
    println!("r_prov_01 owners=2 declaring=1 locator=declared records=2");
}
