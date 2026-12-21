//! M1-02 `physical mapping/no-overwrite and independent candidate framing` (S14, attempt 1).
//!
//! One integration target that makes the accepted immutable v4 artefact/store contracts observable
//! from outside the crate, through the public API and `std` only:
//!
//! * the **expected identity** of every store is authored here, by an inventory serializer written
//!   in this file and hashed by the SHA-256 implementation in `independent_sha256`. Neither
//!   `inventory()`, `inventory_sha256()`, `publication_artefact_sha256_v1` nor any other function
//!   under verification computes an expectation. The digests this file reports are its own, and the
//!   bytes it compares them against are the bytes the store wrote.
//! * the **caller root configurations** are the two explicit caller-selected paths
//!   `publication-default` and `publication-custom` beneath one isolated test-owned parent, plus the
//!   two further explicit roots `publication-twin-a` and `publication-twin-b`. Every root is passed
//!   as an argument to `store(root)`/`load_expected(root, expected)`: the module holds no default,
//!   preference, discovery or resolution rule, and nothing here adds one.
//! * an occupied or foreign root is refused by the exclusive create itself, with its pre-existing
//!   entries recorded before and after, so no overwrite, partial adoption or extra entry occurs.
//!
//! Host limits are stated rather than implied. Nothing in this file claims an atomic whole-tree
//! snapshot: the loader's final name pass is a bounded second look, not a snapshot, and NF-05
//! remains an open GAP carried by the closed M1-09 evidence.
//!
//! Every case uses a uniquely named task-owned scratch tree and removes it on drop; no case touches
//! repository content, an Owner file or shared state. Each case prints one stable evidence line
//! beginning `m1_02 ` to the raw process stdout, so the outcome, the host facts and the refusal
//! tokens become durable evidence in the raw job log.

use std::fs;
use std::path::{Path, PathBuf};

use solo_adapters::publication_artefact::{
    MEDIA_DIRECTORY_V1, PublicationArtefactRefusalKindV1, PublicationArtefactRefusalV1,
    PublicationArtefactV1, from_candidate,
};
use solo_domain::RepresentationVisibilityV1;

/// The artefact profile this build must still write and read. Spelled here as an independent
/// literal rather than read from the module, so a silent profile change is a failure in this file.
const EXPECTED_PROFILE_V1: &str = "solo.publication-artefact.v4";

/// The inventory field that names the digest of the inventory's own bytes, spelled independently.
const EXPECTED_DIGEST_FIELD_V1: &str = "inventory-sha256";

/// The approved catalogue digest the approved Platform binding names. Used only as a cross-check
/// that the copied fixture Platform is the approved one.
const APPROVED_CATALOGUE_SHA256: &str =
    "ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7";

/// The approved catalogue version the fixture manifest pins.
const PLATFORM_VERSION: &str = "1.0.0";

/// An independent SHA-256 implementation (FIPS 180-4), written for this target.
///
/// The workspace has no external hashing dependency and the module under verification owns its own
/// digest, so an expectation computed with that digest would not be independent. This is a second,
/// separate implementation; its constants and logic were checked against the published NIST
/// vectors (the empty message, `abc`, and a multi-block input) before it was used.
mod independent_sha256 {
    /// The sixty-four round constants.
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    /// The initial hash value.
    const H: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    /// One 32-bit right rotation.
    fn rotr(value: u32, count: u32) -> u32 {
        value.rotate_right(count)
    }

    /// The lower-case hexadecimal SHA-256 of exactly these bytes.
    pub fn to_hex(bytes: &[u8]) -> String {
        let mut message: Vec<u8> = Vec::with_capacity(bytes.len() + 72);
        message.extend_from_slice(bytes);
        message.push(0x80);
        while message.len() % 64 != 56 {
            message.push(0);
        }
        let bits = u64::try_from(bytes.len())
            .expect("the message length fits in u64")
            .wrapping_mul(8);
        message.extend_from_slice(&bits.to_be_bytes());
        let mut hash = H;
        for block in message.chunks(64) {
            let mut w = [0_u32; 64];
            for (index, chunk) in block.chunks(4).enumerate() {
                w[index] = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            }
            for index in 16..64 {
                let s0 = rotr(w[index - 15], 7) ^ rotr(w[index - 15], 18) ^ (w[index - 15] >> 3);
                let s1 = rotr(w[index - 2], 17) ^ rotr(w[index - 2], 19) ^ (w[index - 2] >> 10);
                w[index] = w[index - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[index - 7])
                    .wrapping_add(s1);
            }
            let mut a = hash[0];
            let mut b = hash[1];
            let mut c = hash[2];
            let mut d = hash[3];
            let mut e = hash[4];
            let mut f = hash[5];
            let mut g = hash[6];
            let mut h = hash[7];
            for index in 0..64 {
                let s1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
                let choose = (e & f) ^ ((!e) & g);
                let temp1 = h
                    .wrapping_add(s1)
                    .wrapping_add(choose)
                    .wrapping_add(K[index])
                    .wrapping_add(w[index]);
                let s0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
                let majority = (a & b) ^ (a & c) ^ (b & c);
                let temp2 = s0.wrapping_add(majority);
                h = g;
                g = f;
                f = e;
                e = d.wrapping_add(temp1);
                d = c;
                c = b;
                b = a;
                a = temp1.wrapping_add(temp2);
            }
            let round = [a, b, c, d, e, f, g, h];
            for (slot, value) in hash.iter_mut().zip(round) {
                *slot = slot.wrapping_add(value);
            }
        }
        let mut text = String::with_capacity(64);
        for word in hash {
            text.push_str(&format!("{word:08x}"));
        }
        text
    }
}

/// A small known-valid 2x2 RGBA PNG, held as bytes the confined inspector accepts on its own.
const FIXTURE_PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAFklEQVR4AWL6z8DwHwSZGEEkw38GAAAAAP//4+5legAAAAZJREFUAwBBDwb/5c5bAAAAAABJRU5ErkJggg==";

