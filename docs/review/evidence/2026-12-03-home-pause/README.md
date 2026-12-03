# HOME background pause and rumble stop

Reborn `channel/channelapp/source/home.c` stops pointer rumble before it
enters the HOME overlay. Its browser loop waits for the overlay to close.
The active Rust HOME menu now stops the pointer owner's Wii Remote rumble
on entry and uses the existing bubble positions until HOME closes. The
Rust main loop still services Wiiload.

The host regression checks that repeated draws keep the same bubble
positions and that the next animated frame advances by one tick. All 495
host tests passed. Host and Wii target Clippy passed with warnings denied.

The existing `test_remote_input_dolphin.py` runner verified HOME and About
navigation through the production receiver. It also checked that the receiver
still accepted input. The DOL used `hbck-diagnostics`, `cargo xtask elf-to-dol`,
and local SDK `e8db414f` with an existing argument validation edit in
`ogc-sys`. The first test DOL, made with devkitPro `elf2dol`, timed out
before the guest listener became ready. The repository converter's DOL passed.

The Dolphin run did not measure rumble or compare background pixels.
The host result covers the animation state. Physical rumble and the full
Reborn overlay integration remain open.

- [Run record](result.json)
- [Screen transitions](transitions.log.txt)
