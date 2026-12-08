# Batasi jumlah tebakan

[English](02-bounded-guesses.md)

Berkas awal: [`guessing_game.rs`](../src/bin/guessing_game.rs). Ubah program agar menerima paling banyak tiga tebakan bilangan bulat yang valid untuk target tetap 42. Baris yang tidak valid mencetak `invalid guess` dan tidak dihitung sebagai percobaan. Berhenti setelah tebakan benar atau setelah tiga tebakan valid; abaikan semua masukan setelahnya.

Periksa dengan masukan `oops`, `20`, `80`, `42`, `10`: keluaran yang diharapkan adalah `invalid guess`, `too low`, dan `too high`, tanpa keluaran untuk `42` atau `10`, karena ketiga percobaan yang valid sudah terpakai. Periksa juga bahwa `oops` diikuti `42` menghasilkan `invalid guess` lalu `correct`.
