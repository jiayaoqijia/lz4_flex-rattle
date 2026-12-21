# Sources and licenses

This project’s code and proofs are licensed under [GPL-3.0-only](LICENSE).

## Format

The reference is the [LZ4 Block Format](https://github.com/lz4/lz4/blob/dbf3c319f9f8afafc1ce69c56ba5f5040aef04d4/doc/lz4_Block_format.md)
by Yann Collet. The [specification](lz4_flex/specs/Lib.antt) expresses its sequence grammar as functions on lists.
The encoder has its own match selection policy.

## Rust API and comparison

The comparison and benchmark programs use [lz4_flex 0.14.2](https://docs.rs/lz4_flex/0.14.2/lz4_flex/block/).
The project [PSeitz/lz4_flex](https://github.com/PSeitz/lz4_flex) is copyright 2020 Pascal Seitz and
distributed under the [MIT license](licenses/LICENSE-lz4_flex). Those programs use the safe block API with
checked decoding. The crate archive has SHA-256
`f56455fff36934a9500d69062aec1c77037179b6f0669e4d5d6b72b84722d6a3`.

## Tools and related work

[Rattle](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) and AnTT are separate
Apache-2.0 dependencies. The executables link Rattle's standard library.
The repository layout and approach to reasoning about overlapping copies draw on the GPL-3.0-only
[snap-rattle](https://github.com/jiayaoqijia/snap-rattle/tree/a366f9a111a348e93a9a701949a470c2b1db3fed) project.
