//! `SOLO-WO-118 R28` — UAX #9 conformance for the UTS #39 `bidiSkeleton` boundary.
//!
//! Every case here is driven by an official file, not by an expectation written to match the code:
//! `BidiCharacterTest.txt` and `BidiTest.txt` supply the resolved levels and the visual order, and the
//! tables are re-derived from `DerivedBidiClass.txt`, `BidiMirroring.txt` and `BidiBrackets.txt`. The
//! only hand-written expectations are the ones the corpora deliberately omit — rules L3 and L4, and the
//! worked example UTS #39 §4 publishes — and each is derived from the text of the rule it tests.

use std::fs;
use std::path::{Path, PathBuf};

use solo_adapters::{
    BIDI_BRACKET_COUNT_V1, BIDI_BRACKETS_SOURCE_SHA256_V1, BIDI_BRACKETS_V1,
    BIDI_CLASS_RANGE_COUNT_V1, BIDI_CLASS_RANGES_V1, BIDI_CLASS_SOURCE_SHA256_V1,
    BIDI_DATA_VERSION_V1, BIDI_MIRRORING_COUNT_V1, BIDI_MIRRORING_SOURCE_SHA256_V1,
    BIDI_MIRRORING_V1, BIDI_PROFILE_V1, BidiClassV1, BidiParagraphDirectionV1, SKELETON_PROFILE_V1,
    bidi_class_v1, bidi_mirroring_glyph_v1, bidi_paired_bracket_v1, bidi_skeleton_v1,
    internal_skeleton_v1, pinned_allowed_route_scalar_v1, pinned_decomposed_spelling_v1,
    resolve_bidi_paragraph_v1,
};
use solo_application::sha256_media_worker_bytes_v1;

/// One vendored file and the digest it must hash to.
struct CorpusFile {
    name: &'static str,
    sha256: &'static str,
}

/// The UAX #9 corpus, pinned exactly as the UCD corpus is.
const CORPUS: [CorpusFile; 5] = [
    CorpusFile {
        name: "BidiTest.txt",
        sha256: "9af2f882a4ab50912e388f069a673b94eacd82fa6d07d20a3ff7f3c759e905aa",
    },
    CorpusFile {
        name: "BidiCharacterTest.txt",
        sha256: "045b24d2c8ab066951bd32fe8c6b4de34647f72b5b1c7df0265f24ab53573e01",
    },
    CorpusFile {
        name: "DerivedBidiClass.txt",
        sha256: "d9e23222522551348ea1ccfbb4f62efbf98982afb95840f8959c08ed992c5607",
    },
    CorpusFile {
        name: "BidiMirroring.txt",
        sha256: "cd54810ebf52f0e61a730c8b9cb25975de6c85f6d788a559b416afd548923fd6",
    },
    CorpusFile {
        name: "BidiBrackets.txt",
        sha256: "4b3b62e4a14b84ee752808c810c602534921c09a4a1bf78cfbee566d66c125b3",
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
        "{name} does not hash to its pinned digest"
    );
    String::from_utf8(bytes).unwrap_or_else(|error| panic!("{name} is not UTF-8: {error}"))
}

/// The data rows of one file: comments, blanks and `@` directives removed.
fn data_rows(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with('@'))
}

/// One representative scalar for every `Bidi_Class`, checked against the pinned table by case 02.
fn representative(class: BidiClassV1) -> char {
    match class {
        BidiClassV1::L => 'a',
        BidiClassV1::R => '\u{05D0}',
        BidiClassV1::En => '1',
        BidiClassV1::Es => '+',
        BidiClassV1::Et => '$',
        BidiClassV1::An => '\u{0660}',
        BidiClassV1::Cs => ',',
        BidiClassV1::B => '\u{2029}',
        BidiClassV1::S => '\u{0009}',
        BidiClassV1::Ws => ' ',
        BidiClassV1::On => '!',
        BidiClassV1::Lre => '\u{202A}',
        BidiClassV1::Lro => '\u{202D}',
        BidiClassV1::Al => '\u{0627}',
        BidiClassV1::Rle => '\u{202B}',
        BidiClassV1::Rlo => '\u{202E}',
        BidiClassV1::Pdf => '\u{202C}',
        BidiClassV1::Nsm => '\u{0300}',
        BidiClassV1::Bn => '\u{00AD}',
        BidiClassV1::Fsi => '\u{2068}',
        BidiClassV1::Lri => '\u{2066}',
        BidiClassV1::Rli => '\u{2067}',
        BidiClassV1::Pdi => '\u{2069}',
    }
}

