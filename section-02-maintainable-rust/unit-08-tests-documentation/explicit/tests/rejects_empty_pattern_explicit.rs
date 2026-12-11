use rust_unit_08_explicit::{EmptyPattern, count_matches};

#[test]
fn rejects_empty_pattern() {
    let result_with_nonempty_text = count_matches("Rust is fun", "");
    assert_eq!(result_with_nonempty_text, Err(EmptyPattern));

    let result_with_empty_text = count_matches("", "");
    assert_eq!(result_with_empty_text, Err(EmptyPattern));
}
