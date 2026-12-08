# Bandingkan makro dengan fungsi

[English](02-macro-or-function.md)

Mulailah dari dua pasangan di [table_assertions](../src/bin/table_assertions.rs). Bandingkan pemanggilan makro dengan pemanggilan `fn assert_trimmed(cases: &[(&str, &str)])` yang akan memeriksa pasangan yang sama. Tulis pemanggilan fungsinya, bukan isi fungsinya.

**Selesai jika:** Anda menunjukkan bagian sintaks yang tidak perlu ditulis di tempat pemanggilan makro, menjelaskan di mana pengulangan terjadi pada masing-masing versi, dan memilih versi yang akan Anda gunakan jika pemanggil sudah memiliki slice berisi kasus-kasus tersebut.