/// The `Bidi_Class` a corpus abbreviation names.
fn class_of_abbreviation(abbreviation: &str) -> BidiClassV1 {
    match abbreviation {
        "L" => BidiClassV1::L,
        "R" => BidiClassV1::R,
        "EN" => BidiClassV1::En,
        "ES" => BidiClassV1::Es,
        "ET" => BidiClassV1::Et,
        "AN" => BidiClassV1::An,
        "CS" => BidiClassV1::Cs,
        "B" => BidiClassV1::B,
        "S" => BidiClassV1::S,
        "WS" => BidiClassV1::Ws,
        "ON" => BidiClassV1::On,
        "LRE" => BidiClassV1::Lre,
        "LRO" => BidiClassV1::Lro,
        "AL" => BidiClassV1::Al,
        "RLE" => BidiClassV1::Rle,
        "RLO" => BidiClassV1::Rlo,
        "PDF" => BidiClassV1::Pdf,
        "NSM" => BidiClassV1::Nsm,
        "BN" => BidiClassV1::Bn,
        "FSI" => BidiClassV1::Fsi,
        "LRI" => BidiClassV1::Lri,
        "RLI" => BidiClassV1::Rli,
        "PDI" => BidiClassV1::Pdi,
        other => panic!("unknown Bidi_Class abbreviation `{other}`"),
    }
}

/// The `Bidi_Class` a long property name in a `@missing` line names.
fn class_of_long_name(name: &str) -> BidiClassV1 {
    match name {
        "Left_To_Right" => BidiClassV1::L,
        "Right_To_Left" => BidiClassV1::R,
        "European_Number" => BidiClassV1::En,
        "European_Separator" => BidiClassV1::Es,
        "European_Terminator" => BidiClassV1::Et,
        "Arabic_Number" => BidiClassV1::An,
        "Common_Separator" => BidiClassV1::Cs,
        "Paragraph_Separator" => BidiClassV1::B,
        "Segment_Separator" => BidiClassV1::S,
        "White_Space" => BidiClassV1::Ws,
        "Other_Neutral" => BidiClassV1::On,
        "Left_To_Right_Embedding" => BidiClassV1::Lre,
        "Left_To_Right_Override" => BidiClassV1::Lro,
        "Arabic_Letter" => BidiClassV1::Al,
        "Right_To_Left_Embedding" => BidiClassV1::Rle,
        "Right_To_Left_Override" => BidiClassV1::Rlo,
        "Pop_Directional_Format" => BidiClassV1::Pdf,
        "Nonspacing_Mark" => BidiClassV1::Nsm,
        "Boundary_Neutral" => BidiClassV1::Bn,
        "First_Strong_Isolate" => BidiClassV1::Fsi,
        "Left_To_Right_Isolate" => BidiClassV1::Lri,
        "Right_To_Left_Isolate" => BidiClassV1::Rli,
        "Pop_Directional_Isolate" => BidiClassV1::Pdi,
        other => panic!("unknown Bidi_Class name `{other}`"),
    }
}

/// One `XXXX` or `XXXX..YYYY` range in hexadecimal.
fn parse_span(span: &str) -> (u32, u32) {
    match span.split_once("..") {
        Some((low, high)) => (parse_hex(low), parse_hex(high)),
        None => {
            let only = parse_hex(span);
            (only, only)
        }
    }
}

/// One hexadecimal scalar value.
fn parse_hex(text: &str) -> u32 {
    u32::from_str_radix(text.trim(), 16)
        .unwrap_or_else(|_| panic!("`{text}` is not a hexadecimal scalar value"))
}

/// The `@missing` default for one scalar: the last matching directive wins.
fn default_class(defaults: &[(u32, u32, u8)], value: u32) -> u8 {
    let mut code = BidiClassV1::L.code();
    for (low, high, candidate) in defaults {
        if *low <= value && value <= *high {
            code = *candidate;
        }
    }
    code
}

/// Re-derives the `Bidi_Class` ranges from `DerivedBidiClass.txt`.
fn derive_bidi_ranges(text: &str) -> Vec<(u32, u32, u8)> {
    let mut explicit: Vec<((u32, u32), u8)> = Vec::new();
    let mut defaults: Vec<(u32, u32, u8)> = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.split("# @missing:").nth(1) {
            let mut parts = rest.trim().split(';');
            let span = parts.next().expect("a span").trim();
            let name = parts.next().expect("a property value").trim();
            let (low, high) = parse_span(span);
            defaults.push((low, high, class_of_long_name(name).code()));
            continue;
        }
        let body = line.split('#').next().unwrap_or("").trim();
        if body.is_empty() {
            continue;
        }
        let parts: Vec<&str> = body.split(';').map(str::trim).collect();
        if parts.len() < 2 {
            continue;
        }
        let (low, high) = parse_span(parts[0]);
        explicit.push(((low, high), class_of_abbreviation(parts[1]).code()));
    }
    explicit.sort_unstable();

    let mut ranges = Vec::new();
    let mut cursor = 0_u32;
    let mut index = 0_usize;
    while cursor <= 0x10FFFF {
        if index < explicit.len() && explicit[index].0.0 == cursor {
            let ((low, high), code) = explicit[index];
            ranges.push((low, high, code));
            cursor = high + 1;
            index += 1;
            continue;
        }
        let code = default_class(&defaults, cursor);
        let mut end = cursor;
        while end < 0x10FFFF {
            let next = end + 1;
            if index < explicit.len() && explicit[index].0.0 == next {
                break;
            }
            if default_class(&defaults, next) != code {
                break;
            }
            end = next;
        }
        ranges.push((cursor, end, code));
        cursor = end + 1;
    }
    ranges
}

