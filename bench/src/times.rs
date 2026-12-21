// Copyright 2026 The lz4_flex-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only
use lz4_flex::block::{compress, decompress};
use std::hint::black_box;
use std::time::Instant;

fn measure(name: &str, input: &[u8]) {
    let packed = compress(input);
    assert!(decompress(&packed, input.len()).unwrap().as_slice() == input);
    let mut write = u64::MAX;
    let mut read = u64::MAX;
    let rounds = 64;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(compress(black_box(input)));
        }
        write = write.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(decompress(black_box(&packed), input.len()).unwrap());
        }
        read = read.min(start.elapsed().as_nanos() as u64);
    }
    println!("{}: {} to {} bytes, encode {} ns, decode {} ns", name, input.len(), packed.len(),
        write / rounds, read / rounds);
}

pub fn all() {
    let mut text = Vec::new();
    let line = b"red blue red blue red blue red blue green\n";
    let mut noise = Vec::new();
    let mut state = 0x897aa331u32;
    for i in 0..65536 {
        text.push(line[i % line.len()]);
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        noise.push(state as u8);
    }
    measure("Periodic", &text);
    measure("Noise", &noise);
    measure("Zeros", &vec![0; 65536]);
}
