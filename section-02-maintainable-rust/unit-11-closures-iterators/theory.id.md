# Unit 11 — Closure dan iterator

[English](theory.md)

**Prasyarat:** Unit 02 (perulangan), Unit 03 (*kepemilikan (ownership)* dan *peminjaman (borrowing)*), serta Unit 05 (`Vec` dan slice, yaitu tampilan atas bagian data seperti string).

## Pekerjaan yang sama dengan perulangan dan rantai iterator

Jalankan [loop_and_iterator](src/bin/loop_and_iterator.rs) dari akar workspace:

```sh
cargo run -p rust-unit-11 --bin loop_and_iterator
```

Kedua versi mengubah `[1, 2, 3, 4]` menjadi `[4, 8]`. Perulangan meminjam array dan memeriksa setiap bilangan. Jika sebuah bilangan lolos pemeriksaan, perulangan menambahkan hasil perkaliannya dengan dua. Rantai iterator mengambil nilai dari array dengan `into_iter()`, memilih bilangan genap dengan `filter`, lalu mengalikan masing-masing dengan dua melalui `map`. Urutannya penting: jika semua bilangan dikalikan dua sebelum disaring, semuanya akan menjadi genap.

`filter` memberikan referensi elemen kepada predikatnya, sehingga predikat dapat memeriksa elemen tanpa mengambilnya dari iterator. Di sini, `|&value|` mengambil bilangan bulat yang dapat disalin dari balik referensi itu. `map` menerima setiap elemen yang lolos sebagai nilai, bukan referensi. **Adaptor** ini bersifat malas: adaptor menjelaskan cara memperoleh elemen berikutnya tanpa membangun koleksi perantara. `collect()` menarik elemen melalui rantai iterator dan menyimpannya dalam koleksi yang diminta. `Vec<_>` memilih vektor dan membiarkan Rust menyimpulkan tipe elemennya.

**Kesalahan umum:** Memanggil `values.iter().map(...)` dan mengharapkan nilai asli berubah. `map` mendeskripsikan urutan baru; pemetaan baru berjalan ketika suatu operasi meminta elemen. Kumpulkan hasilnya jika Anda membutuhkan koleksi baru, atau gunakan perulangan pada `iter_mut()` untuk memperbarui nilai asli di tempat.

## Memilih cara menelusuri vektor

| Metode pada `Vec<T>` | Elemen | Dampak pada vektor |
|---|---|---|
| `iter()` | `&T` | Meminjam elemen untuk dibaca. |
| `iter_mut()` | `&mut T` | Meminjam elemen secara eksklusif agar Anda dapat mengubahnya. |
| `into_iter()` | `T` | Mengambil kepemilikan vektor; vektor tidak dapat digunakan setelahnya. |

Baris terakhir mengasumsikan metode dipanggil pada vektor yang dimiliki, bukan pada referensi. Perulangan `for` menggunakan `IntoIterator` pada ekspresi setelah `in`. Jadi, `for item in values` mengambil kepemilikan vektor yang dimiliki, sedangkan `for item in &values` meminjam vektor tersebut.

## Predikat yang mengingat nilai ambang

Jalankan [closure_capture](src/bin/closure_capture.rs):

```sh
cargo run -p rust-unit-11 --bin closure_capture
```

Closure adalah nilai seperti fungsi yang dapat **menangkap** variabel dari sekitarnya. `at_least_threshold` menerima satu parameter berupa referensi ke bilangan yang akan diperiksa dan membaca `threshold` dari *cakupan (scope)* di sekitarnya. Karena closure hanya membaca variabel itu, Rust menangkapnya melalui peminjaman bersama; `filter` tidak memerlukan argumen ambang tersendiri. Dengan `threshold` bernilai `4`, predikat menolak `1` dan mempertahankan `4` serta `7`, sehingga hasilnya `[4, 7]`.

Rust menyimpulkan apakah closure meminjam, meminjam secara mutabel, atau mengambil kepemilikan nilai yang ditangkap berdasarkan cara badan closure menggunakan nilai itu. Sebaliknya, closure `move` menangkap nilai secara langsung: nilai `Copy` disalin, sedangkan nilai milik sendiri yang bukan `Copy` dipindahkan ke dalam closure.

## Latihan

1. [Pangkas spasi di tepi baris dan lewati baris kosong](questions/01-filter-map-lines.id.md)
2. [Ubah isi vektor, lalu konsumsi vektornya](questions/02-mutate-then-consume.id.md)

**Referensi:** The Rust Programming Language — [Closure](https://doc.rust-lang.org/book/ch13-01-closures.html) dan [Iterator](https://doc.rust-lang.org/book/ch13-02-iterators.html).