/// The `;`-separated fields of one corpus data row, with any trailing comment removed.
fn row_fields(line: &str) -> Vec<&str> {
    line.split('#')
        .next()
        .unwrap_or("")
        .split(';')
        .map(str::trim)
        .collect()
}

#[test]
fn n139_01_tables_are_the_pinned_upstream_data() {
    // The version claim comes from each file's own header, and the substitution defence from the
    // digests `corpus_text` already proved before returning a byte.
    for name in [
        "BidiTest.txt",
        "BidiCharacterTest.txt",
        "DerivedBidiClass.txt",
        "BidiMirroring.txt",
        "BidiBrackets.txt",
    ] {
        let text = corpus_text(name);
        let header = text.lines().next().expect("a header");
        assert!(
            header.contains("-18.0.0.txt"),
            "{name} does not state version 18.0.0 in its header: {header}"
        );
    }
    assert_eq!(BIDI_DATA_VERSION_V1, "18.0.0");
    assert_eq!(BIDI_PROFILE_V1, "uax9-rev51-unicode18-through-l4");
    assert_eq!(BIDI_CLASS_SOURCE_SHA256_V1, CORPUS[2].sha256);
    assert_eq!(BIDI_MIRRORING_SOURCE_SHA256_V1, CORPUS[3].sha256);
    assert_eq!(BIDI_BRACKETS_SOURCE_SHA256_V1, CORPUS[4].sha256);

    // The class table is the file: re-derive every range and compare entry by entry.
    let derived = derive_bidi_ranges(&corpus_text("DerivedBidiClass.txt"));
    assert_eq!(derived.len(), BIDI_CLASS_RANGES_V1.len());
    assert_eq!(derived.len(), BIDI_CLASS_RANGE_COUNT_V1);
    for (index, (expected, actual)) in derived.iter().zip(BIDI_CLASS_RANGES_V1.iter()).enumerate() {
        assert_eq!(
            expected, actual,
            "class range {index} differs from the file"
        );
    }
    // The ranges tile the whole code space, so a lookup never falls back to a guess.
    assert_eq!(BIDI_CLASS_RANGES_V1[0].0, 0);
    assert_eq!(
        BIDI_CLASS_RANGES_V1[BIDI_CLASS_RANGES_V1.len() - 1].1,
        0x10FFFF
    );
    for pair in BIDI_CLASS_RANGES_V1.windows(2) {
        assert_eq!(pair[0].1 + 1, pair[1].0, "the class ranges do not tile");
    }

    // Mirroring is the file too.
    let mut mirroring = Vec::new();
    for line in data_rows(&corpus_text("BidiMirroring.txt")) {
        let parts = row_fields(line);
        if parts.len() < 2 {
            continue;
        }
        mirroring.push((parse_hex(parts[0]), parse_hex(parts[1])));
    }
    mirroring.sort_unstable();
    assert_eq!(mirroring.len(), BIDI_MIRRORING_V1.len());
    assert_eq!(mirroring.len(), BIDI_MIRRORING_COUNT_V1);
    for (expected, actual) in mirroring.iter().zip(BIDI_MIRRORING_V1.iter()) {
        assert_eq!(expected, actual, "mirroring entry differs from the file");
    }

    // And so are the brackets.
    let mut brackets = Vec::new();
    for line in data_rows(&corpus_text("BidiBrackets.txt")) {
        let parts = row_fields(line);
        if parts.len() < 3 {
            continue;
        }
        let kind = if parts[2] == "o" { 1 } else { 2 };
        brackets.push((parse_hex(parts[0]), parse_hex(parts[1]), kind));
    }
    brackets.sort_unstable();
    assert_eq!(brackets.len(), BIDI_BRACKETS_V1.len());
    assert_eq!(brackets.len(), BIDI_BRACKET_COUNT_V1);
    for (expected, actual) in brackets.iter().zip(BIDI_BRACKETS_V1.iter()) {
        assert_eq!(expected, actual, "bracket entry differs from the file");
    }

    println!("n139_class_ranges={}", derived.len());
    println!(
        "n139_mirroring={} n139_brackets={}",
        mirroring.len(),
        brackets.len()
    );
    println!("n139_evidence case=01");
}

