use axum::{Json, Router, extract::Path, http::StatusCode, routing::get};
use serde_json::{Value, json};

pub fn app() -> Router {
    let item_path = "/items/{id}";
    let item_route = get(item);
    let router = Router::new().route(item_path, item_route);
    router
}

async fn item(path: Path<u64>) -> (StatusCode, Json<Value>) {
    // Axum menolak ID yang tidak bisa diurai sebagai u64 sebelum memanggil handler.
    let Path(id) = path;
    let (status, body) = if id == 1 {
        let item_body = json!({"id": id, "name": "Pencil"});
        (StatusCode::OK, Json(item_body))
    } else {
        let error_body = json!({"error": "item not found"});
        (StatusCode::NOT_FOUND, Json(error_body))
    };
    (status, body)
}
