use std::{env, fs, path::Path, process::ExitCode, sync::mpsc, thread};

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
    let (Some(first), Some(second), None) = (args.next(), args.next(), args.next()) else {
        return Err("usage: parallel_words <first-file> <second-file>".into());
    };
    let (first, second) = (Path::new(&first), Path::new(&second));

    let parallel = count_in_parallel([first, second])?;
    let sequential = count_words(first)? + count_words(second)?;
    if sequential != parallel {
        return Err(format!(
            "word counts differ: sequential {sequential}, parallel {parallel}"
        ));
    }

    println!("sequential: {sequential}");
    println!("parallel: {parallel}");
    Ok(())
}

fn count_words(path: &Path) -> Result<usize, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(text.split_whitespace().count())
}

fn count_in_parallel(paths: [&Path; 2]) -> Result<usize, String> {
    thread::scope(|scope| {
        let (sender, counts) = mpsc::channel();
        let workers = paths.map(|path| {
            let sender = sender.clone();
            scope.spawn(move || {
                sender
                    .send(count_words(path))
                    .expect("the main thread keeps the receiver until both workers finish");
            })
        });
        drop(sender);

        // Each send can finish before the receiver starts draining the channel.
        for worker in workers {
            worker.join().expect("word-count worker panicked");
        }

        let mut total = 0;
        for count in counts {
            total += count?;
        }
        Ok(total)
    })
}