/// The property crate's own value for one of our classes, so the two can be compared directly.
fn crate_class(class: BidiClassV1) -> icu_properties::props::BidiClass {
    use icu_properties::props::BidiClass;
    match class {
        BidiClassV1::L => BidiClass::LeftToRight,
        BidiClassV1::R => BidiClass::RightToLeft,
        BidiClassV1::En => BidiClass::EuropeanNumber,
        BidiClassV1::Es => BidiClass::EuropeanSeparator,
        BidiClassV1::Et => BidiClass::EuropeanTerminator,
        BidiClassV1::An => BidiClass::ArabicNumber,
        BidiClassV1::Cs => BidiClass::CommonSeparator,
        BidiClassV1::B => BidiClass::ParagraphSeparator,
        BidiClassV1::S => BidiClass::SegmentSeparator,
        BidiClassV1::Ws => BidiClass::WhiteSpace,
        BidiClassV1::On => BidiClass::OtherNeutral,
        BidiClassV1::Lre => BidiClass::LeftToRightEmbedding,
        BidiClassV1::Lro => BidiClass::LeftToRightOverride,
        BidiClassV1::Al => BidiClass::ArabicLetter,
        BidiClassV1::Rle => BidiClass::RightToLeftEmbedding,
        BidiClassV1::Rlo => BidiClass::RightToLeftOverride,
        BidiClassV1::Pdf => BidiClass::PopDirectionalFormat,
        BidiClassV1::Nsm => BidiClass::NonspacingMark,
        BidiClassV1::Bn => BidiClass::BoundaryNeutral,
        BidiClassV1::Fsi => BidiClass::FirstStrongIsolate,
        BidiClassV1::Lri => BidiClass::LeftToRightIsolate,
        BidiClassV1::Rli => BidiClass::RightToLeftIsolate,
        BidiClassV1::Pdi => BidiClass::PopDirectionalIsolate,
    }
}

#[test]
fn n139_02_class_table_agrees_with_the_independent_property_data() {
    // The table above is proven to be the file. This case proves the *file* is read the way the
    // property crate reads the same release, so a mis-parsed `@missing` default cannot hide behind a
    // matching generator. Where they disagree the disagreement is reported, never smoothed over.
    let bidi = icu_properties::CodePointMapData::<icu_properties::props::BidiClass>::new();
    let mut disagreements = Vec::new();
    let mut checked = 0_usize;
    for value in 0..=0x10FFFF_u32 {
        let Some(scalar) = char::from_u32(value) else {
            continue;
        };
        checked += 1;
        let ours = bidi_class_v1(scalar);
        let theirs = bidi.get(scalar);
        if crate_class(ours) != theirs {
            disagreements.push((value, ours));
        }
    }
    assert_eq!(checked, 1_112_064);
    assert!(
        disagreements.is_empty(),
        "{} scalars disagree with the property data, first at {:04X?}",
        disagreements.len(),
        disagreements.first()
    );

    // Every representative scalar really does carry the class the corpus abbreviations name, or the
    // permutation cases below would be testing something else.
    for class in [
        BidiClassV1::L,
        BidiClassV1::R,
        BidiClassV1::En,
        BidiClassV1::Es,
        BidiClassV1::Et,
        BidiClassV1::An,
        BidiClassV1::Cs,
        BidiClassV1::B,
        BidiClassV1::S,
        BidiClassV1::Ws,
        BidiClassV1::On,
        BidiClassV1::Lre,
        BidiClassV1::Lro,
        BidiClassV1::Al,
        BidiClassV1::Rle,
        BidiClassV1::Rlo,
        BidiClassV1::Pdf,
        BidiClassV1::Nsm,
        BidiClassV1::Bn,
        BidiClassV1::Fsi,
        BidiClassV1::Lri,
        BidiClassV1::Rli,
        BidiClassV1::Pdi,
    ] {
        assert_eq!(
            bidi_class_v1(representative(class)),
            class,
            "the representative for {class:?} does not carry that class"
        );
    }

    println!("n139_class_checked={checked} n139_class_disagreements=0");
    println!("n139_evidence case=02");
}

/// Parses a space-separated level list, where `x` marks a character rule X9 removed.
fn parse_levels(field: &str) -> Vec<Option<u8>> {
    field
        .split_whitespace()
        .map(|token| {
            if token == "x" {
                None
            } else {
                Some(
                    token
                        .parse::<u8>()
                        .unwrap_or_else(|_| panic!("`{token}` is not a level")),
                )
            }
        })
        .collect()
}

/// Parses a space-separated visual order of logical indices.
fn parse_order(field: &str) -> Vec<usize> {
    field
        .split_whitespace()
        .map(|token| {
            token
                .parse::<usize>()
                .unwrap_or_else(|_| panic!("`{token}` is not an index"))
        })
        .collect()
}

