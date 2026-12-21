//! M1-02 **corrective attempt 2** — payload-bearing twin-root independence (S14).
//!
//! The reviewed M1-02 target establishes the twin-root identity dimensions of candidate, manifest,
//! inventory and Page bytes, but its fixtures declare no graphic, so AC5's payload-bytes clause is
//! unmet as submitted. This target closes exactly that gap and nothing else.
//!
//! Two explicit caller-selected roots, `publication-payload-a` and `publication-payload-b`, are
//! created beneath one isolated, private, task-owned parent. Each root holds its own artefact, built
//! through the accepted production seam — the real `solo-cli` worker executable as the confined
//! inspector, the installed approved Platform library, and the public `unify_candidate_v1` then
//! `from_candidate` route. Each artefact carries exactly one graphic payload: one approved 24x24
//! SVG icon, drawn from two different approved catalogue identifiers.
//!
//! **The expectation route is binding (C2-1).** The expected payload bytes are *derived*, not
//! observed: the repository-pinned approved fixture source bytes are first verified against their
//! pinned SHA-256, then canonicalised through the approved deterministic upstream function
//! `solo_adapters::sanitize_svg_v1`, and `SvgSanitizedV1::canonical()` is taken as the expected
//! payload byte sequence. The expected length is the length of exactly those bytes, and the expected
//! digest is computed by this file's own in-file FIPS 180-4 implementation. No production derivation
//! path supplies, adjusts or corroborates a single expected value here:
//! `SvgSanitizedV1::canonical_digest()`, `ArtefactMediaV1::output_sha256()`,
//! `publication_artefact_sha256_v1`, `inventory()`, `inventory_sha256()` and `html_sha256()` are not
//! called anywhere in this file, and no observed artefact output is captured as a golden.
//!
//! This target does **not** establish independent correctness of the sanitiser itself: the
//! sanitiser is admissible here only as the independently sourced payload-byte derivation route
//! the corrective authorisation names.
//!
//! **The mismatch stop condition is binding (C2-2).** The bytes actually retained under `media/`
//! are read back from disk and compared byte-for-byte against the independently derived canonical
//! bytes. A mismatch fails this case loudly; it is not resolved by adjusting the expectation to the
//! observation, by weakening the payload assertions, by substituting a mock inspector or by
//! bypassing confinement.
//!
//! Host limits are stated rather than implied. Nothing here claims an atomic snapshot, and NF-05
//! remains an open GAP carried by the closed M1-09 evidence. Every case uses uniquely named
//! task-owned scratch trees that are removed on drop, and each case prints stable evidence lines
//! beginning `m1_02_payload ` to the raw process stdout, so the outcome and the measured facts
//! become durable evidence in the raw job log on each host.

use std::fs;
use std::path::{Path, PathBuf};

use solo_adapters::publication_artefact::{
    MEDIA_DIRECTORY_V1, PublicationArtefactRefusalKindV1, PublicationArtefactRefusalV1,
    PublicationArtefactV1, from_candidate,
};

/// The artefact profile this build must still write and read, spelled as an independent literal.
const EXPECTED_PROFILE_V1: &str = "solo.publication-artefact.v4";

/// The inventory field that names the digest of the inventory's own bytes, spelled independently.
const EXPECTED_DIGEST_FIELD_V1: &str = "inventory-sha256";

/// The approved catalogue digest the installed Platform library must carry.
const APPROVED_CATALOGUE_SHA256: &str =
    "ad8ea718b50641206cc4f4fe13e866ad266366a7aa11ef799c83ae8187858fc7";

/// The one approved Platform library version this candidate pins.
const PLATFORM_VERSION: &str = "1.0.0";

/// The canonical MIME of an approved SVG vector payload, spelled independently.
const EXPECTED_SVG_MIME_V1: &str = "image/svg+xml";

/// Fixture A: the approved catalogue identifier and its pinned source digest.
const FIXTURE_A_ID: &str = "icons/icon-about.svg";
const FIXTURE_A_SOURCE_SHA256: &str =
    "bf4377dff0aaaddf1676a4bb7292f90f1102f19daaca7021331ba6a191317c1c";

/// Fixture B: the approved catalogue identifier and its pinned source digest.
const FIXTURE_B_ID: &str = "icons/icon-home.svg";
const FIXTURE_B_SOURCE_SHA256: &str =
    "cb742a3b1aa0007ec0c3f26f898e5833c6e67476e136b8eae3c52e2f2c751b5c";

