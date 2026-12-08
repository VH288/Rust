fn append_greeting(message: &mut String) {
    message.push_str(", Rust!");
}

fn main() {
    let mut message = String::from("Hello");
    append_greeting(&mut message);
    println!("{message}");
}
