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
    let usage = "usage: file_search <needle> <file>";
    let mut arguments = env::args_os().skip(1);
    let needle_argument = match arguments.next() {
        Some(argument) => argument,
        None => return Err(usage.into()),
    };
    let file_argument = match arguments.next() {
        Some(argument) => argument,
        None => return Err(usage.into()),
    };
    if arguments.next().is_some() {
        return Err(usage.into());
    }

    // Needle harus berupa teks UTF-8, tetapi jalur berkas mengikuti format OS.
    let needle = match needle_argument.to_str() {
        Some(text) => text,
        None => return Err("needle must be valid UTF-8".into()),
    };
    if needle.is_empty() {
        return Err("empty needle".into());
    }
    let path = Path::new(&file_argument);

    let text = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    for line in text.lines() {
        if line.contains(needle) {
            println!("{line}");
        }
    }
    Ok(())
}
