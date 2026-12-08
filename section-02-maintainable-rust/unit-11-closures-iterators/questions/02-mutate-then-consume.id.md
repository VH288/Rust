# Ubah isi vektor, lalu konsumsi vektornya

[English](02-mutate-then-consume.md)

Mulailah dengan vektor mutabel yang berisi `1`, `4`, dan `7`. Tambahkan satu pada setiap elemen di tempat melalui `iter_mut()`, lalu jumlahkan elemen yang telah diperbarui dengan mengonsumsi vektor melalui `into_iter()`.

**Pemeriksaan:** Cetak `[2, 5, 8]` sebelum mengonsumsi vektor dan `15` setelahnya. Prediksi mengapa kompilasi akan gagal jika perintah mencetak vektor dipindahkan setelah penjumlahan.
