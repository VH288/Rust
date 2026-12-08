# Kurikulum Rust

[English](README.md)

## Instalasi Rust

Ikuti [petunjuk instalasi resmi](https://www.rust-lang.org/tools/install) untuk memasang perangkat pengembangan Rust versi stabil dengan `rustup`. Jika pemasang meminta alat kompilasi untuk platform Anda, ikuti petunjuknya, lalu buka terminal baru. Jika `rustup` sudah terpasang, jalankan `rustup update stable`. Pastikan Rust dan Cargo tersedia:

```sh
rustc --version
cargo --version
```

Gunakan Rust 1.85 atau yang lebih baru untuk edisi 2024. Jika `cargo fmt` atau `cargo clippy` tidak tersedia, jalankan `rustup component add rustfmt clippy`.

Dari direktori ini, jalankan contoh pertama:

```sh
cargo run -p rust-unit-01 --bin hello_cargo
```

Jalankan pengujian yang diperkenalkan di Unit 08:

```sh
cargo test -p rust-unit-08
```

## Urutan belajar

Pelajari bagian dan unit sesuai urutan nomornya. Di setiap unit, baca teorinya, jalankan contoh dari direktori ini, lalu kerjakan latihannya.

1. **Menulis program kecil** (Unit 01–06)
   - [Unit 01 — Penyiapan dan Cargo](section-01-fundamentals/unit-01-setup-cargo/theory.id.md)
   - [Unit 02 — Tipe dan alur kendali](section-01-fundamentals/unit-02-types-control-flow/theory.id.md)
   - [Unit 03 — Kepemilikan dan peminjaman](section-01-fundamentals/unit-03-ownership-borrowing/theory.id.md)
   - [Unit 04 — Struct, enum, dan metode](section-01-fundamentals/unit-04-structs-enums-methods/theory.id.md)
   - [Unit 05 — Koleksi dan string](section-01-fundamentals/unit-05-collections-strings/theory.id.md)
   - [Unit 06 — Galat dan I/O berkas](section-01-fundamentals/unit-06-errors-file-io/theory.id.md)
2. **Membangun proyek Rust yang mudah dipelihara** (Unit 07–12)
   - [Unit 07 — Modul dan crate](section-02-maintainable-rust/unit-07-modules-crates/theory.id.md)
   - [Unit 08 — Pengujian dan dokumentasi](section-02-maintainable-rust/unit-08-tests-documentation/theory.id.md)
   - [Unit 09 — Generik dan trait](section-02-maintainable-rust/unit-09-generics-traits/theory.id.md)
   - [Unit 10 — Masa berlaku referensi](section-02-maintainable-rust/unit-10-lifetimes/theory.id.md)
   - [Unit 11 — Closure dan iterator](section-02-maintainable-rust/unit-11-closures-iterators/theory.id.md)
   - [Unit 12 — Pointer pintar](section-02-maintainable-rust/unit-12-smart-pointers/theory.id.md)
3. **Menulis Rust untuk produksi** (Unit 13–16)
   - [Unit 13 — Utas dan sinkronisasi](section-03-production-rust/unit-13-threads-synchronization/theory.id.md)
   - [Unit 14 — Rust asinkron](section-03-production-rust/unit-14-async-rust/theory.id.md)
   - [Unit 15 — Konfigurasi dan observabilitas](section-03-production-rust/unit-15-config-observability/theory.id.md)
   - [Unit 16 — Kinerja dan desain API](section-03-production-rust/unit-16-performance-api-design/theory.id.md)
4. **Mengembangkan keahlian** (Unit 17–20)
   - [Unit 17 — Makro](section-04-specialization/unit-17-macros/theory.id.md)
   - [Unit 18 — Rust `unsafe` dan FFI](section-04-specialization/unit-18-unsafe-ffi/theory.id.md)
   - [Unit 19 — Proyek spesialisasi](section-04-specialization/unit-19-specialization/theory.id.md)
   - [Unit 20 — Pemeliharaan dan kontribusi](section-04-specialization/unit-20-maintenance-contribution/theory.id.md)
