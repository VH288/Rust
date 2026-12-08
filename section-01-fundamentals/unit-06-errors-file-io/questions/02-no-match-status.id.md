# Status tanpa kecocokan

[English](02-no-match-status.md)

Ubah [file_search](../src/bin/file_search.rs) agar pemanggil dapat membedakan kecocokan, tidak adanya kecocokan, dan berkas yang tidak ada berdasarkan status keluar. Dalam shell, periksa status dengan `echo $?` segera setelah setiap kali menjalankan program.

| Kata pencarian | Berkas | Status yang diharapkan | Keluaran yang diharapkan |
|---|---|---:|---|
| `Rust` | [search.txt](../fixtures/search.txt) | 0 | `Rust is fun` di stdout |
| `missing` | [search.txt](../fixtures/search.txt) | 1 | Tidak ada keluaran |
| `Rust` | `missing.txt` yang tidak ada di sebelah fixture | 2 | Diagnostik yang menyebutkan path di stderr; tidak ada keluaran di stdout |
