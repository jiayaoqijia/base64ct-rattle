// Copyright 2026 The base64ct-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times encoding and decoding. This file also compiles against the Rust crate `base64ct`, with which it compares:
// see README.md.

use base64ct::{Base64, Decoder, Encoder, Encoding, LineEnding};
use std::hint::black_box;
use std::time::Instant;

fn random(len: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261223;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

// `len` is that of the bytes, also for decoding. `best` is the time of all rounds together.
fn report(name: &str, size: &str, best: u64, len: usize, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    let speed = (len * rounds) as u64 * 100 / best;
    println!(
        "{:<16} {:<8} {:>9}.{} ns {:>4}.{:02} GB/s",
        name, size, tenths / 10, tenths % 10, speed / 100, speed % 100
    );
}

const RUNS: usize = 9;

fn one(size: &str, len: usize, rounds: usize) {
    let data = random(len);
    let text = Base64::encode_string(&data);
    let mut chars: Vec<u8> = Vec::new();
    chars.resize(len * 2 + 8, 0);
    let mut bytes: Vec<u8> = Vec::new();
    bytes.resize(len, 0);
    let mut pem: Vec<u8> = Vec::new();
    pem.resize(len * 2 + 8, 0);
    let pem_len = {
        let mut encoder = Encoder::<Base64>::new_wrapped(&mut pem, 64, LineEnding::LF).unwrap();
        encoder.encode(&data).unwrap();
        encoder.finish().unwrap().len()
    };

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(Base64::encode(black_box(&data), &mut chars).map(|r| r.len()));
            black_box(&chars);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(Base64::encode_string(black_box(&data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode_string", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(Base64::decode(black_box(&text), &mut bytes).map(|r| r.len()));
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = black_box(Base64::decode_vec(black_box(&text)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode_vec", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let mut encoder = Encoder::<Base64>::new_wrapped(&mut chars, 64, LineEnding::LF).unwrap();
            let _ = encoder.encode(black_box(&data));
            let _ = black_box(encoder.finish().map(|r| r.len()));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("Encoder, 64", size, best, len, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let mut decoder = Decoder::<Base64>::new_wrapped(black_box(&pem[..pem_len]), 64).unwrap();
            let _ = black_box(decoder.decode(&mut bytes).map(|r| r.len()));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("Decoder, 64", size, best, len, rounds);
}

pub fn all() {
    // A first round, not reported, so that the processor is up to speed for the first line.
    let data = random(1024);
    let mut chars: Vec<u8> = vec![0; 2048];
    let start = Instant::now();
    while start.elapsed().as_millis() < 500 {
        let _ = black_box(Base64::encode(black_box(&data), &mut chars).map(|r| r.len()));
    }
    one("8 bytes", 8, 1000000);
    one("32 bytes", 32, 1000000);
    one("1 KiB", 1024, 50000);
    one("1 MiB", 1048576, 50);
}
