# Tambahkan barang kedua ke katalog

[English](01-second-catalog-item.md)

Perluas [pencarian katalog](../src/lib.rs) agar mencakup barang `2` dengan nama `Notebook`. Tambahkan kasus regresi pada [pengujian HTTP](../tests/catalog_http.rs) yang meminta `/items/2` dan memeriksa status 200 serta JSON `{"id":2,"name":"Notebook"}`.

Jalankan `cargo test -p rust-unit-19 --test catalog_http` dari direktori akar workspace. Kasus baru dan kasus-kasus awal **harus sama-sama lulus**: khususnya, `/items/999` harus tetap mengembalikan 404 dan isi respons galat yang semula. Implementasi pencarian yang mengembalikan barang `Notebook` untuk setiap ID yang tidak dikenal seharusnya gagal dalam pengujian Anda.
