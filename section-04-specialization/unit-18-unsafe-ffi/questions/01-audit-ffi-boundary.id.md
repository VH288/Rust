# Audit batas antarmuka dengan C

[English](01-audit-ffi-boundary.md)

Mulailah dari [checked_c_abs](../src/bin/checked_c_abs.rs). Jangan hapus pemeriksaan nilai minimum. Prediksi hasil untuk `0` dan `c_int::MAX`, lalu tambahkan pemanggilan untuk kedua nilai tersebut di `main`. Dari direktori akar workspace, jalankan `cargo run -p rust-unit-18 --bin checked_c_abs` untuk membandingkan hasilnya dengan prediksi Anda.

**Selesai jika:** Kedua pemanggilan baru mengembalikan masing-masing masukan di dalam `Some`, dan nilai minimum tetap menghasilkan `None`. Jelaskan mengapa memanggil fungsi C terlebih dahulu lalu memeriksa hasilnya tidak akan melindungi pemanggil. Jangan teruskan nilai minimum langsung ke C untuk mencoba gagasan itu.
