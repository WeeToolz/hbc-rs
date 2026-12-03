# HOME focus and layout at 16:9

The existing Dolphin Pipe runner uses the same three-app SD fixture and
private NAND copies for local Reborn C and Rust. Both profiles explicitly
enable 16:9. HBCP captures the 640 × 480 framebuffer before the display
applies its aspect ratio.

The C captures show that HOME uses the same framebuffer grid at 16:9 as
at 4:3. Rust now uses this grid for the strip and HBC panel. It converts
the browser's padded IR coordinates before HOME hit testing.

Reborn uses a six-pixel threshold before the pointer takes back focus
after directional input. The Rust host test checks movement at and beyond
that threshold. The Rust renderer uses the existing GX fills and gradient
interpolation for rounded surfaces and the focus falloff. The glow uses
straight bands at the edges. Reborn also shades the corners.

The strip and HBC panel now slide into view using Reborn's easing curve.
The early capture samples entry before the settled capture. Host checks
verify that the strip chrome, labels, and glow move together. Drawer exit
and the order of close animations remain open.

| Check | Reborn C | Rust |
| --- | --- | --- |
| Strip and panel at 16:9 | [Strip](c/home-open.png), [panel](c/home-submenu.png) | [Strip](rust/home-open.png), [panel](rust/home-submenu.png) from the intermediate build |
| Live pointer focus | [Shot](c/home-pointer-right.png), [HBC](c/home-pointer-left.png) | The earlier probe aimed below the strip. Host checks verify pointer focus; final live comparison is open. |
| Entry motion | [Entry sample](c/home-entry-sample.png), [settled](c/home-open.png) | Host checks verify that the entry offset moves the chrome and text together. Final frame capture is open. |

The intermediate Rust build reached HOME in Dolphin and showed the
640-wide placement and stepped focus glow. Its DOL is identified in the
[Rust run record](rust/result.json). The final DOL
`fbd5f421f96fef2e8e1ca8a544823ea09983e25098e1baaad1fdaf3dcb92e374`
adds the rounded gradients and the padded-coordinate conversion. It
passed Wii target Clippy and built successfully. The final emulator
attempts queued the first framebuffer but did not reach a usable HBCP
connection. A screenshot hotkey attempt also timed out before HOME.
These attempts do not verify the final DOL visually.

Use `tools/probe_hbc_reference_input_dolphin.py` with `--home-overlay`,
`--home-pointer`, `--wii-16-9`, `--single-core`, and
`--home-framebuffer-host MAC_IP`. The plain C screenshot hotkey timed out
after the browser capture. Some Rust HBCP attempts drew the browser but
did not start a listener. The runner uses a fresh profile on a retry.

[C run record](c/result.json)
