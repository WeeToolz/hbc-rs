# Settings startup trace in Dolphin

This run compared the normal diagnostic build with the settings-first build.
Both builds started from Reborn C and used the Wii run's run ID and probe
options. The report address used the Mac host address that Dolphin could
reach, and each build used its own DOL hash as the build ID.

## Results

The normal build reached `ogc_conf::init()` from `main`. The Dolphin debugger
stopped at function entry and return. The call returned `0`, and the first byte
of `ogc_conf::STATE` changed from `00` to `01`. The report then reached
`CONF READY` and the browser appeared.

The settings-first build displayed its local marker before the call, started
reporting after the call, and reached the browser. The debugger again recorded
a return value of `0` and a `00` to `01` state change. Its first report
checkpoint now reads `STARTUP CHECKPOINT AFTER SETTINGS`.

At the application entry point, Dolphin reported zero for
`SYS_RUNTIME_PRE_MAIN_CALLED` and `SYS_RUNTIME_PRE_MAIN_COMPLETED`. It did not
run the earlier runtime settings hook in these tests. This leaves the Wii-only
runtime path as the main open check. The Dolphin results do not identify a
physical Wii cause.

## Evidence

- [Normal build debugger result](../2026-12-04-conf-report-debug-original-r3/result.json)
- [Normal build report stages](../2026-12-04-conf-report-debug-original-r3/report/live-report.log)
- [Normal build browser capture](../2026-12-04-conf-report-debug-original-r3/dolphin-20261203-224654-19545668043750.png)
- [Settings-first debugger result](../2026-12-04-conf-report-debug-first-final/result.json)
- [Settings-first report stages](../2026-12-04-conf-report-debug-first-final/report/live-report.log)
- [Settings-first browser capture](../2026-12-04-conf-report-debug-first-final/dolphin-20261203-234434-23005599090166.png)

## Diagnostic DOL

- DOL: `dist/hbc-conf-first/hbc-rs.dol`
- ELF: `dist/hbc-conf-first/hbc-rs.elf`
- DOL SHA-256: `98d1ae2c423410e1903993e65a7db58fc168e7f08473ba9c24e44f22c5e71eef`
- ELF SHA-256: `ad47a5c900b447c4dbd3a146af547d39c61f7a1f721117f8c37dadb868ad8cb7`

The run record contains the GDB stop addresses, return status, settings state,
argument vector, and reference HBC hash. The report records show that the
settings-first checkpoint was sent after `ogc_conf::init()` returned.
