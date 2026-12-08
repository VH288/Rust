# Periksa koleksi kosong

[English](01-empty-collection.md)

Mulailah di [`tests/pagination_regression.rs`](../tests/pagination_regression.rs). Tambahkan pengujian regresi yang memanggil `page_range` dengan panjang `0`, offset `2`, dan batas `5`. Rentang yang diharapkan adalah `0..0`.

Anda selesai jika `cargo test -p rust-unit-20 --test pagination_regression` lulus dengan kasus baru dan Anda dapat menjelaskan invarian batas mana yang dijaga oleh asersi itu untuk koleksi kosong.
