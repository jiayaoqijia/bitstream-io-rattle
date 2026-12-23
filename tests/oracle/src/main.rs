// Copyright 2026 The bitstream-io-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes test cases with the answers of the Rust crate `bitstream-io` 4.10.0, one a line:
//
//     r E BYTES OPS|ANSWERS      a reader over BYTES
//     w E OPS|ANSWERS            a writer over an empty Vec, and then the bytes that it gives
//
// E is b for big endian and l for little endian. Numbers are hexadecimal; bytes are hexadecimal two digits each, `-`
// for none. OPS are tokens split by spaces: a letter, then its arguments. ANSWERS has one token for each op, split
// by spaces: a number, the bytes read, or xN for the error N: 1 the end of the input, 2 too many bits for the type
// read, 3 too many bits for the type written, 4 a value too large for its bits, 9 any other.
//
//     reader                          writer
//     b      read_bit                 b X      write_bit X
//     v K    read_var::<u64> K        v K V    write_var::<u64> K V
//     z      read_unary::<0>          z N      write_unary::<0> N
//     o      read_unary::<1>          o N      write_unary::<1> N
//     s K    skip K                   y BYTES  write_bytes
//     y N    read_bytes, N bytes      q        byte_aligned
//     q      byte_aligned             a        byte_align
//     a      byte_align
//
// A writer's line ends with `=` and the bytes of into_writer. The first argument names the file to write; the
// folder is made if need be. A second, a seed, changes the random cases.

use bitstream_io::{BigEndian, BitRead, BitReader, BitWrite, BitWriter, Endianness, LittleEndian};
use std::fmt::Write as _;
use std::io::Write as _;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        // Runs of zeros and ones make long unary codes.
        let style = self.below(4);
        (0..n)
            .map(|_| match style {
                0 => 0,
                1 => 0xff,
                _ => self.next() as u8,
            })
            .collect()
    }
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for b in bytes {
        write!(s, "{:02x}", b).unwrap();
    }
    s
}

fn code(e: &std::io::Error) -> u32 {
    if e.kind() == std::io::ErrorKind::UnexpectedEof {
        return 1;
    }
    match e.to_string().as_str() {
        "excessive bits for type read" => 2,
        "excessive bits for type written" => 3,
        "excessive value for bits written" => 4,
        _ => 9,
    }
}

fn token<T>(r: std::io::Result<T>, f: impl Fn(T) -> String) -> String {
    match r {
        Ok(v) => f(v),
        Err(e) => format!("x{}", code(&e)),
    }
}

enum ROp {
    Bit,
    Var(u32),
    Zero,
    One,
    Skip(u32),
    Bytes(usize),
    Aligned,
    Align,
}

enum WOp {
    Bit(bool),
    Var(u32, u64),
    Zero(u32),
    One(u32),
    Bytes(Vec<u8>),
    Aligned,
    Align,
}

// The answers, up to a unary read that meets the end: the crate then holds the last byte in its queue, where it
// counts as a byte begun, a state that the port does not have (see SOUNDNESS.md).
fn run_reader<E: Endianness>(data: &[u8], ops: &[ROp], e: E) -> Vec<String> {
    let mut r = BitReader::endian(data, e);
    let mut out = Vec::new();
    for op in ops {
        let unary = matches!(op, ROp::Zero | ROp::One);
        out.push(match op {
            ROp::Bit => token(r.read_bit(), |b| (b as u8).to_string()),
            ROp::Var(k) => token(r.read_var::<u64>(*k), |v| format!("{:x}", v)),
            ROp::Zero => token(r.read_unary::<0>(), |v| format!("{:x}", v)),
            ROp::One => token(r.read_unary::<1>(), |v| format!("{:x}", v)),
            ROp::Skip(k) => token(r.skip(*k), |_| "0".to_string()),
            ROp::Bytes(n) => {
                let mut buf = vec![0x2au8; *n];
                match r.read_bytes(&mut buf) {
                    Ok(()) => hex(&buf),
                    Err(e) => format!("x{}", code(&e)),
                }
            }
            ROp::Aligned => (r.byte_aligned() as u8).to_string(),
            ROp::Align => {
                r.byte_align();
                "0".to_string()
            }
        });
        if unary && out.last().map(|t| t == "x1").unwrap_or(false) {
            break;
        }
    }
    out
}

fn reader_line(e: &str, data: &[u8], ops: &[ROp], text: &[String], big: bool) -> String {
    let ans = if big { run_reader(data, ops, BigEndian) } else { run_reader(data, ops, LittleEndian) };
    format!("r {} {} {}|{}", e, hex(data), text[..ans.len()].join(" "), ans.join(" "))
}

fn run_writer<E: Endianness>(ops: &[WOp], e: E) -> String {
    let mut w = BitWriter::endian(Vec::new(), e);
    let mut out = Vec::new();
    for op in ops {
        out.push(match op {
            WOp::Bit(b) => token(w.write_bit(*b), |_| "0".to_string()),
            WOp::Var(k, v) => token(w.write_var::<u64>(*k, *v), |_| "0".to_string()),
            WOp::Zero(n) => token(w.write_unary::<0>(*n), |_| "0".to_string()),
            WOp::One(n) => token(w.write_unary::<1>(*n), |_| "0".to_string()),
            WOp::Bytes(b) => token(w.write_bytes(b), |_| "0".to_string()),
            WOp::Aligned => (w.byte_aligned() as u8).to_string(),
            WOp::Align => token(w.byte_align(), |_| "0".to_string()),
        });
    }
    out.push("=".to_string());
    out.push(hex(&w.into_writer()));
    out.join(" ")
}

