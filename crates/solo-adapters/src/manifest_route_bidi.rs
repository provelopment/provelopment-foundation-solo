//! `SOLO-WO-118 R28` — a UAX #9 implementation, pinned to Unicode 18.0.0, for UTS #39 `bidiSkeleton`.
//!
//! UTS #39 §4 defines `bidiSkeleton(↔, X)` as: apply the Unicode Bidirectional Algorithm up to and
//! including rule L2 in isolation, then L3, then L4 mirroring, and finally hand the result to
//! `internalSkeleton`. This module is that first half, and nothing else: it computes resolved embedding
//! levels and visual order ([`BidiParagraphV1`]) and it applies L3 and L4 ([`bidi_skeleton_v1`]).
//!
//! # Why this is written here rather than taken from a crate
//!
//! The property data the algorithm needs — `Bidi_Class` over the whole code space, `Bidi_Mirroring_Glyph`
//! and `Bidi_Paired_Bracket` — is vendored verbatim from Unicode 18.0.0 and pinned by SHA-256 in
//! `manifest_route_bidi_table_v1`, exactly like the confusable data. No crate in the approved graph
//! publishes a UAX #9 revision that states which Unicode release its tables came from, so delegating would
//! have meant one unverifiable version claim standing behind every route decision. Writing the forty-odd
//! rules against pinned data instead makes the version exact and the behaviour testable.
//!
//! # How it is proven
//!
//! By the official conformance corpora, not by assertion. `tests/bidi_conformance.rs` runs every case of
//! `BidiCharacterTest.txt` (auto, LTR and RTL paragraph directions with explicit resolved levels and
//! visual order) and every case of `BidiTest.txt` (all class permutations, including the explicit
//! embedding and isolate controls), and compares the whole resolved-level vector and the whole visual
//! order for each. Both corpora state that they verify conformance *through rule L2 inclusively* and that
//! L3 and L4 are out of scope, so L3 and L4 carry their own independent expectations instead — including
//! UTS #39 §4's published worked example.
//!
//! # Scope
//!
//! One paragraph, one line, no rule P1 segmentation: callers pass the exact text they mean, which for a
//! route is a single token that can contain no paragraph separator. The result is a diagnostic value. It
//! is never a route key, never a comparison key and never a redirect target.

use crate::manifest_route_bidi_table_v1::{
    BIDI_BRACKETS_V1, BIDI_CLASS_RANGES_V1, BIDI_MIRRORING_V1,
};
use crate::manifest_route_confusables::internal_skeleton_v1;
use crate::manifest_unicode_route_literals::pinned_decomposed_spelling_v1;

/// The UAX #9 profile this module implements, as a stable token.
pub const BIDI_PROFILE_V1: &str = "uax9-rev51-unicode18-through-l4";

/// The composed profile: UTS #39's own `skeleton`, both halves included.
pub const SKELETON_PROFILE_V1: &str = "uts39-rev34-skeleton-unicode18-uax9-through-l4";

/// The maximum explicit depth UAX #9 allows (rule X1: levels 0..=125).
const MAX_EXPLICIT_DEPTH: u8 = 125;

/// The sentinel level for a character rule X9 removes before level resolution and reordering.
const REMOVED_LEVEL: u8 = 0xFF;

/// A `Bidi_Class` value.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BidiClassV1 {
    /// `L` — left-to-right.
    L,
    /// `R` — right-to-left.
    R,
    /// `EN` — European number.
    En,
    /// `ES` — European separator.
    Es,
    /// `ET` — European terminator.
    Et,
    /// `AN` — Arabic number.
    An,
    /// `CS` — common separator.
    Cs,
    /// `B` — paragraph separator.
    B,
    /// `S` — segment separator.
    S,
    /// `WS` — white space.
    Ws,
    /// `ON` — other neutral.
    On,
    /// `LRE` — left-to-right embedding.
    Lre,
    /// `LRO` — left-to-right override.
    Lro,
    /// `AL` — Arabic letter.
    Al,
    /// `RLE` — right-to-left embedding.
    Rle,
    /// `RLO` — right-to-left override.
    Rlo,
    /// `PDF` — pop directional format.
    Pdf,
    /// `NSM` — non-spacing mark.
    Nsm,
    /// `BN` — boundary neutral.
    Bn,
    /// `FSI` — first strong isolate.
    Fsi,
    /// `LRI` — left-to-right isolate.
    Lri,
    /// `RLI` — right-to-left isolate.
    Rli,
    /// `PDI` — pop directional isolate.
    Pdi,
}

