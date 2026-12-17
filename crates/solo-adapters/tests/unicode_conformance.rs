//! `SOLO-WO-118 R25` — pinned Unicode 18 conformance evidence for the nonpublishing route ledger.
//!
//! Every expected value here comes from the **official Unicode 18.0.0 data**, vendored unmodified under
//! `tests/data/unicode18` with its upstream URLs, byte counts and SHA-256 digests. No expectation is
//! produced by calling the production helper twice: the corpus asserts that the production derivation —
//! NFC, full default case folding, root lowercase mapping and the route-character property predicate —
//! **agrees with** the independent upstream table, and reports the counts it actually exercised.
//!
//! The suite is offline and hermetic: it reads five local files, verifies their digests, and either
//! agrees row by row or fails. It proves nothing about request matching, rendering, publication,
//! activation or deployment, and it grants no authority.

use std::fs;
use std::path::{Path, PathBuf};

use solo_adapters::{
    CONFUSABLE_MAPPING_COUNT_V1, UNICODE_DATA_VERSION_V1, confusable_mapping_v1,
    internal_skeleton_v1, pinned_allowed_route_scalar_v1, pinned_decomposed_spelling_v1,
    pinned_exact_spelling_v1, pinned_fold_key_v1, pinned_fold_v1, pinned_is_default_ignorable_v1,
    pinned_lowercase_v1,
};
use solo_application::sha256_media_worker_bytes_v1;

/// The upstream release these files come from, as a stable token.
const PINNED_UNICODE_VERSION: &str = "18.0.0";

/// One vendored file and the digest it must hash to.
struct CorpusFile {
    name: &'static str,
    sha256: &'static str,
}

/// The six vendored files, each pinned by SHA-256.
const CORPUS: [CorpusFile; 6] = [
    CorpusFile {
        name: "NormalizationTest.txt",
        sha256: "25a50d816764b04abfb4a646d3eb2b2a803284c3873d9a06757b94fe4513dde3",
    },
    CorpusFile {
        name: "CaseFolding.txt",
        sha256: "a004797658a457bec4dc11683e39f69249ea3b595b752dbea6721c4c9f587b0d",
    },
    CorpusFile {
        name: "SpecialCasing.txt",
        sha256: "8538dea57c184f1ef3783885ea79677b10f6efa06423717157e63712f14d1ad2",
    },
    CorpusFile {
        name: "UnicodeData.txt",
        sha256: "0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950",
    },
    CorpusFile {
        name: "ReadMe.txt",
        sha256: "b0ea442f29dee90584aacd3665a6e1ce87ffc917a4d31f34e1916d2d6f7f9205",
    },
    CorpusFile {
        name: "DerivedCoreProperties.txt",
        sha256: "09c928886a178fcafd93c29e4bd59073a058e5a100b716d425cb563ab50f68c9",
    },
];

/// The absolute path of one vendored corpus file.
fn corpus_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/unicode18")
        .join(name)
}

/// Reads one vendored file, proving its digest before a single row is trusted.
fn corpus_text(name: &str) -> String {
    let path = corpus_path(name);
    let bytes =
        fs::read(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    let expected = CORPUS
        .iter()
        .find(|file| file.name == name)
        .map(|file| file.sha256)
        .unwrap_or_else(|| panic!("{name} is not a pinned corpus file"));
    let actual = sha256_media_worker_bytes_v1(&bytes).to_hex();
    assert_eq!(
        actual, expected,
        "{name} does not hash to its pinned Unicode {PINNED_UNICODE_VERSION} digest"
    );
    String::from_utf8(bytes).unwrap_or_else(|error| panic!("{name} is not UTF-8: {error}"))
}

/// Parses one `;`-separated field of space-separated hexadecimal code points.
fn parse_code_points(field: &str) -> String {
    let mut text = String::new();
    for part in field.split_whitespace() {
        let value = u32::from_str_radix(part, 16)
            .unwrap_or_else(|_| panic!("`{part}` is not a Unicode scalar value"));
        text.push(char::from_u32(value).unwrap_or_else(|| panic!("U+{value:04X} is not a scalar")));
    }
    text
}

/// The data rows of one UCD file: comments, blanks and `@` directives removed.
fn data_rows(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with('@'))
}

/// The fields of one data row, with any trailing comment removed.
fn fields(line: &str) -> Vec<&str> {
    let body = line.split('#').next().unwrap_or(line);
    body.split(';').map(str::trim).collect()
}

