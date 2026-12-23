// Copyright 2026 The bitstream-io-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that the benchmark times, with the Rust crate. ../../src/api.rs has them for the port.

use bitstream_io::{BigEndian, BitRead, BitReader, BitWrite, BitWriter, Endianness, LittleEndian};

fn vars<E: Endianness>(data: &[u8], bits: u32, e: E) -> u64 {
    let mut r = BitReader::endian(data, e);
    let mut sum: u64 = 0;
    while let Ok(v) = r.read_var::<u64>(bits) {
        sum = sum.wrapping_add(v);
    }
    sum
}

pub fn read_vars(data: &[u8], bits: u32, big: bool) -> u64 {
    if big { vars(data, bits, BigEndian) } else { vars(data, bits, LittleEndian) }
}

fn unary<E: Endianness>(data: &[u8], e: E) -> u64 {
    let mut r = BitReader::endian(data, e);
    let mut sum: u64 = 0;
    while let Ok(v) = r.read_unary::<0>() {
        sum = sum.wrapping_add(v as u64);
    }
    sum
}

pub fn read_unary(data: &[u8], big: bool) -> u64 {
    if big { unary(data, BigEndian) } else { unary(data, LittleEndian) }
}

fn bytes<E: Endianness>(data: &[u8], out: &mut [u8], e: E, shift: bool) -> u64 {
    let mut r = BitReader::endian(data, e);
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

pub fn read_bytes(data: &[u8], out: &mut [u8], big: bool, shift: bool) -> u64 {
    if big { bytes(data, out, BigEndian, shift) } else { bytes(data, out, LittleEndian, shift) }
}

fn write<E: Endianness>(values: &[u64], bits: u32, e: E) -> usize {
    let mut w = BitWriter::endian(Vec::new(), e);
    for &v in values {
        let _ = w.write_var::<u64>(bits, v);
    }
    w.into_writer().len()
}

pub fn write_vars(values: &[u64], bits: u32, big: bool) -> usize {
    if big { write(values, bits, BigEndian) } else { write(values, bits, LittleEndian) }
}
