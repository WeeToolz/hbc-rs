# HBCF C control for the compressed download test

The HBC Reborn C channel DOL passed the same corrected-host Dolphin test as
the Rust release DOL that failed compressed download. It passed stat, list,
checksum, delete, raw and framed uploads, raw and compressed framed downloads,
the app-data quiet-timer assertion, app refresh, and cleanup.

The C DOL SHA-256 is:

`a32c35c20e2a18ba3004aefbcea9ac10af555f0d068241e9332d6840b28fe5f6`

`result.json` records the successful named HBCF case. `process.log` is the raw
Dolphin process log copied without modification. The private profile is at
`/private/tmp/reborn-devfile-debounce-c-dolphin-2026-11-25-correct-host/`.
