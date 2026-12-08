use rust_unit_08::{EmptyPattern, count_matches};

#[test]
fn rejects_empty_pattern() {
    assert_eq!(count_matches("Rust is fun", ""), Err(EmptyPattern));
    assert_eq!(count_matches("", ""), Err(EmptyPattern));
}
