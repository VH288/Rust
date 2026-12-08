use axum::{Json, Router, extract::Path, http::StatusCode, routing::get};
use serde_json::{Value, json};

pub fn app() -> Router {
    Router::new().route("/items/{id}", get(item))
}

async fn item(Path(id): Path<u64>) -> (StatusCode, Json<Value>) {
    match id {
        1 => (StatusCode::OK, Json(json!({"id": id, "name": "Pencil"}))),
        _ => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": "item not found"})),
        ),
    }
}
