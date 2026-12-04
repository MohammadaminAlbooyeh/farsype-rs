//! Interactive, per-keystroke cursor logic for bidirectional text.
//!
//! `unicode-bidi` computes the visual order of a *finished* paragraph. A
//! typing test needs the opposite framing: the logical position (how many
//! characters have been typed, in text order) is what advances with each
//! keystroke, but the cursor must be *drawn* at the correct visual column,
//! which can jump backwards (entering an RTL run) or forwards (an LTR run
//! embedded inside Persian text, e.g. a Latin product name or a year like
//! "2026") as typing progresses.
//!
//! This module keeps the simple logical counter for input handling and
//! recomputes the visual column from `unicode-bidi`'s reordering only when
//! rendering, so the two concerns — "how much has the user typed" and
//! "where does that put the cursor on screen" — stay decoupled.

use unicode_bidi::{BidiInfo, Level};

/// Tracks how many characters of the target have been typed (the logical
/// cursor) and exposes the corresponding visual column for rendering.
pub struct CursorState {
    /// Logical index into the target text: how many characters have been
    /// typed so far. This is what input handling advances/retreats.
    logical: usize,
    /// Per-character embedding levels, computed once from the target
    /// text's bidi runs.
    levels: Vec<Level>,
    /// Visual order of logical indices: `visual_order[v] == logical index
    /// drawn at visual column v`.
    visual_order: Vec<usize>,
    len: usize,
}

impl CursorState {
    pub fn new(target: &[char]) -> Self {
        let text: String = target.iter().collect();
        let bidi_info = BidiInfo::new(&text, None);

        // `BidiInfo::levels` is indexed by byte offset, not by char, since
        // the underlying text is UTF-8; multi-byte Persian characters span
        // several bytes each. Re-index down to one level per `char` by
        // reading the level at each character's starting byte offset.
        let levels: Vec<Level> = text
            .char_indices()
            .map(|(byte_idx, _)| {
                bidi_info
                    .levels
                    .get(byte_idx)
                    .copied()
                    .unwrap_or_else(Level::ltr)
            })
            .collect();

        let visual_order = visual_order_from_levels(&levels);

        Self {
            logical: 0,
            levels,
            visual_order,
            len: target.len(),
        }
    }

    pub fn position(&self) -> usize {
        self.logical
    }

    pub fn advance(&mut self) {
        if self.logical < self.len {
            self.logical += 1;
        }
    }

    pub fn retreat(&mut self) {
        if self.logical > 0 {
            self.logical -= 1;
        }
    }

    /// Whether the character at visual column `v` is part of a
    /// right-to-left run.
    pub fn is_rtl_at(&self, visual_col: usize) -> bool {
        self.visual_order
            .get(visual_col)
            .and_then(|&logical_idx| self.levels.get(logical_idx))
            .map(|level| level.is_rtl())
            .unwrap_or(false)
    }

    /// The visual column the cursor should be drawn at, given that
    /// `self.logical` characters have been typed so far. The cursor sits
    /// just *after* the most recently typed logical character in visual
    /// space — which, in a right-to-left run, is one column to its left,
    /// not its right.
    pub fn visual_column(&self) -> usize {
        if self.logical == 0 {
            return self.first_visual_column();
        }

        let last_typed_logical = self.logical - 1;
        let Some(visual_of_last) = self
            .visual_order
            .iter()
            .position(|&logical_idx| logical_idx == last_typed_logical)
        else {
            return self.len;
        };

        let rtl = self.levels[last_typed_logical].is_rtl();
        if rtl {
            visual_of_last.saturating_sub(1) // cursor appears to the left of the glyph on screen
        } else {
            visual_of_last + 1 // cursor appears to the right of the glyph
        }
    }

    /// The visual position of the very first logical character, used
    /// before anything has been typed. In an RTL paragraph this is the
    /// rightmost visual column, not column 0.
    fn first_visual_column(&self) -> usize {
        self.visual_order
            .iter()
            .position(|&logical_idx| logical_idx == 0)
            .unwrap_or(0)
    }

    /// The order to render characters on screen: `render_order()[v]` is
    /// the logical index of the character that belongs at visual column
    /// `v`.
    pub fn render_order(&self) -> &[usize] {
        &self.visual_order
    }
}

/// Reorders logical indices into visual order from their embedding
/// levels, following the standard "reverse each maximal run of levels >=
/// a decreasing threshold" rule (UAX #9 rule L2), applied per visual line.
fn visual_order_from_levels(levels: &[Level]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..levels.len()).collect();
    if levels.is_empty() {
        return order;
    }

    let max_level = levels.iter().map(|l| l.number()).max().unwrap_or(0);
    let min_odd = levels
        .iter()
        .map(|l| l.number())
        .filter(|n| n % 2 == 1)
        .min()
        .unwrap_or(max_level + 1);

    let mut level = max_level;
    while level >= min_odd {
        let mut i = 0;
        while i < order.len() {
            if levels[order[i]].number() >= level {
                let start = i;
                while i < order.len() && levels[order[i]].number() >= level {
                    i += 1;
                }
                order[start..i].reverse();
            } else {
                i += 1;
            }
        }
        if level == 0 {
            break;
        }
        level -= 1;
    }

    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_ltr_cursor_moves_forward() {
        let target: Vec<char> = "hello".chars().collect();
        let mut cursor = CursorState::new(&target);
        assert_eq!(cursor.visual_column(), 0);
        cursor.advance();
        assert_eq!(cursor.visual_column(), 1);
        cursor.advance();
        assert_eq!(cursor.visual_column(), 2);
    }

    #[test]
    fn pure_rtl_cursor_starts_at_rightmost_column() {
        let target: Vec<char> = "سلام".chars().collect();
        let cursor = CursorState::new(&target);
        // Before typing anything, the cursor sits at the rightmost visual
        // column (logical index 0 renders on the right in an RTL run).
        assert_eq!(cursor.first_visual_column(), target.len() - 1);
    }

    #[test]
    fn rtl_cursor_moves_leftward_as_typing_progresses() {
        let target: Vec<char> = "سلام".chars().collect();
        let mut cursor = CursorState::new(&target);
        let start = cursor.visual_column();
        cursor.advance();
        let after_one = cursor.visual_column();
        assert!(
            after_one < start,
            "RTL cursor should move left on screen as logical position advances"
        );
    }

    #[test]
    fn mixed_persian_and_latin_digits_round_trip_all_characters() {
        // A Persian sentence containing an embedded Latin year, the case
        // that breaks naive RTL implementations.
        let target: Vec<char> = "سال 2026 خوب است".chars().collect();
        let cursor = CursorState::new(&target);
        let mut seen: Vec<usize> = cursor.render_order().to_vec();
        seen.sort_unstable();
        let expected: Vec<usize> = (0..target.len()).collect();
        assert_eq!(
            seen, expected,
            "every logical character must appear exactly once in visual order"
        );
    }

    #[test]
    fn backspace_retreats_logical_position() {
        let target: Vec<char> = "abc".chars().collect();
        let mut cursor = CursorState::new(&target);
        cursor.advance();
        cursor.advance();
        assert_eq!(cursor.position(), 2);
        cursor.retreat();
        assert_eq!(cursor.position(), 1);
    }
}
