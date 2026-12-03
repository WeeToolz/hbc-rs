# Wii video interface startup parity

Reborn C at `90025e8fe503` sets `viWidth` to 672 and centers that width in
`gfx_init_video`. The previous Rust build used the same width but left the
preferred mode's horizontal origin at 40. The centered origin is 24.
Rust now uses that origin and applies the same vertical centering rule
for preferred PAL scale and 480-line modes. Host tests cover the geometry
for both scan types and the supported TV standards.

Reborn C calls `VIDEO_SetBlack(FALSE)` after two completed GX clear copies.
Rust now enables scanout at that same stage in the normal build.
The diagnostic build keeps its CPU framebuffer visible until it checks
the rendered frame.

Dolphin 2609a started the normal and diagnostic Rust DOLs through the
known Reborn C loader in separate private SD profiles with 4:3 and single
core enabled. It verified each loaded entry at `0x80004000`. Both runs
reported a 672×480 scanout at (24, 0) and drew the browser. The normal
build enabled scanout after the second clear and before the first
browser frame. The diagnostic capture shows the GX test square.

| App | DOL SHA-256 | Evidence |
| --- | --- | --- |
| HBC Rust | `5eba2c375c25c60e08420e542a088b615d96d81a73491fcfe0121165e5735cee` | [Run](result.json), [stage log](first-frame.log.txt), [browser](dolphin-20261203-115604-665542016514125.png) |
| HBC Rust Diagnostic | `ecb21f75602eef2d1f1c7239fdb99df7e86af61bf4a912f18ae9afcba6ebd820` | [Run](diagnostic/result.json), [stage log](diagnostic/first-frame.log.txt) |

Repeat with `tools/probe_hbc_reference_input_dolphin.py` and the Reborn C
image identified in the run records. Supply `--verify-app-entry --wii-4-3
--single-core` and use
`--app-dir target/wii-sd/apps/hbc-rs --post-launch-seconds 9` for the normal
build or `--app-dir target/wii-diagnostic-sd/apps/hbc-rs-diagnostic
--post-launch-seconds 16` for diagnostics. Use a fresh output directory.

The Wii build and SD package verification passed for both variants with
SDK `6e2edbe0`. All 504 host tests passed. Host and Wii-target Clippy
passed with warnings denied. The changed Rust files passed the format
check. The whole repository format check reported existing differences
in `src/lib.rs` and `src/platform/diagnostics.rs`.

The SD card was absent. Startup and video output on the physical Wii
remain open.
