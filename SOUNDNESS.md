# What the proof establishes

The functions in [lib.rt](lz4_flex/src/lib.rt) are total under Rattle’s execution model on x86-64 Linux.
They accept arbitrary byte slices and take no precondition on compressed data. The
[formal specification](lz4_flex/specs/Lib.antt) defines the meaning of a raw block with an output limit.
The proof connects the functions to this definition. It takes human review to compare the definition with
[the block format](https://github.com/lz4/lz4/blob/dbf3c319f9f8afafc1ce69c56ba5f5040aef04d4/doc/lz4_Block_format.md).

## Decoding

Given a compressed byte list and an upper bound, the specification returns a list of bytes or no result.

* The high nibble gives the literal length and the low nibble gives the match length minus four. A nibble of
  15 consumes extension bytes through the first byte below 255. The mathematical sums must fit the remaining budget.
* Every literal must be present. After the literals, exhaustion of the input means the sequence is final.
  The unused low nibble of that token has no effect.
* Otherwise a little-endian, two-byte distance must refer to an earlier byte in the output. It cannot be zero.
  A match appends one byte at a time from that distance back. Newly appended bytes can be read by the same match.
* The next token follows the match. A block must have a final sequence. A zero token alone represents empty output.

The public success clause fixes the entire output and bounds its length. The failure clause states that the
mathematical function also has no result. Together with totality they cover both directions, including insufficient
output space. There is no claim about which error variant an invalid request returns.

The decoder accepts short final runs and late matches. The format requires writers to preserve at least five
literal bytes after the last match and start it at least twelve bytes before the end. The encoder checks those
distances. The decoder does not enforce those two restrictions on other writers.

## Encoding

For every input and every output bound at least its length, the encoder’s `Encodes` clause says that the block
definition returns exactly that input. The [example](example/src/main.rt) combines this with both decoder clauses
to prove a property of the actual call pair.

The [loop invariants](lz4_flex/proofs/Invariants.antt) and [lemmas](lz4_flex/specs/Lemmas.antt) make the argument
independent of the hash table. A match candidate has to refer backwards at most 65,535 bytes. Byte comparisons
establish the copy equation on the input prefix. The `Prefix` predicate quantifies over every possible valid
continuation from that history. The `add-match` lemma extends a prefix by one sequence and `finish` closes
it with the remaining literals. Each step consumes a token, so the input length supplies enough fuel.

## Limits and trust

The contracts do not specify a compression ratio, choice of matches, byte equality with any other writer, exact
error variants or agreement with a Rust implementation on malformed data. The driver and timing programs run
tests. Their test coverage and the correctness of Cargo binaries are outside the functional proofs.

The proof relies on the specification, Rattle’s translation, the AnTT checker, the standard library, the build
system and caches, and the x86-64 machine model. See the
[toolchain threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
Resource exhaustion can terminate a run. The limit constrains the length of decoded bytes. It does not bound
allocation capacity, total process memory or elapsed time.

Run the [quickstart](README.md#quickstart) with an empty output base and disk cache for a fresh check.
Only exit status zero from `bazel build //...` gives a verdict. No project target bypasses the proof checker.
