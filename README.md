<p align="center"><img src="docs/logo.svg" width="112" alt="Two bytes copied forward" /></p>

<h1 align="center">lz4_flex-rattle</h1>

<p align="center">
  <strong>Raw LZ4 blocks with a machine-checked round trip</strong><br />
  The block API of <a href="https://docs.rs/lz4_flex/0.14.2/lz4_flex/block/">lz4_flex 0.14.2</a>
  in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/round%20trip-proved-18634b" alt="Round trip proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/blocks%20each%20way-4472-255da3" alt="4,472 blocks each way" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a> · <a href="#ai-skill">AI skill</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

A copy can read bytes it just wrote. For example, start with `ab` and copy six bytes from two positions back.
The output grows to `abababab`. The decoder checks the distance before copying and the output limit before
extending a run. The encoder checks each candidate against the original bytes.

```rust
use lz4_flex::block::{compress, decompress};

let line = b"red blue red blue red blue red blue green";
let packed = compress(line);
assert!(decompress(&packed, line.len()).unwrap().as_slice() == line);
```

The [example](example/src/main.rt) takes 41 bytes to 19 and back. Its caller contract proves the same round trip
for every input, regardless of the encoded size.

## Features

- Compress one independent block and decode with a caller-supplied upper bound.
- Decode overlapping copies, long literal runs and matches through distance 65,535.
- Reject impossible offsets, incomplete lengths, truncated literals and output above the bound.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. Follow the
[Rattle build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md)
for prerequisites. If that exact compiler is already built, start with the second clone in its parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/lz4_flex-rattle.git
cd lz4_flex-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- write ../vectors/rust.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/rust.bin" "$PWD/tests/vectors/rattle.bin"
(cd tests/oracle && cargo run --release -- read ../vectors/rattle.bin)
```

Both readers should report `4472 passed, 0 failed`. The last command checks the blocks emitted by Rattle.
The [skill](skills/lz4_flex-rattle/SKILL.md) shows how to use the module from another project.

## Formal verification

The [definition](lz4_flex/specs/Lib.antt) reads tokens, literal bytes, distances and lengths as lists of natural
numbers. The implementation works with slices, a growing output buffer and a table of candidate positions.
The contracts connect the two. A successful `bazel build //...` checks those contracts and the caller example.

```mermaid
flowchart LR
    src["Original bytes"] --> c["compress"]
    c --> code["Raw block"]
    code --> ref["Block definition"]
    code --> d["decompress"]
    ref --> same["Original bytes"]
    d --> same
    budget["Limit ≥ input length"] --> d
    budget --> ref
    classDef result fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class same result
```

### What is proved

| Claim | Evidence |
|---|---|
| Decoding succeeds exactly when the definition gives bytes. The result agrees byte for byte and fits the limit. | The two decoder clauses and totality |
| The encoder always emits a block that decodes to its input for a sufficient output limit. | `Encodes` and the [composition lemmas](lz4_flex/specs/Lemmas.antt) |
| Neither function panics on malformed byte input under the execution model. | Total functions without input preconditions |
| Rust can read this encoder's output and conversely. | Tested on [4,472 inputs](#tests) in each direction |
| The formal definition matches the intended format. | Review against the [LZ4 block specification](https://github.com/lz4/lz4/blob/dbf3c319f9f8afafc1ce69c56ba5f5040aef04d4/doc/lz4_Block_format.md) |

### What the proofs rest on

The checker relies on the formal definition and toolchain. Resource exhaustion can still terminate execution.
Read [SOUNDNESS.md](SOUNDNESS.md) for the trust assumptions and the handling of noncanonical endings.

## Design

```mermaid
flowchart TD
    a["Read one token"] --> b["Decode the literal length"]
    b --> c["Append that many input bytes"]
    c --> d{"End of input?"}
    d -->|Yes| e["Return the output"]
    d -->|No| f["Read the distance and match length"]
    f --> g["Copy forward from earlier output"]
    g --> a
```

A length nibble of 15 introduces extra bytes. Add each byte until one is below 255. Even when the remainder
is zero the encoder writes that last byte. The match length starts at four.

The compressor indexes 4,096 positions by the first byte and four bits of the next. It checks the bytes before
emitting a match. A collision can cost a compression opportunity. The proof works for every choice of candidate.

## API

| Call | Result |
|---|---|
| `compress(input)` | A `Vec<u8>` holding a single raw block |
| `decompress(input, min_uncompressed_size)` | `Result<Vec<u8>, DecompressError>`. The second argument is the maximum permitted output length. |

Both calls are available at the crate root and under `block`. Keep the block boundary and the expected length
separately. An empty input compresses to one zero byte. An empty compressed slice is invalid.

### What is missing

No frames, dictionaries, size prefixes, in-place APIs or stream adapters. The error variants differ from
the Rust crate. The encoder chooses its own matches. The decoder accepts short final literals and matches near
the end, so it cannot serve as a strict format validator. There is no proof of speed, ratio or error classification.

## Tests

The [Rust oracle](tests/oracle/src/main.rs) writes literal data and compressed blocks for eight data patterns
at each length from 0 through 550, plus eight larger lengths through 131,072. The patterns include constant data,
periods, repeated halves and deterministic pseudorandom bytes.

The [Rattle reader](tests/vector_test/src/main.rs) decodes each block, checks a one-byte-short output budget
for nonempty inputs and tries its own round trip. It writes its own blocks back for the Rust reader.
All 4,472 cases passed in each direction. Separate assertions cover truncated data, invalid offsets, an unused
final nibble, overlap and distance 65,535.

### Planted bugs

Seven separate changes left return goals open. The builds rejected a continuation threshold of 254, rejection
of a length exactly at the budget, an offset high byte multiplied by 255, a check that rejects distance one
instead of zero, a literal nibble scaled by 15, a low distance byte taken modulo 255 and a length remainder taken
modulo 254. An eighth edit copied from position zero. It broke a loop invariant and is excluded from the seven.

## Benchmarks

The [shared program](bench/src/times.rs) takes the fastest of nine batches of 64 calls on 65,536-byte inputs.
Times in nanoseconds include allocation. Each decoder reads its own encoder’s output. Measurements used an
Intel Xeon at 2.20 GHz on x86-64 Linux and Rust 1.97.1.

| Input | Operation | Rattle | Rust | Rust with AVX2 |
|---|---|---:|---:|---:|
| Periodic | Compress | 31,827 | 8,196 | 6,756 |
| Periodic | Decompress | 52,072 | 14,174 | 16,055 |
| Noise | Compress | 415,381 | 11,684 | 12,260 |
| Noise | Decompress | 2,258 | 3,512 | 3,460 |
| Zeros | Compress | 31,879 | 8,067 | 6,618 |
| Zeros | Decompress | 108,378 | 2,704 | 2,716 |

The periodic input took 286 bytes with Rattle and 293 with Rust. Zeros took 267 and 268 bytes respectively.
Noise expanded to 65,794 bytes in both. Rattle spends time probing for matches on noise and copying repeated
bytes one by one on zeros.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## AI skill

The [skill](skills/lz4_flex-rattle/SKILL.md) explains setup and the caller proof. Copy its directory into
`~/.claude/skills` for personal use. The [plugin manifest](.claude-plugin/plugin.json) exposes it to Claude Code.

## Security

See [SECURITY.md](SECURITY.md) for resource limits and private reporting. Keep the output budget independent
of any untrusted length field.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for review and test requirements.

## License and credits

[GPL-3.0-only](LICENSE). See [THIRD_PARTY.md](THIRD_PARTY.md) for the format, the Rust crate and other sources.
