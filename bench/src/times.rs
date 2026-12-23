// Copyright 2026 The bitstream-io-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times reads and writes over 16 KiB. This file also compiles against the Rust crate `bitstream-io`, with which it
// compares, through rust/src/api.rs: see README.md.

use crate::api;
use std::hint::black_box;
use std::time::Instant;

fn bytes(n: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut state: u64 = 20261223;
    for _ in 0..n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push((state >> 56) as u8);
    }
    out
}

fn report(name: &str, order: &str, best: u64, size: usize) {
    // Nanoseconds for each KiB.
    let tenths = best * 10 * 1024 / size as u64;
    println!("{:<20} {:<6} {:>9}.{} ns/KiB", name, order, tenths / 10, tenths % 10);
}

const RUNS: usize = 9;
const SIZE: usize = 16384;

fn best(f: &dyn Fn() -> u64) -> u64 {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let t = Instant::now();
        black_box(f());
        best = best.min(t.elapsed().as_nanos() as u64);
    }
    best
}

pub fn all() {
    let data = bytes(SIZE);
    let values: Vec<u64> = data.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]) as u64).collect();
    let start = Instant::now();
    while start.elapsed().as_millis() < 300 {
        black_box(api::read_vars(black_box(&data), 7, true));
    }
    for (order, big) in [("big", true), ("little", false)] {
        for bits in [1u32, 7, 32] {
            let t = best(&|| api::read_vars(black_box(&data), bits, big));
            report(&format!("read_var {}", bits), order, t, SIZE);
        }
        let t = best(&|| api::read_unary(black_box(&data), big));
        report("read_unary0", order, t, SIZE);
        for (name, shift) in [("read_bytes aligned", false), ("read_bytes shifted", true)] {
            let t = best(&|| {
                let mut out = vec![0u8; SIZE - 1];
                api::read_bytes(black_box(&data), &mut out, big, shift)
            });
            report(name, order, t, SIZE);
        }
        let small: Vec<u64> = values.iter().map(|v| v & 0x7f).collect();
        let t = best(&|| api::write_vars(black_box(&small), 7, big) as u64);
        report("write_var 7", order, t, small.len() * 7 / 8);
        let t = best(&|| api::write_vars(black_box(&values), 32, big) as u64);
        report("write_var 32", order, t, SIZE);
    }
}
