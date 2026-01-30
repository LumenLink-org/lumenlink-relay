//! XDP Forwarder
//!
//! High-performance packet forwarding using eBPF/XDP.

use aya::{
    maps::HashMap,
    programs::{Xdp, XdpFlags},
    Bpf,
};
use anyhow::{Context, Result};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info};

/// Destination information for packet forwarding (must match C struct dest_info)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Destination {
    pub ifindex: u32,
    pub ip: u32,      // IPv4 address in network byte order
    pub port: u16,
}

/// Rate limit info (must match C struct rate_limit_info)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RateLimitInfo {
    pub last_packet_time: u64,
    pub packet_count: u32,
}

/// XDP Relay for high-performance packet forwarding
pub struct XdpRelay {
    bpf: Bpf,
    user_map: HashMap<aya::maps::MapData, u32, Destination>,
    rate_limit_map: HashMap<aya::maps::MapData, u32, RateLimitInfo>,
    metrics: Arc<RwLock<XdpInternalMetrics>>,
}

/// Internal metrics for XDP relay (not Prometheus)
#[derive(Debug, Default, Clone, Copy)]
pub struct XdpInternalMetrics {
    pub packets_forwarded: u64,
    pub packets_dropped: u64,
    pub packets_passed: u64,
    pub bytes_forwarded: u64,
    pub bytes_dropped: u64,
    pub invalid_tokens: u64,
    pub rate_limited: u64,
}

impl XdpRelay {
    /// Create a new XDP relay
    pub fn new(interface: &str) -> Result<Self> {
        info!("Loading eBPF program for interface: {}", interface);

        // Load eBPF program
        // Note: The eBPF program must be compiled separately using clang
        // See README.md for compilation instructions
        let ebpffile = std::env::var("EBPF_PROGRAM_PATH")
            .unwrap_or_else(|_| "target/bpfel-unknown-none/release/lumenlink_xdp.o".to_string());
        
        let mut bpf = Bpf::load_file(&ebpffile)
            .context(format!("Failed to load eBPF program from {}. See README.md for compilation instructions.", ebpffile))?;

        // Get the XDP program
        let program: &mut Xdp = bpf
            .program_mut("lumenlink_forward")
            .context("Failed to find XDP program 'lumenlink_forward'")?
            .try_into()?;

        // Load the program into the kernel
        program.load().context("Failed to load XDP program into kernel")?;

        // Attach to network interface
        program
            .attach(interface, XdpFlags::default())
            .context(format!("Failed to attach XDP program to interface '{}'. Requires root privileges.", interface))?;

        info!("XDP program attached to interface: {}", interface);

        // Get BPF maps
        let user_map = HashMap::try_from(
            bpf.map("user_map")
                .context("Failed to find user_map in eBPF program")?
                .try_into()?,
        )?;

        let rate_limit_map = HashMap::try_from(
            bpf.map("rate_limit_map")
                .context("Failed to find rate_limit_map in eBPF program")?
                .try_into()?,
        )?;

        Ok(Self {
            bpf,
            user_map,
            rate_limit_map,
            metrics: Arc::new(RwLock::new(XdpInternalMetrics::default())),
        })
    }

    /// Add or update a user's destination
    pub fn set_user_destination(&mut self, user_id: u32, dest: Destination) -> Result<()> {
        self.user_map
            .insert(user_id, dest, 0)
            .context("Failed to insert user destination")?;
        
        debug!("Set destination for user {}: {:?}", user_id, dest);
        Ok(())
    }

    /// Remove a user's destination
    pub fn remove_user(&mut self, user_id: u32) -> Result<()> {
        self.user_map
            .remove(&user_id)
            .context("Failed to remove user")?;
        
        debug!("Removed user: {}", user_id);
        Ok(())
    }

    /// Get metrics
    pub async fn get_metrics(&self) -> XdpInternalMetrics {
        self.metrics.read().await.clone()
    }

    /// Update metrics (called from eBPF program via perf events or user space polling)
    pub async fn update_metrics(&self, forwarded: u64, dropped: u64, passed: u64) {
        let mut metrics = self.metrics.write().await;
        metrics.packets_forwarded += forwarded;
        metrics.packets_dropped += dropped;
        metrics.packets_passed += passed;
    }

    /// Check rate limit for a user (user-space pre-check; kernel eBPF does actual enforcement)
    pub fn check_rate_limit(&mut self, _user_id: u32, _current_time: u64) -> Result<bool> {
        // Rate limiting is enforced in kernel eBPF; this is a stub for user-space APIs
        Ok(true)
    }

    /// Detach XDP program
    pub fn detach(self) -> Result<()> {
        info!("Detaching XDP program");
        // The program will be automatically detached when dropped
        Ok(())
    }
}

impl Drop for XdpRelay {
    fn drop(&mut self) {
        // Cleanup is handled automatically by aya
        debug!("XDP relay dropped");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_destination_creation() {
        let dest = Destination {
            ifindex: 1,
            ip: 0x08080808, // 8.8.8.8
            port: 443,
        };
        assert_eq!(dest.ifindex, 1);
    }
}
