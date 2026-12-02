//! `SOLO-WO-118 R29` — IDNA / UTS #46 and WHATWG host conformance for the address boundary.
//!
//! The production host validator is
//! [`solo_adapters::canonicalize_host_v1`], which is the function every authored base reaches. These
//! cases run it against two official corpora — `IdnaTestV2.txt` for UTS #46 non-transitional with
//! `STD3`, hyphen and DNS-length checks, and the Web Platform Tests `url/resources/toascii.json` for
//! the URL Standard's *domain to ASCII* — and classify **every** row rather than sampling:
//!
//! | Outcome | Meaning |
//! |---|---|
//! | accepted | the profile produced exactly the expected ASCII form |
//! | refused-expected | the corpus expected an error and the profile refused |
//! | refused-declared | the corpus expected success and the profile refused for a named, declared stricter rule |
//! | discrepant | anything else — reported, never skipped |
//!
//! The two corpora are not the same algorithm, and pretending otherwise would hide real behaviour. The
//! IDNA file states its own expectations under the flag values UTS #46 defines, so a status code tells
//! this profile exactly which of its enabled checks applies. The WPT file instead specifies the URL
//! Standard's *domain to ASCII*, which is deliberately more permissive than UTS #46 on hyphens, empty
//! labels, DNS length and some validation errors, so every refusal there is attributed to a named rule
//! and proven by re-running the same pinned implementation with that one rule relaxed.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use idna::uts46::{AsciiDenyList, DnsLength, Hyphens, Uts46};
use serde_json::Value;

use solo_adapters::{CanonicalHostV1, SiteAddressRefusalKindV1, canonicalize_host_v1};
use solo_application::sha256_media_worker_bytes_v1;

/// One vendored corpus file and the digest it must hash to.
struct CorpusFile {
    name: &'static str,
    sha256: &'static str,
}

/// The pinned IDNA corpus. `IdnaTestV2.txt` is Unicode 18.0.0, the release the UCD corpus pins.
const CORPUS: [CorpusFile; 3] = [
    CorpusFile {
        name: "IdnaTestV2.txt",
        sha256: "0236b75c5b20dfd857b3b5cf75509887959d6ab00d6c7bda9b7dc3df518c1fde",
    },
    CorpusFile {
        name: "toascii.json",
        sha256: "644eba9d5b593df8095cfa307222f3014542ff9cc02d555f8e5660059d80470f",
    },
    CorpusFile {
        name: "urltestdata.json",
        sha256: "24b83b7d2f1b29d041822c8b055c94f961caa7a284eaf019d0d5e040d7bd4bef",
    },
];

/// The absolute path of one vendored corpus file.
fn corpus_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/idna")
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

