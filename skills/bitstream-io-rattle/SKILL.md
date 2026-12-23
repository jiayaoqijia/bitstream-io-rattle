---
name: bitstream-io-rattle
description: "Use bitstream-io-rattle, proved bit streams for Rattle, with the interface of the Rust crate `bitstream-io`: BitReader over a &[u8] and BitWriter into a Vec<u8>, big and little endian, n-bit u64 values, single bits, unary codes, skips, byte alignment and whole bytes, with the crate's errors. Use when Rattle code (.rt files) reads or writes a binary format whose fields aren't whole bytes, when porting Rust code that uses `bitstream-io`, or when a proof has to say which bits a field is, or that a header reads back."
license: GPL-3.0-only
---

# bitstream-io-rattle

Bit streams as the Rust crate `bitstream-io` 4.10.0 reads and writes them, over a slice of bytes and a `Vec<u8>`. Its
contracts are proved, and so is the round trip, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bitstream-io-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/bitstream-io-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bitstream_io_rattle")
   local_path_override(module_name = "bitstream_io_rattle", path = "../bitstream-io-rattle")
   ```

3. Add `"@bitstream_io_rattle//bitstream_io"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use bitstream_io::{BitReader, BitWriter, Endianness, Error};

let mut w = BitWriter::endian(Vec::new(), Endianness::BigEndian);
w.write_var(12, 0xabc)?;        // Err(ExcessiveValue) if the value doesn't fit, Err(ExcessiveBitsWritten) past 64
w.write_unary0(4)?;             // 1111 then 0
w.byte_align()?;                // 0 bits up to the byte
let bytes: Vec<u8> = w.into_writer();

let mut r = BitReader::endian(&bytes, Endianness::BigEndian);
let len = r.read_var(12)?;      // a u64; Err(UnexpectedEof), Err(ExcessiveBitsRead) past 64
let n = r.read_unary0()?;       // a u32
```

- **The endianness is a value**, `Endianness::BigEndian` or `Endianness::LittleEndian`, where the crate has a type.
- **Values are `u64`**, of 0 to 64 bits. There are no signed values, no other types and no constant widths.
- **A reader reads a `&[u8]`, a writer fills a `Vec<u8>`.** There are no generic `io::Read` or `io::Write`.
- **`Error`** stands for the crate's `io::Error`, with its message as `Display`.
- No Huffman codes, `BitCounter`, `BitRecorder`, `ByteReader` or `read_to`.

## Prove with it

`Rattle.bitstream_io.specs` has the definitions. A `BitReader` is `(big, bits left)` and a `BitWriter` is
`(big, bits written)`, where `big : Bool` is `true` in big endian and each bit is 0 or 1.

| Word | Meaning |
|:--|:--|
| `stream big bytes` | The bits of the bytes |
| `bits_of big k v`, `value big bits` | The `k` low bits of `v`, and the number that bits make |
| `read_var big k l`, `after_var big k l` | What `read_var` gives, and the bits it leaves |
| `unary s l`, `after_unary s l`, `unary_bits s v` | The same for unary codes, and the bits that `write_unary` writes |
| `write_var k v`, `wrote_var big k v w` | What `write_var` gives, and the bits after it |
| `padding w`, `whole w` | The 0 bits that `byte_align` writes, and the whole bytes of `w` |

A writer's `into_writer` says `stream big result ≡ whole w`. `Rattle.bitstream_io.specs.RoundTrip` has the laws:

- `read-wrote_var big k v r hk hv`: with `k ≤ 64` and `v < 2 ^ k`, `read_var big k (bits_of big k v ++ r) ≡ Ok v` and
  `after_var big k (bits_of big k v ++ r) ≡ r`.
- `read-unary_bits s v r hs hv`: the same for a unary code, with `s < 2` and `v < 2 ^ 32 - 1`.
- `whole-padded w`: `whole (w ++ padding w) ≡ w ++ padding w`, so after `byte_align` nothing is lost.
- `first-bits-big r x hr hx` and `first-bits-little r x hr`: for `r ≤ 8`, the first `r` bits of a byte `x < 256` make
  `x / 2 ^ (8 - r)` in big endian, and `bit_and x (2 ^ r - 1)` in little endian: a field at the start of a byte, as a
  shift or a mask.
- The example's `reads_back` chains them: the bits written are `bits_of big k v ++ padding _`, `into_writer` keeps them
  all, and reading cites `read-wrote_var`.

## Don't

- Don't go on reading after a unary read that meets the end, if you need the crate's answers: there the crate keeps
  the last byte in a state that this port doesn't have.
- Don't take the time of a call as independent of the data. It isn't proved.