#[test]
fn n137_01_pinned_corpus_is_unicode18_and_intact() {
    // The digest pin is the substitution defence; the header is the version claim. `UnicodeData.txt`
    // carries no version header at all, which is why the release `ReadMe.txt` is vendored beside it.
    for header in [
        "NormalizationTest.txt",
        "CaseFolding.txt",
        "SpecialCasing.txt",
    ] {
        let text = corpus_text(header);
        let first = text.lines().next().unwrap_or_default();
        assert!(
            first.contains("18.0.0"),
            "{header} does not declare Unicode 18.0.0: {first}"
        );
    }
    let readme = corpus_text("ReadMe.txt");
    assert!(
        readme.contains("version 18.0.0"),
        "the release ReadMe does not declare Unicode 18.0.0"
    );
    // `UnicodeData.txt` is read after the ReadMe has established its release.
    let unicode_data = corpus_text("UnicodeData.txt");
    assert!(!unicode_data.is_empty());

    // The production crate must report the same Unicode version the corpus declares, so the two can
    // never drift apart silently.
    assert_eq!(UNICODE_DATA_VERSION_V1, "18");
    assert_eq!(PINNED_UNICODE_VERSION, "18.0.0");
    println!("n137_corpus_files=5 n137_unicode_version=18.0.0 n137_digests_pinned=true");
    println!("n137_evidence case=01");
}

#[test]
fn n137_02_nfc_conformance_every_row() {
    let text = corpus_text("NormalizationTest.txt");
    let mut rows = 0_usize;
    let mut checks = 0_usize;
    for line in data_rows(&text) {
        let parts = fields(line);
        if parts.len() < 5 {
            continue;
        }
        let c1 = parse_code_points(parts[0]);
        let c2 = parse_code_points(parts[1]);
        let c3 = parse_code_points(parts[2]);
        let c4 = parse_code_points(parts[3]);
        let c5 = parse_code_points(parts[4]);
        rows += 1;

        // The NFC conformance invariant exactly as `NormalizationTest.txt` states it:
        //   c2 == toNFC(c1) == toNFC(c2) == toNFC(c3)
        //   c4 == toNFC(c4) == toNFC(c5)
        for (source, expected) in [(&c1, &c2), (&c2, &c2), (&c3, &c2), (&c4, &c4), (&c5, &c4)] {
            let actual = pinned_exact_spelling_v1(source);
            assert_eq!(
                actual, *expected,
                "NFC mismatch on row {rows}: {source:?} normalized to {actual:?}"
            );
            checks += 1;
        }
    }
    assert!(
        rows > 15_000,
        "only {rows} normalization rows were exercised"
    );
    assert_eq!(checks, rows * 5);
    println!("n137_nfc_rows={rows} n137_nfc_checks={checks}");
    println!("n137_evidence case=02");
}

#[test]
fn n137_03_full_default_folding_every_mapping() {
    let text = corpus_text("CaseFolding.txt");
    let mut full: Vec<(char, String)> = Vec::new();
    let mut simple: Vec<(char, String)> = Vec::new();
    let mut turkic: Vec<(char, String)> = Vec::new();
    let mut common = 0_usize;
    for line in data_rows(&text) {
        let parts = fields(line);
        if parts.len() < 3 {
            continue;
        }
        let code = char::from_u32(u32::from_str_radix(parts[0], 16).expect("a scalar value"))
            .expect("a Unicode scalar");
        let mapping = parse_code_points(parts[2]);
        match parts[1] {
            "F" => full.push((code, mapping)),
            "C" => {
                common += 1;
                full.push((code, mapping));
            }
            "S" => simple.push((code, mapping)),
            "T" => turkic.push((code, mapping)),
            other => panic!("unknown CaseFolding status `{other}`"),
        }
    }
    full.sort();

    let mut checks = 0_usize;
    let mut multi_scalar = 0_usize;
    for (code, expected) in &full {
        let actual = pinned_fold_v1(&code.to_string());
        assert_eq!(
            actual,
            *expected,
            "full default fold of U+{:04X} is {actual:?}, the pinned data says {expected:?}",
            u32::from(*code)
        );
        if expected.chars().count() > 1 {
            multi_scalar += 1;
        }
        checks += 1;
    }
    assert!(checks > 1_400, "only {checks} fold mappings were exercised");
    assert!(
        multi_scalar > 100,
        "only {multi_scalar} expansions were exercised"
    );

    // The simple (`S`) mappings must not be what the profile uses: `ß` folds to `ss`, not to itself.
    let mut simple_checked = 0_usize;
    for (code, simple_mapping) in &simple {
        let actual = pinned_fold_v1(&code.to_string());
        if actual != *simple_mapping {
            simple_checked += 1;
        }
    }
    assert!(
        simple_checked > 0,
        "no simple mapping differed from the full mapping, so this check proved nothing"
    );
    assert_eq!(pinned_fold_v1("ß"), "ss");

    // Turkic tailoring must not be applied. `I` folds to `i`, never to dotless `ı`, and `İ` keeps its
    // combining dot rather than collapsing to `i`.
    assert!(turkic.len() >= 2, "the Turkic entries are missing");
    assert_eq!(pinned_fold_v1("I"), "i");
    assert_eq!(pinned_fold_v1("İ"), "i\u{307}");

    println!(
        "n137_fold_mappings={checks} n137_fold_common={common} n137_fold_expansions={multi_scalar}"
    );
    println!(
        "n137_fold_simple_differs={simple_checked} n137_turkic_entries={}",
        turkic.len()
    );
    println!("n137_evidence case=03");
}

