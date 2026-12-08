# Unit 18 — Rust `unsafe` dan FFI

[English](theory.md)

**Prasyarat:** Unit 03 (*peminjaman (borrowing)* eksklusif dan slice), Unit 04 (`Option`), dan Unit 10 (nilai kembalian berupa pinjaman).

Fungsi pembungkus yang aman menanggung kewajiban pembuktian: untuk setiap masukan yang dapat diberikan lewat kode aman, pembungkus harus memenuhi syarat setiap operasi `unsafe` yang dijalankannya. Blok `unsafe` menandai tempat pemrogram memberi jaminan itu; blok ini tidak menonaktifkan pemeriksa peminjaman dan tidak memeriksa apakah jaminan itu terpenuhi di runtime, yaitu saat program berjalan.

## Panggil runtime C milik sistem host

Jalankan [checked_c_abs](src/bin/checked_c_abs.rs) dari direktori akar workspace:

```sh
cargo run -p rust-unit-18 --bin checked_c_abs
```

Deklarasi antarmuka fungsi asing (FFI) ini mendeskripsikan fungsi C `int abs(int)`. `extern "C"` memilih konvensi pemanggilan C pada platform tersebut; `c_int` sesuai dengan tipe `int`-nya. Rust 2024 mewajibkan `unsafe extern` pada blok deklarasi karena kompiler tidak dapat mencocokkan tanda tangan fungsi itu dengan header C.

Telusuri masukan `-7` di dalam pembungkus: nilai mutlaknya dapat direpresentasikan sebagai `c_int`, jadi pembungkus memanggil fungsi C dan mengembalikan `Some(7)`. Untuk `c_int::MIN`, nilai mutlaknya satu lebih besar dari `c_int::MAX`. C tidak mendefinisikan perilaku `abs` jika hasilnya tidak dapat direpresentasikan. Mengembalikan `None` **sebelum** pemanggilan mencegah masukan itu diteruskan ke C; memeriksa nilai kembalian sudah terlambat.

Pemanggilan ini hanya meneruskan bilangan bulat. Jika struct digunakan bersama dengan C, tata letak field juga penting. Tata letak struct bawaan Rust tidak harus mengikuti urutan deklarasi. `#[repr(C)]` pada struct mengikuti aturan C pada platform target untuk urutan, perataan, dan padding field. Tipe field tetap harus cocok: atribut itu tidak mengubah `String` menjadi pointer ke string C.

## Turunkan dua pinjaman eksklusif dari satu pinjaman

Jalankan [split_mut](src/bin/split_mut.rs) dari direktori akar workspace:

```sh
cargo run -p rust-unit-18 --bin split_mut
```

1. Pembungkus menolak `mid > len` sebelum melakukan aritmetika pointer atau mengurangkan panjang. Untuk array empat elemen dan `mid = 2`, bagian kiri mencakup indeks `0..2`, dan bagian kanan `2..4`. Batas akhir rentang Rust tidak disertakan: indeks 2 hanya ada di bagian kanan.
2. Pointer mentah tidak membawa informasi peminjaman yang diperiksa kompiler. Di sini pointer berasal dari `&mut [T]` yang masih berlaku, jadi pointer itu memenuhi syarat perataan, bukan null, dan memiliki akses eksklusif ke elemen yang telah diinisialisasi dalam slice (tampilan atas deretan elemen). Kedua slice baru tetap berada dalam penyimpanan asal. *Masa berlaku referensi (lifetime)* keduanya terikat pada peminjaman masukan, dan tidak ada elemen yang bisa ditulis melalui kedua slice sekaligus.
3. Penulisan ke `left[0]` dan `right[1]` mengubah array asli menjadi `[10, 2, 3, 40]` tanpa menyalinnya. Setelah kedua pinjaman itu tidak lagi digunakan, program mencetak array dan mencoba indeks 5, yang dilaporkan ditolak.

Pada `mid = len`, pointer kanan boleh menunjuk tepat setelah elemen terakhir: slice-nya memiliki panjang nol dan tidak membaca atau menulis apa pun. Slice kosong pun membutuhkan pointer yang bukan null dan memenuhi syarat perataan; menurunkan pointer dari masukan mempertahankan kedua syarat itu. Untuk tipe berukuran nol seperti `()`, memajukan pointer sejumlah elemen tidak mengubah alamatnya. Kedua slice tetap mencakup rentang indeks yang tidak bertumpang tindih dan tidak menempati satu byte pun.

**Kesalahan umum:** Pointer awal yang berbeda tidak membuktikan bahwa kedua slice tidak bertumpang tindih. Slice kiri dengan panjang `len` akan meluas hingga mencakup bagian kanan jika bagian itu tidak kosong. Gunakan rentang indeks untuk membuktikan bahwa *kedua* panjang itu benar. Dalam kode produksi, gunakan metode standar `slice::split_at_mut_checked` agar tidak perlu mengulang pembuktian ini.

## Apa yang dapat diperiksa Miri

Miri menginterpretasikan Rust dan dapat mendeteksi galat seperti akses pointer yang tidak valid pada jalur kode yang dijalankannya. Eksekusi yang lulus bukan bukti untuk semua indeks atau tipe. Secara umum, Miri tidak dapat menjalankan atau memeriksa sembarang kode C native; model suatu fungsi asing tidak menguji implementasi di sistem host. Gunakan perintah `checked_c_abs` biasa di atas untuk pemanggilan native.

## Latihan

1. [Audit batas antarmuka dengan C](questions/01-audit-ffi-boundary.id.md)
2. [Audit slice yang tidak bertumpang tindih](questions/02-audit-disjoint-slices.id.md)

**Referensi:** The Rust Book — [Rust `unsafe`](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html); The Rust Reference — [Representasi `C`](https://doc.rust-lang.org/reference/type-layout.html#the-c-representation).
