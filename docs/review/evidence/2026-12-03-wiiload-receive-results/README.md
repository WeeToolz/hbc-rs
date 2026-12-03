# Wiiload TCP receive results

Reborn C reports an error through HBCS when it accepts a Wiiload header but
cannot read or decompress the body. The previous Rust receiver closed the
connection and resumed listening. It left the last upload result in HBCS.

The Rust receiver now publishes the failure in the existing upload record.
An interrupted read reports `receive`, invalid compressed data reports
`uncompress`, and an allocation failure reports `out_of_memory`. A
failed upload consumes any pending HBCA metadata. A short or rejected
header and an intentional receiver stop do not publish a result. The
main loop and the receiver update the completion sequence with interrupts
masked on the Wii's single core.

Repeat with `tools/test_remote_input_dolphin.py --wiiload-receive-results`
and the emulator and NAND options from the
[upload completion runs](../2026-12-03-wiiload-results/README.md). Use a
new output directory for each build. The runner sends the same two
transfers to both builds. The first closes the connection before the
declared body ends. The second sends a full body with invalid zlib bytes.
Both report `receive` at sequence 1 and `uncompress` at sequence 2. Both
return the same English error text and a valid result age. The second
result also shows that the listener accepted another transfer after the
first failure.

The Rust `--wiiload-eof` run also verified listener recovery after five
interruptions. They cover the header, data, and arguments in the existing
raw and compressed fixtures. One C run returned both expected results
but needed forced shutdown. Another timed out before the listener was
ready. The retained C run passed and shut down normally.

Allocation failure and physical Wii behavior remain unverified. The
successful executable handoff result is tracked separately. The
[argument read comparison](../2026-12-03-wiiload-argument-order/README.md)
covers a valid zlib stream with a shorter decoded payload.

[Reborn C](c.json) · [Rust](rust.json) · [Listener recovery](listener-recovery.log.txt)
