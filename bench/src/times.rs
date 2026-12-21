// Copyright 2026 The bs58-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times encoding and decoding. This file also compiles against the Rust crate `bs58`, with which it compares: see
// README.md.

use std::hint::black_box;
use std::time::Instant;

fn random(len: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261221;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

// `best` is the time of all rounds together.
fn report(name: &str, size: &str, best: u64, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    println!("{:<20} {:<10} {:>9}.{} ns", name, size, tenths / 10, tenths % 10);
}

const RUNS: usize = 9;

fn one(size: &str, len: usize, rounds: usize) {
    let data = random(len);
    let text = bs58::encode(&data).into_string();
    let checked = bs58::encode(&data).with_check().into_string();
    let mut chars: Vec<u8> = Vec::new();
    chars.resize(len * 2, 0);
    let mut bytes: Vec<u8> = Vec::new();
    bytes.resize(len + 4, 0);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(bs58::encode(black_box(&data)).into_string());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode, String", size, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(bs58::encode(black_box(&data)).onto(&mut chars[..]));
            black_box(&chars);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode, slice", size, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(bs58::decode(black_box(&text)).into_vec());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode, Vec", size, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(bs58::decode(black_box(&text)).onto(&mut bytes[..]));
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode, slice", size, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(bs58::encode(black_box(&data)).with_check().into_string());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode with check", size, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(bs58::decode(black_box(&checked)).with_check(None).into_vec());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode with check", size, best, rounds);
}

pub fn all() {
    one("8 bytes", 8, 50000);
    one("21 bytes", 21, 50000);
    one("32 bytes", 32, 50000);
    one("64 bytes", 64, 20000);
    one("256 bytes", 256, 1000);
    one("4 KiB", 4096, 3);
}
