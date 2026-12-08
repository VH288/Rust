# Kembalikan hanya kunci yang dipinjam

[English](01-borrowed-key.md)

Mulailah dari [borrowed_pair.rs](../src/bin/borrowed_pair.rs) dan tulis `fn borrowed_key(input: &str) -> Option<&str>` untuk pemanggil yang hanya membutuhkan kunci. Gunakan kembali validasi dari parser dan kembalikan slice dari masukan, bukan `String` baru.

Periksa nilai kembaliannya: `name=Rust` harus menghasilkan `Some("name")`, tetapi `name=` harus menghasilkan `None` meskipun diawali kunci yang sama. Bagian mana dari signature Anda yang mengaitkan kunci yang dikembalikan dengan masukan, padahal keduanya tidak memiliki nama *masa berlaku referensi (lifetime)*?
