# Unit 20 — Pemeliharaan dan kontribusi

[English](theory.md)

**Prasyarat:** Unit 07 (crate pustaka dan biner), Unit 08 (pengujian integrasi), dan Unit 16 (invarian dan kompatibilitas API).

## Telusuri isu lokal dari laporan hingga peninjauan

Kerjakan di salinan kurikulum Anda sendiri. Jalankan perintah dari direktori akar workspace. Anda tidak memerlukan akun layanan hosting atau repositori jarak jauh.

### 1. Jelaskan masalah dan reproduksi bug

Pemanggil meminta semua item yang tersisa dalam koleksi berisi empat item, mulai dari indeks `2`, dengan meneruskan `usize::MAX` sebagai batas jumlah item per halaman. Rentang setengah terbuka yang diharapkan adalah `2..4`: rentang itu mencakup indeks `2` dan `3`, tetapi tidak mencakup `4`. Dalam implementasi lama, penambahan batas ke indeks awal dengan `+` menyebabkan overflow pada build debug.

Buka [fungsi bantu](src/lib.rs) dan [pengujian integrasinya](tests/pagination_regression.rs). Kode awal sudah memuat perbaikan dan pengujian regresi. Untuk mereproduksi bug lama di salinan Anda, ganti `start.saturating_add(limit).min(len)` dengan `(start + limit).min(len)`, lalu jalankan hanya target pengujian ini tanpa `--release`:

```sh
cargo test -p rust-unit-20 --test pagination_regression
```

Pengujian `oversized_limit_stops_at_collection_end` seharusnya gagal karena panic akibat overflow, bukan karena asersi mendeteksi rentang yang salah. Pengujian lain memeriksa offset yang melewati akhir (`4..4`) dan batas nol (`2..2`); keduanya seharusnya tetap lulus. Pengujian regresi mengubah langkah reproduksi dalam laporan isu menjadi pemeriksaan API publik yang dapat diulang.

### 2. Pulihkan perbaikan minimal dan verifikasi

Pulihkan `start.saturating_add(limit).min(len)` dan jalankan kembali perintah pengujian yang sama. Ketiga pengujian seharusnya lulus. `offset.min(len)` memastikan indeks awal tidak melewati panjang koleksi. Penjumlahan saturasi berhenti di `usize::MAX` alih-alih mengalami overflow, dan `.min(len)` terakhir membatasi indeks akhir agar tidak melebihi panjang koleksi. Bersama-sama, langkah ini menjaga `0 <= start <= end <= len` sehingga rentangnya dapat digunakan untuk mengambil slice (tampilan atas deretan elemen) dari koleksi dengan panjang tersebut.

**Kesalahan umum:** Membatasi `(start + limit)` setelah penjumlahan tampak aman, tetapi `.min(len)` tidak dapat mencegah overflow yang sudah terjadi saat penjumlahan. Gunakan penjumlahan saturasi sebelum membatasi hasilnya.

Jalankan [demo](src/bin/pagination_demo.rs) untuk melihat pemanggilan yang sama dari program biner:

```sh
cargo run -p rust-unit-20 --bin pagination_demo
```

Program mencetak `2..4`.

### 3. Tinjau perubahan dan catat kompatibilitasnya

Tinjau fungsi bantu dan pengujian regresi berdampingan. Apakah pengujian gagal karena alasan yang disebutkan dalam isu? Apakah perbaikan menjaga invarian rentang tanpa perlakuan khusus untuk satu masukan? Jangan sertakan penggantian nama atau refaktor yang tidak terkait dalam patch agar peninjau dapat langsung memeriksa kedua hal itu.

Catat apa yang akan terlihat oleh pemanggil: tanda tangan fungsi tidak berubah, dan permintaan yang sebelumnya tidak menyebabkan overflow tetap menghasilkan rentang yang sama. Permintaan dengan batas yang terlalu besar sekarang mengembalikan rentang yang tersisa, alih-alih memicu panic saat pemeriksaan overflow aktif atau berpotensi menghasilkan rentang yang salah saat pemeriksaan nonaktif.

## Latihan

1. [Periksa koleksi kosong](questions/01-empty-collection.id.md)
2. [Tulis draf kontribusi](questions/02-write-a-contribution.id.md)

## Referensi

- [Pustaka standar Rust: `usize::saturating_add`](https://doc.rust-lang.org/std/primitive.usize.html#method.saturating_add)
- [The Rust Programming Language: pengorganisasian pengujian](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
