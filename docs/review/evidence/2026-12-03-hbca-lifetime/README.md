# HBCA expiry and one-time ZIP consent

Reborn C and Rust both rejected expired consent and applied fresh consent
to one upload. These runs check the Yes flag through the actual receiver.
They do not exercise the HBCA name in Message Board logging.

Dolphin 2609a ran both builds in single core mode. Each run cloned the same
source NAND and the SDK FAT SD fixture (SHA-256
`485ca3efb57f12127fb21a1dfdc9f96594b7deee50a12ca5ff70a3574f45dbcb`).
The runner checked the same `tests/fixtures/wiiload-app.zip` in both runs.
The C control is the local Reborn DOL at `90025e8fe503`. Rust uses the
`target/hbc-rs-launch-result.dol` build from `feda3d5`. The run records
give both DOL hashes and the fixture ZIP hash.

Run `tools/test_remote_input_dolphin.py --wiiload-metadata-lifetime`.
Supply the Mac LAN address with `--host`, Dolphin with `--dolphin`, the
source NAND with `--nand`, the SD fixture with `--sd-image`, each DOL with
`--dol`, and separate new `--output` folders. The SD fixture is
`docs/dolphin-runs/2026-11-03-fat-sd-final/fat_sd_probe/user/Load/WiiSD.raw`
in libogc-rs. It must start without the Demo application.

| Upload | Input | HBCS result in C and Rust |
| --- | --- | --- |
| 1 | Send HBCA Yes, wait at least 125 seconds, then upload the ZIP. | `declined`. HBCF confirms the app boot file is absent. |
| 2 | Send fresh HBCA Yes and upload the ZIP immediately. | `installed` with text `Demo`. HBCF reads back the expected boot bytes. |
| 3 | Send the ZIP again without a new HBCA request. | `declined`. The earlier Yes flag no longer applies. |

The runner verifies sequence, result, error, text, and a nonnegative age
for each HBCS entry. Receive allocation failure, the executable launch
reply over TCP, and Wii testing remain open.

[Reborn C result](c.json) · [Rust result](rust.json)
