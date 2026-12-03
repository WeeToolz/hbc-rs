# HBC Reborn parity work

Use the local HBC Reborn C checkout at `90025e8fe503` as the reference.
The [parity ledger](../generated/parity-status.md) records coverage, source
review, and verification. Use this list for the order of work.

Match existing C behavior when it is safe. Reuse Rust code that already owns
the operation. Keep extra Rust features, including the controller dashboard,
network editor and scanner, and diagnostics. Where a feature shares a button
or protocol with Reborn, test both behaviors.

## Changes to make

1. **Connect the Reborn HOME overlay to the HBC browser.**
   `HBC-HOME-OVERLAY-01` records the missing production connection. Pause the
   browser while the overlay is open, stop rumble on entry, keep the loader
   service running, and restore the prior screen and selection on close.
   Reuse the existing overlay session, frame handling, and lifecycle actions
   where their behavior matches. Exercise the overlay with C and Rust in
   Dolphin, including the Controllers dashboard and the existing hotkeys.
   The normal Rust build now returns from About directly to the browser.
   See the [About return check](evidence/2026-12-03-home-about/README.md).
   The current HOME menu now freezes the background bubbles and stops rumble
   for the pointer owner when it opens. The Reborn overlay entry and full
   frame preservation still need to be connected.
2. **Add the Wii Remote sound checks to the overlay.**
   `HBC-DEVNET-KEY-01` records that the Rust queue accepts `1`, `2`, and
   `w` but drops them when it maps input to actions. Route them to Reborn's
   ADPCM, PCM, and WAV checks on the Wii Remote Test page. Use one set of
   actions for local input and HBCK keys. Check key routing in Dolphin and
   leave actual speaker output pending for Wii testing.
3. **Complete the developer protocol comparison.** Compare HBCS startup,
   transfer, and upload result fields with Reborn, and exercise HBCA expiry,
   one-time use, and upload results through the real receiver. Use a valid
   retained log and crash record to compare positive HBCL/HBCS replies, then
   verify legacy HBCC clear and the separate Rust command. Check HBCN launch
   and return with the existing runner. Change only fields or behavior that
   differ in a matched run. See `HBC-DEVNET-STATUS-01`,
   `HBC-DEVNET-UPLOAD-01`, `HBC-DEVNET-LOG-01`, and
   `HBC-DEVNET-CRASH-01`.
4. **Compare rendered text and themes.** Use the same Reborn theme and text
   fixture at 4:3 and 16:9. Check memo wrapping and scroll, transfer text
   fitting, theme fallback, and the first frame after a theme upload. Fix
   measured differences in the shared renderer or text measurement code.
   See `HBC-UI-01`, `HBC-DEVNET-STYLE-01`, and
   `HBC-WIILOAD-THEME-01`.

## Startup source comparison

- **Theme and Wii Remote order.** Reborn `main_pre` calls `theme_init`
  before `controls_init`. The theme call reads the archive and decodes
  installed and fallback textures. Rust now completes the same theme work
  before `input::initialize` in `WiiStartup::initialize`.
- **First frame and storage.** Reborn starts its app entry worker before
  theme initialization. Rust creates a storage worker during startup and
  gives it time to run after the first framebuffer is queued. Keep that
  separation while measuring physical startup and first usable input.
- **DOL entry.** Reborn's WiiPAX bootstrap relocates itself to MEM2 and sets
  up CPU state before it enters the channel. Rust uses the shared SDK DOL
  entry, keeps the loader's address mappings, and shelters its argument
  buffer before it clears BSS. The earlier stack fix addresses a confirmed
  invalid store. The remaining entry differences require a checkpoint on
  the Wii before they can explain the black screen.
- **Audio.** Reborn explicitly stops audio DMA and clears its callback
  before video setup. Rust initializes DSP through the shared system
  runtime and does not start audio playback during HBC startup. Compare
  ownership and cleanup when adding the Wii Remote sound checks.

## Work that needs Wii evidence

- **SD startup.** Both Rust DOLs return from system initialization and draw
  the browser in Dolphin. Use the staged SD comparison when the Wii is
  available. A successful launch only with the comparison DOL points to the
  argument handoff. If both fail, collect an early startup checkpoint before
  changing CPU setup, cache setup, or launch arguments. See
  `HBC-BOOT-STACK-01` and the [startup run record](evidence/2026-12-02-hbc-startup-stack/README.md).
- **Storage, input, and exit.** Check physical FAT reads and app handoff,
  first usable Wii Remote input, GameCube port ownership, red SYNC discovery,
  and System Menu return. If an SD read fails, capture the size, hash, and
  DOL header at the point of parsing. Keep the existing header validation.
  See `HBC-LOAD-01`, `HBC-LAUNCH-01`, `HBC-INPUT-01`, and
  `HBC-SYSTEM-01`.

## Safety boundaries

- Preserve `play_rec.dat`. Reborn uses an IOS permission patch to write
  the Message Board log. Add logging only when a supported write path can
  preserve the existing record and recover from a failed write.
  See `HBC-DATA-03`.
- The reference build disables its updater and provides no trusted installer.
  Keep the existing XML parser. See `HBC-EXCLUDE-01`.
