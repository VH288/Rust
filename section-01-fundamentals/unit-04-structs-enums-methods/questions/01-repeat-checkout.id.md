# Ulangi peminjaman

[English](01-repeat-checkout.md)

Mulailah dengan [`library_book.rs`](../src/bin/library_book.rs). Setelah meminjamkan buku kepada Ada, coba pinjamkan kepada Grace sebelum buku dikembalikan. Gunakan hasil checkout untuk melaporkan siapa yang masih memegang buku ketika peminjaman kedua ditolak.

Jalankan `cargo run -p rust-unit-04 --bin library_book` dari akar kurikulum. Percobaan kedua harus mencetak `Checkout rejected: already checked out to Ada`, dan `book.borrower()` harus tetap mengembalikan `Some("Ada")` sampai Anda mengembalikan buku.
