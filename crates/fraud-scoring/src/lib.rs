//! Real-time card fraud scoring.
//!
//! Sprint 1.1 ships only the HTTP shell: a health endpoint, config from the environment,
//! request timeouts and structured logs. The stream runtime and rules arrive in later
//! sprints (see the Delivery Plan).

pub mod config;
pub mod probe;
pub mod telemetry;

use std::time::Duration;

use axum::{Json, Router, http::StatusCode, routing::get};
use serde::Serialize;
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};

pub use config::Config;

/// Every HTTP request is cut off after this long. The REST p99 target is 250 ms, so 5 s
/// only ever fires on a stuck handler.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

/// Body of `GET /health`.
#[derive(Debug, Serialize)]
pub struct Health {
    status: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health { status: "UP" })
}

/// The HTTP application. Kept separate from `main` so tests can drive it without a socket.
pub fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .layer(TraceLayer::new_for_http())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn get(path: &str) -> (StatusCode, Vec<u8>) {
        let response = app()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, body.to_vec())
    }

    #[tokio::test]
    async fn health_reports_up() {
        let (status, body) = get("/health").await;
        assert_eq!(status, StatusCode::OK);
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json, serde_json::json!({ "status": "UP" }));
    }

    #[tokio::test]
    async fn unknown_path_is_404() {
        let (status, _) = get("/nope").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}
