# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

> [!IMPORTANT]
> **Only tested, not proved:** that the port gives the same results as the Rust crate (200,268 cases), and the
> messages of the errors. The contracts speak of the definition, not of the crate. **Missing:** signed values, the
> generic readers and writers over `io::Read` and `io::Write`, other types than `u64`, `read_to`, the counters and
> recorders, the byte readers and Huffman trees. **Neither proved nor tested:** anything about time, and what the
> crate does after a unary read that meets the end.

## What is proved

**A reader is its endianness and the list of bits it has left**, each 0 or 1: at first the eight bits of each byte,
the highest first in big endian and the lowest first in little endian. The contracts in
[`bitstream_io/src/lib.rt`](bitstream_io/src/lib.rt) say, for each read, exactly the value or the error that it gives
and exactly the bits that are left, in terms of the definition in
[`bitstream_io/specs/Lib.antt`](bitstream_io/specs/Lib.antt):

- `read_bit` gives the first bit and drops it, or `UnexpectedEof`.
- `read_var k` refuses more than 64 bits, gives 0 for 0 bits, and else the value of the next `k` bits, in the order of
  the endianness, or `UnexpectedEof` when there are fewer.
- `skip k` drops `k` bits, or fails as `read_var` does, in chunks of 64 bits when `k` is 64 or more, as the crate does.
- `read_unary0` and `read_unary1` give the number of bits before the first stop bit and drop the stop bit too; a run
  of `2 ^ 32 - 1` bits or more without it is `ExcessiveValue`, since the count is a `u32`.
- `read_bytes` fills the buffer with the bytes that the next bits make, or leaves it as it was and fails.
- `byte_aligned` says whether the bits left are whole bytes, and `byte_align` drops those of the byte begun.

After a read that fails, the bits left are those that the crate keeps: the bits of the byte begun, or none in big
endian and as many 0 bits in little endian when the bits that the read still wanted past them were whole bytes.

**A writer is its endianness and the list of bits written.** `write_bit`, `write_var`, `write_unary0`,
`write_unary1` and `write_bytes` append exactly their bits, or refuse with the crate's error and append nothing:
`write_var` refuses more than 64 bits and a value that doesn't fit its bits, and writes nothing for 0 bits.
`byte_align` appends the 0 bits that fill the byte begun. `into_writer` gives `length w / 8` bytes, whose bits are the
whole bytes of what was written; the bits of a byte begun are lost, as in the crate.

**Reading undoes writing**, in [`bitstream_io/specs/RoundTrip.antt`](bitstream_io/specs/RoundTrip.antt):

- `read-wrote_var`: for `k ≤ 64` and `v < 2 ^ k`, reading `k` bits from `bits_of big k v ++ r` gives `v` and leaves `r`.
- `read-unary_bits`: reading a unary code from `unary_bits s v ++ r` gives `v` and leaves `r`, for `v < 2 ^ 32 - 1`.
- `whole-padded`: what was written and then padded is whole bytes, so `into_writer` loses none of it.
- `pack-stream` and `pack-stream-take`: the bytes that the bits of bytes make are those bytes.
- `value-bits_of`: the `k` bits of `v < 2 ^ k` make `v`, in either endianness.
- `first-bits-big` and `first-bits-little`: the first `r` bits of a byte make the byte shifted right by `8 - r` in big
  endian, and its `r` low bits in little endian.

**They never panic, and always end.** Every index, every shift, every subtraction and every cast is proved to be in
range.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does it behave as the Rust crate does? | 200,268 cases give the same results. The contracts say nothing of the crate |
| What does the crate keep after a unary read that meets the end? | Nothing. The crate keeps the last byte in a queue where it counts as a byte begun; the port keeps the same bits, but its `byte_aligned`, `byte_align` and the reads after differ. The tests stop a case there |
| Is an error's message right? | The example prints three of them. No contract |
| Does the time depend on the data? | Yes: unary codes branch on each bit, and every read on the length left |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the bits.** It is 86 lines, and the round trip is proved about it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
