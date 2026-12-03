# Diagnostic SD launch after the Wii black screen

The physical Wii showed a black screen with the Dec 3 SD build
(`254a508024c253182f511e54ad71e2c1b72ed30ee5c9d9571b7b628c02a29798`).
The later [GX startup order build](../2026-12-03-gx-startup-order/README.md)
still needs a Wii run. The SD card was absent during this check.

## DOL header comparison

| DOL | Entry address | Entry file offset | Entry + 4 bytes | BSS address and length |
| --- | --- | --- | --- | --- |
| Working Reborn C control | `0x80004000` | `0x240` | `60634000` | zero |
| Rust DOL that stayed black | `0x80004000` | `0x100` | `5f617267` | `0x8028e9c0 + 0x35e0cc` |
| Rust with GX startup order change | `0x80004000` | `0x100` | `5f617267` | `0x8028d940 + 0x35e08c` |

Each entry maps to its text section, and all loadable sections fit in their
files. Reborn C puts a separate section at file offset `0x100`, then loads the
WiiPAX bootstrap from `0x240`. Rust puts the direct entry at `0x100` and
advertises the loader argument block with `_arg`. The C loader followed the
Rust header and reached the expected entry bytes in Dolphin.

## Diagnostic verification

Built HBC at `23551fd` with SDK `6e2edbe0` and the existing
`startup-diagnostics` feature. Wii Clippy with warnings denied passed.
The [documented build and packaging tools](../../../startup-diagnostics.md)
produced `target/hbc-rs-wii-diagnostic.zip`, with the app
**HBC Rust Diagnostic** at `apps/hbc-rs-diagnostic/boot.dol`. Its DOL SHA-256
is `80b8b50b4b3acf8f27cf5a7d1eb8af303731d9fd4d709e004a0416792595b31a`.

Use the same C control image as in the GX startup order run. Run
`tools/probe_hbc_reference_input_dolphin.py` with
`--app-dir target/wii-diagnostic-sd/apps/hbc-rs-diagnostic
--verify-app-entry --post-launch-seconds 16 --wii-4-3 --single-core`.
Dolphin 2609a verified the loaded DOL entry at `0x80004000`, then exited
with code 0. The log shows GX setup completion before both completed clears.
The final capture shows the browser and the white square from the GX test.

On Wii, record the last label or whether the diagnostic also stays black.
The diagnostic uses a CPU framebuffer before normal browser scanout, so a
label can distinguish an early GX timeout from a later display failure.
If no label appears, the first diagnostic framebuffer remains unconfirmed.

[Run record](result.json) · [First frame log](first-frame.log.txt) ·
[Browser capture](dolphin-20261203-105301-661759736442166.png)