impl BidiClassV1 {
    /// The pinned numeric code, in the order the property data numbers it.
    #[must_use]
    pub const fn code(self) -> u8 {
        self as u8
    }

    /// The class for a pinned numeric code.
    #[must_use]
    pub const fn from_code(code: u8) -> Self {
        match code {
            0 => Self::L,
            1 => Self::R,
            2 => Self::En,
            3 => Self::Es,
            4 => Self::Et,
            5 => Self::An,
            6 => Self::Cs,
            7 => Self::B,
            8 => Self::S,
            9 => Self::Ws,
            10 => Self::On,
            11 => Self::Lre,
            12 => Self::Lro,
            13 => Self::Al,
            14 => Self::Rle,
            15 => Self::Rlo,
            16 => Self::Pdf,
            17 => Self::Nsm,
            18 => Self::Bn,
            19 => Self::Fsi,
            20 => Self::Lri,
            21 => Self::Rli,
            _ => Self::Pdi,
        }
    }

    /// Whether this is a strong right-to-left class, `R` or `AL`.
    #[must_use]
    pub const fn is_right_strong(self) -> bool {
        matches!(self, Self::R | Self::Al)
    }

    /// Whether rule X9 removes this class before levels are resolved.
    #[must_use]
    pub const fn is_removed_by_x9(self) -> bool {
        matches!(
            self,
            Self::Rle | Self::Lre | Self::Rlo | Self::Lro | Self::Pdf | Self::Bn
        )
    }

    /// Whether this is an isolate initiator.
    #[must_use]
    pub const fn is_isolate_initiator(self) -> bool {
        matches!(self, Self::Lri | Self::Rli | Self::Fsi)
    }

    /// Whether rule N1 treats this as a neutral or an isolate formatting character.
    #[must_use]
    pub const fn is_neutral_or_isolate(self) -> bool {
        matches!(
            self,
            Self::B | Self::S | Self::Ws | Self::On | Self::Fsi | Self::Lri | Self::Rli | Self::Pdi
        )
    }

    /// Whether rule N1 treats this as right-to-left for the purpose of resolving neutrals.
    #[must_use]
    pub const fn is_right_like(self) -> bool {
        matches!(self, Self::R | Self::Al | Self::En | Self::An)
    }

    /// The strong direction this class resolves to, if it is strong.
    #[must_use]
    pub const fn strong_direction(self) -> Option<BidiClassV1> {
        match self {
            Self::L => Some(Self::L),
            Self::R | Self::Al => Some(Self::R),
            _ => None,
        }
    }
}

/// The `Bidi_Class` of one scalar, from the pinned Unicode 18 data.
#[must_use]
pub fn bidi_class_v1(scalar: char) -> BidiClassV1 {
    let value = u32::from(scalar);
    let mut low = 0_usize;
    let mut high = BIDI_CLASS_RANGES_V1.len();
    while low < high {
        let middle = low + (high - low) / 2;
        let (start, end, code) = BIDI_CLASS_RANGES_V1[middle];
        if value < start {
            high = middle;
        } else if value > end {
            low = middle + 1;
        } else {
            return BidiClassV1::from_code(code);
        }
    }
    // The table tiles the whole code space, so this is unreachable for a `char`.
    BidiClassV1::L
}

/// The `Bidi_Mirroring_Glyph` of one scalar, when the pinned data gives it one.
#[must_use]
pub fn bidi_mirroring_glyph_v1(scalar: char) -> Option<char> {
    let value = u32::from(scalar);
    BIDI_MIRRORING_V1
        .binary_search_by_key(&value, |(source, _)| *source)
        .ok()
        .and_then(|index| char::from_u32(BIDI_MIRRORING_V1[index].1))
}

/// The `Bidi_Paired_Bracket` of one scalar and its type: 1 opens, 2 closes.
#[must_use]
pub fn bidi_paired_bracket_v1(scalar: char) -> Option<(char, u8)> {
    let value = u32::from(scalar);
    BIDI_BRACKETS_V1
        .binary_search_by_key(&value, |(source, _, _)| *source)
        .ok()
        .and_then(|index| {
            let (_, paired, kind) = BIDI_BRACKETS_V1[index];
            char::from_u32(paired).map(|bracket| (bracket, kind))
        })
}

/// The paragraph direction a caller asks for, per UAX #9 rules P2/P3 and HL1.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BidiParagraphDirectionV1 {
    /// Rule P2/P3: the first strong character decides, `L` when there is none.
    Auto,
    /// Protocol HL1 with level 0.
    LeftToRight,
    /// Protocol HL1 with level 1.
    RightToLeft,
}