/// One `UnicodeData.txt` row's code point range and general category.
///
/// A `First>` row names the start of a range whose end arrives on the following `Last>` row, so the two
/// are joined here rather than treated as two separate single code points.
fn unicode_data_rows(text: &str) -> Vec<((u32, u32), String, Option<char>)> {
    let mut rows: Vec<((u32, u32), String, Option<char>)> = Vec::new();
    let mut open_range: Option<(u32, String, Option<char>)> = None;
    for line in data_rows(text) {
        let parts = fields(line);
        if parts.len() < 15 {
            continue;
        }
        let code = u32::from_str_radix(parts[0], 16).expect("a scalar value");
        let category = parts[2].to_owned();
        // The simple lowercase mapping is a single hexadecimal scalar value, not the first character of
        // its spelling: `"0061"` is `a`, and reading `'0'` from the text would be a silent corruption.
        let simple_lower = u32::from_str_radix(parts[13], 16)
            .ok()
            .and_then(char::from_u32);
        if parts[1].ends_with(", First>") {
            open_range = Some((code, category, simple_lower));
        } else if parts[1].ends_with(", Last>") {
            let (start, category, simple_lower) = open_range
                .take()
                .unwrap_or_else(|| panic!("a `Last>` row without a `First>` row at U+{code:04X}"));
            rows.push(((start, code), category, simple_lower));
        } else {
            rows.push(((code, code), category, simple_lower));
        }
    }
    rows
}

#[test]
fn n137_04_root_lowercase_every_mapping() {
    // Unconditional `SpecialCasing.txt` mappings first: five fields with an empty condition column.
    // Conditional entries — Final_Sigma, Lithuanian, Turkic — are excluded by construction and proven
    // separately below, because locale tailoring is forbidden in the route profile.
    let special = corpus_text("SpecialCasing.txt");
    let mut special_lower: Vec<(String, String)> = Vec::new();
    let mut conditional = 0_usize;
    for line in data_rows(&special) {
        let parts = fields(line);
        if parts.len() < 5 {
            continue;
        }
        if !parts[4].is_empty() {
            conditional += 1;
            continue;
        }
        special_lower.push((parse_code_points(parts[0]), parse_code_points(parts[1])));
    }
    assert!(
        conditional > 0,
        "no conditional SpecialCasing entries were found, so the exclusion proved nothing"
    );

    let unicode_data = corpus_text("UnicodeData.txt");
    let rows = unicode_data_rows(&unicode_data);

    let mut checks = 0_usize;
    let mut from_special = 0_usize;
    let mut from_simple = 0_usize;
    for ((start, end), _category, simple_lower) in &rows {
        for value in *start..=*end {
            let Some(code) = char::from_u32(value) else {
                continue;
            };
            let source = code.to_string();
            let expected = match special_lower
                .iter()
                .find(|(candidate, _)| candidate == &source)
            {
                Some((_, mapping)) => {
                    from_special += 1;
                    mapping.clone()
                }
                None => match simple_lower {
                    Some(mapped) => {
                        from_simple += 1;
                        mapped.to_string()
                    }
                    None => source.clone(),
                },
            };
            let actual = pinned_lowercase_v1(&source);
            assert_eq!(
                actual, expected,
                "root lowercase of U+{value:04X} is {actual:?}, the pinned data says {expected:?}"
            );
            checks += 1;
        }
    }
    assert!(
        checks > 40_000,
        "only {checks} lowercase mappings were exercised"
    );
    assert!(
        from_special > 100,
        "only {from_special} SpecialCasing mappings applied"
    );
    assert!(
        from_simple > 1_300,
        "only {from_simple} simple mappings applied"
    );

    // The Final_Sigma conditional rule, taken from `SpecialCasing.txt`: `Σ` lowercases to final `ς`
    // when it is preceded by a cased letter and not followed by one, and to `σ` otherwise.
    assert_eq!(pinned_lowercase_v1("Σ"), "σ");
    assert_eq!(pinned_lowercase_v1("ΑΣ"), "ας");
    assert_eq!(pinned_lowercase_v1("ΑΣΑ"), "ασα");
    assert_eq!(pinned_lowercase_v1("ΑΣ."), "ας.");

    // Lowercasing is not folding: `ß` keeps its own shape while its fold key is `ss`.
    assert_eq!(pinned_lowercase_v1("ß"), "ß");
    assert_eq!(pinned_fold_v1("ß"), "ss");

    println!(
        "n137_lowercase_checks={checks} n137_lowercase_special={from_special} n137_lowercase_simple={from_simple}"
    );
    println!("n137_lowercase_conditional={conditional} n137_final_sigma=true");
    println!("n137_evidence case=04");
}

