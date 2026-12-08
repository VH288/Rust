use std::io::{self, BufRead};

fn main() {
    let target: i32 = 42;

    for line in io::stdin().lock().lines() {
        let Ok(line) = line else {
            break;
        };

        match line.trim().parse::<i32>() {
            Ok(guess) if guess < target => println!("too low"),
            Ok(guess) if guess > target => println!("too high"),
            Ok(_) => println!("correct"),
            Err(_) => println!("invalid guess"),
        }
    }
}
