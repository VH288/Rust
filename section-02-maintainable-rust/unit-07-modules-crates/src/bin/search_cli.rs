use rust_unit_07::matching_lines;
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
    let mut args = env::args_os().skip(1);
    let (Some(needle), Some(file), None) = (args.next(), args.next(), args.next()) else {
        return Err("usage: search_cli <needle> <file>".into());
    };
    let needle = needle.to_str().ok_or("needle must be valid UTF-8")?;
    if needle.is_empty() {
        return Err("empty needle".into());
    }

    let path = Path::new(&file);
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    for line in matching_lines(&text, needle) {
        println!("{line}");
    }
    Ok(())
}
