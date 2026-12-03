# Wiiload argument read and decoded length check

Reborn reads the argument bytes after a complete zlib stream and checks the
decoded length after that read. The previous Rust receiver reported
`uncompress` as soon as it found that the decoded payload was too short.
This hid an interrupted argument read.

Rust now reads the declared argument bytes before it reports a decoded
length mismatch for a complete zlib stream. Both cases reject the upload.
The receive and decode limits still apply.

The existing `tools/test_remote_input_dolphin.py --wiiload-receive-results`
case ran in Dolphin 2609a with one core and a private copy of the same NAND
for each build. Its new fixture sends a complete zlib stream that expands
to 64 bytes. The header declares 65 decoded bytes and two argument bytes.

| Input | Reborn C | Previous Rust | Revised Rust |
| --- | --- | --- | --- |
| Interrupted raw body | `receive` | `receive` | `receive` |
| Invalid zlib data | `uncompress` | `uncompress` | `uncompress` |
| Complete zlib stream, one of two argument bytes | `receive` | `uncompress` | `receive` |
| Complete zlib stream, both argument bytes | `uncompress` | Run stopped at the failed case | `uncompress` |

The runner checked each HBCS sequence number, the result and error fields,
the exact English error text, and the presence of a valid result age.
The previous Rust DOL was the `962a25f` console audio DMA build. The
revised DOL also passed 506 host tests, host Clippy, and Wii-target Clippy.
Physical Wii startup and successful executable handoff reporting are open.

[Reborn C](c.json) · [Previous Rust](previous-rust.json) · [Revised Rust](rust.json)
