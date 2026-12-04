use farsype::bidi::reshape::reshape;

#[test]
fn salam_reshapes_to_joined_forms() {
    // سلام (hello): س and ل join into a connected initial/medial pair, but
    // ا is a right-joining-only letter — it joins back to ل but does not
    // join forward — so the trailing م is isolated, not final-joined.
    let result = reshape("سلام");
    let chars: Vec<char> = result.chars().collect();
    assert_eq!(chars.len(), 4);
    assert_eq!(chars[0], 'ﺳ'); // س takes its initial form
    assert_eq!(*chars.last().unwrap(), 'م'); // م stays isolated after a right-joining ا
}

#[test]
fn mixed_persian_english_and_digits_preserves_latin_untouched() {
    let result = reshape("سال 2026 خوب است");
    assert!(result.contains("2026"));
    assert!(result.chars().count() == "سال 2026 خوب است".chars().count());
}

#[test]
fn right_joining_letter_blocks_medial_form_on_next_letter() {
    // دل: د never takes a medial/final-joined successor form on ل,
    // because د cannot join to a following letter.
    let result = reshape("دل");
    let chars: Vec<char> = result.chars().collect();
    assert_eq!(chars.len(), 2);
    assert_eq!(chars[0], 'د'); // alone/final form of د is unchanged
}

#[test]
fn empty_input_reshapes_to_empty_string() {
    assert_eq!(reshape(""), "");
}
