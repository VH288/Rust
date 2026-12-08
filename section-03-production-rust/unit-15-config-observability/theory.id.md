# Unit 15 — Konfigurasi dan observabilitas

[English](theory.md)

**Prasyarat:** Unit 04 (struct dan `Option`), Unit 06 (`Result`, argumen, dan I/O berkas), dan Unit 09 (penggunaan pertama `serde_json`).

## Baca konfigurasi yang memiliki versi

Serde memetakan tipe Rust ke format data dan sebaliknya. `#[derive(Deserialize)]` memberi tahu Serde cara membentuk `FileConfig` dari kolom-kolom bernama; `serde_json::from_str` membaca data JSON. Operasi kebalikannya, yaitu menulis nilai Rust dalam suatu format data, disebut serialisasi. `#[serde(deny_unknown_fields)]` membuat salah ketik seperti `prot` menghasilkan galat, bukan diabaikan begitu saja.

Kolom `version` wajib diisi dan menyatakan versi format berkas, bukan versi paket Cargo. Pembaca ini hanya mengenali versi `1`. Dengan menolak versi yang tidak didukung, program tidak akan menafsirkan berkas yang lebih baru dengan aturan lama.

Berkas boleh tidak memuat `port`, tetapi jika ada, `port` harus berupa bilangan bulat JSON dari 1 hingga 65535. Deserializer `Option` biasa menghasilkan `None` baik ketika kolom tidak ada maupun ketika nilainya `null`. Di sini, `#[serde(default)]` memberikan `None` hanya jika kolom tidak ada; deserializer khusus membaca nilai yang ada sebagai `NonZeroU16`, yang tidak menerima nol maupun bilangan di luar rentang `u16`. CLI menggunakan tipe Rust yang sama untuk membaca `--port`.

## Ikuti proses awal program

Jalankan [app_config](src/bin/app_config.rs) dari direktori akar workspace:

```sh
unit=section-03-production-rust/unit-15-config-observability
cargo run --quiet -p rust-unit-15 --bin app_config -- --config "$unit/fixtures/config.json"
cargo run --quiet -p rust-unit-15 --bin app_config -- --port 0
```

1. Baca `--config <path>` dan `--port <value>` dalam urutan mana pun. Masing-masing boleh muncul paling banyak sekali. Perintah kedua berhenti pada langkah ini dengan `invalid port` di stderr, status keluar bukan nol, dan stdout kosong.
2. Jika jalur diberikan, baca berkasnya, uraikan JSON-nya, dan periksa versinya sebelum memilih porta. Galat saat membaca atau menguraikan JSON mencantumkan jalur berkas dan galat penyebabnya. [Berkas contoh versi 2](fixtures/unsupported.json) menghasilkan pesan diagnostik bahwa versinya tidak didukung.
3. Pilih porta yang valid dari CLI terlebih dahulu, lalu porta dari berkas, lalu `8080`. Perintah pertama mencetak `port=8000` dari [berkas contoh versi 1](fixtures/config.json). Jika berkas valid tetapi tidak memuat porta, pilihan ditentukan oleh CLI atau nilai bawaan.

**Kesalahan umum:** Hanya memuat berkas jika `--port` tidak ada. Urutan prioritas menentukan nilai valid mana yang dipakai; urutan itu tidak membuat masukan yang keliru menjadi valid. Validasi setiap berkas yang diminta sebelum memilih porta.

## Amati keputusan program

`tracing::info!` menghasilkan peristiwa terstruktur dengan kolom `port` dan `source`. Pemformat `tracing-subscriber` mengirim log ke stderr melalui `.with_writer(io::stderr)`. Pada eksekusi pertama, cari `source=file`; kemungkinan lainnya adalah `cli` dan `default`. Dengan memisahkan log, stdout tetap dapat digunakan sebagai satu baris hasil, meskipun kedua aliran tampil di terminal yang sama. Program tidak mencatat peristiwa pemilihan jika proses awal gagal.

## Latihan

1. [Prediksi hasil berdasarkan urutan prioritas](questions/01-precedence-cases.id.md)
2. [Validasi nama yang wajib diisi](questions/02-validation-field.id.md)

**Referensi:** Serde — [Atribut kolom](https://serde.rs/field-attrs.html); tracing — [`tracing_subscriber::fmt`](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/fmt/index.html).
