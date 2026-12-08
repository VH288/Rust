# Latihan 01 — Format nilai dengan batasan tipe generik

[English](01-generic-display.md)

Dalam program Rust percobaan, tulis satu fungsi generik dengan batasan `Display` yang menerima sebuah nilai dan mencetaknya setelah `value=`. Panggil fungsi yang sama, pertama dengan bilangan bulat `7`, lalu dengan nilai `&str` berupa `"Rust"`.

Latihan selesai jika program mencetak `value=7` pada baris pertama dan `value=Rust` pada baris kedua, tanpa mengonversi salah satu argumen menjadi `String` sebelum meneruskannya ke fungsi.
