// Copyright 2026 The bitstream-io-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that the benchmark times, written for this port. rust/src/api.rs has them for the Rust crate.

use bitstream_io::{BitReader, BitWriter, Endianness};

fn order(big: bool) -> Endianness {
    if big { Endianness::BigEndian } else { Endianness::LittleEndian }
}

// Reads `bits` bits at a time to the end, and adds up what it reads.
pub fn read_vars(data: &[u8], bits: u32, big: bool) -> u64 {
    let mut r = BitReader::endian(data, order(big));
    let mut sum: u64 = 0;
    while let Ok(v) = r.read_var(bits) {
        sum = sum.wrapping_add(v);
    }
    sum
}

// Reads unary codes, the count of 1 bits before a 0, to the end.
pub fn read_unary(data: &[u8], big: bool) -> u64 {
    let mut r = BitReader::endian(data, order(big));
    let mut sum: u64 = 0;
    while let Ok(v) = r.read_unary0() {
        sum = sum.wrapping_add(v as u64);
    }
    sum
}

// Reads whole bytes, after one bit when `shift`, so that they are not aligned.
pub fn read_bytes(data: &[u8], out: &mut [u8], big: bool, shift: bool) -> u64 {
    let mut r = BitReader::endian(data, order(big));
    let mut first = 0;
    if shift {
        first = match r.read_bit() {
            Ok(b) => b as u64,
            Err(_) => 0,
        };
    }
    match r.read_bytes(out) {
        Ok(()) => first + out[0] as u64,
        Err(_) => first,
    }
}

// Writes `count` values of `bits` bits, and gives the number of bytes.
pub fn write_vars(values: &[u64], bits: u32, big: bool) -> usize {
    let mut w = BitWriter::endian(Vec::new(), order(big));
    for &v in values {
        let _ = w.write_var(bits, v);
    }
    w.into_writer().len()
}
