fn append_greeting(message: &mut String) {
    let suffix = ", Rust!";
    message.push_str(suffix);
}

fn main() {
    let mut message = String::from("Hello");
    // Pinjaman mutabel memberi akses eksklusif untuk mengubah String.
    let borrowed_message: &mut String = &mut message;
    append_greeting(borrowed_message);
    // Setelah pinjaman berakhir, main membaca String yang sama.
    println!("{message}");
}
