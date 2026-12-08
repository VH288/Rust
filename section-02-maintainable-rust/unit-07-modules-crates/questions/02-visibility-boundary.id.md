# Batas visibilitas

[English](02-visibility-boundary.md)

Di [modul matching](../src/matching.rs) asli, pindahkan pemeriksaan bagian string yang membedakan huruf besar dan kecil dari closure penyaring ke fungsi bantu privat dalam modul yang sama. Jangan ubah [ekspor ulang pustaka](../src/lib.rs) maupun [impor di biner](../src/bin/search_cli.rs).

Cari `Rust` di [berkas contoh](../fixtures/search.txt) dan pastikan program masih hanya mencetak `Rust is fun`. Prediksi apakah pemanggil di luar crate pustaka dapat mengimpor fungsi bantu secara langsung atau melalui `matching`, lalu jelaskan mengapa pemanggil masih dapat mengimpor `matching_lines` dari akar crate.
