use farsype::bidi::cursor::CursorState;

#[test]
fn pure_english_text_visual_order_matches_logical_order() {
    let target: Vec<char> = "hello world".chars().collect();
    let cursor = CursorState::new(&target);
    let order = cursor.render_order();
    assert_eq!(order, &(0..target.len()).collect::<Vec<_>>());
}

#[test]
fn pure_persian_text_visual_order_is_reversed() {
    let target: Vec<char> = "سلام".chars().collect();
    let cursor = CursorState::new(&target);
    let order = cursor.render_order();
    let expected: Vec<usize> = (0..target.len()).rev().collect();
    assert_eq!(order, &expected[..]);
}

#[test]
fn mixed_persian_english_digit_text_keeps_every_character_exactly_once() {
    let target: Vec<char> = "این یک تست 2026 با English است".chars().collect();
    let cursor = CursorState::new(&target);
    let mut order = cursor.render_order().to_vec();
    order.sort_unstable();
    assert_eq!(order, (0..target.len()).collect::<Vec<_>>());
}

#[test]
fn mixed_text_embedded_latin_run_stays_in_left_to_right_order() {
    // Inside the RTL paragraph, the embedded Latin word "English" must
    // still read left-to-right internally, even though the paragraph
    // around it is right-to-left.
    let text = "این English است";
    let target: Vec<char> = text.chars().collect();
    let cursor = CursorState::new(&target);
    let order = cursor.render_order();

    let latin_start = text.find('E').unwrap();
    let latin_logical: Vec<usize> = text
        .char_indices()
        .filter(|(i, c)| *i >= latin_start && c.is_ascii_alphabetic())
        .map(|(i, _)| text[..i].chars().count())
        .collect();

    let visual_positions: Vec<usize> = latin_logical
        .iter()
        .map(|&logical| order.iter().position(|&l| l == logical).unwrap())
        .collect();

    let mut sorted = visual_positions.clone();
    sorted.sort_unstable();
    assert_eq!(
        visual_positions, sorted,
        "embedded Latin run must stay left-to-right in visual order"
    );
}

#[test]
fn cursor_advance_and_retreat_round_trip() {
    let target: Vec<char> = "test".chars().collect();
    let mut cursor = CursorState::new(&target);
    assert_eq!(cursor.position(), 0);
    cursor.advance();
    cursor.advance();
    assert_eq!(cursor.position(), 2);
    cursor.retreat();
    assert_eq!(cursor.position(), 1);
    cursor.retreat();
    cursor.retreat(); // retreating past 0 is a no-op
    assert_eq!(cursor.position(), 0);
}

#[test]
fn cursor_does_not_advance_past_target_length() {
    let target: Vec<char> = "ab".chars().collect();
    let mut cursor = CursorState::new(&target);
    cursor.advance();
    cursor.advance();
    cursor.advance(); // no-op, already at end
    assert_eq!(cursor.position(), 2);
}