/// The directory a scratch tree is created in.
///
/// On Linux the confined reader takes an immutable `FICLONE` clone, so every fixture must sit on the
/// reflink-capable fixture filesystem the workflow exports; a missing value is a loud failure, never
/// a quiet skip, exactly as the accepted suites behave. Other hosts keep the runner temp directory.
fn scratch_parent() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        match std::env::var_os("SOLO_TEST_SOURCE_FS_ROOT") {
            Some(root) if !root.is_empty() => PathBuf::from(root),
            _ => panic!(
                "SOLO_TEST_SOURCE_FS_ROOT must name the reflink fixture filesystem; refusing to run the framing evidence on an unverified filesystem"
            ),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::env::temp_dir()
    }
}

/// A task-owned Entity content root, removed on drop.
struct Scratch {
    base: PathBuf,
}

impl Scratch {
    fn new(label: &str) -> Self {
        let base =
            scratch_parent().join(format!("solo-m1-02-entity-{}-{label}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("pages")).expect("create the scratch pages directory");
        fs::create_dir_all(base.join("assets")).expect("create the scratch assets directory");
        Self { base }
    }

    /// Writes one member of the Entity root, creating its directories.
    fn write(&self, relative: &str, bytes: &[u8]) {
        let path = self.base.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create a fixture parent");
        }
        fs::write(path, bytes).expect("write a fixture member");
    }

    /// The held Entity capability, adopted from an explicit trust assertion.
    fn capability(&self) -> solo_adapters::ContentRootCapability {
        let capability = solo_adapters::ContentRootCapability::adopt_bootstrap_path(
            &self.base,
            solo_adapters::RootProvenanceV1::OperatorDesignatedContentRoot,
        )
        .expect("the scratch Entity root is adoptable");
        assert_eq!(
            capability.provenance(),
            solo_adapters::RootProvenanceV1::OperatorDesignatedContentRoot
        );
        capability
    }
}

impl Drop for Scratch {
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

/// A disposable copy of the installed approved Platform library, removed on drop.
struct PlatformFixture {
    base: PathBuf,
    platform: PathBuf,
}

impl PlatformFixture {
    fn new(label: &str) -> Self {
        let base = scratch_parent().join(format!(
            "solo-m1-02-platform-{}-{label}",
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
        Catalogue::load(&self.platform)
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

impl Catalogue {
    fn load(platform: &Path) -> Self {
        let bytes = fs::read(platform.join("assets").join("catalogue-1.0.0.json"))
            .expect("the installed catalogue is present");
        assert_eq!(
            solo_application::sha256_media_worker_bytes_v1(&bytes).to_hex(),
            APPROVED_CATALOGUE_SHA256,
            "the copied catalogue is the approved one"
        );
        let model = solo_adapters::parse_platform_asset_catalogue_v1(&bytes, PLATFORM_VERSION)
            .expect("the strict parser accepts the installed catalogue");
        Self { model, bytes }
    }
}

/// An isolated test-owned parent directory for the explicitly supplied store roots, removed on drop.
///
/// The parent is private, so a store beneath it is judged on its own name rather than on an
/// untrusted parent.
struct StoreParent {
    base: PathBuf,
}

impl StoreParent {
    fn new(label: &str) -> Self {
        let base =
            scratch_parent().join(format!("solo-m1-02-parent-{}-{label}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir(&base).expect("create the private store parent");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&base, fs::Permissions::from_mode(0o700))
                .expect("a private store parent");
        }
        Self { base }
    }

    /// One explicit caller-selected root beneath the parent.
    ///
    /// Nothing is created here: the store's exclusive create is what makes the root, so an occupied
    /// name is refused rather than reused.
    fn root(&self, name: &str) -> PathBuf {
        self.base.join(name)
    }
}

impl Drop for StoreParent {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

/// The exact entries of one directory tree: names relative to `path` with the bytes each holds.
///
/// A directory is recorded as its own name plus its nested entries, so an addition, removal or byte
/// change anywhere inside the tree is visible in the recorded set.
fn directory_entries(path: &Path) -> Vec<(String, Vec<u8>)> {
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    for entry in fs::read_dir(path).expect("list the directory") {
        let entry = entry.expect("a directory entry");
        let file_type = entry.file_type().expect("a file type");
        let name = entry.file_name().to_string_lossy().into_owned();
        if file_type.is_dir() {
            for (inner, bytes) in directory_entries(&entry.path()) {
                entries.push((format!("{name}/{inner}"), bytes));
            }
        } else {
            entries.push((name, fs::read(entry.path()).expect("read one entry")));
        }
    }
    entries.sort();
    entries
}

/// The exact bytes of [`FIXTURE_PNG`].
fn png() -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(FIXTURE_PNG.len() / 4 * 3);
    let mut accumulator: u32 = 0;
    let mut bits = 0_u32;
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

/// The CRC-32 one PNG chunk trailer carries.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = 0_u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// The same PNG with one extra ancillary text chunk before its trailer.
///
/// Two valid encodings of the same pixels: different source bytes, identical decoded image. The
/// approved inspector accepts both, so the twin roots below hold genuinely distinct payload bytes.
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

/// The host facts every evidence line carries.
fn host_facts() -> String {
    format!(
        "os={} arch={}",
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

/// Emits one evidence line to the raw process stdout, bypassing the test harness capture.
///
/// `cargo test` captures `println!` output for a passing test, so a captured line never reaches the
/// job log. A direct write to the stdout handle is not captured: the observed outcome, the host
/// facts and the refusal tokens become durable evidence in the raw job log.
fn emit_evidence(line: &str) {
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

/// The fixture manifest: one Entity, one Facet, one Site, one Page, one representation, one public
/// Entity favicon.
///
/// The identity values the two root configurations differ in — the Entity label and the Site's
/// canonical origin — are arguments, so two fixtures produce two distinct manifests, two distinct
/// candidate digests, two distinct Page documents and two distinct payloads.
fn manifest_text(label: &str, canonical: &str) -> String {
    let mut text = String::new();
    text.push_str("{\n");
    text.push_str("  \"schemaVersion\": \"2.0.0\",\n");
    text.push_str("  \"propertyRegistryVersion\": \"1.0.0\",\n");
    text.push_str("  \"platformAssetLibraryVersion\": \"1.0.0\",\n");
    text.push_str("  \"siteBindings\": [ { \"facetId\": \"main\", \"siteId\": \"corporate\",\n");
    text.push_str("    \"canonical\": \"");
    text.push_str(canonical);
    text.push_str("\", \"landing\": \"home\" } ],\n");
    text.push_str("  \"entity\": { \"id\": \"acme\", \"label\": \"");
    text.push_str(label);
    text.push_str("\",\n");
    text.push_str("\"properties\": {\n");
    text.push_str("\"graphic.favicon\": { \"inheritance\": \"inherit\", \"currentContext\": [\n");
    text.push_str(
        "  { \"source\": { \"namespace\": \"entity\", \"reference\": \"favicon.png\" }, \"exposure\": \"public\" } ] }\n",
    );
    text.push_str("},\n");
    text.push_str("    \"facets\": [ { \"id\": \"main\", \"label\": \"Main\", \"sites\": [\n");
    text.push_str(
        "      { \"id\": \"corporate\", \"label\": \"Corporate\", \"defaultLocale\": \"en-001\",\n",
    );
    text.push_str(
        "        \"pages\": [ { \"id\": \"home\", \"label\": \"Home\", \"entryPaths\": [\"/home\"],\n",
    );
    text.push_str(
        "          \"representations\": [ { \"locale\": \"en-001\", \"route\": { \"path\": \"/en-001/home\" },\n",
    );
    text.push_str(
        "            \"sourceCandidates\": { \"markdown\": \"pages/home.en-001.md\" } } ] } ] } ] } ] }\n",
    );
    text.push_str("}\n");
    text
}

/// Builds one artefact through the accepted production seam: parse, integrate, unify, assemble.
///
/// The manifest declares only an Entity favicon, whose PNG is inspected in process, so no confined
/// media worker is spawned; the placeholder executable path is never invoked.
fn build_artefact(
    entity: &Scratch,
    platform: &PlatformFixture,
    label: &str,
    canonical: &str,
) -> PublicationArtefactV1 {
    let text = manifest_text(label, canonical);
    let snapshot = solo_adapters::SiteManifestSourceV2::adopt(text.as_bytes())
        .unwrap_or_else(|error| panic!("the fixture manifest must parse: {error}"))
        .integrate()
        .unwrap_or_else(|error| panic!("the fixture manifest must integrate: {error}"));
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
        selected_version: PLATFORM_VERSION,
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
        Path::new("m1-02-no-avif-worker-not-invoked"),
    )
    .unwrap_or_else(|refusal| panic!("the fixture candidate must unify: {refusal}"));
    from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the fixture artefact must assemble: {refusal}"))
}

/// The inventory body this file authors for `artefact`, field by field.
///
/// Every value is taken from the artefact's own typed public accessors and every digest is computed
/// by `independent_sha256`. `inventory()`, `inventory_sha256()`, `html_sha256()` and
/// `publication_artefact_sha256_v1` are deliberately not used: the expectation must not be derived
/// by the path it is checking.
fn independent_body(artefact: &PublicationArtefactV1) -> String {
    let mut text = String::new();
    text.push_str("profile\t");
    text.push_str(EXPECTED_PROFILE_V1);
    text.push('\n');
    text.push_str("candidate\t");
    text.push_str(artefact.candidate_digest());
    text.push('\n');
    text.push_str("manifest\t");
    text.push_str(artefact.manifest_sha256());
    text.push('\n');
    text.push_str("pin\t");
    text.push_str(artefact.pin_library());
    text.push('\t');
    text.push_str(artefact.pin_catalogue());
    text.push('\n');
    for owner in artefact.required_owners() {
        text.push_str("required\t");
        text.push_str(owner);
        text.push('\n');
    }
    for (index, page) in artefact.pages().iter().enumerate() {
        let position = index.to_string();
        text.push_str("page\t");
        text.push_str(&position);
        text.push('\t');
        text.push_str(page.owner());
        text.push('\t');
        text.push_str(page.canonical_url());
        text.push('\t');
        text.push_str(page.origin().unwrap_or_default());
        text.push('\t');
        text.push_str(page.site_base().unwrap_or_default());
        text.push('\t');
        text.push_str(
            page.visibility()
                .map_or("", RepresentationVisibilityV1::token),
        );
        text.push('\t');
        text.push_str(&independent_sha256::to_hex(page.html()));
        text.push('\t');
        text.push_str(&page.html().len().to_string());
        text.push('\n');
        for record in page.records() {
            text.push_str("record\t");
            text.push_str(&position);
            text.push('\t');
            text.push_str(record.content_key());
            text.push('\t');
            text.push_str(record.emitted_path());
            text.push('\t');
            text.push_str(record.mime());
            text.push('\t');
            text.push_str(&record.output_bytes().to_string());
            text.push('\t');
            text.push_str(record.output_sha256());
            text.push('\n');
        }
    }
    for item in artefact.media() {
        text.push_str("media\t");
        text.push_str(item.content_key());
        text.push('\t');
        text.push_str(item.mime());
        text.push('\t');
        text.push_str(&item.output_bytes().to_string());
        text.push('\t');
        text.push_str(&independent_sha256::to_hex(item.bytes()));
        text.push('\n');
    }
    text
}

/// The complete expected inventory text this file authors, with the independent digest of its body.
fn independent_inventory(artefact: &PublicationArtefactV1) -> (String, String) {
    let body = independent_body(artefact);
    let digest = independent_sha256::to_hex(body.as_bytes());
    let mut text = body;
    text.push_str(EXPECTED_DIGEST_FIELD_V1);
    text.push('\t');
    text.push_str(&digest);
    text.push('\n');
    (text, digest)
}

/// Asserts the store holds exactly the inventory and payloads this file authored, and returns the
/// independently computed inventory digest a caller may hold as its expected identity.
fn assert_store_is_exactly_what_was_authored(
    root: &Path,
    artefact: &PublicationArtefactV1,
) -> String {
    let (text, digest) = independent_inventory(artefact);
    let stored = fs::read(root.join("inventory.txt")).expect("read the stored inventory");
    assert_eq!(
        stored.as_slice(),
        text.as_bytes(),
        "the stored inventory is exactly the authored text"
    );
    assert_eq!(
        independent_sha256::to_hex(stored.as_slice()),
        digest,
        "the authored digest names the stored inventory bytes"
    );
    for (index, page) in artefact.pages().iter().enumerate() {
        let bytes = fs::read(root.join(format!("page-{index}.html")))
            .expect("read one stored Page document");
        assert_eq!(
            bytes.as_slice(),
            page.html(),
            "stored Page {index} is the artefact's Page bytes"
        );
    }
    let mut expected: Vec<(String, Vec<u8>)> = Vec::new();
    for (index, item) in artefact.media().iter().enumerate() {
        let key_digest = independent_sha256::to_hex(item.content_key().as_bytes());
        expected.push((
            format!("media-{index}-{}.bin", &key_digest[..16]),
            item.bytes().to_vec(),
        ));
    }
    let mut actual: Vec<(String, Vec<u8>)> = Vec::new();
    for entry in fs::read_dir(root.join("media")).expect("list the stored media directory") {
        let entry = entry.expect("one media entry");
        actual.push((
            entry.file_name().to_string_lossy().into_owned(),
            fs::read(entry.path()).expect("read one stored payload"),
        ));
    }
    expected.sort();
    actual.sort();
    assert_eq!(
        actual, expected,
        "the stored payload set is exactly the declared payload set and nothing else"
    );
    digest
}

/// The refusal one store into `root` makes.
fn store_refusal(artefact: &PublicationArtefactV1, root: &Path) -> PublicationArtefactRefusalV1 {
    match artefact.store(root) {
        Ok(()) => panic!("the store was accepted where a refusal was required"),
        Err(refusal) => refusal,
    }
}

/// The refusal one reload of `root` makes against an optional caller-held expectation.
fn load_refusal(root: &Path, expected: Option<&str>) -> PublicationArtefactRefusalV1 {
    let outcome = match expected {
        Some(digest) => PublicationArtefactV1::load_expected(root, digest),
        None => PublicationArtefactV1::load(root),
    };
    match outcome {
        Ok(_) => panic!("the reload was accepted where a refusal was required"),
        Err(refusal) => refusal,
    }
}

/// Asserts one refusal's exact kind, stable token and detail.
fn assert_refusal(
    refusal: &PublicationArtefactRefusalV1,
    kind: PublicationArtefactRefusalKindV1,
    token: &str,
    detail: &str,
) {
    assert_eq!(refusal.kind(), kind, "kind of the refusal: {refusal}");
    assert_eq!(refusal.token(), token, "stable token: {refusal}");
    assert_eq!(refusal.detail(), detail, "exact detail: {refusal}");
}

/// The authored Markdown body of the default-root fixture.
const DEFAULT_MARKDOWN: &[u8] = b"# Home\n\nA body.\n";

/// The authored Markdown body of the nondefault and twin fixtures.
const CUSTOM_MARKDOWN: &[u8] = b"# Home\n\nA different body, deliberately longer.\n";

/// The Entity label of the default-root fixture.
const DEFAULT_LABEL: &str = "Acme";

/// The Entity label of the nondefault and twin fixtures.
const CUSTOM_LABEL: &str = "Acme Twin";

/// The canonical origin of the default-root fixture.
const DEFAULT_ORIGIN: &str = "https://example.org";

/// The canonical origin of the nondefault and twin fixtures.
const CUSTOM_ORIGIN: &str = "https://twin.example.org";

/// AC2 and AC3 — the preferred/default caller root accepts an independently authored identity.
///
/// The expectation is authored here from the artefact's typed accessors and hashed by this file's own
/// SHA-256; the store's own bytes are compared against that text; the authored digest accepts the
/// store; and a one-character change to it is refused rather than repaired.
#[test]
fn m1_02_ac2_ac3_default_root_accepts_an_independently_authored_identity() {
    let entity = Scratch::new("ac3");
    entity.write("pages/home.en-001.md", DEFAULT_MARKDOWN);
    entity.write("assets/favicon.png", &png());
    let platform = PlatformFixture::new("ac3");
    let artefact = build_artefact(&entity, &platform, DEFAULT_LABEL, DEFAULT_ORIGIN);

    // The explicitly supplied preferred/default root: a literal final component beneath an isolated
    // test-owned parent. Nothing in the module knows this name.
    let parent = StoreParent::new("ac3");
    let root = parent.root("publication-default");
    assert!(
        !root.exists(),
        "the caller-selected root is absent before the store"
    );
    artefact
        .store(&root)
        .expect("the explicitly supplied default root accepts the artefact");

    let digest = assert_store_is_exactly_what_was_authored(&root, &artefact);
    assert_eq!(digest.len(), 64, "the authored identity is a sha256 digest");

    let reloaded = PublicationArtefactV1::load_expected(&root, &digest).unwrap_or_else(|refusal| {
        panic!("the store must reload against the authored identity: {refusal}")
    });
    assert_eq!(reloaded.candidate_digest(), artefact.candidate_digest());
    assert_eq!(reloaded.manifest_sha256(), artefact.manifest_sha256());
    assert_eq!(reloaded.pin_library(), artefact.pin_library());
    assert_eq!(reloaded.required_owners(), artefact.required_owners());
    assert_eq!(reloaded.pages().len(), artefact.pages().len());
    for (stored, assembled) in reloaded.pages().iter().zip(artefact.pages()) {
        assert_eq!(stored.owner(), assembled.owner());
        assert_eq!(stored.canonical_url(), assembled.canonical_url());
        assert_eq!(stored.origin(), assembled.origin());
        assert_eq!(stored.site_base(), assembled.site_base());
        assert_eq!(stored.visibility(), assembled.visibility());
        assert_eq!(stored.html(), assembled.html(), "the reloaded Page bytes");
    }
    assert!(
        !reloaded.media().is_empty(),
        "the declared favicon is a retained payload"
    );
    assert_eq!(reloaded.media().len(), artefact.media().len());
    for (stored, assembled) in reloaded.media().iter().zip(artefact.media()) {
        assert_eq!(stored.content_key(), assembled.content_key());
        assert_eq!(stored.mime(), assembled.mime());
        assert_eq!(
            stored.bytes(),
            assembled.bytes(),
            "the reloaded payload bytes"
        );
    }
    assert_eq!(
        independent_inventory(&reloaded),
        independent_inventory(&artefact),
        "the reloaded artefact carries the same independently authored inventory"
    );

    // The negative half of AC2: one character changed in the authored expectation is refused, and
    // refused as the expectation rather than repaired, substituted or silently accepted.
    let mut changed: Vec<char> = digest.chars().collect();
    changed[0] = if changed[0] == 'a' { 'b' } else { 'a' };
    let changed: String = changed.into_iter().collect();
    assert_ne!(changed, digest, "the expectation really changed");
    let refusal = load_refusal(&root, Some(&changed));
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "expected-inventory-digest",
    );

    emit_evidence(&format!(
        "m1_02 ac2_ac3 host={} root=publication-default pages={} payloads={} inventory_sha256={digest} positive=accepted negative=corrupt-record/expected-inventory-digest",
        host_facts(),
        artefact.pages().len(),
        artefact.media().len()
    ));
}

/// AC4 — the nondefault caller root has its own independent identity, and no fallback exists.
///
/// Two artefacts with distinct manifest, candidate and inventory digests are stored at two explicitly
/// supplied roots beneath one parent. Each root reloads against its own authored identity, and the
/// other root's expectation is refused: a load never discovers, resolves or falls back to a different
/// root, because there is no such behaviour to fall back to.
#[test]
fn m1_02_ac4_nondefault_root_has_its_own_identity_and_no_fallback() {
    let default_entity = Scratch::new("ac4-default");
    default_entity.write("pages/home.en-001.md", DEFAULT_MARKDOWN);
    default_entity.write("assets/favicon.png", &png());
    let custom_entity = Scratch::new("ac4-custom");
    custom_entity.write("pages/home.en-001.md", CUSTOM_MARKDOWN);
    custom_entity.write("assets/favicon.png", &png_tagged("m1-02-ac4-custom"));
    let platform = PlatformFixture::new("ac4");
    let default_artefact =
        build_artefact(&default_entity, &platform, DEFAULT_LABEL, DEFAULT_ORIGIN);
    let custom_artefact = build_artefact(&custom_entity, &platform, CUSTOM_LABEL, CUSTOM_ORIGIN);

    let parent = StoreParent::new("ac4");
    let default_root = parent.root("publication-default");
    let custom_root = parent.root("publication-custom");
    default_artefact
        .store(&default_root)
        .expect("the default root accepts its own artefact");
    custom_artefact
        .store(&custom_root)
        .expect("the custom root accepts its own artefact");

    let default_digest =
        assert_store_is_exactly_what_was_authored(&default_root, &default_artefact);
    let custom_digest = assert_store_is_exactly_what_was_authored(&custom_root, &custom_artefact);
    assert_ne!(
        default_artefact.manifest_sha256(),
        custom_artefact.manifest_sha256(),
        "the two caller configurations were built from different manifests"
    );
    assert_ne!(
        default_artefact.candidate_digest(),
        custom_artefact.candidate_digest(),
        "the two caller configurations are different candidates"
    );
    assert_ne!(
        default_digest, custom_digest,
        "the two caller roots hold distinct inventory identities"
    );

    let reloaded_default = PublicationArtefactV1::load_expected(&default_root, &default_digest)
        .unwrap_or_else(|refusal| {
            panic!("the default root must reload against its own identity: {refusal}")
        });
    let reloaded_custom = PublicationArtefactV1::load_expected(&custom_root, &custom_digest)
        .unwrap_or_else(|refusal| {
            panic!("the custom root must reload against its own identity: {refusal}")
        });
    assert_eq!(
        reloaded_default.pages()[0].html(),
        default_artefact.pages()[0].html()
    );
    assert_eq!(
        reloaded_custom.pages()[0].html(),
        custom_artefact.pages()[0].html()
    );
    assert_eq!(reloaded_default.media()[0].bytes(), png().as_slice());
    assert_eq!(
        reloaded_custom.media()[0].bytes(),
        png_tagged("m1-02-ac4-custom").as_slice()
    );

    // No implicit fallback, in either direction: the neighbouring root's expectation is decided as a
    // wrong expectation, not satisfied by discovering the other root.
    assert_refusal(
        &load_refusal(&custom_root, Some(&default_digest)),
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "expected-inventory-digest",
    );
    assert_refusal(
        &load_refusal(&default_root, Some(&custom_digest)),
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "expected-inventory-digest",
    );

    emit_evidence(&format!(
        "m1_02 ac4 host={} default_inventory_sha256={default_digest} custom_inventory_sha256={custom_digest} own_identity=accepted cross_expectation=corrupt-record/expected-inventory-digest",
        host_facts()
    ));
}

/// AC5 — twin roots hold independently identifiable artefacts and never leak identity across roots.
///
/// The two roots carry distinct candidate, manifest and inventory digests, distinct Page bytes and
/// distinct payload bytes. Each root reloads against its own authored identity, and a cross-root load
/// (`load_expected(root_a, digest_b)` and the converse) is refused as the wrong expectation.
#[test]
fn m1_02_ac5_twin_roots_are_independent() {
    let entity_a = Scratch::new("ac5-a");
    entity_a.write("pages/home.en-001.md", DEFAULT_MARKDOWN);
    entity_a.write("assets/favicon.png", &png());
    let entity_b = Scratch::new("ac5-b");
    entity_b.write("pages/home.en-001.md", CUSTOM_MARKDOWN);
    entity_b.write("assets/favicon.png", &png_tagged("m1-02-ac5-b"));
    let platform = PlatformFixture::new("ac5");
    let artefact_a = build_artefact(&entity_a, &platform, DEFAULT_LABEL, DEFAULT_ORIGIN);
    let artefact_b = build_artefact(&entity_b, &platform, CUSTOM_LABEL, CUSTOM_ORIGIN);

    let parent = StoreParent::new("ac5");
    let root_a = parent.root("publication-twin-a");
    let root_b = parent.root("publication-twin-b");
    artefact_a
        .store(&root_a)
        .expect("the first twin root accepts its artefact");
    artefact_b
        .store(&root_b)
        .expect("the second twin root accepts its artefact");

    let digest_a = assert_store_is_exactly_what_was_authored(&root_a, &artefact_a);
    let digest_b = assert_store_is_exactly_what_was_authored(&root_b, &artefact_b);

    // Distinct identities in every dimension AC5 names.
    assert_ne!(
        artefact_a.candidate_digest(),
        artefact_b.candidate_digest(),
        "twin candidates are distinct"
    );
    assert_ne!(
        artefact_a.manifest_sha256(),
        artefact_b.manifest_sha256(),
        "twin manifests are distinct"
    );
    assert_ne!(digest_a, digest_b, "twin inventories are distinct");
    assert_ne!(
        artefact_a.pages()[0].html(),
        artefact_b.pages()[0].html(),
        "twin Page bytes are distinct"
    );
    assert_ne!(
        artefact_a.media()[0].bytes(),
        artefact_b.media()[0].bytes(),
        "twin payload bytes are distinct"
    );
    assert!(
        !artefact_a.media().is_empty() && !artefact_b.media().is_empty(),
        "each twin retains its own payload"
    );

    let reloaded_a = PublicationArtefactV1::load_expected(&root_a, &digest_a)
        .unwrap_or_else(|refusal| panic!("twin A must reload against its own identity: {refusal}"));
    let reloaded_b = PublicationArtefactV1::load_expected(&root_b, &digest_b)
        .unwrap_or_else(|refusal| panic!("twin B must reload against its own identity: {refusal}"));
    assert_eq!(reloaded_a.media()[0].bytes(), png().as_slice());
    assert_eq!(
        reloaded_b.media()[0].bytes(),
        png_tagged("m1-02-ac5-b").as_slice()
    );
    assert_ne!(reloaded_a.media()[0].bytes(), reloaded_b.media()[0].bytes());

    // No cross-root leakage, in both directions.
    assert_refusal(
        &load_refusal(&root_a, Some(&digest_b)),
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "expected-inventory-digest",
    );
    assert_refusal(
        &load_refusal(&root_b, Some(&digest_a)),
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "expected-inventory-digest",
    );

    emit_evidence(&format!(
        "m1_02 ac5 host={} twin_a_inventory_sha256={digest_a} twin_b_inventory_sha256={digest_b} distinct_candidate=true distinct_manifest=true distinct_pages=true distinct_payload=true cross_root=corrupt-record/expected-inventory-digest",
        host_facts()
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

/// AC6 — an occupied or foreign root is refused, and its pre-existing contents survive unchanged.
///
/// The refusal is the exclusive create's own: `ForeignRecord` / `foreign-record` / `root-exists`. The
/// occupied root's entry names and bytes are recorded before and after, and the parent's own entry
/// list is recorded too, so "nothing was overwritten" and "no entry was created" are both observed
/// rather than asserted from the refusal alone. An untrusted parent stays a distinct fact
/// (`Io` / `parent-untrusted`). The third distinct fact, an unsafe location (`Io` / `root-unsafe`),
/// needs a host-level link or mount arrangement that this order does not create; it remains covered
/// by the accepted in-file test `a_root_beneath_a_symlinked_parent_is_refused_as_unsafe`, which this
/// candidate leaves unmodified.
#[test]
fn m1_02_ac6_occupied_and_foreign_roots_are_refused_without_writing() {
    let entity = Scratch::new("ac6");
    entity.write("pages/home.en-001.md", DEFAULT_MARKDOWN);
    entity.write("assets/favicon.png", &png());
    let platform = PlatformFixture::new("ac6");
    let artefact = build_artefact(&entity, &platform, DEFAULT_LABEL, DEFAULT_ORIGIN);

    // 1. An occupied root, holding entries the artefact never names.
    let parent = StoreParent::new("ac6-occupied");
    let root = parent.root("publication-foreign");
    fs::create_dir(&root).expect("create the occupied root");
    fs::write(
        root.join("owner-note.txt"),
        b"an owner file that must survive",
    )
    .expect("owner file");
    fs::write(root.join("inventory.txt"), b"not the artefact's inventory").expect("foreign file");
    fs::create_dir(root.join("existing")).expect("a pre-existing directory");
    fs::write(root.join("existing").join("kept.bin"), [0_u8, 1, 2, 3, 4]).expect("nested file");
    let before = directory_entries(&root);
    let parent_before = directory_entries(&parent.base);

    let refusal = store_refusal(&artefact, &root);
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::ForeignRecord,
        "foreign-record",
        "root-exists",
    );
    let after = directory_entries(&root);
    let parent_after = directory_entries(&parent.base);
    assert_eq!(
        after, before,
        "the occupied root's entry names and bytes are unchanged after the refusal"
    );
    assert_eq!(
        parent_after, parent_before,
        "the refusal created no entry beside the occupied root and adopted nothing"
    );

    // 2. A parent that group or others can write to is refused before any entry is created.
    let untrusted = StoreParent::new("ac6-untrusted");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&untrusted.base, fs::Permissions::from_mode(0o777))
            .expect("the world-writable parent fixture");
    }
    #[cfg(windows)]
    windows_icacls(&untrusted.base, &["/grant", "*S-1-1-0:(W)"]);
    let untrusted_root = untrusted.root("publication-default");
    let refusal = store_refusal(&artefact, &untrusted_root);
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::Io,
        "io",
        "parent-untrusted",
    );
    assert!(
        !untrusted_root.exists(),
        "no root is created under an untrusted parent"
    );

    // 3. A root under an absent parent cannot be adopted and is refused rather than created.
    let absent_base = scratch_parent().join(format!("solo-m1-02-absent-{}", std::process::id()));
    let _ = fs::remove_dir_all(&absent_base);
    let absent_root = absent_base.join("publication-default");
    let refusal = store_refusal(&artefact, &absent_root);
    assert_eq!(refusal.kind(), PublicationArtefactRefusalKindV1::Io);
    assert_eq!(refusal.token(), "io");
    assert!(
        refusal.detail().starts_with("adopt-parent:"),
        "the absent parent is named as the failing adoption: {refusal}"
    );
    assert!(
        !absent_root.exists(),
        "no root is created under an absent parent"
    );
    let _ = fs::remove_dir_all(&absent_base);

    emit_evidence(&format!(
        "m1_02 ac6 host={} occupied=foreign-record/root-exists occupied_contents=unchanged untrusted=io/parent-untrusted absent=io/adopt-parent unsafe=io/root-unsafe[preserved,covered-by-in-file-test]",
        host_facts()
    ));
}

/// A byte-for-byte copy of one stored artefact, taken through `std` only.
fn clone_store(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("create a cloned store root");
    for entry in fs::read_dir(from).expect("list the source store") {
        let entry = entry.expect("one source entry");
        let file_type = entry.file_type().expect("a file type");
        let target = to.join(entry.file_name());
        if file_type.is_dir() {
            clone_store(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy one store member");
        }
    }
}

/// The payload file name this file expects for one media entry: position plus the first sixteen
/// hexadecimal characters of the independent digest of the content key.
fn expected_media_file_name(artefact: &PublicationArtefactV1, index: usize) -> String {
    let key = artefact.media()[index].content_key();
    let digest = independent_sha256::to_hex(key.as_bytes());
    format!("media-{index}-{}.bin", &digest[..16])
}

/// Writes one store's inventory as `body` plus a trailer computed for exactly that body.
///
/// The result is self-consistent, so only a semantic check — not the store's own digest — can refuse
/// it. This is how a tamper that would survive a naive "has it been edited?" check is built.
fn write_self_consistent_inventory(root: &Path, body: &str) {
    let mut text = body.to_owned();
    text.push_str(EXPECTED_DIGEST_FIELD_V1);
    text.push('\t');
    text.push_str(&independent_sha256::to_hex(body.as_bytes()));
    text.push('\n');
    fs::write(root.join("inventory.txt"), text.as_bytes()).expect("rewrite one inventory");
}

/// The same text with the first hexadecimal character of `needle`'s first occurrence changed.
fn one_character_changed(text: &str, needle: &str) -> String {
    let flipped = {
        let mut characters: Vec<char> = needle.chars().collect();
        characters[0] = if characters[0] == 'a' { 'b' } else { 'a' };
        characters.into_iter().collect::<String>()
    };
    assert_ne!(flipped, needle, "the needle really changed");
    let changed = text.replacen(needle, &flipped, 1);
    assert_ne!(changed, text, "the occurrence was replaced");
    changed
}

/// AC7 — identity collision, mismatched inventory, mismatched bytes or length, a foreign entry and a
/// missing record are each refused with the documented kind and token, and nothing is repaired.
///
/// Each case works on its own byte-for-byte copy of one pristine store, so the cases cannot mask each
/// other. The collision and stale-digest cases are built with a *correct* trailer, which is the
/// harder form: the store's own self-digest agrees with the tampered body, so only a semantic check
/// can refuse it.
#[test]
fn m1_02_ac7_collision_and_mismatch_refusals() {
    let entity = Scratch::new("ac7");
    entity.write("pages/home.en-001.md", DEFAULT_MARKDOWN);
    entity.write("assets/favicon.png", &png());
    let platform = PlatformFixture::new("ac7");
    let artefact = build_artefact(&entity, &platform, DEFAULT_LABEL, DEFAULT_ORIGIN);

    let parent = StoreParent::new("ac7");
    let pristine = parent.root("publication-pristine");
    artefact
        .store(&pristine)
        .expect("the pristine store is written");
    let digest = assert_store_is_exactly_what_was_authored(&pristine, &artefact);
    let body = independent_body(&artefact);
    let owner = artefact.required_owners()[0].clone();
    let payload = expected_media_file_name(&artefact, 0);

    // 1. Identity collision: one more declaration of an owner the inventory already requires.
    let collision = parent.root("publication-collision");
    clone_store(&pristine, &collision);
    let required_line = format!("required\t{owner}\n");
    assert!(
        body.contains(&required_line),
        "the fixture declares this required owner"
    );
    write_self_consistent_inventory(
        &collision,
        &body.replacen(
            &required_line,
            &format!("{required_line}{required_line}"),
            1,
        ),
    );
    let refusal = load_refusal(&collision, None);
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::DuplicateRecord,
        "duplicate-record",
        &owner,
    );
    assert_refusal(
        &load_refusal(&collision, None),
        PublicationArtefactRefusalKindV1::DuplicateRecord,
        "duplicate-record",
        &owner,
    );

    // 2. The stored inventory does not match its own trailer.
    let stale = parent.root("publication-stale-digest");
    clone_store(&pristine, &stale);
    let stored =
        fs::read_to_string(stale.join("inventory.txt")).expect("read the stored inventory");
    let edited = one_character_changed(&stored, artefact.candidate_digest());
    fs::write(stale.join("inventory.txt"), edited.as_bytes()).expect("write the edited inventory");
    let refusal = load_refusal(&stale, None);
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "inventory-sha256",
    );

    // 3. The stored inventory is not the caller's expectation.
    let expectation = parent.root("publication-wrong-expectation");
    clone_store(&pristine, &expectation);
    let wrong = one_character_changed(&digest, &digest[..4]);
    let refusal = load_refusal(&expectation, Some(&wrong));
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "expected-inventory-digest",
    );
    // 4. Stored payload bytes no longer match the declared bytes (length unchanged).
    let bytes_case = parent.root("publication-payload-bytes");
    clone_store(&pristine, &bytes_case);
    let payload_path = bytes_case.join("media").join(&payload);
    let mut payload_bytes = fs::read(&payload_path).expect("read the stored payload");
    payload_bytes[0] ^= 0xff;
    fs::write(&payload_path, &payload_bytes).expect("write the edited payload");
    let refusal = load_refusal(&bytes_case, None);
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        &payload,
    );

    // 5. A stored Page no longer matches its declared length.
    let length_case = parent.root("publication-page-length");
    clone_store(&pristine, &length_case);
    let page_path = length_case.join("page-0.html");
    let page_bytes = fs::read(&page_path).expect("read the stored Page");
    fs::write(&page_path, &page_bytes[..page_bytes.len() - 1]).expect("truncate the stored Page");
    let refusal = load_refusal(&length_case, None);
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "page-0.html",
    );

    // 6. An entry beside the artefact that the inventory does not name.
    let foreign_case = parent.root("publication-foreign-entry");
    clone_store(&pristine, &foreign_case);
    fs::write(foreign_case.join("media").join("stray.bin"), b"unexpected")
        .expect("write the foreign entry");
    let refusal = load_refusal(&foreign_case, None);
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::ForeignRecord,
        "foreign-record",
        "stray.bin",
    );

    // 7. A record the inventory names is absent.
    let missing_case = parent.root("publication-missing-payload");
    clone_store(&pristine, &missing_case);
    fs::remove_file(missing_case.join("media").join(&payload)).expect("remove the named payload");
    let refusal = load_refusal(&missing_case, None);
    assert_refusal(
        &refusal,
        PublicationArtefactRefusalKindV1::MissingRecord,
        "missing-record",
        &payload,
    );

    // No silent repair: the pristine store is still exactly the authored artefact.
    assert_eq!(
        assert_store_is_exactly_what_was_authored(&pristine, &artefact),
        digest
    );

    emit_evidence(&format!(
        "m1_02 ac7 host={} duplicate=duplicate-record inventory=corrupt-record/inventory-sha256 expectation=corrupt-record/expected-inventory-digest bytes=corrupt-record/{payload} length=corrupt-record/page-0.html foreign=foreign-record/stray.bin missing=missing-record/{payload}",
        host_facts()
    ));
}

/// AC1 and AC8 — the framing constants, the integrity-only boundary and the honest host record.
///
/// The profile and the grants flag are checked against independent literals rather than re-exported
/// values, the store layout this file relied on is checked against its own literal, and every refusal
/// token this target asserted is checked against its documented stable spelling. Holding or reloading
/// a store is an integrity result and nothing more. No atomic whole-tree snapshot is claimed anywhere:
/// the loader's final name pass is a bounded second look, and NF-05 stays an open GAP.
#[test]
fn m1_02_ac1_ac8_framing_constants_and_honest_capability_limits() {
    use solo_adapters::publication_artefact::{
        PUBLICATION_ARTEFACT_GRANTS_SERVING_AUTHORITY, PUBLICATION_ARTEFACT_PROFILE_V1,
    };

    assert_eq!(PUBLICATION_ARTEFACT_PROFILE_V1, EXPECTED_PROFILE_V1);
    assert_eq!(EXPECTED_PROFILE_V1, "solo.publication-artefact.v4");
    let grants_serving_authority: bool = PUBLICATION_ARTEFACT_GRANTS_SERVING_AUTHORITY;
    assert!(
        !grants_serving_authority,
        "the framing grants no serving authority"
    );
    assert_eq!(MEDIA_DIRECTORY_V1, "media");
    assert_eq!(EXPECTED_DIGEST_FIELD_V1, "inventory-sha256");
    for (kind, token) in [
        (
            PublicationArtefactRefusalKindV1::DuplicateRecord,
            "duplicate-record",
        ),
        (
            PublicationArtefactRefusalKindV1::CorruptRecord,
            "corrupt-record",
        ),
        (
            PublicationArtefactRefusalKindV1::ForeignRecord,
            "foreign-record",
        ),
        (
            PublicationArtefactRefusalKindV1::MissingRecord,
            "missing-record",
        ),
        (
            PublicationArtefactRefusalKindV1::UnsupportedProfile,
            "unsupported-profile",
        ),
        (PublicationArtefactRefusalKindV1::Incomplete, "incomplete"),
        (
            PublicationArtefactRefusalKindV1::MalformedInventory,
            "malformed-inventory",
        ),
        (PublicationArtefactRefusalKindV1::Io, "io"),
    ] {
        assert_eq!(kind.token(), token, "the stable token of {kind:?}");
    }

    let entity = Scratch::new("ac8");
    entity.write("pages/home.en-001.md", DEFAULT_MARKDOWN);
    entity.write("assets/favicon.png", &png());
    let platform = PlatformFixture::new("ac8");
    let artefact = build_artefact(&entity, &platform, DEFAULT_LABEL, DEFAULT_ORIGIN);
    assert!(
        !artefact.grants_serving_authority(),
        "the assembled artefact grants no serving authority"
    );
    let parent = StoreParent::new("ac8");
    let root = parent.root("publication-integrity-only");
    artefact
        .store(&root)
        .expect("the integrity-only store is written");
    let digest = assert_store_is_exactly_what_was_authored(&root, &artefact);
    let reloaded = PublicationArtefactV1::load_expected(&root, &digest)
        .expect("the store reloads as an integrity result");
    assert!(
        !reloaded.grants_serving_authority(),
        "a reload grants no serving authority either"
    );

    emit_evidence(&format!(
        "m1_02 ac1_ac8 host={} profile={EXPECTED_PROFILE_V1} grants_serving_authority=false reload_is_integrity_only=true nf05=open-GAP atomic_whole_tree_snapshot=not-claimed",
        host_facts()
    ));
}