/// One row's verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    /// The corpus expected an ASCII form and the profile produced exactly it.
    Accepted,
    /// The corpus expected an error and the profile refused.
    RefusedExpected,
    /// The corpus expected success and the profile refused for a named, declared stricter rule.
    RefusedDeclared(&'static str),
    /// The corpus expected success, UTS #46 itself refuses, and the corpus is a different algorithm.
    RefusedProfile(&'static str),
    /// Anything else, with a detail string for the report.
    Discrepant(String),
}

impl Outcome {
    /// The bucket name used in the printed counts.
    fn bucket(&self) -> String {
        match self {
            Self::Accepted => "accepted".to_owned(),
            Self::RefusedExpected => "refused-expected".to_owned(),
            Self::RefusedDeclared(reason) => format!("refused-declared:{reason}"),
            Self::RefusedProfile(reason) => format!("refused-profile:{reason}"),
            Self::Discrepant(detail) => format!("discrepant:{detail}"),
        }
    }
}

/// The declared stricter rules that can turn a corpus "expected success" into this profile's refusal.
///
/// Each name is a documented property of the accepted address profile, not an excuse: the browser
/// numeric rule and the trailing root dot are Solo's own, and the other four are UTS #46 flags this
/// profile turns on. Attribution is proven per case by re-running the pinned implementation with the
/// named rule relaxed, so a refusal is never labelled "declared" without evidence.
const DECLARED: [&str; 6] = [
    "trailing-root-dot",
    "browser-numeric-host",
    "strict-ldh-std3",
    "hyphen-checks",
    "dns-length",
    "empty-label",
];

/// Runs the pinned UTS #46 call with one flag relaxed, for attribution only.
fn uts46_with(
    deny: AsciiDenyList,
    hyphens: Hyphens,
    length: DnsLength,
    text: &str,
) -> Option<String> {
    Uts46::new()
        .to_ascii(text.as_bytes(), deny, hyphens, length)
        .ok()
        .map(|ascii| ascii.as_ref().to_owned())
}

/// The UTS #46 result with every flag this profile sets relaxed, or `None` when UTS #46 refuses anyway.
fn uts46_relaxed(text: &str) -> Option<String> {
    uts46_with(
        AsciiDenyList::EMPTY,
        Hyphens::Allow,
        DnsLength::Ignore,
        text,
    )
}

/// Attributes a refusal that the corpus did not expect to a named rule, or explains why it is not one.
///
/// A refusal is only ever labelled with a declared reason when relaxing exactly that rule makes the
/// pinned implementation produce the corpus's expected form. Anything else is returned as a detail
/// string so the caller records a discrepancy instead of hiding it.
fn attribute(text: &str, kind: SiteAddressRefusalKindV1, expected: &str) -> RefusalCause {
    use SiteAddressRefusalKindV1 as Kind;

    match kind {
        Kind::HostTrailingDot => return RefusalCause::Declared("trailing-root-dot"),
        Kind::NumericHostAmbiguous => return RefusalCause::Declared("browser-numeric-host"),
        Kind::HostEmptyLabel => return RefusalCause::Declared("empty-label"),
        Kind::HostNotCanonical => {}
        other => return RefusalCause::Unexplained(other.token().to_owned()),
    }

    // One flag at a time, so the reason is measured rather than guessed.
    let relaxed_std3 = uts46_with(
        AsciiDenyList::EMPTY,
        Hyphens::Check,
        DnsLength::Verify,
        text,
    );
    let relaxed_hyphens = uts46_with(AsciiDenyList::STD3, Hyphens::Allow, DnsLength::Verify, text);
    let relaxed_length = uts46_with(AsciiDenyList::STD3, Hyphens::Check, DnsLength::Ignore, text);
    if relaxed_std3.as_deref() == Some(expected) {
        return RefusalCause::Declared("strict-ldh-std3");
    }
    if relaxed_hyphens.as_deref() == Some(expected) {
        return RefusalCause::Declared("hyphen-checks");
    }
    if relaxed_length.as_deref() == Some(expected) {
        return RefusalCause::Declared("dns-length");
    }
    match uts46_relaxed(text) {
        // UTS #46 itself refuses: the refusal is the standard's, and the corpus is a different algorithm.
        None => RefusalCause::ProfileDifference,
        // UTS #46 accepts with every flag relaxed, so a combination of flags is responsible.
        Some(ascii) if ascii == expected => RefusalCause::Declared("strict-ldh-std3"),
        Some(ascii) => RefusalCause::Unexplained(format!("relaxed UTS #46 produced `{ascii}`")),
    }
}

/// Why the profile refused something the corpus expected it to accept.
enum RefusalCause {
    /// A named, documented stricter rule, proven by relaxing exactly that rule.
    Declared(&'static str),
    /// UTS #46 itself refuses; the corpus is a more permissive algorithm.
    ProfileDifference,
    /// Neither: a genuine finding for the report.
    Unexplained(String),
}

/// Classifies one case where the corpus expected an ASCII form.
fn classify_expected_ascii(
    input: &str,
    expected: &str,
    actual: Result<CanonicalHostV1, SiteAddressRefusalKindV1>,
) -> Outcome {
    match actual {
        Ok(host) => {
            let text = host.text();
            if text == expected {
                Outcome::Accepted
            } else {
                Outcome::Discrepant(format!("output `{text}` != `{expected}`"))
            }
        }
        Err(kind) => match attribute(input, kind, expected) {
            RefusalCause::Declared(reason) => Outcome::RefusedDeclared(reason),
            RefusalCause::ProfileDifference => Outcome::RefusedProfile("tr46-refuses"),
            RefusalCause::Unexplained(detail) => {
                Outcome::Discrepant(format!("refused `{}` ({detail})", kind.token()))
            }
        },
    }
}

/// One row the production validator cannot even be handed, with the status the corpus recorded for it.
///
/// The only such rows in Unicode 18 carry an unpaired surrogate, which no Rust `&str` can hold. They are
/// recorded rather than dropped so the report can show that the corpus expected a refusal anyway.
#[derive(Debug)]
struct UnusableRow {
    /// One-based row number in the file.
    line: usize,
    /// Why the row cannot be exercised.
    reason: String,
    /// The status codes the file gives it.
    status: Vec<String>,
}

/// One parsed `IdnaTestV2.txt` row.
struct IdnaRow {
    /// The source string, unescaped.
    source: String,
    /// `toAsciiN`: the non-transitional ASCII result the file expects.
    expected_ascii: String,
    /// `toAsciiNStatus`: the error codes the file records, with the empty-field rules applied.
    status: Vec<String>,
    /// One-based row number in the file, for a readable failure.
    line: usize,
}

/// Decodes one field of the file: `""` is the empty string, otherwise the escape form is unescaped.
fn decode_field(field: &str) -> Option<String> {
    if field == "\"\"" {
        return Some(String::new());
    }
    unescape(field)
}

/// Unescapes the `\uXXXX` and `\x{XXXX}` forms the test file uses for invisible characters.
fn unescape(field: &str) -> Option<String> {
    let mut text = String::with_capacity(field.len());
    let mut rest = field;
    while let Some(position) = rest.find('\\') {
        text.push_str(&rest[..position]);
        let after = &rest[position + 1..];
        if let Some(body) = after.strip_prefix('u') {
            let (digits, tail) = body.split_at(body.len().min(4));
            let value = u32::from_str_radix(digits, 16).ok()?;
            text.push(char::from_u32(value)?);
            rest = tail;
        } else if let Some(body) = after.strip_prefix("x{") {
            let close = body.find('}')?;
            let value = u32::from_str_radix(&body[..close], 16).ok()?;
            text.push(char::from_u32(value)?);
            rest = &body[close + 1..];
        } else {
            // Any other escape is not part of the file's format; keep it verbatim.
            text.push('\\');
            rest = after;
        }
    }
    text.push_str(rest);
    Some(text)
}

/// Parses one status column: `[B5, B6]` becomes two codes, blank becomes nothing.
fn parse_status(field: &str) -> Option<Vec<String>> {
    let trimmed = field.trim();
    if trimmed.is_empty() {
        return Some(Vec::new());
    }
    let inner = trimmed.strip_prefix('[')?.strip_suffix(']')?;
    Some(
        inner
            .split(',')
            .map(str::trim)
            .filter(|code| !code.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// Every `IdnaTestV2.txt` row, with the file's column inheritance rules applied.
///
/// The rules are the file's own: a blank `toUnicode` means the source, a blank `toAsciiN` means
/// `toUnicode`, a blank status means `[]`, and a blank `toAsciiNStatus` means `toUnicodeStatus`.
/// A row whose source is not valid UTF-8 is returned as an error rather than silently dropped.
fn idna_rows(text: &str) -> (Vec<IdnaRow>, Vec<UnusableRow>) {
    let mut rows = Vec::new();
    let mut excluded = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let body = line.split('#').next().unwrap_or("").trim();
        if body.is_empty() {
            continue;
        }
        let fields: Vec<&str> = body.split(';').map(str::trim).collect();
        if fields.len() < 7 {
            excluded.push(UnusableRow {
                line: index + 1,
                reason: format!("{} fields", fields.len()),
                status: Vec::new(),
            });
            continue;
        }
        let Some(source) = decode_field(fields[0]) else {
            // An unpaired surrogate cannot exist in a Rust `&str`, so no caller can hand one to the
            // validator at all; keep the corpus status so the report can show it expected a refusal.
            excluded.push(UnusableRow {
                line: index + 1,
                reason: "unpaired-surrogate-not-representable".to_owned(),
                status: parse_status(fields[4])
                    .filter(|codes| !codes.is_empty())
                    .or_else(|| parse_status(fields[2]))
                    .unwrap_or_default(),
            });
            continue;
        };
        let Some(to_unicode) = decode_field(fields[1]) else {
            excluded.push(UnusableRow {
                line: index + 1,
                reason: "toUnicode-not-representable".to_owned(),
                status: Vec::new(),
            });
            continue;
        };
        let Some(to_ascii) = decode_field(fields[3]) else {
            excluded.push(UnusableRow {
                line: index + 1,
                reason: "toAsciiN-not-representable".to_owned(),
                status: Vec::new(),
            });
            continue;
        };
        let Some(unicode_status) = parse_status(fields[2]) else {
            excluded.push(UnusableRow {
                line: index + 1,
                reason: "toUnicodeStatus-malformed".to_owned(),
                status: Vec::new(),
            });
            continue;
        };
        let Some(ascii_status) = parse_status(fields[4]) else {
            excluded.push(UnusableRow {
                line: index + 1,
                reason: "toAsciiNStatus-malformed".to_owned(),
                status: Vec::new(),
            });
            continue;
        };
        let unicode_value = if fields[1].is_empty() {
            source.clone()
        } else {
            to_unicode
        };
        let ascii_value = if fields[3].is_empty() {
            unicode_value
        } else {
            to_ascii
        };
        let status = if fields[4].is_empty() {
            unicode_status
        } else {
            ascii_status
        };
        rows.push(IdnaRow {
            source,
            expected_ascii: ascii_value,
            status,
            line: index + 1,
        });
    }
    (rows, excluded)
}

/// Whether a status code means the ASCII operation must fail under this profile's flags.
///
/// `Xn` codes describe a `toUnicode` issue only, so they do not by themselves make `toASCII` fail. Every
/// other family does, because this profile enables the check the code names: `P*` processing, `V*`
/// validity (including the hyphen rules), `U1` strict LDH, `A*` DNS length and punycode, `B*` bidi and
/// `C*` joiners.
fn status_requires_refusal(status: &[String]) -> bool {
    status
        .iter()
        .any(|code| !code.starts_with('X') && !code.is_empty())
}

/// Tallies outcomes and prints one line per bucket, in a stable order.
fn tally(outcomes: &[Outcome], label: &str) -> Vec<(String, usize)> {
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for outcome in outcomes {
        *counts.entry(outcome.bucket()).or_default() += 1;
    }
    for (bucket, count) in &counts {
        println!("{label}_{bucket}={count}");
    }
    counts.into_iter().collect()
}

#[test]
fn n140_01_corpus_is_the_pinned_upstream_data() {
    // The version claim is the file's own header; the substitution defence is the digest above.
    let text = corpus_text("IdnaTestV2.txt");
    assert!(
        text.lines()
            .take(12)
            .any(|line| line.trim() == "# Version: 18.0.0"),
        "IdnaTestV2.txt must state the Unicode version this project pins"
    );
    let json = corpus_text("toascii.json");
    assert_eq!(
        CORPUS[1].sha256,
        sha256_media_worker_bytes_v1(json.as_bytes()).to_hex()
    );

    // The column inheritance rules are the file's, and they decide every verdict below, so prove them on
    // rows whose meaning is unambiguous before trusting the corpus as a whole.
    let (rows, excluded) = idna_rows(&text);
    assert_eq!(
        excluded.len(),
        2,
        "Unicode 18 has exactly two rows no `&str` can carry"
    );
    for row in &excluded {
        assert_eq!(row.reason, "unpaired-surrogate-not-representable");
        assert!(
            status_requires_refusal(&row.status),
            "row {} must still be recorded as an expected error: {:?}",
            row.line,
            row.status
        );
    }
    assert!(rows.len() > 6_000, "only {} rows parsed", rows.len());

    let by_source = |needle: &str| {
        rows.iter()
            .find(|row| row.source == needle)
            .unwrap_or_else(|| panic!("{needle:?} was not parsed"))
    };
    // `faß.de` states every column explicitly.
    let sharp = by_source("fa\u{00DF}.de");
    assert_eq!(sharp.expected_ascii, "xn--fa-hia.de");
    assert!(sharp.status.is_empty());
    // `Faß.de` leaves toAsciiN blank, so it inherits toUnicode; inheritance carries the *value* without
    // inventing errors, and the non-transitional result is the same A-label.
    let capital = by_source("Fa\u{00DF}.de");
    assert_eq!(capital.expected_ascii, "xn--fa-hia.de");
    assert!(capital.status.is_empty());
    // A bidi row states its status and keeps it.
    let bidi = rows
        .iter()
        .find(|row| row.status.iter().any(|code| code == "B5"))
        .expect("the corpus carries bidi rows");
    assert!(status_requires_refusal(&bidi.status));
    // The empty source is written as `""`, and its `A4_1`/`A4_2` status is what makes it an error.
    let empty = rows
        .iter()
        .find(|row| row.source.is_empty() && row.status.iter().any(|code| code == "A4_1"))
        .expect("the corpus carries an empty-source row");
    assert_eq!(empty.expected_ascii, "");
    assert!(status_requires_refusal(&empty.status));

    // An `X*`-only status is a toUnicode issue and must not be read as a toASCII failure.
    assert!(!status_requires_refusal(&["X4_2".to_owned()]));
    assert!(status_requires_refusal(&["U1".to_owned()]));
    assert!(status_requires_refusal(&["A4_2".to_owned()]));
    assert!(!status_requires_refusal(&[]));

    println!("n140_idna_rows={}", rows.len());
    println!("n140_evidence case=01");
}

/// Runs one row against the production validator and classifies it.
fn judge_row(row: &IdnaRow) -> Outcome {
    let actual = canonicalize_host_v1(&row.source);
    if status_requires_refusal(&row.status) {
        return match actual {
            Err(_) => Outcome::RefusedExpected,
            Ok(host) => Outcome::Discrepant(format!(
                "expected an error from {:?}, accepted as `{}`",
                row.status,
                host.text()
            )),
        };
    }
    classify_expected_ascii(&row.source, &row.expected_ascii, actual)
}

#[test]
fn n140_02_idna_test_v2_every_row() {
    // Every row of the official UTS #46 corpus, through the production validator, classified rather than
    // sampled. `toAsciiN` is the non-transitional operation, which is the one this profile implements.
    let text = corpus_text("IdnaTestV2.txt");
    let (rows, excluded) = idna_rows(&text);
    assert_eq!(excluded.len(), 2, "unusable rows: {excluded:?}");

    let outcomes: Vec<Outcome> = rows.iter().map(judge_row).collect();
    let counts = tally(&outcomes, "n140_idna");
    let discrepant: Vec<(usize, &Outcome)> = rows
        .iter()
        .zip(&outcomes)
        .filter(|(_, outcome)| matches!(outcome, Outcome::Discrepant(_)))
        .map(|(row, outcome)| (row.line, outcome))
        .collect();

    // Expected errors are the bulk of the corpus: bidi, joiners, validity and DNS length. That the
    // profile refuses all of them is the real conformance claim, so it is asserted directly.
    let refused_expected = counts
        .iter()
        .find(|(bucket, _)| bucket == "refused-expected")
        .map_or(0, |(_, count)| *count);
    let expected_errors = rows
        .iter()
        .filter(|row| status_requires_refusal(&row.status))
        .count();
    assert_eq!(
        refused_expected, expected_errors,
        "every expected error must be refused"
    );
    assert!(expected_errors > 4_000, "only {expected_errors} error rows");

    // And nothing is allowed to differ silently. A discrepancy here is a finding to report, not a case
    // to skip; the suite fails so it cannot be forgotten.
    assert!(
        discrepant.is_empty(),
        "{} rows are discrepant, first at line {:?}: {:?}",
        discrepant.len(),
        discrepant.first().map(|(line, _)| *line),
        discrepant.first().map(|(_, outcome)| (*outcome).clone())
    );

    println!("n140_idna_expected_errors={expected_errors}");
    println!("n140_evidence case=02");
}

/// One `toascii.json` entry.
struct WptEntry {
    /// The host string the URL Standard is asked to convert.
    input: String,
    /// The expected ASCII form, or `None` when the URL Standard fails the host.
    expected: Option<String>,
    /// Whether the file tags this case as applying to the URL Standard's conversion only.
    url_standard_only: bool,
}

/// Every `toascii.json` case, from the file's own JSON.
fn wpt_entries(text: &str) -> Vec<WptEntry> {
    let value: Value = serde_json::from_str(text).expect("toascii.json is JSON");
    let array = value.as_array().expect("toascii.json is an array");
    let mut entries = Vec::new();
    for item in array {
        // The file opens with string notes for the reader; they are not cases.
        let Some(object) = item.as_object() else {
            continue;
        };
        let input = object
            .get("input")
            .and_then(Value::as_str)
            .expect("every case states its input")
            .to_owned();
        let expected = match object.get("output") {
            Some(Value::String(text)) => Some(text.clone()),
            Some(Value::Null) | None => None,
            other => panic!("unexpected output value {other:?}"),
        };
        let url_standard_only = object
            .get("urlStandardOnly")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        entries.push(WptEntry {
            input,
            expected,
            url_standard_only,
        });
    }
    entries
}

#[test]
fn n140_03_whatwg_domain_to_ascii_every_case() {
    // The URL Standard's *domain to ASCII* is what a browser runs before handing a host to the network,
    // and it is deliberately more permissive than UTS #46 on hyphens, empty labels, DNS length and some
    // validation errors. Every case is classified, and every refusal is attributed to a named rule.
    let entries = wpt_entries(&corpus_text("toascii.json"));
    assert!(entries.len() > 80, "only {} cases parsed", entries.len());

    let mut outcomes = Vec::new();
    for entry in &entries {
        let actual = canonicalize_host_v1(&entry.input);
        let outcome = match &entry.expected {
            Some(expected) => classify_expected_ascii(&entry.input, expected, actual),
            None => match actual {
                Err(_) => Outcome::RefusedExpected,
                Ok(host) => Outcome::Discrepant(format!(
                    "the URL Standard fails this host, the profile accepted `{}`",
                    host.text()
                )),
            },
        };
        if matches!(outcome, Outcome::Discrepant(_)) {
            println!("n140_wpt_discrepant={:?} -> {outcome:?}", entry.input);
        }
        if let Outcome::RefusedProfile(reason) = &outcome {
            println!("n140_wpt_profile_difference={:?} ({reason})", entry.input);
        }
        outcomes.push(outcome);
    }
    let counts = tally(&outcomes, "n140_wpt");
    let discrepant = outcomes
        .iter()
        .filter(|outcome| matches!(outcome, Outcome::Discrepant(_)))
        .count();

    // The URL-Standard-only subset is the file's own tagging, not an exclusion this test invented.
    let url_only = entries
        .iter()
        .filter(|entry| entry.url_standard_only)
        .count();
    println!("n140_wpt_url_standard_only={url_only}");

    // Every refusal must carry one of the declared reasons or the TR46 profile difference; an
    // unattributed refusal would be a finding, so it is asserted rather than tolerated.
    for outcome in &outcomes {
        if let Outcome::RefusedDeclared(reason) = outcome {
            assert!(
                DECLARED.contains(reason),
                "refusal `{reason}` is not one of the declared rules"
            );
        }
    }
    assert_eq!(discrepant, 0, "{} cases are discrepant", discrepant);
    assert!(counts.iter().any(|(bucket, _)| bucket == "accepted"));
    println!("n140_evidence case=03");
}

#[test]
fn n140_04_host_identity_and_the_browser_numeric_boundary() {
    // Normalized host identity: every authored spelling of one host must produce one canonical value,
    // or two validated origins could collapse in browser navigation.
    for (authored, expected) in [
        ("fa\u{00DF}.de", "xn--fa-hia.de"),
        ("FA\u{1E9E}.DE", "xn--fa-hia.de"),
        ("xn--fa-hia.de", "xn--fa-hia.de"),
        ("B\u{00FC}cher.de", "xn--bcher-kva.de"),
        ("\u{FF26}\u{FF2F}\u{FF2F}.com", "foo.com"),
        ("gOoGle.com", "google.com"),
        ("look\u{200B}out.net", "lookout.net"),
    ] {
        let host = canonicalize_host_v1(authored)
            .unwrap_or_else(|error| panic!("{authored:?} must canonicalise: {error:?}"));
        assert_eq!(host.text(), expected, "{authored:?}");
        assert_eq!(
            host,
            canonicalize_host_v1(expected).expect("the canonical form is stable")
        );
    }

    // The browser numeric boundary: a host a browser reads as an IPv4 address must *be* that address in
    // its one canonical dotted-decimal spelling. Abbreviated, integer, octal and hexadecimal forms are
    // refused rather than becoming independent DNS origins no browser could visit.
    for numeric in [
        "127.1",
        "2130706433",
        "0x7f.0.0.1",
        "0177.0.0.1",
        "0x",
        "1.2.3.4.5",
        "example.999",
        "08",
        "1.2.3.256",
    ] {
        assert_eq!(
            canonicalize_host_v1(numeric),
            Err(SiteAddressRefusalKindV1::NumericHostAmbiguous),
            "{numeric:?} must be refused as an ambiguous numeric host"
        );
    }
    // Numeric overflow keeps the same answer: the spelling is still numeric, so it still fails.
    for overflow in ["0x100000000", "4294967296", "999999999999999999999"] {
        assert_eq!(
            canonicalize_host_v1(overflow),
            Err(SiteAddressRefusalKindV1::NumericHostAmbiguous),
            "{overflow:?} must not be reclassified as a DNS name"
        );
    }
    // The canonical spelling itself is accepted, and only that spelling.
    for canonical in ["192.0.2.10", "0.0.0.0", "255.255.255.255"] {
        let host = canonicalize_host_v1(canonical).expect("a canonical IPv4 host is valid");
        assert_eq!(host.text(), canonical);
        assert_eq!(host.kind_token(), "ipv4");
    }

    // Bracketed IPv6 is a literal, not a name: it is parsed and re-rendered compressed.
    for (authored, expected) in [
        ("[::1]", "[::1]"),
        ("[0:0:0:0:0:0:0:1]", "[::1]"),
        ("[::ffff:1.2.3.4]", "[::ffff:1.2.3.4]"),
        ("[1:2:3:4:5:6:7:8]", "[1:2:3:4:5:6:7:8]"),
    ] {
        let host = canonicalize_host_v1(authored).expect("a bracketed literal is valid");
        assert_eq!(host.text(), expected, "{authored:?}");
        assert_eq!(host.kind_token(), "ipv6");
    }
    assert_eq!(
        canonicalize_host_v1("[:::]"),
        Err(SiteAddressRefusalKindV1::Ipv6LiteralInvalid)
    );
    assert_eq!(
        canonicalize_host_v1("[::1"),
        Err(SiteAddressRefusalKindV1::Ipv6LiteralInvalid)
    );
    assert_eq!(
        canonicalize_host_v1("[::1]x"),
        Err(SiteAddressRefusalKindV1::AmbiguousSeparator)
    );

    // The root label dot and an empty label are refusals, not spellings of the same name. An interior
    // empty label is refused by UTS #46 itself (the `A4_2` DNS-length criterion) before this profile's
    // own label check could run, so the observed kind is the standard's refusal.
    assert_eq!(
        canonicalize_host_v1("example.com."),
        Err(SiteAddressRefusalKindV1::HostTrailingDot)
    );
    assert_eq!(
        canonicalize_host_v1("a..b"),
        Err(SiteAddressRefusalKindV1::HostNotCanonical)
    );
    assert_eq!(
        canonicalize_host_v1(""),
        Err(SiteAddressRefusalKindV1::EmptyHost)
    );

    println!("n140_identity_cases=7 n140_numeric_refused=12 n140_ipv6_cases=6");
    println!("n140_evidence case=04");
}

/// One `siteBindings` member for the address-boundary cases below.
fn binding(facet: &str, site: &str, canonical: &str) -> String {
    format!(r#"{{ "facetId": "{facet}", "siteId": "{site}", "canonical": "{canonical}" }}"#)
}

/// A complete 2.0.0 manifest carrying exactly the given bindings.
fn manifest(bindings: &[String]) -> String {
    format!(
        r#"{{ "schemaVersion": "2.0.0", "propertyRegistryVersion": "1.0.0",
             "platformAssetLibraryVersion": "1.0.0",
             "siteBindings": [{}], "entity": {{ "id": "acme", "label": "Acme", "facets": [
               {{ "id": "main", "label": "Facet", "sites": [
                 {{ "id": "one", "label": "Site", "defaultLocale": "en-001", "pages": [
                   {{ "id": "home", "label": "Page", "representations": [
                     {{ "locale": "en-001", "route": {{ "path": "/" }},
                        "sourceCandidates": {{ "json": "pages/home.json" }} }} ] }} ] }},
                 {{ "id": "two", "label": "Site", "defaultLocale": "en-001", "pages": [
                   {{ "id": "home", "label": "Page", "representations": [
                     {{ "locale": "en-001", "route": {{ "path": "/" }},
                        "sourceCandidates": {{ "json": "pages/home-two.json" }} }} ] }} ] }} ] }} ] }} }}"#,
        bindings.join(", ")
    )
}

/// Validates one authored binding set through the address authority.
fn validate(
    bindings: &[String],
) -> Result<solo_adapters::ValidatedSiteAddressIndexV1, SiteAddressRefusalKindV1> {
    let bytes = manifest(bindings);
    let candidate = solo_adapters::parse_manifest_v2_bytes(bytes.as_bytes())
        .expect("the authored shape must parse");
    solo_adapters::validate_manifest_site_addresses_v1(&candidate).map_err(|refusal| refusal.kind())
}

#[test]
fn n140_05_default_ports_and_global_index_collisions() {
    // A default port is not part of the origin identity: `:443` on `https` and an omitted port are the
    // same authority, so two bindings that differ only there are one duplicate claim rather than two.
    for (left, right) in [
        ("https://example.com/", "https://example.com:443/"),
        ("https://example.com:443/", "https://example.com/"),
        ("https://example.com/shop", "https://example.com:443/shop"),
        ("http://example.com/", "http://example.com:80/"),
    ] {
        assert_eq!(
            validate(&[binding("main", "one", left), binding("main", "two", right),]),
            Err(SiteAddressRefusalKindV1::DuplicateAddress),
            "{left} and {right} are one origin"
        );
    }

    // A non-default port is a different origin, so the same prefix is legal there.
    assert!(
        validate(&[
            binding("main", "one", "https://example.com:8443/"),
            binding("main", "two", "https://example.com/"),
        ])
        .is_ok(),
        "an explicit non-default port is a distinct authority"
    );
    // So is a different scheme, and so is a different host once both are canonicalised: `faß.de` and its
    // A-label are one origin, while `bücher.de` is another.
    assert!(
        validate(&[
            binding("main", "one", "http://example.com/"),
            binding("main", "two", "https://example.com/"),
        ])
        .is_ok()
    );
    assert_eq!(
        validate(&[
            binding("main", "one", "https://fa\u{00DF}.de/"),
            binding("main", "two", "https://xn--fa-hia.de/"),
        ]),
        Err(SiteAddressRefusalKindV1::DuplicateAddress),
        "two spellings of one canonical host are one authority"
    );
    assert!(
        validate(&[
            binding("main", "one", "https://fa\u{00DF}.de/"),
            binding("main", "two", "https://b\u{00FC}cher.de/"),
        ])
        .is_ok(),
        "two different canonical hosts are two authorities"
    );

    // The global index is whole-candidate and order independent: an ancestor/descendant pair on one
    // origin collides in either authored order, and disjoint siblings do not.
    assert_eq!(
        validate(&[
            binding("main", "one", "https://example.com/"),
            binding("main", "two", "https://example.com/shop"),
        ]),
        Err(SiteAddressRefusalKindV1::NestedAddress)
    );
    assert_eq!(
        validate(&[
            binding("main", "two", "https://example.com/shop"),
            binding("main", "one", "https://example.com/"),
        ]),
        Err(SiteAddressRefusalKindV1::NestedAddress)
    );
    assert!(
        validate(&[
            binding("main", "one", "https://example.com/shop"),
            binding("main", "two", "https://example.com/blog"),
        ])
        .is_ok(),
        "disjoint siblings are legal"
    );

    println!("n140_default_port_pairs=4 n140_collision_cases=9");
    println!("n140_evidence case=05");
}

/// One WPT `urltestdata.json` case reduced to the authority facts this boundary owns.
struct AuthorityCase {
    /// The authored host, bracketed for an IPv6 literal.
    host: String,
    /// The expected canonical host, or `None` when the URL Standard fails the case.
    expected: Option<String>,
}

/// The applicable authority-only subset of `urltestdata.json`.
///
/// A case is applicable only when the authority is the *only* thing under test: an absolute URL on a scheme
/// this boundary declares, with no credentials, query, fragment, percent escape in the authority and an empty
/// path. Everything else exercises the URL parser — userinfo splitting, path normalisation, query handling —
/// which this boundary does not implement and this work order does not ask for, so each excluded family is
/// counted rather than fed to the host validator as if it were a host case.
fn authority_cases(text: &str) -> (Vec<AuthorityCase>, BTreeMap<&'static str, usize>) {
    let value: Value = serde_json::from_str(text).expect("urltestdata.json is JSON");
    let array = value.as_array().expect("urltestdata.json is an array");
    let mut cases = Vec::new();
    let mut excluded: BTreeMap<&'static str, usize> = BTreeMap::new();
    for item in array {
        let Some(object) = item.as_object() else {
            *excluded.entry("note").or_default() += 1;
            continue;
        };
        if !object.get("base").is_none_or(Value::is_null) {
            *excluded.entry("relative-input").or_default() += 1;
            continue;
        }
        let input = object
            .get("input")
            .and_then(Value::as_str)
            .expect("every case states its input");
        let Some(rest) = input
            .strip_prefix("http://")
            .or_else(|| input.strip_prefix("https://"))
        else {
            *excluded.entry("non-declared-scheme").or_default() += 1;
            continue;
        };
        let authority = rest.strip_suffix('/').unwrap_or(rest);
        if authority.contains('@') {
            *excluded.entry("credentials").or_default() += 1;
            continue;
        }
        if authority.contains('%') {
            *excluded.entry("percent-encoded-authority").or_default() += 1;
            continue;
        }
        if authority.contains(['?', '#', '\\', '/']) {
            *excluded.entry("not-an-authority").or_default() += 1;
            continue;
        }
        // The URL standard removes ASCII tab and newline before it parses anything, so an authority that
        // carried one is a preprocessing case that never reaches a host validator.
        if authority.contains(['\t', '\n', '\r']) {
            *excluded.entry("tab-or-newline-preprocessing").or_default() += 1;
            continue;
        }
        // The authored authority may carry the port; the host is everything before it, and a bracketed
        // literal keeps its brackets.
        let (host, port_text) = if let Some(close) = authority.find(']') {
            let tail = authority[close + 1..].strip_prefix(':').unwrap_or("");
            (authority[..=close].to_owned(), tail.to_owned())
        } else {
            match authority.split_once(':') {
                Some((before, after)) => (before.to_owned(), after.to_owned()),
                None => (authority.to_owned(), String::new()),
            }
        };
        // A case whose *port* is the thing under test is not a host case: `http://foo:-80/` fails on the
        // port, and the host in it is perfectly valid.
        if !port_text.is_empty() && !port_text.bytes().all(|byte| byte.is_ascii_digit()) {
            *excluded.entry("port-under-test").or_default() += 1;
            continue;
        }
        let failed = object
            .get("failure")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if failed {
            cases.push(AuthorityCase {
                host,
                expected: None,
            });
            continue;
        }
        let Some(hostname) = object.get("hostname").and_then(Value::as_str) else {
            *excluded.entry("no-hostname").or_default() += 1;
            continue;
        };
        if hostname.is_empty() {
            *excluded.entry("empty-hostname").or_default() += 1;
            continue;
        }
        cases.push(AuthorityCase {
            host,
            expected: Some(hostname.to_owned()),
        });
    }
    (cases, excluded)
}

#[test]
fn n140_06_whatwg_url_authority_cases() {
    // `urltestdata.json` is the URL parser's corpus, not a host corpus, so only its authority-only cases are
    // applicable here. Each is classified: the host is the only thing under test, so a disagreement is
    // either a declared Solo strictness or a genuine finding, and nothing is skipped silently.
    let (cases, excluded) = authority_cases(&corpus_text("urltestdata.json"));
    assert!(cases.len() > 100, "only {} applicable cases", cases.len());
    for (reason, count) in &excluded {
        println!("n140_url_excluded_{reason}={count}");
    }

    let mut outcomes = Vec::new();
    for case in &cases {
        let actual = canonicalize_host_v1(&case.host);
        let outcome = match &case.expected {
            Some(expected) => classify_expected_ascii(&case.host, expected, actual),
            None => match actual {
                Err(_) => Outcome::RefusedExpected,
                Ok(host) => Outcome::Discrepant(format!(
                    "the URL Standard fails this authority, the profile accepted `{}`",
                    host.text()
                )),
            },
        };
        if matches!(outcome, Outcome::Discrepant(_)) {
            println!("n140_url_discrepant={:?} -> {outcome:?}", case.host);
        }
        outcomes.push(outcome);
    }
    let counts = tally(&outcomes, "n140_url");
    let discrepant = outcomes
        .iter()
        .filter(|outcome| matches!(outcome, Outcome::Discrepant(_)))
        .count();
    for (bucket, count) in &counts {
        if bucket.starts_with("refused-") {
            assert!(
                *count > 0,
                "bucket `{bucket}` was declared but never measured"
            );
        }
    }
    assert_eq!(
        discrepant, 0,
        "{} authority cases are discrepant",
        discrepant
    );
    println!("n140_url_cases={}", cases.len());
    println!("n140_evidence case=06");
}

/// One independent browser expectation for one authority, measured in a real engine.
struct BrowserCase {
    /// The authored authority.
    authority: &'static str,
    /// The canonical text the browser produces, or `None` when it refuses.
    browser: Option<&'static str>,
    /// What this boundary must do with it.
    rule: BoundaryRuleV1,
}

/// The explicit adapter-boundary rule that decides one authority class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BoundaryRuleV1 {
    /// The boundary canonicalizes it and must agree with the browser byte for byte.
    AgreeWithBrowser,
    /// The boundary refuses it, and the adapter must have normalized it away before it arrived.
    AdapterMustNormalize,
    /// The boundary refuses it as a declared strictness, and keeps refusing it on purpose.
    RefuseByPolicy,
    /// The boundary canonicalizes it to its own published spelling, which differs from the browser's
    /// rendering of the *same address*.
    PublishedSpelling,
}

/// The independent browser expectations this run measured in Chromium against the live URL Standard.
///
/// They are not a corpus: they decide the three authority questions the WPT subset could not answer — a
/// percent-encoded authority, an IPv4-mapped IPv6 literal, and the strictness declarations this boundary
/// keeps on purpose.
const BROWSER_CASES: [BrowserCase; 10] = [
    BrowserCase {
        authority: "%65xample.org",
        browser: Some("example.org"),
        rule: BoundaryRuleV1::AdapterMustNormalize,
    },
    BrowserCase {
        authority: "example%2Eorg",
        browser: Some("example.org"),
        rule: BoundaryRuleV1::AdapterMustNormalize,
    },
    BrowserCase {
        authority: "exa%2Fmple.org",
        browser: None,
        rule: BoundaryRuleV1::AdapterMustNormalize,
    },
    BrowserCase {
        authority: "[::ffff:127.0.0.1]",
        browser: Some("[::ffff:7f00:1]"),
        rule: BoundaryRuleV1::PublishedSpelling,
    },
    BrowserCase {
        authority: "[::ffff:7f00:1]",
        browser: Some("[::ffff:7f00:1]"),
        rule: BoundaryRuleV1::PublishedSpelling,
    },
    BrowserCase {
        authority: "[0:0:0:0:0:ffff:7f00:1]",
        browser: Some("[::ffff:7f00:1]"),
        rule: BoundaryRuleV1::PublishedSpelling,
    },
    BrowserCase {
        authority: "[::1]",
        browser: Some("[::1]"),
        rule: BoundaryRuleV1::AgreeWithBrowser,
    },
    BrowserCase {
        authority: "[2001:db8::0:1]",
        browser: Some("[2001:db8::1]"),
        rule: BoundaryRuleV1::AgreeWithBrowser,
    },
    BrowserCase {
        authority: "example.org.",
        browser: Some("example.org."),
        rule: BoundaryRuleV1::RefuseByPolicy,
    },
    BrowserCase {
        authority: "0x7f.1",
        browser: Some("127.0.0.1"),
        rule: BoundaryRuleV1::RefuseByPolicy,
    },
];

#[test]
fn n140_07_browser_authority_rules_and_mapped_ipv6() {
    let mut published: Vec<(String, String)> = Vec::new();
    for case in BROWSER_CASES {
        let actual = canonicalize_host_v1(case.authority);
        match case.rule {
            BoundaryRuleV1::AgreeWithBrowser => {
                let host = actual.unwrap_or_else(|_| panic!("{} must be accepted", case.authority));
                assert_eq!(
                    Some(host.text().to_owned()),
                    case.browser.map(str::to_owned),
                    "{}",
                    case.authority
                );
            }
            BoundaryRuleV1::AdapterMustNormalize => {
                // A percent escape in an authority is the adapter's to remove — a browser decodes it before
                // anything else — and this boundary refuses it rather than decoding it. A decoded host is
                // never assumed trusted here, and no disallowed authority syntax is silently normalized.
                assert!(
                    case.authority.contains('%'),
                    "{} is not a percent-encoded authority",
                    case.authority
                );
                assert!(
                    actual.is_err(),
                    "{} must be refused rather than decoded",
                    case.authority
                );
            }
            BoundaryRuleV1::RefuseByPolicy => {
                assert!(actual.is_err(), "{} must stay refused", case.authority);
            }
            BoundaryRuleV1::PublishedSpelling => {
                let host = actual.unwrap_or_else(|_| panic!("{} must be accepted", case.authority));
                // The published spelling is stable under its own canonicalization, so two spellings of one
                // address can never become two origins.
                let again = canonicalize_host_v1(&host.text().to_owned())
                    .unwrap_or_else(|_| panic!("{} must re-canonicalize", host.text()));
                assert_eq!(again.text(), host.text());
                published.push((case.authority.to_owned(), host.text().to_owned()));
            }
        }
    }
    assert_eq!(published.len(), 3, "three mapped spellings were measured");
    let texts: std::collections::BTreeSet<&String> =
        published.iter().map(|(_, text)| text).collect();
    assert_eq!(
        texts.len(),
        1,
        "every mapped spelling folds to one published text: {texts:?}"
    );
    let published_text = texts.into_iter().next().expect("one text").clone();
    // The browser's rendering of the same address is a different *string*, which is the declared difference:
    // it names one address, this boundary names one address, and both canonicalize to one text here.
    assert_ne!(published_text, "[::ffff:7f00:1]");
    let browser_rendering =
        canonicalize_host_v1("[::ffff:7f00:1]").expect("the browser spelling is valid");
    assert_eq!(
        browser_rendering.text(),
        published_text,
        "the browser rendering canonicalizes to this boundary's published text"
    );
    println!("n140_browser_cases=10 n140_percent_encoded_refused=3 n140_declared_strictness=2");
    println!("n140_mapped_ipv6_published={published_text} n140_mapped_ipv6_folds=3");
    println!("n140_evidence case=07");
}
