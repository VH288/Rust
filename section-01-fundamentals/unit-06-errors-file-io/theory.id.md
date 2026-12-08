# Unit 06 — Galat dan I/O berkas

[English](theory.md)

**Prasyarat:** [Unit 02 — Tipe dan alur kontrol](../unit-02-types-control-flow/theory.id.md) untuk fungsi dan `match`, serta [Unit 05 — Koleksi dan string](../unit-05-collections-strings/theory.id.md) untuk `String`, `&str`, dan UTF-8.

`Result<T, E>` menyimpan `Ok(value)` saat berhasil atau `Err(error)` saat gagal. Ketika fungsi mengembalikan `Result`, `?` mengambil nilai dari `Ok` atau segera mengembalikan galat, dengan mengonversi tipenya jika diperlukan. Pemanggil dapat menangani galat tersebut; `?` tidak mencetaknya atau menyebabkan panic.

Berkas yang tidak ada atau argumen yang tidak valid adalah galat yang dapat dipulihkan: program dapat menjelaskan apa yang salah dan membiarkan pengguna memperbaikinya. Panic digunakan untuk bug program atau asumsi yang tidak terpenuhi sehingga eksekusi normal tidak dapat dilanjutkan, bukan untuk galat masukan yang sudah diperkirakan.

Argumen baris perintah diterima sebagai nilai-nilai terpisah. Dengan `cargo run`, `--` memisahkan opsi Cargo dari argumen contoh. Dalam contoh ini, `args_os().skip(1)` melewati nama program. Kata pencarian harus berupa UTF-8 karena digunakan sebagai teks; argumen berkas tetap dalam representasi asli sistem operasi. `fs::read_to_string` membaca seluruh berkas ke dalam `String` UTF-8; operasi ini gagal jika berkas tidak dapat dibaca atau bukan UTF-8 yang valid.

**Kesalahan umum:** Memanggil `unwrap()` pada hasil pembacaan berkas menyebabkan panic jika pengguna salah mengetik path. Sebagai gantinya, sertakan path dalam galat dengan `map_err`, teruskan galat dengan `?`, dan biarkan `main` mencetak diagnostik ke stderr serta mengembalikan status kegagalan.

## Menelusuri contoh

Jalankan [file_search](src/bin/file_search.rs) terhadap [berkas contoh](fixtures/search.txt) dari akar kurikulum:

```sh
cargo run --quiet -p rust-unit-06 --bin file_search -- Rust section-01-fundamentals/unit-06-errors-file-io/fixtures/search.txt
cargo run --quiet -p rust-unit-06 --bin file_search -- missing section-01-fundamentals/unit-06-errors-file-io/fixtures/search.txt
cargo run --quiet -p rust-unit-06 --bin file_search -- Rust section-01-fundamentals/unit-06-errors-file-io/fixtures/missing.txt
```

1. `run` memeriksa bahwa ada tepat dua argumen dan menolak kata pencarian kosong sebelum membaca berkas.
2. Perulangan memeriksa setiap baris dengan `contains`, lalu mencetak baris yang cocok sesuai urutan dalam berkas. `Rust` cocok dengan `Rust is fun` tetapi tidak dengan `rust is lowercase`. Pencarian `missing` berhasil tanpa keluaran karena berkas berhasil dibaca.
3. Untuk berkas yang tidak ada, `?` mengembalikan galat sebelum perulangan berjalan. `main` mencetak path dan alasannya ke stderr, lalu mengembalikan status bukan nol.

## Latihan

1. [Nomori baris yang cocok](questions/01-number-matches.id.md)
2. [Status tanpa kecocokan](questions/02-no-match-status.id.md)

## Referensi

- [The Rust Book: Penanganan galat](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Pustaka standar: `fs::read_to_string`](https://doc.rust-lang.org/std/fs/fn.read_to_string.html)
