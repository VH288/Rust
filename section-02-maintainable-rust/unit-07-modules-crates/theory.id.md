# Unit 07 — Modul dan crate

[English](theory.md)

**Prasyarat:** [Unit 06 — Galat dan I/O berkas](../../section-01-fundamentals/unit-06-errors-file-io/theory.id.md) untuk argumen baris perintah, pembacaan berkas, dan penanganan galat.

Sebuah `Cargo.toml` mendeskripsikan sebuah **paket**. Satu paket dapat berisi satu crate pustaka dan beberapa crate biner. **Crate** adalah unit yang dikompilasi oleh compiler: crate pustaka menyediakan kode yang dapat dipanggil crate lain, sedangkan crate biner memiliki `main` dan menghasilkan program yang dapat dijalankan. **Modul** adalah ruang nama di dalam crate, bukan unit kompilasi terpisah. Dalam paket ini, `src/lib.rs` adalah akar crate pustaka dan `src/bin/search_cli.rs` adalah akar crate biner yang terpisah.

Deklarasi `mod matching;` di akar pustaka memuat `src/matching.rs` sebagai modul privat. Penanda `pub` pada fungsi memungkinkan fungsi itu diekspor, dan `pub use matching::matching_lines;` memberi pemanggil jalur publik di akar crate tanpa membuka seluruh modul. Biner mengimpor `rust_unit_07::matching_lines`: nama pustaka di Rust memakai garis bawah sebagai pengganti tanda hubung pada nama paket.

Untuk memakai pustaka dari paket lain, cantumkan paket dan persyaratan versinya di bagian `[dependencies]` dalam `Cargo.toml`. Cargo menentukan versi dependensi dan mengompilasinya; pernyataan `use` di Rust membawa nama ke dalam *cakupan (scope)*, tetapi tidak menambahkan dependensi. Biner dapat menggunakan pustaka dari paketnya sendiri tanpa entri di `[dependencies]`. Unit ini tidak menggunakan paket eksternal.

**Kesalahan umum:** Mengimpor `rust_unit_07::matching::matching_lines` dari biner akan gagal meskipun `matching_lines` bertanda `pub`: biner adalah crate terpisah dan tidak dapat merujuk langsung ke modul privat. Sebagai gantinya, impor `rust_unit_07::matching_lines` melalui ekspor ulang di akar crate.

## Menelusuri contoh

Dari akar kurikulum, jalankan [search_cli](src/bin/search_cli.rs) untuk mencari di [berkas contoh](fixtures/search.txt):

```sh
cargo run --quiet -p rust-unit-07 --bin search_cli -- Rust section-02-maintainable-rust/unit-07-modules-crates/fixtures/search.txt
cargo run --quiet -p rust-unit-07 --bin search_cli -- Rust section-02-maintainable-rust/unit-07-modules-crates/fixtures/missing.txt
```

1. Biner memeriksa argumen dan membaca berkas, sama seperti `file_search` di Unit 06. Jika berkas tidak ada, biner menulis diagnostik yang menyebutkan jalur berkas ke stderr dan keluar dengan status bukan nol. Pustaka tidak membaca berkas maupun menentukan argumen mana yang valid.
2. Biner meneruskan teks dan kata pencarian ke [fungsi pustaka](src/matching.rs) melalui [ekspor ulang publik](src/lib.rs). Fungsi itu membuat iterator yang menelusuri baris sesuai urutan masukan dan memilih baris yang memuat kata pencarian. Iterator menghasilkan slice, yaitu tampilan atas bagian teks asli melalui *peminjaman (borrowing)*, alih-alih menyalin baris ke dalam koleksi. Closure `move` menyimpan salinan referensi ke kata pencarian, bukan salinan string-nya.
3. Biner mengonsumsi iterator dan mencetak `Rust is fun`. Baris `rust is lowercase` dilewati karena pencarian membedakan huruf besar dan kecil. Pencarian yang valid tanpa kecocokan berhasil tanpa mencetak apa pun.

Baca `impl Iterator<Item = &'a str> + 'a` sebagai “iterator yang menghasilkan baris pinjaman, dengan tipe konkret iterator disembunyikan dari pemanggil.” Anotasi `'a` yang sama menyatakan *masa berlaku referensi (lifetime)* kedua masukan selama iterator digunakan. Unit 09 membahas tipe kembalian opak; Unit 10 membahas masa berlaku referensi.

## Latihan

1. [Pencarian di pustaka tanpa membedakan huruf besar dan kecil](questions/01-case-insensitive-library.id.md)
2. [Batas visibilitas](questions/02-visibility-boundary.id.md)

## Referensi

- [The Rust Book: Mengelola proyek yang berkembang dengan paket, crate, dan modul](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [The Cargo Book: Menentukan dependensi](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
