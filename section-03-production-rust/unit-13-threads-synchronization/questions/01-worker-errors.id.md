# Laporkan galat pekerja sesuai urutan masukan

[English](01-worker-errors.md)

Mulailah dari [parallel_words](../src/bin/parallel_words.rs). Ubah cara *utas (thread)* utama menangani hasil pekerja agar semua galat pembacaan dilaporkan sesuai urutan jalur berkas yang diberikan, tanpa bergantung pada pekerja mana yang mengirim lebih dulu.

Dari direktori akar workspace, gunakan dua jalur yang tidak ada:

```sh
unit=section-03-production-rust/unit-13-threads-synchronization
cargo run -p rust-unit-13 --bin parallel_words -- "$unit/fixtures/missing-z.txt" "$unit/fixtures/missing-a.txt"
```

Pastikan stderr menyebut `missing-z.txt` sebelum `missing-a.txt`, status keluar bukan nol, dan stdout tidak memuat total. Ulangi dengan urutan jalur yang dibalik dan pastikan urutan galat juga terbalik.
