use rust_unit_08_explicit::{EmptyPattern, count_matches};

fn main() -> Result<(), EmptyPattern> {
    let text = "Rust is fun\nCargo builds crates\nLearn Rust";
    let needle = "Rust";
    // Jika hasilnya Err, `?` meneruskan galat dari main tanpa mencetak hitungan.
    let matching_line_count = count_matches(text, needle)?;
    println!("{matching_line_count}");
    Ok(())
}
