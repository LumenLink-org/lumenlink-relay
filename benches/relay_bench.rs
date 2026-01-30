//! Benchmarks for LumenLink relay

use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_destination_struct(c: &mut Criterion) {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Dest {
        ifindex: u32,
        ip: u32,
        port: u16,
    }
    c.bench_function("destination_struct_creation", |b| {
        b.iter(|| {
            black_box(Dest {
                ifindex: 1,
                ip: 0x08080808,
                port: 443,
            })
        })
    });
}

fn bench_metrics_counter(c: &mut Criterion) {
    c.bench_function("metrics_counter_inc", |b| {
        let mut count: u64 = 0;
        b.iter(|| {
            count = count.wrapping_add(1);
            black_box(count)
        })
    });
}

criterion_group!(benches, bench_destination_struct, bench_metrics_counter);
criterion_main!(benches);
