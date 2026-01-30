//! Integration tests for LumenLink relay
//!
//! These tests validate the relay server without requiring root or XDP attachment.
//! Run with: cargo test --test integration_test

use axum::body::Body;
use axum::http::{Request, StatusCode};
use lumenlink_relay::{build_app, metrics::RelayMetrics, AppState};
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::test]
async fn test_health_endpoint() {
    let state = AppState {
        metrics: Arc::new(RelayMetrics::new().unwrap()),
        relay: Arc::new(tokio::sync::RwLock::new(None)),
    };
    let app = build_app(state);

    let response = app
        .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_metrics_endpoint() {
    let state = AppState {
        metrics: Arc::new(RelayMetrics::new().unwrap()),
        relay: Arc::new(tokio::sync::RwLock::new(None)),
    };
    let app = build_app(state);

    let response = app
        .oneshot(Request::builder().uri("/metrics").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_ready_endpoint_without_xdp() {
    let state = AppState {
        metrics: Arc::new(RelayMetrics::new().unwrap()),
        relay: Arc::new(tokio::sync::RwLock::new(None)),
    };
    let app = build_app(state);

    let response = app
        .oneshot(Request::builder().uri("/ready").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}