#[test]
fn n137_05_route_character_property_every_assigned_scalar() {
    // The exact set the route grammar permits, restated here from §6.2J.3 so the corpus does not repeat
    // the production list: letters (upper, lower, title, modifier, other), marks (nonspacing, spacing,
    // enclosing) and decimal digits.
    const ALLOWED: [&str; 9] = ["Lu", "Ll", "Lt", "Lm", "Lo", "Mn", "Mc", "Me", "Nd"];

    let unicode_data = corpus_text("UnicodeData.txt");
    let rows = unicode_data_rows(&unicode_data);

    let mut allowed = 0_usize;
    let mut refused = 0_usize;
    let mut by_category: std::collections::BTreeMap<String, (usize, usize)> =
        std::collections::BTreeMap::new();
    for ((start, end), category, _) in &rows {
        let expected = ALLOWED.contains(&category.as_str());
        for value in *start..=*end {
            let Some(code) = char::from_u32(value) else {
                continue;
            };
            let actual = pinned_allowed_route_scalar_v1(code);
            assert_eq!(
                actual, expected,
                "U+{value:04X} ({category}) is allowed={actual}, the pinned data says {expected}"
            );
            let entry = by_category.entry(category.clone()).or_insert((0, 0));
            if expected {
                allowed += 1;
                entry.0 += 1;
            } else {
                refused += 1;
                entry.1 += 1;
            }
        }
    }
    assert!(
        allowed > 130_000,
        "only {allowed} allowed route scalars were exercised"
    );
    assert!(
        refused > 10_000,
        "only {refused} refused scalars were exercised"
    );

    // The predicate must be exactly the nine-category rule, not a wider "is alphanumeric" guess: a
    // format control, a symbol, a punctuation mark and a space are all refused.
    assert!(!pinned_allowed_route_scalar_v1('\u{200E}')); // LRM, Cf
    assert!(!pinned_allowed_route_scalar_v1('\u{202E}')); // RLO, Cf (bidi control)
    assert!(!pinned_allowed_route_scalar_v1('€')); // Sc
    assert!(!pinned_allowed_route_scalar_v1('-'));
    assert!(!pinned_allowed_route_scalar_v1(' '));
    assert!(pinned_allowed_route_scalar_v1('A'));
    assert!(pinned_allowed_route_scalar_v1('ß'));
    assert!(pinned_allowed_route_scalar_v1('ア'));
    assert!(pinned_allowed_route_scalar_v1('٧')); // Nd, Arabic-Indic digit
    assert!(pinned_allowed_route_scalar_v1('\u{0301}')); // Mn

    println!("n137_route_scalars_allowed={allowed} n137_route_scalars_refused={refused}");
    println!("n137_route_categories={}", by_category.len());
    println!("n137_evidence case=05");
}

/// The single code points listed as sources in Part 1 of `NormalizationTest.txt`.
///
/// The file's conformance clause 2 exempts exactly these from the identity invariant, so the exemption
/// has to be derived from the same file rather than guessed.
fn part_one_sources(text: &str) -> std::collections::BTreeSet<u32> {
    let mut sources = std::collections::BTreeSet::new();
    let mut in_part_one = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(part) = line.strip_prefix('@') {
            in_part_one = part.starts_with("Part1");
            continue;
        }
        if !in_part_one || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line
            .split('#')
            .next()
            .unwrap_or_default()
            .split(';')
            .collect();
        let Some(first) = fields.first() else {
            continue;
        };
        let mut scalars = first.split_whitespace();
        if let (Some(only), None) = (scalars.next(), scalars.next())
            && let Ok(value) = u32::from_str_radix(only, 16)
        {
            sources.insert(value);
        }
    }
    sources
}

#[test]
fn n137_06_normalization_identity_outside_the_listed_rows() {
    // `NormalizationTest.txt` conformance clause 2: every assigned code point that Part 1 does not list
    // is a normalization identity. This is the half of the data the row-by-row case cannot reach.
    let normalization = corpus_text("NormalizationTest.txt");
    let listed = part_one_sources(&normalization);
    assert!(
        listed.len() > 10_000,
        "only {} Part 1 sources were found",
        listed.len()
    );

    let unicode_data = corpus_text("UnicodeData.txt");
    let rows = unicode_data_rows(&unicode_data);
    let mut checks = 0_usize;
    let mut exempt = 0_usize;
    for ((start, end), _category, _) in &rows {
        for value in *start..=*end {
            if listed.contains(&value) {
                exempt += 1;
                continue;
            }
            let Some(code) = char::from_u32(value) else {
                continue;
            };
            let source = code.to_string();
            let actual = pinned_exact_spelling_v1(&source);
            assert_eq!(
                actual, source,
                "U+{value:04X} is not listed in Part 1 and must be an NFC identity"
            );
            checks += 1;
        }
    }
    assert!(checks > 120_000, "only {checks} identity checks ran");
    println!(
        "n137_nfc_identity_checks={checks} n137_nfc_part1_sources={} n137_nfc_identity_exempt={exempt}",
        listed.len()
    );
    println!("n137_evidence case=06");
}

