# Unit 02 — Tipe dan alur kendali

[English](theory.md)

## Prasyarat

Baca Unit 01 dan pastikan Anda dapat menjalankan contoh Cargo dari akar kurikulum. Unit ini menggunakan masukan dari terminal, `let`, fungsi, dan nilai dasar.

## Nilai, tipe, dan fungsi

Setiap nilai memiliki tipe. Rust dapat menyimpulkan banyak tipe dari konteks, tetapi anotasi seperti `let target: i32 = 42;` menyatakan secara eksplisit bahwa nilainya bertipe bilangan bulat bertanda. Pengikatan nama ke nilai tidak dapat diubah kecuali dideklarasikan dengan `mut`. Utamakan pengikatan yang tidak dapat diubah jika nilainya tidak berubah. Fungsi mendeklarasikan tipe parameter dan tipe kembalian. Ekspresi terakhirnya (tanpa titik koma) menjadi nilai kembalian. Pernyataan melakukan tindakan; ekspresi menghasilkan nilai.

`if` adalah ekspresi, sehingga cabang-cabangnya dapat menghasilkan nilai dengan tipe yang sama. Gunakan `match` ketika sebuah nilai dapat muncul dalam beberapa bentuk yang perlu dibedakan, seperti `Result` yang dikembalikan setelah teks diurai. `Ok` memuat bilangan bulat hasil penguraian; `Err` berarti teks tersebut bukan bilangan bulat yang valid.

## Perulangan dan masukan

`loop` mengulang hingga mencapai `break`; `while` mengulang selama kondisinya benar; `for` mengunjungi setiap elemen dalam iterator. `guessing_game` menggunakan `for` untuk menelusuri baris-baris masukan standar, sehingga setiap baris ditangani sekali dan perulangan berakhir dengan sendirinya saat masukan habis. Target untuk contoh ini ditetapkan pada 42. Penguraian membedakan teks yang tidak valid dari bilangan bulat yang valid, lalu cabang `match` dengan kondisi tambahan membandingkan tebakan yang valid dengan target. Masukan yang tidak valid tidak membuat program berhenti karena galat atau menghalanginya membaca baris selanjutnya.

Jalankan dari akar kurikulum:

```sh
cargo run -p rust-unit-02 --bin guessing_game
```

Masukkan satu tebakan per baris. Sebagai contoh, `oops`, `20`, `80`, dan `42` menghasilkan `invalid guess`, `too low`, `too high`, dan `correct`. Akhiri masukan dengan Ctrl-D pada terminal di sistem mirip Unix, atau Ctrl-Z lalu Enter di Windows. Jika masukan kosong (langsung EOF), program selesai secara normal tanpa keluaran.

## Kesalahan umum

Mengurai teks masukan pengguna dengan `.unwrap()` memicu panik jika format masukannya salah. Sebagai gantinya, gunakan pencocokan pola pada `Result`: tangani `Ok(value)` dan `Err(_)` secara eksplisit, seperti pada contoh ini. Perhatikan juga bahwa bilangan bulat yang formatnya valid tetapi berada di luar rentang `i32` tidak dapat diurai dan dilaporkan sebagai masukan yang tidak valid.

## Latihan

1. [Klasifikasikan bilangan bulat](questions/01-classify-integer.id.md)
2. [Batasi jumlah tebakan](questions/02-bounded-guesses.id.md)

## Referensi resmi

- [Buku Rust: Tipe data](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [Buku Rust: Alur kendali](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
