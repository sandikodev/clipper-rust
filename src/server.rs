//! HTTP server for auto-clipper.
//!
//! Exposes the CLI functionality as a REST API so it can be consumed
//! by web services (e.g. pocat-api, ytmod-api) without spawning a subprocess.
//!
//! Usage:
//!   PORT=8080 GEMINI_API_KEY=... clipper-server
//!
//! Endpoints:
//!   GET  /health
//!   POST /analyze   { "url": "https://youtube.com/...", "gemini_api_key": "..." }
//!   POST /clip      { "config": { "input_video": "...", "clips": [...] } }

use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

use auto_clipper::{
    analyze_with_gemini, download_video, get_video_duration, get_video_info, process_clips,
    ClipConfig,
};

// ── Request / Response types ──────────────────────────────────────────────────

#[derive(Deserialize)]
struct AnalyzeRequest {
    url: String,
    /// BYOK — caller supplies their own Gemini API key
    gemini_api_key: String,
}

#[derive(Serialize)]
struct ClipResult {
    output: String,
    success: bool,
}

#[derive(Deserialize)]
struct ClipRequest {
    config: ClipConfig,
}

// ── Handlers ──────────────────────────────────────────────────────────────────

async fn health() -> impl IntoResponse {
    (StatusCode::OK, Json(serde_json::json!({ "status": "ok" })))
}

async fn analyze(Json(req): Json<AnalyzeRequest>) -> impl IntoResponse {
    let info = match get_video_info(&req.url).await {
        Ok(v) => v,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        }
    };

    let video_file = match download_video(&req.url).await {
        Ok(v) => v,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        }
    };

    let duration = match get_video_duration(&video_file).await {
        Ok(v) => v,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        }
    };

    match analyze_with_gemini(&info, duration, &req.gemini_api_key).await {
        Ok(config) => (
            StatusCode::OK,
            Json(serde_json::json!({ "config": config })),
        ),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": e.to_string() })),
        ),
    }
}

async fn clip(Json(req): Json<ClipRequest>) -> impl IntoResponse {
    let results = process_clips(&req.config).await;
    let results: Vec<ClipResult> = results
        .into_iter()
        .map(|(output, success)| ClipResult { output, success })
        .collect();
    (
        StatusCode::OK,
        Json(serde_json::json!({ "results": results })),
    )
}

// ── Main ──────────────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse()
        .expect("PORT must be a number");

    let app = Router::new()
        .route("/health", get(health))
        .route("/analyze", post(analyze))
        .route("/clip", post(clip))
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("🚀 clipper-server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
