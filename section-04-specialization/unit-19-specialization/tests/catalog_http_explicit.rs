use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use tokio::net::TcpListener;

#[path = "../src/catalog_explicit.rs"]
mod catalog_explicit;

#[tokio::test]
async fn catalog_distinguishes_found_missing_and_malformed_ids() {
    // Port 0 membuat OS memilih port bebas tanpa bergantung pada port biner.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let router = catalog_explicit::app();
        axum::serve(listener, router).await.unwrap();
    });
    let client = Client::builder().no_proxy().build().unwrap();

    for (id, expected_status, expected_body) in [
        ("1", StatusCode::OK, json!({"id": 1, "name": "Pencil"})),
        (
            "999",
            StatusCode::NOT_FOUND,
            json!({"error": "item not found"}),
        ),
    ] {
        let url = format!("http://{address}/items/{id}");
        let response = client.get(url).send().await.unwrap();
        let actual_status = response.status();
        assert_eq!(actual_status, expected_status, "GET /items/{id}");
        let actual_body = response.json::<Value>().await.unwrap();
        assert_eq!(actual_body, expected_body, "item {id}");
    }

    let malformed_url = format!("http://{address}/items/oops");
    let malformed_response = client.get(malformed_url).send().await.unwrap();
    // Penolakan oleh extractor bukan respons JSON dari handler.
    assert_eq!(malformed_response.status(), StatusCode::BAD_REQUEST);
    server.abort();
}
