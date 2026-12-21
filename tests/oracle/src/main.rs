// Copyright 2026 The lz4_flex-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Create raw blocks with the pinned crate, then read back the port's blocks.
use lz4_flex::block::{compress, decompress};
use std::io::{BufRead, Read, Write};

fn record<W: Write>(out: &mut W, bytes: &[u8]) {
    out.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
    out.write_all(bytes).unwrap();
}

fn read<R: Read>(input: &mut R) -> Vec<u8> {
    let mut len = [0; 4];
    input.read_exact(&mut len).unwrap();
    let mut bytes = vec![0; u32::from_le_bytes(len) as usize];
    input.read_exact(&mut bytes).unwrap();
    bytes
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut output = if args[1] == "write" {
        Some(std::io::BufWriter::new(std::fs::File::create(&args[2]).unwrap()))
    } else { None };
    let mut input = if args[1] == "read" {
        Some(std::io::BufReader::new(std::fs::File::open(&args[2]).unwrap()))
    } else { None };
    assert!(output.is_some() || input.is_some());
    let mut state = 0x897aa331u32;
    let mut count = 0;
    for size in (0..=550).chain([1023, 1024, 4096, 65534, 65535, 65536, 65537, 131072]) {
        for pattern in 0..8 {
            let mut data = Vec::new();
            for i in 0..size {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                data.push(match pattern {
                    0 => 0,
                    1 => i as u8,
                    2 => (i % 7) as u8,
                    3 => (state % 2) as u8,
                    4 => (state % 13) as u8,
                    5 if i % 37 < 29 => b'x',
                    6 if i > size / 2 => data[i - size / 2 - 1],
                    _ => state as u8,
                });
            }
            if let Some(out) = &mut output {
                record(out, &data);
                record(out, &compress(&data));
            }
            if let Some(src) = &mut input {
                let packed = read(src);
                assert_eq!(decompress(&packed, size).unwrap(), data);
            }
            count += 1;
        }
    }
    if let Some(mut src) = input {
        assert!(src.fill_buf().unwrap().is_empty());
        println!("Rust decoding: {} passed, 0 failed", count);
    } else {
        output.unwrap().flush().unwrap();
        println!("{} cases written", count);
    }
}
