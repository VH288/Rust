# Pilih pemilik untuk setiap skenario

[English](02-pick-an-owner.md)

Pilih pointer pintar dari pustaka standar untuk setiap tautan berikut dan jelaskan alasan pilihan Anda:

1. Tautan dari sebuah simpul ke anaknya dalam pohon yang setiap anaknya memiliki tepat satu pemilik.
2. Pegangan ke pengaturan imutabel yang dibagikan oleh beberapa *utas (thread)*. Setiap utas harus dapat menjaga pengaturan itu tetap hidup secara independen.
3. Referensi balik dalam graf yang berjalan pada satu utas dan simpulnya dikelola oleh `Rc`. Referensi balik ini tidak boleh menjaga targetnya tetap hidup.

**Pemeriksaan:** Untuk setiap pilihan, sebutkan siapa yang menjaga nilai tetap hidup dan apa yang terjadi ketika pemilik terakhir dibuang. Untuk referensi balik, prediksi juga hasil upaya mengakses target setelah target dibuang.
