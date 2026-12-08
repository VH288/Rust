# Unit 09 — Generik dan trait

[English](theory.md)

**Prasyarat:** [Unit 04 — Struct, enum, dan metode](../../section-01-fundamentals/unit-04-structs-enums-methods/theory.id.md) untuk `impl`, serta [Unit 07 — Modul dan crate](../unit-07-modules-crates/theory.id.md) untuk dependensi dan contoh iterator.

## Tipe konkret, batasan tipe, dan objek trait

**Trait** mendeskripsikan kemampuan sebuah tipe. `ReportFormat` mewajibkan metode `render`, tetapi setiap implementasi menentukan format laporannya sendiri. `TextFormat` dan `JsonFormat` adalah **tipe konkret** yang berbeda meskipun keduanya mengimplementasikan trait yang sama.

Fungsi **generik** menggunakan parameter tipe seperti `T` alih-alih menetapkan tipe masukan yang konkret. **Batasan trait** seperti `T: Display` mengharuskan pemanggil memakai tipe yang mengimplementasikan `Display` dan memungkinkan fungsi memformat nilai dengan `{}`. Compiler tetap mengetahui tipe konkret pada setiap pemanggilan. Untuk satu argumen, `value: impl Display` adalah cara singkat menulis argumen generik dengan batasan tersebut.

Dalam tipe kembalian, `impl Trait` memiliki arti lain: fungsi memilih satu tipe konkret dan pemanggil dapat menggunakannya melalui trait yang disebutkan. Fungsi [`matching_lines`](../unit-07-modules-crates/src/matching.rs) di Unit 07 mengembalikan `impl Iterator`, sehingga pemanggil dapat menelusuri hasil pencarian tanpa menyebut tipe filter atau closure. Unit 10 membahas anotasi *masa berlaku referensi (lifetime)* dalam signature itu.

Sebaliknya, `Box<dyn ReportFormat>` memiliki sebuah **objek trait**. `Box` dapat menyimpan salah satu pemformat di balik antarmuka yang sama. Saat runtime, yaitu ketika program berjalan, pemanggilan `render` diteruskan ke implementasi pemformat yang tersimpan. Gunakan tipe konkret jika hanya ada satu implementasi yang akan dipanggil, atau gunakan batasan generik jika pemanggil memilih tipe yang diketahui saat kompilasi.

**Kesalahan umum:** Mengembalikan `impl ReportFormat` dari fungsi yang cabang-cabang `match`-nya mengembalikan `TextFormat` dan `JsonFormat`. Keduanya mengimplementasikan trait yang sama, tetapi `impl Trait` sebagai tipe kembalian memerlukan satu tipe konkret yang sama di semua cabang. Gunakan `Box<dyn ReportFormat>` di sini agar kedua implementasi dapat menggunakan tipe hasil yang sama.

## Trait standar: `Display` dan `From`

`Display` menentukan cara memformat nilai sebagai teks dengan `{}`. Contoh ini menggunakannya untuk mencetak string laporan dan memformat nilai JSON. Mengimplementasikan `ReportFormat` tidak otomatis membuat pemformat juga mengimplementasikan `Display`.

`From` mendefinisikan konversi ke suatu tipe yang tidak dapat gagal. `String::from("Rust")` menggunakan `From<&str> for String` untuk mengubah slice string, yaitu tampilan atas teks melalui *peminjaman (borrowing)*, menjadi string yang dimiliki. Implementasi itu juga memungkinkan pemanggil memakai `"Rust".into()` jika tipe tujuan diketahui. Gunakan `TryFrom` jika konversi dapat gagal.

## Menelusuri contoh

Dari akar kurikulum:

```sh
cargo run -p rust-unit-09 --bin report_formats -- text
cargo run -p rust-unit-09 --bin report_formats -- json
cargo run -p rust-unit-09 --bin report_formats -- xml
```

1. [`report_formats`](src/bin/report_formats.rs) memerlukan satu argumen. `match` memilih pemformat bertipe konkret yang dibungkus dalam `Box` untuk `text` atau `json`. Jika format tidak dikenal atau argumen tidak diberikan, program mencetak `expected text or json` ke stderr dan keluar dengan status gagal.
2. `formatter.render(2)` memanggil implementasi yang dipilih dengan jumlah tetap. Pemformat teks menghasilkan `matches=2`. Pemformat JSON menggunakan makro `json!` milik `serde_json` untuk membangun objek dengan field `matches` yang bernilai angka, lalu memformatnya menjadi `{"matches":2}`. Unit 15 membahas JSON dan Serde lebih lanjut.
3. Pemformat menyertakan karakter baris baru di akhir; `print!` menulis string yang dikembalikan tanpa menambah karakter baris baru lagi.

## Latihan

1. [Format nilai dengan batasan tipe generik](questions/01-generic-display.id.md)
2. [Tambahkan pemformat laporan CSV](questions/02-csv-report.id.md)

## Referensi

- [The Rust Book: Trait](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [The Rust Book: Objek trait](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
