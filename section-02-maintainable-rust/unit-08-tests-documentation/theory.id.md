# Unit 08 — Pengujian dan dokumentasi

[English](theory.md)

**Prasyarat:** [Unit 07 — Modul dan crate](../unit-07-modules-crates/theory.id.md) untuk crate pustaka dan impor melalui jalur publik.

**Uji unit** berada bersama kode yang diuji. Dalam pustaka ini, `#[cfg(test)]` menyertakan modul `tests` hanya saat kompilasi untuk pengujian, sedangkan `#[test]` menandai fungsi yang harus dijalankan oleh test runner. Karena modul tersebut merupakan bagian dari crate pustaka, uji unit juga dapat menguji kode privat jika diperlukan.

**Uji integrasi** di bawah `tests/` dikompilasi sebagai crate tersendiri. Uji ini mengimpor pustaka berdasarkan namanya, sama seperti pemanggil yang bergantung pada pustaka tersebut. Jadi, uji ini dapat memeriksa apa yang disediakan API publik, tetapi tidak dapat mengakses fungsi bantu privat.

**Uji dokumentasi** adalah contoh Rust dalam komentar dokumentasi (`///`). Saat `cargo test` dijalankan, Rustdoc mengompilasi dan menjalankan blok kode Rust biasa dalam dokumentasi pustaka. Dengan asersi, contoh tidak hanya memperagakan pemanggilan tetapi juga memeriksa hasilnya.

Dokumentasikan perilaku yang dapat diandalkan pemanggil: `count_matches` menghitung baris yang cocok, bukan jumlah kemunculan; pencarian membedakan huruf besar dan kecil; dan pola kosong merupakan galat. Urutan metode iterator adalah detail implementasi, bukan bagian dari kontrak untuk pemanggil.

**Kesalahan umum:** Hanya memeriksa `is_err()` padahal jenis galat tertentu merupakan bagian dari kontrak. Gunakan `assert_eq!(result, Err(EmptyPattern))` untuk memastikan nilai kembalian yang tepat dari fungsi publik.

## Menelusuri contoh

Dari akar kurikulum:

```sh
cargo run -p rust-unit-08 --bin count_matches
cargo test -p rust-unit-08
```

1. [Biner](src/bin/count_matches.rs) memanggil [pustaka](src/lib.rs) dengan tiga baris teks. Baris pertama dan ketiga memuat `Rust`, sehingga biner mencetak `2`.
2. Uji unit pustaka memberikan teks kosong dengan pola yang tidak kosong dan memeriksa `Ok(0)`. Teks masukan kosong sah untuk pencarian, berbeda dengan pola kosong.
3. [Uji integrasi](tests/rejects_empty_pattern.rs) mengimpor `count_matches` dan `EmptyPattern` melalui API publik dan memeriksa bahwa pola kosong menghasilkan `Err(EmptyPattern)`, bahkan saat teksnya kosong.
4. Dokumentasi pustaka memperagakan pencarian yang berhasil dan memeriksa `Ok(2)` dengan contoh masukan lain. Cari kelompok `Doc-tests rust_unit_08` yang ditampilkan terpisah dalam keluaran pengujian.

## Latihan

1. [Kecocokan berulang dalam satu baris](questions/01-repeat-on-one-line.id.md)
2. [Dokumentasikan pencarian yang membedakan huruf besar dan kecil](questions/02-doc-usage.id.md)

## Referensi

- [The Rust Book: Pengorganisasian pengujian](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
- [Buku rustdoc: Uji dokumentasi](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
