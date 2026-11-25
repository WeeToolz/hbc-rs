# HBCF compressed download failure in Dolphin

The release DOL reached the HBCF test on 2026-11-25. The test used the
Mac interface `192.168.1.52`, a private NAND copy, and a private SD image copy.
The listener readiness check and HBCF setup passed.

Before the failure, the test confirmed the non-catalog app-data write delayed
the app refresh, and raw downloads matched both the raw upload and the framed
upload. The compressed framed download failed: its 57-byte zlib stream did not
decode to the advertised 4,498-byte frame. Its Adler checksum matched the
expected input, but the DEFLATE codes were invalid. The test therefore did not
reach its final listing and cleanup assertions.

The tested DOL SHA-256 is:

`ca8946cfe5298af07af2d7b9c481ee2a1ed29d576d21204566f72725f2c798d4`

`result.json` contains the failure and captured compressed bytes. The matched
C control passes the same HBCF test, including compressed download and the
quiet-timer assertion; see [C control evidence](../reborn-devfile-compressed-control-c-dolphin-2026-11-25/README.md).
`process.log` is the raw Dolphin process log copied without modification. The
full Rust private profile remains at `/private/tmp/reborn-devfile-debounce-rust-dolphin-2026-11-25-r3/`.
The production compression gap is still open; this run does not prove HBCF
parity.
