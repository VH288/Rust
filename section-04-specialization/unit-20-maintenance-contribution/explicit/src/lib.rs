use std::ops::Range;

/// Returns a half-open page range within `0..len`.
///
/// An offset at or beyond `len` returns `len..len`. A zero limit returns
/// an empty range at the clamped offset.
pub fn page_range(len: usize, offset: usize, limit: usize) -> Range<usize> {
    let start = offset.min(len);
    // Penjumlahan biasa bisa overflow sebelum batas akhir diterapkan.
    let end_before_clamp = start.saturating_add(limit);
    let end = end_before_clamp.min(len);
    start..end
}