/// The canonical origin both fixtures are bound to; the Site base is the origin root.
const EXPECTED_ORIGIN: &str = "https://example.org";

/// The canonical URL the single representation answers.
const EXPECTED_CANONICAL_URL: &str = "https://example.org/en-001/home";

/// The complete canonical owner text of that representation, spelled independently.
const EXPECTED_OWNER: &str =
    "level=4;entity=acme;facet=main;site=corporate;page=home;locale=en-001";

/// The visibility token the authored `public` exposure must produce.
const EXPECTED_VISIBILITY: &str = "public";

/// The reserved site-relative prefix every approved payload path is derived under.
const EXPECTED_MEDIA_PREFIX: &str = "/_solo/media/sha256/";

/// The two explicit caller-selected store roots. The labels are caller-side conventions only; the
/// module under verification knows neither name and holds no default, discovery or fallback rule.
const ROOT_A: &str = "publication-payload-a";
const ROOT_B: &str = "publication-payload-b";

/// The authored Markdown body of both fixtures.
const BODY: &[u8] = b"# Home\n\nA body.\n";

/// An independent SHA-256 implementation (FIPS 180-4), written for this target.
///
/// The workspace has no external hashing dependency and the module under verification owns its own
/// digest, so an expectation computed with that digest would not be independent. This is a second,
/// separate implementation; the vector case below holds it to the published NIST vectors before it
/// is used as an expectation source.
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

/// The directory a scratch tree is created in.
///
/// On Linux the confined readers take a reflink clone of every fixture, so the fixtures must sit on
/// the verified fixture filesystem the workflow exports; a missing value is a loud failure, never a
/// quiet skip, exactly as the accepted suites behave. Other hosts keep the runner temp directory.
fn scratch_parent() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        match std::env::var_os("SOLO_TEST_SOURCE_FS_ROOT") {
            Some(root) if !root.is_empty() => PathBuf::from(root),
            _ => panic!(
                "SOLO_TEST_SOURCE_FS_ROOT must name the reflink fixture filesystem; refusing to run the payload evidence on an unverified filesystem"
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
        let base = scratch_parent().join(format!(
            "solo-m1-02-payload-entity-{}-{label}",
            std::process::id()
        ));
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
        solo_adapters::ContentRootCapability::adopt_bootstrap_path(
            &self.base,
            solo_adapters::RootProvenanceV1::OperatorDesignatedContentRoot,
        )
        .expect("the scratch Entity root is adoptable")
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
            "solo-m1-02-payload-platform-{}-{label}",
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
        // The approved digest is checked with this file's own implementation, not a product helper.
        assert_eq!(
            independent_sha256::to_hex(&bytes),
            APPROVED_CATALOGUE_SHA256,
            "the copied catalogue is the approved one"
        );
        let model = solo_adapters::parse_platform_asset_catalogue_v1(&bytes, PLATFORM_VERSION)
            .expect("the strict parser accepts the installed catalogue");
        Self { model, bytes }
    }
}

/// An isolated, private, task-owned parent for the two explicitly supplied store roots.
///
/// The parent is private, so a store beneath it is judged on its own name rather than on an
/// untrusted parent. Nothing is created inside it here: the store's exclusive create is what makes
/// each root, so an occupied name would be refused rather than reused.
struct StoreParent {
    base: PathBuf,
}

