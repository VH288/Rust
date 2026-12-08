# Dokumentasikan pencarian yang membedakan huruf besar dan kecil

[English](02-doc-usage.md)

Di bagian `# Examples` pada [`count_matches`](../src/lib.rs), tambahkan contoh kode Rust yang dapat dijalankan dari dokumentasi. Contoh itu harus mencari `"Rust"` dalam `"Rust\nrust"`. Asersinya harus menunjukkan bahwa hanya ejaan yang diawali huruf besar yang cocok.

Latihan selesai jika `cargo test -p rust-unit-08 --doc` menjalankan contoh baru dan asersinya lulus dengan hasil `Ok(1)`.
