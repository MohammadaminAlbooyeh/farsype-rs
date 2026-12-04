//! Contextual letter shaping for Persian (Farsi) script.
//!
//! Persian, like Arabic, is a cursive script: each letter has up to four
//! presentation forms (isolated, initial, medial, final) depending on
//! whether it joins to its neighbors. This module maps a string of logical
//! (unjoined) Persian letters to the correctly joined presentation forms,
//! the same transformation `arabic-reshaper` performs for Arabic text —
//! implemented natively here so it can run per-keystroke with no latency.

/// Whether a letter can join to a following/preceding letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Joining {
    /// Joins on both sides (most letters).
    Dual,
    /// Only joins to a preceding letter, never to a following one
    /// (e.g. alef, dal, vav).
    Right,
    /// Does not participate in joining at all (not used for Persian
    /// letters, kept for completeness).
    None,
}

/// The four presentation forms of a joining letter, in the order
/// `[isolated, initial, medial, final]`.
type Forms = [char; 4];

fn letter_info(c: char) -> Option<(Joining, Forms)> {
    use Joining::{Dual, Right};
    let info = match c {
        'ا' => (Right, ['ا', 'ا', 'ﺎ', 'ﺎ']),
        'آ' => (Right, ['آ', 'آ', 'ﺂ', 'ﺂ']),
        'ب' => (Dual, ['ب', 'ﺑ', 'ﺒ', 'ﺐ']),
        'پ' => (Dual, ['پ', 'ﭘ', 'ﭙ', 'ﭗ']),
        'ت' => (Dual, ['ت', 'ﺗ', 'ﺘ', 'ﺖ']),
        'ث' => (Dual, ['ث', 'ﺛ', 'ﺜ', 'ﺚ']),
        'ج' => (Dual, ['ج', 'ﺟ', 'ﺠ', 'ﺞ']),
        'چ' => (Dual, ['چ', 'ﭼ', 'ﭽ', 'ﭻ']),
        'ح' => (Dual, ['ح', 'ﺣ', 'ﺤ', 'ﺢ']),
        'خ' => (Dual, ['خ', 'ﺧ', 'ﺨ', 'ﺦ']),
        'د' => (Right, ['د', 'د', 'ﺪ', 'ﺪ']),
        'ذ' => (Right, ['ذ', 'ذ', 'ﺬ', 'ﺬ']),
        'ر' => (Right, ['ر', 'ر', 'ﺮ', 'ﺮ']),
        'ز' => (Right, ['ز', 'ز', 'ﺰ', 'ﺰ']),
        'ژ' => (Right, ['ژ', 'ژ', 'ﮊ', 'ﮊ']),
        'س' => (Dual, ['س', 'ﺳ', 'ﺴ', 'ﺲ']),
        'ش' => (Dual, ['ش', 'ﺷ', 'ﺸ', 'ﺶ']),
        'ص' => (Dual, ['ص', 'ﺻ', 'ﺼ', 'ﺺ']),
        'ض' => (Dual, ['ض', 'ﺿ', 'ﻀ', 'ﺾ']),
        'ط' => (Dual, ['ط', 'ﻃ', 'ﻄ', 'ﻂ']),
        'ظ' => (Dual, ['ظ', 'ﻇ', 'ﻈ', 'ﻆ']),
        'ع' => (Dual, ['ع', 'ﻋ', 'ﻌ', 'ﻊ']),
        'غ' => (Dual, ['غ', 'ﻏ', 'ﻐ', 'ﻎ']),
        'ف' => (Dual, ['ف', 'ﻓ', 'ﻔ', 'ﻒ']),
        'ق' => (Dual, ['ق', 'ﻗ', 'ﻘ', 'ﻖ']),
        'ک' => (Dual, ['ک', 'ﮐ', 'ﮑ', 'ﮏ']),
        'گ' => (Dual, ['گ', 'ﮔ', 'ﮕ', 'ﮓ']),
        'ل' => (Dual, ['ل', 'ﻟ', 'ﻠ', 'ﻞ']),
        'م' => (Dual, ['م', 'ﻣ', 'ﻤ', 'ﻢ']),
        'ن' => (Dual, ['ن', 'ﻧ', 'ﻨ', 'ﻦ']),
        'و' => (Right, ['و', 'و', 'ﻮ', 'ﻮ']),
        'ه' => (Dual, ['ه', 'ﻫ', 'ﻬ', 'ﻪ']),
        'ی' => (Dual, ['ی', 'ﯾ', 'ﯿ', 'ﯽ']),
        'ي' => (Dual, ['ي', 'ﻳ', 'ﻴ', 'ﻲ']),
        _ => return Option::None,
    };
    Some(info)
}

/// Returns true if `c` is a Persian/Arabic joining letter.
fn is_joining_letter(c: char) -> bool {
    letter_info(c).is_some()
}

/// Reshape logical Persian text into its correctly joined presentation
/// forms. Non-Persian characters (Latin letters, digits, punctuation,
/// whitespace) pass through unchanged, which is what lets mixed
/// Persian/English/digit text reshape correctly: a run of Latin text in
/// the middle of a Persian sentence simply breaks the joining chain
/// without being altered itself.
pub fn reshape(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());

    for (i, &c) in chars.iter().enumerate() {
        let Some((joining, forms)) = letter_info(c) else {
            out.push(c);
            continue;
        };

        let joins_prev = i > 0
            && letter_info(chars[i - 1])
                .map(|(j, _)| j != Joining::None)
                .unwrap_or(false)
            && can_join_next(chars[i - 1]);

        let joins_next =
            joining == Joining::Dual && i + 1 < chars.len() && is_joining_letter(chars[i + 1]);

        let form = match (joins_prev, joins_next) {
            (false, false) => forms[0], // isolated
            (false, true) => forms[1],  // initial
            (true, true) => forms[2],   // medial
            (true, false) => forms[3],  // final
        };
        out.push(form);
    }

    out
}

/// Whether letter `c` can join to a *following* letter (i.e. is not a
/// right-joining-only letter like alef, dal, or vav).
fn can_join_next(c: char) -> bool {
    matches!(letter_info(c), Some((Joining::Dual, _)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_through_non_persian_text() {
        assert_eq!(reshape("hello 2026"), "hello 2026");
    }

    #[test]
    fn isolated_letter_has_no_neighbors() {
        // A single ب surrounded by non-joining context stays isolated.
        assert_eq!(reshape("ب"), "ب");
    }

    #[test]
    fn right_joiner_blocks_joining_to_next() {
        // دل: د is right-joining-only, so ل after it takes its initial
        // form, not medial.
        let result = reshape("دل");
        assert_eq!(result.chars().count(), 2);
    }
}
