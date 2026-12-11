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
    let parsed_args = parse_args()?;

    // Port CLI boleh mengalahkan port file, tetapi tidak membatalkan validasi file.
    let file_port = match parsed_args.config {
        Some(config_path) => {
            let file_config = load_config(&config_path)?;
            file_config.port
        }
        None => None,
    };

    let (port, source) = match (parsed_args.port, file_port) {
        (Some(cli_port), _) => (cli_port.get(), "cli"),
        (None, Some(file_port)) => (file_port.get(), "file"),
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
                let Some(path_value) = args.next() else {
                    return Err("expected a path after --config".into());
                };
                // Jalur file tidak harus berupa teks UTF-8.
                let config_path = PathBuf::from(path_value);
                parsed.config = Some(config_path);
            }
            Some("--port") => {
                if parsed.port.is_some() {
                    return Err("--port may only be specified once".into());
                }
                let Some(port_value) = args.next() else {
                    return Err("expected a value after --port".into());
                };
                let port_text = port_value.to_str();
                let parsed_port = match port_text {
                    Some(text) => text.parse::<NonZeroU16>().ok(),
                    None => None,
                };
                let Some(port) = parsed_port else {
                    return Err(format!(
                        "invalid port {port_value:?}: expected an integer from 1 to 65535"
                    ));
                };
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
    let read_result = fs::read_to_string(path);
    let config_text = match read_result {
        Ok(text) => text,
        Err(error) => return Err(format!("cannot read config {}: {error}", path.display())),
    };

    // Serde juga menerima array posisi untuk struct; format ini mewajibkan nama field.
    let starts_with_object = config_text.trim_start().starts_with('{');
    if !starts_with_object {
        return Err(format!("config {}: expected a JSON object", path.display()));
    }

    let deserialize_result = serde_json::from_str::<FileConfig>(&config_text);
    let config = match deserialize_result {
        Ok(config) => config,
        Err(error) => return Err(format!("invalid config {}: {error}", path.display())),
    };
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
    // Default memberi None hanya jika field absen; nilai null bukan port yang valid.
    let port = NonZeroU16::deserialize(deserializer)?;
    Ok(Some(port))
}
