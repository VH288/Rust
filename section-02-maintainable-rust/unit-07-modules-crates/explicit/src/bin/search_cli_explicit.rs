use rust_unit_07_explicit::matching_lines;
use std::{env, fs, path::Path, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let usage = "usage: search_cli <needle> <file>";
    let mut args = env::args_os().skip(1);
    let needle_arg = match args.next() {
        Some(value) => value,
        None => return Err(usage.into()),
    };
    let file_arg = match args.next() {
        Some(value) => value,
        None => return Err(usage.into()),
    };
    if args.next().is_some() {
        return Err(usage.into());
    }

    // Hanya kata pencarian yang harus berupa UTF-8; path tetap dalam format OS.
    let needle = match needle_arg.to_str() {
        Some(value) => value,
        None => return Err("needle must be valid UTF-8".into()),
    };
    if needle.is_empty() {
        return Err("empty needle".into());
    }

    let path = Path::new(&file_arg);
    let text = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };

    let matches = matching_lines(&text, needle);
    for line in matches {
        println!("{line}");
    }
    Ok(())
}
