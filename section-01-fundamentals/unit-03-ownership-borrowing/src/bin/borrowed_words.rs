fn count_words(input: &str) -> usize {
    input.split_whitespace().count()
}

fn main() {
    let input = String::from("hello Rust");
    let words = count_words(&input);
    println!("words: {words}");
    println!("input: {input}");
}
