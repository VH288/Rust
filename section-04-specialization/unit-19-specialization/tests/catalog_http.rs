use reqwest::{Client, StatusCode};
use serde_json::{Value, json};
use tokio::net::TcpListener;

#[tokio::test]
async fn catalog_distinguishes_found_missing_and_malformed_ids() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        axum::serve(listener, rust_unit_19::app()).await.unwrap();
    });
    let client = Client::builder().no_proxy().build().unwrap();

    for (id, status, body) in [
        ("1", StatusCode::OK, json!({"id": 1, "name": "Pencil"})),
        (
            "999",
            StatusCode::NOT_FOUND,
            json!({"error": "item not found"}),
        ),
    ] {
        let response = client
            .get(format!("http://{address}/items/{id}"))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), status, "GET /items/{id}");
        assert_eq!(response.json::<Value>().await.unwrap(), body, "item {id}");
    }

    let malformed = client
        .get(format!("http://{address}/items/oops"))
        .send()
        .await
        .unwrap();
    assert_eq!(malformed.status(), StatusCode::BAD_REQUEST);
    server.abort();
}