/// The level of the character immediately before `index`, or the paragraph level (rule X10).
fn preceding_level(levels: &[u8], index: usize, paragraph_level: u8) -> u8 {
    for position in (0..index).rev() {
        if levels[position] != REMOVED_LEVEL {
            return levels[position];
        }
    }
    paragraph_level
}

/// The level of the character immediately after the sequence, or the paragraph level (rule X10).
fn following_level(
    classes: &[BidiClassV1],
    levels: &[u8],
    sequence: &[usize],
    paragraph_level: u8,
) -> u8 {
    let last = *sequence.last().expect("a sequence is never empty");
    if classes[last].is_isolate_initiator() && matching_pdi(classes, last).is_none() {
        return paragraph_level;
    }
    levels
        .iter()
        .skip(last + 1)
        .find(|level| **level != REMOVED_LEVEL)
        .copied()
        .unwrap_or(paragraph_level)
}

/// The resolved paragraph: one level per scalar and the visual order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BidiParagraphV1 {
    levels: Vec<u8>,
    visual: Vec<usize>,
    paragraph_level: u8,
}

impl BidiParagraphV1 {
    /// The paragraph level rules P2/P3 or HL1 produced.
    #[must_use]
    pub const fn paragraph_level(&self) -> u8 {
        self.paragraph_level
    }

    /// The resolved level of one scalar, or `None` when rule X9 removed it.
    #[must_use]
    pub fn level_at(&self, index: usize) -> Option<u8> {
        self.levels
            .get(index)
            .copied()
            .filter(|level| *level != REMOVED_LEVEL)
    }

    /// Every resolved level, with `0xFF` marking a character rule X9 removed.
    #[must_use]
    pub fn levels(&self) -> &[u8] {
        &self.levels
    }

    /// The visual order, as logical indices, of the characters rule X9 kept (rule L2).
    #[must_use]
    pub fn visual_order(&self) -> &[usize] {
        &self.visual
    }
}

/// Resolve one paragraph: rules P2/P3 (or HL1), X1 to X10, W1 to W7, N0 to N2, I1, I2, L1 and L2.
#[must_use]
pub fn resolve_bidi_paragraph_v1(
    text: &str,
    direction: BidiParagraphDirectionV1,
) -> BidiParagraphV1 {
    let scalars: Vec<char> = text.chars().collect();
    let structure: Vec<BidiClassV1> = scalars
        .iter()
        .map(|scalar| bidi_class_v1(*scalar))
        .collect();
    let mut types = structure.clone();
    let paragraph_level = paragraph_level_of(&structure, direction);
    let mut levels = vec![REMOVED_LEVEL; scalars.len()];
    explicit_levels(&structure, &mut types, &mut levels, paragraph_level);

    // X10 requires sos and eos to be computed from the levels X1 to X9 assigned, before any implicit
    // rule changes a level.
    let explicit = levels.clone();
    let (sequences, _) = isolating_run_sequences(&structure, &explicit);
    for sequence in &sequences {
        let level = explicit[*sequence.first().expect("non-empty")];
        let sos = boundary_type(
            level,
            preceding_level(&explicit, sequence[0], paragraph_level),
        );
        let eos = boundary_type(
            level,
            following_level(&structure, &explicit, sequence, paragraph_level),
        );
        resolve_sequence(
            &mut SequenceInput {
                scalars: &scalars,
                structure: &structure,
                types: &types,
                levels: &mut levels,
            },
            sequence,
            level,
            sos,
            eos,
        );
    }

    apply_l1(&structure, &mut levels, paragraph_level);
    let visual = reorder_l2(&levels);
    BidiParagraphV1 {
        levels,
        visual,
        paragraph_level,
    }
}

/// The strong type of the first strong character from `start`, skipping isolated runs (rule P2/P3).
fn first_strong_type(classes: &[BidiClassV1], start: usize, end: usize) -> Option<BidiClassV1> {
    let mut depth = 0_usize;
    for class in &classes[start..end] {
        if class.is_isolate_initiator() {
            depth += 1;
            continue;
        }
        if *class == BidiClassV1::Pdi {
            // A PDI without a matching initiator inside the scan is an ordinary character here.
            depth = depth.saturating_sub(1);
            continue;
        }
        if depth == 0
            && let Some(strong) = class.strong_direction()
        {
            return Some(strong);
        }
    }
    None
}