fn reader_case(rnd: &mut Random) -> (Vec<u8>, Vec<ROp>, Vec<String>) {
    let n = rnd.below(14) as usize;
    let data = rnd.bytes(n);
    let mut ops = Vec::new();
    let mut text = Vec::new();
    for _ in 0..1 + rnd.below(12) {
        let (op, t) = match rnd.below(10) {
            0 | 1 => (ROp::Bit, "b".to_string()),
            2 | 3 => {
                let k = if rnd.below(12) == 0 { 60 + rnd.below(12) as u32 } else { rnd.below(65) as u32 };
                (ROp::Var(k), format!("v {:x}", k))
            }
            4 => (ROp::Zero, "z".to_string()),
            5 => (ROp::One, "o".to_string()),
            6 => {
                let k = rnd.below(100) as u32;
                (ROp::Skip(k), format!("s {:x}", k))
            }
            7 => {
                let k = rnd.below(6) as usize;
                (ROp::Bytes(k), format!("y {:x}", k))
            }
            8 => (ROp::Aligned, "q".to_string()),
            _ => (ROp::Align, "a".to_string()),
        };
        ops.push(op);
        text.push(t);
    }
    (data, ops, text)
}

fn writer_case(rnd: &mut Random) -> (Vec<WOp>, String) {
    let mut ops = Vec::new();
    let mut text = Vec::new();
    for _ in 0..1 + rnd.below(12) {
        let (op, t) = match rnd.below(9) {
            0 | 1 => {
                let b = rnd.below(2) == 1;
                (WOp::Bit(b), format!("b {:x}", b as u8))
            }
            2 | 3 => {
                let k = if rnd.below(12) == 0 { 60 + rnd.below(12) as u32 } else { rnd.below(65) as u32 };
                let mut v = rnd.next();
                if k < 64 && rnd.below(6) != 0 {
                    v &= (1u64 << k) - 1;
                }
                (WOp::Var(k, v), format!("v {:x} {:x}", k, v))
            }
            4 => {
                let n = rnd.below(20) as u32;
                (WOp::Zero(n), format!("z {:x}", n))
            }
            5 => {
                let n = rnd.below(20) as u32;
                (WOp::One(n), format!("o {:x}", n))
            }
            6 => {
                let k = rnd.below(5) as usize;
                let b = rnd.bytes(k);
                let t = format!("y {}", hex(&b));
                (WOp::Bytes(b), t)
            }
            7 => (WOp::Aligned, "q".to_string()),
            _ => (WOp::Align, "a".to_string()),
        };
        ops.push(op);
        text.push(t);
    }
    (ops, text.join(" "))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("name the file to write");
    let seed: u64 = args.get(2).map(|s| s.parse().expect("a number")).unwrap_or(1);
    if let Some(dir) = std::path::Path::new(path).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).expect("make the folder");
        }
    }
    let mut out = String::new();
    let mut rnd = Random(seed);
    let mut cases = 0u64;
    // Every width of read_var and write_var, at its largest value and one more, in both endians.
    for big in [true, false] {
        let e = if big { "b" } else { "l" };
        for k in 0..=66u32 {
            let data = [0xa5u8, 0xff, 0x00, 0x5a, 0x12, 0x34, 0x56, 0x78, 0x9a];
            let ops = [ROp::Bit, ROp::Var(k), ROp::Var(k)];
            let text = ["b".to_string(), format!("v {:x}", k), format!("v {:x}", k)];
            writeln!(out, "{}", reader_line(e, &data, &ops, &text, big)).unwrap();
            let top = if k >= 64 { u64::MAX } else { (1u64 << k).wrapping_sub(1) };
            let wops = [WOp::Bit(true), WOp::Var(k, top), WOp::Var(k, top.wrapping_add(1)), WOp::Align];
            let wtext = format!("b 1 v {:x} {:x} v {:x} {:x} a", k, top, k, top.wrapping_add(1));
            let wans = if big { run_writer(&wops, BigEndian) } else { run_writer(&wops, LittleEndian) };
            writeln!(out, "w {} {}|{}", e, wtext, wans).unwrap();
            cases += 2;
        }
    }
    for _ in 0..200_000 {
        let big = rnd.below(2) == 0;
        let e = if big { "b" } else { "l" };
        if rnd.below(2) == 0 {
            let (data, ops, text) = reader_case(&mut rnd);
            writeln!(out, "{}", reader_line(e, &data, &ops, &text, big)).unwrap();
        } else {
            let (ops, text) = writer_case(&mut rnd);
            let ans = if big { run_writer(&ops, BigEndian) } else { run_writer(&ops, LittleEndian) };
            writeln!(out, "w {} {}|{}", e, text, ans).unwrap();
        }
        cases += 1;
    }
    std::fs::File::create(path).expect("write the file").write_all(out.as_bytes()).expect("write the file");
    eprintln!("oracle: {} cases", cases);
}
