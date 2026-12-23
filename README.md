<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bitstream-io-rattle</h1>

<p align="center">
  <strong>Bit streams, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/tuffy/bitstream-io"><code>bitstream-io</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/round%20trip-proved-brightgreen" alt="round trip: proved" />
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bitstream--io%204.10.0-200%2C268%20cases-blue" alt="tested against bitstream-io 4.10.0: 200,268 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/tuffy/bitstream-io"><img src="https://img.shields.io/badge/port%20of-bitstream--io-dea584?logo=rust&amp;logoColor=white" alt="port of: bitstream-io" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** each read and write gives exactly the value, the error and the bits left or written that a short
> definition over the list of bits says, and what was written reads back: every value in its width, unary codes, and
> whole bytes after padding. **Only tested, not proved:** that the port gives the same results as the Rust crate, in
> 200,268 cases, and the messages of the errors. **Missing:** signed values, the generic readers and writers over
> `io::Read` and `io::Write` (here a reader reads a `&[u8]` and a writer fills a `Vec<u8>`), values of other types
> than `u64`, `read_to`, `BitCounter`, `ByteReader`, Huffman trees and the rest listed [below](#what-is-missing).
> **Limits:** after a unary read that meets the end, the crate keeps the last byte in a state that the port does not
> have, and the tests stop there. It is as fast as the crate on whole bytes, and 1.0 to 2.6 times slower on the rest;
> see [Benchmarks](#benchmarks).

`bitstream-io` reads and writes values that aren't whole bytes: a 3-bit version, a flag, a 12-bit length, a unary
count, as in codecs and compressed formats. A `BitReader` takes bits from bytes and a `BitWriter` packs them into
bytes, in big endian (the highest bit of each byte first, as in MPEG and FLAC) or little endian (the lowest first, as
in DEFLATE). This port has the same reader and writer over a slice of bytes and a `Vec<u8>`. Its contracts speak of
the list of bits that a reader has left or a writer has written, so a proof of yours can say which bits a field is.

```rust
let mut w = BitWriter::endian(Vec::new(), Endianness::BigEndian);
w.write_var(3, 5)?;            // 101
w.write_bit(true)?;            // 1
w.write_var(12, 0xabc)?;       // 1010 1011 1100
w.write_unary0(4)?;            // 11110
w.byte_align()?;               // 0 bits up to the byte
w.write_bytes(b"hi")?;
let bytes = w.into_writer();   // ba bc f0 68 69

let mut r = BitReader::endian(&bytes, Endianness::BigEndian);
assert!(r.read_var(3)? == 5 && r.read_bit()? && r.read_var(12)? == 0xabc && r.read_unary0()? == 4);
r.byte_align();
let mut two = [0u8; 2];
r.read_bytes(&mut two)?;       // "hi"
assert!(r.read_bit() == Err(Error::UnexpectedEof));
```

| Claim | Basis |
|:--|:--|
| `read_bit`, `read_var`, `skip`, `read_unary0` and `read_unary1`, `read_bytes`, `byte_align` give exactly the value or error of the definition, and leave exactly its bits | **Proved**, for every input |
| `write_bit`, `write_var`, `write_unary0` and `write_unary1`, `write_bytes`, `byte_align` write exactly the bits of the definition, or refuse with its error and write nothing | **Proved** |
| `into_writer` gives the whole bytes written | **Proved** |
| A value written in `k` bits reads back in `k` bits, for every `k` up to 64; a unary code reads back; bytes written after padding read back | **Proved** |
| Nothing panics, every call ends, and no memory is read or written that shouldn't be | **Proved** |
| It gives the same results as the Rust crate, in 200,268 cases | **Tested** |
| The messages of the errors are the crate's | **Tested** in the example only |
| It is as fast as the Rust crate on whole bytes, and 1.0 to 2.6 times slower on the rest | **Measured**, on one machine |

## Features

- **Both endians**, for the bits of a byte and of a value.
- **Values of 0 to 64 bits**, with the crate's errors: too many bits for a `u64`, and a value too large for its bits.
- **Single bits, unary codes** with either stop bit, **skips**, **byte alignment** and **whole bytes**, aligned or not.
- **What is left after a read that fails** is the crate's, in both endians, and the contract says it.
- **The round trip is proved**, so a proof of yours that writes a header and reads it back needs no reasoning about
  shifts: the [example](example) has one.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be
done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/bitstream-io-rattle.git
cd bitstream-io-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt

# Compare the speed with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about 10 minutes here. This library's
own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bitstream_io_rattle")
local_path_override(module_name = "bitstream_io_rattle", path = "../bitstream-io-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bitstream_io_rattle//bitstream_io",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A reader is modelled as its
endianness and the list of bits it has left, each 0 or 1; a writer as its endianness and the list of bits written.
This is the core of the definition, from [`bitstream_io/specs/Lib.antt`](bitstream_io/specs/Lib.antt):

```
stream big bytes  = the 8 bits of each byte, the highest first if big, else the lowest first
bits_of big k v   = the k low bits of v, the highest first if big, else the lowest first
value big bits    = the number that the bits make, in the same order

read_var big k l  = ExcessiveBitsRead if k > 64; Ok 0 if k is 0; UnexpectedEof if l has fewer than k bits;
                    else Ok (value big (take k l)), and drop k l is left
unary s l         = Ok i when the first s in l is at i; ExcessiveValue for a run of 2 ^ 32 - 1 bits or more without s;
                    else UnexpectedEof
write_var k v     = ExcessiveBitsWritten if k > 64; ExcessiveValue if 0 < k and v ≥ 2 ^ k; else bits_of big k v
                    is written
padding w         = the 0 bits that fill the last byte begun
into_writer       = the bytes of the whole bytes written; the bits of a byte begun are lost
```

A read that fails keeps the bits of the byte begun, as the crate does, with two exceptions that the definition has
too: in big endian it keeps none when the bits wanted past them are whole bytes, and in little endian it keeps as many
0 bits then. The full text, in AnTT, is 86 lines. The round trip and the facts that the proofs share, in
[`bitstream_io/specs/RoundTrip.antt`](bitstream_io/specs/RoundTrip.antt), add 488.

```mermaid
flowchart LR
    src["<b>bitstream_io/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bitstream_io/specs</b><br/>the bits of a stream"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bitstream_io/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `BitReader::endian` | The bits of the bytes, in the endianness |
| `read_bit` | `Ok` of the first bit and the rest left, or `UnexpectedEof` with nothing left |
| `read_var` | `read_var big k l`, and `after_var big k l` left |
| `skip` | `Ok` with `drop k l` left, or `UnexpectedEof` with what the crate keeps |
| `read_unary0`, `read_unary1` | `unary s l`, and `after_unary s l` left |
| `read_bytes` | `Ok` with the bytes that the next `8 n` bits make, or `UnexpectedEof` with the buffer as it was |
| `byte_aligned`, `byte_align` | Whether the bits left are whole bytes; drops the bits of the byte begun |
| `BitWriter::endian` | The bits of the bytes given, in the endianness |
| `write_bit`, `write_var`, `write_unary0`, `write_unary1`, `write_bytes` | The bits of the definition after those written, or the error with nothing written |
| `byte_aligned`, `byte_align` | Whether whole bytes are written; writes `padding w` |
| `into_writer` | Bytes whose bits are the whole bytes written, `length w / 8` of them |

Nothing panics, and every call ends. [`bitstream_io/specs/RoundTrip.antt`](bitstream_io/specs/RoundTrip.antt) has the
laws for callers:

| Lemma | Says |
|:--|:--|
| `read-wrote_var` | For `k ≤ 64` and `v < 2 ^ k`, `read_var big k (bits_of big k v ++ r)` is `Ok v` and leaves `r` |
| `read-unary_bits` | `unary s (unary_bits s v ++ r)` is `Ok v` and leaves `r`, for `v < 2 ^ 32 - 1` |
| `whole-padded` | Bits written and then padded are whole bytes: `whole (w ++ padding w) ≡ w ++ padding w` |
| `pack-stream` | The bytes that the bits of bytes make are those bytes |
| `value-bits_of` | The `k` bits of `v < 2 ^ k` make `v`, in either endianness |
| `first-bits-big` | The first `r` bits of a byte `x`, big endian, make `x >> (8 - r)` |
| `first-bits-little` | The first `r` bits of a byte `x`, little endian, make `x & (2 ^ r - 1)` |
| `msb-split`, `lsb-split` | The bits of a number of `a + b` bits are its `a` bits and its `b` bits, in either order |

[`example`](example) has a function, `reads_back`, whose contract says that every value of 0 to 64 bits, written,
padded, turned into bytes and read again, comes back. Its proof cites `whole-padded` and `read-wrote_var`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`bitstream_io/src`](bitstream_io/src), and the definition above.
  The round trip is a check on the definition, and the 200,268 cases check it against the crate.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The time that a call takes depends on the data. A program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts | Definition, and laws for callers with their proofs | Proofs of the code |
|--:|--:|--:|--:|
| 381 | 81 | 574 | 850 |

Most of it went to what a reader has left after a read that fails, which the crate never documents. Probes of the
crate showed that it keeps the bits of the byte begun, except when the bits that it still wanted were whole bytes, and
that a skip of 64 bits or more fails a chunk of 64 at a time; the definition says the same, and the 200,268 cases
check it. The rest went to taking and putting as many bits of a byte as fit at once: lemmas that cut the bits of a
number in two and join them again, and answers that carry the value made so far.

## Design

**Reading.** A reader holds the bytes that are left and how many bits of the first are used. `take_part` takes as
many of the bits wanted as the byte begun has left, with a shift and a mask, and `take_bits` joins up to nine such
parts into a value of up to 64 bits; a single bit goes through `take_bit`. When no byte is begun, `read_bytes` copies
the bytes as they are. After a byte begun, it makes each byte of the rest of one byte and the start of the next, as
the crate shifts them. The crate keeps a queue of the bits of the byte begun and reads whole bytes from an `io::Read`
into it, eight at a time.

**Writing.** A writer holds the whole bytes written, a queue of up to seven bits and their count. `put_part` adds as
many bits as the byte begun has room for at once, and pushes the byte when it is full; `put_bits` makes a value of
such parts. `write_bytes` pushes each byte as it is when no byte is begun, and otherwise joins the queue with the start
of the byte and keeps the rest of it, as the crate does.

```mermaid
flowchart LR
    v["a value"] --> w["<b>BitWriter</b><br/>bits into a queue"]
    w -- "eight bits" --> b["bytes"]
    b --> r["<b>BitReader</b><br/>bits from a byte"]
    r --> back["the value"]
    w -- "too many bits, too large" --> err["an error, nothing written"]
    r -- "too few bits" --> err2["an error, what the crate keeps"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class w,r step
    class back done
    class err,err2 bad
```

## API

| Part | Available |
|:--|:--|
| `BitReader<'a>` over a `&'a [u8]` | `endian`, `read_bit`, `read_var` (a `u64` of 0 to 64 bits), `skip`, `read_unary0`, `read_unary1`, `read_bytes`, `byte_aligned`, `byte_align` |
| `BitWriter` into a `Vec<u8>` | `endian`, `write_bit`, `write_var`, `write_unary0`, `write_unary1`, `write_bytes`, `byte_aligned`, `byte_align`, `into_writer` |
| `Endianness` | `BigEndian`, `LittleEndian`, a value where the crate has a type parameter |
| `Error` | The crate's `io::Error`s, by kind and message: `UnexpectedEof`, `ExcessiveBitsRead`, `ExcessiveBitsWritten`, `ExcessiveValue` |

### What is missing

- Signed values: `read_signed_var`, `write_signed_var` and the `SignedInteger` types.
- The generic readers and writers over any `io::Read` and `io::Write`, and `seek_bits`, `position_in_bits` and
  `into_reader`. Here a reader reads a `&[u8]` and a writer fills a `Vec<u8>`.
- Values of every primitive type, with constant widths (`read::<N, T>`, `write::<N, T>`), and `read_to` and
  `write_from` of whole types.
- `BitCounter`, `BitRecorder`, `ByteReader`, `ByteWriter`, `read_huffman`, `write_huffman` and the `huffman` module.
- `read_unary` and `write_unary` with a const stop bit: here they are `read_unary0`, `read_unary1`, `write_unary0` and
  `write_unary1`, as in the crate's `BitRead2` and `BitWrite2`.

## Use it with an AI model

[`skills/bitstream-io-rattle`](skills/bitstream-io-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each
function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bitstream-io-rattle
/plugin install bitstream-io-rattle@bitstream-io-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bitstream-io-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write the header of my format, a 4-bit version, a flag and a 20-bit length, as bytes, read it back, and prove that
> every header that fits reads back as itself.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bitstream_io/src`](bitstream_io/src) | The code, with its contracts |
| [`bitstream_io/specs`](bitstream_io/specs) | The definition of the bits, and the laws for callers with their proofs |
| [`bitstream_io/proofs`](bitstream_io/proofs) | The proofs of the code |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 200,268 cases, and compares each with what the Rust crate 4.10.0 gave. 268 read and write
every width from 0 to 66 at its largest value and one more, in both endians. The other 200,000 are random: half are
readers over up to 12 bytes, of random bits, of zeros or of ones, with up to 12 reads of every kind, each answer
compared, failures included; half are writers with up to 12 writes of every kind, values that fit and values that
don't, and the bytes that `into_writer` gives. A reader's case stops after a unary read that meets the end, since the
crate then keeps the last byte in a state that the port does not have. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `take_bit` reads two bits in little endian, and moves to the next byte one bit early
- `take_bits` puts a bit one place too high in little endian
- `has` counts one bit fewer
- `fail` keeps a byte when none is begun
- `advance` keeps the place modulo 7
- `read_var` refuses 64 bits
- `skip` reads one chunk of 64 bits too many
- a unary read stops one bit early
- `read_bytes` forgets the byte begun
- a reader's `byte_align` keeps the byte begun
- `put_bit` puts little-endian bits from the top, and pushes a byte after seven bits
- `put_bits` skips the lowest little-endian bit
- `write_var` lets a value one bit too wide through
- a unary write writes a stop bit of 2
- `write_bytes` pushes a whole byte when one is begun
- `into_writer` adds the byte begun
- a reader reads little endian as big

When `take_bits` and `put_bits` came to take and put as many bits of a byte as fit at once, and `read_bytes` and
`write_bytes` to shift a byte at a time, these were planted in the new steps:

- `take_part` moves on by one bit whatever it took, and counts one bit fewer left in the byte begun
- `take_bits` puts little-endian parts at the place of their width, and reads a bit for a read of 0 bits
- `across` shifts the second byte one place too few in little endian
- `read_bytes` always fails after a byte begun
- `put_part` counts one bit fewer in the byte begun
- `put_bits` takes the big-endian part from the wrong place, and counts one bit more of room
- `put_across` keeps one bit too many of the byte in little endian
- `write_bytes` shifts when no byte is begun, and pushes as it is when one is

Each time the build stopped with a goal that was open or false for some value, and made no executable. Ten more were
refused only because a proof no longer fit the code, so they aren't counted: `take_bits` forgetting a bit in big
endian, `cut` testing the wrong remainder and leaving zeros in big endian, `last_byte` dropping a byte begun, a unary
read counting the stop bit, `read_bytes` taking seven bits a byte, `put_bits` writing big-endian bits one place low, a
unary write writing the stop bit first, a writer padding with 1 bits, and `write_bytes` writing seven bits; and two in
the new steps, `take_part` reading big-endian bits one place too far right and `read_bytes` moving on one byte too few
after a byte begun. Three harmless twins were accepted, as they should be: `has` adding in another order, `skip`
failing the rest of a long skip with `k % 32` bits for `k % 64`, which keeps the same bits since only the remainder by
8 matters, and `take_part` taking all the bits wanted also when they are just what the byte has left.

</details>

## Benchmarks

Nanoseconds per KiB of input or output, and the lower the better. `Rust` is `bitstream-io` 4.10.0 reading a `&[u8]`
and writing a `Vec<u8>`, compiled by rustc 1.97 with LTO. Rattle always assumes a processor with AVX2, and the last
column lets rustc assume it too. Each figure is the best of nine runs, each the best of nine, over 16 KiB.

| Call | Endian | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `read_var(1)` | big | 15,127 ns | 8,510 ns | 8,510 ns |
| `read_var(7)` | big | 5,009 ns | 2,298 ns | 2,298 ns |
| `read_var(32)` | big | 2,522 ns | 2,207 ns | 2,208 ns |
| `read_unary0` | big | 32,604 ns | 19,880 ns | 20,151 ns |
| `read_bytes`, aligned | big | 22.5 ns | 25.0 ns | 25.0 ns |
| `read_bytes`, after one bit | big | 114.3 ns | 110.0 ns | 75.6 ns |
| `write_var(7)` | big | 3,997 ns | 3,014 ns | 2,952 ns |
| `write_var(32)` | big | 1,818 ns | 1,611 ns | 1,646 ns |
| `read_var(1)` | little | 12,606 ns | 7,369 ns | 7,369 ns |
| `read_var(7)` | little | 5,072 ns | 1,983 ns | 1,982 ns |
| `read_var(32)` | little | 2,367 ns | 2,050 ns | 2,050 ns |
| `read_unary0` | little | 31,210 ns | 15,582 ns | 15,781 ns |
| `read_bytes`, aligned | little | 22.5 ns | 24.3 ns | 23.7 ns |
| `read_bytes`, after one bit | little | 113.7 ns | 102.5 ns | 74.3 ns |
| `write_var(7)` | little | 3,486 ns | 2,643 ns | 2,506 ns |
| `write_var(32)` | little | 1,693 ns | 1,357 ns | 1,436 ns |

Where this port is slower: almost everywhere, but by much less than before. Reads of 32 bits, writes of 32 bits and
whole bytes after a byte begun are 1.0 to 1.2 times slower, since the port now takes and puts as many bits of a byte as
fit at once, and shifts a byte at a time, as the crate does; with AVX2 the crate's shifted bytes get faster still, and
the port is 1.5 times slower there. Reads and writes of 7 bits are 1.3 to 2.6 times slower, single bits 1.7 to 1.8 and
unary codes 1.6 to 2.0, which still go a bit at a time. Whole bytes when no byte is begun are as fast as the crate,
within the noise, since both copy them. Against the port before this change, on the same machine in the same runs,
whole bytes after a byte begun are 170 times faster, reads and writes of 32 bits 3 to 4 times, reads of 7 bits 2
times, and the rest the same. The machine was otherwise idle while it ran.

## FAQ

**What is left after a read that fails?** The bits of the byte begun, as the crate keeps them, with the exceptions
that the definition and the [Formal verification](#formal-verification) section give. Code that goes on reading after
an error gets the crate's answers. Most code stops at the first error, and then this doesn't matter.

**Why does a read of 0 bits never fail?** The crate gives 0 for it, even at the end of the input, and so does the
port.

**Is it constant time?** No. The code branches on the bits of unary codes and on the length of the input. Don't use it
for secrets where the time can be measured.

**Which of the crate's advisories does this rule out?** RustSec lists none for `bitstream-io`.

## Security

Please report security bugs
[privately on GitHub](https://github.com/jiayaoqijia/bitstream-io-rattle/security/advisories/new) and not in a public
issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The interface is that of the Rust crate
[`bitstream-io`](https://github.com/tuffy/bitstream-io) by Brian Langenberger, under MIT or Apache-2.0, whose notices
are in [`licenses/bitstream-io`](licenses/bitstream-io). [THIRD_PARTY.md](THIRD_PARTY.md) has the details.
