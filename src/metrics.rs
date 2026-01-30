//! Metrics Collection
//!
//! Prometheus metrics for relay server monitoring.

use prometheus::{
    register_counter, register_gauge, register_histogram, Counter, Gauge, Histogram,
    HistogramOpts, Opts,
};
use std::sync::Arc;
use tracing::error;

/// Relay server metrics
pub struct RelayMetrics {
    /// Total packets forwarded
    pub packets_forwarded: Counter,
    /// Total packets dropped
    pub packets_dropped: Counter,
    /// Total packets passed (not handled)
    pub packets_passed: Counter,
    /// Total bytes forwarded
    pub bytes_forwarded: Counter,
    /// Total bytes dropped
    pub bytes_dropped: Counter,
    /// Invalid tokens encountered
    pub invalid_tokens: Counter,
    /// Rate-limited packets
    pub rate_limited: Counter,
    /// Active user connections
    pub active_users: Gauge,
    /// Packet processing latency (nanoseconds)
    pub processing_latency: Histogram,
    /// Current throughput (bytes/second)
    pub throughput: Gauge,
}

impl RelayMetrics {
    /// Create and register metrics
    pub fn new() -> Result<Self, prometheus::Error> {
        Ok(Self {
            packets_forwarded: register_counter!(Opts::new(
                "lumenlink_packets_forwarded_total",
                "Total number of packets forwarded"
            ))?,
            packets_dropped: register_counter!(Opts::new(
                "lumenlink_packets_dropped_total",
                "Total number of packets dropped"
            ))?,
            packets_passed: register_counter!(Opts::new(
                "lumenlink_packets_passed_total",
                "Total number of packets passed (not handled)"
            ))?,
            bytes_forwarded: register_counter!(Opts::new(
                "lumenlink_bytes_forwarded_total",
                "Total number of bytes forwarded"
            ))?,
            bytes_dropped: register_counter!(Opts::new(
                "lumenlink_bytes_dropped_total",
                "Total number of bytes dropped"
            ))?,
            invalid_tokens: register_counter!(Opts::new(
                "lumenlink_invalid_tokens_total",
                "Total number of invalid tokens encountered"
            ))?,
            rate_limited: register_counter!(Opts::new(
                "lumenlink_rate_limited_total",
                "Total number of rate-limited packets"
            ))?,
            active_users: register_gauge!(Opts::new(
                "lumenlink_active_users",
                "Number of active user connections"
            ))?,
            processing_latency: register_histogram!(HistogramOpts::new(
                "lumenlink_processing_latency_ns",
                "Packet processing latency in nanoseconds"
            )
            .buckets(vec![
                100.0,      // 100ns
                500.0,      // 500ns
                1000.0,     // 1μs
                5000.0,     // 5μs
                10000.0,    // 10μs
                50000.0,    // 50μs
                100000.0,   // 100μs
                500000.0,   // 500μs
                1000000.0,  // 1ms
            ]))?,
            throughput: register_gauge!(Opts::new(
                "lumenlink_throughput_bytes_per_sec",
                "Current throughput in bytes per second"
            ))?,
        })
    }

    /// Record a forwarded packet
    pub fn record_forwarded(&self, bytes: u64) {
        self.packets_forwarded.inc();
        self.bytes_forwarded.inc_by(bytes);
    }

    /// Record a dropped packet
    pub fn record_dropped(&self, bytes: u64) {
        self.packets_dropped.inc();
        self.bytes_dropped.inc_by(bytes);
    }

    /// Record a passed packet
    pub fn record_passed(&self) {
        self.packets_passed.inc();
    }

    /// Record an invalid token
    pub fn record_invalid_token(&self) {
        self.invalid_tokens.inc();
    }

    /// Record a rate-limited packet
    pub fn record_rate_limited(&self) {
        self.rate_limited.inc();
    }

    /// Update active users count
    pub fn set_active_users(&self, count: u64) {
        self.active_users.set(count as f64);
    }

    /// Record processing latency
    pub fn record_latency(&self, nanoseconds: f64) {
        self.processing_latency.observe(nanoseconds);
    }

    /// Update throughput
    pub fn set_throughput(&self, bytes_per_sec: f64) {
        self.throughput.set(bytes_per_sec);
    }
}

impl Default for RelayMetrics {
    fn default() -> Self {
        Self::new().unwrap_or_else(|e| {
            error!("Failed to create metrics: {}", e);
            panic!("Metrics initialization failed");
        })
    }
}

/// Metrics server for Prometheus scraping
pub struct MetricsServer {
    metrics: Arc<RelayMetrics>,
}

impl MetricsServer {
    /// Create a new metrics server
    pub fn new(metrics: Arc<RelayMetrics>) -> Self {
        Self { metrics }
    }

    /// Get metrics in Prometheus format
    pub fn gather(&self) -> String {
        use prometheus::Encoder;
        let encoder = prometheus::TextEncoder::new();
        let metric_families = prometheus::gather();
        let mut buffer = Vec::new();
        encoder.encode(&metric_families, &mut buffer).unwrap();
        String::from_utf8(buffer).unwrap()
    }
}