#[test]
fn n137_07_default_fold_identity_for_unmapped_scalars() {
    // `CaseFolding.txt` lists every scalar whose full default folding is not itself, so a scalar with no
    // `C` or `F` entry folds to itself. The universe comes from `UnicodeData.txt`, not from the folding
    // file, so the two are genuinely independent.
    let folding = corpus_text("CaseFolding.txt");
    let mut mapped = std::collections::BTreeSet::new();
    for line in data_rows(&folding) {
        let parts = fields(line);
        if parts.len() < 3 || (parts[1] != "C" && parts[1] != "F") {
            continue;
        }
        if let Ok(value) = u32::from_str_radix(parts[0], 16) {
            mapped.insert(value);
        }
    }
    assert!(mapped.len() > 1_400, "only {} fold sources", mapped.len());

    let unicode_data = corpus_text("UnicodeData.txt");
    let rows = unicode_data_rows(&unicode_data);
    let mut checks = 0_usize;
    for ((start, end), _category, _) in &rows {
        for value in *start..=*end {
            if mapped.contains(&value) {
                continue;
            }
            let Some(code) = char::from_u32(value) else {
                continue;
            };
            let source = code.to_string();
            let actual = pinned_fold_v1(&source);
            assert_eq!(
                actual, source,
                "U+{value:04X} has no full default mapping and must fold to itself"
            );
            checks += 1;
        }
    }
    assert!(checks > 150_000, "only {checks} fold identity checks ran");
    println!(
        "n137_fold_identity_checks={checks} n137_fold_sources={}",
        mapped.len()
    );
    println!("n137_evidence case=07");
}

#[test]
fn n137_08_unassigned_scalars_are_refused() {
    // `UnicodeData.txt` lists assigned code points, so anything it does not cover is `Cn` and must be
    // refused. The complement is derived from the data rather than from a hand-written sample.
    let unicode_data = corpus_text("UnicodeData.txt");
    let rows = unicode_data_rows(&unicode_data);
    let mut gaps: Vec<u32> = Vec::new();
    let mut cursor = 0_u32;
    for ((start, end), _category, _) in &rows {
        if *start > cursor {
            gaps.push(cursor);
        }
        cursor = (*end).saturating_add(1);
    }
    if cursor <= 0x10FFFF {
        gaps.push(cursor);
    }
    assert!(gaps.len() > 500, "only {} unassigned ranges", gaps.len());

    let mut checks = 0_usize;
    for value in &gaps {
        // The surrogate block holds no Unicode scalar at all.
        if (0xD800..=0xDFFF).contains(value) {
            continue;
        }
        let code = char::from_u32(*value).expect("a non-surrogate scalar");
        assert!(
            !pinned_allowed_route_scalar_v1(code),
            "U+{value:04X} is unassigned (Cn) and must be refused"
        );
        checks += 1;
    }
    assert!(checks > 500, "only {checks} unassigned checks ran");

    // Noncharacters are `Cn` too, including ones no assigned range covers.
    // Noncharacters are `Cn` too, including ones no assigned range covers.
    for noncharacter in ['\u{FDD0}', '\u{FFFE}', '\u{10FFFF}'] {
        assert!(!pinned_allowed_route_scalar_v1(noncharacter));
    }
    println!(
        "n137_unassigned_ranges={} n137_unassigned_checks={checks}",
        gaps.len()
    );
    println!("n137_evidence case=08");
}

#[test]
fn n137_09_unchanged_lowercase_for_unmapped_scalars() {
    // A scalar with no unconditional `SpecialCasing` lowercase and no simple `UnicodeData` lowercase has
    // no lowercase mapping at all, so its root lowercase form is itself.
    let special = corpus_text("SpecialCasing.txt");
    let mut special_lower = std::collections::BTreeSet::new();
    for line in data_rows(&special) {
        let parts = fields(line);
        if parts.len() < 5 || !parts[4].is_empty() {
            continue;
        }
        let mut scalars = parts[0].split_whitespace();
        if let (Some(only), None) = (scalars.next(), scalars.next())
            && let Ok(value) = u32::from_str_radix(only, 16)
        {
            special_lower.insert(value);
        }
    }
    assert!(
        special_lower.len() > 90,
        "only {} unconditional SpecialCasing sources",
        special_lower.len()
    );

    let unicode_data = corpus_text("UnicodeData.txt");
    let rows = unicode_data_rows(&unicode_data);
    let mut checks = 0_usize;
    for ((start, end), _category, simple_lower) in &rows {
        for value in *start..=*end {
            if simple_lower.is_some() || special_lower.contains(&value) {
                continue;
            }
            let Some(code) = char::from_u32(value) else {
                continue;
            };
            let source = code.to_string();
            let actual = pinned_lowercase_v1(&source);
            assert_eq!(
                actual, source,
                "U+{value:04X} has no lowercase mapping and must be unchanged"
            );
            checks += 1;
        }
    }
    assert!(
        checks > 150_000,
        "only {checks} lowercase identity checks ran"
    );
    println!(
        "n137_lowercase_identity_checks={checks} n137_special_lowercase_sources={}",
        special_lower.len()
    );
    println!("n137_evidence case=09");
}