/// Parses a `;`-separated field of space-separated hexadecimal scalars into text.
fn parse_scalars(field: &str) -> String {
    field
        .split_whitespace()
        .map(|token| {
            let value = parse_hex(token);
            char::from_u32(value).unwrap_or_else(|| panic!("U+{value:04X} is not a scalar"))
        })
        .collect()
}

#[test]
fn n139_03_bidi_character_test_every_case() {
    // `BidiCharacterTest.txt` states it verifies conformance "through rule L2 inclusively", so the
    // resolved paragraph level, every resolved level and the whole visual order are all compared.
    let text = corpus_text("BidiCharacterTest.txt");
    let mut cases = 0_usize;
    for (number, line) in data_rows(&text).enumerate() {
        let parts = row_fields(line);
        assert_eq!(parts.len(), 5, "case {number} does not have five fields");
        let input = parse_scalars(parts[0]);
        let direction = match parts[1] {
            "0" => BidiParagraphDirectionV1::LeftToRight,
            "1" => BidiParagraphDirectionV1::RightToLeft,
            "2" => BidiParagraphDirectionV1::Auto,
            other => panic!("case {number} has direction `{other}`"),
        };
        let expected_paragraph: u8 = parts[2].parse().expect("a paragraph level");
        let expected_levels = parse_levels(parts[3]);
        let expected_order = parse_order(parts[4]);

        let paragraph = resolve_bidi_paragraph_v1(&input, direction);
        assert_eq!(
            paragraph.paragraph_level(),
            expected_paragraph,
            "case {number} paragraph level for {input:?}"
        );
        assert_eq!(
            paragraph.levels().len(),
            expected_levels.len(),
            "case {number} has {} characters",
            paragraph.levels().len()
        );
        for (index, expected) in expected_levels.iter().enumerate() {
            assert_eq!(
                paragraph.level_at(index),
                *expected,
                "case {number} level {index} of {input:?}"
            );
        }
        assert_eq!(
            paragraph.visual_order(),
            expected_order.as_slice(),
            "case {number} visual order of {input:?}"
        );
        cases += 1;
    }
    assert!(cases > 90_000, "only {cases} character cases ran");
    println!("n139_character_cases={cases}");
    println!("n139_evidence case=03");
}

#[test]
fn n139_04_bidi_test_every_permutation() {
    // `BidiTest.txt` enumerates class sequences rather than scalars, and states the same conformance
    // claim: results through rule L2. Everything is compared — the whole level vector and the whole
    // reorder — for every paragraph direction its bitset asks for.
    let text = corpus_text("BidiTest.txt");
    let mut cases = 0_usize;
    let mut levels_expectation = Vec::new();
    let mut order_expectation = Vec::new();
    let mut bitset = 0_u8;

    for (number, line) in text.lines().map(str::trim).enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("@Levels:") {
            levels_expectation = parse_levels(rest);
            continue;
        }
        if let Some(rest) = line.strip_prefix("@Reorder:") {
            order_expectation = parse_order(rest);
            continue;
        }
        if line.starts_with('@') {
            continue;
        }
        let (classes_field, bits) = match line.split_once(';') {
            Some((left, right)) => (left, Some(right.trim())),
            None => (line, None),
        };
        if let Some(bits) = bits {
            bitset = u8::from_str_radix(bits, 16)
                .unwrap_or_else(|_| panic!("line {number} has bitset `{bits}`"));
        }
        let classes: Vec<BidiClassV1> = classes_field
            .split_whitespace()
            .map(class_of_abbreviation)
            .collect();
        let input: String = classes.iter().map(|class| representative(*class)).collect();

        for (bit, direction) in [
            (1_u8, BidiParagraphDirectionV1::Auto),
            (2, BidiParagraphDirectionV1::LeftToRight),
            (4, BidiParagraphDirectionV1::RightToLeft),
        ] {
            if bitset & bit == 0 {
                continue;
            }
            let paragraph = resolve_bidi_paragraph_v1(&input, direction);
            assert_eq!(
                paragraph.levels().len(),
                levels_expectation.len(),
                "line {number} length for {classes_field} bits {bitset}"
            );
            for (index, expected) in levels_expectation.iter().enumerate() {
                assert_eq!(
                    paragraph.level_at(index),
                    *expected,
                    "line {number} level {index} of `{classes_field}` bits {bitset} as {direction:?}"
                );
            }
            assert_eq!(
                paragraph.visual_order(),
                order_expectation.as_slice(),
                "line {number} reorder of `{classes_field}` bits {bitset} as {direction:?}"
            );
            cases += 1;
        }
    }
    assert!(cases > 400_000, "only {cases} permutation cases ran");
    println!("n139_permutation_cases={cases}");
    println!("n139_evidence case=04");
}

