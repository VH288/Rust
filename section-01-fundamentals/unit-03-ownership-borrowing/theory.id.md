# Unit 03 — Kepemilikan dan peminjaman

[English](theory.md)

## Prasyarat

Baca Unit 01 dan 02. Anda harus dapat menjalankan binary Cargo dari akar kurikulum serta membaca signature fungsi dan binding `let mut`.

## Kepemilikan, cakupan, dan perpindahan

Sebuah `String` yang dimiliki bertanggung jawab atas buffer teksnya. Ketika pemiliknya keluar dari *cakupan (scope)*, biasanya pada akhir sebuah blok, Rust membuang nilainya dan melepaskan buffernya. Menetapkan `String` ke binding lain atau meneruskannya ke fungsi yang menerima `String` berdasarkan nilai akan memindahkan *kepemilikan (ownership)*. Binding lama tidak lagi dapat digunakan untuk mengakses nilai tersebut. Perpindahan tidak menyalin buffer teks.

Tipe yang mengimplementasikan `Copy`, seperti `i32` dan `bool`, disalin alih-alih dipindahkan dalam situasi tersebut, sehingga kedua binding tetap dapat digunakan. `String` bukan `Copy`. Memanggil `.clone()` pada `String` secara eksplisit membuat string independen dan menyalin teksnya. Gunakan clone ketika Anda membutuhkan dua string yang dimiliki secara independen, bukan hanya untuk membaca satu string.

## Peminjaman dan slice

Referensi memungkinkan fungsi menggunakan nilai tanpa mengambil kepemilikannya. *Peminjaman (borrowing)* imutabel (`&T`) memungkinkan Anda membacanya; peminjaman mutabel (`&mut T`) memungkinkan Anda mengubahnya. Untuk nilai yang sama, Anda dapat menggunakan beberapa peminjaman bersama sekaligus, atau satu peminjaman mutabel yang eksklusif, tetapi tidak keduanya. Peminjaman tidak boleh bertahan lebih lama daripada data yang dirujuknya dan dapat berakhir sebelum blok berakhir, setelah tidak lagi digunakan.

Slice adalah tampilan atas bagian berurutan dari data yang sudah ada. `&str` adalah tampilan pinjaman atas teks UTF-8: ia dapat mencakup seluruh string atau hanya sebagiannya, tanpa menyalin. Literal string seperti `"hello Rust"` sudah bertipe `&str`. Ketika fungsi mengharapkan `&str`, Rust dapat mengubah `&String` yang dipinjam menjadi tampilan atas teksnya. Jika Anda membuat slice teks berdasarkan indeks byte, kedua ujungnya harus berada pada batas karakter UTF-8; satu karakter dapat mencakup beberapa byte.

## Menjalankan contoh

Dari akar kurikulum:

```sh
cargo run -p rust-unit-03 --bin borrowed_words
cargo run -p rust-unit-03 --bin mutable_string
```

- [`borrowed_words`](src/bin/borrowed_words.rs) meneruskan `&input` ke `count_words`. Fungsi tersebut memisahkan `&str` berdasarkan karakter spasi dan hanya mengembalikan jumlahnya. Program mencetak `words: 2` lalu `input: hello Rust` dari `String` asli, yang masih dimiliki `main`.
- [`mutable_string`](src/bin/mutable_string.rs) meminjamkan `&mut message` ke `append_greeting`. Fungsi tersebut menambahkan `, Rust!` ke `String` milik pemanggil. Peminjaman eksklusif berakhir bersama pemanggilan, sehingga `main` dapat membaca nilai yang diperbarui dan mencetak `Hello, Rust!`.

## Kesalahan umum

Meneruskan `input` ke fungsi yang menerima `String` berdasarkan nilai lalu mencetaknya menghasilkan diagnostik seperti:

```text
error[E0382]: borrow of moved value: `input`
```

Jika fungsi hanya perlu membaca teks, terima `&str` dan teruskan `&input`, seperti pada `borrowed_words`.

Mempertahankan referensi bersama ke `message` yang akan Anda gunakan setelah mengambil `&mut message` menghasilkan diagnostik yang berbeda:

```text
error[E0502]: cannot borrow `message` as mutable because it is also borrowed as immutable
```

Selesaikan penggunaan referensi bersama sebelum mengambil peminjaman mutabel. Jika Anda perlu membaca teks yang diperbarui, pinjam kembali setelah mutasi.

## Latihan

1. [Prediksi kesalahan perpindahan](questions/01-predict-move.id.md)
2. [Kembalikan slice kata pertama](questions/02-first-word-slice.id.md)
3. [Ubah string di tempat](questions/03-mutate-in-place.id.md)

## Referensi resmi

- [The Rust Book: Kepemilikan](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [The Rust Book: Tipe Slice](https://doc.rust-lang.org/book/ch04-03-slices.html)
