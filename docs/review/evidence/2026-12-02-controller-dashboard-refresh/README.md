# HBC Controllers dashboard

Dolphin 2609a booted the normal HBC DOL using a private copy of the local Wii
NAND, an emulated Wii Remote, a GameCube pad in port 3, and the three-app SD
fixture. The same DOL ran in both display modes. See the
[run results and artifact hashes](result.json).

| Check | 4:3 capture | Widescreen capture |
| --- | --- | --- |
| Plus and Minus opened the dashboard. Player 3 was wired. | [Open](open-4-3.png) | [Open](open-wide.png) |
| Wii Remote 1 and 2 joined Player 1. The wired pad kept Player 3. | [Joined](joined-4-3.png) | [Joined](joined-wide.png) |
| Down submitted Bluetooth discovery. The backend accepted it and the dashboard showed “Scan ended” by the time of capture. | [Discovery](discovery-4-3.png) | Runner confirmed submission |
| Home closed the dashboard and restored the browser. Both assignments stayed present. | [Closed](closed-4-3.png) | Runner confirmed both assignments |

Dolphin saved the 4:3 viewport in a 640 × 501 image. The labels and all four slots fit, and the
action bar clears the HBC logo. The two displayed roster states matched the
runner's slot masks. The earlier [dashboard run](../2026-12-02-controller-dashboard/README.md)
already proved the input fixture and direct DOL launch with this flow.

From `hbc-rs`, run the existing runner with a new output directory for each
display mode. Set `RUN_DIR` to an existing directory for run output.

```sh
python3 tools/probe_hbc_reference_input_dolphin.py \
  --image target/hbc-rs.dol --output "$RUN_DIR/standard" \
  --controller-dashboard --wii-4-3
python3 tools/probe_hbc_reference_input_dolphin.py \
  --image target/hbc-rs.dol --output "$RUN_DIR/wide" \
  --controller-dashboard
```

The Wii DOL build, 492 HBC host tests, and HBC host and Wii Clippy passed.
The new host tests covered scan state, full roster behavior, and reopening
a slot without moving Player 3. The physical red SYNC button and pairing a
new Bluetooth device still require Wii testing.
