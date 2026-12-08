# Rancang skema dengan dua pekerja

[English](02-bounded-workers.md)

Mulailah dari penghitungan kata per berkas di [parallel_words](../src/bin/parallel_words.rs). Buat sketsa rancangan yang menerima daftar jalur dengan panjang berapa pun dan menghitung kata dengan paling banyak dua *utas (thread)* pekerja. Anda tidak perlu menulis kode.

Telusuri apa yang terjadi untuk daftar berisi 0, 1, dan 10 jalur, dengan asumsi semua berkas dapat dibaca. Untuk setiap daftar, tunjukkan berapa pekerja yang mulai berjalan, bagaimana pekerja yang menganggur memperoleh pekerjaan baru, dan bagaimana program tahu kapan total dapat dikembalikan. Penelusuran Anda harus memperhitungkan tiap masukan tepat satu kali, mengembalikan nol untuk daftar kosong tanpa memblokir, dan tidak pernah melebihi dua pekerja aktif.