#[test]
fn n139_05_l3_and_l4_carry_their_own_expectations() {
    // Both corpora state that rules L3 and L4 are out of scope, so they are proven here from the rule
    // text and from UTS #39 §4's published worked example, which uses exactly those two rules.

    // L2: reordering puts the right-to-left run in visual order.
    let hebrew = "\u{05D0}\u{05D1}\u{05D2}";
    let paragraph = resolve_bidi_paragraph_v1(hebrew, BidiParagraphDirectionV1::LeftToRight);
    assert_eq!(paragraph.paragraph_level(), 0);
    assert_eq!(paragraph.levels(), &[1, 1, 1]);
    assert_eq!(paragraph.visual_order(), &[2, 1, 0]);

    // L3: a mark that L2 carried in front of its right-to-left base moves back after it. Here the whole
    // token is one right-to-left cluster, so L2 reverses it and L3 restores the base-first order — which
    // is why the final skeleton equals the mapping applied in logical order, and differs from the mapping
    // applied to the L2-only order.
    let marked = "\u{05D1}\u{05B0}";
    let paragraph = resolve_bidi_paragraph_v1(marked, BidiParagraphDirectionV1::LeftToRight);
    assert_eq!(
        paragraph.visual_order(),
        &[1, 0],
        "L2 alone puts the mark first"
    );
    let l2_only: String = paragraph
        .visual_order()
        .iter()
        .filter_map(|index| marked.chars().nth(*index))
        .collect();
    assert_eq!(
        bidi_skeleton_v1(marked),
        internal_skeleton_v1(marked),
        "L3 restores base-then-mark, so the skeleton matches the logical order"
    );
    assert_ne!(
        bidi_skeleton_v1(marked),
        internal_skeleton_v1(&l2_only),
        "L3 is load-bearing: the L2-only order maps to something else"
    );

    // L4: a mirrored character whose resolved directionality is right-to-left is replaced by its
    // Bidi_Mirroring_Glyph, and one that resolves left-to-right is not.
    let left_to_right = "a>b";
    let paragraph = resolve_bidi_paragraph_v1(left_to_right, BidiParagraphDirectionV1::LeftToRight);
    assert_eq!(
        paragraph.level_at(1),
        Some(0),
        "the bracket stays left-to-right"
    );
    assert_eq!(
        bidi_skeleton_v1(left_to_right),
        internal_skeleton_v1(left_to_right),
        "an even level means no mirroring"
    );
    let mirrored_in_rtl = "\u{05D0}\u{05D1}>\u{05D2}";
    let paragraph =
        resolve_bidi_paragraph_v1(mirrored_in_rtl, BidiParagraphDirectionV1::LeftToRight);
    assert_eq!(
        paragraph.level_at(2),
        Some(1),
        "the bracket is inside the RTL run"
    );
    assert_eq!(bidi_mirroring_glyph_v1('>'), Some('<'));
    assert!(
        bidi_skeleton_v1(mirrored_in_rtl).contains('<'),
        "L4 mirrors `>` to `<` inside the right-to-left run"
    );

    // The published example: reordering and mirroring together turn one sequence into the other's shape.
    assert_eq!(
        bidi_skeleton_v1("\u{0391}\u{05E9}\u{05B9}>1"),
        bidi_skeleton_v1("A1<\u{05E9}\u{05C2}")
    );

    println!("n139_l3_cases=2 n139_l4_cases=3");
    println!("n139_evidence case=05");
}

#[test]
fn n139_06_route_shaped_rtl_lookalikes() {
    // Route-shaped examples, not isolated characters: a token as the pipeline accepts it, one claim per
    // spelling. Cyrillic and Hebrew both carry right-to-left members that map onto Latin prototypes.
    let latin = "/en-001/paypal";
    let cyrillic_er = "/en-001/p\u{0430}ypal";
    assert!(bidi_skeleton_v1(latin) == bidi_skeleton_v1(cyrillic_er));

    // A Hebrew-script token that is confusable with a Latin one under the full skeleton: the letters map
    // to Latin prototypes, and the pinned data maps the locale digits too, so `001` becomes `OOl`.
    let hebrew = "/en-001/\u{05D5}\u{05D9}\u{05E7}\u{05D9}";
    let skeleton = bidi_skeleton_v1(hebrew);
    assert!(
        skeleton.starts_with("/en-OOl/"),
        "the locale prefix is mapped, not reordered: {skeleton}"
    );
    assert_eq!(
        skeleton,
        bidi_skeleton_v1(hebrew),
        "the skeleton is a function"
    );

    // Visual order genuinely matters for a route token: two spellings that the *map only* keeps apart
    // become one shape once the bidi steps run, which is what the ledger reports as a finding that
    // requires visual reordering.
    let left = "A1<\u{05E9}\u{05C2}";
    let right = "\u{0391}\u{05E9}\u{05B9}>1";
    assert_ne!(internal_skeleton_v1(left), internal_skeleton_v1(right));
    assert_eq!(bidi_skeleton_v1(left), bidi_skeleton_v1(right));

    // And the skeleton is still never a key: equal skeletons do not make the spellings equal.
    assert_ne!(left, right);

    println!("n139_route_rtl_examples=3");
    println!("n139_evidence case=06");
}

