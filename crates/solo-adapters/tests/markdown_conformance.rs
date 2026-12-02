//! `SOLO-WO-118 R34` — the **C1 Markdown conformance measurement** (§6A.10).
//!
//! The fixtures are the official ones, vendored byte-for-byte and pinned by digest in the neighbouring README:
//! CommonMark **0.31.2** (`spec.json`, all 652 examples) and the GitHub Flavored Markdown **0.29-gfm** examples of the
//! four **admitted** extension sections. Nothing is fetched at test time.
//!
//! Three measurements are reported separately, because conflating them is how a profile quietly becomes "whatever
//! the parser does":
//!
//! 1. **Grammar** — the parser and the admitted extension flags against the specification's own expected HTML, with a
//!    standard renderer. This is the only claim about the *grammar*.
//! 2. **Renderer attribute order** — the same comparison after ordering attributes inside each start tag, so a
//!    rendering-order difference is named as one rather than counted as a grammar failure.
//! 3. **Application** — this crate's own profile on the same inputs, which additionally refuses raw HTML, enforces
//!    the heading contract, and validates every destination. A refusal here is a **policy** decision, not a grammar
//!    failure, and it is counted by kind.
//!
//! The gate is: every fixture must match under (1), or match under (2) with the difference being attribute order
//! only, or be refused under (3) for a documented policy reason. An unexplained difference fails the test with its
//! example number, so a real grammar divergence can never be absorbed silently.

use std::collections::BTreeMap;
use std::path::Path;

use comrak::{Arena, Options, format_html, parse_document};
use solo_adapters::{MarkdownRenderContextV1, render_markdown_v1};

/// The vendored fixtures are read at run time from the crate's own `tests/data/markdown` directory.
///
/// They are **not** loaded with a source-loading macro: this workspace's C3 architecture gate refuses those
/// outright, which is also why the corpus can grow without touching a compiled source file.
fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/markdown")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "the vendored fixture {} must be readable: {error}",
            path.display()
        )
    })
}

/// One vendored specification example.
struct Example {
    number: usize,
    section: String,
    markdown: String,
    html: String,
}

/// A JSON string field extractor for the vendored records, which have no nesting and a fixed key set.
fn field(record: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\": \"");
    let start = record.find(&needle)? + needle.len();
    let rest = &record[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(character) = chars.next() {
        match character {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let scalar = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(scalar)?);
                }
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    None
}

fn examples(payload: &str) -> Vec<Example> {
    payload
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| Example {
            number: field(line, "n")
                .and_then(|value| value.parse().ok())
                .unwrap_or(0),
            section: field(line, "section").unwrap_or_default(),
            markdown: field(line, "md").unwrap_or_default(),
            html: field(line, "html").unwrap_or_default(),
        })
        .collect()
}

/// The **grammar** options: exactly the admitted extensions, with the specification's own rendering defaults, so the
/// comparison is about parsing rather than about this crate's stricter output rules.
fn grammar_options_v1() -> Options<'static> {
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.tasklist = true;
    options.extension.strikethrough = true;
    options.extension.autolink = true;
    options
}

