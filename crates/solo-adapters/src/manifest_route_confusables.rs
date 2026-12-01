//! `SOLO-WO-118 R27` — the pinned **UTS #39 revision 34** confusable skeleton.
//!
//! This module answers one narrow question about an already-validated route literal or final claim: does
//! its text *look like* something else under the standard skeleton? It answers it with the official
//! Unicode 18.0.0 `confusables.txt` data and the algorithm the specification actually defines, and it
//! does nothing else.
//!
//! # The algorithm, as §4 states it
//!
//! `internalSkeleton(X)` is, verbatim from UTS #39 revision 34 §4 Confusable Detection:
//!
//! 1. Convert X to NFD format, as described in \[UAX15\].
//! 2. Remove any characters in X that have the property `Default_Ignorable_Code_Point`.
//! 3. Concatenate the prototypes for each character in X according to the specified data, producing a
//!    string of exemplar characters.
//! 4. Reapply NFD.
//!
//! [`internal_skeleton_v1`] is exactly those four steps and nothing else. Three details are easy to get
//! wrong, so they are stated here rather than buried in the code:
//!
//! * **The first NFD comes before the mapping.** An earlier revision of this module mapped first and
//!   decomposed afterwards, which is not the standard: a precomposed character must be decomposed before
//!   its prototypes are looked up.
//! * **`Default_Ignorable_Code_Point` characters are removed.** Variation selectors and other ignorable
//!   marks are route-eligible under the pinned route grammar, so this step is what makes `/x/a\u{FE0F}`
//!   and `/x/a` one shape instead of two.
//! * **There is no case folding anywhere in the standard skeleton.** Case-insensitivity on this pipeline
//!   is provided by the accepted route *fold key*, which runs before this diagnostic ever sees a pair;
//!   the skeleton deliberately keeps case, because `confusables.txt` maps uppercase characters to
//!   uppercase prototypes and lowercase ones to lowercase prototypes.
//!
//! # The part of `skeleton` that is not implemented, and is not claimed
//!
//! §4 defines `bidiSkeleton(↔, X)` — the UBA up to and including L2 in isolation, then L3, then L4
//! mirroring — and then `skeleton(X) = bidiSkeleton(LTR, X)`. **This module does not implement
//! `bidiSkeleton`, and does not claim to.** [`STANDARD_BIDI_SKELETON_IMPLEMENTED_V1`] is `false`.
//! Implementing the UBA faithfully is a separate coherent increment with its own conformance corpus;
//! approximating it here would be a silent conformance claim, which is worse than an honest boundary.
//!
//! What is claimed instead is precise. [`ltr_bidi_inert_v1`] reports whether a string carries any
//! character the LTR reordering, mark-moving or mirroring steps could touch. When it does not, every
//! resolved level in an LTR paragraph is even, so L2 reverses nothing, L3 moves nothing and L4 mirrors
//! nothing: `R = R' = R'' = X`, and therefore
//! `skeleton(X) = bidiSkeleton(LTR, X) = internalSkeleton(X)` exactly. For such text this module is
//! standard-conformant, and says so; for other text it is a logical-order approximation, and says that
//! too. `tests/confusables.rs` proves both halves against the specification's own worked example.
//!
//! # Scope
//!
//! A skeleton is never an identity. It is not a route key, not a comparison key and not a redirect
//! target: two claims with equal skeletons but different exact and folded paths are *distinct claims*
//! whose only relationship is a diagnostic finding. Every mapping comes from the pinned file — no
//! transliteration, no opaque lookalike list, no heuristic scoring — and the table is a generated,
//! committed, versioned and SHA-256-pinned Rust constant, so no file is opened and no network location
//! is reached at run time. The vendored `confusables.txt` is read only by the test that re-derives the
//! table and proves it identical.

use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_properties::{
    CodePointMapDataBorrowed, CodePointSetDataBorrowed,
    props::{BidiClass, DefaultIgnorableCodePoint},
};

pub use crate::manifest_route_confusable_table_v1::CONFUSABLE_TABLE_V1;

/// The UTS #39 profile this module implements, as a stable token.
pub const CONFUSABLE_PROFILE_V1: &str = "uts39-rev34-internalskeleton-unicode18";

/// The pinned UTS #39 data version.
pub const CONFUSABLE_DATA_VERSION_V1: &str =
    crate::manifest_route_confusable_table_v1::CONFUSABLE_TABLE_VERSION_V1;

