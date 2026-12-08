use std::collections::HashMap;

fn main() {
    let text = "pear café pear";
    let mut counts = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(word, _)| word);

    for (word, count) in entries {
        println!("{word}: {count}");
    }
}
