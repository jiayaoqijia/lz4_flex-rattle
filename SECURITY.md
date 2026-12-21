# Security

This is unaudited research software. Keep it out of production. Only the latest commit on `main` receives fixes.

## Reporting

Please use [private vulnerability reporting](https://github.com/jiayaoqijia/lz4_flex-rattle/security/advisories/new).
Include a minimal block in hexadecimal, the output limit, the commit and the build command. Omit confidential data.
Report an out-of-bounds access, an incorrect contract or a discrepancy with the stated format.

## Resource limits

Set an output limit independently of the sender. A short match code can expand into many bytes. The limit bounds
the returned data, while allocation capacity, input size, temporary storage and running time need separate budgets.
An allocation failure can terminate execution. Limit total output across blocks as well as each individual block.

Raw blocks carry neither a checksum nor authentication. A successful decode cannot tell you whether the input was
modified. This library accepts some noncanonical endings, as explained in [SOUNDNESS.md](SOUNDNESS.md).