impl StoreParent {
    fn new(label: &str) -> Self {
        let base = scratch_parent().join(format!(
            "solo-m1-02-payload-parent-{}-{label}",
            std::process::id()
        ));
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
/// job log. A direct write to the stdout handle is not captured: the measured outcomes become
/// durable evidence in the raw job log on each host.
fn emit_evidence(line: &str) {
    use std::io::Write as _;
    let mut out = std::io::stdout();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

/// The fixture manifest: one Entity, one Facet, one Site, one Page, one representation, one graphic.
///
/// The graphic is a `graphic.logo` declaration over an **approved catalogue identifier**, inherited
/// by the representation. The identifier is the only value the two root configurations differ in,
/// so the two artefacts differ exactly where the payload dimension requires and nowhere else.
fn manifest_text(icon: &str) -> String {
    let mut text = String::new();
    text.push_str("{\n");
    text.push_str("  \"schemaVersion\": \"2.0.0\",\n");
    text.push_str("  \"propertyRegistryVersion\": \"1.0.0\",\n");
    text.push_str("  \"platformAssetLibraryVersion\": \"");
    text.push_str(PLATFORM_VERSION);
    text.push_str("\",\n");
    text.push_str("  \"siteBindings\": [ { \"facetId\": \"main\", \"siteId\": \"corporate\",\n");
    text.push_str("    \"canonical\": \"");
    text.push_str(EXPECTED_ORIGIN);
    text.push_str("\", \"landing\": \"home\" } ],\n");
    text.push_str("  \"entity\": { \"id\": \"acme\", \"label\": \"Acme\",\n");
    text.push_str("    \"properties\": {\n");
    text.push_str(
        "      \"graphic.logo\": { \"inheritance\": \"inherit\", \"currentContext\": [\n",
    );
    text.push_str("        { \"source\": { \"namespace\": \"platform\", \"reference\": \"");
    text.push_str(icon);
    text.push_str("\" }, \"exposure\": \"");
    text.push_str(EXPECTED_VISIBILITY);
    text.push_str("\" } ] }\n");
    text.push_str("    },\n");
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
/// The confined inspector is the real `solo-cli` executable cargo builds for this package's own
/// integration targets, so the one declared graphic is inspected by the approved confined worker and
/// its retained output is the approved canonical payload. Nothing here substitutes a placeholder
/// path, a mock inspector or a synthetic payload.
fn build_artefact(
    entity: &Scratch,
    platform: &PlatformFixture,
    icon: &str,
) -> PublicationArtefactV1 {
    let text = manifest_text(icon);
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
        Path::new(env!("CARGO_BIN_EXE_solo-cli")),
    )
    .unwrap_or_else(|refusal| panic!("the fixture candidate must unify: {refusal}"));
    from_candidate(&candidate, &snapshot)
        .unwrap_or_else(|refusal| panic!("the fixture artefact must assemble: {refusal}"))
}

/// The independently derived payload expectation for one approved fixture.
///
/// Every field is derived here: `canonical` from the pinned source bytes through the approved
/// upstream sanitiser, `length` from those derived bytes, `digest` from this file's own SHA-256 and
/// `content_key` from that digest and the approved SVG extension. No field is read from, adjusted
/// to or corroborated by any artefact, inspector or production digest helper.
struct ExpectedPayload {
    canonical: Vec<u8>,
    digest: String,
    content_key: String,
    length: u64,
}

/// Derives the expected payload for the approved fixture whose mirror lives in this package.
///
/// The sequence is the binding one: verify the pinned source bytes against the pinned source digest
/// with this file's own SHA-256, canonicalise them through `sanitize_svg_v1`, take the length
/// directly from the derived bytes, and digest those bytes with this file's own SHA-256.
fn expected_payload(fixture_leaf: &str, pinned_source_sha256: &str) -> ExpectedPayload {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("foundation-donor-icons")
        .join("icons")
        .join(fixture_leaf);
    let source = fs::read(&path).unwrap_or_else(|error| {
        panic!(
            "the approved fixture mirror {} must be readable: {error}",
            path.display()
        )
    });
    assert_eq!(
        independent_sha256::to_hex(&source),
        pinned_source_sha256,
        "the approved fixture source bytes hash to the pinned source digest"
    );
    let sanitized = solo_adapters::sanitize_svg_v1(&source).unwrap_or_else(|refusal| {
        panic!(
            "the approved fixture must canonicalise through the approved sanitiser: {}",
            refusal.token()
        )
    });
    let canonical = sanitized.canonical().to_vec();
    assert!(
        !canonical.is_empty(),
        "the approved payload is genuinely present"
    );
    let length = u64::try_from(canonical.len()).expect("the payload length fits in u64");
    let digest = independent_sha256::to_hex(&canonical);
    let content_key = format!("sha256/{digest}.svg");
    ExpectedPayload {
        canonical,
        digest,
        content_key,
        length,
    }
}

/// The exact emitted path of one expected payload under the fixture's origin-root Site.
fn expected_emitted_path(payload: &ExpectedPayload) -> String {
    format!(
        "{EXPECTED_ORIGIN}{EXPECTED_MEDIA_PREFIX}{}.svg",
        payload.digest
    )
}

/// The exact `record` row one expected payload must produce on Page 0.
fn expected_record_row(payload: &ExpectedPayload) -> String {
    format!(
        "record\t0\t{}\t{}\t{}\t{}\t{}",
        payload.content_key,
        expected_emitted_path(payload),
        EXPECTED_SVG_MIME_V1,
        payload.length,
        payload.digest
    )
}

/// The exact `media` row one expected payload must produce.
fn expected_media_row(payload: &ExpectedPayload) -> String {
    format!(
        "media\t{}\t{}\t{}\t{}",
        payload.content_key, EXPECTED_SVG_MIME_V1, payload.length, payload.digest
    )
}

/// The exact stored media file name one expected payload must occupy at position 0.
fn expected_media_file(payload: &ExpectedPayload) -> String {
    let key_digest = independent_sha256::to_hex(payload.content_key.as_bytes());
    format!("media-0-{}.bin", &key_digest[..16])
}

/// The complete expected inventory text this file authors, with the independent digest of its body.
///
/// Every fixed fact is an independent literal, every payload value comes from
/// [`ExpectedPayload`], and the Page document's digest is this file's own SHA-256 over the exact
/// Page bytes the artefact carries. `inventory()`, `inventory_sha256()` and `html_sha256()` are
/// deliberately not used: the expectation must not be derived by the path it is checking.
fn independent_inventory(
    artefact: &PublicationArtefactV1,
    payload: &ExpectedPayload,
) -> (String, String) {
    assert_eq!(
        artefact.pages().len(),
        1,
        "the fixture is one representation"
    );
    let page = &artefact.pages()[0];
    assert_eq!(
        page.owner(),
        EXPECTED_OWNER,
        "the qualified owner the manifest names"
    );
    assert_eq!(page.canonical_url(), EXPECTED_CANONICAL_URL);
    assert_eq!(page.origin(), Some(EXPECTED_ORIGIN));
    assert_eq!(
        page.site_base(),
        Some(""),
        "an origin-root Site has the empty base prefix"
    );
    assert_eq!(
        page.visibility().map(|value| value.token()),
        Some(EXPECTED_VISIBILITY),
        "the authored public exposure decides the represented visibility"
    );
    assert_eq!(
        page.records().len(),
        1,
        "exactly one expected graphic payload per artefact"
    );
    assert_eq!(
        artefact.media().len(),
        1,
        "exactly one retained payload per artefact"
    );
    assert_eq!(artefact.required_owners().len(), 1);
    assert_eq!(artefact.required_owners()[0], EXPECTED_OWNER);

    let html_digest = independent_sha256::to_hex(page.html());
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
    text.push_str(PLATFORM_VERSION);
    text.push('\t');
    text.push_str(APPROVED_CATALOGUE_SHA256);
    text.push('\n');
    text.push_str("required\t");
    text.push_str(EXPECTED_OWNER);
    text.push('\n');
    text.push_str("page\t0\t");
    text.push_str(EXPECTED_OWNER);
    text.push('\t');
    text.push_str(EXPECTED_CANONICAL_URL);
    text.push('\t');
    text.push_str(EXPECTED_ORIGIN);
    text.push_str("\t\t");
    text.push_str(EXPECTED_VISIBILITY);
    text.push('\t');
    text.push_str(&html_digest);
    text.push('\t');
    text.push_str(&page.html().len().to_string());
    text.push('\n');
    text.push_str(&expected_record_row(payload));
    text.push('\n');
    text.push_str(&expected_media_row(payload));
    text.push('\n');
    let digest = independent_sha256::to_hex(text.as_bytes());
    text.push_str(EXPECTED_DIGEST_FIELD_V1);
    text.push('\t');
    text.push_str(&digest);
    text.push('\n');
    (text, digest)
}

/// The payloads actually stored under one root's `media/` directory: file names with their bytes.
fn stored_media(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    for entry in
        fs::read_dir(root.join(MEDIA_DIRECTORY_V1)).expect("list the stored media directory")
    {
        let entry = entry.expect("one media entry");
        entries.push((
            entry.file_name().to_string_lossy().into_owned(),
            fs::read(entry.path()).expect("read one stored payload"),
        ));
    }
    entries.sort();
    entries
}

/// Asserts one root holds exactly the inventory, Page document and payload this file authored,
/// compares the stored payload against the independently derived canonical bytes (C2-2), and
/// returns the independently computed inventory digest a caller may hold as its expected identity.
fn assert_root_holds_exactly(
    root: &Path,
    artefact: &PublicationArtefactV1,
    payload: &ExpectedPayload,
) -> String {
    let (text, digest) = independent_inventory(artefact, payload);
    let stored = fs::read(root.join("inventory.txt")).expect("read the stored inventory");
    assert_eq!(
        stored.as_slice(),
        text.as_bytes(),
        "the stored inventory is exactly the independently authored text"
    );
    // The trailer names the digest of the body that precedes it, so the digest this file authored must
    // be the digest of exactly the stored body — not of the whole text.
    let trailer = EXPECTED_DIGEST_FIELD_V1.len() + 1 + 64 + 1;
    let body_end = stored.len() - trailer;
    assert_eq!(
        independent_sha256::to_hex(&stored[..body_end]),
        digest,
        "the authored digest names the stored inventory body"
    );
    assert_eq!(
        &stored[body_end..],
        format!("{EXPECTED_DIGEST_FIELD_V1}\t{digest}\n").as_bytes(),
        "the stored trailer is the canonical trailer of the authored body"
    );
    let page_bytes = fs::read(root.join("page-0.html")).expect("read the stored Page document");
    assert_eq!(
        page_bytes.as_slice(),
        artefact.pages()[0].html(),
        "stored Page 0 is the artefact's own Page bytes"
    );

    // C2-2: the retained payload must be exactly the independently derived canonical bytes.
    let media = stored_media(root);
    assert_eq!(media.len(), 1, "exactly one stored payload per root");
    assert_eq!(
        media[0].1, payload.canonical,
        "C2-2: the payload retained through the confined inspector must be exactly the canonical bytes derived from the pinned fixture source"
    );
    assert_eq!(
        media[0].0,
        expected_media_file(payload),
        "the stored payload name is derived from the expected content identity"
    );
    assert_eq!(
        media[0].1.len() as u64,
        payload.length,
        "the stored payload length is the derived canonical length"
    );

    // The root holds exactly the artefact's own entries and nothing else: no sibling entry, no
    // overwrite and no silent repair. `directory_entries` walks one level into `media/`.
    assert_eq!(
        directory_entries(root),
        vec![
            ("inventory.txt".to_owned(), text.into_bytes()),
            (
                format!("{MEDIA_DIRECTORY_V1}/{}", expected_media_file(payload)),
                payload.canonical.clone()
            ),
            (
                "page-0.html".to_owned(),
                artefact.pages()[0].html().to_vec()
            ),
        ],
        "the root holds exactly the inventory, the Page document and one payload"
    );
    digest
}

/// The refusal one reload of `root` makes against a caller-held expectation.
fn load_refusal(root: &Path, expected: &str) -> PublicationArtefactRefusalV1 {
    match PublicationArtefactV1::load_expected(root, expected) {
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

/// The in-file SHA-256 implementation is an expectation source, so it is held to the published
/// NIST vectors first: the empty message, `abc`, and a multi-block message.
#[test]
fn m1_02_payload_independent_sha256_matches_the_published_vectors() {
    assert_eq!(
        independent_sha256::to_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        "the empty message"
    );
    assert_eq!(
        independent_sha256::to_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        "the one-block message"
    );
    assert_eq!(
        independent_sha256::to_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        "the two-block message"
    );
    emit_evidence(&format!(
        "m1_02_payload sha256_vectors host={} empty=ok abc=ok twoblock=ok",
        host_facts()
    ));
}

/// AC5-P — two payload-bearing roots, independently authored expectations, no cross-root leakage.
///
/// The two artefact fixtures differ in exactly one authored value — the approved catalogue
/// identifier of the one declared `graphic.logo` — so the stored payload bytes, the candidate, the
/// manifest, the Page bytes and the inventory are all distinct for the reason AC5 names, and not
/// because two unrelated fixtures were compared.
#[test]
fn m1_02_ac5p_payload_bearing_twin_roots_are_independent() {
    // Steps 1 to 4, and AC5-P items 7 and 3: derive both expected payloads before any artefact
    // exists. The pinned source digest is re-verified with this file's own SHA-256, the canonical
    // bytes come from the approved upstream sanitiser, the length comes from those bytes and the
    // digest from this file's own implementation.
    let payload_a = expected_payload("icon-about.svg", FIXTURE_A_SOURCE_SHA256);
    let payload_b = expected_payload("icon-home.svg", FIXTURE_B_SOURCE_SHA256);
    assert_ne!(
        payload_a.canonical, payload_b.canonical,
        "the two approved sources canonicalise to different payload bytes"
    );
    assert_ne!(
        payload_a.digest, payload_b.digest,
        "distinct payload digests"
    );
    assert_ne!(
        payload_a.content_key, payload_b.content_key,
        "distinct derived content identities"
    );
    emit_evidence(&format!(
        "m1_02_payload expected a_source_sha256={} a_payload_sha256={} a_payload_len={} a_content_key={} b_source_sha256={} b_payload_sha256={} b_payload_len={} b_content_key={} host={}",
        FIXTURE_A_SOURCE_SHA256,
        payload_a.digest,
        payload_a.length,
        payload_a.content_key,
        FIXTURE_B_SOURCE_SHA256,
        payload_b.digest,
        payload_b.length,
        payload_b.content_key,
        host_facts()
    ));

    // Step 7: construct both artefacts through the approved confined inspector and the existing
    // public production interfaces. No placeholder executable and no synthetic payload is used.
    let entity_a = Scratch::new("a");
    entity_a.write("pages/home.en-001.md", BODY);
    let entity_b = Scratch::new("b");
    entity_b.write("pages/home.en-001.md", BODY);
    let platform = PlatformFixture::new("payload");
    let artefact_a = build_artefact(&entity_a, &platform, FIXTURE_A_ID);
    let artefact_b = build_artefact(&entity_b, &platform, FIXTURE_B_ID);

    // AC5-P items 4 and 5: distinct candidate, manifest and Page identities.
    assert_ne!(
        artefact_a.manifest_sha256(),
        artefact_b.manifest_sha256(),
        "the two caller configurations were built from different manifests"
    );
    assert_ne!(
        artefact_a.candidate_digest(),
        artefact_b.candidate_digest(),
        "the two caller configurations are different candidates"
    );
    assert_ne!(
        artefact_a.pages()[0].html(),
        artefact_b.pages()[0].html(),
        "the two Page documents carry distinct bytes because their payload paths differ"
    );

    // Step 8, and AC5-P items 1, 2, 3, 6, 7 and 8: store each artefact at its own explicit root and
    // hold the stored inventory, the stored Page document, the stored payload bytes and the stored
    // media listing against the independently authored expectation. `assert_root_holds_exactly`
    // performs the C2-2 byte-for-byte comparison of the retained payload against the derived
    // canonical bytes.
    let parent = StoreParent::new("payload");
    let root_a = parent.root(ROOT_A);
    let root_b = parent.root(ROOT_B);
    assert_ne!(
        root_a, root_b,
        "two distinct explicit caller-selected roots"
    );
    assert!(
        !root_a.exists(),
        "the caller-selected root is absent before the store"
    );
    assert!(
        !root_b.exists(),
        "the caller-selected root is absent before the store"
    );
    artefact_a
        .store(&root_a)
        .expect("the first explicit root accepts its artefact");
    artefact_b
        .store(&root_b)
        .expect("the second explicit root accepts its artefact");

    let digest_a = assert_root_holds_exactly(&root_a, &artefact_a, &payload_a);
    let digest_b = assert_root_holds_exactly(&root_b, &artefact_b, &payload_b);
    assert_ne!(
        digest_a, digest_b,
        "the two caller roots hold distinct inventory identities"
    );

    // AC5-P item 8: the artefact's own ordered record and payload table name exactly the expected
    // row values. The digest of each record is fixed by the byte-for-byte equality of the whole
    // stored inventory above, which carries the independently authored record row.
    let record_a = &artefact_a.pages()[0].records()[0];
    assert_eq!(record_a.content_key(), payload_a.content_key);
    assert_eq!(record_a.emitted_path(), expected_emitted_path(&payload_a));
    assert_eq!(record_a.mime(), EXPECTED_SVG_MIME_V1);
    assert_eq!(record_a.output_bytes(), payload_a.length);
    assert_eq!(artefact_a.media()[0].content_key(), payload_a.content_key);
    assert_eq!(artefact_a.media()[0].mime(), EXPECTED_SVG_MIME_V1);
    assert_eq!(artefact_a.media()[0].output_bytes(), payload_a.length);
    assert_eq!(
        artefact_a.media()[0].bytes(),
        payload_a.canonical.as_slice(),
        "the assembled payload is the derived canonical payload"
    );

    // AC5-P item 9: each root reloads against its own independently authored expectation, and the
    // reloaded identity, Page bytes and payload are compared field by field.
    let reloaded_a = PublicationArtefactV1::load_expected(&root_a, &digest_a)
        .unwrap_or_else(|refusal| panic!("the first root must reload: {refusal}"));
    let reloaded_b = PublicationArtefactV1::load_expected(&root_b, &digest_b)
        .unwrap_or_else(|refusal| panic!("the second root must reload: {refusal}"));
    assert_eq!(reloaded_a.candidate_digest(), artefact_a.candidate_digest());
    assert_eq!(reloaded_a.manifest_sha256(), artefact_a.manifest_sha256());
    assert_eq!(reloaded_a.pages()[0].html(), artefact_a.pages()[0].html());
    assert_eq!(reloaded_b.candidate_digest(), artefact_b.candidate_digest());
    assert_eq!(reloaded_b.manifest_sha256(), artefact_b.manifest_sha256());
    assert_eq!(reloaded_b.pages()[0].html(), artefact_b.pages()[0].html());
    assert_eq!(reloaded_a.media().len(), 1);
    assert_eq!(reloaded_b.media().len(), 1);
    assert_eq!(reloaded_a.media()[0].content_key(), payload_a.content_key);
    assert_eq!(reloaded_a.media()[0].mime(), EXPECTED_SVG_MIME_V1);
    assert_eq!(reloaded_a.media()[0].output_bytes(), payload_a.length);
    assert_eq!(
        reloaded_a.media()[0].bytes(),
        payload_a.canonical.as_slice(),
        "the reloaded payload is the derived canonical payload"
    );
    assert_eq!(reloaded_b.media()[0].content_key(), payload_b.content_key);
    assert_eq!(
        reloaded_b.media()[0].bytes(),
        payload_b.canonical.as_slice(),
        "the reloaded payload is the derived canonical payload"
    );

    // AC5-P items 10 and 11: a cross-root expectation is refused in both directions as the wrong
    // expectation, and a refused load writes nothing, leaks nothing, substitutes nothing and repairs
    // nothing. Each root still holds exactly its own entries and its own payload afterwards.
    let before_a = directory_entries(&root_a);
    let before_b = directory_entries(&root_b);
    assert_refusal(
        &load_refusal(&root_b, &digest_a),
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "expected-inventory-digest",
    );
    assert_refusal(
        &load_refusal(&root_a, &digest_b),
        PublicationArtefactRefusalKindV1::CorruptRecord,
        "corrupt-record",
        "expected-inventory-digest",
    );
    assert_eq!(
        directory_entries(&root_a),
        before_a,
        "a refused cross-root load leaves the first root untouched"
    );
    assert_eq!(
        directory_entries(&root_b),
        before_b,
        "a refused cross-root load leaves the second root untouched"
    );
    assert_ne!(
        stored_media(&root_a),
        stored_media(&root_b),
        "each root holds only its own payload bytes"
    );

    // AC5-P item 12: one evidence line per host carries both payload digests and lengths, both
    // inventory digests, the distinctness results and both cross-root refusal tokens.
    emit_evidence(&format!(
        "m1_02_payload ac5p host={} root_a={} root_b={} payload_a_sha256={} payload_a_len={} payload_b_sha256={} payload_b_len={} inventory_a={} inventory_b={} payload_distinct=true candidate_distinct=true manifest_distinct=true page_distinct=true inventory_distinct=true rows_exact=true media_exact=true reload_own=accepted cross_a_to_b=corrupt-record/expected-inventory-digest cross_b_to_a=corrupt-record/expected-inventory-digest leakage=none",
        host_facts(),
        ROOT_A,
        ROOT_B,
        payload_a.digest,
        payload_a.length,
        payload_b.digest,
        payload_b.length,
        digest_a,
        digest_b
    ));
}
