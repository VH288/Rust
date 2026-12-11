macro_rules! assert_cases {
    // `+` mewajibkan setidaknya satu pasangan; `$(,)?` mengizinkan koma akhir.
    ($(($input:expr, $expected:expr)),+ $(,)?) => {{
        // Ulangi satu blok untuk setiap pasangan.
        $(
            {
                let input = $input;
                let trimmed_input = input.trim();
                // Pinjam nilai harapan agar asersi tidak mengambil kepemilikannya.
                let expected = &$expected;
                assert_eq!(trimmed_input, *expected, "input: {:?}", input);
            }
        )+
    }};
}

fn main() {
    let rust_case = ("  Rust  ", "Rust");
    let whitespace_only_case = ("   ", "");

    assert_cases!(
        (rust_case.0, rust_case.1),
        (whitespace_only_case.0, whitespace_only_case.1),
    );
    println!("all cases passed");
}
