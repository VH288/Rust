# Unit 14 — Rust asinkron

[English](theory.md)

**Prasyarat:** Unit 06 (`Result` dan `?`), Unit 11 (iterator dan penangkapan nilai oleh closure), dan Unit 13 (*utas (thread)*, `join()`, dan `Send`).

## Apa yang terjadi saat `.await`?

Memanggil `async fn` menghasilkan **future**, yaitu nilai yang menyimpan apa yang perlu dilakukan operasi selanjutnya. Future dapat melanjutkan pekerjaannya saat di-poll, yaitu saat diperiksa apakah hasilnya sudah siap. `#[tokio::main]` memulai **runtime**, yaitu lingkungan eksekusi yang menjadwalkan tugas dan memantau kejadian seperti soket yang siap dibaca atau pewaktu yang habis. Saat tugas mencapai `.await`, tugas dapat langsung lanjut jika hasilnya sudah siap. Jika belum, tugas memberi kesempatan kepada runtime untuk menjalankan tugas lain di utas pekerja. Runtime dapat melakukan poll lagi setelah tugas yang menunggu dibangunkan. Sebaliknya, pemanggilan yang memblokir seperti `std::thread::sleep` akan menahan utas pekerja tersebut.

Menunggu tiga permintaan satu per satu dengan `.await` tetap bersifat berurutan. Membuat satu tugas untuk setiap permintaan yang *mendapat slot* memungkinkan waktu tunggu permintaan saling tumpang tindih. Tugas yang dibuat dapat tetap berjalan setelah fungsi pembuatnya selesai dan dapat berpindah antarutas pekerja. Di sini, `async move` memberi setiap tugas pegangan klien Reqwest, alamat, indeks, dan jalurnya sendiri (jalur berupa literal string). Menyalin pegangan itu membuat tugas berbagi satu kumpulan koneksi, bukan membuat klien baru.

## Ikuti pemrosesan sekumpulan permintaan

Jalankan [bounded_fetch](src/bin/bounded_fetch.rs) dari direktori akar workspace. Contoh ini melayani permintaan HTTP-nya sendiri; contoh memerlukan akses loopback, tetapi tidak memerlukan endpoint publik.

```sh
cargo run --quiet -p rust-unit-14 --bin bounded_fetch
```

1. Ikat soket ke `127.0.0.1:0` **sebelum** menjalankan tugas server Axum. Porta `0` meminta sistem operasi memilih porta yang tersedia; `local_addr()` memberi tahu klien porta mana yang ditetapkan. `/fast/{id}` membalas dengan ID. `/stall` mengembalikan future yang tidak pernah siap tanpa terus-menerus memeriksa kesiapan dalam loop.
2. Isi dua slot dalam `JoinSet` Tokio dengan `fast/1` dan `stall`. `join_next().await` mengeluarkan tugas mana pun yang selesai terlebih dahulu. Baru setelah itu `fast/3` boleh mengisi slot yang kosong; permintaan ini tidak harus menunggu permintaan yang tertahan. Inilah **backpressure**: ketika set penuh, bagian yang memasukkan pekerjaan berhenti mengambil masukan. Nilai puncak adalah nilai `JoinSet::len()` terbesar yang tercatat tepat setelah suatu tugas dimasukkan. Angka ini menghitung tugas klien yang belum diambil dengan `join_next()`, meskipun tugasnya sudah selesai, bukan jumlah utas atau soket yang terbuka.
3. Klien bersama tidak menggunakan proksi dan memberi tiap permintaan waktu paling lama satu detik, dari mulai menyambung hingga selesai membaca isi respons. Permintaan yang tertahan mencapai batas waktu itu. `is_timeout()` membedakannya dari galat lain; kegagalan koneksi atau galat HTTP dari `error_for_status()` tidak diberi label timeout. Simpan setiap hasil pada indeks masukannya, lalu cetak sesuai urutan masukan, bukan urutan selesai:

   ```text
   fast/1: 1
   stall: timeout
   fast/3: 3
   peak pending: 2
   ```

## Pembatalan dan masa hidup tugas

Batas waktu klien berarti **klien berhenti menunggu**, bukan berarti server berhenti bekerja atau mengurungkan tindakan apa pun. Program memiliki server uji ini: setelah semua permintaan diproses, program memanggil `abort()` pada tugas server dan menunggu tugas itu melalui pegangannya agar server berhenti menerima koneksi sebelum program keluar. Keluar dari `main` juga melepas runtime dan semua tugas koneksi uji yang tersisa. Sekadar melepas `JoinHandle` biasa milik Tokio akan melepaskan tugas dari pegangannya, bukan membatalkan tugas tersebut.

**Kesalahan umum:** Mulai tugas untuk semua masukan terlebih dahulu, lalu tunggu hasilnya dua demi dua. Itu hanya membatasi kode yang menunggu, bukan jumlah permintaan yang sudah dimulai. Periksa apakah ada slot kosong *sebelum* membuat tugas.

## Latihan

1. [Jalankan dengan batas satu tugas](questions/01-limit-one.id.md)
2. [Bedakan galat HTTP dari batas waktu](questions/02-http-error.id.md)

**Referensi:** The Rust Programming Language — [Future dan sintaks asinkron](https://doc.rust-lang.org/book/ch17-01-futures-and-syntax.html); Tokio — [`JoinSet`](https://docs.rs/tokio/latest/tokio/task/struct.JoinSet.html).
