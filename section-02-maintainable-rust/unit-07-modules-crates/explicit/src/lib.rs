// Modul matching privat di dalam crate pustaka; biner adalah crate terpisah.
mod matching;

// Biner dapat mengimpor fungsi ini tanpa mengakses modul privatnya.
pub use matching::matching_lines;
