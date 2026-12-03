# HBC HOME overlay in Dolphin

Dolphin 2609a opened the shared HOME overlay from the Rust app browser at
4:3. The screen kept the browser's full displayed frame under the overlay.
The application saves the YUYV scanout buffer and copies the original bytes
back on close. Existing GX rendering draws the overlay over a texture made
from that buffer. The browser's selection and animation state stay paused.

The runner pressed Plus and Minus on the emulated Wii Remote. The
Controllers dashboard opened over HOME. Pressing 1 and 2 assigned the Wii
Remote to Player 1 while the native GameCube pad kept Player 3. Down submitted
Bluetooth discovery. One Home press closed Controllers and returned to
the same HOME frame. The runner compared the two screenshot files by
SHA-256 and found them identical. A second Home press returned to the
browser with Cedar still selected. A separate HOME opening selected HBC,
then About, and captured the resulting HBC About dialog.

- [Run record](result.json) and [UI events](events.log.txt)
- [Saved browser behind HOME](home-open.png) and [joined roster](controller-dashboard-joined.png)
- [Browser after HOME](browser-after-home.png) and [HBC actions](home-hbc-actions.png)
- [About action result](about.png)

The runner command was:

```sh
python3 tools/probe_hbc_reference_input_dolphin.py \
  --image target/hbc-home-overlay.dol --output RUN_DIRECTORY \
  --home-overlay --controller-dashboard --wii-4-3
```

The Wii DOL was built with default features. The SDK base was
`e8db414f` with an existing local change in
`crates/abi/ogc-sys/src/lib.rs` (patch SHA-256
`88da54ee95e165d6ce7af2b5e1fa6df080dadf88e500e4fe1d402e77746f697b`).
The run record contains the DOL SHA-256.

The matching C Reborn control reached its browser with the same SD fixture,
but Dolphin did not capture a screenshot after Home. The runner timed out
and terminated that Dolphin process. The [C control record](c-control.json)
documents the limitation. This run validates the Rust flow. The C visual
comparison and physical Wii checks for red SYNC, new pairing, speaker output,
and system actions remain open.

## Rounded HOME controls

The follow-up build uses the existing HBC theme's rounded button and dialog
textures for the HOME strip, its focus states, and its panels. It keeps the
shared overlay's layout and input policy. The same Dolphin run passed with
identical HOME captures before and after Controllers.

[HOME strip](rounded-home-open.png) · [HBC actions](rounded-home-hbc-actions.png)
· [Follow-up run](rounded-result.json)
