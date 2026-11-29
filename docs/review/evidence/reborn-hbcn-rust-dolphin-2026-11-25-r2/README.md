# HBCN target Dolphin evidence

Rust and the matching HBC Reborn C control passed the HBCN target checks in
Dolphin on 2026-11-25. Each run set port 4407, checked the `log` field in HBCS,
then cleared the target and checked for `null`. The C result is in
[`../../reborn-hbcn-c-control-dolphin-2026-11-25-r2/result.json`](../../reborn-hbcn-c-control-dolphin-2026-11-25-r2/result.json).
The Rust result is in `result.json`. Both report `192.168.1.52:4407` and a
successful named `reborn-netlog` case. The C DOL SHA-256 is
`a32c35c20e2a18ba3004aefbcea9ac10af555f0d068241e9332d6840b28fe5f6`.

The Rust startup restores the target record before it allocates its MEM2 heap.
It keeps the Reborn target, crash, and last-log memory outside that heap. Unit
tests check the record layout, checksum, invalid records, and heap boundary.

An app handoff probe did not complete. The Rust run reached the executable
staging step but did not connect to the host listener. A matching C control
ended before the HBC finished receiving the probe. These results do not prove
or disprove target restoration across an app return. Keep that behavior open
for a reliable end-to-end run. The raw logs and result files for both attempts
are preserved in the sibling run directories.

This evidence covers only HBCN set, HBCS reporting, and clear in Dolphin. It
does not cover HBCL retained-log replies or physical Wii cache and memory
behavior. Physical Wii validation remains pending.
