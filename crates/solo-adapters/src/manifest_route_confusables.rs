//! `SOLO-WO-118 R26` — the pinned UTS #39 confusable **diagnostic** profile.
//!
//! This module answers one narrow question about an already-validated route literal or final claim: does
//! its text *look like* something else under the UTS #39 skeleton? It answers it with the official
//! Unicode 18.0.0 `confusables.txt` data and the prescribed algorithm, and it does nothing else.
//!
//! Three things this module deliberately does **not** do:
//!
//! 1. **A skeleton is never an identity.** It is not a route key, not a comparison key and not a
//!    redirect target. Two claims with equal skeletons but different exact and folded paths are
//!    *distinct claims* whose only relationship is a diagnostic finding. The accepted exact/fold
//!    collision matrix is untouched and remains the only thing that decides occupancy.
//! 2. **No transliteration, no lookalike list, no heuristic scoring.** Every mapping comes from the
//!    pinned file; a scalar with no mapping maps to itself.
//! 3. **No mutable input at run time.** The table is a generated, committed, versioned and
//!    SHA-256-pinned Rust constant (see `manifest_route_confusable_table_v1`). The adapter opens no
//!    file and reaches no network location to compute a skeleton, and the vendored `confusables.txt` is
//!    read only by the test that re-derives the table and proves it identical.
//!
//! The algorithm is UTS #39 §4 `skeleton`, in the order the specification gives it:
//!
//! ```text
//! skeleton(X) = NFD( toCaseFold( NFD( map(X) ) ) )
//! ```
//!
//! `map` replaces each scalar by its `confusables.txt` mapping, whose target is already in NFD form.

use icu_casemap::CaseMapperBorrowed;
use icu_normalizer::DecomposingNormalizerBorrowed;

pub use crate::manifest_route_confusable_table_v1::CONFUSABLE_TABLE_V1;

/// The UTS #39 profile this module implements, as a stable token.
pub const CONFUSABLE_PROFILE_V1: &str = "uts39-unicode18-skeleton-diagnostic";

/// The pinned UTS #39 data version.
pub const CONFUSABLE_DATA_VERSION_V1: &str =
    crate::manifest_route_confusable_table_v1::CONFUSABLE_TABLE_VERSION_V1;

/// The SHA-256 of the exact upstream `confusables.txt` this table was generated from.
pub const CONFUSABLE_SOURCE_SHA256_V1: &str =
    crate::manifest_route_confusable_table_v1::CONFUSABLE_TABLE_SOURCE_SHA256_V1;

/// How many non-identity mappings the pinned table holds.
pub const CONFUSABLE_MAPPING_COUNT_V1: usize =
    crate::manifest_route_confusable_table_v1::CONFUSABLE_TABLE_LEN_V1;

/// The pinned mappings, so the conformance suite can compare them with the vendored file.
///
/// Sorted by scalar; a scalar absent from this slice maps to itself.
#[must_use]
pub const fn pinned_confusable_mappings_v1() -> &'static [(u32, &'static str)] {
    &CONFUSABLE_TABLE_V1
}

/// The pinned mapping of one scalar, when the data gives it one.
#[must_use]
pub fn confusable_mapping_v1(scalar: char) -> Option<&'static str> {
    let value = u32::from(scalar);
    CONFUSABLE_TABLE_V1
        .binary_search_by_key(&value, |(source, _)| *source)
        .ok()
        .map(|index| CONFUSABLE_TABLE_V1[index].1)
}

/// Applies the pinned confusable mappings to already-validated text, leaving other scalars alone.
#[must_use]
fn apply_confusable_mappings(text: &str) -> String {
    let mut mapped = String::with_capacity(text.len());
    for scalar in text.chars() {
        match confusable_mapping_v1(scalar) {
            Some(target) => mapped.push_str(target),
            None => mapped.push(scalar),
        }
    }
    mapped
}

/// The pinned UTS #39 skeleton of any text: `NFD(toCaseFold(NFD(map(X))))`.
///
/// This is a **diagnostic** value. It is never registered, matched, compared for occupancy or used to
/// derive a canonical URL; equal skeletons mean "these two look alike", not "these two are the same".
#[must_use]
pub fn confusable_skeleton_v1(text: &str) -> String {
    let nfd = DecomposingNormalizerBorrowed::new_nfd();
    let casemap = CaseMapperBorrowed::new();
    let mapped = apply_confusable_mappings(text);
    let decomposed = nfd.normalize(&mapped).to_string();
    let folded = casemap.fold_string(&decomposed).into_owned();
    nfd.normalize(&folded).to_string()
}

/// Whether two texts share one pinned skeleton while remaining distinct spellings.
///
/// Equal text is never a confusable finding: identical spellings are an exact collision, which the
/// ledger refuses long before this question is asked.
#[must_use]
pub fn confusable_with_v1(left: &str, right: &str) -> bool {
    left != right && confusable_skeleton_v1(left) == confusable_skeleton_v1(right)
}