#[test]
fn n137_10_final_sigma_with_case_ignorable_context() {
    // `SpecialCasing.txt` gives `03A3` one conditional rule: final sigma when a cased letter precedes it
    // (with only case-ignorable characters in between) and no cased letter follows it. The route profile
    // uses the root mapping, so this rule is part of the accepted behaviour and is exercised with
    // case-ignorable characters on both sides, not just with a plain sentence.
    const GREEK_CAPITAL_SIGMA: char = '\u{03A3}';
    const COMBINING_ACUTE: char = '\u{0301}'; // Mn, case-ignorable
    const SOFT_HYPHEN: char = '\u{00AD}'; // Cf, case-ignorable
    const MODIFIER_SMALL_H: char = '\u{02B0}'; // Lm, case-ignorable

    assert_eq!(pinned_lowercase_v1(&format!("{GREEK_CAPITAL_SIGMA}")), "σ");
    assert_eq!(
        pinned_lowercase_v1(&format!("Α{GREEK_CAPITAL_SIGMA}")),
        "ας"
    );
    // A case-ignorable character after the sigma does not stop it being final.
    assert_eq!(
        pinned_lowercase_v1(&format!("Α{GREEK_CAPITAL_SIGMA}{COMBINING_ACUTE}")),
        format!("ας{COMBINING_ACUTE}")
    );
    assert_eq!(
        pinned_lowercase_v1(&format!("Α{GREEK_CAPITAL_SIGMA}{SOFT_HYPHEN}")),
        format!("ας{SOFT_HYPHEN}")
    );
    assert_eq!(
        pinned_lowercase_v1(&format!("Α{GREEK_CAPITAL_SIGMA}{MODIFIER_SMALL_H}")),
        format!("ας{MODIFIER_SMALL_H}")
    );
    // A cased letter after the ignorable makes it non-final again.
    assert_eq!(
        pinned_lowercase_v1(&format!("Α{GREEK_CAPITAL_SIGMA}{COMBINING_ACUTE}Α")),
        format!("ασ{COMBINING_ACUTE}α")
    );
    // A case-ignorable character between the cased letter and the sigma still allows final sigma.
    assert_eq!(
        pinned_lowercase_v1(&format!("Α{COMBINING_ACUTE}{GREEK_CAPITAL_SIGMA}")),
        format!("α{COMBINING_ACUTE}ς")
    );
    // With nothing cased before it, the sigma is not final at all.
    assert_eq!(
        pinned_lowercase_v1(&format!("{COMBINING_ACUTE}{GREEK_CAPITAL_SIGMA}")),
        format!("{COMBINING_ACUTE}σ")
    );

    println!("n137_final_sigma_contexts=8 n137_case_ignorable=true");
    println!("n137_evidence case=10");
}