/// Rule P2/P3, or protocol HL1 when the caller fixes the direction.
fn paragraph_level_of(classes: &[BidiClassV1], direction: BidiParagraphDirectionV1) -> u8 {
    match direction {
        BidiParagraphDirectionV1::LeftToRight => 0,
        BidiParagraphDirectionV1::RightToLeft => 1,
        BidiParagraphDirectionV1::Auto => match first_strong_type(classes, 0, classes.len()) {
            Some(BidiClassV1::R) => 1,
            _ => 0,
        },
    }
}

/// One entry of the directional status stack that rules X1 to X8 maintain.
#[derive(Copy, Clone)]
struct DirectionalStatus {
    level: u8,
    override_type: Option<BidiClassV1>,
    isolate: bool,
}

/// The least greater odd level (rule X2).
const fn least_greater_odd(level: u8) -> u8 {
    (level + 1) | 1
}

/// The least greater even level (rule X3).
const fn least_greater_even(level: u8) -> u8 {
    (level + 2) & !1
}

/// Rules X1 to X8: explicit embedding levels, overrides and isolates.
///
/// Characters rule X9 removes keep `REMOVED_LEVEL`, because they take no part in level resolution,
/// neutral resolution or reordering. Isolate initiators and PDIs are *not* removed: they receive the
/// enclosing level and then act as neutrals, exactly as X5a to X6a describe.
fn explicit_levels(
    structure: &[BidiClassV1],
    types: &mut [BidiClassV1],
    levels: &mut [u8],
    paragraph_level: u8,
) {
    let mut stack = vec![DirectionalStatus {
        level: paragraph_level,
        override_type: None,
        isolate: false,
    }];
    let mut overflow_isolate = 0_usize;
    let mut overflow_embedding = 0_usize;
    let mut valid_isolate = 0_usize;

    for index in 0..structure.len() {
        let class = structure[index];
        let current = stack.last().copied().expect("the stack never empties");
        match class {
            BidiClassV1::Rle | BidiClassV1::Lre | BidiClassV1::Rlo | BidiClassV1::Lro => {
                let new_level = match class {
                    BidiClassV1::Rle | BidiClassV1::Rlo => least_greater_odd(current.level),
                    _ => least_greater_even(current.level),
                };
                if new_level <= MAX_EXPLICIT_DEPTH
                    && overflow_isolate == 0
                    && overflow_embedding == 0
                {
                    let override_type = match class {
                        BidiClassV1::Rlo => Some(BidiClassV1::R),
                        BidiClassV1::Lro => Some(BidiClassV1::L),
                        _ => None,
                    };
                    stack.push(DirectionalStatus {
                        level: new_level,
                        override_type,
                        isolate: false,
                    });
                } else if overflow_isolate == 0 {
                    overflow_embedding += 1;
                }
            }
            BidiClassV1::Rli | BidiClassV1::Lri | BidiClassV1::Fsi => {
                levels[index] = current.level;
                // X5a to X5c: an override in force resets the isolate initiator's own type too, so
                // it is no longer a neutral when rules N1 and N2 run.
                if let Some(override_type) = current.override_type {
                    types[index] = override_type;
                }
                let right_to_left = match class {
                    BidiClassV1::Rli => true,
                    BidiClassV1::Lri => false,
                    _ => matches!(
                        first_strong_type(
                            structure,
                            index + 1,
                            matching_pdi(structure, index).unwrap_or(structure.len()),
                        ),
                        Some(BidiClassV1::R)
                    ),
                };
                let new_level = if right_to_left {
                    least_greater_odd(current.level)
                } else {
                    least_greater_even(current.level)
                };
                if new_level <= MAX_EXPLICIT_DEPTH
                    && overflow_isolate == 0
                    && overflow_embedding == 0
                {
                    stack.push(DirectionalStatus {
                        level: new_level,
                        override_type: None,
                        isolate: true,
                    });
                    valid_isolate += 1;
                } else {
                    overflow_isolate += 1;
                }
            }
            BidiClassV1::Pdi => {
                if overflow_isolate > 0 {
                    overflow_isolate -= 1;
                } else if valid_isolate > 0 {
                    overflow_embedding = 0;
                    while !stack.last().copied().expect("non-empty").isolate {
                        stack.pop();
                    }
                    stack.pop();
                    valid_isolate -= 1;
                }
                levels[index] = stack.last().copied().expect("non-empty").level;
            }
            BidiClassV1::Pdf => {
                if overflow_isolate > 0 {
                    // An unmatched PDF inside an overflow isolate changes nothing.
                } else if overflow_embedding > 0 {
                    overflow_embedding -= 1;
                } else if stack.len() >= 2 && !stack.last().copied().expect("non-empty").isolate {
                    stack.pop();
                }
            }
            BidiClassV1::B => {
                levels[index] = paragraph_level;
            }
            BidiClassV1::Bn => {
                // Rule X6 leaves boundary neutrals untouched; X9 removes them.
            }
            _ => {
                levels[index] = current.level;
                if let Some(override_type) = current.override_type {
                    types[index] = override_type;
                }
            }
        }
    }
}

