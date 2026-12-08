# Unit 13 — Utas dan sinkronisasi

[English](theory.md)

**Prasyarat:** Unit 03 (*kepemilikan (ownership)* dan *peminjaman (borrowing)*), Unit 06 (galat dan I/O berkas), Unit 11 (closure dan iterator), dan Unit 12 (pointer pintar).

## Utas dan `join()`

*Utas (thread)* adalah rangkaian instruksi yang dapat dijadwalkan secara mandiri oleh sistem operasi. Dua utas dapat sama-sama membuat kemajuan dalam rentang waktu yang tumpang tindih dan dapat berjalan serentak pada inti prosesor yang berbeda. Membuat utas baru memulai pekerjaan tanpa menunggu pekerjaan itu selesai. Pemanggilan `join()` menunggu utas tersebut selesai dan memberi tahu pemanggil apakah utas mengalami panic. Galat saat membaca berkas bukan panic: dalam contoh ini, utas pekerja mengirimkannya sebagai `Result`.

## Gunakan kanal alih-alih menulis ke data bersama

Jalankan [parallel_words](src/bin/parallel_words.rs) dari direktori akar workspace dengan [berkas contoh pertama](fixtures/first.txt) dan [berkas contoh kedua](fixtures/second.txt):

```sh
unit=section-03-production-rust/unit-13-threads-synchronization
cargo run -p rust-unit-13 --bin parallel_words -- "$unit/fixtures/first.txt" "$unit/fixtures/second.txt"
```

1. Utas utama membuat satu utas pekerja per jalur berkas dalam sebuah *cakupan (scope)*. `thread::scope` memungkinkan pekerja meminjam jalur tersebut karena cakupan tidak dapat berakhir selama masih ada pekerja yang berjalan.
2. Setiap pekerja membaca berkasnya sendiri, menghitung kata yang dipisahkan oleh spasi atau karakter whitespace lainnya, lalu mengirim jumlahnya atau galat yang menyebutkan jalur berkas. `mpsc` berarti **banyak pengirim, satu penerima**: setiap pekerja mendapat salinan pegangan pengirim, tetapi hanya utas utama yang menerima pesan. Tidak satu pun pekerja memperbarui penghitung bersama.
3. Utas utama melepas pengirim aslinya dan menunggu kedua pekerja selesai dengan `join()`. Setiap pekerja mengirim paling banyak satu pesan ke kanal tanpa batas kapasitas, jadi tidak ada pekerja yang harus menunggu ruang kosong saat utas utama menunggu mereka. Setelah itu, utas utama membaca semua pesan dari kanal dan menjumlahkan hitungannya. Pesan bisa tiba dalam urutan mana pun; penjumlahan tidak bergantung pada urutan itu. Jika pembacaan gagal, galat pertama yang diterima dikirim ke stderr dan program berakhir dengan status gagal.
4. Jika berhasil, utas utama menghitung kata dari berkas yang sama secara berurutan dan memastikan totalnya sama sebelum mencetak `sequential: 5` dan `parallel: 5`. Jangan ubah berkas saat contoh berjalan: kedua cara penghitungan membacanya secara terpisah.

**Kesalahan umum:** Membiarkan pengirim milik utas utama tetap hidup saat mengiterasi penerima. Setelah pesan terakhir, iterator menunggu pesan berikutnya karena masih ada pengirim yang hidup. Lepas pengirim yang tidak dipakai sebelum membaca habis isi kanal. Iterasi selesai setelah semua pengirim dilepas dan antrean kosong.

## `Send`, `Sync`, `Arc`, dan `Mutex`

- `Send` berarti suatu nilai dapat dipindahkan ke utas lain. `Sync` berarti referensi bersama ke nilai tersebut dapat dipindahkan ke utas lain (`T` bersifat `Sync` jika `&T` bersifat `Send`). Rust memeriksa aturan ini saat closure pekerja menangkap data.
- `Arc<T>` memberi beberapa utas kepemilikan atas nilai yang sama jika `T` dapat dibagikan dengan aman antarutas. `Arc<T>` melindungi penghitung referensi, bukan operasi tulis ke `T`.
- `Mutex<T>` hanya mengizinkan satu utas pada satu waktu mengakses nilai yang dilindungi. `lock()` menunggu akses dan mengembalikan objek penjaga jika berhasil; melepas penjaga membuka kunci. Gunakan `Arc<Mutex<T>>` jika utas memerlukan kepemilikan bersama sekaligus operasi tulis yang tersinkronisasi. Jika pekerjaan dapat dibagi menjadi bagian yang independen, seperti penghitungan kata ini, kirim hasilnya dan gabungkan di satu tempat.

## Batasi jumlah pekerja

Contoh ini memiliki tepat dua masukan, jadi cukup buat dua pekerja. Membuat satu utas untuk setiap berkas dalam daftar masukan yang panjang akan membuat penggunaan sumber daya bertambah seiring panjang daftar: tiap utas membutuhkan ruang stack, sedangkan pembacaan serentak dapat memakai banyak pegangan berkas dan saling berebut akses I/O. Untuk daftar dengan panjang berapa pun, tetapkan batas jumlah pekerja dan beri pekerjaan baru kepada pekerja yang sedang menganggur, alih-alih membuat satu utas untuk setiap pekerjaan.

## Latihan

1. [Laporkan galat pekerja sesuai urutan masukan](questions/01-worker-errors.id.md)
2. [Rancang skema dengan dua pekerja](questions/02-bounded-workers.id.md)

**Referensi:** The Rust Programming Language — [Konkurensi tanpa rasa takut](https://doc.rust-lang.org/book/ch16-00-concurrency.html); pustaka standar — [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/).
