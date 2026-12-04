# HBC startup diagnostic with the Dolphin debugger

This DOL builds HBC revision `c5ed13d` with `startup-diagnostics` and
libogc-rs revision `6e2edbe033b1e5b79b76f98dd7d437d0f77ecdf5`. It includes
the HOME close animation and focus glow. Dolphin supplies the debugger
through its local GDB connection. The DOL uses the startup diagnostic
framebuffer and can start from the Homebrew Channel without development
wrapper arguments.

| Local file under `dist/hbc-startup-debugger-c5ed13d/` | SHA-256 |
| --- | --- |
| `hbc-rs-startup.dol` | `c1cbda2340dbcfa534db5656071533bda8e3ac2b93212a5510c13d3c93875f42` |
| `hbc-rs-startup.elf` | `241aba675da434b0ed1308def9dd5a4fd2f362663a6daa6db09c2e8364fd6e15` |
| `hbc-rs-wii-diagnostic.zip` | `6587e1d3f6d9fb4062a12405dbba4f38a9caace062f6b40384311237dc959571` |

The ZIP contains the same DOL at `apps/hbc-rs-diagnostic/boot.dol`, with
the metadata required for launch through HBC. The ELF has the symbols for
the addresses below. The [startup diagnostics guide](../../../startup-diagnostics.md)
gives the build procedure and describes the progress labels.

Dolphin 2609a loaded the diagnostic through the known Reborn C control
in a private profile with emulated SD storage. It verified the child
entry bytes at `0x80004000`, the runtime stack back chain, Rust `main`,
and return from system initialization. It then stopped in order at these
addresses from the matching ELF.

| Address | Observed stop |
| --- | --- |
| `0x8002fc00` | Startup diagnostics initialize the CPU framebuffer |
| `0x8001cc0c` | HBC video initialization |
| `0x8001df6c` | First GX clear submission call |
| `0x8001dfdc` | Call to wait for the first GX clear |
| `0x8001e06c` | Second GX clear submission call |

The [GX log](trace/first-frame.log.txt) shows both clears completed and
the first scene copied to the framebuffer. The [final capture](trace/dolphin-20261203-205247-12698972496375.png)
shows the HBC browser and the white test square. The [run record](trace/result.json)
contains the debugger stop replies. The [Reborn capture](trace/dolphin-20261203-205224-12676021806791.png)
shows the working loader and the emulated SD app before launch.

To repeat the 4:3 trace after building and packaging the same binary, run
the following from the HBC repository. Use a new output directory. For a
different binary, obtain the new addresses from its matching ELF.

```sh
python3 tools/probe_hbc_reference_input_dolphin.py \
  --image /Volumes/SSD/WiiDev/C-sources/hbc-reborn/channel/channelapp/channelapp-channel.dol \
  --output docs/review/evidence/startup-debugger-repeat \
  --app-dir target/wii-diagnostic-sd/apps/hbc-rs-diagnostic \
  --verify-app-entry --startup-runtime-entry 0x80170c78 \
  --startup-main-entry 0x8000b3f8 --system-init-entry 0x801277c4 \
  --startup-breakpoint 0x8002fc00 --startup-breakpoint 0x8001cc0c \
  --startup-breakpoint 0x8001df6c --startup-breakpoint 0x8001dfdc \
  --startup-breakpoint 0x8001e06c --post-launch-seconds 16 --wii-4-3 --single-core
```

The runner fails if an expected breakpoint does not stop execution at
the specified address. It preserves stop replies and capture errors in
`result.json` and closes the test instance. Check the final image and GX
completion log separately from the stop replies. The physical Wii startup
failure remains open.

Two 16:9 runs reached the browser render loop and reported that Wiiload
entered the listening state. In both runs the HBCP screenshot request
timed out before the runner sent HOME input. The records retain each
timeout and the debugger stop at failure. See the [first run](home/result.json)
and [retry](home-retry/result.json).

A third 16:9 run used Dolphin's screenshot hotkey and emulated Wii Remote.
It captured the browser and the white square. The captures labeled HOME
still showed the browser, and the log had no HOME open event. This run
confirms widescreen startup. HOME input and close remain unverified for
the diagnostic binary. The [normal build's HOME test](../2026-12-04-home-close/README.md)
verified two full close cycles. See the [hotkey run record](home-pipe/result.json)
and its [browser capture](home-pipe/dolphin-20261203-205632-12923505668500.png).

All 534 host tests with `startup-diagnostics`, Wii Clippy, the 9 Python
runner tests, and the 413-entry ledger check passed.
