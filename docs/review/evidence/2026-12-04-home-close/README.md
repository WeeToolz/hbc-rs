# HOME close sequence

The normal Rust DOL now keeps the saved HOME scene until the drawer slides
out. It then slides the strip out and restores the saved browser display.
Back closes only the drawer and restores focus to its strip button. The
entry and exit use the same easing function. Focus glow now rounds and
fades at the corners.

## Verified results

Dolphin 2609a used private NAND and SD fixture copies, single-core mode,
and an explicit 16:9 Wii setting. HBCP returns the 640 by 480 framebuffer
before display stretching. No physical Wii or SD card was used.

- [Reborn C](c/result.json) completed the close capture. Its SHA-256 is
  `a32c35c20e2a18ba3004aefbcea9ac10af555f0d068241e9332d6840b28fe5f6`,
  the same reference used in the earlier widescreen comparison. The pointer
  check leaves HBC focused, so the first Left opens DEV. The second cycle
  opens HBC. Use the second cycle for the HBC panel comparison.
- [Rust](rust-wait/result.json) loaded through that Reborn C DOL. The
  debugger verified the child entry bytes. Two close cycles each recorded
  `open=1`, `phase=Drawer`, `phase=Strip`, then `open=0`. The close event is
  emitted after browser restoration. The runner now waits for that event
  before it opens HOME again. A fixed delay had lost the second cycle in
  the [first attempt](rust/result.json).
- The [Rust open frame](rust-wait/home-open.png) and
  [C open frame](c/home-open.png) show Exit focus and rounded glow.
- The [Rust drawer sample](rust-wait/home-drawer-exit.png) keeps the strip
  in place while the drawer moves left. The
  [later sample](rust-wait/home-strip-exit.png) shows strip movement.
  The [browser capture](rust-wait/browser-after-home.png) shows normal
  browser drawing after HOME closes.
- The [Controllers regression](dashboard-loaded/result.json) passed with
  Rust loaded through Reborn C. The emulated remote joined Player 1,
  GameCube kept Player 3, and discovery was accepted. Closing Controllers
  returned to a HOME PNG identical to the capture made before the dashboard
  opened. The run also closed HOME to the browser and opened About.

HBCP sends a live framebuffer. GX can change the buffer during a response.
The moving samples contain parts of more than one frame. They show movement,
but do not prove exact frame timing or pixel parity. The ordered Rust events
and the settled captures provide the close-order evidence.

The [build record](build.json) identifies the normal DOL and source files.
The retained local package is `dist/hbc-home-close-2026-12-04/hbc-rs.dol`.
Its SHA-256 is
`d9d779dc701f2cf7565a6d086f0b943967044502297c42a1cdbf3fb035bb8df7`.
It does not include the development wrapper.

## Repeat the capture

From the HBC repository, use the existing
`tools/probe_hbc_reference_input_dolphin.py`. Use a new output directory.
The exact commands and private profile options are retained in each
`result.json` and its `Config` directory. Replace the framebuffer host
with a current address on the Mac. Port 4299 must be free.

For Rust, put the normal DOL at `boot.dol` in a private app directory.
Select the C reference with `--image`, then use `--app-dir`,
`--verify-app-entry`, `--home-overlay`, `--home-close`,
`--home-framebuffer-host MAC_IP`, `--wii-16-9`, and `--single-core`.
For C, omit `--app-dir` and `--verify-app-entry`.

The runner captures the browser, strip, drawer, exit samples, and restored
browser. For a loaded Rust child it requires two complete ordered event
sequences. A timeout, missing event, invalid screenshot, or wrong order
fails the run. It records the error and terminates its own Dolphin process.
The private profile is removed; retained logs and captures remain in the
output directory. It does not change the user's Dolphin profile.

## Other attempts and limits

The [C capture without pointer checks](c-hbc/result.json) and the
[direct Rust dashboard attempt](dashboard/result.json) did not obtain a
framebuffer connection. These are failed capture attempts, not UI passes.
The C run above and the C-loaded Rust run provide the usable evidence.

The attached `hbc-rs-dev-wrapper.dol` is a different binary. Its SHA-256 is
`3b1bb6a1a6f075d6b1c03494c289ee253c571fe71bf1069e77f9fccf8ec19bae`.
[Direct boot](../2026-12-04-attached-3df642c-home/result.json) and
[loading through C](../2026-12-04-attached-3df642c-loaded/result.json)
both ended before a verified Rust browser frame. The latter verified the
entry bytes. The binary contains development-wrapper messages. The local
wrapper source requires report, run ID, build ID, and recovery deadline
arguments before application entry. A normal file launch does not supply
these arguments. This is a supported explanation for the early exit, but
the wrapper's actual error value was not captured. These runs do not locate
the earlier physical Wii black screen.

All 513 Rust host tests, 9 runner support tests, 7 ledger tests, host Clippy,
Wii Clippy, the Wii release build, and the 413-entry parity check passed.
Changed Rust files pass the format check. The full repository format check
also reports existing formatting in `src/lib.rs` and
`src/platform/diagnostics.rs`; those files were left unchanged.
Physical startup, controller pairing, red SYNC, speaker output, and physical
SD behavior remain open.
