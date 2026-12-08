# Unit 10 — Masa berlaku referensi

[English](theory.md)

**Prasyarat:** Unit 03 (*kepemilikan (ownership)* dan slice string) serta Unit 04 (struct dan `Option`).

## Satu argumen, dua slice pinjaman

Jalankan [borrowed_pair](src/bin/borrowed_pair.rs) dari akar workspace:

```sh
cargo run -p rust-unit-10 --bin borrowed_pair -- name=Rust
```

Keluarannya adalah `name: Rust`. Di `main`, `input` memiliki argumen baris perintah. `parse_pair` menerima `&str` sebagai tampilan atas teks tersebut. `split_once('=')` mengembalikan dua slice, yaitu tampilan atas bagian teks di kedua sisi `=` pertama. Untuk `name=Rust`, kunci menggunakan *peminjaman (borrowing)* atas empat byte pertama, sedangkan nilai meminjam empat byte terakhir. Parser memastikan kedua slice tidak kosong, lalu menyimpannya dalam `Pair` tanpa menyalin kedua string tersebut. Jika ada `=` kedua, karakter itu menjadi bagian dari nilai.

## Arti anotasi masa berlaku referensi

Pada `Pair<'a>`, kedua field bertipe `&'a str`. Nama `'a` mengaitkan kedua field dengan *masa berlaku referensi (lifetime)* yang diperlukan agar teksnya tetap valid selama pasangan digunakan. Ini tidak berarti kedua pemilik harus dibuat atau dibuang pada saat yang sama. Dalam contoh ini, kedua slice kebetulan berasal dari pemilik yang sama.

Signature `fn parse_pair(input: &str) -> Option<Pair<'_>>` tidak menuliskan hubungan masa berlaku referensi secara eksplisit. Rust mengisinya melalui **elisi masa berlaku referensi**: jika hanya ada satu referensi masukan, masa berlakunya dapat dipakai untuk keluaran. Jika ditulis lengkap, signature-nya adalah `fn parse_pair<'a>(input: &'a str) -> Option<Pair<'a>>`. Artinya, “Jika pemanggil mendapatkan pasangan, pasangan itu hanya dapat digunakan selama masukan masih dipinjam.” Jika fungsi yang bukan metode menerima dua referensi string independen dan mengembalikan slice dari referensi pertama, gunakan nama masa berlaku yang sama pada masukan pertama dan keluaran. Referensi kedua tidak perlu dipinjam selama itu.

**Kesalahan umum:** Menyimpan pasangan di luar blok yang memiliki teks masukan, lalu mencoba mencetaknya. Memindahkan pasangan hanya memindahkan referensinya, bukan byte yang dirujuk. Anotasi masa berlaku yang lebih panjang tidak dapat mempertahankan byte yang sudah dibuang. Pertahankan pemilik di *cakupan (scope)* yang melingkupi blok itu sampai pasangan terakhir kali digunakan, atau simpan string yang dimiliki oleh hasil jika hasil harus bertahan sendiri.

## Memeriksa parser

```sh
cargo run -p rust-unit-10 --bin borrowed_pair -- 'query=a=b'
cargo run -p rust-unit-10 --bin borrowed_pair -- 'name='
```

Perintah pertama mencetak `query: a=b`. Perintah kedua mencetak `expected key=value` ke stderr dan keluar dengan status gagal: adanya pemisah saja tidak menjamin adanya nilai. Pemisah yang tidak ada, kunci kosong, atau jumlah argumen selain satu menghasilkan diagnostik yang sama.

## Latihan

1. [Kembalikan hanya kunci yang dipinjam](questions/01-borrowed-key.id.md)
2. [Ketika pasangan bertahan lebih lama daripada masukannya](questions/02-outlives-input.id.md)

**Referensi:** [The Rust Programming Language — Memvalidasi referensi dengan masa berlaku](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html).
