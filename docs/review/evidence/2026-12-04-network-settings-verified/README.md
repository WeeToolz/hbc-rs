# Settings pages and network debugger in Dolphin

Dolphin 2609a started the Rust debug WAD under the installed OHBC title ID
in a private NAND. The runner used Rust HBC network input to reach the same
menu handlers and hit targets used by the normal frame loop. The installed
title matters for this test. A directly booted development DOL deliberately
disables NAND settings persistence and cannot verify the Options save path.

## Debugger and Wiiload

The `debugger-network` build opened TCP 2828 and reported a disarmed client.
The client explicitly armed, paused HBC at a safe point, resumed it, and
disconnected. Exception and normal GDB execution commands stayed disabled.
This is HBC's cooperative network debugger. Instruction stepping and memory
inspection use Dolphin's own PowerPC debugger.

The original network debugger build left 6,800 bytes of the 96 KiB Wiiload
stack on the measured compressed-download path. Increasing only the debug
network build to 128 KiB leaves 39,568 bytes on that path. The direct-call
audit requires at least 16 KiB and does not measure maximum interrupt use.
[Debugger trace](dolphin/network-debugger.log) · [Stack audit](wiiload-stack.json)

## Settings and pages

| View | Wiring checked |
| --- | --- |
| Options | The SD option accepted pointer input after the live storage probe. Date and Name changed the real catalog order and wrote the expected values to the installed title's `settings.xml`. |
| Network setup and keyboards | The Options action loaded the profile. The settings page opened both keyboards, accepted a name edit, and returned to Options with Back. Reopening loaded the saved values. Write without backup showed a confirmation with No selected, and Back cancelled it. |
| Scan | Dolphin reached the driver and showed the invalid scan result. The Wiiload receiver returned to `Listening`. A host fixture verified visible result focus and pointer and controller access to Back for populated and empty result sets. |
| HOME | The Exit, DEV, HBC, and WiiMote panels opened, and the browser returned after HOME closed. DEV exposes Save in HBC. Restart app is disabled there because HBC does not supply an app restart handler. System reset, power, and BootMii actions were traced to their dispatch paths. |

The network settings save path now reloads the committed snapshot regardless
of the receiver restart result. A restart failure therefore keeps the saved
profile in the editor when it can be read back.

A second run saved an unchanged valid Wi-Fi profile in the private NAND. The
Save action succeeded, and the test compared both `config.dat` and its current
recovery copy with the original bytes. Test connection then reached Wiiload
`Listening`. The guest bound both TCP listeners again after Save, Test, and
Scan. No config or backup contents are included in this evidence.

[Run record](dolphin/result.json) · [Save and Test run](dolphin-save/result.json)
· [Connection result](dolphin-save/dolphin-20261204-013947-29918366408291.png)
· [Scan error](dolphin/dolphin-20261204-013811-29822347876750.png)

Reproduce with `tools/probe_hbc_reference_input_dolphin.py`, the debug WAD as
`--image`, a fresh `--output` directory, `--single-core --wii-4-3`, and
`--rust-settings-host` set to the Mac's address. Add `--verify-network-save`
when the copied NAND has a valid active Wi-Fi profile. The physical radio scan,
Wi-Fi association on hardware, controller pairing, and system-exit actions
still need target hardware evidence.
