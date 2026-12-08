# Rencanakan perubahan API publik

[English](02-api-evolution.md)

Sebuah crate (unit kompilasi Rust) versi `1.4.0` menyediakan `labels(&self) -> Vec<String>` sebagai API publik. Anda ingin pemanggil memproses label satu per satu, sehingga Anda mempertimbangkan untuk menggantinya dengan `labels(&self) -> impl Iterator<Item = String>`. Tentukan apakah penggantian itu merusak kode pemanggil yang sudah ada, lalu usulkan migrasi sesuai SemVer.

**Kriteria selesai:** Tunjukkan apa yang terjadi pada pemanggil yang mengakses hasilnya dengan indeks. Cantumkan tanda tangan publik dan nomor versi pada tiap langkah migrasi yang Anda usulkan. Jika pemanggil lama perlu mengubah kode, tunjukkan kapan perubahan itu diperlukan.