/// Rule BD9: the matching PDI of an isolate initiator, when it has one in this paragraph.
fn matching_pdi(classes: &[BidiClassV1], initiator: usize) -> Option<usize> {
    let mut depth = 1_usize;
    for (index, class) in classes.iter().enumerate().skip(initiator + 1) {
        if class.is_isolate_initiator() {
            depth += 1;
        } else if *class == BidiClassV1::Pdi {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
    }
    None
}

/// Rule BD7: the maximal runs of equal level over the characters rule X9 kept.
fn level_runs(levels: &[u8]) -> Vec<Vec<usize>> {
    let mut runs: Vec<Vec<usize>> = Vec::new();
    for (index, level) in levels.iter().enumerate() {
        if *level == REMOVED_LEVEL {
            continue;
        }
        match runs.last_mut() {
            Some(run) if levels[*run.last().expect("non-empty")] == *level => run.push(index),
            _ => runs.push(vec![index]),
        }
    }
    runs
}

/// Rule X10 and BD13: the isolating run sequences of one paragraph.
fn isolating_run_sequences(classes: &[BidiClassV1], levels: &[u8]) -> (Vec<Vec<usize>>, u8) {
    let runs = level_runs(levels);
    let mut run_of = vec![usize::MAX; classes.len()];
    for (id, run) in runs.iter().enumerate() {
        for index in run {
            run_of[*index] = id;
        }
    }

    let mut successor = vec![None; runs.len()];
    let mut has_predecessor = vec![false; runs.len()];
    for (id, run) in runs.iter().enumerate() {
        let last = *run.last().expect("non-empty");
        if classes[last].is_isolate_initiator()
            && let Some(pdi) = matching_pdi(classes, last)
        {
            let next = run_of[pdi];
            successor[id] = Some(next);
            has_predecessor[next] = true;
        }
    }

    let mut sequences = Vec::new();
    for (start, has_pred) in has_predecessor.iter().enumerate() {
        if *has_pred {
            continue;
        }
        let mut sequence = Vec::new();
        let mut current = Some(start);
        while let Some(id) = current {
            sequence.extend(runs[id].iter().copied());
            current = successor[id];
        }
        sequences.push(sequence);
    }

    let paragraph_level = runs
        .first()
        .and_then(|run| run.first())
        .map_or(0, |index| levels[*index]);
    (sequences, paragraph_level)
}

/// The sos or eos type of a run sequence: `R` when the greater of the two levels is odd.
fn boundary_type(level: u8, other: u8) -> BidiClassV1 {
    if level.max(other) % 2 == 1 {
        BidiClassV1::R
    } else {
        BidiClassV1::L
    }
}

/// One paragraph's arrays, shared by the sequence resolver.
struct SequenceInput<'a> {
    scalars: &'a [char],
    structure: &'a [BidiClassV1],
    types: &'a [BidiClassV1],
    levels: &'a mut [u8],
}