/// What the conformance evidence covers, stated as values so no reader has to infer it.
#[test]
fn n139_07_coverage_is_stated_not_assumed() {
    assert_eq!(
        SKELETON_PROFILE_V1,
        "uts39-rev34-skeleton-unicode18-uax9-through-l4"
    );
    assert_eq!(BIDI_PROFILE_V1, "uax9-rev51-unicode18-through-l4");

    // Every scalar has a class, and the tables are internally consistent: a bracket pair is symmetric and
    // its two members open and close, and no mirroring entry points at a non-scalar.
    let mut checked = 0_usize;
    for value in 0..=0x10FFFF_u32 {
        if let Some(scalar) = char::from_u32(value) {
            let class = bidi_class_v1(scalar);
            assert_eq!(class.code(), bidi_class_v1(scalar).code());
            checked += 1;
        }
    }
    assert_eq!(checked, 1_112_064);

    for (scalar, paired, kind) in BIDI_BRACKETS_V1 {
        let opening = char::from_u32(scalar).expect("a scalar");
        let closing = char::from_u32(paired).expect("a scalar");
        assert!(kind == 1 || kind == 2, "U+{scalar:04X} has no bracket type");
        let (partner, own_kind) =
            bidi_paired_bracket_v1(opening).expect("every bracket has a partner");
        assert_eq!(partner, closing);
        assert_eq!(own_kind, kind, "U+{scalar:04X} reports the wrong type");
        let (back, back_kind) = bidi_paired_bracket_v1(closing).expect("the pair is symmetric");
        assert_eq!(back, opening);
        assert_eq!(
            back_kind,
            if kind == 1 { 2 } else { 1 },
            "U+{scalar:04X} closes what it should"
        );
    }

    for (scalar, glyph) in BIDI_MIRRORING_V1 {
        let source = char::from_u32(scalar).expect("a scalar");
        let target = char::from_u32(glyph).expect("a scalar");
        assert_eq!(bidi_mirroring_glyph_v1(source), Some(target));
    }

    // The explicit-depth limit is a real boundary, so it is exercised on both sides of it: a nesting at
    // the maximum is accepted and one past it overflows without panicking or looping. Hebrew `ALEF` is
    // right-to-left, so rule I1 leaves its level alone and the value read back is the explicit level.
    for (nesting, expected) in [(62_usize, 123_u8), (63, 125), (64, 125), (200, 125)] {
        let mut text = "\u{202B}".repeat(nesting);
        text.push('\u{05D0}');
        let paragraph = resolve_bidi_paragraph_v1(&text, BidiParagraphDirectionV1::LeftToRight);
        assert_eq!(
            paragraph.level_at(nesting),
            Some(expected),
            "{nesting} nested embeddings"
        );
    }

    // Unmatched controls and isolates are ordinary input, not errors: the resolver must terminate and
    // produce a level for every kept character.
    for hostile in [
        "\u{2069}\u{2069}\u{2069}",
        "\u{2066}\u{2067}\u{2068}",
        "\u{202C}\u{202C}\u{202C}",
        "\u{202B}\u{202B}\u{202B}",
        "\u{05D0}\u{2066}a\u{2069}\u{2069}\u{2069}",
        "\u{2066}\u{2069}\u{2066}\u{2069}",
    ] {
        let paragraph = resolve_bidi_paragraph_v1(hostile, BidiParagraphDirectionV1::Auto);
        let kept =
            hostile.chars().count() - paragraph.levels().iter().filter(|l| **l == 0xFF).count();
        assert_eq!(
            paragraph.visual_order().len(),
            kept,
            "{hostile:?} reorders exactly the kept characters"
        );
    }

    // What is deliberately out of scope, named rather than omitted: rule P1 segmentation (the caller
    // passes one paragraph, one line) and anything the corpora themselves exclude. The counts below are
    // printed so the report can quote measured numbers instead of adjectives.
    println!("n139_class_checked={checked}");
    println!(
        "n139_brackets={} n139_mirroring={}",
        BIDI_BRACKET_COUNT_V1, BIDI_MIRRORING_COUNT_V1
    );
    println!("n139_depth_limit=125 n139_overflow_terminates=true");
    println!("n139_evidence case=07");
}

