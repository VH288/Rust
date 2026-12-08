# Ketika pasangan bertahan lebih lama daripada masukannya

[English](02-outlives-input.md)

Dalam salinan [borrowed_pair.rs](../src/bin/borrowed_pair.rs), deklarasikan variabel untuk hasil parsing di luar sebuah blok dalam. Di dalam blok tersebut, buat `String` berisi `name=Rust`, uraikan string itu menjadi pasangan, lalu tetapkan pasangan ke variabel di luar blok. Setelah blok berakhir, cetak kunci dan nilainya. Gunakan `String`, bukan literal string, agar blok tersebut benar-benar memiliki byte teksnya.

Sebelum kompilasi, prediksi nilai mana yang dibuang saat mencapai kurung kurawal penutup dan penggunaan setelahnya yang masih membutuhkan nilai itu. Bandingkan prediksi Anda dengan hasil `cargo check -p rust-unit-10 --bin borrowed_pair` di salinan workspace Anda. Lalu peragakan dua perbaikan secara terpisah: pertahankan sumbernya tanpa menyalin teks; kemudian, untuk versi lain, biarkan sumbernya dibuang, tetapi buat hasil memiliki string-nya sendiri. Kedua versi harus mencetak `name: Rust` setelah blok dalam berakhir. Jelaskan mengapa hanya satu perbaikan yang memerlukan penyimpanan teks tersendiri.
