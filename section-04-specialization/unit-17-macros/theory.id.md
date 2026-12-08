# Unit 17 — Makro

[English](theory.md)

**Prasyarat:** Unit 05 (string dan slice), Unit 08 (asersi), dan Unit 09 (trait).

## Ekspansi kode dengan `macro_rules!`

Fungsi menerima nilai saat program berjalan. Makro deklaratif mencocokkan sintaks Rust dengan pola, lalu mengekspansi templat yang cocok saat kompilasi. Kompiler kemudian memeriksa kode yang dihasilkan seperti kode Rust lainnya. Dalam contoh ini, makro diekspansi saat kompilasi, tetapi asersi yang dihasilkannya dijalankan saat program berjalan.

Jalankan [table_assertions](src/bin/table_assertions.rs) dari direktori akar workspace:

```sh
cargo run -p rust-unit-17 --bin table_assertions
```

1. `$input:expr` dan `$expected:expr` masing-masing mencocokkan satu ekspresi Rust. Pola `$(($input:expr, $expected:expr)),+` menerima satu atau lebih pasangan yang dipisahkan koma; `$(,)?` mengizinkan koma di akhir.
2. Bagian `$( ... )+` pada templat menghasilkan satu blok untuk setiap pasangan, sesuai urutan. Setiap blok mengikat masukan ke sebuah nama sebelum memanggil `str::trim` dan membandingkan hasilnya dengan nilai yang diharapkan. Kedua pasangan memeriksa bahwa `"  Rust  "` dipangkas menjadi `"Rust"` dan `"   "` menjadi `""`.
3. Jika hasilnya tidak cocok, `assert_eq!` menampilkan kedua nilai yang dibandingkan, dan pesan khusus mencetak masukan asli dengan `{:?}` agar tab dan baris baru terlihat sebagai urutan escape. Program hanya mencetak `all cases passed` jika kedua asersi lulus.

Higiene makro menjaga agar pengikatan lokal `input` yang diperkenalkan templat tidak bercampur dengan nama `input` yang dipakai dalam ekspresi di tempat pemanggilan.

**Kesalahan umum:** Menyisipkan ekspresi `$input` sekali untuk dipangkas dan sekali lagi dalam pesan kegagalan. Jika asersi gagal, pemanggilan seperti `next_input()` akan dijalankan dua kali sehingga pesan bisa menampilkan nilai yang berbeda. Ikat ekspresi itu sekali per kasus dan gunakan nama tersebut untuk kedua keperluan.

## Derive dan makro prosedural

`#[derive(Debug, PartialEq)]` menggunakan derive bawaan untuk menghasilkan implementasi trait (kontrak perilaku) bagi suatu tipe: satu untuk pemformatan debug dan satu untuk perbandingan kesetaraan. Crate, yaitu unit kompilasi Rust, juga dapat menyediakan derive khusus sebagai makro prosedural. Alih-alih mencocokkan templat `macro_rules!`, makro prosedural menjalankan kode Rust saat kompilasi untuk membaca aliran token dan menghasilkan token baru. Makro prosedural juga dapat digunakan sebagai atribut atau dipanggil dengan `!`.

## Kapan fungsi lebih jelas

Utamakan fungsi jika Anda sudah memiliki data biasa yang bisa diteruskan. Fungsi yang menerima slice pasangan (tampilan atas deretan pasangan tanpa menyalinnya) dapat mengiterasi kasus yang dibaca di runtime, yaitu saat program berjalan, tanpa perlu menelusuri ekspansi makro. Pertimbangkan makro jika sintaks di tempat pemanggilan atau kode yang dihasilkannya penting, bukan sekadar karena operasinya berulang.

## Latihan

1. [Tambahkan satu kasus ke makro](questions/01-add-macro-case.id.md)
2. [Bandingkan makro dengan fungsi](questions/02-macro-or-function.id.md)

**Referensi:** The Rust Reference — [Makro deklaratif](https://doc.rust-lang.org/reference/macros-by-example.html) dan [Makro prosedural](https://doc.rust-lang.org/reference/procedural-macros.html).