/// Resolve one isolating run sequence: rules W1 to W7, N0 to N2, I1 and I2.
fn resolve_sequence(
    input: &mut SequenceInput<'_>,
    sequence: &[usize],
    level: u8,
    sos: BidiClassV1,
    eos: BidiClassV1,
) {
    let scalars = input.scalars;
    let structure = input.structure;
    let levels = &mut *input.levels;
    let mut resolved: Vec<BidiClassV1> = sequence.iter().map(|index| input.types[*index]).collect();
    let embedding = if level.is_multiple_of(2) {
        BidiClassV1::L
    } else {
        BidiClassV1::R
    };

    // W1: a non-spacing mark takes the type of the previous character, or sos.
    for position in 0..resolved.len() {
        if resolved[position] != BidiClassV1::Nsm {
            continue;
        }
        resolved[position] = if position == 0 {
            sos
        } else {
            let previous = resolved[position - 1];
            if previous.is_isolate_initiator() || previous == BidiClassV1::Pdi {
                BidiClassV1::On
            } else {
                previous
            }
        };
    }

    // W2 and W3, over the strong types as they stood before W3 rewrote `AL` to `R`.
    let mut raw_strong = sos;
    for class in resolved.iter_mut() {
        match *class {
            BidiClassV1::En => {
                if raw_strong == BidiClassV1::Al {
                    *class = BidiClassV1::An;
                }
            }
            BidiClassV1::Al => {
                *class = BidiClassV1::R;
                raw_strong = BidiClassV1::Al;
                continue;
            }
            BidiClassV1::L => raw_strong = BidiClassV1::L,
            BidiClassV1::R => raw_strong = BidiClassV1::R,
            _ => continue,
        }
    }

    // W4: a separator between two numbers of the same kind becomes that number.
    for position in 1..resolved.len().saturating_sub(1) {
        let before = resolved[position - 1];
        let after = resolved[position + 1];
        match resolved[position] {
            BidiClassV1::Es if before == BidiClassV1::En && after == BidiClassV1::En => {
                resolved[position] = BidiClassV1::En;
            }
            BidiClassV1::Cs if before == BidiClassV1::En && after == BidiClassV1::En => {
                resolved[position] = BidiClassV1::En;
            }
            BidiClassV1::Cs if before == BidiClassV1::An && after == BidiClassV1::An => {
                resolved[position] = BidiClassV1::An;
            }
            _ => {}
        }
    }

    // W5: a run of terminators next to a European number becomes that number.
    let mut position = 0_usize;
    while position < resolved.len() {
        if resolved[position] != BidiClassV1::Et {
            position += 1;
            continue;
        }
        let start = position;
        while position < resolved.len() && resolved[position] == BidiClassV1::Et {
            position += 1;
        }
        let adjacent = (start > 0 && resolved[start - 1] == BidiClassV1::En)
            || (position < resolved.len() && resolved[position] == BidiClassV1::En);
        if adjacent {
            for entry in &mut resolved[start..position] {
                *entry = BidiClassV1::En;
            }
        }
    }

    // W6: any remaining separator or terminator is an other-neutral.
    for class in resolved.iter_mut() {
        if matches!(*class, BidiClassV1::Es | BidiClassV1::Et | BidiClassV1::Cs) {
            *class = BidiClassV1::On;
        }
    }

    // W7: a European number after a left-to-right strong type becomes left-to-right.
    let mut strong = sos;
    for class in resolved.iter_mut() {
        match *class {
            BidiClassV1::L => strong = BidiClassV1::L,
            BidiClassV1::R => strong = BidiClassV1::R,
            BidiClassV1::En if strong == BidiClassV1::L => *class = BidiClassV1::L,
            _ => {}
        }
    }

    apply_n0(scalars, structure, sequence, &mut resolved, embedding, sos);
    apply_n1_n2(&mut resolved, embedding, sos, eos);

    // I1 and I2: the resolved types now set the level of every character in the sequence.
    for (position, class) in resolved.iter().enumerate() {
        let index = sequence[position];
        let current = levels[index];
        let bump = if current.is_multiple_of(2) {
            match *class {
                BidiClassV1::R => 1,
                BidiClassV1::An | BidiClassV1::En => 2,
                _ => 0,
            }
        } else {
            match *class {
                BidiClassV1::L | BidiClassV1::En | BidiClassV1::An => 1,
                _ => 0,
            }
        };
        levels[index] = current + bump;
    }
}

/// The direction a non-neutral resolved type stands for, for rules N1 and N2.
fn direction_of(class: BidiClassV1) -> BidiClassV1 {
    if class == BidiClassV1::L {
        BidiClassV1::L
    } else {
        BidiClassV1::R
    }
}

/// BD16 pairs brackets across canonical equivalence, which is why `U+2329` opens and `U+3009` closes.
fn bracket_equivalent(expected: char, actual: char) -> bool {
    expected == actual
        || pinned_decomposed_spelling_v1(&expected.to_string())
            == pinned_decomposed_spelling_v1(&actual.to_string())
}

/// The strong direction rule N0 sees in a resolved type: `EN` and `AN` count as strong `R`.
fn n0_strong(class: BidiClassV1) -> Option<BidiClassV1> {
    match class {
        BidiClassV1::L => Some(BidiClassV1::L),
        BidiClassV1::R | BidiClassV1::Al | BidiClassV1::En | BidiClassV1::An => {
            Some(BidiClassV1::R)
        }
        _ => None,
    }
}

