# Controllers panel Dolphin check

The existing Reborn C loader DOL, SHA-256
`a32c35c20e2a18ba3004aefbcea9ac10af555f0d068241e9332d6840b28fe5f6`,
loaded the Rust DOL, SHA-256
`4b45b45a6fec1d8dee8b1dc965cadfba6258d48b11d9eb8918a4954cc8ef1d59`.
This C binary is the same loader used by the earlier HOME control. Its hash
does not establish that it was built from the current C source revision.

The existing `probe_hbc_reference_input_dolphin.py` runner used a private
Dolphin profile, 16:9 mode, and single-core emulation. The Rust DOL entry
bytes were checked. The run opened HOME and the controller roster, joined an
emulated Wii Remote with a GameCube controller in port 3, submitted a
discovery request, returned to the identical HOME frame, closed HOME, reopened
it, and opened About. The roster capture shows the panel over the HOME backdrop.
See `result.json` and the retained PNG files.

The [first run](../2026-12-04-controllers-reborn-ui/result.json) passed the
roster and initial return checks but timed out when reopening HOME. The same
DOL and runner passed the repeated run. The first failure is not explained.
The DOL precedes the later label-only changes to the Controllers panel. This
check does not prove Bluetooth pairing, physical controller input, Wii Remote
settings, or exact visual parity with current C.
