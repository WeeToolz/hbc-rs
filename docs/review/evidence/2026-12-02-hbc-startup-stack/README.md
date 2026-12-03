# HBC DOL startup stack

The user reported that HBC Reborn C starts on the physical Wii and HBC Rust
stays black. The exact failed instruction on the Wii is unknown.

The local C control DOL has SHA-256
`a32c35c20e2a18ba3004aefbcea9ac10af555f0d068241e9332d6840b28fe5f6`.
Its WiiPAX entry relocates the bootstrap to MEM2 and allocates a caller frame
before calling compiled code. See `wiipax/stub/crt0.s` in the local Reborn
checkout at `90025e8fe503`.

The old Rust DOL, SHA-256
`2330a88f2957af85577bfb489981561e32f622de846106ba3aa84cd90e80f488`,
set r1 to `0x81800000`. The compiled first function subtracted 48 from
r1 and stored its saved link register at r1 + 52. This made the store to
`0x81800004`, outside MEM1. The old DOL failed the caller frame byte check.

The new shared entry allocates 16 bytes before it calls `_start_rust` and
sets the initial back chain to zero. The same compiled store now targets
`0x817ffff4`, within MEM1. Rust keeps its direct startup path.

Dolphin 2609a launched the new SD package from the same C reference. The
debugger verified the loaded DOL entry bytes, then checked r1 at
`_start_rust` (`0x801589a8`). It read `0x817ffff0` and a zero back chain.
The Rust browser appeared after the debugger resumed execution.

- New DOL SHA-256:
  `83e48e3b85bcfa976b8aaf10a60c358a57de366b39cfff9cf1c755a534b073e9`.
- Runner: `tools/probe_hbc_reference_input_dolphin.py`, with the local C DOL,
  `--app-dir target/wii-sd/apps/hbc-rs --verify-app-entry --startup-runtime-entry 0x801589a8 --post-launch-seconds 8`.
- [Run record](result.json) and [first frame log](startup.log.txt).

This fixes the out-of-bounds startup store.

## Physical retest and loader argument comparison

The user reported that HBC Rust still did not start from its SD app folder and
that HBC Reborn C did start from its folder. After the retest, macOS read back
`apps/hbc-rs/boot.dol` with the new SHA-256 above. Both SD app DOLs matched their
local sources byte for byte. Both app metadata files request the same
`no_ios_reload` and `ahb_access` flags.

The C DOL has no `_arg` marker at entry + 4. In the prior Dolphin run, C
Reborn wrote the argument magic and a 26-byte command line pointer at
`0x8132fc00` when it launched the Rust DOL. Rust reads that block before
clearing BSS. A second Dolphin run used the same C loader, SD app path and
metadata. The only change to the Rust DOL was replacing the four marker bytes
at file offset `0x104` with zeros. The resulting SHA-256 was
`bb4c9e5b3fcb8a04caf7d20ab369ef5ded80e79508d34288876cc59bc1e118b8`.

The debugger saw a zeroed argument block, verified the same caller stack, and
the app queued its first framebuffer. Both variants work in Dolphin. A
physical comparison can now isolate the argument handoff from later startup.
The modified DOL ran only in a private Dolphin profile. The temporary
profile and modified DOL were removed after the run.

## System initialization checkpoint

The C Reborn loader started both packages again in Dolphin 2609a. The runner
verified the live DOL entry bytes and caller stack, stopped at `sys_init`
(`0x80111d00` in the matching ELF), and stopped again at its caller's return
address. Both runs queued a framebuffer and displayed the Rust browser.

| SD package | Loader argument block | Evidence |
| --- | --- | --- |
| HBC Rust | Magic set, command line at `0x8132fc00` | [Run](system-init-normal.json), [frame log](system-init-normal.log.txt), [browser](system-init-normal-app-after-load.png) |
| HBC Rust No Args | Marker and argument block are zero | [Run](system-init-no-argv.json), [frame log](system-init-no-argv.log.txt), [browser](system-init-no-argv-app-after-load.png) |

Build the comparison archive with `python3 tools/package-wii.py --no-loader-arguments`.
The normal and comparison DOLs differ only at offsets `0x104` through `0x107`.
For this build, use the existing runner with `--verify-app-entry`,
`--startup-runtime-entry 0x801589a8`, `--system-init-entry 0x80111d00` and
`--post-launch-seconds 8`. Get fresh symbol addresses from the matching ELF
if you rebuild the DOL. The physical Wii result is pending.

The comparison package was copied to the WII SD card at
`apps/hbc-rs-no-argv/boot.dol`. A readback matched the comparison SHA-256.
The normal Rust and C control DOLs also matched their recorded hashes.
