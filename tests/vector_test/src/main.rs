// Copyright 2026 The lz4_flex-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use lz4_flex::block::{compress, decompress};

fn number(data: &[u8], from: usize) -> usize {
    data[from] as usize + data[from + 1] as usize * 256
        + data[from + 2] as usize * 65536 + data[from + 3] as usize * 16777216
}

fn check_blocks() {
    for bad in [
        &[][..], &[0x10], &[0, 1], &[0, 0, 0], &[0, 1, 0, 0],
        &[0xf0], &[0xf0, 255], &[0x1f, 42, 1, 0], &[0x10, 42, 1, 0],
        &[0x10, 42, 2, 0, 0], &[0x10, 42, 0, 0, 0],
    ] {
        assert!(decompress(bad, 4096).is_err());
    }
    assert!(decompress(&[15], 0).unwrap().is_empty());
    let overlap = [0x14, b'a', 1, 0, 0x50, 1, 2, 3, 4, 5];
    let decoded = decompress(&overlap, 16).unwrap();
    assert!(decoded.as_slice() == b"aaaaaaaaa\x01\x02\x03\x04\x05");
    let mut max_offset = vec![0xf4];
    let mut left = 65535 - 15;
    while left >= 255 {
        max_offset.push(255);
        left -= 255;
    }
    max_offset.push(left as u8);
    for i in 0..65535 {
        max_offset.push((i % 251) as u8);
    }
    max_offset.extend_from_slice(&[255, 255, 0x50, 1, 2, 3, 4, 5]);
    let got = decompress(&max_offset, 65548).unwrap();
    assert!(got.len() == 65548);
    assert!(&got[65535..] == &[0, 1, 2, 3, 4, 5, 6, 7, 1, 2, 3, 4, 5]);
    assert!(decompress(&max_offset, 65547).is_err());
}

fn main() {
    check_blocks();
    let file = std::env::args().nth(1).unwrap();
    let back = std::env::args().nth(2).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    let mut returned = Vec::new();
    let mut pos = 0;
    let mut passed = 0;
    while pos < bytes.len() {
        let n = number(&bytes, pos);
        pos += 4;
        let expected = &bytes[pos..pos + n];
        pos += n;
        let m = number(&bytes, pos);
        pos += 4;
        let block = &bytes[pos..pos + m];
        pos += m;
        let plain = decompress(block, n).unwrap();
        assert!(plain.as_slice() == expected);
        if n > 0 {
            assert!(decompress(block, n - 1).is_err());
        }
        let packed = compress(expected);
        let received = decompress(&packed, n).unwrap();
        assert!(received.as_slice() == expected);
        returned.extend_from_slice(&(packed.len() as u32).to_le_bytes());
        returned.extend_from_slice(&packed);
        passed += 1;
    }
    assert!(passed == 4472);
    std::fs::write(&back, &returned).unwrap();
    println!("Rattle decoding and round trips: {} passed, 0 failed", passed);
}
