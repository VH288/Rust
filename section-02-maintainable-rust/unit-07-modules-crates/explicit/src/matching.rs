pub fn matching_lines<'a>(text: &'a str, needle: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    let lines = text.lines();

    // filter meminjam setiap item (&str), jadi parameter closure bertipe &&str.
    // move menangkap referensi needle, bukan menyalin teksnya.
    let line_matches = move |line: &&str| line.contains(needle);

    // Baris diperiksa saat diminta dan dikembalikan tanpa disalin.
    lines.filter(line_matches)
}
