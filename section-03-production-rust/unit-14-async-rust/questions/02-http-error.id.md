# Bedakan galat HTTP dari batas waktu

[English](02-http-error.md)

Mulailah dari [bounded_fetch](../src/bin/bounded_fetch.rs). Tambahkan rute lokal `GET /unavailable` yang langsung membalas dengan `503 Service Unavailable`. Tambahkan `unavailable` di akhir daftar jalur masukan, lalu buat laporan menunjukkan status HTTP tanpa mencocokkan teks pesan galat. Pertahankan batas dua tugas dan rute yang tidak kunjung merespons.

```sh
cargo run --quiet -p rust-unit-14 --bin bounded_fetch
```

Pastikan ketiga hasil awal tetap dicetak sesuai urutan masukan, diikuti `unavailable: HTTP 503` dan `peak pending: 2`. Hanya `stall` yang seharusnya diberi label `timeout`. Pada kegagalan yang mana klien benar-benar menerima respons HTTP?
