use serde_json::json;
use std::{env, ffi::OsString, process::ExitCode};

trait ReportFormat {
    fn render(&self, matches: usize) -> String;
}

struct TextFormat;

impl ReportFormat for TextFormat {
    fn render(&self, matches: usize) -> String {
        format!("matches={matches}\n")
    }
}

struct JsonFormat;

impl ReportFormat for JsonFormat {
    fn render(&self, matches: usize) -> String {
        let report = json!({ "matches": matches });
        format!("{report}\n")
    }
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let format_argument: Option<OsString> = args.next();
    let has_extra_argument = args.next().is_some();

    // Nama format meminjam isi argumen OS tanpa membuat string baru.
    let format_name: Option<&str> = match &format_argument {
        Some(argument) => argument.to_str(),
        None => None,
    };

    // Trait object memungkinkan implementasi render dipilih saat program berjalan.
    let formatter: Box<dyn ReportFormat> = match (format_name, has_extra_argument) {
        (Some("text"), false) => Box::new(TextFormat),
        (Some("json"), false) => Box::new(JsonFormat),
        _ => {
            eprintln!("expected text or json");
            return ExitCode::FAILURE;
        }
    };

    let rendered_report = formatter.render(2);
    print!("{rendered_report}");
    ExitCode::SUCCESS
}
