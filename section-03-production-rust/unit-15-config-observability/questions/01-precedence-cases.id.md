# Prediksi hasil berdasarkan urutan prioritas

[English](01-precedence-cases.md)

Mulailah dari [app_config](../src/bin/app_config.rs) dan jalankan dari direktori akar workspace. Sebelum setiap eksekusi, prediksi isi stdout dan kolom `source` di stderr: tanpa opsi; dengan `--config` yang menunjuk ke [berkas contoh versi 1](../fixtures/config.json); lalu dengan berkas yang sama, tetapi letakkan `--port 9000` di depan. Ulangi pemanggilan terakhir dengan [berkas contoh versi 2](../fixtures/unsupported.json).

**Kriteria selesai:** Bandingkan tiga eksekusi pertama dengan prediksi Anda. Pada eksekusi terakhir, pastikan status keluar bukan nol, ada pesan diagnostik versi di stderr, dan stdout kosong. Jelaskan mengapa penggantian nilai lewat CLI yang sama tidak membuat berkas itu dapat digunakan.
