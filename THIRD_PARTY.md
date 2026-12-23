# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `bitstream-io`

Copyright (c) Brian Langenberger, and the authors of [tuffy/bitstream-io](https://github.com/tuffy/bitstream-io),
under the [MIT](licenses/bitstream-io/LICENSE-MIT) or the [Apache 2.0](licenses/bitstream-io/LICENSE-APACHE) license.

| Files | Follow |
|:--|:--|
| `bitstream_io/src/lib.rt` | The interface of version 4.10.0: `BitReader` and `BitWriter` with `endian`, `read_bit`, `read_var`, `skip`, `read_unary0`, `read_unary1`, `read_bytes`, `byte_aligned`, `byte_align`, `write_bit`, `write_var`, `write_unary0`, `write_unary1`, `write_bytes` and `into_writer`; the order of the bits in both endians; the errors with their kinds and messages; and what a reader keeps after a read that fails |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Rattle's zlib example

The definitions `lsb` and `msb` in `bitstream_io/specs/Lib.antt`, the bits of a value lowest or highest first, are
those of `examples/zlib/format/specs/Bits.antt` in [Rattle](https://github.com/anthropics/rattle), under the Apache
License 2.0.

## Proofs and files from other ports

The shape of `tests/vector_test`, `bench`, `example` and the documents, and the script of the planted bugs, are
adapted from [base62-rattle](https://github.com/jiayaoqijia/base62-rattle) and
[data-encoding-rattle](https://github.com/jiayaoqijia/data-encoding-rattle). They are under the same license and have
the same authors.

## The definition

`bitstream_io/specs/Lib.antt` follows the crate for the order of the bits, the errors and what a read that fails
keeps, which were found by running the crate. It copies no text from it.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