/// Rule N0 and BD16: paired brackets take the direction their context implies.
fn apply_n0(
    scalars: &[char],
    classes: &[BidiClassV1],
    sequence: &[usize],
    resolved: &mut [BidiClassV1],
    embedding: BidiClassV1,
    sos: BidiClassV1,
) {
    /// BD16 stops pairing once this many openings are unclosed.
    const MAX_OPENINGS: usize = 63;

    let mut openings: Vec<(usize, char)> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for position in 0..sequence.len() {
        // A bracket is only a bracket while its type is still other-neutral: an override has already
        // turned it into a strong left-to-right or right-to-left character, and BD16 does not pair those.
        if resolved[position] != BidiClassV1::On {
            continue;
        }
        let Some((paired, kind)) = bidi_paired_bracket_v1(scalars[sequence[position]]) else {
            continue;
        };
        let scalar = scalars[sequence[position]];
        if kind == 1 {
            if openings.len() == MAX_OPENINGS {
                break;
            }
            openings.push((position, paired));
        } else if let Some(at) = openings
            .iter()
            .rposition(|(_, expected)| bracket_equivalent(*expected, scalar))
        {
            let (open, _) = openings[at];
            pairs.push((open, position));
            openings.truncate(at);
        }
    }
    pairs.sort_unstable();

    let opposite = if embedding == BidiClassV1::L {
        BidiClassV1::R
    } else {
        BidiClassV1::L
    };
    for (open, close) in pairs {
        let mut matches_embedding = false;
        let mut matches_opposite = false;
        for class in &resolved[open + 1..close] {
            // N0 treats EN and AN as a strong `R` both inside the pair and when searching backwards.
            match n0_strong(*class) {
                Some(direction) if direction == embedding => matches_embedding = true,
                Some(_) => matches_opposite = true,
                None => {}
            }
        }
        let target = if matches_embedding {
            Some(embedding)
        } else if matches_opposite {
            // N0.c.1: the strong type before the opening bracket decides, `sos` when there is none.
            let mut preceding = sos;
            for position in (0..open).rev() {
                if let Some(direction) = n0_strong(resolved[position]) {
                    preceding = direction;
                    break;
                }
            }
            if preceding == opposite {
                Some(opposite)
            } else {
                Some(embedding)
            }
        } else {
            None
        };
        let Some(target) = target else {
            continue;
        };
        resolved[open] = target;
        resolved[close] = target;
        // N0's final clause: original non-spacing marks that follow a changed bracket follow it.
        for position in [open, close] {
            let mut next = position + 1;
            while next < sequence.len() && classes[sequence[next]] == BidiClassV1::Nsm {
                resolved[next] = target;
                next += 1;
            }
        }
    }
}

/// Rules N1 and N2: a neutral sequence takes a shared direction, or the embedding direction.
fn apply_n1_n2(
    resolved: &mut [BidiClassV1],
    embedding: BidiClassV1,
    sos: BidiClassV1,
    eos: BidiClassV1,
) {
    let mut position = 0_usize;
    while position < resolved.len() {
        if !resolved[position].is_neutral_or_isolate() {
            position += 1;
            continue;
        }
        let start = position;
        while position < resolved.len() && resolved[position].is_neutral_or_isolate() {
            position += 1;
        }
        let before = if start == 0 {
            sos
        } else {
            direction_of(resolved[start - 1])
        };
        let after = if position == resolved.len() {
            eos
        } else {
            direction_of(resolved[position])
        };
        let target = if before == after { before } else { embedding };
        for class in &mut resolved[start..position] {
            *class = target;
        }
    }
}

/// Whether rule L1 resets this class to the paragraph level next to a separator or at the line end.
fn is_l1_white_space(class: BidiClassV1) -> bool {
    class == BidiClassV1::Ws || class.is_isolate_initiator() || class == BidiClassV1::Pdi
}

/// Rule L1: separators, and the whitespace next to them or at the end of the line, take the
/// paragraph level.
fn apply_l1(classes: &[BidiClassV1], levels: &mut [u8], paragraph_level: u8) {
    let reset = |levels: &mut [u8], index: usize| {
        if levels[index] != REMOVED_LEVEL {
            levels[index] = paragraph_level;
        }
    };
    for index in 0..classes.len() {
        if levels[index] != REMOVED_LEVEL
            && matches!(classes[index], BidiClassV1::B | BidiClassV1::S)
        {
            reset(levels, index);
        }
    }
    for index in 0..classes.len() {
        if levels[index] == REMOVED_LEVEL
            || !matches!(classes[index], BidiClassV1::B | BidiClassV1::S)
        {
            continue;
        }
        let mut back = index;
        while back > 0 {
            if levels[back - 1] == REMOVED_LEVEL {
                back -= 1;
                continue;
            }
            if !is_l1_white_space(classes[back - 1]) {
                break;
            }
            back -= 1;
        }
        for position in back..index {
            reset(levels, position);
        }
    }
    let mut end = classes.len();
    while end > 0 {
        if levels[end - 1] == REMOVED_LEVEL {
            end -= 1;
            continue;
        }
        if !is_l1_white_space(classes[end - 1]) {
            break;
        }
        end -= 1;
    }
    for position in end..classes.len() {
        reset(levels, position);
    }
}

