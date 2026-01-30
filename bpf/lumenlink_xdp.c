// LumenLink XDP Program
// High-performance packet forwarding in kernel space

#include <linux/bpf.h>
#include <bpf/bpf_helpers.h>
#include <linux/if_ether.h>
#include <linux/ip.h>
#include <linux/in.h>
#include <linux/tcp.h>
#include <linux/udp.h>

// Destination information structure
struct dest_info {
    __u32 ifindex;
    __u32 ip;
    __u16 port;
};

// Rate limiting information
struct rate_limit_info {
    __u64 last_packet_time;
    __u32 packet_count;
};

// BPF map for user token lookup
struct {
    __uint(type, BPF_MAP_TYPE_HASH);
    __uint(max_entries, 100000);
    __type(key, __u32);  // User ID
    __type(value, struct dest_info);
} user_map SEC(".maps");

// BPF map for rate limiting
struct {
    __uint(type, BPF_MAP_TYPE_HASH);
    __uint(max_entries, 100000);
    __type(key, __u32);  // User ID
    __type(value, struct rate_limit_info);
} rate_limit_map SEC(".maps");

// Extract user token from IP packet
// Token is embedded in the IP identification field (16 bits) + source port (16 bits)
// In production, use a more secure method (e.g., IP options or encrypted header)
static __always_inline __u32 extract_user_token(struct iphdr *ip, void *data_end) {
    // For now, use a combination of IP ID and source port as token
    // This is a placeholder - in production, use proper token extraction
    __u32 token = 0;
    
    // Check if we have enough data for TCP/UDP header
    void *transport = (void *)(ip + 1);
    if (transport + sizeof(struct tcphdr) > data_end) {
        return 0;
    }
    
    // Use IP ID as part of token (simplified - production should use proper token)
    token = (__u32)ip->id << 16;
    
    // Add source port if available
    if (ip->protocol == IPPROTO_TCP) {
        struct tcphdr *tcp = (struct tcphdr *)transport;
        if ((void *)(tcp + 1) <= data_end) {
            token |= (__u32)tcp->source;
        }
    } else if (ip->protocol == IPPROTO_UDP) {
        struct udphdr *udp = (struct udphdr *)transport;
        if ((void *)(udp + 1) <= data_end) {
            token |= (__u32)udp->source;
        }
    }
    
    return token;
}

// Check rate limit
static __always_inline bool check_rate_limit(__u32 user_id, __u64 current_time) {
    const __u64 RATE_LIMIT_WINDOW_NS = 1000000000ULL; // 1 second
    const __u32 MAX_PACKETS_PER_SECOND = 10000;
    
    struct rate_limit_info *info = bpf_map_lookup_elem(&rate_limit_map, &user_id);
    if (!info) {
        // First packet for this user
        struct rate_limit_info new_info = {
            .last_packet_time = current_time,
            .packet_count = 1,
        };
        bpf_map_update_elem(&rate_limit_map, &user_id, &new_info, BPF_ANY);
        return true;
    }
    
    __u64 elapsed = current_time - info->last_packet_time;
    if (elapsed < RATE_LIMIT_WINDOW_NS) {
        if (info->packet_count >= MAX_PACKETS_PER_SECOND) {
            return false; // Rate limited
        }
        info->packet_count++;
    } else {
        // Reset counter for new window
        info->last_packet_time = current_time;
        info->packet_count = 1;
    }
    
    return true;
}

// Main XDP program
SEC("xdp")
int lumenlink_forward(struct xdp_md *ctx) {
    void *data_end = (void *)(long)ctx->data_end;
    void *data = (void *)(long)ctx->data;
    
    // Validate Ethernet header
    struct ethhdr *eth = data;
    if ((void *)(eth + 1) > data_end)
        return XDP_DROP;
    
    // Only handle IPv4 for now
    if (eth->h_proto != __constant_htons(ETH_P_IP))
        return XDP_PASS;
    
    // Validate IP header
    struct iphdr *ip = data + sizeof(*eth);
    if ((void *)(ip + 1) > data_end)
        return XDP_DROP;
    
    // Basic IP validation
    if (ip->version != 4)
        return XDP_PASS;
    
    // Extract user token
    __u32 user_id = extract_user_token(ip, data_end);
    if (user_id == 0) {
        return XDP_DROP; // Invalid token
    }
    
    // Check rate limit
    __u64 current_time = bpf_ktime_get_ns();
    if (!check_rate_limit(user_id, current_time)) {
        return XDP_DROP; // Rate limited
    }
    
    // Lookup destination
    struct dest_info *dest = bpf_map_lookup_elem(&user_map, &user_id);
    if (!dest) {
        return XDP_DROP; // DDoS protection: drop invalid users
    }
    
    // Rewrite destination IP
    ip->daddr = dest->ip;
    ip->check = 0;
    /* Checksum: set to 0; hardware offload or kernel will recalc on redirect */
    
    // Redirect to destination interface
    return bpf_redirect(dest->ifindex, 0);
}

char _license[] SEC("license") = "GPL";
