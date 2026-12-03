# HOME overlay focus

Reborn's `ov_init` selects Exit when the overlay opens. Its `close_menu`
restores the button that opened the submenu. The Rust overlay now follows
those rules for DEV, Exit, and WiiMote.

The host regression checks the initial focus and the return focus for each
submenu. Dolphin ran the existing `home-overlay-app-api` and
`video-platform-api` cases. They checked selection, WiiMote return focus,
and the selected GX rectangle. Both returned zero.

The acceptance DOL SHA-256 was
`64c96ed05d59c04965add1b591bffbbfa00f98a6800a5aa9f83cde81f0b855f1`.
It used HBC revision `5c2293d` with this change and SDK revision
`e8db414f` with an existing uncommitted startup argument change. The C
focus behavior was checked in the source at `90025e8fe503`. Physical Wii
input and HBC's production overlay integration remain open.
