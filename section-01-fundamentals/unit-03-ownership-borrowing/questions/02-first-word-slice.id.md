# Kembalikan slice kata pertama

[English](02-first-word-slice.md)

Gunakan [`borrowed_words.rs`](../src/bin/borrowed_words.rs) sebagai titik awal. Tambahkan fungsi dengan signature `fn first_word(input: &str) -> Option<&str>`. Anggap kata sebagai rangkaian tidak kosong dari karakter selain whitespace. Kembalikan `Some(word)` dengan slice dari teks asli ketika ada kata dan `None` jika tidak ada. Jangan alokasikan string baru.

Pastikan `"  hello Rust"` menghasilkan `Some("hello")`, `"café Rust"` menghasilkan `Some("café")`, dan `""` menghasilkan `None`.
