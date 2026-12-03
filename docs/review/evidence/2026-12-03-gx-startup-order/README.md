# Reborn GX setup and display copy order

The normal HBC Rust DOL now selects the cleared framebuffer and waits four
retraces before starting GX. The shared SDK waits for GX setup completion
before the first display copy. It then waits after each of the two initial
copies. Reborn C uses the same order. Rust keeps a deadline for each GX
wait. The diagnostic build uses the same GX sequence and keeps its CPU
framebuffer visible to show a timeout. The normal build enables display
output after the first rendered scene.

Dolphin 2609a loaded the rebuilt DOL from a private SD fixture through
Reborn C with 4:3 and single core mode. The runner verified the DOL entry and
the return from system initialization. The log showed setup completion,
then both clear copies in order, then the first browser frame. The captured
screen shows the Rust browser. The prior SD DOL did not log a separate
setup completion. The new DOL still requires a physical Wii retest.

- Shared SDK commit `6e2edbe0`.
- Rust DOL SHA-256
  `1fdd2678a109377f2ab1d549d80d66368a6af18cee5ff8a7f1cacdabf5ebcc8b`.
- [Run record](result.json), [ordered stage log](first-frame.log.txt), and
  [browser capture](browser-after-load.png).
- [Previous black screen and baseline](../2026-12-03-sd-black-screen/README.md).

Use the same runner options as in the baseline, with
`--startup-runtime-entry 0x80160ee4 --system-init-entry 0x80118520
--startup-main-entry 0x800073dc` for the matching ELF. Verify that
`GX SETUP DONE` precedes `GX FIRST CLEAR QUEUED`, that both clears
complete in order, and that the browser appears.
