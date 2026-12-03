# Wiiload completion in HBCS

The [first matched run](../2026-12-03-reborn-home-upload/README.md)
showed that Rust saved an uploaded theme but omitted the HBCS completion
record. Rust now returns `"upload":null` until there is a result. Each
completion replaces that value with a sequence number, result, error,
text, and age in milliseconds. The record is separate from active
transfer byte counts. Reborn's 95-byte printable text limit also
applies to Rust.

Run `tools/test_remote_input_dolphin.py` with `--reborn-theme-control`
for the C DOL and `--wiiload-theme` for the Rust DOL. Supply the same
Dolphin executable, source NAND, and private SD image with no Demo
app. The runner copies the NAND and card for each run and switches
Dolphin to single core for these checks. It uses the existing
`theme-valid.zip` and `wiiload-app.zip` fixtures. This run used
Dolphin 2609a and the
`2026-11-03-fat-sd-final/fat_sd_probe/user/Load/WiiSD.raw` image from
the SDK's Dolphin evidence. Its SHA-256 is
`485ca3efb57f12127fb21a1dfdc9f96594b7deee50a12ca5ff70a3574f45dbcb`.

| Sequence | Input | Result checked |
| --- | --- | --- |
| 1 | Apply the theme ZIP | `theme`, null error and empty text. Rust's saved archive matches the input. |
| 2 | Send the app ZIP and press Back | `declined`, null error and empty text. The boot file is absent. |
| 3 | Send the app ZIP again with the HBCA Yes flag | `installed`, null error and `Demo` text. The installed boot file matches the fixture. |
| 4 | Send a malformed ZIP | `error`, `bad_zip`, and `This is not a usable ZIP file`. |

The earlier C run sent HBCK Back during the countdown, then waited for
the result. That run did not establish that HBCK Back caused the decline.
The [no-input control](../2026-12-03-wiiload-timeout/README.md) isolates the
countdown. C reads queued HBCK keys in HOME. This earlier Rust run used
HBCI Back to reach the decline action.

Successful executable handoff reporting, failure cases before payload
delivery, and physical SD behavior remain open. Rust records a
theme error if it cannot apply the received theme. C reports `theme`
after the theme initialization call, which has no success result.

[Reborn C result](c.json) · [Rust result](rust.json)