/// Rule L2: reverse every run at or above each level, from the highest down to the lowest odd.
fn reorder_l2(levels: &[u8]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..levels.len())
        .filter(|index| levels[*index] != REMOVED_LEVEL)
        .collect();
    let Some(highest) = order.iter().map(|index| levels[*index]).max() else {
        return order;
    };
    let Some(lowest_odd) = order
        .iter()
        .map(|index| levels[*index])
        .filter(|level| level % 2 == 1)
        .min()
    else {
        return order;
    };
    for level in (lowest_odd..=highest).rev() {
        let mut position = 0_usize;
        while position < order.len() {
            if levels[order[position]] < level {
                position += 1;
                continue;
            }
            let start = position;
            while position < order.len() && levels[order[position]] >= level {
                position += 1;
            }
            order[start..position].reverse();
        }
    }
    order
}

/// Rule L3: combining marks that ended up before their base character move after it.
///
/// In the visual order rule L2 produces, a right-to-left cluster reads as marks then base. L3 restores
/// the rendering order the platform expects: the base first, then its marks **in their logical order**.
/// Only clusters whose resolved level is odd are affected, which is exactly the right-to-left case the
/// rule describes, and only `NSM` characters are moved, because they are the only class that takes its
/// direction from the base. A spacing or enclosing mark has a class of its own and is left alone.
///
/// The whole cluster is reversed rather than the base being lifted over the marks: L2 reversed the
/// cluster as a unit, so reversing it back is what restores logical order. Lifting the base alone would
/// leave two marks of equal combining class in the wrong order, and because canonical reordering cannot
/// separate marks that share a combining class, that error would survive into the skeleton.
fn apply_l3(visual: &mut [usize], classes: &[BidiClassV1], levels: &[u8]) {
    let mut position = 0_usize;
    while position < visual.len() {
        let index = visual[position];
        let class = classes[index];
        let level = levels[index];
        if class != BidiClassV1::Nsm || level.is_multiple_of(2) {
            position += 1;
            continue;
        }
        let start = position;
        while position < visual.len()
            && classes[visual[position]] == BidiClassV1::Nsm
            && levels[visual[position]] == level
        {
            position += 1;
        }
        // A mark run with no base after it inside this level run belongs to nothing here, so it stays.
        if position >= visual.len() || levels[visual[position]] != level {
            continue;
        }
        visual[start..=position].reverse();
        position += 1;
    }
}

/// UTS #39 revision 34 §4 `bidiSkeleton(LTR, X)`.
///
/// Rules P2/P3 with paragraph level 0 (protocol HL1 for `LTR`), then the algorithm through L2, then L3,
/// then L4 mirroring, and finally the accepted `internalSkeleton`. This is the standard `skeleton`
/// function, so equal results mean the two spellings are confusable in the sense §4 defines.
///
/// The result is a diagnostic value: never a route key, a comparison key or a redirect target.
#[must_use]
pub fn bidi_skeleton_v1(text: &str) -> String {
    let scalars: Vec<char> = text.chars().collect();
    let paragraph = resolve_bidi_paragraph_v1(text, BidiParagraphDirectionV1::LeftToRight);
    let levels = paragraph.levels().to_vec();
    let classes: Vec<BidiClassV1> = scalars
        .iter()
        .map(|scalar| bidi_class_v1(*scalar))
        .collect();

    // R: the visual order rule L2 produced.
    let mut visual = paragraph.visual_order().to_vec();

    // R': rule L3.
    apply_l3(&mut visual, &classes, &levels);

    // R'': rule L4, mirroring every character whose resolved directionality is right-to-left.
    let mut reordered = String::with_capacity(text.len());
    for index in visual {
        let scalar = scalars[index];
        let mirrored = if levels[index] % 2 == 1 {
            bidi_mirroring_glyph_v1(scalar).unwrap_or(scalar)
        } else {
            scalar
        };
        reordered.push(mirrored);
    }

    internal_skeleton_v1(&reordered)
}
