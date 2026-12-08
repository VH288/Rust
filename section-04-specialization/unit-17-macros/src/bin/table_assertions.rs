macro_rules! assert_cases {
    ($(($input:expr, $expected:expr)),+ $(,)?) => {{
        $(
            {
                let input = $input;
                assert_eq!(input.trim(), $expected, "input: {:?}", input);
            }
        )+
    }};
}

fn main() {
    assert_cases!(("  Rust  ", "Rust"), ("   ", ""));
    println!("all cases passed");
}
