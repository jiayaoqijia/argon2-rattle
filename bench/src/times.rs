// Copyright 2026 The argon2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn measure(m: u32, t: u32, p: u32, count: u64) {
    let mut best = u64::MAX;
    let mut sum: u64 = 0;
    let mut out = [0u8; 32];
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..count {
            crate::tag(m, t, p, black_box(b"password"), black_box(b"0123456789abcdef"), &mut out);
            sum += black_box(&out)[0] as u64;
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} KiB, {} passes, {} lanes: {} ns per call, checksum {}", m, t, p, best / count, sum);
}

pub fn all() {
    measure(32, 3, 4, 100);
    measure(1024, 2, 1, 12);
    measure(19456, 2, 1, 2);
    measure(65536, 3, 4, 1);
}
