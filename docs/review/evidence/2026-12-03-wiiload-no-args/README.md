# Wiiload executable launch with no arguments

Reborn C applies an argument record only when the upload includes argument
bytes. The previous Rust build rejected a zero-length block in
`stage_launch` because it required a trailing NUL. Rust now accepts the
empty block and skips the argument memory check and argument record patch.
The length and terminator checks still apply to nonempty blocks.

`tools/test_remote_input_dolphin.py --wiiload-no-args` ran in Dolphin 2609a
with one core and a private copy of the same NAND for each parent build.
Use the previous Rust build (`cfb42e0`, `target/hbc-rs-upload-order.dol`) as
`--app-dol` in all three runs. Set `--dol` to the local Reborn C control,
the previous Rust build, or the revised Rust build
(`target/hbc-rs-upload-launch.dol`). The runner sends the same uncompressed
DOL with a zero argument length in its Wiiload v0.5 header. It checks for
a new video startup log from the child.

| Parent | Child started | HBCS outcome seen before listener shutdown |
| --- | --- | --- |
| Reborn C | Yes | No result observed |
| Previous Rust | No | `error` / `not_wii_app`, invalid argument terminator |
| Revised Rust | Yes | No result observed |

Successful handoff reporting still needs a separate check. The C source
records `launched` after it relocates the executable, but the poll did not
capture that record before the C listener closed. The physical Wii
SD startup failure remains open.

Host tests (506), host Clippy, and Wii Clippy passed.

[Reborn C](c.json) · [Previous Rust](previous-rust.json) · [Revised Rust](rust.json)
· [Startup log lines](startup-markers.log.txt)
