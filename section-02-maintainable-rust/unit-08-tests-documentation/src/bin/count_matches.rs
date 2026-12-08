use rust_unit_08::{EmptyPattern, count_matches};

fn main() -> Result<(), EmptyPattern> {
    let text = "Rust is fun\nCargo builds crates\nLearn Rust";
    println!("{}", count_matches(text, "Rust")?);
    Ok(())
}
