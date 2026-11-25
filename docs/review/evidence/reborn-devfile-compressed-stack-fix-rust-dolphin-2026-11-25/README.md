# HBCF compressed download stack fix in Dolphin

The PowerPC release DOL passed the full HBCF Dolphin test on 2026-11-25.
The test covered mkdir, stat, raw and framed uploads, checksum, raw downloads,
compressed framed download, listing, deletion, the app refresh quiet timer,
and cleanup. It checked 5,318 bytes and reported complete cleanup.

The fix increases the Wiiload worker stack to 96 KiB. `miniz_oxide` stores a
65,792-byte compressor state in the compressed-download call frame. The old
32 KiB stack could not hold this state. The PowerPC stack audit measured a
66,784-byte direct call chain, leaving 31,520 bytes for deeper calls and
interrupts. The audit requires at least 16 KiB of remaining space.

The tested DOL SHA-256 is:

`aefca5df6778a91145f49998bc382e8a2f3060fcd0c8fa7477eed99c76958f01`

`result.json` records the passing HBCF case. `process.log` is the raw Dolphin
process log copied without modification. The isolated profile is at
`/private/tmp/reborn-devfile-stackfix-rust-dolphin-2026-11-25/profile/`.

The PowerPC stack measurement does not cover every interrupt path. Physical
Wii validation remains pending.
