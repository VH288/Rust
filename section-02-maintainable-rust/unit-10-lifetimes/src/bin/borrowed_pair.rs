use std::{env, process::ExitCode};

struct Pair<'a> {
    key: &'a str,
    value: &'a str,
}

fn parse_pair(input: &str) -> Option<Pair<'_>> {
    let (key, value) = input.split_once('=')?;
    if key.is_empty() || value.is_empty() {
        return None;
    }
    Some(Pair { key, value })
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let input = args.next();
    if let (Some(text), None) = (input.as_deref().and_then(|s| s.to_str()), args.next()) {
        if let Some(pair) = parse_pair(text) {
            println!("{}: {}", pair.key, pair.value);
            return ExitCode::SUCCESS;
        }
    }
    eprintln!("expected key=value");
    ExitCode::FAILURE
}
