# HOME strip and HBC panel

The physical SD card was absent. Both local startup retest packages still
match the hashes in the [VI startup run](../2026-12-03-vi-startup-parity/README.md).
The HOME build in this run is separate from those retest packages.

Dolphin 2609a ran the Rust DOL with the existing Pipe input runner, single
core, a private profile, a 4:3 viewport, and the same Amber, Birch, and
Cedar fixture as the [Reborn C control](../2026-12-03-reborn-home-upload/README.md).
The runner read the drawn framebuffer through HBCP.

- [HOME opens](home-open.png) with Exit focused. The strip has the version,
  clock, controller connections, and a battery indicator for the connected
  Wii Remote.
- [Left selects HBC](home-left.png) and [Confirm opens its panel](home-submenu.png).
  The panel aligns with the left of the strip, contains the status rows and
  two columns of actions, and opens on About.
- [Back restores focus to HBC](home-submenu-back.png).
  [Home returns to the browser](browser-after-home.png).

The layout uses the existing shared overlay, browser backdrop, GX fills,
and text renderer. The host regression checks directional focus and hit
testing against the same two-column geometry at logical widths 640 and
852. The Dolphin captures verify settled controller focus at 4:3. Live
pointer focus, animation, rounded gradients, Reborn's focus glow, and
16:9 rendered output remain open.

[Run record](result.json)
