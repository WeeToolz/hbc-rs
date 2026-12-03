# Stop console audio DMA before video startup

Reborn C `main_pre` initializes audio and DSP, stops audio DMA, clears
the DMA callback, and then calls `gfx_init_video`. Rust initializes DSP
in the shared startup runtime. The HBC Rust entry now also stops DMA
and clears its callback before video setup.

This change resets DMA and the callback. It leaves out console audio
sample-rate calibration because HBC Rust does not play console audio and
the SDK calibration waits for sample counter changes with no timeout.
Wii Remote speaker output uses the controller backend.

Dolphin 2609a loaded the new Rust DOL from SD through Reborn C with 4:3
and single core enabled. The existing
`tools/probe_hbc_reference_input_dolphin.py` runner used
`--verify-app-entry --post-launch-seconds 8 --wii-4-3 --single-core`.
The debugger matched the entry at `0x80004000`. Rust read the DMA
enable bit as zero before video init and displayed the browser.
The runner exited with code 0. This run did not start with a known
active DMA transfer. The physical Wii boot failure is still open.

The SDK was at `6e2edbe0`. The DOL is `target/hbc-rs-audio-dma.dol`.
Its SHA-256 is
`7109e888e300af4e0cbcf9304c3056db2404f086321a0d44717c84243b8d3634`.

[Run record](result.json) · [Startup log](startup.log.txt) ·
[Browser capture](dolphin-20261203-142904-674722030703833.png)
