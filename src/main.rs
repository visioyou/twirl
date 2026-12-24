use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower_http::services::ServeDir;

#[derive(Deserialize)]
struct SpinRequest {
    names: Vec<String>,
}

#[derive(Serialize)]
struct SpinResponse {
    winner: String,
    index: usize,
    total: usize,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    app: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        app: "twirl",
    })
}

/// Pick a winner on the server so every spin is fair and hard to rig
/// from the browser console.
async fn spin(Json(payload): Json<SpinRequest>) -> impl IntoResponse {
    let names: Vec<String> = payload
        .names
        .into_iter()
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect();

    if names.len() < 2 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "Add at least two names to spin."
            })),
        )
            .into_response();
    }

    if names.len() > 500 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "That is a lot of names. Keep it under 500."
            })),
        )
            .into_response();
    }

    let index = rand::rng().random_range(0..names.len());
    let winner = names[index].clone();

    Json(SpinResponse {
        winner,
        index,
        total: names.len(),
    })
    .into_response()
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/spin", post(spin))
        .fallback_service(ServeDir::new("static").append_index_html_on_directories(true));

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("could not bind to port");

    println!("Twirl is spinning at http://localhost:{port}");
    axum::serve(listener, app)
        .await
        .expect("server stopped");
}