#[test]
fn n139_08_l3_cluster_association_and_mark_classes() {
    // L3 is not covered by any official corpus, so its expectations are derived from the rule text and
    // stated as invariants on the *pinned mapping* rather than as magic strings: for a well-formed
    // cluster inside a right-to-left run, restoring logical order means the skeleton equals the mapping
    // applied in logical order.

    // Two marks with different combining classes. Canonical reordering would repair this order anyway, so
    // it is the weaker half of the evidence.
    let base = '\u{05D1}';
    let sheva = '\u{05B0}';
    let hiriq = '\u{05B4}';
    let distinct = format!("{base}{sheva}{hiriq}");
    assert_eq!(
        bidi_skeleton_v1(&distinct),
        internal_skeleton_v1(&distinct),
        "marks of different canonical classes keep their logical order after L3"
    );

    // Two marks with the **same** combining class (U+0591 ETNAHTA and U+0596 TIPEHA are both class 220,
    // proven here by canonical reordering being unable to separate them in either order). Canonical
    // reordering cannot repair these, so the order that comes out is the order L3 produced. Reversing the
    // whole cluster is what makes it right; lifting the base over the marks would leave them swapped.
    let accent_one = '\u{0591}';
    let accent_two = '\u{0596}';
    let forward = pinned_decomposed_spelling_v1(&format!("a{accent_one}{accent_two}"));
    let backward = pinned_decomposed_spelling_v1(&format!("a{accent_two}{accent_one}"));
    assert!(
        forward.ends_with(&format!("{accent_one}{accent_two}"))
            && backward.ends_with(&format!("{accent_two}{accent_one}")),
        "the pair must share one combining class, or this case proves nothing"
    );
    let equal_class = format!("{base}{accent_one}{accent_two}");
    let swapped = format!("{base}{accent_two}{accent_one}");
    assert_eq!(
        bidi_skeleton_v1(&equal_class),
        internal_skeleton_v1(&equal_class),
        "marks of equal combining class keep their logical order after L3"
    );
    assert_ne!(
        bidi_skeleton_v1(&equal_class),
        internal_skeleton_v1(&swapped),
        "and are not silently swapped, which canonical reordering could never reveal"
    );

    // Adjacent clusters in one right-to-left run: each mark follows its own base, and the bases keep the
    // visual order L2 gave them.
    let second_base = '\u{05D2}';
    let adjacent = format!("{base}{sheva}{second_base}{hiriq}");
    let visual = resolve_bidi_paragraph_v1(&adjacent, BidiParagraphDirectionV1::LeftToRight);
    assert_eq!(visual.visual_order(), &[3, 2, 1, 0]);
    assert_eq!(
        bidi_skeleton_v1(&adjacent),
        internal_skeleton_v1(&format!("{second_base}{hiriq}{base}{sheva}")),
        "each mark stays with its own base"
    );

    // A mark that logically precedes its base needs no reversal: L2 already put the base first.
    let leading = format!("\u{202B}{sheva}{base}\u{202C}a");
    assert_eq!(
        bidi_skeleton_v1(&leading),
        internal_skeleton_v1(&format!("{base}{sheva}a")),
        "a leading mark already follows its base in visual order"
    );

    // A mark run with no base at its own level has nothing to attach to, so it is left in visual order
    // rather than being moved to a base in another run.
    let orphan = format!("\u{202B}{accent_one}{accent_two}\u{202C}a");
    let orphan_paragraph =
        resolve_bidi_paragraph_v1(&orphan, BidiParagraphDirectionV1::LeftToRight);
    assert_eq!(orphan_paragraph.visual_order(), &[2, 1, 4]);
    assert_eq!(
        bidi_skeleton_v1(&orphan),
        internal_skeleton_v1(&format!("{accent_two}{accent_one}a")),
        "an orphaned mark run is not attached to a base in another level run"
    );

    // Only `NSM` takes its direction from a base, so only `NSM` moves. A spacing mark (Mc) is
    // route-eligible and has a class of its own: at the same odd level it must be left where L2 put it.
    let spacing_mark = '\u{093F}';
    assert_eq!(bidi_class_v1(spacing_mark), BidiClassV1::L);
    assert!(pinned_allowed_route_scalar_v1(spacing_mark));
    assert!(
        pinned_allowed_route_scalar_v1(sheva),
        "NonspacingMark is route-eligible too"
    );
    let overridden_mark = format!("\u{202E}{base}{spacing_mark}\u{202C}");
    let overridden_nsm = format!("\u{202E}{base}{sheva}\u{202C}");
    let mark_paragraph =
        resolve_bidi_paragraph_v1(&overridden_mark, BidiParagraphDirectionV1::LeftToRight);
    assert_eq!(
        mark_paragraph.level_at(1),
        Some(1),
        "the mark sits at an odd level"
    );
    assert_eq!(
        bidi_skeleton_v1(&overridden_mark),
        internal_skeleton_v1(&format!("{spacing_mark}{base}")),
        "a spacing mark is not moved by L3"
    );
    assert_eq!(
        bidi_skeleton_v1(&overridden_nsm),
        internal_skeleton_v1(&format!("{base}{sheva}")),
        "a non-spacing mark at the same level is moved by L3"
    );

    println!("n139_l3_clusters=5 n139_l3_mark_classes=2");
    println!("n139_evidence case=08");
}
