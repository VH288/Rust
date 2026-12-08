# Unit 16 — Kinerja dan desain API

[English](theory.md)

**Prasyarat:** Unit 03 (*kepemilikan (ownership)* dan *peminjaman (borrowing)*), Unit 05 (string dan panjang dalam byte), Unit 07 (API publik), dan Unit 11 (iterator).

## Bandingkan alokasi dengan peminjaman

`str::trim` mengembalikan `&str` yang menunjuk ke bagian dari masukan asli. Jika Anda memanggil `.to_owned()` pada hasil tersebut, Anda memperoleh `String`; jika slice (tampilan atas bagian data tanpa menyalinnya) tidak kosong, operasi itu mengalokasikan buffer di heap dan menyalin byte. Jika Anda hanya memerlukan `.len()`, slice yang dipinjam memberi jumlah byte UTF-8 yang sama tanpa alokasi itu. Menyalin byte agar hasil memiliki datanya sendiri masuk akal jika hasilnya harus tetap dapat digunakan setelah masukan tidak lagi tersedia.

Jalankan [trim_benchmark](src/bin/trim_benchmark.rs) dari direktori akar workspace:

```sh
cargo run --quiet --release -p rust-unit-16 --bin trim_benchmark
```

1. Kedua implementasi memangkas karakter whitespace dari awal dan akhir empat masukan yang sama. Total panjangnya `4 + 5 + 0 + 9 = 18` byte. Masukan yang hanya berisi whitespace menjadi kosong pada kedua implementasi; `String` kosong tidak memerlukan buffer di heap.
2. `measure` mengukur waktu untuk 10.000 putaran per implementasi menggunakan `Instant`. Kedua implementasi melewatkan masukan, slice hasil pemangkasan, dan total per putaran ke `black_box` untuk mengurangi kemungkinan pengoptimal melewatkan pekerjaan tersebut. Ini hanya upaya untuk menghambat pengoptimalan, bukan jaminan tentang kode yang dihasilkan.
3. Program menggunakan asersi untuk memastikan bahwa putaran terakhir dari tiap loop menghasilkan total yang sama sebelum mencetak `bytes per pass: 18` dan kedua durasi pengukuran. Latihan ini tidak mensyaratkan salah satu implementasi lebih cepat.

## Ukur dalam kondisi yang konsisten

Profiling menjawab *di mana* program nyata menghabiskan waktu CPU atau melakukan alokasi. Benchmarking menjawab *berapa besar* biaya suatu beban kerja yang sudah ditentukan dan memungkinkan Anda membandingkan beberapa versi. Gunakan profil dari eksekusi yang mewakili penggunaan nyata untuk menentukan apa yang layak diukur.

**Kesalahan umum:** Membandingkan `cargo run` dengan profil bawaan sebelum perubahan dan `cargo run --release` sesudahnya. Profil pengembangan bawaan Cargo menonaktifkan pengoptimalan, sedangkan profil rilis mengaktifkannya. Gunakan profil rilis, perangkat pengembangan, mesin, dan masukan yang sama sebelum dan sesudah perubahan. Ulangi pengukuran dan catat seberapa besar hasilnya bervariasi. Contoh ini selalu mengukur implementasi yang mengalokasikan memori terlebih dahulu dan menggunakan masukan tetap yang sangat kecil. Anggap ini sebagai demonstrasi pengukuran waktu, bukan tolok ukur yang ketat atau bukti untuk beban kerja lain.

## Pertahankan kontrak API publik

Invarian API adalah kondisi yang dapat diandalkan pemanggil setiap kali menggunakan API. Fungsi yang memangkas baris dapat menjanjikan satu hasil per masukan dalam urutan aslinya, termasuk hasil kosong untuk baris yang hanya berisi whitespace. Pengujian dapat memastikan janji itu tetap terpenuhi saat Anda mengubah implementasi. Tipe kembalian publik juga bagian dari kontrak: pemanggil dapat mengandalkan operasi yang disediakan tipe tersebut dan apakah hasilnya memiliki data sendiri atau meminjamnya.

Semantic Versioning (SemVer) menyatakan kompatibilitas antarversi. Untuk crate (unit kompilasi Rust) stabil versi `1.x`, rilis patch dapat memperbaiki bug tanpa merusak kode pemanggil, rilis minor dapat menambah fitur yang kompatibel, dan perubahan yang tidak kompatibel memerlukan versi mayor baru. Cargo memperlakukan versi sebelum 1.0 secara berbeda: misalnya, `0.2.0` berada di luar rentang kompatibilitas bawaan untuk dependensi yang dideklarasikan sebagai `"0.1.0"`.

## Latihan

1. [Usulkan penghapusan sebuah alokasi](questions/01-allocation-proposal.id.md)
2. [Rencanakan perubahan API publik](questions/02-api-evolution.id.md)

**Referensi:** Cargo — [Profil](https://doc.rust-lang.org/cargo/reference/profiles.html) dan [Kompatibilitas SemVer](https://doc.rust-lang.org/cargo/reference/semver.html).
