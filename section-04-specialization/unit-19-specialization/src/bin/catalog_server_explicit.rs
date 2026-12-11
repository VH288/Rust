use std::io;
use tokio::net::TcpListener;

#[path = "../catalog_explicit.rs"]
mod catalog_explicit;

#[tokio::main]
async fn main() -> io::Result<()> {
    let address = "127.0.0.1:3000";
    let bind_result = TcpListener::bind(address).await;
    let listener = match bind_result {
        Ok(listener) => listener,
        Err(err) => {
            // Tambahkan alamat ke diagnostik tanpa mengubah jenis galat I/O.
            let kind = err.kind();
            let message = format!("cannot bind {address}: {err}");
            return Err(io::Error::new(kind, message));
        }
    };

    let router = catalog_explicit::app();
    axum::serve(listener, router).await
}
