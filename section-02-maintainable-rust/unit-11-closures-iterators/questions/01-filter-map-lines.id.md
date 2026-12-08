# Pangkas spasi di tepi baris dan lewati baris kosong

[English](01-filter-map-lines.md)

Mulailah dengan `"  pear \n\n  \n café\n  apple  "` dalam program Rust. Gunakan `lines()` dan adaptor iterator untuk memangkas spasi putih di awal dan akhir tiap baris. Buang baris yang kosong setelah pemangkasan, lalu kumpulkan slice pinjaman yang tersisa ke dalam vektor tanpa mengurutkannya.

**Pemeriksaan:** Cetak vektor dengan format debug. Hasilnya harus `["pear", "café", "apple"]` dalam urutan tersebut, tanpa baris yang sudah kosong sejak awal maupun baris yang kosong setelah dipangkas.
