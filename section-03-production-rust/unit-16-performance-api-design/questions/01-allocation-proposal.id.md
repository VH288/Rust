# Usulkan penghapusan sebuah alokasi

[English](01-allocation-proposal.md)

Mulailah dari [trim_benchmark](../src/bin/trim_benchmark.rs). Pada implementasi yang mengalokasikan memori, temukan operasi penyalinan yang tidak diperlukan untuk menghitung byte. Dari direktori akar workspace, jalankan `cargo run --quiet --release -p rust-unit-16 --bin trim_benchmark` beberapa kali sebelum dan sesudah menghapus operasi penyalinan itu di versi lokal Anda. Jangan ubah masukan, jumlah putaran (10.000), maupun implementasi pembanding yang menggunakan *peminjaman (borrowing)*.

**Kriteria selesai:** Asersi bahwa kedua hasil sama tetap terpenuhi dan program tetap mencetak `bytes per pass: 18`. Catat durasi dengan profil rilis sebelum dan sesudah perubahan, lalu jelaskan apakah perbedaannya konsisten di berbagai eksekusi Anda.
