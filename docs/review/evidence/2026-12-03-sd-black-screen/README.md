# Wii black screen and Reborn startup comparison

The user reported that HBC Rust still shows a black screen on the Wii after
the Dec 3 SD update. The card copy matched the local 2,665,152-byte
`hbc-rs-current.dol`, SHA-256
`254a508024c253182f511e54ad71e2c1b72ed30ee5c9d9571b7b628c02a29798`.
The same Wii previously displayed the local Reborn C build. The card was
absent during this review. The failing launch has no recorded startup label.
The [earlier stack check](../2026-12-02-hbc-startup-stack/README.md)
covers the normal and no-argument variants. An [earlier card check](../2026-12-02-hbc-launch-control/README.md)
reported a FAT cross-link under NOT64. The current test did not use that
physical filesystem, so it cannot establish whether the cross-link affects
the Wii load.

## Exact Rust DOL through Reborn C in Dolphin

Dolphin 2609a used 4:3 and single core mode. The existing
`tools/probe_hbc_reference_input_dolphin.py` runner used a private folder-sync
SD card, with the exact Rust DOL and the normal HBC Rust metadata in
`apps/hbc-rs`. It started the C control DOL with SHA-256
`a32c35c20e2a18ba3004aefbcea9ac10af555f0d068241e9332d6840b28fe5f6`.

Dolphin GDB reached the Rust entry at `0x80004000` and matched the entry bytes
outside the loader arguments. At `_start_rust` the stack was `0x817ffff0`
with a zero back chain. Rust reached `main` with one sheltered argument.
`sys_init` returned, GX completed the first browser copy, and VI displayed
the Rust browser. This verifies the handoff and first frame in Dolphin.
It leaves the physical SD read, CPU state, and GX/VI state open.

Repeat with `--image` set to the C control, `--app-dir` set to a private
copy of the Rust app folder, and a fresh `--output` directory. Use
`--verify-app-entry --startup-runtime-entry 0x80162044
--startup-main-entry 0x800073dc --system-init-entry 0x80119680
--post-launch-seconds 8 --wii-4-3 --single-core` for this exact ELF.

[Run record](result.json) · [First frame log](first-frame.log.txt) ·
[Browser capture](browser-after-load.png)

## Startup differences to isolate on Wii

| Stage | Local Reborn C | Rust |
| --- | --- | --- |
| DOL entry | `wiipax/stub/crt0.s` relocates the bootstrap to MEM2, then initializes CPU and cache state. | `ogc-sys::_start` preserves the loader's address mappings, enables floating point, and sets the MEM1 stack. `_start_rust` shelters arguments and clears BSS. |
| Before GX setup | `gfx_init_video` selects the cleared XFB and waits four retraces before `gfx_init` starts GX. | `platform::video::initialize` clears the XFB, initializes GX, then selects the XFB and waits four retraces. |
| First GX completion | `gfx_init` waits for draw completion after setup, then waits again after each of two display copies. | `ogc_gx::initialize_display` queues the first copy before its first bounded completion wait. |
| First visible frame | C enables VI output after the initial clear copies. | Rust enables VI output after it renders and copies the first scene. |

An [earlier Wii diagnostic](../../hbc-startup-rendering-2026-10-07.md)
reached `GX FIRST CLEAR QUEUED` and reported `GX FIRST CLEAR TIMEOUT`.
The earlier result applies to that build and launch. For the current failure,
capture the last stage on the same Wii and through the same SD loader. If
startup reaches GX, separate setup completion from copy completion. A setup
completion with a later copy timeout narrows the fault to the copy path. A
setup timeout requires checking command processing and PE finish delivery.
Keep the existing bounded waits. The latest Wii failure remains open.
