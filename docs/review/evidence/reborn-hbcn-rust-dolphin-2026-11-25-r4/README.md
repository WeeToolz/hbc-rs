# HBCN target Dolphin evidence on the HBCL build

The Rust DOL that includes HBCL support passed the HBCN target checks in
Dolphin on 2026-11-25. The test set port 4407, checked HBCS `log`, then
cleared the target and checked for `null`. `result.json` records the SHA-256,
the target address `192.168.1.52:4407`, and a successful named
`reborn-netlog` case. The DOL SHA-256 is
`9cf01b1cf28b68d29854a19d4065838aab1a6766d40814f51307cc3f34d75e79`.

The matching Reborn C control passed HBCN set, HBCS report, and clear in the
previous run at
[`../reborn-hbcn-c-control-dolphin-2026-11-25-r2/result.json`](../reborn-hbcn-c-control-dolphin-2026-11-25-r2/result.json).

Rust restores the target before heap setup. The heap remains below Reborn's
persistent target, crash, and retained-log records. This run does not cover an
app log connection or return to HBC. That handoff remains unverified, as does
physical Wii cache and memory behavior.
