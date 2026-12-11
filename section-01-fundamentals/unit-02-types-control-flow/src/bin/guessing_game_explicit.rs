use std::io::{self, BufRead};

fn main() {
    let target: i32 = 42;
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut line_buffer = String::new();

    loop {
        // read_line menambahkan teks ke buffer, jadi kosongkan isinya tanpa melepas kapasitasnya.
        line_buffer.clear();
        let read_result = input.read_line(&mut line_buffer);
        match read_result {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }

        let trimmed_line = line_buffer.trim();
        let parsed_guess: Result<i32, _> = trimmed_line.parse();
        let guess = match parsed_guess {
            Ok(guess) => guess,
            Err(_) => {
                println!("invalid guess");
                continue;
            }
        };

        if guess < target {
            println!("too low");
        } else if guess > target {
            println!("too high");
        } else {
            println!("correct");
        }
    }
}
