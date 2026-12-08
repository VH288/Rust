# Unit 12 — Pointer pintar

[English](theory.md)

**Prasyarat:** Unit 03 (*kepemilikan (ownership)* dan *peminjaman (borrowing)*) serta Unit 04 (enum, metode, dan `match`).

## Satu pemilik: `Box<T>`

Jalankan [boxed_expression](src/bin/boxed_expression.rs) dari akar workspace:

```sh
cargo run -p rust-unit-12 --bin boxed_expression
```

Program mencetak `20`. `Number` adalah simpul daun, sedangkan `Add` dan `Multiply` masing-masing memiliki dua ekspresi anak. Jika anak disimpan langsung sebagai field bertipe `Expression`, enum harus menyediakan ruang untuk dua salinan dirinya sendiri di dalam tiap salinan, sehingga ukurannya tidak berhingga. Sebaliknya, setiap `Box<Expression>` memiliki satu anak yang disimpan di heap. Ukuran `Box<Expression>` tetap, berapa pun kedalaman pohon di bawah anak itu.

Akar `Multiply` memiliki `Add` di kiri dan `Number(4)` di kanan. `evaluate(&self)` menggunakan pencocokan pola dengan meminjam setiap simpul. Simpul bilangan mengembalikan nilainya; simpul operasi mengevaluasi kedua anak dan menggabungkan hasilnya. Rust mengikuti setiap `Box` untuk memanggil `evaluate` pada anaknya, sehingga pohon tidak dipindahkan atau dikloning. Anak kiri menghasilkan `5`, dan akar mengalikannya dengan `4`.

## Kepemilikan bersama dan tautan tanpa kepemilikan

| Tipe | Cara kerja pegangan |
|---|---|
| `Rc<T>` | Memungkinkan kepemilikan bersama dalam satu *utas (thread)*. Mengkloning pegangan menambah penghitung referensi tanpa mengkloning `T`. |
| `Arc<T>` | Menggunakan penghitung referensi atomik, sehingga para pemilik dapat berbagi data antarutas jika `T` memenuhi `Send` dan `Sync`. Ini tidak membuat `T` yang tidak aman digunakan antarutas menjadi aman. |
| `Weak<T>` | Menunjuk ke alokasi yang sama tanpa menjaga nilai tetap hidup. Dapatkan pegangan ini dengan `Rc::downgrade` atau `Arc::downgrade`. `upgrade()` mengembalikan `Some` berisi pegangan kuat jika nilainya masih hidup, atau `None` jika nilainya sudah dibuang. |

Siklus referensi kuat dapat membuat setiap nilai di dalamnya tetap hidup walaupun bagian lain dari program sudah melepaskannya. Gunakan tautan lemah untuk referensi balik yang tidak semestinya memiliki targetnya, misalnya ketika simpul anak menunjuk ke induknya.

## Kepemilikan bersama tidak memberi hak untuk mengubah nilai bersama

Mengkloning `Rc<T>` memberi Anda pemilik tambahan, bukan `&mut T` yang eksklusif. Dalam kode berutas tunggal, `Rc<RefCell<T>>` menggabungkan kepemilikan bersama dengan **mutabilitas interior**: `borrow()` dan `borrow_mut()` memungkinkan Anda meminjam isi melalui referensi bersama. Saat runtime, yaitu ketika program berjalan, `RefCell` memastikan bahwa yang aktif adalah beberapa peminjaman bersama atau satu peminjaman eksklusif. Cara ini tidak aman untuk kode multiutas; lihat Unit 13 untuk mutasi tersinkronisasi dengan `Mutex`.

**Kesalahan umum:** Mempertahankan peminjaman baca pada `RefCell` ketika memanggil `borrow_mut()` pada sel yang sama. Pemanggilan itu menyebabkan panic. Selesaikan pembacaan di *cakupan (scope)* yang lebih kecil agar peminjaman baca berakhir sebelum peminjaman tulis dimulai.

## Pembersihan dengan `Drop`

Rust secara otomatis membuang nilai yang dimiliki saat nilai itu keluar dari cakupannya. Trait `Drop` memungkinkan suatu tipe menentukan logika pembersihannya sendiri, misalnya melepaskan sumber daya. Saat ekspresi akar dibuang, semua field-nya juga dibuang, sehingga setiap `Box` membuang anaknya dan membebaskan alokasi tersebut. Membuang pegangan kuat `Rc` atau `Arc` mengurangi penghitung referensinya; hanya pegangan kuat terakhir yang membuang nilai bersama.

## Latihan

1. [Tambahkan pengurangan ke pohon ekspresi](questions/01-add-subtraction.id.md)
2. [Pilih pemilik untuk setiap skenario](questions/02-pick-an-owner.id.md)

**Referensi:** The Rust Programming Language — [Pointer pintar](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html); pustaka standar — [`Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html).
