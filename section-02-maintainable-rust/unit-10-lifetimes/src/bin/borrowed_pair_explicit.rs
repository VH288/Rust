use std::{env, process::ExitCode};

struct Pair<'a> {
    key: &'a str,
    value: &'a str,
}

// Kedua slice di dalam Pair meminjam teks dari input, bukan dari salinan.
fn parse_pair<'input>(input: &'input str) -> Option<Pair<'input>> {
    let (key, value) = match input.split_once('=') {
        Some(parts) => parts,
        None => return None,
    };

    if key.is_empty() || value.is_empty() {
        return None;
    }

    Some(Pair { key, value })
}

fn main() -> ExitCode {
    let mut arguments = env::args_os().skip(1);
    let (Some(input_argument), None) = (arguments.next(), arguments.next()) else {
        eprintln!("expected key=value");
        return ExitCode::FAILURE;
    };

    // OsString tetap memiliki teks yang dipinjam sampai selesai dicetak.
    let Some(input_text) = input_argument.to_str() else {
        eprintln!("expected key=value");
        return ExitCode::FAILURE;
    };

    let Some(pair) = parse_pair(input_text) else {
        eprintln!("expected key=value");
        return ExitCode::FAILURE;
    };

    println!("{}: {}", pair.key, pair.value);
    ExitCode::SUCCESS
}
