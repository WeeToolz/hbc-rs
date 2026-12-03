# Wii Remote speaker Test in Dolphin

Dolphin 2609a ran the Wii release DOL with a private profile, a 4:3 display,
one emulated Wii Remote, and a generated WAV at the root of the private SD
fixture. The existing HBC input runner opened HOME, then WiiMote, then Test Wii
Remote 1. The Wii Remote 1 and 2 buttons submitted the two tunes. Confirm on
Play speaker.wav loaded and submitted the SD fixture. The guest recorded that
the Bluetooth host accepted all encoded bytes for each stream. HOME closed
the overlay and returned to the browser. The runner removed its private profile.

The earlier transfer check timed out even though the Test page submitted
ADPCM. A diagnostic showed that repeated IR setup and status commands kept
the queue busy. The final build refreshes reporting on attachment changes
instead of refreshing on every status reply. Rumble and audio data reports
also bypass the queue that waits for replies.

The host test checks HBCK 1, 2, and w in the Test page. This Dolphin run used
local input. It did not test the USB fallback or capture the emulated audio
waveform. Playback on a physical Wii Remote remains open. WAV loading uses a
bounded read and the existing simple sample rate conversion.

```sh
python3 tools/probe_hbc_reference_input_dolphin.py \
  --image target/hbc-speaker-test.dol --output <new-evidence-directory> \
  --temp-root /Volumes/SSD/WiiDev/tmp --home-overlay --speaker-test --wii-4-3
```

The same DOL passed the Controllers dashboard regression. The Wii Remote
joined Player 1, the GameCube pad remained in Player 3, Down submitted
discovery, and Home restored the same HOME image. The separate
[dashboard run](../2026-12-03-speaker-dashboard-regression/result.json) records
the events and captures.
