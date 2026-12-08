# Kecocokan berulang dalam satu baris

[English](01-repeat-on-one-line.md)

Di modul pengujian dalam [`src/lib.rs`](../src/lib.rs), tambahkan uji regresi untuk teks `"Rust Rust\nCargo"` dan kata pencarian `"Rust"`. Pastikan hasilnya `Ok(1)`: kedua kemunculan berada pada baris yang sama. Jangan ubah implementasi pustaka.

Latihan selesai jika `cargo test -p rust-unit-08 --lib` lulus dan asersi akan gagal bila fungsi menghitung jumlah kemunculan, bukan jumlah baris.
