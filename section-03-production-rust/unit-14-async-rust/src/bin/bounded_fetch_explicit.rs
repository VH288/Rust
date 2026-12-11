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
    let url = format!("http://{address}/{path}");
    let response = client.get(url).send().await?;
    let checked_response = response.error_for_status()?;
    checked_response.text().await
}

async fn fetch_all(client: Client, address: SocketAddr) -> Result<ExitCode, JoinError> {
    let mut inputs = PATHS.into_iter().enumerate();
    let mut tasks = JoinSet::new();
    let mut outcomes = PATHS.map(|_| None);
    let mut peak_pending = 0;

    loop {
        let free_slots = MAX_PENDING - tasks.len();
        for (index, path) in inputs.by_ref().take(free_slots) {
            // Setiap task memiliki handle sendiri, tetapi pool koneksinya tetap sama.
            let task_client = client.clone();
            tasks.spawn(async move {
                let outcome = fetch(&task_client, address, path).await;
                (index, outcome)
            });
            peak_pending = peak_pending.max(tasks.len());
        }

        let join_result = tasks.join_next().await;
        let Some(finished_task) = join_result else {
            break;
        };
        let (index, outcome) = finished_task?;
        // Task bisa selesai tidak berurutan; indeks menjaga urutan keluaran.
        outcomes[index] = Some(outcome);
    }

    let mut status = ExitCode::SUCCESS;
    for (path, outcome) in PATHS.into_iter().zip(outcomes) {
        match outcome.expect("joined one request for every path") {
            Ok(body) => println!("{path}: {body}"),
            Err(error) => {
                if error.is_timeout() {
                    println!("{path}: timeout");
                } else {
                    eprintln!("{path}: {error}");
                    status = ExitCode::FAILURE;
                }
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

    // Tunggu server berhenti sebelum meneruskan hasil batch, termasuk jika batch gagal.
    let batch_result = fetch_all(client, address).await;
    server.abort();
    let server_result = server.await;
    match server_result {
        Ok(serve_result) => serve_result?,
        Err(error) if error.is_cancelled() => {}
        Err(error) => return Err(error.into()),
    }
    Ok(batch_result?)
}
