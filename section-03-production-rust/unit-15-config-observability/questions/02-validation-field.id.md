# Validasi nama yang wajib diisi

[English](02-validation-field.md)

Mulailah dari [app_config](../src/bin/app_config.rs). Perluas format berkas dengan kolom string `name` yang wajib ada dan tidak boleh kosong setiap kali berkas konfigurasi diberikan. Buat tiga salinan sementara dari [berkas contoh versi 1](../fixtures/config.json): satu dengan `name` bernilai `"Study app"`, satu dengan `name` bernilai `""`, dan satu tanpa `name`.

**Kriteria selesai:** Jalankan program dengan masing-masing dari ketiga berkas dan sertakan `--port 9000`. Hanya berkas pertama yang seharusnya menghasilkan `port=9000`; dua lainnya harus menghasilkan penjelasan masalah di stderr, status keluar bukan nol, dan stdout kosong. Tanpa berkas konfigurasi, pastikan nilai bawaan semula masih berfungsi.
