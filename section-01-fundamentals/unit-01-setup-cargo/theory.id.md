# Unit 01 — Penyiapan dan Cargo

[English](theory.md)

## Prasyarat

Anda tidak perlu memiliki pengalaman pemrograman. Siapkan editor teks dan terminal. Ikuti [petunjuk penyiapan](../../README.id.md#instalasi-rust) dan pastikan `rustc --version` dan `cargo --version` dapat dijalankan. Jalankan perintah dalam unit ini dari direktori akar kurikulum, yaitu direktori yang memuat `README.md` dan `Cargo.toml` ruang kerja.

## Kegunaan Cargo

`rustc` adalah kompiler Rust. Cargo mengelola paket dan menjalankan kompiler untuk Anda. Untuk membuat paket mandiri yang menghasilkan program yang dapat dijalankan, jalankan `cargo new first-rust` **di luar kurikulum ini**. Cargo membuat manifes `Cargo.toml` yang memuat nama paket dan edisi Rust, serta `src/main.rs` yang memuat titik masuk program bawaan. Jalankan `cargo run` dari dalam direktori paket mandiri itu untuk mengompilasi dan menjalankannya.

Berkas `Cargo.toml` di akar kurikulum mendefinisikan ruang kerja: isinya mencantumkan paket-paket anggota, tetapi tidak mendefinisikan paket tersendiri. Berkas [`Cargo.toml`](Cargo.toml) milik unit ini mendefinisikan `rust-unit-01`. Paket ini punya dua program di bawah `src/bin/`, yang masing-masing dinamai sesuai nama berkasnya. Dari akar ruang kerja, `-p` memilih paket dan `--bin` memilih program. Ruang kerja menggunakan bersama `Cargo.lock`, yang mencatat versi dependensi hasil resolusi, dan `target/`, yang menyimpan hasil kompilasi, bukan berkas sumber.

## Menjalankan contoh

```sh
cargo run -p rust-unit-01 --bin hello_cargo
cargo run -p rust-unit-01 --bin temperature
```

- [`hello_cargo.rs`](src/bin/hello_cargo.rs): Rust mulai menjalankan program di `main`. `println!` mencetak salam dan mengakhirinya dengan karakter baris baru. Keluaran yang diharapkan: `Hello, Rust!`.
- [`temperature.rs`](src/bin/temperature.rs): `let` memberi nama pada masukan dan hasil. Program mengalikan 25 dengan 9/5 lalu menambahkan 32. Perhitungan memakai literal desimal agar dapat merepresentasikan suhu pecahan. `println!` menyisipkan kedua nilai sesuai nama yang tertulis di dalam kurung kurawal. Keluaran yang diharapkan: `25 °C = 77 °F`.

Gunakan perintah berikut saat mengedit contoh:

| Perintah | Kegunaan |
|---|---|
| `cargo check -p rust-unit-01` | Memeriksa apakah kode dapat dikompilasi tanpa menghasilkan berkas yang dapat dijalankan. |
| `cargo fmt -p rust-unit-01` | Menulis ulang kode sumber mengikuti format baku Rust. |
| `cargo clippy -p rust-unit-01` | Memeriksa kode dan menyarankan cara menghindari kesalahan umum atau menyederhanakan kode. |

## Membaca diagnostik kompiler

Kesalahan yang sering terjadi saat baru belajar adalah melupakan `!` pada `println!`. Jika Anda menulis `println`, `cargo check` melaporkan `error[E0423]: expected function, found macro 'println'` (kompiler mengapit nama makro dengan tanda backtick). Baca galat pertama serta nama berkas, nomor baris, dan nomor kolom di bawahnya. Dalam kasus ini, kompiler menemukan makro padahal sintaks pemanggilannya mengharapkan fungsi. Tambahkan kembali `!` pada pemanggilan yang ditandai, lalu jalankan lagi `cargo check -p rust-unit-01`.

## Latihan

1. [Ubah salam](questions/01-hello-message.id.md)
2. [Periksa titik beku](questions/02-freezing-point.id.md)

## Referensi resmi

- [Buku Rust: Instalasi](https://doc.rust-lang.org/book/ch01-01-installation.html)
- [Buku Cargo: Langkah pertama](https://doc.rust-lang.org/cargo/getting-started/first-steps.html)
