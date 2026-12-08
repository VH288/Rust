use rust_unit_20::page_range;

#[test]
fn oversized_limit_stops_at_collection_end() {
    assert_eq!(page_range(4, 2, usize::MAX), 2..4);
}

#[test]
fn offset_past_end_returns_empty_range_at_end() {
    assert_eq!(page_range(4, 8, 1), 4..4);
}

#[test]
fn zero_limit_returns_empty_range_at_offset() {
    assert_eq!(page_range(4, 2, 0), 2..2);
}