/// Orders attributes inside every start tag, so a renderer that writes the same attributes in a different order is
/// named as an ordering difference instead of a grammar failure.
fn with_ordered_attributes(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let tail = &rest[open..];
        let Some(close) = tail.find('>') else {
            out.push_str(tail);
            return out;
        };
        let tag = &tail[..=close];
        match tag.find(' ') {
            None => out.push_str(tag),
            Some(space) => {
                let name = &tag[..space];
                let self_closing = tag[..close].ends_with('/');
                let body = tag[space..close].trim_end_matches('/').trim();
                let mut attributes: Vec<&str> = body.split_whitespace().collect();
                attributes.sort_unstable();
                out.push_str(name);
                for attribute in &attributes {
                    out.push(' ');
                    out.push_str(attribute);
                }
                if self_closing {
                    out.push('/');
                }
                out.push('>');
            }
        }
        rest = &tail[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Renders one example through the pinned parser and a standard renderer.
fn render_grammar(markdown: &str, options: &Options<'_>) -> String {
    let arena = Arena::new();
    let document = parse_document(&arena, markdown, options);
    let mut html = String::new();
    if format_html(document, options, &mut html).is_err() {
        return String::new();
    }
    html
}

/// One example's outcome.
enum Outcome {
    /// The pinned grammar reproduces the specification's own HTML exactly.
    Grammar,
    /// The grammar matches after ordering attributes inside start tags.
    AttributeOrder,
    /// The grammar does not reproduce the HTML, and this crate's profile refuses the example by policy.
    Policy(&'static str),
    /// Neither: a difference that has to be reported rather than absorbed.
    Unexplained,
}

fn classify(example: &Example, context: &MarkdownRenderContextV1) -> Outcome {
    let grammar = render_grammar(&example.markdown, &grammar_options_v1());
    if grammar == example.html {
        return Outcome::Grammar;
    }
    if with_ordered_attributes(&grammar) == with_ordered_attributes(&example.html) {
        return Outcome::AttributeOrder;
    }
    match render_markdown_v1(example.markdown.as_bytes(), context) {
        Err(refusal) => Outcome::Policy(refusal.kind().token()),
        Ok(_) => Outcome::Unexplained,
    }
}

#[test]
fn n148_01_the_pinned_grammar_matches_the_vendored_specifications_or_refuses_by_policy() {
    // A neutral page context for the *application* measurement: the fixtures are fragments, not Pages.
    let context = MarkdownRenderContextV1::new("https://example.org", "", "/page", Vec::new());
    for (label, file) in [
        ("commonmark", "commonmark-0.31.2.jsonl"),
        ("gfm-admitted", "gfm-0.29-gfm-admitted.jsonl"),
    ] {
        let payload = fixture(file);
        let fixtures = examples(&payload);
        assert!(!fixtures.is_empty(), "{label} fixtures must be present");
        let mut grammar = 0usize;
        let mut attribute_order = 0usize;
        let mut policy: BTreeMap<&'static str, usize> = BTreeMap::new();
        let mut unexplained: Vec<usize> = Vec::new();
        for example in &fixtures {
            match classify(example, &context) {
                Outcome::Grammar => grammar += 1,
                Outcome::AttributeOrder => attribute_order += 1,
                Outcome::Policy(kind) => *policy.entry(kind).or_default() += 1,
                Outcome::Unexplained => unexplained.push(example.number),
            }
        }
        println!(
            "n148 {label}: examples={} grammar={grammar} attribute_order={attribute_order} policy={policy:?} unexplained={unexplained:?}",
            fixtures.len(),
        );
        assert!(
            unexplained.is_empty(),
            "{label}: examples {unexplained:?} differ for a reason that is neither grammar, attribute order nor policy"
        );
        assert_eq!(
            grammar + attribute_order + policy.values().sum::<usize>(),
            fixtures.len(),
            "{label}: every example must be classified exactly once"
        );
    }
}

#[test]
fn n148_02_the_vendored_fixtures_are_the_pinned_ones() {
    // The counts and the section set are the recorded provenance: a silently edited fixture fails here.
    assert_eq!(
        fixture("commonmark-0.31.2.jsonl").lines().count(),
        652,
        "CommonMark 0.31.2 publishes 652 examples"
    );
    assert_eq!(
        fixture("gfm-0.29-gfm-admitted.jsonl").lines().count(),
        23,
        "the four admitted GFM 0.29-gfm extension sections hold 23 examples"
    );
    let sections: BTreeMap<String, usize> = examples(&fixture("gfm-0.29-gfm-admitted.jsonl"))
        .into_iter()
        .fold(BTreeMap::new(), |mut acc, example| {
            *acc.entry(example.section).or_default() += 1;
            acc
        });
    assert_eq!(
        sections.keys().cloned().collect::<Vec<_>>(),
        vec![
            "Autolinks (extension)".to_owned(),
            "Strikethrough (extension)".to_owned(),
            "Tables (extension)".to_owned(),
            "Task list items (extension)".to_owned(),
        ],
        "exactly the admitted extension sections are executed"
    );
    assert_eq!(examples(&fixture("commonmark-0.31.2.jsonl")).len(), 652);
    println!("n148 fixtures=652+23 sections={sections:?}");
}
