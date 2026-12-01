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
    UNICODE_DATA_VERSION_V1, pinned_allowed_route_scalar_v1, pinned_exact_spelling_v1,
    pinned_fold_v1, pinned_lowercase_v1,
};
use solo_application::sha256_media_worker_bytes_v1;

/// The upstream release these files come from, as a stable token.
const PINNED_UNICODE_VERSION: &str = "18.0.0";

/// One vendored file and the digest it must hash to.
struct CorpusFile {
    name: &'static str,
    sha256: &'static str,
}

/// The five vendored files, each pinned by SHA-256.
const CORPUS: [CorpusFile; 5] = [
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
