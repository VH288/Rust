use std::hint::black_box;
use std::time::{Duration, Instant};

const PASSES: usize = 10_000;

fn allocating_total(lines: &[&str]) -> usize {
    lines
        .iter()
        .map(|line| {
            let trimmed = line.trim().to_owned();
            black_box(trimmed.as_str()).len()
        })
        .sum()
}

fn borrowed_total(lines: &[&str]) -> usize {
    lines
        .iter()
        .map(|line| black_box(line.trim()).len())
        .sum()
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
