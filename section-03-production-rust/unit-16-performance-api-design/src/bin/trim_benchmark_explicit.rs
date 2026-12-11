use std::hint::black_box;
use std::time::{Duration, Instant};

const PASSES: usize = 10_000;

fn allocating_total(lines: &[&str]) -> usize {
    let mut total_bytes: usize = 0;
    for line in lines {
        let trimmed_line = line.trim();
        // String memiliki salinan teks; slice ini hanya meminjam dari String itu.
        let owned_line = trimmed_line.to_owned();
        let line_slice = owned_line.as_str();
        let line_bytes = black_box(line_slice).len();
        total_bytes += line_bytes;
    }
    total_bytes
}

fn borrowed_total(lines: &[&str]) -> usize {
    let mut total_bytes: usize = 0;
    for line in lines {
        // Hasil trim tetap meminjam teks masukan, jadi tidak perlu disalin.
        let trimmed_line = line.trim();
        let line_bytes = black_box(trimmed_line).len();
        total_bytes += line_bytes;
    }
    total_bytes
}

fn measure(lines: &[&str], count_bytes: impl Fn(&[&str]) -> usize) -> (usize, Duration) {
    let start = Instant::now();
    let mut bytes = 0;
    for _ in 0..PASSES {
        bytes = black_box(count_bytes(black_box(lines)));
    }
    (bytes, start.elapsed())
}

fn main() {
    let lines = ["  rust  ", " CARGO ", " ", " ownership "];
    let (allocating_bytes, allocating_time) = measure(&lines, allocating_total);
    let (borrowed_bytes, borrowed_time) = measure(&lines, borrowed_total);

    assert_eq!(allocating_bytes, borrowed_bytes);
    println!("bytes per pass: {borrowed_bytes}");
    println!("allocating: {allocating_time:?}");
    println!("borrowed: {borrowed_time:?}");
}
