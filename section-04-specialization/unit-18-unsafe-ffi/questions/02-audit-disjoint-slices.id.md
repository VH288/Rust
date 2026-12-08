# Audit slice yang tidak bertumpang tindih

[English](02-audit-disjoint-slices.md)

Mulailah dari [split_mut](../src/bin/split_mut.rs) dan array `[1, 2, 3, 4]` yang belum diubah. Prediksi kedua slice, atau `None`, untuk indeks pemisah `0`, `4` (panjang array), dan `5`. Di `main`, panggil pembungkus dan cetak `Option` yang dikembalikan untuk setiap indeks tanpa mengekstrak isinya dengan `unwrap`. Dari direktori akar workspace, jalankan `cargo run -p rust-unit-18 --bin split_mut`.

**Selesai jika:** Di masing-masing batas yang valid, satu bagian kosong dan bagian lain berisi seluruh array sesuai urutannya; bagian yang kosong berada di sisi yang berbeda pada kedua batas tersebut. Indeks yang melebihi panjang menghasilkan `None`. Gunakan kedua rentang indeks setengah terbuka untuk menjelaskan mengapa tidak ada elemen yang dapat ditulis melalui kedua slice yang dikembalikan, termasuk di batas-batas itu.
