# Unit 19 — Proyek spesialisasi

[English](theory.md)

**Prasyarat:** Unit 07 (crate pustaka dan biner), Unit 08 (pengujian integrasi), Unit 14 (Tokio dan HTTP), dan Unit 15 (JSON).

## Apa yang berubah saat Anda memilih jalur?

- **Backend:** Klien bergantung pada kontrak HTTP, bukan pada cara data disimpan. Di unit ini, Anda membuat katalog yang memungkinkan klien membedakan permintaan yang tidak valid dari barang yang tidak ditemukan hanya dengan memeriksa status HTTP.
- **Sistem tertanam:** Mikrokontroler mungkin hanya memiliki beberapa KiB RAM dan tidak memiliki sistem operasi. Crate (unit kompilasi Rust) dengan `#![no_std]` menggunakan `core` tanpa mengasumsikan `std` tersedia; buffer berukuran tetap dapat menjaga agar perulangan pembacaan sensor tidak melebihi batas memori, tanpa menggunakan heap.
- **Sistem:** Alat pengolah berkas dapat memproses rekaman satu per satu alih-alih membaca seluruh berkas ke memori. Ukur penggunaan memori puncak pada masukan berukuran besar dan pastikan alat itu tetap menghasilkan rekaman yang sama.
- **WebAssembly:** Modul Rust dapat menjalankan komputasi di dalam peramban, tetapi lingkungan host yang menyediakan akses ke fasilitas seperti DOM. Untuk filter gambar, ukur biaya memindahkan piksel melintasi batas antara modul dan host, serta biaya proses pemfilteran itu sendiri.
- **Perkakas bahasa:** Parser atau layanan editor harus bisa menangani masukan yang belum selesai. Salah satu pemeriksaan yang berguna adalah melihat apakah alat itu dapat menunjukkan token yang hilang sambil tetap mengenali pernyataan valid berikutnya.

## Proyek backend terpandu: satu pencarian katalog

1. Buka [router](src/lib.rs). `app()` menghubungkan `GET /items/{id}` ke sebuah handler. Sebelum handler dijalankan, ekstraktor `Path<u64>` dari Axum mencoba mengurai segmen jalur sebagai bilangan bulat tak bertanda. `oops` tidak dapat diurai, sehingga Axum langsung mengirim **400 Bad Request**.
2. Telusuri `1` dan `999` di dalam handler. Keduanya lolos ekstraksi, tetapi hanya `1` yang memiliki entri. Handler memasangkan status dengan isi respons `Json`: **200** dengan `{"id":1,"name":"Pencil"}`, atau **404** dengan `{"error":"item not found"}`. Tidak ada basis data atau layanan eksternal yang terlibat.
3. Jalankan [server](src/bin/catalog_server.rs) dari direktori akar workspace. Program biner hanya mendengarkan pada alamat loopback, lalu melayani permintaan melalui `app()`. Jika port sudah dipakai, program melaporkan galat saat mengikat alamat, bukan beralih ke alamat lain.

   ```sh
   cargo run -p rust-unit-19 --bin catalog_server
   ```

   Di terminal kedua, gunakan `curl -i --noproxy '*' http://127.0.0.1:3000/items/1` untuk melihat status HTTP, header, dan isi respons. Ganti `1` dengan `999`, lalu `oops`. Permintaan mana yang tidak pernah sampai ke handler? Hentikan server dengan Ctrl-C.

4. Baca [pengujian integrasi HTTP](tests/catalog_http.rs), lalu jalankan:

   ```sh
   cargo test -p rust-unit-19 --test catalog_http
   ```

   **Kesalahan umum:** Pengujian pada port 3000 bisa saja mengakses salinan lama program biner. Sebagai gantinya, pengujian mengikat alamat `127.0.0.1:0`, menanyakan kepada listener port mana yang diberikan sistem operasi, lalu melayani permintaan pada port itu dengan `app()` yang sama. Pengujian mengirim permintaan sungguhan dan membandingkan nilai JSON hasil penguraian, sehingga urutan kunci objek tidak berpengaruh.

## Latihan

1. [Tambahkan barang kedua ke katalog](questions/01-second-catalog-item.id.md)
2. [Pilih jalur dan batasan yang dapat diukur](questions/02-choose-a-track.id.md)

## Referensi

- [Axum: ekstraksi `Path` dan penolakan](https://docs.rs/axum/0.8/axum/extract/struct.Path.html)
- [The Embedded Rust Book: lingkungan `no_std`](https://docs.rust-embedded.org/book/intro/no-std.html)
