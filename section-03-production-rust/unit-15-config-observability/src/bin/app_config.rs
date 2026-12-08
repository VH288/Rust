use std::{
    env, fs, io,
    num::NonZeroU16,
    path::{Path, PathBuf},
    process::ExitCode,
};

use serde::{Deserialize, Deserializer};

#[derive(Default)]
struct Args {
    config: Option<PathBuf>,
    port: Option<NonZeroU16>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileConfig {
    version: u32,
    #[serde(default, deserialize_with = "deserialize_port")]
    port: Option<NonZeroU16>,
}

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_writer(io::stderr)
        .with_ansi(false)
        .init();

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let Args { config, port } = parse_args()?;
    // Precedence chooses among valid sources; it does not skip file validation.
    let file_port = match config {
        Some(path) => load_config(&path)?.port,
        None => None,
    };

    let (port, source) = match (port, file_port) {
        (Some(port), _) => (port.get(), "cli"),
        (None, Some(port)) => (port.get(), "file"),
        (None, None) => (8080, "default"),
    };
    tracing::info!(port, source = %source, "selected port");
    println!("port={port}");
    Ok(())
}

fn parse_args() -> Result<Args, String> {
    let mut args = env::args_os().skip(1);
    let mut parsed = Args::default();
    while let Some(flag) = args.next() {
        match flag.to_str() {
            Some("--config") => {
                if parsed.config.is_some() {
                    return Err("--config may only be specified once".into());
                }
                let path = args.next().ok_or("expected a path after --config")?;
                parsed.config = Some(path.into());
            }
            Some("--port") => {
                if parsed.port.is_some() {
                    return Err("--port may only be specified once".into());
                }
                let value = args.next().ok_or("expected a value after --port")?;
                let port = value
                    .to_str()
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| {
                        format!("invalid port {value:?}: expected an integer from 1 to 65535")
                    })?;
                parsed.port = Some(port);
            }
            _ => {
                return Err(format!(
                    "unknown argument {flag:?}; usage: app_config [--config <path>] [--port <value>]"
                ));
            }
        }
    }
    Ok(parsed)
}

fn load_config(path: &Path) -> Result<FileConfig, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read config {}: {error}", path.display()))?;
    // A derived struct also accepts positional arrays; this format requires named fields.
    if !text.trim_start().starts_with('{') {
        return Err(format!("config {}: expected a JSON object", path.display()));
    }
    let config: FileConfig = serde_json::from_str(&text)
        .map_err(|error| format!("invalid config {}: {error}", path.display()))?;
    if config.version != 1 {
        return Err(format!(
            "config {}: unsupported config version {} (expected 1)",
            path.display(),
            config.version
        ));
    }
    Ok(config)
}

fn deserialize_port<'de, D>(deserializer: D) -> Result<Option<NonZeroU16>, D::Error>
where
    D: Deserializer<'de>,
{
    // Only an absent field gets the default None. A present null is not a port.
    NonZeroU16::deserialize(deserializer).map(Some)
}
