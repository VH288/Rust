# Pencarian di pustaka tanpa membedakan huruf besar dan kecil

[English](01-case-insensitive-library.md)

Tambahkan fungsi pustaka di [matching.rs](../src/matching.rs) yang mencari bagian string tanpa membedakan huruf besar dan kecil ASCII. Pertahankan fungsi asli yang membedakan huruf besar dan kecil. Ekspor ulang fungsi baru dari [lib.rs](../src/lib.rs) dan panggil fungsi itu dari [search_cli](../src/bin/search_cli.rs) tanpa mengubah argumennya.

Cari `rUsT` di [berkas contoh](../fixtures/search.txt). Pastikan stdout berisi tepat dua baris: `Rust is fun`, lalu `rust is lowercase` pada baris berikutnya, dengan ejaan dan urutan asli dari berkas tetap dipertahankan.
