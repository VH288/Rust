# Tampilkan ketersediaan

[English](02-display-availability.md)

Mulailah dengan [`library_book.rs`](../src/bin/library_book.rs). Tambahkan metode pada `Book` yang mengembalikan ringkasan status saat ini yang mudah dibaca manusia tanpa mengubah statusnya. Ganti ketiga pernyataan cetak debug di `main` dengan pernyataan yang mencetak ringkasan tersebut. Pertahankan urutan yang sama: buku baru, peminjaman kepada Ada, lalu pengembalian.

Jalankan `cargo run -p rust-unit-04 --bin library_book` dari akar kurikulum. Ketiga baris harus berupa `Available`, `Checked out to Ada`, dan `Available`, dalam urutan tersebut.
