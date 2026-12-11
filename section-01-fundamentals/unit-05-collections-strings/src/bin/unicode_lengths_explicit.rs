fn main() {
    let text = "café";

    // Di "café", 'é' memakai dua byte UTF-8 tetapi hanya satu scalar value.
    let byte_count: usize = text.len();
    let scalar_values = text.chars();
    let scalar_value_count: usize = scalar_values.count();

    println!("bytes: {byte_count}");
    println!("scalar values: {scalar_value_count}");
}