/// The SHA-256 of the exact upstream `confusables.txt` this table was generated from.
pub const CONFUSABLE_SOURCE_SHA256_V1: &str =
    crate::manifest_route_confusable_table_v1::CONFUSABLE_TABLE_SOURCE_SHA256_V1;

/// How many non-identity mappings the pinned table holds.
pub const CONFUSABLE_MAPPING_COUNT_V1: usize =
    crate::manifest_route_confusable_table_v1::CONFUSABLE_TABLE_LEN_V1;

/// Whether the standard `internalSkeleton` of §4 is implemented. Always `true`.
pub const STANDARD_SKELETON_IMPLEMENTED_V1: bool = true;

/// Whether the standard `bidiSkeleton` — and therefore `skeleton(X) = bidiSkeleton(LTR, X)` — is
/// implemented. Always `false`; see the module documentation for exactly what stands in its place.
pub const STANDARD_BIDI_SKELETON_IMPLEMENTED_V1: bool = false;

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

/// Whether the pinned Unicode 18 data marks one scalar `Default_Ignorable_Code_Point`.
#[must_use]
pub fn is_default_ignorable_v1(scalar: char) -> bool {
    CodePointSetDataBorrowed::new::<DefaultIgnorableCodePoint>().contains(scalar)
}

/// The pinned UTS #39 revision 34 §4 `internalSkeleton(X)`: NFD, remove `Default_Ignorable_Code_Point`
/// characters, concatenate prototypes, reapply NFD.
///
/// This is a **diagnostic** value. It is never registered, matched, compared for occupancy or used to
/// derive a canonical URL; equal skeletons mean "these two look alike", not "these two are the same".
#[must_use]
pub fn internal_skeleton_v1(text: &str) -> String {
    let nfd = DecomposingNormalizerBorrowed::new_nfd();
    let ignorable = CodePointSetDataBorrowed::new::<DefaultIgnorableCodePoint>();

    // 1. Convert X to NFD format.
    let decomposed = nfd.normalize(text).to_string();

    // 2 and 3. Drop every `Default_Ignorable_Code_Point`, and replace each remaining character by its
    // prototype: the mapping from the pinned data, or the character itself when it has none.
    let mut prototypes = String::with_capacity(decomposed.len());
    for scalar in decomposed.chars() {
        if ignorable.contains(scalar) {
            continue;
        }
        match confusable_mapping_v1(scalar) {
            Some(prototype) => prototypes.push_str(prototype),
            None => prototypes.push(scalar),
        }
    }

    // 4. Reapply NFD.
    nfd.normalize(&prototypes).to_string()
}

/// Whether `internalSkeleton` is exactly the standard `skeleton(X) = bidiSkeleton(LTR, X)` for this text.
///
/// True when the text carries no character the UBA could reorder, move or mirror in an LTR paragraph: no
/// right-to-left or Arabic-direction character, no Arabic number, and no embedding, override or isolate
/// control. For such text every resolved level is even, so L2, L3 and L4 are all no-ops and the two
/// definitions coincide. See the module documentation.
#[must_use]
pub fn ltr_bidi_inert_v1(text: &str) -> bool {
    let bidi = CodePointMapDataBorrowed::<BidiClass>::new();
    text.chars().all(|scalar| {
        !matches!(
            bidi.get(scalar),
            BidiClass::RightToLeft
                | BidiClass::ArabicLetter
                | BidiClass::ArabicNumber
                | BidiClass::LeftToRightEmbedding
                | BidiClass::LeftToRightOverride
                | BidiClass::RightToLeftEmbedding
                | BidiClass::RightToLeftOverride
                | BidiClass::PopDirectionalFormat
                | BidiClass::LeftToRightIsolate
                | BidiClass::RightToLeftIsolate
                | BidiClass::FirstStrongIsolate
                | BidiClass::PopDirectionalIsolate
        )
    })
}

/// Whether two texts share one pinned `internalSkeleton` while remaining distinct spellings.
///
/// Equal text is never a confusable finding: identical spellings are an exact collision, which the
/// ledger refuses long before this question is asked.
#[must_use]
pub fn confusable_with_v1(left: &str, right: &str) -> bool {
    left != right && internal_skeleton_v1(left) == internal_skeleton_v1(right)
}
