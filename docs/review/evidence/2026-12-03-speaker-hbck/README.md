# HBCK speaker playback and HOME cancellation

Dolphin 2609a ran the production Wii DOL in a private 4:3 profile with one
emulated Wii Remote. Local input opened the Test page for Wii Remote 1.
The probe then sent HBCK requests over the guest TCP listener.

| HBCK key | Guest result |
| --- | --- |
| `1` | Completed the ADPCM transfer on Wii Remote 1. |
| `2` | Completed the PCM transfer on Wii Remote 1. |
| `w` | Loaded the four-second SD WAV fixture and completed its transfer on Wii Remote 1. |
| `w`, then `h` | HOME canceled the second WAV with 1,800 of 12,000 bytes sent. WPAD reported no pending stream after cancellation, and HBC returned to the browser. |

The probe checks the eight-byte HBCK reply and the guest results separately.
This confirms packet delivery to the emulated Bluetooth host and the
cancellation of an active stream. The run does not establish audible output,
physical controller behavior, or WAV loading from USB. The runner removed
its private profile and SD fixture.

To repeat the test, use the current Wii DOL and the Mac address that Dolphin
uses for Wii sockets.

```sh
python3 tools/probe_hbc_reference_input_dolphin.py \
  --image target/hbc-speaker-hbck.dol --output <new-evidence-directory> \
  --home-overlay --speaker-test --speaker-hbck-host <Mac-address> --wii-4-3
```
