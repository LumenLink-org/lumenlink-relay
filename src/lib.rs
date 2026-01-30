//! LumenLink Relay Library
//!
//! Exposes app and types for testing.

pub mod metrics;
pub mod xdp_forwarder;

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Router,
};
use metrics::{MetricsServer, RelayMetrics};
use std::sync::Arc;
use xdp_forwarder::XdpRelay;

/// Application state
#[derive(Clone)]
pub struct AppState {
    pub metrics: Arc<RelayMetrics>,
    pub relay: Arc<tokio::sync::RwLock<Option<XdpRelay>>>,
}

/// Build the relay HTTP app (for testing)
pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/metrics", get(prometheus_metrics))
        .route("/ready", get(ready_check))
        .with_state(state)
}

async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

async fn prometheus_metrics(State(state): State<AppState>) -> impl IntoResponse {
    let metrics_server = MetricsServer::new(state.metrics.clone());
    (
        StatusCode::OK,
        [("Content-Type", "text/plain; version=0.0.4")],
        metrics_server.gather(),
    )
}

async fn ready_check(State(state): State<AppState>) -> impl IntoResponse {
    let relay = state.relay.read().await;
    if relay.is_some() {
        (StatusCode::OK, "Ready")
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "Not Ready: XDP relay not initialized")
    }
}
