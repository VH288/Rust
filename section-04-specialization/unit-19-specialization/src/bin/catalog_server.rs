use std::io;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> io::Result<()> {
    let address = "127.0.0.1:3000";
    let listener = TcpListener::bind(address)
        .await
        .map_err(|err| io::Error::new(err.kind(), format!("cannot bind {address}: {err}")))?;
    axum::serve(listener, rust_unit_19::app()).await
}
