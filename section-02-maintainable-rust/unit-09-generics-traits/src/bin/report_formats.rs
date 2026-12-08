use serde_json::json;
use std::{env, ffi::OsStr, process::ExitCode};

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
        format!("{}\n", json!({ "matches": matches }))
    }
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let formatter: Box<dyn ReportFormat> =
        match (args.next().as_deref().and_then(OsStr::to_str), args.next()) {
            (Some("text"), None) => Box::new(TextFormat),
            (Some("json"), None) => Box::new(JsonFormat),
            _ => {
                eprintln!("expected text or json");
                return ExitCode::FAILURE;
            }
        };

    print!("{}", formatter.render(2));
    ExitCode::SUCCESS
}
