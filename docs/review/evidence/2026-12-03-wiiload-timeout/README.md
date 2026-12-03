# Wiiload confirmation timeout

Reborn C calls `show_message_timed` for a remote app ZIP with no HBCA Yes
flag. The dialog shows a 10-second countdown on No, cancels the timer
after a button press, and selects No when time expires. C reads queued
HBCK navigation inside the HOME overlay. The earlier test sent HBCK Back
but allowed the countdown to expire before checking the result.

Rust now shows the same countdown and takes the existing decline path on
expiry. A button press stops the countdown. Rust keeps No as the initial
focus so an immediate Confirm cannot start an installation. The countdown
applies only to remote ZIP confirmation.

The Dolphin test sends the same app archive without HBCA Yes, sends no
keys, and waits for HBCS sequence 2 to report `declined`. It checks that
the app was not written. The next upload uses HBCA Yes and must install
the exact boot file. The run also checks theme and bad ZIP results.

Repeat with `tools/test_remote_input_dolphin.py` using the emulator,
NAND, SD image, and flags from the
[upload completion runs](../2026-12-03-wiiload-results/README.md).
Use a new output directory for each run. The host test
`unanswered_upload_declines_and_input_stops_the_countdown` checks the
deadline boundary, the single decline, and cancellation on a button press.

| Build | Result |
| --- | --- |
| Reborn C | Declined after 10.83 seconds. |
| Rust before the change | No decline within the 30-second poll. |
| Rust after the change | Declined after 10.27 seconds. |

The C and updated Rust runs both installed the exact fixture with HBCA Yes
and reported the theme and malformed ZIP results in order.

[Reborn C](c.json) · [Rust before](rust-before.json) · [Rust after](rust.json)
