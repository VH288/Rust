use std::error::Error;
use std::future::pending;
use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Duration;

use axum::{Router, extract::Path, routing::get};
use reqwest::Client;
use tokio::net::TcpListener;
use tokio::task::{JoinError, JoinSet};

const MAX_PENDING: usize = 2;
const PATHS: [&str; 3] = ["fast/1", "stall", "fast/3"];

async fn fetch(client: &Client, address: SocketAddr, path: &str) -> reqwest::Result<String> {
    client
        .get(format!("http://{address}/{path}"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await
}

async fn fetch_all(client: Client, address: SocketAddr) -> Result<ExitCode, JoinError> {
    let mut inputs = PATHS.into_iter().enumerate();
    let mut tasks = JoinSet::new();
    let mut outcomes = PATHS.map(|_| None);
    let mut peak_pending = 0;

    loop {
        // Fill the free slots; joining one task below frees exactly one slot.
        for (index, path) in inputs.by_ref().take(MAX_PENDING - tasks.len()) {
            let client = client.clone();
            tasks.spawn(async move { (index, fetch(&client, address, path).await) });
            peak_pending = peak_pending.max(tasks.len());
        }

        let Some(finished) = tasks.join_next().await else {
            break;
        };
        let (index, outcome) = finished?;
        outcomes[index] = Some(outcome);
    }

    let mut status = ExitCode::SUCCESS;
    for (path, outcome) in PATHS.into_iter().zip(outcomes) {
        match outcome.expect("joined one request for every path") {
            Ok(body) => println!("{path}: {body}"),
            Err(error) if error.is_timeout() => println!("{path}: timeout"),
            Err(error) => {
                eprintln!("{path}: {error}");
                status = ExitCode::FAILURE;
            }
        }
    }
    println!("peak pending: {peak_pending}");
    Ok(status)
}

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn Error>> {
    let client = Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(1))
        .build()?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let app = Router::new()
        .route(
            "/fast/{id}",
            get(|Path(id): Path<String>| async move { id }),
        )
        .route("/stall", get(pending::<()>));
    let server = tokio::spawn(async move { axum::serve(listener, app).await });

    let batch = fetch_all(client, address).await;
    server.abort();
    match server.await {
        Ok(served) => served?,
        Err(error) if error.is_cancelled() => {}
        Err(error) => return Err(error.into()),
    }
    Ok(batch?)
}
