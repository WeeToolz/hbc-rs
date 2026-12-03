# HBC Rust launch control and Wii card check

The user reported a black screen on physical Wii after launch through
Priiloader and USB Loader. The first failed startup stage is unknown.

The existing `tools/probe_hbc_reference_input_dolphin.py` runner launched the
same HBC Rust DOL from a private emulated SD card through C HBC Reborn in
Dolphin 2609a. It used `--app-dir target/wii-sd/apps/hbc-rs --verify-app-entry
--post-launch-seconds 12`. The debugger reached entry 0x80004000 and verified
the entry bytes outside the loader argument area. The Rust app logged its
first framebuffer for scanout and displayed its browser.

- C HBC Reborn DOL SHA-256: `a32c35c20e2a18ba3004aefbcea9ac10af555f0d068241e9332d6840b28fe5f6`
- HBC Rust DOL SHA-256: `2330a88f2957af85577bfb489981561e32f622de846106ba3aa84cd90e80f488`
- [Browser after launch](after-load.png)
- [First-frame log](startup.log.txt)

The external WII card contains one FAT32 filesystem on the whole device
without a partition table. Both files under `apps/hbc-rs` matched the packaged
files byte for byte. The DOL's section ranges and entry point were valid.
The read-only macOS filesystem check reported `/NOT64/ROMS starts with
cross-linked cluster (419978)` and exited with code 206. The card was remounted
without repair. This result does not establish whether the cross-link affects
HBC startup. The physical Priiloader and USB Loader launch results remain open.
