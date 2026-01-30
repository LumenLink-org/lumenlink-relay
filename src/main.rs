//! LumenLink Relay Server
//!
//! High-performance relay using eBPF/XDP for 40Gbps+ throughput.

use anyhow::{Context, Result};
use lumenlink_relay::{build_app, metrics::RelayMetrics, xdp_forwarder::XdpRelay, AppState};
use std::sync::Arc;
use tokio::signal;
use tower_http::trace::TraceLayer;
use tracing::{error, info, warn};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    info!("Starting LumenLink Relay Server v{}", env!("CARGO_PKG_VERSION"));

    // Get interface from environment or use default
    let interface = std::env::var("RELAY_INTERFACE")
        .unwrap_or_else(|_| "eth0".to_string());

    // Initialize metrics
    let metrics = Arc::new(RelayMetrics::new().context("Failed to create metrics")?);

    // Initialize XDP relay
    // Note: This requires root privileges and a pre-compiled eBPF program
    let relay = match XdpRelay::new(&interface) {
        Ok(relay) => {
            info!("XDP relay initialized on interface: {}", interface);
            Some(relay)
        }
        Err(e) => {
            warn!("Failed to initialize XDP relay: {}", e);
            warn!("Note: XDP requires:");
            warn!("  1. Root privileges");
            warn!("  2. Pre-compiled eBPF program (see README.md)");
            warn!("  3. Linux kernel 5.8+ with XDP support");
            warn!("Running in fallback mode (metrics only).");
            None
        }
    };

    let relay = Arc::new(tokio::sync::RwLock::new(relay));

    // Create application state
    let state = AppState {
        metrics,
        relay,
    };

    // Start metrics and health check server
    let app = build_app(state.clone()).layer(TraceLayer::new_for_http());

    let port = std::env::var("RELAY_HTTP_PORT").unwrap_or_else(|_| "9090".to_string());
    let addr = format!("0.0.0.0:{}", port);
    info!("Starting metrics server on {}", addr);

    let bind_addr = addr.clone();
    let server_handle = tokio::spawn(async move {
        let listener = tokio::net::TcpListener::bind(&bind_addr)
            .await
            .context("Failed to bind metrics server")?;
        axum::serve(listener, app)
            .await
            .context("Failed to start metrics server")?;
        Ok::<(), anyhow::Error>(())
    });

    info!("Relay server started successfully");
    info!("Health check: http://localhost:{}/health", port);
    info!("Metrics: http://localhost:{}/metrics", port);

    // Wait for shutdown signal
    match signal::ctrl_c().await {
        Ok(()) => {
            info!("Received shutdown signal");
        }
        Err(err) => {
            error!("Unable to listen for shutdown signal: {}", err);
        }
    }

    // Cleanup
    if let Some(mut relay) = state.relay.write().await.take() {
        relay.detach().unwrap_or_else(|e| {
            warn!("Error detaching XDP program: {}", e);
        });
    }

    server_handle.abort();
    info!("Shutting down...");

    Ok(())
}
