use rust_unit_20_explicit::page_range;

#[test]
fn oversized_limit_stops_at_collection_end() {
    let len = 4;
    let offset = 2;
    let limit = usize::MAX;
    let range = page_range(len, offset, limit);
    assert_eq!(range, 2..4);
}

#[test]
fn offset_past_end_returns_empty_range_at_end() {
    let len = 4;
    let offset = 8;
    let limit = 1;
    let range = page_range(len, offset, limit);
    assert_eq!(range, 4..4);
}

#[test]
fn zero_limit_returns_empty_range_at_offset() {
    let len = 4;
    let offset = 2;
    let limit = 0;
    let range = page_range(len, offset, limit);
    assert_eq!(range, 2..2);
}
