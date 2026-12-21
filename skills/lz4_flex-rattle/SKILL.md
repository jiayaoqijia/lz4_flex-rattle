---
name: lz4_flex-rattle
description: Use lz4_flex-rattle for independent raw LZ4 blocks in Rattle, bounded decompression, overlap semantics and proofs that a block round trip preserves the input.
license: GPL-3.0-only
---

# Working with raw LZ4 blocks

Clone this module beside the caller and Rattle at `3237c1496`. Add missing entries to the caller’s MODULE.bazel.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")
bazel_dep(name = "lz4_flex_rattle")
local_path_override(module_name = "lz4_flex_rattle", path = "../lz4_flex-rattle")
```

Add `"@lz4_flex_rattle//lz4_flex"` and `"@rattle//library/std"` to the binary's dependencies.
Import `lz4_flex::block::{compress, decompress}`. Give `decompress` an independently chosen upper bound.
Use the original length for a round trip. Handle errors for arbitrary compressed input.

Read [the caller](../../example/src/main.rt). Apply the encoder’s `Encodes` guarantee at the selected limit.
The success clause fixes the returned bytes. The failure clause rules out an error for that encoded input.
For a partial output history, use `Prefix` from [the specification](../../lz4_flex/specs/Lib.antt).

A frame, size-prefixed buffer or external dictionary requires a separate layer. Keep raw block boundaries intact.
Run the [quickstart](../../README.md#quickstart) on x86-64 Linux after any change. AnTT checks the match loop,
length extensions and sequence composition. Recheck both directions against the Rust crate.
