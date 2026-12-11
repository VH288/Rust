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
    let mut file_args = env::args_os().skip(1);
    let first_arg = file_args.next();
    let second_arg = file_args.next();
    let extra_arg = file_args.next();
    let (Some(first_arg), Some(second_arg), None) = (first_arg, second_arg, extra_arg) else {
        return Err("usage: parallel_words <first-file> <second-file>".into());
    };
    let first_path = Path::new(&first_arg);
    let second_path = Path::new(&second_arg);

    let parallel = count_in_parallel([first_path, second_path])?;
    let first_count = count_words(first_path)?;
    let second_count = count_words(second_path)?;
    let sequential = first_count + second_count;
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
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let word_count = text.split_whitespace().count();
    Ok(word_count)
}

fn count_in_parallel(paths: [&Path; 2]) -> Result<usize, String> {
    thread::scope(|scope| {
        let (sender, counts) = mpsc::channel();
        let spawn_worker = |path| {
            // Tiap worker memiliki handle pengirim sendiri ke channel yang sama.
            let worker_sender = sender.clone();
            scope.spawn(move || {
                let count_result = count_words(path);
                worker_sender
                    .send(count_result)
                    .expect("the main thread keeps the receiver until both workers finish");
            })
        };
        let workers = paths.map(spawn_worker);
        // Lepas pengirim asal agar iterasi receiver berakhir setelah kedua worker selesai.
        drop(sender);

        // Channel tanpa batas menampung kedua hasil, jadi worker bisa selesai sebelum hasil dibaca.
        for worker in workers {
            worker.join().expect("word-count worker panicked");
        }

        let mut total = 0;
        // Galat yang dikembalikan adalah yang pertama diterima, bukan menurut urutan argumen.
        for count_result in counts {
            match count_result {
                Ok(word_count) => total += word_count,
                Err(error) => return Err(error),
            }
        }
        Ok(total)
    })
}
