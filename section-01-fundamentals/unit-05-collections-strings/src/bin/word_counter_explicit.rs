use std::collections::HashMap;

fn main() {
    let text = "pear café pear";
    let mut counts: HashMap<&str, usize> = HashMap::new();

    // Kunci meminjam potongan `text`, jadi kata tidak perlu disalin.
    for word in text.split_whitespace() {
        let count: &mut usize = counts.entry(word).or_insert(0);
        *count += 1;
    }

    let mut entries: Vec<(&str, usize)> = counts.into_iter().collect();
    // Urutkan berdasarkan kata agar keluaran tidak bergantung pada urutan HashMap.
    entries.sort_unstable_by_key(|entry| {
        let word = entry.0;
        word
    });

    for (word, count) in entries {
        println!("{word}: {count}");
    }
}
