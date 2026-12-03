# Reborn C and Rust HOME and Wiiload comparison

Both HOME runs used Dolphin 2609a, single core mode, 4:3, the same starting
Dolphin NAND, and the runner's Amber, Birch, and Cedar SD fixture. Each run
used a private profile. C timed out requesting a Dolphin screenshot after
Home even in single core mode. The retry read the displayed YUYV framebuffer
through HBCP in both builds and produced 640 × 480 PNGs.

| Stage | Reborn C | Rust |
| --- | --- | --- |
| HOME opens with Exit selected | [Capture](xfb-c/home-open.png) | [Capture](xfb-rust/home-open.png) |
| Left selects HBC | [Capture](xfb-c/home-left.png) | [Capture](xfb-rust/home-left.png) |
| Confirm opens the HBC panel and selects About | [Capture](xfb-c/home-submenu.png) | [Capture](xfb-rust/home-submenu.png) |
| Back returns focus to HBC | [Capture](xfb-c/home-submenu-back.png) | [Capture](xfb-rust/home-submenu-back.png) |
| Home returns to the browser | [Capture](xfb-c/browser-after-home.png) | [Capture](xfb-rust/browser-after-home.png) |

C places its strip higher and displays the channel version, clock, and
remote status. Rust displays the HOME title and uses HBC theme buttons for
focus. C places the HBC panel at the left and groups status and actions into
one panel with two button columns. Rust centers the panel, separates status
from actions, and uses one column. This run compares controller focus and
settled frames. Pointer focus and opening animation timing remain open.

The Wiiload runner sent the same `tests/fixtures/theme-valid.zip` bytes to
both builds with the HAXX 0.5 header. Each run used a fresh copy of the same
NAND. C changed HBCS `upload` from null to sequence 1 with result
`theme`, a null error, empty text, and an age in milliseconds. Rust logged
theme application and saved the archive byte for byte. HBCS omitted
`upload` before and after completion. The Rust receiver returned to zero
active transfer bytes. An HBCS client therefore has no completed upload
event in Rust.

[C HOME run](xfb-c/result.json) · [Rust HOME run](xfb-rust/result.json) ·
[C screenshot timeout](home-c/result.json) · [C upload](upload-c.json) ·
[Rust upload](upload-rust.json)

To repeat the HOME runs, use `probe_hbc_reference_input_dolphin.py` with
`--home-overlay --wii-4-3 --single-core --home-framebuffer-host MAC_IP`.
Use `test_remote_input_dolphin.py --reborn-theme-control` for C and
`--wiiload-theme` for Rust. The run records identify the DOLs by SHA-256.
