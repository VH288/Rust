# Ubah string di tempat

[English](03-mutate-in-place.md)

Mulailah dengan [`mutable_string.rs`](../src/bin/mutable_string.rs). Ganti fungsi pembantu salam dengan fungsi yang menerima `&mut String`, menambahkan `!` di akhir hanya jika belum ada, dan tidak mengembalikan nilai. Pertahankan string awal `Hello`.

Panggil fungsi pembantu tersebut dua kali pada `String` yang sama dan cetak setelah setiap pemanggilan. Kedua baris harus berupa `Hello!`: pemanggilan pertama menambahkan tanda baca dan pemanggilan kedua membiarkannya tidak berubah.
