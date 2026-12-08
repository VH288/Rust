# Tambahkan pengurangan ke pohon ekspresi

[English](01-add-subtraction.md)

Mulailah dari [boxed_expression.rs](../src/bin/boxed_expression.rs). Tambahkan varian pengurangan dengan dua operand yang masing-masing dibungkus dalam `Box`. Perluas `evaluate` agar dapat mengurangkan nilai anak kanan dari nilai anak kiri. Ubah ekspresi di `main` menjadi `(2 + 3) - (4 * 2)`.

**Pemeriksaan:** Dari akar workspace, jalankan `cargo run -p rust-unit-12 --bin boxed_expression`. Program harus mencetak `-3`.
