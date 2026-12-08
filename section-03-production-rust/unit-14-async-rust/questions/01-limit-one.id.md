# Jalankan dengan batas satu tugas

[English](01-limit-one.md)

Mulailah dari [bounded_fetch](../src/bin/bounded_fetch.rs). Ubah `MAX_PENDING` dari dua menjadi satu tanpa mengubah jalur, urutan masukan, maupun batas waktu satu detik per permintaan. Sebelum menjalankannya, prediksi kejadian apa yang harus terjadi sebelum `fast/3` dapat dimulai pada masing-masing batas.

```sh
cargo run --quiet -p rust-unit-14 --bin bounded_fetch
```

Pastikan ketiga baris hasil tidak berubah dan baris terakhir sekarang berbunyi `peak pending: 1`. Jelaskan bagaimana batas tersebut memengaruhi waktu tunggu sebelum `fast/3` dimulai, meskipun baris hasilnya tercetak paling akhir di antara permintaan pada kedua eksekusi. Dasarkan penjelasan Anda pada ketersediaan slot, bukan pada asumsi tentang durasi yang persis.