#[test]
fn n137_11_composed_route_keys_against_the_data() {
    // The composed key the ledger actually compares on is NFC(fold(NFC(x))). Each expectation below is
    // read off the pinned tables by hand — `CaseFolding.txt` for the mapping, `NormalizationTest.txt`
    // for the normalization — rather than produced by calling the composed function itself.
    assert_eq!(pinned_fold_key_v1("Straße"), "strasse");
    assert_eq!(pinned_fold_key_v1("STRASSE"), "strasse");
    assert_eq!(pinned_fold_key_v1("ẞ"), "ss");

    // `0130; F; 0069 0307`: the folding keeps the combining dot, and NFC cannot recompose it.
    assert_eq!(pinned_fold_key_v1("\u{0130}"), "i\u{0307}");
    assert_eq!(pinned_fold_v1("\u{0130}"), "i\u{0307}");

    // `01C5; C; 01C6`.
    assert_eq!(pinned_fold_key_v1("\u{01C5}"), "\u{01C6}");

    // Greek: folding maps every sigma to `03C3`, so the *fold key* of a word ending in sigma ends in `σ`.
    // The *lowercase* form of the same word ends in final `ς`. Two different operations, two different
    // correct answers — folding is not lowercasing.
    let odysseus = "ΣΊΣΥΦΟΣ";
    assert_eq!(pinned_fold_key_v1(odysseus), "σίσυφοσ");
    assert_eq!(pinned_lowercase_v1(odysseus), "σίσυφος");
    assert_ne!(pinned_fold_key_v1(odysseus), pinned_lowercase_v1(odysseus));

    // Normalization runs on both sides, so a decomposed and a precomposed spelling share one key.
    assert_eq!(
        pinned_fold_key_v1("e\u{0301}"),
        pinned_fold_key_v1("\u{00E9}")
    );
    assert_eq!(pinned_fold_key_v1("\u{00E9}"), "é");

    // The composition itself, on every one of these: the key is exactly NFC applied to the folding.
    for sample in [
        "Straße",
        "STRASSE",
        "ẞ",
        "\u{0130}",
        odysseus,
        "e\u{0301}",
        "p\u{0430}ypal",
    ] {
        assert_eq!(
            pinned_fold_key_v1(sample),
            pinned_exact_spelling_v1(&pinned_fold_v1(sample)),
            "the route key must be exactly NFC of the full default folding for {sample:?}"
        );
    }

    // And it is not the canonical spelling: `Straße` and `STRASSE` share a key and not a spelling, which
    // is exactly why the ledger keeps the two keys separate.
    assert_eq!(pinned_fold_key_v1("Straße"), pinned_fold_key_v1("STRASSE"));
    assert_ne!(
        pinned_exact_spelling_v1(&pinned_lowercase_v1("Straße")),
        pinned_exact_spelling_v1(&pinned_lowercase_v1("STRASSE"))
    );

    println!("n137_composed_key_goldens=7 n137_key_is_nfc_of_fold=true");
    println!("n137_evidence case=11");
}

/// The `Default_Ignorable_Code_Point` range set, parsed from the vendored `DerivedCoreProperties.txt`.
fn default_ignorable_ranges(text: &str) -> Vec<(u32, u32)> {
    let mut ranges = Vec::new();
    for line in data_rows(text) {
        let parts = fields(line);
        if parts.len() < 2 || parts[1] != "Default_Ignorable_Code_Point" {
            continue;
        }
        let span = parts[0];
        if let Some((low, high)) = span.split_once("..") {
            ranges.push((
                u32::from_str_radix(low, 16).expect("a low bound"),
                u32::from_str_radix(high, 16).expect("a high bound"),
            ));
        } else {
            let only = u32::from_str_radix(span, 16).expect("a scalar");
            ranges.push((only, only));
        }
    }
    ranges.sort_unstable();
    ranges
}

#[test]
fn n137_12_default_ignorable_property_every_scalar() {
    // UTS #39 §4 step 2 of `internalSkeleton` removes every character with the
    // `Default_Ignorable_Code_Point` property. The step is proven here against the standard's own
    // `DerivedCoreProperties.txt`, not against the property crate that implements it: if the pinned
    // primitive ever used a different set — `Cf` alone, or `Cf` plus variation selectors, or the old
    // `Other_Default_Ignorable` approximation — this case would fail on the boundaries.
    let core = corpus_text("DerivedCoreProperties.txt");
    let ranges = default_ignorable_ranges(&core);
    assert!(
        ranges.len() > 20,
        "only {} Default_Ignorable ranges",
        ranges.len()
    );

    let mut in_property = 0_usize;
    let mut outside = 0_usize;
    let mut cursor = 0_usize;
    for value in 0..=0x10FFFF_u32 {
        let Some(code) = char::from_u32(value) else {
            continue;
        };
        while cursor < ranges.len() && ranges[cursor].1 < value {
            cursor += 1;
        }
        let expected = ranges
            .get(cursor)
            .is_some_and(|(low, high)| (*low..=*high).contains(&value));
        assert_eq!(
            pinned_is_default_ignorable_v1(code),
            expected,
            "U+{value:04X} disagrees with DerivedCoreProperties.txt"
        );
        if expected {
            in_property += 1;
        } else {
            outside += 1;
        }
    }

    // The two boundary cases that a plausible shortcut gets wrong: `Cf` characters that are *not*
    // ignorable, and ignorable characters that are *not* `Cf` (variation selectors are `Mn`).
    assert!(
        pinned_is_default_ignorable_v1('\u{FE0F}'),
        "VS16 is Mn and ignorable"
    );
    assert!(
        pinned_is_default_ignorable_v1('\u{00AD}'),
        "soft hyphen is Cf and ignorable"
    );
    assert!(
        !pinned_is_default_ignorable_v1('\u{0600}'),
        "U+0600 is Cf but not Default_Ignorable"
    );
    assert!(
        !pinned_is_default_ignorable_v1('a'),
        "an ordinary letter is not ignorable"
    );

    println!("n137_default_ignorable_in={in_property} n137_default_ignorable_out={outside}");
    println!("n137_default_ignorable_ranges={}", ranges.len());
    println!("n137_evidence case=12");
}

