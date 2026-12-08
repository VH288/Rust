# Unit 05 — Koleksi dan string

[English](theory.md)

**Prasyarat:** [Unit 02 — Tipe dan alur kontrol](../unit-02-types-control-flow/theory.id.md) untuk perulangan dan binding yang dapat diubah, serta [Unit 03 — *Kepemilikan (ownership)* dan *peminjaman (borrowing)*](../unit-03-ownership-borrowing/theory.id.md) untuk slice dan data pinjaman.

`Vec<T>` menyimpan nilai-nilai bertipe sama secara berurutan dan dapat bertambah saat Anda menambahkan nilai baru dengan `push`. Gunakan vektor ketika posisi atau urutan penting. `HashMap<K, V>` menyimpan satu nilai untuk setiap kunci yang berbeda: cari jumlah berdasarkan kata, bukan posisi. Urutan iterasinya tidak ditentukan, jadi urutkan entri sebelum mencetaknya jika keluaran harus memiliki urutan yang dapat diprediksi.

`String` memiliki buffer UTF-8 yang dapat bertambah. `&str` meminjam teks UTF-8; nilainya dapat berasal dari literal string atau slice dari `String`. Gunakan peminjaman ketika Anda hanya perlu membaca teks. Memisahkan `&str` berdasarkan spasi menghasilkan slice pinjaman tanpa menyalin kata-katanya.

**Kesalahan umum:** `text.len()` menghitung byte UTF-8, bukan nilai skalar Unicode, dan Rust tidak mengizinkan Anda menggunakan `text[0]` untuk mengindeks string. Untuk nilai skalar, lakukan iterasi dengan `text.chars()`. Bahkan jumlah itu belum tentu sama dengan jumlah grafem yang dilihat pembaca: `e` yang diikuti tanda aksen akut gabungan menggunakan dua nilai skalar tetapi tampak seperti satu huruf beraksen.

## Menelusuri contoh

Jalankan [unicode_lengths](src/bin/unicode_lengths.rs) dan [word_counter](src/bin/word_counter.rs) dari akar kurikulum:

```sh
cargo run -p rust-unit-05 --bin unicode_lengths
cargo run -p rust-unit-05 --bin word_counter
```

- `unicode_lengths`: `c`, `a`, dan `f` masing-masing menggunakan satu byte UTF-8, sedangkan `é` menggunakan dua byte. Literal `café` memiliki lima byte dan empat nilai skalar Unicode.
- `word_counter`: `split_whitespace()` menghasilkan `pear`, `café`, dan `pear`. Untuk setiap kata pinjaman, `entry(word).or_insert(0)` mengembalikan referensi yang dapat diubah ke jumlahnya, dengan menyisipkan nol hanya jika kata tersebut baru. Melakukan dereferensi pada referensi itu memungkinkan perulangan menambahkan satu. Program mengumpulkan entri map ke dalam vektor dan mengurutkannya berdasarkan kata, sehingga `café: 1` dicetak sebelum `pear: 2`.

## Latihan

1. [Unik sesuai urutan](questions/01-unique-in-order.id.md)
2. [Peringkat frekuensi](questions/02-frequency-ranking.id.md)

## Referensi

- [The Rust Book: Koleksi umum](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [Pustaka standar: `str::chars`](https://doc.rust-lang.org/std/primitive.str.html#method.chars)
