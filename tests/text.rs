use shelfie_tui::tui::text::*;

fn texts(lines: &[DisplayLine]) -> Vec<&str> {
    lines.iter().map(|l| l.text.as_str()).collect()
}

#[test]
fn wrap_breaks_on_width_and_words() {
    // The boundary space stays on the wrapped line so carets map exactly.
    assert_eq!(wrap("one two three", 7), vec!["one two ", "three"]);
}

#[test]
fn wrap_respects_explicit_newlines_and_empty_lines() {
    let lines = wrap_positions("a\n\nb", 10);
    assert_eq!(texts(&lines), vec!["a", "", "b"]);
    assert_eq!(lines[0].end, 2, "newline belongs to the paragraph line");
    assert_eq!(lines[2].start, 3);
}

#[test]
fn wrap_hard_breaks_words_longer_than_width() {
    assert_eq!(wrap("abcdef", 3), vec!["abc", "def"]);
}

#[test]
fn wrap_empty_text_yields_one_empty_line() {
    let lines = wrap_positions("", 10);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "");
}

#[test]
fn locate_maps_caret_across_wrapped_lines() {
    let lines = wrap_positions("one two three", 7);
    assert_eq!(locate(&lines, 0), (0, 0));
    assert_eq!(locate(&lines, 3), (0, 3));
    // char 7 is the boundary space, char 8 the 't' of "three".
    assert_eq!(locate(&lines, 7), (0, 7));
    assert_eq!(locate(&lines, 8), (1, 0));
    assert_eq!(locate(&lines, 13), (1, 5));
}

#[test]
fn locate_maps_caret_before_newline_to_paragraph_end() {
    let lines = wrap_positions("a\nb", 10);
    assert_eq!(locate(&lines, 1), (0, 1));
    assert_eq!(locate(&lines, 2), (1, 0));
}

#[test]
fn wrap_for_detail_display_still_works() {
    assert_eq!(wrap("hello world", 5), vec!["hello ", "world"]);
}

#[test]
fn movements_cover_cyrillic_and_unicode() {
    let s = "аё";
    assert_eq!(move_right(s, 0), 2);
    assert_eq!(move_left(s, 2), 0);
    let e = "😀x";
    assert_eq!(move_right(e, 0), 4);
    assert_eq!(move_left(e, 4), 0);
}

#[test]
fn insert_and_delete_use_char_boundaries() {
    let mut s = String::from("абв");
    let mut pos = 2; // after 'а'
    insert_char(&mut s, &mut pos, 'я');
    assert_eq!(s, "аябв");
    backspace(&mut s, &mut pos);
    assert_eq!(s, "абв");
    delete_next(&mut s, 0);
    assert_eq!(s, "бв");
}

#[test]
fn vertical_movement_preserves_column() {
    let s = "abcd\nxy\nzzzz";
    assert_eq!(move_down(s, 2), 7); // column 2 of "xy" -> end of line
    assert_eq!(move_up(s, 7), 2);
    assert_eq!(move_down(s, 10), 12); // column 1 of "zzzz"
}

#[test]
fn home_and_end_stay_on_logical_line() {
    let s = "abc\ndef";
    assert_eq!(move_home(s, 5), 4);
    assert_eq!(move_end(s, 4), 7);
    assert_eq!(move_end(s, 1), 3);
}