/// The code points `UnicodeData.txt` lists as assigned, expanded over its `First`/`Last` ranges.
///
/// This is the independent statement of what Unicode 18 assigns: nothing else in the crate is consulted,
/// so the exhaustive refusal check below cannot pass by agreeing with itself.
fn assigned_scalars(text: &str) -> Vec<bool> {
    let mut assigned = vec![false; 0x110000];
    let mut range_start: Option<u32> = None;
    for line in data_rows(text) {
        let parts = fields(line);
        if parts.len() < 2 {
            continue;
        }
        let value = u32::from_str_radix(parts[0], 16).expect("a scalar");
        let name = parts[1];
        if let Some(start) = range_start
            && name.ends_with(", Last>")
        {
            for code in start..=value {
                assigned[code as usize] = true;
            }
            range_start = None;
            continue;
        }
        if name.ends_with(", First>") {
            range_start = Some(value);
            continue;
        }
        assigned[value as usize] = true;
    }
    assigned
}

#[test]
fn n137_14_every_unassigned_scalar_is_refused_and_every_unmapped_scalar_is_identity() {
    // Both halves are exhaustive over the whole code space, and both derive their expectations from the
    // vendored UCD rather than from the crate under test.
    let assigned = assigned_scalars(&corpus_text("UnicodeData.txt"));

    let mut refused = 0_usize;
    let mut assigned_scalars_checked = 0_usize;
    for value in 0..=0x10FFFF_u32 {
        let Some(scalar) = char::from_u32(value) else {
            continue;
        };
        if assigned[value as usize] {
            assigned_scalars_checked += 1;
            continue;
        }
        assert!(
            !pinned_allowed_route_scalar_v1(scalar),
            "U+{value:04X} is unassigned and must not be route-eligible"
        );
        refused += 1;
    }
    assert_eq!(assigned_scalars_checked + refused, 1_112_064);
    assert!(refused > 700_000, "only {refused} unassigned scalars");

    // The mapping table is the whole of the transform's power. Three exhaustive statements, each of which
    // would fail if a single scalar behaved differently from the pinned data:
    //   1. an ignorable scalar disappears entirely;
    //   2. a mapped scalar's skeleton is its target's skeleton (the mapping is applied, then normalised);
    //   3. an unmapped scalar whose own decomposition is plain maps to exactly that decomposition.
    let mut mapped = 0_usize;
    let mut identity = 0_usize;
    let mut removed = 0_usize;
    let mut reached_through_decomposition = 0_usize;
    for value in 0..=0x10FFFF_u32 {
        let Some(scalar) = char::from_u32(value) else {
            continue;
        };
        let text = scalar.to_string();
        let skeleton = internal_skeleton_v1(&text);
        if pinned_is_default_ignorable_v1(scalar) {
            assert_eq!(skeleton, "", "U+{value:04X} is ignorable and must vanish");
            removed += 1;
            continue;
        }
        if let Some(prototype) = confusable_mapping_v1(scalar) {
            assert_eq!(
                skeleton,
                internal_skeleton_v1(prototype),
                "U+{value:04X} does not follow its pinned prototype"
            );
            mapped += 1;
            continue;
        }
        let decomposition = pinned_decomposed_spelling_v1(&text);
        let plain = decomposition.chars().all(|character| {
            confusable_mapping_v1(character).is_none() && !pinned_is_default_ignorable_v1(character)
        });
        if plain {
            assert_eq!(
                skeleton, decomposition,
                "U+{value:04X} has no mapping and must be its own decomposition"
            );
            identity += 1;
        } else {
            // Reachable through its decomposition: the scalar has no prototype of its own, but one of the
            // characters it decomposes to does, so the mapping still applies. This is the class that
            // proves the first NFD has to run before the mapping.
            assert_eq!(
                skeleton,
                internal_skeleton_v1(&decomposition),
                "U+{value:04X} must map through its decomposition"
            );
            reached_through_decomposition += 1;
        }
    }
    // Two of the pinned mapping sources are themselves `Default_Ignorable_Code_Point` — the Hangul
    // fillers `U+3164` and `U+FFA0` — so step 2 removes them before their prototype could be used, and
    // the count of reachable mappings is two short of the table.
    assert_eq!(
        mapped,
        CONFUSABLE_MAPPING_COUNT_V1 - 2,
        "the two ignorable mapping sources are unreachable"
    );
    assert_eq!(
        mapped + identity + removed + reached_through_decomposition,
        1_112_064,
        "the four classes must partition the code space"
    );

    println!("n137_unassigned_refused={refused} n137_assigned={assigned_scalars_checked}");
    println!("n137_mapped={mapped} n137_identity={identity} n137_removed={removed}");
    println!("n137_through_decomposition={reached_through_decomposition}");
    println!("n137_evidence case=14");
}
