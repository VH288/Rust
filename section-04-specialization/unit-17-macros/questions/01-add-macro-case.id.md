# Tambahkan satu kasus ke makro

[English](01-add-macro-case.md)

Mulailah dari [table_assertions](../src/bin/table_assertions.rs). Tambahkan pasangan ketiga dengan masukan `"\tCargo\n"`. Gunakan `"wrong"` sebagai nilai yang diharapkan pada eksekusi pertama, lalu perbaiki nilai tersebut dan jalankan kembali. Dari direktori akar workspace, gunakan `cargo run -p rust-unit-17 --bin table_assertions` untuk kedua eksekusi.

**Selesai jika:** Dengan nilai harapan yang salah, program berakhir dengan status keluar bukan nol, menampilkan masukan asli dengan tab dan baris baru sebagai urutan escape, dan tidak mencetak `all cases passed`. Setelah nilai harapan diperbaiki, program mencetak `all cases passed`.
