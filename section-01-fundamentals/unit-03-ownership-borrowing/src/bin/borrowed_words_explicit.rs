fn count_words(input: &str) -> usize {
    let words = input.split_whitespace();
    let mut word_count: usize = 0;
    for _word in words {
        word_count += 1;
    }
    word_count
}

fn main() {
    let input = String::from("hello Rust");
    // Slice meminjam isi String tanpa menyalin atau memindahkan kepemilikannya.
    let borrowed_input: &str = input.as_str();
    let word_count = count_words(borrowed_input);
    println!("words: {word_count}");
    println!("input: {input}");
}
