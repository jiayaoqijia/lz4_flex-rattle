# Contributing

Please use [private reporting](SECURITY.md) for security concerns. For a public bug report, include the input bytes,
the output budget and the observed behavior. Identify the format rule and the exact revision you built.

1. Read [the specification](lz4_flex/specs/Lib.antt) and [the proof boundary](SOUNDNESS.md).
2. Add a comparison or malformed input case that reproduces the problem. Keep changes focused.
3. Preserve the guarantees, totality and caller domain. Supply any new loop invariants and lemmas.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux and include the full build status and both counts.
   A trial target is useful for debugging. Only a successful normal build checks the proofs.
5. For a performance change, run both benchmarks on the same host and report encoded sizes too.

Contributions must be compatible with GPL-3.0-only. Include attribution and licenses for any incorporated sources.
