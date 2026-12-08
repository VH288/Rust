# Prediksi kesalahan perpindahan

[English](01-predict-move.md)

Mulailah dengan [`borrowed_words.rs`](../src/bin/borrowed_words.rs). Dalam salinan Anda, ubah parameter `count_words` dari `&str` menjadi `String` dan teruskan `input` alih-alih `&input`. Biarkan kedua pernyataan cetak tetap di tempatnya.

Sebelum menjalankan `cargo check -p rust-unit-03 --bin borrowed_words`, prediksi baris mana yang akan ditolak compiler dan jelaskan di mana *kepemilikan (ownership)* berpindah. Bandingkan prediksi Anda dengan diagnostiknya, lalu perbaiki pemanggilan dan signature dengan *peminjaman (borrowing)* alih-alih cloning. Anda selesai ketika `cargo run -p rust-unit-03 --bin borrowed_words` kembali mencetak `words: 2` diikuti `input: hello Rust`.
