# Unit 04 — Struct, enum, dan metode

[English](theory.md)

**Prasyarat:** [Unit 02 — Tipe dan alur kontrol](../unit-02-types-control-flow/theory.id.md) untuk fungsi dan `match`, serta [Unit 03 — Kepemilikan dan peminjaman](../unit-03-ownership-borrowing/theory.id.md) untuk *kepemilikan (ownership)*, *peminjaman (borrowing)*, `String`, dan `&str`.

Sebuah **struct** mengelompokkan field bernama. Setiap `Book` memiliki field `availability`. Sebuah **enum** menjelaskan alternatif: setiap nilai `Availability` adalah `Available` atau `CheckedOut`. Hanya `CheckedOut` yang memiliki field `borrower`, sehingga buku yang tersedia tidak dapat memiliki peminjam secara tidak sengaja.

Blok `impl Book` mendefinisikan fungsi yang terkait dengan `Book`. `Book::new()` tidak memiliki receiver karena fungsi ini membuat buku. Metode yang membaca buku yang sudah ada menerima `&self`; metode yang mengubah statusnya menerima `&mut self`. Sebuah `match` harus mencakup setiap varian dan dapat mengambil field dari varian yang dipilih.

`Option<T>` adalah enum standar: `Some(value)` menyimpan nilai bertipe `T`, dan `None` berarti tidak ada nilai. `borrower` mengembalikan `Option<&str>` karena mungkin tidak ada peminjam dan pemanggil hanya perlu membaca namanya.

**Kesalahan umum:** Melakukan pencocokan pada `self.availability` dan mengikat `String` yang dimiliki dalam metode yang menerima `&self` mencoba memindahkan nama keluar dari buku yang dipinjam. Sebagai gantinya, lakukan pencocokan pada `&self.availability`. Pola tersebut meminjam `String`, dan `as_str()` memberikan slice, yaitu tampilan atas bagian data yang ada, kepada pemanggil tanpa mengkloning nama.

## Menelusuri contoh

Jalankan [library_book](src/bin/library_book.rs) dari akar kurikulum:

```sh
cargo run -p rust-unit-04 --bin library_book
```

1. `Book::new()` menetapkan `Available`, sehingga `borrower()` mengembalikan `None`.
2. `checkout("Ada")` mengubah enum menjadi `CheckedOut` dan menyimpan salinan nama yang dimiliki. Checkout mengembalikan `true` jika berhasil dan `false` jika buku sudah dipinjam, tanpa mengubah peminjaman tersebut. `borrower()` sekarang mengembalikan `Some("Ada")`.
3. `return_book()` mengganti status menjadi `Available` dan membuang nama yang tersimpan. `borrower()` kembali mengembalikan `None`. Pernyataan cetak menggunakan `{:?}` agar Anda dapat melihat varian `Option` secara langsung.

## Latihan

1. [Ulangi peminjaman](questions/01-repeat-checkout.id.md)
2. [Tampilkan ketersediaan](questions/02-display-availability.id.md)

## Referensi

- [The Rust Book: Menggunakan Struct untuk Menyusun Data Terkait](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Rust Book: Enum dan Pencocokan Pola](https://doc.rust-lang.org/book/ch06-00-enums.html)
