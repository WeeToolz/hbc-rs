# WiiLoad filename fitting in Dolphin

Reborn measures the title and filename with the selected label font before
placing the progress percentage. Rust now uses the same font selection,
fallback, size, and scale for fitting and drawing. It reserves room for `100%`
and refits the visible filename as it moves. Truncate keeps the ellipsis in
the width budget. Bounce uses the first suffix that fits as its turning point.

## Fixture and method

Dolphin 2609a ran each DOL with a private NAND and a private emulated SD card.
The capture tool loaded the same theme through WiiLoad, selected each style
through HBCT, and checked it through HBCS. It sent four 32 KiB chunks through
the raw HBCF upload operation and sampled the footer at 25%, 50%, and 75%.
Each upload completed and the tool deleted its fixture from the private card.

The theme ZIP contains `assets/droid.ttf` under the name `droid.ttf` and this
`theme.xml`. The declaration is necessary for the Reborn C parser in this
fixture. Without it, Reborn accepted the upload but the text disappeared.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<theme>
  <description>Transfer width probe</description>
  <font target="label">
    <file>droid.ttf</file><size>24</size>
    <color><red>255</red><green>255</green><blue>255</blue><alpha>255</alpha></color>
  </font>
</theme>
```

Run `python3 tools/probe_hbc_reference_input_dolphin.py` with the required
`--image` and a fresh `--output` directory. Add `--single-core`, either
`--wii-4-3` or `--wii-16-9`, `--transfer-host` with the Mac's LAN address,
and `--transfer-theme` with the shared ZIP path. Run one guest at a time.

- Reborn C DOL SHA-256 `4dd3893e4068c86f2058f75505aca9e5770154ad6999c5ecc90409e249b9500a`.
- Rust DOL SHA-256 `26c4bfcfa56a76c20fe83e3938929e9e220ca5d41e8d1d9298b028313557a958`.
- Shared theme ZIP SHA-256 `77f75ed33b9dffda07293098bb3cb6a82f275dc4295cc605ed8a0a4e9675a03b`.

## Results

| Aspect | Footer samples | Reborn C run | Rust run |
| --- | --- | --- | --- |
| 4:3 | [Comparison](themed-4-3-footers.png) | [Result](c-4-3-declared/result.json) | [Result](rust-4-3-declared/result.json) |
| 16:9 | [Comparison](themed-16-9-footers.png) | [Result](c-16-9-declared/result.json) | [Result](rust-16-9-declared/result.json) |

Both builds moved the name in scroll and bounce and kept it fixed in truncate
at both aspect ratios. The percentage stayed clear of the filename in all
samples. Rust displayed a few more letters before the ellipsis because it
measures the dots as part of the candidate text. At 4:3, the long transfer
footer crosses the HBC logo in both builds. The samples were taken during
live transfers and do not compare exact animation frame timing. The host test
checks the full cycle and verifies that bounce reaches the filename suffix.

All 535 host tests passed with `startup-conf-first` enabled. The final
PowerPC release rebuild differed from the sampled Rust DOL only in 13 bytes
of source-location metadata for formatted lines in `src/wiiload.rs`.
Physical Wii display and FAT behavior remain open.
